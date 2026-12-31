//! CR 603.12: "that many" and "that much" in "When [something happens] this way, ..." where the
//! ability it belongs to has two numbers it could mean. It's the number of the trigger's own
//! event: the counters removed, the nonland cards discarded, the times the cost was paid
//! (Magma Pummeler: register `that-much-damage-of-magma-pummeler-is-the-counters-removed`,
//! `tests/cards/c5_results.rs`; Augusta, Order Returned: `tests/rulings/r_p128_misc.rs`).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 attacks P1 with `attackers`; what triggers is on the stack.
fn declare_attackers(t: &mut TestGame, attackers: &[ObjectId]) {
    let attacks = attackers.iter().map(|a| (*a, Entity::Player(P1))).collect();
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attacks));
    t.advance_to(P0, Step::DeclareAttackers);
    t.settle();
}

#[test]
fn seasoned_cryomancer_counts_the_nonland_cards_among_the_two_discarded() {
    cr!("603.12");
    // "... draw two cards, then discard two cards. When you discard one or more nonland cards
    // this way, tap up to that many target creatures and put a stun counter on each of them."
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let discards = ["Shock", "Forest"].map(|n| Entity::Object(t.hand(P0, n)));
    t.answer_choose(P0, &discards);
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.enter(P0, "Seasoned Cryomancer");
    t.g.flush_events();
    t.resolve_all();
    let most = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseTargets { max, .. } => Some(max),
        _ => None,
    });
    assert_eq!(most, Some(1));
    assert_eq!(t.counters(bears, "stun"), 1);
    assert_eq!(t.counters(giant, "stun"), 0);
}

#[test]
fn tainted_adversary_counts_the_times_the_cost_was_paid_not_the_counters_put() {
    cr!("603.12", "603.12a", "614.6");
    interp!("twice-that-many-of-an-adversary-is-the-times-paid");
    // "When you pay this cost one or more times, put that many +1/+1 counters on this creature,
    // then create twice that many 2/2 black Zombie creature tokens with decayed." Hardened
    // Scales makes the two counters three; the cost was still paid twice.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hardened Scales");
    t.lands(P0, "Swamp", 6);
    t.answer(P0, DecisionKind::Number, Answer::Number(2));
    let adversary = t.enter(P0, "Tainted Adversary");
    t.resolve_all();
    assert_eq!(t.counters(adversary, "+1/+1"), 3);
    assert_eq!(t.named_on_battlefield("Zombie Token").len(), 4);
}

#[test]
fn black_panther_counts_the_counters_moved_not_the_counters_put() {
    cr!("122.5", "608.2c", "614.6");
    interp!("counters-moved-are-those-taken-off");
    release_note!("Black Panther, Wakandan King", "8b69f754");
    release_note!("Black Panther, Wakandan King", "1d95b77f");
    // Not a reflexive trigger, but the same two numbers: "Move all +1/+1 counters from target
    // land you control onto target creature. If one or more +1/+1 counters are moved this way,
    // you gain that much life and draw a card." Three counters are taken off the land;
    // Hardened Scales puts four on the creature, and Primal Vigor six.
    for (more, put) in [("Hardened Scales", 4), ("Primal Vigor", 6)] {
        let mut t = TestGame::new(2);
        let panther = t.battlefield(P0, "Black Panther, Wakandan King");
        let land = t.battlefield(P0, "Forest");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.add_counters(Entity::Object(land), "+1/+1", 3, None);
        t.battlefield(P0, more);
        t.lands(P0, "Plains", 3);
        let hand = t.hand_size(P0);
        let targets = [land, bears].map(Entity::Object);
        t.activate(P0, panther, 0, &targets).unwrap();
        t.resolve_all();
        assert_eq!(t.counters(land, "+1/+1"), 0, "{more}");
        assert_eq!(t.counters(bears, "+1/+1"), put, "{more}");
        assert_eq!(t.life(P0), 23, "{more}");
        assert_eq!(t.hand_size(P0), hand + 1, "{more}");
    }
}

#[test]
fn black_panther_moves_nothing_onto_the_same_permanent_or_without_a_target() {
    cr!("122.5", "608.2b");
    release_note!("Black Panther, Wakandan King", "e397056c");
    release_note!("Black Panther, Wakandan King", "01605286");
    // One creature land as both targets; then the land, or the creature, is gone as the ability
    // resolves.
    for gone in [None, Some(0), Some(1)] {
        let mut t = TestGame::new(2);
        let panther = t.battlefield(P0, "Black Panther, Wakandan King");
        let arbor = t.battlefield(P0, "Dryad Arbor");
        t.g.add_counters(Entity::Object(arbor), "+1/+1", 3, None);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Plains", 3);
        let hand = t.hand_size(P0);
        let targets = [arbor, if gone.is_none() { arbor } else { bears }];
        t.activate(P0, panther, 0, &targets.map(Entity::Object))
            .unwrap();
        if let Some(i) = gone {
            t.g.destroy(targets[i], None);
        }
        t.resolve_all();
        if gone != Some(0) {
            assert_eq!(t.counters(arbor, "+1/+1"), 3, "{gone:?}");
        }
        assert_eq!(t.counters(bears, "+1/+1"), 0, "{gone:?}");
        assert_eq!((t.life(P0), t.hand_size(P0)), (20, hand), "{gone:?}");
    }
}

#[test]
fn craig_boone_offers_as_much_damage_as_he_would_deal_the_creature() {
    cr!("603.12", "118.12a", "608.2h");
    // "Whenever you attack with two or more creatures, put two quest counters on Craig Boone.
    // When you do, Craig Boone deals damage equal to the number of quest counters on it to up to
    // one target creature unless that creature's controller has Craig Boone deal that much damage
    // to them.": four counters, whatever the number of attackers.
    for takes_it in [false, true] {
        let mut t = TestGame::new(2);
        let boone = t.battlefield(P0, "Craig Boone, Novac Guard");
        t.g.add_counters(Entity::Object(boone), "quest", 2, None);
        let attackers: Vec<_> = (0..3).map(|_| t.battlefield(P0, "Memnite")).collect();
        let ancients = t.battlefield(P1, "Indomitable Ancients");
        t.answer_targets(P0, &[Entity::Object(ancients)]);
        t.answer_yes(P1, takes_it);
        declare_attackers(&mut t, &attackers);
        t.resolve_all();
        assert_eq!(t.counters(boone, "quest"), 4);
        let dealt = if takes_it { (4, 0) } else { (0, 4) };
        let got = (20 - t.life(P1), t.obj_now(ancients).damage);
        assert_eq!(got, dealt, "{}", t.dump_log());
    }
}

/// Makes `card` its owner's commander, in a Commander game.
fn make_commander(t: &mut TestGame, card: ObjectId) {
    t.g.config.variant = mtg_engine::game::Variant::Commander;
    t.g.obj_mut(card).is_commander = true;
}

#[test]
fn augusta_counts_a_card_that_has_left_exile_since() {
    cr!("603.12", "608.2i", "903.9a");
    // "... each player exiles a card from their graveyard. When one or more nonland cards are
    // exiled this way, put that many +1/+1 counters on target attacking creature." Two were
    // exiled; one has left exile as the ability resolves: put into the graveyard by Pull from
    // Eternity ("Put target face-up exiled card into its owner's graveyard."), or, a commander,
    // into the command zone by its owner before the ability was even put on the stack.
    for commander in [false, true] {
        let mut t = TestGame::new(2);
        let augusta = t.battlefield(P0, "Augusta, Order Returned");
        t.lands(P1, "Plains", 1);
        let pull = t.hand(P1, "Pull from Eternity");
        t.graveyard(P0, "Grizzly Bears");
        let isamaru = t.graveyard(P1, "Isamaru, Hound of Konda");
        if commander {
            make_commander(&mut t, isamaru);
            t.answer_yes(P1, true);
        }
        t.answer_targets(P0, &[Entity::Object(augusta)]);
        declare_attackers(&mut t, &[augusta]);
        t.resolve();
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if commander {
            assert_eq!(t.zone(isamaru), Zone::Command);
        } else {
            assert_eq!(t.zone(isamaru), Zone::Exile);
            let exiled = Entity::Object(t.g.current(isamaru));
            t.cast(P1, pull).target(exiled).go();
        }
        t.resolve_all();
        assert_ne!(t.zone(isamaru), Zone::Exile);
        assert_eq!(t.counters(augusta, "+1/+1"), 2, "{commander}");
    }
}

#[test]
fn invasion_of_tarkir_counts_a_card_that_has_left_the_hand_since() {
    cr!("603.12", "608.2i");
    // "When this Siege enters, reveal any number of Dragon cards from your hand. When you do,
    // this Siege deals X plus 2 damage to any other target, where X is the number of cards
    // revealed this way." Two were revealed; Eternal Dragon is cycled ("Plainscycling {2}")
    // before the ability resolves.
    for cycled in [false, true] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Plains", 2);
        let dragons = ["Eternal Dragon", "Shivan Dragon"].map(|n| t.hand(P0, n));
        t.answer_choose(P0, &dragons.map(Entity::Object));
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.enter(P0, "Invasion of Tarkir");
        t.resolve();
        assert_eq!(t.stack_len(), 1);
        if cycled {
            t.g.turn.priority = Some(P0);
            let able = t.g.activatable_abilities(P0);
            let mut able = able.iter().filter(|(card, _)| *card == dragons[0]);
            let (_, cycling) = able.find(|(_, a)| a.text == "Cycling").unwrap();
            t.g.activate_ability(P0, dragons[0], cycling.uid).unwrap();
        }
        t.resolve_all();
        assert_eq!(t.in_graveyard(P0, "Eternal Dragon"), cycled);
        assert_eq!(t.life(P1), 16, "{cycled}");
    }
}
