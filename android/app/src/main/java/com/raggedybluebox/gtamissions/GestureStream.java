package com.raggedybluebox.gtamissions;

// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// v0.3.36: synthesized-gesture stream sanitizer, pure logic
// (no Android imports) so stream sequences are unit-testable
// on a desktop JVM. Yaro's phone: pinch zoom felt removed
// in v0.3.35. Root cause: the stream reaching MapLibre was
// DOWN, POINTER_DOWN, then a CANCEL forwarded from Slint's
// single-pointer TouchArea (it cancels when the second
// finger lands) — the old state machine reset to idle and
// silently dropped every pinch MOVE after it. Rust now
// suppresses single-touch forwards while a multi-touch
// sequence is forwarding, and this sanitizer additionally
// RECOVERS from inconsistent streams instead of dropping
// the rest of the gesture:
//   - DOWN while a stream is open: CANCEL the stale stream,
//     then DOWN (a missed UP can never wedge pinch forever).
//   - POINTER_DOWN while idle (first finger never forwarded,
//     e.g. it landed on the sheet): synthesize DOWN first.
//   - UP while two pointers are down (a single-pointer
//     release leaking into a pinch): convert to POINTER_UP
//     so the pinch survives on the remaining finger.
//   - POINTER_UP while one pointer is down: treat as UP.
//   - MOVE / UP / CANCEL while idle: dropped.
// Action values match android.view.MotionEvent masked
// actions. decide() returns the masked actions to dispatch,
// in order; the caller supplies coordinates per action.
public final class GestureStream {
    public static final int DOWN = 0;
    public static final int UP = 1;
    public static final int MOVE = 2;
    public static final int CANCEL = 3;
    public static final int POINTER_DOWN = 5;
    public static final int POINTER_UP = 6;

    private static final int[] NONE = new int[0];

    // 0 idle, 1 one pointer down, 2 two pointers down.
    private int state = 0;

    public int state() {
        return state;
    }

    public void reset() {
        state = 0;
    }

    /** Pointer count a dispatched action carries. */
    public static int countFor(int maskedAction, int stateAfter) {
        switch (maskedAction) {
            case POINTER_DOWN:
            case POINTER_UP:
                return 2;
            case MOVE:
                return Math.max(1, stateAfter);
            default:
                return 1;
        }
    }

    /**
     * Feed one incoming masked action; returns the masked
     * actions to dispatch to MapLibre, in order (possibly
     * empty, possibly a recovery pair). State advances to
     * match the last dispatched action.
     */
    public int[] decide(int maskedAction) {
        switch (maskedAction) {
            case DOWN:
                if (state == 0) {
                    state = 1;
                    return new int[]{DOWN};
                }
                // Stale open stream (missed UP/CANCEL): close
                // it and start fresh — never wedge.
                state = 1;
                return new int[]{CANCEL, DOWN};
            case POINTER_DOWN:
                if (state == 1) {
                    state = 2;
                    return new int[]{POINTER_DOWN};
                }
                if (state == 0) {
                    // First finger was never forwarded;
                    // synthesize its DOWN so the pinch
                    // detector sees a legal sequence.
                    state = 2;
                    return new int[]{DOWN, POINTER_DOWN};
                }
                return NONE; // third finger: capped at two
            case MOVE:
                if (state == 0) return NONE;
                return new int[]{MOVE};
            case POINTER_UP:
                if (state == 2) {
                    state = 1;
                    return new int[]{POINTER_UP};
                }
                if (state == 1) {
                    state = 0;
                    return new int[]{UP};
                }
                return NONE;
            case UP:
                if (state == 1) {
                    state = 0;
                    return new int[]{UP};
                }
                if (state == 2) {
                    // Single-pointer release leaked into a
                    // pinch: one finger lifted, pinch
                    // continues on the other.
                    state = 1;
                    return new int[]{POINTER_UP};
                }
                return NONE;
            case CANCEL:
                if (state == 0) return NONE;
                state = 0;
                return new int[]{CANCEL};
            default:
                return NONE;
        }
    }
}
