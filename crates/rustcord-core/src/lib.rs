//! UI-agnostic core of Rustcord (docs/ANDROID.md).
//!
//! This crate holds everything that talks to Discord and that keeps the app's data: the REST
//! client, the gateway, the model, the state and the voice engine. It renders nothing, and it
//! must never depend on a window toolkit. The desktop frontend (`rustcord`) and the Android app
//! both link it.
//!
//! MIT, forked from <https://github.com/r0sc/Rustcord>. All credit for the client belongs to
//! the upstream author.

pub mod auth;
pub mod cdn;
pub mod emoji;
pub mod env;
pub mod model;
pub mod names;
pub mod quests;
