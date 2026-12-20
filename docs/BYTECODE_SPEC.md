# Apolix Bytecode 0.1

**Status:** initial in-memory bytecode representation, IR lowering, and structural verification are implemented. Binary serialization and VM execution are not implemented.

## Pipeline

`source (.apxl) → parse_core → analyze_core → apolix_ir::lower → apolix_bytecode::lower → BytecodeProgram`

The bytecode crate accepts only an `IrProgram` that passes the IR structural validator. Bytecode lowering is deterministic and preserves functions, local slots, blocks, instruction order, terminators, and source spans.

## Public API

```rust
pub const BYTECODE_VERSION: u16 = 1;
pub const BYTECODE_MAGIC: [u8; 4] = *b"APXB";

pub fn lower(program: &IrProgram) -> Result<BytecodeProgram, Vec<BytecodeError>>;
pub fn verify(program: &BytecodeProgram) -> Result<(), Vec<BytecodeError>>;
```

## Instruction model

- Constants, local loads/stores, unary and binary operations.
- Named function calls with explicit argument registers.
- Output operations.
- Jump and conditional branch terminators.
- Return, main halt, and unreachable terminators.

The first bytecode model is block-based rather than a serialized linear instruction stream. Virtual registers use the IR `ValueId`, local slots use `LocalId`, functions use `FunctionId`, and control-flow targets use `BlockId`.

## Verification

The initial verifier checks:
- Supported bytecode version.
- Unique function, block, local-slot, and virtual-register identifiers.
- Valid entry blocks and control-flow targets.
- Valid local loads/stores and stored-value types.
- Defined virtual-register references.
- Unary and binary operand/result types.
- Function call targets, argument counts/types, and return-value shape.
- Main-only halt instructions.

This is not yet a complete SSA verifier: cross-block dominance, reachability, and all execution-time safety properties remain future work. The VM must independently validate untrusted bytecode before execution.

## Deliberate limitations

- No binary .apxb encoder/decoder or file writer yet; BYTECODE_MAGIC and version are reserved format identifiers only.
- No VM, interpreter, runtime, or CLI integration.
- No optimization pass.
- No complete SSA dominance verifier.
- No arrays, records, closures, exceptions, async, or Web instructions.

The next milestone is a specified binary container and robust serializer/deserializer, followed by a VM that executes verified bytecode.
