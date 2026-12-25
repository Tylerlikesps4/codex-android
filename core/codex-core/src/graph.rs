use crate::chronology::CustomCalendarConfig;
use crate::index::entity_match_keys;
use crate::model::ParsedDocument;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub entity_type: String,
    pub x: f32,
    pub y: f32,
    pub degree: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    pub kind: String,
    pub typed: bool,
    pub span: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphSnapshot {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

/// Builds a combined Knowledge Graph + Typed Relationship Web with optional Era Timeline Scrubber
/// (`at_date`) and edge-kind filter, plus deterministic 2D force-directed layout coordinates.
pub fn build_graph(
    docs: &[ParsedDocument],
    calendar: &CustomCalendarConfig,
    at_date: Option<&str>,
    typed_only: bool,
    layout_iterations: usize,
) -> GraphSnapshot {
    let mut lookup: HashMap<String, String> = HashMap::new();
    for doc in docs {
        for key in entity_match_keys(doc) {
            if !key.is_empty() {
                lookup.insert(key, doc.id.clone());
            }
        }
    }

    let filter_coord = at_date.and_then(|d| calendar.parse_date(d));

    let mut nodes: Vec<GraphNode> = docs
        .iter()
        .enumerate()
        .map(|(i, d)| {
            // Deterministic golden-angle initial spiral placement.
            let angle = (i as f32) * 2.3999632;
            let radius = 40.0 * ((i + 1) as f32).sqrt();
            GraphNode {
                id: d.id.clone(),
                label: d.name.clone(),
                entity_type: d.entity_type.clone(),
                x: radius * angle.cos(),
                y: radius * angle.sin(),
                degree: 0,
            }
        })
        .collect();

    let id_to_idx: HashMap<String, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.clone(), i))
        .collect();

    let mut edges: Vec<GraphEdge> = Vec::new();

    for doc in docs {
        // Typed relations (with optional timeline span scrubber check)
        for rel in &doc.relations {
            if let Some(fc) = filter_coord {
                if let Some(span) = &rel.span {
                    if !span_includes(span, fc, calendar) {
                        continue;
                    }
                }
            }
            if let Some(target_id) = lookup.get(&rel.target.to_ascii_lowercase()) {
                if target_id != &doc.id {
                    edges.push(GraphEdge {
                        source: doc.id.clone(),
                        target: target_id.clone(),
                        kind: rel.kind.clone(),
                        typed: true,
                        span: rel.span.clone(),
                        note: rel.note.clone(),
                    });
                }
            }
        }

        // Standard Obsidian-style wikilink edges
        if !typed_only {
            for wl in &doc.wikilinks {
                if let Some(target_id) = lookup.get(&wl.target.to_ascii_lowercase()) {
                    if target_id != &doc.id
                        && !edges
                            .iter()
                            .any(|e| e.source == doc.id && &e.target == target_id)
                    {
                        edges.push(GraphEdge {
                            source: doc.id.clone(),
                            target: target_id.clone(),
                            kind: "mentions".into(),
                            typed: false,
                            span: None,
                            note: None,
                        });
                    }
                }
            }
        }
    }

    for edge in &edges {
        if let Some(&si) = id_to_idx.get(&edge.source) {
            nodes[si].degree += 1;
        }
        if let Some(&ti) = id_to_idx.get(&edge.target) {
            nodes[ti].degree += 1;
        }
    }

    // Fast Fruchterman-Reingold force-directed layout so Android Compose renders smoothly at 120fps.
    run_force_layout(&mut nodes, &edges, &id_to_idx, layout_iterations);

    GraphSnapshot { nodes, edges }
}

fn span_includes(
    span: &str,
    target: crate::chronology::CalendarCoord,
    calendar: &CustomCalendarConfig,
) -> bool {
    let Some((start_s, end_s)) = span.split_once("..") else {
        return true;
    };
    if !start_s.trim().is_empty() {
        if let Some(sc) = calendar.parse_date(start_s) {
            if target < sc {
                return false;
            }
        }
    }
    if !end_s.trim().is_empty() {
        if let Some(ec) = calendar.parse_date(end_s) {
            if target > ec {
                return false;
            }
        }
    }
    true
}

fn run_force_layout(
    nodes: &mut [GraphNode],
    edges: &[GraphEdge],
    id_to_idx: &HashMap<String, usize>,
    iterations: usize,
) {
    let n = nodes.len();
    if n < 2 || iterations == 0 {
        return;
    }

    let k = 120.0f32;
    let k2 = k * k;
    let mut disp_x = vec![0.0f32; n];
    let mut disp_y = vec![0.0f32; n];

    for iter in 0..iterations {
        disp_x.fill(0.0);
        disp_y.fill(0.0);

        // Repulsion
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = nodes[i].x - nodes[j].x;
                let dy = nodes[i].y - nodes[j].y;
                let dist = (dx * dx + dy * dy).sqrt().max(0.5);
                let force = k2 / dist;
                let fx = (dx / dist) * force;
                let fy = (dy / dist) * force;
                disp_x[i] += fx;
                disp_y[i] += fy;
                disp_x[j] -= fx;
                disp_y[j] -= fy;
            }
        }

        // Attraction along edges
        for e in edges {
            if let (Some(&u), Some(&v)) = (id_to_idx.get(&e.source), id_to_idx.get(&e.target)) {
                let dx = nodes[u].x - nodes[v].x;
                let dy = nodes[u].y - nodes[v].y;
                let dist = (dx * dx + dy * dy).sqrt().max(0.5);
                let weight = if e.typed { 1.4 } else { 0.8 };
                let force = weight * (dist * dist) / k;
                let fx = (dx / dist) * force;
                let fy = (dy / dist) * force;
                disp_x[u] -= fx;
                disp_y[u] -= fy;
                disp_x[v] += fx;
                disp_y[v] += fy;
            }
        }

        let temp = 45.0 * (1.0 - (iter as f32 / iterations as f32));
        for i in 0..n {
            let d = (disp_x[i] * disp_x[i] + disp_y[i] * disp_y[i]).sqrt().max(0.001);
            let step = d.min(temp);
            nodes[i].x += (disp_x[i] / d) * step;
            nodes[i].y += (disp_y[i] / d) * step;
        }
    }
}
