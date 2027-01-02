use std::cell::RefCell;
use std::path::Path;

use lol_html::html_content::TextType;
use lol_html::{RewriteStrSettings, doc_text, element, rewrite_str};

use super::html::decoded;

const BREAKS: &str = "p, div, li, h1, h2, h3, h4, h5, h6, br, tr, td, th, section, article, header, footer, pre, blockquote, dt, dd, option, button, label";
const SPACE: &str = "&nbsp;";

pub fn words_in(page: &Path) -> Result<String, String> {
    let html = std::fs::read(page).map_err(|error| error.to_string())?;
    words(&String::from_utf8_lossy(&html))
}

fn words(html: &str) -> Result<String, String> {
    let found = RefCell::new(String::new());
    let settings = RewriteStrSettings::new()
        .append_element_content_handler(element!(BREAKS, |_| {
            found.borrow_mut().push('\n');
            Ok(())
        }))
        .append_document_content_handler(doc_text!(|chunk| {
            if chunk.text_type() == TextType::Data {
                found.borrow_mut().push_str(chunk.as_str());
            }
            Ok(())
        }));
    rewrite_str(html, settings).map_err(|error| error.to_string())?;
    let found = decoded(&found.into_inner().replace(SPACE, " "));
    let lines = found
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "));
    let lines: Vec<String> = lines.filter(|line| !line.is_empty()).collect();
    Ok(lines.join("\n"))
}
