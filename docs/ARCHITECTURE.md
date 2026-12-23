# Apolix Compiler Architecture

**Status:** approved direction; implementation pending.

## Technology decisions
- Rust implementation using Cargo workspace.
- Rust lexer, parser, semantic analyzer, type checker, IR, VM, runtime, and CLI.
- Custom typed Apolix IR shared by execution backends.
- Initial execution: custom bytecode format and Rust VM.
- Later native code generation: LLVM.
- Hybrid memory direction: tracing GC for ordinary objects and deterministic ownership/cleanup for external resources.

## Pipeline
1. Source loader and diagnostics.
2. Lexer: source to tokens with spans.
3. Parser: tokens to AST.
4. Name resolution and semantic analysis.
5. Static type checking and inference.
6. Lowering to typed Apolix IR.
7. VM execution or backend code generation.
8. Runtime and standard library services.

## Planned crates
- `apolix-ast`: syntax tree and source spans.
- `apolix-lexer`: token definitions and scanning.
- `apolix-parser`: grammar and AST construction.
- `apolix-types`: type representation and inference primitives.
- `apolix-semantics`: name resolution and semantic validation.
- `apolix-ir`: typed intermediate representation.
- `apolix-bytecode`: bytecode instructions and encoding.
- `apolix-memory`: managed heap and GC interfaces.
- `apolix-vm`: bytecode execution.
- `apolix-runtime`: runtime values, errors, resource lifecycle.
- `apolix-compiler`: orchestration and backend interfaces.
- `apolix-cli`: command-line interface.

## Native backend conformance gate

The bytecode VM remains the reference execution backend until a native backend passes the shared requirements in [Native Backend Conformance Contract](NATIVE_BACKEND_CONFORMANCE.md). Native code generation must preserve the VM's observable output, numeric and Text semantics, source-located runtime failures, and the per-run execution-step and call-depth limits. The contract is a prerequisite for implementation; it is not evidence that LLVM support is already available.

## Invariants
- Language semantics are independent of Rust implementation details.
- Interpreter and compiler share frontend, type rules, IR, and conformance tests.
- Bytecode is versioned before external distribution.
- Unsafe Rust is forbidden by default.
- LLVM is not required for the first interpreter milestone.
