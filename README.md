# Apolix

**Apolix** is an independent, general-purpose programming language designed around readable original syntax, static typing, functional and imperative programming, automatic memory management, and multiple execution modes.

> **Current status:** foundation scaffold. This repository contains the initial Rust workspace and design documents. The lexer, parser, interpreter, bytecode VM, garbage collector, and LLVM backend are planned components—not implemented features yet.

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
- [Development Roadmap](docs/ROADMAP.md)

## Development status

- Lexer v0.1: initial tokenizer, token spans, lexical errors, and unit tests are implemented.
- Parser, type checker, interpreter, bytecode VM, garbage collector, and LLVM backend are not implemented yet.

See [ROADMAP.md](docs/ROADMAP.md). Do not rely on the current scaffold as an executable compiler yet.

## License

Apolix is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
