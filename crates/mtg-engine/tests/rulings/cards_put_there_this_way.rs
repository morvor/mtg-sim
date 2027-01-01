//! "For each card put into your graveyard this way", "if you put an artifact card into your
//! hand this way", "if you put fewer than two lands onto the battlefield this way": a clause
//! that says where the cards were put is about those that got there (interpretation
//! `put-a-card-this-way-asks-where-it-went`; CR 614.6), not about those a replacement effect
//! put somewhere else: Rest in Peace, Progenitus, a commander put into the command zone
//! (CR 903.9b), Containment Priest. Where the text puts all its cards away with one verb, that's
//! known only once they have all moved (`dig-chosen-then-rest-separate-moves`). "Revealed this
//! way" says nothing about where the cards go.

use crate::r_residue_counters_common::*;
use crate::r_s01_common::with_subtype;
use mtg_engine::game::Variant;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Makes `card` its owner's commander, in a Commander game.
fn make_commander(t: &mut TestGame, card: ObjectId) {
    t.g.config.variant = Variant::Commander;
    t.g.obj_mut(card).is_commander = true;
    t.g.dirty = true;
}

/// A game in P0's main phase with `cards` on top of P0's library, from the top; the one at
/// `commander`, if any, is P0's commander, and P0 puts it into the command zone if `command`.
fn with_library(
    cards: &[&str],
    commander: Option<usize>,
    command: bool,
) -> (TestGame, Vec<ObjectId>) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let ids = stack_library(&mut t, P0, cards);
    if let Some(i) = commander {
        make_commander(&mut t, ids[i]);
        t.answer_yes(P0, command);
    }
    (t, ids)
}

#[test]
fn dihada_makes_a_treasure_for_each_card_that_got_into_the_graveyard() {
    cr!("608.2c", "614.6");
    interp!("put-a-card-this-way-asks-where-it-went");
    interp!("dig-chosen-then-rest-separate-moves");
    // "Reveal the top four cards of your library. Put any number of legendary cards from among
    // them into your hand and the rest into your graveyard. Create a Treasure token for each
    // card put into your graveyard this way." Rest in Peace exiles all three of the rest;
    // Progenitus is shuffled into the library instead.
    supported("Dihada, Binder of Wills");
    supported("Rest in Peace");
    for (third, peace, treasures) in [
        ("Forest", false, 3),
        ("Forest", true, 0),
        ("Progenitus", false, 2),
    ] {
        let cards = ["Shock", "Opt", third, "Isamaru, Hound of Konda"];
        let (mut t, ids) = with_library(&cards, None, false);
        if peace {
            t.battlefield(P1, "Rest in Peace");
        }
        let dihada = t.battlefield(P0, "Dihada, Binder of Wills");
        t.settle();
        t.answer_choose(P0, &[obj(ids[3])]);
        t.activate(P0, dihada, 1, &[]).expect("activated");
        t.resolve_all();
        let what = format!("{third}, Rest in Peace: {peace}");
        assert!(t.in_hand(P0, "Isamaru, Hound of Konda"), "{what}");
        assert_eq!(t.in_graveyard(P0, "Shock"), !peace, "{what}");
        assert_eq!(with_subtype(&t, P0, "Treasure").len(), treasures, "{what}");
    }
}

#[test]
fn cards_exiled_instead_werent_put_into_the_graveyard_this_way() {
    cr!("608.2c", "614.6");
    interp!("put-a-card-this-way-asks-where-it-went");
    interp!("dig-chosen-then-rest-separate-moves");
    // Rest in Peace: "If a card or token would be put into a graveyard from anywhere, exile it
    // instead." Discerning Taste: "Put one of them into your hand and the rest into your
    // graveyard. You gain life equal to the greatest power among creature cards put into your
    // graveyard this way." Intrude on the Mind: "Put that pile into your hand and the other
    // into your graveyard. Create a 0/0 colorless Thopter artifact creature token with flying,
    // then put a +1/+1 counter on it for each card put into your graveyard this way."
    supported("Discerning Taste");
    supported("Intrude on the Mind");
    for peace in [false, true] {
        for (name, life, thopters) in [("Discerning Taste", 26, 0), ("Intrude on the Mind", 20, 1)]
        {
            let cards = ["Shock", "Craw Wurm", "Grizzly Bears", "Opt", "Forest"];
            let (mut t, ids) = with_library(&cards, None, false);
            if peace {
                t.battlefield(P1, "Rest in Peace");
            }
            t.answer_choose(P0, &[obj(ids[0])]);
            cast_new(&mut t, P0, name, &[]);
            t.resolve_all();
            let what = format!("{name}, Rest in Peace: {peace}");
            assert_eq!(t.hand_size(P0), 1, "{what}");
            assert_eq!(t.in_exile("Craw Wurm"), peace, "{what}\n{}", t.dump_log());
            assert_eq!(t.life(P0), if peace { 20 } else { life }, "{what}");
            // (A 0/0 one dies.)
            let there: Vec<_> = with_subtype(&t, P0, "Thopter")
                .iter()
                .map(|o| t.pt(*o))
                .collect();
            assert_eq!(there.len(), if peace { 0 } else { thopters }, "{what}");
            assert!(there.iter().all(|pt| *pt == (4, 4)), "{what}");
        }
    }
}

/// Builder's Bane: "Destroy X target artifacts. Builder's Bane deals damage to each player
/// equal to the number of artifacts they controlled that were put into a graveyard this way."
/// P1 controlled two, one of them P0's card; Leyline of the Void exiles the one that would be
/// put into P1's graveyard.
#[test]
fn builders_bane_counts_the_artifacts_put_into_a_graveyard_for_who_controlled_them() {
    cr!("608.2c", "608.2i", "614.6", "701.8a");
    interp!("put-a-card-this-way-asks-where-it-went");
    supported("Builder's Bane");
    supported("Leyline of the Void");
    for leyline in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        if leyline {
            t.battlefield(P0, "Leyline of the Void");
        }
        let theirs = t.battlefield(P1, "Bonesplitter");
        let mine = t.battlefield(P0, "Ornithopter");
        t.g.obj_mut(mine).base_controller = P1;
        t.g.recompute();
        let bane = t.hand(P0, "Builder's Bane");
        t.lands(P0, "Mountain", 5);
        t.cast(P0, bane).x(2).target(theirs).target(mine).go();
        t.resolve_all();
        let gone = if leyline {
            Zone::Exile
        } else {
            Zone::Graveyard(P1)
        };
        assert_eq!([t.zone(theirs), t.zone(mine)], [gone, Zone::Graveyard(P0)]);
        let damage = if leyline { 1 } else { 2 };
        assert_eq!([t.life(P0), t.life(P1)], [20, 20 - damage]);
    }
}

#[test]
fn search_for_blex_counts_the_cards_that_got_into_the_hand() {
    cr!("608.2c", "614.6", "903.9b");
    interp!("put-a-card-this-way-asks-where-it-went");
    interp!("dig-chosen-then-rest-separate-moves");
    // "You may put any number of them into your hand and the rest into your graveyard. You lose
    // 3 life for each card you put into your hand this way."
    let name = "Blex, Vexing Pest // Search for Blex";
    supported(name);
    for (command, life) in [(false, 14), (true, 17)] {
        let cards = [
            "Shock",
            "Hill Giant",
            "Opt",
            "Isamaru, Hound of Konda",
            "Forest",
        ];
        let (mut t, ids) = with_library(&cards, Some(3), command);
        t.answer_choose(P0, &[obj(ids[1]), obj(ids[3])]);
        let spell = t.hand(P0, name);
        t.lands(P0, "Swamp", 4);
        t.cast(P0, spell).method(CastMethod::Half(1)).go();
        t.resolve_all();
        assert!(t.in_hand(P0, "Hill Giant"));
        assert_eq!(t.in_hand(P0, "Isamaru, Hound of Konda"), !command);
        assert_eq!(t.life(P0), life, "command zone: {command}");
    }
}

#[test]
fn a_kind_of_card_put_into_the_hand_this_way_is_one_that_got_there() {
    cr!("608.2c", "614.6", "903.9b");
    interp!("put-a-card-this-way-asks-where-it-went");
    interp!("dig-chosen-then-rest-separate-moves");
    // "Reveal the top two cards of your library. Put one of them into your hand and the other
    // into your graveyard. If you put an artifact card into your hand this way, you gain 3
    // life."
    supported("Chrome Courier");
    for (chosen, command, life) in [(1, false, 23), (1, true, 20), (0, false, 20)] {
        let (mut t, ids) = with_library(&["Shock", "Karn, Silver Golem"], Some(1), command);
        t.answer_choose(P0, &[obj(ids[chosen])]);
        t.enter(P0, "Chrome Courier");
        t.resolve_all();
        let what = format!("{chosen}, command zone: {command}");
        assert_eq!(
            t.in_hand(P0, "Karn, Silver Golem"),
            chosen == 1 && !command,
            "{what}"
        );
        assert_eq!(t.life(P0), life, "{what}\n{}", t.dump_log());
    }
    // "Put a land card from among them into your hand and the rest on the bottom of your
    // library in a random order. If you didn't put a card into your hand this way, draw a
    // card."
    supported("Inscribed Tablet");
    for (command, drawn) in [(false, "Dryad Arbor"), (true, "Hill Giant")] {
        let cards = ["Dryad Arbor", "Shock", "Opt", "Shock", "Opt", "Hill Giant"];
        let (mut t, _) = with_library(&cards, Some(0), command);
        let tablet = t.battlefield(P0, "Inscribed Tablet");
        t.lands(P0, "Forest", 1);
        t.activate(P0, tablet, 0, &[]).expect("activated");
        t.resolve_all();
        assert!(
            t.in_hand(P0, drawn),
            "command zone: {command}\n{}",
            t.dump_log()
        );
        assert_eq!(t.hand_size(P0), 1);
    }
}

#[test]
fn expand_the_sphere_proliferates_for_a_land_that_didnt_get_onto_the_battlefield() {
    cr!("608.2c", "614.6", "701.34a");
    interp!("put-a-card-this-way-asks-where-it-went");
    interp!("dig-chosen-then-rest-separate-moves");
    // "Put up to two land cards from among them onto the battlefield tapped and the rest on the
    // bottom of your library in a random order. If you put fewer than two lands onto the
    // battlefield this way, proliferate a number of times equal to the difference." P0 chooses
    // Dryad Arbor and a Forest: P1's Containment Priest exiles the creature card.
    supported("Expand the Sphere");
    supported("Containment Priest");
    for (with, arbor, counters) in [
        ("Grizzly Bears", Zone::Battlefield, 1),
        ("Containment Priest", Zone::Exile, 2),
    ] {
        let cards = ["Dryad Arbor", "Shock", "Forest", "Opt", "Shock", "Opt"];
        let (mut t, ids) = with_library(&cards, None, false);
        t.battlefield(P1, with);
        let giant = t.battlefield(P0, "Hill Giant");
        give_plus1(&mut t, giant, 1);
        t.answer_choose(P0, &[obj(ids[0]), obj(ids[2])]);
        t.answer_choose(P0, &[obj(giant)]);
        cast_new(&mut t, P0, "Expand the Sphere", &[]);
        t.resolve_all();
        assert_eq!(t.zone(t.g.current(ids[0])), arbor, "{with}");
        assert_eq!(t.zone(t.g.current(ids[2])), Zone::Battlefield, "{with}");
        assert_eq!(plus1(&t, giant), counters, "{with}\n{}", t.dump_log());
    }
}

#[test]
fn demonlord_belzenlok_counts_the_cards_that_got_into_the_hand() {
    cr!("608.2c", "614.6", "903.9b");
    interp!("put-a-card-this-way-asks-where-it-went");
    // "Exile cards from the top of your library until you exile a nonland card, then put that
    // card into your hand. If the card's mana value is 4 or greater, repeat this process.
    // Demonlord Belzenlok deals 1 damage to you for each card put into your hand this way."
    supported("Demonlord Belzenlok");
    for (command, life) in [(false, 18), (true, 19)] {
        for commander in [0, 2] {
            let cards = ["Craw Wurm", "Forest", "Grizzly Bears", "Opt"];
            let (mut t, _) = with_library(&cards, Some(commander), command);
            t.enter(P0, "Demonlord Belzenlok");
            t.resolve_all();
            let what = format!("{}, command zone: {command}", cards[commander]);
            assert_eq!(t.in_hand(P0, cards[commander]), !command, "{what}");
            assert!(t.in_hand(P0, cards[2 - commander]), "{what}");
            assert_eq!(t.life(P0), life, "{what}\n{}", t.dump_log());
        }
    }
}

#[test]
fn cards_revealed_this_way_are_counted_wherever_they_end_up() {
    cr!("608.2c", "614.6", "101.2");
    interp!("dig-chosen-then-rest-separate-moves");
    ruling!(
        "Madcap Experiment",
        "The number of cards revealed this way includes the artifact card you put onto the battlefield."
    );
    // "Reveal cards from the top of your library until you reveal an artifact card. Put that
    // card onto the battlefield and the rest on the bottom of your library in a random order.
    // [This] deals damage to you equal to the number of cards revealed this way." The artifact
    // card enters, or can't (Grafdigger's Cage: "Creature cards in graveyards and libraries
    // can't enter the battlefield."), or is exiled instead (Containment Priest).
    for name in ["Madcap Experiment", "Audacious Reshapers"] {
        supported(name);
        for (with, zone) in [
            ("Grizzly Bears", Zone::Battlefield),
            ("Grafdigger's Cage", Zone::Library(P0)),
            ("Containment Priest", Zone::Exile),
        ] {
            let cards = ["Shock", "Opt", "Ornithopter", "Forest"];
            let (mut t, ids) = with_library(&cards, None, false);
            t.battlefield(P1, with);
            if name == "Madcap Experiment" {
                cast_new(&mut t, P0, name, &[]);
            } else {
                let reshapers = t.battlefield(P0, name);
                let ingot = t.battlefield(P0, "Darksteel Ingot");
                t.answer_choose(P0, &[obj(ingot)]);
                t.activate(P0, reshapers, 0, &[]).expect("activated");
            }
            t.resolve_all();
            assert_eq!(t.zone(t.g.current(ids[2])), zone, "{name}, {with}");
            assert_eq!(t.life(P0), 17, "{name}, {with}\n{}", t.dump_log());
        }
    }
}

#[test]
fn animists_awakening_untaps_the_lands_it_put_there_though_no_other_card_was_revealed() {
    cr!("608.2c", "400.7");
    interp!("dig-chosen-then-rest-separate-moves");
    ruling!(
        "Animist's Awakening",
        "If the spell mastery ability applies, you untap only the lands put onto the battlefield with Animist's Awakening."
    );
    supported("Animist's Awakening");
    // "Reveal the top X cards of your library. Put all land cards from among them onto the
    // battlefield tapped and the rest on the bottom of your library in a random order. Spell
    // mastery — If there are two or more instant and/or sorcery cards in your graveyard, untap
    // those lands."
    for (second, mastery) in [("Swamp", true), ("Shock", true), ("Swamp", false)] {
        let (mut t, ids) = with_library(&["Forest", second], None, false);
        t.graveyard(P0, "Shock");
        if mastery {
            t.graveyard(P0, "Opt");
        }
        let mountain = t.battlefield(P0, "Mountain");
        t.g.obj_mut(mountain).tapped = true;
        t.lands(P0, "Forest", 3);
        let spell = t.hand(P0, "Animist's Awakening");
        t.cast(P0, spell).x(2).go();
        t.resolve_all();
        let forest = t.g.current(ids[0]);
        assert!(t.on_battlefield(forest));
        assert_eq!(t.obj_now(forest).tapped, !mastery, "Forest and {second}");
        assert!(t.obj_now(mountain).tapped);
        if second == "Swamp" {
            let swamp = t.g.current(ids[1]);
            assert!(t.on_battlefield(swamp));
            assert_eq!(t.obj_now(swamp).tapped, !mastery, "Swamp");
        }
    }
}
