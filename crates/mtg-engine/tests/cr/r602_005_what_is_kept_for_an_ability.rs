//! CR 602.5b–c, 603.8, 700.2b, 702.142a, 702.193a: what the game keeps for an ability while its
//! object has it, besides the uses counted in `r602_005_once_each_turn_which_ability.rs`: the
//! modes chosen for it, that a power-up ability has been activated, that it has triggered on a
//! state. Changed words don't make it another ability, a text box that comes from another object
//! does (register `ability-with-changed-text-is-the-same-ability`); so does a new copy effect
//! (register `once-each-turn-the-same-ability-again`).

use crate::r300_common::can_cast;
use crate::r602_005_once_each_turn_which_ability::*;
use crate::r603_audit_common::supported;
use mtg_engine::decision::{Action, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// Changes the word `from` to `to` in the text of `on` with `card`, "Change the text of target
/// spell or permanent by replacing all instances of [one word] with another.", which resolves
/// with everything on the stack below it left there.
fn change_word(t: &mut TestGame, card: &str, on: ObjectId, from: &str, to: &str) {
    t.lands(P0, "Island", 1);
    let c = t.hand(P0, card);
    picking(t, &[from, to], |t| {
        t.cast(P0, c).target(on).go();
        t.resolve();
    });
    assert!(t.g.obj(on).chars.rules_text.contains(to));
}

/// The lists of modes that could be chosen, one for each time P0 was asked for one.
fn modes_offered(t: &TestGame) -> Vec<Vec<usize>> {
    let modes = |(_, d)| match d {
        Decision::ChooseModes { available, .. } => Some(available),
        _ => None,
    };
    t.asked().into_iter().filter_map(modes).collect()
}

#[test]
fn a_mode_stays_chosen_when_the_abilitys_text_is_changed() {
    cr!("612.1", "700.2b");
    interp!("ability-with-changed-text-is-the-same-ability");
    supported("Parapet Thrasher");
    let mut t = TestGame::new(2);
    // Parapet Thrasher, a Dragon: "Whenever one or more Dragons you control deal combat damage to
    // an opponent, choose one that hasn't been chosen this turn — • Destroy target artifact that
    // opponent controls. • This creature deals 4 damage to each other opponent. • Exile the top
    // card of your library. You may play it this turn." True Conviction: "Creatures you control
    // have double strike and lifelink."
    t.battlefield(P0, "True Conviction");
    let thrasher = t.battlefield(P0, "Parapet Thrasher");
    let attack = vec![(thrasher, Entity::Player(P1))];
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![2]));
    t.advance_to(P0, Step::FirstStrikeDamage);
    t.resolve_all();
    // (P1 has no artifact.)
    assert_eq!(modes_offered(&t), [[1, 2]]);
    // Artificial Evolution makes the Thrasher and the ability a Goblin and Goblins.
    change_word(&mut t, "Artificial Evolution", thrasher, "Dragon", "Goblin");
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 12, "twice 4 damage");
    let offered = modes_offered(&t);
    assert_eq!(offered.last().unwrap(), &[1], "one is chosen this turn");
}

#[test]
fn a_power_up_ability_whose_text_is_changed_has_been_activated() {
    cr!("612.1", "702.193a");
    interp!("ability-with-changed-text-is-the-same-ability");
    supported("Ultron Drone");
    let mut t = TestGame::new(2);
    // Ultron Drone: "Power-up — {6}: Put two +1/+1 counters on this creature and create a 2/2
    // colorless Robot Villain artifact creature token. (Activate each power-up ability only once.
    // ...)"
    let drone = t.battlefield(P0, "Ultron Drone");
    let other = t.battlefield(P0, "Ultron Drone");
    t.lands(P0, "Island", 12);
    assert!(uses(&mut t, P0, drone, "Power-up"));
    for id in [drone, other] {
        change_word(&mut t, "Artificial Evolution", id, "Robot", "Goblin");
    }
    assert!(!uses(&mut t, P0, drone, "Power-up"), "activated before");
    assert!(uses(&mut t, P0, other, "Power-up"), "not activated yet");
    assert_eq!((t.pt(drone), t.pt(other)), ((4, 5), (4, 5)));
}

#[test]
fn a_boast_ability_whose_text_is_changed_has_been_activated_this_turn() {
    cr!("612.1", "702.142a");
    interp!("ability-with-changed-text-is-the-same-ability");
    let mut t = TestGame::new(2);
    let liberator = t.battlefield(P0, "Fearless Liberator");
    t.lands(P0, "Mountain", 6);
    t.attack(&[(liberator, Entity::Player(P1))], &[]);
    assert!(uses(&mut t, P0, liberator, "Boast"));
    change_word(&mut t, "Artificial Evolution", liberator, "Dwarf", "Goblin");
    assert!(!uses(&mut t, P0, liberator, "Boast"));
}

#[test]
fn a_state_trigger_whose_text_is_changed_is_still_on_the_stack() {
    cr!("603.8", "612.1");
    interp!("ability-with-changed-text-is-the-same-ability");
    supported("Merchant Ship");
    let mut t = TestGame::new(2);
    // Merchant Ship: "When you control no Islands, sacrifice this creature."
    let ship = t.battlefield(P0, "Merchant Ship");
    t.settle();
    assert_eq!(t.stack_len(), 1, "triggered");
    // With "Island" changed to "Swamp" in response, it's true that P0 controls no Swamps, but the
    // ability is on the stack already.
    let hack = t.hand(P0, "Magical Hack");
    t.battlefield(P0, "Birds of Paradise");
    picking(&mut t, &["Island", "Swamp"], |t| {
        t.cast(P0, hack).target(ship).go();
        t.resolve();
    });
    assert!(t.g.obj(ship).chars.rules_text.contains("no Swamps"));
    assert_eq!(t.stack_len(), 1, "once until it leaves the stack");
    t.resolve();
    assert!(!t.on_battlefield(ship));
    assert_eq!(t.stack_len(), 0);
}

const PUMP: &str = "gets +2/+2";

#[test]
fn an_exchange_of_text_boxes_gives_the_other_creatures_ability() {
    cr!("602.5c", "612.5");
    interp!("ability-with-changed-text-is-the-same-ability");
    supported("Exchange of Words");
    let mut t = TestGame::new(2);
    let used = t.battlefield(P0, "Basking Rootwalla");
    let other = t.battlefield(P0, "Basking Rootwalla");
    t.lands(P0, "Forest", 8);
    assert!(uses(&mut t, P0, used, PUMP));
    // Exchange of Words: "When this enchantment enters, choose two target creatures. For as long
    // as this enchantment remains on the battlefield, exchange the text boxes of those creatures."
    t.answer_targets(P0, &[Entity::Object(used), Entity::Object(other)]);
    let words = t.enter(P0, "Exchange of Words");
    t.resolve_all();
    assert!(uses(&mut t, P0, used, PUMP), "the other creature's ability");
    assert!(!uses(&mut t, P0, used, PUMP));
    // The exchange over, each has its own ability again.
    t.g.destroy(words, None);
    t.settle();
    assert!(!uses(&mut t, P0, used, PUMP), "its own, used this turn");
    assert!(uses(&mut t, P0, other, PUMP), "its own, not used yet");
    assert_eq!((t.pt(used), t.pt(other)), ((5, 5), (3, 3)));
}

/// What a static ability had from a card gives is that card's too.
#[test]
fn volraths_shapeshifter_has_the_static_ability_of_each_card() {
    cr!("612.6");
    interp!("once-each-turn-the-same-static-ability-grants-again");
    let mut t = TestGame::new(2);
    // Dionus, Elvish Archdruid: "Elves you control have "Whenever this creature becomes tapped
    // during your turn, untap it and put a +1/+1 counter on it. This ability triggers only once
    // each turn.""
    let shapeshifter = t.battlefield(P0, "Volrath's Shapeshifter");
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.graveyard(P0, "Dionus, Elvish Archdruid");
    let both = [elves, shapeshifter];
    let tap_both = |t: &mut TestGame| {
        both.map(|id| {
            tap(t, id);
            t.g.untap(id);
            t.counters(id, counters::PLUS1)
        })
    };
    assert_eq!(tap_both(&mut t), [1, 1]);
    assert_eq!(tap_both(&mut t), [1, 1]);
    let second = t.graveyard(P0, "Dionus, Elvish Archdruid");
    assert_eq!(tap_both(&mut t), [2, 2], "another card's ability");
    exile(&mut t, second);
    assert_eq!(tap_both(&mut t), [2, 2], "the first card's");
}

/// The abilities of `id` that P0 could activate now.
fn activations(t: &mut TestGame, id: ObjectId) -> usize {
    t.g.turn.priority = Some(P0);
    let legal = t.g.legal_actions(P0);
    let of_it = |a: &&Action| matches!(a, Action::Activate { source, .. } if *source == id);
    legal.iter().filter(of_it).count()
}

/// A copy's keyword stands for one ability, however its abilities are numbered: gained once.
#[test]
fn an_ability_a_copys_keyword_stands_for_is_gained_once() {
    cr!("113.2c", "702.107a", "707.2");
    ruling!(
        "Quicksilver Elemental",
        "It doesn't gain keyword abilities (unless those keyword abilities are activated)"
    );
    // Ainok Bond-Kin: "Outlast {1}{W} ({1}{W}, {T}: Put a +1/+1 counter on this creature. Outlast
    // only as a sorcery.)" Quicksilver Elemental: "{U}: This creature gains all activated
    // abilities of target creature until end of turn." Experiment Kraj: "Experiment Kraj has all
    // activated abilities of each other creature with a +1/+1 counter on it."
    for copy in [false, true] {
        let mut t = TestGame::new(2);
        let elemental = t.battlefield(P0, "Quicksilver Elemental");
        let kraj = t.battlefield(P0, "Experiment Kraj");
        let mut kin = t.battlefield(P0, "Ainok Bond-Kin");
        if copy {
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(kin)]);
            kin = t.enter(P0, "Clone");
            assert_eq!(t.obj_now(kin).chars.name, "Ainok Bond-Kin");
        }
        t.lands(P0, "Island", 4);
        t.lands(P0, "Plains", 1);
        // Each has an ability of its own ("{T}: Put a +1/+1 counter on target creature.").
        assert_eq!(
            (activations(&mut t, elemental), activations(&mut t, kraj)),
            (1, 1)
        );
        t.g.add_counters(Entity::Object(kin), counters::PLUS1, 1, None);
        t.answer_targets(P0, &[Entity::Object(kin)]);
        assert!(uses(&mut t, P0, elemental, "gains all activated abilities"));
        assert_eq!(activations(&mut t, elemental), 2, "copy: {copy}");
        assert_eq!(activations(&mut t, kraj), 2, "copy: {copy}");
    }
}

/// What a static ability lets a player do once each turn is that ability's use: a new copy effect
/// gives another.
#[test]
fn a_permission_copied_again_can_be_used_again() {
    cr!("113.2c", "707.2");
    interp!("once-each-turn-the-same-ability-again");
    supported("Gisa and Geralf");
    let mut t = TestGame::new(2);
    let lazav = t.battlefield(P0, "Lazav, the Multifarious");
    // Gisa and Geralf: "Once during each of your turns, you may cast a Zombie creature spell from
    // your graveyard."
    let gisa = t.graveyard(P0, "Gisa and Geralf");
    let mut zombies: Vec<ObjectId> = (0..3).map(|_| t.graveyard(P0, "Walking Corpse")).collect();
    t.lands(P0, "Swamp", 14);
    for copy in 1..=2 {
        lazav_copies(&mut t, lazav, gisa, 4);
        let zombie = zombies.pop().unwrap();
        assert!(can_cast(&mut t, P0, zombie), "copy {copy}");
        t.cast(P0, zombie).go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Walking Corpse").len(), copy);
        assert!(!can_cast(&mut t, P0, zombies[0]), "used, copy {copy}");
    }
}

/// What a player has activated this turn doesn't depend on what the source has since.
#[test]
fn an_exhaust_ability_lost_since_was_still_activated_this_turn() {
    cr!("602.2", "702.177b");
    supported("Elvish Refueler");
    let mut t = TestGame::new(2);
    // Elvish Refueler: "During your turn, as long as you haven't activated an exhaust ability this
    // turn, you may activate exhaust abilities as though they haven't been activated." and
    // "Exhaust — {1}{G}: Put a +1/+1 counter on this creature."
    let refueler = t.battlefield(P0, "Elvish Refueler");
    let engineer = t.battlefield(P0, "Skystreak Engineer");
    t.lands(P0, "Forest", 2);
    t.lands(P0, "Island", 7);
    assert!(uses(&mut t, P0, refueler, "Exhaust"));
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    // Skystreak Engineer: "Exhaust — {4}{U}: Put two +1/+1 counters on this creature." Frogify:
    // "Enchanted creature loses all abilities ..."
    assert!(uses(&mut t, P0, engineer, "Exhaust"));
    let frogify = t.hand(P0, "Frogify");
    t.cast(P0, frogify).target(engineer).go();
    t.resolve_all();
    assert_eq!(has(&mut t, engineer, "Exhaust"), 0);
    assert!(!uses(&mut t, P0, refueler, "Exhaust"));
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(uses(&mut t, P0, refueler, "Exhaust"), "none yet this turn");
    assert_eq!(t.counters(refueler, counters::PLUS1), 2);
}
