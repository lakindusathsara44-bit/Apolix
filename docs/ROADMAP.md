# Apolix Development Roadmap

This is a plan, not a list of completed features.

## Foundation
- [x] Confirm name: Apolix.
- [x] Confirm repository: lakindusathsara44-bit/Apolix.
- [x] Confirm Apache-2.0.
- [x] Confirm Rust full implementation.
- [x] Select ML-family concepts as design inspiration, not an OCaml dependency.
- [x] Select hybrid GC and deterministic resource ownership direction.
- [ ] Freeze lexical rules and formal grammar.
- [ ] Specify primitive types and numeric semantics.
- [ ] Specify source spans and diagnostic format.

## 0.1 — Frontend
- [x] Initial lexer API, token kinds, source spans, and lexical diagnostics implemented.
- [x] Lexer unit tests added for keywords, identifiers, numbers, operators, strings, comments, Unicode spans, and invalid input.
- [x] Draft lexical specification documented.
- [ ] Lexer CI run and review; freeze lexical rules.
- [ ] Parser and AST.
- [ ] Syntax diagnostics.
- [ ] Name resolution.
- [ ] Static type checker.
- [x] Lexer unit tests added; parser and semantic tests remain pending.

## 0.2 — Execution
- [ ] Typed IR.
- [ ] Bytecode instruction set and file format.
- [ ] Rust bytecode VM.
- [ ] Interpreter mode.
- [ ] Execution conformance tests.

## 0.3 — Type system
- [ ] Type inference.
- [ ] Functions and modules.
- [ ] Algebraic data types and pattern matching.
- [ ] Generics and constraints.
- [ ] Type-system tests.

## 0.4 — Runtime and memory
- [ ] Runtime value representation.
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

The ALS 1.0 design baseline does not imply that a stable compiler exists.
