package com.raggedybluebox.gtamissions;

import android.app.NativeActivity;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.PixelFormat;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.view.MotionEvent;
import android.view.SurfaceView;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;

import org.maplibre.android.MapLibre;
import org.maplibre.android.camera.CameraPosition;
import org.maplibre.android.camera.CameraUpdateFactory;
import org.maplibre.android.geometry.LatLng;
import org.maplibre.android.maps.MapLibreMap;
import org.maplibre.android.maps.MapLibreMapOptions;
import org.maplibre.android.maps.MapView;
import org.maplibre.android.maps.Style;
import org.maplibre.android.maps.UiSettings;
import org.maplibre.android.style.expressions.Expression;
import org.maplibre.android.style.layers.CircleLayer;
import org.maplibre.android.style.layers.PropertyFactory;
import org.maplibre.android.style.layers.SymbolLayer;
import org.maplibre.android.style.sources.GeoJsonSource;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// NativeActivity subclass: remembers the latest intent (share
// links) and hosts the MapLibre MapView UNDER the translucent
// Slint surface (v0.3.34 MapLibre arc). All UI, sessions, live
// links and pin logic stay in Rust/Slint; this class is the
// map engine bridge only. Touch reaches Rust first
// (NativeActivity AInputQueue bypasses Java dispatch), Rust
// classifies gestures (one touch, one tap = pin; anything
// else never drops a pin) and forwards map gestures here via
// JNI as synthesized MotionEvents so MapLibre's own detectors
// give photo-smooth pan/pinch/double-tap.
//
// v0.3.36 gesture fixes (Yaro's phone): (1) double-tap
// zoom sometimes zoomed OUT briefly then in — two owners
// were zooming at once: MapLibre's native double-tap /
// quick-zoom detectors (fed by the forwarded tap pairs)
// AND Rust's armed double-tap + zoom-drag. Native
// double-tap and quick-zoom are now DISABLED; Rust is the
// single owner of double-tap zoom (monotonic animate) and
// one-finger zoom-drag. Pinch stays native. (2) Pinch felt
// removed: Slint's single-pointer TouchArea cancels when
// the second finger lands, and that forwarded CANCEL
// killed the pinch stream in the old state machine, which
// then dropped every MOVE. Rust suppresses single-touch
// forwards while multi-touch forwards, and GestureStream
// recovers from inconsistent streams instead of dropping
// the gesture.
//
// v0.3.35 crash fix: Yaro's real phone crashed specifically
// while zooming (Ramus emulator passed). Suspects, all fixed
// here: (1) pinch drove a per-event animateCamera(zoomBy, 0)
// flood instead of native multi-touch forwarding — pinch now
// forwards the real two-pointer MotionEvent sequence;
// (2) synthesized event streams could be inconsistent
// (UP/CANCEL/POINTER_* with no matching DOWN, duplicate
// DOWN) and any exception inside a posted runnable crashed
// the app — a gesture state machine now sanitizes the
// stream and every entry point is try/catch guarded;
// (3) NaN/Infinity/huge camera values are clamped before
// they reach native code; (4) MapLibre/Vulkan init failure
// reports mapFailed so Rust falls back to the CPU vector
// renderer instead of crash-looping.
public class QuestDropActivity extends NativeActivity {
    private static final String TAG = "QuestDropMap";
    private MapView mapView;
    private MapLibreMap map;
    private static volatile MapView staticMapView;
    private static volatile QuestDropActivity staticActivity;
    private static long touchDownTime = 0;
    private boolean night = true;
    private String pinsJson = "{\"type\":\"FeatureCollection\",\"features\":[]}";
    private final Handler handler = new Handler(Looper.getMainLooper());

    public static volatile double camLat = 25.7900;
    public static volatile double camLon = -80.1300;
    public static volatile double camZoom = 15.0;
    public static volatile boolean mapReady = false;
    // v0.3.35: Rust polls this; true = degrade to CPU map.
    public static volatile boolean mapFailed = false;

    // v0.3.36 synthesized-gesture stream sanitizer (main
    // thread only). Pure logic in GestureStream, sequence-
    // tested on the desktop JVM by the build script.
    private static final GestureStream gestureStream = new GestureStream();
    // Coalesced one-finger zoom-drag delta (main thread only).
    private double pendingZoomDelta = 0.0;
    private float pendingZoomFx = 0.5f;
    private float pendingZoomFy = 0.5f;
    private boolean zoomFlushScheduled = false;

    private static float saneFrac(float v) {
        return Float.isFinite(v) ? Math.max(0f, Math.min(1f, v)) : 0.5f;
    }
    private static double sane(double v, double lo, double hi, double fallback) {
        return Double.isFinite(v) ? Math.max(lo, Math.min(hi, v)) : fallback;
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        try {
            // Vulkan preflight: the Vulkan SDK variant needs
            // a real Vulkan driver. No driver = graceful CPU
            // fallback, never a native crash on zoom.
            boolean hasVulkan = getPackageManager().hasSystemFeature(
                    PackageManager.FEATURE_VULKAN_HARDWARE_VERSION, 0x400003);
            if (!hasVulkan) {
                Log.e(TAG, "no Vulkan 1.0.3+ hardware feature; CPU map fallback");
                mapFailed = true;
            } else {
                MapLibre.getInstance(this);
            }
        } catch (Throwable t) {
            Log.e(TAG, "MapLibre init failed; CPU map fallback", t);
            mapFailed = true;
        }
        super.onCreate(savedInstanceState);
        setIntent(getIntent());
        staticActivity = this;
        if (mapFailed) return;
        try {
            MapLibreMapOptions options = MapLibreMapOptions.createFromAttributes(this)
                    .textureMode(false)
                    .camera(new CameraPosition.Builder()
                            .target(new LatLng(camLat, camLon))
                            .zoom(camZoom)
                            .build());
            mapView = new MapView(this, options);
            staticMapView = mapView;
            ViewGroup decor = (ViewGroup) getWindow().getDecorView();
            decor.addView(mapView, 0, new FrameLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    ViewGroup.LayoutParams.MATCH_PARENT));
            makeNativeSurfaceTranslucent(decor);
            mapView.onCreate(savedInstanceState);
            mapView.getMapAsync(m -> {
                try {
                    map = m;
                    UiSettings ui = map.getUiSettings();
                    ui.setRotateGesturesEnabled(false);
                    ui.setTiltGesturesEnabled(false);
                    // v0.3.36 single zoom owner: Rust handles
                    // double-tap zoom + one-finger zoom-drag;
                    // MapLibre's native double-tap/quick-zoom
                    // detectors double-handled the forwarded
                    // tap pairs (zoom out blip, then in).
                    // Pinch (zoom gestures) stays native.
                    ui.setDoubleTapGesturesEnabled(false);
                    ui.setQuickZoomGesturesEnabled(false);
                    ui.setZoomGesturesEnabled(true);
                    ui.setScrollGesturesEnabled(true);
                    ui.setCompassEnabled(false);
                    ui.setLogoEnabled(false);
                    ui.setAttributionEnabled(false);
                    map.setMinZoomPreference(3.0);
                    map.setMaxZoomPreference(19.0);
                    mapView.addOnDidFailLoadingMapListener(error ->
                            Log.e(TAG, "map load failed: " + error));
                    map.addOnCameraMoveListener(this::publishCamera);
                    map.addOnCameraIdleListener(this::publishCamera);
                    loadStyle(night);
                    mapReady = true;
                    publishCamera();
                    Log.i(TAG, "map ready");
                } catch (Throwable t) {
                    Log.e(TAG, "map async init failed; CPU map fallback", t);
                    mapFailed = true;
                    mapReady = false;
                }
            });
        } catch (Throwable t) {
            Log.e(TAG, "MapView creation failed; CPU map fallback", t);
            mapFailed = true;
            mapReady = false;
        }
    }

    private void publishCamera() {
        try {
            if (map == null) return;
            CameraPosition c = map.getCameraPosition();
            if (c.target != null) {
                camLat = c.target.getLatitude();
                camLon = c.target.getLongitude();
            }
            camZoom = c.zoom;
        } catch (Throwable t) {
            Log.e(TAG, "publishCamera failed", t);
        }
    }

    private boolean styleLoadedOnce = false;
    private void loadStyle(boolean nightTheme) {
        try {
            if (map == null) return;
            if (styleLoadedOnce && night == nightTheme) return;
            styleLoadedOnce = true;
            night = nightTheme;
            String json = readAsset(nightTheme ? "vice-night.json" : "vice-day.json");
            map.setStyle(new Style.Builder().fromJson(json), style -> {
                try {
                    addPinLayers(style);
                    Log.i(TAG, "style loaded night=" + nightTheme);
                } catch (Throwable t) {
                    Log.e(TAG, "addPinLayers failed", t);
                }
            });
        } catch (Throwable t) {
            Log.e(TAG, "loadStyle failed", t);
        }
    }

    private void addPinLayers(Style style) {
        if (style.getSource("qd-pins") == null) {
            style.addSource(new GeoJsonSource("qd-pins", pinsJson));
        }
        if (style.getLayer("qd-pin-halo") == null) {
            style.addLayer(new CircleLayer("qd-pin-halo", "qd-pins").withProperties(
                    PropertyFactory.circleRadius(17f),
                    PropertyFactory.circleColor(Expression.get("color")),
                    PropertyFactory.circleOpacity(0.35f)));
        }
        if (style.getLayer("qd-pin") == null) {
            style.addLayer(new CircleLayer("qd-pin", "qd-pins").withProperties(
                    PropertyFactory.circleRadius(12f),
                    PropertyFactory.circleColor(Expression.get("color")),
                    PropertyFactory.circleOpacity(Expression.get("opacity")),
                    PropertyFactory.circleStrokeWidth(3.5f),
                    PropertyFactory.circleStrokeColor("#FFFFFF")));
        }
        if (style.getLayer("qd-pin-label") == null) {
            style.addLayer(new SymbolLayer("qd-pin-label", "qd-pins").withProperties(
                    PropertyFactory.textField(Expression.get("label")),
                    PropertyFactory.textSize(11f),
                    PropertyFactory.textColor("#FFFFFF"),
                    PropertyFactory.textHaloColor("#1A0B2E"),
                    PropertyFactory.textHaloWidth(1.4f),
                    PropertyFactory.textAllowOverlap(true),
                    PropertyFactory.textIgnorePlacement(true)));
        }
    }

    private String readAsset(String name) {
        try (BufferedReader r = new BufferedReader(new InputStreamReader(
                getAssets().open(name), StandardCharsets.UTF_8))) {
            StringBuilder sb = new StringBuilder();
            String line;
            while ((line = r.readLine()) != null) sb.append(line);
            return sb.toString();
        } catch (Exception e) {
            Log.e(TAG, "readAsset failed " + name, e);
            return "{}";
        }
    }

    private void makeNativeSurfaceTranslucent(View v) {
        if (v instanceof SurfaceView && v != mapView) {
            SurfaceView sv = (SurfaceView) v;
            sv.getHolder().setFormat(PixelFormat.TRANSLUCENT);
            sv.setZOrderOnTop(true);
        } else if (v instanceof ViewGroup && v != mapView) {
            ViewGroup g = (ViewGroup) v;
            for (int i = 0; i < g.getChildCount(); i++) {
                makeNativeSurfaceTranslucent(g.getChildAt(i));
            }
        }
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
    }

    // v0.3.36: dispatch synthesized events through the
    // GestureStream sanitizer. Inconsistent sequences are
    // recovered (see GestureStream), never allowed to kill
    // a pinch mid-gesture or crash the app.
    private static void dispatchSanitized(MapView mv, int maskedAction,
                                          int actionIndex, int count,
                                          float[] xs, float[] ys) {
        try {
            if (mv == null || mv.getWidth() <= 0 || mv.getHeight() <= 0) return;
            int[] actions = gestureStream.decide(maskedAction);
            for (int act : actions) {
                dispatchOne(mv, act, actionIndex, xs, ys);
            }
        } catch (Throwable t) {
            // A gesture must never crash the app.
            Log.e(TAG, "dispatchSanitized failed action=" + maskedAction, t);
            gestureStream.reset();
        }
    }

    private static void dispatchOne(MapView mv, int maskedAction,
                                    int actionIndex, float[] xs, float[] ys) {
        long now = android.os.SystemClock.uptimeMillis();
        if (maskedAction == MotionEvent.ACTION_DOWN) {
            touchDownTime = now;
        }
        if (touchDownTime <= 0 || touchDownTime > now) touchDownTime = now;
        int count = GestureStream.countFor(maskedAction, gestureStream.state());
        MotionEvent.PointerProperties[] props =
                new MotionEvent.PointerProperties[count];
        MotionEvent.PointerCoords[] coords =
                new MotionEvent.PointerCoords[count];
        for (int i = 0; i < count; i++) {
            props[i] = new MotionEvent.PointerProperties();
            props[i].id = i;
            props[i].toolType = MotionEvent.TOOL_TYPE_FINGER;
            coords[i] = new MotionEvent.PointerCoords();
            coords[i].x = saneFrac(xs[Math.min(i, xs.length - 1)]) * mv.getWidth();
            coords[i].y = saneFrac(ys[Math.min(i, ys.length - 1)]) * mv.getHeight();
            coords[i].pressure = 1f;
            coords[i].size = 1f;
        }
        int action = maskedAction;
        if (maskedAction == MotionEvent.ACTION_POINTER_DOWN) {
            action = maskedAction | (1 << MotionEvent.ACTION_POINTER_INDEX_SHIFT);
        } else if (maskedAction == MotionEvent.ACTION_POINTER_UP) {
            int idx = Math.max(0, Math.min(1, actionIndex));
            action = maskedAction | (idx << MotionEvent.ACTION_POINTER_INDEX_SHIFT);
        }
        MotionEvent ev = MotionEvent.obtain(touchDownTime, now, action, count,
                props, coords, 0, 0, 1f, 1f, 0, 0, 0, 0);
        try {
            mv.dispatchTouchEvent(ev);
        } finally {
            ev.recycle();
        }
    }

    public static void forwardTouch(int action, float fx, float fy) {
        MapView mv = staticMapView;
        if (mv == null || mapFailed) return;
        mv.post(() -> {
            int act;
            switch (action) {
                case 0: act = MotionEvent.ACTION_DOWN; break;
                case 1: act = MotionEvent.ACTION_UP; break;
                case 3: act = MotionEvent.ACTION_CANCEL; break;
                default: act = MotionEvent.ACTION_MOVE; break;
            }
            dispatchSanitized(mv, act, 0, 1,
                    new float[]{fx, fx}, new float[]{fy, fy});
        });
    }

    public static void forwardMultiTouch(int maskedAction, int actionIndex,
                                         float fx0, float fy0, float fx1, float fy1,
                                         int pointerCount) {
        MapView mv = staticMapView;
        if (mv == null || mapFailed) return;
        mv.post(() -> dispatchSanitized(mv, maskedAction, actionIndex,
                Math.max(1, Math.min(2, pointerCount)),
                new float[]{fx0, fx1}, new float[]{fy0, fy1}));
    }

    public static void setTheme(boolean nightTheme) {
        QuestDropActivity a = staticActivity;
        if (a == null) return;
        a.handler.post(() -> a.loadStyle(nightTheme));
    }

    public static void flyTo(double lat, double lon, double zoom) {
        QuestDropActivity a = staticActivity;
        if (a == null) return;
        double la = sane(lat, -85, 85, camLat);
        double lo = sane(lon, -180, 180, camLon);
        double z = sane(zoom, 3, 19, camZoom);
        a.handler.post(() -> {
            try {
                if (a.map == null) return;
                a.map.animateCamera(CameraUpdateFactory.newCameraPosition(
                        new CameraPosition.Builder()
                                .target(new LatLng(la, lo)).zoom(z).build()), 650);
            } catch (Throwable t) {
                Log.e(TAG, "flyTo failed", t);
            }
        });
    }

    public static void moveTo(double lat, double lon, double zoom) {
        QuestDropActivity a = staticActivity;
        if (a == null) return;
        double la = sane(lat, -85, 85, camLat);
        double lo = sane(lon, -180, 180, camLon);
        double z = sane(zoom, 3, 19, camZoom);
        a.handler.post(() -> {
            try {
                if (a.map == null) return;
                a.map.moveCamera(CameraUpdateFactory.newCameraPosition(
                        new CameraPosition.Builder()
                                .target(new LatLng(la, lo)).zoom(z).build()));
                a.publishCamera();
            } catch (Throwable t) {
                Log.e(TAG, "moveTo failed", t);
            }
        });
    }

    // v0.3.35: one-finger double-tap-drag zoom only (pinch is
    // native multi-touch now). Deltas coalesce to one
    // moveCamera per frame — no animateCamera(..., 0) flood.
    public static void zoomBy(double zoomDelta, float fx, float fy) {
        QuestDropActivity a = staticActivity;
        if (a == null || mapFailed) return;
        double d = sane(zoomDelta, -0.5, 0.5, 0.0);
        if (d == 0.0) return;
        a.handler.post(() -> {
            try {
                a.pendingZoomDelta = sane(a.pendingZoomDelta + d, -1.0, 1.0, 0.0);
                a.pendingZoomFx = saneFrac(fx);
                a.pendingZoomFy = saneFrac(fy);
                if (a.zoomFlushScheduled) return;
                a.zoomFlushScheduled = true;
                a.handler.postDelayed(() -> {
                    a.zoomFlushScheduled = false;
                    double delta = a.pendingZoomDelta;
                    a.pendingZoomDelta = 0.0;
                    try {
                        if (a.map == null || a.mapView == null || delta == 0.0) return;
                        // setZoom(zoom, focal, 0): the gesture
                        // path's own API — anchor stays fixed,
                        // duration 0 legal. (animateCamera
                        // with 0 throws IllegalArgumentException:
                        // the v0.3.34 zoom crash, bytecode-proven
                        // in the 13.8.0 AAR. CameraUpdateFactory
                        // .zoomBy would also recenter on the
                        // focal point every event.)
                        android.graphics.PointF p = new android.graphics.PointF(
                                a.pendingZoomFx * a.mapView.getWidth(),
                                a.pendingZoomFy * a.mapView.getHeight());
                        double target = sane(a.map.getZoom() + delta, 3, 19, a.map.getZoom());
                        a.map.setZoom(target, p, 0);
                        a.publishCamera();
                    } catch (Throwable t) {
                        Log.e(TAG, "zoomBy flush failed", t);
                    }
                }, 16);
            } catch (Throwable t) {
                Log.e(TAG, "zoomBy failed", t);
            }
        });
    }

    // v0.3.36: Rust-owned double-tap zoom. One monotonic
    // camera animation to the focal target — no native
    // detector competing, no reverse blip.
    public static void zoomAnimate(double lat, double lon, double zoom, int durationMs) {
        QuestDropActivity a = staticActivity;
        if (a == null || mapFailed) return;
        double la = sane(lat, -85, 85, camLat);
        double lo = sane(lon, -180, 180, camLon);
        double z = sane(zoom, 3, 19, camZoom);
        int dur = Math.max(1, Math.min(1000, durationMs));
        a.handler.post(() -> {
            try {
                if (a.map == null) return;
                a.map.animateCamera(CameraUpdateFactory.newCameraPosition(
                        new CameraPosition.Builder()
                                .target(new LatLng(la, lo)).zoom(z).build()), dur);
            } catch (Throwable t) {
                Log.e(TAG, "zoomAnimate failed", t);
            }
        });
    }

    // v0.3.36: one-finger zoom-drag release settle —
    // animate to the exact whole zoom anchored at the tap,
    // so sub-step drift returns smoothly instead of leaving
    // the camera zoomed out a blip.
    public static void zoomSettle(double zoom, float fx, float fy) {
        QuestDropActivity a = staticActivity;
        if (a == null || mapFailed) return;
        double z = sane(zoom, 3, 19, camZoom);
        a.handler.post(() -> {
            try {
                if (a.map == null || a.mapView == null) return;
                android.graphics.PointF p = new android.graphics.PointF(
                        saneFrac(fx) * a.mapView.getWidth(),
                        saneFrac(fy) * a.mapView.getHeight());
                a.map.setZoom(z, p, 180);
                a.publishCamera();
            } catch (Throwable t) {
                Log.e(TAG, "zoomSettle failed", t);
            }
        });
    }

    public static void setPins(String json) {
        QuestDropActivity a = staticActivity;
        if (a == null || json == null) return;
        a.handler.post(() -> {
            try {
                a.pinsJson = json;
                if (a.map == null) return;
                Style s = a.map.getStyle();
                if (s == null) return;
                GeoJsonSource src = s.getSourceAs("qd-pins");
                if (src != null) src.setGeoJson(json);
                else a.addPinLayers(s);
            } catch (Throwable t) {
                Log.e(TAG, "setPins failed", t);
            }
        });
    }

    public static double[] unproject(float fx, float fy) {
        // Projection must run on the main thread; post +
        // latch; caller is never the main thread.
        QuestDropActivity a = staticActivity;
        if (a == null || a.map == null || a.mapView == null || mapFailed) return null;
        final double[][] out = new double[1][];
        java.util.concurrent.CountDownLatch latch =
                new java.util.concurrent.CountDownLatch(1);
        a.handler.post(() -> {
            try {
                android.graphics.PointF p = new android.graphics.PointF(
                        saneFrac(fx) * a.mapView.getWidth(),
                        saneFrac(fy) * a.mapView.getHeight());
                LatLng ll = a.map.getProjection().fromScreenLocation(p);
                if (ll != null && Double.isFinite(ll.getLatitude())
                        && Double.isFinite(ll.getLongitude())) {
                    out[0] = new double[]{ll.getLatitude(), ll.getLongitude()};
                }
            } catch (Throwable t) {
                Log.e(TAG, "unproject failed", t);
            } finally {
                latch.countDown();
            }
        });
        try {
            latch.await(500, java.util.concurrent.TimeUnit.MILLISECONDS);
        } catch (InterruptedException e) {
            return null;
        }
        return out[0];
    }

    @Override protected void onStart() {
        super.onStart();
        try { if (mapView != null) mapView.onStart(); }
        catch (Throwable t) { Log.e(TAG, "mapView.onStart failed", t); }
    }
    @Override protected void onResume() {
        super.onResume();
        try { if (mapView != null) mapView.onResume(); }
        catch (Throwable t) { Log.e(TAG, "mapView.onResume failed", t); }
    }
    @Override protected void onPause() {
        try { if (mapView != null) mapView.onPause(); }
        catch (Throwable t) { Log.e(TAG, "mapView.onPause failed", t); }
        gestureStream.reset();
        super.onPause();
    }
    @Override protected void onStop() {
        try { if (mapView != null) mapView.onStop(); }
        catch (Throwable t) { Log.e(TAG, "mapView.onStop failed", t); }
        super.onStop();
    }
    @Override protected void onDestroy() {
        try { if (mapView != null) mapView.onDestroy(); }
        catch (Throwable t) { Log.e(TAG, "mapView.onDestroy failed", t); }
        staticMapView = null;
        staticActivity = null;
        mapReady = false;
        gestureStream.reset();
        super.onDestroy();
    }
    @Override public void onLowMemory() {
        super.onLowMemory();
        try { if (mapView != null) mapView.onLowMemory(); }
        catch (Throwable t) { Log.e(TAG, "mapView.onLowMemory failed", t); }
    }
}
