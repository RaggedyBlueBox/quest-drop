// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Original code only. Unofficial fan-made app, not affiliated with,
// endorsed by, or sponsored by Rockstar Games or Take-Two Interactive.
//! Quest Drop core library + native Slint UI (v0.3.0).
//!
//! v0.2.0 was a native rewrite: the Dioxus/WebView UI is gone
//! (archived under docs/dioxus-legacy/). The UI is Slint, rendered
//! natively with FemtoVG/OpenGL — no WebView, no HTML, no CSS.
//! `cargo test` runs the pure core on any machine.

pub mod bridge;
pub mod cache;
pub mod clipboard;
pub mod deeplink;
pub mod live;
pub mod map;
pub mod maplibre;
pub mod models;
pub mod presets;
pub mod room;
pub mod share;
pub mod storage;
pub mod tiles;
pub mod vector;

slint::include_modules!();

pub use models::{Mission, QuestType, Reward, Room};
pub use presets::PRESETS;
pub use room::{format_pairing_code, generate_pairing_code, is_valid_pairing_code};

/// Android entry point. Slint's Android backend (android-activity)
/// calls this from NativeActivity. Storage is pointed at the app's
/// private internal data directory before the UI starts, so saving
/// a quest never hits the read-only root (v0.1.2 bug).
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    if let Some(path) = app.internal_data_path() {
        storage::set_android_data_dir(path);
    }
    slint::android::init(app).expect("slint android init");
    bridge::run_ui();
}
