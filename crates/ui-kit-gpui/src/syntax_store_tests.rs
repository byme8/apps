use super::*;

fn parsed(text: &str) -> Result<SyntaxPair, String> {
    parse(text, SyntaxColors::DARK, SyntaxColors::LIGHT)
}

fn hexes(colors: &SyntaxColors) -> Vec<String> {
    SyntaxRole::ALL
        .into_iter()
        .skip(1)
        .map(|r| hex_text(colors.color(r, colors.variable)))
        .collect()
}

#[test]
fn default_text_round_trips_to_the_built_in_colours() {
    // TEST_POINT: the file written on first run must change nothing when read back.
    let pair = parsed(&default_text()).unwrap();
    assert_eq!(hexes(&pair.dark), hexes(&SyntaxColors::DARK));
    assert_eq!(hexes(&pair.light), hexes(&SyntaxColors::LIGHT));
}

#[test]
fn blank_text_keeps_the_bases_and_one_role_override_touches_only_that_role() {
    // TEST_POINT: a role left out keeps its built-in colour, as the file header promises.
    assert_eq!(
        hexes(&parsed("  \n").unwrap().dark),
        hexes(&SyntaxColors::DARK)
    );
    let pair = parsed("dark:\n  keyword: \"#112233\"\n").unwrap();
    let mut want = hexes(&SyntaxColors::DARK);
    want[0] = "#112233".into();
    assert_eq!(hexes(&pair.dark), want);
    assert_eq!(hexes(&pair.light), hexes(&SyntaxColors::LIGHT));
}

#[test]
fn hex_accepts_a_missing_hash_and_surrounding_space_but_not_other_forms() {
    // TEST_POINT: only six hex digits are a colour; short forms and names are errors.
    let ok = parsed("dark:\n  keyword: \" aabbcc \"\n").unwrap();
    assert_eq!(
        hex_text(ok.dark.color(SyntaxRole::Keyword, ok.dark.variable)),
        "#AABBCC"
    );
    for bad in ["#abc", "red", "#12345G", "#1234567", ""] {
        assert!(
            parsed(&format!("dark:\n  keyword: \"{bad}\"\n")).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn unknown_role_names_the_mode_and_role() {
    // TEST_POINT: the error must say which role is unknown so the user can fix the line.
    let err = parsed("light:\n  nonsense: \"#112233\"\n").unwrap_err();
    assert_eq!(err, "light: unknown role \"nonsense\"");
}

#[test]
fn plain_cannot_be_overridden() {
    // TEST_POINT: plain text follows the theme and is not a themable role.
    let err = parsed("dark:\n  plain: \"#112233\"\n").unwrap_err();
    assert!(err.contains("unknown role \"plain\""), "{err}");
}

#[test]
fn bad_hex_names_the_mode_role_and_value() {
    // TEST_POINT: the error quotes the offending value.
    let err = parsed("dark:\n  string: \"banana\"\n").unwrap_err();
    assert_eq!(err, "dark.string: \"banana\" is not a #RRGGBB colour");
}

#[test]
fn yaml_errors_and_unknown_sections_are_reported() {
    // TEST_POINT: a broken file or a mistyped section must not be applied half way.
    assert!(!parsed("dark: [").unwrap_err().is_empty());
    assert!(parsed("midnight:\n  keyword: \"#112233\"\n").is_err());
}

#[test]
fn load_distinguishes_missing_from_broken_files() {
    // TEST_POINT: a missing file means defaults (None); an unreadable or broken one is an error.
    let dir = std::env::temp_dir().join(format!("agit_kit_syntax_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("syntax-colors.yaml");
    assert!(load(&path).unwrap().is_none());
    ensure_default(&path).unwrap();
    assert!(load(&path).unwrap().is_some());
    std::fs::write(&path, "dark:\n  keyword: \"bad\"\n").unwrap();
    assert!(load(&path).is_err());
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(&dir).unwrap();
}
