use std::{fs, process::Command};

#[test]
fn runs_a_start_function_and_rejects_an_invalid_signature() {
    let dir = std::env::temp_dir().join(format!("tiny-wasm-cli-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("module.wasm");

    fs::write(
        &path,
        wat::parse_str("(module (func (export \"_start\")))").unwrap(),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_tiny-wasm-runtime"))
        .arg(&path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    fs::write(
        &path,
        wat::parse_str("(module (func (export \"_start\") (param i32)))").unwrap(),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_tiny-wasm-runtime"))
        .arg(&path)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no parameters or results"));
    fs::remove_dir_all(dir).unwrap();
}
