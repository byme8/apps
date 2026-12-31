use tree_sitter::Node;

use super::language::{self, Item, Role};
use super::symbol::Kind;

pub fn is_comment(node: Node) -> bool {
    matches!(node.kind(), "line_comment" | "block_comment")
}

pub fn role<'tree>(node: Node<'tree>, source: &str, in_type: bool) -> Role<'tree> {
    if is_comment(node) {
        let text = &source[node.byte_range()];
        if text.starts_with("//!") || text.starts_with("/*!") {
            return Role::Other;
        }
        return Role::Lead {
            bound: is_doc(text),
        };
    }
    match node.kind() {
        "attribute_item" => Role::Lead { bound: true },
        "use_declaration" | "extern_crate_declaration" => Role::Import,
        _ => item(node, source, in_type).map_or(Role::Other, Role::Item),
    }
}

fn is_doc(text: &str) -> bool {
    (text.starts_with("///") && !text.starts_with("////"))
        || (text.starts_with("/**") && !text.starts_with("/***") && text != "/**/")
}

fn item<'tree>(node: Node<'tree>, source: &str, in_type: bool) -> Option<Item<'tree>> {
    let kind = match node.kind() {
        "function_item" | "function_signature_item" if in_type => Kind::Method,
        "function_item" | "function_signature_item" => Kind::Function,
        "struct_item" => Kind::Struct,
        "enum_item" => Kind::Enum,
        "union_item" => Kind::Union,
        "trait_item" => Kind::Trait,
        "mod_item" => Kind::Mod,
        "const_item" => Kind::Const,
        "static_item" => Kind::Static,
        "type_item" | "associated_type" => Kind::Type,
        "macro_definition" => Kind::Macro,
        "impl_item" => return implementation(node, source),
        _ => return None,
    };
    let name = one_line(node.child_by_field_name("name")?, source);
    let body = match kind {
        Kind::Trait | Kind::Mod => node.child_by_field_name("body"),
        _ => None,
    };
    Some(Item {
        kind,
        scope: name.clone(),
        name,
        head: node.start_byte(),
        body,
    })
}

fn implementation<'tree>(node: Node<'tree>, source: &str) -> Option<Item<'tree>> {
    let whole = node.child_by_field_name("type")?;
    let base = match whole.kind() {
        "generic_type" => whole.child_by_field_name("type").unwrap_or(whole),
        _ => whole,
    };
    let target = one_line(base, source);
    let (name, scope) = match node.child_by_field_name("trait") {
        Some(of) => {
            let mut cursor = node.walk();
            let refused = node.children(&mut cursor).any(|child| child.kind() == "!");
            let not = if refused { "!" } else { "" };
            let name = format!("<{not}{} for {target}>", one_line(of, source));
            (name.clone(), name)
        }
        None => (format!("impl {target}"), target),
    };
    Some(Item {
        kind: Kind::Impl,
        name,
        scope,
        head: node.start_byte(),
        body: node.child_by_field_name("body"),
    })
}

fn one_line(node: Node, source: &str) -> String {
    language::one_line(&source[node.byte_range()])
}
