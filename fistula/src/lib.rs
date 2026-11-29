pub mod parser;
pub use parser::parse_string;
pub mod ast {
    use std::{
        borrow::Cow,
        ops::{Deref, Range},
    };

    #[derive(Debug, Clone)]
    pub struct Span(Range<usize>);

    #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
    pub struct StringLiteral<'a>(pub Cow<'a, str>);

    impl PartialEq<&str> for StringLiteral<'_> {
        fn eq(&self, other: &&str) -> bool {
            self.as_ref() == *other
        }
    }

    impl<'a> StringLiteral<'a> {
        pub fn borrowed(x: &'a str) -> Self {
            Self(Cow::Borrowed(x))
        }
        pub fn owned(x: String) -> Self {
            Self(Cow::Owned(x))
        }
    }

    impl AsRef<str> for StringLiteral<'_>
    {
        fn as_ref(&self) -> &str {
            self.deref().as_ref()
        }
    }

    impl Deref for StringLiteral<'_> {
        type Target = str;

        fn deref(&self) -> &Self::Target {
            self.0.deref()
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum StatementKind<'a> {
        Process,
        Io,
        Terminal,
        If(Box<Block<'a>>),
        IfElse(Box<Block<'a>>, Box<Block<'a>>),
    }
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Statement<'a> {
        pub kind: StatementKind<'a>,
        pub action: StringLiteral<'a>,
        pub aborts: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Block<'a> {
        pub statements: Vec<Statement<'a>>,
    }

    #[derive(Clone, Debug)]
    pub enum AstNode<'a> {
        StringLiteral(StringLiteral<'a>),
        Block(Block<'a>),
        Statement(Statement<'a>),
    }
    pub struct Node<'a> {
        pub span: Span,
        pub node: AstNode<'a>,
    }
}
