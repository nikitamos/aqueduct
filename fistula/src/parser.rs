use std::borrow::Cow;

use winnow::{
    ModalResult, Parser,
    ascii::{line_ending, multispace0, multispace1, space0, space1},
    combinator::*,
    error::{ContextError, ErrMode, ParseError, StrContext, StrContextValue},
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

pub fn parse_string<'s>(input: &'s str) -> Result<AstNode<'s>, ParseError<&'s str, ContextError>> {
    delimited(multispace0, statement_sequence, multispace0)
        .parse(input)
        .map(|s| AstNode::Block(Block { statements: s }))
}

// #[cfg(false)]
#[cfg(test)]
mod tests {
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
        use std::assert_matches;

        use crate::{
            ast::{Statement, StatementKind, StringLiteral},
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

        mod decision {
            use crate::ast::Block;
            use crate::ast::Statement;
            use crate::ast::StatementKind;
            use crate::ast::StatementKind::If;
            use crate::ast::StringLiteral;
            use crate::parser::statement;
            use rstest::fixture;
            use rstest::rstest;
            use winnow::Parser;

            #[fixture]
            fn true_block() -> Box<Block<'static>> {
                Box::new(crate::ast::Block {
                    statements: vec![Statement {
                        kind: StatementKind::Process,
                        action: StringLiteral::borrowed("/summon creeper"),
                        aborts: false,
                    }],
                })
            }

            #[fixture]
            fn false_block() -> Box<Block<'static>> {
                Box::new(Block {
                    statements: vec![Statement {
                        kind: StatementKind::Process,
                        action: StringLiteral::borrowed("/summon warden"),
                        aborts: false,
                    }],
                })
            }

            #[rstest]
            fn r#if(true_block: Box<Block<'static>>) {
                let stmt = r#"if "boring" {do "/summon creeper" }"#;
                let parsed = statement.parse(stmt).expect("must be if statement");

                assert_eq!(
                    parsed,
                    Statement {
                        kind: StatementKind::If(true_block),
                        action: StringLiteral::borrowed("boring"),
                        aborts: false
                    }
                );
            }

            #[rstest]
            fn ifelse(true_block: Box<Block<'static>>, false_block: Box<Block<'static>>) {
                let stmt = r#"if "boring" {do "/summon creeper" } else {do "/summon warden" }"#;
                let parsed = statement.parse(stmt).expect("must be if statement");

                assert_eq!(
                    parsed,
                    Statement {
                        kind: StatementKind::IfElse(true_block, false_block),
                        action: StringLiteral::borrowed("boring"),
                        aborts: false
                    }
                );
            }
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
        #[case(r#"io "5"; do "32" ; term "Abyrvalg""#, &["5", "32", "Abyrvalg"])]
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

        #[rstest]
        #[case(r#"if "cond" { do "x" }
                     term "end""#)]
        #[case(r#"if "cond" { do "x" } ; term "end""#)]
        fn statement_after_if(#[case] input: &str) {
            let statements = statement_sequence.parse(input).unwrap();
            assert_matches!(
                statements[0],
                Statement {
                    kind: StatementKind::If(_),
                    ..
                }
            );
            assert_matches!(
                statements[1],
                Statement {
                    kind: StatementKind::Terminal,
                    ..
                }
            );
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
