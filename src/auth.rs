//! Where this app keeps the login tokens and the call device keys: the OS credential store
//! (Windows Credential Manager / macOS Keychain / Secret Service). The rules around them (the
//! token string, the device key, which entry holds what) are in the core; the Android app gives
//! the core a Keystore-backed `TokenStore` instead of this one.
//!
//! The token is never written to files, never logged (`Debug` is redacted, no `Display`), and
//! only sent to discord.com.

pub use rustcord_core::auth::{DeviceKey, Secret, Token};

use rustcord_core::auth::{self as core, TokenStore, is_account_token, is_device_account, SERVICE};

/// The OS credential store, one entry per token or call device key.
struct Keyring;

impl Keyring {
    fn entry(account: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new(SERVICE, account).map_err(|e| format!("credential store unavailable: {e}"))
    }
}

impl TokenStore for Keyring {
    fn get(&self, account: &str) -> Option<String> {
        Self::entry(account).ok()?.get_password().ok()
    }
    fn set(&self, account: &str, value: &str) -> Result<(), String> {
        Self::entry(account)?.set_password(value).map_err(|e| format!("could not store token: {e}"))
    }
    fn delete(&self, account: &str) -> Result<(), String> {
        match Self::entry(account)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("could not remove token: {e}")),
        }
    }
}

/// Fast on Windows, blocking on the other systems.
static KEYRING: Keyring = Keyring;

/// The stored signed-in token; None when there is none or the store is unavailable.
pub fn load_token() -> Option<Token> {
    core::load_token(&KEYRING)
}

pub fn save_token(token: &Token) -> Result<(), String> {
    core::save_token(&KEYRING, token)
}

pub fn clear_token() -> Result<(), String> {
    core::clear_token(&KEYRING)
}

/// See `core::remember_active`.
pub fn remember_active(user: u64) -> bool {
    core::remember_active(&KEYRING, user)
}

/// See `core::activate`.
pub fn activate(from: Option<u64>, to: u64) -> Result<(Token, bool), String> {
    core::activate(&KEYRING, from, to)
}

/// See `core::sign_out`.
pub fn sign_out(user: Option<u64>, session: Option<&Token>) -> Result<(), String> {
    core::sign_out(&KEYRING, user, session)
}

/// Removes an account from this device (see `core::sign_out`).
pub fn clear_account_token(user: u64) -> Result<(), String> {
    sign_out(Some(user), None)
}

pub fn load_device_key(user: u64) -> Option<DeviceKey> {
    core::load_device_key(&KEYRING, user)
}

pub fn save_device_key(user: u64, key: &DeviceKey) -> Result<(), String> {
    core::save_device_key(&KEYRING, user, key)
}

pub fn clear_device_key(user: u64) -> Result<(), String> {
    core::clear_device_key(&KEYRING, user)
}

/// Linux, macOS (`--clear-login`): removes every call device key of this device's credential store,
/// one per account that used call encryption here. The keyring crate cannot list entries, so this
/// asks keyring-core for everything of this app's service (the Secret Service may ask to unlock).
#[cfg(unix)]
pub fn clear_device_keys() -> Result<(), String> {
    use std::collections::HashMap;
    if crate::config::offline_mode() {
        return Ok(());
    }
    // The first Entry::new (or this) sets up keyring's default store.
    if let Err(e) = keyring::Entry::store_status() {
        return Err(format!("credential store unavailable: {e}"));
    }
    let found = keyring_core::Entry::search(&HashMap::from([("service", SERVICE)])).map_err(|e| format!("could not look for call device keys: {e}"))?;
    for entry in found {
        if entry.get_specifiers().is_some_and(|(service, account)| service == SERVICE && (is_device_account(&account) || is_account_token(&account))) {
            match entry.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => {}
                Err(e) => return Err(format!("could not remove a call device key: {e}")),
            }
        }
    }
    Ok(())
}
