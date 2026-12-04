use expressive_rust::{List, StrExt};

#[test]
fn fluent_text_processing() {
    let words = "The fox the DOG"
        .words()
        .map(|word| word.to_lowercase())
        .unique()
        .sorted();
    assert_eq!(words.into_vec(), vec!["dog", "fox", "the"]);
}

#[test]
fn reuses_storage_for_consuming_transformations() {
    let list = List::from([3, 1, 2, 3]);
    let ptr = list.as_slice().as_ptr();
    let result = list.sorted().reversed().unique().filter(|n| *n > 1);
    assert_eq!(result.as_slice(), &[3, 2]);
    assert_eq!(result.as_slice().as_ptr(), ptr);
}

#[test]
fn clone_preserves_original() {
    let original = List::from([3, 1, 2]);
    let sorted = original.clone().sorted();
    assert_eq!(original.as_slice(), &[3, 1, 2]);
    assert_eq!(sorted.as_slice(), &[1, 2, 3]);
}

#[test]
fn unique_preserves_order_without_clone() {
    #[derive(Debug, PartialEq, Eq, Hash)]
    struct Item(u32);
    let list = List::from([Item(2), Item(1), Item(2)]).unique();
    assert_eq!(list.into_vec(), vec![Item(2), Item(1)]);
}

#[test]
fn sequence_operations() {
    let list = List::from([1, 2, 3, 4])
        .reject(|n| *n == 2)
        .drop_first(1)
        .take(1)
        .appended(5)
        .map(|n| n.to_string());
    assert_eq!(list.into_vec(), vec!["3", "5"]);
    assert!(List::from([1]).drop_first(usize::MAX).is_empty());
    assert!(List::<u32>::new().unique().is_empty());
}

#[test]
fn nested_collections() {
    assert_eq!(
        List::from([List::from([1, 2]), List::from([3])]).flattened().into_vec(),
        vec![1, 2, 3]
    );
    assert_eq!(
        List::from([Some(1), None, Some(2)]).compact().into_vec(),
        vec![1, 2]
    );
}

#[test]
fn standard_interoperability() {
    let list: List<_> = (1..4).collect();
    assert_eq!((&list).into_iter().copied().sum::<i32>(), 6);
    assert_eq!(list.into_iter().sum::<i32>(), 6);
}
