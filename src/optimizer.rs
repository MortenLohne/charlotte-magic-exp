use std::collections::HashMap;

use minilp::{ComparisonOp, OptimizationDirection, Problem, Variable};

use crate::types::{Monster, Rune, RuneStack, Spell};

/// Result for a single spell in the optimization.
#[derive(Debug, Clone)]
pub struct SpellCastResult {
    pub spell_name: String,
    pub casts: f64,
    pub xp_from_spell: f64,
}

/// Result of the XP optimization.
#[derive(Debug, Clone)]
pub struct OptimizationResult {
    pub total_xp: f64,
    pub spell_casts: Vec<SpellCastResult>,
}

/// Calculate the expected XP per cast for a spell.
///
/// For combat spells, assumes uniform damage distribution from 0 to max_hit,
/// with 4 bonus XP per point of damage dealt.
pub fn expected_xp_per_cast(spell: &Spell) -> f64 {
    let base_xp = spell.magic_xp;
    let damage_bonus_xp = match spell.max_hit {
        Some(max_hit) => {
            // Expected damage = max_hit / 2 (uniform distribution 0..=max_hit)
            // Bonus XP = 4 * expected_damage
            4.0 * (max_hit as f64 / 2.0)
        }
        None => 0.0,
    };
    base_xp + damage_bonus_xp
}

/// Maximize magic XP given available runes and a set of spells.
///
/// This solves the linear programming problem:
///   maximize: Σ (expected_xp_i * casts_i)
///   subject to: Σ (rune_cost_r_i * casts_i) ≤ available_r  for each rune r
///               casts_i ≥ 0  for all spells i
///
/// Returns the optimal number of casts for each spell (as floating point),
/// along with the total XP achievable.
pub fn maximize_magic_xp(available_runes: &RuneStack, spells: &[Spell]) -> OptimizationResult {
    // Filter to only spells we can potentially cast (have at least one of each required rune)
    let castable_spells: Vec<&Spell> = spells
        .iter()
        .filter(|spell| {
            spell
                .rune_cost
                .iter()
                .all(|(rune, _)| available_runes.contains_key(rune))
        })
        .collect();

    if castable_spells.is_empty() {
        return OptimizationResult {
            total_xp: 0.0,
            spell_casts: Vec::new(),
        };
    }

    // Create LP problem: maximize XP
    let mut problem = Problem::new(OptimizationDirection::Maximize);

    // Create a variable for each spell (number of casts)
    // Each variable has coefficient = expected XP per cast, bounds [0, +∞)
    let spell_vars: Vec<Variable> = castable_spells
        .iter()
        .map(|spell| {
            let xp_per_cast = expected_xp_per_cast(spell);
            problem.add_var(xp_per_cast, (0.0, f64::INFINITY))
        })
        .collect();

    // Add constraints for each rune type that we have
    for (&rune, &available) in available_runes {
        let constraint_coeffs: Vec<(Variable, f64)> = castable_spells
            .iter()
            .enumerate()
            .filter_map(|(i, spell)| {
                spell
                    .rune_cost
                    .get(&rune)
                    .map(|&cost| (spell_vars[i], cost as f64))
            })
            .collect();

        if !constraint_coeffs.is_empty() {
            problem.add_constraint(&constraint_coeffs, ComparisonOp::Le, available as f64);
        }
    }

    // Also need to add constraints for runes that spells require but we might have 0 of
    // (already handled by filtering castable_spells above)

    // Solve the LP
    let solution = match problem.solve() {
        Ok(sol) => sol,
        Err(_) => {
            // Infeasible or unbounded (shouldn't happen with our constraints)
            return OptimizationResult {
                total_xp: 0.0,
                spell_casts: Vec::new(),
            };
        }
    };

    // Extract results
    let mut spell_casts = Vec::new();
    let mut total_xp = 0.0;

    for (i, spell) in castable_spells.iter().enumerate() {
        let casts = solution[spell_vars[i]];
        if casts > 1e-9 {
            let xp = casts * expected_xp_per_cast(spell);
            total_xp += xp;
            spell_casts.push(SpellCastResult {
                spell_name: spell.name.clone(),
                casts,
                xp_from_spell: xp,
            });
        }
    }

    // Sort by XP contribution (highest first)
    spell_casts.sort_by(|a, b| b.xp_from_spell.partial_cmp(&a.xp_from_spell).unwrap());

    OptimizationResult {
        total_xp,
        spell_casts,
    }
}

/// Helper to create a RuneStack from a list of (Rune, quantity) pairs.
pub fn runes(pairs: &[(Rune, u32)]) -> RuneStack {
    pairs.iter().cloned().collect()
}

/// Maximize magic XP given available runes (as floats) and a set of spells.
///
/// This version accepts floating-point rune quantities, useful for expected
/// values from drop calculations.
pub fn maximize_magic_xp_f64(
    available_runes: &HashMap<Rune, f64>,
    spells: &[Spell],
) -> OptimizationResult {
    // Filter to only spells we can potentially cast (have at least some of each required rune)
    let castable_spells: Vec<&Spell> = spells
        .iter()
        .filter(|spell| {
            spell.rune_cost.iter().all(|(rune, _)| {
                available_runes
                    .get(rune)
                    .map(|&qty| qty > 0.0)
                    .unwrap_or(false)
            })
        })
        .collect();

    if castable_spells.is_empty() {
        return OptimizationResult {
            total_xp: 0.0,
            spell_casts: Vec::new(),
        };
    }

    // Create LP problem: maximize XP
    let mut problem = Problem::new(OptimizationDirection::Maximize);

    // Create a variable for each spell (number of casts)
    let spell_vars: Vec<Variable> = castable_spells
        .iter()
        .map(|spell| {
            let xp_per_cast = expected_xp_per_cast(spell);
            problem.add_var(xp_per_cast, (0.0, f64::INFINITY))
        })
        .collect();

    // Add constraints for each rune type
    for (&rune, &available) in available_runes {
        if available <= 0.0 {
            continue;
        }
        let constraint_coeffs: Vec<(Variable, f64)> = castable_spells
            .iter()
            .enumerate()
            .filter_map(|(i, spell)| {
                spell
                    .rune_cost
                    .get(&rune)
                    .map(|&cost| (spell_vars[i], cost as f64))
            })
            .collect();

        if !constraint_coeffs.is_empty() {
            problem.add_constraint(&constraint_coeffs, ComparisonOp::Le, available);
        }
    }

    // Solve the LP
    let solution = match problem.solve() {
        Ok(sol) => sol,
        Err(_) => {
            return OptimizationResult {
                total_xp: 0.0,
                spell_casts: Vec::new(),
            };
        }
    };

    // Extract results
    let mut spell_casts = Vec::new();
    let mut total_xp = 0.0;

    for (i, spell) in castable_spells.iter().enumerate() {
        let casts = solution[spell_vars[i]];
        if casts > 1e-9 {
            let xp = casts * expected_xp_per_cast(spell);
            total_xp += xp;
            spell_casts.push(SpellCastResult {
                spell_name: spell.name.clone(),
                casts,
                xp_from_spell: xp,
            });
        }
    }

    spell_casts.sort_by(|a, b| b.xp_from_spell.partial_cmp(&a.xp_from_spell).unwrap());

    OptimizationResult {
        total_xp,
        spell_casts,
    }
}

/// Calculate optimal spell usage from expected rune drops of killing a monster.
///
/// Returns the optimization result along with the expected runes from the kills.
pub fn optimize_from_monster_kills(
    monster: &Monster,
    kills: u64,
    spells: &[Spell],
) -> (HashMap<Rune, f64>, OptimizationResult) {
    let expected_runes = monster.expected_runes_from_kills(kills);
    let result = maximize_magic_xp_f64(&expected_runes, spells);
    (expected_runes, result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::spells;
    use std::collections::HashMap;

    #[test]
    fn test_expected_xp_fire_bolt() {
        let spell = spells::fire_bolt();
        // Fire Bolt: 22.5 base XP, max hit 12
        // Expected damage: 12/2 = 6
        // Bonus XP: 4 * 6 = 24
        // Total: 22.5 + 24 = 46.5
        let xp = expected_xp_per_cast(&spell);
        assert!((xp - 46.5).abs() < 0.001);
    }

    #[test]
    fn test_expected_xp_high_alch() {
        let spell = spells::high_level_alchemy();
        // High Alch: 65 base XP, no damage
        let xp = expected_xp_per_cast(&spell);
        assert!((xp - 65.0).abs() < 0.001);
    }

    #[test]
    fn test_simple_optimization() {
        // With only fire runes and nature runes, should use high alch
        let available = HashMap::from([(Rune::Fire, 500), (Rune::Nature, 100)]);
        let all_spells = spells::all();

        let result = maximize_magic_xp(&available, &all_spells);

        // Should be able to cast 100 high alchs (needs 5 fire, 1 nature each)
        // Total XP: 100 * 65 = 6500
        assert!((result.total_xp - 6500.0).abs() < 0.1);
    }

    #[test]
    fn test_combat_spell_optimization() {
        // With air and chaos runes, should prefer wind bolt
        let available = HashMap::from([(Rune::Air, 200), (Rune::Chaos, 100)]);
        let all_spells = spells::all();

        let result = maximize_magic_xp(&available, &all_spells);

        // Wind Bolt: 2 air, 1 chaos, 13.5 + 4*6 = 37.5 XP per cast
        // Can cast 100 (limited by chaos)
        // Total XP: 100 * 37.5 = 3750
        assert!((result.total_xp - 3750.0).abs() < 0.1);
    }
}
