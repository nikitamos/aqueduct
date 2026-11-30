use super::LengthSpec;
use super::NodeDistanceX;
use super::NodeDistanceY;
use crate::nodes::GridLocation;
use crate::rendering::LengthUnit;

#[derive(Debug, Clone)]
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
    pub fn above_len(d: f32, unit: LengthUnit) -> Self {
        Self::new(LengthSpec::ZERO, unit.x(d))
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Port {
    /// No specific port
    Node,
    /// Center of the node
    Center,
    /// Midpoint of the top border of the node
    #[doc(alias="Top")]
    North,
    /// Midpoint of the right border of the node
    #[doc(alias="Right")]
    East,
    /// Midpoint of the bottom border of the node
    #[doc(alias="Bottom")]
    South,
    /// Midpoint of the left border of the node
    #[doc(alias="Left")]
    West,
}

#[derive(Debug, Clone)]
pub enum Location<Id = ()> {
    Relative {
        node: Id,
        loc: RelativeLocation,
        port: Port,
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
