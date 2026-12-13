use tinymap::ArrayMap;

#[test]
fn len_counts_live_entries_across_mutations() {
    let mut map = ArrayMap::<_, _, 7>::new();
    assert_eq!(map.len(), 0);

    for key in [4, 2, 6, 1, 3, 5, 7] {
        map.insert(key, key);
        assert_eq!(map.len(), map.iter().count());
    }

    assert_eq!(map.try_insert(1, 10), Ok(Some(1)));
    assert_eq!(map.try_insert(8, 8), Err((8, 8)));
    assert_eq!(map.remove(&8), None);
    assert_eq!(map.len(), 7);

    // Removing the root moves a subtree without adding a new entry.
    assert_eq!(map.remove_entry(&4), Some((4, 4)));
    assert_eq!(map.len(), 6);
    for key in [1, 2, 3, 5, 6, 7] {
        assert!(map.contains_key(&key));
    }

    let mut copy = map.clone();
    assert_eq!(copy.len(), 6);
    copy.insert(8, 8);
    assert_eq!(copy.len(), 7);
    assert_eq!(map.len(), 6);

    map.clear();
    assert_eq!(map.len(), 0);
    map.insert(1, 1);
    assert_eq!(map.len(), 1);

    drop(copy.drain());
    assert_eq!(copy.len(), 0);
}
