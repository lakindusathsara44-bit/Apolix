//! Apolix lexer.
//!
//! The lexer converts UTF-8 source text into a token stream while preserving
//! byte offsets and 1-based line/column positions. It intentionally does not
//! perform parsing or type checking.

use std::fmt;

/// A half-open source range. Offsets are UTF-8 byte offsets; line and column
/// values are 1-based, and columns count Unicode scalar values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

impl Span {
    fn new(
        start: usize,
        end: usize,
        line: usize,
        column: usize,
        end_line: usize,
        end_column: usize,
    ) -> Self {
        Self {
            start,
            end,
            line,
            column,
            end_line,
            end_column,
        }
    }
}

/// All lexical categories currently recognized by the Apolix draft grammar.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TokenKind {
    // Identifiers and literals
    Identifier(String),
    Integer(String),
    Decimal(String),
    String(String),

    // Program and declaration keywords
    Apolix,
    Main,
    Let,
    Var,
    Fn,
    Return,
    Out,
    Else,
    Loop,
    Project,
    Begin,
    Finish,
    Define,
    Change,
    As,
    To,
    Constant,
    Produces,
    Give,
    Display,

    // Primitive type keywords
    TypeText,
    TypeInt,
    TypeReal,
    TypeBool,
    TypeInteger,
    TypeDecimal,
    TypeBoolean,
    TypeByte,
    TypeUnit,
    TypeNull,

    // Values and control flow
    True,
    False,
    Null,
    When,
    Then,
    Otherwise,
    EndWhen,
    Repeat,
    Times,
    EndRepeat,
    While,
    Do,
    EndWhile,
    Function,
    EndFunction,

    // Composite types and error/contracts
    Structure,
    Field,
    EndStructure,
    Class,
    EndClass,
    Attempt,
    Recover,
    Error,
    EndAttempt,
    Allow,
    Verify,
    Require,

    // Logical operators
    And,
    Or,
    Not,

    // Arithmetic and comparison operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Equal,
    EqualEqual,
    Initialize,
    Update,
    Arrow,
    Bang,
    BangEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,

    // Delimiters
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    LeftBrace,
    RightBrace,
    Comma,
    Colon,
    Dot,
    Semicolon,

    Newline,
    Eof,
}

impl TokenKind {
    /// Returns a stable, human-readable category name without literal data.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Identifier(_) => "identifier",
            Self::Integer(_) => "integer literal",
            Self::Decimal(_) => "decimal literal",
            Self::String(_) => "string literal",
            Self::Apolix => "apolix",
            Self::Main => "main",
            Self::Let => "let",
            Self::Var => "var",
            Self::Fn => "fn",
            Self::Return => "return",
            Self::Out => "out",
            Self::Else => "else",
            Self::Loop => "loop",
            Self::Project => "project",
            Self::Begin => "begin",
            Self::Finish => "finish",
            Self::Define => "define",
            Self::Change => "change",
            Self::As => "as",
            Self::To => "to",
            Self::Constant => "constant",
            Self::Produces => "produces",
            Self::Give => "give",
            Self::Display => "display",
            Self::TypeText => "Text",
            Self::TypeInt => "Int",
            Self::TypeReal => "Real",
            Self::TypeBool => "Bool",
            Self::TypeInteger => "integer",
            Self::TypeDecimal => "decimal",
            Self::TypeBoolean => "boolean",
            Self::TypeByte => "byte",
            Self::TypeUnit => "unit",
            Self::TypeNull => "Null",
            Self::True => "true",
            Self::False => "false",
            Self::Null => "null",
            Self::When => "when",
            Self::Then => "then",
            Self::Otherwise => "otherwise",
            Self::EndWhen => "endwhen",
            Self::Repeat => "repeat",
            Self::Times => "times",
            Self::EndRepeat => "endrepeat",
            Self::While => "while",
            Self::Do => "do",
            Self::EndWhile => "endwhile",
            Self::Function => "function",
            Self::EndFunction => "endfunction",
            Self::Structure => "structure",
            Self::Field => "field",
            Self::EndStructure => "endstructure",
            Self::Class => "class",
            Self::EndClass => "endclass",
            Self::Attempt => "attempt",
            Self::Recover => "recover",
            Self::Error => "error",
            Self::EndAttempt => "endattempt",
            Self::Allow => "allow",
            Self::Verify => "verify",
            Self::Require => "require",
            Self::And => "and",
            Self::Or => "or",
            Self::Not => "not",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Star => "*",
            Self::Slash => "/",
            Self::Percent => "%",
            Self::Equal => "=",
            Self::EqualEqual => "==",
            Self::Initialize => ":=",
            Self::Update => "<-",
            Self::Arrow => "->",
            Self::Bang => "!",
            Self::BangEqual => "!=",
            Self::Less => "<",
            Self::LessEqual => "<=",
            Self::Greater => ">",
            Self::GreaterEqual => ">=",
            Self::LeftParen => "(",
            Self::RightParen => ")",
            Self::LeftBracket => "[",
            Self::RightBracket => "]",
            Self::LeftBrace => "{",
            Self::RightBrace => "}",
            Self::Comma => ",",
            Self::Colon => ":",
            Self::Dot => ".",
            Self::Semicolon => ";",
            Self::Newline => "newline",
            Self::Eof => "end of file",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}",
            self.span.line, self.span.column, self.message
        )
    }
}

impl std::error::Error for LexError {}

/// Tokenize an Apolix source string. All lexical errors are returned together.
pub fn lex(source: &str) -> Result<Vec<Token>, Vec<LexError>> {
    Scanner::new(source).scan()
}

struct Scanner<'a> {
    source: &'a str,
    offset: usize,
    line: usize,
    column: usize,
    tokens: Vec<Token>,
    errors: Vec<LexError>,
}

impl<'a> Scanner<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            offset: 0,
            line: 1,
            column: 1,
            tokens: Vec::new(),
            errors: Vec::new(),
        }
    }

    fn scan(mut self) -> Result<Vec<Token>, Vec<LexError>> {
        while let Some(ch) = self.peek() {
            match ch {
                ' ' | '\t' | '\r' => {
                    self.bump();
                }
                '\n' => self.newline(),
                '#' => self.line_comment(),
                '"' => self.string(),
                '0'..='9' => self.number(),
                ch if is_identifier_start(ch) => self.identifier(),
                '+' => self.single(TokenKind::Plus),
                '-' => self.minus_or_arrow(),
                '*' => self.single(TokenKind::Star),
                '/' => self.single(TokenKind::Slash),
                '%' => self.single(TokenKind::Percent),
                '(' => self.single(TokenKind::LeftParen),
                ')' => self.single(TokenKind::RightParen),
                '[' => self.single(TokenKind::LeftBracket),
                ']' => self.single(TokenKind::RightBracket),
                '{' => self.single(TokenKind::LeftBrace),
                '}' => self.single(TokenKind::RightBrace),
                ',' => self.single(TokenKind::Comma),
                ':' => self.colon_or_initialize(),
                ';' => self.single(TokenKind::Semicolon),
                '.' => self.single(TokenKind::Dot),
                '=' => self.paired('=', TokenKind::EqualEqual, TokenKind::Equal),
                '!' => self.paired('=', TokenKind::BangEqual, TokenKind::Bang),
                '<' => self.less_or_update(),
                '>' => self.paired('=', TokenKind::GreaterEqual, TokenKind::Greater),
                _ => self.unexpected_character(),
            }
        }

        let span = Span::new(
            self.offset,
            self.offset,
            self.line,
            self.column,
            self.line,
            self.column,
        );
        self.tokens.push(Token {
            kind: TokenKind::Eof,
            span,
        });

        if self.errors.is_empty() {
            Ok(self.tokens)
        } else {
            Err(self.errors)
        }
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.offset..)?.chars().next()
    }

    fn peek_next(&self) -> Option<char> {
        let mut chars = self.source.get(self.offset..)?.chars();
        chars.next()?;
        chars.next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.offset += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn mark(&self) -> (usize, usize, usize) {
        (self.offset, self.line, self.column)
    }

    fn emit(&mut self, kind: TokenKind, start: (usize, usize, usize)) {
        let (offset, line, column) = start;
        self.tokens.push(Token {
            kind,
            span: Span::new(offset, self.offset, line, column, self.line, self.column),
        });
    }

    fn error(&mut self, message: impl Into<String>, start: (usize, usize, usize)) {
        let (offset, line, column) = start;
        self.errors.push(LexError {
            message: message.into(),
            span: Span::new(offset, self.offset, line, column, self.line, self.column),
        });
    }

    fn single(&mut self, kind: TokenKind) {
        let start = self.mark();
        self.bump();
        self.emit(kind, start);
    }

    fn paired(&mut self, expected: char, paired: TokenKind, single: TokenKind) {
        let start = self.mark();
        self.bump();
        if self.peek() == Some(expected) {
            self.bump();
            self.emit(paired, start);
        } else {
            self.emit(single, start);
        }
    }

    fn colon_or_initialize(&mut self) {
        let start = self.mark();
        self.bump();
        if self.peek() == Some('=') {
            self.bump();
            self.emit(TokenKind::Initialize, start);
        } else {
            self.emit(TokenKind::Colon, start);
        }
    }

    fn minus_or_arrow(&mut self) {
        let start = self.mark();
        self.bump();
        if self.peek() == Some('>') {
            self.bump();
            self.emit(TokenKind::Arrow, start);
        } else {
            self.emit(TokenKind::Minus, start);
        }
    }

    fn less_or_update(&mut self) {
        let start = self.mark();
        self.bump();
        match self.peek() {
            Some('=') => {
                self.bump();
                self.emit(TokenKind::LessEqual, start);
            }
            Some('-') => {
                self.bump();
                self.emit(TokenKind::Update, start);
            }
            _ => self.emit(TokenKind::Less, start),
        }
    }

    fn newline(&mut self) {
        let start = self.mark();
        self.bump();
        self.emit(TokenKind::Newline, start);
    }

    fn line_comment(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                break;
            }
            self.bump();
        }
    }

    fn identifier(&mut self) {
        let start = self.mark();
        self.bump();
        while self.peek().is_some_and(is_identifier_continue) {
            self.bump();
        }
        let text = &self.source[start.0..self.offset];
        self.emit(
            keyword(text).unwrap_or_else(|| TokenKind::Identifier(text.to_owned())),
            start,
        );
    }

    fn number(&mut self) {
        let start = self.mark();
        while self
            .peek()
            .is_some_and(|ch| ch.is_ascii_digit() || ch == '_')
        {
            self.bump();
        }

        let mut is_decimal = false;
        if self.peek() == Some('.') {
            match self.peek_next() {
                Some(ch) if ch.is_ascii_digit() => {
                    is_decimal = true;
                    self.bump();
                    while self
                        .peek()
                        .is_some_and(|ch| ch.is_ascii_digit() || ch == '_')
                    {
                        self.bump();
                    }
                }
                // A separator immediately after the decimal point is almost
                // certainly a malformed decimal (for example, 1._2). Consume
                // the malformed numeric run so it produces one useful error.
                Some('_') => {
                    self.bump();
                    while self
                        .peek()
                        .is_some_and(|ch| ch.is_ascii_digit() || ch == '_')
                    {
                        self.bump();
                    }
                    self.error("numeric separators must appear between digits", start);
                    return;
                }
                _ => {}
            }
        }

        let raw = &self.source[start.0..self.offset];
        if !valid_numeric_separators(raw) {
            self.error("numeric separators must appear between digits", start);
            return;
        }
        let normalized = raw.replace('_', "");
        if is_decimal {
            self.emit(TokenKind::Decimal(normalized), start);
        } else {
            self.emit(TokenKind::Integer(normalized), start);
        }
    }

    fn string(&mut self) {
        let start = self.mark();
        self.bump(); // opening quote
        let mut value = String::new();

        while let Some(ch) = self.peek() {
            match ch {
                '"' => {
                    self.bump();
                    self.emit(TokenKind::String(value), start);
                    return;
                }
                '\n' => {
                    self.error("newline in string literal; use \\n for a newline", start);
                    return;
                }
                '\\' => {
                    self.bump();
                    match self.bump() {
                        Some('"') => value.push('"'),
                        Some('\\') => value.push('\\'),
                        Some('n') => value.push('\n'),
                        Some('r') => value.push('\r'),
                        Some('t') => value.push('\t'),
                        Some('0') => value.push('\0'),
                        Some(other) => {
                            self.error(format!("unsupported escape sequence: \\{other}"), start);
                            return;
                        }
                        None => {
                            self.error("unterminated escape sequence", start);
                            return;
                        }
                    }
                }
                other => {
                    value.push(other);
                    self.bump();
                }
            }
        }

        self.error("unterminated string literal", start);
    }

    fn unexpected_character(&mut self) {
        let start = self.mark();
        if let Some(ch) = self.bump() {
            self.error(format!("unexpected character {ch:?}"), start);
        }
    }
}

fn valid_numeric_separators(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    bytes.iter().enumerate().all(|(index, byte)| {
        *byte != b'_'
            || (index > 0
                && index + 1 < bytes.len()
                && bytes[index - 1].is_ascii_digit()
                && bytes[index + 1].is_ascii_digit())
    })
}

fn is_identifier_start(ch: char) -> bool {
    ch.is_ascii_alphabetic() || ch == '_'
}

fn is_identifier_continue(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn keyword(text: &str) -> Option<TokenKind> {
    Some(match text {
        "apolix" => TokenKind::Apolix,
        "main" => TokenKind::Main,
        "let" => TokenKind::Let,
        "var" => TokenKind::Var,
        "fn" => TokenKind::Fn,
        "return" => TokenKind::Return,
        "out" => TokenKind::Out,
        "else" => TokenKind::Else,
        "loop" => TokenKind::Loop,
        "Text" => TokenKind::TypeText,
        "Int" => TokenKind::TypeInt,
        "Real" => TokenKind::TypeReal,
        "Bool" => TokenKind::TypeBool,
        "Byte" => TokenKind::TypeByte,
        "Unit" => TokenKind::TypeUnit,
        "Null" => TokenKind::TypeNull,
        "project" => TokenKind::Project,
        "begin" => TokenKind::Begin,
        "finish" => TokenKind::Finish,
        "define" => TokenKind::Define,
        "change" => TokenKind::Change,
        "as" => TokenKind::As,
        "to" => TokenKind::To,
        "constant" => TokenKind::Constant,
        "produces" => TokenKind::Produces,
        "give" => TokenKind::Give,
        "display" => TokenKind::Display,
        "text" => TokenKind::TypeText,
        "integer" => TokenKind::TypeInteger,
        "decimal" => TokenKind::TypeDecimal,
        "boolean" => TokenKind::TypeBoolean,
        "byte" => TokenKind::TypeByte,
        "unit" => TokenKind::TypeUnit,
        "true" => TokenKind::True,
        "false" => TokenKind::False,
        "null" => TokenKind::Null,
        "when" => TokenKind::When,
        "then" => TokenKind::Then,
        "otherwise" => TokenKind::Otherwise,
        "endwhen" => TokenKind::EndWhen,
        "repeat" => TokenKind::Repeat,
        "times" => TokenKind::Times,
        "endrepeat" => TokenKind::EndRepeat,
        "while" => TokenKind::While,
        "do" => TokenKind::Do,
        "endwhile" => TokenKind::EndWhile,
        "function" => TokenKind::Function,
        "endfunction" => TokenKind::EndFunction,
        "structure" => TokenKind::Structure,
        "field" => TokenKind::Field,
        "endstructure" => TokenKind::EndStructure,
        "class" => TokenKind::Class,
        "endclass" => TokenKind::EndClass,
        "attempt" => TokenKind::Attempt,
        "recover" => TokenKind::Recover,
        "error" => TokenKind::Error,
        "endattempt" => TokenKind::EndAttempt,
        "allow" => TokenKind::Allow,
        "verify" => TokenKind::Verify,
        "require" => TokenKind::Require,
        "and" => TokenKind::And,
        "or" => TokenKind::Or,
        "not" => TokenKind::Not,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokenKind> {
        lex(source)
            .expect("source should lex")
            .into_iter()
            .map(|token| token.kind)
            .collect()
    }

    #[test]
    fn recognizes_apolix_core_syntax() {
        assert_eq!(
            kinds("apolix main let var fn return out else loop Text Int Real Bool"),
            vec![
                TokenKind::Apolix,
                TokenKind::Main,
                TokenKind::Let,
                TokenKind::Var,
                TokenKind::Fn,
                TokenKind::Return,
                TokenKind::Out,
                TokenKind::Else,
                TokenKind::Loop,
                TokenKind::TypeText,
                TokenKind::TypeInt,
                TokenKind::TypeReal,
                TokenKind::TypeBool,
                TokenKind::Eof,
            ]
        );
        assert_eq!(
            kinds(":= <- -> <= < -"),
            vec![
                TokenKind::Initialize,
                TokenKind::Update,
                TokenKind::Arrow,
                TokenKind::LessEqual,
                TokenKind::Less,
                TokenKind::Minus,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn recognizes_keywords_and_identifiers() {
        assert_eq!(
            kinds("project begin finish define display"),
            vec![
                TokenKind::Project,
                TokenKind::Begin,
                TokenKind::Finish,
                TokenKind::Define,
                TokenKind::Display,
                TokenKind::Eof,
            ]
        );
        assert_eq!(
            kinds("project_name _value value2"),
            vec![
                TokenKind::Identifier("project_name".into()),
                TokenKind::Identifier("_value".into()),
                TokenKind::Identifier("value2".into()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn scans_numbers_and_separators() {
        assert_eq!(
            kinds("12 1_000 3.14 0.5"),
            vec![
                TokenKind::Integer("12".into()),
                TokenKind::Integer("1000".into()),
                TokenKind::Decimal("3.14".into()),
                TokenKind::Decimal("0.5".into()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn scans_operators_and_delimiters() {
        assert_eq!(
            kinds("= == ! != < <= > >= + - * / % ( ) [ ] { } , : . ; := <- ->"),
            vec![
                TokenKind::Equal,
                TokenKind::EqualEqual,
                TokenKind::Bang,
                TokenKind::BangEqual,
                TokenKind::Less,
                TokenKind::LessEqual,
                TokenKind::Greater,
                TokenKind::GreaterEqual,
                TokenKind::Plus,
                TokenKind::Minus,
                TokenKind::Star,
                TokenKind::Slash,
                TokenKind::Percent,
                TokenKind::LeftParen,
                TokenKind::RightParen,
                TokenKind::LeftBracket,
                TokenKind::RightBracket,
                TokenKind::LeftBrace,
                TokenKind::RightBrace,
                TokenKind::Comma,
                TokenKind::Colon,
                TokenKind::Dot,
                TokenKind::Semicolon,
                TokenKind::Initialize,
                TokenKind::Update,
                TokenKind::Arrow,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn decodes_string_escapes_and_unicode() {
        assert_eq!(
            kinds(r#""hello\n\"Apolix\" 🌍""#),
            vec![
                TokenKind::String("hello\n\"Apolix\" 🌍".into()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn preserves_newlines_and_ignores_comments() {
        assert_eq!(
            kinds("begin # comment\n display 1\nfinish"),
            vec![
                TokenKind::Begin,
                TokenKind::Newline,
                TokenKind::Display,
                TokenKind::Integer("1".into()),
                TokenKind::Newline,
                TokenKind::Finish,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn records_utf8_byte_offsets_and_character_columns() {
        let tokens = lex("display \"සිංහල\"").unwrap();
        let string = &tokens[1];
        assert_eq!(string.span.line, 1);
        assert_eq!(string.span.column, 9);
        assert!(string.span.end > string.span.start);
    }

    #[test]
    fn reports_multiple_lexical_errors() {
        let errors = lex("@ $").unwrap_err();
        assert_eq!(errors.len(), 2);
        assert!(errors[0].message.contains("unexpected character"));
    }

    #[test]
    fn rejects_unterminated_strings_and_bad_escapes() {
        assert!(lex(r#""unfinished"#).is_err());
        assert!(lex(r#""bad\q""#).is_err());
    }

    #[test]
    fn rejects_bad_numeric_separators() {
        assert!(lex("1__2").is_err());
        assert!(lex("1_").is_err());
        assert!(lex("1_.2").is_err());
        assert!(lex("1._2").is_err());
    }
}
