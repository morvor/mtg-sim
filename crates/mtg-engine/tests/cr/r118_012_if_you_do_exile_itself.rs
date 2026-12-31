//! CR 118.12: "you may exile this card from your graveyard. If you do, ..." is a cost its
//! controller can't pay once the card has left the graveyard (CR 118.3), so nothing follows,
//! and nothing else the cost asks for is done. ("You may exile your hand. If you do" is one
//! they can pay with an empty hand.) What's offered only "if" something is so can't be chosen
//! either when it isn't (CR 608.2d), nor can returning, putting into a library or tapping what
//! isn't there any more.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 casts an Eldrazi Devastator with `card` in the graveyard, whose ability triggers; the
/// card moves to `to` in response, if given, and the ability resolves, P0 saying yes. P1 has a
/// Hill Giant. Returns the game, the card and the Giant.
fn devastator(card: &str, to: Option<Zone>) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let giant = t.battlefield(P1, "Hill Giant");
    let c = t.graveyard(P0, card);
    t.lands(P0, "Wastes", 8);
    let d = t.hand(P0, "Eldrazi Devastator");
    t.cast(P0, d).go();
    t.settle();
    assert_eq!(t.stack_len(), 2, "the spell and the ability");
    if let Some(z) = to {
        t.g.move_object(c, z, MoveCause::Effect, None);
    }
    t.answer_yes(P0, true);
    t.resolve_all();
    (t, c, giant)
}

#[test]
fn a_card_that_left_the_graveyard_cant_be_exiled_from_it() {
    cr!("118.3", "118.12", "603.12");
    for (card, z) in [
        // "... If you do, this card deals 5 damage to each creature."
        ("Kozilek's Return", Zone::Graveyard(P1)),
        // "... When you do, return each nonland permanent you don't control to its owner's hand."
        ("Ugin's Binding", Zone::Hand(P1)),
    ] {
        let (t, c, g) = devastator(card, None);
        assert_eq!((t.zone(c), t.zone(g)), (Zone::Exile, z), "{card}");
        for to in [Zone::Hand(P0), Zone::Library(P0), Zone::Exile] {
            let (t, c, g) = devastator(card, Some(to));
            assert_eq!(t.zone(c), to, "{card}");
            assert!(t.on_battlefield(g), "{card}: nothing was exiled");
        }
    }
}

#[test]
fn no_evidence_is_collected_for_a_card_that_left() {
    cr!("118.3", "118.12", "608.2d");
    // Lamplight Phoenix: "When this creature dies, you may exile it and collect evidence 4. If
    // you do, return this card to the battlefield tapped." P0 has a Hill Giant card (mana
    // value 4) to exile, and says yes.
    for to in [
        None,
        Some(Zone::Hand(P0)),
        Some(Zone::Library(P0)),
        Some(Zone::Exile),
    ] {
        let mut t = TestGame::new(2);
        let phoenix = t.battlefield(P0, "Lamplight Phoenix");
        let giant = t.graveyard(P0, "Hill Giant");
        t.g.destroy(phoenix, None);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if let Some(z) = to {
            let card = t.g.current(phoenix);
            t.g.move_object(card, z, MoveCause::Effect, None);
        }
        t.answer_yes(P0, true);
        t.resolve_all();
        let (card, evidence) = match to {
            None => (Zone::Battlefield, Zone::Exile),
            Some(z) => (z, Zone::Graveyard(P0)),
        };
        assert_eq!(t.zone(t.g.current(phoenix)), card, "{to:?}");
        assert_eq!(t.zone(giant), evidence, "{to:?}: {}", t.dump_log());
    }
}

/// How many yes/no questions P0 was asked.
fn questions(t: &TestGame) -> usize {
    let yes_no = |(p, d): &(PlayerId, Decision)| *p == P0 && matches!(d, Decision::YesNo { .. });
    t.asked().iter().filter(|q| yes_no(q)).count()
}

#[test]
fn a_discarded_card_that_left_the_graveyard_isnt_offered() {
    cr!("118.3", "118.12", "608.2d");
    // Containment Construct: "Whenever you discard a card, you may exile that card from your
    // graveyard. If you do, you may play that card this turn."
    for to in [None, Some(Zone::Hand(P0)), Some(Zone::Library(P0))] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Containment Construct");
        let c = t.hand(P0, "Memnite");
        t.g.discard(P0, c, None);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if let Some(z) = to {
            let card = t.g.current(c);
            t.g.move_object(card, z, MoveCause::Effect, None);
        }
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(questions(&t), usize::from(to.is_none()), "{to:?}");
        assert_eq!(t.zone(c), to.unwrap_or(Zone::Exile));
    }
}

#[test]
fn what_is_offered_only_if_something_is_so_isnt_offered_otherwise() {
    cr!("608.2d");
    // Deathbringer Liege: "Whenever you cast a black spell, you may destroy target creature if
    // it's tapped."
    for tapped in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Deathbringer Liege");
        let giant = t.battlefield(P1, "Hill Giant");
        t.lands(P0, "Swamp", 1);
        let spell = t.hand(P0, "Carnophage");
        t.answer_targets(P0, &[Entity::Object(giant)]);
        t.cast(P0, spell).go();
        t.settle();
        assert_eq!(t.stack_len(), 2, "the spell and the ability");
        if tapped {
            t.g.tap(giant);
        }
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(questions(&t), usize::from(tapped), "tapped: {tapped}");
        assert_eq!(!t.on_battlefield(giant), tapped);
    }
}

/// The top ability on the stack resolves, P0 saying yes to everything, after `id` has moved to
/// `to` in response, if given: P0 is only asked if it's still there.
#[track_caller]
fn asked_while_there(t: &mut TestGame, id: ObjectId, to: Option<Zone>) {
    t.settle();
    if let Some(z) = to {
        let now = t.g.current(id);
        t.g.move_object(now, z, MoveCause::Effect, None);
    }
    let before = questions(t);
    for _ in 0..2 {
        t.answer_yes(P0, true);
    }
    t.resolve();
    assert_eq!(questions(t) > before, to.is_none(), "{to:?}");
}

#[test]
fn what_has_left_isnt_offered_to_be_moved() {
    cr!("608.2d", "118.3", "118.12", "400.7");
    for to in [None, Some(Zone::Exile), Some(Zone::Library(P0))] {
        // Zodiac Dragon: "When this creature is put into your graveyard from the battlefield,
        // you may return it to your hand."
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, "Zodiac Dragon");
        t.g.destroy(c, None);
        asked_while_there(&mut t, c, to);
        assert_eq!(t.zone(c), to.unwrap_or(Zone::Hand(P0)));

        // Necroskitter: "Whenever a creature an opponent controls with a -1/-1 counter on it
        // dies, you may return that card to the battlefield under your control."
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Necroskitter");
        let c = t.battlefield(P1, "Hill Giant");
        t.g.add_counters(Entity::Object(c), "-1/-1", 1, None);
        t.g.destroy(c, None);
        asked_while_there(&mut t, c, to.map(|_| Zone::Hand(P1)));
        assert_eq!(t.on_battlefield(c), to.is_none());

        // Aetherplasm: "Whenever this creature blocks a creature, you may return this creature
        // to its owner's hand. If you do, you may put a creature card from your hand onto the
        // battlefield blocking that creature."
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, "Aetherplasm");
        let giant = t.battlefield(P1, "Hill Giant");
        let wurm = t.hand(P0, "Craw Wurm");
        t.set_step(P1, Step::BeginningOfCombat);
        let attack = vec![(giant, Entity::Player(P0))];
        t.answer(P1, DecisionKind::Attackers, Answer::Attackers(attack));
        let block = vec![(c, giant)];
        t.answer(P0, DecisionKind::Blockers, Answer::Blockers(block));
        t.answer_choose(P0, &[Entity::Object(wurm)]);
        t.advance_to(P1, Step::DeclareBlockers);
        asked_while_there(&mut t, c, to);
        assert_eq!(t.zone(c), to.unwrap_or(Zone::Hand(P0)));
        assert_eq!(t.on_battlefield(wurm), to.is_none());

        // Neera, Wild Mage: "Whenever you cast a spell, you may put it on the bottom of its
        // owner's library. If you do, reveal cards from the top of your library until ..."
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Neera, Wild Mage");
        let nonland = t.library_top(P0, "Memnite");
        t.lands(P0, "Swamp", 1);
        let c = t.hand(P0, "Carnophage");
        t.cast(P0, c).go();
        asked_while_there(&mut t, c, to.map(|_| Zone::Graveyard(P0)));
        assert_eq!(t.zone(nonland) == Zone::Library(P0), to.is_some());
    }
}

#[test]
fn what_is_tapped_isnt_offered_to_be_tapped() {
    cr!("608.2d", "701.26a", "118.3");
    // Gitaxian Anatomist: "When this creature enters, you may tap it. If you do, proliferate."
    for tapped in [false, true] {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, "Hill Giant");
        t.g.add_counters(Entity::Object(c), "+1/+1", 1, None);
        let a = t.enter(P0, "Gitaxian Anatomist");
        t.settle();
        if tapped {
            t.g.tap(a);
        }
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(c)]);
        t.resolve();
        assert_eq!(questions(&t), usize::from(!tapped));
        assert_eq!(t.counters(c, "+1/+1"), if tapped { 1 } else { 2 });
    }
}
