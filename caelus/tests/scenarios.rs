use std::rc::Rc;

use aqueduct::UnitConfig;
use aqueduct::nodes::Node;
use aqueduct::rendering::latex::LaTeXRenderer;
use caelus::editor::{SourceEvaluation, evaluate_source};
use caelus::render::{FlowchartState, SvgDomRenderer};
use leptos::prelude::*;

fn render_to_state(node: Rc<Node>, units: UnitConfig) -> FlowchartState {
    let (state, set_state) = signal(FlowchartState::default());
    let mut renderer = SvgDomRenderer::new(set_state, units);
    aqueduct::rendering::render(&mut renderer, node);
    state.get_untracked()
}

fn expect_flowchart(source: &str) -> Rc<Node> {
    match evaluate_source(source) {
        SourceEvaluation::Flowchart(node) => node,
        other => panic!("expected flowchart, got {other:?}"),
    }
}

#[test]
fn document_lifecycle_creation_editing_rendering_exporting() {
    // Arrange: application created with a valid document.
    let source = r#"term "start"; do "work"; term "end""#;
    let mut node = expect_flowchart(source);

    // Act: Editable -> Valid -> Rendered.
    let mut state = render_to_state(Rc::clone(&node), UnitConfig::default());
    assert_eq!(state.blocks.len(), 3);

    // Act: Rendered -> Exported (LaTeX).
    let mut latex = Vec::new();
    {
        let mut renderer = LaTeXRenderer::open(&mut latex);
        aqueduct::rendering::render(&mut renderer, Rc::clone(&node));
    }
    let latex = String::from_utf8(latex).unwrap();
    assert!(latex.contains(r"\documentclass"));
    assert!(latex.contains("{start}"));

    // Act: Exported -> Editable -> Rendered with changed source.
    node = expect_flowchart(r#"term "start"; do "other"; do "more"; term "end""#);
    state = render_to_state(node, UnitConfig::default());

    // Assert
    assert_eq!(state.blocks.len(), 4);
    assert!(state.blocks.values().any(|block| block.text == "other"));
}

#[test]
fn document_lifecycle_handles_parse_error_and_empty_state() {
    // Arrange: valid document.
    let valid = expect_flowchart(r#"term "start""#);

    // Act: Valid -> Editable -> ParseError.
    let parse_error = evaluate_source("this is not valid");
    assert!(matches!(parse_error, SourceEvaluation::Error(_)));

    // Act: ParseError -> Editable -> Empty.
    let empty = evaluate_source("");
    assert!(matches!(empty, SourceEvaluation::Empty));

    // Act: Empty -> Editable -> Valid -> Rendered.
    let recovered = expect_flowchart(r#"term "recovered""#);
    let state = render_to_state(recovered, UnitConfig::default());

    // Assert
    assert_eq!(state.blocks.len(), 1);
    assert!(state.blocks.values().any(|block| block.text == "recovered"));
    assert_eq!(valid.text(), "start");
}

#[test]
fn parameter_change_rerenders_document_with_new_geometry() {
    // Arrange: valid document in rendered state.
    let node = expect_flowchart(r#"term "start"; do "work""#);
    let default_state = render_to_state(Rc::clone(&node), UnitConfig::default());
    let default_block = default_state
        .blocks
        .values()
        .find(|block| block.text == "work")
        .unwrap()
        .clone();

    // Act: Rendered -> Rendered after changing Units.
    let changed_units = UnitConfig {
        size_a: 30.0,
        size_b: 45.0,
        horizontal_distance: 80.0,
        vertical_distance: 50.0,
        arrow_offset: 4.0,
        basic_thin: 1.0,
    };
    let changed_state = render_to_state(node, changed_units);
    let changed_block = changed_state
        .blocks
        .values()
        .find(|block| block.text == "work")
        .unwrap();

    // Assert
    assert_ne!(default_block.center_position, changed_block.center_position);
    assert_ne!(default_block.size, changed_block.size);
}

#[test]
fn decision_with_empty_branches_reaches_rendered_state() {
    // Arrange / Act
    let node = expect_flowchart(
        r#"
        if "condition" {
        } else {
        }
        term "end"
        "#,
    );
    let state = render_to_state(node, UnitConfig::default());

    // Assert
    assert_eq!(state.blocks.len(), 2);
    assert!(state.blocks.values().any(|block| block.text == "condition"));
    assert!(state.blocks.values().any(|block| block.text == "end"));
    assert!(!state.arrows.is_empty());
}
