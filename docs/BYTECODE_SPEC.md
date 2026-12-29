# Apolix Bytecode and APXB File Format 0.3

**Status:** typed bytecode lowering, APXB 0.1/0.2/0.3 encoding and decoding, VM execution, CLI integration, structural/type verification, and SSA dominance checks are implemented.

## Compilation pipeline

`source (.apxl) → parse_core → analyze_core → apolix_ir::lower → apolix_bytecode::lower → encode → .apxb`

The bytecode crate accepts IR only after structural validation. Lowering preserves functions, local slots, blocks, instruction order, terminators, and source spans.

## Public API

```rust
pub const BYTECODE_VERSION: u16 = 3;
pub const BYTECODE_MAGIC: [u8; 4] = *b"APXB";

pub fn lower(program: &IrProgram) -> Result<BytecodeProgram, Vec<BytecodeError>>;
pub fn verify(program: &BytecodeProgram) -> Result<(), Vec<BytecodeError>>;
pub fn encode(program: &BytecodeProgram) -> Result<Vec<u8>, Vec<BytecodeError>>;
pub fn decode(bytes: &[u8]) -> Result<BytecodeProgram, Vec<BytecodeError>>;
pub fn write_file(path: impl AsRef<Path>, program: &BytecodeProgram) -> Result<(), Vec<BytecodeError>>;
pub fn read_file(path: impl AsRef<Path>) -> Result<BytecodeProgram, Vec<BytecodeError>>;
```

## APXB container (versions 0.1, 0.2 and 0.3)

All multi-byte integers are little-endian. The 20-byte header is:

| Offset | Size | Meaning |
|---:|---:|---|
| 0 | 4 | ASCII magic `APXB` |
| 4 | 2 | Format version (1, 2 or 3) |
| 6 | 2 | Reserved flags (must be zero) |
| 8 | 8 | Payload length in bytes |
| 16 | 4 | CRC-32/ISO-HDLC of the payload |

The payload stores the program name, user functions, main function, signatures, locals, blocks, instructions, terminators, constants, IDs, and source spans. Strings are UTF-8 with a 32-bit byte length prefix. Enums use explicit one-byte tags. Booleans accept only 0 or 1. Unknown tags are rejected. APXB 0.2 adds opcode tag 7 for ToText. APXB 0.3 adds the Null type tag and Null constant tag. Earlier versions remain readable and cannot contain version-3 tags.

## Safety and validation

- Maximum complete file size: 64 MiB.
- Maximum individual string: 16 MiB.
- Maximum collection length: 100,000 entries.
- Checked offset and length arithmetic; truncated and trailing data are rejected.
- Invalid UTF-8, unknown tags, non-zero reserved flags, unsupported versions, length mismatch, and checksum mismatch are rejected.
- Decoded bytecode is passed through the structural, type, CFG, and SSA verifier before it is returned.
- Encoding verifies the in-memory program before writing.
- Reachable blocks are analyzed from the function entry. For each register use, the definition must occur earlier in the same block or its block must dominate the use block.
- Unreachable blocks are permitted for compiler-generated dead paths. Same-block register uses must still be locally ordered; inter-block dominance is enforced for reachable blocks only. Unreachable definitions can never dominate a reachable use.
- VM allocation ceilings are checked before execution: at most 10,000 functions, 65,536 blocks and locals per function, 65,536 virtual registers per function, 1,000,000 instructions per function, and 65,536 call arguments.

CRC-32 detects accidental corruption; it is **not** a cryptographic signature and does not prove a file is trusted. The VM must still validate all runtime invariants before executing bytecode from an untrusted source.

## Current boundaries

- APXB 0.2 adds the ToText operation; APXB 0.3 adds the Null type and literal. The decoder continues to accept APXB 0.1/0.2 files that do not contain newer tags. Encoders emit version 0.3.
- The bytecode VM and CLI execution path are implemented. Bytecode SSA dominance and CFG reachability analysis are implemented; full IR-level dominance verification and optimization remain future work.
- Arrays, records, closures, exceptions, async, and Web instructions are not yet implemented.

The next milestones are full IR-level dominance verification, backend conformance checks, and optimization.
