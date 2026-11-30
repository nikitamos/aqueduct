use crate::nodes::NodeId;

use super::{Renderer, location::Location};

use std::borrow::Cow;

#[derive(Debug, Clone, Copy)]
pub enum ArrowTip {
    Line,
    Arrow,
    DotArrow,
}

#[derive(Debug, Clone, Copy)]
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

#[derive(Debug)]
pub struct Arrow {
    pub tip: ArrowTip,
    pub shape: ArrowShape,
    pub origin: ArrowCheckpoint,
    pub destination: ArrowCheckpoint,
}

#[derive(Clone, Debug)]
pub enum ArrowCheckpoint {
    Block(NodeId),
    Location(Location<u64>)
}

pub struct ComplexArrow<'a> {
    pub arrow: Arrow,
    pub checkpoints: Cow<'a, &'a [ArrowCheckpoint]>,
}

impl<'a> ComplexArrow<'a> {
    pub fn render(self, renderer: &mut impl Renderer) {
        // First and last arrows are special
        for [origin, dest] in self.checkpoints.array_windows() {
            renderer.add_arrow(Arrow {
                tip: ArrowTip::Line,
                shape: ArrowShape::Straight,
                origin: origin.clone(),
                destination: dest.clone(),
            });
        }
    }
}
