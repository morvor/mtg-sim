//! CR 608.2i: "for each card discarded this way" looks back at what the ability did and does
//! nothing to those cards, so they needn't still be where they went. Here a card discarded by
//! the first instruction is returned to the hand by dredge (CR 702.52a) in the draw between the
//! discard and the count, or a card exiled or discarded leaves while a reflexive ability that
//! asks about it is on the stack. (A revealed one that leaves the hand: Invasion of Tarkir, in
//! `r603_012_that_many_of_a_reflexive_trigger.rs`.)

use crate::r703_common::supported;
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
fn what_was_done_this_way_is_known_though_the_cards_leave_before_the_reflexive_ability_resolves() {
    cr!("608.2i", "603.12");
    supported("Specter of Mortality");
    supported("Ill-Timed Explosion");
    for responds in [false, true] {
        // "When this creature enters, you may exile one or more creature cards from your
        // graveyard. When you do, each other creature gets -X/-X until end of turn, where X is
        // the number of cards exiled this way." P1 returns one of the two with Pull from
        // Eternity: "Put target face-up exiled card into its owner's graveyard."
        let mut t = TestGame::new(2);
        let ancients = t.battlefield(P1, "Indomitable Ancients");
        let cards = ["Grizzly Bears", "Hill Giant"].map(|n| t.graveyard(P0, n));
        t.lands(P1, "Plains", 1);
        let pull = t.hand(P1, "Pull from Eternity");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &cards.map(Entity::Object));
        t.enter(P0, "Specter of Mortality");
        t.resolve();
        assert_eq!(t.stack_len(), 1);
        if responds {
            let bears = Entity::Object(t.g.current(cards[0]));
            t.cast(P1, pull).target(bears).go();
        }
        t.resolve_all();
        assert_eq!(t.in_graveyard(P0, "Grizzly Bears"), responds);
        assert_eq!(t.pt(ancients), (0, 8), "{responds}");

        // "Draw two cards. Then you may discard two cards. When you do, Ill-Timed Explosion deals
        // X damage to each creature, where X is the greatest mana value among cards discarded
        // this way." P1 exiles the graveyard with Tormod's Crypt. Golgari Grave-Troll's is 5.
        let mut t = TestGame::new(2);
        let ancients = t.battlefield(P1, "Indomitable Ancients");
        let crypt = t.battlefield(P1, "Tormod's Crypt");
        t.lands(P0, "Volcanic Island", 4);
        let explosion = t.hand(P0, "Ill-Timed Explosion");
        let cards = ["Golgari Grave-Troll", "Shock"].map(|n| Entity::Object(t.hand(P0, n)));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &cards);
        t.cast(P0, explosion).go();
        t.resolve();
        assert_eq!(t.stack_len(), 1);
        if responds {
            t.activate(P1, crypt, 0, &[Entity::Player(P0)]).unwrap();
        }
        t.resolve_all();
        assert_eq!(t.in_graveyard(P0, "Golgari Grave-Troll"), !responds);
        assert_eq!(t.obj_now(ancients).damage, 5, "{responds}");
    }
}
