use tinymap::ArrayMap;

#[test]
fn zero_capacity_rejects_the_first_entry() {
    let mut map = ArrayMap::<_, _, 0>::new();

    assert_eq!(map.try_insert(1, 10), Err((1, 10)));
    assert!(map.is_empty());
}

#[test]
fn full_map_allows_replacement_and_slot_reuse() {
    let mut map = ArrayMap::<_, _, 2>::new();
    map.extend([(1, 10), (2, 20)]);

    assert_eq!(map.try_insert(1, 11), Ok(Some(10)));
    assert_eq!(map.try_insert(3, 30), Err((3, 30)));
    assert_eq!(map.remove(&1), Some(11));
    assert_eq!(map.try_insert(3, 30), Ok(None));
    assert_eq!(map.get(&2), Some(&20));
}

#[test]
fn oversized_array_respects_the_backing_length_limit() {
    const LIMIT: usize = u16::MAX as usize;
    type Map = ArrayMap<usize, (), { LIMIT + 1 }>;

    // Insert midpoints first to keep the tree balanced.
    fn fill(map: &mut Map, start: usize, end: usize) {
        if start == end {
            return;
        }

        let mid = start + (end - start) / 2;
        map.insert(mid, ());
        fill(map, start, mid);
        fill(map, mid + 1, end);
    }

    // The inline array alone exceeds the default test thread stack size.
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let mut map = Map::new();
            fill(&mut map, 0, LIMIT);

            assert_eq!(map.try_insert(LIMIT, ()), Err((LIMIT, ())));
            assert_eq!(map.len(), LIMIT);
            assert_eq!(map.remove(&0), Some(()));
            assert_eq!(map.try_insert(LIMIT, ()), Ok(None));
            assert!(map.contains_key(&LIMIT));

            #[cfg(feature = "alloc")]
            {
                let mut map = tinymap::TinyMap::Stack(map);
                map.insert(0, ());

                assert!(matches!(map, tinymap::TinyMap::Heap(_)));
                assert_eq!(map.len(), LIMIT + 1);
                assert!(map.contains_key(&0));
                assert!(map.contains_key(&LIMIT));
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
