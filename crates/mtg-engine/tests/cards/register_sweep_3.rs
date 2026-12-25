//! Readings registered or cited by work item register-sweep-3 (Dec 3), pinned on the cards
//! they're about: who shuffles a stolen Darksteel Colossus into its owner's library
//! (`shuffle-instead-shuffled-by-the-owner`), and Círdan the Shipwright's "each player"
//! instruction performed for all its players at once
//! (`processes-of-several-players-one-after-another`). And, from the item's review, what
//! causes a replacement effect's modified event for "Whenever a spell or ability causes
//! ..." (`modified-event-caused-only-by-a-resolving-spell-or-ability`), and what exiles a
//! permanent a replacement effect exiles instead
//! (`exiled-by-the-ability-whose-replacement-effect-exiles`); both follow the user's answers
//! of Dec 24.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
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
            // A card in a hand has no controller: "you" is its owner. P1 discards it.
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
    // P0 gains control of P1's Nexus of Fate on the stack with Commandeer; it's countered, or
    // it resolves (and P0 takes the extra turn).
    for countered in [true, false] {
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
        if countered {
            let counter = t.hand(P0, "Counterspell");
            t.cast(P0, counter).target(spell).go();
        }
        t.resolve();
        assert!(matches!(t.zone(t.g.current(spell)), Zone::Library(p) if p == P1));
        assert_eq!(shuffles(&t, from), vec![(P1, P0)], "countered: {countered}");
        assert_eq!(t.g.extra_turns.contains(&P0), !countered);
    }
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

    // Also a spell another player controls: P0 casts P1's Grizzly Bears from exile (Hostage
    // Taker: "You may cast that card for as long as it remains exiled, and mana of any type
    // can be spent to cast that spell.").
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.library_top(P1, "Island");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.enter(P0, "Hostage Taker");
    t.settle();
    t.resolve_all();
    t.lands(P0, "Island", 4);
    let blink = t.hand(P0, "Don't Blink");
    t.cast(P0, blink).go();
    t.resolve();
    let from = t.g.turn_events.len();
    let bears = t.g.current(bears);
    let spell = t.cast(P0, bears).go();
    assert_eq!(t.g.obj(spell).controller, P0);
    t.resolve();
    assert!(matches!(t.zone(t.g.current(spell)), Zone::Library(p) if p == P1));
    assert_eq!(shuffles(&t, from), vec![(P1, P1)]);
}

#[test]
fn creatures_that_would_enter_together_are_shuffled_in_by_each_owner_in_one_shuffle() {
    cr!("614.6", "701.24a", "701.24c", "903.9b");
    interp!("shuffle-instead-shuffled-by-the-owner");
    // Don't Blink's effect: "if one or more creatures would enter from exile ..., their owners
    // shuffle them into their libraries instead." Eerie Interlude: "Exile any number of target
    // creatures you control. Return those cards to the battlefield under their owner's control
    // at the beginning of the next end step." Three are P0's, and one is P1's (Control Magic).
    // One of P0's may be a commander put into the command zone instead: P0's library is
    // shuffled once whether it's the first or the last of them.
    for commander in [None, Some(0), Some(3)] {
        let mut t = TestGame::with_config(2, GameConfig::commander_game());
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        let control = t.battlefield(P0, "Control Magic");
        t.g.attach(control, Entity::Object(giant));
        let ogre = t.battlefield(P0, "Gray Ogre");
        let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
        t.g.recompute();
        let mut creatures = vec![bears, giant, ogre];
        creatures.insert(commander.unwrap_or(3), isamaru);
        if commander.is_some() {
            t.g.objects[isamaru.0 as usize].is_commander = true;
            t.g.players[P0.idx()]
                .commander_names
                .push("Isamaru, Hound of Konda".into());
            // It stays in exile, and goes to the command zone rather than the library.
            t.answer_yes(P0, false);
            t.answer_yes(P0, true);
        }
        t.lands(P0, "Plains", 3);
        t.lands(P0, "Island", 2);
        let interlude = t.hand(P0, "Eerie Interlude");
        let targets: Vec<Entity> = creatures.iter().map(|c| Entity::Object(*c)).collect();
        t.cast(P0, interlude).targets(&targets).go();
        t.resolve();
        let blink = t.hand(P0, "Don't Blink");
        t.cast(P0, blink).go();
        t.resolve();
        assert_eq!(t.zone(t.g.current(isamaru)), Zone::Exile);
        let from = t.g.turn_events.len();
        t.advance_to(P0, Step::End);
        t.resolve_all();
        for (card, owner) in [(bears, P0), (giant, P1), (ogre, P0)] {
            assert_eq!(t.zone(t.g.current(card)), Zone::Library(owner));
        }
        let its_zone = t.zone(t.g.current(isamaru));
        match commander {
            Some(_) => assert_eq!(its_zone, Zone::Command),
            None => assert_eq!(its_zone, Zone::Library(P0)),
        }
        let mut shuffled = shuffles(&t, from);
        shuffled.sort();
        assert_eq!(shuffled, vec![(P0, P0), (P1, P1)], "{commander:?}");
    }
}

#[test]
fn a_merged_permanent_is_shuffled_in_once_by_the_effects_controller() {
    cr!("109.5", "701.24a", "731.3", "731.3d");
    interp!("shuffle-instead-shuffled-by-the-owner");
    // P1's Gemrazer mutated under or over their Darksteel Colossus: the merged permanent has
    // the Colossus's ability, and both cards are shuffled into P1's library, in one
    // shuffle, by the player who controls it as it's sacrificed.
    for (stolen, on_top) in [(false, 0), (false, 1), (true, 0), (true, 1)] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        t.library_top(P1, "Island");
        let colossus = t.battlefield(P1, "Darksteel Colossus");
        t.lands(P1, "Forest", 3);
        let gemrazer = t.hand(P1, "Gemrazer");
        t.cast(P1, gemrazer)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(colossus)
            .go();
        t.answer(P1, DecisionKind::Option, Answer::Index(on_top));
        t.resolve();
        t.resolve_all();
        let who = if stolen {
            t.set_step(P0, Step::PrecombatMain);
            t.lands(P0, "Island", 4);
            let magic = t.hand(P0, "Control Magic");
            t.cast(P0, magic).target(colossus).go();
            t.resolve_all();
            P0
        } else {
            P1
        };
        t.g.recompute();
        assert_eq!(t.obj_now(colossus).controller, who);
        let library = t.library_size(P1);
        let from = t.g.turn_events.len();
        t.g.sacrifice(colossus, who);
        t.settle();
        assert_eq!(t.library_size(P1), library + 2);
        assert_eq!(t.graveyard_size(P1), 0);
        assert_eq!(
            shuffles(&t, from),
            vec![(P1, who)],
            "stolen: {stolen}, on top: {on_top}"
        );
    }
}

#[test]
fn a_commander_put_into_the_command_zone_instead_still_has_its_library_shuffled() {
    cr!("701.24c", "903.9b");
    interp!("shuffle-instead-shuffled-by-the-owner");
    // P0's commander Progenitus is sacrificed: "reveal Progenitus and shuffle it into its
    // owner's library instead". P0 may put it into the command zone instead of into their
    // library; the library it would have been shuffled into is shuffled all the same.
    for to_command in [false, true] {
        let mut t = TestGame::with_config(2, GameConfig::commander_game());
        t.set_step(P0, Step::PrecombatMain);
        let progenitus = t.battlefield(P0, "Progenitus");
        t.g.objects[progenitus.0 as usize].is_commander = true;
        t.g.players[P0.idx()]
            .commander_names
            .push("Progenitus".into());
        t.g.recompute();
        let from = t.g.turn_events.len();
        t.answer_yes(P0, to_command);
        t.g.sacrifice(progenitus, P0);
        t.settle();
        let zone = t.zone(t.g.current(progenitus));
        assert_eq!(zone == Zone::Command, to_command, "{zone:?}");
        assert!(to_command || zone == Zone::Library(P0), "{zone:?}");
        assert_eq!(shuffles(&t, from), vec![(P0, P0)], "{to_command}");
    }
}

#[test]
fn a_nexus_of_fate_exiled_by_flashback_still_has_its_library_shuffled() {
    cr!("616.1f", "701.24c", "702.34a");
    // P0's Nexus of Fate has flashback (Snapcaster Mage). As it finishes resolving, P0 chooses
    // between its own effect and flashback's ("exile this card instead of putting it anywhere
    // else any time it would leave the stack"). It's exiled either way. With its own effect
    // first, the library it would have been shuffled into is shuffled all the same (as Black
    // Sun's Zenith's in the example of CR 701.24c); with flashback's, it isn't.
    let mut own_effect_first = Vec::new();
    for pick in [0, 1] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let nexus = t.graveyard(P0, "Nexus of Fate");
        t.answer_targets(P0, &[Entity::Object(nexus)]);
        t.enter(P0, "Snapcaster Mage");
        t.settle();
        t.resolve();
        t.lands(P0, "Island", 7);
        t.cast(P0, nexus)
            .method(CastMethod::Keyword(KeywordKind::Flashback))
            .go();
        t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
        let (from, asked) = (t.g.turn_events.len(), t.asked().len());
        t.resolve();
        let options: Vec<Vec<String>> = t.asked()[asked..]
            .iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseReplacement { options } => Some(options.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(options.len(), 1, "{options:?}");
        let own = options[0][pick].contains("shuffle");
        assert_eq!(t.zone(t.g.current(nexus)), Zone::Exile);
        let shuffled = if own { vec![(P0, P0)] } else { vec![] };
        assert_eq!(shuffles(&t, from), shuffled, "{:?}", options[0][pick]);
        own_effect_first.push(own);
    }
    own_effect_first.sort();
    assert_eq!(own_effect_first, vec![false, true]);
}

#[test]
fn cirdan_the_players_who_received_no_votes_put_their_permanents_onto_the_battlefield_at_once() {
    cr!("608.2e", "101.4", "603.6a");
    interp!("each-player-instructions-at-once-against-a-cards-ruling");
    ruling!(
        "Soul Warden",
        "If this creature enters at the same time as one or more other creatures, its ability will trigger for each of those other creatures."
    );
    // Círdan the Shipwright: "... Each player who received no votes may put a permanent
    // card from their hand onto the battlefield." Its ruling of 2023-06-16 has them do it
    // one at a time in turn order ("Then, if the first player received no votes, they may
    // put a permanent card from their hand onto the battlefield. Then each other player in
    // turn order does the same."); the engine performs the "each player" instruction for
    // all of them at once (CR 608.2e; decided by the user, Dec 23; the ruling is in
    // docs/RULING_DISCREPANCIES.md).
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
fn a_cost_causes_what_paying_it_does_and_a_state_based_action_has_no_cause() {
    cr!("118.1", "603.2", "614.1a", "614.6", "704.5f", "704.5a");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    ruling!(
        "Darksteel Colossus",
        "The most likely reasons are if it's sacrificed or if its toughness is 0 or less."
    );
    ruling!(
        "Cosi's Trickster",
        "that player was instructed to do so by a spell or ability that specifically contains the word “shuffle” in its text"
    );
    // Psychogenic Probe: "Whenever a spell or ability causes a player to shuffle their
    // library, this artifact deals 2 damage to that player." Widespread Panic: "Whenever a
    // spell or ability causes its controller to shuffle their library, that player puts a
    // card from their hand on top of their library." Darksteel Colossus: "If Darksteel
    // Colossus would be put into a graveyard from anywhere, reveal Darksteel Colossus and
    // shuffle it into its owner's library instead."
    //
    // Sacrificed to pay the cost of a mana ability (Ashnod's Altar), an ability that uses
    // the stack (Viscera Seer) or a spell (Altar's Reap): that spell or ability causes the
    // shuffle. Put into a graveyard with toughness 0 (a state-based action, CR 704.5f):
    // nothing does, the Colossus's own ability included.
    for payment in ["Ashnod's Altar", "Viscera Seer", "Altar's Reap", ""] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, "Psychogenic Probe");
        t.battlefield(P1, "Cosi's Trickster");
        t.battlefield(P0, "Widespread Panic");
        let forest = t.hand(P0, "Forest");
        let colossus = t.battlefield(P0, "Darksteel Colossus");
        t.answer_yes(P1, true);
        t.answer_choose(P0, &[Entity::Object(colossus)]);
        match payment {
            "Ashnod's Altar" | "Viscera Seer" => {
                let outlet = t.battlefield(P0, payment);
                t.activate(P0, outlet, 0, &[]).unwrap();
            }
            "Altar's Reap" => {
                t.lands(P0, "Swamp", 2);
                let reap = t.hand(P0, payment);
                t.cast(P0, reap).go();
            }
            _ => {
                t.g.add_counters(Entity::Object(colossus), "-1/-1", 11, None);
            }
        }
        t.settle();
        assert!(matches!(t.zone(t.g.current(colossus)), Zone::Library(p) if p == P0));
        // The triggers resolve above what was paid for: Cosi's Trickster's in every case.
        for _ in 0..if payment.is_empty() { 1 } else { 3 } {
            t.resolve();
        }
        let trickster = t.named_on_battlefield("Cosi's Trickster")[0];
        assert_eq!(t.counters(trickster, "+1/+1"), 1, "{}", t.dump_log());
        let caused = !payment.is_empty();
        assert_eq!(t.life(P0), if caused { 18 } else { 20 }, "{payment}");
        let put_back = matches!(t.zone(t.g.current(forest)), Zone::Library(p) if p == P0);
        assert_eq!(put_back, caused, "{payment}: {}", t.dump_log());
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
}

#[test]
fn a_mana_ability_activated_as_a_spell_resolves_causes_what_paying_its_cost_does() {
    cr!("109.4a", "118.1", "605.3b", "608.2g");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    // P1's Mana Leak ("Counter target spell unless its controller pays {3}.") resolves, and
    // P0 pays with two Forests and Ashnod's Altar, sacrificing Darksteel Colossus: the
    // Altar's ability, which P0 controls, has P0 shuffle, so P0's Widespread Panic
    // ("causes its controller to shuffle") triggers. Mana Leak is P1's.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Widespread Panic");
    let kept = t.hand(P0, "Swamp");
    let colossus = t.battlefield(P0, "Darksteel Colossus");
    t.battlefield(P0, "Ashnod's Altar");
    t.lands(P0, "Forest", 3);
    let elves = t.hand(P0, "Llanowar Elves");
    t.cast(P0, elves).go();
    t.lands(P1, "Island", 2);
    let leak = t.hand(P1, "Mana Leak");
    let elves_now = t.g.current(elves);
    t.cast(P1, leak).target(elves_now).go();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(colossus)]);
    t.resolve();
    t.settle();
    assert!(matches!(t.zone(t.g.current(colossus)), Zone::Library(p) if p == P0));
    t.resolve();
    assert!(
        matches!(t.zone(t.g.current(kept)), Zone::Library(p) if p == P0),
        "{}",
        t.dump_log()
    );
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Llanowar Elves").len(), 1);
}

#[test]
fn a_mana_ability_causes_the_life_it_gives() {
    cr!("109.4a", "605.3b", "614.1a");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    ruling!(
        "Pristine Talisman",
        "Its ability doesn't use the stack and can't be responded to."
    );
    // Rain of Gore: "If a spell or ability would cause its controller to gain life, that player
    // loses that much life instead." Pristine Talisman: "{T}: Add {C}. You gain 1 life."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, "Rain of Gore");
    let talisman = t.battlefield(P0, "Pristine Talisman");
    t.activate(P0, talisman, 0, &[]).unwrap();
    assert_eq!(t.life(P0), 19, "{}", t.dump_log());
}

#[test]
fn sacred_ground_sees_a_land_an_opponent_sacrifices_as_a_cost() {
    cr!("118.1", "602.2b", "603.2");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    // Sacred Ground: "Whenever a spell or ability an opponent controls causes a land to be put
    // into your graveyard from the battlefield, return that card to the battlefield." P0's
    // Mountain, sacrificed to Zuran Orb ("Sacrifice a land: You gain 2 life."): by P1, who
    // controls the Mountain, it's returned; to P0's own Orb, it isn't.
    for sacrificer in [P1, P0] {
        let mut t = TestGame::new(2);
        t.set_step(sacrificer, Step::PrecombatMain);
        t.battlefield(P0, "Sacred Ground");
        let mountain = t.battlefield(P0, "Mountain");
        if sacrificer == P1 {
            t.lands(P1, "Island", 5);
            let annex = t.hand(P1, "Annex");
            t.cast(P1, annex).target(mountain).go();
            t.resolve_all();
            assert_eq!(t.obj_now(mountain).controller, P1);
        }
        let orb = t.battlefield(sacrificer, "Zuran Orb");
        t.answer_choose(sacrificer, &[Entity::Object(mountain)]);
        t.activate(sacrificer, orb, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.life(sacrificer), 22);
        let back = t.named_on_battlefield("Mountain").len();
        assert_eq!(back, usize::from(sacrificer == P1), "{}", t.dump_log());
        assert_eq!(t.in_graveyard(P0, "Mountain"), sacrificer == P0);
    }
}

#[test]
fn firesong_and_sunspeaker_sees_life_a_spells_cost_gives() {
    cr!("118.9", "601.2h", "603.2");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    ruling!(
        "Firesong and Sunspeaker",
        "A spell causes you to gain life if its cost or effect instructs you to gain life"
    );
    ruling!(
        "Firesong and Sunspeaker",
        "If a white instant or sorcery spell you don't control causes you to gain life"
    );
    // P1 casts Invigorate for its alternative cost, "you may have an opponent gain 3 life",
    // and it's white with Painter's Servant's chosen color; without it, it isn't.
    for white in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        t.battlefield(P0, "Firesong and Sunspeaker");
        if white {
            let white = types::Color::ALL
                .iter()
                .position(|c| *c == types::Color::White)
                .unwrap();
            t.answer(P1, DecisionKind::Option, Answer::Index(white));
            t.enter(P1, "Painter's Servant");
        }
        t.battlefield(P1, "Forest");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let invigorate = t.hand(P1, "Invigorate");
        let alt =
            t.g.cast_options(P1, invigorate)
                .into_iter()
                .map(|o| o.method)
                .find(|m| *m != CastMethod::Normal)
                .expect("an alternative cost");
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.cast(P1, invigorate).method(alt).target(bears).go();
        t.settle();
        assert_eq!(t.life(P0), 23);
        // Invigorate is still on the stack, with Firesong and Sunspeaker's ability above it.
        assert_eq!(t.stack_len(), if white { 2 } else { 1 }, "{}", t.dump_log());
        t.resolve_all();
        assert_eq!(t.life(P1), if white { 17 } else { 20 });
    }
}

/// How many +1/+1 counters a Hero of Bretagard has: one for each permanent its controller's
/// spells and abilities exiled.
fn plus(t: &TestGame, hero: ObjectId) -> u32 {
    t.counters(hero, "+1/+1")
}

/// Has the permanent die by a state-based action (toughness 0).
fn shrink(t: &mut TestGame, id: ObjectId, n: u32) {
    t.g.add_counters(Entity::Object(id), "-1/-1", n, None);
    t.settle();
    t.resolve_all();
}

#[test]
fn the_spell_or_ability_whose_event_was_replaced_exiles_the_permanent() {
    cr!("603.2", "614.1a", "614.6", "701.8a", "704.5f");
    interp!("exiled-by-the-ability-whose-replacement-effect-exiles");
    interp!("replaced-spell-or-ability-exiles-the-permanent-too");
    ruling!(
        "Hero of Bretagard",
        "permanents exiled from the battlefield cause it to trigger if you controlled the spell or ability that exiled them"
    );
    ruling!(
        "Ranar the Ever-Watchful",
        "permanents exiled from the battlefield cause it to trigger if you controlled the spell or ability that exiled them"
    );
    // Hero of Bretagard and Ranar the Ever-Watchful: "Whenever one or more cards are put into
    // exile from your hand or a spell or ability you control exiles one or more permanents
    // from the battlefield, [put that many +1/+1 counters on this creature / create a 1/1
    // white Spirit creature token with flying]." P1's Grizzly Bears are exiled instead of
    // dying by P0's Kalitas ("If a nontoken creature an opponent controls would die, instead
    // exile that card and create a 2/2 black Zombie creature token.") or Rest in Peace ("If a
    // card or token would be put into a graveyard from anywhere, exile it instead."). Murder,
    // P0's or P1's, exiles them: its event was replaced (CR 614.6). With toughness 0, a
    // state-based action, no spell or ability does, P0's Kalitas and Rest in Peace included.
    for replacer in ["Kalitas, Traitor of Ghet", "Rest in Peace"] {
        for murderer in [Some(P0), Some(P1), None] {
            let mut t = TestGame::new(2);
            t.set_step(murderer.unwrap_or(P0), Step::PrecombatMain);
            t.battlefield(P0, replacer);
            let hero = t.battlefield(P0, "Hero of Bretagard");
            let theirs = t.battlefield(P1, "Hero of Bretagard");
            t.battlefield(P0, "Ranar the Ever-Watchful");
            let bears = t.battlefield(P1, "Grizzly Bears");
            if let Some(p) = murderer {
                t.lands(p, "Swamp", 3);
                let murder = t.hand(p, "Murder");
                t.cast(p, murder).target(bears).go();
            } else {
                t.g.add_counters(Entity::Object(bears), "-1/-1", 2, None);
            }
            t.settle();
            t.resolve_all();
            assert!(t.in_exile("Grizzly Bears"), "{}", t.dump_log());
            let what = format!("{replacer}, {murderer:?}: {}", t.dump_log());
            let by = |p| u32::from(murderer == Some(p));
            assert_eq!(
                (plus(&t, hero), plus(&t, theirs)),
                (by(P0), by(P1)),
                "{what}"
            );
            let spirits = t.named_on_battlefield("Spirit Token").len();
            assert_eq!(spirits as u32, by(P0), "{what}");
        }
    }
    // A creature with a finality counter (CR 122.1h), destroyed by P0's Murder.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let mine = t.battlefield(P0, "Hero of Bretagard");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.add_counters(Entity::Object(bears), "finality", 1, None);
    t.lands(P0, "Swamp", 3);
    let murder = t.hand(P0, "Murder");
    t.cast(P0, murder).target(bears).go();
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    assert_eq!(plus(&t, mine), 1, "{}", t.dump_log());
    // P0's Whip of Erebos returned Grizzly Bears ("If it would leave the battlefield, exile it
    // instead of putting it anywhere else."), and P1's Unsummon would return them to P0's
    // hand: Unsummon exiled them.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let whip = t.battlefield(P0, "Whip of Erebos");
    let mine = t.battlefield(P0, "Hero of Bretagard");
    let theirs = t.battlefield(P1, "Hero of Bretagard");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.lands(P0, "Swamp", 4);
    t.activate(P0, whip, 0, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    t.lands(P1, "Island", 1);
    let unsummon = t.hand(P1, "Unsummon");
    t.cast(P1, unsummon).target(bears).go();
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    let counters = (plus(&t, mine), plus(&t, theirs));
    assert_eq!(counters, (0, 1), "{}", t.dump_log());
}

#[test]
fn a_creature_dying_in_combat_is_exiled_by_no_spell_or_ability() {
    cr!("510.2", "614.6", "704.5g");
    interp!("exiled-by-the-ability-whose-replacement-effect-exiles");
    // P0's Hill Giant and P1's Grizzly Bears fight in combat under P0's Rest in Peace.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Rest in Peace");
    let hero = t.battlefield(P0, "Hero of Bretagard");
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.attack(&[(giant, Entity::Player(P1))], &[(bears, giant)]);
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    assert_eq!(plus(&t, hero), 0, "{}", t.dump_log());
}

#[test]
fn a_replacement_effect_a_resolved_spell_left_exiles_nothing_itself() {
    cr!("122.1h", "614.6", "704.5f", "704.5g");
    interp!("exiled-by-the-ability-whose-replacement-effect-exiles");
    ruling!(
        "Rite of the Moth",
        "a finality counter doesn't give any abilities to the permanent it's on"
    );
    // P0's Magma Spray: "Magma Spray deals 2 damage to target creature. If that creature
    // would die this turn, exile it instead." The Bears die to lethal damage, a state-based
    // action, once the spell has resolved.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let hero = t.battlefield(P0, "Hero of Bretagard");
    let theirs = t.battlefield(P1, "Hero of Bretagard");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Mountain", 1);
    let spray = t.hand(P0, "Magma Spray");
    t.cast(P0, spray).target(bears).go();
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    assert_eq!(
        (plus(&t, hero), plus(&t, theirs)),
        (0, 0),
        "{}",
        t.dump_log()
    );
    // Nor the counter of a creature P0's Rite of the Moth returned "with a finality counter
    // on it", with toughness 0.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let mine = t.battlefield(P0, "Hero of Bretagard");
    let theirs = t.battlefield(P1, "Hero of Bretagard");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.lands(P0, "Swamp", 3);
    t.lands(P0, "Plains", 1);
    let rite = t.hand(P0, "Rite of the Moth");
    t.cast(P0, rite).target(bears).go();
    t.resolve_all();
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    assert_eq!(t.counters(bears, "finality"), 1);
    shrink(&mut t, bears, 2);
    assert!(t.in_exile("Grizzly Bears"));
    assert_eq!(
        (plus(&t, mine), plus(&t, theirs)),
        (0, 0),
        "{}",
        t.dump_log()
    );
}

#[test]
fn a_permanent_exiled_instead_of_losing_the_game_isnt_exiled_by_that_ability() {
    cr!("614.1a", "614.6", "704.5a");
    interp!("exiled-by-the-ability-whose-replacement-effect-exiles");
    // "If you would lose the game, instead exile The Golden Throne and your life total becomes
    // 1.", and Exquisite Archangel's, with P0's life total at 0: a state-based action, so no
    // spell or ability exiles it.
    for (name, life) in [("The Golden Throne", 1), ("Exquisite Archangel", 20)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        let mine = t.battlefield(P0, "Hero of Bretagard");
        t.g.players[0].life = 0;
        t.settle();
        t.resolve_all();
        assert!(t.in_exile(name));
        assert_eq!(t.life(P0), life);
        assert_eq!(plus(&t, mine), 0, "{}", t.dump_log());
    }
}

#[test]
fn permanents_your_spell_has_exiled_instead_at_once_are_one_event() {
    cr!("111.7", "603.2c", "603.10a", "614.6", "731.3");
    interp!("exiled-by-the-ability-whose-replacement-effect-exiles");
    ruling!(
        "Ranar the Ever-Watchful",
        "triggers only once for each time you exile cards from your hand or permanents from the battlefield, no matter how many objects were exiled at the same time"
    );
    ruling!(
        "Hero of Bretagard",
        "will trigger when a spell or ability you control exiles any permanent, including token permanents and permanents you don't control"
    );
    // P0's Wrath of God under P1's Rest in Peace exiles P1's Bears, Hill Giant and two
    // Soldier tokens at once: one Spirit for Ranar, four counters for Hero of Bretagard.
    // Ranar leaving with them still sees it.
    for ranar_stays in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        t.battlefield(P1, "Rest in Peace");
        let hero = t.battlefield(P0, "Hero of Bretagard");
        t.g.add_counters(Entity::Object(hero), "indestructible", 1, None);
        let ranar = t.battlefield(P0, "Ranar the Ever-Watchful");
        if ranar_stays {
            t.g.add_counters(Entity::Object(ranar), "indestructible", 1, None);
        }
        t.battlefield(P1, "Grizzly Bears");
        t.battlefield(P1, "Hill Giant");
        t.lands(P1, "Plains", 2);
        let raise = t.hand(P1, "Raise the Alarm");
        t.cast(P1, raise).go();
        t.resolve_all();
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, "Plains", 4);
        let wrath = t.hand(P0, "Wrath of God");
        t.cast(P0, wrath).go();
        t.resolve_all();
        let n = if ranar_stays { 4 } else { 5 };
        assert_eq!(plus(&t, hero), n, "{}", t.dump_log());
        assert_eq!(t.named_on_battlefield("Spirit Token").len(), 1);
    }
    // Gemrazer mutated onto Grizzly Bears is one permanent, though two cards are exiled.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Rest in Peace");
    let hero = t.battlefield(P0, "Hero of Bretagard");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 3);
    let gemrazer = t.hand(P0, "Gemrazer");
    t.cast(P0, gemrazer)
        .method(CastMethod::Keyword(KeywordKind::Mutate))
        .target(bears)
        .go();
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.resolve_all();
    t.lands(P0, "Swamp", 3);
    let murder = t.hand(P0, "Murder");
    let merged = t.g.current(bears);
    t.cast(P0, murder).target(merged).go();
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears") && t.in_exile("Gemrazer"));
    assert_eq!(plus(&t, hero), 1, "{}", t.dump_log());
}

#[test]
fn a_permanent_exiled_to_pay_a_cost_isnt_exiled_by_a_spell_or_ability() {
    cr!("118.1", "601.2h", "602.2b", "702.72a");
    interp!("a-cost-isnt-a-spell-or-ability-exiling-a-permanent");
    // Food Chain: "Exile a creature you control: Add X mana of any one color ...".
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let hero = t.battlefield(P0, "Hero of Bretagard");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let chain = t.battlefield(P0, "Food Chain");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.activate(P0, chain, 0, &[]).unwrap();
    t.settle();
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    assert_eq!(plus(&t, hero), 0, "{}", t.dump_log());
    // Ashnod's Altar's "Sacrifice a creature" under P0's Rest in Peace: neither ability
    // exiled it.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Rest in Peace");
    let mine = t.battlefield(P0, "Hero of Bretagard");
    let theirs = t.battlefield(P1, "Hero of Bretagard");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let altar = t.battlefield(P0, "Ashnod's Altar");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.activate(P0, altar, 0, &[]).unwrap();
    t.settle();
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    let counters = (plus(&t, mine), plus(&t, theirs));
    assert_eq!(counters, (0, 0), "{}", t.dump_log());
    // Nor is one sacrificed to Ashnod's Altar as P0's Mana Leak resolves, for which P1 pays
    // {3} with it and a Forest: a mana ability's cost, not Mana Leak's doing.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let hero = t.battlefield(P0, "Hero of Bretagard");
    let giant = t.battlefield(P1, "Hill Giant");
    t.battlefield(P0, "Rest in Peace");
    t.battlefield(P1, "Ashnod's Altar");
    t.lands(P1, "Forest", 2);
    let elves = t.hand(P1, "Llanowar Elves");
    t.cast(P1, elves).go();
    t.lands(P0, "Island", 2);
    let leak = t.hand(P0, "Mana Leak");
    let elves_now = t.g.current(elves);
    t.cast(P0, leak).target(elves_now).go();
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[Entity::Object(giant)]);
    t.resolve_all();
    assert!(t.in_exile("Hill Giant"));
    assert_eq!(t.named_on_battlefield("Llanowar Elves").len(), 1);
    assert_eq!(plus(&t, hero), 0, "{}", t.dump_log());
    // Necrotic Fumes: "As an additional cost to cast this spell, exile a creature you
    // control. / Exile target creature or planeswalker." One counter, for the target.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let hero = t.battlefield(P0, "Hero of Bretagard");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Swamp", 3);
    let fumes = t.hand(P0, "Necrotic Fumes");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.cast(P0, fumes).target(giant).go();
    t.settle();
    assert!(t.in_exile("Grizzly Bears") && t.on_battlefield(giant));
    assert_eq!(plus(&t, hero), 0, "{}", t.dump_log());
    t.resolve_all();
    assert!(t.in_exile("Hill Giant"));
    assert_eq!(plus(&t, hero), 1, "{}", t.dump_log());
    // What's paid while an ability resolves is that ability's doing: Changeling Hero's "When
    // this enters, sacrifice it unless you exile another creature you control."
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Hero of Bretagard");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    let changeling = t.enter(P0, "Changeling Hero");
    t.resolve_all();
    assert!(t.on_battlefield(changeling) && t.in_exile("Grizzly Bears"));
    assert_eq!(plus(&t, hero), 1, "{}", t.dump_log());
}
