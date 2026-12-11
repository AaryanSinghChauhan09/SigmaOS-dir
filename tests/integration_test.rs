use sigmaos_dir::{parse_args_mode, run_prog, LsMode};
use std::fs;

#[test]
fn arrange_act_assert_columns_escape() {
    // Arrange
    let dir = std::env::temp_dir().join(format!("sigdir-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("b"), b"x").unwrap();
    fs::write(dir.join("a"), b"y").unwrap();
    let path = dir.to_str().unwrap().to_string();
    let args = vec![path.clone()];

    // Act
    let (opts, files) = parse_args_mode(LsMode::Dir, &args).unwrap();
    let (out, _, code) = run_prog("dir", &files, &opts);

    // Assert
    assert_eq!(code, 0);
    let names: Vec<&str> = out.split_whitespace().collect();
    assert!(names.contains(&"a"));
    assert!(names.contains(&"b"));
    let _ = fs::remove_dir_all(&dir);
}
