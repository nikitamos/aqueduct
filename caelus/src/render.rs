use std::collections::HashMap;
use std::ops::DerefMut;

use aqueduct::UnitConfig;
use aqueduct::nodes::NodeId;
use aqueduct::rendering::arrow::{ArrowCheckpoint, ArrowShape, ArrowTip};
use aqueduct::rendering::location::{Port, RelativeLocation};
use aqueduct::rendering::{BlockShape, Renderer};
use glam::{Vec2, vec2};
use leptos::logging::{debug_log, log};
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
        // todo: take line width into account
        self.bottom_right - self.top_left * 1.01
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
        Vec2::from(self.units.relative(location))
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
