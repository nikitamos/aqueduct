use std::io::Write;

use crate::nodes::NodeId;
use crate::rendering::LengthUnit::{NodeDistanceX, NodeDistanceY};
use crate::rendering::arrow::{Arrow, ArrowCheckpoint, ArrowShape, ArrowTip};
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
pub struct LaTeXLocation(location::Location<u64>);
impl From<location::Location<u64>> for LaTeXLocation {
    fn from(value: location::Location<u64>) -> Self {
        if let location::Location::RelativeGrid { node, dx, dy } = value {
            Self(location::Location::Relative {
                node,
                loc: RelativeLocation::new(
                    dx as f32 * LengthUnit::NodeDistanceX,
                    dy as f32 * LengthUnit::NodeDistanceY,
                ),
                port: location::Port::Center,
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
    pub fn write_relative(relative: Location<u64>, f: &mut impl Write) -> std::io::Result<()> {
        let Location::Relative {
            node: id,
            loc,
            port,
        } = relative
        else {
            panic!("")
        };
        if loc.shift_y.measure != 0.0 {
            write!(f, "above=")?; //{} of n{id}, right={} of n{id}",
            Self::display_length(loc.shift_y, f)?;
            write!(f, " of n{id}")?;
            append_port(f, port)?;
            write!(f, ",")?;
        }
        if loc.shift_x.measure != 0.0 {
            write!(f, "right=")?;
            Self::display_length(loc.shift_x, f)?;
            write!(f, " of n{id}")?;
            append_port(f, port)?;
            write!(f, ",")?;
        }
        Ok(())
    }
    pub fn write_grid(grid: Location<u64>, w: &mut impl Write) -> std::io::Result<()> {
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

fn append_port(f: &mut impl Write, port: location::Port) -> Result<(), std::io::Error> {
    let _: () = match port {
        location::Port::Node => {}
        location::Port::Center => write!(f, ".center")?,
        location::Port::North => write!(f, ".north")?,
        location::Port::East => write!(f, ".east")?,
        location::Port::South => write!(f, ".south")?,
        location::Port::West => write!(f, ".west")?,
    };
    Ok(())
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
    last_id: u64,
    out_stream: W,
}

impl<W: Write> Drop for LaTeXRenderer<W> {
    fn drop(&mut self) {
        let _ = writeln!(self.out_stream, "{EPILOGUE}");
    }
}

impl<W: Write> Renderer for LaTeXRenderer<W> {
    fn add_arrow(&mut self, arrow: Arrow) -> Result<(), std::io::Error> {
        let (origin, org_port) = self.prepare_checkpoint(arrow.origin)?;
        let (dest, dst_port) = self.prepare_checkpoint(arrow.destination)?;

        writeln!(
            self.out_stream,
            r"\draw [{}] (n{}{}) {} (n{}{});",
            tip_repr(arrow.tip),
            origin,
            org_port,
            shape_repr(arrow.shape),
            dest,
            dst_port
        )?;
        Ok(())
    }

    fn add_block(
        &mut self,
        location: super::location::Location<NodeId>,
        block: super::Block,
    ) -> std::io::Result<NodeId> {
        let id = self.add_node(location, LaTeXNode::Block(block))?;
        Ok(id)
    }
}

enum LaTeXNode {
    Block(Block),
    Checkpoint,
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
            last_id: u64::MAX,
            out_stream,
        }
    }
    fn new_id(&mut self) -> u64 {
        self.last_id -= 1;
        self.last_id
    }

    fn add_node(
        &mut self,
        location: Location<u64>,
        block: LaTeXNode,
    ) -> Result<u64, std::io::Error> {
        let location = LaTeXLocation::from(location);
        let block = match block {
            LaTeXNode::Block(b) => b,
            LaTeXNode::Checkpoint => {
                let id = self.new_id();
                Block {
                    text: String::new(),
                    shape: super::BlockShape::Invisible,
                    id,
                }
            }
        };
        let id = block.id;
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

    // TODO: add checkpoint caching
    fn prepare_checkpoint(
        &mut self,
        checkpoint: ArrowCheckpoint,
    ) -> Result<(u64, &'static str), std::io::Error> {
        match checkpoint {
            ArrowCheckpoint::Block(blk) => Ok((blk, "")),
            ArrowCheckpoint::Location(loc) => {
                Ok((self.add_node(loc, LaTeXNode::Checkpoint)?, ".center"))
            }
        }
    }
}

mod render_impl {}
