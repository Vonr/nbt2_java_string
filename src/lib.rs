#![doc = include_str!("../README.md")]

mod cesu8;
mod char;
mod error;
mod iter;
mod owned;
mod pattern;
#[cfg(feature = "serde")]
mod serde;
mod slice;
#[cfg(feature = "small")]
mod small;
pub(crate) mod validations;

pub use char::*;
pub use error::*;
pub use iter::*;
pub use owned::*;
pub use pattern::*;
pub use slice::*;
#[cfg(feature = "small")]
pub use small::*;

#[cfg(feature = "small")]
pub use hipstr;

#[macro_export]
macro_rules! format_java {
    ($($arg:tt)*) => {
        $crate::JavaString::from(::std::format!($($arg)*))
    }
}
