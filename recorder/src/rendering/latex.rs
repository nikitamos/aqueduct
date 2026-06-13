use std::io::Write;

use crate::rendering::{Block, Location, Renderer};



fn stringify_loc(loc: Location<u32>) -> String{
    match loc {
        Location::Relative { node, loc } => format!(", "),
        Location::Grid { x, y } => "".to_string(), // TODO
    }
}

trait BlockLatexExt {
    fn print<W: Write>(&self, id: u32, writer: &mut W) -> std::io::Result<()>;
    fn shape_name(&self) -> &'static str;
}

impl BlockLatexExt for Block {
    fn print<W: Write>(&self, id: u32, writer: &mut W) -> std::io::Result<()> {
        write!(writer, r"\node (n{id}) [{}", self.shape_name())?;

        Ok(())
    }
    fn shape_name(&self) -> &'static str {
        match self.shape {
            super::BlockShape::Rect => "instr",
            super::BlockShape::Terminal => "term",
            super::BlockShape::Parallelogram => "io",
            super::BlockShape::ChamferedRectUp => "loopbeg",
            super::BlockShape::ChamferedRectDown => "loopend",
            super::BlockShape::Diamond => "decision",
            super::BlockShape::Circle => "",
        }
    }
}

pub struct LaTeXRenderer<W: Write> {
    last_id: u32,
    out_stream: W,
}

impl<W: Write> Renderer for LaTeXRenderer<W> {
    type BlockId = u32;

    fn add_arrow(&mut self, origin: Self::BlockId, destination: Self::BlockId) {
        todo!()
    }

    fn add_block(
        &mut self,
        location: super::Location<Self::BlockId>,
        block: super::Block,
    ) -> Self::BlockId {
        let id = self.new_id();
        write!(self.out_stream, "").expect("Failed to write to stream");
        id
    }
}

impl<W: Write> LaTeXRenderer<W> {
    pub fn open(out_stream: W) -> Self {
        Self {
            last_id: 0,
            out_stream,
        }
    }
    fn new_id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }
}
