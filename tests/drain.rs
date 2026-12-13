use std::rc::Rc;

use tinymap::ArrayMap;

#[test]
fn drain_skips_vacant_slots_and_allows_reuse() {
    let mut map = [(2, 20), (1, 10), (3, 30)]
        .iter()
        .copied()
        .collect::<ArrayMap<_, _, 3>>();
    map.remove(&1);

    let mut entries = map.drain().collect::<Vec<_>>();
    entries.sort_unstable();

    assert_eq!(entries, [(2, 20), (3, 30)]);
    assert_eq!(map.len(), 0);
    assert!(map.is_empty());
    assert_eq!(map.get(&2), None);

    map.insert(4, 40);
    assert_eq!(map.get(&4), Some(&40));
}

#[test]
fn dropping_a_partial_drain_releases_remaining_entries() {
    let value = Rc::new(());
    let mut map = ArrayMap::<_, _, 3>::new();
    for key in 0..3 {
        map.insert(key, Rc::clone(&value));
    }

    {
        let mut drain = map.drain();
        assert!(drain.next_back().is_some());
        assert!(drain.next().is_some());
    }

    assert_eq!(Rc::strong_count(&value), 1);
    assert!(map.is_empty());

    map.insert(1, Rc::clone(&value));
    assert!(map.contains_key(&1));
}
