---
cairn: tasks
change: two-level-tests
---

# Tasks

- [ ] Owner ruling on Q1 of the proposal.
- [x] Delete zero_bytes_is_answered_empty (covered by a_coroutine_is_answered_by_the_host).
- [ ] Move readme_shows_the_hello_example as ruled in Q1; delete tests/readme.rs.
- [x] Keep the 4 I tests of tests/random.rs.
- [x] The doc example of src/lib.rs imports `app`, and tests/random.rs imports `async_io::block_on` (crate-004).
- [x] Ruling 11: write the io-free catalogue behaviours assigned to this crate against its real module (table below); io-free deletes its own once these are green.
- [x] Gate: `cargo fmt --check`, `cargo clippy --all-targets` default and all features with `-D warnings`, `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before (lib 0, random 5, readme 1) and after (lib 0, random 10, readme 1).
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q1 is ruled and carried out.

## Moves from io-free (ruling 11)

io-free's catalogue tests ran on modules written by the test; each behaviour below now runs on `RandomHost` in tests/random.rs, io-free relocked on its pushed revision 219b3ac (`with_buffers`).

| From (io-free) | To (io-random-std tests/random.rs) |
| --- | --- |
| app_async.rs an_async_catalogue_line_follows_its_cfg | asynchronous::gated::an_async_catalogue_line_follows_its_cfg |
| run_traits.rs a_library_command_runs_on_a_blocking_catalogue | a_library_command_runs_on_a_blocking_catalogue |
| run_traits.rs a_library_command_runs_on_an_async_catalogue | asynchronous::a_library_command_runs_on_an_async_catalogue |
| run_traits.rs a_command_runs_as_the_runner_would_run_it | a_command_runs_as_the_runner_would_run_it |
| run_traits.rs a_library_command_runs_over_borrowed_buffers | a_library_command_runs_over_borrowed_buffers |
| run_traits.rs a_library_command_runs_async_over_borrowed_buffers | asynchronous::a_library_command_runs_async_over_borrowed_buffers |
