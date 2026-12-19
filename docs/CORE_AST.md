# Apolix Core AST 0.2

**Status:** implemented data model; parser integration is the next step. This AST is not yet produced by the public parser and does not make the proposed syntax executable.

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

## Next implementation gate

The parser must construct these nodes from the 0.2 grammar, reject malformed programs with source-located errors, and include tests for nested blocks, operator precedence, function signatures, and missing delimiters. The semantic analyzer must then be migrated before the new syntax can be type-checked.
