# Apolix

**Apolix** is an independent, general-purpose programming language designed around readable original syntax, static typing, functional and imperative programming, automatic memory management, and multiple execution modes.

> **Current status:** early frontend implementation. The lexer, initial AST, parser v0.1, and semantic analyzer v0.1 have source code and unit tests. The compiler pipeline, interpreter, bytecode VM, garbage collector, and LLVM backend are not yet complete. CI must validate the latest commits before these components are considered verified.

## Project decisions

- **Language:** Apolix
- **Specification baseline:** ALS 1.0 (design baseline; not a stable language release)
- **Implementation language:** Rust
- **License:** Apache-2.0
- **Source extension:** `.apxl`
- **Bytecode extension:** `.apxb` (format to be specified before implementation)
- **Project configuration:** `apolix.toml` (schema to be specified)
- **CLI:** `apolix`
- **Initial execution target:** custom Apolix bytecode virtual machine
- **Later native backend:** LLVM
- **Memory direction:** hybrid tracing garbage collection and deterministic resource ownership/cleanup

## Design goals

1. Simple, distinctive syntax that is not a thin copy of another language.
2. One language specification shared by interpreter and compiler.
3. Static type checking with type inference where it remains predictable.
4. A well-defined runtime and safe resource lifecycle.
5. Cross-platform implementation, validated by CI as targets are added.
6. Clear diagnostics, documentation, tests, and compatibility rules.
7. Beginner-first learning with progressive access to advanced capabilities; see [Learning Principles](docs/LEARNING_PRINCIPLES.md).

## Repository layout

- `crates/` — Rust workspace crates for the frontend, semantic analysis, IR, VM, runtime, and CLI.
- `docs/` — language specification drafts, architecture, memory model, and roadmap.
- `examples/` — illustrative source programs (syntax is provisional until the grammar is frozen).

## Language design documents

- [Language Specification](docs/LANGUAGE_SPEC.md)
- [Syntax Notes](docs/SYNTAX.md)
- [Lexical Specification](docs/LEXICAL_SPEC.md)
- [Type System](docs/TYPE_SYSTEM.md)
- [Compiler Architecture](docs/ARCHITECTURE.md)
- [Memory Model](docs/MEMORY_MODEL.md)
- [Learning and Language Design Principles](docs/LEARNING_PRINCIPLES.md)
- [Language Identity and Core Syntax Proposal](docs/LANGUAGE_IDENTITY.md)
- [Core Syntax 0.2](docs/CORE_SYNTAX.md)
- [Core AST and Parser](docs/CORE_AST.md)
- [Development Roadmap](docs/ROADMAP.md)
- [Apolix Web Design Proposal](docs/WEB_DESIGN.md)

## Development status

- Lexer: v0.1 implementation plus initial 0.2 core tokens.
- Parser v0.1: legacy grammar remains available through `parse`.
- Parser 0.2: separate `parse_core` API and initial syntax tests; formatting, workspace tests, and Clippy passed in GitHub Actions run 58 (code commit `2515888`).
- Semantic Analyzer v0.1: initial scope, name, function, and static type checks with unit tests.
- Apolix Web: design proposal only; no Web DSL parser or HTML/CSS generator exists yet.
- Interpreter, bytecode VM, garbage collector, and LLVM backend remain unimplemented.

See [ROADMAP.md](docs/ROADMAP.md). Do not rely on the current scaffold as an executable compiler yet.

## License

Apolix is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
