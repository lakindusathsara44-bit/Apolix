# Apolix Formal Grammar 0.2.1

**Status:** implementation-aligned formal grammar for the current core parser. This document describes the parser's accepted structure; it is not a 1.0 language freeze.
**Scope:** the `parse_core` pipeline used by `apolix check` and `apolix run`. The separate legacy v0.1 parser is out of scope.

This grammar is normative for the *syntactic shape* of the current 0.2 core subset. Static validity and runtime behavior are additionally constrained by [Core Language Baseline 0.2.1](CORE_LANGUAGE_BASELINE.md). A token being recognized by the lexer does not make it a supported construct.

## 1. Notation

The grammar uses EBNF:

- `=` means “is defined as”; `|` means alternation.
- `[ ... ]` means optional; `{ ... }` means zero or more repetitions.
- Quoted strings are literal source spellings.
- `EOF` is the end-of-file token; `NL` is one line-feed token.
- Productions describe token sequences after lexical analysis. Spaces, tabs, carriage returns, and comments do not appear in parser productions.

The parser accepts either Full Syntax or Dot Syntax. After leading separators, a first token of `.` selects Dot Syntax; otherwise the parser expects Full Syntax beginning with `apolix`.

## 2. Lexical grammar

### 2.1 Character classes

```ebnf
letter          = "A"…"Z" | "a"…"z" ;
digit           = "0"…"9" ;
identifier_start= letter | "_" ;
identifier_part = identifier_start | digit ;
identifier      = identifier_start, { identifier_part } ;
digits          = digit, { digit | ("_", digit) } ;
```

Identifiers are ASCII-only and case-sensitive. A keyword is recognized before an identifier is emitted, so reserved spellings cannot be used as ordinary identifiers where the parser expects an identifier.

### 2.2 Literals

```ebnf
integer         = digits ;
real            = digits, ".", digits ;
string          = '"', { string_char | escape }, '"' ;
string_char     = any Unicode scalar except quote, backslash, and line feed ;
escape          = '\\', ('"' | '\\' | "n" | "r" | "t" | "0") ;
```

A string may contain Unicode characters other than a raw line feed. The escape spellings represent quote, backslash, line feed, carriage return, tab, and NUL respectively. Numeric separators are allowed only between decimal digits. Exponent notation and non-decimal integer bases are not part of this grammar.

### 2.3 Trivia and token boundaries

- Space, tab, and carriage return are ignored.
- A line feed emits `NL`.
- `#` begins a line comment ending immediately before the next line feed; that line feed is still emitted as `NL`.
- There are no block comments.
- The lexer recognizes punctuation and operators including `+`, `-`, `*`, `/`, `%`, `=`, `==`, `!`, `!=`, `<`, `<=`, `>`, `>=`, `:=`, `<-`, and `->`. Only the spellings used by the productions below have core-parser meaning.
- The lexer recognizes more keywords than the core parser supports. In particular, legacy and proposed words such as `project`, `begin`, `finish`, `display`, `null`, `function`, `class`, and `attempt` do not become supported core statements merely because they tokenize.

## 3. Separators and statement termination

```ebnf
separators      = { NL | ";" } ;
statement_end   = ";" , { NL }
                | NL , { NL | ";" }
                | "}" 
                | EOF ;
```

The `statement_end` production is a parser rule, not a token consumed in every case: a closing block brace and EOF terminate a simple statement without being consumed by that statement. A semicolon may be followed by any number of line feeds; subsequent semicolons are consumed by the enclosing separator pass. A simple statement followed by another token on the same line requires a semicolon.

Compound statements own their blocks and do not require an additional terminator. Separators may occur between a compound statement and the next statement. Newlines are significant statement separators; they are not generally ignored inside expressions or argument lists.

## 4. Full Syntax

### 4.1 Program and declarations

```ebnf
full_program    = separators, "apolix", string, separators, "{",
                  separators, { top_level, separators }, "}",
                  separators, EOF ;

top_level       = function_decl | main_block ;
main_block      = "main", block ;

function_decl   = "fn", identifier, "(", [ parameter_list ], ")",
                  "->", type_name, separators, block ;
parameter_list  = parameter, { ",", parameter } ;
parameter       = identifier, ":", type_name ;

type_name       = "Text" | "text" | "Int" | "Real" | "Bool"
                | "Unit" | "unit" | identifier ;
```

A Full Syntax program has one quoted name, zero or more top-level function declarations, and exactly one `main` block. Functions and `main` may appear in either order among top-level items. A second `main` or a missing `main` is a parse error. Only functions may appear beside `main` at the top level.

The parser accepts identifier-shaped type names, but the current semantic analyzer rejects user-defined types. `Byte` is accepted only through the generic identifier-shaped type production; the semantic analyzer rejects it as unsupported. It is not a supported source-level type. See the type-coverage table in the baseline document.

### 4.2 Blocks and statements

```ebnf
block           = "{", separators, { statement, separators }, "}" ;

statement       = declaration
                | assignment
                | output_stmt
                | return_stmt
                | call_stmt
                | when_stmt
                | loop_stmt
                | while_stmt
                | dot_statement ;

declaration     = ("let" | "var"), identifier, [ ":", type_name ],
                  ":=", expression ;
assignment      = identifier, "<-", expression ;
output_stmt     = "out", "(", expression, ")" ;
return_stmt     = "return", [ expression ] ;
call_stmt       = identifier, "(", [ argument_list ], ")" ;

when_stmt       = "when", expression, separators, block,
                  [ separators, "else", separators, block ] ;
loop_stmt       = "loop", expression, "times", separators, block ;
while_stmt      = "while", expression, separators, block ;

argument_list   = expression, { ",", expression } ;
```

A declaration always has an initializer. `let` declares an immutable local; `var` declares a mutable local. Assignment targets are simple identifiers. A call statement is syntactically a named call; calls used as expressions are covered by the expression grammar.

Dot commands are accepted as statements inside Full Syntax blocks as well as in Dot Syntax programs. The grammar permits a bare or valued `return` syntactically. Whether it is valid depends on semantic context: returns are allowed only inside functions, and the returned value must match the function's declared return type. A `Unit` function may use a bare return.

## 5. Dot Syntax

A Dot Syntax file is selected only when its first non-separator token is a dot. It is an implicit main program and cannot contain a Full Syntax wrapper or function declarations.

```ebnf
dot_program     = separators, { dot_program_statement, separators }, EOF ;
dot_program_statement = statement | dot_statement ;

dot_statement   = dot_output | dot_variable | dot_conditional
                | dot_while | dot_repeat ;

dot_output      = ".", "l", expression ;
dot_variable    = ".", "v", identifier, "=", expression ;
dot_conditional = ".", "c", expression, separators, block,
                  [ separators, ".", "e", separators, block ] ;
dot_while       = ".", "w", expression, separators, block ;
dot_repeat      = ".", "r", expression, separators, block ;
```

Dot programs also accept the shared statements from §4.2: declarations, assignments, `out(...)`, `return`, `when`, `loop ... times`, `while`, and named-call statements. In practice, function declarations are unavailable in Dot Syntax, so user-defined calls cannot be declared in that file.

The `.e` alternative is attached only to the immediately preceding `.c` command. The parser checks for it after consuming separators following that `.c` block; `.e` is not a standalone statement. The compact `.v` command creates a mutable inferred-type binding.

## 6. Expressions and precedence

The parser uses precedence climbing. The following layered grammar is equivalent for the supported operators and makes associativity explicit.

```ebnf
expression      = logical_or ;
logical_or      = logical_and, { "or", logical_and } ;
logical_and     = equality, { "and", equality } ;
equality        = comparison, { ("==" | "!="), comparison } ;
comparison      = additive, { ("<" | "<=" | ">" | ">="), additive } ;
additive        = multiplicative, { ("+" | "-"), multiplicative } ;
multiplicative  = unary, { ("*" | "/" | "%"), unary } ;
unary           = ("+" | "-" | "not" | "!"), unary | postfix ;
postfix         = primary, { call_suffix } ;
call_suffix     = "(", [ argument_list ], ")" ;
primary         = integer | real | string | "true" | "false"
                | identifier | "(", expression, ")" ;
```

Binary operators at each level are left-associative. Precedence from highest to lowest is: function call; unary operators; multiplication/division/remainder; addition/subtraction; ordering comparisons; equality; `and`; `or`. Parentheses group an expression.

The parser can construct call suffixes on a general primary expression, but semantic analysis currently permits calls only when the callee is a simple named function identifier. Chained calls, member calls, closures, and first-class functions are not supported. There is no indexing or member-access expression despite the lexer recognizing square brackets and dots.

## 7. Syntax versus semantic support

Parsing is only the first validation layer. The following boundaries are important:

- `null` is tokenized but is not an expression in this grammar.
- `Byte` is not a dedicated production in the core type grammar. It is parsed as an identifier-shaped type name and then rejected by semantic analysis; it is not a supported source-level type.
- Named type identifiers are syntactically accepted but rejected by semantic analysis until user-defined types exist.
- Arrays, maps, sets, tuples, records, classes, generics, modules, imports, exceptions, async operations, and Web UI constructs are not part of the implemented core grammar.
- The built-in `to_text(value)` is semantic/runtime functionality, not a grammar keyword; it is called using ordinary call syntax.
- `and` and `or` are eager in the current VM; they do not short-circuit. This is runtime semantics, not a grammar property.

For numeric behavior, type compatibility, evaluation order, diagnostics, runtime limits, and bytecode compatibility, the [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md) remains authoritative.

## 8. Conformance and maintenance

Any grammar change must update this document and the implementation-aligned baseline together, add positive and negative parser tests, and add semantic/runtime tests when behavior extends beyond parsing. Do not mark a syntax form supported solely because the lexer emits a token for it.

The grammar is deliberately scoped to the current parser and semantic pipeline. It must be revised alongside parser changes; it is not a promise that every reserved word or proposed syntax form will exist in a future release.
