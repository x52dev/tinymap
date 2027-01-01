# Changelog

## Unreleased

## 0.5.2

- No significant changes since `0.5.1`.

## 0.5.1

- Add `TinyMap::contains_key()` method.
- Implement `IntoIterator` for `&ArrayMap`, `&TinyMap`, `&mut ArrayMap`, and `&mut TinyMap`.
- The `ArrayMap::len()` method now runs in constant time.
- Avoid extra allocations after `TinyMap` moves entries to the heap.
- Prevent panic when reusing an `ArrayMap` after a full or partial drain.
- Prevent length overflow by limiting inline storage to 2^16 entries.

## 0.5.0

- Update `hashbrown` dependency to `0.17`.
- Minimum supported Rust version (MSRV) is now 1.85.

## 0.4.0

- Make it work on stable.
