//! FixedDecimal

#![no_main]

use wtx::fixed_decimal::Id64_9;

// FIXME(STABLE): Add other arithmetic operations with constant traits
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
  let Some(instance_bytes) = data.get(..8) else {
    return;
  };
  let Ok(num) = Id64_9::try_from(instance_bytes) else {
    return;
  };

  assert_eq!(Id64_9::try_from(num.nstr().as_bytes()).unwrap(), num);
  assert_eq!(num.trunc().add(num.fraction()).unwrap(), num);

  assert_eq!(num.add(Id64_9::ZERO).unwrap(), num);
  assert!(num.div(Id64_9::ZERO).is_err());
  assert_eq!(num.sub(Id64_9::ZERO).unwrap(), num);
  assert_eq!(num.mul(Id64_9::ZERO).unwrap(), Id64_9::ZERO);
});
