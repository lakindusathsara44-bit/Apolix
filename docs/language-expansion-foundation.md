# Apolix language expansion foundation

Status: design baseline only. The features in this document are not implemented by this change.

This document defines a compatible implementation direction for the ten requested feature groups. The active compiler pipeline is the Core 0.2 path: lexer -> Core AST/parser -> semantic analysis -> typed IR -> bytecode -> VM. New syntax must be implemented on this path; the legacy v0.1 AST/parser must not silently define the behaviour of current programs.

## Compatibility rules

- Preserve existing `.l`, `.v`, `.c`, `.e`, `.r`, and `.w` Dot Syntax, plus existing block syntax.
- Do not reinterpret existing valid programs.
- Keep source spans on every new AST node so diagnostics remain precise.
- Reject unsupported or unsafe operations during semantic analysis or bytecode verification; never silently compile them to no-ops.
- Keep deterministic evaluation order: evaluate collection receivers first, then indices/keys, then arguments from left to right.
- All runtime allocations and execution remain subject to explicit resource limits.

## Shared type and runtime model

Add structural types to the Core type model rather than encoding them as user-defined names:
- `List<T>` — ordered, dynamically sized sequence.
- `Map<K, V>` — key/value collection with a documented, deterministic key policy.
- `Set<T>` — unique values with deterministic iteration order.
- `T?` — nullable type; `null` is assignable only to nullable types.
- `Structure` — named record type with declared fields.
- `Class` — defer until object identity, construction, method dispatch, and memory ownership are specified.

Type checking must validate nested generic arguments, map-key admissibility, field existence, index types, and assignment mutability. The runtime value representation must carry enough type information to validate operations at runtime and during APXB verification.

## Feature specifications

### 1. Arrays, lists, maps, and sets

Start with lists as the first collection implementation. Add list literals, indexing, assignment to mutable list slots, length, and append/remove operations through a small standard-library surface. Add maps and sets only after equality/hash/order semantics are specified. Bounds and missing-key failures must be normal runtime errors with source locations. Collection growth must obey VM allocation limits.

### 2. Classes and user-defined data types

Implement structures first as value-like records with named fields and explicit construction. Add field access and field assignment only after the parser, semantic model, IR, bytecode verifier, and VM agree on field layout. Classes are a separate later feature: do not treat a structure as a class or imply inheritance/identity before those semantics exist.

### 3. Modules, imports, and packages

Define module identity and resolution before adding syntax. The resolver must be deterministic, prevent path traversal outside configured roots, detect import cycles, and report duplicate or ambiguous names. Keep package fetching out of the language runtime; package installation is a toolchain concern.

### 4. For-each and collection iteration

Add a for-each statement after list iteration exists. Specify whether iteration observes mutations, whether nested loops get independent bindings, and whether iteration order is stable. Prefer a fresh, read-only loop binding by default; do not expose internal collection iterators to user code.

### 5. File, network, and standard-input APIs

Introduce explicit capability-based standard-library APIs, not ambient unrestricted access. File access should be rooted in a host-provided sandbox. Network access should be disabled unless the host grants a capability and should have timeouts, size limits, and cancellation. Standard input must be injectable for deterministic tests. The default CLI profile should document its permissions.

### 6. Exceptions, async, and concurrency

Implement structured synchronous errors first. Define propagation, recovery scope, and cleanup behaviour before adding syntax. Async and concurrency require a scheduler model, cancellation semantics, resource limits, and deterministic test facilities; they must not be represented as ordinary synchronous calls.

### 7. Indexing, slicing, and member access

Use a shared postfix-expression grammar for calls, indexing, slicing, and member access. Validate receiver types and index types statically where possible. Slices must define inclusive/exclusive endpoints and step behaviour before implementation. Member access must distinguish fields from methods.

### 8. Web UI / HTML / CSS constructs

Treat web UI as a separate target/library, not as implicit browser functionality in the VM. First define a platform-neutral UI tree and event model. A web backend may then translate that tree to HTML/CSS/JavaScript without making those languages mandatory for Apolix authors.

### 9. Nullable values and null literals

Add nullable types with explicit propagation and comparison rules. Require a nullable destination for `null`; reject implicit nullable-to-non-nullable assignment. Decide whether optional access and coalescing are supported before syntax is added. Runtime and bytecode verification must preserve nullability guarantees.

### 10. User-defined attributes and annotations

Keep metadata annotations distinct from type annotations such as `name: Text`. Begin with a parsed, retained metadata representation and a registry of known attributes. Unknown attributes should be errors by default unless a module explicitly declares an extension namespace. Attributes must not execute arbitrary code during compilation.

## Recommended implementation sequence

This order establishes shared foundations across all requested areas before completing one feature family:

1. Extend Core AST/type representation and parser tests for generic types, nullable types, postfix expressions, and metadata syntax. Keep new constructs gated until their semantic/VM support is ready.
2. Add typed semantic descriptors for collections, records, nullability, member lookup, and capabilities.
3. Extend IR with explicit collection/record operations and verifier invariants; keep effects visible in IR.
4. Extend APXB encoding/decoding with a versioned format change and malformed-input tests.
5. Add VM value representations, checked operations, allocation limits, and source-located runtime errors.
6. Add standard-library capability interfaces and deterministic test doubles.
7. Add module resolution and for-each once the collection model is stable.
8. Add structured errors, then separately design async/concurrency.
9. Add the UI tree and web backend as a separate target.
10. Add end-to-end examples, docs, compatibility tests, and cross-platform CI coverage for every feature.

## Required quality gates

For each feature, add lexer/parser positive and negative tests, semantic type/scope tests, IR validation tests, APXB round-trip and malformed-bytecode tests, VM behaviour and resource-limit tests, and CLI diagnostic tests. Run:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Also compile every example program and verify the supported language reference matches actual behaviour. A feature is not complete merely because its syntax parses.
