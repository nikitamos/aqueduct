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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_location_constructors_use_expected_units() {
        // Arrange / Act
        let right = RelativeLocation::right(2.0);
        let left = RelativeLocation::left(2.0);
        let above = RelativeLocation::above(3.0);
        let below = RelativeLocation::below(3.0);
        let explicit = RelativeLocation::new(1.0 * LengthUnit::SizeA, 2.0 * LengthUnit::SizeB);

        // Assert
        assert_eq!(right.shift_x.measure, 2.0);
        assert_eq!(left.shift_x.measure, -2.0);
        assert_eq!(above.shift_y.measure, 3.0);
        assert_eq!(below.shift_y.measure, -3.0);
        assert_eq!(explicit.shift_x.measure, 1.0);
        assert_eq!(explicit.shift_y.measure, 2.0);
    }

    #[test]
    fn above_len_uses_given_unit() {
        // Arrange / Act
        let location = RelativeLocation::above_len(1.5, LengthUnit::ArrowOffset);

        // Assert
        assert_eq!(location.shift_x.measure, 0.0);
        assert_eq!(location.shift_y.measure, 1.5);
        assert!(matches!(location.shift_y.unit, LengthUnit::ArrowOffset));
    }

    #[test]
    fn grid_location_converts_to_grid_location_variant() {
        // Arrange
        let grid = GridLocation { x: 2, y: -3 };

        // Act
        let location: Location<u64> = grid.into();

        // Assert
        assert!(matches!(location, Location::Grid { x: 2.0, y: -3.0 }));
    }
}
