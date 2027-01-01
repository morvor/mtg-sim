//! Whoever activates a mana ability of a permanent with {T} in its cost taps that permanent for
//! mana (CR 106.12). Usually that's its controller; Piracy ("Until end of turn, you may tap lands
//! you don't control for mana. Spend this mana only to cast spells.") lets another player.

use super::r105_util::{add_pool, pool_count, pool_total};
use super::r603_audit_common::supported;
use mtg_engine::decision::Answer;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A game in which Piracy lets P0 tap P1's lands for mana this turn.
fn piracy() -> TestGame {
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 2);
    let card = t.hand(P0, "Piracy");
    t.cast(P0, card).go();
    t.resolve_all();
    t
}

/// `p` chooses blue when asked for a color.
fn blue(t: &mut TestGame, p: PlayerId) {
    t.answer(p, DecisionKind::Option, Answer::Index(1));
}

#[test]
fn whenever_you_tap_something_for_mana_is_about_who_taps_it() {
    cr!("106.12", "106.12a", "605.1b");
    for (name, land, made) in [
        ("Mirari's Wake", "Forest", 2),
        ("Zendikar Resurgent", "Forest", 2),
        ("Vorinclex, Voice of Hunger", "Forest", 2),
        ("Nissa, Who Shakes the World", "Forest", 2),
        ("Crypt Ghast", "Swamp", 2),
        ("Nirkana Revenant", "Swamp", 2),
        ("Leyline of Abundance", "Dryad Arbor", 2),
        ("Badgermole Cub", "Dryad Arbor", 2),
        ("Autumn Willow, Harmony", "Dryad Arbor", 2),
        // "For {C}".
        ("Forsaken Monument", "Wastes", 2),
        ("Forsaken Monument", "Forest", 1),
        // "A player taps", "a land is tapped": whoever does.
        ("Mana Flare", "Forest", 2),
    ] {
        supported(name);
        for whose in [P0, P1] {
            let mut t = piracy();
            t.battlefield(whose, name);
            let land = t.battlefield(P1, land);
            t.activate(P0, land, 0, &[]).unwrap();
            t.settle();
            let either = name == "Mana Flare";
            let n = if whose == P0 || either { made } else { 1 };
            let got = (pool_total(&t, P0), pool_total(&t, P1));
            assert_eq!(got, (n, 0), "{whose}'s {name}");
        }
    }
    // Vorinclex: "Whenever an opponent taps a land for mana, that land doesn't untap during its
    // controller's next untap step." P0 tapped P1's own land.
    for (whose, untaps) in [(P0, true), (P1, false)] {
        let mut t = piracy();
        t.battlefield(whose, "Vorinclex, Voice of Hunger");
        let land = t.battlefield(P1, "Forest");
        t.activate(P0, land, 0, &[]).unwrap();
        t.resolve_all();
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(!t.obj(land).tapped, untaps, "{whose}'s");
    }
    // Overgrowth: "Whenever enchanted land is tapped for mana, its controller adds an additional
    // {G}{G}": P1 does.
    supported("Overgrowth");
    let mut t = piracy();
    let land = t.battlefield(P1, "Forest");
    let aura = t.battlefield(P1, "Overgrowth");
    t.g.attach(aura, Entity::Object(land));
    t.g.recompute();
    t.activate(P0, land, 0, &[]).unwrap();
    t.settle();
    assert_eq!((pool_total(&t, P0), pool_total(&t, P1)), (1, 2));
}

#[test]
fn if_you_tap_something_for_mana_is_about_who_taps_it() {
    cr!("106.12", "106.12b");
    for (name, made) in [
        ("Mana Reflection", 2),
        ("Nyxbloom Ancient", 3),
        ("Virtue of Strength", 3),
    ] {
        supported(name);
        for whose in [P0, P1] {
            let mut t = piracy();
            t.battlefield(whose, name);
            let land = t.battlefield(P1, "Forest");
            t.activate(P0, land, 0, &[]).unwrap();
            t.settle();
            let n = if whose == P0 { made } else { 1 };
            assert_eq!(pool_count(&t, P0, ManaType::G), n, "{whose}'s {name}");
            // P1 taps their own.
            let land = t.battlefield(P1, "Forest");
            t.activate(P1, land, 0, &[]).unwrap();
            t.settle();
            let n = if whose == P1 { made } else { 1 };
            assert_eq!(pool_count(&t, P1, ManaType::G), n, "{whose}'s {name}");
        }
    }
    // Deep Water: "{U}: Until end of turn, if you tap a land you control for mana, it produces {U}
    // instead of any other type." Harvest Mage: "{G}, {T}, Discard a card: Until end of turn, if
    // you tap a land for mana, it produces one mana of a color of your choice instead".
    supported("Deep Water");
    supported("Harvest Mage");
    for (name, mana, [theirs, mine]) in [
        ("Deep Water", ManaType::U, [false, true]),
        ("Harvest Mage", ManaType::G, [true, true]),
    ] {
        let mut t = piracy();
        t.hand(P0, "Opt");
        let source = t.battlefield(P0, name);
        add_pool(&mut t, P0, &[mana]);
        t.activate(P0, source, 0, &[]).unwrap();
        t.resolve_all();
        for (p, changed) in [(P1, theirs), (P0, mine)] {
            let land = t.battlefield(p, "Mountain");
            blue(&mut t, P0);
            let red = pool_count(&t, P0, ManaType::R);
            t.activate(P0, land, 0, &[]).unwrap();
            let now = pool_count(&t, P0, ManaType::R);
            assert_eq!(now == red, changed, "{name}: {p}'s land");
        }
    }
    // Pulse of Llanowar: "If a basic land you control is tapped for mana, it produces mana of a
    // color of your choice instead of any other type", whoever taps it, and its controller chooses.
    supported("Pulse of Llanowar");
    for (whose, changed) in [(P0, false), (P1, true)] {
        let mut t = piracy();
        t.battlefield(whose, "Pulse of Llanowar");
        let land = t.battlefield(P1, "Mountain");
        for (p, color) in [(whose, 1), (t.g.opponents(whose)[0], 2)] {
            t.answer(p, DecisionKind::Option, Answer::Index(color));
        }
        // (So P0 can't count on a color P1 will choose.)
        let opt = t.hand(P0, "Opt");
        assert!(t.cast(P0, opt).try_go().is_err());
        t.activate(P0, land, 0, &[]).unwrap();
        assert_eq!(pool_total(&t, P0), 1);
        let ty = if changed { ManaType::U } else { ManaType::R };
        assert_eq!(pool_count(&t, P0, ty), 1, "{whose}'s");
        assert_eq!(t.cast(P0, opt).try_go().is_ok(), changed);
    }
}

#[test]
fn a_payment_counts_on_the_mana_its_player_makes_by_tapping_anothers_lands() {
    cr!("106.12", "106.12a", "106.12b", "601.2g");
    // Two Forests of P1's pay for a spell of four mana with P0's Mana Reflection or Mirari's Wake,
    // and not with P1's.
    for name in ["Mana Reflection", "Mirari's Wake"] {
        for whose in [P0, P1] {
            let mut t = piracy();
            t.battlefield(whose, name);
            t.lands(P1, "Forest", 2);
            let card = t.hand(P0, "Ironroot Treefolk");
            let forest = t.battlefield(P0, "Forest");
            let cast = t.cast(P0, card).try_go();
            assert_eq!(cast.is_ok(), whose == P0, "{whose}'s {name}");
            assert_eq!(t.obj(forest).tapped, whose == P0);
        }
    }
}
