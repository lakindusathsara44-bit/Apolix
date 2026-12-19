# Apolix Typed Intermediate Representation 0.1

**Status:** initial typed IR lowering and structural validation are implemented. The IR is not yet connected to bytecode generation, the VM, or the CLI.

## Purpose

The IR is the backend-neutral representation between the Apolix core frontend and future execution backends. It is created only after parsing and successful core semantic analysis.

Pipeline:

`source (.apxl) → parse_core → CoreProgram → analyze_core → CoreSemanticModel → lower → IrProgram`

## Public API

The `apolix-ir` crate exposes:

```rust
pub fn lower(
    program: &CoreProgram,
    semantic: &CoreSemanticModel,
) -> Result<IrProgram, Vec<IrError>>;

pub fn validate(program: &IrProgram) -> Result<(), Vec<IrError>>;
```

Pass the semantic model returned by `apolix_semantics::analyze_core`. The lowerer does not replace semantic analysis and must not be used as a way to bypass it.

## Representation

- **Typed virtual values:** `ValueId` identifies the result of a value-producing instruction.
- **Local slots:** `LocalId` represents parameters, immutable bindings, mutable variables, and compiler-generated loop counters.
- **Functions:** `FunctionId` identifies a user function; the program entry block is represented as `__apolix_main`.
- **Basic blocks:** `BlockId` identifies a block containing ordered instructions and one terminator.
- **Source locations:** instructions, locals, parameters, and functions preserve lexer `Span` values.
- **Types:** the initial IR types are `Text`, `Int`, `Real`, `Bool`, `Byte`, and `Unit`.

## Lowered operations

The first lowering pass supports:
- integer, real, text, and boolean constants;
- local loads and stores;
- unary and binary operations;
- named function calls;
- output;
- returns;
- conditional branches;
- while loops;
- counted loops, lowered to a counter, comparison, body, decrement, and back edge;
- main-program termination.

Control flow is explicit through `Jump`, `Branch`, `Return`, `Halt`, and `Unreachable` terminators. A conditional whose two branches return has an explicitly unreachable join block.

## Validation boundary

The initial validator checks that every block has a terminator, the entry block exists, and every branch/jump target refers to an existing block. It is a structural validator, not yet a complete verifier for value definitions, register types, local-slot compatibility, call signatures, or control-flow reachability.

## Current limitations

- The IR is not connected to the compiler pipeline or CLI.
- There is no bytecode instruction set or bytecode file writer yet.
- There is no interpreter, VM, or runtime execution.
- There are no arrays, records, closures, async operations, exception handling, or Web UI instructions.
- Unit-returning calls are side-effect-only and are not accepted where an expression value is required.
- Integer constants must fit the initial signed 64-bit IR representation.
- The `Real` constant retains its normalized source text; final floating-point representation and numeric overflow behavior remain to be specified.

The next execution milestone is a bytecode format and a verified IR-to-bytecode lowering pass.
