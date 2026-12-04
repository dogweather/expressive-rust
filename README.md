# Expressive Rust

An experiment in eager, owned collection APIs, inspired by Elixir's standard library.

Doing my best to optimize for the reader at the API boundary. And then optimize for the machine behind it.

## Installation

Once version 0.1.0 is published to crates.io:

```sh
cargo add expressive-rust
```

```rust
use expressive_rust::List;

let result = List::from([3, 1, 2, 3])
    .filter(|n| n > 1)
    .uniq()
    .sort();

assert_eq!(result.into_vec(), vec![2, 3]);
```

This is an early experimental API and may change in future 0.x releases.

### Before

```rust
let mut numbers: Vec<_> = input
    .into_iter()
    .flatten()
    .skip(2)
    .collect();

numbers.sort();
numbers.dedup();

let result: Vec<_> = numbers
    .into_iter()
    .filter(|&n| n > 0)
    .take(5)
    .collect::<Vec<_>>()
    .into_iter()
    .rev()
    .map(|n| n * n)
    .collect();
```

### After

```rust
let result = input
    .compact()
    .drop(2)
    .sort()
    .uniq()
    .filter(|n| n > 0)
    .take(5)
    .reverse()
    .map(|n| n * n);
```


There are many interesting improvements here. Note, for example, that changing the order of function calls is trivial with Expressive-Rust. But in the standard library, it would require real refactoring if you cross those boundaries.


I also clean up the lack of full comparison support in standard Rust: `.filter(|&n| n > 0)` or `.filter(|n| *n > 0)` becomes `.filter(|n| n > 0)`. (The lack of symmetric equality and inequality support has really bugged me, so it's a chance for me to fix it.)

## Initial API

| Method | Behavior |
| --- | --- |
| count / is_empty | Observe the collection without consuming it |
| map | Transform owned elements, possibly changing type |
| filter / reject | Retain or discard matching elements in place |
| sort / reverse | Reorder the sequence |
| uniq | Preserve first occurrences without cloning elements |
| take / drop | Keep or discard a prefix |
| append | Add an element |
| flatten | Flatten one level of nested Lists |
| compact | Remove None and unwrap Some |
| words (StrExt) | Split text into owned strings |

`take` and `drop` currently accept nonnegative counts only. `flatten` removes one typed nesting level. `append` adds one element, and `compact` unwraps optional elements; neither has a direct same-named Elixir equivalent. `words()` corresponds to whitespace splitting (`String.split/1`), but avoids colliding with Rust's inherent `str::split` method. Rust interoperability methods retain their conventional names.

Sorting preserves the vector allocation but may use scratch space.
`uniq` uses a temporary hash set of references and a keep mask.
Map may allocate a new vector.


## Design

Elixir's [Enum](https://elixir.hexdocs.pm/1.20.5/Enum.html), [List](https://elixir.hexdocs.pm/1.20.5/List.html), and [String](https://elixir.hexdocs.pm/1.20.5/String.html) are the preferred API design references. Reuse their vocabulary and semantics where appropriate, while adapting to Rust's type system.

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
let sorted = numbers.sort();
assert_eq!(sorted.as_slice(), &[1, 2, 3]);
```

Internally, sorting mutates the existing vector and returns it. The original
binding has been moved. This is consuming value transformation, not implicit
copying or persistent immutability. Elements can still contain shared state.

## Value-style predicates

```rust
use expressive_rust::List;

let numbers = List::from([1, 2, 3, 4])
    .filter(|n| n > 1)
    .reject(|n| 3 == n);
assert_eq!(numbers.into_vec(), vec![2, 4]);
```

Predicates receive a lightweight borrowed `Value<T>` instead of a raw reference.
Comparison operators delegate to the underlying type. Reciprocal comparisons
are provided for primitive numbers, booleans, characters and common string types.
Method calls work through Deref; use `value.as_ref()` or `&value` to adapt existing
functions that expect references. Neither the collection nor its elements change
type, and no element needs to implement Clone. Arbitrary user-defined types
support wrapper-left comparisons when their underlying comparison traits allow
them; reverse comparisons need a concrete implementation. Arithmetic and
wrapper-to-wrapper comparisons are outside this initial experiment.

## License

MIT. See [LICENSE](LICENSE).
