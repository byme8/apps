use std::path::Path;

use crate::flow::built_in::every_kind;
use crate::flow::file::{self, Content};
use crate::flow::params::BAND;
use crate::flow::{Filter, Kind, voice};
use crate::test_folder::Folder;
use crate::ui_filter_param::Param;

fn written(folder: &Folder, filters: &[Filter]) -> String {
    let path = folder.file("flow.yaml");
    file::write(&path, "My voice", filters).unwrap();
    std::fs::read_to_string(&path).unwrap()
}

fn parsed(text: &str) -> Result<Content, String> {
    file::parse(text, Path::new("flow.yaml"))
}

fn every_filter() -> Vec<Filter> {
    every_kind().map(Filter::from).to_vec()
}

// TEST_POINT: what Record saves must load as the same flow, or saving silently changes the sound.
#[test]
fn a_written_flow_reads_back_equal() {
    let folder = Folder::new("round-trip");
    let mut off = every_filter();
    off[1].enabled = false;
    for filters in [voice(), every_filter(), off, Vec::new()] {
        let content = parsed(&written(&folder, &filters)).unwrap();
        assert_eq!(content.name, "My voice");
        assert_eq!(content.filters, filters);
    }
}

// TEST_POINT: a hand or LLM edit that is wrong must be answered with the place and the problem (R12).
#[test]
fn wrong_files_name_what_is_wrong() {
    let one = |filter: &str| format!("version: 1\nfilters:\n  - {filter}\n");
    let cases: &[(String, &[&str])] = &[
        (
            one("type: reverb"),
            &["filters[0]", "unknown type \"reverb\""],
        ),
        (
            one("{ type: gain, loud: 1 }"),
            &["filters[0] (gain)", "unknown parameter \"loud\""],
        ),
        (
            one("{ type: gain, gain_db: up }"),
            &["gain_db must be a number", "\"up\""],
        ),
        (
            one("{ type: compressor, ratio: 50 }"),
            &["filters[0] (compressor): ratio must be 1 to 20, got 50"],
        ),
        ("filters: []\n".into(), &["version is missing"]),
        (
            "version: 2\nfilters: []\n".into(),
            &["version must be 1, got 2"],
        ),
        ("version: 1\nfilters: [\n  - x\n".into(), &["line "]),
        (
            one("{ type: eq, bands: [ { shape: peak } ] }"),
            &["bands[0]", "frequency_hz is missing"],
        ),
        (one("{ type: eq }"), &["(eq)", "bands is missing"]),
        (
            one("{ type: de_esser, from_hz: 5000, to_hz: 5050 }"),
            &["to_hz must be at least 100 Hz above from_hz"],
        ),
    ];
    for (text, wanted) in cases {
        let reason = parsed(text).expect_err(text);
        for wanted in *wanted {
            assert!(reason.contains(wanted), "{text:?} gave {reason:?}");
        }
    }
}

// TEST_POINT: the comment is the only documentation an LLM gets when it edits a flow file (D15).
#[test]
fn the_comment_names_every_type_and_parameter() {
    let folder = Folder::new("comment");
    let text = written(&folder, &[]);
    let comment: String = text.lines().filter(|l| l.starts_with('#')).collect();
    let mut names = vec!["bands".to_owned(), "shape".to_owned()];
    for kind in every_kind() {
        names.push(kind.type_name().into());
        names.extend(kind.numbers().iter().map(|n| n.name.to_owned()));
        names.extend(kind.choices().iter().map(|c| c.name.to_owned()));
    }
    names.extend(BAND.iter().map(|n| n.name.to_owned()));
    for name in names {
        assert!(comment.contains(&format!("{name}:")), "{name}");
    }
}

// TEST_POINT: a short file must mean the documented defaults, and noise reduction must not default to the harsh 24 dB.
#[test]
fn left_out_parameters_take_their_defaults() {
    for kind in every_kind() {
        if matches!(kind, Kind::Eq { .. }) {
            continue;
        }
        let text = format!("version: 1\nfilters:\n  - type: {}\n", kind.type_name());
        let filters = parsed(&text).unwrap().filters;
        assert_eq!(filters, [Filter::from(kind.clone())]);
    }
    let denoise = parsed("version: 1\nfilters:\n  - type: denoise\n").unwrap();
    assert_eq!(
        denoise.filters[0].kind,
        Kind::Denoise {
            max_reduction_db: 12.0
        }
    );
}

// TEST_POINT: a card must never produce a flow that Record itself refuses to read (review finding 4).
#[test]
fn narrowing_a_fractional_de_esser_stays_valid() {
    let folder = Folder::new("narrow");
    let text = "version: 1\nfilters:\n  - { type: de_esser, from_hz: 5000.4 }\n";
    let mut filters = parsed(text).unwrap().filters;
    let kind = &mut filters[0].kind;
    let to = kind.numbers().iter().find(|n| n.name == "to_hz").unwrap();
    Param::Own(to).set(kind, to.range.0);
    let back = parsed(&written(&folder, &filters)).unwrap();
    assert_eq!(back.filters, filters);
}
