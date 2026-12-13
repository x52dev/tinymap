#![cfg(feature = "alloc")]

use tinymap::TinyMap;

#[test]
fn contains_key_before_and_after_spill() {
    let mut map = TinyMap::<_, _, 1>::new();
    assert!(!map.contains_key(&1));

    map.insert(1, 10);
    assert!(map.contains_key(&1));
    assert!(!map.contains_key(&2));

    map.insert(2, 20);
    assert!(matches!(map, TinyMap::Heap(_)));
    assert!(map.contains_key(&1));
    assert!(map.contains_key(&2));

    map.remove(&1);
    assert!(!map.contains_key(&1));
    assert!(map.contains_key(&2));
}
