# tinymap

[![CI](https://github.com/x52dev/tinymap/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/x52dev/tinymap/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/tinymap)](https://crates.io/crates/tinymap)
[![docs.rs](https://docs.rs/tinymap/badge.svg)](https://docs.rs/tinymap)
[![Chat on Discord](https://img.shields.io/discord/1554698838651179088?label=chat&logo=discord)](https://discord.gg/G5k9mtUFSH)

tinymap provides two maps for `no_std` applications.

- `ArrayMap<K, V, N>` stores up to `N` entries inline (at most 65,535) and needs no allocator. Use `try_insert` to recover the key and value if a new entry does not fit.
- Enable the `alloc` feature to use `TinyMap<K, V, N>`. It starts with an `ArrayMap` by default and moves the entries to a `hashbrown::HashMap` when a new key exceeds the inline capacity.

The inline storage uses an unbalanced binary tree. Inserting sorted keys can make lookups linear in the number of entries.

This crate forbids unsafe code.

# License

This crate is dual-licensed under the Apache 2.0 License and the MIT license. Either can be used at your option.
