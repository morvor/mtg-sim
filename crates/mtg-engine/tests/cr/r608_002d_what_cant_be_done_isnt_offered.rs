//! CR 608.2d, 118.3, 118.12: "you may [do something to an object]. If you do, ..." when that
//! can't happen — the object has left the battlefield, can't transform, can't have counters put
//! on it, can't change hands, is untapped already — isn't offered, so nothing follows, and what
//! happens "if you don't" does.

use mtg_engine::decision::Decision;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

/// The ability on the stack resolves, P0 saying yes to everything: how many yes/no questions
/// P0 was asked.
fn asked(t: &mut TestGame) -> usize {
    t.settle();
    assert_eq!(t.stack_len(), 1, "it triggered");
    let count = |t: &TestGame| {
        let yes_no =
            |(p, d): &(PlayerId, Decision)| *p == P0 && matches!(d, Decision::YesNo { .. });
        t.asked().iter().filter(|q| yes_no(q)).count()
    };
    let before = count(t);
    t.answer_yes(P0, true);
    t.resolve();
    count(t) - before
}

/// It leaves the battlefield.
fn leaves(t: &mut TestGame, id: ObjectId) {
    t.g.move_object(id, Zone::Exile, MoveCause::Effect, None);
}

/// "At the beginning of each upkeep, you may transform Aang, Master of Elements. If you do, you
/// gain 4 life, draw four cards, put four +1/+1 counters on him, and he deals 4 damage to each
/// opponent."
#[test]
fn what_cant_transform_isnt_offered_to_transform() {
    cr!("608.2d", "118.12", "701.27a", "701.27d", "701.27g");
    for how in ["there", "left", "transformed since", "single-faced"] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::End);
        let aang = t.battlefield(P0, "Avatar Aang");
        assert!(mtg_engine::dfc::transform(&mut t.g, aang));
        let mut it = aang;
        if how == "single-faced" {
            // "You may have Sakashima the Impostor enter as a copy of any creature on the
            // battlefield, except its name is Sakashima the Impostor ..."
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(aang)]);
            it = t.enter(P0, "Sakashima the Impostor");
            leaves(&mut t, aang);
        }
        t.advance_to(P1, Step::Upkeep);
        t.settle();
        match how {
            "left" => leaves(&mut t, aang),
            "transformed since" => assert!(mtg_engine::dfc::transform(&mut t.g, aang)),
            _ => {}
        }
        let hand = t.hand_size(P0);
        let n = asked(&mut t);
        let got = (t.life(P0), t.life(P1), t.hand_size(P0) - hand);
        let counters = t.counters(t.g.current(it), counters::PLUS1);
        match how {
            "there" => assert_eq!((n, got, counters), (1, (24, 16, 4), 4)),
            _ => assert_eq!((n, got, counters), (0, (20, 20, 0), 0), "{how}"),
        }
    }
}

/// "At the beginning of each of your postcombat main phases, you may convert Megatron. If you
/// do, add {C} for each 1 life your opponents have lost this turn."
#[test]
fn what_cant_convert_isnt_offered_to_convert() {
    cr!("608.2d", "701.28d", "701.28f");
    for how in ["there", "left", "converted since", "single-faced"] {
        let mut t = TestGame::new(2);
        let megatron = t.battlefield(P0, "Megatron, Tyrant");
        if how == "single-faced" {
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(megatron)]);
            t.enter(P0, "Sakashima the Impostor");
            leaves(&mut t, megatron);
        }
        t.advance_to(P0, Step::PrecombatMain);
        t.g.lose_life(P1, 3);
        t.advance_to(P0, Step::PostcombatMain);
        t.settle();
        match how {
            "left" => leaves(&mut t, megatron),
            "converted since" => assert!(mtg_engine::dfc::transform(&mut t.g, megatron)),
            _ => {}
        }
        let there = how == "there";
        assert_eq!(asked(&mut t), usize::from(there), "{how}");
        let mana = t.g.player(P0).mana_pool.total();
        assert_eq!(mana, if there { 3 } else { 0 }, "{how}");
    }
}

/// "At the beginning of combat on your turn, you may have Gogo become a copy of another target
/// creature you control until end of turn, except its name is Gogo, Mysterious Mime. If you do,
/// Gogo and that creature each get +2/+0 and gain haste until end of turn ..."
#[test]
fn what_has_left_isnt_offered_to_become_a_copy() {
    cr!("608.2d", "118.12", "400.7");
    for left in [false, true] {
        let mut t = TestGame::new(2);
        let gogo = t.battlefield(P0, "Gogo, Mysterious Mime");
        let giant = t.battlefield(P0, "Hill Giant");
        t.answer_targets(P0, &[obj(giant)]);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        if left {
            leaves(&mut t, gogo);
        }
        assert_eq!(asked(&mut t), usize::from(!left));
        assert_eq!(t.pt(giant), if left { (3, 3) } else { (5, 3) });
    }
}

/// "Whenever you cast an instant or sorcery spell, you may put a charge counter on this
/// artifact. If you do, this artifact deals damage equal to the number of charge counters on it
/// to any target."
#[test]
fn a_counter_that_cant_be_put_isnt_offered() {
    cr!("608.2d", "118.12", "122.6");
    ruling!(
        "Sphinx-Bone Wand",
        "you won’t be able to put a charge counter on it. As a result, it won’t deal damage."
    );
    ruling!(
        "Solemnity",
        "If a resolving spell or ability says that a player may put counters on one of those objects, that player can’t choose to do so."
    );
    for how in ["there", "left", "Solemnity"] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let wand = t.battlefield(P0, "Sphinx-Bone Wand");
        if how == "Solemnity" {
            // "Counters can't be put on artifacts, creatures, enchantments, or lands."
            t.battlefield(P1, how);
        }
        t.lands(P0, "Swamp", 1);
        let c = t.hand(P0, "Dark Ritual");
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.cast(P0, c).go();
        t.settle();
        t.g.move_object(c_on_stack(&t), Zone::Exile, MoveCause::Effect, None);
        if how == "left" {
            leaves(&mut t, wand);
        }
        let there = how == "there";
        assert_eq!(asked(&mut t), usize::from(there), "{how}");
        assert_eq!(t.life(P1), if there { 19 } else { 20 }, "{how}");
    }
}

/// The spell on the bottom of the stack.
fn c_on_stack(t: &TestGame) -> ObjectId {
    t.g.stack[0]
}

/// "Whenever this creature attacks, exile the top card of your library. You may get {E}{E}. If
/// you don't, you may play that card this turn."
#[test]
fn counters_a_player_cant_get_arent_offered() {
    cr!("608.2d", "118.12", "122.1");
    for solemnity in [false, true] {
        let mut t = TestGame::new(2);
        let synth = t.battlefield(P0, "Synth Eradicator");
        if solemnity {
            // "Players can't get counters."
            t.battlefield(P1, "Solemnity");
        }
        let card = t.library_top(P0, "Memnite");
        t.answer(
            P0,
            DecisionKind::Attackers,
            mtg_engine::decision::Answer::Attackers(vec![(synth, Entity::Player(P1))]),
        );
        t.advance_to(P0, Step::DeclareAttackers);
        assert_eq!(asked(&mut t), usize::from(!solemnity));
        assert_eq!(t.zone(card), Zone::Exile);
        let energy = t.g.player(P0).counters.get(counters::ENERGY).copied();
        assert_eq!(energy.unwrap_or(0), if solemnity { 0 } else { 2 });
        t.advance_to(P0, Step::PostcombatMain);
        let playable = t.cast(P0, t.g.current(card)).try_go().is_ok();
        assert_eq!(playable, solemnity, "P0 didn't get them");
    }
}

/// "At the beginning of your upkeep, you may gain control of target permanent until end of turn.
/// If you do, untap it and it gains haste until end of turn."
#[test]
fn what_cant_change_hands_isnt_offered_to() {
    cr!("608.2d", "118.12", "101.2");
    for beast in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::End);
        t.battlefield(P0, "Dominus of Fealty");
        let ring = t.battlefield(P1, "Sol Ring");
        if beast {
            // "As long as this creature is untapped, noncreature artifacts you control ..., and
            // other players can't gain control of them."
            t.battlefield(P1, "Guardian Beast");
        }
        t.g.tap(ring);
        t.answer_targets(P0, &[obj(ring)]);
        t.advance_to(P0, Step::Upkeep);
        assert_eq!(asked(&mut t), usize::from(!beast));
        let now = t.obj_now(ring);
        let same = (P1, true);
        let got = (now.controller, now.tapped);
        assert_eq!(got, if beast { same } else { (P0, false) });
    }
}

#[test]
fn what_is_done_to_itself_isnt_offered_once_it_has_left() {
    cr!("608.2d", "400.7", "701.3b", "701.26b");
    for left in [false, true] {
        // "Whenever this creature attacks, you may have it get +4/+0 until end of turn. If you
        // do, sacrifice it at the beginning of the next end step."
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, "Attack-in-the-Box");
        t.answer(
            P0,
            DecisionKind::Attackers,
            mtg_engine::decision::Answer::Attackers(vec![(c, Entity::Player(P1))]),
        );
        t.advance_to(P0, Step::DeclareAttackers);
        t.settle();
        if left {
            leaves(&mut t, c);
        }
        assert_eq!(asked(&mut t), usize::from(!left));

        // "When this Equipment enters, you may attach it to target creature you control. If you
        // do, that creature gains first strike until end of turn ..."
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Hill Giant");
        t.answer_targets(P0, &[obj(giant)]);
        let c = t.enter(P0, "Magitek Scythe");
        t.settle();
        if left {
            leaves(&mut t, c);
        }
        assert_eq!(asked(&mut t), usize::from(!left));
        let first_strike = mtg_engine::keywords::KeywordKind::FirstStrike;
        assert_eq!(t.obj_now(giant).has_keyword(first_strike), !left);
    }
    // "Whenever you cast a white spell, you may untap this creature."
    for tapped in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let c = t.battlefield(P0, "Ballynock Trapper");
        if tapped {
            t.g.tap(c);
        }
        t.lands(P0, "Plains", 1);
        let spell = t.hand(P0, "Savannah Lions");
        t.cast(P0, spell).go();
        t.settle();
        t.g.move_object(c_on_stack(&t), Zone::Exile, MoveCause::Effect, None);
        assert_eq!(asked(&mut t), usize::from(tapped));
        assert!(!t.obj_now(c).tapped);
    }
}
