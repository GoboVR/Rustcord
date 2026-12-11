//! UI-agnostic core of Rustcord (docs/ANDROID.md).
//!
//! This crate holds everything that talks to Discord and that keeps the app's data: the REST
//! client, the gateway, the model, the state and the voice engine. It renders nothing, and it
//! must never depend on a window toolkit. The desktop frontend (`rustcord`) and the Android app
//! both link it.
//!
//! Where the core needs the app (paint a theme, play a sound), it calls a hook: see `hooks`.
//!
//! MIT, forked from <https://github.com/r0sc/Rustcord>. All credit for the client belongs to
//! the upstream author.

pub mod alerts;
pub mod auth;
pub mod cdn;
pub mod config;
pub mod emoji;
pub mod env;
pub mod hooks;
pub mod levels;
pub mod model;
pub mod names;
pub mod overrides;
pub mod quests;
pub mod saved;
pub mod spaces;
pub mod verified;
