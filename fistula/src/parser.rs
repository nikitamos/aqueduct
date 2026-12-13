use std::{borrow::Cow, fmt::Display};

use winnow::{
    ModalResult, Parser,
    ascii::{line_ending, multispace0, multispace1, space0, space1},
    combinator::*,
    error::{ContextError, ErrMode, ParseError as WinnowParseError, StrContext, StrContextValue},
    stream::{Accumulate, AsChar},
    token::{none_of, take_till},
};

use crate::ast::{
    AstNode, Block, Statement,
    StatementKind::{self, If, IfElse},
    StringLiteral,
};

fn literal_char(input: &mut &str) -> ModalResult<char> {
    none_of(['\n', '"']).parse_next(input)
}

fn string_literal<'s>(input: &mut &'s str) -> ModalResult<StringLiteral<'s>> {
    // TODO: Make it string
    trace(
        "string literal",
        delimited("\"", repeat(0.., literal_char), "\"").context(StrContext::Expected(
            StrContextValue::Description("string literal"),
        )),
    )
    .parse_next(input)
    .map(|x| StringLiteral(Cow::Owned(x)))
}

fn statement_tail<'s>(
    kind: StatementKind<'s>,
) -> impl Parser<&'s str, Statement<'s>, ErrMode<ContextError>> {
    trace("statement tail", move |input: &mut &'s str| {
        string_literal.parse_next(input).map(|action| Statement {
            kind: kind.clone(),
            action,
            aborts: false,
        })
    })
}

fn decision_tail<'s>(input: &mut &'s str) -> ModalResult<Statement<'s>> {
    (
        string_literal,
        multispace1,
        block,
        opt(preceded(((multispace0, "else"), multispace1), block)),
    )
        .parse_next(input)
        .map(
            |(condition, _, true_branch, false_branch)| match false_branch {
                None => Statement {
                    kind: If(Box::new(true_branch)),
                    action: condition,
                    aborts: false,
                },
                Some(false_block) => Statement {
                    kind: IfElse(Box::new(true_branch), Box::new(false_block)),
                    action: condition,
                    aborts: false,
                },
            },
        )
}

fn statement<'s>(input: &mut &'s str) -> ModalResult<Statement<'s>> {
    let parser = dispatch! { take_till(0.., AsChar::is_space);
        "do" => cut_err(preceded(space1, statement_tail(StatementKind::Process))).context(StrContext::Label("statement")),
        "io" => cut_err(preceded(space1, statement_tail(StatementKind::Io))).context(StrContext::Label("statement")),
        "term" => cut_err(preceded(space1, statement_tail(StatementKind::Terminal))).context(StrContext::Label("statement")),
        "if" => cut_err(preceded(space1, decision_tail)),
        _ => fail.context(StrContext::Label("statement"))
                 .context(StrContext::Expected(StrContextValue::StringLiteral("do")))
                 .context(StrContext::Expected(StrContextValue::StringLiteral("io")))
                 .context(StrContext::Expected(StrContextValue::StringLiteral("term")))
                 .context(StrContext::Expected(StrContextValue::StringLiteral("if")))
    };
    trace("statement", parser).parse_next(input)
}

fn statement_delimiter(input: &mut &str) -> ModalResult<()> {
    trace(
        "statement delimiter",
        delimited(space0, alt((line_ending, ";")), space0),
    )
    .parse_next(input)
    .map(|_| ())
}

#[derive(Debug)]
struct VecOptAccumulator<T>(Vec<T>);

impl<T> VecOptAccumulator<T> {
    fn into_vec(self) -> Vec<T> {
        self.0
    }
}
impl<T> Accumulate<Option<T>> for VecOptAccumulator<T> {
    fn initial(capacity: Option<usize>) -> Self {
        Self(Vec::with_capacity(capacity.unwrap_or(4)))
    }

    fn accumulate(&mut self, acc: Option<T>) {
        if let Some(acc) = acc {
            self.0.push(acc);
        }
    }
}

/// Statement sequence, optionally surrounded with statement delimiters
fn statement_sequence<'s>(input: &mut &'s str) -> ModalResult<Vec<Statement<'s>>> {
    trace(
        "statement sequence",
        delimited(
            opt(statement_delimiter),
            separated(0.., opt(statement), statement_delimiter).map(VecOptAccumulator::into_vec),
            opt(statement_delimiter),
        ),
    )
    .parse_next(input)
}

fn block<'s>(input: &mut &'s str) -> ModalResult<Block<'s>> {
    trace(
        "block",
        delimited(("{", space0), statement_sequence, (space0, "}")),
    )
    .map(|statements| Block { statements })
    .parse_next(input)
}

/// Human-readable parse error with 1-based line and column information.
///
/// Unlike [`winnow`]'s default `Display` implementation, this type always
/// reports the position, including for single-line inputs and errors at the
/// end of the input. It also never produces an empty description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError<'s> {
    input: &'s str,
    offset: usize,
    message: String,
}

impl<'s> ParseError<'s> {
    /// Source text that was being parsed.
    pub fn input(&self) -> &'s str {
        self.input
    }

    /// Byte offset at which parsing failed.
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// Human-readable description of the error.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// 1-based line and column of the error.
    pub fn line_col(&self) -> (usize, usize) {
        let offset = self.offset.min(self.input.len());
        let mut line = 1;
        let mut column = 1;
        for (index, ch) in self.input.char_indices() {
            if index >= offset {
                break;
            }
            if ch == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        (line, column)
    }

    fn source_line(&self) -> &'s str {
        let (line, _) = self.line_col();
        self.input.lines().nth(line - 1).unwrap_or("")
    }
}

impl Display for ParseError<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (line, column) = self.line_col();
        let line_number_width = line.to_string().len();
        let line_text = self.source_line();

        writeln!(f, "parse error at line {line}, column {column}")?;
        writeln!(f, "{:>line_number_width$} |", "")?;
        writeln!(f, "{line} | {line_text}")?;
        write!(
            f,
            "{:>line_number_width$} | {:>column$}^\n{}",
            "",
            "",
            self.message,
            column = column.saturating_sub(1)
        )
    }
}

impl std::error::Error for ParseError<'_> {}

impl<'s> From<WinnowParseError<&'s str, ContextError>> for ParseError<'s> {
    fn from(error: WinnowParseError<&'s str, ContextError>) -> Self {
        let message = error.inner().to_string();
        let message = if message.trim().is_empty() {
            "unexpected input; expected a statement (`do`, `io`, `term` or `if`)".to_string()
        } else {
            message
        };
        Self {
            input: error.input(),
            offset: error.offset(),
            message,
        }
    }
}

/// Parses a flowchart source text into an AST.
pub fn parse_string<'s>(input: &'s str) -> Result<AstNode<'s>, ParseError<'s>> {
    delimited(multispace0, statement_sequence, multispace0)
        .parse(input)
        .map(|s| AstNode::Block(Block { statements: s }))
        .map_err(ParseError::from)
}

// #[cfg(false)]
#[cfg(test)]
mod tests;
