package com.raggedybluebox.gtamissions;

import android.app.NativeActivity;
import android.content.Intent;
import android.os.Bundle;

// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// The only Java in the app: a NativeActivity subclass whose whole
// job is remembering the latest intent. NativeActivity does not
// update getIntent() when a share link is tapped while the app is
// already running (singleTop delivers onNewIntent instead), so we
// store it here and the Rust side polls getIntent().getDataString()
// through JNI (src/deeplink.rs) to load the shared room.
public class QuestDropActivity extends NativeActivity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setIntent(getIntent());
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
    }
}
