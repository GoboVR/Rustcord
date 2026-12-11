//! The secret string type: password / 2FA code / voice token / quest reward code.
//!
//! The login token handling itself (`Token`, the keyring) stays in the frontend for now, behind
//! the `TokenStore` the Android app implements with the Keystore (docs/ANDROID.md).

use std::fmt;

/// Password / 2FA code / voice token: redacted in `Debug`, no `Display`, memory wiped on drop.
#[derive(Clone)]
pub struct Secret(zeroize::Zeroizing<String>);

impl Secret {
    pub fn new(s: String) -> Self {
        Self(zeroize::Zeroizing::new(s))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// For comparing an activity that carries one (a game's join secret); not constant-time.
impl PartialEq for Secret {
    fn eq(&self, other: &Self) -> bool {
        self.expose() == other.expose()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(<redacted>)")
    }
}
