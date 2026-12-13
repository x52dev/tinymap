#![cfg(feature = "alloc")]

use tinymap::TinyMap;

#[test]
fn spill_preserves_replacements_and_the_new_entry() {
    let mut map = TinyMap::<_, _, 7>::new();
    map.extend((0..7).map(|key| (key, key)));

    assert_eq!(map.insert(3, 30), Some(3));
    assert!(matches!(map, TinyMap::Stack(_)));

    assert_eq!(map.insert(7, 70), None);
    assert!(matches!(map, TinyMap::Heap(_)));
    assert_eq!(map.len(), 8);
    assert_eq!(map.get(&3), Some(&30));
    assert_eq!(map.get(&7), Some(&70));
}

#[test]
fn zero_capacity_spills_on_first_insert() {
    let mut map = TinyMap::<_, _, 0>::new();
    assert_eq!(map.insert(1, 10), None);
    assert!(matches!(map, TinyMap::Heap(_)));
    assert_eq!(map.get(&1), Some(&10));
}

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
