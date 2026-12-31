use tree_sitter::Node;

use super::address;
use super::language::{Item, Role, one_line};
use super::symbol::Kind;

const TEXT_MAX: usize = 100;

pub fn role<'tree>(node: Node<'tree>, source: &str) -> Role<'tree> {
    match node.kind() {
        "comment" => Role::Lead {
            bound: source[node.byte_range()].starts_with("/**"),
        },
        "decorator" => Role::Lead { bound: true },
        "import_statement" | "import_alias" => Role::Import,
        _ => item(node, source).map_or(Role::Other, Role::Item),
    }
}

fn item<'tree>(node: Node<'tree>, source: &str) -> Option<Item<'tree>> {
    let (kind, name, body) = member(node, source).or_else(|| statement(node, source))?;
    Some(Item {
        kind,
        scope: name.clone(),
        name,
        head: head(node),
        body,
    })
}

type Found<'tree> = (Kind, String, Option<Node<'tree>>);

fn member<'tree>(node: Node<'tree>, source: &str) -> Option<Found<'tree>> {
    let is_method = match node.kind() {
        "method_definition" | "method_signature" | "abstract_method_signature" => true,
        "public_field_definition" => node.child_by_field_name("value").is_some_and(is_function),
        _ => false,
    };
    let name = node.child_by_field_name("name").filter(|_| is_method)?;
    Some((Kind::Method, text_of(name, source), None))
}

fn statement<'tree>(node: Node<'tree>, source: &str) -> Option<Found<'tree>> {
    match node.kind() {
        "export_statement" => match node.child_by_field_name("declaration") {
            Some(declaration) => statement(declaration, source),
            None => Some(default(node.child_by_field_name("value")?, source)),
        },
        "ambient_declaration" => {
            let inner = first_named(node)?;
            match inner.kind() {
                "statement_block" => Some((Kind::Namespace, "global".into(), Some(inner))),
                _ => statement(inner, source),
            }
        }
        "expression_statement" | "await_expression" => statement(first_named(node)?, source),
        "lexical_declaration" | "variable_declaration" => variables(node, source),
        "call_expression" => call(node, source),
        _ => declaration(node, source),
    }
}

fn declaration<'tree>(node: Node<'tree>, source: &str) -> Option<Found<'tree>> {
    let kind = match node.kind() {
        "function_declaration" | "generator_function_declaration" | "function_signature" => {
            Kind::Function
        }
        "class_declaration" | "abstract_class_declaration" => Kind::Class,
        "interface_declaration" => Kind::Interface,
        "type_alias_declaration" => Kind::Type,
        "enum_declaration" => Kind::Enum,
        "internal_module" | "module" => Kind::Namespace,
        _ => return None,
    };
    let name = text_of(node.child_by_field_name("name")?, source);
    let body = match kind {
        Kind::Class | Kind::Namespace => node.child_by_field_name("body"),
        _ => None,
    };
    Some((kind, name, body))
}

fn default<'tree>(value: Node<'tree>, source: &str) -> Found<'tree> {
    let name = match value.kind() {
        "class" | "function_expression" | "generator_function" => value.child_by_field_name("name"),
        _ => None,
    };
    let name = name.map_or_else(|| "default".into(), |name| text_of(name, source));
    let (kind, body) = of_value(value).unwrap_or((Kind::Const, None));
    (kind, name, body)
}

fn variables<'tree>(node: Node<'tree>, source: &str) -> Option<Found<'tree>> {
    let mut declared = named(node);
    declared.retain(|child| child.kind() == "variable_declarator");
    let mut names = Vec::new();
    for one in &declared {
        bound(one.child_by_field_name("name")?, source, &mut names);
    }
    if names.is_empty() {
        return None;
    }
    let is_const = node
        .child_by_field_name("kind")
        .is_some_and(|kind| kind.kind() == "const");
    let value = match declared[..] {
        [one] if is_const => one.child_by_field_name("value").and_then(of_value),
        _ => None,
    };
    let plain = if is_const {
        Kind::Const
    } else {
        Kind::Variable
    };
    let (kind, body) = value.unwrap_or((plain, None));
    Some((kind, names.join(","), body))
}

fn bound<'s>(node: Node, source: &'s str, names: &mut Vec<&'s str>) {
    let inner = match node.kind() {
        "identifier" | "shorthand_property_identifier_pattern" => {
            names.push(&source[node.byte_range()]);
            return;
        }
        "pair_pattern" => node.child_by_field_name("value"),
        "object_assignment_pattern" | "assignment_pattern" => node.child_by_field_name("left"),
        _ => {
            for child in named(node) {
                bound(child, source, names);
            }
            return;
        }
    };
    if let Some(inner) = inner {
        bound(inner, source, names);
    }
}

fn of_value(value: Node) -> Option<(Kind, Option<Node>)> {
    if value.kind() == "class" {
        return Some((Kind::Class, value.child_by_field_name("body")));
    }
    is_function(value).then_some((Kind::Function, None))
}

fn call<'tree>(node: Node<'tree>, source: &str) -> Option<Found<'tree>> {
    let arguments = node
        .child_by_field_name("arguments")
        .filter(|arguments| arguments.kind() == "arguments")?;
    let first = first_named(arguments)?;
    if !matches!(first.kind(), "string" | "template_string") {
        return None;
    }
    let name = text_of(first, source);
    if name.is_empty() {
        return None;
    }
    let body = node
        .child_by_field_name("function")
        .filter(|callee| groups(*callee, source))
        .and_then(|_| {
            let mut given = named(arguments);
            given.retain(|one| is_function(*one));
            given.pop()?.child_by_field_name("body")
        })
        .filter(|body| body.kind() == "statement_block");
    Some((Kind::Call, name, body))
}

fn groups(callee: Node, source: &str) -> bool {
    let part = |field| {
        callee
            .child_by_field_name(field)
            .is_some_and(|node| groups(node, source))
    };
    match callee.kind() {
        "identifier" | "property_identifier" => {
            matches!(&source[callee.byte_range()], "describe" | "suite")
        }
        "member_expression" => part("object") || part("property"),
        "call_expression" => part("function"),
        _ => false,
    }
}

fn is_function(node: Node) -> bool {
    matches!(
        node.kind(),
        "arrow_function" | "function_expression" | "generator_function"
    )
}

fn text_of(node: Node, source: &str) -> String {
    let text = &source[node.byte_range()];
    if !matches!(node.kind(), "string" | "template_string") {
        return one_line(text);
    }
    let inside = text
        .get(1..text.len().saturating_sub(1))
        .unwrap_or_default();
    let line = one_line(inside);
    let mut name: String = line.chars().take(TEXT_MAX).collect();
    name.truncate(name.trim_end().len());
    if name.len() < line.len() || address::ends_marked(&name) {
        name.push('…');
    }
    name
}

fn head(node: Node) -> usize {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find(|child| !matches!(child.kind(), "decorator" | "comment"))
        .map_or(node.start_byte(), |child| child.start_byte())
}

fn first_named(node: Node) -> Option<Node> {
    named(node).into_iter().next()
}

fn named(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|child| child.kind() != "comment")
        .collect()
}
