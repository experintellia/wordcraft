//! Fork guard (fa4b2efdf, d6c32582d): on touch screens every text field is a text zone
//! (`touch::text_zone`), so the web shell lays its input over it and a tap opens the on-screen
//! keyboard on iOS. Upstream keeps adding dialogs and fields; a field it adds without a zone
//! can't be typed into on an iPhone. This scans the UI crate's sources: each `TextEdit` must reach
//! `text_zone` within its statement (or the few lines after it, where the response is kept and
//! zoned once shown), or be listed below with the reason it needs none.

use std::path::Path;

/// `file:needle` pairs for text fields that need no zone of their own (with the reason).
const EXEMPT: &[(&str, &str)] = &[];

/// How many lines after a `TextEdit` its `text_zone` may come.
const REACH: usize = 14;

fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn every_text_field_is_a_text_zone() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    files.sort();
    let mut missing = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        let rel = f.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
        // Tests build fields of their own.
        let code = text.split("#[cfg(test)]").next().unwrap_or(&text);
        let lines: Vec<&str> = code.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") || !(line.contains("TextEdit::singleline(") || line.contains("TextEdit::multiline(")) {
                continue;
            }
            if EXEMPT.iter().any(|(file, needle)| *file == rel && line.contains(needle)) {
                continue;
            }
            // The statement may start a few lines up (`text_zone(` wrapping `ui.add(…)`).
            let from = i.saturating_sub(3);
            let to = (i + REACH).min(lines.len());
            if !lines[from..to].iter().any(|l| l.contains("text_zone(")) {
                missing.push(format!("{rel}:{}: {}", i + 1, trimmed));
            }
        }
    }
    assert!(missing.is_empty(), "text fields with no text zone (touch::text_zone), so a tap opens no keyboard on iOS:\n{}", missing.join("\n"));
}
