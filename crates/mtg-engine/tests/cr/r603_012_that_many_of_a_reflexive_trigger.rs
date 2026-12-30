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
    // Not a reflexive trigger, but the same two numbers: "Move all +1/+1 counters from target
    // land you control onto target creature. If one or more +1/+1 counters are moved this way,
    // you gain that much life and draw a card." Three counters are taken off the land;
    // Hardened Scales puts four on the creature.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hardened Scales");
    let panther = t.battlefield(P0, "Black Panther, Wakandan King");
    let land = t.battlefield(P0, "Forest");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.add_counters(Entity::Object(land), "+1/+1", 3, None);
    let on_land = t.counters(land, "+1/+1");
    t.lands(P0, "Plains", 3);
    let targets = [land, bears].map(Entity::Object);
    t.activate(P0, panther, 0, &targets).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(land, "+1/+1"), 0);
    assert_eq!(t.counters(bears, "+1/+1"), on_land + 1);
    assert_eq!(t.life(P0), 20 + i32::try_from(on_land).unwrap());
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

#[test]
fn augusta_counts_a_card_that_has_left_exile_since() {
    cr!("603.12", "400.7");
    // "... each player exiles a card from their graveyard. When one or more nonland cards are
    // exiled this way, put that many +1/+1 counters on target attacking creature." Two were
    // exiled; one is put into the graveyard before the ability resolves (Pull from Eternity:
    // "Put target face-up exiled card into its owner's graveyard.").
    let mut t = TestGame::new(2);
    let augusta = t.battlefield(P0, "Augusta, Order Returned");
    t.lands(P1, "Plains", 1);
    let pull = t.hand(P1, "Pull from Eternity");
    t.graveyard(P0, "Grizzly Bears");
    t.graveyard(P1, "Shock");
    t.answer_targets(P0, &[Entity::Object(augusta)]);
    declare_attackers(&mut t, &[augusta]);
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 1);
    let shock = t.g.find_in_zone(Zone::Exile, "Shock")[0];
    t.cast(P1, pull).target(Entity::Object(shock)).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Shock"));
    assert_eq!(t.counters(augusta, "+1/+1"), 2);
}
