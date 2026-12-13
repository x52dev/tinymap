//! Maps with inline storage for `no_std` applications.
//!
//! - [`ArrayMap<K, V, N>`](crate::array_map::ArrayMap) needs no allocator. It stores up to
//!   `N` entries inline, with a maximum of 65,535. If a new entry does not fit, `try_insert`
//!   returns the key and value.
//! - [`TinyMap<K, V, N>`] requires the `alloc` feature. `TinyMap::new()` starts with an
//!   `ArrayMap`. Inserting a new key when the map is full moves all entries to a
//!   `hashbrown::HashMap`.
//!
//! [`TinyMap<K, V, N>`]: https://docs.rs/tinymap/latest/tinymap/tiny_map/enum.TinyMap.html
//!
//! Both maps use an unbalanced binary tree for inline storage. Inserting keys in sorted order
//! can make lookup time linear in the number of entries.
//!
//! This crate forbids unsafe code.
//!
//! # Example
//!
//! ```rust
//! use tinymap::ArrayMap;
//!
//! let mut map = ArrayMap::<_, _, 1>::new();
//! map.insert("red", 1);
//!
//! assert_eq!(map.try_insert("red", 2), Ok(Some(1)));
//! assert_eq!(map.try_insert("blue", 3), Err(("blue", 3)));
//! assert_eq!(map.get(&"red"), Some(&2));
//! ```

#![forbid(unsafe_code)]
#![allow(clippy::redundant_pattern_matching)] // I'm trying to reduce the amount of LLVM IR output
#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod array_map;
#[cfg(feature = "alloc")]
pub mod tiny_map;

pub use array_map::ArrayMap;
#[cfg(feature = "alloc")]
pub use tiny_map::TinyMap;
