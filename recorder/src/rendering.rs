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

use std::{fmt::Debug, ops::Mul, rc::Rc};

pub use LengthUnit::*;

use crate::{
    nodes::{GridLocation, Node, NodeType}, rendering::{arrow::Arrow, location::RelativeLocation},
};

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

mod arrow;
mod location;

#[derive(Debug)]
pub enum BlockShape {
    Rect,
    Terminal,
    Parallelogram,
    ChamferedRectUp,
    ChamferedRectDown,
    Diamond,
    Circle,
    Invisible,
}

#[derive(Debug)]
pub struct Block {
    pub text: String,
    pub shape: BlockShape,
}

pub trait Renderer {
    type BlockId: Eq + Clone;
    fn add_arrow(&mut self, arrow: arrow::Arrow<Self::BlockId>) -> std::io::Result<()>;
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

#[derive(Debug)]
struct BranchEnds<Id> {
    first: Id,
    last: Id,
}

pub struct BranchInfo {
    left_displacement: RelativeLocation,
    right_displacement: RelativeLocation
}

impl<Id: Clone> BranchEnds<Id> {
    fn single(node: Id) -> Self {
        Self {
            first: node.clone(),
            last: node,
        }
    }
    fn single_opt(node: Option<Id>) -> Option<Self> {
        node.map(Self::single)
    }
}

#[derive(Debug)]
enum ArrowProfile<R: Renderer> {
    /// self, next
    Sequence(R::BlockId, R::BlockId),
    /// self, left, right, next
    Branch(
        R::BlockId,
        Option<BranchEnds<R::BlockId>>,
        Option<BranchEnds<R::BlockId>>,
        Option<R::BlockId>,
    ),
}

impl<R: Renderer> ArrowProfile<R> {}

// TODO: determine whether Rc<Node> can be replaced with &Node
/// Renders the node and whole its subtree. Returns the id of `node`
fn render_impl<R: Renderer>(node: Rc<Node>, renderer: &mut R) -> Option<R::BlockId> {
    node.typ(|t| match t {
        NodeType::Terminal(next) => {
            let res = add_node_with_cons(&node, renderer, next, BlockShape::Terminal);
            render_sequence_arrow(res, renderer)
        }
        NodeType::Io(next) => {
            let res = add_node_with_cons(&node, renderer, next, BlockShape::Parallelogram);
            render_sequence_arrow(res, renderer)
        }
        NodeType::Process(next) => {
            let res = add_node_with_cons(&node, renderer, next, BlockShape::Rect);
            render_sequence_arrow(res, renderer)
        }
        NodeType::Decision(crate::nodes::DecisionNode { l, r, next }) => {
            let res = add_node_with_cons(&node, renderer, next, BlockShape::Diamond);
            let left_id = l.clone().and_then(|l| render_impl(l, renderer));
            let right_id = r.clone().and_then(|r| render_impl(r, renderer));

            res.map(|RenderedNodePair { self_id, next_id }| {
                render_arrows(
                    renderer,
                    ArrowProfile::Branch(
                        self_id.clone(),
                        left_id.map(BranchEnds::single),
                        right_id.map(BranchEnds::single),
                        next_id,
                    ),
                );
                self_id
            })
        }
        NodeType::Jump {
            target: _,
            direction: _,
        } => todo!(),
        NodeType::PreconditionLoop(_cycle) => todo!(),
        NodeType::PostconditionLoop { body: _, exit: _ } => todo!(),
    })
}

/// Represent a pair of rendered node and its continuation
#[derive(Debug, Clone)]
struct RenderedNodePair<Id> {
    self_id: Id,
    next_id: Option<Id>,
}
impl<Id> RenderedNodePair<Id> {
    pub fn self_id(self) -> Id {
        self.self_id
    }
}

/// Renders straight arrow from `self` node to the `next`,
/// if the latter is preesent, and returns id of `self`
#[inline(always)]
fn render_sequence_arrow<R: Renderer>(
    node: Option<RenderedNodePair<R::BlockId>>,
    renderer: &mut R,
) -> Option<R::BlockId> {
    node.map(|RenderedNodePair { self_id, next_id }| {
        if let Some(next) = next_id {
            render_arrows(renderer, ArrowProfile::Sequence(self_id.clone(), next));
        }
        self_id
    })
}

/// Adds provided node and its continuation
/// Returns ids of block and its continuation.
#[inline(always)]
fn add_node_with_cons<R: Renderer>(
    node: &Node,
    renderer: &mut R,
    next: &Option<Rc<Node>>,
    shape: BlockShape,
) -> Option<RenderedNodePair<R::BlockId>> {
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
    let next_id = next.clone().and_then(|n| render_impl(n, renderer));
    // if let Some(next) = next.clone() {
    //     render_impl(next, renderer);
    // }
    block_id
        .ok()
        .map(|self_id| RenderedNodePair { self_id, next_id })
}

fn render_arrows<R: Renderer>(renderer: &mut R, profile: ArrowProfile<R>) {
    let res = match profile {
        ArrowProfile::Sequence(prev, next) => renderer.add_arrow(Arrow {
            tip: arrow::ArrowTip::Line,
            shape: arrow::ArrowShape::Straight,
            origin: arrow::ArrowCheckpoint::Block(prev),
            destination: arrow::ArrowCheckpoint::Block(next),
        }),
        // Branch at the end of the flowchart
        ArrowProfile::Branch(_, None, None, None) => Ok(()),
        ArrowProfile::Branch(root, l, r, Some(cons)) => {
            if let Some(left) = l {
                let _ = renderer.add_arrow(Arrow {
                    tip: arrow::ArrowTip::Arrow,
                    shape: arrow::ArrowShape::HorizontalVertical,
                    origin: arrow::ArrowCheckpoint::Block(root.clone()),
                    destination: arrow::ArrowCheckpoint::Block(left.first),
                });
            }
            if let Some(right) = r {
                let _ = renderer.add_arrow(Arrow {
                    tip: arrow::ArrowTip::Arrow,
                    shape: arrow::ArrowShape::HorizontalVertical,
                    origin: arrow::ArrowCheckpoint::Block(root),
                    destination: arrow::ArrowCheckpoint::Block(right.first),
                });
            }
            Ok(())
        }
        _ => Ok(()),
    };

    if let Err(e) = res {
        eprintln!("failed to draw arrow: {e}");
    }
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
