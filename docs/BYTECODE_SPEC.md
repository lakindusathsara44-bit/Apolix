# Apolix Bytecode and APXB File Format 0.2

**Status:** typed bytecode lowering, structural verification, binary encoding/decoding, and file helpers are implemented. VM execution and CLI integration are not implemented.

## Compilation pipeline

`source (.apxl) → parse_core → analyze_core → apolix_ir::lower → apolix_bytecode::lower → encode → .apxb`

The bytecode crate accepts IR only after structural validation. Lowering preserves functions, local slots, blocks, instruction order, terminators, and source spans.

## Public API

```rust
pub const BYTECODE_VERSION: u16 = 2;
pub const BYTECODE_MAGIC: [u8; 4] = *b"APXB";

pub fn lower(program: &IrProgram) -> Result<BytecodeProgram, Vec<BytecodeError>>;
pub fn verify(program: &BytecodeProgram) -> Result<(), Vec<BytecodeError>>;
pub fn encode(program: &BytecodeProgram) -> Result<Vec<u8>, Vec<BytecodeError>>;
pub fn decode(bytes: &[u8]) -> Result<BytecodeProgram, Vec<BytecodeError>>;
pub fn write_file(path: impl AsRef<Path>, program: &BytecodeProgram) -> Result<(), Vec<BytecodeError>>;
pub fn read_file(path: impl AsRef<Path>) -> Result<BytecodeProgram, Vec<BytecodeError>>;
```

## APXB 0.1 container

All multi-byte integers are little-endian. The 20-byte header is:

| Offset | Size | Meaning |
|---:|---:|---|
| 0 | 4 | ASCII magic `APXB` |
| 4 | 2 | Format version (1) |
| 6 | 2 | Reserved flags (must be zero) |
| 8 | 8 | Payload length in bytes |
| 16 | 4 | CRC-32/ISO-HDLC of the payload |

The payload stores the program name, user functions, main function, signatures, locals, blocks, instructions, terminators, constants, IDs, and source spans. Strings are UTF-8 with a 32-bit byte length prefix. Enums use explicit one-byte tags. Booleans accept only 0 or 1. Unknown tags are rejected.

## Safety and validation

- Maximum complete file size: 64 MiB.
- Maximum individual string: 16 MiB.
- Maximum collection length: 1,000,000 entries.
- Checked offset and length arithmetic; truncated and trailing data are rejected.
- Invalid UTF-8, unknown tags, non-zero reserved flags, unsupported versions, length mismatch, and checksum mismatch are rejected.
- Decoded bytecode is passed through the structural/type verifier before it is returned.
- Encoding verifies the in-memory program before writing.

CRC-32 detects accidental corruption; it is **not** a cryptographic signature and does not prove a file is trusted. The VM must still validate all runtime invariants before executing bytecode from an untrusted source.

## Current boundaries

- APXB 0.2 adds the `ToText` operation. The decoder continues to accept APXB 0.1 files that do not contain version-0.2 operations. Encoders emit version 0.2.
- The bytecode VM and CLI execution path are implemented. Full SSA dominance and reachability verification remain in progress; no optimizer exists.
- No arrays, records, closures, exceptions, async, or Web instructions.

The next milestone is complete SSA dominance, CFG reachability, and resource-bound verification.
