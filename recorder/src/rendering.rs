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
        arrow::{Arrow, ArrowCheckpoint, ArrowShape, ArrowTip},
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

pub mod arrow;
pub mod location;

#[derive(Debug, Clone, Copy)]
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

impl BlockShape {
    /// Returns size of block specified by GOST 19.003-80
    /// in the (width, height) format
    pub fn gost_size(&self) -> (LengthSpec, LengthSpec) {
        let (b, a) = (1.0 * SizeB, 1.0 * SizeA);
        match self {
            BlockShape::Rect => (b, a),
            BlockShape::Terminal => (b, 0.5 * SizeA),
            BlockShape::Parallelogram => (b, a),
            // Not specified
            BlockShape::ChamferedRectUp => (b, a),
            BlockShape::ChamferedRectDown => (b, a),
            BlockShape::Diamond => (b, a),
            BlockShape::Circle => (0.5 * SizeA, 0.5 * SizeA),
            BlockShape::Invisible => (LengthSpec::ZERO, LengthSpec::ZERO),
        }
    } 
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
enum ArrowProfile<'a> {
    /// self, next
    Sequence(NodeId, NodeId),
    /// self, left, right, next
    Branch(&'a Node, Option<&'a Node>, Option<&'a Node>),
}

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
            let _left_id = l.clone().and_then(|l| render_impl(l, renderer));
            let _right_id = r.clone().and_then(|r| render_impl(r, renderer));

            if let Some(next) = next.clone() {
                draw_decision_reconcile_arrows(&node, l.clone(), r.clone(), next, renderer);
            }

            res.map(
                |RenderedNodePair {
                     self_id,
                     next_id: _,
                 }| {
                    render_arrows(
                        renderer,
                        ArrowProfile::Branch(&node, l.as_deref(), r.as_deref()),
                    );
                    self_id
                },
            )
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
    decision: &Rc<Node>,
    l: Option<Rc<Node>>,
    r: Option<Rc<Node>>,
    next: Rc<Node>,
    renderer: &mut impl Renderer,
) {
    let has_left_branch = l.is_some();
    let mut dangling_left: Vec<_> = match l {
        Some(branch) => branch.dangling_nodes().collect(),
        // Empty left branch: the decision is the end of that branch. It must
        // still be connected to the merge point.
        None => vec![Rc::clone(decision)],
    };
    let mut dangling_right: Vec<_> = match r {
        Some(branch) => branch.dangling_nodes().collect(),
        None if has_left_branch => vec![Rc::clone(decision)],
        None => Vec::new(),
    };
    // TODO: min and max, don't sort
    dangling_left.sort_unstable_by_key(|n| n.location().x);
    dangling_right.sort_unstable_by_key(|n| n.location().x);
    let leftmost = dangling_left.first().or_else(|| dangling_right.last());
    let rightmost = dangling_left.last().or_else(|| dangling_right.last());

    let (Some(_leftmost), Some(_rightmost)) = (leftmost, rightmost) else {
        return;
    };

    // Here and in [`create_reconcile_arrow`] we assume that right
    // checkpoint is higher than left
    let right_checkpoint = ArrowCheckpoint::Location(location::Location::Relative {
        node: next.id(),
        loc: RelativeLocation::above_len(1.0, LengthUnit::ArrowOffset),
        port: location::Port::North,
    });
    let left_checkpoint = ArrowCheckpoint::Location(location::Location::Relative {
        node: next.id(),
        loc: RelativeLocation::above_len(2.0, LengthUnit::ArrowOffset),
        port: location::Port::North,
    });

    let dest_x = next.location().x;
    for n in &dangling_left {
        let _ = renderer.add_arrow(create_reconcile_arrow(
            n,
            dest_x,
            &left_checkpoint,
            &right_checkpoint,
        ));
    }
    for n in &dangling_right {
        let _ = renderer.add_arrow(create_reconcile_arrow(
            n,
            dest_x,
            &left_checkpoint,
            &right_checkpoint,
        ));
    }
    let _ = renderer.add_arrow(Arrow {
        tip: ArrowTip::Line,
        shape: ArrowShape::Straight,
        origin: left_checkpoint,
        destination: ArrowCheckpoint::Block(next.id()),
    });
}

#[inline]
fn create_reconcile_arrow(
    origin: &Node,
    dest_x: i32,
    left_dest: &ArrowCheckpoint,
    right_dest: &ArrowCheckpoint,
) -> Arrow {
    let (tip, shape, destination) = match origin.location().x.cmp(&dest_x) {
        std::cmp::Ordering::Less => (
            ArrowTip::Line,
            ArrowShape::VerticalHorizontal,
            left_dest.clone(),
        ),
        std::cmp::Ordering::Equal => (ArrowTip::Line, ArrowShape::Straight, right_dest.clone()),
        std::cmp::Ordering::Greater => (
            ArrowTip::DotArrow,
            ArrowShape::VerticalHorizontal,
            right_dest.clone(),
        ),
    };
    Arrow {
        tip,
        shape,
        origin: ArrowCheckpoint::Block(origin.id()),
        destination,
    }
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
            render_arrows(renderer, ArrowProfile::Sequence(self_id, next));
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
            text: node.text(),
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
            tip: ArrowTip::Line,
            shape: ArrowShape::Straight,
            origin: arrow::ArrowCheckpoint::Block(prev),
            destination: arrow::ArrowCheckpoint::Block(next),
        }),
        // Branch at the end of the flowchart
        ArrowProfile::Branch(_, None, None) => Ok(()),
        ArrowProfile::Branch(root, l, r) => {
            // FIXME: make arrow straight when the brach block is directly under decision
            if let Some(left) = l {
                let (tip, shape) = sideway_down_arrow(root.location().x, left.location().x);
                let _ = renderer.add_arrow(Arrow {
                    tip,
                    shape,
                    origin: arrow::ArrowCheckpoint::Block(root.id()),
                    destination: arrow::ArrowCheckpoint::Block(left.id()),
                });
            }
            if let Some(right) = r {
                let (tip, shape) = sideway_down_arrow(root.location().x, right.location().x);
                let _ = renderer.add_arrow(Arrow {
                    tip,
                    shape,
                    origin: arrow::ArrowCheckpoint::Block(root.id()),
                    destination: arrow::ArrowCheckpoint::Block(right.id()),
                });
            }
            Ok(())
        }
    };

    if let Err(e) = res {
        eprintln!("failed to draw arrow: {e}");
    }
}

fn sideway_down_arrow(origin_x: i32, dest_x: i32) -> (ArrowTip, ArrowShape) {
    match origin_x.cmp(&dest_x) {
        std::cmp::Ordering::Less => (ArrowTip::Line, ArrowShape::HorizontalVertical),
        std::cmp::Ordering::Equal => (ArrowTip::Line, ArrowShape::Straight),
        std::cmp::Ordering::Greater => (ArrowTip::Arrow, ArrowShape::HorizontalVertical),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recorder::FlowchartRecorder;
    use rstest::rstest;
    use std::io;

    #[derive(Debug)]
    struct RecordedBlock {
        location: location::Location<NodeId>,
        text: String,
        shape: BlockShape,
    }

    #[derive(Debug)]
    struct RecordedArrow {
        tip: ArrowTip,
        shape: ArrowShape,
        origin: ArrowCheckpoint,
        destination: ArrowCheckpoint,
    }

    #[derive(Debug, Default)]
    struct RecordingRenderer {
        blocks: Vec<RecordedBlock>,
        arrows: Vec<RecordedArrow>,
    }

    impl Renderer for RecordingRenderer {
        fn add_arrow(&mut self, arrow: arrow::Arrow) -> io::Result<()> {
            self.arrows.push(RecordedArrow {
                tip: arrow.tip,
                shape: arrow.shape,
                origin: arrow.origin,
                destination: arrow.destination,
            });
            Ok(())
        }

        fn add_block(
            &mut self,
            location: location::Location<NodeId>,
            block: Block,
        ) -> io::Result<NodeId> {
            self.blocks.push(RecordedBlock {
                location,
                text: block.text,
                shape: block.shape,
            });
            Ok(block.id)
        }
    }

    fn render_flowchart(recorder: FlowchartRecorder) -> (Rc<Node>, RecordingRenderer) {
        let root = recorder.collect_to_node().expect("flowchart must not be empty");
        let mut renderer = RecordingRenderer::default();
        render(&mut renderer, Rc::clone(&root));
        (root, renderer)
    }

    fn block_id(checkpoint: &ArrowCheckpoint) -> Option<NodeId> {
        match checkpoint {
            ArrowCheckpoint::Block(id) => Some(*id),
            ArrowCheckpoint::Location(_) => None,
        }
    }

    #[rstest]
    #[case(BlockShape::Rect, (1.0 * SizeB, 1.0 * SizeA))]
    #[case(BlockShape::Terminal, (1.0 * SizeB, 0.5 * SizeA))]
    #[case(BlockShape::Parallelogram, (1.0 * SizeB, 1.0 * SizeA))]
    #[case(BlockShape::ChamferedRectUp, (1.0 * SizeB, 1.0 * SizeA))]
    #[case(BlockShape::ChamferedRectDown, (1.0 * SizeB, 1.0 * SizeA))]
    #[case(BlockShape::Diamond, (1.0 * SizeB, 1.0 * SizeA))]
    #[case(BlockShape::Circle, (0.5 * SizeA, 0.5 * SizeA))]
    fn gost_sizes_match_shapes(#[case] shape: BlockShape, #[case] expected: (LengthSpec, LengthSpec)) {
        // Arrange / Act
        let actual = shape.gost_size();

        // Assert
        assert_eq!(actual.0.measure, expected.0.measure);
        assert_eq!(actual.1.measure, expected.1.measure);
        assert_eq!(
            std::mem::discriminant(&actual.0.unit),
            std::mem::discriminant(&expected.0.unit)
        );
        assert_eq!(
            std::mem::discriminant(&actual.1.unit),
            std::mem::discriminant(&expected.1.unit)
        );
    }

    #[test]
    fn invisible_shape_has_zero_size() {
        // Arrange / Act
        let (width, height) = BlockShape::Invisible.gost_size();

        // Assert
        assert_eq!(width.measure, 0.0);
        assert_eq!(height.measure, 0.0);
    }

    #[test]
    fn length_spec_helpers_and_debug_are_consistent() {
        // Arrange / Act
        let length = LengthUnit::SizeA.x(2.5);
        let multiplied = 3.0 * LengthUnit::NodeDistanceY;

        // Assert
        assert_eq!(length.measure, 2.5);
        assert_eq!(multiplied.measure, 3.0);
        assert!(format!("{length:?}").contains("<A>"));
        assert_eq!(LengthSpec::ZERO.measure, 0.0);
        assert!(format!("{:?}", LengthUnit::NodeDistanceX).contains("<DX>"));
    }

    #[test]
    fn size_settings_default_and_conversions() {
        // Arrange
        let settings = SizeSettings::default();

        // Act / Assert
        assert_eq!(settings.size_a, 20.0);
        assert_eq!(settings.size_b, 10.0);
        assert_eq!(settings.to_mm(1.0 * SizeA), 20.0);
        assert_eq!(settings.to_mm(1.0 * SizeB), 10.0);
        assert_eq!(settings.to_mm(1.0 * NodeDistanceX), 48.0);
        assert_eq!(settings.to_mm(1.0 * NodeDistanceY), 30.0);
        assert_eq!(settings.to_mm(1.0 * ArrowOffset), 2.0);
    }

    #[test]
    fn render_sequence_places_blocks_and_straight_arrows() {
        // Arrange
        let mut recorder = FlowchartRecorder::new();
        recorder.add_terminal("start").add_io("input").add_process("work");

        // Act
        let (_root, renderer) = render_flowchart(recorder);

        // Assert
        assert_eq!(renderer.blocks.len(), 3);
        assert_eq!(renderer.blocks[0].text, "start");
        assert!(matches!(
            renderer.blocks[0].location,
            location::Location::Grid { x: 0.0, y: 0.0 }
        ));
        assert!(matches!(
            renderer.blocks[2].location,
            location::Location::Grid { x: 0.0, y: 2.0 }
        ));
        assert_eq!(renderer.arrows.len(), 2);
        assert!(renderer
            .arrows
            .iter()
            .all(|arrow| matches!(arrow.tip, ArrowTip::Line)
                && matches!(arrow.shape, ArrowShape::Straight)));
    }

    #[test]
    fn render_decision_draws_branch_arrows_with_side_dependent_shapes() {
        // Arrange
        let mut left = FlowchartRecorder::new();
        left.add_process("left");
        let mut right = FlowchartRecorder::new();
        right.add_process("right");
        let mut recorder = FlowchartRecorder::new();
        recorder.add_decision("condition", left.collect_to_node(), right.collect_to_node());

        // Act
        let (_root, renderer) = render_flowchart(recorder);

        // Assert
        assert_eq!(renderer.blocks.len(), 3);
        assert_eq!(renderer.arrows.len(), 2);
        let left_arrow = renderer
            .arrows
            .iter()
            .find(|arrow| matches!(arrow.shape, ArrowShape::Straight))
            .expect("left branch arrow must be straight");
        assert!(matches!(left_arrow.tip, ArrowTip::Line));
        let right_arrow = renderer
            .arrows
            .iter()
            .find(|arrow| matches!(arrow.shape, ArrowShape::HorizontalVertical))
            .expect("right branch arrow must have a bend");
        assert!(matches!(right_arrow.tip, ArrowTip::Line));
    }

    #[test]
    fn render_decision_withboth_empty_branches_is_connected_to_next() {
        // Arrange
        let mut recorder = FlowchartRecorder::new();
        recorder.add_decision("condition", None, None).add_terminal("end");

        // Act
        let (_root, renderer) = render_flowchart(recorder);

        // Assert
        assert_eq!(renderer.blocks.len(), 2);
        assert_eq!(renderer.arrows.len(), 2);
        assert!(renderer.arrows.iter().any(|arrow| {
            matches!(arrow.origin, ArrowCheckpoint::Block(_))
                && matches!(arrow.destination, ArrowCheckpoint::Location(_))
        }));
        assert!(renderer.arrows.iter().any(|arrow| {
            matches!(arrow.origin, ArrowCheckpoint::Location(_))
                && matches!(arrow.destination, ArrowCheckpoint::Block(_))
        }));
    }

    #[test]
    fn render_decision_with_one_empty_branch_connects_decision_to_merge() {
        // Arrange
        let mut right = FlowchartRecorder::new();
        right.add_process("right");
        let mut recorder = FlowchartRecorder::new();
        recorder
            .add_decision("condition", None, right.collect_to_node())
            .add_terminal("end");

        // Act
        let (root, renderer) = render_flowchart(recorder);

        // Assert
        assert_eq!(renderer.blocks.len(), 3);
        assert_eq!(renderer.arrows.len(), 4);
        assert!(renderer.arrows.iter().any(|arrow| {
            matches!(arrow.origin, ArrowCheckpoint::Block(id) if id == root.id())
                && matches!(arrow.destination, ArrowCheckpoint::Location(_))
        }));
    }

    #[test]
    fn nested_empty_decision_is_returned_as_dangling_branch() {
        // Arrange
        let inner = {
            let mut recorder = FlowchartRecorder::new();
            recorder.add_decision("inner", None, None);
            recorder.collect_to_node().unwrap()
        };
        let inner_id = inner.id();
        let mut right = FlowchartRecorder::new();
        right.add_process("right");
        let mut recorder = FlowchartRecorder::new();
        recorder
            .add_decision("outer", Some(inner), right.collect_to_node())
            .add_terminal("end");

        // Act
        let (_root, renderer) = render_flowchart(recorder);

        // Assert
        assert!(renderer.arrows.iter().any(|arrow| {
            matches!(arrow.origin, ArrowCheckpoint::Block(id) if id == inner_id)
        }));
    }

    #[test]
    fn nested_decision_continuation_does_not_overlap() {
        // Arrange
        let inner = {
            let mut recorder = FlowchartRecorder::new();
            recorder
                .add_decision("inner", None, None)
                .add_process("inner next");
            recorder.collect_to_node().unwrap()
        };
        let inner_next_location = inner.next().unwrap().location();
        let mut right = FlowchartRecorder::new();
        right.add_process("right");
        let mut recorder = FlowchartRecorder::new();
        recorder
            .add_decision("outer", Some(inner), right.collect_to_node())
            .add_terminal("outer next");

        // Act
        let root = recorder.collect_to_node().unwrap();
        root.build_graph(GridLocation::default());

        // Assert
        let inner_next_location_after = root
            .typ(|typ| match typ {
                NodeType::Decision(decision) => {
                    let branch = decision.l.as_ref().unwrap();
                    branch.next().unwrap().location()
                }
                _ => unreachable!(),
            });
        assert_ne!(inner_next_location_after, inner_next_location);
        assert!(inner_next_location_after.y >= 2);
    }

    #[rstest]
    #[case(0, 1, ArrowTip::Line, ArrowShape::HorizontalVertical)]
    #[case(0, 0, ArrowTip::Line, ArrowShape::Straight)]
    #[case(1, 0, ArrowTip::Arrow, ArrowShape::HorizontalVertical)]
    fn branch_arrow_direction_depends_on_relative_position(
        #[case] origin_x: i32,
        #[case] destination_x: i32,
        #[case] expected_tip: ArrowTip,
        #[case] expected_shape: ArrowShape,
    ) {
        // Arrange / Act
        let (tip, shape) = sideway_down_arrow(origin_x, destination_x);

        // Assert
        assert_eq!(tip, expected_tip);
        assert_eq!(shape, expected_shape);
    }

    #[test]
    fn rendered_node_pair_exposes_self_id() {
        // Arrange
        let pair = RenderedNodePair {
            self_id: 42,
            next_id: Some(43),
        };

        // Act / Assert
        assert_eq!(pair.self_id(), 42);
    }

    #[test]
    fn decision_without_branches_or_continuation_renders_without_arrows() {
        // Arrange
        let mut recorder = FlowchartRecorder::new();
        recorder.add_decision("condition", None, None);

        // Act
        let (_root, renderer) = render_flowchart(recorder);

        // Assert
        assert_eq!(renderer.blocks.len(), 1);
        assert!(renderer.arrows.is_empty());
    }

    #[test]
    fn block_id_extracts_only_block_checkpoints() {
        // Arrange
        let block = ArrowCheckpoint::Block(7);
        let location = ArrowCheckpoint::Location(location::Location::Grid { x: 0.0, y: 0.0 });

        // Act / Assert
        assert_eq!(block_id(&block), Some(7));
        assert_eq!(block_id(&location), None);
    }
}
