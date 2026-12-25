use crate::chronology::ManuscriptOutline;
use crate::error::Result;
use crate::model::ParsedDocument;
use crate::parser::strip_internal_comments;
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompileFormat {
    Markdown,
    Html,
    Fountain,
    Epub,
}

#[derive(Debug, Clone)]
pub struct CompileOptions {
    pub exclude_statuses: Vec<String>,
    pub scene_separator: String,
    pub strip_wikilinks_to_display: bool,
}

impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            exclude_statuses: vec!["cut".into()],
            scene_separator: "* * *".into(),
            strip_wikilinks_to_display: true,
        }
    }
}

/// Compiles a manuscript outline into clean Markdown.
pub fn compile_to_markdown(
    outline: &ManuscriptOutline,
    docs: &[ParsedDocument],
    opts: &CompileOptions,
) -> String {
    let by_key = index_scenes(docs);
    let mut out = String::new();
    out.push_str(&format!("# {}\n", outline.title));
    if let Some(sub) = &outline.subtitle {
        out.push_str(&format!("*{}*\n", sub));
    }
    if !outline.author.is_empty() {
        out.push_str(&format!("\nBy {}\n", outline.author));
    }
    out.push('\n');

    for act in &outline.acts {
        out.push_str(&format!("## {}\n\n", act.title));
        for chapter in &act.chapters {
            out.push_str(&format!("### {}\n\n", chapter.title));
            let mut written_in_chapter = 0usize;
            for scene_ref in &chapter.scenes {
                if let Some(doc) = by_key.get(&scene_ref.to_ascii_lowercase()) {
                    if is_excluded(doc, opts) {
                        continue;
                    }
                    if written_in_chapter > 0 {
                        out.push_str(&format!("\n{}\n\n", opts.scene_separator));
                    }
                    out.push_str(&clean_scene_prose(&doc.body, opts));
                    out.push_str("\n\n");
                    written_in_chapter += 1;
                }
            }
        }
    }
    out
}

/// Compiles a manuscript outline into Fountain screenplay format.
pub fn compile_to_fountain(
    outline: &ManuscriptOutline,
    docs: &[ParsedDocument],
    opts: &CompileOptions,
) -> String {
    let by_key = index_scenes(docs);
    let mut out = format!("Title: {}\n", outline.title);
    if !outline.author.is_empty() {
        out.push_str(&format!("Author: {}\n", outline.author));
    }
    out.push_str("Draft date: Compiled by Codex\n\n");

    for act in &outline.acts {
        out.push_str(&format!("# {}\n\n", act.title.to_ascii_uppercase()));
        for chapter in &act.chapters {
            out.push_str(&format!("## {}\n\n", chapter.title));
            for scene_ref in &chapter.scenes {
                if let Some(doc) = by_key.get(&scene_ref.to_ascii_lowercase()) {
                    if is_excluded(doc, opts) {
                        continue;
                    }
                    out.push_str(&format!("INT. {} - DAY\n\n", doc.name.to_ascii_uppercase()));
                    out.push_str(&clean_scene_prose(&doc.body, opts));
                    out.push_str("\n\n");
                }
            }
        }
    }
    out
}

/// Compiles a manuscript outline into standalone print-ready HTML (convertible to PDF via Android PrintManager).
pub fn compile_to_html(
    outline: &ManuscriptOutline,
    docs: &[ParsedDocument],
    opts: &CompileOptions,
) -> String {
    let by_key = index_scenes(docs);
    let mut body = String::new();
    body.push_str(&format!(
        "<header class=\"title-page\"><h1>{}</h1>",
        escape_xml(&outline.title)
    ));
    if let Some(sub) = &outline.subtitle {
        body.push_str(&format!("<p class=\"subtitle\">{}</p>", escape_xml(sub)));
    }
    if !outline.author.is_empty() {
        body.push_str(&format!(
            "<p class=\"author\">by {}</p>",
            escape_xml(&outline.author)
        ));
    }
    body.push_str("</header>");

    for act in &outline.acts {
        body.push_str(&format!(
            "<section class=\"act\"><h2>{}</h2>",
            escape_xml(&act.title)
        ));
        for chapter in &act.chapters {
            body.push_str(&format!(
                "<article class=\"chapter\"><h3>{}</h3>",
                escape_xml(&chapter.title)
            ));
            let mut written = 0usize;
            for scene_ref in &chapter.scenes {
                if let Some(doc) = by_key.get(&scene_ref.to_ascii_lowercase()) {
                    if is_excluded(doc, opts) {
                        continue;
                    }
                    if written > 0 {
                        body.push_str(&format!(
                            "<p class=\"sep\">{}</p>",
                            escape_xml(&opts.scene_separator)
                        ));
                    }
                    body.push_str(&prose_to_xhtml_paragraphs(&clean_scene_prose(&doc.body, opts)));
                    written += 1;
                }
            }
            body.push_str("</article>");
        }
        body.push_str("</section>");
    }

    format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"/><title>{}</title><style>body{{font-family:Georgia,serif;max-width:38em;margin:2rem auto;line-height:1.7;color:#1c1b1f;padding:0 1.25rem;}}.title-page{{text-align:center;margin:4rem 0;}}.sep{{text-align:center;letter-spacing:0.4em;margin:1.5rem 0;}}h2,h3{{page-break-before:always;}}</style></head><body>{}</body></html>",
        escape_xml(&outline.title),
        body
    )
}

/// Compiles a manuscript outline directly into a valid offline **EPUB 3** archive.
pub fn compile_to_epub(
    outline: &ManuscriptOutline,
    docs: &[ParsedDocument],
    opts: &CompileOptions,
    output_path: &Path,
) -> Result<usize> {
    let by_key = index_scenes(docs);
    let file = File::create(output_path)?;
    let mut zip = ZipWriter::new(file);

    // 1. mimetype MUST be the first entry, stored uncompressed per EPUB 3 spec.
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("mimetype", stored)?;
    zip.write_all(b"application/epub+zip")?;

    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    // 2. META-INF/container.xml
    zip.start_file("META-INF/container.xml", deflated)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )?;

    // 3. Chapter XHTML files
    let mut chapters_meta: Vec<(String, String, String)> = Vec::new();
    let mut chapter_num = 0usize;

    for act in &outline.acts {
        for chapter in &act.chapters {
            chapter_num += 1;
            let id = format!("ch{:03}", chapter_num);
            let href = format!("{id}.xhtml");

            let mut xhtml_body = format!("<h1>{}</h1>\n", escape_xml(&chapter.title));
            let mut written = 0usize;
            for scene_ref in &chapter.scenes {
                if let Some(doc) = by_key.get(&scene_ref.to_ascii_lowercase()) {
                    if is_excluded(doc, opts) {
                        continue;
                    }
                    if written > 0 {
                        xhtml_body.push_str(&format!(
                            "<p class=\"sep\">{}</p>\n",
                            escape_xml(&opts.scene_separator)
                        ));
                    }
                    xhtml_body
                        .push_str(&prose_to_xhtml_paragraphs(&clean_scene_prose(&doc.body, opts)));
                    written += 1;
                }
            }

            let xhtml = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" lang="en">
<head><title>{}</title><link rel="stylesheet" type="text/css" href="style.css"/></head>
<body>{}</body>
</html>"#,
                escape_xml(&chapter.title),
                xhtml_body
            );

            zip.start_file(format!("OEBPS/{href}"), deflated)?;
            zip.write_all(xhtml.as_bytes())?;
            chapters_meta.push((id, href, chapter.title.clone()));
        }
    }

    // 4. CSS
    zip.start_file("OEBPS/style.css", deflated)?;
    zip.write_all(
        b"body{font-family:serif;line-height:1.6;}h1{text-align:center;margin-bottom:1.5em;}p{text-indent:1.2em;margin:0 0 0.6em 0;}.sep{text-align:center;text-indent:0;margin:1.2em 0;}",
    )?;

    // 5. Navigation Document (nav.xhtml)
    let mut nav_items = String::new();
    for (_, href, title) in &chapters_meta {
        nav_items.push_str(&format!(
            "<li><a href=\"{href}\">{}</a></li>\n",
            escape_xml(title)
        ));
    }
    let nav_xhtml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" lang="en">
<head><title>Table of Contents</title></head>
<body><nav epub:type="toc"><h1>Contents</h1><ol>{nav_items}</ol></nav></body>
</html>"#
    );
    zip.start_file("OEBPS/nav.xhtml", deflated)?;
    zip.write_all(nav_xhtml.as_bytes())?;

    // 6. Package OPF
    let mut manifest_items = String::from(
        "<item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n<item id=\"css\" href=\"style.css\" media-type=\"text/css\"/>\n",
    );
    let mut spine_items = String::new();
    for (id, href, _) in &chapters_meta {
        manifest_items.push_str(&format!(
            "<item id=\"{id}\" href=\"{href}\" media-type=\"application/xhtml+xml\"/>\n"
        ));
        spine_items.push_str(&format!("<itemref idref=\"{id}\"/>\n"));
    }

    let opf = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="bookid">urn:codex:book</dc:identifier>
    <dc:title>{}</dc:title>
    <dc:creator>{}</dc:creator>
    <dc:language>en</dc:language>
  </metadata>
  <manifest>{manifest_items}</manifest>
  <spine>{spine_items}</spine>
</package>"#,
        escape_xml(&outline.title),
        escape_xml(if outline.author.is_empty() {
            "Unknown Author"
        } else {
            &outline.author
        })
    );
    zip.start_file("OEBPS/content.opf", deflated)?;
    zip.write_all(opf.as_bytes())?;

    zip.finish()?;
    Ok(chapters_meta.len())
}

fn index_scenes(docs: &[ParsedDocument]) -> HashMap<String, &ParsedDocument> {
    let mut map = HashMap::new();
    for doc in docs {
        map.insert(doc.id.to_ascii_lowercase(), doc);
        map.insert(doc.name.to_ascii_lowercase(), doc);
        if let Some(stem) = Path::new(&doc.rel_path)
            .file_stem()
            .and_then(|s| s.to_str())
        {
            map.insert(stem.to_ascii_lowercase(), doc);
        }
    }
    map
}

fn is_excluded(doc: &ParsedDocument, opts: &CompileOptions) -> bool {
    if let Some(st) = &doc.status {
        opts.exclude_statuses
            .iter()
            .any(|ex| ex.eq_ignore_ascii_case(st))
    } else {
        false
    }
}

fn clean_scene_prose(body: &str, opts: &CompileOptions) -> String {
    let no_comments = strip_internal_comments(body);
    let mut lines = Vec::new();
    for line in no_comments.lines() {
        let trimmed = line.trim_start();
        // Strip internal writer callouts (`> [!note]` / `> [!todo]`) and top H1 scene headers
        if trimmed.starts_with("> [!") || trimmed.starts_with("# ") {
            continue;
        }
        let processed = if opts.strip_wikilinks_to_display {
            flatten_wikilinks(line)
        } else {
            line.to_string()
        };
        lines.push(processed);
    }
    lines.join("\n").trim().to_string()
}

fn flatten_wikilinks(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(start) = rest.find("[[") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some(end) = after.find("]]") {
            let inner = &after[..end];
            let display = match inner.split_once('|') {
                Some((_, alias)) => alias.trim(),
                None => inner.split('#').next().unwrap_or(inner).trim(),
            };
            out.push_str(display);
            rest = &after[end + 2..];
        } else {
            out.push_str("[[");
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

fn prose_to_xhtml_paragraphs(prose: &str) -> String {
    let mut out = String::new();
    for para in prose.split("\n\n") {
        let trimmed = para.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("## ") {
            out.push_str(&format!("<h2>{}</h2>\n", escape_xml(h.trim())));
        } else {
            out.push_str(&format!("<p>{}</p>\n", escape_xml(trimmed)));
        }
    }
    out
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
