//! Abstract syntax tree for Apolix parser v0.1.
use apolix_lexer::Span;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub name: String,
    pub statements: Vec<Statement>,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeName {
    Text,
    Integer,
    Decimal,
    Boolean,
    Byte,
    Unit,
    Named(String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub ty: TypeName,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Define {
        name: String,
        ty: TypeName,
        value: Option<Expression>,
        span: Span,
    },
    Change {
        name: String,
        value: Expression,
        span: Span,
    },
    Display {
        value: Expression,
        span: Span,
    },
    Give {
        value: Option<Expression>,
        span: Span,
    },
    When {
        condition: Expression,
        then_branch: Vec<Statement>,
        otherwise_branch: Vec<Statement>,
        span: Span,
    },
    Repeat {
        count: Expression,
        body: Vec<Statement>,
        span: Span,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
        span: Span,
    },
    Function {
        name: String,
        parameters: Vec<Parameter>,
        return_type: TypeName,
        body: Vec<Statement>,
        span: Span,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnaryOperator {
    Positive,
    Negative,
    Not,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    And,
    Or,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Integer(String, Span),
    Decimal(String, Span),
    Text(String, Span),
    Boolean(bool, Span),
    Null(Span),
    Identifier(String, Span),
    Unary {
        operator: UnaryOperator,
        operand: Box<Expression>,
        span: Span,
    },
    Binary {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
        span: Span,
    },
    Call {
        callee: Box<Expression>,
        arguments: Vec<Expression>,
        span: Span,
    },
    Group {
        expression: Box<Expression>,
        span: Span,
    },
}
impl Expression {
    pub fn span(&self) -> Span {
        match self {
            Self::Integer(_, s)
            | Self::Decimal(_, s)
            | Self::Text(_, s)
            | Self::Boolean(_, s)
            | Self::Null(s)
            | Self::Identifier(_, s) => *s,
            Self::Unary { span, .. }
            | Self::Binary { span, .. }
            | Self::Call { span, .. }
            | Self::Group { span, .. } => *span,
        }
    }
}
