use std::collections::HashMap;

use crate::types::{Monster, Rune, RuneDrop, Spell};

// =============================================================================
// MONSTERS
// =============================================================================

pub fn ogress_warrior() -> Monster {
    Monster::new(
        "Ogress Warrior",
        vec![
            // Rune drops from wiki (drop rate out of 116)
            RuneDrop::new(Rune::Chaos, 15, 30, 7.0 / 116.0),
            RuneDrop::new(Rune::Law, 8, 15, 7.0 / 116.0),
            RuneDrop::new(Rune::Nature, 8, 15, 7.0 / 116.0),
            RuneDrop::new(Rune::Death, 8, 15, 6.0 / 116.0),
            RuneDrop::new(Rune::Air, 10, 20, 5.0 / 116.0),
            RuneDrop::new(Rune::Cosmic, 10, 15, 5.0 / 116.0),
            RuneDrop::new(Rune::Earth, 10, 20, 5.0 / 116.0),
            RuneDrop::new(Rune::Fire, 10, 20, 5.0 / 116.0),
            RuneDrop::new(Rune::Mind, 10, 20, 5.0 / 116.0),
            RuneDrop::new(Rune::Water, 10, 20, 5.0 / 116.0),
        ],
    )
}

pub fn wizard() -> Monster {
    Monster::new(
        "Wizard",
        vec![
            // Rune drops from wiki (drop rate out of 128)
            // Some runes have two drop entries (different quantities)
            RuneDrop::new(Rune::Chaos, 2, 2, 8.0 / 128.0),
            RuneDrop::new(Rune::Nature, 2, 2, 8.0 / 128.0),
            RuneDrop::new(Rune::Air, 5, 5, 3.0 / 128.0),
            RuneDrop::new(Rune::Body, 5, 5, 3.0 / 128.0),
            RuneDrop::new(Rune::Earth, 5, 5, 3.0 / 128.0),
            RuneDrop::new(Rune::Fire, 5, 5, 3.0 / 128.0),
            RuneDrop::new(Rune::Mind, 5, 5, 3.0 / 128.0),
            RuneDrop::new(Rune::Water, 5, 5, 3.0 / 128.0),
            RuneDrop::new(Rune::Air, 12, 12, 2.0 / 128.0),
            RuneDrop::new(Rune::Body, 12, 12, 2.0 / 128.0),
            RuneDrop::new(Rune::Earth, 12, 12, 2.0 / 128.0),
            RuneDrop::new(Rune::Fire, 12, 12, 2.0 / 128.0),
            RuneDrop::new(Rune::Mind, 12, 12, 2.0 / 128.0),
            RuneDrop::new(Rune::Water, 12, 12, 2.0 / 128.0),
            RuneDrop::new(Rune::Blood, 2, 2, 1.0 / 128.0),
            RuneDrop::new(Rune::Law, 2, 2, 1.0 / 128.0),
        ],
    )
}

// =============================================================================
// SPELLS
// =============================================================================

pub mod spells {
    use super::*;

    // -------------------------------------------------------------------------
    // Strike spells
    // -------------------------------------------------------------------------

    pub fn wind_strike() -> Spell {
        Spell::combat(
            "Wind Strike",
            5.5,
            HashMap::from([(Rune::Air, 1), (Rune::Mind, 1)]),
            8,
        )
    }

    pub fn water_strike() -> Spell {
        Spell::combat(
            "Water Strike",
            7.5,
            HashMap::from([(Rune::Air, 1), (Rune::Water, 1), (Rune::Mind, 1)]),
            8,
        )
    }

    pub fn earth_strike() -> Spell {
        Spell::combat(
            "Earth Strike",
            9.5,
            HashMap::from([(Rune::Air, 1), (Rune::Earth, 2), (Rune::Mind, 1)]),
            8,
        )
    }

    pub fn fire_strike() -> Spell {
        Spell::combat(
            "Fire Strike",
            11.5,
            HashMap::from([(Rune::Air, 2), (Rune::Fire, 3), (Rune::Mind, 1)]),
            8,
        )
    }

    // -------------------------------------------------------------------------
    // Strike spells (Salarin the Twisted) - always hit 12 damage
    // -------------------------------------------------------------------------

    pub fn wind_strike_salarin() -> Spell {
        // 5.5 base + 4*12 damage bonus = 53.5 XP
        Spell::new(
            "Wind Strike (Salarin)",
            53.5,
            HashMap::from([(Rune::Air, 1), (Rune::Mind, 1)]),
        )
    }

    pub fn water_strike_salarin() -> Spell {
        // 7.5 base + 4*12 damage bonus = 55.5 XP
        Spell::new(
            "Water Strike (Salarin)",
            55.5,
            HashMap::from([(Rune::Air, 1), (Rune::Water, 1), (Rune::Mind, 1)]),
        )
    }

    pub fn earth_strike_salarin() -> Spell {
        // 9.5 base + 4*12 damage bonus = 57.5 XP
        Spell::new(
            "Earth Strike (Salarin)",
            57.5,
            HashMap::from([(Rune::Air, 1), (Rune::Earth, 2), (Rune::Mind, 1)]),
        )
    }

    pub fn fire_strike_salarin() -> Spell {
        // 11.5 base + 4*12 damage bonus = 59.5 XP
        Spell::new(
            "Fire Strike (Salarin)",
            59.5,
            HashMap::from([(Rune::Air, 2), (Rune::Fire, 3), (Rune::Mind, 1)]),
        )
    }

    // -------------------------------------------------------------------------
    // Bolt spells
    // -------------------------------------------------------------------------

    pub fn wind_bolt() -> Spell {
        Spell::combat(
            "Wind Bolt",
            13.5,
            HashMap::from([(Rune::Air, 2), (Rune::Chaos, 1)]),
            12,
        )
    }

    pub fn water_bolt() -> Spell {
        Spell::combat(
            "Water Bolt",
            16.5,
            HashMap::from([(Rune::Air, 2), (Rune::Water, 2), (Rune::Chaos, 1)]),
            12,
        )
    }

    pub fn earth_bolt() -> Spell {
        Spell::combat(
            "Earth Bolt",
            19.5,
            HashMap::from([(Rune::Air, 2), (Rune::Earth, 3), (Rune::Chaos, 1)]),
            12,
        )
    }

    pub fn fire_bolt() -> Spell {
        Spell::combat(
            "Fire Bolt",
            22.5,
            HashMap::from([(Rune::Air, 3), (Rune::Fire, 4), (Rune::Chaos, 1)]),
            12,
        )
    }

    // -------------------------------------------------------------------------
    // Blast spells
    // -------------------------------------------------------------------------

    pub fn wind_blast() -> Spell {
        Spell::combat(
            "Wind Blast",
            25.5,
            HashMap::from([(Rune::Air, 3), (Rune::Death, 1)]),
            16,
        )
    }

    pub fn water_blast() -> Spell {
        Spell::combat(
            "Water Blast",
            28.5,
            HashMap::from([(Rune::Air, 3), (Rune::Water, 3), (Rune::Death, 1)]),
            16,
        )
    }

    pub fn earth_blast() -> Spell {
        Spell::combat(
            "Earth Blast",
            31.5,
            HashMap::from([(Rune::Air, 3), (Rune::Earth, 4), (Rune::Death, 1)]),
            16,
        )
    }

    pub fn fire_blast() -> Spell {
        Spell::combat(
            "Fire Blast",
            34.5,
            HashMap::from([(Rune::Air, 4), (Rune::Fire, 5), (Rune::Death, 1)]),
            16,
        )
    }

    // -------------------------------------------------------------------------
    // Wave spells
    // -------------------------------------------------------------------------

    pub fn wind_wave() -> Spell {
        Spell::combat(
            "Wind Wave",
            36.0,
            HashMap::from([(Rune::Air, 5), (Rune::Blood, 1)]),
            20,
        )
    }

    pub fn water_wave() -> Spell {
        Spell::combat(
            "Water Wave",
            37.5,
            HashMap::from([(Rune::Air, 5), (Rune::Water, 7), (Rune::Blood, 1)]),
            20,
        )
    }

    pub fn earth_wave() -> Spell {
        Spell::combat(
            "Earth Wave",
            40.0,
            HashMap::from([(Rune::Air, 5), (Rune::Earth, 7), (Rune::Blood, 1)]),
            20,
        )
    }

    pub fn fire_wave() -> Spell {
        Spell::combat(
            "Fire Wave",
            42.5,
            HashMap::from([(Rune::Air, 5), (Rune::Fire, 7), (Rune::Blood, 1)]),
            20,
        )
    }

    // -------------------------------------------------------------------------
    // Other combat spells
    // -------------------------------------------------------------------------

    pub fn crumble_undead() -> Spell {
        Spell::combat(
            "Crumble Undead",
            24.5,
            HashMap::from([(Rune::Air, 2), (Rune::Earth, 2), (Rune::Chaos, 1)]),
            15,
        )
    }

    // -------------------------------------------------------------------------
    // Curse spells (non-damaging)
    // -------------------------------------------------------------------------

    pub fn confuse() -> Spell {
        Spell::new(
            "Confuse",
            13.0,
            HashMap::from([(Rune::Earth, 2), (Rune::Water, 3), (Rune::Body, 1)]),
        )
    }

    pub fn weaken() -> Spell {
        Spell::new(
            "Weaken",
            21.0,
            HashMap::from([(Rune::Earth, 2), (Rune::Water, 3), (Rune::Body, 1)]),
        )
    }

    pub fn curse() -> Spell {
        Spell::new(
            "Curse",
            29.0,
            HashMap::from([(Rune::Earth, 3), (Rune::Water, 2), (Rune::Body, 1)]),
        )
    }

    pub fn bind() -> Spell {
        Spell::new(
            "Bind",
            30.0,
            HashMap::from([(Rune::Earth, 3), (Rune::Water, 3), (Rune::Nature, 2)]),
        )
    }

    pub fn snare() -> Spell {
        Spell::combat(
            "Snare",
            60.0,
            HashMap::from([(Rune::Earth, 4), (Rune::Water, 4), (Rune::Nature, 3)]),
            3,
        )
    }

    pub fn vulnerability() -> Spell {
        Spell::new(
            "Vulnerability",
            76.0,
            HashMap::from([(Rune::Earth, 5), (Rune::Water, 5), (Rune::Soul, 1)]),
        )
    }

    pub fn enfeeble() -> Spell {
        Spell::new(
            "Enfeeble",
            83.0,
            HashMap::from([(Rune::Earth, 8), (Rune::Water, 8), (Rune::Soul, 1)]),
        )
    }

    pub fn entangle() -> Spell {
        Spell::combat(
            "Entangle",
            89.0,
            HashMap::from([(Rune::Earth, 5), (Rune::Water, 5), (Rune::Nature, 4)]),
            5,
        )
    }

    pub fn stun() -> Spell {
        Spell::new(
            "Stun",
            90.0,
            HashMap::from([(Rune::Earth, 12), (Rune::Water, 12), (Rune::Soul, 1)]),
        )
    }

    pub fn tele_block() -> Spell {
        // Ironmen gain no XP from Tele Block
        Spell::new(
            "Tele Block",
            0.0,
            HashMap::from([(Rune::Chaos, 1), (Rune::Death, 1), (Rune::Law, 1)]),
        )
    }

    // -------------------------------------------------------------------------
    // Alchemy spells
    // -------------------------------------------------------------------------

    pub fn low_level_alchemy() -> Spell {
        Spell::new(
            "Low Level Alchemy",
            31.0,
            HashMap::from([(Rune::Fire, 3), (Rune::Nature, 1)]),
        )
    }

    pub fn high_level_alchemy() -> Spell {
        Spell::new(
            "High Level Alchemy",
            65.0,
            HashMap::from([(Rune::Fire, 5), (Rune::Nature, 1)]),
        )
    }

    // -------------------------------------------------------------------------
    // Utility spells
    // -------------------------------------------------------------------------

    pub fn telekinetic_grab() -> Spell {
        Spell::new(
            "Telekinetic Grab",
            43.0,
            HashMap::from([(Rune::Air, 1), (Rune::Law, 1)]),
        )
    }

    // -------------------------------------------------------------------------
    // Teleother spells
    // -------------------------------------------------------------------------

    pub fn teleother_lumbridge() -> Spell {
        Spell::new(
            "Teleother Lumbridge",
            84.0,
            HashMap::from([(Rune::Earth, 1), (Rune::Law, 1), (Rune::Soul, 1)]),
        )
    }

    pub fn teleother_falador() -> Spell {
        Spell::new(
            "Teleother Falador",
            92.0,
            HashMap::from([(Rune::Water, 1), (Rune::Law, 1), (Rune::Soul, 1)]),
        )
    }

    pub fn teleother_camelot() -> Spell {
        Spell::new(
            "Teleother Camelot",
            100.0,
            HashMap::from([(Rune::Law, 1), (Rune::Soul, 2)]),
        )
    }

    // -------------------------------------------------------------------------
    // Helper to get all spells
    // -------------------------------------------------------------------------

    pub fn all() -> Vec<Spell> {
        vec![
            // Strike
            wind_strike(),
            water_strike(),
            earth_strike(),
            fire_strike(),
            // Strike (Salarin the Twisted)
            wind_strike_salarin(),
            water_strike_salarin(),
            earth_strike_salarin(),
            fire_strike_salarin(),
            // Bolt
            wind_bolt(),
            water_bolt(),
            earth_bolt(),
            fire_bolt(),
            // Blast
            wind_blast(),
            water_blast(),
            earth_blast(),
            fire_blast(),
            // Wave
            wind_wave(),
            water_wave(),
            earth_wave(),
            fire_wave(),
            // Other combat
            crumble_undead(),
            // Curse
            confuse(),
            weaken(),
            curse(),
            bind(),
            snare(),
            vulnerability(),
            enfeeble(),
            entangle(),
            stun(),
            tele_block(),
            // Alchemy
            low_level_alchemy(),
            high_level_alchemy(),
            // Utility
            telekinetic_grab(),
            // Teleother
            teleother_lumbridge(),
            teleother_falador(),
            teleother_camelot(),
        ]
    }
}
