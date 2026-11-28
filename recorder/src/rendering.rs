#[derive(Clone, Copy)]
pub enum LengthUnit {
    NodeDistanceX,
    NodeDistanceY,
    SizeA,
    SizeB,
    ArrowOffset,
}

impl Debug for LengthUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NodeDistanceX => write!(f, "<DX>"),
            Self::NodeDistanceY => write!(f, "<DY>"),
            Self::SizeA => write!(f, "<A>"),
            Self::SizeB => write!(f, "<B>"),
            Self::ArrowOffset => write!(f, "<ArOft>"),
        }
    }
}

use std::{borrow::Cow, fmt::Debug, ops::Mul, rc::Rc};

pub use LengthUnit::*;

use crate::nodes::{GridLocation, Node, NodeId, NodeType};

impl Mul<LengthUnit> for f32 {
    type Output = LengthSpec;
    fn mul(self, unit: LengthUnit) -> Self::Output {
        LengthSpec {
            measure: self,
            unit,
        }
    }
}

#[derive(Clone, Copy)]
pub struct LengthSpec {
    pub measure: f32,
    pub unit: LengthUnit,
}

impl Debug for LengthSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} {:?}", self.measure, self.unit)
    }
}

impl LengthSpec {
    pub const ZERO: LengthSpec = LengthSpec {
        measure: 0.0,
        unit: NodeDistanceX,
    };
}

mod location;
mod arrow;

pub enum BlockShape {
    Rect,
    Terminal,
    Parallelogram,
    ChamferedRectUp,
    ChamferedRectDown,
    Diamond,
    Circle,
}

pub struct Block {
    pub text: String,
    pub shape: BlockShape,
}

pub trait Renderer {
    type BlockId: Eq + Clone;
    fn add_arrow(&mut self, arrow: arrow::Arrow<Self::BlockId>);
    fn add_block(
        &mut self,
        location: location::Location<Self::BlockId>,
        block: Block,
    ) -> std::io::Result<Self::BlockId>;
}

/// Same as [`Renderer`], but also supports
/// removal
pub trait DynamicRenderer: Renderer {}

pub fn render(renderer: &mut impl Renderer, root: Rc<Node>) {
    root.build_graph(GridLocation::default());
    render_impl(root, renderer);
}

enum ArrowProfile<R: Renderer> {
    /// self, next
    Sequence(R::BlockId, Option<R::BlockId>),
    /// self, left, right, next
    Branch(
        R::BlockId,
        Option<R::BlockId>,
        Option<R::BlockId>,
        Option<R::BlockId>,
    ),
}

impl<R: Renderer> ArrowProfile<R> {}

// TODO: determine whether Rc<Node> can be replaced with &Node
fn render_impl<R: Renderer>(node: Rc<Node>, renderer: &mut R) -> Option<R::BlockId> {
    node.typ(|t| match t {
        NodeType::Terminal(next) => {
            let res_id = add_node_with_cons(&node, renderer, next, BlockShape::Terminal);
            res_id
        }
        NodeType::Io(next) => add_node_with_cons(&node, renderer, next, BlockShape::Parallelogram),
        NodeType::Process(next) => add_node_with_cons(&node, renderer, next, BlockShape::Rect),
        NodeType::Decision(crate::nodes::DecisionNode { l, r, next }) => {
            let res = add_node_with_cons(&node, renderer, next, BlockShape::Diamond);
            if let Some(l) = l.clone() {
                render_impl(l, renderer);
            }
            if let Some(r) = r.clone() {
                render_impl(r, renderer);
            }
            res
        }
        NodeType::Jump { target, direction } => todo!(),
        NodeType::PreconditionLoop(cycle) => todo!(),
        NodeType::PostconditionLoop { body, exit } => todo!(),
    })
}

#[inline(always)]
fn add_node_with_cons<R: Renderer>(
    node: &Node,
    renderer: &mut R,
    next: &Option<Rc<Node>>,
    shape: BlockShape,
) -> Option<R::BlockId> {
    let block_id = renderer.add_block(
        node.location().into(),
        Block {
            text: format!(
                "{} ({} | {} | {}) at ({}; {})",
                node.text(),
                node.left(),
                node.depth(),
                node.right(),
                node.location().x,
                node.location().y
            ),
            shape,
        },
    );
    if let Err(ref e) = block_id {
        eprintln!("failed to render block: {e}");
    }
    if let Some(next) = next.clone() {
        render_impl(next, renderer);
    }
    block_id.ok()
}

fn render_arrows(node: &Node, next: Option<&Node>) {
    node.typ(|ty| match ty {
        NodeType::Terminal(node) => todo!(),
        NodeType::Io(node) => todo!(),
        NodeType::Process(node) => todo!(),
        NodeType::Decision(decision_node) => todo!(),
        NodeType::Jump { target, direction } => todo!(),
        NodeType::PreconditionLoop(loop_node) => todo!(),
        NodeType::PostconditionLoop { body, exit } => todo!(),
    });
}

pub mod latex;

pub struct SizeSettings {
    pub size_a: f64,
    pub size_b: f64,
    pub node_distance_x: f64,
    pub node_distance_y: f64,
    pub arrow_offset: f64,
}

impl Default for SizeSettings {
    fn default() -> Self {
        const A: f64 = 20.0;
        const NODE_DISTANCE: f64 = 1.5 * A;
        Self {
            size_a: A,
            size_b: 0.5 * A,
            node_distance_x: 1.6 * NODE_DISTANCE,
            node_distance_y: NODE_DISTANCE,
            arrow_offset: 2.0,
        }
    }
}

impl SizeSettings {
    pub fn to_mm(&self, length: LengthSpec) -> f64 {
        (length.measure as f64) * self.unit_to_mm(length.unit)
    }

    pub fn unit_to_mm(&self, unit: LengthUnit) -> f64 {
        match unit {
            NodeDistanceX => self.node_distance_x,
            NodeDistanceY => self.node_distance_y,
            SizeA => self.size_a,
            SizeB => self.size_b,
            ArrowOffset => self.arrow_offset,
        }
    }
}
