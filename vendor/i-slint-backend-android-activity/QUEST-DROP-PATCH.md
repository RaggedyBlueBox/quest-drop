# Quest Drop patch to Slint 1.19.1's Android backend

This is a verbatim copy of the crates.io crate
`i-slint-backend-android-activity` 1.19.1, with FOUR changes:

## 1. Native cursor handle disabled (`androidwindowadapter.rs`)

In `input_method_request`, both the `Enable` and `Update`
branches:

- Upstream: `set_imm_data(&props, scale, self.show_cursor_handles.get())`
- Patched: `set_imm_data(&props, scale, false)`

## Why

The native Android text-cursor handle is a Java `PopupWindow`
(`SlintAndroidJavaHelper.java`, `InputHandle`) that lives outside
Slint's render tree, so no Slint `clip: true` can ever hide it.
Upstream sets `show_cursor_handles = true` on EVERY touch-down,
and only re-positions / re-hides the handle on the next
`set_imm_data` Update. Scrolling the bottom sheet, collapsing it,
or dismissing the keyboard with BACK sends no Update, so the
handle stays frozen at its last coordinates — the white teardrop
at the top-left of the creator (created before any `Enable`
tinted it pink) and the pink handle floating at stale positions
after BACK + scroll, as seen in the Ramus tests of v0.3.0 and
v0.3.1. Recolouring it pink (v0.3.1) and blurring fields on map
tap did not fix it, because the problem is the handle's
lifecycle, not its colour.

Passing `false` makes the Java side use `numHandles = 0`, which
hides all three handles (cursor + selection start/end). The
keyboard still shows, text input still works, and Slint still
draws its own in-field caret inside the `TextInput` — only the
floating native teardrop is gone. The text-selection highlight
(`selection-background-color`) is unaffected.

## 2. Back fallback hook (`lib.rs`, `javahelper.rs`, `androidwindowadapter.rs`) — v0.3.12

New in `lib.rs`: a `BACK_FALLBACK` static (`OnceLock<Mutex<
Option<Box<dyn Fn() -> bool + Send + Sync>>>>`), a public
`set_back_fallback(f)` to register it, and a crate-internal
`back_fallback_handled()` that runs it and reports whether Back
was consumed.

New behaviour in `javahelper.rs` (`callback_on_back_invoked`,
the API 34+ OnBackInvoked path): when Slint reports Back
unhandled, the fallback runs BEFORE `finish_activity()`; if it
returns true the activity stays alive. And in
`androidwindowadapter.rs` (`process_inputs`, the input-queue
KeyEvent path for pre-34 devices / hardware keys): an unhandled
Back Down consults the fallback, and a `back_release_consumed`
flag on the adapter swallows the matching Back Up so the
fallback does not run twice on one press.

## Why (change 2)

Slint dispatches Key.Back only to the FOCUSED item's ancestors
(`capture-key-pressed` on a FocusScope). When nothing has focus
— e.g. the sheet is expanded but no field was ever tapped — the
event is Ignored, and the backend finished the activity: one
BACK press exited the app (Ramus 0.3.11, session 0af71aab,
reproduced twice). The app registers the fallback in
`src/bridge.rs` (`run_ui`): it calls the Slint `handle-back`
callback, which collapses the sheet first, then returns to the
start screen, and returns false there so BACK still exits
normally. The Slint `capture-key-pressed` handler stays as
belt-and-braces (it fires when something IS focused); the
fallback only runs when Slint reports Back unhandled, so there
is no double-handling.

## 3. `[touch]` diagnostic log (`androidwindowadapter.rs`) — v0.3.15

New in the `MotionAction::Down`, `Up`, and `Cancel | Outside` branches
of `process_inputs`: an `eprintln!` line per touch phase, e.g.
`[touch] down raw=(360,80) logical=(211.8,47.1) scale=1.700 offset=(0,0)`.

## Why (change 3)

The top-edge search tap is dead for the sixth version (Ramus 0.3.14,
session 51133aab, Dec 10, 2026): a tap at y=0.05 — 26px inside the
pill, measured — produced no `[focus]` line, no keyboard, no pin,
and a byte-identical screenshot. Slint-side geometry and ancestry
have been ruled out six times over (the bar is a bare Field under
`creator-root`, a `FocusScope` with `focus-on-click: false`; no
TouchArea lives in or over it; the Slint source shows a Pressed
that reaches the TextInput always grabs and its Released always
runs `ensure_focus_and_ime`). The remaining suspects are below
Slint: either the OS never delivers the tap (e.g. the system
status-bar region claims it), or the backend converts it to
logical coordinates outside the pill. The log is the ground truth
for what Slint receives: raw physical coords, offset/scale, and
the resulting logical position. The Ramus proof protocol is:
tap the top edge, pull logcat IMMEDIATELY (500 lines cover only
seconds of system chatter), grep `[touch]`, `[focus]`, `[hit]` —
- `[touch] down` at logical y≈46 + `[focus] search has-focus=true`
  = the tap reached the search (fix landed);
- `[touch] down` at logical y≈46 + `[hit] map-touch down` = the
  tap reached the map, not the bar (dispatch-level cause);
- `[touch] down` at a logical y outside the pill = backend
  coordinate conversion is the bug (fix in this file);
- no `[touch]` line at all = the OS swallowed the tap before
  Slint ever saw it (system status-bar region — the fix is then
  to move the bar below that region, not more Slint geometry).
The log is Down/Up/Cancel only (no Moved), so it cannot flood
logcat. It is diagnostic, not behaviour: it changes no dispatch.

## 4. Multi-touch hook (`lib.rs`, `androidwindowadapter.rs`) — v0.3.33

New in `lib.rs`: a `MULTITOUCH_HOOK` static, a public
`set_multitouch_hook(f)` to register it, and a crate-internal
`multitouch_notify(action, pointers)` the backend calls
BEFORE dispatching Down / PointerDown / PointerUp / Up /
Cancel touches to Slint, with the MotionEvent pointer count.

## Why (change 4)

Slint's TouchArea is a single-pointer abstraction and the
ScaleRotateGestureHandler only reports `started` once the
pinch recogniser crosses its movement threshold. A pinch
whose fingers land staggered, move little, and lift one at
a time could therefore reach the app as an ordinary tap
release before any pinch event fired — on Yaro's real phone
(Dec 12, 2026) two-finger zoom randomly dropped pins. The
app registers this hook in `src/bridge.rs` and poisons every
pin path synchronously the moment a second pointer exists,
so no release, however Slint routes it, can drop or commit
a pin. One touch, one tap, only.

## 5. Multi-touch coordinates (`lib.rs`, `androidwindowadapter.rs`) — v0.3.35

The change-4 hook now also carries the action pointer
index, the first two pointers' raw surface coordinates,
and the surface size, and Move events with 2+ pointers
are notified (action 5). The app forwards the real
two-pointer sequence to the MapLibre MapView so its
native pinch detector drives the camera. The v0.3.34
pinch path (Slint scale -> per-event
`animateCamera(zoomBy, 0)`) crashed on Yaro's real phone
while zooming: `animateCamera` with duration <= 0 throws
`IllegalArgumentException` (bytecode-verified in the
MapLibre 13.8.0 AAR), uncaught on the main thread.
Ramus passed because it cannot pinch.

## Licence

The original crate is Copyright © SixtyFPS GmbH, licensed
GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR
LicenseRef-Slint-Software-3.0 — see `LICENSES/` in this
directory. This patched copy is distributed under those same
licences; the patch itself is documented above. The rest of
Quest Drop remains MIT (see the repo `LICENSE`).
