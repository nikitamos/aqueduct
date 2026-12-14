use std::io::Write;

use crate::UnitConfig;
use crate::nodes::NodeId;
use crate::rendering::LengthUnit::{NodeDistanceX, NodeDistanceY};
use crate::rendering::arrow::{Arrow, ArrowCheckpoint, ArrowShape, ArrowTip};
use crate::rendering::{
    Block, LengthSpec, LengthUnit, Renderer, location, location::Location,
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

fn mm(value: f32) -> String {
    format!("{value}mm")
}

/// Escapes characters that have a special meaning in LaTeX text mode.
///
/// Labels come from user-provided DSL strings and may contain `%`, `_`, `&`,
/// `#`, `$`, braces, `~` or `^`. Without escaping, a label such as `100%` would
/// comment out the rest of the generated line and break the exported document.
fn escape_latex(text: &str) -> String {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut escaped = String::with_capacity(normalized.len());
    for character in normalized.chars() {
        match character {
            '\\' => escaped.push_str(r"\textbackslash{}"),
            '&' => escaped.push_str(r"\&"),
            '%' => escaped.push_str(r"\%"),
            '$' => escaped.push_str(r"\$"),
            '#' => escaped.push_str(r"\#"),
            '_' => escaped.push_str(r"\_"),
            '{' => escaped.push_str(r"\{"),
            '}' => escaped.push_str(r"\}"),
            '~' => escaped.push_str(r"\textasciitilde{}"),
            '^' => escaped.push_str(r"\textasciicircum{}"),
            '\n' => escaped.push(' '),
            other => escaped.push(other),
        }
    }
    escaped
}

/// Renders the LaTeX preamble with the user-provided unit configuration.
///
/// The `.tex.in` template contains the default values from [`UnitConfig`];
/// they are substituted here so that exporting to LaTeX respects the same
/// parameters as the on-screen SVG preview.
fn configured_prologue(units: &UnitConfig) -> String {
    let aspect = if units.size_b > 0.0 {
        units.size_a / units.size_b
    } else {
        1.0
    };
    PROLOGUE
        .replace(
            r"\setlength{\sizea}{20mm}",
            &format!(r"\setlength{{\sizea}}{{{}}}", mm(units.size_a)),
        )
        .replace(
            r"\setlength{\sizeb}{1.5\sizea}",
            &format!(r"\setlength{{\sizeb}}{{{}}}", mm(units.size_b)),
        )
        .replace(
            r"\setlength{\nodedistance}{1.5\sizea}",
            &format!(
                r"\setlength{{\nodedistance}}{{{}}}",
                mm(units.vertical_distance)
            ),
        )
        .replace(
            r"\setlength{\wnodedistance}{1.6\nodedistance}",
            &format!(
                r"\setlength{{\wnodedistance}}{{{}}}",
                mm(units.horizontal_distance)
            ),
        )
        .replace(
            r"\setlength{\aroft}{2mm}",
            &format!(r"\setlength{{\aroft}}{{{}}}", mm(units.arrow_offset)),
        )
        .replace(
            r"\newcommand{\basicthin}{0.4mm}",
            &format!(r"\newcommand{{\basicthin}}{{{}}}", mm(units.basic_thin)),
        )
        .replace(
            r"\newcommand{\atob}{2}",
            &format!(r"\newcommand{{\atob}}{{{aspect}}}"),
        )
}

pub struct LaTeXLocation(location::Location<u64>);
impl From<location::Location<u64>> for LaTeXLocation {
    fn from(value: location::Location<u64>) -> Self {
            Self(value)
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
        writeln!(self.out_stream, "] {{{}}};", escape_latex(&block.text))
    }
    pub fn open(out_stream: W) -> Self {
        Self::open_with_units(out_stream, &UnitConfig::default())
    }

    /// Opens a renderer using the given drawing parameters.
    pub fn open_with_units(mut out_stream: W, units: &UnitConfig) -> Self {
        let _ = writeln!(out_stream, "{}", configured_prologue(units));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rendering::BlockShape;
    use crate::rendering::arrow::{Arrow, ArrowCheckpoint, ArrowShape, ArrowTip};
    use crate::rendering::location::{Location, Port, RelativeLocation};

    fn render_with(
        units: Option<&UnitConfig>,
        build: impl FnOnce(&mut LaTeXRenderer<&mut Vec<u8>>),
    ) -> String {
        let mut buffer = Vec::new();
        {
            let mut renderer = match units {
                Some(units) => LaTeXRenderer::open_with_units(&mut buffer, units),
                None => LaTeXRenderer::open(&mut buffer),
            };
            build(&mut renderer);
        }
        String::from_utf8(buffer).expect("LaTeX output must be valid UTF-8")
    }

    fn block(id: u64, shape: BlockShape) -> Block {
        Block {
            text: format!("node {id}"),
            shape,
            id,
        }
    }

    #[test]
    fn prologue_contains_document_and_tikz_environment() {
        // Act
        let output = render_with(None, |_| {});

        // Assert
        assert!(output.contains(r"\documentclass"));
        assert!(output.contains(r"\begin{tikzpicture}"));
        assert!(output.contains(r"\end{tikzpicture}"));
        assert!(output.contains(r"\end{document}"));
    }

    #[test]
    fn custom_units_are_written_to_preamble() {
        // Arrange
        let units = UnitConfig {
            size_a: 15.0,
            size_b: 25.0,
            horizontal_distance: 40.0,
            vertical_distance: 35.0,
            arrow_offset: 3.5,
            basic_thin: 0.7,
        };

        // Act
        let output = render_with(Some(&units), |_| {});

        // Assert
        assert!(output.contains(r"\setlength{\sizea}{15mm}"));
        assert!(output.contains(r"\setlength{\sizeb}{25mm}"));
        assert!(output.contains(r"\setlength{\nodedistance}{35mm}"));
        assert!(output.contains(r"\setlength{\wnodedistance}{40mm}"));
        assert!(output.contains(r"\setlength{\aroft}{3.5mm}"));
        assert!(output.contains(r"\newcommand{\basicthin}{0.7mm}"));
        assert!(output.contains(r"\newcommand{\atob}{0.6}"));
    }

    #[test]
    fn zero_sized_b_does_not_produce_infinite_aspect() {
        // Arrange
        let units = UnitConfig {
            size_b: 0.0,
            ..UnitConfig::default()
        };

        // Act
        let output = render_with(Some(&units), |_| {});

        // Assert
        assert!(output.contains(r"\newcommand{\atob}{1}"));
    }

    #[test]
    fn shape_names_match_latex_styles() {
        // Arrange
        let cases = [
            (BlockShape::Rect, "instr"),
            (BlockShape::Terminal, "term"),
            (BlockShape::Parallelogram, "io"),
            (BlockShape::ChamferedRectUp, "loopbeg"),
            (BlockShape::ChamferedRectDown, "loopend"),
            (BlockShape::Diamond, "decision"),
            (BlockShape::Circle, ""),
            (BlockShape::Invisible, ""),
        ];

        // Act / Assert
        for (shape, expected) in cases {
            assert_eq!(block(1, shape).shape_name(), expected);
        }
    }

    #[test]
    fn tip_and_shape_representations_cover_all_variants() {
        // Act / Assert
        assert_eq!(tip_repr(ArrowTip::Line), "line");
        assert_eq!(tip_repr(ArrowTip::Arrow), "arrow");
        assert_eq!(tip_repr(ArrowTip::DotArrow), "dothead");
        assert_eq!(shape_repr(ArrowShape::Straight), "--");
        assert_eq!(shape_repr(ArrowShape::HorizontalVertical), "-|");
        assert_eq!(shape_repr(ArrowShape::VerticalHorizontal), "|-");
    }

    #[test]
    fn unit_to_tex_returns_expected_macros() {
        // Act / Assert
        assert_eq!(LaTeXLocation::unit_to_tex(NodeDistanceX), r"\wnodedistance");
        assert_eq!(LaTeXLocation::unit_to_tex(NodeDistanceY), r"\nodedistance");
        assert_eq!(LaTeXLocation::unit_to_tex(NOT_USED_UNIT), r"\sizea");
        assert_eq!(LaTeXLocation::unit_to_tex(LengthUnit::SizeB), r"\sizeb");
        assert_eq!(LaTeXLocation::unit_to_tex(LengthUnit::ArrowOffset), r"\aroft");
    }

    const NOT_USED_UNIT: LengthUnit = LengthUnit::SizeA;

    #[test]
    fn display_length_writes_measure_and_macro() {
        // Arrange
        let mut buffer = Vec::new();

        // Act
        LaTeXLocation::display_length(2.5 * LengthUnit::SizeB, &mut buffer).unwrap();

        // Assert
        assert_eq!(String::from_utf8(buffer).unwrap(), r"2.5\sizeb");
    }

    #[test]
    fn write_relative_handles_vertical_and_horizontal_offsets() {
        // Arrange
        let vertical = Location::Relative {
            node: 7,
            loc: RelativeLocation::above(2.0),
            port: Port::North,
        };
        let horizontal = Location::Relative {
            node: 8,
            loc: RelativeLocation::right(1.0),
            port: Port::East,
        };
        let both = Location::Relative {
            node: 9,
            loc: RelativeLocation::new(1.0 * LengthUnit::SizeA, 2.0 * LengthUnit::SizeB),
            port: Port::South,
        };
        let neither = Location::Relative {
            node: 10,
            loc: RelativeLocation::new(LengthSpec::ZERO, LengthSpec::ZERO),
            port: Port::West,
        };

        // Act / Assert
        let mut output = Vec::new();
        LaTeXLocation::write_relative(vertical, &mut output).unwrap();
        assert_eq!(String::from_utf8(output).unwrap(), "above=2\\nodedistance of n7.north,");

        let mut output = Vec::new();
        LaTeXLocation::write_relative(horizontal, &mut output).unwrap();
        assert_eq!(String::from_utf8(output).unwrap(), "right=1\\wnodedistance of n8.east,");

        let mut output = Vec::new();
        LaTeXLocation::write_relative(both, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("above=2\\sizeb of n9.south"));
        assert!(text.contains("right=1\\sizea of n9.south"));

        let mut output = Vec::new();
        LaTeXLocation::write_relative(neither, &mut output).unwrap();
        assert!(String::from_utf8(output).unwrap().is_empty());
    }

    #[test]
    fn append_port_covers_all_ports() {
        // Arrange
        let ports = [
            (Port::Node, ""),
            (Port::Center, ".center"),
            (Port::North, ".north"),
            (Port::East, ".east"),
            (Port::South, ".south"),
            (Port::West, ".west"),
        ];

        // Act / Assert
        for (port, expected) in ports {
            let mut output = Vec::new();
            append_port(&mut output, port).unwrap();
            assert_eq!(String::from_utf8(output).unwrap(), expected);
        }
    }

    #[test]
    fn write_grid_formats_tikz_coordinates() {
        // Arrange
        let grid = Location::Grid { x: 2.0, y: 3.0 };
        let mut output = Vec::new();

        // Act
        LaTeXLocation::write_grid(grid, &mut output).unwrap();

        // Assert
        assert_eq!(
            String::from_utf8(output).unwrap(),
            r"at (2\wnodedistance, -3\nodedistance)"
        );
    }

    #[test]
    fn add_block_writes_grid_located_node() {
        // Act
        let output = render_with(None, |renderer| {
            renderer
                .add_block(
                    Location::Grid { x: 1.0, y: 2.0 },
                    block(42, BlockShape::Rect),
                )
                .unwrap();
        });

        // Assert
        assert!(output.contains(r"\node (n42) at (1\wnodedistance, -2\nodedistance)"));
        assert!(output.contains(r"[instr,] {node 42};"));
    }

    #[test]
    fn add_block_writes_relative_node_with_options() {
        // Arrange
        let location = Location::Relative {
            node: 1,
            loc: RelativeLocation::above(2.0),
            port: Port::North,
        };

        // Act
        let output = render_with(None, |renderer| {
            let _ = renderer
                .add_block(location, block(2, BlockShape::Diamond))
                .unwrap();
        });

        // Assert
        assert!(
            output.contains(r"\node (n2)  [decision,above=2\nodedistance of n1.north,]"),
            "unexpected output:\n{output}"
        );
    }

    #[test]
    fn add_arrow_writes_tikz_path() {
        // Act
        let output = render_with(None, |renderer| {
            renderer
                .add_arrow(Arrow {
                    tip: ArrowTip::DotArrow,
                    shape: ArrowShape::VerticalHorizontal,
                    origin: ArrowCheckpoint::Block(1),
                    destination: ArrowCheckpoint::Block(2),
                })
                .unwrap();
        });

        // Assert
        assert!(output.contains(r"\draw [dothead] (n1) |- (n2);"));
    }

    #[test]
    fn location_checkpoint_creates_invisible_node() {
        // Arrange
        let location = Location::Relative {
            node: 1,
            loc: RelativeLocation::above_len(1.0, LengthUnit::ArrowOffset),
            port: Port::North,
        };

        // Act
        let output = render_with(None, |renderer| {
            renderer
                .add_arrow(Arrow {
                    tip: ArrowTip::Line,
                    shape: ArrowShape::Straight,
                    origin: ArrowCheckpoint::Location(location),
                    destination: ArrowCheckpoint::Block(1),
                })
                .unwrap();
        });

        // Assert
        assert!(output.contains("(n18446744073709551614.center)"));
        assert!(output.contains(r"[,"));
    }

    #[test]
    fn checkpoint_ids_are_allocated_downwards() {
        // Arrange
        let mut buffer = Vec::new();
        let mut renderer = LaTeXRenderer::open(&mut buffer);

        // Act
        let first = renderer.new_id();
        let second = renderer.new_id();

        // Assert
        assert_eq!(first, u64::MAX - 1);
        assert_eq!(second, u64::MAX - 2);
    }

    #[test]
    fn prepare_checkpoint_returns_block_id_without_new_node() {
        // Arrange
        let mut buffer = Vec::new();
        let mut renderer = LaTeXRenderer::open(&mut buffer);

        // Act
        let (id, port) = renderer
            .prepare_checkpoint(ArrowCheckpoint::Block(17))
            .unwrap();

        // Assert
        assert_eq!(id, 17);
        assert_eq!(port, "");
    }

    #[test]
    fn latex_special_characters_are_escaped() {
        // Arrange
        let text = r"100% of A_B & C#1 $5 {x} ~y ^z \end";

        // Act
        let escaped = escape_latex(text);

        // Assert
        assert_eq!(
            escaped,
            r"100\% of A\_B \& C\#1 \$5 \{x\} \textasciitilde{}y \textasciicircum{}z \textbackslash{}end"
        );
    }

    #[test]
    fn multiline_labels_stay_on_one_tex_line() {
        // Act
        let escaped = escape_latex("first\nsecond\r\nthird");

        // Assert
        assert_eq!(escaped, "first second third");
    }

    #[test]
    fn exported_node_text_is_escaped() {
        // Act
        let output = render_with(None, |renderer| {
            let mut special = block(3, BlockShape::Rect);
            special.text = "100% & more".to_string();
            renderer
                .add_block(Location::Grid { x: 0.0, y: 0.0 }, special)
                .unwrap();
        });

        // Assert
        assert!(output.contains(r"{100\% \& more};"));
    }
}
