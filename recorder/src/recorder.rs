#![macro_use]

use std::rc::Rc;

use crate::nodes::{DecisionNode, Node, NodeType};

#[derive(Debug, Default)]
pub struct FlowchartRecorder {
    root: Option<Rc<Node>>,
    last: Option<Rc<Node>>,
    invalid: bool,
}

macro_rules! push_node {
    ($self:ident $typ:ident $text:expr) => {{
        $self.insert_or_set_root(Node::new($text.into(), NodeType::$typ(None)));
        $self.invalid = true;
        $self
    }};
}

impl FlowchartRecorder {
    pub fn new() -> Self {
        Self {
            root: None,
            invalid: false,
            last: None,
        }
    }

    fn insert_or_set_root(&mut self, node: Rc<Node>) {
        if self.root.is_some()
            && let Some(ref last) = self.last
        {
            last.insert_after(Rc::clone(&node));
        } else {
            self.root = Some(Rc::clone(&node));
        }
        self.last = Some(node);
    }
    pub fn add_terminal(&mut self, text: impl Into<String>) -> &mut Self {
        push_node!(self Terminal text)
    }

    pub fn add_io(&mut self, text: impl Into<String>) -> &mut Self {
        push_node!(self Io text)
    }

    pub fn add_process(&mut self, text: impl Into<String>) -> &mut Self {
        push_node!(self Process text)
    }

    pub fn add_decision(
        &mut self,
        text: impl Into<String>,
        true_branch: Option<Rc<Node>>,
        false_branch: Option<Rc<Node>>,
    ) -> &mut Self {
        self.insert_or_set_root(Node::new(
            text.into(),
            NodeType::Decision(DecisionNode {
                l: true_branch,
                r: false_branch,
                next: None,
            }),
        ));
        self.invalid = true;
        self
    }

    pub fn collect_to_node(self) -> Option<Rc<Node>> {
        self.root.inspect(|r| {
            r.update_subtree_dimensions();
        })
    }

    pub fn collect(self) -> Option<DynamicFlowchart> {
        if let Some(root) = self.root {
            root.update_subtree_dimensions();
            Some(DynamicFlowchart { root })
        } else {
            None
        }
    }
}

#[derive(Debug)]
pub struct DynamicFlowchart {
    root: Rc<Node>,
}

impl DynamicFlowchart {
    pub fn take_root(self) -> Rc<Node> {
        self.root
    }
}

#[macro_export]
macro_rules! flowchart_next_helper {
    [$rec:ident] => {};
    [$rec:ident @ $lit:literal $($cons:tt)*] => {
        let mut rec = $rec.add_terminal($lit);
        $crate::flowchart_next_helper![rec $($cons)*];
    };
    [$rec:ident / $lit:literal $($cons:tt)*] => {
        let mut rec = $rec.add_io($lit);
        $crate::flowchart_next_helper![rec $($cons)*];
    };
    [$rec:ident = $lit:literal $($cons:tt)*] => {
        let mut rec = $rec.add_process($lit);
        $crate::flowchart_next_helper![rec $($cons)*];
    };
    [$rec:ident if $lit:literal {$($body:tt)*} else {$($elbody:tt)*} $($cons:tt)*] => {
        let mut true_branch = $crate::recorder::FlowchartRecorder::default();
        $crate::flowchart_next_helper![true_branch $($body)*];

        let mut false_branch = $crate::recorder::FlowchartRecorder::default();
        $crate::flowchart_next_helper![false_branch $($elbody)*];

        let mut rec = $rec.add_decision(
            $lit,
            true_branch.collect_to_node(),
            false_branch.collect_to_node()
        );
        $crate::flowchart_next_helper![rec $($cons)*]
    };
    [$rec:ident if $lit:literal {$($body:tt)*} $($cons:tt)*] => {
        let mut true_branch = $crate::recorder::FlowchartRecorder::default();
        $crate::flowchart_next_helper![true_branch $($body)*];
        let mut rec = $rec.add_decision($lit, true_branch.collect_to_node(), None);
        $crate::flowchart_next_helper![rec $($cons)*]
    };
    [$rec:ident <> $lit:literal $($cons:tt)*] => {
        panic!("Decisions are not implemented")
    };
    [$rec:ident while $lit:literal { $($body:tt)* }] => {
        panic!("precondition loops are not implemented")
    }
}

#[macro_export]
macro_rules! flowchart {
    {$($input:tt)*} => {
        {
            let mut recorder = $crate::recorder::FlowchartRecorder::default();
            $crate::flowchart_next_helper![recorder $($input)*];
            recorder.collect()
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nodes::NodeType;

    #[test]
    fn new_recorder_is_empty() {
        // Arrange / Act
        let first = FlowchartRecorder::new();
        let second = FlowchartRecorder::new();

        // Assert
        assert!(first.collect_to_node().is_none());
        assert!(second.collect().is_none());
    }

    #[test]
    fn adding_nodes_builds_sequence() {
        // Arrange
        let mut recorder = FlowchartRecorder::new();

        // Act
        recorder
            .add_terminal("start")
            .add_io("input")
            .add_process("work")
            .add_terminal("end");
        let root = recorder.collect_to_node().unwrap();

        // Assert
        assert!(root.typ(|typ| matches!(typ, NodeType::Terminal(_))));
        assert_eq!(root.text(), "start");
        assert_eq!(root.depth(), 4);
    }

    #[test]
    fn add_decision_keeps_branches_and_continuation() {
        // Arrange
        let mut true_branch = FlowchartRecorder::new();
        true_branch.add_process("yes");
        let mut false_branch = FlowchartRecorder::new();
        false_branch.add_process("no");
        let mut recorder = FlowchartRecorder::new();

        // Act
        recorder
            .add_decision(
                "condition",
                true_branch.collect_to_node(),
                false_branch.collect_to_node(),
            )
            .add_terminal("end");
        let root = recorder.collect_to_node().unwrap();

        // Assert
        assert_eq!(root.text(), "condition");
        assert_eq!(root.next().unwrap().text(), "end");
        root.typ(|typ| match typ {
            NodeType::Decision(decision) => {
                assert_eq!(decision.l.as_ref().unwrap().text(), "yes");
                assert_eq!(decision.r.as_ref().unwrap().text(), "no");
            }
            _ => panic!("expected decision"),
        });
    }

    #[test]
    fn collect_to_node_updates_dimensions() {
        // Arrange
        let mut recorder = FlowchartRecorder::new();
        recorder.add_process("one").add_process("two");

        // Act
        let root = recorder.collect_to_node().unwrap();

        // Assert
        assert_eq!(root.depth(), 2);
        assert_eq!(root.full_width(), 1);
    }

    #[test]
    fn collect_returns_dynamic_flowchart_that_exposes_root() {
        // Arrange
        let mut recorder = FlowchartRecorder::new();
        recorder.add_process("one");

        // Act
        let flowchart = recorder.collect().unwrap();
        let root = flowchart.take_root();

        // Assert
        assert_eq!(root.text(), "one");
    }

    #[test]
    fn macro_builds_simple_sequence() {
        // Arrange / Act
        let flowchart = flowchart!(
            @ "start"
            / "input"
            = "process"
            / "output"
            @ "end"
        )
        .unwrap();

        // Assert
        assert_eq!(flowchart.take_root().depth(), 5);
    }

    #[test]
    fn macro_builds_if_and_if_else() {
        // Arrange / Act
        let flowchart = flowchart!(
            @ "start"
            if "condition" {
                = "yes"
            } else {
                = "no"
            }
            if "other" {
                / "maybe"
            }
            @ "end"
        )
        .unwrap();

        // Assert
        let root = flowchart.take_root();
        assert_eq!(root.text(), "start");
        assert_eq!(root.next().unwrap().text(), "condition");
    }

    #[test]
    fn macro_builds_only_conditional() {
        // Arrange / Act
        let flowchart = flowchart!(
            if "condition" {
                = "yes"
            } else {
                = "no"
            }
        )
        .unwrap();

        // Assert
        assert_eq!(flowchart.take_root().text(), "condition");
    }
}
