//! Release-note item rulings-notes-2 (Marvel Super Heroes) — moving between zones: what
//! enters and how, what was put into a graveyard, counters moved, players protected from
//! everything.

use crate::r_notes_2_common::{abilities_of, hurt};
use crate::r_oct26_1_common::{cast_resolve, e, named, plus1};
use crate::r_oct26_3_common::{gain, FOE};
use crate::r_s01_common::{attack_with, supported, tokens, watch, with_subtype};
use crate::r_s02_common::{can_cast, create_token, destroy, target_candidates};
use crate::r_s04_common::{add_mana, next_upkeep};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, attach_new, give_control, has_kw};
use crate::r_s17_common::name_of;
use crate::r_s25_common::{cast_new, targets_of};
use crate::r_s29_common::put_counters;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// ---------------------------------------------------------------------------------------
// Nick Fury's power-up ability.
// ---------------------------------------------------------------------------------------

/// P0's Nick Fury powers up with `card` on top of the library, puts it onto the battlefield
/// and transforms it if `transform`; that ability has resolved. Whether transforming was
/// offered.
fn recruited(t: &mut TestGame, card: &str, transform: bool) -> (ObjectId, bool) {
    supported("Nick Fury, Agent of S.H.I.E.L.D.");
    supported(card);
    let fury = t.battlefield(P0, "Nick Fury, Agent of S.H.I.E.L.D.");
    t.g.objects[fury.0 as usize].entered_turn = 0;
    let c = t.library_top(P0, card);
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
    ] {
        add_mana(t, P0, ty, 1);
    }
    activate_containing(t, P0, fury, "Put two +1/+1").unwrap();
    t.answer_choose(P0, &[e(c)]);
    t.answer_yes(P0, transform);
    let from = t.asked().len();
    t.resolve();
    t.settle();
    let asked = t.offered_since(from);
    assert!(t.on_battlefield(c), "{}", t.dump_log());
    (
        c,
        asked
            .iter()
            .any(|(_, d)| matches!(d, Decision::YesNo { .. })),
    )
}

#[test]
fn nick_furys_double_faced_recruit_enters_front_face_up() {
    cr!("712.11", "701.27a", "603.2", "603.3");
    release_note!("Nick Fury, Agent of S.H.I.E.L.D.", "50a86a6b");
    // Dowsing Dagger // Lost Vale: "When this Equipment enters, target opponent creates two
    // 0/2 ... tokens". It has entered with its front face up, so this triggers whether or not
    // it's transformed, and goes on the stack once Nick Fury's ability has finished. So does
    // Reckless Fireweaver's "Whenever an artifact you control enters, ...".
    for transform in [false, true] {
        let mut t = TestGame::new(2);
        let weaver = t.battlefield(P0, "Reckless Fireweaver");
        t.answer_targets(P0, &[FOE]);
        // As the choice is made, Nick Fury's ability is alone on the stack.
        let seen = watch(
            &mut t,
            P0,
            |d| matches!(d, Decision::YesNo { .. }),
            |g| (g.stack.len(), g.permanents().count()),
        );
        let (dagger, offered) = recruited(&mut t, "Dowsing Dagger // Lost Vale", transform);
        assert!(offered);
        assert_eq!(*seen.lock().unwrap(), [(1, 3)]);
        assert_eq!(abilities_of(&t, weaver).len(), 1);
        let face = if transform {
            "Lost Vale"
        } else {
            "Dowsing Dagger"
        };
        assert_eq!(name_of(&t, dagger), face);
        assert_eq!(abilities_of(&t, dagger).len(), 1, "{face}");
        assert!(tokens(&t, P1).is_empty());
        t.resolve_all();
        assert_eq!(with_subtype(&t, P1, "Plant").len(), 2, "{face}");
        assert_eq!(t.life(P1), 19);
    }
    // A card with one face, and none at all: nothing to choose.
    for card in ["Bonesplitter", "Forest"] {
        let mut t = TestGame::new(2);
        let c = t.library_top(P0, card);
        let fury = t.battlefield(P0, "Nick Fury, Agent of S.H.I.E.L.D.");
        for ty in [ManaType::W, ManaType::U, ManaType::B, ManaType::R] {
            add_mana(&mut t, P0, ty, 1);
        }
        add_mana(&mut t, P0, ManaType::G, 1);
        activate_containing(&mut t, P0, fury, "Put two +1/+1").unwrap();
        t.answer_choose(P0, &[e(c)]);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(t.on_battlefield(c), card == "Bonesplitter");
        let asked = t.offered_since(from);
        assert!(!asked
            .iter()
            .any(|(_, d)| matches!(d, Decision::YesNo { .. })));
    }
}

#[test]
fn at_night_a_card_with_daybound_enters_back_face_up_and_stays_so() {
    cr!("702.145b", "702.145e", "712.11", "608.2d");
    release_note!("Nick Fury, Agent of S.H.I.E.L.D.", "e45b385a");
    // With Maskwood Nexus ("... The same is true for creature cards you own that aren't on
    // the battlefield"), Infestation Expert, a Werewolf with daybound, is a Hero card. Its
    // faces create one or two Insects as they enter.
    for (day, transform) in [(false, true), (false, false), (true, true), (true, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Maskwood Nexus");
        t.g.day = Some(day);
        let (expert, offered) =
            recruited(&mut t, "Infestation Expert // Infested Werewolf", transform);
        // A permanent with daybound or nightbound transforms only that way (702.145b, e), so
        // transforming it isn't there to be chosen, by day or night.
        assert!(!offered, "day: {day}");
        let face = if day {
            "Infestation Expert"
        } else {
            "Infested Werewolf"
        };
        assert_eq!(name_of(&t, expert), face, "day: {day}, {transform}");
        assert_eq!(abilities_of(&t, expert).len(), 1);
        t.resolve_all();
        let insects = tokens(&t, P0).len();
        assert_eq!(insects, if day { 1 } else { 2 });
        assert_eq!(name_of(&t, expert), face);
    }
}

// ---------------------------------------------------------------------------------------
// Robot Domination: "Whenever one or more creature cards are put into your graveyard from
// anywhere, you draw a card, lose 1 life, and put a plan counter on this enchantment."
// ---------------------------------------------------------------------------------------

#[test]
fn robot_domination_sees_creature_cards_not_creatures() {
    cr!("603.2", "603.10a", "603.6c", "111.6", "700.4");
    release_note!("Robot Domination", "29883668");
    release_note!("Robot Domination", "dbaac69d");
    supported("Robot Domination");
    supported("Minimus Containment");
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum What {
        Creature,
        AnimatedLand,
        MadeTreasure,
        Token,
        Discarded,
        Milled,
        NoncreatureDiscarded,
        FromExile,
        Foreign,
        OwnedByFoe,
    }
    use What::*;
    for (what, triggers) in [
        (Creature, 1),
        (AnimatedLand, 0),
        (MadeTreasure, 1),
        (Token, 0),
        (Discarded, 1),
        (Milled, 1),
        (NoncreatureDiscarded, 0),
        (FromExile, 1),
        (Foreign, 0),
        (OwnedByFoe, 0),
    ] {
        let mut t = TestGame::new(2);
        let plan = t.battlefield(P0, "Robot Domination");
        match what {
            Creature => {
                let c = t.battlefield(P0, "Hill Giant");
                destroy(&mut t, c);
            }
            AnimatedLand => {
                let vault = t.battlefield(P0, "Mutavault");
                add_mana(&mut t, P0, ManaType::C, 1);
                activate_containing(&mut t, P0, vault, "becomes a 2/2").unwrap();
                t.resolve_all();
                assert!(t.obj_now(vault).is(CardType::Creature));
                destroy(&mut t, vault);
                assert!(t.in_graveyard(P0, "Mutavault"));
            }
            MadeTreasure => {
                let c = t.battlefield(P0, "Hill Giant");
                attach_new(&mut t, P1, "Minimus Containment", c);
                assert!(!t.obj_now(c).is(CardType::Creature));
                destroy(&mut t, c);
                assert!(t.in_graveyard(P0, "Hill Giant"));
            }
            Token => {
                let c = create_token(&mut t, P0, "Soldier");
                destroy(&mut t, c);
                assert!(!t.on_battlefield(c));
            }
            Discarded => {
                let c = t.hand(P0, "Hill Giant");
                t.g.discard(P0, c, None);
            }
            Milled => {
                // Two at once: "one or more".
                t.library_top(P0, "Hill Giant");
                t.library_top(P0, "Grizzly Bears");
                t.g.mill(P0, 2);
            }
            NoncreatureDiscarded => {
                let c = t.hand(P0, "Forest");
                t.g.discard(P0, c, None);
            }
            FromExile => {
                let c = t.place_def(P0, mtg_engine::card::card("Hill Giant"), Zone::Exile);
                move_to(&mut t, c, Zone::Graveyard(P0));
            }
            Foreign => {
                let c = t.battlefield(P1, "Hill Giant");
                destroy(&mut t, c);
            }
            OwnedByFoe => {
                let c = t.battlefield(P1, "Hill Giant");
                give_control(&mut t, c, P0);
                destroy(&mut t, c);
                assert!(t.in_graveyard(P1, "Hill Giant"));
            }
        }
        t.g.flush_events();
        t.settle();
        assert_eq!(abilities_of(&t, plan).len(), triggers, "{what:?}");
        t.resolve_all();
        assert_eq!(t.counters(plan, "plan") as usize, triggers, "{what:?}");
        assert_eq!(t.life(P0), 20 - triggers as i32);
    }
}

#[test]
fn robot_domination_doesnt_see_what_goes_with_it() {
    cr!("603.10", "603.10a", "603.6c", "700.4");
    release_note!("Robot Domination", "8dc2d2f5");
    // Everything is destroyed at once: it doesn't look back in time.
    supported("Planar Cleansing");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Robot Domination");
    t.battlefield(P0, "Hill Giant");
    cast_resolve(&mut t, P0, "Planar Cleansing", &[]);
    assert!(t.in_graveyard(P0, "Robot Domination") && t.in_graveyard(P0, "Hill Giant"));
    assert_eq!((t.life(P0), t.library_size(P0)), (20, 30));
    // Of two Robot Dominations the one that stays sees the creature card, once.
    let mut t = TestGame::new(2);
    let stays = t.battlefield(P0, "Robot Domination");
    let goes = t.battlefield(P0, "Robot Domination");
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.destroy_all(vec![goes, giant], None, false);
    t.g.flush_events();
    t.settle();
    assert_eq!(abilities_of(&t, stays).len(), 1);
    assert_eq!(t.stack_len(), 1);
    // It becomes a creature (Opalescence) and dies: it isn't a creature card, and wouldn't
    // see itself if it were.
    supported("Opalescence");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Opalescence");
    let plan = t.battlefield(P0, "Robot Domination");
    t.g.recompute();
    assert!(t.obj_now(plan).is(CardType::Creature));
    destroy(&mut t, plan);
    assert!(t.in_graveyard(P0, "Robot Domination"));
    assert_eq!(t.stack_len(), 0);
}

// ---------------------------------------------------------------------------------------
// Returned as a Hero; exiled and returned.
// ---------------------------------------------------------------------------------------

#[test]
fn the_villain_returns_as_a_hero_from_the_start() {
    cr!("603.6a", "614.12", "613.1d", "122.1h");
    release_note!("Thunderbolts Conspiracy", "43a01a63");
    supported("Thunderbolts Conspiracy");
    supported("Team Transmitter");
    // Team Transmitter: "Whenever a Hero you control enters, you gain 1 life."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thunderbolts Conspiracy");
    t.battlefield(P0, "Team Transmitter");
    let drone = t.battlefield(P0, "Ultron Drone");
    assert!(!t.obj(drone).chars.has_subtype("Hero"));
    destroy(&mut t, drone);
    t.resolve();
    let back = named(&t, P0, "Ultron Drone")[0];
    let chars = &t.obj(back).chars;
    assert!(
        chars.has_subtype("Hero") && chars.has_subtype("Villain") && chars.has_subtype("Robot")
    );
    assert_eq!(t.counters(back, "finality"), 1);
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    // It would die again: exiled.
    destroy(&mut t, back);
    t.resolve_all();
    assert_eq!(t.zone(back), Zone::Exile);
    // One that P1 owns returns under P1's control: not a Hero P0 controls, but one for P1.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thunderbolts Conspiracy");
    t.battlefield(P0, "Team Transmitter");
    t.battlefield(P1, "Team Transmitter");
    let drone = t.battlefield(P1, "Ultron Drone");
    give_control(&mut t, drone, P0);
    destroy(&mut t, drone);
    t.resolve_all();
    assert_eq!(named(&t, P1, "Ultron Drone").len(), 1);
    assert_eq!((t.life(P0), t.life(P1)), (20, 21));
}

#[test]
fn rebound_exiles_the_spell_and_offers_it_at_the_next_upkeep() {
    cr!("702.88a", "118.9", "608.2n");
    release_note!("Ephemerate", "4de26e05");
    supported("Ephemerate");
    // From the hand; or from the graveyard, where rebound does nothing.
    for from_hand in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        add_mana(&mut t, P0, ManaType::W, 1);
        let s = if from_hand {
            let s = t.hand(P0, "Ephemerate");
            t.cast(P0, s).target(e(bears)).go();
            s
        } else {
            // Torrential Gearhulk's enters ability casts it from there, and exiles it
            // afterwards.
            supported("Torrential Gearhulk");
            let s = t.graveyard(P0, "Ephemerate");
            t.answer_targets(P0, &[e(s)]);
            enter(&mut t, P0, "Torrential Gearhulk");
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[e(bears)]);
            s
        };
        t.resolve_all();
        t.clear_answers();
        assert_eq!(t.zone(s), Zone::Exile);
        let bears = named(&t, P0, "Grizzly Bears")[0];
        // Not in P1's upkeep.
        next_upkeep(&mut t, P1);
        assert_eq!(t.stack_len(), 0);
        next_upkeep(&mut t, P0);
        assert_eq!(t.stack_len(), usize::from(from_hand), "{}", t.dump_log());
        if !from_hand {
            continue;
        }
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[e(bears)]);
        t.resolve();
        // Cast without paying, and this time it goes to the graveyard.
        assert_eq!(t.zone(s), Zone::Stack);
        t.resolve_all();
        assert_eq!(t.zone(s), Zone::Graveyard(P0));
        assert!(!t.is_live(bears), "exiled and returned");
        assert_eq!(named(&t, P0, "Grizzly Bears").len(), 1);
        next_upkeep(&mut t, P1);
        next_upkeep(&mut t, P0);
        assert_eq!(t.stack_len(), 0);
    }
}

// ---------------------------------------------------------------------------------------
// Worlds Within Worlds.
// ---------------------------------------------------------------------------------------

#[test]
fn worlds_within_worlds_step_by_step() {
    cr!("101.4", "101.4a", "608.2c", "608.2e", "603.2c", "400.7");
    release_note!("Worlds Within Worlds", "d888222a");
    supported("Worlds Within Worlds");
    // Three players; P1 is the active player's left neighbor.
    let mut t = TestGame::new(3);
    let old = [P0, P1, P2].map(|p| t.battlefield(p, "Grizzly Bears"));
    let token = create_token(&mut t, P1, "Soldier");
    // P1 controls a creature P2 owns: it goes to P2's hand.
    give_control(&mut t, old[2], P1);
    // Each chooses from the hand: Champion of the Parish sees the other Humans that enter at
    // the same time (P0's Elite Vanguard), Elvish Visionary's "enters" triggers.
    let champion = t.hand(P0, "Champion of the Parish");
    let human = t.hand(P0, "Elite Vanguard");
    let kept = t.hand(P0, "Hill Giant");
    let noncreature = t.hand(P1, "Bonesplitter");
    let giant = t.hand(P1, "Hill Giant");
    let elves = t.hand(P2, "Llanowar Elves");
    add_mana(&mut t, P0, ManaType::G, 6);
    add_mana(&mut t, P0, ManaType::U, 1);
    let s = t.hand(P0, "Worlds Within Worlds");
    t.cast(P0, s).go();
    t.answer_choose(P0, &[e(champion), e(human)]);
    t.answer_choose(P1, &[e(giant)]);
    t.answer_choose(P2, &[]);
    // As each player chooses, the creatures are gone already and nothing has entered; they
    // know that the others chose, not what.
    fn is_choose(d: &Decision) -> bool {
        matches!(d, Decision::ChooseEntities { .. })
    }
    fn look(g: &mtg_engine::game::Game, p: PlayerId) -> (usize, usize, Vec<(PlayerId, bool)>) {
        let known = g.known_apnap_choices(p);
        (
            g.permanents().filter(|o| !o.is_token()).count(),
            g.exile.len(),
            known.iter().map(|(q, c)| (*q, c.is_some())).collect(),
        )
    }
    let seen = [
        crate::r_s01_common::watch(&mut t, P1, is_choose, |g| look(g, PlayerId(1))),
        crate::r_s01_common::watch(&mut t, P2, is_choose, |g| look(g, PlayerId(2))),
    ];
    let from = t.asked().len();
    t.resolve();
    t.settle();
    let order: Vec<PlayerId> = t
        .offered_since(from)
        .iter()
        .filter(|(_, d)| is_choose(d))
        .map(|(p, _)| *p)
        .collect();
    assert_eq!(order, [P0, P1, P2]);
    for (s, chosen) in seen
        .iter()
        .zip([vec![(P0, false)], vec![(P0, false), (P1, false)]])
    {
        let s = s.lock().unwrap();
        assert_eq!(s.len(), 1);
        // The three Bears are in exile.
        assert_eq!(s[0].0, 0);
        assert!(s[0].1 >= 3);
        assert_eq!(s[0].2, chosen);
    }
    // They entered at the same time: the Champion got a counter for the Vanguard.
    assert!([champion, human, giant]
        .iter()
        .all(|c| t.on_battlefield(*c)));
    assert_eq!(t.zone(elves), Zone::Hand(P2));
    assert_eq!(t.zone(kept), Zone::Hand(P0));
    assert_eq!(t.zone(noncreature), Zone::Hand(P1));
    // The exiled cards weren't in the hands as cards were chosen; now they are.
    for (c, p) in old.into_iter().zip([P0, P1, P2]) {
        assert_eq!(t.zone(c), Zone::Hand(p));
    }
    assert!(!t.on_battlefield(token));
    assert_eq!(t.zone(s), Zone::Exile);
    t.resolve_all();
    assert_eq!(plus1(&t, champion), 1);
}

// ---------------------------------------------------------------------------------------
// Dauthi Voidwalker.
// ---------------------------------------------------------------------------------------

#[test]
fn shadow_blocks_and_is_blocked_only_by_shadow() {
    cr!("702.28b", "509.1b");
    release_note!("Dauthi Voidwalker", "85396f3a");
    supported("Dauthi Voidwalker");
    // (attacker, blocker, legal)
    for (attacker, blocker, ok) in [
        ("Dauthi Voidwalker", "Hill Giant", false),
        ("Hill Giant", "Dauthi Voidwalker", false),
        ("Dauthi Voidwalker", "Dauthi Voidwalker", true),
        ("Hill Giant", "Hill Giant", true),
    ] {
        let mut t = TestGame::new(2);
        let a = t.battlefield(P0, attacker);
        let b = t.battlefield(P1, blocker);
        attack_with(&mut t, &[(a, FOE)]);
        assert_eq!(
            crate::r_s21_common::legal_blocks(&mut t, P1, &[(b, a)]),
            ok,
            "{attacker} {blocker}"
        );
    }
}

#[test]
fn voidwalker_exiles_the_cards_opponents_own_whoever_controls_them() {
    cr!("614.1a", "400.3", "700.4", "111.7", "603.10a");
    release_note!("Dauthi Voidwalker", "b9130705");
    // Blood Artist: "Whenever this creature or another creature dies, target player
    // loses 1 life and you gain 1 life."
    // (owner, controller, a token, dies)
    for (owner, controller, token, dies) in [
        (P1, P1, false, false),
        (P1, P0, false, false),
        (P0, P1, false, true),
        (P0, P0, false, true),
        (P1, P1, true, true),
        (P1, P0, true, true),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Dauthi Voidwalker");
        t.battlefield(P0, "Blood Artist");
        let c = if token {
            create_token(&mut t, owner, "Soldier")
        } else {
            t.battlefield(owner, "Grizzly Bears")
        };
        if controller != owner {
            give_control(&mut t, c, controller);
        }
        t.answer_targets(P0, &[FOE]);
        destroy(&mut t, c);
        assert_eq!(
            t.stack_len(),
            usize::from(dies),
            "{owner:?} {controller:?} {token}"
        );
        t.resolve_all();
        assert_eq!(t.life(P0), 20 + i32::from(dies));
        if !token {
            let zone = if dies {
                Zone::Graveyard(owner)
            } else {
                Zone::Exile
            };
            assert_eq!(t.zone(c), zone);
            assert_eq!(t.counters(t.g.current(c), "void"), u32::from(!dies));
        }
    }
}

// ---------------------------------------------------------------------------------------
// Black Panther: "{3}: Move all +1/+1 counters from target land you control onto target
// creature. If one or more +1/+1 counters are moved this way, you gain that much life and
// draw a card."
// ---------------------------------------------------------------------------------------

/// P0's Black Panther moves the counters of `from` onto `to`; the ability is on the stack.
fn mine_vibranium(t: &mut TestGame, from: ObjectId, to: ObjectId) {
    supported("Black Panther, Wakandan King");
    let panther = t.battlefield(P0, "Black Panther, Wakandan King");
    add_mana(t, P0, ManaType::C, 3);
    t.activate(P0, panther, 0, &[e(from), e(to)]).unwrap();
    assert_eq!(
        targets_of(t, *t.g.stack.last().unwrap()),
        vec![e(from), e(to)]
    );
}

#[test]
fn moved_counters_are_removed_and_put() {
    cr!("122.5", "122.6", "614.1a", "608.2c");
    release_note!("Black Panther, Wakandan King", "1d95b77f");
    release_note!("Black Panther, Wakandan King", "8b69f754");
    supported("Primal Vigor");
    supported("Fathom Mage");
    supported("Protean Hydra");
    supported("Ashaya, Soul of the Wild");
    // Fathom Mage: "Whenever a +1/+1 counter is put on this creature, you may draw a card."
    // Primal Vigor puts twice that many, Hardened Scales one more. (effect, counters put)
    for (effect, put) in [
        (None, 3),
        (Some("Primal Vigor"), 6),
        (Some("Hardened Scales"), 4),
    ] {
        let mut t = TestGame::new(2);
        let land = t.battlefield(P0, "Forest");
        let mage = t.battlefield(P0, "Fathom Mage");
        put_counters(&mut t, land, "+1/+1", 3);
        if let Some(n) = effect {
            t.battlefield(P0, n);
        }
        mine_vibranium(&mut t, land, mage);
        t.resolve();
        assert_eq!((plus1(&t, land), plus1(&t, mage)), (0, put), "{effect:?}");
        assert_eq!(t.life(P0), 23, "{effect:?}: the number removed");
        assert_eq!(t.library_size(P0), 29);
        t.settle();
        assert_eq!(abilities_of(&t, mage).len(), put as usize);
    }
    // Protean Hydra: "Whenever a +1/+1 counter is removed from this creature, put two +1/+1
    // counters on it at the beginning of the next end step." Ashaya makes it a land.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ashaya, Soul of the Wild");
    // (So that it doesn't die without counters.)
    t.battlefield(P0, "Glorious Anthem");
    let giant = t.battlefield(P0, "Hill Giant");
    let hydra = t.battlefield(P0, "Protean Hydra");
    put_counters(&mut t, hydra, "+1/+1", 3);
    assert!(t.obj_now(hydra).chars.is_land());
    mine_vibranium(&mut t, hydra, giant);
    t.resolve_all();
    assert_eq!((plus1(&t, hydra), plus1(&t, giant)), (0, 3));
    assert_eq!(t.life(P0), 23);
    t.set_step(P0, Step::PostcombatMain);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(plus1(&t, hydra), 6);
}

#[test]
fn no_counters_move_with_an_illegal_target_or_onto_the_same_permanent() {
    cr!("608.2b", "122.5", "115.3");
    release_note!("Black Panther, Wakandan King", "01605286");
    release_note!("Black Panther, Wakandan King", "e397056c");
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Case {
        LandGone,
        LandTaken,
        CreatureGone,
        CreatureNoLongerCreature,
        SameOne,
        NoCounters,
    }
    use Case::*;
    for case in [
        LandGone,
        LandTaken,
        CreatureGone,
        CreatureNoLongerCreature,
        SameOne,
        NoCounters,
    ] {
        let mut t = TestGame::new(2);
        let land = t.battlefield(P0, "Dryad Arbor");
        let giant = t.battlefield(P0, "Hill Giant");
        let n = if case == NoCounters { 0 } else { 3 };
        put_counters(&mut t, land, "+1/+1", n);
        mine_vibranium(&mut t, land, if case == SameOne { land } else { giant });
        match case {
            LandGone => {
                move_to(&mut t, land, Zone::Hand(P0));
            }
            LandTaken => give_control(&mut t, land, P1),
            CreatureGone => {
                move_to(&mut t, giant, Zone::Hand(P0));
            }
            CreatureNoLongerCreature => {
                attach_new(&mut t, P1, "Minimus Containment", giant);
            }
            SameOne | NoCounters => {}
        }
        t.resolve_all();
        if case != LandGone {
            assert_eq!(plus1(&t, land), n, "{case:?}");
        }
        assert_eq!(plus1(&t, giant), 0, "{case:?}");
        assert_eq!((t.life(P0), t.library_size(P0)), (20, 30), "{case:?}");
    }
}

// ---------------------------------------------------------------------------------------
// Monster Role; Teferi's Protection; Alicia Masters.
// ---------------------------------------------------------------------------------------

#[test]
fn the_monster_role_token() {
    cr!("111.10k", "111.10", "303.7");
    release_note!("Monstrous Rage", "5a548881");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Monstrous Rage", &[e(bears)]);
    let role = named(&t, P0, "Monster")[0];
    let o = t.obj(role);
    assert!(o.is_token() && o.chars.colors.is_colorless());
    let types: Vec<CardType> = o.chars.card_types.iter().collect();
    assert_eq!(types, [CardType::Enchantment]);
    let mut subtypes: Vec<String> = o.chars.subtypes.iter().map(|s| s.to_string()).collect();
    subtypes.sort();
    assert_eq!(subtypes, ["Aura", "Role"]);
    assert_eq!(t.pt(bears), (5, 3));
    assert!(has_kw(&t, bears, KeywordKind::Trample));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(bears), (3, 3));
    destroy(&mut t, role);
    assert_eq!(t.pt(bears), (2, 2));
    assert!(!has_kw(&t, bears, KeywordKind::Trample));
}

#[test]
fn a_player_with_protection_from_everything() {
    cr!("702.16b", "702.16c", "702.16e", "702.16j", "119.8", "608.2c");
    release_note!("Teferi's Protection", "b3e10702");
    release_note!("Teferi's Protection", "72a3e3aa");
    supported("Teferi's Protection");
    supported("Curse of Opulence");
    let mut t = TestGame::new(2);
    let curse = t.battlefield(P1, "Curse of Opulence");
    assert!(t.g.attach(curse, Entity::Player(P0)));
    let p0 = Entity::Player(P0);
    // P1's Lightning Bolt aimed at P0 is on the stack as Teferi's Protection resolves.
    let bolt = cast_new(&mut t, P1, "Lightning Bolt", &[p0]);
    cast_new(&mut t, P0, "Teferi's Protection", &[]);
    t.resolve();
    t.settle();
    // (2) The Aura attached to P0 is put into the graveyard; (3) the Bolt's target is illegal.
    assert!(t.in_graveyard(P1, "Curse of Opulence"));
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.zone(bolt), Zone::Graveyard(P1));
    let another = t.battlefield(P1, "Curse of Opulence");
    assert!(!t.g.attach(another, p0), "nor can a new one be attached");
    move_to(&mut t, another, Zone::Exile);
    // A life total that can't change can't pay for anything: Gitaxian Probe's {U/P} is only {U}.
    let probe = t.hand(P0, "Gitaxian Probe");
    assert!(!can_cast(&mut t, P0, probe, CastMethod::Normal));
    add_mana(&mut t, P0, ManaType::U, 1);
    assert!(can_cast(&mut t, P0, probe, CastMethod::Normal));
    move_to(&mut t, probe, Zone::Exile);
    let shock = t.hand(P1, "Shock");
    add_mana(&mut t, P1, ManaType::R, 1);
    let from = t.asked().len();
    t.cast(P1, shock).target(p0).go();
    assert_eq!(target_candidates(&t, P1, from)[0], vec![Entity::Player(P1)]);
    t.resolve_all();
    // (1) All damage is prevented: Hypnotic Specter's "Whenever this creature deals damage to
    // an opponent, that player discards a card at random" doesn't trigger, nor in combat
    // (below).
    t.hand(P0, "Forest");
    let specter = t.battlefield(P1, "Hypnotic Specter");
    hurt(&mut t, specter, p0, 3);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
    // Life gained or lost: the rest of the spell happens. Night's Whisper: "You draw two
    // cards and you lose 2 life."
    let library = t.library_size(P0);
    cast_resolve(&mut t, P0, "Night's Whisper", &[]);
    assert_eq!(library - t.library_size(P0), 2);
    gain(&mut t, P0, 5);
    assert_eq!(t.life(P0), 20);
    // Blood Tithe: "Each opponent loses 3 life. You gain life equal to the life lost this
    // way." None was lost.
    supported("Blood Tithe");
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(&mut t, P1, "Blood Tithe", &[]);
    assert_eq!((t.life(P0), t.life(P1)), (20, 18), "2 from the Shock");
    t.set_step(P1, Step::BeginningOfCombat);
    let hand = t.hand_size(P0);
    t.attack(&[(specter, p0)], &[]);
    assert_eq!((t.hand_size(P0), t.life(P0)), (hand, 20));
}

#[test]
fn alicia_checks_for_the_spell_as_combat_begins() {
    cr!("603.4", "603.2b");
    release_note!("Alicia Masters, Skilled Sculptor", "b32ac6be");
    supported("Alicia Masters, Skilled Sculptor");
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum When {
        Before,
        During,
        Creature,
        Foes,
        LastTurn,
    }
    for when in [
        When::Before,
        When::During,
        When::Creature,
        When::Foes,
        When::LastTurn,
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Alicia Masters, Skilled Sculptor");
        match when {
            When::Before => {
                // Even one that was countered.
                let s = cast_new(&mut t, P0, "Lightning Bolt", &[FOE]);
                cast_resolve(&mut t, P1, "Cancel", &[e(s)]);
            }
            When::Creature => cast_resolve(&mut t, P0, "Grizzly Bears", &[]),
            When::Foes => cast_resolve(&mut t, P1, "Lightning Bolt", &[FOE]),
            When::LastTurn => {
                t.set_step(P0, Step::PostcombatMain);
                cast_resolve(&mut t, P0, "Lightning Bolt", &[FOE]);
                t.advance_to(P1, Step::Upkeep);
                cast_resolve(&mut t, P0, "Lightning Bolt", &[FOE]);
                t.advance_to(P0, Step::PrecombatMain);
            }
            When::During => {}
        }
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(
            t.stack_len(),
            usize::from(when == When::Before),
            "{when:?} {}",
            t.dump_log()
        );
        if when == When::During {
            cast_resolve(&mut t, P0, "Lightning Bolt", &[FOE]);
            assert_eq!(t.stack_len(), 0);
        }
        t.resolve_all();
        let treasures = with_subtype(&t, P0, "Treasure").len();
        assert_eq!(treasures, usize::from(when == When::Before), "{when:?}");
    }
}
