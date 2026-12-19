# Apolix Memory Model

**Status:** design proposal; not implemented.

## Proposed hybrid model

### Managed heap
Ordinary objects such as strings, lists, maps, and reference objects are candidates for tracing garbage collection. A simple initial collector may be stop-the-world and non-moving; this remains a design choice to validate with benchmarks and tests.

### Deterministic resources
Files, sockets, locks, and other operating-system resources need deterministic cleanup. Their lifetime must not depend on when garbage collection happens. Apolix should provide scoped resource handling and/or ownership-aware resource values.

### Ownership-inspired rules
Apolix may expose simplified move, borrow, or scope rules for selected APIs. This is not a commitment to copy Rust's full borrow checker. The language should remain approachable while preventing unsafe resource lifetimes.

## Safety goals
- Prevent use-after-free in safe Apolix programs.
- Prevent double release of managed resources.
- Define cycle collection and finalization behavior.
- Document that GC cannot prevent all leaks: reachable objects may still be retained unintentionally.
- Test resource cleanup independently from heap collection.

## Open questions
1. Which values are managed references versus resource handles?
2. Are finalizers allowed, and under what restrictions?
3. How are cycles collected?
4. How does concurrent execution interact with collection?
5. Are deterministic scopes syntax or library constructs?
