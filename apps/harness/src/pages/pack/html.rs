use std::cell::RefCell;

use lol_html::html_content::{ContentType, Element, TextChunk};
use lol_html::{RewriteStrSettings, element, rewrite_str, text};

use super::find::{Kind, local};
use super::{GIVEN_UP, Packer};

const NO_SOUND: &str = "a page cannot play video or sound";
const LONGEST_ENTITY: usize = 32;

pub fn decoded(value: &str) -> String {
    let mut plain = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(at) = rest.find('&') {
        plain.push_str(&rest[..at]);
        rest = &rest[at..];
        let mut near = rest.bytes().take(LONGEST_ENTITY);
        let known = near.position(|byte| byte == b';').and_then(|end| {
            let letter = entity(&rest[1..end])?;
            Some((letter, end + 1))
        });
        let (letter, length) = known.unwrap_or(('&', 1));
        plain.push(letter);
        rest = &rest[length..];
    }
    plain.push_str(rest);
    plain
}

fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => return Some('&'),
        "quot" => return Some('"'),
        "apos" => return Some('\''),
        "lt" => return Some('<'),
        "gt" => return Some('>'),
        _ => {}
    }
    let number = name.strip_prefix('#')?;
    let number = match number.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => number.parse().ok()?,
    };
    char::from_u32(number)
}

fn escaped(value: &str) -> String {
    value.replace('&', "&amp;").replace('"', "&quot;")
}

impl Packer<'_> {
    fn attribute(&mut self, element: &mut Element, name: &str, kind: Kind) {
        let Some(value) = element.get_attribute(name) else {
            return;
        };
        let base = self.base.clone();
        if let Some(new) = self.linked(&decoded(&value), &base, kind, 0) {
            let _ = element.set_attribute(name, &escaped(&new));
        }
    }

    fn set_of_pictures(&mut self, element: &mut Element) {
        let Some(value) = element.get_attribute("srcset") else {
            return;
        };
        let value = decoded(&value);
        if value.contains("data:") {
            return;
        }
        let base = self.base.clone();
        let sources = value.split(',').map(str::trim).filter(|s| !s.is_empty());
        let packed: Vec<String> = sources
            .map(|source| {
                let (named, size) = source.split_once(' ').unwrap_or((source, ""));
                let new = self.linked(named, &base, Kind::Picture, 0);
                format!("{} {size}", new.as_deref().unwrap_or(named))
            })
            .collect();
        let _ = element.set_attribute("srcset", &escaped(&packed.join(", ")));
    }

    fn style_attribute(&mut self, element: &mut Element) {
        let value = element.get_attribute("style").map(|value| decoded(&value));
        if let Some(value) = value.filter(|value| value.to_ascii_lowercase().contains("url(")) {
            let base = self.base.clone();
            let packed = self.css(&value, &base, 0);
            let _ = element.set_attribute("style", &escaped(&packed));
        }
    }

    fn link(&mut self, element: &mut Element) {
        let rel = element.get_attribute("rel").unwrap_or_default();
        let rel = rel.to_ascii_lowercase();
        if rel.split_whitespace().any(|word| word == "stylesheet") {
            self.attribute(element, "href", Kind::Style);
        }
    }

    fn silent(&mut self, element: &Element) {
        let named = element.get_attribute("src").map(|value| decoded(&value));
        if let Some(named) = named.filter(|named| local(named).is_some()) {
            self.left_out(&named, NO_SOUND);
        }
    }
}

fn style_text(packer: &RefCell<&mut Packer>, written: &RefCell<String>, chunk: &mut TextChunk) {
    written.borrow_mut().push_str(chunk.as_str());
    if !chunk.last_in_text_node() {
        chunk.remove();
        return;
    }
    let css = std::mem::take(&mut *written.borrow_mut());
    let mut packer = packer.borrow_mut();
    let base = packer.base.clone();
    chunk.replace(&packer.css(&css, &base, 0), ContentType::Html);
}

pub fn packed(html: &str, packer: &mut Packer) -> Result<String, String> {
    let packer = RefCell::new(packer);
    let written = RefCell::new(String::new());
    let settings = RewriteStrSettings::new()
        .append_element_content_handler(element!("*", |_| {
            let has_given_up = packer.borrow().has_given_up();
            if has_given_up {
                return Err(GIVEN_UP.into());
            }
            Ok(())
        }))
        .append_element_content_handler(element!(
            "img, picture source, input[type=image]",
            |found| {
                packer.borrow_mut().attribute(found, "src", Kind::Picture);
                packer.borrow_mut().set_of_pictures(found);
                Ok(())
            }
        ))
        .append_element_content_handler(element!("image, feImage", |found| {
            packer.borrow_mut().attribute(found, "href", Kind::Picture);
            let mut packer = packer.borrow_mut();
            packer.attribute(found, "xlink:href", Kind::Picture);
            Ok(())
        }))
        .append_element_content_handler(element!("script[src]", |found| {
            packer.borrow_mut().attribute(found, "src", Kind::Script);
            Ok(())
        }))
        .append_element_content_handler(element!("link[href]", |found| {
            packer.borrow_mut().link(found);
            Ok(())
        }))
        .append_element_content_handler(element!(
            "video, audio, video source, audio source",
            |found| {
                packer.borrow_mut().silent(found);
                Ok(())
            }
        ))
        .append_element_content_handler(element!("[style]", |found| {
            packer.borrow_mut().style_attribute(found);
            Ok(())
        }))
        .append_element_content_handler(text!("style", |chunk| {
            style_text(&packer, &written, chunk);
            Ok(())
        }));
    rewrite_str(html, settings).map_err(|e| e.to_string())
}
