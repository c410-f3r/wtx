use crate::crypto::{
  Aes128GcmRing, Aes256GcmRing, Chacha20Poly1305Ring, CryptoError,
  aead::{AEAD_NONCE_LEN, AEAD_TAG_LEN, Aead},
};
use ring::aead::{
  AES_128_GCM, AES_256_GCM, Aad, Algorithm, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey,
};

impl Aead for Aes128GcmRing {
  type Secret = [u8; 16];

  #[inline]
  fn decrypt_in_place_parts<'data>(
    aad: &[u8],
    data: &'data mut [u8],
    nonce: [u8; AEAD_NONCE_LEN],
    secret: &Self::Secret,
  ) -> crate::Result<&'data mut [u8]> {
    local_decrypt(&AES_128_GCM, aad, data, CryptoError::InvalidAes128GcmData, nonce, secret)
  }

  #[inline]
  fn encrypt_in_place_parts(
    aad: &[u8],
    nonce: [u8; AEAD_NONCE_LEN],
    plaintext: &mut [u8],
    secret: &Self::Secret,
  ) -> crate::Result<[u8; AEAD_TAG_LEN]> {
    local_encrypt_vectored_data(
      &AES_128_GCM,
      aad,
      CryptoError::InvalidAes128GcmData,
      nonce,
      plaintext,
      secret,
    )
  }
}

impl Aead for Aes256GcmRing {
  type Secret = [u8; 32];

  #[inline]
  fn decrypt_in_place_parts<'data>(
    aad: &[u8],
    data: &'data mut [u8],
    nonce: [u8; AEAD_NONCE_LEN],
    secret: &Self::Secret,
  ) -> crate::Result<&'data mut [u8]> {
    local_decrypt(&AES_256_GCM, aad, data, CryptoError::InvalidAes256GcmData, nonce, secret)
  }

  #[inline]
  fn encrypt_in_place_parts(
    aad: &[u8],
    nonce: [u8; AEAD_NONCE_LEN],
    plaintext: &mut [u8],
    secret: &Self::Secret,
  ) -> crate::Result<[u8; AEAD_TAG_LEN]> {
    local_encrypt_vectored_data(
      &AES_256_GCM,
      aad,
      CryptoError::InvalidAes256GcmData,
      nonce,
      plaintext,
      secret,
    )
  }
}

impl Aead for Chacha20Poly1305Ring {
  type Secret = [u8; 32];

  #[inline]
  fn decrypt_in_place_parts<'data>(
    aad: &[u8],
    data: &'data mut [u8],
    nonce: [u8; AEAD_NONCE_LEN],
    secret: &Self::Secret,
  ) -> crate::Result<&'data mut [u8]> {
    local_decrypt(
      &CHACHA20_POLY1305,
      aad,
      data,
      CryptoError::InvalidChacha20Poly1305Data,
      nonce,
      secret,
    )
  }

  #[inline]
  fn encrypt_in_place_parts(
    aad: &[u8],
    nonce: [u8; AEAD_NONCE_LEN],
    plaintext: &mut [u8],
    secret: &Self::Secret,
  ) -> crate::Result<[u8; AEAD_TAG_LEN]> {
    local_encrypt_vectored_data(
      &CHACHA20_POLY1305,
      aad,
      CryptoError::InvalidChacha20Poly1305Data,
      nonce,
      plaintext,
      secret,
    )
  }
}

common_aead_functions!();
