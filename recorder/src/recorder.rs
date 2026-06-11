use std::{borrow::Borrow, collections::HashMap};

use crate::nodes::{Node, NodeId, NodeType};

#[derive(Debug, Default)]
pub struct FlowchartRecorder {
    nodes: Vec<Node>,
    invalid: bool,
}

macro_rules! push_node {
    ($self:ident $typ:ident $text:expr) => {{
        $self.nodes.push(Node::new(
            $self.nodes.len() as i64 + 1,
            $text.into(),
            NodeType::$typ(None),
        ));
        $self.invalid = true;
        $self
    }};
}

impl FlowchartRecorder {
    pub fn add_terminal(mut self, text: impl Into<String>) -> Self {
        push_node!(self Terminal text)
    }

    pub fn add_io(mut self, text: impl Into<String>) -> Self {
        push_node!(self Io text)
    }

    pub fn add_process(mut self, text: impl Into<String>) -> Self {
        push_node!(self Process text)
    }

    pub fn collect(mut self) -> DynamicFlowchart {
        if self.invalid {
            // We should start from the bottom
            let nodes_reversed = self.nodes.into_iter().rev();
            nodes_reversed.reduce(|acc, parent| {
                parent.update_cons(acc)
            });

            // nodes_reversed.

        }
        todo!()
    }
}

pub struct DynamicFlowchart {
    nodes: HashMap<NodeId, Node>
}

macro_rules! flowchart_next_helper {
    [$rec:ident] => {};
    [$rec:ident @ $lit:literal $($cons:tt)*] => {
        $rec.add_terminal($lit);
        flowchart_next_helper![$rec $($cons)*];
    };
    [$rec:ident / $lit:literal $($cons:tt)*] => {
        $rec.add_io($lit);
        flowchart_next_helper![$rec $($cons)*];
    };
    [$rec:ident = $lit:literal $($cons:tt)*] => {
        $rec.add_process($lit);
        flowchart_next_helper![$rec $($cons)*];
    };
    [$rec:ident <> $lit:literal $($cons:tt)*] => {
        panic!("Decisions are not implemented")
    };
}

#[macro_export]
macro_rules! flowchart {
    {$($input:tt)*} => {
        {
            let recorder = FlowchartRecorder::default();
            flowchart_next_helper![recorder $($input)*];
            recorder.collect()
        }
    };
}
