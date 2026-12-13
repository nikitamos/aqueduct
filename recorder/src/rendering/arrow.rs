use crate::nodes::NodeId;

use super::{Renderer, location::Location};

use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowTip {
    Line,
    Arrow,
    DotArrow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
            let _ = renderer.add_arrow(Arrow {
                tip: ArrowTip::Line,
                shape: ArrowShape::Straight,
                origin: origin.clone(),
                destination: dest.clone(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rendering::Renderer;
    use std::borrow::Cow;

    #[derive(Default)]
    struct ArrowRecorder {
        tips: Vec<ArrowTip>,
        shapes: Vec<ArrowShape>,
    }

    impl Renderer for ArrowRecorder {
        fn add_arrow(&mut self, arrow: Arrow) -> std::io::Result<()> {
            self.tips.push(arrow.tip);
            self.shapes.push(arrow.shape);
            Ok(())
        }

        fn add_block(
            &mut self,
            _location: crate::rendering::location::Location<NodeId>,
            _block: crate::rendering::Block,
        ) -> std::io::Result<NodeId> {
            Ok(0)
        }
    }

    #[test]
    fn complex_arrow_renders_all_segments_as_straight_lines() {
        // Arrange
        let checkpoints: &[ArrowCheckpoint] = &[
            ArrowCheckpoint::Block(1),
            ArrowCheckpoint::Block(2),
            ArrowCheckpoint::Block(3),
        ];
        let arrow = ComplexArrow {
            arrow: Arrow {
                tip: ArrowTip::DotArrow,
                shape: ArrowShape::VerticalHorizontal,
                origin: ArrowCheckpoint::Block(1),
                destination: ArrowCheckpoint::Block(3),
            },
            checkpoints: Cow::Borrowed(&checkpoints),
        };
        let mut renderer = ArrowRecorder::default();

        // Act
        arrow.render(&mut renderer);

        // Assert
        assert_eq!(renderer.tips.len(), 2);
        assert_eq!(renderer.shapes.len(), 2);
        assert!(renderer.tips.iter().all(|tip| matches!(tip, ArrowTip::Line)));
        assert!(renderer
            .shapes
            .iter()
            .all(|shape| matches!(shape, ArrowShape::Straight)));
    }

    #[test]
    fn shape_aliases_have_expected_orientation() {
        // Act / Assert
        assert!(matches!(ArrowShape::LEFT_DOWN, ArrowShape::HorizontalVertical));
        assert!(matches!(ArrowShape::RIGHT_UP, ArrowShape::HorizontalVertical));
        assert!(matches!(ArrowShape::DOWN_LEFT, ArrowShape::VerticalHorizontal));
        assert!(matches!(ArrowShape::UP_RIGHT, ArrowShape::VerticalHorizontal));
    }
}
