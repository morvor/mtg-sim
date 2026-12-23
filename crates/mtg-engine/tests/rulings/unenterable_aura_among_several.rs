//! A choice of several cards to put onto the battlefield doesn't offer an Aura that couldn't
//! enter (register `unenterable-aura-not-chosen`): "If the Aura can't legally be attached to
//! anything, you can't choose to put it onto the battlefield" (Genesis Ultimatum's and
//! Knickknack Ouphe's rulings; CR 303.4g, 608.2d).

use crate::r_s01_common::supported;
use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The candidates of P0's choices since decision `from`.
fn offered(t: &TestGame, from: usize) -> Vec<Vec<Entity>> {
    t.asked()[from..]
        .iter()
        .filter(|(p, _)| *p == P0)
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .collect()
}

/// Checks that P0 was offered `card` (as it was then) and not `aura`.
fn check(t: &TestGame, from: usize, card: ObjectId, aura: ObjectId, name: &str) {
    let all: Vec<Entity> = offered(t, from).into_iter().flatten().collect();
    assert!(
        all.contains(&Entity::Object(card)),
        "{name}: {all:?}\n{}",
        t.dump_log()
    );
    assert!(
        !all.contains(&Entity::Object(aura)),
        "{name}: {all:?}\n{}",
        t.dump_log()
    );
}

fn pool(t: &mut TestGame) {
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
    ] {
        for _ in 0..7 {
            t.g.players[P0.idx()].mana_pool.add_type(ty, 1);
        }
    }
}

#[test]
fn an_aura_that_couldnt_enter_isnt_offered_among_the_cards_dug_up() {
    cr!("303.4g", "608.2d");
    interp!("unenterable-aura-not-chosen");
    ruling!(
        "Genesis Ultimatum",
        "If the Aura can’t legally be attached to anything, you can’t choose to put it onto the battlefield; in this case, it would be put into your hand along with any other cards that weren’t put onto the battlefield this way."
    );
    supported("Genesis Ultimatum");
    // No creature is on the battlefield (the Bears among the five cards can't be enchanted,
    // as it enters at the same time): Pacifism isn't offered, and goes to the hand.
    let mut t = TestGame::new(2);
    let pacifism = t.library_top(P0, "Pacifism");
    let bears = t.library_top(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    pool(&mut t);
    let c = t.hand(P0, "Genesis Ultimatum");
    t.cast(P0, c).go();
    t.answer_choose(P0, &[Entity::Object(pacifism), Entity::Object(bears)]);
    let from = t.asked().len();
    t.resolve_all();
    check(&t, from, bears, pacifism, "Genesis Ultimatum");
    assert!(t.in_hand(P0, "Pacifism"), "{}", t.dump_log());
}

#[test]
fn knickknack_ouphe_offers_only_the_auras_that_could_enter() {
    cr!("303.4g", "608.2d");
    interp!("unenterable-aura-not-chosen");
    ruling!(
        "Knickknack Ouphe",
        "If the Aura can't legally be attached to anything, you can't choose to put it onto the battlefield at all."
    );
    supported("Knickknack Ouphe");
    // Ouphe itself can be enchanted by Rancor; no land is there for Wild Growth.
    let mut t = TestGame::new(2);
    let growth = t.library_top(P0, "Wild Growth");
    let rancor = t.library_top(P0, "Rancor");
    t.set_step(P0, Step::PrecombatMain);
    pool(&mut t);
    let c = t.hand(P0, "Knickknack Ouphe");
    t.cast(P0, c).x(2).go();
    let from = t.asked().len();
    t.resolve_all();
    check(&t, from, rancor, growth, "Knickknack Ouphe");
}

#[test]
fn an_aura_that_couldnt_enter_isnt_offered_among_the_cards_moved() {
    cr!("303.4g", "608.2d");
    interp!("unenterable-aura-not-chosen");
    ruling!(
        "Eerie Ultimatum",
        "If the Aura can’t legally be attached to anything, it remains in its current zone."
    );
    // "Return any number of permanent cards with different names from your graveyard to the
    // battlefield." and "For each permanent type, return up to one card of that type from
    // your graveyard to the battlefield."
    for name in ["Eerie Ultimatum", "Revival Experiment"] {
        supported(name);
        for creature in [false, true] {
            let mut t = TestGame::new(2);
            let pacifism = t.graveyard(P0, "Pacifism");
            let anthem = t.graveyard(P0, "Glorious Anthem");
            if creature {
                t.battlefield(P1, "Grizzly Bears");
            }
            t.set_step(P0, Step::PrecombatMain);
            pool(&mut t);
            let c = t.hand(P0, name);
            t.cast(P0, c).go();
            let from = t.asked().len();
            t.resolve_all();
            if creature {
                let all: Vec<Entity> = offered(&t, from).into_iter().flatten().collect();
                assert!(all.contains(&Entity::Object(pacifism)), "{name}: {all:?}");
            } else {
                check(&t, from, anthem, pacifism, name);
                assert!(t.in_graveyard(P0, "Pacifism"));
            }
        }
    }
}

#[test]
fn an_aura_that_couldnt_enter_isnt_offered_from_the_hand() {
    cr!("303.4g", "608.2d");
    interp!("unenterable-aura-not-chosen");
    supported("Redshift, Rocketeer Chief");
    // Redshift: "Exhaust — {10}{R}{G}: Put any number of permanent cards from your hand onto
    // the battlefield." No land is on the battlefield for Wild Growth; Redshift is there for
    // Pacifism.
    let mut t = TestGame::new(2);
    let redshift = t.battlefield(P0, "Redshift, Rocketeer Chief");
    let growth = t.hand(P0, "Wild Growth");
    let pacifism = t.hand(P0, "Pacifism");
    t.set_step(P0, Step::PrecombatMain);
    pool(&mut t);
    let from = t.asked().len();
    t.activate(P0, redshift, 1, &[]).unwrap();
    t.resolve_all();
    check(&t, from, pacifism, growth, "Redshift");
}

#[test]
fn aurora_awakener_offers_only_the_cards_that_could_enter() {
    cr!("303.4g", "608.2d");
    interp!("unenterable-aura-not-chosen");
    ruling!(
        "Aurora Awakener",
        "If the Aura can't legally be attached to anything, it remains in its current zone."
    );
    supported("Aurora Awakener");
    // "... reveal cards from the top of your library until you reveal X permanent cards ...
    // Put any number of those permanent cards onto the battlefield": X is 2 (green, white).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Glorious Anthem");
    let growth = t.library_top(P0, "Wild Growth");
    let bears = t.library_top(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    pool(&mut t);
    let c = t.hand(P0, "Aurora Awakener");
    t.cast(P0, c).go();
    let from = t.asked().len();
    t.resolve_all();
    check(&t, from, bears, growth, "Aurora Awakener");
}

#[test]
fn an_aura_can_be_chosen_to_enter_face_down_with_nothing_to_enchant() {
    cr!("708.2", "708.3");
    interp!("unenterable-aura-not-chosen");
    ruling!(
        "Tezzeret, Cruel Machinist",
        "Cards put onto the battlefield using Tezzeret's third ability enter the battlefield as 5/5 artifact creatures. They don't enter the battlefield with their own characteristics and then become 5/5."
    );
    supported("Tezzeret, Cruel Machinist");
    // "−7: Put any number of cards from your hand onto the battlefield face down. They're
    // 5/5 artifact creatures." No creature is there for Pacifism.
    let mut t = TestGame::new(2);
    let tezzeret = t.battlefield(P0, "Tezzeret, Cruel Machinist");
    t.g.add_counters(Entity::Object(tezzeret), "loyalty", 7, None);
    let pacifism = t.hand(P0, "Pacifism");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_choose(P0, &[Entity::Object(pacifism)]);
    t.activate(P0, tezzeret, 2, &[]).expect("−7");
    t.resolve_all();
    assert!(t.on_battlefield(pacifism), "{}", t.dump_log());
    let entered = t.obj_now(pacifism);
    assert!(entered.face_down && entered.is_creature() && entered.attached_to.is_none());
    assert_eq!(t.pt(pacifism), (5, 5));
}
