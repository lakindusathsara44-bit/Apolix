# Apolix Type System

**Status:** partial implementation in the 0.2 core compiler; advanced type-system features remain design work.

The current type system is statically checked. The compiler supports primitive values and local initializer-based inference, but it does not yet implement a complete general-purpose type system.

## Current core types

| Type | Status |
|---|---|
| `Int` | Implemented as signed 64-bit integer. |
| `Real` | Implemented as IEEE-754 binary64. |
| `Text` | Implemented as UTF-8 text. |
| `Bool` | Implemented as boolean. |
| `Unit` | Used for functions without a returned value. |
| `Byte` | Reserved in parser/IR representations, but rejected by the 0.2 core semantic analyzer; not usable in source programs. |
| Named types | Parser representation exists; user-defined types are not implemented. |

The exact supported rules are maintained in [Core Language Baseline 0.2](CORE_LANGUAGE_BASELINE.md).

## Current checking rules

- Local declarations may infer their type from the initializer.
- Full Syntax distinguishes immutable `let` from mutable `var`; Dot Syntax `.v` declares a mutable variable.
- Function parameters are immutable.
- Initializers, assignments, function arguments, and return values are type-checked using exact type compatibility; mixed numeric arithmetic promotion does not imply general implicit conversions.
- The built-in `to_text(value)` converts one `Int`, `Real`, `Bool`, or `Text` value to `Text` and cannot be redefined.
- Only `Int` and `Real` are numeric source types; mixed `Int` and `Real` arithmetic promotes to `Real`.
- `Byte` is deliberately rejected by core semantic analysis until its complete value and runtime contract is implemented.
- Conditions and logical operations require `Bool`; counted-loop counts require `Int`.
- `null` is lexed but rejected by core semantic analysis. Nullable types are not implemented.
- General generic inference, user-defined types, collections, and pattern matching are not implemented.

## Planned extensions (not currently supported)

- Optional types and explicit absence handling.
- Lists, arrays, maps, sets, and tuples.
- Records and algebraic data types.
- Generics and constraints.
- Exhaustive pattern matching.
- A complete and stable numeric conversion policy.
- Improved type diagnostics and a dedicated type-system conformance suite.

Do not use a planned type or feature in user programs until its implementation and documentation are complete.


## Null (Core 0.2)

The Core 0.2 type system includes the explicit Null type and null literal.
A Null value can be stored in a let/var binding, returned from a function
whose declared return type is Null, displayed with out, compared with
another Null value using equality and inequality, and converted to text
with to_text(null). Null is a distinct type; it is not implicitly
compatible with Text, numeric, or Boolean types. Nullable wrappers,
coalescing, and safe member access are not part of this increment.
