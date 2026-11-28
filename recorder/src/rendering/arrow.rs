use super::{Renderer, location::Location};

use std::borrow::Cow;

#[derive(Debug)]
pub enum ArrowTip {
    Line,
    Arrow,
    DotArrow,
}

#[derive(Debug)]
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
    pub origin: ArrowCheckpoint<BlockId>,
    pub destination: ArrowCheckpoint<BlockId>,
}

#[derive(Clone, Debug)]
pub enum ArrowCheckpoint<BlockId> {
    Block(BlockId),
    Location(Location<BlockId>)
}

pub struct ComplexArrow<'a, BlockId> {
    pub arrow: Arrow<BlockId>,
    pub checkpoints: Cow<'a, &'a [ArrowCheckpoint<BlockId>]>,
}

impl<'a, BlockId: Clone> ComplexArrow<'a, BlockId> {
    pub fn render(self, renderer: &mut impl Renderer<BlockId = BlockId>) {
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
