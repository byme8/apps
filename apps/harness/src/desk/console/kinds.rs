use crate::link::beside::console::{FormField, Kind, KindForm};

const THOUGHT: &str = "The heights are measured once. When the width changes, they are too old.";
const FILE: &str = "src/list.ts";
const NEW_FILE: &str = "src/measure.ts";
const BEFORE: &str = "export function resize(width: number) {\n  view.width = width;\n}";
const AFTER: &str =
    "export function resize(width: number) {\n  view.width = width;\n  measureRows();\n}";
const CREATED: &str = "export function measureRows() {\n  return rows.map((row) => row.height);\n}";
const CHART: &str = include_str!("../../../server/src/providers/fake/scenarios/pages/chart.html");
const BLOCKED: &str =
    include_str!("../../../server/src/providers/fake/scenarios/pages/blocked.html");
const CHART_TITLE: &str = "Build time in December";
const PAGE_FILE: &str = "chart";
const COLOUR: &str = "color(\"--chart-1\")";
const OTHER_COLOUR: &str = "color(\"--success\")";

const ALL: [Kind; 14] = [
    Kind::Think,
    Kind::Read,
    Kind::Edit,
    Kind::Create,
    Kind::Command,
    Kind::Search,
    Kind::Fetch,
    Kind::Other,
    Kind::Question,
    Kind::Plan,
    Kind::Page,
    Kind::BlockedPage,
    Kind::PageFile,
    Kind::ChangeSource,
];

type Text = (&'static str, &'static str);

fn label(kind: Kind) -> &'static str {
    match kind {
        Kind::Think => "Think",
        Kind::Read => "Read",
        Kind::Edit => "Edit",
        Kind::Create => "Create",
        Kind::Command => "Command",
        Kind::Search => "Search",
        Kind::Fetch => "Fetch",
        Kind::Other => "Other tool",
        Kind::Question => "Question",
        Kind::Plan => "Plan",
        Kind::Page => "Page",
        Kind::BlockedPage => "Blocked page",
        Kind::PageFile => "Page from a file",
        Kind::ChangeSource => "Change its source",
    }
}

fn texts(kind: Kind) -> &'static [Text] {
    match kind {
        Kind::Think => &[("Thought", THOUGHT)],
        Kind::Read => &[("File", FILE), ("What the file says", BEFORE)],
        Kind::Edit => &[
            ("File", FILE),
            ("Text before", BEFORE),
            ("Text after", AFTER),
        ],
        Kind::Create => &[("File", NEW_FILE), ("Text", CREATED)],
        Kind::Command => &[
            ("Command", "bun test"),
            ("Description", "Run the tests"),
            ("Output", "12 pass\n0 fail\nRan 12 tests in 84 ms."),
        ],
        Kind::Search => &[
            ("Search for", "measureRows"),
            ("What was found", "src/list.ts:3\nsrc/measure.ts:1"),
        ],
        Kind::Fetch => &[
            ("Address", "https://example.com/docs/lists"),
            ("What the page says", "# Lists\nEach row is measured once."),
        ],
        Kind::Other => &[
            ("Name", "Check the calendar"),
            ("What it is given", "{\n  \"day\": \"Monday\"\n}"),
            ("Output", "Monday\nNothing is planned."),
        ],
        Kind::Question | Kind::Plan => &[],
        Kind::Page => &[("Title", CHART_TITLE), ("Page", CHART)],
        Kind::BlockedPage => &[("Title", "Too much"), ("Page", BLOCKED)],
        Kind::PageFile => &[("Title", CHART_TITLE), ("File", PAGE_FILE), ("Page", CHART)],
        Kind::ChangeSource => &[("File", PAGE_FILE), ("Page", CHART)],
    }
}

pub fn label_of(kind: Kind, at: usize) -> &'static str {
    texts(kind).get(at).map_or("", |(label, _)| label)
}

fn field(kind: Kind, &(label, text): &Text) -> FormField {
    let text = match kind {
        Kind::ChangeSource => text.replace(COLOUR, OTHER_COLOUR),
        _ => text.to_string(),
    };
    FormField {
        label: label.to_string(),
        is_long: label == "Thought" || text.contains('\n'),
        text,
    }
}

fn form(kind: Kind) -> KindForm {
    let asks = match kind {
        Kind::Edit | Kind::Create | Kind::Command => Some(true),
        Kind::Read | Kind::Search | Kind::Fetch | Kind::Other => Some(false),
        Kind::Think
        | Kind::Question
        | Kind::Plan
        | Kind::Page
        | Kind::BlockedPage
        | Kind::PageFile
        | Kind::ChangeSource => None,
    };
    KindForm {
        kind,
        label: label(kind).to_string(),
        fields: texts(kind).iter().map(|text| field(kind, text)).collect(),
        asks,
        has_finish: asks.is_some(),
    }
}

pub fn all() -> Vec<KindForm> {
    ALL.into_iter().map(form).collect()
}
