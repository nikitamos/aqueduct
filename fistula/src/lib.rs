pub mod ast;
pub mod builder;
pub mod parser;

use aqueduct::{
    recorder::FlowchartRecorder,
    rendering::{Renderer, render},
};
pub use builder::record_ast;
pub use parser::parse_string;
use winnow::error::{ContextError, ParseError};

#[derive(Debug)]
pub enum ConvertError<'s> {
    Parse(ParseError<&'s str, ContextError>),
    Render(std::io::Error),
    FlowchartEmpty,
}

/// Convenience wrapper that parses AST
/// and the renders it using given renderer
pub fn parse_and_render<'s, 'r, R: Renderer>(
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
