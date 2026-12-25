use codex_core::chronology::{build_lore_timeline, load_outline, run_continuity_linter};
use codex_core::compiler::{
    compile_to_epub, compile_to_fountain, compile_to_html, compile_to_markdown, CompileOptions,
};
use codex_core::graph::build_graph;
use codex_core::index::VaultIndex;
use codex_core::merge::semantic_merge_markdown;
use codex_core::vault::{atomic_write, load_vault_config};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        std::process::exit(1);
    }

    let result = match args[1].as_str() {
        "summary" => cmd_summary(args.get(2).map(String::as_str).unwrap_or(".")),
        "search" => {
            if args.len() < 4 {
                eprintln!("Usage: codex-cli search <vault> <query>");
                std::process::exit(1);
            }
            cmd_search(&args[2], &args[3..].join(" "))
        }
        "lint" => cmd_lint(args.get(2).map(String::as_str).unwrap_or(".")),
        "timeline" => cmd_timeline(args.get(2).map(String::as_str).unwrap_or(".")),
        "graph" => cmd_graph(&args[2..]),
        "compile" => cmd_compile(&args[2..]),
        "merge" => cmd_merge(&args[2..]),
        "bench" => cmd_bench(&args[2..]),
        _ => {
            print_usage();
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn print_usage() {
    println!(
        "codex-cli — Native Rust Engine CLI for Codex\n\
         Commands:\n\
         \x20 summary  <vault>                               Rebuild SQLite+FTS5 index & print stats\n\
         \x20 search   <vault> <query>                       Full-text FTS5 search with snippets\n\
         \x20 lint     <vault>                               Run automated Continuity Linter\n\
         \x20 timeline <vault>                               Display sorted In-World Lore Timeline\n\
         \x20 graph    <vault> [--at <date>] [--typed-only]  Compute relationship & knowledge graph\n\
         \x20 compile  <vault> --format <md|html|fountain|epub> --out <path>\n\
         \x20 merge    <base.md> <ours.md> <theirs.md>       Run 3-way semantic YAML+MD merge\n\
         \x20 bench    [--count 10000]                       Benchmark indexing & FTS5 search speed"
    );
}

fn cmd_summary(vault: &str) -> codex_core::Result<()> {
    let root = Path::new(vault);
    let t0 = Instant::now();
    let cfg = load_vault_config(root)?;
    let mut idx = VaultIndex::open(root)?;
    let indexed = idx.rebuild_all()?;
    let elapsed = t0.elapsed();
    let stats = idx.stats()?;

    println!("Vault: {} ({})", cfg.name, root.display());
    println!("Indexed {} Markdown files in {:.2} ms", indexed, elapsed.as_secs_f64() * 1000.0);
    println!("{}", serde_json::to_string_pretty(&stats)?);
    Ok(())
}

fn cmd_search(vault: &str, query: &str) -> codex_core::Result<()> {
    let root = Path::new(vault);
    let mut idx = VaultIndex::open(root)?;
    idx.rebuild_all()?;
    let t0 = Instant::now();
    let hits = idx.search(query, 20)?;
    let elapsed = t0.elapsed();
    println!("Query {:?} -> {} hit(s) in {:.2} ms:", query, hits.len(), elapsed.as_secs_f64() * 1000.0);
    for h in hits {
        println!(
            "  - [{}] {} ({}) :: {}",
            h.entity_type,
            h.name,
            h.rel_path,
            h.snippet.unwrap_or_default()
        );
    }
    Ok(())
}

fn cmd_lint(vault: &str) -> codex_core::Result<()> {
    let root = Path::new(vault);
    let cfg = load_vault_config(root)?;
    let mut idx = VaultIndex::open(root)?;
    idx.rebuild_all()?;
    let docs = idx.load_all_documents()?;
    let issues = run_continuity_linter(&docs, &cfg.calendar);
    if issues.is_empty() {
        println!("Continuity Linter: 0 issues found across {} documents.", docs.len());
    } else {
        println!("Continuity Linter: {} issue(s) found:", issues.len());
        for issue in issues {
            println!(
                "  [{:?}] {} ({}) — {}",
                issue.severity, issue.code, issue.entity_name, issue.message
            );
        }
    }
    Ok(())
}

fn cmd_timeline(vault: &str) -> codex_core::Result<()> {
    let root = Path::new(vault);
    let cfg = load_vault_config(root)?;
    let mut idx = VaultIndex::open(root)?;
    idx.rebuild_all()?;
    let docs = idx.load_all_documents()?;
    let entries = build_lore_timeline(&docs, &cfg.calendar);
    println!("In-World Lore Timeline ({}, {} entries):", cfg.calendar.name, entries.len());
    for e in entries {
        println!(
            "  {:14} | {:8} | {:16} | {}",
            e.raw_date, e.kind, e.track, e.title
        );
    }
    Ok(())
}

fn cmd_graph(args: &[String]) -> codex_core::Result<()> {
    let vault = args.first().map(String::as_str).unwrap_or(".");
    let mut at_date: Option<String> = None;
    let mut typed_only = false;
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--at" if i + 1 < args.len() => {
                at_date = Some(args[i + 1].clone());
                i += 2;
            }
            "--typed-only" => {
                typed_only = true;
                i += 1;
            }
            _ => i += 1,
        }
    }

    let root = Path::new(vault);
    let cfg = load_vault_config(root)?;
    let mut idx = VaultIndex::open(root)?;
    idx.rebuild_all()?;
    let docs = idx.load_all_documents()?;
    let snap = build_graph(&docs, &cfg.calendar, at_date.as_deref(), typed_only, 80);
    println!(
        "Graph Snapshot: {} nodes, {} edges (at_date={:?}, typed_only={})",
        snap.nodes.len(),
        snap.edges.len(),
        at_date,
        typed_only
    );
    for e in &snap.edges {
        println!(
            "  {} --[{} {}]--> {}",
            e.source,
            e.kind,
            e.span.as_deref().unwrap_or(""),
            e.target
        );
    }
    Ok(())
}

fn cmd_compile(args: &[String]) -> codex_core::Result<()> {
    let vault = args.first().map(String::as_str).unwrap_or(".");
    let mut format = "epub".to_string();
    let mut out_path = PathBuf::from("compiled.epub");
    let mut outline_rel = "Manuscript/book-1.outline.yaml".to_string();

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--format" if i + 1 < args.len() => {
                format = args[i + 1].to_ascii_lowercase();
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--outline" if i + 1 < args.len() => {
                outline_rel = args[i + 1].clone();
                i += 2;
            }
            _ => i += 1,
        }
    }

    let root = Path::new(vault);
    let mut idx = VaultIndex::open(root)?;
    idx.rebuild_all()?;
    let docs = idx.load_all_documents()?;
    let outline = load_outline(&root.join(&outline_rel))?;
    let opts = CompileOptions::default();

    match format.as_str() {
        "md" | "markdown" => {
            let md = compile_to_markdown(&outline, &docs, &opts);
            atomic_write(&out_path, md.as_bytes())?;
            println!("Compiled Markdown -> {} ({} bytes)", out_path.display(), md.len());
        }
        "html" => {
            let html = compile_to_html(&outline, &docs, &opts);
            atomic_write(&out_path, html.as_bytes())?;
            println!("Compiled Print HTML -> {} ({} bytes)", out_path.display(), html.len());
        }
        "fountain" => {
            let ftn = compile_to_fountain(&outline, &docs, &opts);
            atomic_write(&out_path, ftn.as_bytes())?;
            println!("Compiled Fountain -> {} ({} bytes)", out_path.display(), ftn.len());
        }
        "epub" => {
            let chapters = compile_to_epub(&outline, &docs, &opts, &out_path)?;
            let size = fs::metadata(&out_path)?.len();
            println!(
                "Compiled EPUB 3 ({} chapters, {} bytes) -> {}",
                chapters,
                size,
                out_path.display()
            );
        }
        other => {
            return Err(codex_core::CodexError::Parse(format!(
                "Unsupported compile format: {other}"
            )));
        }
    }
    Ok(())
}

fn cmd_merge(args: &[String]) -> codex_core::Result<()> {
    if args.len() < 3 {
        return Err(codex_core::CodexError::Parse(
            "Usage: codex-cli merge <base.md> <ours.md> <theirs.md>".into(),
        ));
    }
    let base = fs::read_to_string(&args[0])?;
    let ours = fs::read_to_string(&args[1])?;
    let theirs = fs::read_to_string(&args[2])?;
    let res = semantic_merge_markdown(&base, &ours, &theirs)?;
    println!("Clean merge: {} (conflicts: {})", res.clean, res.conflicts.len());
    println!("{}", res.merged_content);
    Ok(())
}

fn cmd_bench(args: &[String]) -> codex_core::Result<()> {
    let mut count = 2000usize;
    let mut i = 0usize;
    while i < args.len() {
        if args[i] == "--count" && i + 1 < args.len() {
            count = args[i + 1].parse().unwrap_or(2000);
            i += 2;
        } else {
            i += 1;
        }
    }

    let tmp_dir = env::temp_dir().join(format!("codex_bench_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    let chars_dir = tmp_dir.join("Entities").join("Characters");
    fs::create_dir_all(&chars_dir)?;

    let t_gen = Instant::now();
    for n in 0..count {
        let next = (n + 1) % count;
        let content = format!(
            "---\nid: char_{n}\ntype: character\nname: Character {n}\nstatus: alive\ntags: [bench, faction-{}]\nbirth_date: \"3A-{:03}-01-01\"\nrelations:\n  - target: \"[[Character {next}]]\"\n    kind: ally\n---\n\n# Character {n}\n\nChronicle entry referencing [[Character {next}]] and the Glass Citadel shard #{n}.\n- [ ] Review backstory for Character {n}\n",
            n % 12,
            300 + (n % 120)
        );
        fs::write(chars_dir.join(format!("char_{n}.md")), content)?;
    }
    let gen_ms = t_gen.elapsed().as_secs_f64() * 1000.0;

    let mut idx = VaultIndex::open(&tmp_dir)?;
    let t_idx = Instant::now();
    let indexed = idx.rebuild_all()?;
    let idx_ms = t_idx.elapsed().as_secs_f64() * 1000.0;

    let t_q = Instant::now();
    let queries = 50usize;
    let mut total_hits = 0usize;
    for q in 0..queries {
        let hits = idx.search(&format!("Character {}", q * 17 % count), 20)?;
        total_hits += hits.len();
    }
    let avg_q_ms = (t_q.elapsed().as_secs_f64() * 1000.0) / (queries as f64);

    println!("Benchmark ({indexed} synthetic Markdown entity files on native ARM64):");
    println!("  Generate files : {:.1} ms", gen_ms);
    println!("  Full index     : {:.1} ms ({:.0} docs/sec)", idx_ms, (indexed as f64) / (idx_ms / 1000.0));
    println!("  FTS5 search    : {:.2} ms avg over {queries} queries ({total_hits} hits)", avg_q_ms);

    let _ = fs::remove_dir_all(&tmp_dir);
    Ok(())
}
