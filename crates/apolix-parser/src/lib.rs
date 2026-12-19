//! Recursive-descent and Pratt parser for the Apolix draft grammar.

mod core;
pub use core::{parse_core, CoreParseError, CoreParserError};
use apolix_ast::{
    BinaryOperator as B, Expression as E, Parameter, Program, Statement as S, TypeName as T,
    UnaryOperator as U,
};
use apolix_lexer::{Span, Token, TokenKind as K, lex};
use std::fmt;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}",
            self.span.line, self.span.column, self.message
        )
    }
}
impl std::error::Error for ParseError {}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParserError {
    Lexical(Vec<apolix_lexer::LexError>),
    Syntax(Vec<ParseError>),
}
impl fmt::Display for ParserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lexical(e) => write!(f, "{} lexical error(s)", e.len()),
            Self::Syntax(e) => write!(f, "{} syntax error(s)", e.len()),
        }
    }
}
impl std::error::Error for ParserError {}
pub fn parse(source: &str) -> Result<Program, ParserError> {
    let ts = lex(source).map_err(ParserError::Lexical)?;
    P {
        ts,
        i: 0,
        errors: vec![],
    }
    .program()
    .map_err(ParserError::Syntax)
}
struct P {
    ts: Vec<Token>,
    i: usize,
    errors: Vec<ParseError>,
}
#[derive(Clone, Copy)]
enum Stop {
    Finish,
    Otherwise,
    EndWhen,
    EndRepeat,
    EndWhile,
    EndFunction,
}
impl P {
    fn peek(&self) -> &Token {
        &self.ts[self.i.min(self.ts.len() - 1)]
    }
    fn prev(&self) -> &Token {
        &self.ts[self.i.saturating_sub(1)]
    }
    fn check(&self, k: &K) -> bool {
        std::mem::discriminant(&self.peek().kind) == std::mem::discriminant(k)
    }
    fn bump(&mut self) -> Token {
        let t = self.peek().clone();
        if !self.check(&K::Eof) {
            self.i += 1;
        }
        t
    }
    fn eat(&mut self, k: &K) -> bool {
        if self.check(k) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn err(&mut self, s: Span, m: &str) {
        self.errors.push(ParseError {
            message: m.into(),
            span: s,
        })
    }
    fn here(&mut self, m: &str) {
        self.err(self.peek().span, m)
    }
    fn need(&mut self, k: K, m: &str) -> Span {
        if self.check(&k) {
            self.bump().span
        } else {
            let s = self.peek().span;
            self.err(s, m);
            s
        }
    }
    fn ident(&mut self, m: &str) -> Option<(String, Span)> {
        let t = self.bump();
        if let K::Identifier(n) = t.kind {
            Some((n, t.span))
        } else {
            self.err(t.span, m);
            None
        }
    }
    fn nl(&mut self) {
        while self.eat(&K::Newline) {}
    }
    fn line(&mut self) {
        if !self.check(&K::Newline) && !self.check(&K::Eof) {
            self.here("expected end of line");
        }
        self.nl();
    }
    fn program(mut self) -> Result<Program, Vec<ParseError>> {
        self.nl();
        let a = self.peek().span;
        self.need(K::Project, "expected 'project'");
        let name = match self.bump().kind {
            K::String(s) => s,
            _ => {
                self.here("expected quoted project name");
                String::new()
            }
        };
        self.line();
        self.need(K::Begin, "expected 'begin'");
        self.line();
        let statements = self.block(&[Stop::Finish]);
        self.need(K::Finish, "expected 'finish'");
        self.nl();
        if !self.check(&K::Eof) {
            self.here("unexpected content after 'finish'");
        }
        if self.errors.is_empty() {
            Ok(Program {
                name,
                statements,
                span: join(a, self.peek().span),
            })
        } else {
            Err(self.errors)
        }
    }
    fn stop(&self, ss: &[Stop]) -> bool {
        ss.iter().any(|s| match s {
            Stop::Finish => self.check(&K::Finish),
            Stop::Otherwise => self.check(&K::Otherwise),
            Stop::EndWhen => self.check(&K::EndWhen),
            Stop::EndRepeat => self.check(&K::EndRepeat),
            Stop::EndWhile => self.check(&K::EndWhile),
            Stop::EndFunction => self.check(&K::EndFunction),
        })
    }
    fn block(&mut self, ss: &[Stop]) -> Vec<S> {
        let mut out = vec![];
        self.nl();
        while !self.check(&K::Eof) && !self.stop(ss) {
            let old = self.i;
            if let Some(s) = self.stmt() {
                out.push(s)
            }
            if old == self.i {
                self.here("unable to parse statement");
                self.bump();
            }
            if !self.check(&K::Newline) && !self.check(&K::Eof) && !self.stop(ss) {
                self.here("expected newline between statements");
                while !self.check(&K::Newline) && !self.check(&K::Eof) && !self.stop(ss) {
                    self.bump();
                }
            }
            self.nl();
        }
        out
    }
    fn stmt(&mut self) -> Option<S> {
        match self.peek().kind {
            K::Define => {
                let a = self.bump().span;
                let (n, _) = self.ident("expected variable name")?;
                self.need(K::As, "expected 'as'");
                let t = self.ty()?;
                let v = if self.eat(&K::Equal) {
                    self.expr(0)
                } else {
                    None
                };
                let z = v.as_ref().map(E::span).unwrap_or(self.prev().span);
                Some(S::Define {
                    name: n,
                    ty: t,
                    value: v,
                    span: join(a, z),
                })
            }
            K::Change => {
                let a = self.bump().span;
                let (n, _) = self.ident("expected variable name")?;
                self.need(K::To, "expected 'to'");
                let v = self.expr(0)?;
                Some(S::Change {
                    name: n,
                    span: join(a, v.span()),
                    value: v,
                })
            }
            K::Display => {
                let a = self.bump().span;
                let v = self.expr(0)?;
                Some(S::Display {
                    span: join(a, v.span()),
                    value: v,
                })
            }
            K::Give => {
                let a = self.bump().span;
                let v = if self.check(&K::Newline) || self.check(&K::EndFunction) {
                    None
                } else {
                    self.expr(0)
                };
                let z = v.as_ref().map(E::span).unwrap_or(a);
                Some(S::Give {
                    value: v,
                    span: join(a, z),
                })
            }
            K::When => {
                let a = self.bump().span;
                let c = self.expr(0)?;
                self.need(K::Then, "expected 'then'");
                self.line();
                let yes = self.block(&[Stop::Otherwise, Stop::EndWhen]);
                let no = if self.eat(&K::Otherwise) {
                    self.line();
                    self.block(&[Stop::EndWhen])
                } else {
                    vec![]
                };
                let z = self.need(K::EndWhen, "expected 'endwhen'");
                Some(S::When {
                    condition: c,
                    then_branch: yes,
                    otherwise_branch: no,
                    span: join(a, z),
                })
            }
            K::Repeat => {
                let a = self.bump().span;
                let c = self.expr(0)?;
                self.need(K::Times, "expected 'times'");
                self.line();
                let body = self.block(&[Stop::EndRepeat]);
                let z = self.need(K::EndRepeat, "expected 'endrepeat'");
                Some(S::Repeat {
                    count: c,
                    body,
                    span: join(a, z),
                })
            }
            K::While => {
                let a = self.bump().span;
                let c = self.expr(0)?;
                self.need(K::Do, "expected 'do'");
                self.line();
                let body = self.block(&[Stop::EndWhile]);
                let z = self.need(K::EndWhile, "expected 'endwhile'");
                Some(S::While {
                    condition: c,
                    body,
                    span: join(a, z),
                })
            }
            K::Function => {
                let a = self.bump().span;
                let (n, _) = self.ident("expected function name")?;
                self.need(K::LeftParen, "expected '('");
                let mut ps = vec![];
                if !self.check(&K::RightParen) {
                    loop {
                        let p = self.peek().span;
                        let (pn, _) = self.ident("expected parameter name")?;
                        self.need(K::As, "expected 'as'");
                        let t = self.ty()?;
                        ps.push(Parameter {
                            name: pn,
                            ty: t,
                            span: join(p, self.prev().span),
                        });
                        if !self.eat(&K::Comma) {
                            break;
                        }
                    }
                }
                self.need(K::RightParen, "expected ')'");
                self.need(K::Produces, "expected 'produces'");
                let ret = self.ty()?;
                self.line();
                let body = self.block(&[Stop::EndFunction]);
                let z = self.need(K::EndFunction, "expected 'endfunction'");
                Some(S::Function {
                    name: n,
                    parameters: ps,
                    return_type: ret,
                    body,
                    span: join(a, z),
                })
            }
            _ => {
                self.here("expected a supported statement");
                None
            }
        }
    }
    fn ty(&mut self) -> Option<T> {
        let t = self.bump();
        Some(match t.kind {
            K::TypeText => T::Text,
            K::TypeInteger => T::Integer,
            K::TypeDecimal => T::Decimal,
            K::TypeBoolean => T::Boolean,
            K::TypeByte => T::Byte,
            K::TypeUnit => T::Unit,
            K::Identifier(n) => T::Named(n),
            _ => {
                self.err(t.span, "expected type name");
                return None;
            }
        })
    }
    fn expr(&mut self, min: u8) -> Option<E> {
        let mut lhs = self.prefix()?;
        loop {
            if self.check(&K::LeftParen) {
                if 90 < min {
                    break;
                }
                let a = lhs.span();
                self.bump();
                let mut args = vec![];
                if !self.check(&K::RightParen) {
                    loop {
                        args.push(self.expr(0)?);
                        if !self.eat(&K::Comma) {
                            break;
                        }
                    }
                }
                let z = self.need(K::RightParen, "expected ')' after arguments");
                lhs = E::Call {
                    callee: Box::new(lhs),
                    arguments: args,
                    span: join(a, z),
                };
                continue;
            }
            let Some((op, l, r)) = binding(&self.peek().kind) else {
                break;
            };
            if l < min {
                break;
            }
            self.bump();
            let rhs = self.expr(r)?;
            let s = join(lhs.span(), rhs.span());
            lhs = E::Binary {
                left: Box::new(lhs),
                operator: op,
                right: Box::new(rhs),
                span: s,
            };
        }
        Some(lhs)
    }
    fn prefix(&mut self) -> Option<E> {
        let t = self.bump();
        match t.kind {
            K::Integer(v) => Some(E::Integer(v, t.span)),
            K::Decimal(v) => Some(E::Decimal(v, t.span)),
            K::String(v) => Some(E::Text(v, t.span)),
            K::True => Some(E::Boolean(true, t.span)),
            K::False => Some(E::Boolean(false, t.span)),
            K::Null => Some(E::Null(t.span)),
            K::Identifier(v) => Some(E::Identifier(v, t.span)),
            K::Plus | K::Minus | K::Not => {
                let op = match t.kind {
                    K::Plus => U::Positive,
                    K::Minus => U::Negative,
                    _ => U::Not,
                };
                let x = self.expr(80)?;
                Some(E::Unary {
                    operator: op,
                    span: join(t.span, x.span()),
                    operand: Box::new(x),
                })
            }
            K::LeftParen => {
                let x = self.expr(0)?;
                let z = self.need(K::RightParen, "expected ')'");
                Some(E::Group {
                    expression: Box::new(x),
                    span: join(t.span, z),
                })
            }
            _ => {
                self.err(t.span, "expected expression");
                None
            }
        }
    }
}
fn join(a: Span, b: Span) -> Span {
    Span {
        start: a.start,
        end: b.end,
        line: a.line,
        column: a.column,
        end_line: b.end_line,
        end_column: b.end_column,
    }
}
fn binding(k: &K) -> Option<(B, u8, u8)> {
    let (o, p) = match k {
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
    Some((o, p, p + 1))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_hello() {
        let p=parse("project \"HelloApolix\"\nbegin\ndefine name as text = \"Apolix\"\ndisplay \"Hello from \" + name\nfinish").unwrap();
        assert_eq!(p.name, "HelloApolix");
        assert_eq!(p.statements.len(), 2);
    }
    #[test]
    fn precedence() {
        let p = parse("project \"P\"\nbegin\ndisplay 1 + 2 * 3\nfinish").unwrap();
        let S::Display {
            value:
                E::Binary {
                    operator: B::Add,
                    right,
                    ..
                },
            ..
        } = &p.statements[0]
        else {
            panic!("addition expected")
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
    fn nested_blocks_and_function() {
        let s = "project \"P\"\nbegin\nwhen true then\ndisplay \"yes\"\notherwise\ndisplay \"no\"\nendwhen\nrepeat 3 times\ndisplay 1\nendrepeat\nfunction sum(a as integer, b as integer) produces integer\ngive a + b\nendfunction\nfinish";
        assert_eq!(parse(s).unwrap().statements.len(), 3);
    }
    #[test]
    fn syntax_errors_are_returned() {
        assert!(parse("project \"P\"\nbegin\ndisplay (1 + )\nfinish").is_err());
        assert!(parse("project \"P\"\nbegin\ndisplay 1").is_err());
    }
}
