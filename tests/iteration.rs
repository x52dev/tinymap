use tinymap::ArrayMap;

#[test]
fn iterate_over_borrowed_array_map_with_a_vacant_slot() {
    let mut map = ArrayMap::<_, _, 3>::new();
    map.extend([(1, 10), (2, 20), (3, 30)]);
    map.remove(&2);

    for (key, value) in &mut map {
        *value += key;
    }

    let mut entries = Vec::new();
    for (&key, &value) in &map {
        entries.push((key, value));
    }

    entries.sort_unstable();
    assert_eq!(entries, [(1, 11), (3, 33)]);
    assert_eq!(map.len(), 2);
}

#[cfg(feature = "alloc")]
#[test]
fn iterate_over_borrowed_tiny_map_before_and_after_spill() {
    let mut map = tinymap::TinyMap::<_, _, 1>::new();

    for (key, expected_total) in [(1, 1), (2, 4)] {
        map.insert(key, 0);

        for (key, value) in &mut map {
            *value += key;
        }

        let mut total = 0;
        for (_, value) in &map {
            total += value;
        }

        assert_eq!(total, expected_total);
    }
}
