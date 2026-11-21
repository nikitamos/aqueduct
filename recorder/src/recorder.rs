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
