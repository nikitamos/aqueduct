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
        ast::{Statement, StatementKind},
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

mod parse_string {
    use crate::ast::{AstNode, StatementKind};
    use crate::parser::parse_string;
    use rstest::rstest;

    #[test]
    fn parses_sample_flowchart() {
        // Arrange
        let source = r#"
            term "start"
            io "x"
            do "y"
            if "??" {
                do "z"
                io "w"
            } else {
                do "8"
            }
            term "end"
        "#;

        // Act
        let ast = parse_string(source).expect("sample must be valid");

        // Assert
        let AstNode::Block(block) = ast else {
            panic!("top level must be a block");
        };
        assert_eq!(block.statements.len(), 5);
        assert!(matches!(block.statements[0].kind, StatementKind::Terminal));
        assert!(matches!(block.statements[3].kind, StatementKind::IfElse(_, _)));
    }

    #[rstest]
    #[case("")]
    #[case("   \n\t ")]
    #[case(";")]
    #[case("\n; \n")]
    fn empty_input_produces_empty_block(#[case] source: &str) {
        // Act
        let ast = parse_string(source).expect("empty source is valid");

        // Assert
        let AstNode::Block(block) = ast else {
            panic!("top level must be a block");
        };
        assert!(block.statements.is_empty());
    }

    #[rstest]
    #[case("unknown", "unexpected input")]
    #[case("do", "invalid statement")]
    #[case("if \"condition\" {", "unexpected input")]
    #[case("term \"unterminated", "string literal")]
    fn invalid_input_reports_human_readable_message(
        #[case] source: &str,
        #[case] expected_message: &str,
    ) {
        // Act
        let error = parse_string(source).expect_err("source must be invalid");

        // Assert
        assert!(
            error.message().contains(expected_message),
            "message was: {}",
            error.message()
        );
    }

    #[rstest]
    #[case("unknown", 1, 1)]
    #[case("do \"x\"\nterm", 2, 5)]
    #[case("  do", 1, 5)]
    fn error_contains_line_and_column(#[case] source: &str, #[case] line: usize, #[case] column: usize) {
        // Act
        let error = parse_string(source).expect_err("source must be invalid");
        let rendered = error.to_string();

        // Assert
        assert_eq!(error.line_col(), (line, column));
        assert!(rendered.contains(&format!("line {line}, column {column}")));
    }

    #[test]
    fn single_line_error_always_contains_position() {
        // Arrange
        let source = "not a statement";

        // Act
        let error = parse_string(source).expect_err("source must be invalid");
        let rendered = error.to_string();

        // Assert
        assert!(rendered.contains("parse error at line 1, column 1"));
        assert!(rendered.contains("unexpected input"));
        assert!(rendered.contains("not a statement"));
    }

    #[test]
    fn error_exposes_source_offset_and_input() {
        // Arrange
        let source = "term \"ok\"\n?";

        let error = parse_string(source).expect_err("source must be invalid");

        // Act / Assert
        assert_eq!(error.input(), source);
        assert!(error.offset() > 0);
        assert!(!error.message().is_empty());
    }

    #[test]
    fn nested_if_with_else_is_parsed() {
        // Arrange
        let source = r#"
            if "outer" {
                if "inner" {
                    do "yes"
                } else {
                    do "no"
                }
            }
        "#;

        // Act
        let ast = parse_string(source).expect("nested conditional must be valid");

        // Assert
        let AstNode::Block(block) = ast else {
            panic!("top level must be a block");
        };
        assert_eq!(block.statements.len(), 1);
        let StatementKind::If(inner) = &block.statements[0].kind else {
            panic!("expected if without else");
        };
        assert_eq!(inner.statements.len(), 1);
        assert!(matches!(inner.statements[0].kind, StatementKind::IfElse(_, _)));
    }
}
