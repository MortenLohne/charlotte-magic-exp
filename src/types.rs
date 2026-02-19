use std::collections::HashMap;

/// All original OSRS runes (from the 2007 backup).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rune {
    // Elemental runes
    Air,
    Water,
    Earth,
    Fire,
    // Catalytic runes
    Mind,
    Body,
    Cosmic,
    Chaos,
    Nature,
    Law,
    Death,
    Blood,
    Soul,
    // Lunar rune (from Lunar Diplomacy, 2006)
    Astral,
}

/// A collection of runes with quantities.
pub type RuneStack = HashMap<Rune, u32>;

/// A magic spell with its XP reward and rune cost.
#[derive(Debug, Clone)]
pub struct Spell {
    pub name: String,
    pub magic_xp: f64,
    pub rune_cost: RuneStack,
    /// Max hit for combat spells (None for non-combat spells).
    pub max_hit: Option<u32>,
}

/// A possible rune drop from a monster.
#[derive(Debug, Clone)]
pub struct RuneDrop {
    pub rune: Rune,
    /// Minimum quantity dropped (inclusive).
    pub min_quantity: u32,
    /// Maximum quantity dropped (inclusive).
    pub max_quantity: u32,
    /// Drop rate as a probability (e.g., 1/16.57 = 0.0603...).
    pub drop_rate: f64,
}

/// A monster with its rune drop table.
#[derive(Debug, Clone)]
pub struct Monster {
    pub name: String,
    pub rune_drops: Vec<RuneDrop>,
}

impl Spell {
    /// Create a non-combat spell.
    pub fn new(name: impl Into<String>, magic_xp: f64, rune_cost: RuneStack) -> Self {
        Self {
            name: name.into(),
            magic_xp,
            rune_cost,
            max_hit: None,
        }
    }

    /// Create a combat spell with a max hit.
    pub fn combat(name: impl Into<String>, magic_xp: f64, rune_cost: RuneStack, max_hit: u32) -> Self {
        Self {
            name: name.into(),
            magic_xp,
            rune_cost,
            max_hit: Some(max_hit),
        }
    }
}

impl RuneDrop {
    pub fn new(rune: Rune, min_quantity: u32, max_quantity: u32, drop_rate: f64) -> Self {
        Self {
            rune,
            min_quantity,
            max_quantity,
            drop_rate,
        }
    }

    /// Expected runes per kill (average quantity * drop rate).
    pub fn expected_per_kill(&self) -> f64 {
        let avg_quantity = (self.min_quantity + self.max_quantity) as f64 / 2.0;
        avg_quantity * self.drop_rate
    }
}

impl Monster {
    pub fn new(name: impl Into<String>, rune_drops: Vec<RuneDrop>) -> Self {
        Self {
            name: name.into(),
            rune_drops,
        }
    }

    /// Calculate expected runes per kill for all rune types (as integers).
    pub fn expected_runes_per_kill(&self) -> RuneStack {
        self.expected_runes_per_kill_f64()
            .into_iter()
            .map(|(rune, qty)| (rune, qty.round() as u32))
            .collect()
    }

    /// Calculate expected runes per kill for all rune types (as floats).
    pub fn expected_runes_per_kill_f64(&self) -> HashMap<Rune, f64> {
        let mut expected: HashMap<Rune, f64> = HashMap::new();
        for drop in &self.rune_drops {
            *expected.entry(drop.rune).or_insert(0.0) += drop.expected_per_kill();
        }
        expected
    }

    /// Calculate expected runes from a given number of kills.
    pub fn expected_runes_from_kills(&self, kills: u64) -> HashMap<Rune, f64> {
        self.expected_runes_per_kill_f64()
            .into_iter()
            .map(|(rune, per_kill)| (rune, per_kill * kills as f64))
            .collect()
    }
}
