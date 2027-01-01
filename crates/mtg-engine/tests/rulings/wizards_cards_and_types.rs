//! Cards in graveyards and exile, types, targets and double-faced cards: what Wizards' rules team
//! answered on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::obj;
use crate::r_s01_common::{custom_card, stack_library, supported};
use crate::r_s02_common::{can_cast, destroy, target_candidates};
use crate::r_s06_common::activate_containing;
use crate::r_s25_common::cast_new;
use crate::r_s35_common::pick_options;
use crate::wizards_common::*;
use mtg_engine::card::{card, CardDef};
use mtg_engine::commander_rules::computed_color_identity;
use mtg_engine::decision::Decision;
use mtg_engine::deck::{check_commander, DeckProblem};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::PLUS1;
use mtg_engine::types::*;
use mtg_engine::*;
use std::sync::Arc;

/// Midgar, City of Mako (Land — Town) // Reactor Raid ({2}{B} Sorcery — Adventure).
const MIDGAR: &str = "Midgar, City of Mako // Reactor Raid";

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lownahasjc25 (Matt Tabak, May 11, 2025):
/// neither cascade nor discover stops at a land card with an Adventure: both exile cards until a
/// nonland card.
#[test]
fn cascade_and_discover_go_on_past_a_land_card_with_an_adventure() {
    cr!("702.85a", "701.57a", "716.4");
    supported(MIDGAR);
    // Each at a limit that Reactor Raid (mana value 3) is within.
    for name in ["Bloodbraid Elf", "Geological Appraiser"] {
        supported(name);
        let mut t = game_of(2);
        stack_library(&mut t, P0, &[MIDGAR, "Forest", "Lightning Bolt"]);
        t.battlefield(P0, "Ornithopter");
        rich(&mut t, P0);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[pl(P1)]);
        let spell = t.hand(P0, name);
        t.cast(P0, spell).go();
        t.resolve_all();
        assert_eq!(t.life(P1), 17, "{name}: {}", t.dump_log());
        assert!(t.in_graveyard(P0, "Lightning Bolt"));
        // The land cards went to the bottom of the library.
        for land in ["Midgar, City of Mako", "Forest"] {
            assert_eq!(t.g.find_in_zone(Zone::Library(P0), land).len(), 1);
        }
        assert!(t.on_battlefield(spell));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqvq6xc2kc2u and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqxr5ha72s2s (Matt Tabak, Jun 6, 2025):
/// Etali ("... each player exiles cards from the top of their library until they exile a nonland
/// card. You may cast any number of spells from among the nonland cards exiled this way ...") can't
/// have the Adventure of a land card cast, nor Zoetic Cavern (a land with morph) face down: land
/// cards aren't among the nonland cards.
#[test]
fn etali_casts_nothing_from_the_land_cards_exiled() {
    cr!("608.2c", "716.4", "702.37c");
    let etali = "Etali, Primal Conqueror // Etali, Primal Sickness";
    supported(etali);
    supported("Zoetic Cavern");
    let mut t = game_of(2);
    stack_library(&mut t, P0, &[MIDGAR, "Zoetic Cavern", "Ornithopter"]);
    stack_library(&mut t, P1, &[MIDGAR, "Memnite"]);
    let from = t.asked().len();
    t.enter(P0, etali);
    t.resolve_all();
    let names = |t: &TestGame, ids: &[Entity]| -> Vec<String> {
        let mut names: Vec<String> = ids
            .iter()
            .filter_map(|e| match e {
                Entity::Object(o) => Some(t.g.obj(*o).chars.name.to_string()),
                _ => None,
            })
            .collect();
        names.sort();
        names
    };
    let offered: Vec<Vec<String>> = t.asked()[from..]
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(names(&t, candidates)),
            _ => None,
        })
        .collect();
    assert!(!offered.is_empty());
    assert_eq!(offered[0], ["Memnite", "Ornithopter"]);
    for land in ["Midgar, City of Mako", "Zoetic Cavern"] {
        assert!(t.in_exile(land));
        assert!(!offered.iter().flatten().any(|n| n == land));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lswnz36fes2a (Matt Tabak, Jul 1, 2025): a
/// creature card with an Adventure or Omen isn't an instant or sorcery card in the graveyard, so
/// Emet-Selch ("Whenever one or more opponents lose life, you may cast target instant or sorcery
/// card from your graveyard. ...") can't target it.
#[test]
fn emet_selch_cant_target_an_adventurer_or_omen_creature_card() {
    cr!("716.4", "721.4", "115.1");
    let emet = "Emet-Selch of the Third Seat";
    supported(emet);
    for with_bolt in [true, false] {
        let mut t = game_of(2);
        t.battlefield(P0, emet);
        // Stomp is an instant, Roost Seek a sorcery.
        t.graveyard(P0, "Bonecrusher Giant // Stomp");
        t.graveyard(P0, "Sagu Wildling // Roost Seek");
        let bolt = with_bolt.then(|| t.graveyard(P0, "Lightning Bolt"));
        let from = t.asked().len();
        t.g.lose_life(P1, 1);
        t.g.flush_events();
        t.settle();
        assert_eq!(t.stack_len(), usize::from(with_bolt), "{}", t.dump_log());
        let candidates = target_candidates(&t, P0, from).concat();
        assert!(candidates.iter().all(|c| Some(*c) == bolt.map(obj)));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ltmfpodmak2y (Matt Tabak, Jul 10, 2025): a
/// spell with one of its two targets gone resolves and does what it can. Archenemy's Charm: "Return
/// one or two target creature and/or planeswalker cards from your graveyard to your hand."
#[test]
fn archenemys_charm_returns_the_target_that_is_left() {
    cr!("608.2b");
    supported("Archenemy's Charm");
    for gone in [0, 1, 2] {
        let mut t = game_of(2);
        let cards = [
            t.graveyard(P0, "Grizzly Bears"),
            t.graveyard(P0, "Hill Giant"),
        ];
        rich(&mut t, P0);
        let charm = t.hand(P0, "Archenemy's Charm");
        let targets = cards.map(obj);
        t.cast(P0, charm).modes(&[1]).targets(&targets).go();
        for card in &cards[..gone] {
            t.g.exile_object(*card, None);
        }
        t.resolve_all();
        for (i, card) in cards.iter().enumerate() {
            let to = if i < gone {
                Zone::Exile
            } else {
                Zone::Hand(P0)
            };
            assert_eq!(t.zone(*card), to);
        }
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ltsa5wsb322i (Matt Tabak, Jul 12, 2025): the
/// ability that exiles a permanent cast for its warp cost is a delayed triggered ability, so the
/// permanent losing its abilities doesn't keep it. (Turn to Frog: "Until end of turn, target
/// creature loses all abilities and becomes a blue Frog with base power and toughness 1/1.")
#[test]
fn a_warped_permanent_without_abilities_is_still_exiled() {
    cr!("702.185a", "603.7");
    interp!("delayed-abilities-arent-abilities-of-permanents");
    supported("Starfield Shepherd");
    supported("Turn to Frog");
    for warped in [true, false] {
        let mut t = game_of(2);
        rich(&mut t, P0);
        let card = t.hand(P0, "Starfield Shepherd");
        let method = if warped {
            CastMethod::Keyword(KeywordKind::Warp)
        } else {
            CastMethod::Normal
        };
        t.cast(P0, card).method(method).go();
        t.resolve_all();
        let shepherd = t.g.current(card);
        cast_new(&mut t, P0, "Turn to Frog", &[obj(shepherd)]);
        t.resolve_all();
        t.recompute();
        assert!(t.obj_now(shepherd).chars.abilities.is_empty());
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.in_exile("Starfield Shepherd"), warped);
        assert_eq!(t.on_battlefield(shepherd), !warped);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lw67ehbyzk27 and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lw6ft5a7qc27 (Matt Tabak, Aug 12, 2025):
/// "total" has the targets judged as a set, so they're all illegal once the total is too much.
/// Rampaging Yao Guai: "When this creature enters, destroy any number of target artifacts and/or
/// enchantments with total mana value X or less." Mirage Mirror (3) and Sol Ring (1) are targeted
/// with X = 4, and the Mirror becomes a copy of Gilded Lotus (5).
#[test]
fn yao_guais_targets_are_all_illegal_once_their_total_mana_value_is_too_much() {
    cr!("608.2b", "115.1");
    supported("Rampaging Yao Guai");
    supported("Mirage Mirror");
    for copied in [None, Some("Gilded Lotus"), Some("Mind Stone")] {
        let mut t = game_of(2);
        let mirror = t.battlefield(P1, "Mirage Mirror");
        let ring = t.battlefield(P1, "Sol Ring");
        rich(&mut t, P0);
        let yao_guai = t.hand(P0, "Rampaging Yao Guai");
        t.cast(P0, yao_guai).x(4).go();
        t.answer_targets(P0, &[obj(mirror), obj(ring)]);
        t.resolve();
        assert_eq!(t.stack_len(), 1);
        if let Some(name) = copied {
            let other = t.battlefield(P1, name);
            rich(&mut t, P1);
            t.answer_targets(P1, &[obj(other)]);
            activate_containing(&mut t, P1, mirror, "becomes a copy").unwrap();
            t.resolve();
            t.recompute();
            assert_eq!(t.obj_now(mirror).chars.name, name);
        }
        t.resolve_all();
        let destroyed = copied != Some("Gilded Lotus");
        for id in [mirror, ring] {
            assert_eq!(!t.on_battlefield(id), destroyed, "{copied:?}");
        }
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lzm3rkihk22t (Matt Tabak, Sep 24, 2025):
/// Raging Goblinoids, discarded and cast for its mayhem cost, dies the same turn: the card in the
/// graveyard then is a new object that wasn't discarded, so it can't be cast for mayhem again.
#[test]
fn a_creature_cast_for_mayhem_that_dies_cant_be_cast_for_mayhem_again() {
    cr!("702.187b", "400.7");
    supported("Raging Goblinoids");
    const MAYHEM: CastMethod = CastMethod::Keyword(KeywordKind::Mayhem);
    let mut t = game_of(2);
    let card = t.hand(P0, "Raging Goblinoids");
    let discarded = t.g.discard(P0, card, None).unwrap();
    t.g.flush_events();
    rich(&mut t, P0);
    assert!(can_cast(&mut t, P0, discarded, MAYHEM));
    t.cast(P0, discarded).method(MAYHEM).go();
    t.resolve_all();
    let creature = t.g.current(discarded);
    assert!(t.on_battlefield(creature));
    destroy(&mut t, creature);
    let dead = t.g.current(creature);
    assert_eq!(t.zone(dead), Zone::Graveyard(P0));
    assert!(!can_cast(&mut t, P0, dead, MAYHEM));
    // (Another one discarded now can be.)
    let other = t.hand(P0, "Raging Goblinoids");
    let other = t.g.discard(P0, other, None).unwrap();
    t.g.flush_events();
    assert!(can_cast(&mut t, P0, other, MAYHEM));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m4e6hahv7c2v (Matt Tabak, Oct 29, 2025, "what
/// I got right now"): lands that gain all basic land types (Energybending: "Lands you control gain
/// all basic land types until end of turn.") keep the land types and abilities they have.
#[test]
fn lands_that_gain_the_basic_land_types_keep_their_own() {
    cr!("305.7", "205.1b");
    supported("Energybending");
    for (land, types, abilities) in [
        (
            "Desert of the Fervent",
            vec!["Desert"],
            vec!["Cycling", "Add {R}"],
        ),
        ("Urza's Mine", vec!["Urza's", "Mine"], vec!["Urza's Tower"]),
        ("Mutavault", vec![], vec!["becomes a 2/2", "Add {C}"]),
    ] {
        supported(land);
        let mut t = game_of(2);
        let id = t.battlefield(P0, land);
        cast_new(&mut t, P0, "Energybending", &[]);
        t.resolve_all();
        for ty in types {
            assert!(is_a(&mut t, id, ty), "{land} is no {ty}");
        }
        for ty in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
            assert!(is_a(&mut t, id, ty), "{land} is no {ty}");
        }
        for text in abilities {
            let has = &t.obj_now(id).chars.abilities;
            assert!(has.iter().any(|a| a.text.contains(text)), "{land}: {text}");
        }
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m4iubam5w22d (Matt Tabak, Oct 31, 2025): the
/// {R} in the reminder text of firebending doesn't count, so a mono-black card with it isn't red for
/// color identity: as a commander, or in a mono-black commander's deck.
#[test]
fn firebending_gives_no_red_color_identity() {
    cr!("903.4c", "903.5c", "207.2");
    let azula = card("Azula, On the Hunt");
    supported("Azula, On the Hunt");
    assert!(azula.faces[0].chars.rules_text.contains("{R}"));
    let black = ColorSet::single(Color::Black);
    assert_eq!(computed_color_identity(&azula), black);
    let deck = |commander: &Arc<CardDef>, extra: &Arc<CardDef>| {
        let mut deck = vec![commander.clone(), extra.clone()];
        deck.extend((0..98).map(|_| card("Swamp")));
        deck
    };
    let sheoldred = card("Sheoldred, the Apocalypse");
    for (commander, extra) in [(&azula, &sheoldred), (&sheoldred, &azula)] {
        let problems = check_commander(&deck(commander, extra), commander, &[], false);
        assert!(problems.is_empty(), "{problems:?}");
    }
    // A red card is outside Azula's color identity.
    let bolt = card("Lightning Bolt");
    let problems = check_commander(&deck(&azula, &bolt), &azula, &[], false);
    assert!(problems.iter().any(
        |p| matches!(p, DeckProblem::OutsideColorIdentity { name } if name == "Lightning Bolt")
    ));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lur2kktkvk24 (Matt Tabak, Jul 25, 2025): the
/// order of a card's creature types doesn't matter. Two creatures with the same types in another
/// order share them (Coat of Arms: "Each creature gets +1/+1 for each other creature on the
/// battlefield that shares at least one creature type with it."), and are each of them (Engineered
/// Plague: "As this enchantment enters, choose a creature type. All creatures of the chosen type
/// get -1/-1.").
#[test]
fn the_order_of_creature_types_doesnt_matter() {
    cr!("205.3b", "205.3m");
    for chosen in ["Human", "Spider"] {
        let mut t = game_of(2);
        let heroes = ["Human Spider", "Spider Human"].map(|types| {
            let line = format!("Creature — {types}");
            let def = custom_card(types, &line, "{W}", Some((3, 3)), "");
            t.custom(P0, def, Zone::Battlefield)
        });
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P0, "Coat of Arms");
        t.recompute();
        assert_eq!(heroes.map(|h| t.pt(h)), [(4, 4), (4, 4)]);
        assert_eq!(t.pt(bears), (2, 2));
        pick_options(&mut t, P0, &[chosen]);
        t.enter(P0, "Engineered Plague");
        t.recompute();
        assert_eq!(heroes.map(|h| t.pt(h)), [(3, 3), (3, 3)], "{chosen}");
        assert_eq!(t.pt(bears), (2, 2));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lxlatpnnmc2p (Matt Tabak, Aug 29, 2025):
/// Infinity and Stone are two artifact types of one word each, unlike the creature type Time Lord.
#[test]
fn infinity_and_stone_are_two_artifact_types() {
    cr!("205.3b", "205.3g");
    let mut t = game_of(2);
    let stone = t.battlefield(P0, "The Mind Stone");
    for ty in ["Infinity", "Stone"] {
        assert!(is_a(&mut t, stone, ty));
    }
    assert!(!is_a(&mut t, stone, "Infinity Stone"));
    assert_eq!(t.obj_now(stone).chars.subtypes.len(), 2);
    let doctor = t.battlefield(P0, "The Tenth Doctor");
    assert!(is_a(&mut t, doctor, "Time Lord"));
    assert!(!is_a(&mut t, doctor, "Time") && !is_a(&mut t, doctor, "Lord"));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lxlawt35a22p (Matt Tabak, Aug 29, 2025) and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lxmyxrrwck2w (Aug 30, 2025): a modal
/// double-faced permanent told to transform does, also an older one without a way of its own; a meld
/// card still ignores it. Moonmist: "Transform all Humans." (One whose other face is a sorcery
/// doesn't: 701.27e.)
#[test]
fn moonmist_transforms_modal_double_faced_humans_and_no_meld_cards() {
    cr!("701.27a", "701.27e", "712.1", "713.1c");
    supported("Moonmist");
    for (name, back) in [
        (
            "Peter Parker // Amazing Spider-Man",
            Some("Amazing Spider-Man"),
        ),
        ("Blackbloom Rogue // Blackbloom Bog", Some("Blackbloom Bog")),
        ("Extus, Oriq Overlord // Awaken the Blood Avatar", None),
        ("Hanweir Garrison", None),
        ("Midnight Scavengers", None),
    ] {
        let mut t = game_of(2);
        let human = t.battlefield(P0, name);
        assert!(is_a(&mut t, human, "Human"));
        let front = t.obj_now(human).chars.name.clone();
        cast_new(&mut t, P0, "Moonmist", &[]);
        t.resolve_all();
        t.recompute();
        assert!(t.on_battlefield(human));
        let now = t.obj_now(human);
        assert_eq!(now.chars.name, back.unwrap_or(front.as_str()));
        assert_eq!(now.face == FaceState::Back, back.is_some(), "{name}");
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m52m7p4mzs2z (Matt Tabak, Nov 7, 2025): a
/// land earthbent for 0 becomes a 0/0 creature without +1/+1 counters. So it's put into the
/// graveyard (704.5f) and comes back tapped, unless something raises its toughness. Rockalanche:
/// "Earthbend X, where X is the number of Forests you control."
#[test]
fn earthbend_zero_makes_a_land_a_0_0_creature() {
    cr!("701.66a", "704.5f");
    supported("Rockalanche");
    for anthem in [false, true] {
        let mut t = game_of(2);
        if anthem {
            t.battlefield(P0, "Glorious Anthem");
        }
        let land = t.battlefield(P0, "Wastes");
        rich(&mut t, P0);
        let card = t.hand(P0, "Rockalanche");
        t.cast(P0, card).target(obj(land)).go();
        t.settle();
        t.g.resolve_top();
        t.recompute();
        // Before state-based actions are checked:
        assert!(t.obj(land).is(CardType::Creature) && t.obj(land).is(CardType::Land));
        assert_eq!(t.pt(land), if anthem { (1, 1) } else { (0, 0) });
        assert_eq!(t.counters(land, PLUS1), 0);
        t.settle();
        assert_eq!(t.g.is_live(land) && t.on_battlefield(land), anthem);
        t.resolve_all();
        let back = t.g.current(land);
        assert!(t.on_battlefield(back));
        assert_eq!(back == land, anthem);
        assert_eq!(t.obj(back).tapped, !anthem);
        assert_eq!(t.obj(back).is(CardType::Creature), anthem);
    }
}
