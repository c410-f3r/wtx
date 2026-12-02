// ****** A word is `u32` or 4 bytes *****
//
// `#[inline(always)]` made a huge positive difference in practically all places.

use crate::{
  misc::int_conv::{u16u32, u16usize},
  rng::{CryptoRng, CryptoSeedableRng, Rng},
};
use core::fmt::Debug;

#[cfg(test)]
const BLOCKS_LEN: u16 = 1;
#[cfg(not(test))]
const BLOCKS_LEN: u16 = _simd! {
  4 => { 1 },
  16 => { 4 },
  32 => { 8 },
  // At the time of this writing, 16 didn't increased performance.
  // Probably not worth it. The stack would also be a lot larger.
  64 => { 8 }
};
// 1 iteration = 2 rounds = 8 quarter rounds
const ITERATIONS: u16 = 10;
const TOTAL_WORDS: u16 = BLOCKS_LEN * WORDS_PER_BLOCK;
const WORDS_PER_BLOCK: u16 = 16;

/// `ChaCha` block function with 20 rounds and a nonce of 12 bytes as specified in
/// <https://datatracker.ietf.org/doc/html/rfc7539>.
///
/// This structure is `Copy` to allow usage with `AtomicCell` in concurrent scenarios.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct ChaCha20 {
  block: ParBlock,
  idx: u16,
  output: ParBlock,
}

impl ChaCha20 {
  /// New instance with a zeroed nonce
  #[inline(always)]
  pub const fn from_key(key: [u8; 32]) -> ChaCha20 {
    ChaCha20 {
      block: ParBlock::from_key_and_nonce(key, [0; 12]),
      idx: TOTAL_WORDS,
      output: ParBlock::new(),
    }
  }

  /// Creates a new instance where you are responsible for providing parameters.
  ///
  /// Ideally, `key` should have a high entropy.
  #[inline(always)]
  pub const fn new(key: [u8; 32], nonce: [u8; 12]) -> ChaCha20 {
    ChaCha20 {
      block: ParBlock::from_key_and_nonce(key, nonce),
      idx: TOTAL_WORDS,
      output: ParBlock::new(),
    }
  }

  /// Next iteration value
  #[inline]
  pub fn next_value(&mut self) -> u32 {
    if self.idx >= TOTAL_WORDS {
      block_function::<true>(&self.block, &mut self.output);
      self.idx = 0;
      self.block.increment_counter();
    }
    let idx = usize::from(self.idx);
    #[expect(clippy::arithmetic_side_effects, reason = "false-positive")]
    let block_idx = idx % usize::from(BLOCKS_LEN);
    #[expect(clippy::arithmetic_side_effects, reason = "false-positive")]
    let word_idx = idx / usize::from(BLOCKS_LEN);
    let rslt = self
      .output
      .0
      .get(word_idx)
      .and_then(|elem| elem.0.get(block_idx))
      .copied()
      .unwrap_or_default();
    self.idx = self.idx.wrapping_add(1);
    rslt
  }
}

impl CryptoRng for ChaCha20 {}

impl Rng for ChaCha20 {
  #[inline(always)]
  fn u8_4(&mut self) -> [u8; 4] {
    self.next_value().to_le_bytes()
  }

  #[inline(always)]
  fn u8_8(&mut self) -> [u8; 8] {
    let [b0, b1, b2, b3] = self.u8_4();
    let [b4, b5, b6, b7] = self.u8_4();
    [b0, b1, b2, b3, b4, b5, b6, b7]
  }

  #[inline(always)]
  fn u8_16(&mut self) -> [u8; 16] {
    let [b0, b1, b2, b3] = self.u8_4();
    let [b4, b5, b6, b7] = self.u8_4();
    let [b8, b9, b10, b11] = self.u8_4();
    let [b12, b13, b14, b15] = self.u8_4();
    [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15]
  }

  #[inline(always)]
  fn u8_32(&mut self) -> [u8; 32] {
    let [b0, b1, b2, b3] = self.u8_4();
    let [b4, b5, b6, b7] = self.u8_4();
    let [b8, b9, b10, b11] = self.u8_4();
    let [b12, b13, b14, b15] = self.u8_4();
    let [b16, b17, b18, b19] = self.u8_4();
    let [b20, b21, b22, b23] = self.u8_4();
    let [b24, b25, b26, b27] = self.u8_4();
    let [b28, b29, b30, b31] = self.u8_4();
    [
      b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, b17, b18, b19,
      b20, b21, b22, b23, b24, b25, b26, b27, b28, b29, b30, b31,
    ]
  }
}

impl CryptoSeedableRng for ChaCha20 {
  type Seed = [u8; 32];

  #[inline(always)]
  fn from_seed(seed: Self::Seed) -> crate::Result<Self> {
    Ok(Self::from_key(seed))
  }
}

impl Debug for ChaCha20 {
  #[inline]
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("ChaCha20").finish()
  }
}

/// Parallel Block
///
/// For one block made up of single words, 4 * 16 bytes = 64 bytes = 512 bits
#[cfg_attr(test, derive(Debug))]
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct ParBlock([ParWord; u16usize(WORDS_PER_BLOCK)]);

impl ParBlock {
  #[inline(always)]
  const fn new() -> Self {
    // FIXME(STABLE): Use default implementation
    Self([ParWord([0; _]); u16usize(WORDS_PER_BLOCK)])
  }

  #[cfg(test)]
  #[inline(always)]
  fn from_words(words: [u32; u16usize(WORDS_PER_BLOCK)]) -> Self {
    let mut rslt = [ParWord::default(); _];
    for (from, to) in words.iter().zip(&mut rslt) {
      to.fill(*from);
    }
    Self(rslt)
  }

  #[inline(always)]
  const fn from_key_and_nonce(key: [u8; 32], nonce: [u8; 12]) -> Self {
    #[rustfmt::skip]
    let [
      k0, k1, k2, k3, k4, k5, k6, k7, k8, k9, k10, k11, k12, k13, k14, k15,
      k16, k17, k18, k19, k20, k21, k22, k23, k24, k25, k26, k27, k28, k29, k30, k31,
    ] = key;
    let [n0, n1, n2, n3, n4, n5, n6, n7, n8, n9, n10, n11] = nonce;
    Self([
      ParWord::from_elem(0x6170_7865),
      ParWord::from_elem(0x3320_646E),
      ParWord::from_elem(0x7962_2D32),
      ParWord::from_elem(0x6B20_6574),
      ParWord::from_elem(u32::from_le_bytes([k0, k1, k2, k3])),
      ParWord::from_elem(u32::from_le_bytes([k4, k5, k6, k7])),
      ParWord::from_elem(u32::from_le_bytes([k8, k9, k10, k11])),
      ParWord::from_elem(u32::from_le_bytes([k12, k13, k14, k15])),
      ParWord::from_elem(u32::from_le_bytes([k16, k17, k18, k19])),
      ParWord::from_elem(u32::from_le_bytes([k20, k21, k22, k23])),
      ParWord::from_elem(u32::from_le_bytes([k24, k25, k26, k27])),
      ParWord::from_elem(u32::from_le_bytes([k28, k29, k30, k31])),
      ParWord::from_array({
        // FIXME(STABLE): Use `array::from_fn`
        let mut rslt = [0; u16usize(BLOCKS_LEN)];
        let mut idx = 0;
        #[expect(clippy::indexing_slicing, reason = "lack of constant indexing")]
        while idx < BLOCKS_LEN {
          rslt[u16usize(idx)] = u16u32(idx);
          idx = idx.wrapping_add(1);
        }
        rslt
      }),
      ParWord::from_elem(u32::from_le_bytes([n0, n1, n2, n3])),
      ParWord::from_elem(u32::from_le_bytes([n4, n5, n6, n7])),
      ParWord::from_elem(u32::from_le_bytes([n8, n9, n10, n11])),
    ])
  }

  #[inline(always)]
  const fn block_counter_mut(&mut self) -> &mut ParWord {
    &mut self.0[12]
  }

  // https://datatracker.ietf.org/doc/html/rfc7539#section-2.4: ChaCha20 iteratively calls the
  // ChaCha20 block function with the same key and nonce increasing the block counter.
  //
  // Not sure why an implementation would increase the nonces here.
  #[inline(always)]
  fn increment_counter(&mut self) {
    let blocks_len = ParWord::from_elem(u16u32(BLOCKS_LEN));
    *self.block_counter_mut() = self.block_counter_mut().wrapping_add(&blocks_len);
  }

  // https://datatracker.ietf.org/doc/html/rfc7539#section-2.1
  #[inline(always)]
  fn quarter_round(&mut self, idx0: usize, idx1: usize, idx2: usize, idx3: usize) -> Option<()> {
    *self.0.get_mut(idx0)? = self.0.get(idx0)?.wrapping_add(self.0.get(idx1)?);
    *self.0.get_mut(idx3)? = self.0.get(idx3)?.xor(self.0.get(idx0)?);
    *self.0.get_mut(idx3)? = self.0.get(idx3)?.rotate_left(16);

    *self.0.get_mut(idx2)? = self.0.get(idx2)?.wrapping_add(self.0.get(idx3)?);
    *self.0.get_mut(idx1)? = self.0.get(idx1)?.xor(self.0.get(idx2)?);
    *self.0.get_mut(idx1)? = self.0.get(idx1)?.rotate_left(12);

    *self.0.get_mut(idx0)? = self.0.get(idx0)?.wrapping_add(self.0.get(idx1)?);
    *self.0.get_mut(idx3)? = self.0.get(idx3)?.xor(self.0.get(idx0)?);
    *self.0.get_mut(idx3)? = self.0.get(idx3)?.rotate_left(8);

    *self.0.get_mut(idx2)? = self.0.get(idx2)?.wrapping_add(self.0.get(idx3)?);
    *self.0.get_mut(idx1)? = self.0.get(idx1)?.xor(self.0.get(idx2)?);
    *self.0.get_mut(idx1)? = self.0.get(idx1)?.rotate_left(7);

    Some(())
  }
}

/// Parallel Word
///
/// Represents the word position of one or more blocks
#[cfg_attr(test, derive(Debug))]
#[derive(Clone, Copy, Default, Eq, Ord, PartialEq, PartialOrd)]
struct ParWord([u32; u16usize(BLOCKS_LEN)]);

impl ParWord {
  #[inline(always)]
  const fn from_array(array: [u32; u16usize(BLOCKS_LEN)]) -> Self {
    Self(array)
  }

  #[inline(always)]
  const fn from_elem(n: u32) -> Self {
    // FIXME(STABLE): Use default implementation
    let mut rslt = Self([0; _]);
    rslt.fill(n);
    rslt
  }

  #[inline(always)]
  const fn fill(&mut self, n: u32) {
    self.0 = [n; u16usize(BLOCKS_LEN)];
  }

  #[inline(always)]
  fn rotate_left(&self, n: u32) -> Self {
    let mut rslt = self.0;
    for el in &mut rslt {
      *el = el.rotate_left(n);
    }
    Self(rslt)
  }

  #[inline(always)]
  fn wrapping_add(&self, other: &Self) -> Self {
    let mut rslt = self.0;
    for (lhs, rhs) in rslt.iter_mut().zip(other.0) {
      *lhs = lhs.wrapping_add(rhs);
    }
    Self(rslt)
  }

  #[inline(always)]
  fn xor(&self, other: &Self) -> Self {
    let mut rslt = self.0;
    for (lhs, rhs) in rslt.iter_mut().zip(other.0) {
      *lhs ^= rhs;
    }
    Self(rslt)
  }
}

// https://datatracker.ietf.org/doc/html/rfc7539#section-2.3
#[inline(always)]
fn block_function<const ADD: bool>(block: &ParBlock, output: &mut ParBlock) {
  *output = *block;
  for _ in 0..ITERATIONS {
    let _ = output.quarter_round(0, 4, 8, 12);
    let _ = output.quarter_round(1, 5, 9, 13);
    let _ = output.quarter_round(2, 6, 10, 14);
    let _ = output.quarter_round(3, 7, 11, 15);
    let _ = output.quarter_round(0, 5, 10, 15);
    let _ = output.quarter_round(1, 6, 11, 12);
    let _ = output.quarter_round(2, 7, 8, 13);
    let _ = output.quarter_round(3, 4, 9, 14);
  }
  if ADD {
    for (lhs, rhs) in output.0.iter_mut().zip(&block.0) {
      *lhs = lhs.wrapping_add(rhs);
    }
  }
}

#[cfg(all(feature = "_bench", test))]
mod bench {
  use crate::rng::{ChaCha20, Rng as _};
  use core::hint::black_box;

  #[bench]
  fn cha_cha20(b: &mut test::Bencher) {
    let mut rng = ChaCha20::from_key([7; 32]);
    b.iter(|| {
      black_box({
        let mut array = [0; 1024 * 8];
        rng.shuffle_slice(&mut array);
      });
    });
  }
}

#[cfg(feature = "rand_core")]
mod rand_core {
  use crate::rng::{ChaCha20, Rng as _};

  impl rand_core::TryCryptoRng for ChaCha20 {}

  impl rand_core::TryRng for ChaCha20 {
    type Error = !;

    #[inline(always)]
    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
      Ok(u32::from_le_bytes(self.u8_4()))
    }

    #[inline(always)]
    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
      Ok(u64::from_le_bytes(self.u8_8()))
    }

    #[inline(always)]
    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
      self.fill_slice(dst);
      Ok(())
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::rng::{
    CryptoSeedableRng, Rng,
    cha_cha20::{ChaCha20, ParBlock, WORDS_PER_BLOCK, block_function},
  };

  #[test]
  fn from_crescent_seeds() {
    let mut this = ChaCha20::from_seed([
      0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0,
      0,
    ])
    .unwrap();
    assert_eq!(u32::from_le_bytes(this.u8_4()), 137206642);
  }

  #[test]
  fn from_one_seeds() {
    let mut this = ChaCha20::from_seed([
      0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
      1,
    ])
    .unwrap();
    for _ in 0..WORDS_PER_BLOCK {
      let _ = this.u8_4();
    }
    let mut results = [0u32; _];
    for elem in results.iter_mut() {
      *elem = u32::from_le_bytes(this.u8_4());
    }
    let expected = [
      0x2452eb3a, 0x9249f8ec, 0x8d829d9b, 0xddd4ceb1, 0xe8252083, 0x60818b01, 0xf38422b8,
      0x5aaa49c9, 0xbb00ca8e, 0xda3ba7b4, 0xc4b592d1, 0xfdf2732f, 0x4436274e, 0x2561b3c8,
      0xebdd4aa6, 0xa0136c00,
    ];
    assert_eq!(results, expected);
  }

  #[test]
  fn from_zero_seeds() {
    let mut this = ChaCha20::from_seed([0u8; 32]).unwrap();
    assert_eq!(
      {
        let mut array = [0; _];
        for elem in &mut array {
          *elem = u32::from_le_bytes(this.u8_4());
        }
        array
      },
      [
        0xade0b876, 0x903df1a0, 0xe56a5d40, 0x28bd8653, 0xb819d2bd, 0x1aed8da0, 0xccef36a8,
        0xc70d778b, 0x7c5941da, 0x8d485751, 0x3fe02477, 0x374ad8b8, 0xf4b8436a, 0x1ca11815,
        0x69b687c3, 0x8665eeb2
      ]
    );
    assert_eq!(
      {
        let mut array = [0; _];
        for elem in &mut array {
          *elem = u32::from_le_bytes(this.u8_4());
        }
        array
      },
      [
        0xbee7079f, 0x7a385155, 0x7c97ba98, 0x0d082d73, 0xa0290fcb, 0x6965e348, 0x3e53c612,
        0xed7aee32, 0x7621b729, 0x434ee69c, 0xb03371d5, 0xd539d874, 0x281fed31, 0x45fb0a51,
        0x1f0ae1ac, 0x6f4d794b
      ]
    );

    let mut from_crescent0 = ChaCha20::from_seed([
      0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0,
      0,
    ])
    .unwrap();
    assert_eq!(u32::from_le_bytes(from_crescent0.u8_4()), 137206642);
  }

  // https://datatracker.ietf.org/doc/html/rfc7539#section-2.3.2
  #[test]
  fn rfc_2_3_2() {
    let block = ParBlock::from_words([
      0x61707865, 0x3320646e, 0x79622d32, 0x6b206574, 0x03020100, 0x07060504, 0x0b0a0908,
      0x0f0e0d0c, 0x13121110, 0x17161514, 0x1b1a1918, 0x1f1e1d1c, 0x00000001, 0x09000000,
      0x4a000000, 0x00000000,
    ]);
    let mut output = block;
    block_function::<false>(&block, &mut output);
    assert_eq!(
      output,
      ParBlock::from_words([
        0x837778ab, 0xe238d763, 0xa67ae21e, 0x5950bb2f, 0xc4f2d0c7, 0xfc62bb2f, 0x8fa018fc,
        0x3f5ec7b7, 0x335271c2, 0xf29489f3, 0xeabda8fc, 0x82e46ebd, 0xd19c12b4, 0xb04e16de,
        0x9e83d0cb, 0x4e3c50a2,
      ])
    );
    block_function::<true>(&block, &mut output);
    assert_eq!(
      output,
      ParBlock::from_words([
        0xe4e7f110, 0x15593bd1, 0x1fdd0f50, 0xc47120a3, 0xc7f4d1c7, 0x0368c033, 0x9aaa2204,
        0x4e6cd4c3, 0x466482d2, 0x09aa9f07, 0x05d7c214, 0xa2028bd9, 0xd19c12b5, 0xb94e16de,
        0xe883d0cb, 0x4e3c50a2,
      ])
    );
  }
}
