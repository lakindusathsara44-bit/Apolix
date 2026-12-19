# Apolix Syntax Notes

**Status:** provisional grammar accepted by the current parser v0.1 only; not the proposed long-term Apolix syntax and not a frozen language specification. The proposed core syntax is documented in [LANGUAGE_IDENTITY.md](LANGUAGE_IDENTITY.md). See [LEXICAL_SPEC.md](LEXICAL_SPEC.md) for the lexer that is actually implemented.

## Program
A source file has one project header and one body:
```apxl
project "ProgramName"
begin
    display "Hello"
finish
```

## Statements
- `define name as type = expression` (initializer is optional).
- `change name to expression`.
- `display expression`.
- `give expression` (or bare `give`).
- `when expression then ... [otherwise ...] endwhen`.
- `repeat expression times ... endrepeat`.
- `while expression do ... endwhile`.
- `function name(parameter as type, ...) produces type ... endfunction`.

Statements are separated by newlines. Block terminators are standalone keywords. The parser currently accepts primitive type names (`text`, `integer`, `decimal`, `boolean`, `byte`, `unit`) and user-defined identifier names as provisional types.

## Expressions
Literals: integers, decimals, strings, `true`, `false`, and `null`. Names, parenthesized expressions, unary `+`, `-`, `not`, and function calls are supported.

Operator precedence, highest to lowest:
1. Function call
2. Unary `+`, `-`, `not`
3. `*`, `/`, `%`
4. `+`, `-`
5. `<`, `<=`, `>`, `>=`
6. `==`, `!=`
7. `and`
8. `or`

Operators at the same binary precedence level are left-associative. Assignment, indexing, member access, collections, and lambdas are not part of parser v0.1.

## Scope and limitations
The parser builds an AST and reports lexical or syntax errors. It does not resolve names, validate types, execute code, or guarantee semantic correctness. Error recovery is best-effort; malformed nested blocks may produce follow-on diagnostics. The grammar remains provisional and will evolve with tests and language design.
