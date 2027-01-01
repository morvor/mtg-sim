//! Rulings item rulings-oct26-4 — instants and sorceries of Star Trek Commander: Battle of
//! Wolf 359, Collective Override, Deliver from Chaos, Join the Collective, Right of Vengeance
//! and Temporal Tribulation.

use crate::r_oct26_1_common::{e, plus1};
use crate::r_oct26_2_common::modes_offered;
use crate::r_oct26_3_common::{dies, FOE, YOU};
use crate::r_p023_common::enter_copying;
use crate::r_p114_common::{commander_game_n, commander_on_battlefield};
use crate::r_s01_common::{attack_with, supported, tokens, watch, with_subtype};
use crate::r_s04_common::{add_mana, top_of_stack};
use crate::r_s06_common::{activate_containing, attach_new, attached_to, give_control};
use crate::r_s08_common::is_tapped;
use crate::r_s17_common::{enter_transformed, token_copy};
use crate::r_s25_common::{cast_new, lands_for_cost};
use crate::r_s26_common::modes_on_stack;
use crate::r_s29_common::put_counters;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const P2E: Entity = Entity::Player(P2);

/// The Borg tokens `p` controls: each is a 1/1 colorless artifact creature.
fn borg(t: &TestGame, p: PlayerId) -> usize {
    let made: Vec<ObjectId> = (tokens(t, p).into_iter())
        .filter(|id| t.obj(*id).chars.has_subtype("Borg"))
        .collect();
    for id in &made {
        let o = t.obj(*id);
        assert!(o.is(CardType::Artifact) && o.is(CardType::Creature));
        assert_eq!(o.chars.colors, ColorSet::NONE);
    }
    made.len()
}

// ---------------------------------------------------------------------------------------
// Battle of Wolf 359: "All nonartifact creatures get -X/-X until end of turn, where X is the
// number of artifact creatures you control."
// ---------------------------------------------------------------------------------------

#[test]
fn battle_of_wolf_359_counts_once() {
    cr!("608.2h", "611.2c", "611.2d");
    const BATTLE: &str = "Battle of Wolf 359";
    ruling!(
        "Battle of Wolf 359",
        "The value of X is calculated only once, as Battle of Wolf 359 resolves."
    );
    supported(BATTLE);
    let mut t = TestGame::new(2);
    // P0's artifact creatures (two), one that isn't a creature, and P1's.
    let memnite = t.battlefield(P0, "Memnite");
    t.battlefield(P0, "Ornithopter");
    t.battlefield(P0, "Sol Ring");
    let theirs = t.battlefield(P1, "Memnite");
    let own = t.battlefield(P0, "Hill Giant");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let card = cast_new(&mut t, P0, BATTLE, &[]);
    assert_eq!(t.zone(card), Zone::Stack);
    // One more in response counts.
    let third = t.battlefield(P0, "Phyrexian Walker");
    t.resolve_all();
    assert_eq!(t.pt(wurm), (3, 1));
    assert!(!t.on_battlefield(own) && !t.on_battlefield(bears));
    assert_eq!((t.pt(memnite), t.pt(theirs)), ((1, 1), (1, 1)));
    // Afterwards neither more nor fewer artifact creatures change it, and creatures that come
    // later aren't affected.
    dies(&mut t, third);
    assert_eq!(t.pt(wurm), (3, 1));
    t.battlefield(P0, "Phyrexian Walker");
    t.battlefield(P0, "Phyrexian Walker");
    let late = t.battlefield(P1, "Hill Giant");
    t.g.dirty = true;
    t.settle();
    assert_eq!((t.pt(wurm), t.pt(late)), ((3, 1), (3, 3)));
    // Nor does the Wurm that becomes an artifact get out of it.
    t.battlefield(P1, "Mycosynth Lattice");
    t.g.dirty = true;
    t.settle();
    assert!(t.obj_now(wurm).is(CardType::Artifact));
    assert_eq!(t.pt(wurm), (3, 1));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(wurm), (6, 4));
}

// ---------------------------------------------------------------------------------------
// Collective Override: "Choose one. If you control a commander as you cast this spell, you may
// choose both instead. / Create a 1/1 colorless Borg artifact creature token for each attacking
// creature. / Draw a card for each attacking creature."
// ---------------------------------------------------------------------------------------

#[test]
fn collective_overrides_modes_are_settled_as_its_cast() {
    cr!("601.2b", "700.2d", "601.2i", "117.3c");
    const OVERRIDE: &str = "Collective Override";
    ruling!(
        "Collective Override",
        "Once you've announced that you're casting this spell, players can't take any actions until you've finished doing so. Notably, opponents can't try to remove the commander you control to change how many modes you may choose."
    );
    supported(OVERRIDE);
    for commander in [false, true] {
        let mut t = commander_game_n(2);
        let own = t.battlefield(P0, "Isamaru, Hound of Konda");
        if commander {
            crate::r_p114_common::make_commander(&mut t, own);
        }
        let attackers = [
            t.battlefield(P1, "Grizzly Bears"),
            t.battlefield(P1, "Hill Giant"),
        ];
        t.set_step(P1, Step::BeginningOfCombat);
        attack_with(&mut t, &attackers.map(|a| (a, YOU)));
        t.lands(P1, "Mountain", 1);
        t.hand(P1, "Lightning Bolt");
        lands_for_cost(&mut t, P0, OVERRIDE);
        let card = t.hand(P0, OVERRIDE);
        let from = t.asked().len();
        t.cast(P0, card).modes(&[0, 1]).go();
        // P1 had no decision to make before the spell was cast.
        assert!((t.asked()[from..].iter()).all(|(p, _)| *p == P0));
        assert_eq!(modes_offered(&t, P0, from), vec![vec![0, 1]]);
        let max = t.offered_since(from).iter().find_map(|(_, d)| match d {
            Decision::ChooseModes { max, .. } => Some(*max),
            _ => None,
        });
        assert_eq!(max, Some(if commander { 2 } else { 1 }));
        let spell = top_of_stack(&t);
        let modes = modes_on_stack(&t, spell).len();
        if commander {
            assert_eq!(modes, 2);
            // P1 kills the commander in response: both modes stay.
            cast_new(&mut t, P1, "Lightning Bolt", &[e(own)]);
            t.resolve();
            assert!(!t.on_battlefield(own));
            assert_eq!(modes_on_stack(&t, spell), [0, 1]);
            t.resolve_all();
            assert_eq!((borg(&t, P0), t.hand_size(P0)), (2, 2));
        } else {
            assert_eq!(modes, 1);
        }
    }
    // One that comes under P0's control after the casting is too late.
    let mut t = commander_game_n(2);
    let theirs = commander_on_battlefield(&mut t, P1, "Isamaru, Hound of Konda");
    let bears = t.battlefield(P0, "Grizzly Bears");
    attack_with(&mut t, &[(bears, FOE)]);
    lands_for_cost(&mut t, P0, OVERRIDE);
    let card = t.hand(P0, OVERRIDE);
    t.cast(P0, card).modes(&[1]).go();
    give_control(&mut t, theirs, P0);
    t.resolve_all();
    assert_eq!((borg(&t, P0), t.hand_size(P0)), (0, 1));
}

// ---------------------------------------------------------------------------------------
// Deliver from Chaos: "Exile target artifact or creature. Create X 1/1 colorless Borg artifact
// creature tokens, where X is that permanent's mana value."
// ---------------------------------------------------------------------------------------

const DELIVER: &str = "Deliver from Chaos";

#[test]
fn deliver_from_chaos_uses_the_permanents_last_mana_value() {
    cr!("608.2h", "202.3b", "707.2");
    ruling!(
        "Deliver from Chaos",
        "Use the mana value of the exiled permanent as it last existed on the battlefield to determine the value of X."
    );
    supported(DELIVER);
    type Make = fn(&mut TestGame) -> ObjectId;
    let cases: [(&str, Make, usize); 7] = [
        ("a card", |t| t.battlefield(P1, "Hill Giant"), 4),
        ("an artifact", |t| t.battlefield(P0, "Sol Ring"), 1),
        // {X}{U}: X is 0 on the battlefield.
        ("X", |t| crate::r_s27_common::prodigy_x3(t, P0), 1),
        (
            "a token copy",
            |t| {
                let giant = t.battlefield(P0, "Hill Giant");
                token_copy(t, P1, giant)[0]
            },
            4,
        ),
        // The card in exile is a Clone, of mana value 4.
        (
            "a Clone of Craw Wurm",
            |t| {
                let wurm = t.battlefield(P0, "Craw Wurm");
                enter_copying(t, P1, "Clone", wurm)
            },
            6,
        ),
        // Insectile Aberration: its mana value is Delver of Secrets'.
        (
            "a back face",
            |t| enter_transformed(t, P1, "Delver of Secrets"),
            1,
        ),
        (
            "a creature token",
            |t| crate::r_p023_common::wolf_token(t, P1),
            0,
        ),
    ];
    for (what, make, x) in cases {
        let mut t = TestGame::new(2);
        let id = make(&mut t);
        let token = t.obj_now(id).is_token();
        cast_new(&mut t, P0, DELIVER, &[e(id)]);
        t.resolve_all();
        assert!(!t.on_battlefield(id), "{what}");
        if !token {
            assert_eq!(t.zone(id), Zone::Exile, "{what}");
        }
        assert_eq!(borg(&t, P0), x, "{what}");
        assert_eq!(borg(&t, P1), 0);
    }
    // A commander that goes to the command zone instead of staying in exile.
    let mut t = commander_game_n(2);
    let dragon = commander_on_battlefield(&mut t, P1, "Lathliss, Dragon Queen");
    t.answer_yes(P1, true);
    cast_new(&mut t, P0, DELIVER, &[e(dragon)]);
    t.resolve_all();
    assert_eq!(t.zone(dragon), Zone::Command);
    assert_eq!(borg(&t, P0), 6);
}

#[test]
fn deliver_from_chaos_without_its_target_does_nothing() {
    cr!("608.2b");
    ruling!(
        "Deliver from Chaos",
        "If the target permanent is an illegal target as Deliver from Chaos tries to resolve, it won't resolve and none of its effects will happen. You won't create any Borg tokens."
    );
    for how in ["", "dies", "hexproof", "leaves and returns"] {
        let mut t = TestGame::new(2);
        // "Instant and sorcery spells you control have rebound.": P0 exiles the spell if it
        // resolves.
        t.battlefield(P0, "Cast Through Time");
        let giant = t.battlefield(P1, "Hill Giant");
        let spell = cast_new(&mut t, P0, DELIVER, &[e(giant)]);
        match how {
            "" => {}
            "dies" => dies(&mut t, giant),
            "hexproof" => {
                cast_new(&mut t, P1, "Ranger's Guile", &[e(giant)]);
                t.resolve();
            }
            _ => {
                cast_new(&mut t, P1, "Cloudshift", &[e(giant)]);
                t.resolve();
            }
        }
        t.resolve_all();
        let resolves = how.is_empty();
        assert_eq!(t.on_battlefield(giant), !resolves && how != "dies");
        assert_eq!(borg(&t, P0), if resolves { 4 } else { 0 }, "{how}");
        let into = [Zone::Graveyard(P0), Zone::Exile][usize::from(resolves)];
        assert_eq!(t.zone(spell), into, "{how}");
    }
}

// ---------------------------------------------------------------------------------------
// Join the Collective: "Destroy all creatures. Create X 1/1 colorless Borg artifact creature
// tokens, where X is the number of nonartifact creatures destroyed this way."
// ---------------------------------------------------------------------------------------

const JOIN: &str = "Join the Collective";

#[test]
fn join_the_collective_counts_creatures_destroyed_wherever_they_go() {
    cr!("701.8a", "614.6", "608.2c", "903.9a");
    ruling!(
        "Join the Collective",
        "Creatures destroyed this way count toward the value of X even if they're put into a zone other than a graveyard."
    );
    supported(JOIN);
    // P0's Giant and P1's Bears, a Wolf token, a commander, and P1's Memnite (an artifact
    // creature, destroyed too, but not counted).
    for exiled in [false, true] {
        let mut t = commander_game_n(2);
        if exiled {
            // "If a card or token would be put into a graveyard from anywhere, exile it
            // instead."
            t.battlefield(P0, "Rest in Peace");
        }
        let giant = t.battlefield(P0, "Hill Giant");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let wolf = crate::r_p023_common::wolf_token(&mut t, P0);
        let dragon = commander_on_battlefield(&mut t, P1, "Lathliss, Dragon Queen");
        let memnite = t.battlefield(P1, "Memnite");
        t.answer_yes(P1, true);
        cast_new(&mut t, P0, JOIN, &[]);
        t.resolve_all();
        for id in [giant, bears, wolf, dragon, memnite] {
            assert!(!t.on_battlefield(id));
        }
        assert_eq!(t.zone(dragon), Zone::Command);
        assert_eq!(t.zone(bears) == Zone::Exile, exiled);
        assert_eq!(borg(&t, P0), 4);
    }
    // Shuffled into a library instead ("If Progenitus would be put into a graveyard from
    // anywhere, reveal Progenitus and shuffle it into its owner's library instead.").
    let mut t = TestGame::new(2);
    let hydra = t.battlefield(P1, "Progenitus");
    cast_new(&mut t, P0, JOIN, &[]);
    t.resolve_all();
    assert_eq!(t.zone(hydra), Zone::Library(P1));
    assert_eq!(borg(&t, P0), 1);
}

#[test]
fn join_the_collective_doesnt_count_what_it_doesnt_destroy() {
    cr!("701.8b", "701.19a", "702.12b", "702.89a", "614.6");
    ruling!(
        "Join the Collective",
        "Creatures that aren't destroyed this way (if they have indestructible, for example) won't count toward the value of X."
    );
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    // Indestructible (Darksteel Plate), regenerated (Drudge Skeletons), and with umbra armor:
    // "instead remove all damage from it and destroy this Aura".
    let plated = t.battlefield(P0, "Grizzly Bears");
    attach_new(&mut t, P0, "Darksteel Plate", e(plated));
    let skeletons = t.battlefield(P1, "Drudge Skeletons");
    let bear = t.battlefield(P1, "Grizzly Bears");
    let umbra = attach_new(&mut t, P1, "Hyena Umbra", e(bear));
    add_mana(&mut t, P1, ManaType::B, 1);
    activate_containing(&mut t, P1, skeletons, "egenerate").unwrap();
    t.resolve_all();
    cast_new(&mut t, P0, JOIN, &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(giant));
    for id in [plated, skeletons, bear] {
        assert!(t.on_battlefield(id));
    }
    assert!(is_tapped(&t, skeletons));
    assert!(!t.on_battlefield(umbra));
    assert_eq!(borg(&t, P0), 1);
    // They're nonartifact creatures or not as they last existed on the battlefield: under
    // Biotransference P0's creatures are artifacts, P1's aren't. (P1 has two.)
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Biotransference");
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Hill Giant");
    t.battlefield(P1, "Grizzly Bears");
    cast_new(&mut t, P0, JOIN, &[]);
    t.resolve_all();
    assert_eq!(borg(&t, P0), 2);
}

// ---------------------------------------------------------------------------------------
// Right of Vengeance: "Until end of turn, whenever a creature deals combat damage to you,
// destroy that creature and create a 2/1 red Klingon Warrior creature token with haste."
// ---------------------------------------------------------------------------------------

#[test]
fn right_of_vengeances_controller_creates_the_token() {
    cr!("603.7a", "603.7d", "111.2", "510.2");
    const RIGHT: &str = "Right of Vengeance";
    ruling!(
        "Right of Vengeance",
        "The controller of Right of Vengeance's delayed triggered ability creates the Klingon Warrior creature token. This is usually a different player than the controller of the creature that dealt combat damage."
    );
    supported(RIGHT);
    let warriors = |t: &TestGame, p: PlayerId| {
        let made = with_subtype(t, p, "Klingon");
        assert!(made
            .iter()
            .all(|k| t.pt(*k) == (2, 1) && t.obj(*k).is_token()));
        made.len()
    };
    // P1 attacks P0 with two creatures (the second has P2 as its owner), P0's planeswalker
    // with a third and P2 with a fourth.
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let stolen = t.battlefield(P2, "Hill Giant");
    give_control(&mut t, stolen, P1);
    t.g.objects[stolen.0 as usize].summoning_sick = false;
    let at_walker = t.battlefield(P1, "Grizzly Bears");
    let at_p2 = t.battlefield(P1, "Grizzly Bears");
    let garruk = t.battlefield(P0, "Garruk Wildspeaker");
    t.g.objects[garruk.0 as usize]
        .counters
        .insert("loyalty".into(), 5);
    t.set_step(P1, Step::BeginningOfCombat);
    cast_new(&mut t, P0, RIGHT, &[]);
    t.resolve_all();
    attack_with(
        &mut t,
        &[
            (bears, YOU),
            (stolen, YOU),
            (at_walker, e(garruk)),
            (at_p2, P2E),
        ],
    );
    t.advance_to(P1, Step::CombatDamage);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    assert!((t.g.stack.iter()).all(|id| t.obj(*id).controller == P0));
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P2)), (15, 18));
    assert!(!t.on_battlefield(bears) && !t.on_battlefield(stolen));
    assert!(t.on_battlefield(at_walker) && t.on_battlefield(at_p2));
    assert_eq!(
        (warriors(&t, P0), warriors(&t, P1), warriors(&t, P2)),
        (2, 0, 0)
    );
    // A creature that has left the battlefield can't be destroyed; the token comes anyway.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    cast_new(&mut t, P0, RIGHT, &[]);
    t.resolve_all();
    attack_with(&mut t, &[(bears, YOU)]);
    t.advance_to(P1, Step::CombatDamage);
    t.settle();
    cast_new(&mut t, P1, "Cloudshift", &[e(bears)]);
    t.resolve_all();
    assert!(t.on_battlefield(bears));
    assert_eq!(warriors(&t, P0), 1);
    // Double strike: destroyed after the first damage, it deals no more.
    let mut t = TestGame::new(2);
    let blade = t.battlefield(P1, "Boros Swiftblade");
    t.set_step(P1, Step::BeginningOfCombat);
    cast_new(&mut t, P0, RIGHT, &[]);
    t.resolve_all();
    attack_with(&mut t, &[(blade, YOU)]);
    t.advance_to(P1, Step::EndOfCombat);
    t.resolve_all();
    assert_eq!((t.life(P0), warriors(&t, P0)), (19, 1));
    // Only this turn.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    cast_new(&mut t, P0, RIGHT, &[]);
    t.resolve_all();
    t.advance_to(P1, Step::PrecombatMain);
    attack_with(&mut t, &[(bears, YOU)]);
    t.advance_to(P1, Step::EndOfCombat);
    t.resolve_all();
    assert_eq!((t.life(P0), warriors(&t, P0)), (18, 0));
}

// ---------------------------------------------------------------------------------------
// Temporal Tribulation: "Exile two target permanents you control. Return those cards to the
// battlefield under their owner's control at the beginning of the next end step."
// ---------------------------------------------------------------------------------------

#[test]
fn temporal_tribulation_brings_back_new_objects() {
    cr!("400.7", "704.5m", "704.5n", "122.2", "603.7a", "110.2a");
    const TRIBULATION: &str = "Temporal Tribulation";
    ruling!(
        "Temporal Tribulation",
        "Auras attached to the exiled permanents will be put into their owners' graveyards. Equipment attached to the exiled permanents will become unattached and remain on the battlefield. Any counters on the exiled permanents will cease to exist. Once each exiled permanent returns, it's considered a new object with no relation to the object that it was."
    );
    supported(TRIBULATION);
    for flashback in [false, true] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Hill Giant");
        // P1 owns this land, which P0 controls.
        let land = t.battlefield(P1, "Mutavault");
        give_control(&mut t, land, P0);
        let aura = attach_new(&mut t, P1, "Unholy Strength", e(giant));
        let blade = attach_new(&mut t, P0, "Bonesplitter", e(giant));
        let wild = attach_new(&mut t, P0, "Wild Growth", e(land));
        put_counters(&mut t, giant, counters::PLUS1, 2);
        put_counters(&mut t, land, counters::CHARGE, 1);
        t.g.tap(land);
        // (Whichever is the first target.)
        if flashback {
            let card = t.graveyard(P0, TRIBULATION);
            add_mana(&mut t, P0, ManaType::U, 6);
            t.answer_targets(P0, &[e(land), e(giant)]);
            t.cast(P0, card)
                .method(CastMethod::Keyword(KeywordKind::Flashback))
                .go();
            t.resolve();
            assert_eq!(t.zone(card), Zone::Exile);
        } else {
            t.lands(P0, "Island", 3);
            let card = t.hand(P0, TRIBULATION);
            t.answer_targets(P0, &[e(giant), e(land)]);
            t.cast(P0, card).go();
            t.resolve();
        }
        assert_eq!((t.zone(giant), t.zone(land)), (Zone::Exile, Zone::Exile));
        assert_eq!(t.zone(aura), Zone::Graveyard(P1));
        assert_eq!(t.zone(wild), Zone::Graveyard(P0));
        assert!(t.on_battlefield(blade));
        assert_eq!(attached_to(&t, blade), None);
        let exiled = t.g.current(giant);
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.resolve_all();
        assert!(t.on_battlefield(giant) && t.on_battlefield(land));
        assert!(t.g.current(giant) != exiled && t.g.current(giant) != giant);
        let controllers = [giant, land].map(|id| t.obj_now(id).controller);
        assert_eq!(controllers, [P0, P1]);
        assert_eq!((plus1(&t, giant), t.pt(giant)), (0, (3, 3)));
        assert_eq!(t.counters(land, counters::CHARGE), 0);
        assert!(!is_tapped(&t, land));
        assert_eq!(attached_to(&t, blade), None);
        assert!(t.obj_now(giant).summoning_sick);
    }
    // Cast in the end step: they come back at the beginning of the next turn's.
    let mut t = TestGame::new(2);
    let ids = [
        t.battlefield(P0, "Hill Giant"),
        t.battlefield(P0, "Sol Ring"),
    ];
    t.advance_to(P0, Step::End);
    t.lands(P0, "Island", 3);
    let card = t.hand(P0, TRIBULATION);
    t.answer_targets(P0, &[e(ids[0]), e(ids[1])]);
    t.cast(P0, card).go();
    t.resolve_all();
    t.advance_to(P1, Step::PostcombatMain);
    assert!(ids.iter().all(|id| t.zone(*id) == Zone::Exile));
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(ids.iter().all(|id| t.on_battlefield(*id)));
    // One target gone: the other is exiled and comes back.
    let mut t = TestGame::new(2);
    let ids = [
        t.battlefield(P0, "Hill Giant"),
        t.battlefield(P0, "Sol Ring"),
    ];
    t.lands(P0, "Island", 3);
    let card = t.hand(P0, TRIBULATION);
    t.answer_targets(P0, &[e(ids[0]), e(ids[1])]);
    t.cast(P0, card).go();
    dies(&mut t, ids[0]);
    t.resolve_all();
    assert_eq!(t.zone(ids[1]), Zone::Exile);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(ids[1]));
    assert_eq!(t.zone(ids[0]), Zone::Graveyard(P0));
}

#[test]
fn collective_override_asks_no_one_while_its_cast() {
    cr!("601.2b");
    // Seen from the decision about the modes: the spell is on the stack already, with no
    // player able to act.
    let mut t = commander_game_n(2);
    commander_on_battlefield(&mut t, P0, "Isamaru, Hound of Konda");
    lands_for_cost(&mut t, P0, "Collective Override");
    let card = t.hand(P0, "Collective Override");
    let seen = watch(
        &mut t,
        P0,
        |d| matches!(d, Decision::ChooseModes { .. }),
        |g| (g.stack.len(), g.players[0].hand.len()),
    );
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0, 1]));
    t.cast(P0, card).go();
    assert_eq!(*seen.lock().unwrap(), vec![(1, 0)]);
}
