use std::process::Command;

#[test]
fn cli_renders_valid_source_into_out_tex() {
    // Arrange
    let dir = tempfile::tempdir().expect("temporary directory must be created");
    std::fs::write(
        dir.path().join("input.fis"),
        "term \"start\"\ndo \"work\"\nterm \"end\"\n",
    )
    .expect("source file must be written");

    // Act
    let output = Command::new(env!("CARGO_BIN_EXE_fistula"))
        .arg("input.fis")
        .current_dir(dir.path())
        .output()
        .expect("fistula binary must run");

    // Assert
    assert!(output.status.success());
    let latex =
        std::fs::read_to_string(dir.path().join("out.tex")).expect("out.tex must be written");
    assert!(latex.contains("{start}"));
    assert!(latex.contains("{work}"));
    assert!(latex.contains("{end}"));
    assert!(latex.contains(r"\begin{tikzpicture}"));
}

#[test]
fn cli_reports_parse_error_with_position_and_writes_no_output() {
    // Arrange
    let dir = tempfile::tempdir().expect("temporary directory must be created");
    std::fs::write(dir.path().join("input.fis"), "this is not a statement")
        .expect("source file must be written");

    // Act
    let output = Command::new(env!("CARGO_BIN_EXE_fistula"))
        .arg("input.fis")
        .current_dir(dir.path())
        .output()
        .expect("fistula binary must run");

    // Assert
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout must be UTF-8");
    assert!(stdout.contains("failed to parse"));
    assert!(stdout.contains("line 1, column 1"));
    assert!(!dir.path().join("out.tex").exists());
}

#[test]
fn cli_accepts_crlf_source() {
    // Arrange
    let dir = tempfile::tempdir().expect("temporary directory must be created");
    std::fs::write(
        dir.path().join("input.fis"),
        "term \"start\"\r\ndo \"work\"\r\nterm \"end\"\r\n",
    )
    .expect("source file must be written");

    // Act
    let output = Command::new(env!("CARGO_BIN_EXE_fistula"))
        .arg("input.fis")
        .current_dir(dir.path())
        .output()
        .expect("fistula binary must run");

    // Assert
    assert!(output.status.success());
    let latex =
        std::fs::read_to_string(dir.path().join("out.tex")).expect("out.tex must be written");
    assert!(latex.contains("{start}"));
    assert!(latex.contains("{end}"));
}
