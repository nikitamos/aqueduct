use std::borrow::Cow;

use winnow::{
    ModalResult, Parser,
    ascii::{line_ending, space0, space1},
    combinator::*,
    error::{ContextError, ErrMode, StrContext, StrContextValue},
    stream::{Accumulate, AsChar},
    token::{self, any, literal, none_of, one_of, take_till, take_until, take_while},
};

use crate::ast::{Block, Statement, StatementKind, StringLiteral};

// trait StrParser = for<'s> Fn(&mut &'s str) -> ModalResult<&'s str>;
trait ModalParser<I, O>: Parser<I, O, ContextError> {}
impl<T, I, O> ModalParser<I, O> for T where T: Parser<I, O, ContextError> {}

// /// Returns parser that parses `seq` escaped by a backslash.
// /// ```
// /// use winnow::{combinator::*, Parser};
// /// use fistula::parser::escaped;
// /// let mut escaped_lf = escaped(|s| r#"\n"#.parse_next(s).map(|_| "\n"));
// /// let newline = escaped_lf.parse_next(&mut r#"\n continued"#).unwrap();
// /// assert_eq!(newline, "\n");
// /// ```
// pub fn escaped<'i, 's, O>(
//     seq: impl Parser<&'i mut &'s str, O, ContextError>,
// ) -> impl Fn(&mut &str) -> ModalResult<O>
// where
//     's: 'i,
// {
//     move |input: &mut &str| ("\"", seq).parse_next(input).map(|x| x.1)
// }

// fn x(x: &mut &str) {
//     // let x: Result<char, ContextError> = one_of(['n', 'r', 'l', 'f']).parse_next(x);
//     escaped(one_of(['n', 'r', 'l', 'f'])).parse_next(&mut "\\n Hello");
// }

// fn parse_terminal_quote<'s>(input: &mut &'s str) -> ModalResult<&'s str> {
//     take_while(0.., set);
//     peek(coun);
// }

pub fn literal_char(input: &mut &str) -> ModalResult<char> {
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

fn statement<'s>(input: &mut &'s str) -> ModalResult<Statement<'s>> {
    let parser = dispatch! { take_till(0.., AsChar::is_space);
        "do" => cut_err(preceded(space1, statement_tail(StatementKind::Process))).context(StrContext::Label("statement")),
        "io" => cut_err(preceded(space1, statement_tail(StatementKind::Io))).context(StrContext::Label("statement")),
        "term" => cut_err(preceded(space1, statement_tail(StatementKind::Terminal))).context(StrContext::Label("statement")),
        "if" => cut_err(todo),
        _ => fail.context(StrContext::Label("statement"))
                 .context(StrContext::Expected(StrContextValue::StringLiteral("do")))
                 .context(StrContext::Expected(StrContextValue::StringLiteral("io")))
                 .context(StrContext::Expected(StrContextValue::StringLiteral("term")))
                 .context(StrContext::Expected(StrContextValue::StringLiteral("if")))
    };
    trace("statement", parser).parse_next(input)
}

fn statement_delimiter<'s>(input: &mut &'s str) -> ModalResult<()> {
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

// #[cfg(false)]
#[cfg(test)]
pub mod tests {
    use rstest::rstest;
    use winnow::Parser;

    mod literal {
        use winnow::Parser;

        use crate::parser::string_literal;

        #[test]
        fn empty() {
            let s = string_literal.parse(&mut r#""""#).unwrap();
            assert_eq!(s.as_ref(), "");
        }

        #[test]
        fn not_empty() {
            let s = string_literal.parse(r#""fistula""#).unwrap();
            assert_eq!(s.as_ref(), "fistula");
        }
    }

    mod statement {
        use crate::{
            ast::StatementKind,
            parser::{statement, statement_delimiter, statement_sequence, statement_tail},
        };
        use rstest::rstest;
        use winnow::Parser;

        #[test]
        fn tail_parses_string_literal() {
            let name = statement_tail(StatementKind::Io)
                .parse("\"Input your name\"")
                .unwrap();
            assert_eq!(name.action.as_ref(), "Input your name");
        }

        #[rstest]
        #[case("io", StatementKind::Io)]
        #[case("do", StatementKind::Process)]
        #[case("term", StatementKind::Terminal)]
        fn simple(#[case] typ: &str, #[case] expect_kind: StatementKind) {
            let stmt = format!("{} \"tree\"", typ);
            let mut statement_ref = stmt.as_str();

            let parsed = statement.parse(&mut statement_ref).expect(&stmt);

            assert_eq!(parsed.kind, expect_kind);
            assert_eq!(parsed.action.as_ref(), "tree");
        }

        #[rstest]
        #[case(";")]
        #[case("; ")]
        #[case(" ;")]
        #[case(" \t; ")]
        #[case("\n")]
        #[case(" \n")]
        #[case("\r\n  ")]
        #[case(" \n\t")]
        fn delimiters(#[case] mut delimiter: &str) {
            statement_delimiter
                .parse(&mut delimiter)
                .expect(&format!("{:?} must be a delimiter", delimiter));
        }

        #[rstest]
        #[case("dd")]
        #[case(" ")]
        #[case("\t")]
        #[case("")]
        fn not_delimiters(#[case] mut not_delimiter: &str) {
            statement_delimiter
                .parse(&mut not_delimiter)
                .expect_err(&format!("{:?} must not be a delimiter", not_delimiter));
        }

        #[rstest]
        #[case(r#"io "Hi""#, 1)]
        #[case(r#"io "Hi"; term "end""#, 2)]
        #[case(
            r#"
            io "Hi";
            do "crunch numbers"
            term "end"
            "#,
            3
        )]
        #[case("", 0)]
        fn sequence_count(#[case] input: &str, #[case] expected_count: usize) {
            let count = statement_sequence
                .parse(input)
                .expect(&format!("{:#?} must be statement sequence", input))
                .len();
            assert_eq!(count, expected_count);
        }

        // TODO: fixtures
        #[rstest]
        #[case(r#"term "42""#, &["42"])]
        #[case(r#"io "1"; do "2""#, &["1", "2"])]
        #[case(r#"io "5"; do "32"; term "Abyrvalg""#, &["5", "32", "Abyrvalg"])]
        fn sequence_strings(#[case] input: &str, #[case] expected_values: &[&str]) {
            let statements = statement_sequence.parse(input).unwrap();
            for (i, (actual, expected)) in statements.into_iter().zip(expected_values).enumerate() {
                assert_eq!(
                    actual.action.as_ref(),
                    *expected,
                    "statement #{i} has wrong action"
                );
            }
        }

        #[rstest]
        #[case(r#"term "42""#, &[StatementKind::Terminal])]
        #[case(r#"io "1"; do "2""#, &[StatementKind::Io, StatementKind::Process])]
        #[case(r#"io "5"; do "32"; term "Abyrvalg""#, &[StatementKind::Io, StatementKind::Process, StatementKind::Terminal])]
        fn sequence_types(#[case] input: &str, #[case] expected_values: &[StatementKind]) {
            let statements = statement_sequence.parse(input).unwrap();
            for (i, (actual, expected)) in statements.into_iter().zip(expected_values).enumerate() {
                assert_eq!(actual.kind, *expected, "statement #{i} has wrong kind");
            }
        }
    }
    #[rstest]
    #[case("{ ; }", 0)]
    #[case("{  }", 0)]
    #[case(
        r#"{ term "13"
        }"#,
        1
    )]
    #[case(
        r#"{ term "start";
            io "user name" }"#,
        2
    )]
    #[case(
        r#"{
            term "start"
            io "thine name"
            do "nothing"
        }"#,
        3
    )]
    fn block(#[case] input: &str, #[case] expected_count: usize) {
        let block = super::block
            .parse(input)
            .expect(&format!("{input:?} must be block"));
        assert_eq!(block.statements.len(), expected_count);
    }
}
