//! Bugs the properties 9 to 14 of `docs/PROPERTIES.md` found (work item property-tests-3).

use crate::r601_audit_common::{can_cast, supported, untapped_lands};
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase(battlefield: &[&str], lands: &[&str]) -> TestGame {
    let mut t = TestGame::new(2);
    for c in battlefield {
        supported(c);
        t.battlefield(P0, c);
    }
    for l in lands {
        t.lands(P0, l, 1);
    }
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Chromatic Orrery: "You may spend mana as though it were mana of any color." Mycosynth
/// Lattice: "Players may spend mana as though it were mana of any color." A Phyrexian mana
/// symbol is a colored mana symbol, paid with one mana of its color or 2 life (107.4f), so any
/// mana pays it; the engine left Phyrexian symbols out (property 14, payment).
#[test]
fn mana_spent_as_though_any_color_pays_phyrexian_symbols() {
    cr!("107.4f", "609.4b");
    supported("Vault Skirge"); // {1}{B/P}
    supported("Ajani, Sleeper Agent"); // {1}{G}{G/W/P}{W}
    for any in ["Chromatic Orrery", "Mycosynth Lattice"] {
        for (card, lands, life) in [
            ("Vault Skirge", 2, 1),
            ("Vault Skirge", 1, 3),
            ("Ajani, Sleeper Agent", 4, 1),
            ("Ajani, Sleeper Agent", 3, 3),
        ] {
            let mut t = main_phase(&[any], &vec!["Island"; lands]);
            for o in t.named_on_battlefield("Chromatic Orrery") {
                t.g.tap(o);
            }
            t.g.players[0].life = life;
            let c = t.hand(P0, card);
            assert!(can_cast(&mut t, P0, c, CastMethod::Normal), "{card} with {any}, {lands} Islands");
            t.cast(P0, c).go();
            assert_eq!(untapped_lands(&t, P0), 0);
            // The mana of the lands pays all of it, or 2 life the Phyrexian symbol.
            assert_eq!(t.life(P0), 1, "{card} with {any}, {lands} Islands");
        }
    }
    // Without it, Islands pay only the {1}.
    let mut t = main_phase(&[], &["Island"; 2]);
    t.g.players[0].life = 1;
    let c = t.hand(P0, "Vault Skirge");
    assert!(!can_cast(&mut t, P0, c, CastMethod::Normal));
}

/// Training Grounds: "Activated abilities of creatures you control cost {2} less to activate.
/// This effect can't reduce the mana in that cost to less than one mana." Hex Parasite: "{X}{B/P}:
/// Remove up to X counters from target permanent. ..." with X = 2: {B}, or, paying 2 life for
/// {B/P} (announced before the total cost is determined, 601.2b, 602.2b), {1} and 2 life. The
/// engine let the automatic payment pay 2 life alone (property 14, payment).
#[test]
fn a_minimum_of_one_mana_counts_a_phyrexian_symbol_only_if_mana_pays_it() {
    cr!("107.4f", "601.2b", "601.2f", "602.2b");
    interp!("one-mana-minimum-counts-the-mana-announced");
    supported("Hex Parasite");
    // (lands, how {B/P} is announced: 0 leaves it to the automatic payment, 1 mana, 2 life;
    // whether X = 2 can be paid, and the life paid)
    for (lands, way, paid) in [
        (&["Swamp"][..], 0, Some(0)),
        (&["Swamp"], 1, Some(0)),
        (&["Swamp"], 2, Some(2)),
        (&["Island"], 0, Some(2)),
        (&["Island"], 1, None),
        (&["Island"], 2, Some(2)),
        (&[], 0, None),
        (&[], 2, None),
    ] {
        let mut t = main_phase(&["Training Grounds"], lands);
        let hex = t.battlefield(P0, "Hex Parasite");
        t.answer(P0, DecisionKind::X, Answer::Number(2));
        t.answer(P0, DecisionKind::Option, Answer::Index(way));
        let done = t.activate(P0, hex, 0, &[Entity::Object(hex)]);
        assert_eq!(done.is_ok(), paid.is_some(), "{lands:?}, announced {way}");
        if let Some(life) = paid {
            assert_eq!(t.life(P0), 20 - life, "{lands:?}, announced {way}");
            assert_eq!(untapped_lands(&t, P0), 0, "{lands:?}, announced {way}");
        }
    }
    // With X = 0 there's no generic mana to reduce: 2 life pays it all.
    let mut t = main_phase(&["Training Grounds"], &[]);
    let hex = t.battlefield(P0, "Hex Parasite");
    t.answer(P0, DecisionKind::X, Answer::Number(0));
    t.activate(P0, hex, 0, &[Entity::Object(hex)])
        .expect("2 life");
    assert_eq!(t.life(P0), 18);
}

/// Two Phyrexian symbols: Tekuthal, Inquiry Dominus's "{1}{U/P}{U/P}, Remove three counters
/// ...": with Training Grounds, {U}{U}, {U} and 2 life, or {1} and 4 life.
#[test]
fn a_minimum_of_one_mana_with_two_phyrexian_symbols() {
    cr!("107.4f", "601.2b", "601.2f", "602.2b");
    interp!("one-mana-minimum-counts-the-mana-announced");
    supported("Tekuthal, Inquiry Dominus");
    for (lands, life) in [
        (&["Island", "Island"][..], Some(0)),
        (&["Island"], Some(2)),
        (&["Swamp"], Some(4)),
        (&[], None),
    ] {
        let mut t = main_phase(&["Training Grounds"], lands);
        let god = t.battlefield(P0, "Tekuthal, Inquiry Dominus");
        let ring = t.battlefield(P0, "Sol Ring");
        t.g.tap(ring);
        t.g.objects[ring.0 as usize]
            .counters
            .insert("charge".into(), 3);
        t.g.dirty = true;
        let done = t.activate(P0, god, 0, &[]);
        assert_eq!(done.is_ok(), life.is_some(), "{lands:?}");
        if let Some(n) = life {
            assert_eq!(t.life(P0), 20 - n, "{lands:?}");
            assert_eq!(untapped_lands(&t, P0), 0, "{lands:?}");
        }
    }
}

/// Migratory Greathorn: "Mutate {2}{G}". Casting it for its mutate cost needs a non-Human
/// creature its owner owns to target (702.140a, 601.2c): the engine offered it with none, and
/// every attempt was reversed (property 9, legal actions).
#[test]
fn a_spell_is_offered_for_its_mutate_cost_only_with_a_creature_to_target() {
    cr!("601.2c", "702.140a");
    supported("Migratory Greathorn");
    let mutate = CastMethod::Keyword(KeywordKind::Mutate);
    // (whose creature it is, its name, whether it can be the target)
    for (creature, ok) in [
        (None, false),
        (Some((P0, "Grizzly Bears")), true),
        (Some((P1, "Grizzly Bears")), false),
        // A Human.
        (Some((P0, "Savannah Lions")), true),
        (Some((P0, "Elite Vanguard")), false),
    ] {
        let mut t = main_phase(&[], &["Forest"; 4]);
        if let Some((p, name)) = creature {
            t.battlefield(p, name);
        }
        let c = t.hand(P0, "Migratory Greathorn");
        assert_eq!(can_cast(&mut t, P0, c, mutate.clone()), ok, "{creature:?}");
        assert!(can_cast(&mut t, P0, c, CastMethod::Normal), "{creature:?}");
    }
}
