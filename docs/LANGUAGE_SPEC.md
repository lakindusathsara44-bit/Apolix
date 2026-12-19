# Apolix Language Specification (ALS)

**Baseline:** 1.0 design foundation  
**Status:** Draft; syntax and semantics are not frozen.

## Purpose
Apolix is an independent general-purpose programming language for application development, automation, scientific computing, networking, and systems-oriented software.

## Project identity
- Language: Apolix
- Implementation: Rust
- Source extension: `.apxl`
- Planned bytecode extension: `.apxb` (format not yet specified)
- Planned manifest: `apolix.toml` (schema not yet specified)
- CLI: `apolix`
- Initial execution target: custom Apolix bytecode VM
- Later native backend: LLVM
- Memory direction: hybrid managed heap and deterministic resource cleanup

## Design principles
1. Original, readable syntax.
2. Static typing with principled type inference.
3. Imperative and functional programming.
4. Shared semantics across interpreter and compiler.
5. Automatic management of ordinary heap objects.
6. Predictable cleanup for external resources.
7. Clear diagnostics and testable behavior.

## Illustrative program
```apxl
project "HelloApolix"

begin
    define name as text = "Apolix"
    display "Hello from " + name
finish
```

## Provisional types
The initial candidates are `integer`, `decimal`, `boolean`, `text`, `byte`, and `unit`. Widths, overflow, conversions, Unicode indexing, optional types, and numeric behavior must be specified before the grammar and type system are frozen. The earlier catch-all type `number` is not a final decision.

## Provisional execution model
Source is tokenized, parsed into an AST, semantically analyzed, type-checked, and lowered to a shared typed IR. The first execution target is a custom bytecode VM. A later LLVM backend may lower the same IR to native code. Both modes must pass the same conformance tests.

## Versioning
ALS 1.0 is a design baseline, not a stable compiler release. Software 1.0.0 is reserved for a tested and documented implementation with a frozen compatibility policy.
