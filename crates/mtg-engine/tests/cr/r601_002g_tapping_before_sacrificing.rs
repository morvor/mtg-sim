//! CR 601.2g, 605.3a: the automatic payment taps permanents for mana before it sacrifices
//! any, and lands before creatures, also when what it taps could make more kinds of mana
//! (register `automatic-mana-payment`: "lands before creatures, tapping before sacrificing",
//! and only among equals those that make fewer kinds first). (Found in the review of item
//! leftovers-dec23-1: Dark Ritual sacrificed a Blood Vassal, and Giant Growth tapped a
//! Llanowar Elves, rather than tap a Guildgate.)

use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's main phase with these permanents.
fn board(names: &[&str]) -> (TestGame, Vec<ObjectId>) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let permanents = names.iter().map(|n| t.battlefield(P0, n)).collect();
    (t, permanents)
}

/// Casts `spell` and says which of the permanents are left, and which of those untapped.
fn left(t: &mut TestGame, permanents: &[ObjectId], spell: &str, x: Option<i64>) -> Vec<String> {
    let card = t.hand(P0, spell);
    let mut cast = t.cast(P0, card);
    if let Some(x) = x {
        cast = cast.x(x);
    }
    if ["Giant Growth", "Howl from Beyond", "Murder"].contains(&spell) {
        cast = cast.target(permanents[0]);
    }
    cast.go();
    let there = permanents.iter().filter(|o| t.on_battlefield(**o));
    there
        .map(|o| {
            let o = t.g.obj(*o);
            format!(
                "{}{}",
                o.chars.name,
                if o.tapped { " (tapped)" } else { "" }
            )
        })
        .collect()
}

/// Dark Ritual's {B} from a Guildgate ("{T}: Add {B} or {G}.") or Birds of Paradise ("{T}:
/// Add one mana of any color.") rather than from Blood Vassal ("Sacrifice this creature: Add
/// {B}{B}.") or Lotus Petal ("{T}, Sacrifice this artifact: Add one mana of any color.").
#[test]
fn a_permanent_is_tapped_rather_than_another_sacrificed() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    for (taps, sacrifices) in [
        ("Golgari Guildgate", "Blood Vassal"),
        ("Birds of Paradise", "Blood Vassal"),
        ("Golgari Guildgate", "Lotus Petal"),
        ("Birds of Paradise", "Lotus Petal"),
    ] {
        for order in [[taps, sacrifices], [sacrifices, taps]] {
            let (mut t, permanents) = board(&order);
            let mut left = left(&mut t, &permanents, "Dark Ritual", None);
            left.sort_by_key(|n| n != &format!("{taps} (tapped)"));
            assert_eq!(left, [format!("{taps} (tapped)"), sacrifices.to_string()]);
        }
    }
}

/// Also for generic mana (Divination, {2}{U}), and for X (Howl from Beyond, {X}{B}).
#[test]
fn also_for_generic_mana_and_x() {
    cr!("601.2g", "107.3a");
    interp!("automatic-mana-payment");
    let gate = "Golgari Guildgate";
    let (mut t, permanents) = board(&["Blood Vassal", gate, gate, "Island"]);
    assert_eq!(
        left(&mut t, &permanents, "Divination", None),
        [
            "Blood Vassal",
            "Golgari Guildgate (tapped)",
            "Golgari Guildgate (tapped)",
            "Island (tapped)"
        ]
    );
    let (mut t, permanents) = board(&["Grizzly Bears", "Blood Vassal", gate, gate]);
    assert_eq!(
        left(&mut t, &permanents, "Howl from Beyond", Some(1)),
        [
            "Grizzly Bears",
            "Blood Vassal",
            "Golgari Guildgate (tapped)",
            "Golgari Guildgate (tapped)"
        ]
    );
}

/// What the others can't pay is still paid by sacrificing (Murder, {1}{B}{B}), and mana in the
/// pool comes first.
#[test]
fn a_permanent_is_sacrificed_when_the_others_dont_suffice() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    let gate = "Golgari Guildgate";
    let (mut t, permanents) = board(&["Grizzly Bears", "Blood Vassal", gate]);
    assert_eq!(
        left(&mut t, &permanents, "Murder", None),
        ["Grizzly Bears", "Golgari Guildgate (tapped)"]
    );
    let (mut t, permanents) = board(&["Blood Vassal", gate]);
    t.g.player_mut(P0).mana_pool.add_type(ManaType::B, 1);
    assert_eq!(
        left(&mut t, &permanents, "Dark Ritual", None),
        ["Blood Vassal", "Golgari Guildgate"]
    );
}

/// Giant Growth's {G}, the generic mana of Divination and the X of Howl from Beyond from
/// Guildgates rather than from Llanowar Elves ("{T}: Add {G}.").
#[test]
fn a_land_is_tapped_rather_than_a_creature() {
    cr!("601.2g", "605.3a", "107.3a");
    interp!("automatic-mana-payment");
    let (elves, gate) = ("Llanowar Elves", "Golgari Guildgate");
    for (others, spell, x) in [
        (vec![gate], "Giant Growth", None),
        (vec!["Island", gate, gate], "Divination", None),
        (vec!["Swamp", gate, gate], "Howl from Beyond", Some(2)),
    ] {
        for elves_first in [true, false] {
            let mut names = others.clone();
            names.insert(if elves_first { 0 } else { others.len() }, elves);
            names.insert(0, "Grizzly Bears");
            let (mut t, permanents) = board(&names);
            let mut left = left(&mut t, &permanents, spell, x);
            left.retain(|n| !n.ends_with(" (tapped)"));
            assert_eq!(left, ["Grizzly Bears", elves], "{spell}");
        }
    }
}
