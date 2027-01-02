// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Locked notes (DECISIONS D15-D17). The age format does the encryption:
//! `age -d` opens a locked note with its PIN, without Phosphor Notes.
//! Everything here is slow on purpose (about a second), so never call it from
//! the window's own thread.

use age::secrecy::{ExposeSecret, SecretString};
use std::io::{Read, Write};
use std::str::FromStr;
use std::sync::atomic::{AtomicU8, Ordering};

pub type Secret = SecretString;

pub const MIN_PIN: usize = 4;
pub const GOOD_PIN: usize = 6;

/// 0 = let age pick what takes about a second here. The tests use less.
pub static WORK: AtomicU8 = AtomicU8::new(0);

pub fn secret(pin: &str) -> Secret {
    SecretString::from(pin.to_owned())
}

pub fn same(a: &Secret, b: &Secret) -> bool {
    a.expose_secret() == b.expose_secret()
}

/// Encrypt with a PIN or passphrase.
pub fn seal(data: &[u8], pin: &Secret) -> Result<Vec<u8>, String> {
    let mut to = age::scrypt::Recipient::new(pin.clone());
    let work = WORK.load(Ordering::Relaxed);
    if work > 0 {
        to.set_work_factor(work);
    }
    wrap(data, &to)
}

/// None: the PIN is wrong. Err: the file is damaged or isn't a locked note.
pub fn open(data: &[u8], pin: &Secret) -> Result<Option<Vec<u8>>, String> {
    let mut id = age::scrypt::Identity::new(pin.clone());
    id.set_max_work_factor(22); // a note locked on a faster computer still opens here
    unwrap(data, &id)
}

/// A key for a note's photos, kept inside the encrypted note. PINs are slow; this isn't.
pub fn new_key() -> String {
    age::x25519::Identity::generate()
        .to_string()
        .expose_secret()
        .to_string()
}

pub fn seal_photo(data: &[u8], key: &str) -> Result<Vec<u8>, String> {
    let id = age::x25519::Identity::from_str(key).map_err(String::from)?;
    wrap(data, &id.to_public())
}

pub fn open_photo(data: &[u8], key: &str) -> Result<Vec<u8>, String> {
    let id = age::x25519::Identity::from_str(key).map_err(String::from)?;
    unwrap(data, &id)?.ok_or_else(|| "This photo belongs to another note.".into())
}

fn wrap(data: &[u8], to: &dyn age::Recipient) -> Result<Vec<u8>, String> {
    let e = age::Encryptor::with_recipients(std::iter::once(to)).map_err(|e| e.to_string())?;
    let mut out = vec![];
    let mut w = e.wrap_output(&mut out).map_err(|e| e.to_string())?;
    w.write_all(data).map_err(|e| e.to_string())?;
    w.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

fn unwrap(data: &[u8], id: &dyn age::Identity) -> Result<Option<Vec<u8>>, String> {
    let d = age::Decryptor::new(data)
        .map_err(|_| "This file is damaged, or isn't a locked note.".to_string())?;
    let mut r = match d.decrypt(std::iter::once(id)) {
        Ok(r) => r,
        Err(
            age::DecryptError::NoMatchingKeys
            | age::DecryptError::DecryptionFailed
            | age::DecryptError::KeyDecryptionFailed,
        ) => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut out = vec![];
    r.read_to_end(&mut out)
        .map_err(|_| "This file is damaged: part of it is missing or was changed.".to_string())?;
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_pin_opens_it() {
        WORK.store(4, Ordering::Relaxed);
        let s = seal(b"the safe is behind the clock", &secret("4821")).unwrap();
        assert!(!s.windows(4).any(|w| w == b"safe"));
        assert_eq!(
            open(&s, &secret("4821")).unwrap().unwrap(),
            b"the safe is behind the clock"
        );
        assert_eq!(open(&s, &secret("4822")), Ok(None));
        let mut bad = s.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert!(
            open(&bad, &secret("4821")).is_err(),
            "a changed file must not open"
        );
        assert!(open(b"hello", &secret("4821")).is_err());
    }

    #[test]
    fn photos_use_the_notes_key() {
        let k = new_key();
        let s = seal_photo(b"jpg", &k).unwrap();
        assert_eq!(open_photo(&s, &k).unwrap(), b"jpg");
        assert!(open_photo(&s, &new_key()).is_err());
    }
}
