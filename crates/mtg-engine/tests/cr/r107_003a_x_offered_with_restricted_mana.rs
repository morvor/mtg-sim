//! CR 107.3a, 601.2h, 602.2b: the greatest X offered, a spell's default (register
//! `default-numbers`), is one that can be paid for with the mana that may be spent on X
//! ("Spend only white mana on X."), what the cost's other parts take left out.

use crate::r601_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's main phase, with these lands.
fn with_lands(lands: &[(&str, usize)]) -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for (land, n) in lands {
        t.lands(P0, land, *n);
    }
    t
}

/// Atalya, Samite Master ("{X}, {T}: Choose one — ... Spend only white mana on X."), Crypt
/// Rats ("{X}: ... Spend only black mana on X.") and Crimson Hellkite ("{X}, {T}: ... Spend
/// only red mana on X.") with two lands of the color and three others.
#[test]
fn an_abilitys_greatest_x_counts_only_the_mana_that_can_be_spent_on_it() {
    cr!("107.3a", "602.2b", "601.2h");
    interp!("default-numbers");
    ruling!(
        "Atalya, Samite Master",
        "Spending only white mana applies to the ability regardless of which mode you choose."
    );
    for (card, own) in [
        ("Atalya, Samite Master", "Plains"),
        ("Crypt Rats", "Swamp"),
        ("Crimson Hellkite", "Mountain"),
    ] {
        let mut t = with_lands(&[(own, 2), ("Forest", 3)]);
        let source = t.battlefield(P0, card);
        let bears = t.battlefield(P1, "Craw Wurm");
        t.answer(P0, DecisionKind::X, Answer::Number(2));
        if card == "Atalya, Samite Master" {
            // "You gain X life."
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            t.activate(P0, source, 0, &[]).expect(card);
        } else if card == "Crypt Rats" {
            t.activate(P0, source, 0, &[]).expect(card);
        } else {
            t.activate(P0, source, 0, &[Entity::Object(bears)])
                .expect(card);
        }
        assert_eq!(offered_x_max(&t, P0), Some(2), "{card}");
        t.resolve_all();
        match card {
            "Atalya, Samite Master" => assert_eq!(t.life(P0), 22),
            "Crypt Rats" => assert_eq!(t.life(P1), 18),
            _ => assert_eq!(t.obj_now(bears).damage, 2),
        }
    }
}

/// With an effect that makes the ability cost more, the increase may be paid with any mana
/// (Suppression Field: "Activated abilities cost {2} more to activate unless they're mana
/// abilities.").
#[test]
fn a_cost_increase_isnt_paid_with_the_mana_for_x() {
    cr!("107.3a", "601.2f", "602.2b");
    ruling!(
        "Atalya, Samite Master",
        "Cost modifiers which add a cost are not restricted to only white mana."
    );
    for (others, greatest) in [(3, 2), (1, 1)] {
        let mut t = with_lands(&[("Plains", 2), ("Forest", others)]);
        t.battlefield(P1, "Suppression Field");
        let atalya = t.battlefield(P0, "Atalya, Samite Master");
        t.answer(P0, DecisionKind::X, Answer::Number(greatest));
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
        t.activate(P0, atalya, 0, &[]).expect("activate");
        assert_eq!(offered_x_max(&t, P0), Some(greatest));
        t.resolve_all();
        assert_eq!(t.life(P0), 20 + greatest as i32);
    }
}

/// Drain Life ({X}{1}{B}), Consume Spirit ({X}{1}{B}) and Soul Burn ({X}{2}{B}, "Spend only
/// black and/or red mana on X."): the default X is the greatest that can be paid for.
#[test]
fn a_spells_greatest_x_counts_only_the_mana_that_can_be_spent_on_it() {
    cr!("107.3a", "601.2b", "601.2h");
    interp!("default-numbers");
    for (card, lands, greatest) in [
        // {B} for {B}, a Forest for {1}, two {B} for X.
        ("Drain Life", [("Swamp", 3), ("Forest", 4)], 2),
        ("Consume Spirit", [("Swamp", 3), ("Forest", 4)], 2),
        // A Swamp pays {1}.
        ("Drain Life", [("Swamp", 4), ("Forest", 0)], 2),
        ("Soul Burn", [("Swamp", 3), ("Forest", 4)], 2),
        ("Soul Burn", [("Swamp", 2), ("Mountain", 5)], 4),
    ] {
        let mut t = with_lands(&lands);
        let spell = t.hand(P0, card);
        t.cast(P0, spell).target(P1).go();
        assert_eq!(offered_x_max(&t, P0), Some(greatest), "{card} {lands:?}");
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - greatest as i32);
    }
}

/// Mana that may be spent as though it were black pays for X (Chromatic Orrery: "You may spend
/// mana as though it were mana of any color."): every land's does.
#[test]
fn mana_spent_as_though_it_were_of_any_color_pays_for_x() {
    cr!("107.3a", "609.4b");
    let mut t = with_lands(&[("Forest", 5)]);
    let orrery = t.battlefield(P0, "Chromatic Orrery");
    t.g.obj_mut(orrery).tapped = true;
    let drain = t.hand(P0, "Drain Life");
    t.cast(P0, drain).target(P1).go();
    assert_eq!(offered_x_max(&t, P0), Some(3));
}

/// So does mana of any type where an effect says so, for the card it lets a player cast (Gonti,
/// Lord of Luxury: "You may cast that card for as long as it remains exiled, and mana of any
/// type can be spent to cast that spell.").
#[test]
fn mana_of_any_type_pays_for_x() {
    cr!("107.3a", "118.14", "609.4b");
    let mut t = with_lands(&[("Forest", 5)]);
    let drain = t.library_top(P1, "Drain Life");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_choose_moved(P0, &[Entity::Object(drain)]);
    t.enter(P0, "Gonti, Lord of Luxury");
    t.resolve_all();
    let drain = t.g.current(drain);
    t.cast(P0, drain).target(P1).go();
    assert_eq!(offered_x_max(&t, P0), Some(3));
}

/// Nor is the greatest X unknown where only such mana pays for the colored symbols: P0 casts P1's
/// Primordial Hydra ({X}{G}{G}) with five lands that don't make green mana ("mana of any type can
/// be spent", "you may spend mana as though it were mana of any color", "you may spend colorless
/// mana as though ...", "you may spend mana from snow sources as though ...").
#[test]
fn an_x_is_offered_where_other_mana_pays_for_the_colored_symbols() {
    cr!("107.3a", "118.14", "601.2h", "609.4b");
    interp!("default-numbers");
    for (card, land) in [
        ("Hostage Taker", "Island"),
        ("Hurl Through Hell", "Island"),
        ("Abstruse Appropriation", "Wastes"),
        ("Draugr Necromancer", "Snow-Covered Swamp"),
    ] {
        let mut t = with_lands(&[(land, 5)]);
        let hydra = t.battlefield(P1, "Primordial Hydra");
        t.g.add_counters(Entity::Object(hydra), "+1/+1", 1, None);
        match card {
            "Hostage Taker" => {
                t.answer_targets(P0, &[Entity::Object(hydra)]);
                t.enter(P0, card);
            }
            "Draugr Necromancer" => {
                t.battlefield(P0, card);
                t.g.destroy(hydra, None);
            }
            _ => {
                t.battlefield(P0, "Omniscience");
                let spell = t.hand(P0, card);
                let cast = t.cast(P0, spell).method(CastMethod::Free);
                cast.target(hydra).go();
            }
        }
        t.resolve_all();
        let hydra = t.g.current(hydra);
        assert_eq!(t.zone(hydra), Zone::Exile, "{card}");
        t.cast(P0, hydra).go();
        assert_eq!(offered_x_max(&t, P0), Some(3), "{card}");
        t.resolve_all();
        let hydra = t.g.current(hydra);
        assert_eq!(t.counters(hydra, "+1/+1"), 3, "{card}");
    }
}

/// Where X can't be 0, a spell can be cast only with the mana its least X needs: Drain Life's
/// mana value must be odd (Void Winnower: "Your opponents can't cast spells with even mana
/// values. (Zero is even.)"), so X is at least 1, for which a Forest can't pay.
#[test]
fn a_spell_is_castable_only_with_the_mana_its_least_x_needs() {
    cr!("107.3a", "202.3e", "601.2h", "601.3");
    ruling!(
        "Void Winnower",
        "For spells with {X} in their mana costs, use the value chosen for X to determine if the spell's mana value is even or not."
    );
    for (swamps, castable) in [(1, false), (2, true)] {
        let mut t = with_lands(&[("Swamp", swamps), ("Forest", 3)]);
        t.battlefield(P1, "Void Winnower");
        let drain = t.hand(P0, "Drain Life");
        assert_eq!(
            can_cast(&mut t, P0, drain, CastMethod::Normal),
            castable,
            "{swamps} Swamps"
        );
    }
}

/// An ability's other cost parts take what makes the mana: Crimson Hellkite taps for its own
/// ability, so the mana it could make by tapping isn't offered for X (Cryptolith Rite:
/// "Creatures you control have '{T}: Add one mana of any color.'").
#[test]
fn an_abilitys_greatest_x_leaves_out_the_mana_its_own_tapping_makes() {
    cr!("107.3a", "602.2b", "118.3");
    let mut t = with_lands(&[("Mountain", 2)]);
    t.battlefield(P0, "Cryptolith Rite");
    let hellkite = t.battlefield(P0, "Crimson Hellkite");
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.activate(P0, hellkite, 0, &[Entity::Object(wurm)])
        .expect("activate");
    assert_eq!(offered_x_max(&t, P0), Some(2));
}
