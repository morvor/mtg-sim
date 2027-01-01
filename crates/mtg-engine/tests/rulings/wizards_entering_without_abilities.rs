//! Sagas and planeswalkers that have no abilities as they enter the battlefield, and so don't get
//! the counters their intrinsic abilities would give them: what Wizards' rules team wrote
//! (`docs/wizards-answers/index.tsv`).

use crate::r_p023_common::enter_copying;
use crate::r_p108_common::obj;
use crate::r_s01_common::supported;
use crate::r_s02_common::destroy;
use crate::r_s17_common::token_copy;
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

/// Blood Sun ("All lands lose all abilities except mana abilities.") and Toxicrene ("All lands have
/// "{T}: Add one mana of any color" and lose all other abilities."): the ability it would enter with
/// a counter by is no mana ability.
#[test]
fn urzas_saga_with_only_mana_abilities_enters_without_a_lore_counter() {
    cr!("715.3a", "715.3c", "613.1f", "614.12");
    interp!("no-intrinsic-entering-counters-without-abilities");
    ruling!(
        "Blood Sun",
        "The same is also true of any other abilities of a land that modify how it enters the battlefield"
    );
    for taker in ["Blood Sun", "Toxicrene"] {
        let (mut t, saga, takers) = urzas_saga(&[taker], &[]);
        assert_eq!((lore(&t, saga), t.stack_len()), (0, 0), "{taker}");
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        assert_eq!((lore(&t, saga), t.stack_len()), (0, 0), "{taker}");
        assert!(t.on_battlefield(saga));
        // With its abilities back it gets its first counter in P0's next precombat main phase.
        t.advance_to(P1, Step::PrecombatMain);
        destroy(&mut t, takers[0]);
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        assert_eq!((lore(&t, saga), t.stack_len()), (1, 1), "{taker}");
    }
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

/// Sagas, planeswalkers and battles that aren't creatures themselves, entering while others make
/// every permanent a creature without abilities (Enchanted Evening, Opalescence and Humility), or an
/// artifact and so a creature without abilities (Mycosynth Lattice and Titania's Song): a
/// planeswalker and a Siege are put into the graveyard at once.
#[test]
fn what_enters_as_a_creature_without_abilities_gets_none_of_its_counters() {
    cr!("306.5b", "310.4b", "715.3a", "704.5i", "704.5v", "614.12", "613.1f");
    interp!("no-intrinsic-entering-counters-without-abilities");
    for takers in [
        &[][..],
        &["Enchanted Evening", "Opalescence", "Humility"],
        &["Mycosynth Lattice", "Titania's Song"],
    ] {
        for (name, kind, n, triggers) in [
            ("History of Benalia", "lore", 1, 1),
            ("Jace Beleren", "loyalty", 3, 0),
            ("Invasion of Zendikar", "defense", 3, 1),
        ] {
            supported(name);
            let mut t = game_of(2);
            for c in takers {
                supported(c);
                t.battlefield(P1, c);
            }
            let p = t.enter(P0, name);
            t.settle();
            let got = (t.counters(p, kind), t.stack_len());
            if takers.is_empty() {
                assert_eq!(got, (n, triggers), "{name}");
                continue;
            }
            assert_eq!(got, (0, 0), "{name} {takers:?}");
            assert_eq!(t.on_battlefield(p), kind == "lore", "{name} {takers:?}");
        }
    }
}

/// Copy Enchantment ("You may have this enchantment enter as a copy of any enchantment on the
/// battlefield.") and a token copy: a Saga that has lost its abilities gives its copies theirs, which
/// a copy has or hasn't as it enters.
#[test]
fn a_copy_of_a_creature_saga_has_its_counter_unless_it_loses_its_own_abilities() {
    cr!("707.2", "707.5", "715.3a", "614.12");
    interp!("no-intrinsic-entering-counters-without-abilities");
    supported("Copy Enchantment");
    supported("Turn to Frog");
    for humility in [false, true] {
        let mut t = game_of(2);
        t.battlefield(P1, "Grizzly Bears");
        let shiva = t.battlefield(P0, "Summon: Shiva");
        if humility {
            t.battlefield(P1, "Humility");
        } else {
            // "Until end of turn, target creature loses all abilities and becomes a blue Frog ..."
            rich(&mut t, P0);
            let frog = t.hand(P0, "Turn to Frog");
            t.cast(P0, frog).targets(&[obj(shiva)]).go();
            t.resolve_all();
        }
        t.g.recompute();
        assert!(t.obj(shiva).chars.abilities.is_empty());
        let (n, triggers) = if humility { (0, 0) } else { (1, 1) };
        let copy = enter_copying(&mut t, P0, "Copy Enchantment", shiva);
        assert_eq!(t.obj(copy).chars.name, "Summon: Shiva");
        assert_eq!((lore(&t, copy), t.stack_len()), (n, triggers), "{humility}");
        t.resolve_all();
        let token = token_copy(&mut t, P0, shiva)[0];
        assert_eq!((lore(&t, token), t.stack_len()), (n, triggers));
    }
}

/// Replenish ("Return all enchantment cards from your graveyard to the battlefield ...") with Humility
/// among them: Humility isn't there yet as the Saga enters (CR 614.12: effects that "already exist"),
/// so the Saga has its counter, but no ability that could trigger on it.
#[test]
fn a_creature_saga_entering_together_with_humility_has_its_lore_counter() {
    cr!("614.12", "603.6a", "715.3a", "715.3c");
    interp!("no-intrinsic-entering-counters-without-abilities");
    supported("Replenish");
    let mut t = game_of(2);
    t.battlefield(P1, "Grizzly Bears");
    let humility = t.graveyard(P0, "Humility");
    let shiva = t.graveyard(P0, "Summon: Shiva");
    rich(&mut t, P0);
    let replenish = t.hand(P0, "Replenish");
    t.cast(P0, replenish).go();
    t.resolve();
    assert!(t.on_battlefield(t.g.current(humility)) && t.on_battlefield(t.g.current(shiva)));
    assert_eq!((lore(&t, shiva), t.stack_len()), (1, 0));
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!((lore(&t, shiva), t.stack_len()), (1, 0));
    // With its abilities back it goes on with the second chapter.
    t.advance_to(P1, Step::PrecombatMain);
    destroy(&mut t, humility);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!((lore(&t, shiva), t.stack_len()), (2, 1));
}
