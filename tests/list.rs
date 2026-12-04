use expressive_rust::{List, StrExt};

#[test]
fn fluent_text_processing() {
    let words = "The fox the DOG"
        .words()
        .map(|word| word.to_lowercase())
        .uniq()
        .sort();
    assert_eq!(words.into_vec(), vec!["dog", "fox", "the"]);
}

#[test]
fn reuses_storage_for_consuming_transformations() {
    let list = List::from([3, 1, 2, 3]);
    let ptr = list.as_slice().as_ptr();
    let result = list.sort().reverse().uniq().filter(|n| n > 1);
    assert_eq!(result.as_slice(), &[3, 2]);
    assert_eq!(result.as_slice().as_ptr(), ptr);
}

#[test]
fn clone_preserves_original() {
    let original = List::from([3, 1, 2]);
    let sorted = original.clone().sort();
    assert_eq!(original.as_slice(), &[3, 1, 2]);
    assert_eq!(sorted.as_slice(), &[1, 2, 3]);
}

#[test]
fn uniq_preserves_order_without_clone() {
    #[derive(Debug, PartialEq, Eq, Hash)]
    struct Item(u32);
    let list = List::from([Item(2), Item(1), Item(2)]).uniq();
    assert_eq!(list.into_vec(), vec![Item(2), Item(1)]);
}

#[test]
fn sequence_operations() {
    let list = List::from([1, 2, 3, 4])
        .reject(|n| n == 2)
        .drop(1)
        .take(1)
        .append(5)
        .map(|n| n.to_string());
    assert_eq!(list.into_vec(), vec!["3", "5"]);
    assert!(List::from([1]).drop(usize::MAX).is_empty());
    assert!(List::<u32>::new().uniq().is_empty());
}

#[test]
fn nested_collections() {
    assert_eq!(
        List::from([List::from([1, 2]), List::from([3])]).flatten().into_vec(),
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
    assert_eq!(list.count(), 3);
    assert_eq!((&list).into_iter().copied().sum::<i32>(), 6);
    assert_eq!(list.into_iter().sum::<i32>(), 6);
}

#[test]
fn predicates_compare_in_both_directions() {
    let result = List::from([0, 1, 2, 3, 4])
        .filter(|n| n > 1 && 4 >= n)
        .reject(|n| 3 == n);
    assert_eq!(result.into_vec(), vec![2, 4]);
}

#[test]
fn predicates_support_strings_and_existing_functions() {
    fn long_enough(s: &str) -> bool {
        s.len() > 2
    }
    let result = "a fox dog".words()
        .filter(|s| s != "dog" && "a" != s)
        .filter(|s| long_enough(&s));
    assert_eq!(result.into_vec(), vec!["fox"]);
}

#[test]
fn predicates_do_not_require_clone() {
    #[derive(Debug, PartialEq, PartialOrd)]
    struct Item(i32);
    let result = List::from([Item(1), Item(2)])
        .filter(|item| item > Item(1));
    assert_eq!(result.into_vec(), vec![Item(2)]);
}

#[test]
fn floating_point_comparisons_preserve_nan_semantics() {
    let result = List::from([f64::NAN, 1.0, 2.0])
        .filter(|n| 0.0 < n && n <= 1.0);
    assert_eq!(result.into_vec(), vec![1.0]);
}

#[test]
fn predicates_can_access_the_original_reference() {
    fn positive(n: &i32) -> bool {
        *n > 0
    }
    let result = List::from([-1, 1, 2])
        .filter(|n| positive(n.as_ref()))
        .filter(|n| positive(&n));
    assert_eq!(result.into_vec(), vec![1, 2]);
}
