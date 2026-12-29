//! Parser for the Apolix 0.2 core block syntax.
//!
//! This parser is deliberately separate from the legacy v0.1 parser. It builds
//! CoreProgram nodes and does not change the meaning of existing source files.

use apolix_ast::{
    CoreBinaryOperator as B, CoreExpression as E, CoreFunction, CoreParameter, CoreProgram,
    CoreStatement as S, CoreTypeName as T, CoreUnaryOperator as U,
};
use apolix_lexer::{LexError, Span, Token, TokenKind as K, lex};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreParseError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for CoreParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}",
            self.span.line, self.span.column, self.message
        )
    }
}

impl std::error::Error for CoreParseError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreParserError {
    Lexical(Vec<LexError>),
    Syntax(Vec<CoreParseError>),
}

impl fmt::Display for CoreParserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lexical(errors) => write!(f, "{} lexical error(s)", errors.len()),
            Self::Syntax(errors) => write!(f, "{} syntax error(s)", errors.len()),
        }
    }
}

impl std::error::Error for CoreParserError {}

/// Parse a complete Apolix 0.2 source file.
pub fn parse_core(source: &str) -> Result<CoreProgram, CoreParserError> {
    let tokens = lex(source).map_err(CoreParserError::Lexical)?;
    CoreParser::new(tokens)
        .program()
        .map_err(CoreParserError::Syntax)
}

struct CoreParser {
    tokens: Vec<Token>,
    index: usize,
    errors: Vec<CoreParseError>,
}

impl CoreParser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            index: 0,
            errors: Vec::new(),
        }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.index.min(self.tokens.len() - 1)]
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.index.saturating_sub(1)]
    }

    fn check(&self, kind: &K) -> bool {
        std::mem::discriminant(&self.peek().kind) == std::mem::discriminant(kind)
    }

    fn bump(&mut self) -> Token {
        let token = self.peek().clone();
        if !self.check(&K::Eof) {
            self.index += 1;
        }
        token
    }

    fn eat(&mut self, kind: &K) -> bool {
        if self.check(kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn error(&mut self, span: Span, message: impl Into<String>) {
        self.errors.push(CoreParseError {
            message: message.into(),
            span,
        });
    }

    fn expected(&mut self, kind: K, message: &str) -> Span {
        if self.check(&kind) {
            self.bump().span
        } else {
            let span = self.peek().span;
            self.error(span, message);
            span
        }
    }

    fn identifier(&mut self, message: &str) -> Option<(String, Span)> {
        let token = self.bump();
        match token.kind {
            K::Identifier(name) => Some((name, token.span)),
            _ => {
                self.error(token.span, message);
                None
            }
        }
    }

    fn separators(&mut self) {
        while self.eat(&K::Newline) || self.eat(&K::Semicolon) {}
    }

    fn statement_end(&mut self) {
        if self.eat(&K::Semicolon) {
            while self.eat(&K::Newline) {}
            return;
        }
        if self.check(&K::Newline) || self.check(&K::RightBrace) || self.check(&K::Eof) {
            self.separators();
            return;
        }
        self.error(
            self.peek().span,
            "expected ';' or a line break after statement",
        );
        while !self.check(&K::Semicolon)
            && !self.check(&K::Newline)
            && !self.check(&K::RightBrace)
            && !self.check(&K::Eof)
        {
            self.bump();
        }
        self.separators();
    }

    fn program(mut self) -> Result<CoreProgram, Vec<CoreParseError>> {
        self.separators();
        if self.check(&K::Dot) {
            return self.dot_program();
        }
        let start = self.peek().span;
        self.expected(K::Apolix, "expected 'apolix' at the start of the file");
        let name = match self.bump().kind {
            K::String(name) => name,
            _ => {
                self.error(self.previous().span, "expected a quoted program name");
                String::new()
            }
        };
        self.separators();
        self.expected(K::LeftBrace, "expected '{' after program name");
        self.separators();

        let mut functions = Vec::new();
        let mut main = None;
        while !self.check(&K::RightBrace) && !self.check(&K::Eof) {
            let before = self.index;
            match self.peek().kind {
                K::Fn => {
                    if let Some(function) = self.function() {
                        functions.push(function);
                    }
                }
                K::Main => {
                    let main_start = self.bump().span;
                    if main.is_some() {
                        self.error(main_start, "the program may contain only one 'main' block");
                    }
                    let body = self.block("main");
                    if main.is_none() {
                        main = Some(body);
                    }
                }
                _ => {
                    self.error(
                        self.peek().span,
                        "expected a function declaration or 'main' block",
                    );
                    self.synchronize_top_level();
                }
            }
            if self.index == before {
                self.bump();
            }
            self.separators();
        }

        let end = self.expected(K::RightBrace, "expected '}' to close the program");
        self.separators();
        if !self.check(&K::Eof) {
            self.error(
                self.peek().span,
                "unexpected content after the program's closing '}'",
            );
        }
        if main.is_none() {
            self.error(end, "program is missing its required 'main' block");
        }

        if self.errors.is_empty() {
            Ok(CoreProgram {
                name,
                functions,
                main: main.unwrap_or_default(),
                span: join(start, end),
            })
        } else {
            Err(self.errors)
        }
    }

    /// Parse compact Dot Syntax as an implicit main program.
    fn dot_program(mut self) -> Result<CoreProgram, Vec<CoreParseError>> {
        let start = self.peek().span;
        let mut statements = Vec::new();
        while !self.check(&K::Eof) {
            let before = self.index;
            if let Some(statement) = self.statement() {
                statements.push(statement);
            }
            if self.index == before {
                self.error(self.peek().span, "unable to parse Dot Syntax command");
                self.bump();
            }
            self.separators();
        }
        let end = self.peek().span;
        if self.errors.is_empty() {
            Ok(CoreProgram {
                name: "DotProgram".to_owned(),
                functions: Vec::new(),
                main: statements,
                span: join(start, end),
            })
        } else {
            Err(self.errors)
        }
    }

    fn synchronize_top_level(&mut self) {
        while !self.check(&K::Fn)
            && !self.check(&K::Main)
            && !self.check(&K::RightBrace)
            && !self.check(&K::Eof)
        {
            self.bump();
        }
    }

    fn function(&mut self) -> Option<CoreFunction> {
        let start = self.expected(K::Fn, "expected 'fn'");
        let (name, _) = self.identifier("expected function name")?;
        self.expected(K::LeftParen, "expected '(' after function name");
        let mut parameters = Vec::new();

        if !self.check(&K::RightParen) {
            loop {
                let parameter_start = self.peek().span;
                let (parameter_name, _) = self.identifier("expected parameter name")?;
                self.expected(K::Colon, "expected ':' after parameter name");
                let ty = self.ty()?;
                let parameter_end = self.previous().span;
                parameters.push(CoreParameter {
                    name: parameter_name,
                    ty,
                    span: join(parameter_start, parameter_end),
                });
                if !self.eat(&K::Comma) {
                    break;
                }
            }
        }

        self.expected(K::RightParen, "expected ')' after function parameters");
        self.expected(K::Arrow, "expected '->' and a return type");
        let return_type = self.ty()?;
        self.separators();
        let (body, end) = self.block_with_span("function");
        Some(CoreFunction {
            name,
            parameters,
            return_type,
            body,
            span: join(start, end),
        })
    }

    fn ty(&mut self) -> Option<T> {
        let token = self.bump();
        Some(match token.kind {
            K::TypeText => T::Text,
            K::TypeInt => T::Int,
            K::TypeReal => T::Real,
            K::TypeBool => T::Bool,
            K::TypeByte => T::Byte,
            K::TypeUnit => T::Unit,
            K::TypeNull => T::Null,
            K::Identifier(name) => T::Named(name),
            _ => {
                self.error(token.span, "expected a type name");
                return None;
            }
        })
    }

    fn block(&mut self, label: &str) -> Vec<S> {
        self.block_with_span(label).0
    }

    fn block_with_span(&mut self, label: &str) -> (Vec<S>, Span) {
        let start = self.expected(
            K::LeftBrace,
            &format!("expected '{{' to start {label} block"),
        );
        self.separators();
        let mut statements = Vec::new();

        while !self.check(&K::RightBrace) && !self.check(&K::Eof) {
            let before = self.index;
            if let Some(statement) = self.statement() {
                statements.push(statement);
            }
            if self.index == before {
                self.error(self.peek().span, "unable to parse statement");
                self.bump();
            }
            self.separators();
        }

        let end = self.expected(
            K::RightBrace,
            &format!("expected '}}' to close {label} block"),
        );
        (statements, join(start, end))
    }

    fn statement(&mut self) -> Option<S> {
        match self.peek().kind {
            K::Let | K::Var => {
                let is_mutable = self.check(&K::Var);
                let start = self.bump().span;
                let (name, _) = self.identifier("expected variable name")?;
                let ty = if self.eat(&K::Colon) { self.ty() } else { None };
                self.expected(K::Initialize, "expected ':=' before the initial value");
                let value = self.expression(0)?;
                let end = value.span();
                self.statement_end();
                if is_mutable {
                    Some(S::Var {
                        name,
                        ty,
                        value,
                        span: join(start, end),
                    })
                } else {
                    Some(S::Let {
                        name,
                        ty,
                        value,
                        span: join(start, end),
                    })
                }
            }
            K::Identifier(_) => {
                let target = self.expression(0)?;
                if self.eat(&K::Update) {
                    let (name, start) = match target {
                        E::Identifier(name, start) => (name, start),
                        other => {
                            self.error(
                                other.span(),
                                "only a variable name can be assigned with '<-'",
                            );
                            return None;
                        }
                    };
                    let value = self.expression(0)?;
                    let end = value.span();
                    self.statement_end();
                    return Some(S::Assign {
                        name,
                        value,
                        span: join(start, end),
                    });
                }
                if !matches!(&target, E::Call { .. }) {
                    self.error(
                        target.span(),
                        "expected '<-' for assignment or a function call",
                    );
                    return None;
                }
                let span = target.span();
                self.statement_end();
                Some(S::Expression {
                    value: target,
                    span,
                })
            }
            K::Out => {
                let start = self.bump().span;
                self.expected(K::LeftParen, "expected '(' after 'out'");
                let value = self.expression(0)?;
                let end = self.expected(K::RightParen, "expected ')' after output value");
                self.statement_end();
                Some(S::Out {
                    value,
                    span: join(start, end),
                })
            }
            K::Return => {
                let start = self.bump().span;
                let value = if self.check(&K::Semicolon)
                    || self.check(&K::Newline)
                    || self.check(&K::RightBrace)
                    || self.check(&K::Eof)
                {
                    None
                } else {
                    self.expression(0)
                };
                let end = value.as_ref().map(E::span).unwrap_or(start);
                self.statement_end();
                Some(S::Return {
                    value,
                    span: join(start, end),
                })
            }
            K::Dot => self.dot_statement(),
            K::When => self.when_statement(),
            K::Loop => self.loop_statement(),
            K::While => self.while_statement(),
            _ => {
                self.error(self.peek().span, "expected a supported statement");
                None
            }
        }
    }

    /// Parse a compact command beginning with a dot, for example .l "Hello".
    fn dot_statement(&mut self) -> Option<S> {
        let start = self.expected(K::Dot, "expected '.' before Dot Syntax command");
        let (command, command_span) = self.identifier("expected a Dot Syntax command letter")?;
        match command.as_str() {
            "l" => {
                let value = self.expression(0)?;
                let end = value.span();
                self.statement_end();
                Some(S::Out {
                    value,
                    span: join(start, end),
                })
            }
            "v" => {
                let (name, _) = self.identifier("expected a variable name after '.v'")?;
                self.expected(
                    K::Equal,
                    "expected '=' after variable name in '.v' declaration",
                );
                let value = self.expression(0)?;
                let end = value.span();
                self.statement_end();
                Some(S::Var {
                    name,
                    ty: None,
                    value,
                    span: join(start, end),
                })
            }
            "c" => {
                let condition = self.expression(0)?;
                self.separators();
                let then_branch = self.block(".c condition");
                self.separators();
                let else_branch = if self.check(&K::Dot) {
                    let save = self.index;
                    self.bump();
                    match self.identifier("expected command after '.'") {
                        Some((name, _)) if name == "e" => {
                            self.separators();
                            self.block(".e alternative")
                        }
                        _ => {
                            self.index = save;
                            Vec::new()
                        }
                    }
                } else {
                    Vec::new()
                };
                let end = self.previous().span;
                Some(S::When {
                    condition,
                    then_branch,
                    else_branch,
                    span: join(start, end),
                })
            }
            "r" => {
                let count = self.expression(0)?;
                self.separators();
                let (body, end) = self.block_with_span(".r repeat");
                Some(S::Loop {
                    count,
                    body,
                    span: join(start, end),
                })
            }
            "w" => {
                let condition = self.expression(0)?;
                self.separators();
                let (body, end) = self.block_with_span(".w while");
                Some(S::While {
                    condition,
                    body,
                    span: join(start, end),
                })
            }
            _ => {
                self.error(
                    command_span,
                    format!("unknown Dot Syntax command '.{command}'"),
                );
                None
            }
        }
    }

    fn when_statement(&mut self) -> Option<S> {
        let start = self.bump().span;
        let condition = self.expression(0)?;
        self.separators();
        let then_branch = self.block("when");
        self.separators();
        let else_branch = if self.eat(&K::Else) {
            self.separators();
            self.block("else")
        } else {
            Vec::new()
        };
        let end = self.previous().span;
        Some(S::When {
            condition,
            then_branch,
            else_branch,
            span: join(start, end),
        })
    }

    fn loop_statement(&mut self) -> Option<S> {
        let start = self.bump().span;
        let count = self.expression(0)?;
        self.expected(K::Times, "expected 'times' after loop count");
        self.separators();
        let (body, end) = self.block_with_span("loop");
        Some(S::Loop {
            count,
            body,
            span: join(start, end),
        })
    }

    fn while_statement(&mut self) -> Option<S> {
        let start = self.bump().span;
        let condition = self.expression(0)?;
        self.separators();
        let (body, end) = self.block_with_span("while");
        Some(S::While {
            condition,
            body,
            span: join(start, end),
        })
    }

    fn expression(&mut self, minimum: u8) -> Option<E> {
        let mut left = self.prefix()?;
        loop {
            if self.check(&K::LeftParen) {
                if 90 < minimum {
                    break;
                }
                let start = left.span();
                self.bump();
                let mut arguments = Vec::new();
                if !self.check(&K::RightParen) {
                    loop {
                        arguments.push(self.expression(0)?);
                        if !self.eat(&K::Comma) {
                            break;
                        }
                    }
                }
                let end = self.expected(K::RightParen, "expected ')' after arguments");
                left = E::Call {
                    callee: Box::new(left),
                    arguments,
                    span: join(start, end),
                };
                continue;
            }

            let Some((operator, left_power, right_power)) = binding(&self.peek().kind) else {
                break;
            };
            if left_power < minimum {
                break;
            }
            self.bump();
            let right = self.expression(right_power)?;
            let span = join(left.span(), right.span());
            left = E::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
                span,
            };
        }
        Some(left)
    }

    fn prefix(&mut self) -> Option<E> {
        let token = self.bump();
        match token.kind {
            K::Integer(value) => Some(E::Integer(value, token.span)),
            K::Decimal(value) => Some(E::Real(value, token.span)),
            K::String(value) => Some(E::Text(value, token.span)),
            K::True => Some(E::Bool(true, token.span)),
            K::False => Some(E::Bool(false, token.span)),
            K::Null => Some(E::Null(token.span)),
            K::Identifier(name) => Some(E::Identifier(name, token.span)),
            K::Plus | K::Minus | K::Not | K::Bang => {
                let operator = match token.kind {
                    K::Plus => U::Positive,
                    K::Minus => U::Negative,
                    _ => U::Not,
                };
                let operand = self.expression(80)?;
                Some(E::Unary {
                    operator,
                    span: join(token.span, operand.span()),
                    operand: Box::new(operand),
                })
            }
            K::LeftParen => {
                let expression = self.expression(0)?;
                let end = self.expected(K::RightParen, "expected ')' after expression");
                Some(E::Group {
                    expression: Box::new(expression),
                    span: join(token.span, end),
                })
            }
            _ => {
                self.error(token.span, "expected expression");
                None
            }
        }
    }
}

fn binding(kind: &K) -> Option<(B, u8, u8)> {
    let (operator, precedence) = match kind {
        K::Or => (B::Or, 10),
        K::And => (B::And, 20),
        K::EqualEqual => (B::Equal, 30),
        K::BangEqual => (B::NotEqual, 30),
        K::Less => (B::Less, 40),
        K::LessEqual => (B::LessEqual, 40),
        K::Greater => (B::Greater, 40),
        K::GreaterEqual => (B::GreaterEqual, 40),
        K::Plus => (B::Add, 50),
        K::Minus => (B::Subtract, 50),
        K::Star => (B::Multiply, 60),
        K::Slash => (B::Divide, 60),
        K::Percent => (B::Remainder, 60),
        _ => return None,
    };
    Some((operator, precedence, precedence + 1))
}

fn join(start: Span, end: Span) -> Span {
    Span {
        start: start.start,
        end: end.end,
        line: start.line,
        column: start.column,
        end_line: end.end_line,
        end_column: end.end_column,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_core_program_with_typed_function_and_main() {
        let source = r#"
            apolix "FirstProgram" {
                fn add(left: Int, right: Int) -> Int {
                    return left + right;
                }

                main {
                    let name: Text := "Apolix";
                    var total: Int := add(12, 8);
                    total <- total + 1;
                    out("Hello, " + name);
                    when total >= 20 {
                        out("Passed");
                    } else {
                        out("Try again");
                    }
                    loop 3 times {
                        out(total);
                    }
                    while total < 30 {
                        total <- total + 1;
                    }
                }
            }
        "#;

        let program = parse_core(source).unwrap();
        assert_eq!(program.name, "FirstProgram");
        assert_eq!(program.functions.len(), 1);
        assert_eq!(program.main.len(), 7);
    }

    #[test]
    fn parses_null_literal_in_core_expression() {
        let program = parse_core(r#"apolix "Null" { main { out(null); } }"#).unwrap();
        let S::Out {
            value: E::Null(_), ..
        } = &program.main[0]
        else {
            panic!("Null expression expected");
        };
    }

    #[test]
    fn preserves_operator_precedence() {
        let program = parse_core(r#"apolix "P" { main { out(1 + 2 * 3); } }"#).unwrap();
        let S::Out { value, .. } = &program.main[0] else {
            panic!("output statement expected");
        };
        let E::Binary {
            operator: B::Add,
            right,
            ..
        } = value
        else {
            panic!("addition must be the root expression");
        };
        assert!(matches!(
            **right,
            E::Binary {
                operator: B::Multiply,
                ..
            }
        ));
    }

    #[test]
    fn rejects_missing_main_and_missing_semicolon() {
        assert!(parse_core(r#"apolix "P" { fn f() -> Unit {} }"#).is_err());
        assert!(parse_core(r#"apolix "P" { main { let x := 1 out(x); } }"#).is_err());
    }

    #[test]
    fn parses_single_line_dot_hello_world() {
        let program = parse_core(r#".l "Hello world""#).unwrap();
        assert_eq!(program.name, "DotProgram");
        assert_eq!(program.main.len(), 1);
        assert!(matches!(program.main[0], S::Out { .. }));
    }

    #[test]
    fn parses_dot_declarations_conditions_and_loops() {
        let source = r#"
            .v score = 0
            .w score < 3 {
                .l score
                score <- score + 1
            }
            .c score == 3 {
                .l "Done"
            }
            .e {
                .l "Not done"
            }
            .r 2 {
                .l "Again"
            }
        "#;
        let program = parse_core(source).unwrap();
        assert_eq!(program.main.len(), 4);
        assert!(matches!(program.main[0], S::Var { .. }));
        assert!(matches!(program.main[1], S::While { .. }));
        assert!(matches!(program.main[2], S::When { .. }));
        assert!(matches!(program.main[3], S::Loop { .. }));
    }

    #[test]
    fn rejects_unknown_dot_commands() {
        assert!(parse_core(".z \"unknown\"").is_err());
    }

    #[test]
    fn reports_unclosed_blocks() {
        assert!(parse_core(r#"apolix "P" { main { out("x"); }"#).is_err());
    }
}
