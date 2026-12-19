//! Each `tests/lowering/<name>.ab` is written for the newest Amber. Its lowered form for target
//! 0.5 is kept beside it as `<name>.0.5.ab`; CI also runs both and compares their output.

use std::fs;
use std::path::Path;

use retrossil::{Target, lower};

#[test]
fn fixtures_lower_to_their_snapshots() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lowering");
    let mut checked = 0;
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        let Some(stem) = name.strip_suffix(".ab") else {
            continue;
        };
        if stem.contains('.') {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let expected = fs::read_to_string(dir.join(format!("{stem}.0.5.ab"))).unwrap();
        let actual = lower(&source, Target::V0_5).unwrap();
        assert_eq!(
            actual, expected,
            "{name} lowered differently from its snapshot"
        );
        checked += 1;
    }
    assert!(checked > 0, "no fixtures found");
}

#[test]
fn syntax_errors_are_reported() {
    let errors = lower("let = \n", Target::V0_5).unwrap_err();
    assert_eq!(errors[0].message, "syntax error");
}
