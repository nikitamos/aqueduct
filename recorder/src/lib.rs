use crate::rendering::{LengthSpec, LengthUnit, location::RelativeLocation};

#[macro_export]
/// # Partial update of struct
/// This macro allows partial update of structures, i.e. mutating
/// values of one or more of its fields while keeping others unchanged.
///
/// Note that macro consumes the original value.
/// ```ignore
/// use std::assert_matches::assert_matches;
/// use rcpu::with;
///
/// #[derive(Debug)]
/// struct Point {
///   pub x: f32,
///   pub y: f32,
/// }
///
/// #[derive(Debug)]
/// struct Rectangle {
///   pub top_left:     Point,
///   pub bottom_right: Point,
/// }
///
/// let point = Point { x: 12.0, y: -0.3 };
/// let point = with!(point: x = 5.0); // set x to be 5.0
/// assert_matches!(point, Point {x: 5.0, y: -0.3});
///
/// let rect = Rectangle {top_left: point, bottom_right: Point {x: 6.0, y: -1.0} };
/// // Mutating nested fields is done with the `=>` syntax.
/// let rect = with!(rect => bottom_right.y = 0.0, top_left.y = 2.0);
/// assert_matches!(rect, Rectangle { top_left: Point {x: 5.0, y: 2.0 }, bottom_right: Point{x: 6.0, y: 0.0}});
/// ```
macro_rules! with {
  ($x:ident: $($fields:tt)*) => {
      {
        let mut y = $x;
        with![y; $($fields)*];
        y
    }
  };
  ($x:expr => $($fields:tt)*) => {
      {
        let y = $x;
        with!{y: $($fields)*}
      }
  };
  [$y:ident; $field:ident$(, $($next:tt)*)?] => {
      $y.$field = $field;
      $(with![$y; $($next)*])?
  };
  [$y:ident; $($fields:ident).* = $val: expr$(, $($next:tt)*)?] => {
      $y$(.$fields)* = $val;
      $(with![$y; $($next)*])?
  };
  [$y:ident;] => {}
}

pub mod nodes;
pub mod recorder;
pub mod rendering;

/// Units used by the flowchart, given in millimeters
#[derive(Debug, Clone)]
pub struct UnitConfig {
    pub size_a: f32,
    pub size_b: f32,
    pub horizontal_distance: f32,
    pub vertical_distance: f32,
    pub arrow_offset: f32,
    pub basic_thin: f32
}

impl Default for UnitConfig {
    fn default() -> Self {
        Self {
            size_a: 20.0,
            size_b: 30.0,
            horizontal_distance: 48.0,
            vertical_distance: 30.0,
            arrow_offset: 2.0,
            basic_thin: 0.4
        }
    }
}

impl UnitConfig {
    #[inline]
    pub fn length(&self, length: LengthSpec) -> f32 {
        length.measure * self.unit(length.unit)
    }
    #[inline]
    pub fn unit(&self, unit: LengthUnit) -> f32 {
        match unit {
            LengthUnit::NodeDistanceX => self.horizontal_distance,
            LengthUnit::NodeDistanceY => self.vertical_distance,
            LengthUnit::SizeA => self.size_a,
            LengthUnit::SizeB => self.size_b,
            LengthUnit::ArrowOffset => self.arrow_offset,
        }
    }
    #[inline(always)]
    pub fn relative(&self, RelativeLocation { shift_x, shift_y }: RelativeLocation) -> (f32, f32) {
        (self.length(shift_x), self.length(shift_y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_gost_units() {
        // Arrange / Act
        let units = UnitConfig::default();

        // Assert
        assert_eq!(units.size_a, 20.0);
        assert_eq!(units.size_b, 30.0);
        assert_eq!(units.horizontal_distance, 48.0);
        assert_eq!(units.vertical_distance, 30.0);
        assert_eq!(units.arrow_offset, 2.0);
        assert_eq!(units.basic_thin, 0.4);
    }

    #[test]
    fn unit_lookup_returns_each_configured_value() {
        // Arrange
        let units = UnitConfig {
            size_a: 11.0,
            size_b: 12.0,
            horizontal_distance: 13.0,
            vertical_distance: 14.0,
            arrow_offset: 15.0,
            basic_thin: 16.0,
        };

        // Act / Assert
        assert_eq!(units.unit(LengthUnit::SizeA), 11.0);
        assert_eq!(units.unit(LengthUnit::SizeB), 12.0);
        assert_eq!(units.unit(LengthUnit::NodeDistanceX), 13.0);
        assert_eq!(units.unit(LengthUnit::NodeDistanceY), 14.0);
        assert_eq!(units.unit(LengthUnit::ArrowOffset), 15.0);
    }

    #[test]
    fn length_multiplies_measure_by_unit() {
        // Arrange
        let units = UnitConfig::default();

        // Act / Assert
        assert_eq!(units.length(2.0 * LengthUnit::SizeA), 40.0);
        assert_eq!(units.length(0.5 * LengthUnit::ArrowOffset), 1.0);
    }

    #[test]
    fn relative_returns_scaled_pair() {
        // Arrange
        let units = UnitConfig::default();
        let relative = RelativeLocation::new(2.0 * LengthUnit::NodeDistanceX, 3.0 * LengthUnit::ArrowOffset);

        // Act
        let (x, y) = units.relative(relative);

        // Assert
        assert_eq!(x, 96.0);
        assert_eq!(y, 6.0);
    }
}
