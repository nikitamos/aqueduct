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

use crate::nodes::{GridLocation, Node, NodeType};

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

#[derive(Debug)]
pub struct RelativeLocation {
    pub shift_x: LengthSpec,
    pub shift_y: LengthSpec,
}

impl RelativeLocation {
    #[doc(alias = "compose")]
    pub fn new(shift_x: LengthSpec, shift_y: LengthSpec) -> Self {
        Self { shift_x, shift_y }
    }
    pub fn node_right(d: f32) -> LengthSpec {
        d * NodeDistanceX
    }
    pub fn node_left(d: f32) -> LengthSpec {
        -d * NodeDistanceX
    }
    pub fn node_above(d: f32) -> LengthSpec {
        d * NodeDistanceY
    }
    pub fn node_below(d: f32) -> LengthSpec {
        -d * NodeDistanceY
    }

    pub fn right(d: f32) -> Self {
        Self::new(Self::node_right(d), LengthSpec::ZERO)
    }
    pub fn left(d: f32) -> Self {
        Self::new(Self::node_left(d), LengthSpec::ZERO)
    }
    pub fn above(d: f32) -> Self {
        Self::new(LengthSpec::ZERO, Self::node_above(d))
    }
    pub fn below(d: f32) -> Self {
        Self::new(LengthSpec::ZERO, Self::node_below(d))
    }
}

#[derive(Debug)]
pub enum Location<Id = ()> {
    Relative {
        node: Id,
        loc: RelativeLocation,
    },
    #[deprecated]
    RelativeGrid {
        node: Id,
        dx: i32,
        dy: i32,
    },
    Grid {
        x: f32,
        y: f32,
    },
}

impl<Id> From<GridLocation> for Location<Id> {
    fn from(GridLocation { x, y }: GridLocation) -> Self {
        Self::Grid {
            x: x as f32,
            y: y as f32,
        }
    }
}

pub enum ArrowTip {
    Line,
    Arrow,
    DotArrow,
}

pub enum ArrowShape {
    Straight,
    HorizontalVertical,
    VerticalHorizontal,
}

impl ArrowShape {
    pub const LEFT_DOWN: Self = Self::HorizontalVertical;
    pub const RIGHT_DOWN: Self = Self::HorizontalVertical;
    pub const LEFT_UP: Self = Self::HorizontalVertical;
    pub const RIGHT_UP: Self = Self::HorizontalVertical;

    pub const DOWN_LEFT: Self = Self::VerticalHorizontal;
    pub const DOWN_RIGHT: Self = Self::VerticalHorizontal;
    pub const UP_LEFT: Self = Self::VerticalHorizontal;
    pub const UP_RIGHT: Self = Self::VerticalHorizontal;
}

pub struct Arrow<BlockId> {
    pub tip: ArrowTip,
    pub shape: ArrowShape,
    pub origin: BlockId,
    pub destination: BlockId,
}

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

// Do we need 'subrenderers' for decisions
// and similar nested constructions?
pub trait Renderer {
    type BlockId: Eq + Clone;
    fn add_arrow(&mut self, arrow: Arrow<Self::BlockId>);
    fn add_block(
        &mut self,
        location: Location<Self::BlockId>,
        block: Block,
    ) -> std::io::Result<Self::BlockId>;
    fn create_scope<'s>(
        &'s self,
        exit: Self::BlockId,
        origin: Location<Self::BlockId>,
        parent: Self::BlockId,
        entrance_shape: ArrowShape,
        entrance_tip: ArrowTip,
    ) -> impl Scope + 's;
    fn create_scope_exit(&self) -> Self::BlockId;
    // fn add_reconcile_node(&mut self, location: Location<Self::BlockId>);
}

pub trait Scope: Renderer {}

/// Same as [`Renderer`], but also supports
/// removal
pub trait DynamicRenderer: Renderer {}

pub fn render(renderer: &mut impl Renderer, root: Rc<Node>) {
    root.build_graph(GridLocation::default());
    render_impl(root, renderer);
}

// TODO: determine whether Rc<Node> can be replaced with &Node
fn render_impl<R: Renderer>(node: Rc<Node>, renderer: &mut R) {
    node.typ(|t| match t {
        NodeType::Terminal(next) => {
            add_node_with_cons(&node, renderer, next, BlockShape::Terminal);
        }
        NodeType::Io(next) => {
            add_node_with_cons(&node, renderer, next, BlockShape::Parallelogram);
        }
        NodeType::Process(next) => {
            add_node_with_cons(&node, renderer, next, BlockShape::Rect);
        }
        NodeType::Decision(crate::nodes::DecisionNode { l, r, next }) => {
            add_node_with_cons(&node, renderer, next, BlockShape::Diamond);
            if let Some(l) = l.clone() {
                render_impl(l, renderer);
            }
            if let Some(r) = r.clone() {
                render_impl(r, renderer);
            }
        }
        NodeType::Jump { target, direction } => todo!(),
        NodeType::PreconditionLoop { body, exit } => todo!(),
        NodeType::PostconditionLoop { body, exit } => todo!(),
    });
}

#[inline(always)]
fn add_node_with_cons<R: Renderer>(
    node: &Node,
    renderer: &mut R,
    next: &Option<Rc<Node>>,
    shape: BlockShape,
) {
    if let Err(e) = renderer.add_block(
        node.location().into(),
        Block {
            text: node.text(),
            shape,
        },
    ) {
        eprintln!("failed to render block: {e}");
    }
    if let Some(next) = next.clone() {
        render_impl(next, renderer);
    }
}

#[non_exhaustive]
pub struct SubtreeLayout<BlockId> {
    pub first: BlockId,
    pub last: BlockId,
    pub next_location: Location<BlockId>,
}

/// Lays out proper subtree of given node, placing the node itself
/// at `location`.
/// Returns the last node in the subtree and location where the following
/// node should be placed.
#[rustfmt::skip]
#[deprecated="subtree layout is handled by nodes themselves"]
fn lay_subtree<R: Renderer>(
    node: &Node,
    renderer: &mut R,
    location: Location<R::BlockId>,
) -> SubtreeLayout<R::BlockId> {
    let (shape, next_loc) = node.typ(|t| {
        match t {
            NodeType::Terminal(_) => (BlockShape::Terminal, RelativeLocation::below(1.0)),
            NodeType::Io(_) => (BlockShape::Parallelogram, RelativeLocation::below(1.0)),
            NodeType::Process(_) => (BlockShape::Rect, RelativeLocation::below(1.0)),
            NodeType::Decision(decision) => todo!(),
            NodeType::Jump { target, direction } => todo!(),
            NodeType::PreconditionLoop { body, exit } => todo!(),
            NodeType::PostconditionLoop { body, exit } => todo!(),
        }
    }); // For some reason (probably a bug) rustfmt doesn't insert closing brace here
    let node = renderer
        .add_block(
            location,
            Block {
                text: node.text(),
                shape,
            },
        )
        .expect("renderer failed");
    SubtreeLayout {
        first: node.clone(),
        last: node.clone(),
        next_location: Location::Relative {
            node,
            loc: next_loc,
        }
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
