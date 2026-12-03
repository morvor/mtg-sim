//! Readings registered or cited by work item register-sweep-3 (Dec 3), pinned on the cards
//! they're about: who shuffles a stolen Darksteel Colossus into its owner's library
//! (`shuffle-instead-shuffled-by-the-owner`), and Círdan the Shipwright's "each player"
//! instruction performed for all its players at once
//! (`processes-of-several-players-one-after-another`).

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
