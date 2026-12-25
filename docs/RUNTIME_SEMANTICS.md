# Runtime Semantics (VM 0.2)

**Status:** implementation-aligned runtime contract for the in-memory bytecode VM in `apolix-vm`. This document describes current VM behavior, not a stable 1.0 guarantee. The [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md) is the source-language reference; this document supplies VM-level detail.

## Execution

- `apolix run <file>` compiles the program (parse, semantic analysis, IR, bytecode, verification) and then executes `main`.
- Function calls use an explicit frame stack, so deep recursion cannot overflow the host stack.
- A program ends when `main` returns or halts.
- Nested calls are limited to 10,000 simultaneously active frames by default, including the `main` frame. Exceeding the limit is a runtime error.
- Each run is limited to 10,000,000 VM dispatch steps by default to stop accidental infinite loops. A dispatch step is counted for each VM loop iteration, including instruction execution and block-terminator processing.
- These defaults are exposed through `apolix_vm::Limits`. Embedders can select custom values with `apolix_vm::run_with_limits`; the `apolix` CLI uses the defaults.

## Values and arithmetic

- `Int` is a 64-bit signed integer. Overflow in `+`, `-`, `*`, unary `-`, and `/` or `%` (for example `i64::MIN / -1`) is a runtime error.
- `Int` `/` and `%` truncate toward zero. A zero divisor is a runtime error.
- When an `Int` and a `Real` meet in an arithmetic operator, the operation is performed on `Real`.
- `Real` division or remainder by zero is a runtime error. A `Real` result that is not finite is a runtime error.
- `Text` supports `+` (concatenation) and ordering comparisons. Ordering follows Unicode code point order.
- `Bool` supports unary `not` / `!`, `and`, `or`, and equality. Both operands of `and` and `or` are always evaluated; neither operator short-circuits.
- The built-in `to_text(value)` converts one `Int`, `Real`, `Bool`, or `Text` value to `Text`.

## Output

- `out(value)` writes the value followed by a newline.
- `Int` and `Bool` print in their usual form. `Text` prints without quotes.
- `Real` always shows a decimal point when its formatted representation has no decimal point or exponent, so `6.0` prints as `6.0`, not `6`.
- Output already written before a later runtime error remains written to the supplied output stream.

## Errors

Runtime errors include the source position of the failing operation when available, for example `3:5: runtime error: integer overflow`. The CLI reports runtime failures and exits with a non-zero status.

## Not yet defined

- Input from the user, file and network access, and standard library functions.
- Byte values. The `Byte` type exists in the IR but has no literals or operations yet.
