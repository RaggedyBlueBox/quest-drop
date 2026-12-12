// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// Dioxus UI (feature `mobile`). One screen at a time:
// Start -> (New Quest | Coming Back) -> Quest Creator.
// All state lives in Rust signals, so unfolding a foldable or
// rotating a tablet never loses a draft: the Activity may be
// reconfigured, but the Rust state is not recreated from scratch.

use dioxus::prelude::*;

use crate::map::{
    latlon_to_tile, reverse_geocode, search_places, tile_url, Place, DEFAULT_LAT, DEFAULT_LON,
    DEFAULT_ZOOM,
};
use crate::models::{validate_quest, Mission, QuestType, Reward, Room};
use crate::presets::{Preset, PRESETS};
use crate::room::{create_room, rejoin_code};
use crate::share::{decode_share_link, encode_share_link};
use crate::storage::{default_data_dir, load_room, save_room};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Screen {
    Start,
    Rejoin,
    Creator,
}

#[component]
pub fn App() -> Element {
    let mut screen = use_signal(|| Screen::Start);
    let mut room = use_signal(|| None::<Room>);
    let mut toast = use_signal(|| None::<String>);

    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/main.css") }
        div { class: "app",
            header { class: "app-header",
                div { class: "logo", "QUEST DROP" }
                p { class: "tagline", "Write the mission, drop a pin, and share it." }
            }
            main { class: "app-main",
                match screen() {
                    Screen::Start => rsx! {
                        StartScreen {
                            on_new: move |_| screen.set(Screen::Creator),
                            on_rejoin: move |_| screen.set(Screen::Rejoin),
                        }
                    },
                    Screen::Rejoin => rsx! {
                        RejoinScreen {
                            on_back: move |_| screen.set(Screen::Start),
                            on_open: move |loaded: Room| {
                                room.set(Some(loaded));
                                screen.set(Screen::Creator);
                            },
                            on_toast: move |msg: String| toast.set(Some(msg)),
                        }
                    },
                    Screen::Creator => rsx! {
                        CreatorScreen {
                            room,
                            on_toast: move |msg: String| toast.set(Some(msg)),
                            on_leave: move |_| {
                                room.set(None);
                                screen.set(Screen::Start);
                            },
                        }
                    },
                }
            }
            if let Some(msg) = toast() {
                div { class: "toast", onclick: move |_| toast.set(None), "{msg}" }
            }
            footer { class: "app-footer",
                p { "Unofficial fan-made app. Not affiliated with, endorsed by, or sponsored by Rockstar Games or Take-Two Interactive." }
                p { "Map data © OpenStreetMap contributors." }
            }
        }
    }
}

#[component]
fn StartScreen(on_new: EventHandler<MouseEvent>, on_rejoin: EventHandler<MouseEvent>) -> Element {
    rsx! {
        div { class: "start",
            div { class: "splash-hero",
                div { class: "splash-mark", "🎁" }
                div { class: "logo", "QUEST DROP" }
                p { class: "tagline", "Write the mission, drop a pin, and share it." }
            }
            p { class: "lede", "This is a love letter in mission form. Give him tasks he can complete to show he cares." }
            p { class: "lede-sub", "Send him on quests to get you things, go on dates, and more — track his progress on the map." }
            div { class: "hero-cta",
                button { class: "btn btn-primary btn-block", onclick: on_new,
                    "NEW QUEST"
                    span { class: "btn-sub", "Create a new quest room" }
                }
                button { class: "btn btn-ghost btn-block", onclick: on_rejoin,
                    "COMING BACK"
                    span { class: "btn-sub", "Rejoin with a pairing code" }
                }
            }
            p { class: "hint", "No account needed. Rooms live on this device, keyed by pairing code." }
        }
    }
}

#[component]
fn RejoinScreen(
    on_back: EventHandler<MouseEvent>,
    on_open: EventHandler<Room>,
    on_toast: EventHandler<String>,
) -> Element {
    let mut code = use_signal(String::new);
    let mut link = use_signal(String::new);
    let dir = default_data_dir();

    let open_room = move |_| {
        match rejoin_code(&code()) {
            Ok(normalised) => match load_room(&dir, &normalised) {
                Ok(Some(loaded)) => {
                    on_toast.call(loaded.banner());
                    on_open.call(loaded);
                }
                Ok(None) => on_toast.call(
                    "No saved room for that code on this device yet. Ask the sender for the share link.".to_string(),
                ),
                Err(e) => on_toast.call(e),
            },
            Err(e) => on_toast.call(e.to_string()),
        }
    };

    rsx! {
        div { class: "rejoin",
            h2 { "COMING BACK" }
            p { class: "lede-sub", "Enter the pairing code from your share panel to reopen a room." }
            label { class: "field-label", "PAIRING CODE" }
            input {
                class: "field",
                r#type: "text",
                placeholder: "QD-XXXX-XXXX-XXXX-XXXX",
                value: "{code()}",
                oninput: move |event| code.set(event.value()),
            }
            button {
                class: "btn btn-primary btn-block",
                disabled: code().trim().is_empty(),
                onclick: open_room,
                "OPEN ROOM"
            }
            div { class: "divider", "or open a share link" }
            label { class: "field-label", "SHARE LINK" }
            input {
                class: "field",
                r#type: "text",
                placeholder: "https://questdrop.app/r#…",
                value: "{link()}",
                oninput: move |event| link.set(event.value()),
            }
            button {
                class: "btn btn-ghost btn-block",
                disabled: link().trim().is_empty(),
                onclick: move |_| {
                    match decode_share_link(&link()) {
                        Ok(loaded) => {
                            let dir = default_data_dir();
                            let _ = save_room(&dir, &loaded);
                            on_toast.call(loaded.banner());
                            on_open.call(loaded);
                        }
                        Err(e) => on_toast.call(e),
                    }
                },
                "OPEN LINK"
            }
            button { class: "link-btn", onclick: on_back, "← Back" }
            p { class: "hint", "A code looks like QD-AAAA-AAAA-AAAA-AAAA." }
        }
    }
}

#[component]
fn CreatorScreen(
    room: Signal<Option<Room>>,
    on_toast: EventHandler<String>,
    on_leave: EventHandler<MouseEvent>,
) -> Element {
    let mut sender = use_signal(String::new);
    let mut partner = use_signal(String::new);
    let mut photo = use_signal(|| None::<String>);
    let mut title = use_signal(String::new);
    let mut details = use_signal(String::new);
    let mut quest_type = use_signal(|| QuestType::Errands);
    let mut reward = use_signal(|| Reward::One);
    let mut location_query = use_signal(String::new);
    let mut location_label = use_signal(String::new);
    let mut centre_lat = use_signal(|| DEFAULT_LAT);
    let mut centre_lon = use_signal(|| DEFAULT_LON);
    let zoom = use_signal(|| DEFAULT_ZOOM);
    let mut pin = use_signal(|| None::<(f64, f64)>);
    let search_results = use_signal(Vec::<Place>::new);
    let mut share_link = use_signal(|| None::<String>);
    let mut share_code = use_signal(|| None::<String>);

    // Restore names when a room is reopened.
    use_effect(move || {
        if let Some(loaded) = room() {
            sender.set(loaded.sender_name.clone());
            partner.set(loaded.partner_name.clone());
            photo.set(loaded.partner_photo_path.clone());
        }
    });

    let first_initial = sender()
        .chars()
        .next()
        .map(|c| c.to_ascii_uppercase().to_string())
        .unwrap_or_default();

    let drop_pin = move |_| {
        let lat = centre_lat();
        let lon = centre_lon();
        pin.set(Some((lat, lon)));
        let mut location_label = location_label;
        spawn(async move {
            if let Some(name) = reverse_geocode(lat, lon).await {
                location_label.set(name);
            }
        });
    };

    let search = move |_| {
        let query = location_query();
        if query.trim().is_empty() {
            return;
        }
        let mut centre_lat = centre_lat;
        let mut centre_lon = centre_lon;
        let mut pin = pin;
        let mut location_label = location_label;
        let mut search_results = search_results;
        spawn(async move {
            match search_places(&query).await {
                Ok(results) => {
                    if let Some(first) = results.first() {
                        if let (Some(lat), Some(lon)) = (first.lat_f64(), first.lon_f64()) {
                            centre_lat.set(lat);
                            centre_lon.set(lon);
                            pin.set(Some((lat, lon)));
                            location_label.set(first.short_label());
                        }
                    }
                    search_results.set(results);
                }
                Err(_) => {
                    search_results.set(Vec::new());
                }
            }
        });
    };

    let share = move |_| {
        let problems = validate_quest(&sender(), &partner(), &title(), pin());
        if let Some(first) = problems.into_iter().next() {
            on_toast.call(first);
            return;
        }
        let (lat, lon) = pin().unwrap_or((centre_lat(), centre_lon()));
        let mission = Mission::new(
            title().trim().to_string(),
            details().trim().to_string(),
            quest_type(),
            reward(),
            if location_label().is_empty() { None } else { Some(location_label()) },
            Some(lat),
            Some(lon),
        );
        let mut current = room().unwrap_or_else(|| {
            create_room(&sender(), &partner())
        });
        current.sender_name = sender().trim().to_string();
        current.partner_name = partner().trim().to_string();
        current.partner_photo_path = photo();
        current.missions.push(mission);
        let dir = default_data_dir();
        match save_room(&dir, &current) {
            Ok(_) => {
                share_link.set(Some(encode_share_link(&current)));
                share_code.set(Some(current.code.clone()));
                room.set(Some(current));
                title.set(String::new());
                on_toast.call("Quest saved and link copied. Send it to your partner.".to_string());
            }
            Err(e) => on_toast.call(format!("Could not save the quest: {e}")),
        }
    };

    rsx! {
        div { class: "creator",
            div { class: "creator-head",
                h2 { "NEW QUEST" }
                if let Some(loaded) = room() {
                    p { class: "room-banner", "{loaded.banner()}" }
                }
                button { class: "link-btn", onclick: on_leave, "← Leave room" }
            }
            div { class: "creator-layout",
                div { class: "creator-form",
                    label { class: "field-label", "YOUR NAME *" }
                    div { class: "name-row",
                        div { class: "avatar", "{first_initial}" }
                        input {
                            class: "field",
                            r#type: "text",
                            placeholder: "What do we call you?",
                            value: "{sender()}",
                            oninput: move |event| sender.set(event.value()),
                        }
                    }
                    label { class: "field-label", "PARTNER'S NAME *" }
                    input {
                        class: "field",
                        r#type: "text",
                        placeholder: "Who's the lucky player?",
                        value: "{partner()}",
                        oninput: move |event| partner.set(event.value()),
                    }
                    label { class: "field-label", "YOUR PROFILE PIC" }
                    div { class: "photo-row",
                        input {
                            class: "field file-field",
                            r#type: "file",
                            accept: "image/*",
                            oninput: move |event| {
                                let value = event.value();
                                if !value.is_empty() {
                                    photo.set(Some(value));
                                }
                            },
                        }
                    }
                    p { class: "hint", if let Some(p) = photo() { "Picked: {p}" } else { "No file chosen. The photo stays on this device." } }

                    label { class: "field-label", "QUEST *" }
                    input {
                        class: "field",
                        r#type: "text",
                        placeholder: "What needs doing?",
                        value: "{title()}",
                        oninput: move |event| title.set(event.value()),
                    }

                    p { class: "field-label", "QUEST IDEAS" }
                    div { class: "pills",
                        for preset in PRESETS {
                            button {
                                class: "pill",
                                onclick: move |_| {
                                    let p: Preset = preset;
                                    title.set(p.title.to_string());
                                    details.set(p.details.to_string());
                                    quest_type.set(p.quest_type);
                                    reward.set(p.reward);
                                },
                                "{preset.label}"
                            }
                        }
                    }

                    label { class: "field-label", "QUEST DETAILS" }
                    textarea {
                        class: "field textarea",
                        placeholder: "Any specifics? (flowers, coffee order, address…)",
                        value: "{details()}",
                        oninput: move |event| details.set(event.value()),
                    }

                    p { class: "field-label", "TYPE" }
                    div { class: "pills",
                        for t in QuestType::ALL {
                            button {
                                class: if quest_type() == t { "pill pill-selected" } else { "pill" },
                                onclick: move |_| quest_type.set(t),
                                "{t.glyph()} {t.label()}"
                            }
                        }
                    }

                    p { class: "field-label", "REWARD" }
                    div { class: "pills",
                        for r in Reward::ALL {
                            button {
                                class: if reward() == r { "pill pill-selected" } else { "pill" },
                                onclick: move |_| reward.set(r),
                                "{r.display()}"
                            }
                        }
                    }

                    label { class: "field-label", "LOCATION" }
                    div { class: "search-row",
                        input {
                            class: "field",
                            r#type: "text",
                            placeholder: "Search for a place…",
                            value: "{location_query()}",
                            oninput: move |event| location_query.set(event.value()),
                        }
                        button { class: "btn btn-ghost", onclick: search, "SEARCH" }
                    }
                    if !search_results().is_empty() {
                        div { class: "search-results",
                            for place in search_results() {
                                button {
                                    class: "search-result",
                                    onclick: move |_| {
                                        if let (Some(lat), Some(lon)) = (place.lat_f64(), place.lon_f64()) {
                                            centre_lat.set(lat);
                                            centre_lon.set(lon);
                                            pin.set(Some((lat, lon)));
                                            location_label.set(place.short_label());
                                        }
                                    },
                                    "{place.display_name}"
                                }
                            }
                        }
                    }
                    if !location_label().is_empty() {
                        p { class: "hint", "Pinned: {location_label()}" }
                    }

                    button { class: "btn btn-primary btn-block", onclick: share, "SHARE QUEST" }
                    p { class: "hint", "Sharing needs a name, a partner, a quest, and a pin on the map." }

                    if let (Some(link), Some(code)) = (share_link(), share_code()) {
                        div { class: "share-panel",
                            h3 { "QUEST SHARED" }
                            label { class: "field-label", "QUEST LINK" }
                            input { class: "field", r#type: "text", readonly: true, value: "{link}" }
                            p { class: "hint", "Long-press the link to copy it, then send it to your partner." }
                            label { class: "field-label", "PAIRING CODE" }
                            input { class: "field", r#type: "text", readonly: true, value: "{code}" }
                            p { class: "hint", "Save this code — it reopens the room on this device." }
                        }
                    }
                }
                div { class: "creator-side",
                    MapView {
                        centre_lat,
                        centre_lon,
                        zoom,
                        pin,
                        on_drop_pin: drop_pin,
                    }
                    SentQuests { room, on_toast }
                }
            }
        }
    }
}

#[component]
fn MapView(
    centre_lat: Signal<f64>,
    centre_lon: Signal<f64>,
    zoom: Signal<u8>,
    pin: Signal<Option<(f64, f64)>>,
    on_drop_pin: EventHandler<MouseEvent>,
) -> Element {
    let (cx, cy) = latlon_to_tile(centre_lat(), centre_lon(), zoom());
    let step_lat = 180.0 / 2f64.powi(zoom() as i32);
    let step_lon = 360.0 / 2f64.powi(zoom() as i32);
    // 3x3 tile grid around the centre tile; x wraps around the map,
    // y is clamped to the valid tile range.
    let max_tile = 2u32.pow(zoom() as u32);
    let tiles: Vec<(u32, u32)> = (-1..=1)
        .flat_map(|dy| {
            (-1..=1).map(move |dx| {
                let x = (cx as i64 + dx).rem_euclid(max_tile as i64) as u32;
                let y = (cy as i64 + dy).clamp(0, max_tile as i64 - 1) as u32;
                (x, y)
            })
        })
        .collect();

    rsx! {
        div { class: "map-card",
            div { class: "map",
                for (x, y) in tiles {
                    img {
                        class: "map-tile",
                        src: tile_url(zoom(), x, y),
                        alt: "",
                    }
                }
                div { class: "map-centre-pin", "🎁" }
                if pin().is_some() {
                    div { class: "map-pin-badge", "♥" }
                }
            }
            div { class: "map-controls",
                button { class: "btn btn-ghost", onclick: move |_| zoom.set((zoom() + 1).min(19)), "+" }
                button { class: "btn btn-ghost", onclick: move |_| zoom.set(zoom().saturating_sub(1).max(3)), "−" }
                button { class: "btn btn-ghost", onclick: move |_| centre_lat.set((centre_lat() + step_lat).min(85.0)), "▲" }
                button { class: "btn btn-ghost", onclick: move |_| centre_lat.set((centre_lat() - step_lat).max(-85.0)), "▼" }
                button { class: "btn btn-ghost", onclick: move |_| centre_lon.set(centre_lon() - step_lon), "◀" }
                button { class: "btn btn-ghost", onclick: move |_| centre_lon.set(centre_lon() + step_lon), "▶" }
                button { class: "btn btn-primary", onclick: on_drop_pin, "DROP PIN HERE" }
            }
            p { class: "map-attribution",
                a { href: "https://www.openstreetmap.org/copyright", target: "_blank", "© OpenStreetMap contributors" }
                " · Pan with the arrows, zoom with + / −, then drop a pin at the centre."
            }
        }
    }
}

/// "Dec 8, 2026 02:30 PM · 2 ♥ · Dropped pin" — kept out of RSX
/// because the RSX formatter cannot parse a nested format string.
fn sent_meta(mission: &Mission) -> String {
    let date = mission.created_at.format("%b %d, %Y %I:%M %p").to_string();
    let pin = if mission.has_pin() { " · Dropped pin" } else { "" };
    format!("{date} · {} ♥{pin}", mission.reward_hearts)
}

#[component]
fn SentQuests(room: Signal<Option<Room>>, on_toast: EventHandler<String>) -> Element {    let missions = room().map(|r| r.missions).unwrap_or_default();

    rsx! {
        div { class: "sent",
            h3 { "SENT QUESTS" }
            if missions.is_empty() {
                div { class: "empty-state",
                    span { class: "empty-glyph", "🎁" }
                    "No quests sent yet."
                    br {}
                    "Share your first quest and it will show up here as a mission card."
                }
            }
            for mission in missions.iter().rev() {
                div { class: "sent-row", key: "{mission.id}",
                    div { class: "sent-info",
                        p { class: "sent-title", "{mission.quest_type.glyph()} {mission.title}" }
                        p { class: "sent-meta", "{sent_meta(mission)}" }
                    }
                    span { class: "sent-badge", "SENT" }
                    button {
                        class: "btn btn-ghost btn-small",
                        onclick: move |_| {
                            if let Some(loaded) = room() {
                                on_toast.call(encode_share_link(&loaded));
                            }
                        },
                        "Copy link"
                    }
                    button {
                        class: "btn btn-ghost btn-small",
                        onclick: {
                            let id = mission.id.clone();
                            move |_| {
                                if let Some(mut loaded) = room() {
                                    loaded.missions.retain(|m| m.id != id);
                                    let dir = default_data_dir();
                                    let _ = save_room(&dir, &loaded);
                                    room.set(Some(loaded));
                                    on_toast.call("Quest deleted.".to_string());
                                }
                            }
                        },
                        "Delete"
                    }
                }
            }
        }
    }
}
