#[cfg(feature = "crypto-alr")]
mod alr;
pub(crate) mod global;
#[cfg(feature = "crypto-graviola")]
mod graviola;
#[cfg(feature = "crypto-ruco")]
mod ruco;

use crate::{
  codec::{
    Base64Alphabet, base64_decode, base64_decoded_len_ub, base64_encode, base64_encoded_len,
  },
  collections::{ExpansionTy, LinearStorageLen, Vector},
  crypto::{AEAD_NONCE_LEN, AEAD_TAG_LEN, CryptoError, dummy_crypto_call},
  misc::{ArithmeticError, SensitiveBytes, memset_slice_volatile, sum_slices_len},
};
use core::{marker::PhantomData, mem::DropGuard, range::Range, str};

/// Authenticated Encryption with Associated Data
pub trait Aead {
  /// Secret
  type Secret;

  /// Decrypts data in-place using the provided associated data (`aad`).
  fn decrypt_in_place_parts<'data>(
    aad: &[u8],
    data: &'data mut [u8],
    nonce: [u8; AEAD_NONCE_LEN],
    secret: &Self::Secret,
  ) -> crate::Result<&'data mut [u8]>;

  /// Encrypts plaintext content with the associated nonce.
  fn encrypt_in_place_parts(
    aad: &[u8],
    nonce: [u8; AEAD_NONCE_LEN],
    plaintext: &mut [u8],
    secret: &Self::Secret,
  ) -> crate::Result<[u8; AEAD_TAG_LEN]>;

  // ***** PROVIDED *****

  /// Decrypts a base64 encoded string, using the provided buffer for the output.
  #[inline]
  fn decrypt_base64_to_buffer<'buffer, L>(
    aad: &[u8],
    buffer: &'buffer mut Vector<L, u8>,
    data: &[u8],
    secret: &Self::Secret,
  ) -> crate::Result<(&'buffer mut [u8], Range<usize>)>
  where
    L: LinearStorageLen,
  {
    let additional = L::from_usize(base64_decoded_len_ub(data.len()))?;
    let begin = buffer.len();
    buffer.expand(ExpansionTy::Additional(additional), 0)?;
    let buffer_slice = buffer.get_mut(begin.usize()..).unwrap_or_default();
    let len = base64_decode(Base64Alphabet::UrlNoPad, data, buffer_slice)?.len();
    buffer.truncate(begin.wrapping_add(L::from_usize(len)?));
    Self::decrypt_in_place(aad, buffer.get_mut(begin.usize()..).unwrap_or_default(), secret)
  }

  /// Decrypts data in-place.
  ///
  /// `data` should contain any associated affix.
  #[inline]
  fn decrypt_in_place<'data>(
    aad: &[u8],
    data: &'data mut [u8],
    secret: &Self::Secret,
  ) -> crate::Result<(&'data mut [u8], Range<usize>)> {
    let Some((nonce, payload)) = data.split_first_chunk_mut() else {
      return Err(CryptoError::InvalidAesData.into());
    };
    let plaintext = Self::decrypt_in_place_parts(aad, payload, *nonce, secret)?;
    let begin_idx: usize = AEAD_NONCE_LEN;
    let end_idx = begin_idx.wrapping_add(plaintext.len());
    Ok((plaintext, Range { start: begin_idx, end: end_idx }))
  }

  /// Encrypts data into a dedicated buffer.
  #[inline]
  fn encrypt_to_buffer<'buffer, L>(
    aad: &[u8],
    buffer: &'buffer mut Vector<L, u8>,
    nonce: [u8; AEAD_NONCE_LEN],
    plaintext: &[u8],
    secret: &Self::Secret,
  ) -> crate::Result<&'buffer mut [u8]>
  where
    L: LinearStorageLen,
  {
    let nonce_len = L::from_usize(AEAD_NONCE_LEN)?;
    let tag_len = L::from_usize(AEAD_TAG_LEN)?;
    let begin = buffer.len();
    let _ = buffer.extend_from_copyable_slices([
      nonce.as_slice(),
      plaintext,
      [0; AEAD_TAG_LEN].as_slice(),
    ])?;
    let added_len = buffer.len().wrapping_sub(begin);
    let mut guard = DropGuard::new(buffer, |local| {
      memset_slice_volatile(local.get_mut(begin.usize()..).unwrap_or_default(), 0);
      local.truncate(begin);
    });
    let plaintext_begin = begin.wrapping_add(nonce_len);
    let plaintext_end = begin.wrapping_add(added_len).wrapping_sub(tag_len);
    let tag = Self::encrypt_in_place_parts(
      aad,
      nonce,
      guard.get_mut(plaintext_begin.usize()..plaintext_end.usize()).unwrap_or_default(),
      secret,
    )?;
    let final_buffer = DropGuard::dismiss(guard);
    if let Some(elem) = final_buffer.last_chunk_mut::<AEAD_TAG_LEN>() {
      elem.copy_from_slice(&tag);
    }
    Ok(final_buffer.get_mut(begin.usize()..).unwrap_or_default())
  }

  /// Encrypts `plaintext`, appending the base64 encoded result into `buffer`.
  //
  // Buffer allocates two areas: one for the resulting base64 and another for intermediary work.
  #[inline]
  fn encrypt_to_buffer_base64<'buffer, L>(
    aad: &[u8],
    buffer: &'buffer mut Vector<L, u8>,
    nonce: [u8; AEAD_NONCE_LEN],
    plaintext: &[u8],
    secret: &Self::Secret,
  ) -> crate::Result<&'buffer str>
  where
    L: LinearStorageLen,
  {
    let empty_tag = [0; AEAD_TAG_LEN];
    let nonce_len = L::from_usize(AEAD_NONCE_LEN)?;
    let tag_len = L::from_usize(AEAD_TAG_LEN)?;
    let begin = buffer.len();
    let parts = [nonce.as_slice(), plaintext, empty_tag.as_slice()];
    let Some(data_len) = sum_slices_len(parts) else {
      return Err(ArithmeticError::AddOverflow.into());
    };
    let base64_len = L::from_usize(base64_encoded_len(data_len, true).unwrap_or(usize::MAX))?;
    buffer.expand(ExpansionTy::Additional(base64_len), 0)?;
    let _ = buffer.extend_from_copyable_slices(parts)?;
    let added_len = buffer.len().wrapping_sub(begin);
    let mut guard = DropGuard::new(buffer, |local| {
      memset_slice_volatile(local.get_mut(begin.usize()..).unwrap_or_default(), 0);
      local.truncate(begin);
    });
    let plaintext_begin = begin.wrapping_add(base64_len).wrapping_add(nonce_len);
    let plaintext_end = begin.wrapping_add(added_len).wrapping_sub(tag_len);
    let tag = Self::encrypt_in_place_parts(
      aad,
      nonce,
      guard.get_mut(plaintext_begin.usize()..plaintext_end.usize()).unwrap_or_default(),
      secret,
    )?;
    let final_buffer = DropGuard::dismiss(guard);
    if let Some(elem) = final_buffer.last_chunk_mut::<AEAD_TAG_LEN>() {
      elem.copy_from_slice(&tag);
    }
    let slice_mut = final_buffer
      .get_mut(begin.usize()..)
      .and_then(|el| el.split_at_mut_checked(base64_len.usize()));
    let Some((base64, content)) = slice_mut else {
      return Ok("");
    };
    let base64_idx = base64_encode(Base64Alphabet::UrlNoPad, content, base64)?.len();
    drop(SensitiveBytes::new(content));
    final_buffer.truncate(begin.wrapping_add(L::from_usize(base64_idx)?));
    let bytes = final_buffer.get_mut(begin.usize()..).unwrap_or_default();
    // SAFETY: Base64 is ASCII.
    Ok(unsafe { str::from_utf8_unchecked(bytes) })
  }
}

/// Dummy [`Aead`] implementation used when no backend is enabled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AeadDummy<S>(PhantomData<S>);

impl<S> Aead for AeadDummy<S> {
  type Secret = S;

  #[inline]
  fn decrypt_in_place_parts<'data>(
    _: &[u8],
    _: &'data mut [u8],
    _: [u8; AEAD_NONCE_LEN],
    _: &Self::Secret,
  ) -> crate::Result<&'data mut [u8]> {
    dummy_crypto_call();
  }

  #[inline]
  fn encrypt_in_place_parts(
    _: &[u8],
    _: [u8; AEAD_NONCE_LEN],
    _: &mut [u8],
    _: &Self::Secret,
  ) -> crate::Result<[u8; AEAD_TAG_LEN]> {
    dummy_crypto_call();
  }
}

#[cfg(any(feature = "crypto-graviola", feature = "crypto-ruco"))]
fn split_content_tag(
  data: &mut [u8],
  error: CryptoError,
) -> crate::Result<(&mut [u8], [u8; AEAD_TAG_LEN])> {
  let Some((content, tag)) = data.split_last_chunk_mut() else {
    return Err(error.into());
  };
  Ok((content, *tag))
}
