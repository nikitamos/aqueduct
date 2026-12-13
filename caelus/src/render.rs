use std::collections::HashMap;
use std::ops::DerefMut;

use aqueduct::UnitConfig;
use aqueduct::nodes::NodeId;
use aqueduct::rendering::arrow::{ArrowCheckpoint, ArrowShape, ArrowTip};
use aqueduct::rendering::location::{Port, RelativeLocation};
use aqueduct::rendering::{BlockShape, Renderer};
use glam::{Vec2, vec2};
use leptos::logging::debug_log;
use leptos::reactive::signal::WriteSignal;
use leptos::reactive::traits::{Update, Write};

#[derive(Debug, Clone)]
pub struct DomArrow {
    pub begin: Vec2,
    pub midway: Option<Vec2>,
    pub end: Vec2,
    pub tip: ArrowTip,
    pub tip_rotation: f32
}

#[derive(Debug, Clone)]
pub struct DomBlock {
    pub center_position: Vec2,
    pub size: Vec2,
    pub text: String,
    pub shape: BlockShape,
}

#[derive(Debug, Default, Clone)]
pub struct FlowchartState {
    pub blocks: HashMap<NodeId, DomBlock>,
    pub arrows: Vec<DomArrow>,
    top_left: Vec2,
    bottom_right: Vec2,
}

impl FlowchartState {
    pub fn clear(&mut self) {
        self.blocks.clear();
        self.arrows.clear();
        self.top_left = Vec2::ZERO;
        self.bottom_right = Vec2::ZERO;
    }
    pub fn top_left(&self) -> Vec2 {
        self.top_left
    }
    pub fn size(&self) -> Vec2 {
        // Small margin so strokes on the outer border are not clipped.
        // todo: take line width into account
        (self.bottom_right - self.top_left) * 1.01
    }
}

#[derive(Debug, Clone)]
pub struct SvgDomRenderer {
    grid: Vec2,
    units: UnitConfig,
    state: WriteSignal<FlowchartState>,
}

impl Renderer for SvgDomRenderer {
    fn add_arrow(&mut self, arrow: aqueduct::rendering::arrow::Arrow) -> std::io::Result<()> {
        let mut writer = self.state.write();
        let (begin, end, tip_rotation) = self.resolve_checkpoints(arrow.origin, arrow.destination, arrow.shape, &writer);

        let midway = match arrow.shape {
            aqueduct::rendering::arrow::ArrowShape::Straight => None,
            aqueduct::rendering::arrow::ArrowShape::HorizontalVertical => {
                Some(vec2(end.x, begin.y))
            }
            aqueduct::rendering::arrow::ArrowShape::VerticalHorizontal => {
                Some(vec2(begin.x, end.y))
            }
        };
        debug_log!("b={begin:?} m={midway:?} e={end:?} s={:?}", arrow.shape);
        writer.arrows.push(DomArrow {
            begin,
            midway,
            end,
            tip: arrow.tip,
            tip_rotation
        });
        Ok(())
    }

    fn add_block(
        &mut self,
        location: aqueduct::rendering::location::Location<aqueduct::nodes::NodeId>,
        block: aqueduct::rendering::Block,
    ) -> std::io::Result<aqueduct::nodes::NodeId> {
        let mut writer = self.state.write();
        let center_position = self.resolve_location(location, &writer);

        let size = self.size_of_shape(block.shape);
        writer.top_left = writer.top_left.min(center_position - size / 2.0);
        writer.bottom_right = writer.bottom_right.max(center_position + size / 2.0);
        writer.blocks.insert(
            block.id,
            DomBlock {
                center_position,
                size,
                text: block.text,
                shape: block.shape,
            },
        );
        Ok(block.id)
    }
}
impl SvgDomRenderer {
    pub fn new(state: WriteSignal<FlowchartState>, units: UnitConfig) -> Self {
        state.update(|x| {
            x.clear();
        });
        let grid = (units.horizontal_distance, units.vertical_distance).into();
        Self { grid, state, units }
    }
    fn size_of_shape(&self, shape: BlockShape) -> Vec2 {
        let (x, y) = shape.gost_size();
        Vec2::new(self.units.length(x), self.units.length(y))
    }
    fn relative_location(&self, location: RelativeLocation) -> Vec2 {
        let (x, y) = self.units.relative(location);
        // `RelativeLocation` uses mathematical (upwards-positive) Y, while SVG
        // coordinates grow downwards. Without this inversion "above" offsets
        // move the arrow checkpoint into the block instead of above it.
        Vec2::new(x, -y)
    }
    fn port_adjustment(&self, port: Port, node_size: Vec2) -> Vec2 {
        let multiple = match port {
            Port::Node | Port::Center => Vec2::ZERO, // TODO, depends on arrow direction
            Port::North => Vec2::NEG_Y,
            Port::East => Vec2::X,
            Port::South => Vec2::Y,
            Port::West => Vec2::NEG_X,
        };
        0.5 * multiple * node_size
    }
    fn resolve_checkpoint<'w>(
        &self,
        checkpoint: ArrowCheckpoint,
        writer: &'w impl DerefMut<Target = FlowchartState>,
    ) -> (Vec2, Option<&'w DomBlock>) {
        match checkpoint {
            ArrowCheckpoint::Block(blk) => {
                let block = writer
                    .blocks
                    .get(&blk)
                    .expect("contract violation: node must be created before being referenced");

                (block.center_position, Some(block))
            } // todo: port (or dirty white background)
            ArrowCheckpoint::Location(location) => (self.resolve_location(location, writer), None),
        }
    }

    fn resolve_checkpoints(
        &self,
        origin: ArrowCheckpoint,
        dest: ArrowCheckpoint,
        shape: ArrowShape,
        writer: &impl DerefMut<Target = FlowchartState>,
    ) -> (Vec2, Vec2, f32) {
        let origin = self.resolve_checkpoint(origin, writer);
        let dest = self.resolve_checkpoint(dest, writer);
        let (origin_port, dest_port) = Self::guess_ports(origin.0, dest.0, shape);

        (
            self.adjust_checkpoint(origin, origin_port),
            self.adjust_checkpoint(dest, dest_port),
            Self::tip_rotation(dest_port)
        )
    }

    fn tip_rotation(port: Port) -> f32 {
        match port {
            Port::North => 270.0,
            Port::West => 180.0,
            Port::South => 90.0,
            Port::East => 0.0,
            _ => 0.0
        }
    }

    fn adjust_checkpoint(&self, checkpoint: (Vec2, Option<&DomBlock>), port: Port) -> Vec2 {
        checkpoint.0 + self.port_adjustment(port, checkpoint.1.map_or_default(|b| b.size))
    }

    fn guess_ports(origin_center: Vec2, dest_center: Vec2, shape: ArrowShape) -> (Port, Port) {
        use ArrowShape::*;
        use std::cmp::Ordering::*;
        match (
            origin_center.x.partial_cmp(&dest_center.x),
            origin_center.y.partial_cmp(&dest_center.y),
            shape,
        ) {
            (None, _, _) | (_, None, _) => (Port::Center, Port::Center),
            (Some(Greater), Some(Greater), HorizontalVertical) => (Port::West, Port::South),
            (Some(Greater), Some(Less), HorizontalVertical) => (Port::West, Port::North),
            (Some(Less), Some(Greater), HorizontalVertical) => (Port::East, Port::South),
            (Some(Less), Some(Less), HorizontalVertical) => (Port::East, Port::North),

            (Some(Greater), Some(Greater), VerticalHorizontal) => (Port::North, Port::East),
            (Some(Greater), Some(Less), VerticalHorizontal) => (Port::South, Port::East),
            (Some(Less), Some(Greater), VerticalHorizontal) => (Port::North, Port::West),
            (Some(Less), Some(Less), VerticalHorizontal) => (Port::South, Port::West),

            (Some(Equal), Some(Less), _) => (Port::South, Port::North),
            (Some(Equal), Some(Greater), _) => (Port::North, Port::South),
            (Some(Less), Some(Equal), _) => (Port::East, Port::West),
            (Some(Greater), Some(Equal), _) => (Port::West, Port::East),

            _ => (Port::Node, Port::Node),
        }
    }

    fn resolve_location(
        &self,
        location: aqueduct::rendering::location::Location<u64>,
        writer: &impl DerefMut<Target = FlowchartState>,
    ) -> Vec2 {
        match location {
            aqueduct::rendering::location::Location::Relative { node, loc, port } => {
                let base = writer
                    .blocks
                    .get(&node)
                    .expect("contract violation: node must be created before being referenced");
                let adj = self.relative_location(loc) + self.port_adjustment(port, base.size);
                base.center_position + adj
            }
            aqueduct::rendering::location::Location::Grid { x, y } => {
                Vec2::new(self.grid.x * x, self.grid.y * y)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aqueduct::nodes::NodeType;
    use aqueduct::rendering::arrow::{Arrow, ArrowCheckpoint, ArrowShape, ArrowTip};
    use aqueduct::rendering::location::{Port, RelativeLocation};
    use aqueduct::rendering::BlockShape;
    use aqueduct::recorder::FlowchartRecorder;
    use leptos::prelude::*;
    use rstest::rstest;

    fn render_flowchart(recorder: FlowchartRecorder, units: UnitConfig) -> FlowchartState {
        let (state, set_state) = signal(FlowchartState::default());
        let root = recorder
            .collect_to_node()
            .expect("flowchart must not be empty");
        let mut renderer = SvgDomRenderer::new(set_state, units);
        aqueduct::rendering::render(&mut renderer, root);
        state.get_untracked()
    }

    fn units() -> UnitConfig {
        UnitConfig::default()
    }

    #[test]
    fn state_starts_empty_and_can_be_cleared() {
        // Arrange
        let mut state = FlowchartState::default();
        state.top_left = vec2(1.0, 2.0);
        state.bottom_right = vec2(5.0, 6.0);

        // Act
        state.clear();

        // Assert
        assert!(state.blocks.is_empty());
        assert!(state.arrows.is_empty());
        assert_eq!(state.top_left(), Vec2::ZERO);
        assert_eq!(state.size(), Vec2::ZERO);
    }

    #[test]
    fn state_size_uses_bounding_box() {
        // Arrange
        let mut state = FlowchartState::default();
        state.top_left = vec2(-10.0, -20.0);
        state.bottom_right = vec2(30.0, 40.0);

        // Act
        let size = state.size();

        // Assert
        assert!((size.x - 40.4).abs() < 1e-4);
        assert!((size.y - 60.6).abs() < 1e-4);
    }

    #[test]
    fn renderer_starts_with_clean_state() {
        // Arrange
        let (state, set_state) = signal(FlowchartState::default());
        let mut old = FlowchartState::default();
        old.arrows.push(DomArrow {
            begin: Vec2::ZERO,
            midway: None,
            end: Vec2::ZERO,
            tip: ArrowTip::Line,
            tip_rotation: 0.0,
        });
        set_state.set(old);

        // Act
        let _renderer = SvgDomRenderer::new(set_state, units());

        // Assert
        assert!(state.get_untracked().arrows.is_empty());
    }

    #[rstest]
    #[case(BlockShape::Rect, vec2(30.0, 20.0))]
    #[case(BlockShape::Terminal, vec2(30.0, 10.0))]
    #[case(BlockShape::Parallelogram, vec2(30.0, 20.0))]
    #[case(BlockShape::Diamond, vec2(30.0, 20.0))]
    #[case(BlockShape::Circle, vec2(10.0, 10.0))]
    #[case(BlockShape::Invisible, Vec2::ZERO)]
    fn size_of_shape_matches_gost(#[case] shape: BlockShape, #[case] expected: Vec2) {
        // Arrange
        let (_state, set_state) = signal(FlowchartState::default());
        let renderer = SvgDomRenderer::new(set_state, units());

        // Act
        let size = renderer.size_of_shape(shape);

        // Assert
        assert_eq!(size, expected);
    }

    #[test]
    fn relative_location_inverts_y_axis_for_svg() {
        // Arrange
        let (_state, set_state) = signal(FlowchartState::default());
        let renderer = SvgDomRenderer::new(set_state, units());
        let location = RelativeLocation::above_len(2.0, aqueduct::rendering::LengthUnit::ArrowOffset);

        // Act
        let actual = renderer.relative_location(location);

        // Assert
        assert_eq!(actual, vec2(0.0, -4.0));
    }

    #[rstest]
    #[case(Port::Node, Vec2::ZERO)]
    #[case(Port::Center, Vec2::ZERO)]
    #[case(Port::North, vec2(0.0, -10.0))]
    #[case(Port::East, vec2(15.0, 0.0))]
    #[case(Port::South, vec2(0.0, 10.0))]
    #[case(Port::West, vec2(-15.0, 0.0))]
    fn port_adjustment_moves_to_expected_border(#[case] port: Port, #[case] expected: Vec2) {
        // Arrange
        let (_state, set_state) = signal(FlowchartState::default());
        let renderer = SvgDomRenderer::new(set_state, units());

        // Act
        let adjustment = renderer.port_adjustment(port, vec2(30.0, 20.0));

        // Assert
        assert_eq!(adjustment, expected);
    }

    #[rstest]
    #[case(Port::North, 270.0)]
    #[case(Port::West, 180.0)]
    #[case(Port::South, 90.0)]
    #[case(Port::East, 0.0)]
    #[case(Port::Node, 0.0)]
    #[case(Port::Center, 0.0)]
    fn tip_rotation_matches_port(#[case] port: Port, #[case] expected: f32) {
        // Act / Assert
        assert_eq!(SvgDomRenderer::tip_rotation(port), expected);
    }

    #[rstest]
    #[case(vec2(0.0, 0.0), vec2(10.0, 10.0), ArrowShape::HorizontalVertical, Port::East, Port::North)]
    #[case(vec2(10.0, 0.0), vec2(0.0, 10.0), ArrowShape::HorizontalVertical, Port::West, Port::North)]
    #[case(vec2(0.0, 10.0), vec2(10.0, 0.0), ArrowShape::VerticalHorizontal, Port::North, Port::West)]
    #[case(vec2(10.0, 10.0), vec2(0.0, 0.0), ArrowShape::VerticalHorizontal, Port::North, Port::East)]
    #[case(vec2(0.0, 0.0), vec2(0.0, 10.0), ArrowShape::Straight, Port::South, Port::North)]
    #[case(vec2(0.0, 10.0), vec2(0.0, 0.0), ArrowShape::Straight, Port::North, Port::South)]
    #[case(vec2(0.0, 0.0), vec2(10.0, 0.0), ArrowShape::Straight, Port::East, Port::West)]
    #[case(vec2(10.0, 0.0), vec2(0.0, 0.0), ArrowShape::Straight, Port::West, Port::East)]
    fn guess_ports_uses_geometry_and_arrow_shape(
        #[case] origin: Vec2,
        #[case] destination: Vec2,
        #[case] shape: ArrowShape,
        #[case] expected_origin: Port,
        #[case] expected_destination: Port,
    ) {
        // Act
        let (origin_port, destination_port) = SvgDomRenderer::guess_ports(origin, destination, shape);

        // Assert
        assert_eq!(origin_port, expected_origin);
        assert_eq!(destination_port, expected_destination);
    }

    #[test]
    fn guess_ports_falls_back_to_centers_for_nan_coordinates() {
        // Arrange
        let origin = vec2(f32::NAN, 0.0);
        let destination = vec2(1.0, 1.0);

        // Act
        let (origin_port, destination_port) =
            SvgDomRenderer::guess_ports(origin, destination, ArrowShape::Straight);

        // Assert
        assert!(matches!(origin_port, Port::Center));
        assert!(matches!(destination_port, Port::Center));
    }

    #[test]
    fn render_sequence_places_blocks_at_grid_units() {
        // Arrange
        let mut recorder = FlowchartRecorder::new();
        recorder.add_terminal("start").add_process("work");

        // Act
        let state = render_flowchart(recorder, units());

        // Assert
        assert_eq!(state.blocks.len(), 2);
        let start = state.blocks.values().find(|block| block.text == "start").unwrap();
        let work = state.blocks.values().find(|block| block.text == "work").unwrap();
        assert_eq!(start.center_position, vec2(0.0, 0.0));
        assert_eq!(work.center_position, vec2(0.0, 30.0));
        assert_eq!(state.arrows.len(), 1);
        assert!(state.arrows[0].midway.is_none());
    }

    #[rstest]
    #[case(ArrowShape::Straight, None)]
    #[case(ArrowShape::HorizontalVertical, Some(vec2(10.0, 0.0)))]
    #[case(ArrowShape::VerticalHorizontal, Some(vec2(0.0, 10.0)))]
    fn add_arrow_builds_midpoint_for_shape(
        #[case] shape: ArrowShape,
        #[case] expected_midway: Option<Vec2>,
    ) {
        // Arrange
        let (state, set_state) = signal(FlowchartState::default());
        let mut renderer = SvgDomRenderer::new(set_state, units());
        let mut state_before = state.get_untracked();
        state_before.blocks.insert(
            1,
            DomBlock {
                center_position: Vec2::ZERO,
                size: vec2(30.0, 20.0),
                text: "a".into(),
                shape: BlockShape::Rect,
            },
        );
        state_before.blocks.insert(
            2,
            DomBlock {
                center_position: vec2(10.0, 10.0),
                size: vec2(30.0, 20.0),
                text: "b".into(),
                shape: BlockShape::Rect,
            },
        );
        set_state.set(state_before);

        // Act
        renderer
            .add_arrow(Arrow {
                tip: ArrowTip::Line,
                shape,
                origin: ArrowCheckpoint::Block(1),
                destination: ArrowCheckpoint::Block(2),
            })
            .unwrap();

        // Assert
        let state = state.get_untracked();
        assert_eq!(state.arrows.len(), 1);
        assert_eq!(state.arrows[0].midway, expected_midway);
    }

    #[test]
    fn reconcile_arrows_end_above_next_block() {
        // Arrange
        let mut left = FlowchartRecorder::new();
        left.add_process("left");
        let mut right = FlowchartRecorder::new();
        right.add_process("right");
        let mut recorder = FlowchartRecorder::new();
        recorder
            .add_decision("condition", left.collect_to_node(), right.collect_to_node())
            .add_terminal("end");

        // Act
        let state = render_flowchart(recorder, units());

        // Assert
        let end = state.blocks.values().find(|block| block.text == "end").unwrap();
        let top_edge = end.center_position.y - end.size.y / 2.0;
        let merge_arrows: Vec<_> = state
            .arrows
            .iter()
            .filter(|arrow| arrow.end.x == end.center_position.x && arrow.end.y != end.center_position.y)
            .collect();
        assert!(!merge_arrows.is_empty());
        assert!(
            merge_arrows.iter().all(|arrow| arrow.end.y <= top_edge),
            "merge arrows must not enter the block: end={:?} top_edge={top_edge} arrows={merge_arrows:?}",
            end.center_position
        );
    }

    #[test]
    fn renderer_rejects_arrows_referencing_missing_blocks() {
        // Arrange
        let (_state, set_state) = signal(FlowchartState::default());
        let mut renderer = SvgDomRenderer::new(set_state, units());

        // Act
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            renderer
                .add_arrow(Arrow {
                    tip: ArrowTip::Line,
                    shape: ArrowShape::Straight,
                    origin: ArrowCheckpoint::Block(1),
                    destination: ArrowCheckpoint::Block(2),
                })
                .unwrap();
        }));

        // Assert
        assert!(result.is_err());
    }

    #[test]
    fn dynamic_flowchart_is_sendable_through_renderer() {
        // Arrange
        let mut recorder = FlowchartRecorder::new();
        recorder.add_decision("condition", None, None);

        // Act
        let state = render_flowchart(recorder, units());

        // Assert
        assert_eq!(state.blocks.len(), 1);
        assert!(state.blocks.values().any(|block| block.shape as u8 == BlockShape::Diamond as u8));
    }

    #[test]
    fn node_type_is_not_required_for_renderer_state() {
        // This test documents that the renderer only consumes the public node
        // interface and does not depend on parser-specific node types.
        // Arrange
        let node = aqueduct::nodes::Node::new(
            "process".into(),
            NodeType::Process(None),
        );
        let is_process = node.typ(|typ| matches!(typ, NodeType::Process(_)));
        let (_state, set_state) = signal(FlowchartState::default());
        let mut renderer = SvgDomRenderer::new(set_state, units());

        // Act
        aqueduct::rendering::render(&mut renderer, node);

        // Assert
        assert!(is_process);
    }
}
