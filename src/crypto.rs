//! Key derivation and authenticated encryption.
//!
//! Every secret is stored as `nonce (24 bytes) || XChaCha20-Poly1305 ciphertext`.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand::RngCore;
use zeroize::Zeroizing;

pub type Key = Zeroizing<[u8; 32]>;

pub const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;

/// Plaintext encrypted with the key at setup; decrypting it proves the PIN is right.
pub const VERIFIER: &[u8] = b"monodrive-key:verifier:v1";

#[derive(Debug)]
pub struct CryptoError;

pub fn random_salt() -> [u8; SALT_LEN] {
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);
    salt
}

/// Argon2id, 64 MiB, 3 passes.
pub fn derive_key(pin: &str, salt: &[u8]) -> Key {
    let params = Params::new(64 * 1024, 3, 1, Some(32)).expect("valid argon2 params");
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    argon
        .hash_password_into(pin.as_bytes(), salt, key.as_mut())
        .expect("argon2 hashing");
    key
}

pub fn encrypt(key: &Key, plain: &[u8]) -> Vec<u8> {
    let cipher = XChaCha20Poly1305::new(key.as_ref().into());
    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let ct = cipher.encrypt(&nonce, plain).expect("encryption");
    let mut out = Vec::with_capacity(NONCE_LEN + ct.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    out
}

pub fn decrypt(key: &Key, blob: &[u8]) -> Result<Zeroizing<Vec<u8>>, CryptoError> {
    if blob.len() < NONCE_LEN {
        return Err(CryptoError);
    }
    let (nonce, ct) = blob.split_at(NONCE_LEN);
    let cipher = XChaCha20Poly1305::new(key.as_ref().into());
    cipher
        .decrypt(XNonce::from_slice(nonce), ct)
        .map(Zeroizing::new)
        .map_err(|_| CryptoError)
}

pub fn decrypt_string(key: &Key, blob: &[u8]) -> Result<Zeroizing<String>, CryptoError> {
    let mut bytes = decrypt(key, blob)?;
    let s = std::str::from_utf8(&bytes).map_err(|_| CryptoError)?.to_owned();
    zeroize::Zeroize::zeroize(&mut *bytes);
    Ok(Zeroizing::new(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let salt = random_salt();
        let key = derive_key("1234", &salt);
        let blob = encrypt(&key, b"hunter2");
        assert_ne!(&blob[NONCE_LEN..], b"hunter2");
        assert_eq!(decrypt_string(&key, &blob).unwrap().as_str(), "hunter2");
    }

    #[test]
    fn wrong_pin_rejected() {
        let salt = random_salt();
        let blob = encrypt(&derive_key("1234", &salt), VERIFIER);
        assert!(decrypt(&derive_key("4321", &salt), &blob).is_err());
    }

    #[test]
    fn tampered_rejected() {
        let key = derive_key("1234", &random_salt());
        let mut blob = encrypt(&key, b"secret");
        *blob.last_mut().unwrap() ^= 1;
        assert!(decrypt(&key, &blob).is_err());
    }
}
