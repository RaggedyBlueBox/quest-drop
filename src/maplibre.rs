// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// v0.3.34 MapLibre arc: JNI bridge to QuestDropActivity's
// MapLibre MapView (Vulkan SDK) hosted under the translucent
// Slint surface. Rust owns gesture classification (one touch,
// one tap = pin; second finger poisons every pin path) and
// forwards map gestures as synthesized MotionEvents so
// MapLibre's detectors give photo-smooth pan/pinch/zoom.
// Desktop: no-ops, the CPU vector renderer remains the
// desktop/fallback map.

/// v0.3.35: runtime kill-switch. MapLibre init failure on
/// a real device (Vulkan driver variance) must degrade to
/// the CPU vector renderer, never crash-loop. Java reports
/// failure via the `mapFailed` static; the camera poll
/// flips this off and the UI repaints the CPU map.
static ENABLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(cfg!(target_os = "android"));

pub fn active() -> bool {
    ENABLED.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn disable() {
    ENABLED.store(false, std::sync::atomic::Ordering::Relaxed);
}

/// Pure sanitizers (unit-tested): no NaN/Infinity/huge
/// values ever cross JNI into MapLibre camera calls — a
/// pinch scale of 0/inf or a focal point off-view is a
/// native-crash candidate on real GPU drivers.
pub fn sane_fraction(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.5 }
}

pub fn sane_zoom_delta(v: f64) -> f64 {
    if v.is_finite() { v.clamp(-0.5, 0.5) } else { 0.0 }
}

pub fn sane_zoom(v: f64) -> f64 {
    if v.is_finite() { v.clamp(3.0, 19.0) } else { 15.0 }
}

pub fn sane_lat(v: f64) -> f64 {
    if v.is_finite() { v.clamp(-85.0, 85.0) } else { 25.79 }
}

pub fn sane_lon(v: f64) -> f64 {
    if v.is_finite() { v.clamp(-180.0, 180.0) } else { -80.13 }
}

#[cfg(target_os = "android")]
macro_rules! jni_static {
    ($method:literal, $sig:literal, [$($arg:expr),* $(,)?]) => {{
        let ctx = ndk_context::android_context();
        let vm_ptr: *mut jni::sys::JavaVM = ctx.vm().cast();
        if !vm_ptr.is_null() {
            let vm = unsafe { jni::JavaVM::from_raw(vm_ptr) };
            let _ = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
                let class = env.load_class(jni::jni_str!(
                    "com.raggedybluebox.gtamissions.QuestDropActivity"
                ))?;
                let parsed =
                    jni::signature::RuntimeMethodSignature::from_str($sig)?;
                env.call_static_method(
                    &class,
                    jni::jni_str!($method),
                    parsed.method_signature(),
                    &[$($arg),*],
                )?;
                Ok(())
            });
        }
    }};
}

/// Forward single-pointer gesture. action: 0 down 1 up 2 move 3 cancel.
/// Coordinates are window fractions.
pub fn forward_touch(action: i32, fx: f32, fy: f32) {
    let (fx, fy) = (sane_fraction(fx), sane_fraction(fy));
    #[cfg(target_os = "android")]
    {
        use jni::objects::JValue;
        jni_static!("forwardTouch", "(IFF)V", [
            JValue::Int(action),
            JValue::Float(fx),
            JValue::Float(fy),
        ]);
    }
    #[cfg(not(target_os = "android"))]
    let _ = (action, fx, fy);
}

/// Forward multi-pointer event (pinch). masked_action uses
/// MotionEvent values: DOWN 0, UP 1, MOVE 2, CANCEL 3,
/// POINTER_DOWN 5, POINTER_UP 6.
pub fn forward_multi_touch(
    masked_action: i32,
    action_index: i32,
    fx0: f32,
    fy0: f32,
    fx1: f32,
    fy1: f32,
    pointer_count: i32,
) {
    let (fx0, fy0, fx1, fy1) = (
        sane_fraction(fx0),
        sane_fraction(fy0),
        sane_fraction(fx1),
        sane_fraction(fy1),
    );
    let pointer_count = pointer_count.clamp(1, 2);
    let action_index = action_index.clamp(0, pointer_count - 1);
    #[cfg(target_os = "android")]
    {
        use jni::objects::JValue;
        jni_static!("forwardMultiTouch", "(IIFFFFI)V", [
            JValue::Int(masked_action),
            JValue::Int(action_index),
            JValue::Float(fx0),
            JValue::Float(fy0),
            JValue::Float(fx1),
            JValue::Float(fy1),
            JValue::Int(pointer_count),
        ]);
    }
    #[cfg(not(target_os = "android"))]
    let _ = (masked_action, action_index, fx0, fy0, fx1, fy1, pointer_count);
}

pub fn set_theme(night: bool) {
    #[cfg(target_os = "android")]
    {
        use jni::objects::JValue;
        jni_static!("setTheme", "(Z)V", [JValue::Bool(night)]);
    }
    #[cfg(not(target_os = "android"))]
    let _ = night;
}

pub fn fly_to(lat: f64, lon: f64, zoom: f64) {
    let (lat, lon, zoom) = (sane_lat(lat), sane_lon(lon), sane_zoom(zoom));
    #[cfg(target_os = "android")]
    {
        use jni::objects::JValue;
        jni_static!("flyTo", "(DDD)V", [
            JValue::Double(lat),
            JValue::Double(lon),
            JValue::Double(zoom),
        ]);
    }
    #[cfg(not(target_os = "android"))]
    let _ = (lat, lon, zoom);
}

pub fn move_to(lat: f64, lon: f64, zoom: f64) {
    let (lat, lon, zoom) = (sane_lat(lat), sane_lon(lon), sane_zoom(zoom));
    #[cfg(target_os = "android")]
    {
        use jni::objects::JValue;
        jni_static!("moveTo", "(DDD)V", [
            JValue::Double(lat),
            JValue::Double(lon),
            JValue::Double(zoom),
        ]);
    }
    #[cfg(not(target_os = "android"))]
    let _ = (lat, lon, zoom);
}

pub fn zoom_by(delta: f64, fx: f32, fy: f32) {
    let (delta, fx, fy) = (sane_zoom_delta(delta), sane_fraction(fx), sane_fraction(fy));
    if delta == 0.0 { return; }
    #[cfg(target_os = "android")]
    {
        use jni::objects::JValue;
        jni_static!("zoomBy", "(DFF)V", [
            JValue::Double(delta),
            JValue::Float(fx),
            JValue::Float(fy),
        ]);
    }
    #[cfg(not(target_os = "android"))]
    let _ = (delta, fx, fy);
}

/// v0.3.36: Rust-owned double-tap zoom — one monotonic
/// camera animation to the focal target. MapLibre's native
/// double-tap/quick-zoom detectors are disabled in Java so
/// nothing competes (the zoom-out-then-in blip).
pub fn zoom_animate(lat: f64, lon: f64, zoom: f64, duration_ms: i32) {
    let (lat, lon, zoom) = (sane_lat(lat), sane_lon(lon), sane_zoom(zoom));
    let duration_ms = duration_ms.clamp(1, 1000);
    #[cfg(target_os = "android")]
    {
        use jni::objects::JValue;
        jni_static!("zoomAnimate", "(DDDI)V", [
            JValue::Double(lat),
            JValue::Double(lon),
            JValue::Double(zoom),
            JValue::Int(duration_ms),
        ]);
    }
    #[cfg(not(target_os = "android"))]
    let _ = (lat, lon, zoom, duration_ms);
}

/// v0.3.36: one-finger zoom-drag release settle to the
/// exact whole zoom, anchored at the tap fraction.
pub fn zoom_settle(zoom: f64, fx: f32, fy: f32) {
    let (zoom, fx, fy) = (sane_zoom(zoom), sane_fraction(fx), sane_fraction(fy));
    #[cfg(target_os = "android")]
    {
        use jni::objects::JValue;
        jni_static!("zoomSettle", "(DFF)V", [
            JValue::Double(zoom),
            JValue::Float(fx),
            JValue::Float(fy),
        ]);
    }
    #[cfg(not(target_os = "android"))]
    let _ = (zoom, fx, fy);
}

pub fn set_pins_geojson(json: &str) {
    #[cfg(target_os = "android")]
    {
        let ctx = ndk_context::android_context();
        let vm_ptr: *mut jni::sys::JavaVM = ctx.vm().cast();
        if vm_ptr.is_null() {
            return;
        }
        let vm = unsafe { jni::JavaVM::from_raw(vm_ptr) };
        let json = json.to_string();
        let _ = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
            use jni::objects::JValue;
            let class = env.load_class(jni::jni_str!(
                "com.raggedybluebox.gtamissions.QuestDropActivity"
            ))?;
            let parsed = jni::signature::RuntimeMethodSignature::from_str(
                "(Ljava/lang/String;)V",
            )?;
            let jstr = env.new_string(&json)?;
            env.call_static_method(
                &class,
                jni::jni_str!("setPins"),
                parsed.method_signature(),
                &[JValue::Object(jstr.as_ref())],
            )?;
            Ok(())
        });
    }
    #[cfg(not(target_os = "android"))]
    let _ = json;
}

/// Camera (lat, lon, zoom) published by Java, if ready.
pub fn camera() -> Option<(f64, f64, f64)> {
    #[cfg(target_os = "android")]
    {
        let ctx = ndk_context::android_context();
        let vm_ptr: *mut jni::sys::JavaVM = ctx.vm().cast();
        if vm_ptr.is_null() {
            return None;
        }
        let vm = unsafe { jni::JavaVM::from_raw(vm_ptr) };
        vm.attach_current_thread(|env| -> Result<Option<(f64, f64, f64)>, jni::errors::Error> {
            let class = env.load_class(jni::jni_str!(
                "com.raggedybluebox.gtamissions.QuestDropActivity"
            ))?;
            let ready = env
                .get_static_field(&class, jni::jni_str!("mapReady"), jni::signature::RuntimeFieldSignature::from_str("Z")?.field_signature())?
                .z()?;
            if !ready {
                return Ok(None);
            }
            let lat = env
                .get_static_field(&class, jni::jni_str!("camLat"), jni::signature::RuntimeFieldSignature::from_str("D")?.field_signature())?
                .d()?;
            let lon = env
                .get_static_field(&class, jni::jni_str!("camLon"), jni::signature::RuntimeFieldSignature::from_str("D")?.field_signature())?
                .d()?;
            let zoom = env
                .get_static_field(&class, jni::jni_str!("camZoom"), jni::signature::RuntimeFieldSignature::from_str("D")?.field_signature())?
                .d()?;
            Ok(Some((lat, lon, zoom)))
        })
        .ok()
        .flatten()
    }
    #[cfg(not(target_os = "android"))]
    None
}

/// Unproject window fraction to (lat, lon) via MapLibre.
pub fn unproject(fx: f32, fy: f32) -> Option<(f64, f64)> {
    let (fx, fy) = (sane_fraction(fx), sane_fraction(fy));
    #[cfg(target_os = "android")]
    {
        let ctx = ndk_context::android_context();
        let vm_ptr: *mut jni::sys::JavaVM = ctx.vm().cast();
        if vm_ptr.is_null() {
            return None;
        }
        let vm = unsafe { jni::JavaVM::from_raw(vm_ptr) };
        vm.attach_current_thread(|env| -> Result<Option<(f64, f64)>, jni::errors::Error> {
            use jni::objects::JValue;
            let class = env.load_class(jni::jni_str!(
                "com.raggedybluebox.gtamissions.QuestDropActivity"
            ))?;
            let parsed =
                jni::signature::RuntimeMethodSignature::from_str("(FF)[D")?;
            let arr = env
                .call_static_method(
                    &class,
                    jni::jni_str!("unproject"),
                    parsed.method_signature(),
                    &[JValue::Float(fx), JValue::Float(fy)],
                )?
                .l()?;
            if arr.is_null() {
                return Ok(None);
            }
            let arr = env.cast_local::<jni::objects::JDoubleArray>(arr)?;
            let mut buf = [0f64; 2];
            arr.get_region(env, 0, &mut buf)?;
            Ok(Some((buf[0], buf[1])))
        })
        .ok()
        .flatten()
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (fx, fy);
        None
    }
}

/// True when Java reported MapLibre init/style failure.
pub fn check_failed() -> bool {
    #[cfg(target_os = "android")]
    {
        let ctx = ndk_context::android_context();
        let vm_ptr: *mut jni::sys::JavaVM = ctx.vm().cast();
        if vm_ptr.is_null() {
            return false;
        }
        let vm = unsafe { jni::JavaVM::from_raw(vm_ptr) };
        vm.attach_current_thread(|env| -> Result<bool, jni::errors::Error> {
            let class = env.load_class(jni::jni_str!(
                "com.raggedybluebox.gtamissions.QuestDropActivity"
            ))?;
            env.get_static_field(
                &class,
                jni::jni_str!("mapFailed"),
                jni::signature::RuntimeFieldSignature::from_str("Z")?.field_signature(),
            )?
            .z()
        })
        .unwrap_or(false)
    }
    #[cfg(not(target_os = "android"))]
    false
}

/// GeoJSON for quest pins + draft pin. Colours match the
/// Slint type palette; done pins dimmed; draft is pink gift.
pub fn pins_geojson(pins: &[(f64, f64, &str, f64, &str)]) -> String {
    let mut features = String::new();
    for (i, (lat, lon, color, opacity, label)) in pins.iter().enumerate() {
        if i > 0 {
            features.push(',');
        }
        features.push_str(&format!(
            "{{\"type\":\"Feature\",\"geometry\":{{\"type\":\"Point\",\"coordinates\":[{lon:.7},{lat:.7}]}},\"properties\":{{\"color\":\"{color}\",\"opacity\":{opacity:.2},\"label\":{}}}}}",
            serde_json::to_string(label).unwrap_or_else(|_| "\"\"".into())
        ));
    }
    format!("{{\"type\":\"FeatureCollection\",\"features\":[{features}]}}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizers_reject_non_finite_and_clamp() {
        assert_eq!(sane_fraction(f32::NAN), 0.5);
        assert_eq!(sane_fraction(f32::INFINITY), 0.5);
        assert_eq!(sane_fraction(1.7), 1.0);
        assert_eq!(sane_fraction(-0.2), 0.0);
        assert_eq!(sane_zoom_delta(f64::INFINITY), 0.0);
        assert_eq!(sane_zoom_delta(f64::NAN), 0.0);
        assert_eq!(sane_zoom_delta(9.0), 0.5);
        assert_eq!(sane_zoom_delta(-9.0), -0.5);
        assert_eq!(sane_zoom(99.0), 19.0);
        assert_eq!(sane_zoom(f64::NAN), 15.0);
        assert_eq!(sane_lat(999.0), 85.0);
        assert_eq!(sane_lon(f64::NEG_INFINITY), -80.13);
    }

    #[test]
    fn pins_geojson_shape() {
        let j = pins_geojson(&[(25.79, -80.13, "#FF2E7E", 1.0, "1")]);
        let v: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v["features"][0]["geometry"]["coordinates"][0], -80.13);
        assert_eq!(v["features"][0]["properties"]["color"], "#FF2E7E");
    }
}
