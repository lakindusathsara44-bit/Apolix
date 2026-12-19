# Apolix Core AST 0.2

**Status:** core AST, parser API, and initial semantic analyzer API are implemented. Execution is not yet implemented.

## Migration boundary

The existing v0.1 AST remains unchanged. The new core syntax uses separate `Core*` node types so old parser and semantic-analysis code cannot accidentally interpret new syntax with legacy meanings.

## Program structure

A `CoreProgram` stores a program name, top-level function declarations, statements inside the main block, and a source span. Dot Syntax source is represented as an implicit-main program named `DotProgram`.

## Statements

The core AST represents immutable `let` bindings, mutable `var` bindings, assignment using `<-`, output, optional-value return, `when / else`, counted loops, and while loops.

## Expressions

Expressions include integer, real, text, and boolean literals; identifiers; unary and binary operations; named function calls; and grouped expressions. Each expression carries a source span for diagnostics.

## Parser API

The parser crate exposes `parse_core(source: &str) -> Result<CoreProgram, CoreParserError>` alongside the unchanged legacy `parse` API. It handles Full Syntax and compact Dot Syntax, lowering both into the same `CoreProgram` representation.

## Semantic analyzer API

The semantics crate exposes:

```rust
pub fn analyze_core(
    program: &CoreProgram,
) -> Result<CoreSemanticModel, Vec<SemanticError>>;
```

The initial analyzer supports:
- nested lexical scopes, same-scope duplicate detection, and nested shadowing;
- immutable `let` and parameters, mutable `var`, and assignment checks;
- local type inference and exact declared-type compatibility;
- numeric, text, boolean, equality, and ordering operator checks;
- boolean conditions and integer repeat counts;
- forward function calls, argument count/type checks, and return-type checks;
- conservative definite-return checks for non-`Unit` functions.

The old `analyze(&Program)` API remains available for the v0.1 AST.

## Deliberate omissions

This first core AST does not include arrays, maps, records, user-defined types, lambdas, member access, indexing, exceptions, async operations, or Web UI nodes. These require separately specified grammar and semantics.

## Remaining implementation gates

The analyzer is an early static checker, not a complete compiler front end. Definite-return analysis is deliberately conservative; function/global namespace collision rules, richer types, diagnostics polish, and full conformance coverage remain future work. The CLI, typed IR, bytecode generation, VM, and runtime are not yet connected.
