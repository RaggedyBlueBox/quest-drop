// Quest Drop — clean-room Rust Android app
// Copyright (c) 2026 RaggedyBlueBox
// SPDX-License-Identifier: MIT
//
// The eight preset quest ideas. Tapping one fills Quest + Details +
// Type + Reward in the creator. Wording is the observed behaviour,
// rewritten here as data in our own code (no copied assets).

use crate::models::{QuestType, Reward};

/// One preset quest idea.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Preset {
    /// Pill label shown in the creator.
    pub label: &'static str,
    pub title: &'static str,
    pub details: &'static str,
    pub quest_type: QuestType,
    pub reward: Reward,
}

pub const PRESETS: [Preset; 8] = [
    Preset {
        label: "Flowers",
        title: "Buy her flowers",
        details: "Pick up a bouquet on your way over. Bonus points if they're her favorites.",
        quest_type: QuestType::Gifts,
        reward: Reward::Two,
    },
    Preset {
        label: "Coffee",
        title: "Get her coffee",
        details: "Grab her usual coffee and drop it off.",
        quest_type: QuestType::Food,
        reward: Reward::One,
    },
    Preset {
        label: "Dessert",
        title: "Bring her dessert",
        details: "Pick up her favorite dessert and surprise her.",
        quest_type: QuestType::Food,
        reward: Reward::One,
    },
    Preset {
        label: "Dinner",
        title: "Pick up dinner",
        details: "Grab dinner from her favorite spot.",
        quest_type: QuestType::Food,
        reward: Reward::One,
    },
    Preset {
        label: "Date night",
        title: "Plan a date night",
        details: "Plan a fun date night and surprise her.",
        quest_type: QuestType::Dates,
        reward: Reward::Three,
    },
    Preset {
        label: "Pick her up",
        title: "Pick her up",
        details: "Pick her up from work and take her somewhere fun.",
        quest_type: QuestType::Driving,
        reward: Reward::Two,
    },
    Preset {
        label: "Groceries",
        title: "Do the grocery run",
        details: "Pick up the groceries and bring them home.",
        quest_type: QuestType::Errands,
        reward: Reward::Two,
    },
    Preset {
        label: "Walk",
        title: "Take her on a walk",
        details: "Take her on a nice walk together.",
        quest_type: QuestType::Fitness,
        reward: Reward::One,
    },
];

impl Preset {
    pub fn by_label(label: &str) -> Option<Preset> {
        PRESETS.iter().find(|p| p.label == label).copied()
    }
}

/// The form values a preset fill in. This is the exact data the
/// Slint `apply-preset` callback must set in the UI — the bridge
/// uses this function, so the callback path is unit-tested here
/// (v0.2.1: presets looked wired in 0.2.0 but tapping them did
/// nothing on the device, because the pill tap target was smaller
/// than its overflowing label — see ui/app.slint Pill sizing).
#[derive(Debug, Clone, PartialEq)]
pub struct PresetFormValues {
    pub title: &'static str,
    pub details: &'static str,
    pub quest_type: QuestType,
    pub reward: Reward,
}

/// Apply a preset by index (the index the Slint pill passes).
/// Returns None for an out-of-range index.
pub fn preset_form_values(index: usize) -> Option<PresetFormValues> {
    PRESETS.get(index).map(|p| PresetFormValues {
        title: p.title,
        details: p.details,
        quest_type: p.quest_type,
        reward: p.reward,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_presets_with_valid_rewards_and_types() {
        assert_eq!(PRESETS.len(), 8);
        for p in PRESETS {
            assert!(!p.title.is_empty());
            assert!(!p.details.is_empty());
            assert!((1..=3).contains(&p.reward.hearts()));
            assert!(QuestType::ALL.contains(&p.quest_type));
        }
    }

    #[test]
    fn preset_lookup_by_label() {
        let coffee = Preset::by_label("Coffee").expect("Coffee preset");
        assert_eq!(coffee.title, "Get her coffee");
        assert_eq!(coffee.quest_type, QuestType::Food);
        assert_eq!(coffee.reward, Reward::One);
        assert_eq!(Preset::by_label("Nope"), None);
    }

    #[test]
    fn preset_form_values_wiring() {
        // v0.2.1: this is the callback path the UI must use —
        // index 0 is Flowers, index 1 is Coffee, every index
        // fills title + details + type + reward, out-of-range is None.
        let flowers = preset_form_values(0).expect("preset 0");
        assert_eq!(flowers.title, "Buy her flowers");
        assert_eq!(flowers.details, "Pick up a bouquet on your way over. Bonus points if they're her favorites.");
        assert_eq!(flowers.quest_type, QuestType::Gifts);
        assert_eq!(flowers.reward, Reward::Two);
        let coffee = preset_form_values(1).expect("preset 1");
        assert_eq!(coffee.title, "Get her coffee");
        assert_eq!(coffee.quest_type, QuestType::Food);
        assert_eq!(coffee.reward, Reward::One);
        // Every preset fills every field.
        for (i, p) in PRESETS.iter().enumerate() {
            let v = preset_form_values(i).expect("every preset index is valid");
            assert_eq!(v.title, p.title);
            assert_eq!(v.details, p.details);
            assert_eq!(v.quest_type, p.quest_type);
            assert_eq!(v.reward, p.reward);
        }
        assert_eq!(preset_form_values(8), None);
        assert_eq!(preset_form_values(99), None);
    }
}
