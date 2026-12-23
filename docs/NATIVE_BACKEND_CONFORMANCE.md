# Native Backend Conformance Contract

**Status:** Provisional engineering contract for the first native backend.  
**Baseline:** The bytecode VM on the same commit.  
**Scope:** The currently implemented core language only. This document does not freeze the full Apolix language.

A native backend is conformant only when it preserves the observable behavior of the bytecode VM for every program in the shared supported-core conformance suite. Generating valid LLVM IR or a runnable executable is not, by itself, evidence of conformance.

## 1. Source of truth and supported input

- The typed IR produced by `apolix-ir` is the common input to each backend.
- The bytecode VM is the behavioral reference until a separately approved language specification supersedes it.
- A backend must reject unsupported IR types or instructions with a clear, source-located diagnostic. It must not silently reinterpret or truncate them.
- The backend must validate IR before emission and must not assume that arbitrary externally constructed IR is valid.
- Experimental or future syntax is outside this contract until it is implemented across parsing, semantic analysis, IR, both backends, tests, and documentation.

## 2. Value representation and operations

| Apolix type | Reference behavior |
| --- | --- |
| `Int` | Signed 64-bit integer (`i64`). Addition, subtraction, multiplication, negation, division, and remainder use checked behavior. Overflow is a runtime error, not wrapping arithmetic. |
| `Real` | IEEE-754 binary64 value. Non-finite results and out-of-range literals are rejected with the VM's runtime-error behavior. |
| `Bool` | Boolean value with the same operator support and results as the VM. |
| `Text` | Rust `String` semantics: valid UTF-8 text, with embedded U+0000 preserved. Concatenation, equality, ordering, conversion, and output must preserve the complete string. |
| `Unit` | Function return type with no value. It is not a storable first-class value. |
| `Byte` | Reserved but not supported in the 0.2 core language; semantic analysis must reject it. |

Additional requirements:

- Integer division and remainder by zero must report `division by zero`.
- The `i64::MIN / -1` and `i64::MIN % -1` cases must follow the VM's checked-overflow behavior.
- Mixed `Int`/`Real` operations must use the same conversion and result behavior as the VM.
- Text comparison must follow Rust string ordering (lexicographic UTF-8 byte order, which preserves Unicode scalar-value order for valid UTF-8). Text output must preserve the entire UTF-8 sequence, including embedded zero bytes; C `strlen`, `strcmp`, and `puts` cannot be used as the semantic implementation.
- Boolean and numeric comparisons must match the VM, including floating-point NaN rules if those values can arise from a supported operation. The backend must not introduce fast-math assumptions that change comparison behavior.
- `ToText` and `Output` must match the VM's formatting. In particular, `Real` formatting must match the VM's shortest-round-trip display with a decimal point for integral-looking values; a fixed-precision approximation is not conformant.

## 3. Execution and control flow

- Preserve the IR's defined instruction and control-flow behavior, including branches, loops, function calls, and return values.
- Function arguments must be evaluated and passed in the same order as the IR/VM.
- The VM currently enforces `MAX_CALL_DEPTH = 10_000` simultaneously active frames, including `main`. Native execution must enforce the same limit and report a compatible call-stack-overflow error instead of exhausting the host stack.
- The VM currently enforces `MAX_EXECUTION_STEPS = 10_000_000` dispatch steps per run. Native execution must enforce the same limit or the project must explicitly revise the shared runtime contract before claiming conformance.
- Runtime failure must stop the current run; execution must not continue with an invalid or fabricated value.

## 4. Diagnostics and process behavior

- Runtime errors must include the source line and column associated with the failing operation and the same message as the VM wherever the VM provides one.
- The CLI must return a non-zero exit status on compilation, linking, or runtime failure.
- Successful `Output` operations write one line per value, using the VM's exact value formatting.
- A backend must not report a successful build if the compiler or linker failed, and temporary/intermediate artifacts must have documented behavior.
- Diagnostics must distinguish unsupported backend features from invalid source programs.

## 5. Text and memory safety

- Text is length-aware UTF-8, not a NUL-terminated C string. Embedded NUL characters must not truncate comparison, concatenation, conversion, or output.
- Allocation-size arithmetic must be checked before allocation. Allocation failure must produce a defined runtime failure, not a null-pointer dereference.
- The backend must define a bounded and testable lifetime strategy for dynamically created Text values. Unbounded leaks in loops or repeated calls are not acceptable for a backend claiming general conformance.
- Any native runtime helper must obey the platform ABI and must not rely on undefined behavior, invalid pointer arithmetic, or unchecked integer overflow.

## 6. Required shared conformance tests

The same source fixtures and expected outcomes must be run against the VM and each native backend. The suite must include, at minimum:

1. All supported primitive types, local loads/stores, parameters, returns, and Unit-returning functions.
2. Integer arithmetic at ordinary values and signed 64-bit boundaries, including overflow and the minimum-value division/remainder edge cases.
3. Real arithmetic, mixed numeric operations, zero division, non-finite results, subnormal/small values, large values, and exact display comparisons.
4. Text literals containing ASCII, multi-byte Unicode, combining characters, and embedded U+0000; concatenation, comparison, conversion, and output.
5. Boolean operations and every supported comparison operator.
6. Nested calls, recursive calls below the limit, and recursion at/over the 10,000-frame limit.
7. Loops and control-flow paths that reach the 10,000,000-step execution limit.
8. Runtime errors with exact message, source line/column, stderr behavior, and exit status.
9. Malformed or invalid IR rejection at the backend API boundary.
10. Repeated Text allocation/concatenation in loops to exercise the lifetime strategy.

For successful programs, compare stdout byte-for-byte. For failures, compare the error category/message and source position, allowing only explicitly documented platform-specific wrapper text. Every test must run; a missing native compiler in the designated native CI job is a job failure, not a skipped test.

## 7. CI and platform policy

- Keep ordinary Rust workspace checks independent of LLVM/clang availability.
- Add a dedicated required native-backend CI job with a pinned, documented LLVM/clang version.
- The required job must compile the backend, emit IR, compile native executables, and run the complete shared conformance suite.
- Missing tools, failed native compilation, or skipped conformance tests must fail that required job.
- Add operating-system targets only after their toolchain, ABI, linking, and conformance behavior are validated. Do not claim Windows/macOS support based only on Linux success.

## 8. Exit gate for the first native backend

The first native backend may be described as supported only when:

- its implementation covers the full supported-core IR surface or clearly rejects unsupported constructs;
- the shared conformance suite passes against the VM;
- stack and execution-step limits are enforced;
- Text semantics and allocation lifetime are safe and tested;
- native CI is required and green;
- CLI behavior and intermediate artifact handling are documented; and
- README, backend documentation, and roadmap status agree with the implementation.

Until then, LLVM support must be labelled experimental and must not be presented as VM-equivalent.
