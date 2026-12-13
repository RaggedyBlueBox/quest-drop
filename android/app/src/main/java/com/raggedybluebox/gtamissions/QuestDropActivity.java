package com.raggedybluebox.gtamissions;

import android.app.NativeActivity;
import android.content.Intent;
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
import org.maplibre.android.offline.OfflineManager;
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

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        MapLibre.getInstance(this);
        super.onCreate(savedInstanceState);
        setIntent(getIntent());
        staticActivity = this;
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
            map = m;
            UiSettings ui = map.getUiSettings();
            ui.setRotateGesturesEnabled(false);
            ui.setTiltGesturesEnabled(false);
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
        });
    }

    private void publishCamera() {
        if (map == null) return;
        CameraPosition c = map.getCameraPosition();
        if (c.target != null) {
            camLat = c.target.getLatitude();
            camLon = c.target.getLongitude();
        }
        camZoom = c.zoom;
    }

    private boolean styleLoadedOnce = false;
    private void loadStyle(boolean nightTheme) {
        if (map == null) return;
        if (styleLoadedOnce && night == nightTheme) return;
        styleLoadedOnce = true;
        night = nightTheme;
        String json = readAsset(nightTheme ? "vice-night.json" : "vice-day.json");
        map.setStyle(new Style.Builder().fromJson(json), style -> {
            addPinLayers(style);
            Log.i(TAG, "style loaded night=" + nightTheme);
        });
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

    public static void forwardTouch(int action, float fx, float fy) {
        MapView mv = staticMapView;
        if (mv == null) return;
        mv.post(() -> {
            float px = fx * mv.getWidth();
            float py = fy * mv.getHeight();
            long now = android.os.SystemClock.uptimeMillis();
            int act;
            switch (action) {
                case 0: act = MotionEvent.ACTION_DOWN; touchDownTime = now; break;
                case 1: act = MotionEvent.ACTION_UP; break;
                case 3: act = MotionEvent.ACTION_CANCEL; break;
                default: act = MotionEvent.ACTION_MOVE; break;
            }
            MotionEvent ev = MotionEvent.obtain(touchDownTime, now, act, px, py, 0);
            mv.dispatchTouchEvent(ev);
            ev.recycle();
        });
    }

    public static void forwardMultiTouch(int maskedAction, int actionIndex,
                                         float fx0, float fy0, float fx1, float fy1,
                                         int pointerCount) {
        MapView mv = staticMapView;
        if (mv == null) return;
        mv.post(() -> {
            long now = android.os.SystemClock.uptimeMillis();
            if (maskedAction == MotionEvent.ACTION_DOWN) touchDownTime = now;
            int count = Math.max(1, Math.min(2, pointerCount));
            MotionEvent.PointerProperties[] props = new MotionEvent.PointerProperties[count];
            MotionEvent.PointerCoords[] coords = new MotionEvent.PointerCoords[count];
            float[][] frac = {{fx0, fy0}, {fx1, fy1}};
            for (int i = 0; i < count; i++) {
                props[i] = new MotionEvent.PointerProperties();
                props[i].id = i;
                props[i].toolType = MotionEvent.TOOL_TYPE_FINGER;
                coords[i] = new MotionEvent.PointerCoords();
                coords[i].x = frac[i][0] * mv.getWidth();
                coords[i].y = frac[i][1] * mv.getHeight();
                coords[i].pressure = 1f;
                coords[i].size = 1f;
            }
            int action = maskedAction;
            if (maskedAction == MotionEvent.ACTION_POINTER_DOWN
                    || maskedAction == MotionEvent.ACTION_POINTER_UP) {
                action = maskedAction | (actionIndex << MotionEvent.ACTION_POINTER_INDEX_SHIFT);
            }
            MotionEvent ev = MotionEvent.obtain(touchDownTime, now, action, count,
                    props, coords, 0, 0, 1f, 1f, 0, 0, 0, 0);
            mv.dispatchTouchEvent(ev);
            ev.recycle();
        });
    }

    public static void setTheme(boolean nightTheme) {
        QuestDropActivity a = staticActivity;
        if (a == null) return;
        a.handler.post(() -> a.loadStyle(nightTheme));
    }

    public static void flyTo(double lat, double lon, double zoom) {
        QuestDropActivity a = staticActivity;
        if (a == null) return;
        a.handler.post(() -> {
            if (a.map == null) return;
            a.map.animateCamera(CameraUpdateFactory.newCameraPosition(
                    new CameraPosition.Builder()
                            .target(new LatLng(lat, lon)).zoom(zoom).build()), 650);
        });
    }

    public static void moveTo(double lat, double lon, double zoom) {
        QuestDropActivity a = staticActivity;
        if (a == null) return;
        a.handler.post(() -> {
            if (a.map == null) return;
            a.map.moveCamera(CameraUpdateFactory.newCameraPosition(
                    new CameraPosition.Builder()
                            .target(new LatLng(lat, lon)).zoom(zoom).build()));
            a.publishCamera();
        });
    }

    public static void zoomBy(double zoomDelta, float fx, float fy) {
        QuestDropActivity a = staticActivity;
        if (a == null) return;
        a.handler.post(() -> {
            if (a.map == null || a.mapView == null) return;
            android.graphics.Point p = new android.graphics.Point(
                    (int) (fx * a.mapView.getWidth()), (int) (fy * a.mapView.getHeight()));
            a.map.animateCamera(CameraUpdateFactory.zoomBy(zoomDelta, p), 0);
            a.publishCamera();
        });
    }

    public static void setPins(String json) {
        QuestDropActivity a = staticActivity;
        if (a == null) return;
        a.handler.post(() -> {
            a.pinsJson = json;
            if (a.map == null) return;
            Style s = a.map.getStyle();
            if (s == null) return;
            GeoJsonSource src = s.getSourceAs("qd-pins");
            if (src != null) src.setGeoJson(json);
            else a.addPinLayers(s);
        });
    }

    public static double[] unproject(float fx, float fy) {
        // v0.3.34 fix: Projection must run on the main thread;
        // called from the Slint thread it returned stale/wrong
        // coordinates (pins landed far from the tap). Post +
        // latch; caller is never the main thread.
        QuestDropActivity a = staticActivity;
        if (a == null || a.map == null || a.mapView == null) return null;
        final double[][] out = new double[1][];
        java.util.concurrent.CountDownLatch latch =
                new java.util.concurrent.CountDownLatch(1);
        a.handler.post(() -> {
            try {
                android.graphics.PointF p = new android.graphics.PointF(
                        fx * a.mapView.getWidth(), fy * a.mapView.getHeight());
                LatLng ll = a.map.getProjection().fromScreenLocation(p);
                out[0] = new double[]{ll.getLatitude(), ll.getLongitude()};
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

    @Override protected void onStart() { super.onStart(); if (mapView != null) mapView.onStart(); }
    @Override protected void onResume() { super.onResume(); if (mapView != null) mapView.onResume(); }
    @Override protected void onPause() { if (mapView != null) mapView.onPause(); super.onPause(); }
    @Override protected void onStop() { if (mapView != null) mapView.onStop(); super.onStop(); }
    @Override protected void onDestroy() {
        if (mapView != null) mapView.onDestroy();
        staticMapView = null;
        staticActivity = null;
        mapReady = false;
        super.onDestroy();
    }
    @Override public void onLowMemory() { super.onLowMemory(); if (mapView != null) mapView.onLowMemory(); }
}
