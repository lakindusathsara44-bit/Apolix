# Apolix Core AST 0.2

**Status:** AST data model and a separate parser API are implemented in the repository. Semantic analysis and execution are not yet integrated.

## Migration boundary

The existing v0.1 AST remains unchanged. The new core syntax uses separate `Core*` node types so old parser and semantic-analysis code cannot accidentally interpret new syntax with legacy meanings.

## Program structure

A `CoreProgram` stores:
- the program name;
- top-level function declarations;
- the statements inside the required `main` block;
- the full source span.

Functions store typed parameters, an explicit return type, a body, and a source span.

## Statements

The core AST represents:
- immutable `let` bindings;
- mutable `var` bindings;
- assignment using the `<-` operator;
- `out(...)` output calls;
- optional-value `return`;
- `when / else` conditional branches;
- counted `loop ... times` blocks;
- `while` blocks.

Bindings retain an optional declared type because the language proposal permits local type inference. Semantic analysis must infer and validate the final type later.

## Expressions

Expressions include integer, real, text, and boolean literals; identifiers; unary and binary operations; function calls; and grouped expressions. Each expression carries a source span for accurate diagnostics.

## Deliberate omissions

This first core AST does not yet include arrays, maps, records, user-defined types, lambdas, member access, indexing, exceptions, async operations, or Web UI nodes. Those require separately specified grammar and semantics rather than premature placeholder nodes.

## Parser API

The parser crate exposes `parse_core(source: &str) -> Result<CoreProgram, CoreParserError>` alongside the unchanged legacy `parse` API. The core parser handles the full program wrapper, top-level functions, the required single `main` block, typed parameters, declarations, assignment, output, return, conditionals, loops, calls, and precedence-aware expressions. It also accepts compact Dot Syntax as an implicit-main script and lowers `.l`, `.v`, `.c`/`.e`, `.r`, and `.w` into the same `CoreProgram` AST. Syntax diagnostics retain source spans.

The core parser has focused unit tests for a complete sample program, precedence, missing `main`, missing statement separators, and unclosed blocks. These tests still need confirmation by a successful workspace CI run.

## Next implementation gate

The semantic analyzer must be migrated to consume `CoreProgram` and enforce scopes, mutability, declaration/type inference, function signatures, return rules, and condition types for both source styles. Only after that stage can the new syntax be type-checked. Bytecode and runtime integration are later milestones.
