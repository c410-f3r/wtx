/// Concatenates multiple slices at compile-time.
#[macro_export]
macro_rules! concat_slices {
  ($($slice:expr),* $(,)?) => {
    const {
      const LEN: usize = 0 $(+ $slice.len())*;
      $crate::collections::concat_slices::<_, LEN>(&[$($slice),*]).unwrap()
    }
  };
}

/// Concatenates multiple string slices at compile-time.
#[macro_export]
macro_rules! concat_strings {
  ($($string:expr),* $(,)?) => {
    const {
      use $crate::collections::FixedStr;
      $( let _type_hint: &str = $string; )*
      const LEN: usize = 0 $(+ $string.len())*;
      const ARRAY: FixedStr<LEN> = {
        let arrays = &[$($string.as_bytes()),*];
        let concatenated = $crate::collections::concat_slices(arrays).unwrap();
        FixedStr::from_bytes_array_opt(concatenated).unwrap()
      };
      ARRAY.as_str()
    }
  };
}

/// Implements a bunch of auxiliary methods for enums.
#[macro_export]
macro_rules! create_enum {
  (
    $(#[$container_mac:meta])*
    $v:vis enum $enum_ident:ident<$n:ty> {
      $(
        $(#[$variant_mac_fixed:meta])*
        $variant_ident_fixed:ident = ($variant_n_fixed:literal $(, $variant_str_fixed:literal)? $(| $variant_str_fixed_n:literal)*)
      ),* $(,)?
    }
  ) => {
    $(#[$container_mac])*
    $v enum $enum_ident {
      $($(#[$variant_mac_fixed])* $variant_ident_fixed,)*
    }

    #[allow(dead_code, reason = "outside may or may not use methods")]
    impl $enum_ident {
      #[inline]
      /// An array that contains all variants
      $v const fn all() -> [Self; { Self::len() }] {
        [$( $enum_ident::$variant_ident_fixed, )*]
      }

      #[inline]
      /// The total number of variants
      $v const fn len() -> usize {
        const { 0 $( + { let _: $n = $variant_n_fixed; 1 })* }
      }

      /// See [`$crate::misc::EnumVarStrings`].
      #[inline]
      $v const fn strings(&self) -> $crate::misc::EnumVarStrings<{
        #[allow(unused_mut, reason = "macro stuff")]
        let mut n;
        $({
          #[allow(unused_mut, reason = "repetition can be empty")]
          let mut local_n = 0;
          let _: $n = $variant_n_fixed;
          $({ let _ = $variant_str_fixed; local_n += 1; })?
          $({ let _ = $variant_str_fixed_n; local_n += 1; })*
          #[allow(unused_assignments, reason = "repetition can be empty")]
          { n = local_n; }
        })*
        n
      }> {
        match self {
          $(
            $enum_ident::$variant_ident_fixed => $crate::misc::EnumVarStrings {
              custom: [$($variant_str_fixed,)? $($variant_str_fixed_n,)*],
              ident: stringify!($variant_ident_fixed),
              number: stringify!($variant_n_fixed),
            },
          )*
        }
      }
    }

    #[allow(
      unused_qualifications,
      reason = "macro shouldn't control what the outside uses"
    )]
    impl core::fmt::Display for $enum_ident {
      #[inline]
      fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.strings().ident)
      }
    }

    impl From<$enum_ident> for $n {
      #[inline]
      fn from(from: $enum_ident) -> Self {
        match from {
          $($enum_ident::$variant_ident_fixed => $variant_n_fixed,)*
        }
      }
    }

    impl core::str::FromStr for $enum_ident {
      type Err = $crate::Error;

      #[inline]
      fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.try_into()
      }
   }

    impl TryFrom<$n> for $enum_ident {
      type Error = $crate::Error;

      #[inline]
      fn try_from(from: $n) -> $crate::Result<Self> {
        let rslt = match from {
          $($variant_n_fixed => Self::$variant_ident_fixed,)*
          _ => return Err($crate::Error::UnexpectedUint {
            identifier: stringify!($enum_ident).try_into().unwrap_or_default(),
            received: u16::try_from(from).unwrap_or(u16::MAX)
          }),
        };
        Ok(rslt)
      }
    }

    impl TryFrom<&str> for $enum_ident {
      type Error = $crate::Error;

      #[inline]
      fn try_from(from: &str) -> $crate::Result<Self> {
        from.as_bytes().try_into()
      }
    }

    impl TryFrom<&[u8]> for $enum_ident {
      type Error = $crate::Error;

      #[inline]
      fn try_from(from: &[u8]) -> $crate::Result<Self> {
        match from {
          $(
            from if from == const { stringify!($variant_ident_fixed).as_bytes() }
              || from == const { stringify!($variant_n_fixed).as_bytes() }
              $(|| from == const { $variant_str_fixed.as_bytes() })?
              $(|| from == const { $variant_str_fixed_n.as_bytes() })* =>
            {
              Ok(Self::$variant_ident_fixed)
            },
          )*
          _ => Err($crate::Error::UnexpectedBytes {
            length: from.len().try_into().unwrap_or(u16::MAX),
            ty: $crate::collections::ShortStrU8::new_truncated_u8(core::any::type_name::<Self>()),
          }),
        }
      }
    }
  }
}

/// Creates an untyped `Dec` from a numeric literal. In other words, the desired type
/// needs inferring, hinting or explicit declaration.
///
/// Intended for tests as it is currently impossible to ensure the correctness of the passed
/// number at compile-time.
///
/// ```rust
/// use wtx::num::dec::Id32_2;
///
/// let num: Id32_2 = wtx::dec!(-12345.6);
/// assert_eq!(num.mantissa(), -1234560);
/// assert_eq!(num.nstr(), "-12345.6");
/// ```
#[macro_export]
macro_rules! dec {
  ($num:literal) => {
    $crate::num::dec::Dec::try_from(stringify!($num)).unwrap()
  };
}

/// A version of [`dec`] that outputs `DecMantissa`.
#[macro_export]
macro_rules! dec_mantissa {
  ($num:literal) => {
    $crate::num::dec::DecMantissa::new(dec!($num))
  };
}

/// A version of [`dec`] that outputs `DecNum`.
#[macro_export]
macro_rules! dec_num {
  ($num:literal) => {
    $crate::num::dec::DecNum::new(dec!($num))
  };
}

/// A version of [`dec`] that outputs `DecStr`.
#[macro_export]
macro_rules! dec_str {
  ($num:literal) => {
    $crate::num::dec::DecStr::new(dec!($num))
  };
}

/// Creates an array string from a literal string
#[macro_export]
macro_rules! fixed_str {
  ($input:expr) => {
    const {
      use $crate::collections::FixedStr;
      const LEN: usize = $input.len();
      let _type_hint: &str = $input;
      let mut array = [0; LEN];
      array.copy_from_slice($input.as_bytes());
      FixedStr::from_array_opt(array).unwrap()
    }
  };
}

/// Decodes a sequence of adhoc hexadecimal bytes.
#[macro_export]
macro_rules! hexd {
  ($input:expr) => {
    const {
      const LEN: usize = if let [b'0', b'x' | b'X', ..] = $input {
        ($input.len() - 2) / 2
      } else {
        $input.len() / 2
      };
      let mut out = [0u8; LEN];
      if $crate::codec::hex_decode($input, &mut out).is_err() {
        panic!();
      }
      out
    }
  };
}

/// Encodes into hexadecimal a sequence of adhoc bytes.
#[macro_export]
macro_rules! hexe {
  ($input:expr) => {
    const {
      let mut out = [0u8; $input.len() * 2];
      if $crate::codec::hex_encode($input, None, &mut out).is_err() {
        panic!();
      }
      out
    }
  };
}

/// Generic documentation used in places where a method returns its associated instance.
#[macro_export]
macro_rules! must_use_itself_generic_doc {
  () => {
    "this returns the result of the operation, without modifying the original"
  };
}

macro_rules! _debug {
  ($($tt:tt)+) => {
    #[cfg(feature = "tracing")]
    tracing::debug!($($tt)+);
  };
}

macro_rules! doc_many_elems_cap_overflow {
  () => {
    "There is no capacity left to insert a set of new elements."
  };
}

macro_rules! doc_reserve_overflow {
  () => {
    "It was not possible to reserve more memory"
  };
}

macro_rules! doc_single_elem_cap_overflow {
  () => {
    "There is no capacity left to insert a new element."
  };
}

macro_rules! _internal_buffer_doc {
  () => {
    "Buffer used for internal operations."
  };
}

macro_rules! _internal_doc {
  () => {
    "Internal element not meant for public usage."
  };
}

macro_rules! _max_continuation_frames {
  () => {
    16
  };
}

macro_rules! _max_frames_mismatches {
  () => {
    2
  };
}

macro_rules! _simd {
  (
    4 => { $($_4:tt)* },
    16 => { $($_16:tt)* },
    32 => { $($_32:tt)* },
    64 => { $($_64:tt)* } $(,)?
  ) => {
    cfg_select! {
      target_feature = "avx512f" => { $($_64)* },
      target_feature = "avx2" => { $($_32)* },
      any(target_feature = "neon", target_feature = "sse2") => { $($_16)* },
      _ => { $($_4)* }
    }
  };
}

macro_rules! _trace {
  ($($tt:tt)+) => {
    #[cfg(feature = "tracing")]
    tracing::trace!($($tt)+)
  };
}

macro_rules! _trace_span {
  ($($tt:tt)+) => {
    crate::misc::span::Span::new(
      #[cfg(feature = "tracing")]
      tracing::trace_span!($($tt)+),
      #[cfg(not(feature = "tracing"))]
      ()
    )
  };
}
