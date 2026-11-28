use std::fmt::Display;
use std::io::Write;

use crate::nodes::TreeDimensions;
use crate::rendering::LengthUnit::{NodeDistanceX, NodeDistanceY};
use crate::rendering::arrow::{self, Arrow, ArrowCheckpoint, ArrowShape, ArrowTip};
use crate::rendering::{
    Block, LengthSpec, LengthUnit, Renderer, location, location::Location,
    location::RelativeLocation,
};

trait BlockLatexExt {
    fn shape_name(&self) -> &'static str;
}

impl BlockLatexExt for Block {
    fn shape_name(&self) -> &'static str {
        match self.shape {
            super::BlockShape::Rect => "instr",
            super::BlockShape::Terminal => "term",
            super::BlockShape::Parallelogram => "io",
            super::BlockShape::ChamferedRectUp => "loopbeg",
            super::BlockShape::ChamferedRectDown => "loopend",
            super::BlockShape::Diamond => "decision",
            super::BlockShape::Circle => "",
            super::BlockShape::Invisible => "",
        }
    }
}

static PROLOGUE: &str = include_str!("tex_prologue.tex.in");
static EPILOGUE: &str = include_str!("tex_epilogue.tex.in");

// INVARIANT: self.0 is NOT Location::RelativeGrid
pub struct LaTeXLocation(location::Location<u32>);
impl From<location::Location<u32>> for LaTeXLocation {
    fn from(value: location::Location<u32>) -> Self {
        if let location::Location::RelativeGrid { node, dx, dy } = value {
            Self(location::Location::Relative {
                node,
                loc: RelativeLocation::new(
                    dx as f32 * LengthUnit::NodeDistanceX,
                    dy as f32 * LengthUnit::NodeDistanceY,
                ),
            })
        } else {
            Self(value)
        }
    }
}

impl LaTeXLocation {
    pub fn unit_to_tex(unit: LengthUnit) -> &'static str {
        match unit {
            LengthUnit::NodeDistanceX => r"\wnodedistance",
            LengthUnit::NodeDistanceY => r"\nodedistance",
            LengthUnit::SizeA => r"\sizea",
            LengthUnit::SizeB => r"\sizeb",
            LengthUnit::ArrowOffset => r"\aroft",
        }
    }
    fn display_length(length: LengthSpec, f: &mut impl Write) -> std::io::Result<()> {
        write!(f, "{}{}", length.measure, Self::unit_to_tex(length.unit))
    }
    pub fn write_relative(relative: Location<u32>, f: &mut impl Write) -> std::io::Result<()> {
        let Location::Relative { node: id, loc } = relative else {
            panic!("")
        };
        if loc.shift_y.measure != 0.0 {
            write!(f, "above=")?; //{} of n{id}, right={} of n{id}",
            Self::display_length(loc.shift_y, f)?;
            write!(f, " of n{id},")?;
        }
        if loc.shift_x.measure != 0.0 {
            write!(f, "right=")?;
            Self::display_length(loc.shift_x, f)?;
            write!(f, " of n{id},")?;
        }
        Ok(())
    }
    pub fn write_grid(grid: Location<u32>, w: &mut impl Write) -> std::io::Result<()> {
        let location::Location::Grid { x, y } = grid else {
            panic!()
        };
        write!(
            w,
            "at ({x}{}, -{y}{})",
            LaTeXLocation::unit_to_tex(NodeDistanceX),
            LaTeXLocation::unit_to_tex(NodeDistanceY)
        )
    }
}

fn tip_repr(tip: ArrowTip) -> &'static str {
    match tip {
        super::arrow::ArrowTip::Line => "line",
        super::arrow::ArrowTip::Arrow => "arrow",
        super::arrow::ArrowTip::DotArrow => "dothead",
    }
}
fn shape_repr(shape: ArrowShape) -> &'static str {
    match shape {
        super::arrow::ArrowShape::Straight => "--",
        super::arrow::ArrowShape::HorizontalVertical => "-|",
        super::arrow::ArrowShape::VerticalHorizontal => "|-",
    }
}

pub struct LaTeXRenderer<W: Write> {
    last_id: u32,
    out_stream: W,
}

impl<W: Write> Drop for LaTeXRenderer<W> {
    fn drop(&mut self) {
        let _ = writeln!(self.out_stream, "{EPILOGUE}");
    }
}

impl<W: Write> Renderer for LaTeXRenderer<W> {
    type BlockId = u32;

    fn add_arrow(&mut self, arrow: Arrow<Self::BlockId>) -> Result<(), std::io::Error> {
        let origin = self.prepare_checkpoint(arrow.origin)?;
        let dest = self.prepare_checkpoint(arrow.destination)?;

        writeln!(
            self.out_stream,
            r"\draw [{}] (n{}) {} (n{});",
            tip_repr(arrow.tip),
            origin,
            shape_repr(arrow.shape),
            dest
        )?;
        Ok(())
    }

    fn add_block(
        &mut self,
        location: super::location::Location<Self::BlockId>,
        block: super::Block,
    ) -> std::io::Result<Self::BlockId> {
        let id = self.add_node(location, block)?;
        Ok(id)
    }
}

impl<W: Write> LaTeXRenderer<W> {
    #[inline(always)]
    fn open_options(&mut self, block: &Block) -> std::io::Result<()> {
        write!(self.out_stream, " [{},", block.shape_name())
    }
    #[inline(always)]
    fn close_options_and_finalize(&mut self, block: Block) -> std::io::Result<()> {
        writeln!(self.out_stream, "] {{{}}};", block.text)
    }
    pub fn open(mut out_stream: W) -> Self {
        writeln!(out_stream, "{PROLOGUE}");
        Self {
            last_id: 0,
            out_stream,
        }
    }
    fn new_id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }

    fn add_node(&mut self, location: Location<u32>, block: Block) -> Result<u32, std::io::Error> {
        let location = LaTeXLocation::from(location);
        let id = self.new_id();
        write!(self.out_stream, r"\node (n{id}) ")?;
        match location.0 {
            relative @ location::Location::Relative { .. } => {
                self.open_options(&block)?;
                LaTeXLocation::write_relative(relative, &mut self.out_stream)?;
            }
            grid @ location::Location::Grid { .. } => {
                LaTeXLocation::write_grid(grid, &mut self.out_stream)?;
                self.open_options(&block)?;
            }
            location::Location::RelativeGrid {
                node: _,
                dx: _,
                dy: _,
            } => unreachable!(),
        };
        self.close_options_and_finalize(block)?;
        Ok(id)
    }

    fn prepare_checkpoint(
        &mut self,
        checkpoint: ArrowCheckpoint<u32>,
    ) -> Result<u32, std::io::Error> {
        match checkpoint {
            ArrowCheckpoint::Block(blk) => Ok(blk),
            ArrowCheckpoint::Location(loc) => self.add_node(
                loc,
                Block {
                    text: String::new(),
                    shape: super::BlockShape::Invisible,
                },
            ),
        }
    }
}

mod render_impl {}
