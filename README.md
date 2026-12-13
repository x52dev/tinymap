# `tinymap`

<!-- oxfmt-ignore-start -->

[![crates.io](https://img.shields.io/crates/v/tinymap?label=latest)](https://crates.io/crates/tinymap)
[![Documentation](https://docs.rs/tinymap/badge.svg?version=0.5.1)](https://docs.rs/tinymap/0.5.1)
[![dependency status](https://deps.rs/crate/tinymap/0.5.1/status.svg)](https://deps.rs/crate/tinymap/0.5.1)
![MIT or Apache 2.0 licensed](https://img.shields.io/crates/l/tinymap.svg)
<br />
[![CI](https://github.com/x52dev/tinymap/actions/workflows/ci.yml/badge.svg)](https://github.com/x52dev/tinymap/actions/workflows/ci.yml)
![Version](https://img.shields.io/crates/msrv/tinymap.svg)
[![Download](https://img.shields.io/crates/d/tinymap.svg)](https://crates.io/crates/tinymap)
[![Chat on Discord](https://img.shields.io/discord/1554698838651179088?label=chat&logo=discord)](https://discord.gg/G5k9mtUFSH)

<!-- oxfmt-ignore-end -->

<!-- cargo-rdme start -->

Maps with inline storage for `no_std` applications.

- [`ArrayMap<K, V, N>`](https://docs.rs/tinymap/latest/tinymap/array_map/struct.ArrayMap.html) needs no allocator. It stores up to
  `N` entries inline, with a maximum of 65,535. If a new entry does not fit, `try_insert`
  returns the key and value.
- [`TinyMap<K, V, N>`] requires the `alloc` feature. `TinyMap::new()` starts with an
  `ArrayMap`. Inserting a new key when the map is full moves all entries to a
  `hashbrown::HashMap`.

[`TinyMap<K, V, N>`]: https://docs.rs/tinymap/latest/tinymap/tiny_map/enum.TinyMap.html

Both maps use an unbalanced binary tree for inline storage. Inserting keys in sorted order
can make lookup time linear in the number of entries.

This crate forbids unsafe code.

## Example

```rust
use tinymap::ArrayMap;

let mut map = ArrayMap::<_, _, 1>::new();
map.insert("red", 1);

assert_eq!(map.try_insert("red", 2), Ok(Some(1)));
assert_eq!(map.try_insert("blue", 3), Err(("blue", 3)));
assert_eq!(map.get(&"red"), Some(&2));
```

<!-- cargo-rdme end -->

## License

This crate is dual-licensed under the Apache 2.0 License and the MIT license. Either can be used at your option.
