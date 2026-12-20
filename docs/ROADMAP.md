# Apolix Development Roadmap

This is a plan, not a list of completed features.

## Foundation
- [x] Define beginner-first learning principles and language quality gates (design document).
- [x] Record an original, formally parseable core-syntax proposal (not yet implemented or frozen).
- [x] Confirm name: Apolix.
- [x] Confirm repository: lakindusathsara44-bit/Apolix.
- [x] Confirm Apache-2.0.
- [x] Confirm Rust full implementation.
- [x] Select ML-family concepts as design inspiration, not an OCaml dependency.
- [x] Select hybrid GC and deterministic resource ownership direction.
- [ ] Freeze lexical rules and formal grammar.
- [x] Add a separate 0.2 core-syntax AST model without breaking the v0.1 AST.
- [x] Implement a separate 0.2 core-syntax parser API with initial conformance tests.
- [x] Add compact Dot Syntax parsing for `.l`, `.v`, `.c`/`.e`, `.r`, and `.w`.
- [x] Add the initial core semantic analyzer for scopes, mutability, inference, operators, calls, and returns.
- [ ] Specify primitive types and numeric semantics.

## 0.1 — Frontend
- [x] Lexer API, token kinds, source spans, lexical diagnostics, and lexer unit tests.
- [x] Draft lexical specification.
- [x] Initial AST node model with source spans.
- [x] Parser v0.1: project structure, declarations, assignments, display/return, conditionals, loops, functions, calls, and Pratt expressions.
- [x] Parser unit tests for the hello program, precedence, nested blocks/functions, and malformed syntax.
- [ ] Expand core semantic conformance tests and refine diagnostics.
- [x] CLI source snippets show diagnostic carets.
- [x] Initial name resolution and static type checker (Semantic Analyzer v0.1).
- [ ] Freeze grammar and diagnostic format.
- [x] Function calls can be used as expression statements; unused return values are discarded.
- [x] Built-in `to_text` converts scalar values to Text (APXB 0.2).

## Future profile — Apolix Web
- [x] Record initial Web DSL design proposal (not implemented).
- [ ] Design Web AST and grammar.
- [ ] Generate static HTML and CSS.
- [ ] Add browser events and runtime.
- [ ] Add responsive layout and accessibility validation.

## 0.2 — Execution
- [x] Initial typed IR lowering for core expressions, functions, branches, and loops.
- [x] Initial IR structural validator for entry blocks, terminators, and control-flow targets.
- [x] Initial typed in-memory bytecode instruction set and IR lowering.
- [x] Initial bytecode structural verifier for registers, locals, calls, and control flow.
- [x] APXB 0.1/0.2 binary container, bounded encoder/decoder, checksum validation, and file helpers.
- [x] Bytecode SSA dominance verification and CFG reachability analysis for reachable blocks.
- [ ] Full IR-level dominance and backend conformance verification.
- [x] Rust bytecode VM 0.1: verified in-memory execution, control flow, functions/recursion, checked arithmetic, output, and runtime diagnostics.
- [x] Source-to-bytecode execution through `apolix run <file.apxl>`.
- [x] End-to-end execution conformance tests for Dot Syntax, Full Syntax, loops, branches, recursion, arithmetic, and runtime errors.
- [ ] Separate direct AST interpreter mode (optional; bytecode VM is the initial execution engine).

## 0.3 — Type system
- [ ] Type inference.
- [ ] Algebraic data types and pattern matching.
- [ ] Generics and constraints.
- [ ] Type-system tests.

## 0.4 — Runtime and memory
- [x] Initial runtime value representation for `Int`, `Real`, `Text`, and `Bool` in the bytecode VM.
- [ ] Managed heap and tracing GC.
- [ ] Deterministic resource cleanup.
- [ ] Memory and lifecycle tests.

## 0.5 — Standard library
- [ ] Core, text, collections, math.
- [ ] JSON and time.
- [ ] Filesystem and networking.
- [ ] Testing framework and package conventions.

## 0.8 — Native backend
- [ ] LLVM integration.
- [ ] Native executable generation.
- [ ] Target and ABI policy.
- [ ] Cross-platform CI.

## 1.0.0 — Stable release
- [ ] Freeze specification and compatibility policy.
- [ ] Security and correctness review.
- [ ] Documentation and examples.
- [ ] Conformance suite passes on supported targets.
- [ ] Stable release criteria approved.

ALS 1.0 is a design baseline, not a stable compiler release.
