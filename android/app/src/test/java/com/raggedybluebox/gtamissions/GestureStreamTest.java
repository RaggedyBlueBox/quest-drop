package com.raggedybluebox.gtamissions;

// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// v0.3.36 stream-sequence tests for GestureStream. Plain
// main() assertions, run by the APK build script on the
// desktop JVM — Ramus cannot pinch, so these sequences are
// the pinch proof until Yaro's phone retests.
public final class GestureStreamTest {
    private static int checks = 0;

    private static void expect(String name, GestureStream gs, int in, int... want) {
        int[] got = gs.decide(in);
        checks++;
        if (got.length != want.length) {
            throw new AssertionError(name + ": in=" + in + " want "
                    + java.util.Arrays.toString(want) + " got "
                    + java.util.Arrays.toString(got));
        }
        for (int i = 0; i < want.length; i++) {
            if (got[i] != want[i]) {
                throw new AssertionError(name + ": in=" + in + " want "
                        + java.util.Arrays.toString(want) + " got "
                        + java.util.Arrays.toString(got));
            }
        }
    }

    public static void main(String[] args) {
        final int D = GestureStream.DOWN, U = GestureStream.UP,
                M = GestureStream.MOVE, C = GestureStream.CANCEL,
                PD = GestureStream.POINTER_DOWN, PU = GestureStream.POINTER_UP;

        // Plain pan: down, moves, up.
        GestureStream gs = new GestureStream();
        expect("pan", gs, D, D);
        expect("pan", gs, M, M);
        expect("pan", gs, M, M);
        expect("pan", gs, U, U);
        expect("pan-idle-move", gs, M);
        expect("pan-idle-up", gs, U);

        // Clean pinch: the sequence Yaro's phone must zoom on.
        gs = new GestureStream();
        expect("pinch", gs, D, D);
        expect("pinch", gs, PD, PD);
        expect("pinch", gs, M, M);
        expect("pinch", gs, M, M);
        expect("pinch", gs, PU, PU);
        expect("pinch", gs, M, M);
        expect("pinch", gs, U, U);
        if (gs.state() != 0) throw new AssertionError("pinch ends idle");

        // v0.3.35 regression shape: a leaked single-pointer
        // UP mid-pinch must not kill the pinch.
        gs = new GestureStream();
        expect("leaked-up", gs, D, D);
        expect("leaked-up", gs, PD, PD);
        expect("leaked-up", gs, U, PU);
        expect("leaked-up", gs, M, M);
        expect("leaked-up", gs, U, U);

        // First finger never forwarded (landed on sheet):
        // POINTER_DOWN synthesizes the missing DOWN.
        gs = new GestureStream();
        expect("missing-down", gs, PD, D, PD);
        expect("missing-down", gs, M, M);
        expect("missing-down", gs, PU, PU);
        expect("missing-down", gs, U, U);

        // Missed UP wedges nothing: next DOWN recovers.
        gs = new GestureStream();
        expect("stale", gs, D, D);
        expect("stale", gs, PD, PD);
        expect("stale", gs, D, C, D);
        expect("stale", gs, M, M);
        expect("stale", gs, U, U);

        // Genuine cancel ends any stream; idle cancel drops.
        gs = new GestureStream();
        expect("cancel", gs, D, D);
        expect("cancel", gs, PD, PD);
        expect("cancel", gs, C, C);
        expect("cancel", gs, M);
        expect("cancel", gs, C);

        // Third finger capped; POINTER_UP at one pointer = UP.
        gs = new GestureStream();
        expect("cap", gs, D, D);
        expect("cap", gs, PD, PD);
        expect("cap", gs, PD);
        expect("cap", gs, PU, PU);
        expect("cap", gs, PU, U);

        // Counts carried per dispatched action.
        if (GestureStream.countFor(PD, 2) != 2) throw new AssertionError("count PD");
        if (GestureStream.countFor(PU, 1) != 2) throw new AssertionError("count PU");
        if (GestureStream.countFor(M, 2) != 2) throw new AssertionError("count MOVE2");
        if (GestureStream.countFor(M, 1) != 1) throw new AssertionError("count MOVE1");
        if (GestureStream.countFor(D, 1) != 1) throw new AssertionError("count DOWN");
        checks += 5;

        System.out.println("GestureStreamTest OK (" + checks + " checks)");
    }
}
