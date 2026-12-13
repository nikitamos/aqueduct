use std::io;
use std::rc::Rc;
use std::time::Instant;

use aqueduct::nodes::{Node, NodeId, NodeType};
use aqueduct::rendering::arrow::{Arrow, ArrowCheckpoint, ArrowShape, ArrowTip};
use aqueduct::rendering::latex::LaTeXRenderer;
use aqueduct::rendering::location::Location;
use aqueduct::rendering::{Block, BlockShape, Renderer, render};
use fistula::{parse_string, record_ast};

#[derive(Default)]
struct RecordingRenderer {
    blocks: Vec<(String, BlockShape)>,
    arrows: Vec<(ArrowTip, ArrowShape, ArrowCheckpoint, ArrowCheckpoint)>,
}

impl Renderer for RecordingRenderer {
    fn add_arrow(&mut self, arrow: Arrow) -> io::Result<()> {
        self.arrows
            .push((arrow.tip, arrow.shape, arrow.origin, arrow.destination));
        Ok(())
    }

    fn add_block(&mut self, _location: Location<NodeId>, block: Block) -> io::Result<NodeId> {
        self.blocks.push((block.text, block.shape));
        Ok(block.id)
    }
}

fn build(source: &str) -> Rc<Node> {
    let ast = parse_string(source).expect("source must parse");
    record_ast(ast)
        .collect_to_node()
        .expect("flowchart must not be empty")
}

#[test]
fn parses_and_renders_flowchart_end_to_end() {
    // Arrange
    let source = r#"
        term "начало"
        io "ввод x"
        do "y = x + 1"
        if "y > 0" {
            io "y"
        } else {
            do "y = 0"
        }
        term "конец"
    "#;

    // Act
    let root = build(source);
    let mut renderer = RecordingRenderer::default();
    render(&mut renderer, root);

    // Assert
    assert_eq!(renderer.blocks.len(), 7);
    assert_eq!(renderer.blocks[0].1 as u8, BlockShape::Terminal as u8);
    assert_eq!(renderer.blocks[1].1 as u8, BlockShape::Parallelogram as u8);
    assert_eq!(renderer.blocks[3].1 as u8, BlockShape::Diamond as u8);
    assert!(!renderer.arrows.is_empty());
}

#[test]
fn decision_with_empty_branches_is_connected_to_following_node() {
    // Arrange
    let source = r#"
        if "condition" {
        } else {
        }
        term "end"
    "#;

    // Act
    let root = build(source);
    let mut renderer = RecordingRenderer::default();
    render(&mut renderer, root);

    // Assert
    assert_eq!(renderer.blocks.len(), 2);
    assert_eq!(renderer.arrows.len(), 2);
    assert!(renderer.arrows.iter().any(|(_, _, origin, destination)| {
        matches!(origin, ArrowCheckpoint::Block(_))
            && matches!(destination, ArrowCheckpoint::Location(_))
    }));
}

#[test]
fn latex_export_respects_custom_units() {
    // Arrange
    let root = build(r#"term "start"; do "work"; term "end""#);
    let units = aqueduct::UnitConfig {
        size_a: 18.0,
        size_b: 27.0,
        horizontal_distance: 42.0,
        vertical_distance: 33.0,
        arrow_offset: 4.0,
        basic_thin: 0.6,
    };
    let mut buffer = Vec::new();

    // Act
    {
        let mut renderer = LaTeXRenderer::open_with_units(&mut buffer, &units);
        render(&mut renderer, root);
    }
    let latex = String::from_utf8(buffer).unwrap();

    // Assert
    assert!(latex.contains(r"\setlength{\sizea}{18mm}"));
    assert!(latex.contains(r"\setlength{\sizeb}{27mm}"));
    assert!(latex.contains(r"\setlength{\nodedistance}{33mm}"));
    assert!(latex.contains(r"\setlength{\wnodedistance}{42mm}"));
    assert!(latex.contains(r"\setlength{\aroft}{4mm}"));
    assert!(latex.contains(r"\newcommand{\basicthin}{0.6mm}"));
    assert!(latex.contains(r"\node (n"));
    assert!(latex.contains(r"{start}"));
}

#[test]
fn renders_hundred_blocks_within_nfr_budget() {
    // Arrange
    let mut source = String::new();
    for index in 0..100 {
        source.push_str(&format!("do \"block {index}\"\n"));
    }

    // Act
    let started = Instant::now();
    let root = build(&source);
    let mut renderer = RecordingRenderer::default();
    render(&mut renderer, root);
    let elapsed = started.elapsed();

    // Assert
    assert_eq!(renderer.blocks.len(), 100);
    assert_eq!(renderer.arrows.len(), 99);
    assert!(
        elapsed.as_millis() < 500,
        "NFR-1 violated: rendering took {elapsed:?}"
    );
}

#[test]
fn nested_decisions_have_distinct_continuation_rows() {
    // Arrange
    let source = r#"
        if "outer" {
            if "inner" {
            } else {
            }
            do "after inner"
        } else {
            do "other"
        }
        term "after outer"
    "#;

    // Act
    let root = build(source);
    let mut locations = Vec::new();
    fn collect(node: &Rc<Node>, locations: &mut Vec<(String, i32, i32)>) {
        locations.push((node.text(), node.location().x, node.location().y));
        node.typ(|typ| {
            if let NodeType::Decision(decision) = typ {
                if let Some(left) = decision.left() {
                    collect(&left, locations);
                }
                if let Some(right) = decision.right() {
                    collect(&right, locations);
                }
            }
        });
        if let Some(next) = node.next() {
            collect(&next, locations);
        }
    }
    root.build_graph(aqueduct::nodes::GridLocation::default());
    collect(&root, &mut locations);

    // Assert
    let after_inner = locations
        .iter()
        .find(|(text, _, _)| text == "after inner")
        .unwrap();
    let after_outer = locations
        .iter()
        .find(|(text, _, _)| text == "after outer")
        .unwrap();
    assert_ne!((after_inner.1, after_inner.2), (after_outer.1, after_outer.2));
    assert!(after_outer.2 > after_inner.2);
}
