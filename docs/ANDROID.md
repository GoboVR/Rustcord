# Rustcord for Android (GoboVR fork)

A native Android app built on Rustcord's Rust core.

- Upstream: <https://github.com/r0sc/Rustcord> (MIT, see `LICENSE`). This fork keeps the license
  and the credits. All credit for the client, the protocol work and the design goes to `r0sc`.
- Fork: <https://github.com/GoboVR/Rustcord>
- **Warning:** a third-party client breaks Discord's Terms of Service and can get the account
  banned. The app shows upstream's warning at first login.

Approach B: the network, state and protocol code stays in Rust. The Android UI is Kotlin +
Jetpack Compose on top of that core, through a generated bridge.

## Status

| Stage | Content | State |
|---|---|---|
| 0 | Recon, toolchain, fork, this plan | done |
| 1 | Core extraction (`rustcord-core` crate), desktop still builds | in progress |
| 2 | UniFFI bridge, Gradle app, "hello core" on the phones, signing | not started |
| 3 | Login and session (password, 2FA, token paste, secure storage, gateway) | not started |
| 4 | Text chat core | not started |
| 5 | Theming and the two designs | not started |
| 6 | Foreground service and notifications | not started |
| 7 | Threads, forums, polls, slash commands, app buttons | not started |
| 8 | Self-updater and release pipeline | not started |
| 9 | Voice, video, screen share | not started |
| 10 | Plugins | not started |
| 11 | Spotify and synced lyrics | not started |

## Machine rules

- **Code edits:** on the server `jarvis` (this repo checkout).
- **Builds:** only on the Dell laptop (`ssh laptop`, CachyOS, 8+ GB free RAM). Never build the
  full crate on `jarvis`: it has about 1 GB free RAM and runs Home Assistant and Immich.
- **Temp files:** `~/tmp` on both machines, never `/tmp` on the server.
- **Sync:** `rsync` from the server to the Dell (see "Build steps"), or git.

## Toolchain on the Dell (Stage 0)

Installed or checked on 2026-12-11:

| Tool | State |
|---|---|
| rustc / cargo | 1.100.0 (2026-11-09), already present |
| Rust targets | `aarch64-linux-android`, `x86_64-linux-android` added |
| cargo-ndk | 4.1.2, installed with `cargo install cargo-ndk --locked` |
| JDK | Temurin 17.0.21.1 in `~/opt/jdk-17` (tarball, no root needed) |
| Android SDK | `~/Android/Sdk`: cmdline-tools/latest, platform-tools, platforms 35, 36, 37.0, build-tools 34.0.0 - 36.1.0 |
| NDK | 30.0.16248370 |
| CMake | 3.31.6 (in the SDK) |
| clang / libclang | `/usr/bin/clang`, `/usr/lib/libclang.so` (needed by aws-lc-rs bindgen) |
| adb | `/usr/bin/adb` (pacman `android-tools`) |
| Gradle | not installed; the app uses the Gradle wrapper |

Baseline on 2026-12-11 before any port work: `cargo build` (debug, target dir
`~/tmp/rustcord-build-setup/target-desktop`) exits 0 on the fork as cloned.

Environment for every Android build on the Dell:

```bash
export ANDROID_HOME=$HOME/Android/Sdk
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/30.0.16248370
export JAVA_HOME=$HOME/opt/jdk-17
export PATH=$JAVA_HOME/bin:$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$HOME/Android/Sdk/cmake/3.31.6/bin:$HOME/.cargo/bin:$PATH
export LIBCLANG_PATH=/usr/lib
```

## Crate portability for Android (measured)

Each group was compiled for `aarch64-linux-android` and `x86_64-linux-android`
(API 28) with `cargo ndk --platform 28` on the Dell. `cargo check`, so link steps are not
covered.

| Group | Crates | Result |
|---|---|---|
| Pure Rust | symphonia (aac, mp3, flac, ogg, vorbis), re_mp4, wuff, skrifa, emojis, qrcodegen, rsa, sha2, ed25519-dalek, directories, flate2, aes-gcm, chacha20poly1305, nnnoiseless, davey, zeroize, semver | **ok** |
| TLS, upstream | reqwest `native-tls`, tokio-tungstenite `native-tls` | **fails**: `openssl-sys` build script (no OpenSSL for Android) |
| TLS, rustls | reqwest `rustls` (aws-lc-rs), tokio-tungstenite `rustls-tls-webpki-roots` | **ok** (needs clang/libclang and cmake) |
| Audio / video | cpal 0.18.2, opus-rs 0.1.42, openh264 0.9.10 | **ok** (C and C++ build with the NDK) |
| Platform | keyring 4.2, libc 0.2 | compiles (**runtime** store is a separate problem, see risks) |

## What the repo looks like

190,187 lines of Rust in `src/` (514 files).

| Area | Lines | Files | Goes where |
|---|---|---|---|
| `ui/` | 98,497 | 259 | desktop only (egui) |
| `api/` | 17,206 | 55 | core |
| `voice/` | 14,782 | 29 | core |
| `plugins/` | 7,890 | 26 | mixed: logic in core, panels in the UIs |
| `state/` | 6,962 | 20 | core |
| `backend/` | 6,199 | 28 | core (the `Command`/`BackendEvent` contract) |
| `gateway/` | 4,598 | 17 | core |
| `model/` | 4,593 | 12 | core |
| `theme/` | 3,384 | 7 | desktop only (egui colours, fonts, glass) |
| `update/` | 2,760 | 6 | desktop only (Android has its own updater) |
| `rpc/` | 2,757 | 5 | desktop only (Discord RPC) |
| `now_playing/` | 1,882 | 5 | desktop only (SMTC, MPRIS, Apple Music) |
| `media/` | 1,713 | 4 | core (demux/decode); the player UI is per platform |
| `cache/` | 1,566 | 4 | core (snapshot, drafts); image textures are per platform |

`main.rs` (194), `auth.rs` (489), `config.rs` (1,260), `state.rs` (2,986) are the
integrator's files; `state.rs` and `config.rs` go to the core.

## The cut for Stage 1

A Cargo workspace with two crates:

- `crates/rustcord-core` (library, no eframe): `model`, `api`, `gateway`, `state`, `backend`,
  `cache`, `auth`, `config`, `voice`, `media`, `emoji`, `quests`, plus the protocol parts of
  `plugins`.
- `src/` stays as the desktop binary (`package rustcord`) and depends on the core: `ui`, `theme`,
  `plugins` panels, `notify`, `update`, `rpc`, `now_playing`, `activity`, `captcha`, `lock`,
  `winreg`, `autostart`.

Desktop behaviour must not change. The tests and `cargo clippy` must still pass on the Dell.

### egui that has to leave the core

`egui`/`epaint` appears in 38 files outside `ui/`. Most of it is small:

- `egui::Context::request_repaint_after` to wake the UI (in `backend/`, `gateway/conn.rs`,
  `cache/`, `voice/`, `notify.rs`). Replace with a `Nudge` trait (`fn nudge(&self)`) that the
  desktop implements with egui and Android implements with a `Handler` post to the main thread.
- `egui::Color32` in theme-adjacent structs. Replace with a plain `Rgba([u8; 4])` in the core.
- `egui::ColorImage` in `cache/images.rs`. The core returns decoded pixels
  (`ImageData { width, height, rgba }`); each UI uploads them its own way.
- `src/theme/*` stays in the desktop crate, so its 80 call sites cost nothing.

### What the core calls in the desktop today

Counted with `grep -o 'crate::<module>'` over the modules that move. These are the points that
need a hook (a function pointer or a trait the frontend sets) before the cut:

| Desktop module | Calls from the core | Used for |
|---|---|---|
| `config` | 13 (to `theme` 8, `lock` 3) | theme setters, app-lock check |
| `activity` | 39 in 7 files | presence and game detection in op 3 |
| `gateway` | 40 in 7 files | `rpc` 6, `now_playing` 6, `plugins` 1 |
| `backend` | 35 in 12 files | `rpc` 14, `captcha` 5, `plugins` 2 |
| `plugins` | 10 in 5 files | `enabled()`, `chat::send_flags`, `voice::tts`, `people::platform`, `voice::gain` |
| `ui` | 5 | `ui::quests::DEMO_JSON` in tests only |
| `theme`, `lock`, `sounds` | 8, 3, 4 | theme, lock, sound cues |
| `quests` | 4 | also test-only `DEMO_JSON` |

`config` is the reason there is no small clean slice: it is the settings hub, and `model`, `api`,
`cache`, `voice` and `state` all read it. The cut therefore moves the whole set at once.

### Stage 1 order

1. Workspace, `crates/rustcord-core`. **Done.**
2. Hook layer in the core (`core::hooks`). **Started:** `Hooks` is a trait with a no-op default
   for every method, and the app installs one object (`rustcord_core::hooks::install`). The hooks
   arrive with the module that needs them: `theme` (the seven appearance setters), `app_locked`
   and `call_device_key` came with `config`, `demo_name_style` with `overrides`. Still to add,
   each with its module: `nudge`, `captcha_ask`, `sound_cue`, `presence`, `rpc_session`,
   `now_playing`. The desktop end is
   `src/hooks.rs`, installed first thing in `main`.
3. Move the closed set with the hooks in place. **Started:** `model` (4,593 lines), `names`,
   `quests` (with `DEMO_JSON`), `cdn` (was `api/cdn.rs`), `auth::Secret` and `env::offline_mode`
   are in the core, and `GuildTrait::new`/`problem` moved with `model`. Then `config` (the whole
   settings file, with `paths()`), and with it the types `Settings` keeps: `alerts`' keywords and
   quiet hours, `saved`, `spaces`, `levels` (was `voice/levels`) and `verified` (was
   `voice/dave::Verified`). The desktop re-exports them, so `crate::config::…`, `crate::alerts::…`
   and the rest keep working; `src/alerts.rs` and `src/spaces.rs` keep the parts that need the
   live state. Then `auth`: `Secret`, `Token`, `DeviceKey`, the entry names (`user-token`,
   `account-token-<id>`, `call-device-key-<id>`) and the rules that move them are in the core,
   behind the    `TokenStore` trait (`get`/`set`/`delete` on an entry name). `src/auth.rs` keeps one
   `TokenStore` impl on the desktop's `keyring` and calls the core. Then `overrides` (the local
   avatar, banner and cosmetics): `LocalOverrides`, the file handling and the published view are
   in the core; `import_image` stays in the app, because checking that a picked file is an image
   needs the app's decoder (`cache::images`), and the offline demo style comes back through
   `hooks::demo_name_style`. Left: `cleanup`, `cache`, `api`, `state`, `media`, `voice`, `gateway`,
   `backend` — with the hooks they need.
4. Extract the plugin registry (`Plugin` enum, `META`, `enabled`, options) into the core; the
   egui panels of `plugins/*` stay in the desktop crate. `plugins/chat`, `plugins/voice/tts`,
   `plugins/people/platform` follow the registry because the core calls them.
5. Move the pure parts the core calls: presence from `activity`, the player poll from
   `now_playing`, the session id from `rpc`. The OS hooks (Win32, MPRIS, Media Foundation) stay
   in the desktop crate behind the hook layer.
6. Widen the moved `pub(crate)` items to `pub` (about 30) and fix any private type leaks.
7. Desktop `main.rs` re-exports the core modules, so `crate::model::…` and `crate::state::…` in
   the 98k lines of UI need no edits.

Check after every step: `cargo check -p rustcord-core` on the server (cheap, the core alone),
then `cargo check`, `cargo test` and `cargo clippy` on the Dell.

## Bridge (Stage 2)

- **UniFFI**, not hand-written JNI. One `rustcord-core/src/ffi.rs` exposes a flat, purpose-built
  facade; the Compose layer never sees `AppState`.
- Shape: `CoreSession` object with `connect`, `send_command(CommandDto)`, and a listener
  interface that the core calls with `BackendEventDto`. One tokio runtime inside the core, a
  `Mutex<AppState>`-style handle, and events marshalled to Kotlin.
- Types cross as `data class` records. Rust enums with data become UniFFI enums, which maps to
  Kotlin sealed classes.
- Libraries: `cargo ndk -t arm64-v8a -t x86_64 -o android/app/src/main/jniLibs build --release`.
- The core must stay Android-free (no `ndk-sys`, no `Context`): paths, the token store and the
  wake mechanism are traits that Kotlin implements.

## Decisions

### TLS: rustls, not OpenSSL

Upstream uses `native-tls` (OpenSSL on Linux). `openssl-sys` cannot build for Android without a
cross-built OpenSSL. The core switches to `reqwest` feature `rustls` and
`tokio-tungstenite` feature `rustls-tls-webpki-roots`. This is also better for F-Droid: no
system OpenSSL dependency. Cost: `aws-lc-rs` needs clang and cmake at build time (proven above);
`rustls-no-provider` + ring is the fallback if a build host lacks them.

### Push notifications: no FCM

FCM needs a Firebase project, Google Play Services on the phone, and a Discord-side push
registration that a third-party user client cannot get. The client must hold its own gateway
connection to see messages at all. Decision: **foreground service** with a persistent gateway
connection (Stage 6). This works on LineageOS and microG with no Google services.

### Token storage: Android Keystore

`keyring` compiles for Android but has no credential store there at runtime. The token goes to a
Kotlin `EncryptedSharedPreferences`/Keystore-backed store behind the core `TokenStore` trait
(`rustcord_core::auth::TokenStore`, with the entry-name rules next to it). The desktop keeps
`keyring`, in `src/auth.rs`. Android adds one impl of three methods to the bridge; the core needs
no change.

### Captcha

Upstream uses a `wry` child webview (Windows, macOS only). Android gets an Android `WebView` in
a Compose dialog (Stage 3). If that is not workable, a login that hits a captcha stops with a
message that asks the user to log in on desktop once, then paste the token.

### Paths

`config::paths()` is in the core now. It builds `Paths { config_dir, cache_dir }` from
`RUSTCORD_HOME` when that is set, else from `directories` (the desktop's behaviour). Android sets
`RUSTCORD_HOME` to `context.filesDir` before the first core call in Stage 2; a setter on `Paths`
is the cleaner way if the environment variable turns out to be awkward.

## Devices

| Device | OS | Role | State |
|---|---|---|---|
| Galaxy S25 Ultra | Android 16, One UI 9 | main target | not connected yet |
| Pixel 3a | Android 9-15 | minimum-SDK path | not connected yet |
| Pixel 4 XL | LineageOS 23 (Android 16) | no Play Services | not connected yet |

No test phone was reachable on 2026-12-11. `adb mdns services` found only two other devices on
the network: the user's Echo Show 5 (2nd gen, SDK 30) at `10.0.0.33`, and the Sony TV at
`10.0.0.88`. Neither is a test device for this project. The TV's adb entry is removed; the Echo
Show's connection belongs to the user's own setup and is left alone.

Before Stage 2 can claim anything on hardware, turn on Developer options → **Wireless
debugging** on the S25 Ultra and the Pixel 3a (or connect them by USB to the Dell) and accept the
"Allow USB debugging?" prompt for the Dell's adb key.

## Build steps (Dell)

```bash
# once, from the server
rsync -a --delete --exclude target --exclude .git ./ laptop:tmp/rustcord-build-setup/repo/

# on the Dell
cd ~/tmp/rustcord-build-setup/repo
source ~/tmp/rustcord-build-setup/env.sh
cargo build            # desktop
cargo test
cargo ndk -t arm64-v8a -t x86_64 -p 28 build --release -p rustcord-core
```

## Risks

1. **Size of the UI work.** 98k lines of egui become Compose. This is the long pole, and it is
   why the stages build one vertical slice at a time.
2. **egui coupling in the core** (38 files, about 150 call sites). Mechanical, but it touches
   `State`, the backend events and the voice engine at once.
3. **`keyring` on Android** has no backend at runtime. Handled with a `TokenStore` trait.
4. **`captcha`** has no mobile path upstream. Needs a Compose `WebView` and a redirect of the
   parked request.
5. **`directories`** on Android returns odd paths. Replaced by injected paths.
6. **Media decoding.** `openh264` compiles, but Android hardware decoders (`MediaCodec`) are the
   right path for video; decide in Stage 9. `cpal` cross-compiles but its Android backend
   (AAudio) is not yet proven on device.
7. **No on-device test yet.** A build that has not run on a phone is not verified. The phones
   need adb authorization before Stage 2 can claim anything.
8. **Terms of service.** Login with a user token from a third-party client risks a ban. The app
   keeps upstream's warning and its "no automation, every request user-triggered" rules.
