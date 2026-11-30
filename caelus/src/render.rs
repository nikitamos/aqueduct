use std::collections::HashMap;
use std::ops::DerefMut;

use aqueduct::UnitConfig;
use aqueduct::nodes::NodeId;
use aqueduct::rendering::arrow::{ArrowCheckpoint, ArrowTip};
use aqueduct::rendering::location::{Port, RelativeLocation};
use aqueduct::rendering::{BlockShape, Renderer};
use glam::{Vec2, vec2};
use leptos::leptos_dom;
use leptos::logging::log;
use leptos::reactive::signal::WriteSignal;
use leptos::reactive::traits::{UntrackableGuard, Update, Write};

#[derive(Debug, Clone)]
pub struct DomArrow {
    pub begin: Vec2,
    pub midway: Option<Vec2>,
    pub end: Vec2,
    pub tip: ArrowTip,
}

#[derive(Debug, Clone)]
pub struct DomBlock {
    pub center_position: Vec2,
    pub size: Vec2,
    pub text: String,
    pub shape: BlockShape,
}

#[derive(Debug, Default)]
struct FlowchartStateInner {}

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
        log!("{arrow:#?}");
        let mut writer = self.state.write();
        let begin = self.resolve_checkpoint(arrow.origin, &writer);
        let end = self.resolve_checkpoint(arrow.destination, &writer);
        
        let midway = match arrow.shape {
            aqueduct::rendering::arrow::ArrowShape::Straight => None,
            aqueduct::rendering::arrow::ArrowShape::HorizontalVertical => Some(vec2(end.x, begin.y)),
            aqueduct::rendering::arrow::ArrowShape::VerticalHorizontal => Some(vec2(begin.x, end.y)),
        };
        log!("b={begin:?} m={midway:?} e={end:?} s={:?}", arrow.shape);
        writer.arrows.push(DomArrow { begin, midway, end, tip: arrow.tip });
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
        multiple * node_size
    }
    fn resolve_checkpoint(
        &self,
        checkpoint: ArrowCheckpoint,
        writer: &impl DerefMut<Target = FlowchartState>,
    ) -> Vec2 {
        match checkpoint {
            ArrowCheckpoint::Block(blk) => writer
                .blocks
                .get(&blk)
                .expect("contract violation: node must be created before being referenced")
                .center_position, // todo: port (or dirty white background)
            ArrowCheckpoint::Location(location) => self.resolve_location(location, writer),
        }
    }

    fn resolve_location(
        &self,
        location: aqueduct::rendering::location::Location<u64>,
        writer: &impl DerefMut<Target = FlowchartState>,
    ) -> Vec2 {
        let center_position = match location {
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
        };
        center_position
    }
}
