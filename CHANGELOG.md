# Changelog

## Unreleased

- Fix a panic when reusing an `ArrayMap` after a full or partial drain.
- Prevent length overflow by limiting inline storage to 65,535 entries.
- Add `TinyMap::contains_key` to check whether a key is present.
- Support `for` loops over shared and mutable references to `ArrayMap` and `TinyMap`.
- Make `ArrayMap::len` run in constant time.
- Avoid repeated allocations when `TinyMap` moves entries to the heap.
- Document when `TinyMap` moves entries to the heap and include its API on docs.rs.
- Run doctests on stable Rust and the minimum supported Rust version in CI.
- Move map and iterator tests into unit test modules alongside their implementations.

## 0.5.0

- Update `hashbrown` dependency to `0.17`.
- Minimum supported Rust version (MSRV) is now 1.85.

## 0.4.0

- Make it work on stable.
