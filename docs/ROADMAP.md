# Apolix Development Roadmap

This roadmap separates implemented capabilities from planned work. A checked item means the capability exists in the repository; it does not imply that the language is stable or production-ready.

## Current project status

**Stage:** Early implementation / pre-1.0.

The repository currently contains a lexer, two generations of parser/AST APIs, initial semantic analysis, typed IR, bytecode generation and verification, a bounded APXB binary format, a bytecode VM, and a CLI for checking and running source files. The current implementation is a useful compiler foundation, but the language specification and runtime contract are not frozen.

The labels below are development milestones, not promises of a release date. Features must not be marked complete until implementation, tests, documentation, and conformance coverage agree.

## Completed foundation

- [x] Confirm the Apolix name, repository, Apache-2.0 license, and Rust implementation.
- [x] Define beginner-first learning principles and language quality gates.
- [x] Record the original core-syntax proposal and separate 0.2 AST/parser APIs.
- [x] Add compact Dot Syntax parsing for `.l`, `.v`, `.c`/`.e`, `.r`, and `.w`.
- [x] Implement initial semantic checks for scopes, mutability, inference, operators, calls, and returns.
- [x] Implement lexer tokens, source spans, diagnostics, and unit tests.
- [x] Implement initial typed IR lowering and structural validation.
- [x] Implement bytecode lowering, structural verification, CFG reachability, and SSA register-dominance checks.
- [x] Implement bounded APXB 0.1/0.2 encoding and decoding, checksum validation, and file helpers.
- [x] Implement the bytecode VM with function calls, recursion, checked arithmetic, output, and runtime diagnostics.
- [x] Implement source-to-bytecode execution with `apolix run` and source checking with `apolix check`.
- [x] Add end-to-end tests for the currently supported syntax and execution paths.
- [x] Add CLI source snippets/carets and tolerate a closed output pipe.
- [x] Document the proposed hybrid tracing-GC and deterministic-resource-cleanup direction.
- [x] Record the initial Apolix Web DSL proposal (design only).

## Stage 1 — Specification and core-language freeze

**Goal:** Make every implemented language feature precise and predictable before expanding syntax.

- [ ] Reconcile the language specification, syntax notes, type-system document, runtime semantics, bytecode specification, README, and actual implementation status.
- [x] Define the formal lexical grammar and parser grammar for Full Syntax and Dot Syntax ([Formal Grammar 0.2](FORMAL_GRAMMAR.md)).
- [x] Decide which syntax forms are supported provisional, compatibility-only/deprecated for new code, or proposed/experimental ([Syntax Status and Compatibility Policy](SYNTAX_STATUS.md)).
- [ ] Specify primitive types: integer, decimal, boolean, text, byte, and unit.
- [ ] Specify integer width, overflow, division, remainder, and numeric conversions.
- [ ] Specify floating-point precision, non-finite values, and comparison behavior.
- [ ] Specify Unicode text representation, indexing, iteration, and comparison.
- [ ] Specify evaluation order, short-circuit behavior, scope, mutability, and return behavior.
- [ ] Specify source locations and a stable diagnostic format.
- [ ] Define language and bytecode version compatibility rules.
- [ ] Add golden grammar, semantic, and diagnostic conformance tests.
- [ ] Publish a compatibility policy before calling any release 1.0.

**Exit gate:** The specification accurately describes the implementation, and conformance tests define the behavior of every supported core construct.

## Stage 2 — Core language completeness (0.3)

**Goal:** Support the data structures and control-flow patterns needed for ordinary programs.

- [ ] Complete and test type inference for local declarations, function parameters, and return values.
- [ ] Add optional values and explicit handling of absent values.
- [ ] Add lists/arrays with indexing, iteration, and bounds checks.
- [ ] Add maps/dictionaries and sets with documented key/equality rules.
- [ ] Add tuples and user-defined record/data types.
- [ ] Add algebraic data types and exhaustive pattern matching.
- [ ] Add generics and documented constraints.
- [ ] Add a defined error-handling model (for example, typed result values and propagation).
- [ ] Add module declarations, imports, visibility, and name-conflict rules.
- [ ] Add standard input and complete the basic input/output contract.
- [ ] Expand semantic and end-to-end tests for all new constructs.

**Exit gate:** Programs can be organized into multiple modules and use common structured data without relying on undocumented behavior.

## Stage 3 — Runtime, memory, and safety (0.4)

**Goal:** Make runtime behavior reliable for longer-running applications and external resources.

- [ ] Specify managed values, references, roots, and object lifetime.
- [ ] Implement a tracing garbage collector only after the object model is specified.
- [ ] Test allocation, collection, cycles, and retained-object behavior.
- [ ] Define deterministic cleanup for files, sockets, locks, and other external resources.
- [ ] Implement scoped resource handling and cleanup on every exit path.
- [ ] Prevent use-after-free and double-release in safe language operations.
- [ ] Define panic/abort versus recoverable runtime-error behavior.
- [ ] Add memory, resource-lifecycle, stress, and failure-path tests.
- [ ] Document resource and concurrency guarantees honestly.

**Exit gate:** Memory and external-resource behavior are specified, tested, and do not depend on accidental host-language behavior.

## Stage 4 — Standard library (0.5)

**Goal:** Let users write useful programs without first assembling a collection of third-party packages.

- [ ] Establish standard-library API, naming, error, and compatibility conventions.
- [ ] Core utilities: conversions, assertions, ranges, and common helpers.
- [ ] Text and Unicode utilities.
- [ ] Collections and sorting/searching utilities.
- [ ] Math and numeric utilities.
- [ ] JSON parsing and serialization.
- [ ] Date, time, duration, and time-zone support.
- [ ] Filesystem and path APIs with explicit error handling.
- [ ] Environment variables and process arguments.
- [ ] HTTP client and URL utilities.
- [ ] Networking APIs with safe resource cleanup.
- [ ] Document platform-specific behavior and supported targets.
- [ ] Test standard-library APIs with unit and integration tests.

**Exit gate:** The standard library is documented, tested, versioned, and sufficient for common command-line and file/data-processing applications.

## Stage 5 — Project and developer tooling (0.6)

**Goal:** Make Apolix projects easy to create, build, test, maintain, and distribute.

- [ ] Specify `apolix.toml` project manifest and validation rules.
- [ ] Add `apolix new` project scaffolding.
- [ ] Add `apolix build` with reproducible build behavior.
- [ ] Add `apolix test` and a documented test-discovery convention.
- [ ] Add package/dependency management, version constraints, and a lockfile.
- [ ] Define package source and integrity/security policy before remote installation.
- [ ] Add `apolix fmt` with stable formatting rules.
- [ ] Add useful linting and warning controls.
- [ ] Improve stack traces, error context, and debugging information.
- [ ] Add debugger support or a documented initial debugging workflow.
- [ ] Add generated API documentation.
- [ ] Add Language Server Protocol support and a VS Code extension.
- [ ] Add beginner tutorials and complete example projects.

**Exit gate:** A new user can create a project, add dependencies safely, format, test, build, and understand errors using documented tools.

## Stage 6 — Native backend and platform support (0.8)

**Goal:** Offer native executables without changing language semantics.

- [x] Define the shared backend conformance contract against the VM ([Native Backend Conformance Contract](NATIVE_BACKEND_CONFORMANCE.md)).
- [ ] Evaluate and integrate LLVM behind the existing typed IR.
- [ ] Generate native executables for the first supported target.
- [ ] Specify target triples, ABI, linking, and runtime distribution.
- [ ] Run the same conformance suite against VM and native backends.
- [ ] Add Windows, Linux, and macOS CI as supported targets are validated.
- [ ] Benchmark representative programs and publish reproducible results.

**Exit gate:** Native output matches VM behavior on the conformance suite and supported platforms have repeatable builds.

## Stage 7 — 1.0.0 release readiness

**Goal:** Release a stable, documented, supportable language.

- [ ] Freeze the 1.0 language and standard-library specifications.
- [ ] Define semantic-versioning and deprecation policies.
- [ ] Complete security, correctness, and dependency reviews.
- [ ] Complete documentation, tutorials, migration notes, and examples.
- [ ] Verify clean installation and reproducible builds on every supported target.
- [ ] Pass compiler, VM, standard-library, package, and backend conformance suites.
- [ ] Test malformed source, malformed bytecode, resource limits, and runtime failure paths.
- [ ] Publish release artifacts, checksums, and release notes.
- [ ] Approve the 1.0 release only when all required gates pass.

## Future profiles — not required for the first 1.0

These are valuable extensions, but they must not delay a coherent and dependable general-purpose 1.0 unless the project explicitly chooses them as release requirements.

### Apolix Web
- [ ] Design and implement a Web AST and grammar.
- [ ] Generate valid static HTML and CSS.
- [ ] Add browser events and a safe browser runtime.
- [ ] Validate responsive layout and accessibility.
- [ ] Provide browser tooling and examples.

### Other possible extensions
- [ ] Async/await and structured concurrency.
- [ ] Multithreading and a defined concurrency-safety model.
- [ ] Foreign-function interface (FFI).
- [ ] Database drivers and additional application frameworks.
- [ ] GUI and desktop application tooling.
- [ ] Scientific-computing and systems-programming libraries.

## Project quality gates

No feature is complete merely because its parser accepts the syntax. Each feature should include, as applicable:

1. A written specification and explicit error behavior.
2. Implementation across the required compiler/runtime layers.
3. Positive, negative, boundary, and regression tests.
4. End-to-end examples that users can run.
5. Updated documentation and compatibility notes.
6. Passing formatting, tests, linting, and supported-platform CI.

ALS 1.0 is a design baseline, not a stable compiler release. Apolix 1.0.0 is reserved for the release gates above.
