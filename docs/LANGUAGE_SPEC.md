# Apolix Language Specification (ALS)

**Design baseline:** ALS 0.2 core language  
**Status:** implementation-aligned 0.x baseline; not a stable 1.0 specification.

## Purpose

Apolix is an independent, general-purpose programming language. Its design priorities are readable original syntax, beginner-friendly entry points, static type checking, predictable runtime behavior, and a compiler architecture that can support multiple execution backends.

## Project identity

- Source extension: `.apxl`
- Bytecode extension: `.apxb` (APXB binary container; current encoder emits format 0.2)
- CLI: `apolix`
- Implementation: Rust workspace
- Current execution target: verified custom bytecode VM
- Future native backend: LLVM, not yet implemented
- Memory direction: managed heap plus deterministic cleanup for external resources; neither is fully implemented yet

## Source language baseline

The current compiler pipeline uses two source styles that share one core AST and semantic analyzer:

- **Full Syntax:** explicit `apolix` program wrapper, functions, and `main` block.
- **Dot Syntax:** compact script commands such as `.l`, `.v`, `.c`, `.e`, `.w`, and `.r`, plus the shared core statement forms documented in the baseline.

The [Syntax Status and Compatibility Policy](SYNTAX_STATUS.md) identifies supported provisional syntax, compatibility-only APIs, and proposed extensions. The exact supported grammar, lexical rules, type coverage, static semantics, runtime behavior, and known limitations are recorded in [Formal Grammar 0.2](FORMAL_GRAMMAR.md) and [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md). That document is the implementation-aligned reference for the current 0.x compiler. It must be updated alongside code changes.

## Compiler pipeline

`source (.apxl) → lexer → core parser → semantic analysis → typed IR → bytecode lowering → bytecode verification → VM execution`

The CLI exposes `apolix check <file.apxl>` and `apolix run <file.apxl>`. The VM executes verified bytecode. The legacy v0.1 parser and semantic APIs remain separate compatibility APIs and are not the current CLI pipeline.

## Design principles

1. Keep beginner-facing syntax concise while preserving explicit forms for larger programs.
2. Define behavior once and share it across compiler backends.
3. Prefer static checking and predictable type inference.
4. Make errors understandable and source-located.
5. Treat memory safety and external-resource cleanup as language/runtime requirements, not marketing claims.
6. Require implementation, tests, and documentation before a feature is called supported.

## Versioning

ALS 0.2 describes the currently supported core subset; it is not a stable language release. APXB format versions are independent of language versions. Apolix 1.0.0 is reserved for a frozen specification, tested standard library and tooling, documented compatibility policy, and completed release gates.

## Related specifications

- [Syntax Status and Compatibility Policy](SYNTAX_STATUS.md)
- [Formal Grammar 0.2](FORMAL_GRAMMAR.md)
- [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md)
- [Lexical Specification](LEXICAL_SPEC.md)
- [Core Syntax 0.2](CORE_SYNTAX.md)
- [Type System](TYPE_SYSTEM.md)
- [Runtime Semantics](RUNTIME_SEMANTICS.md)
- [Bytecode and APXB Format](BYTECODE_SPEC.md)
- [Development Roadmap](ROADMAP.md)
