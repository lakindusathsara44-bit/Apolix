# Apolix Lexical Specification

**Document:** ALS-LEX-001  
**Status:** Implemented draft for lexer v0.1; subject to grammar review.

This document describes the lexical behavior implemented in `crates/apolix-lexer`. It is not yet a frozen language standard.

## 1. Source encoding and positions

- Source input is UTF-8.
- Token spans use half-open UTF-8 byte offsets: `start..end`.
- Line and column positions are 1-based.
- Columns count Unicode scalar values, not terminal display cells.
- A newline increments the line and resets the column to 1.
- The lexer emits an explicit `Newline` token and a final `Eof` token.

## 2. Whitespace and comments

- Space, tab, and carriage return are ignored.
- Line feed creates a `Newline` token.
- A `#` starts a line comment and consumes characters up to, but not including, the newline.
- Block comments are not supported in v0.1.

## 3. Identifiers

- The first character must be an ASCII letter (`A-Z`, `a-z`) or underscore.
- Remaining characters may be ASCII letters, digits, or underscores.
- Identifiers are case-sensitive.
- Non-ASCII characters are allowed inside string literals, but not in identifiers in v0.1.

## 4. Keywords

The current v0.1 lexer reserves the legacy words below. The lexer also recognizes the proposed Apolix core keywords and capitalized primitive type names:

```text
apolix main let var fn return out else loop
Text Int Real Bool
project begin finish define change as constant produces give display
text integer decimal boolean byte unit
true false null
when then otherwise endwhen
repeat times endrepeat while do endwhile
function endfunction
structure field endstructure class endclass
attempt recover error endattempt
allow verify require
and or not
```

The capitalized spellings `Text`, `Int`, `Real`, and `Bool` are distinct reserved type names for the proposed core syntax. `Byte` and `Unit` remain part of the legacy token set and their final spelling is still under review.

A reserved word cannot be used as an ordinary identifier.

## 5. Numeric literals

- Integer literals contain decimal digits.
- Decimal literals contain digits, a dot, and at least one digit after the dot.
- Underscores may separate digits, but must occur between two digits.
- A separator immediately before or after the decimal point is invalid; examples include `1_.2` and `1._2`.
- Underscores are removed from the token's normalized literal value.
- Exponents, hexadecimal, binary, octal, leading-dot decimals, and trailing-dot decimals are not supported in v0.1.
- Numeric range and overflow are semantic/type-system concerns, not lexer concerns.

Examples:

```text
0
42
1_000
3.1415
0.25
```

## 6. String literals

Strings use double quotes and cannot contain a raw line feed. Supported escapes:

| Escape | Meaning |
|---|---|
| `\\"` | double quote |
| `\\\\` | backslash |
| `\n` | line feed |
| `\r` | carriage return |
| `\t` | tab |
| `\0` | NUL |

String contents are decoded by the lexer. Unicode characters are preserved. Unknown escapes and unterminated strings are errors.

## 7. Operators

```text
+  -  *  /  %
=  ==  !  !=
<  <=  >  >=
:=  <-  ->
```

The lexer recognizes operators only; precedence and associativity are defined by the parser/grammar specification.

## 8. Delimiters

```text
( )  [ ]  { }
,  :  .  ;
```

## 9. Error behavior

The lexer collects multiple lexical errors in one pass where it can safely continue. Each error includes a source span and a human-readable message. A source containing one or more lexical errors returns the error list rather than a partial successful token stream.

Examples of errors:
- unexpected character
- unsupported string escape
- newline in string literal
- unterminated string literal
- invalid numeric separator

## 10. API

The Rust crate exposes:

- `lex(source: &str) -> Result<Vec<Token>, Vec<LexError>>`
- `TokenKind` (including the proposed core-syntax keywords and operators `:=`, `<-`, and `->`)
- `Token`
- `Span`
- `LexError`

This API is internal to the current 0.x development stage and may change.
