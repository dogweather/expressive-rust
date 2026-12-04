//! Eager, owned collections with fluent transformations.
#![forbid(unsafe_code)]

mod list;
pub use list::List;

mod value;
pub use value::Value;

/// Convert text into an owned list of words.
pub trait StrExt {
    fn words(&self) -> List<String>;
}

impl StrExt for str {
    fn words(&self) -> List<String> {
        self.split_whitespace().map(str::to_owned).collect()
    }
}
