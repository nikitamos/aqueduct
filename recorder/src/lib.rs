#![feature(box_into_inner)]

#[macro_export]
/// # Partial update of struct
/// This macro allows partial update of structures, i.e. mutating
/// values of one or more of its fields while keeping others unchanged.
///
/// Note that macro consumes the original value.
/// ```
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

mod tst;

pub mod nodes;

pub mod recorder;
