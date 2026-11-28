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
    nodes::{GridLocation, Node, NodeId, NodeType},
    rendering::{
        arrow::{Arrow, ArrowCheckpoint},
        location::RelativeLocation,
    },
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

impl LengthUnit {
    pub fn x(self, measure: f32) -> LengthSpec {
        LengthSpec {
            measure,
            unit: self,
        }
    }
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
    pub id: NodeId,
}

pub trait Renderer {
    fn add_arrow(&mut self, arrow: arrow::Arrow) -> std::io::Result<()>;
    fn add_block(
        &mut self,
        location: location::Location<NodeId>,
        block: Block,
    ) -> std::io::Result<NodeId>;
}

/// Same as [`Renderer`], but also supports
/// removal
pub trait DynamicRenderer: Renderer {}

pub fn render(renderer: &mut impl Renderer, root: Rc<Node>) {
    root.build_graph(GridLocation::default());
    render_impl(root, renderer);
}

#[derive(Debug)]
struct BranchEnds {
    first: NodeId,
    last: NodeId,
}

pub struct BranchInfo {
    left_displacement: RelativeLocation,
    right_displacement: RelativeLocation,
}

impl BranchEnds {
    fn single(node: NodeId) -> Self {
        Self {
            first: node.clone(),
            last: node,
        }
    }
    fn single_opt(node: Option<NodeId>) -> Option<Self> {
        node.map(Self::single)
    }
}

#[derive(Debug)]
enum ArrowProfile {
    /// self, next
    Sequence(NodeId, NodeId),
    /// self, left, right, next
    Branch(
        NodeId,
        Option<BranchEnds>,
        Option<BranchEnds>,
        Option<NodeId>,
    ),
}

impl ArrowProfile {}

// TODO: determine whether Rc<Node> can be replaced with &Node
/// Renders the node and whole its subtree. Returns the id of `node`
fn render_impl<R: Renderer>(node: Rc<Node>, renderer: &mut R) -> Option<NodeId> {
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

            if let Some(next) = next.clone() {
                draw_decision_reconcile_arrows(l.clone(), r.clone(), next, renderer);
            }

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

#[inline(always)]
fn draw_decision_reconcile_arrows(
    l: Option<Rc<Node>>,
    r: Option<Rc<Node>>,
    next: Rc<Node>,
    renderer: &mut impl Renderer,
) {
    let mut dangling_left: Vec<_> = l.map(Node::dangling_nodes).into_iter().flatten().collect();
    let mut dangling_right: Vec<_> = r.map(Node::dangling_nodes).into_iter().flatten().collect();
    // TODO: min and max, don't sort
    dangling_left.sort_unstable_by_key(|n| n.location().x);
    dangling_right.sort_unstable_by_key(|n| n.location().x);
    let leftmost = dangling_left.first().or_else(|| dangling_right.last());
    let rightmost = dangling_left.last().or_else(|| dangling_right.last());

    let (Some(leftmost), Some(rightmost)) = (leftmost, rightmost) else {
        return;
    };
    // create aux point
    let checkpoint = ArrowCheckpoint::Location(location::Location::Relative {
        node: next.id(),
        loc: RelativeLocation {
            shift_x: LengthSpec::ZERO,
            shift_y: LengthUnit::ArrowOffset.x(1.0),
        },
        port: location::Port::North,
    });
    for n in &dangling_left {
        renderer.add_arrow(Arrow {
            tip: arrow::ArrowTip::Line,
            shape: arrow::ArrowShape::VerticalHorizontal,
            origin: ArrowCheckpoint::Block(n.id()),
            destination: checkpoint.clone(),
        });
    }
    for n in &dangling_right {
        renderer.add_arrow(Arrow {
            tip: arrow::ArrowTip::Line,
            shape: arrow::ArrowShape::VerticalHorizontal,
            origin: ArrowCheckpoint::Block(n.id()),
            destination: checkpoint.clone(),
        });
    }
    renderer.add_arrow(Arrow {
        tip: arrow::ArrowTip::Line,
        shape: arrow::ArrowShape::Straight,
        origin: checkpoint,
        destination: ArrowCheckpoint::Block(next.id()),
    });
    // if leftmost.location().x == rightmost.location().x {
    //     // draw one arrow
    // } else {
    //     // draw horizontal line
    // }
}

/// Represent a pair of rendered node and its continuation
#[derive(Debug, Clone)]
struct RenderedNodePair {
    self_id: NodeId,
    next_id: Option<NodeId>,
}
impl RenderedNodePair {
    pub fn self_id(self) -> NodeId {
        self.self_id
    }
}

/// Renders straight arrow from `self` node to the `next`,
/// if the latter is preesent, and returns id of `self`
#[inline(always)]
fn render_sequence_arrow<R: Renderer>(
    node: Option<RenderedNodePair>,
    renderer: &mut R,
) -> Option<NodeId> {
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
) -> Option<RenderedNodePair> {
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
            id: node.id(),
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

fn render_arrows<R: Renderer>(renderer: &mut R, profile: ArrowProfile) {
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
