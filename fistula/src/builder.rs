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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Block, Statement, StatementKind, StringLiteral};
    use aqueduct::nodes::NodeType;

    fn statement(kind: StatementKind<'static>, action: &'static str) -> Statement<'static> {
        Statement {
            kind,
            action: StringLiteral::borrowed(action),
            aborts: false,
        }
    }

    fn block(statements: Vec<Statement<'static>>) -> Block<'static> {
        Block { statements }
    }

    #[test]
    fn records_simple_statement_kinds() {
        // Arrange
        let ast = AstNode::Block(block(vec![
            statement(StatementKind::Terminal, "start"),
            statement(StatementKind::Io, "input"),
            statement(StatementKind::Process, "work"),
        ]));

        // Act
        let root = record_ast(ast).collect_to_node().unwrap();

        // Assert
        assert_eq!(root.text(), "start");
        assert!(root.typ(|typ| matches!(typ, NodeType::Terminal(_))));
        assert_eq!(root.next().unwrap().text(), "input");
        assert_eq!(root.next().unwrap().next().unwrap().text(), "work");
    }

    #[test]
    fn records_if_statement_with_true_branch() {
        // Arrange
        let ast = AstNode::Block(block(vec![statement(
            StatementKind::If(Box::new(block(vec![statement(
                StatementKind::Process,
                "yes",
            )]))),
            "condition",
        )]));

        // Act
        let root = record_ast(ast).collect_to_node().unwrap();

        // Assert
        root.typ(|typ| match typ {
            NodeType::Decision(decision) => {
                assert_eq!(decision.left().unwrap().text(), "yes");
                assert!(decision.right().is_none());
            }
            _ => panic!("expected decision"),
        });
    }

    #[test]
    fn records_if_else_statement_with_both_branches() {
        // Arrange
        let ast = AstNode::Block(block(vec![statement(
            StatementKind::IfElse(
                Box::new(block(vec![statement(StatementKind::Process, "yes")])),
                Box::new(block(vec![statement(StatementKind::Process, "no")])),
            ),
            "condition",
        )]));

        // Act
        let root = record_ast(ast).collect_to_node().unwrap();

        // Assert
        root.typ(|typ| match typ {
            NodeType::Decision(decision) => {
                assert_eq!(decision.left().unwrap().text(), "yes");
                assert_eq!(decision.right().unwrap().text(), "no");
            }
            _ => panic!("expected decision"),
        });
    }

    #[test]
    fn empty_if_branch_is_recorded_as_empty_decision() {
        // Arrange
        let ast = AstNode::Block(block(vec![statement(
            StatementKind::IfElse(
                Box::new(block(vec![])),
                Box::new(block(vec![statement(StatementKind::Process, "no")])),
            ),
            "condition",
        )]));

        // Act
        let root = record_ast(ast).collect_to_node().unwrap();

        // Assert
        root.typ(|typ| match typ {
            NodeType::Decision(decision) => {
                assert!(decision.left().is_none());
                assert_eq!(decision.right().unwrap().text(), "no");
            }
            _ => panic!("expected decision"),
        });
    }

    #[test]
    fn records_statement_ast_without_block_wrapper() {
        // Arrange
        let ast = AstNode::Statement(statement(StatementKind::Terminal, "only"));

        // Act
        let root = record_ast(ast).collect_to_node().unwrap();

        // Assert
        assert_eq!(root.text(), "only");
    }

    #[test]
    fn empty_block_produces_empty_flowchart() {
        // Arrange
        let ast = AstNode::Block(block(vec![]));

        // Act / Assert
        assert!(record_ast(ast).collect_to_node().is_none());
    }

    #[test]
    fn add_statement_returns_recorder_for_chaining() {
        // Arrange
        let mut recorder = FlowchartRecorder::new();
        let statement = statement(StatementKind::Process, "work");

        // Act
        let returned = add_statement(statement, &mut recorder);

        // Assert
        returned.add_process("next");
        assert!(std::mem::take(&mut recorder).collect_to_node().is_some());
    }
}
