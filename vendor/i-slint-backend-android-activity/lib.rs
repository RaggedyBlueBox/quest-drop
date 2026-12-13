// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0

// cSpell: ignore androidwindowadapter javahelper
#![doc = include_str!("README.md")]
#![doc(html_logo_url = "https://slint.dev/logo/slint-logo-square-light.svg")]
#![cfg_attr(not(target_os = "android"), allow(rustdoc::broken_intra_doc_links))]
#![cfg(target_os = "android")]
#![cfg_attr(slint_nightly_test, feature(non_exhaustive_omitted_patterns_lint))]
#![cfg_attr(slint_nightly_test, warn(non_exhaustive_omitted_patterns))]

mod androidwindowadapter;
mod javahelper;
mod vsync;

#[cfg(all(not(feature = "aa-06"), feature = "aa-05"))]
pub use android_activity_05 as android_activity;
#[cfg(feature = "aa-06")]
pub use android_activity_06 as android_activity;

#[cfg(all(not(feature = "aa-06"), feature = "aa-05"))]
use ndk_08 as ndk;
#[cfg(feature = "aa-06")]
use ndk_09 as ndk;

pub use android_activity::AndroidApp;
use android_activity::PollEvent;
use androidwindowadapter::AndroidWindowAdapter;
use core::ops::ControlFlow;
use core::time::Duration;
use i_slint_core::api::{EventLoopError, PlatformError};
use i_slint_core::platform::{Clipboard, WindowAdapter};
use i_slint_renderer_skia::SkiaRendererExt;
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};

thread_local! {
    static CURRENT_WINDOW: RefCell<Weak<AndroidWindowAdapter>> = RefCell::new(Default::default());
}

// Quest Drop v0.3.12: Back fallback hook.
//
// Slint dispatches Key.Back only to the FOCUSED item's ancestors
// (capture-key-pressed on a FocusScope). When nothing has focus —
// e.g. the sheet is expanded but no field was ever tapped — the
// key event is Ignored, and `callback_on_back_invoked` below then
// finishes the activity: one BACK press exits the app (Ramus
// 0.3.11, session 0af71aab, reproduced twice). The app registers
// a fallback here (see `set_back_fallback`) that the backend
// consults whenever Slint reports Back unhandled, BEFORE finishing
// the activity. The fallback returns true when it consumed Back
// (collapse sheet / go home); false lets the activity finish, so
// BACK on the start screen still exits normally. The hook is
// consulted from both Back paths: the API 34+ OnBackInvoked
// dispatcher (`callback_on_back_invoked` in javahelper.rs) and
// the input-queue KeyEvent path in androidwindowadapter.rs
// (pre-34 devices / hardware keys).
pub static BACK_FALLBACK: std::sync::OnceLock<
    std::sync::Mutex<Option<Box<dyn Fn() -> bool + Send + Sync>>>,
> = std::sync::OnceLock::new();

/// Register the Back fallback. Called once by the app; replacing
/// a previous fallback (there is only ever one app window).
pub fn set_back_fallback(f: Box<dyn Fn() -> bool + Send + Sync>) {
    let slot = BACK_FALLBACK.get_or_init(|| std::sync::Mutex::new(None));
    *slot.lock().unwrap() = Some(f);
}

/// Run the registered fallback, if any. True = Back was consumed
/// and the activity must NOT finish.
pub(crate) fn back_fallback_handled() -> bool {
    if let Some(slot) = BACK_FALLBACK.get() {
        if let Some(f) = slot.lock().unwrap().as_ref() {
            return f();
        }
    }
    false
}

// Quest Drop v0.3.33: multi-touch hook.
//
// Slint's TouchArea is a single-pointer abstraction and the
// ScaleRotateGestureHandler only reports `started` once the
// pinch recogniser crosses its movement threshold. A pinch
// whose fingers land staggered, move little, and lift one at
// a time can therefore reach the app as an ordinary tap
// release BEFORE any pinch event fires — on a real phone
// that dropped a map pin while two-finger zooming. The app
// registers this hook to learn about the SECOND finger at
// the OS level, before Slint dispatch, so it can poison its
// tap classifier and cancel any tentative pin the moment a
// second pointer exists. Action codes: 0 = Down (first
// finger), 1 = PointerDown (additional finger), 2 =
// PointerUp (one of several lifts), 3 = Up (last finger),
// 4 = Cancel. The second argument is the pointer count in
// the MotionEvent (for PointerUp it still includes the
// lifting pointer).
//
// v0.3.35 (change 5): the hook also carries the first two
// pointers' raw surface coordinates, the action pointer
// index, and the surface size, so the app can forward REAL
// multi-touch MotionEvents to the MapLibre MapView and let
// its native pinch detector drive the camera. The previous
// pinch path (Slint scale -> per-event animateCamera
// zoomBy flood) crashed on Yaro's real phone while zooming;
// native detectors are the designed path. Move events with
// 2+ pointers are notified too (action 5).
pub type MultitouchHook = dyn Fn(
        u8,                  // action code (above; 5 = Move)
        usize,               // pointer count
        usize,               // action pointer index
        [(i32, f32, f32); 2], // (id, raw x, raw y) first two
        f32,                 // surface width px
        f32,                 // surface height px
    ) + Send
    + Sync;
pub static MULTITOUCH_HOOK: std::sync::OnceLock<
    std::sync::Mutex<Option<Box<MultitouchHook>>>,
> = std::sync::OnceLock::new();

/// Register the multi-touch hook. Called once by the app.
pub fn set_multitouch_hook(f: Box<MultitouchHook>) {
    let slot = MULTITOUCH_HOOK.get_or_init(|| std::sync::Mutex::new(None));
    *slot.lock().unwrap() = Some(f);
}

/// Notify the registered hook, if any. Called by the backend
/// BEFORE dispatching the touch to Slint, so the app's state
/// is already poisoned when any release is judged.
pub(crate) fn multitouch_notify(
    action: u8,
    pointers: usize,
    action_index: usize,
    coords: [(i32, f32, f32); 2],
    surface_w: f32,
    surface_h: f32,
) {
    if let Some(slot) = MULTITOUCH_HOOK.get() {
        if let Some(f) = slot.lock().unwrap().as_ref() {
            f(action, pointers, action_index, coords, surface_w, surface_h);
        }
    }
}

pub struct AndroidPlatform {
    app: AndroidApp,
    window: Rc<AndroidWindowAdapter>,
    event_listener: Option<Box<dyn Fn(&PollEvent<'_>)>>,
    context: core::cell::OnceCell<i_slint_core::SlintContextWeak>,
}

impl AndroidPlatform {
    /// Instantiate a new Android backend given the [`android_activity::AndroidApp`]
    ///
    /// Pass the returned value to [`slint::platform::set_platform()`](`i_slint_core::platform::set_platform()`)
    ///
    /// # Example
    /// ```
    /// #[cfg(target_os = "android")]
    /// #[unsafe(no_mangle)]
    /// fn android_main(app: i_slint_backend_android_activity::AndroidApp) {
    ///     slint::platform::set_platform(Box::new(
    ///         i_slint_backend_android_activity::AndroidPlatform::new(app),
    ///     ))
    ///     .unwrap();
    ///     // ... your slint application ...
    /// }
    /// ```
    pub fn new(app: AndroidApp) -> Self {
        let window = AndroidWindowAdapter::new(app.clone());
        CURRENT_WINDOW.set(Rc::downgrade(&window));
        Self { app, window, event_listener: None, context: Default::default() }
    }

    /// Instantiate a new Android backend given the [`android_activity::AndroidApp`]
    /// and a function to process the events.
    ///
    /// This is the same as [`AndroidPlatform::new()`], but it allow you to get notified
    /// of events.
    ///
    /// Pass the returned value to [`slint::platform::set_platform()`](`i_slint_core::platform::set_platform()`)
    ///
    /// # Example
    /// ```
    /// #[cfg(target_os = "android")]
    /// #[unsafe(no_mangle)]
    /// fn android_main(app: i_slint_backend_android_activity::AndroidApp) {
    ///     slint::platform::set_platform(Box::new(
    ///         i_slint_backend_android_activity::AndroidPlatform::new_with_event_listener(
    ///             app,
    ///             |event| { eprintln!("got event {event:?}") }
    ///         ),
    ///     ))
    ///     .unwrap();
    ///     // ... your slint application ...
    /// }
    /// ```
    pub fn new_with_event_listener(
        app: AndroidApp,
        listener: impl Fn(&PollEvent<'_>) + 'static,
    ) -> Self {
        let mut this = Self::new(app);
        this.event_listener = Some(Box::new(listener));
        this
    }
}

impl i_slint_core::platform::Platform for AndroidPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }
    fn run_event_loop(&self) -> Result<(), PlatformError> {
        let ctx = self
            .context
            .get()
            .and_then(|ctx| ctx.upgrade())
            .expect("the event loop runs inside the context that owns this platform");
        let vsync = vsync::VsyncDriver::new(self.app.create_waker());
        loop {
            let mut timeout = ctx.duration_until_next_timer_update();
            // While animating, the vsync thread wakes this loop at each display refresh
            // so rendering tracks the refresh rate instead of a fixed poll timeout.
            let animating = self.window.window.has_active_animations();
            vsync.set_animating(animating);
            if animating && !vsync.is_driving() {
                // The vsync thread is not driving frames (still starting, or unavailable);
                // fall back to a periodic wakeup so animations still advance.
                let frame_duration = Duration::from_millis(10);
                timeout = Some(timeout.map_or(frame_duration, |x| x.min(frame_duration)));
            }
            // `request_redraw()` only raises the flag, so a request issued outside the
            // poll would otherwise wait here for an unrelated wakeup.
            if self.window.pending_redraw.get() {
                timeout = Some(Duration::ZERO);
            }
            let mut r = Ok(ControlFlow::Continue(()));
            self.app.poll_events(timeout, |e| {
                ctx.update_timers_and_animations();
                r = self.window.process_event(&e);
                if let Some(event_listener) = &self.event_listener {
                    event_listener(&e)
                }
            });
            if r?.is_break() {
                break;
            }
            if self.window.pending_redraw.take() {
                self.window.do_render()?;
            }
        }
        Ok(())
    }

    fn new_event_loop_proxy(&self) -> Option<Box<dyn i_slint_core::platform::EventLoopProxy>> {
        Some(Box::new(AndroidEventLoopProxy {
            event_queue: self.window.event_queue.clone(),
            waker: self.app.create_waker(),
        }))
    }

    fn set_clipboard_text(&self, text: &str, clipboard: Clipboard) {
        if clipboard == Clipboard::DefaultClipboard {
            self.window
                .java_helper
                .set_clipboard(text)
                .unwrap_or_else(|e| javahelper::print_jni_error(&self.app, e));
        }
    }

    fn clipboard_text(&self, clipboard: Clipboard) -> Option<String> {
        if clipboard == Clipboard::DefaultClipboard {
            self.window
                .java_helper
                .get_clipboard()
                .unwrap_or_else(|e| javahelper::print_jni_error(&self.app, e))
        } else {
            None
        }
    }

    fn bind_context(&self, ctx: i_slint_core::SlintContextWeak, _: i_slint_core::InternalToken) {
        let _ = self.context.set(ctx.clone());
        let ctx = ctx.upgrade().expect("bind_context called while the SlintContext is still alive");
        let night_mode = self
            .window
            .java_helper
            .color_scheme()
            .unwrap_or_else(|e| javahelper::print_jni_error(&self.app, e));
        self.window.java_helper.set_system_colors(&ctx, night_mode);
        self.window.java_helper.set_motion_preference(&ctx);
        if let Ok(scale) = self.window.java_helper.font_scale()
            && let Some(size) = javahelper::font_scale_to_logical_length(scale)
        {
            ctx.set_platform_default_font_size(Some(size));
        }
    }

    fn long_press_interval(&self, _: i_slint_core::InternalToken) -> Duration {
        self.window.java_helper.long_press_timeout().unwrap_or(Duration::from_millis(500))
    }
}

enum Event {
    Quit,
    Other(Box<dyn FnOnce() + Send + 'static>),
}

type EventQueue = Arc<Mutex<Vec<Event>>>;

struct AndroidEventLoopProxy {
    event_queue: EventQueue,
    waker: android_activity::AndroidAppWaker,
}

impl i_slint_core::platform::EventLoopProxy for AndroidEventLoopProxy {
    fn quit_event_loop(&self) -> Result<(), EventLoopError> {
        self.event_queue.lock().unwrap().push(Event::Quit);
        self.waker.wake();
        Ok(())
    }

    fn invoke_from_event_loop(
        &self,
        event: Box<dyn FnOnce() + Send>,
    ) -> Result<(), EventLoopError> {
        self.event_queue.lock().unwrap().push(Event::Other(event));
        self.waker.wake();
        Ok(())
    }
}

pub fn set_requested_graphics_api(
    requested_graphics_api: Option<i_slint_core::graphics::RequestedGraphicsAPI>,
) -> Result<(), PlatformError> {
    let Some(adapter) = CURRENT_WINDOW.with_borrow(|x| x.upgrade()) else {
        return Err(format!("On Android a graphics API for Slint can only be requested after calling slint::android::init()").into());
    };
    adapter.set_requested_graphics_api(requested_graphics_api);
    Ok(())
}
