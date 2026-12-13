pub mod ast;
pub mod builder;
pub mod parser;

use aqueduct::rendering::{Renderer, render};
pub use builder::record_ast;
pub use parser::{ParseError, parse_string};

#[derive(Debug)]
pub enum ConvertError<'s> {
    Parse(ParseError<'s>),
    Render(std::io::Error),
    FlowchartEmpty,
}

/// Convenience wrapper that parses AST
/// and the renders it using given renderer
pub fn parse_and_render<'s, R: Renderer>(
    input: &'s str,
    renderer: &mut R,
) -> Result<(), ConvertError<'s>> {
    let ast = parse_string(input).map_err(ConvertError::Parse)?;
    let node = record_ast(ast)
        .collect_to_node()
        .ok_or(ConvertError::FlowchartEmpty)?;
    render(renderer, node);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use aqueduct::nodes::NodeId;
    use aqueduct::rendering::arrow::Arrow;
    use aqueduct::rendering::location::Location;
    use aqueduct::rendering::{Block, Renderer};
    use std::io;

    #[derive(Default)]
    struct MockRenderer {
        blocks: Vec<String>,
        arrows: usize,
    }

    impl Renderer for MockRenderer {
        fn add_arrow(&mut self, _arrow: Arrow) -> io::Result<()> {
            self.arrows += 1;
            Ok(())
        }

        fn add_block(&mut self, _location: Location<NodeId>, block: Block) -> io::Result<NodeId> {
            self.blocks.push(block.text.clone());
            Ok(block.id)
        }
    }

    #[test]
    fn parse_and_render_renders_parsed_flowchart() {
        // Arrange
        let source = r#"
            term "start"
            do "work"
            term "end"
        "#;
        let mut renderer = MockRenderer::default();

        // Act
        parse_and_render(source, &mut renderer).expect("flowchart must render");

        // Assert
        assert_eq!(renderer.blocks, ["start", "work", "end"]);
        assert_eq!(renderer.arrows, 2);
    }

    #[test]
    fn parse_and_render_returns_parse_error_with_position() {
        // Arrange
        let mut renderer = MockRenderer::default();

        // Act
        let error = parse_and_render("not a statement", &mut renderer).expect_err("must fail");

        // Assert
        let ConvertError::Parse(error) = error else {
            panic!("expected parse error");
        };
        assert!(error.to_string().contains("line 1, column 1"));
        assert!(renderer.blocks.is_empty());
    }

    #[test]
    fn parse_and_render_returns_empty_flowchart_error() {
        // Arrange
        let mut renderer = MockRenderer::default();

        // Act
        let error = parse_and_render("", &mut renderer).expect_err("must fail");

        // Assert
        assert!(matches!(error, ConvertError::FlowchartEmpty));
    }

    #[test]
    fn parse_and_render_accepts_nested_conditionals() {
        // Arrange
        let source = r#"
            if "outer" {
                if "inner" {
                    do "yes"
                } else {
                    do "no"
                }
            } else {
                term "end"
            }
        "#;
        let mut renderer = MockRenderer::default();

        // Act
        parse_and_render(source, &mut renderer).expect("nested flowchart must render");

        // Assert
        assert_eq!(renderer.blocks, ["outer", "inner", "yes", "no", "end"]);
    }
}
