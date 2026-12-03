//! Readings registered or cited by work item register-sweep-3 (Dec 3), pinned on the cards
//! they're about: who shuffles a stolen Darksteel Colossus into its owner's library
//! (`shuffle-instead-shuffled-by-the-owner`), Indominus Rex, Alpha's hexproof counter for a
//! "hexproof from" ability (`enters-with-one-hexproof-counter-for-any-hexproof-ability`),
//! and Círdan the Shipwright's "each player" instruction performed for all its players at
//! once (`processes-of-several-players-one-after-another`).

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_stolen_darksteel_colossus_is_shuffled_into_its_owners_library_by_its_owner() {
    cr!("614.1a", "614.6", "701.24a");
    interp!("shuffle-instead-shuffled-by-the-owner");
    ruling!(
        "Darksteel Colossus",
        "a creature with indestructible can be put into the graveyard for a number of reasons"
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    // Cosi's Trickster: "Whenever an opponent shuffles their library, you may put a +1/+1
    // counter on this creature."
    let trickster = t.battlefield(P0, "Cosi's Trickster");
    let colossus = t.battlefield(P1, "Darksteel Colossus");
    t.library_top(P0, "Island");
    t.library_top(P1, "Island");
    // P0 gains control of P1's Colossus with Control Magic and sacrifices it to Ashnod's
    // Altar.
    t.lands(P0, "Island", 4);
    let magic = t.hand(P0, "Control Magic");
    t.cast(P0, magic).target(colossus).go();
    t.resolve_all();
    t.g.recompute();
    assert_eq!(t.obj_now(colossus).controller, P0);
    let altar = t.battlefield(P0, "Ashnod's Altar");
    t.answer_choose(P0, &[Entity::Object(colossus)]);
    t.answer_yes(P0, true);
    t.activate(P0, altar, 0, &[]).unwrap();
    t.resolve_all();
    // "If Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel
    // Colossus and shuffle it into its owner's library instead."
    assert!(matches!(t.zone(t.g.current(colossus)), Zone::Library(p) if p == P1));
    assert!(!t.in_graveyard(P1, "Darksteel Colossus"));
    // Its owner, P1, shuffled it into their library: P0's Trickster saw an opponent shuffle
    // their library (under the other reading P0 would have shuffled P1's library, which
    // no "shuffles their library" ability sees).
    assert_eq!(
        t.counters(t.g.current(trickster), "+1/+1"),
        1,
        "{}",
        t.dump_log()
    );
}

#[test]
fn cirdan_the_players_who_received_no_votes_put_their_permanents_onto_the_battlefield_at_once() {
    cr!("608.2e", "101.4", "603.6a");
    interp!("processes-of-several-players-one-after-another");
    ruling!(
        "Soul Warden",
        "If this creature enters at the same time as one or more other creatures, its ability will trigger for each of those other creatures."
    );
    // Círdan the Shipwright: "... Each player who received no votes may put a permanent
    // card from their hand onto the battlefield." Its ruling of 2023-06-16 has them do it
    // one at a time in turn order ("Then, if the first player received no votes, they may
    // put a permanent card from their hand onto the battlefield. Then each other player in
    // turn order does the same."); the engine performs the "each player" instruction for
    // all of them at once (CR 608.2e), as the register entry says (the ruling is in
    // docs/RULING_DISCREPANCIES.md, "Not yet investigated").
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.hand(P0, "Grizzly Bears");
    let warden = t.hand(P1, "Soul Warden");
    // Every player votes for P2: P0 and P1 received no votes.
    for p in [P0, P1, P2] {
        t.answer_choose(p, &[Entity::Player(P2)]);
    }
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[Entity::Object(warden)]);
    t.enter(P0, "Círdan the Shipwright");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(t.named_on_battlefield("Soul Warden").len(), 1);
    // Soul Warden ("Whenever another creature enters, you gain 1 life.") entered with the
    // Bears and saw them enter: P1 gained 1 life. One player after the other, P0 (the
    // player whose turn it is) first, it would have entered after them: no life.
    assert_eq!(t.life(P1), 21, "{}", t.dump_log());
}

#[test]
fn indominus_rex_gets_one_hexproof_counter_for_hexproof_from_black_and_hexproof() {
    cr!("702.11e", "122.1b", "614.1c");
    interp!("enters-with-one-hexproof-counter-for-any-hexproof-ability");
    ruling!(
        "Indominus Rex, Alpha",
        "will give it only one of each kind of counter, even if you discard more than one creature card with the relevant ability"
    );
    // Indominus Rex, Alpha: "As Indominus Rex enters, discard any number of creature cards.
    // It enters with a flying counter on it if a card discarded this way has flying. The
    // same is true for ... hexproof ... When Indominus Rex enters, draw a card for each
    // counter on it." Knight of Grace has first strike and hexproof from black; Gladecover
    // Scout has hexproof.
    for both in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let mut discard = vec![Entity::Object(t.hand(P0, "Knight of Grace"))];
        if both {
            discard.push(Entity::Object(t.hand(P0, "Gladecover Scout")));
        }
        t.answer_choose(P0, &discard);
        let hand = t.hand_size(P0) - discard.len();
        let rex = t.enter(P0, "Indominus Rex, Alpha");
        t.resolve_all();
        let rex = t.g.current(rex);
        // A first strike counter and one hexproof counter (none of a variant kind): two
        // cards drawn. (Under Kathril, Aspect Warper's ruling read by analogy, a "hexproof
        // from black" counter, and with the Scout a hexproof counter too.)
        let counters = &t.obj_now(rex).counters;
        assert_eq!(counters.get("first strike").copied().unwrap_or(0), 1);
        assert_eq!(counters.get("hexproof").copied().unwrap_or(0), 1);
        assert_eq!(counters.values().sum::<u32>(), 2, "{counters:?}");
        assert_eq!(t.hand_size(P0), hand + 2);
    }
}
