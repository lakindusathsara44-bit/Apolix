# Apolix

**Apolix** is an independent, general-purpose programming language designed around readable original syntax, static typing, functional and imperative programming, automatic memory management, and multiple execution modes.

> **Current status:** early compiler frontend, typed IR, and initial binary bytecode format implementation. Parser 0.2 accepts Full Syntax and compact Dot Syntax; core semantic analysis checks scopes, mutability, inferred types, expressions, function calls, and returns; `apolix-ir` lowers supported core programs into typed basic blocks; `apolix-bytecode` translates that IR into versioned bytecode structures, verifies register/local/call/control-flow invariants, and encodes/decodes bounded `.apxb` files with a length-checked header and CRC-32. The bytecode VM executes verified programs in memory, and `apolix run <file.apxl>` runs source files.

## Project decisions

- **Language:** Apolix
- **Specification baseline:** ALS 0.2 (implementation-aligned baseline; not a stable 1.0 language release)
- **Implementation language:** Rust
- **License:** Apache-2.0
- **Source extension:** `.apxl`
- **Bytecode extension:** `.apxb` (current encoder emits APXB 0.2; decoder accepts supported APXB 0.1/0.2 files)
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
- [Core Language Baseline 0.2](docs/CORE_LANGUAGE_BASELINE.md) — implementation-aligned type coverage, runtime rules, and known gaps
- [Formal Grammar 0.2](docs/FORMAL_GRAMMAR.md) — lexical rules and exact Full Syntax / Dot Syntax grammar
- [Syntax Status and Compatibility Policy](docs/SYNTAX_STATUS.md) — supported, compatibility-only, and proposed syntax decisions
- [Syntax Notes](docs/SYNTAX.md)
- [Lexical Specification](docs/LEXICAL_SPEC.md)
- [Type System](docs/TYPE_SYSTEM.md)
- [Compiler Architecture](docs/ARCHITECTURE.md)
- [Memory Model](docs/MEMORY_MODEL.md)
- [Runtime Semantics](docs/RUNTIME_SEMANTICS.md) — current VM behavior, limits, values, output, and runtime errors
- [Learning and Language Design Principles](docs/LEARNING_PRINCIPLES.md)
- [Language Identity and Core Syntax Proposal](docs/LANGUAGE_IDENTITY.md)
- [Core Syntax 0.2](docs/CORE_SYNTAX.md)
- [Core AST and Parser](docs/CORE_AST.md)
- [Typed IR 0.1](docs/IR_SPEC.md)
- [Bytecode and APXB 0.2 Format](docs/BYTECODE_SPEC.md)
- [Native Backend Conformance Contract](docs/NATIVE_BACKEND_CONFORMANCE.md) — required VM-equivalence gate for future native backends
- [Development Roadmap](docs/ROADMAP.md)
- [Apolix Web Design Proposal](docs/WEB_DESIGN.md)

## Development status

- Lexer: v0.1 implementation plus initial 0.2 core tokens.
- Parser v0.1: legacy grammar remains available through `parse`.
- Parser 0.2: `parse_core` supports the full block syntax and compact Dot Syntax; focused tests cover both.
- Semantic Analyzer v0.1: legacy AST checks remain available through `analyze`.
- Semantic Analyzer 0.2: `analyze_core` checks the new AST, including Dot Syntax, with initial scope, mutability, inference, expression, function, and return checks.
- Typed IR 0.1: `lower` converts semantically checked core programs into typed virtual values, local slots, functions, and control-flow basic blocks; `validate` checks initial structural invariants.
- Bytecode 0.2: `apolix-bytecode::lower` translates validated IR into versioned bytecode; `verify` checks structure, types, register/local bounds, CFG reachability, and SSA dominance. APXB 0.2 supports `ToText` and can still decode compatible APXB 0.1 files.
- Apolix Web: design proposal only; no Web DSL parser or HTML/CSS generator exists yet.
- Bytecode VM 0.2: executes verified APXB instructions with function calls (including call statements), recursion, checked arithmetic, `to_text`, runtime diagnostics, and a bounded dispatch budget. Resource limits and malformed-bytecode handling are covered by integration tests.
- CLI: `apolix check <file.apxl>` checks source files; `apolix run <file.apxl>` compiles and executes them.
- Full IR-level dominance verification, garbage collector, and LLVM/native code generation remain unimplemented. Bytecode-level SSA dominance verification is implemented for reachable blocks. Future native backend work is gated by the [Native Backend Conformance Contract](docs/NATIVE_BACKEND_CONFORMANCE.md).

See [ROADMAP.md](docs/ROADMAP.md). The language and runtime are early-stage; syntax and runtime semantics may evolve before a stable release.

## License

Apolix is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
