//! CR 608.2i: "for each card discarded this way" looks back at what the ability did and does
//! nothing to those cards, so they needn't still be where they went. Here a card discarded by
//! the first instruction is returned to the hand by dredge (CR 702.52a) in the draw between the
//! discard and the count, or an exiled one leaves exile while a reflexive ability that counts it
//! is on the stack. (A revealed one that leaves the hand: Invasion of Tarkir, in
//! `r603_012_that_many_of_a_reflexive_trigger.rs`.)

use crate::r506_common::custom_card;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 will discard `dredger` (and `other`), and return it with dredge at the first draw if
/// `dredge`; no other draw is replaced.
fn will_discard(t: &mut TestGame, dredger: &str, other: Option<&str>, dredge: bool) {
    let cards: Vec<_> = [Some(dredger), other].into_iter().flatten().collect();
    let cards: Vec<_> = cards
        .iter()
        .map(|n| Entity::Object(t.hand(P0, n)))
        .collect();
    t.answer_choose(P0, &cards);
    t.answer_yes(P0, dredge);
    for _ in 0..4 {
        t.answer_yes(P0, false);
    }
}

fn tokens(t: &TestGame) -> Vec<ObjectId> {
    let tokens = t.g.permanents().filter(|o| o.is_token());
    tokens.map(|o| o.id).collect()
}

#[test]
fn a_card_discarded_this_way_counts_though_it_was_dredged_back() {
    cr!("608.2i", "702.52a");
    for dredge in [false, true] {
        // "When this creature enters, discard two cards, then draw two cards. For each nonland
        // card discarded this way, create a 1/1 red Elemental creature token."
        let mut t = TestGame::new(2);
        will_discard(&mut t, "Golgari Grave-Troll", Some("Mountain"), dredge);
        t.enter(P0, "Seasoned Pyromancer");
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Golgari Grave-Troll"), dredge);
        assert_eq!(tokens(&t).len(), 1, "{dredge}\n{}", t.dump_log());

        // "Discard your hand, then draw four cards. For each card discarded this way,
        // creatures you control get +1/+0 until end of turn."
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Mountain", 5);
        let charge = t.hand(P0, "Pyretic Charge");
        will_discard(&mut t, "Golgari Grave-Troll", Some("Mountain"), dredge);
        t.cast(P0, charge).go();
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Golgari Grave-Troll"), dredge);
        assert_eq!(t.pt(bears), (4, 2), "{dredge}");
    }
}

#[test]
fn a_creature_card_was_discarded_this_way_though_it_was_dredged_back() {
    cr!("608.2i", "702.52a");
    ruling!(
        "Mog, Moogle Warrior",
        "As long as at least one creature card was discarded this way, you'll create a Moogle token, and as long as at least one noncreature card was discarded this way, you'll put a +1/+1 counter on each Moogle you control."
    );
    // "... each player may discard a card. Each player who discarded a card this way draws a
    // card. If a creature card was discarded this way, you create a 1/2 white Moogle creature
    // token with lifelink. Then if a noncreature card was discarded this way, put a +1/+1
    // counter on each Moogle you control."
    for (dredge, p1_discards) in [(false, false), (true, false), (true, true)] {
        let mut t = TestGame::new(2);
        let mog = t.battlefield(P0, "Mog, Moogle Warrior");
        t.set_step(P0, Step::PostcombatMain);
        t.answer_yes(P0, true);
        t.answer_yes(P1, p1_discards);
        let shock = t.hand(P1, "Shock");
        t.answer_choose(P1, &[Entity::Object(shock)]);
        will_discard(&mut t, "Golgari Thug", None, dredge);
        t.advance_to(P0, Step::End);
        t.settle();
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Golgari Thug"), dredge);
        assert_eq!(t.in_graveyard(P1, "Shock"), p1_discards);
        let made = tokens(&t);
        assert_eq!(made.len(), 1, "{dredge} {p1_discards}\n{}", t.dump_log());
        let counters = u32::from(p1_discards);
        for moogle in [mog, made[0]] {
            assert_eq!(t.counters(moogle, "+1/+1"), counters, "{dredge}");
        }
    }
}

#[test]
fn a_card_exiled_this_way_counts_though_it_has_left_exile() {
    cr!("608.2i", "603.12");
    // (No card in the pool counts these after a player has had priority, hence a custom one with
    // compiled text.) P1 returns one of the two cards with Pull from Eternity: "Put target
    // face-up exiled card into its owner's graveyard."
    let text = "When this creature enters, you may exile any number of cards from your graveyard. When you do, create a 1/1 white Soldier creature token for each card exiled this way.";
    for returned in [false, true] {
        let mut t = TestGame::new(2);
        let cards = ["Shock", "Forest"].map(|n| t.graveyard(P0, n));
        t.lands(P1, "Plains", 1);
        let pull = t.hand(P1, "Pull from Eternity");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &cards.map(Entity::Object));
        let undertaker = custom_card("Undertaker", "Creature — Human", Some((1, 1)), text);
        let id = t.custom(P0, undertaker, Zone::Graveyard(P0));
        t.g.move_object(id, Zone::Battlefield, MoveCause::Effect, Some(P0));
        t.resolve();
        assert_eq!(t.stack_len(), 1);
        if returned {
            let shock = Entity::Object(t.g.current(cards[0]));
            t.cast(P1, pull).target(shock).go();
        }
        t.resolve_all();
        assert_eq!(t.in_graveyard(P0, "Shock"), returned);
        assert_eq!(tokens(&t).len(), 2, "{returned}\n{}", t.dump_log());
    }
}
