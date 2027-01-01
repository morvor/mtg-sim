//! Sagas and planeswalkers that have no abilities as they enter the battlefield, and so don't get
//! the counters their intrinsic abilities would give them: what Wizards' rules team wrote
//! (`docs/wizards-answers/index.tsv`).

use crate::r_s01_common::supported;
use crate::r_s02_common::destroy;
use crate::wizards_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Answer;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn lore(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, "lore")
}

/// The texts of the permanent's abilities.
fn texts(t: &mut TestGame, id: ObjectId) -> Vec<String> {
    t.g.recompute();
    let abilities = &t.obj_now(id).chars.abilities;
    assert!(abilities
        .iter()
        .all(|a| !matches!(a.kind, AbilityKind::Unsupported(_))));
    abilities.iter().map(|a| a.text.to_string()).collect()
}

/// P0's Urza's Saga, played after `others` are on the battlefield under P1's control.
fn urzas_saga(others: &[&str], own: &[&str]) -> (TestGame, ObjectId, Vec<ObjectId>) {
    supported("Urza's Saga");
    let mut t = game_of(2);
    let others = others
        .iter()
        .map(|n| {
            supported(n);
            if *n == "Alpine Moon" {
                let name = Answer::Text("Urza's Saga".into());
                t.answer(P1, DecisionKind::Name, name);
                return t.enter(P1, n);
            }
            t.battlefield(P1, n)
        })
        .collect();
    for n in own {
        supported(n);
        t.battlefield(P0, n);
    }
    let saga = t.hand(P0, "Urza's Saga");
    t.play_land(P0, saga).unwrap();
    t.settle();
    let saga = t.g.current(saga);
    (t, saga, others)
}

/// Wizards' "Secrets of Strixhaven Update Bulletin" (Apr 15, 2026, magic.wizards.com): entering with
/// a lore counter is now an intrinsic ability of Sagas, so "Urza's Saga will now enter with zero lore
/// counters instead of one while Blood Moon is on the battlefield." The same with the other effects
/// that make it only a basic land type, and with Doubling Season, which has nothing to double.
#[test]
fn urzas_saga_enters_without_a_lore_counter_under_blood_moon() {
    cr!("715.3a", "715.3c", "715.4", "305.7", "614.12");
    interp!("urzas-saga-under-blood-moon-enters-without-a-lore-counter");
    for (moon, mana, subtype) in [
        ("Blood Moon", "{R}", "Mountain"),
        ("Magus of the Moon", "{R}", "Mountain"),
        ("Harbinger of the Seas", "{U}", "Island"),
    ] {
        for own in [&[][..], &["Doubling Season"][..]] {
            let (mut t, saga, moons) = urzas_saga(&[moon], own);
            assert_eq!((lore(&t, saga), t.stack_len()), (0, 0), "{moon} {own:?}");
            let text = texts(&mut t, saga);
            assert_eq!(text.len(), 1, "{moon}: {text:?}");
            assert!(text[0].contains(mana), "{moon}: {text:?}");
            assert!(is_a(&mut t, saga, "Saga") && is_a(&mut t, saga, subtype));
            // It gets none in P0's next precombat main phase, and it isn't sacrificed.
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            t.settle();
            assert_eq!((lore(&t, saga), t.stack_len()), (0, 0), "{moon}");
            assert!(t.on_battlefield(saga));
            // With the Moon gone it's a Saga like any other. (Doubling Season is about counters
            // put by effects, not by the rules, CR 715.3c.)
            t.advance_to(P1, Step::PrecombatMain);
            destroy(&mut t, moons[0]);
            t.advance_to(P0, Step::PrecombatMain);
            assert_eq!(lore(&t, saga), 1, "{moon}");
            t.resolve_all();
            let text = texts(&mut t, saga);
            assert!(text.iter().any(|a| a.contains("{T}: Add {C}")), "{text:?}");
        }
    }
}

/// Effects that leave it its abilities leave it its counter.
#[test]
fn urzas_saga_with_an_added_land_type_enters_with_a_lore_counter() {
    cr!("715.3a", "305.7");
    interp!("urzas-saga-under-blood-moon-enters-without-a-lore-counter");
    let (t, saga, _) = urzas_saga(&["Urborg, Tomb of Yawgmoth"], &[]);
    assert_eq!((lore(&t, saga), t.stack_len()), (1, 1));
    let (t, saga, _) = urzas_saga(&[], &["Doubling Season"]);
    assert_eq!(lore(&t, saga), 2);
}

/// Alpine Moon: "Lands your opponents control with the chosen name lose all land types and
/// abilities, and they gain "{T}: Add one mana of any color.""
#[test]
fn urzas_saga_named_by_alpine_moon_enters_without_a_lore_counter() {
    cr!("715.3a", "613.1f", "614.12");
    interp!("no-intrinsic-entering-counters-without-abilities");
    ruling!(
        "Alpine Moon",
        "The same is also true of any other abilities that modify how a land enters the battlefield"
    );
    let (mut t, saga, _) = urzas_saga(&["Alpine Moon"], &[]);
    assert_eq!((lore(&t, saga), t.stack_len()), (0, 0));
    let text = texts(&mut t, saga);
    assert_eq!(text.len(), 1, "{text:?}");
    assert!(text[0].contains("any color"), "{text:?}");
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lkhnngao7c2b and .../post/3lkhnzdg6jc2b (Matt
/// Tabak, Mar 16, 2025): CR 614.12 looks ahead to the permanent as it will exist, so Humility and
/// Dress Down shut off what an entering creature's abilities say of its entry. A creature Saga's
/// intrinsic ability (CR 715.3a) is no different.
#[test]
fn a_creature_saga_enters_without_a_lore_counter_if_it_has_no_abilities() {
    cr!("715.3a", "715.3c", "715.4", "614.12", "613.1f");
    interp!("no-intrinsic-entering-counters-without-abilities");
    ruling!(
        "Humility",
        "Removes all creature abilities. This includes mana abilities."
    );
    for (taker, saga, helper) in [
        ("Humility", "Summon: Shiva", None),
        ("Dress Down", "Summon: Shiva", None),
        ("Humility", "The Eldest Reborn", Some("Opalescence")),
    ] {
        supported(taker);
        supported(saga);
        let mut t = game_of(2);
        if let Some(h) = helper {
            t.battlefield(P1, h);
        }
        t.battlefield(P1, "Grizzly Bears");
        let taker = t.battlefield(P1, taker);
        let saga = t.enter(P0, saga);
        t.settle();
        assert_eq!((lore(&t, saga), t.stack_len()), (0, 0));
        assert!(t.on_battlefield(saga) && t.obj_now(saga).is(CardType::Creature));
        // With its abilities back it gets its first counter in its controller's next main phase.
        t.advance_to(P1, Step::PrecombatMain);
        if t.on_battlefield(t.g.current(taker)) {
            destroy(&mut t, taker);
        }
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        assert_eq!((lore(&t, saga), t.stack_len()), (1, 1));
    }
}

/// Gideon Blackblade ("During your turn, Gideon Blackblade is a 4/4 Human Soldier creature ...")
/// enters during his controller's turn a creature without abilities under Humility: with no loyalty
/// counters, he's put into the graveyard. During another player's turn he's no creature.
#[test]
fn a_planeswalker_that_enters_as_a_creature_under_humility_has_no_loyalty() {
    cr!("306.5b", "704.5i", "614.12");
    interp!("no-intrinsic-entering-counters-without-abilities");
    ruling!(
        "Gideon Blackblade",
        "If an effect causes Gideon to lose all abilities during your turn, he's still a Human Soldier creature"
    );
    supported("Gideon Blackblade");
    let mut t = game_of(2);
    t.battlefield(P1, "Humility");
    rich(&mut t, P0);
    let gideon = t.hand(P0, "Gideon Blackblade");
    t.cast(P0, gideon).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Gideon Blackblade"), "{}", t.dump_log());

    let mut t = game_of(2);
    t.battlefield(P1, "Humility");
    t.set_step(P1, Step::PrecombatMain);
    let gideon = t.enter(P0, "Gideon Blackblade");
    t.settle();
    assert_eq!(t.counters(gideon, "loyalty"), 4);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(t.on_battlefield(gideon) && t.obj_now(gideon).is(CardType::Creature));
    assert_eq!(t.counters(gideon, "loyalty"), 4);
}

/// Planeswalkers that wouldn't be creatures keep theirs under Humility: Grist, the Hunger Tide is one
/// only where it isn't on the battlefield, and Kaito, Bane of Nightmares only once he has a loyalty
/// counter. So do a planeswalker and a Saga whose cards have no abilities where they come from.
#[test]
fn counters_are_kept_if_the_permanent_has_its_abilities() {
    cr!("306.5b", "715.3a", "614.12");
    interp!("no-intrinsic-entering-counters-without-abilities");
    interp!("entering-counters-dont-count-as-it-enters");
    for (name, loyalty) in [
        ("Grist, the Hunger Tide", 3),
        ("Kaito, Bane of Nightmares", 4),
    ] {
        let mut t = game_of(2);
        t.battlefield(P1, "Humility");
        let p = t.enter(P0, name);
        t.settle();
        assert_eq!(t.counters(p, "loyalty"), loyalty, "{name}");
    }
    supported("Yixlid Jailer");
    let mut t = game_of(2);
    t.battlefield(P1, "Yixlid Jailer");
    for (name, kind, n) in [
        ("Gideon Blackblade", "loyalty", 4),
        ("Summon: Shiva", "lore", 1),
    ] {
        let card = t.graveyard(P0, name);
        t.g.recompute();
        assert!(t.obj(card).chars.abilities.is_empty());
        t.g.move_object(card, Zone::Battlefield, events::MoveCause::Effect, None);
        t.g.recompute();
        let there = t.g.current(card);
        assert_eq!(t.counters(there, kind), n, "{name}");
    }
}
