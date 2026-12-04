use std::cmp::Ordering;
use std::ops::Deref;

/// A borrowed element that supports value-style comparisons in predicates.
///
/// No element is cloned or moved. Use `as_ref()` to pass the original
/// reference to another function.
#[repr(transparent)]
#[derive(Debug)]
pub struct Value<'a, T: ?Sized>(&'a T);

impl<T: ?Sized> Copy for Value<'_, T> {}

impl<T: ?Sized> Clone for Value<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, T: ?Sized> Value<'a, T> {
    pub fn new(value: &'a T) -> Self {
        Self(value)
    }

    pub fn as_ref(self) -> &'a T {
        self.0
    }
}

impl<T: ?Sized> Deref for Value<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.0
    }
}

impl<T: ?Sized, U: ?Sized> PartialEq<U> for Value<'_, T>
where
    T: PartialEq<U>,
{
    fn eq(&self, other: &U) -> bool {
        self.0.eq(other)
    }
}

impl<T: ?Sized, U: ?Sized> PartialOrd<U> for Value<'_, T>
where
    T: PartialOrd<U>,
{
    fn partial_cmp(&self, other: &U) -> Option<Ordering> {
        self.0.partial_cmp(other)
    }
}

// The orphan rules prevent a blanket reverse implementation for arbitrary T.
// Generate reciprocal implementations for common concrete operand types.
macro_rules! reciprocal_comparisons {
    ($($ty:ty),* $(,)?) => {
        $(
            impl<T: ?Sized> PartialEq<Value<'_, T>> for $ty
            where
                $ty: PartialEq<T>,
            {
                fn eq(&self, other: &Value<'_, T>) -> bool {
                    self.eq(other.as_ref())
                }
            }

            impl<T: ?Sized> PartialOrd<Value<'_, T>> for $ty
            where
                $ty: PartialOrd<T>,
            {
                fn partial_cmp(&self, other: &Value<'_, T>) -> Option<Ordering> {
                    self.partial_cmp(other.as_ref())
                }
            }
        )*
    };
}

reciprocal_comparisons!(
    i8, i16, i32, i64, i128, isize,
    u8, u16, u32, u64, u128, usize,
    f32, f64, bool, char, String, str, &str,
);
