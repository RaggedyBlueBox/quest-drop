// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Desktop entry point (non-Android). On Android the entry point is
// android_main() in lib.rs. The UI is native Slint in both cases.

#[cfg(not(target_os = "android"))]
fn main() {
    gta_missions::bridge::run_ui();
}

#[cfg(target_os = "android")]
fn main() {
    // Never used on Android (android_main in lib.rs is the entry),
    // but a binary target needs a main function to compile.
    println!("Quest Drop 0.3.0 — Android entry is android_main in lib.rs.");
}
