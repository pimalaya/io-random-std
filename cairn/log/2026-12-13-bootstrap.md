---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free-hosts' random module (io-free-hosts 94a82b2, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`, `io-<id>-std` being the blocking one and the base of the others. This is the random domain's std host, answering io-random; it serves `app_async!` catalogues as well, as the old module did.

The host came over unchanged in behaviour. What changed is the shape around it:

- paths: `io_free_hosts::random` (a module of its own, under no `std` submodule, needing no runtime) became the crate root, `io_random_std`, exporting `Module<'a>` and `Slot`; the request is io-random's (`io_random::*` for `io_free::random::*`);
- `Slot` names io-random's `RandomSlot`, where it named `io_free::slot::Random`;
- `RandomHost` keeps its name, with no `Std` suffix, as before;
- no cargo feature: the `random` feature of io-free-hosts is the crate itself.

io-free-hosts' tests/random.rs came over (5 tests, the asynchronous one on async-io's `block_on`).

Capabilities recorded: random.
