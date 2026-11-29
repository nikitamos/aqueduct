use std::borrow::Cow;

use winnow::{
    ModalResult, Parser,
    ascii::space1,
    combinator::*,
    error::{ContextError, ErrMode},
    stream::AsChar,
    token::{self, any, literal, none_of, one_of, take_till, take_until, take_while},
};

use crate::ast::{Statement, StatementKind, StringLiteral};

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
    (none_of(['\n', '"']).parse_next(input))
}

fn string_literal<'s>(input: &mut &'s str) -> ModalResult<StringLiteral<'s>> {
    // TODO: Make it string
    delimited("\"", repeat(0.., literal_char), "\"")
        .parse_next(input)
        .map(|x| StringLiteral(Cow::Owned(x)))
}

fn statement_tail<'s>(
    kind: StatementKind<'s>,
) -> impl Parser<&'s str, Statement<'s>, ErrMode<ContextError>> {
    move |input: &mut &'s str| {
        string_literal.parse_next(input).map(|action| Statement {
            kind: kind.clone(),
            action,
            aborts: false,
        })
    }
}

fn statement<'s>(input: &mut &'s str) -> ModalResult<Statement<'s>> {
    dispatch! { take_till(0.., AsChar::is_space);
        "do" => preceded(space1, statement_tail(StatementKind::Process)),
        "io" => preceded(space1, statement_tail(StatementKind::Io)),
        "term" => preceded(space1, statement_tail(StatementKind::Terminal)),
        "if" => todo,
        _ => todo // raise an error
    }
    .parse_next(input)
}


// #[cfg(false)]
#[cfg(test)]
pub mod tests {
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
        use crate::{ast::StatementKind, parser::{statement, statement_tail}};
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

            let parsed = statement(&mut statement_ref).expect(&stmt);

            assert_eq!(parsed.kind, expect_kind);
            assert_eq!(parsed.action.as_ref(), "tree");
        }
    }
}
