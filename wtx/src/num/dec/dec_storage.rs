use crate::num::{Integer, TryingNum, WideningNum, WrappingNum};

/// Underlying number primitive used as storage.
pub trait DecStorage:
  Integer + WideningNum<Larger: TryingNum + TryInto<Self> + WrappingNum>
{
}
