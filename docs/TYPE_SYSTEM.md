# Apolix Type System

**Status:** design outline; not implemented.

Apolix is planned as a statically typed language with principled type inference. ML-family ideas inform the design: algebraic data types, pattern matching, and predictable inference.

## Initial type candidates
- `integer`
- `decimal`
- `boolean`
- `text`
- `byte`
- `unit`
- Optional types, lists, maps, tuples, and user-defined data types (to be specified).

## Required decisions
1. Integer widths, overflow, division, and conversion.
2. Floating-point precision and exceptional values.
3. Implicit numeric conversions, if any.
4. Nullability and optional-value representation.
5. Function parameter and return inference.
6. Generic type parameters and constraints.
7. Pattern-match exhaustiveness.
8. Type-error diagnostics.

The catch-all type name `number` is not frozen; distinct integer and decimal types are preferred.
