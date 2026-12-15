use super::*;

// TEST_POINT: every Target variant must survive serialization, including NobsApp with and without exe
#[test]
fn every_target_round_trips() {
    let targets = [
        Target::App {
            path: "C:\\a.lnk".into(),
        },
        Target::StoreApp {
            aumid: "Pkg!App".into(),
        },
        Target::Url {
            url: "https://x.y".into(),
        },
        Target::Program {
            path: "p.exe".into(),
            args: "-a".into(),
        },
        Target::Shell {
            line: "echo hi".into(),
        },
        Target::NobsApp {
            dir: "D:\\m\\Audio".into(),
            exe: Some("D:\\m\\Audio\\a.exe".into()),
        },
        Target::NobsApp {
            dir: "D:\\m\\Audio".into(),
            exe: None,
        },
    ];
    for target in targets {
        let text = serde_json::to_string(&target).unwrap();
        assert_eq!(
            serde_json::from_str::<Target>(&text).unwrap(),
            target,
            "{text}"
        );
    }
}

// TEST_POINT: the on-disk tag for NobsApp is part of the file format
#[test]
fn nobs_app_tag_is_snake_case() {
    let text = serde_json::to_string(&Target::NobsApp {
        dir: "d".into(),
        exe: None,
    })
    .unwrap();
    assert!(text.contains("\"kind\":\"nobs_app\""), "{text}");
}
