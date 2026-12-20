# Apolix Core Language Baseline 0.2

**Status:** implementation-aligned baseline for the currently supported language subset. This document is not a 1.0 language freeze.
**Applies to:** `parse_core`, `analyze_core`, the typed IR, APXB 0.2, and the bytecode VM.
**Normative intent:** where this document says "supported", it describes behavior that must be covered by conformance tests. Unimplemented syntax and types are not part of the supported language.

## 1. Source files and program forms

Apolix source is UTF-8 and uses the `.apxl` extension.

The compiler currently accepts two source forms, both lowered to the same core AST and semantic pipeline:

1. **Full Syntax:** an `apolix "Name" { ... }` wrapper containing zero or more function declarations and exactly one `main` block.
2. **Dot Syntax:** a compact script made of Dot commands. It is treated as an implicit main block and cannot declare functions.

The legacy v0.1 parser/AST remains a separate compatibility API. It is not the grammar used by the current `apolix check` / `apolix run` pipeline.

## 2. Lexical rules

- Input is UTF-8. Source spans use half-open UTF-8 byte offsets; line and column are 1-based. Columns count Unicode scalar values, not terminal display cells.
- Identifiers begin with an ASCII letter or underscore; subsequent characters may also contain ASCII digits. Identifiers are case-sensitive.
- Spaces, tabs, and carriage returns are ignored. Line feed is a statement separator.
- A hash (`#`) starts a line comment through (but not including) the next line feed. Block comments are not supported.
- Strings use double quotes. Raw line feeds are not allowed. Supported escapes are `\\"`, `\\\\`, `\\n`, `\\r`, `\\t`, and `\\0`.
- Integer literals are decimal digits, optionally separated by underscores between digits.
- Real literals contain digits, a decimal point, and at least one digit after the point; digit separators are permitted only between digits.
- Exponent, hexadecimal, binary, octal, leading-dot, and trailing-dot numeric forms are not supported.
- The lexer recognizes the operators `+`, `-`, `*`, `/`, `%`, `=`, `==`, `!`, `!=`, `<`, `<=`, `>`, `>=`, `:=`, `<-`, and `->`.
- Delimiters are `() [] {} , : . ;`.
- Reserved keywords are case-sensitive. The implementation recognizes legacy and proposed keywords; only the keywords used by the grammar below are supported in the current core language. Other reserved words must not be assumed to have implemented semantics.

## 3. Full Syntax grammar (supported subset)

The grammar below describes the parser's supported structural forms. Whitespace and comments are handled lexically. `NL` means one or more line-feed tokens. A semicolon or line feed separates statements.

```ebnf
program       = separators, "apolix", string, separators, "{",
                separators, { top_level, separators }, "}", separators, EOF ;

top_level     = function_decl | main_block ;
main_block    = "main", block ;
function_decl = "fn", identifier, "(", [ parameters ], ")", "->", type, block ;
parameters    = parameter, { ",", parameter } ;
parameter     = identifier, ":", type ;

block         = "{", separators, { statement, separators }, "}" ;
statement     = declaration | assignment | output | return_stmt
              | call_stmt | when_stmt | loop_stmt | while_stmt ;

declaration   = ("let" | "var"), identifier, [ ":", type ], ":=", expression ;
assignment    = identifier, "<-", expression ;
output        = "out", "(", expression, ")" ;
return_stmt   = "return", [ expression ] ;
call_stmt     = named_call ;
when_stmt     = "when", expression, block, [ "else", block ] ;
loop_stmt     = "loop", expression, "times", block ;
while_stmt    = "while", expression, block ;

type          = "Text" | "Int" | "Real" | "Bool" | "Byte" | "Unit"
              | identifier ;

expression    = logical_or ;
logical_or    = logical_and, { "or", logical_and } ;
logical_and   = equality, { "and", equality } ;
equality      = comparison, { ("==" | "!="), comparison } ;
comparison    = additive, { ("<" | "<=" | ">" | ">="), additive } ;
additive      = multiplicative, { ("+" | "-"), multiplicative } ;
multiplicative= unary, { ("*" | "/" | "%"), unary } ;
unary         = ("+" | "-" | "not" | "!"), unary | postfix ;
postfix       = primary, { call_suffix } ;
call_suffix   = "(", [ arguments ], ")" ;
arguments     = expression, { ",", expression } ;
primary       = integer | real | string | "true" | "false"
              | identifier | "(", expression, ")" ;

separators    = { NL | ";" } ;
```

Additional parser constraints:
- Exactly one `main` block is required.
- Function declarations are top-level only. Functions are registered before body analysis, so calls to later declarations are allowed.
- Calls must target a named function; closures, first-class functions, and member calls are not supported.
- Assignment targets must be simple variable identifiers.
- A declaration requires an initializer in Full Syntax.
- A function return type is explicit. A non-`Unit` function must return a value on every statically recognized path. A loop is not treated as a guaranteed return.
- The grammar is intentionally narrower than the lexer token inventory.

## 4. Dot Syntax grammar (supported subset)

A file whose first non-separator token is `.` is parsed as a Dot Syntax script. Each command is a statement; statements end at a line feed, semicolon, or end of file. Blocks use braces.

```ebnf
dot_program = separators, dot_statement, { separators, dot_statement },
              separators, EOF ;

dot_statement = ".l", expression
              | ".v", identifier, "=", expression
              | ".c", expression, block, [ ".e", block ]
              | ".w", expression, block
              | ".r", expression, block ;
```

- `.l` outputs an expression.
- `.v` declares a mutable, inferred-type variable.
- `.c` is a conditional; optional `.e` is its alternative branch.
- `.w` is a while loop.
- `.r` is a counted repeat loop.
- Dot Syntax does not currently support function declarations, input commands, imports, or other single-letter commands.

## 5. Expression precedence

From highest to lowest:

1. Function call.
2. Unary `+`, `-`, `not`, `!`.
3. `*`, `/`, `%`.
4. `+`, `-`.
5. `<`, `<=`, `>`, `>=`.
6. `==`, `!=`.
7. `and`.
8. `or`.

Binary operators at the same level are left-associative. Parentheses override precedence.

## 6. Supported types and static semantics

The implemented core primitive type names are `Text`, `Int`, `Real`, `Bool`, `Byte`, and `Unit`, but their implementation coverage is not identical:

| Type | Current status |
|---|---|
| `Int` | Supported; runtime representation is signed 64-bit integer. |
| `Real` | Supported; runtime representation is IEEE-754 binary64 (`f64`). |
| `Text` | Supported; UTF-8 string values. |
| `Bool` | Supported; `true` and `false`. |
| `Unit` | Used for functions that do not return a value. |
| `Byte` | Reserved in type syntax/IR, but not a complete source-level value type; do not rely on it. |
| Named types | Parser can represent names, but user-defined types are not implemented. |

Static rules in the current core analyzer:

- `let` creates an immutable binding; `var` and Dot `.v` create mutable bindings.
- Function parameters are immutable.
- Duplicate declarations in one scope are errors; nested blocks may shadow outer bindings.
- Initializer, assignment, and argument types must match, except for the documented numeric promotion below.
- `Int`, `Real`, and the reserved `Byte` type are treated as numeric by parts of semantic analysis. Because `Byte` has no complete source/runtime support, programs must use only `Int` and `Real` for numeric work.
- Mixed `Int`/`Real` arithmetic produces `Real`; otherwise numeric arithmetic produces `Int`.
- `+` supports numeric addition or `Text` concatenation.
- Logical operators require `Bool`; conditions require `Bool`; repeat counts require `Int`.
- Equality requires matching types. Ordering supports matching numeric types or two `Text` values.
- `null` is lexed by the lexer but is rejected by core semantic analysis. Nullable/optional types are not implemented.
- Type inference currently covers local declarations from their initializer. General generic inference and inferred function signatures are not implemented.

## 7. Runtime behavior currently implemented

- `Int` is signed 64-bit. Overflow in addition, subtraction, multiplication, negation, division, and remainder is a runtime error. Integer division and remainder truncate toward zero; division by zero is an error.
- Mixed `Int` and `Real` arithmetic is performed as `Real`.
- `Real` division/remainder by zero and non-finite arithmetic results are runtime errors.
- `Text` supports concatenation and ordering by Unicode code-point order. Indexing and slicing are not implemented.
- `Bool` supports logical operations and equality. The current VM evaluates both operands of `and` and `or`; these operators are **not short-circuiting**.
- `out(value)` writes the value followed by a newline. Text is printed without quotes; Real output includes a decimal point.
- The VM uses an explicit function-frame stack, a 10,000-frame call limit, and a 10,000,000 dispatch-step limit.
- Runtime errors carry source positions where available. File, network, environment, and standard-input APIs are not yet provided by the standard library.

## 8. Compatibility and versioning policy for 0.x

- The 0.x language remains experimental. Syntax or semantics may change between minor versions, but changes must be documented.
- The legacy v0.1 parser API remains separate; the current CLI uses the core parser pipeline.
- APXB is a separate binary-format version. APXB 0.1 and 0.2 are not language versions. The current encoder emits APXB 0.2; the decoder accepts supported 0.1/0.2 files subject to verification.
- No promise of source or bytecode compatibility is made for 1.0 until the 1.0 compatibility policy is approved.
- A feature is supported only when parser, semantic analysis, lowering, verifier, VM (where applicable), tests, and documentation agree.

## 9. Known gaps blocking a 1.0 language freeze

- Complete source-level `Byte` semantics and literals/conversions.
- Optional values and nullability (or a deliberate decision to exclude them).
- A finalized numeric conversion and overflow specification across all backends.
- Stable Unicode indexing/iteration policy before adding text indexing.
- Complete grammar and conformance tests, including error recovery and ambiguous edge cases.
- Consistent docs and diagnostics across legacy and core APIs.
- User-defined types, collections, modules, and error handling remain future language features.

This baseline records the current implementation contract; it does not claim these gaps are solved.
