//! Readings registered or cited by work item register-sweep-3 (Dec 3), pinned on the cards
//! they're about: who shuffles a stolen Darksteel Colossus into its owner's library
//! (`shuffle-instead-shuffled-by-the-owner`), and Círdan the Shipwright's "each player"
//! instruction performed for all its players at once
//! (`processes-of-several-players-one-after-another`). And, from the item's review, what
//! causes a replacement effect's modified event for "Whenever a spell or ability causes
//! ..." (`modified-event-caused-only-by-a-resolving-spell-or-ability`).

use mtg_engine::events::{Event, MoveCause};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The shuffles since event `from`: whose library, and who shuffled it.
fn shuffles(t: &TestGame, from: usize) -> Vec<(PlayerId, PlayerId)> {
    t.g.turn_events[from..]
        .iter()
        .filter_map(|e| match e {
            Event::Shuffled { player } => Some((*player, *player)),
            Event::ShuffledByAnother { library, by } => Some((*library, *by)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_stolen_darksteel_colossus_is_shuffled_into_its_owners_library_by_its_controller() {
    cr!("109.5", "614.1a", "614.6", "701.20b", "701.24a");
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
    let from = t.g.turn_events.len();
    t.activate(P0, altar, 0, &[]).unwrap();
    t.resolve_all();
    // "If Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel
    // Colossus and shuffle it into its owner's library instead."
    assert!(matches!(t.zone(t.g.current(colossus)), Zone::Library(p) if p == P1));
    assert!(!t.in_graveyard(P1, "Darksteel Colossus"));
    // The ability's "you", P0, shuffled P1's library: no opponent of P0 shuffled their
    // library.
    assert_eq!(shuffles(&t, from), vec![(P1, P0)]);
    assert_eq!(
        t.counters(t.g.current(trickster), "+1/+1"),
        0,
        "{}",
        t.dump_log()
    );
}

#[test]
fn a_darksteel_colossus_its_owner_controls_or_in_their_hand_is_shuffled_in_by_them() {
    cr!("108.4a", "109.5", "614.6");
    interp!("shuffle-instead-shuffled-by-the-owner");
    ruling!(
        "Cosi's Trickster",
        "triggers when an opponent shuffles their library because that player was instructed to do so"
    );
    for in_hand in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let trickster = t.battlefield(P0, "Cosi's Trickster");
        t.library_top(P1, "Island");
        let from = t.g.turn_events.len();
        if in_hand {
            // A card in a hand has no controller: "you" is its owner. P0's Mind Rot makes P1
            // discard it.
            let c = t.hand(P1, "Darksteel Colossus");
            t.g.discard(P1, c, None);
        } else {
            let c = t.battlefield(P1, "Darksteel Colossus");
            t.g.sacrifice(c, P1);
        }
        t.answer_yes(P0, true);
        t.settle();
        t.resolve_all();
        assert_eq!(shuffles(&t, from), vec![(P1, P1)], "in hand: {in_hand}");
        assert_eq!(t.counters(t.g.current(trickster), "+1/+1"), 1);
    }
}

#[test]
fn a_nexus_of_fate_another_player_controls_is_shuffled_in_by_that_player() {
    cr!("109.5", "614.6", "701.6a");
    interp!("shuffle-instead-shuffled-by-the-owner");
    ruling!(
        "Nexus of Fate",
        "applies if it would be put into a graveyard in any way"
    );
    // P0 gains control of P1's Nexus of Fate on the stack with Commandeer; it's countered.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.library_top(P1, "Island");
    t.lands(P1, "Island", 7);
    t.lands(P0, "Island", 9);
    let nexus = t.hand(P1, "Nexus of Fate");
    let spell = t.cast(P1, nexus).go();
    let commandeer = t.hand(P0, "Commandeer");
    t.cast(P0, commandeer).target(spell).go();
    t.resolve();
    t.g.recompute();
    assert_eq!(t.g.obj(spell).controller, P0);
    let from = t.g.turn_events.len();
    let counter = t.hand(P0, "Counterspell");
    t.cast(P0, counter).target(spell).go();
    t.resolve();
    assert!(matches!(t.zone(t.g.current(spell)), Zone::Library(p) if p == P1));
    assert_eq!(shuffles(&t, from), vec![(P1, P0)]);
}

#[test]
fn dont_blink_has_the_owners_shuffle_their_creatures_in() {
    cr!("109.5", "614.6", "701.24a");
    interp!("shuffle-instead-shuffled-by-the-owner");
    // "Until end of turn, if one or more creatures would enter from exile or after being
    // cast from exile, their owners shuffle them into their libraries instead."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.library_top(P1, "Island");
    let bears = t.exile(P1, "Grizzly Bears");
    t.lands(P0, "Island", 2);
    let blink = t.hand(P0, "Don't Blink");
    t.cast(P0, blink).go();
    t.resolve();
    let from = t.g.turn_events.len();
    t.g.move_object(bears, Zone::Battlefield, MoveCause::Effect, None);
    t.settle();
    assert!(matches!(t.zone(t.g.current(bears)), Zone::Library(p) if p == P1));
    assert_eq!(shuffles(&t, from), vec![(P1, P1)]);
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
fn a_replacement_effects_modified_event_is_caused_by_a_spell_or_ability_only_if_one_is_resolving() {
    cr!("603.2", "614.1a", "614.6", "704.5f", "704.5a");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    ruling!(
        "Darksteel Colossus",
        "The most likely reasons are if it's sacrificed or if its toughness is 0 or less."
    );
    ruling!(
        "Cosi's Trickster",
        "that player was instructed to do so by a spell or ability that specifically contains the word “shuffle” in its text"
    );
    ruling!(
        "Hero of Bretagard",
        "permanents exiled from the battlefield cause it to trigger if you controlled the spell or ability that exiled them"
    );
    // Psychogenic Probe: "Whenever a spell or ability causes a player to shuffle their
    // library, this artifact deals 2 damage to that player." Widespread Panic: "Whenever a
    // spell or ability causes its controller to shuffle their library, that player puts a
    // card from their hand on top of their library." Darksteel Colossus: "If Darksteel
    // Colossus would be put into a graveyard from anywhere, reveal Darksteel Colossus and
    // shuffle it into its owner's library instead."
    //
    // Sacrificed to pay Ashnod's Altar's cost, or put into a graveyard with toughness 0 (a
    // state-based action, CR 704.5f): no spell or ability is resolving, and the
    // Colossus's own ability isn't counted as causing the shuffle.
    for sacrificed in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, "Psychogenic Probe");
        t.battlefield(P1, "Cosi's Trickster");
        t.battlefield(P0, "Widespread Panic");
        t.hand(P0, "Forest");
        let colossus = t.battlefield(P0, "Darksteel Colossus");
        t.answer_yes(P1, true);
        if sacrificed {
            let altar = t.battlefield(P0, "Ashnod's Altar");
            t.answer_choose(P0, &[Entity::Object(colossus)]);
            t.activate(P0, altar, 0, &[]).unwrap();
        } else {
            t.g.add_counters(Entity::Object(colossus), "-1/-1", 11, None);
        }
        t.settle();
        t.resolve_all();
        assert!(matches!(t.zone(t.g.current(colossus)), Zone::Library(p) if p == P0));
        // P0 shuffled, instructed by the Colossus's text: P1's Cosi's Trickster triggered.
        let trickster = t.named_on_battlefield("Cosi's Trickster")[0];
        assert_eq!(t.counters(trickster, "+1/+1"), 1, "{}", t.dump_log());
        // No spell or ability caused it: no damage, and P0 keeps the Forest. (Counting the
        // Altar's cost, Probe would deal 2 damage after the sacrifice; counting the
        // Colossus's ability, after both, and Panic would have P0 put the Forest back.)
        assert_eq!(t.life(P0), 20, "{}", t.dump_log());
        assert_eq!(t.hand_size(P0), 1);
    }
    // Milled by Glimpse the Unthinkable ("Target player mills ten cards."): the shuffle is
    // the resolving Glimpse's doing, so Probe deals 2 damage to P1, and Widespread Panic
    // triggers only when P1 cast Glimpse itself. (Counting the Colossus's ability, its
    // owner's as it's in P1's library, Panic would trigger for P0's Glimpse too.)
    for caster in [P0, P1] {
        let mut t = TestGame::new(2);
        t.set_step(caster, Step::PrecombatMain);
        t.battlefield(P0, "Psychogenic Probe");
        t.battlefield(P0, "Widespread Panic");
        t.hand(P1, "Forest");
        t.library_top(P1, "Darksteel Colossus");
        t.lands(caster, "Island", 1);
        t.lands(caster, "Swamp", 1);
        let glimpse = t.hand(caster, "Glimpse the Unthinkable");
        t.cast(caster, glimpse).target(P1).go();
        t.resolve_all();
        assert!(!t.in_graveyard(P1, "Darksteel Colossus"));
        assert_eq!(t.life(P1), 18, "{}", t.dump_log());
        assert_eq!(t.hand_size(P1), if caster == P1 { 0 } else { 1 });
    }
    // Lich's Mirror: "If you would lose the game, instead shuffle your hand, your
    // graveyard, and all permanents you own into your library, then draw seven cards and
    // your life total becomes 20." Replacing a loss for 0 life (a state-based action, CR
    // 704.5a): no spell or ability caused the shuffle (counting the Mirror's ability, 18).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lich's Mirror");
    t.battlefield(P1, "Psychogenic Probe");
    t.g.players[0].life = 0;
    t.settle();
    t.resolve_all();
    assert!(!t.has_lost(P0));
    assert_eq!(t.hand_size(P0), 7);
    assert_eq!(t.life(P0), 20, "{}", t.dump_log());
    // Kalitas, Traitor of Ghet: "If a nontoken creature an opponent controls would die,
    // instead exile that card and create a 2/2 black Zombie creature token." Hero of
    // Bretagard: "Whenever one or more cards are put into exile from your hand or a spell
    // or ability you control exiles one or more permanents from the battlefield, put that
    // many +1/+1 counters on this creature." P1's Grizzly Bears destroyed by P0's Murder
    // are exiled by Murder (Hero gets a counter); dying with toughness 0, by no spell or
    // ability (no counter; counting Kalitas's ability, one).
    for murdered in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        let hero = t.battlefield(P0, "Hero of Bretagard");
        let bears = t.battlefield(P1, "Grizzly Bears");
        if murdered {
            t.lands(P0, "Swamp", 3);
            let murder = t.hand(P0, "Murder");
            t.cast(P0, murder).target(bears).go();
        } else {
            t.g.add_counters(Entity::Object(bears), "-1/-1", 2, None);
        }
        t.settle();
        t.resolve_all();
        assert!(t.in_exile("Grizzly Bears"), "{}", t.dump_log());
        let counters = if murdered { 1 } else { 0 };
        assert_eq!(t.counters(hero, "+1/+1"), counters, "{}", t.dump_log());
    }
}
