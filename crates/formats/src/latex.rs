//! LaTeX (`.tex`) import and export via `craft-latex`.

use wordcraft_doc::{Document, SectionProps};

pub use craft_latex::{escape_text, latex_to_linear, linear_to_latex};

use crate::{from_shared, to_shared};

pub fn import(bytes: &[u8]) -> Result<Document, String> {
    from_shared(craft_latex::import(bytes))
}

pub fn import_on(bytes: &[u8], page: &SectionProps) -> Result<Document, String> {
    let mut d = import(bytes)?;
    d.last_section = page.clone();
    Ok(d)
}

pub fn parse(text: &str) -> craft_flow::Flow {
    craft_latex::parse(text)
}

pub fn export(doc: &Document) -> Result<String, String> {
    let tex = craft_latex::export(&to_shared(doc)?);
    // craft-latex's first line links the original app's website; a file this fork writes names the fork.
    Ok(match tex.split_once('\n') {
        Some((first, rest)) if first.starts_with("% Written by ") => {
            format!("% Written by WordCraft (https://github.com/experintellia/wordcraft).\n{rest}")
        }
        _ => tex,
    })
}
