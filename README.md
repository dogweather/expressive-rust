# Expressive Rust

An experiment in eager, owned collection APIs, inspired by Ruby's Enumerable.

**Optimize for the reader at the API boundary. Optimize for the machine behind it.**

```rust
use expressive_rust::StrExt;

let words = "The fox the DOG"
    .words()
    .map(|word| word.to_lowercase())
    .unique()
    .sorted();

assert_eq!(words.into_vec(), vec!["dog", "fox", "the"]);
```

## Design

- Eager, owned collections by default.
- Transformations consume their receiver and return a value.
- Reuse the underlying allocation where possible.
- Clone explicitly when the original must survive.
- Interoperate with standard collections and iterators.
- No dependencies or unsafe code.

For example, sorting looks functional at the call site:

```rust
use expressive_rust::List;

let numbers = List::from([3, 1, 2]);
let sorted = numbers.sorted();
assert_eq!(sorted.as_slice(), &[1, 2, 3]);
```

Internally, sorting mutates the existing vector and returns it. The original
binding has been moved. This is consuming value transformation, not implicit
copying or persistent immutability. Elements can still contain shared state.

## Initial API

| Method | Behavior |
| --- | --- |
| map | Transform owned elements, possibly changing type |
| filter / reject | Retain or discard matching elements in place |
| sorted / reversed | Reorder the sequence |
| unique | Preserve first occurrences without cloning elements |
| take / drop_first | Keep or discard a prefix |
| appended | Add an element |
| flattened | Flatten one level of nested Lists |
| compact | Remove None and unwrap Some |
| words (StrExt) | Split text into owned strings |

Sorting preserves the vector allocation but may use scratch space.
Unique uses a temporary hash set of references and a keep mask.
Map may allocate a new vector.

Run the experiments with `cargo test`. This API is exploratory and not
yet intended for publication.
