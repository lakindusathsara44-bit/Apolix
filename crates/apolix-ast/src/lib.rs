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

// ---------------------------------------------------------------------------
// Core syntax AST (0.2 proposal).
//
// Kept separate from the provisional v0.1 AST so the parser and semantic
// analyzer can migrate without silently changing the meaning of old source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreProgram {
    pub name: String,
    pub functions: Vec<CoreFunction>,
    pub main: Vec<CoreStatement>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreFunction {
    pub name: String,
    pub parameters: Vec<CoreParameter>,
    pub return_type: CoreTypeName,
    pub body: Vec<CoreStatement>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreParameter {
    pub name: String,
    pub ty: CoreTypeName,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreTypeName {
    Text,
    Int,
    Real,
    Bool,
    Byte,
    Unit,
    Null,
    Named(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreStatement {
    Let {
        name: String,
        ty: Option<CoreTypeName>,
        value: CoreExpression,
        span: Span,
    },
    Var {
        name: String,
        ty: Option<CoreTypeName>,
        value: CoreExpression,
        span: Span,
    },
    Assign {
        name: String,
        value: CoreExpression,
        span: Span,
    },
    Out {
        value: CoreExpression,
        span: Span,
    },
    /// A function call used as a statement; its result, if any, is discarded.
    Expression {
        value: CoreExpression,
        span: Span,
    },
    Return {
        value: Option<CoreExpression>,
        span: Span,
    },
    When {
        condition: CoreExpression,
        then_branch: Vec<CoreStatement>,
        else_branch: Vec<CoreStatement>,
        span: Span,
    },
    Loop {
        count: CoreExpression,
        body: Vec<CoreStatement>,
        span: Span,
    },
    While {
        condition: CoreExpression,
        body: Vec<CoreStatement>,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreUnaryOperator {
    Positive,
    Negative,
    Not,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreBinaryOperator {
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
pub enum CoreExpression {
    Integer(String, Span),
    Real(String, Span),
    Text(String, Span),
    Bool(bool, Span),
    Null(Span),
    Identifier(String, Span),
    Unary {
        operator: CoreUnaryOperator,
        operand: Box<CoreExpression>,
        span: Span,
    },
    Binary {
        left: Box<CoreExpression>,
        operator: CoreBinaryOperator,
        right: Box<CoreExpression>,
        span: Span,
    },
    Call {
        callee: Box<CoreExpression>,
        arguments: Vec<CoreExpression>,
        span: Span,
    },
    Group {
        expression: Box<CoreExpression>,
        span: Span,
    },
}

impl CoreExpression {
    pub fn span(&self) -> Span {
        match self {
            Self::Integer(_, span)
            | Self::Real(_, span)
            | Self::Text(_, span)
            | Self::Bool(_, span)
            | Self::Null(span)
            | Self::Identifier(_, span) => *span,
            Self::Unary { span, .. }
            | Self::Binary { span, .. }
            | Self::Call { span, .. }
            | Self::Group { span, .. } => *span,
        }
    }
}
