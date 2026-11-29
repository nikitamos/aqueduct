use std::rc::Rc;

use aqueduct::{nodes::Node, recorder::FlowchartRecorder};

use crate::ast::{AstNode, Block, Statement};

pub fn record_ast(ast: AstNode) -> FlowchartRecorder {
    let mut recorder = FlowchartRecorder::new();
    match ast {
        AstNode::Block(block) => {
            for statement in block.statements {
                add_statement(statement, &mut recorder);
            }
        }
        AstNode::Statement(statement) => {
            add_statement(statement, &mut recorder);
        }
    }
    recorder
}

fn block_to_node(block: Box<Block>) -> Option<Rc<Node>> {
    record_ast(AstNode::Block(*block)).collect_to_node()
}

pub fn add_statement<'r>(
    statement: Statement,
    rec: &'r mut FlowchartRecorder,
) -> &'r mut FlowchartRecorder {
    match statement.kind {
        crate::ast::StatementKind::Process => rec.add_process(statement.action.0),
        crate::ast::StatementKind::Io => rec.add_io(statement.action.0),
        crate::ast::StatementKind::Terminal => rec.add_terminal(statement.action.0),
        crate::ast::StatementKind::If(block) => {
            rec.add_decision(statement.action.0, block_to_node(block), None)
        }
        crate::ast::StatementKind::IfElse(left, right) => rec.add_decision(
            statement.action.0,
            block_to_node(left),
            block_to_node(right),
        ),
    }
}
