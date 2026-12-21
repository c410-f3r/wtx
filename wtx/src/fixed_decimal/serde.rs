//! Different serialization and deserialization formats

pub use mantissa::{deserialize as deserialize_mantissa, serialize as serialize_mantissa};
pub use number::{deserialize as deserialize_number, serialize as serialize_number};
pub use str::{deserialize as deserialize_str, serialize as serialize_str};

mod mantissa;
mod number;
mod str;
