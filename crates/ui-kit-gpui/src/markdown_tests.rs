use super::*;

fn span(text: &str, style: Style, link: Option<&str>) -> Span {
    Span {
        text: text.into(),
        style,
        link: link.map(String::from),
    }
}

fn plain(text: &str) -> Span {
    span(text, Style::default(), None)
}

fn text_of(inline: &Inline) -> String {
    inline.iter().map(|s| s.text.as_str()).collect()
}

#[test]
fn headings_carry_their_level() {
    // TEST_POINT: README headings must keep levels 1 to 6 so sizes can differ.
    let blocks = parse("# One\n\n### Three\n\n###### Six\n");
    let levels: Vec<(u8, String)> = blocks
        .iter()
        .map(|b| match b {
            Block::Heading { level, text } => (*level, text_of(text)),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        levels,
        vec![(1, "One".into()), (3, "Three".into()), (6, "Six".into())]
    );
}

#[test]
fn emphasis_code_strike_and_links_become_styled_spans() {
    // TEST_POINT: inline styles and link targets survive as span data.
    let blocks = parse("a **b** *c* `d` ~~e~~ [f](https://x.test/)");
    let Block::Paragraph(spans) = &blocks[0] else {
        panic!("{blocks:?}")
    };
    let bold = Style {
        bold: true,
        ..Style::default()
    };
    let italic = Style {
        italic: true,
        ..Style::default()
    };
    let code = Style {
        code: true,
        ..Style::default()
    };
    let strike = Style {
        strike: true,
        ..Style::default()
    };
    assert_eq!(
        spans,
        &vec![
            plain("a "),
            span("b", bold, None),
            plain(" "),
            span("c", italic, None),
            plain(" "),
            span("d", code, None),
            plain(" "),
            span("e", strike, None),
            plain(" "),
            span("f", Style::default(), Some("https://x.test/")),
        ]
    );
}

#[test]
fn nested_emphasis_combines_styles() {
    // TEST_POINT: bold inside italic is one span with both flags.
    let Block::Paragraph(spans) = &parse("*a **b***")[0] else {
        panic!()
    };
    assert!(
        spans
            .iter()
            .any(|s| s.text == "b" && s.style.bold && s.style.italic)
    );
}

#[test]
fn nested_and_ordered_lists_keep_structure() {
    // TEST_POINT: indentation becomes a child list, and an ordered list remembers its start number.
    let blocks = parse("- one\n  - inner\n- two\n\n3. x\n4. y\n");
    let Block::List { start: None, items } = &blocks[0] else {
        panic!("{blocks:?}")
    };
    assert_eq!(items.len(), 2);
    assert!(
        items[0]
            .blocks
            .iter()
            .any(|b| matches!(b, Block::List { items, .. } if items.len() == 1))
    );
    let Block::List {
        start: Some(3),
        items,
    } = &blocks[1]
    else {
        panic!("{blocks:?}")
    };
    assert_eq!(items.len(), 2);
}

#[test]
fn task_items_carry_their_checked_state_and_drop_the_marker() {
    // TEST_POINT: the checkbox state is data; the "[ ]" text must not show in the item.
    let blocks = parse("- [x] done\n- [ ] todo\n- plain\n");
    let Block::List { items, .. } = &blocks[0] else {
        panic!()
    };
    assert_eq!(
        items.iter().map(|i| i.task).collect::<Vec<_>>(),
        vec![Some(true), Some(false), None]
    );
    let Block::Paragraph(first) = &items[0].blocks[0] else {
        panic!("{:?}", items[0])
    };
    assert_eq!(text_of(first).trim(), "done");
}

#[test]
fn quotes_nest_blocks() {
    // TEST_POINT: a quote holds blocks, including a nested quote.
    let blocks = parse("> a\n>\n> > b\n");
    let Block::Quote(inner) = &blocks[0] else {
        panic!("{blocks:?}")
    };
    assert!(matches!(inner[0], Block::Paragraph(_)));
    assert!(matches!(inner[1], Block::Quote(_)));
}

#[test]
fn fenced_code_keeps_its_text_without_the_trailing_newline() {
    // TEST_POINT: code is verbatim, markdown inside it is not interpreted.
    let blocks = parse("```rust\nlet **x** = 1;\n  indented\n```\n\nafter\n");
    let code = Block::Code {
        text: "let **x** = 1;\n  indented".into(),
        language: Some("rust".into()),
    };
    assert_eq!(blocks[0], code);
    assert!(matches!(blocks[1], Block::Paragraph(_)));
}

#[test]
fn tables_parse_alignment_head_and_rows() {
    // TEST_POINT: column alignment, header cells and body rows are separate fields.
    let blocks = parse("| a | b | c |\n|:--|:-:|--:|\n| 1 | **2** | 3 |\n| 4 | 5 | 6 |\n");
    let Block::Table { align, head, rows } = &blocks[0] else {
        panic!("{blocks:?}")
    };
    assert_eq!(align, &vec![Align::Left, Align::Center, Align::Right]);
    assert_eq!(
        head.iter().map(text_of).collect::<Vec<_>>(),
        vec!["a", "b", "c"]
    );
    assert_eq!(rows.len(), 2);
    assert!(rows[0][1][0].style.bold);
    assert_eq!(
        rows[1].iter().map(text_of).collect::<Vec<_>>(),
        vec!["4", "5", "6"]
    );
}

#[test]
fn rules_and_empty_input() {
    // TEST_POINT: a thematic break is a block and empty text has no blocks.
    assert_eq!(
        parse("a\n\n---\n\nb"),
        vec![
            Block::Paragraph(vec![plain("a")]),
            Block::Rule,
            Block::Paragraph(vec![plain("b")]),
        ]
    );
    assert!(parse("").is_empty());
}
