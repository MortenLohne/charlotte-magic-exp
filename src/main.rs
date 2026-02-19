mod data;
mod optimizer;
mod types;

pub use optimizer::{
    OptimizationResult, SpellCastResult, expected_xp_per_cast, maximize_magic_xp,
    maximize_magic_xp_f64, optimize_from_monster_kills,
};
pub use types::{Monster, Rune, RuneDrop, RuneStack, Spell};

fn print_result(result: &OptimizationResult, kills: u64) {
    println!("Optimal spell usage:");
    for cast in &result.spell_casts {
        println!(
            "  {:24}: {:.1} casts ({:.1} XP)",
            cast.spell_name, cast.casts, cast.xp_from_spell
        );
    }
    println!();
    println!("Total magic XP: {:.1}", result.total_xp);
    println!("Magic XP per kill: {:.2}", result.total_xp / kills as f64);
}

fn main() {
    use types::Rune;

    println!("Charlotte's Magic Calculator");
    println!("============================\n");

    let kills = 100_000;
    let monster = data::ogress_warrior();
    let all_spells = data::spells::all();

    println!(
        "Calculating optimal magic XP from {} {} kills...\n",
        kills, monster.name
    );

    let (expected_runes, result) = optimize_from_monster_kills(&monster, kills, &all_spells);

    println!("Expected runes from {} kills:", kills);
    let mut runes: Vec<_> = expected_runes.iter().collect();
    runes.sort_by(|(a, _), (b, _)| format!("{:?}", a).cmp(&format!("{:?}", b)));
    for (rune, qty) in runes {
        println!("  {:?}: {:.1}", rune, qty);
    }

    // No staff
    println!();
    println!("=== No elemental staff ===");
    print_result(&result, kills);

    // Test each elemental staff
    let elemental_runes = [
        (Rune::Air, "Staff of Air"),
        (Rune::Water, "Staff of Water"),
        (Rune::Earth, "Staff of Earth"),
        (Rune::Fire, "Staff of Fire"),
    ];

    for (staff_rune, staff_name) in elemental_runes {
        println!();
        println!("=== {} (infinite {:?} runes) ===", staff_name, staff_rune);

        // Copy expected runes and set the staff's rune to "infinite"
        let mut runes_with_staff = expected_runes.clone();
        runes_with_staff.insert(staff_rune, 1e15); // Effectively infinite

        let result = maximize_magic_xp_f64(&runes_with_staff, &all_spells);
        print_result(&result, kills);
    }
}
