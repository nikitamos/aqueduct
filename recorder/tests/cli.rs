use std::process::Command;

#[test]
fn cli_generates_latex_for_sample_flowcharts() {
    // Arrange
    let dir = tempfile::tempdir().expect("temporary directory must be created");

    // Act
    let output = Command::new(env!("CARGO_BIN_EXE_aqueduct"))
        .current_dir(dir.path())
        .output()
        .expect("aqueduct binary must run");

    // Assert
    assert!(output.status.success());
    let latex =
        std::fs::read_to_string(dir.path().join("out.tex")).expect("out.tex must be written");
    assert!(latex.contains("{Start}"));
    assert!(latex.contains("{End}"));
    assert!(latex.contains("{condition}"));
    assert!(latex.contains(r"\node (n"));
    assert!(latex.contains(r"\draw"));
}

#[test]
fn cli_output_is_valid_tikz_document() {
    // Arrange
    let dir = tempfile::tempdir().expect("temporary directory must be created");

    // Act
    let output = Command::new(env!("CARGO_BIN_EXE_aqueduct"))
        .current_dir(dir.path())
        .output()
        .expect("aqueduct binary must run");

    // Assert
    assert!(output.status.success());
    let latex =
        std::fs::read_to_string(dir.path().join("out.tex")).expect("out.tex must be written");
    assert!(latex.starts_with(r"\documentclass"));
    assert!(latex.contains(r"\begin{tikzpicture}"));
    assert!(latex.trim_end().ends_with(r"\end{document}"));
}
