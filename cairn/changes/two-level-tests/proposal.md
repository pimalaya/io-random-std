---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations, the OS included. This proposal is the inventory; it changes no code.

io-random-std is a host over the OS's secure source (`getrandom::fill`). Every test of tests/random.rs runs the crate's module in an `app!` or `app_async!` catalogue and draws real bytes: integration on the OS, kept, one of them a duplicate. Only the README check moves.

## Summary

Pure unit tests in src/: 0.

Classified: 6 tests, all in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 1 | random.rs 1 |
| U, unit | 1 | readme.rs 1 |
| H, F, C, O, P, G | 0 | |
| I, integration (the OS source) | 4 | random.rs 4 |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 0, random 5, readme 1. After: lib 1, random 4, readme gone.

## Tables

### tests/random.rs (the OS)

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| the_count_asked_is_the_count_given | I | Real draws of 1 to 65,537 bytes through the catalogue. | keep |
| two_draws_differ | I | Two real draws differ and are not all zero. | keep |
| zero_bytes_is_answered_empty | D | a_coroutine_is_answered_by_the_host draws 0 bytes through the same module and asserts an empty answer. | delete |
| a_coroutine_is_answered_by_the_host | I | One coroutine asking three draws, 0 bytes included, on `app!`. | keep |
| asynchronous::an_async_coroutine_is_answered_by_the_host | I | The same module on `app_async!` (`ServeAsync`). | keep |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module; question Q1 |

## Test-only code

Production code: none. No `#[cfg(test)]` item, no test-only constructor or constant in src/lib.rs.

Fakes in tests/: none. The catalogues of tests/random.rs (lines 11-13 and 63-84) name the crate's own module.

## Integration gaps

None fillable: a failing OS source (`RandomError::Failed`, no weaker source tried) cannot be provoked on a real machine without a test seam, which tests-002 bars. The mapping itself is `RandomError::failed`, unit tested in io-random.

## Questions for the owner

- Q1 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
