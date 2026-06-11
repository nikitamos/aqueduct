pub enum LengthUnit {
    NodeDistanceX,
    NodeDistanceY,
    SizeA,
    SizeB,
    ArrowOffset,
}
use std::ops::Mul;

pub use LengthUnit::*;

impl Mul<LengthUnit> for f32 {
    type Output = LengthSpec;
    fn mul(self, unit: LengthUnit) -> Self::Output {
        LengthSpec {
            measure: self,
            unit,
        }
    }
}

pub struct LengthSpec {
    pub measure: f32,
    pub unit: LengthUnit,
}

impl LengthSpec {
    pub const ZERO: LengthSpec = LengthSpec {
        measure: 0.0,
        unit: NodeDistanceX,
    };
}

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

pub enum ArrowTip {
    Line, Arrow, DotArrow
}

pub struct Block<'a> {
    text: &'a str,
}

pub trait Renderer {
    fn add_arrow();
    fn add_block();
}

/// Same as [`Renderer`], but also supports
/// removal
pub trait DynamicRenderer: Renderer {}
