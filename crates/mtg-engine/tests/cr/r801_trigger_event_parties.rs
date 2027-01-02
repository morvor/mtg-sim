//! CR 801.7 with the limited range of influence option: which players and objects are part
//! of a trigger event (triggers.rs mutation run, second half, work item mutation-2).
//! "[A creature] attacks and isn't blocked", "attacks alone", alternatives and qualifiers
//! of the combat conditions (`range-combat-trigger-events`,
//! `range-combat-conditions-combined`), "is dealt damage"
//! (`range-damage-received-events`), an ability that has left the stack, and the players
//! of the events of coin flips, crimes and sacrifices.

use super::r603_audit_common::{supported, triggers_of};
use super::r703_common::run_effect;
use super::r800_common::*;
use mtg_engine::ability::*;
use mtg_engine::dice::CoinFlip;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// An Aura P0 controls, attached to `to`, with a triggered ability gaining P0 `life`.
fn p0_aura(t: &mut TestGame, trigger: &str, life: u32, to: ObjectId) {
    let def = custom_card(
        "Watching Aura",
        "Enchantment — Aura",
        None,
        &format!("Enchant creature\nWhenever enchanted creature {trigger}, you gain {life} life."),
    );
    let aura = t.custom(P0, def, Zone::Battlefield);
    assert!(t.g.attach(aura, Entity::Object(to)));
    t.g.recompute();
}

#[test]
fn attacks_and_isnt_blocked_and_attacks_alone_ignore_the_defending_player_out_of_range() {
    cr!("801.7", "509.3g", "506.5");
    interp!("range-combat-trigger-events");
    interp!("range-combat-conditions-combined");
    // Range 1 at a table of five: P1 is within P0's range, P2 isn't. P1's creature attacks
    // P2 alone, and P2 doesn't block. "Attacks and isn't blocked" and "attacks alone" name
    // the creature alone; "attacks a player and isn't blocked" names the player too.
    let mut t = ranged(5, 1);
    let bear = bear(&mut t, P1);
    p0_aura(&mut t, "attacks and isn't blocked", 1, bear);
    p0_aura(&mut t, "attacks alone", 2, bear);
    p0_aura(&mut t, "attacks a player and isn't blocked", 4, bear);
    t.set_step(P1, Step::BeginningOfCombat);
    declare(&mut t, &[(bear, Entity::Player(P2))]);
    go_to(&mut t, Step::DeclareBlockers);
    assert!(!is_blocked(&t, bear));
    t.resolve_all();
    assert_eq!(t.life(P0), 23, "{}", t.dump_log());
}

#[test]
fn attacks_or_blocks_ignores_the_other_party_out_of_range() {
    cr!("801.7", "508.3a", "509.3a");
    interp!("range-combat-trigger-events");
    interp!("range-combat-conditions-combined");
    ruling!(
        "Luminous Wake",
        "who is not necessarily the controller of the enchanted creature"
    );
    supported("Luminous Wake");
    // P0's Luminous Wake ("Whenever enchanted creature attacks or blocks, you gain 4
    // life.") on P1's creature. P2 is out of P0's range.
    let mut t = ranged(5, 1);
    let bear = bear(&mut t, P1);
    let wake = t.battlefield(P0, "Luminous Wake");
    assert!(t.g.attach(wake, Entity::Object(bear)));
    // With an alternative under a qualifier: "for the first time each turn".
    p0_aura(
        &mut t,
        "attacks or blocks for the first time each turn",
        1,
        bear,
    );
    // Blocking a creature of P2's that attacks P1.
    let attacker = bear_of(&mut t, P2);
    t.set_step(P2, Step::BeginningOfCombat);
    declare(&mut t, &[(attacker, Entity::Player(P1))]);
    block(&mut t, P1, &[(bear, attacker)]);
    go_to(&mut t, Step::DeclareBlockers);
    t.resolve_all();
    assert_eq!(t.life(P0), 25, "{}", t.dump_log());
    // Attacking P2.
    let mut t = ranged(5, 1);
    let bear = bear_of(&mut t, P1);
    let wake = t.battlefield(P0, "Luminous Wake");
    assert!(t.g.attach(wake, Entity::Object(bear)));
    p0_aura(
        &mut t,
        "attacks or blocks for the first time each turn",
        1,
        bear,
    );
    t.set_step(P1, Step::BeginningOfCombat);
    declare(&mut t, &[(bear, Entity::Player(P2))]);
    go_to(&mut t, Step::DeclareAttackers);
    t.resolve_all();
    assert_eq!(t.life(P0), 25, "{}", t.dump_log());
}

#[test]
fn during_an_opponents_turn_says_when_and_names_no_other_party() {
    cr!("801.7", "603.2");
    interp!("range-combat-conditions-combined");
    // Range 1 at a table of five: P1 is within P0's range, P2 isn't. In the turn of either,
    // P0 casts a spell ("Whenever you cast a spell during an opponent's turn, ...") and P1's
    // creature blocks: both happen entirely within P0's range.
    supported("Brineborn Cutthroat");
    for active in [P0, P1, P2] {
        let mut t = ranged(5, 1);
        t.battlefield(P0, "Brineborn Cutthroat");
        t.lands(P0, "Island", 1);
        let opt = t.hand(P0, "Opt");
        t.set_step(active, Step::PrecombatMain);
        t.cast(P0, opt).go();
        t.settle();
        let n = triggers_of(&t, "Brineborn Cutthroat");
        assert_eq!(n, usize::from(active != P0), "in {active}'s turn");
    }
    let mut t = ranged(5, 1);
    let attacker = bear(&mut t, P2);
    let blocker = bear(&mut t, P1);
    p0_aura(&mut t, "blocks during an opponent's turn", 1, blocker);
    t.set_step(P2, Step::BeginningOfCombat);
    declare(&mut t, &[(attacker, Entity::Player(P1))]);
    block(&mut t, P1, &[(blocker, attacker)]);
    go_to(&mut t, Step::DeclareBlockers);
    t.resolve_all();
    assert_eq!(t.life(P0), 21, "{}", t.dump_log());
}

/// A Grizzly Bears for `p` (a second name for `bear`, which a local shadows).
fn bear_of(t: &mut TestGame, p: PlayerId) -> ObjectId {
    t.battlefield(p, "Grizzly Bears")
}

#[test]
fn a_qualifier_naming_the_blocking_creatures_keeps_them_in_the_event() {
    cr!("801.7", "509.3c");
    interp!("range-combat-trigger-events");
    interp!("range-combat-conditions-combined");
    // "Blocks or becomes blocked by one or more creatures" (Godsend's wording) names the
    // other creatures: blocked by a creature of P2's (out of P0's range), it doesn't
    // trigger; "becomes blocked" alone does.
    let mut t = ranged(5, 1);
    let bear = bear_of(&mut t, P1);
    let blocker = bear_of(&mut t, P2);
    p0_aura(
        &mut t,
        "blocks or becomes blocked by one or more creatures",
        1,
        bear,
    );
    p0_aura(&mut t, "becomes blocked", 2, bear);
    t.set_step(P1, Step::BeginningOfCombat);
    declare(&mut t, &[(bear, Entity::Player(P2))]);
    block(&mut t, P2, &[(blocker, bear)]);
    go_to(&mut t, Step::DeclareBlockers);
    assert!(is_blocked(&t, bear));
    t.resolve_all();
    assert_eq!(t.life(P0), 22, "{}", t.dump_log());
}

#[test]
fn barreling_attacks_delayed_ability_ignores_blockers_out_of_range() {
    cr!("801.7", "801.11", "509.3c", "603.7");
    interp!("range-combat-conditions-combined");
    supported("Barreling Attack");
    // P0 casts Barreling Attack on P1's creature ("When that creature becomes blocked this
    // turn, it gets +1/+1 until end of turn for each creature blocking it."), which P2's
    // two creatures block. The delayed ability's event is the creature becoming blocked,
    // so it triggers; as it resolves it doesn't see the blockers, which are out of P0's
    // range (CR 801.11), so the creature gets +0/+0.
    let mut t = ranged(5, 1);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let b1 = bear_of(&mut t, P2);
    let b2 = bear_of(&mut t, P2);
    t.set_step(P1, Step::BeginningOfCombat);
    t.lands(P0, "Mountain", 4);
    let barreling = t.hand(P0, "Barreling Attack");
    t.cast(P0, barreling).target(wurm).go();
    t.resolve_all();
    declare(&mut t, &[(wurm, Entity::Player(P2))]);
    block(&mut t, P2, &[(b1, wurm), (b2, wurm)]);
    go_to(&mut t, Step::DeclareBlockers);
    assert!(is_blocked(&t, wurm));
    t.settle();
    let p0 = super::r603_audit_common::stack_triggers(&t)
        .iter()
        .filter(|s| s.1 == P0)
        .count();
    assert_eq!(p0, 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.pt(wurm), (6, 4));
}

#[test]
fn is_dealt_damage_ignores_a_source_out_of_range() {
    cr!("801.7", "120.1", "510.2");
    interp!("range-damage-received-events");
    supported("Binding Agony");
    // P0's Binding Agony ("Whenever enchanted creature is dealt damage, this Aura deals
    // that much damage to that creature's controller.") on P1's Hill Giant, which blocks a
    // creature of P2's (out of P0's range) attacking P1. The event is the Giant being dealt
    // damage; its source isn't part of it.
    let mut t = ranged(5, 1);
    let giant = t.battlefield(P1, "Hill Giant");
    let agony = t.battlefield(P0, "Binding Agony");
    assert!(t.g.attach(agony, Entity::Object(giant)));
    let attacker = bear_of(&mut t, P2);
    t.set_step(P2, Step::BeginningOfCombat);
    declare(&mut t, &[(attacker, Entity::Player(P1))]);
    block(&mut t, P1, &[(giant, attacker)]);
    go_to(&mut t, Step::CombatDamage);
    t.resolve_all();
    assert_eq!(t.obj_now(giant).damage, 2);
    assert_eq!(t.life(P1), 18, "{}", t.dump_log());
}

#[test]
fn a_player_dealt_damage_by_a_source_out_of_range_grievous_wound() {
    cr!("801.7", "120.1", "510.2");
    interp!("range-player-damage-events");
    supported("Grievous Wound");
    // P0's Grievous Wound ("Whenever enchanted player is dealt damage, they lose half their
    // life, rounded up.") on P1, within P0's range. As for a permanent being dealt damage
    // (`is_dealt_damage_ignores_a_source_out_of_range`), only P1 is part of the event, not
    // the source: P2's Grizzly Bears (P2 is out of P0's range, P1 within P2's) attacking P1
    // unblocked trigger it as P0's own do, and P1 at 18 loses 9. On P2, out of P0's
    // range, nothing would.
    for (attacking, life) in [(P2, 9), (P0, 9)] {
        let mut t = ranged(5, 1);
        let wound = t.battlefield(P0, "Grievous Wound");
        assert!(t.g.attach(wound, Entity::Player(P1)));
        t.g.recompute();
        let attacker = bear_of(&mut t, attacking);
        t.set_step(attacking, Step::BeginningOfCombat);
        declare(&mut t, &[(attacker, Entity::Player(P1))]);
        go_to(&mut t, Step::CombatDamage);
        t.resolve_all();
        assert_eq!(t.life(P1), life, "{attacking}: {}", t.dump_log());
    }
}

#[test]
fn a_source_the_condition_names_stays_in_the_event_pain_magnification() {
    cr!("801.7", "120.1");
    interp!("range-player-damage-events");
    supported("Pain Magnification");
    // P0's Pain Magnification ("Whenever an opponent is dealt 3 or more damage by a single
    // source, that player discards a card."): the condition names the source, so 3 damage
    // to P1 from P2's Hill Giant, out of P0's range, doesn't trigger it; from P4's, within
    // it, it does.
    for (source, discards) in [(P2, 0), (P4, 1)] {
        let mut t = ranged(5, 1);
        t.battlefield(P0, "Pain Magnification");
        t.hand(P1, "Forest");
        let giant = t.battlefield(source, "Hill Giant");
        t.g.deal_damage(giant, Entity::Player(P1), 3, false);
        t.g.flush_events();
        t.settle();
        t.resolve_all();
        assert_eq!(t.hand_size(P1), 1 - discards, "{source}");
    }
}

#[test]
fn every_player_of_a_batch_is_checked() {
    cr!("801.7", "603.2c");
    interp!("one-or-more-events-with-a-party-out-of-range");
    supported("Master of Barbs");
    // P0's Master of Barbs ("Whenever one or more opponents are dealt noncombat damage,
    // creatures you control get +1/+0 until end of turn."), range 1. Damage dealt at once to
    // P1 and P4, both within P0's range, triggers it once; dealt to P1 and P2, who isn't, it
    // doesn't, whichever of them is dealt it first.
    for (hit, power) in [([P1, P4], 3), ([P1, P2], 2), ([P2, P1], 2)] {
        let mut t = ranged(5, 1);
        let bard = t.battlefield(P0, "Master of Barbs");
        let giant = t.battlefield(P1, "Hill Giant");
        let damage = hit.map(|p| (giant, Entity::Player(p), 1)).to_vec();
        t.g.deal_damage_batch(damage, false);
        t.g.flush_events();
        t.settle();
        t.resolve_all();
        assert_eq!(t.pt(bard).0, power, "{hit:?}: {}", t.dump_log());
    }
}

#[test]
fn an_attack_matching_an_alternative_of_another_kind_ignores_the_defending_player() {
    cr!("801.7", "508.3a", "603.2");
    interp!("range-combat-trigger-events");
    interp!("range-combat-conditions-combined");
    // GI15 / M4: "Whenever enchanted creature attacks or becomes untapped" on P1's
    // creature, which attacks P2 (out of P0's range). The event matched "attacks", which
    // names the creature alone, whatever the other alternative is: P0 gains 1 life.
    let mut t = ranged(5, 1);
    let bear = bear(&mut t, P1);
    p0_aura(&mut t, "attacks or becomes untapped", 1, bear);
    t.set_step(P1, Step::BeginningOfCombat);
    declare(&mut t, &[(bear, Entity::Player(P2))]);
    go_to(&mut t, Step::DeclareAttackers);
    t.resolve_all();
    assert_eq!(t.life(P0), 21, "{}", t.dump_log());
}

#[test]
fn an_alternative_that_matched_decides_the_parties_cryoshatter() {
    cr!("801.7", "120.1", "510.2", "603.2");
    interp!("range-damage-received-events");
    supported("Cryoshatter");
    ruling!(
        "Cryoshatter",
        "When the enchanted creature becomes tapped or is dealt damage, Cryoshatter’s last ability triggers."
    );
    // P0's Cryoshatter ("When enchanted creature becomes tapped or is dealt damage,
    // destroy it.") on P1's Hill Giant, which blocks a creature of P2's (out of P0's range)
    // attacking P1. The event matched "is dealt damage", whose source isn't part of it,
    // whatever the other alternative ("becomes tapped") is: the ability triggers.
    let mut t = ranged(5, 1);
    let giant = t.battlefield(P1, "Hill Giant");
    let shatter = t.battlefield(P0, "Cryoshatter");
    assert!(t.g.attach(shatter, Entity::Object(giant)));
    t.g.recompute();
    let attacker = bear_of(&mut t, P2);
    t.set_step(P2, Step::BeginningOfCombat);
    declare(&mut t, &[(attacker, Entity::Player(P1))]);
    block(&mut t, P1, &[(giant, attacker)]);
    go_to(&mut t, Step::CombatDamage);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Hill Giant"), "{}", t.dump_log());
}

#[test]
fn narci_sees_the_final_chapter_of_a_saga_owned_outside_range_resolve() {
    cr!("801.7", "801.2", "113.8", "608.2n", "715.2d", "801.10");
    supported("Narci, Fable Singer");
    // P0's Narci ("Whenever the final chapter ability of a Saga you control resolves, each
    // opponent loses X life and you gain X life, where X is that Saga's mana value.")
    // controls a History of Benalia that P2 (out of P0's range) owns. The chapter ability
    // is controlled by P0, which it still is once it has resolved and left the stack: it's
    // judged by its controller, not by the owner of its source.
    let mut t = ranged(5, 1);
    t.battlefield(P0, "Narci, Fable Singer");
    let saga = t.battlefield(P2, "History of Benalia");
    apply(
        &mut t,
        P1,
        Effect::GainControl {
            what: Sel::Target(0),
            who: PlayerRef::Player(P0),
            duration: Duration::Permanent,
        },
        &[saga],
    );
    assert_eq!(t.obj_now(saga).controller, P0);
    t.g.add_counters(Entity::Object(saga), "lore", 3, None);
    t.resolve_all();
    assert_eq!(t.life(P0), 23, "{}", t.dump_log());
    // The opponents within P0's range lost 3 (CR 801.10); P2 didn't.
    assert_eq!((t.life(P1), t.life(P4), t.life(P2)), (17, 17, 20));
}

#[test]
fn narci_sees_the_final_chapter_of_a_saga_that_left_resolve_as_the_saga_last_existed() {
    cr!("801.7", "801.2d", "113.7a", "715.2d", "801.10");
    ruling!(
        "History of Benalia",
        "if the Saga gains or loses counters, or if it leaves the battlefield"
    );
    supported("Narci, Fable Singer");
    supported("History of Benalia");
    // As above, but the Saga is exiled while its final chapter ability is on the stack.
    // The ability still resolves, and the Saga of the event is the Saga as it last existed
    // on the battlefield, under P0's control, not the card in exile, which P2 (out of P0's
    // range) owns: Narci's ability triggers.
    let mut t = ranged(5, 1);
    t.battlefield(P0, "Narci, Fable Singer");
    let saga = t.battlefield(P2, "History of Benalia");
    apply(
        &mut t,
        P1,
        Effect::GainControl {
            what: Sel::Target(0),
            who: PlayerRef::Player(P0),
            duration: Duration::Permanent,
        },
        &[saga],
    );
    // Chapters I and II: two Knights for P0.
    t.g.objects[saga.0 as usize].counters.clear();
    t.g.add_counters(Entity::Object(saga), "lore", 2, None);
    t.resolve_all();
    let knights = t.named_on_battlefield("Knight Token");
    assert_eq!(knights.len(), 2, "{}", t.dump_log());
    // Chapter III triggers; the Saga leaves before it resolves.
    t.g.add_counters(Entity::Object(saga), "lore", 1, None);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.g.move_object(
        saga,
        Zone::Exile,
        mtg_engine::events::MoveCause::Effect,
        Some(P0),
    )
    .unwrap();
    t.g.flush_events();
    assert!(t.in_exile("History of Benalia"));
    t.resolve_all();
    // Chapter III resolved all the same (History of Benalia's ruling): +2/+1.
    for k in knights {
        assert_eq!(t.pt(k), (4, 3));
    }
    // Narci's ability triggered: X is the Saga's mana value, 3.
    assert_eq!(t.life(P0), 23, "{}", t.dump_log());
    assert_eq!((t.life(P1), t.life(P4), t.life(P2)), (17, 17, 20));
}

#[test]
fn merchant_of_venom_a_stolen_creature_sacrificed_is_judged_by_its_controller() {
    cr!("801.7", "801.7a", "603.10a");
    supported("Merchant of Venom");
    // P0's Merchant of Venom ("Whenever a player sacrifices a permanent, put a +1/+1
    // counter on this creature."). P1 (within P0's range) sacrifices a creature that P2
    // (out of it) owns: the sacrifice is judged as the creature last existed on the
    // battlefield, under P1's control, not as the card in P2's graveyard.
    let mut t = ranged(5, 1);
    let merchant = t.battlefield(P0, "Merchant of Venom");
    let stolen = bear_of(&mut t, P2);
    apply(
        &mut t,
        P1,
        Effect::GainControl {
            what: Sel::Target(0),
            who: PlayerRef::You,
            duration: Duration::Permanent,
        },
        &[stolen],
    );
    assert_eq!(t.obj_now(stolen).controller, P1);
    t.g.sacrifice(stolen, P1);
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.counters(merchant, "+1/+1"), 1);
}

#[test]
fn a_coin_flip_won_outside_range_doesnt_trigger_okaun() {
    cr!("801.7", "705.2");
    ruling!(
        "Okaun, Eye of Chaos",
        "only the player who flipped the coin wins or loses the flip"
    );
    supported("Okaun, Eye of Chaos");
    // P0's Okaun ("Whenever a player wins a coin flip, double Okaun's power and toughness
    // until end of turn."). The flipper is the event's only player: a flip P2 (out of P0's
    // range) wins doesn't trigger it, one P1 wins does.
    for (flipper, triggers) in [(P2, false), (P1, true)] {
        let mut t = ranged(5, 1);
        let okaun = t.battlefield(P0, "Okaun, Eye of Chaos");
        // The flipper calls heads (the default answer), and the coin comes up heads.
        t.g.dice.loaded_coins.extend([true]);
        run_effect(
            &mut t,
            flipper,
            None,
            Effect::FlipCoins(Box::new(CoinFlip::new())),
            &[],
        );
        t.settle();
        assert_eq!(t.stack_len(), triggers as usize, "{flipper}");
        t.resolve_all();
        let pt = if triggers { (6, 6) } else { (3, 3) };
        assert_eq!(t.pt(okaun), pt, "{flipper}");
    }
}

#[test]
fn a_crime_committed_outside_range_doesnt_trigger_patrolling_peacemaker() {
    cr!("801.7", "700.13");
    supported("Patrolling Peacemaker");
    // P0's Patrolling Peacemaker ("Whenever an opponent commits a crime, proliferate.").
    // P2 (out of P0's range) targets P3 with Shock: a crime, but not within P0's range. P1
    // targeting P0 is.
    for (criminal, victim, triggers) in [(P2, P3, false), (P1, P0, true)] {
        let mut t = ranged(5, 1);
        let peacemaker = t.battlefield(P0, "Patrolling Peacemaker");
        t.lands(criminal, "Mountain", 1);
        let shock = t.hand(criminal, "Shock");
        t.cast(criminal, shock).target(Entity::Player(victim)).go();
        t.settle();
        assert_eq!(t.g.history.crimes.get(&criminal), Some(&1));
        let peacemakers = super::r603_audit_common::stack_triggers(&t)
            .iter()
            .filter(|s| s.0 == peacemaker)
            .count();
        assert_eq!(peacemakers, triggers as usize, "{criminal}");
    }
}

#[test]
fn a_creature_dying_causes_an_ability_to_trigger_judges_it_as_it_last_existed() {
    cr!("801.7", "801.7a", "603.3b", "603.10a");
    // Range 1 at a table of five: P1 is within P0's range, P2 isn't. P1 controls a Grizzly
    // Bears P2 owns, and it dies: the card in the graveyard is P2's, but the creature that
    // died was P1's (its last known information), within P0's range. P1's "whenever a
    // creature dies" ability triggers, and so does P0's "whenever a creature dying causes
    // a triggered ability to trigger" (MUTATION.md M1).
    use super::r600_common::{gain, trig, CB};
    let mut t = ranged(5, 1);
    let watcher = CB::new("Dying Watcher")
        .creature(1, 1)
        .ability(trig(
            TriggerCond::AbilityTriggered {
                cause: Box::new(TriggerCond::Dies(Filter::creature())),
                source: Filter::Any,
            },
            Body::effect(gain(4)),
        ))
        .build();
    t.custom(P0, watcher, Zone::Battlefield);
    let mourner = custom_card(
        "Mourner",
        "Creature — Human",
        Some((1, 1)),
        "Whenever a creature dies, you gain 1 life.",
    );
    t.custom(P1, mourner, Zone::Battlefield);
    let bears = bear(&mut t, P2);
    run_effect(
        &mut t,
        P1,
        None,
        Effect::GainControl {
            what: Sel::Target(0),
            who: PlayerRef::You,
            duration: Duration::Permanent,
        },
        &[Entity::Object(bears)],
    );
    assert_eq!(t.obj_now(bears).controller, P1);
    t.g.move_object(
        bears,
        Zone::Graveyard(P2),
        events::MoveCause::Effect,
        Some(P1),
    )
    .unwrap();
    t.g.flush_events();
    t.settle();
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P0)), (21, 24), "{}", t.dump_log());
}

#[test]
fn a_batch_matching_different_alternatives_keeps_every_party_unless_each_names_only_its_object() {
    cr!("801.7", "603.2c", "510.2");
    interp!("range-combat-conditions-combined");
    interp!("range-damage-received-events");
    // A hand-built "Whenever one or more creatures deal combat damage to a player or are
    // dealt combat damage, you gain 1 life." (the compiler doesn't read this wording; it's
    // assembled from the compiled "Whenever a creature deals combat damage to a player" and
    // "Whenever a creature is dealt combat damage"). In the pool, the batched alternative
    // lists whose events can fall in one batch don't tell the two apart: their other parties
    // are within range as the events are judged (the creatures Kaya, Spirits' Justice's and
    // Aang, Airbending Master's controller controlled, since the fixes the review of this
    // sample made, `one_or_more_creatures_leaving_are_each_judged_as_they_last_existed`), or
    // the same player as a party that stays (Leyline of Combustion's spell and its
    // controller). P1's Grizzly Bears and Phyrexian Walker (0/3) attack P2, who
    // is out of P0's range; P2's Grizzly Bears block the Walker. The combat damage is one
    // batch with an event for each alternative (the Bears dealing damage to P2, the Walker
    // being dealt damage by P2's Bears), so it records none (`EventInfo::alternative`):
    // since "deals combat damage to a player" names the player, every party stays part of
    // the event, P2 and P2's Bears are out of P0's range, and it doesn't trigger
    // (mutation-2, multiplayer/range.rs `317:35`). When only the Walker is dealt damage,
    // the event matched "is dealt combat damage", whose source isn't part of it, and it
    // triggers.
    let trigger_of = |text: &str| {
        let def = custom_card("Probe", "Enchantment", None, text);
        match &def.faces[0].chars.abilities[0].kind {
            // ("Is dealt damage" is one event however many sources deal it.)
            AbilityKind::Triggered(ta) => match &ta.trigger {
                TriggerCond::Batched { trigger, .. } => (**trigger).clone(),
                t => t.clone(),
            },
            k => panic!("{k:?}"),
        }
    };
    let deals = trigger_of("Whenever a creature deals combat damage to a player, you gain 1 life.");
    let dealt = trigger_of("Whenever a creature is dealt combat damage, you gain 1 life.");
    assert!(
        matches!(deals, TriggerCond::DealsDamage { .. }),
        "{deals:?}"
    );
    assert!(
        matches!(dealt, TriggerCond::IsDealtDamage { .. }),
        "{dealt:?}"
    );
    let mut def = custom_card(
        "Watching Glyph",
        "Enchantment",
        None,
        "Whenever one or more creatures become blocked, you gain 1 life.",
    );
    for a in def.faces[0].chars.abilities.iter_mut() {
        if let AbilityKind::Triggered(ta) = &mut std::sync::Arc::make_mut(a).kind {
            let TriggerCond::Batched { trigger, per } = &ta.trigger else {
                panic!("{:?}", ta.trigger)
            };
            assert!(
                matches!(**trigger, TriggerCond::BecomesBlocked(_)),
                "{trigger:?}"
            );
            ta.trigger = TriggerCond::Batched {
                trigger: Box::new(TriggerCond::AnyOf(vec![deals.clone(), dealt.clone()])),
                per: per.clone(),
            };
        }
    }
    for (with_bears, life) in [(true, 20), (false, 21)] {
        let mut t = ranged(5, 1);
        t.custom(P0, def.clone(), Zone::Battlefield);
        let walker = t.battlefield(P1, "Phyrexian Walker");
        let blocker = bear_of(&mut t, P2);
        let mut attackers = vec![(walker, Entity::Player(P2))];
        if with_bears {
            attackers.push((bear_of(&mut t, P1), Entity::Player(P2)));
        }
        t.set_step(P1, Step::BeginningOfCombat);
        declare(&mut t, &attackers);
        block(&mut t, P2, &[(blocker, walker)]);
        go_to(&mut t, Step::CombatDamage);
        t.resolve_all();
        assert_eq!(t.life(P2), if with_bears { 18 } else { 20 });
        assert_eq!(t.g.obj(t.g.current(walker)).damage, 2);
        assert_eq!(t.life(P0), life, "{}", t.dump_log());
    }
}

/// A Grizzly Bears that P2 (outside P0's range at a table of five with range 1) owns and P1
/// (within it) gives P0 control of.
fn lent_to_p0(t: &mut TestGame) -> ObjectId {
    let lent = bear_of(t, P2);
    apply(
        t,
        P1,
        Effect::GainControl {
            what: Sel::Target(0),
            who: PlayerRef::Player(P0),
            duration: Duration::Permanent,
        },
        &[lent],
    );
    assert_eq!(t.obj_now(lent).controller, P0);
    lent
}

#[test]
fn a_creature_you_control_exiled_or_bounced_is_judged_as_it_last_existed() {
    cr!("801.7", "801.7a", "603.6c", "603.10a");
    supported("Syr Vondam, Sunstar Exemplar");
    supported("Imperial Cosmographer");
    // P0's Syr Vondam ("Whenever another creature you control dies or is put into exile,
    // put a +1/+1 counter on Syr Vondam and you gain 1 life.") and Imperial Cosmographer
    // ("Whenever another creature you control leaves the battlefield without dying, put two
    // +1/+1 counters on this creature."): a creature P0 controls and P2 (out of P0's range)
    // owns leaves the battlefield. As in CR 801.7a's example (Carissa's Extractor Demon
    // triggers "even though the creature is going to a graveyard outside her range"), the
    // leaves-the-battlefield event is judged as the creature last existed, under P0's
    // control: dying, being exiled and being returned to its owner's hand alike. (Until
    // the review of mutation-2's multiplayer/range.rs sample, a zone change's player was
    // the card's owner even for a leaves-the-battlefield ability, so only dying triggered.)
    for (to, vondam, cosmographer) in [
        (Zone::Graveyard(P2), 1, 0),
        (Zone::Exile, 1, 2),
        (Zone::Hand(P2), 0, 2),
    ] {
        let mut t = ranged(5, 1);
        let syr = t.battlefield(P0, "Syr Vondam, Sunstar Exemplar");
        let cosmo = t.battlefield(P0, "Imperial Cosmographer");
        let lent = lent_to_p0(&mut t);
        t.g.move_object(lent, to, events::MoveCause::Effect, Some(P0))
            .unwrap();
        t.g.flush_events();
        t.settle();
        t.resolve_all();
        assert_eq!(t.counters(syr, "+1/+1"), vondam, "{to:?}: {}", t.dump_log());
        assert_eq!(t.life(P0), 20 + vondam as i32, "{to:?}");
        assert_eq!(t.counters(cosmo, "+1/+1"), cosmographer, "{to:?}");
    }
}

#[test]
fn one_or_more_creatures_leaving_are_each_judged_as_they_last_existed() {
    cr!("801.7", "801.7a", "603.2c", "603.10a", "801.10");
    supported("Vraan, Executioner Thane");
    supported("Aang, Airbending Master");
    // P0's Vraan ("Whenever one or more other creatures you control die, each opponent
    // loses 2 life and you gain 2 life. This ability triggers only once each turn."): a
    // creature P0 controls and P2 (out of P0's range) owns dies, alone or with P0's own
    // Grizzly Bears. Each creature of the batch is judged as it last existed, under P0's
    // control (CR 801.7a); until the review of mutation-2's multiplayer/range.rs sample, the
    // batch's creatures were judged as the cards in their owners' graveyards, so neither
    // death triggered it. The opponents within P0's range lose 2 life (CR 801.10).
    for with_own in [false, true] {
        let mut t = ranged(5, 1);
        t.battlefield(P0, "Vraan, Executioner Thane");
        let lent = lent_to_p0(&mut t);
        let mut dying = vec![lent];
        if with_own {
            dying.push(bear_of(&mut t, P0));
        }
        apply(
            &mut t,
            P0,
            Effect::Destroy {
                what: Sel::Target(0),
                no_regen: false,
            },
            &dying,
        );
        t.settle();
        t.resolve_all();
        assert!(t.in_graveyard(P2, "Grizzly Bears"));
        let lives = [P0, P1, P2, P3, P4].map(|p| t.life(p));
        assert_eq!(lives, [22, 18, 20, 20, 18], "{with_own}: {}", t.dump_log());
    }
    // P0's Aang, Airbending Master ("Whenever one or more creatures you control leave the
    // battlefield without dying, you get an experience counter."): the lent creature is
    // returned to P2's hand and P0's own Grizzly Bears is exiled at once, a batch whose
    // events match two of its alternatives (to a hand, to exile), so it records none and
    // every party stays part of the event (`range-combat-conditions-combined`). Every party
    // is within P0's range as the creatures last existed, and it triggers once (before the
    // review's fixes, only the 317:35 mutant of mutation-2's sample made it trigger).
    let mut t = ranged(5, 1);
    t.battlefield(P0, "Aang, Airbending Master");
    let lent = lent_to_p0(&mut t);
    let own = bear_of(&mut t, P0);
    let moves = [(lent, Zone::Hand(P2)), (own, Zone::Exile)]
        .map(|(obj, to)| mtg_engine::replacement::MoveEv {
            obj,
            to,
            pos: LibraryPosition::Top,
            cause: events::MoveCause::Effect,
            by: Some(P0),
            etb: Default::default(),
            source: None,
        })
        .to_vec();
    t.g.move_objects(moves);
    t.g.flush_events();
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.g.player(P0).counter("experience"), 1);
}

#[test]
fn becoming_tapped_ignores_a_player_out_of_range_who_tapped_it() {
    cr!("801.7");
    interp!("range-damage-received-events");
    supported("Royal Decree");
    supported("Cryoshatter");
    // P1's Mountain and enchanted creature are within P0's range; P2, who taps them with
    // Icy Manipulator, isn't. "Whenever a ... Mountain ... becomes tapped" (Royal Decree) and
    // "When enchanted creature becomes tapped" (Cryoshatter) name the permanent alone.
    for tapper in [P1, P2] {
        let mut t = ranged(5, 1);
        t.battlefield(P0, "Royal Decree");
        let bears = bear_of(&mut t, P1);
        let aura = t.battlefield(P0, "Cryoshatter");
        assert!(t.g.attach(aura, Entity::Object(bears)));
        let mountain = t.battlefield(P1, "Mountain");
        t.g.recompute();
        for what in [mountain, bears] {
            let icy = t.battlefield(tapper, "Icy Manipulator");
            t.lands(tapper, "Island", 1);
            t.set_step(tapper, Step::PrecombatMain);
            t.activate(tapper, icy, 0, &[Entity::Object(what)]).unwrap();
            t.resolve_all();
        }
        assert_eq!(t.life(P1), 19, "{tapper:?}: {}", t.dump_log());
        assert!(!t.on_battlefield(bears), "{tapper:?}: {}", t.dump_log());
    }
}

#[test]
fn dealt_at_least_some_damage_ignores_a_source_out_of_range() {
    cr!("801.7");
    interp!("range-damage-received-events");
    // "Whenever enchanted creature is dealt 3 or more damage" on P1's creature, dealt 2 and
    // then 3 damage by a creature of P2's, out of P0's range: the amount names no one.
    let mut t = ranged(5, 1);
    let bears = bear_of(&mut t, P1);
    p0_aura(&mut t, "is dealt 3 or more damage", 1, bears);
    let giant = t.battlefield(P2, "Hill Giant");
    t.g.deal_damage(giant, Entity::Object(bears), 2, false);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    let mut t = ranged(5, 1);
    let bears = bear_of(&mut t, P1);
    p0_aura(&mut t, "is dealt 3 or more damage", 1, bears);
    let giant = t.battlefield(P2, "Hill Giant");
    t.g.deal_damage(giant, Entity::Object(bears), 3, false);
    t.resolve_all();
    assert_eq!(t.life(P0), 21, "{}", t.dump_log());
}

#[test]
fn turned_face_up_and_counters_removed_ignore_a_player_out_of_range() {
    cr!("801.7");
    interp!("range-damage-received-events");
    supported("Aven Farseer");
    // P1's face-down creature turned face up, and a counter removed from P1's creature, by
    // effects of a player within P0's range (P1) or out of it (P2).
    for by in [P1, P2] {
        let mut t = ranged(5, 1);
        let farseer = t.battlefield(P0, "Aven Farseer");
        let watcher = custom_card(
            "Counter Watcher",
            "Enchantment",
            None,
            "Whenever a time counter is removed from a creature, you gain 1 life.",
        );
        t.custom(P0, watcher, Zone::Battlefield);
        let bears = bear_of(&mut t, P1);
        assert!(mtg_engine::facedown::turn_face_down(&mut t.g, bears));
        t.g.recompute();
        assert!(mtg_engine::facedown::turn_face_up_by(&mut t.g, bears, by));
        t.g.settle();
        t.resolve_all();
        assert_eq!(
            t.counters(farseer, counters::PLUS1),
            1,
            "{by:?}: {}",
            t.dump_log()
        );
        let e = Entity::Object(bears);
        t.g.add_counters(e, "time", 1, None);
        assert_eq!(t.g.remove_counters_by(e, "time", 1, Some(by)), 1);
        t.g.settle();
        t.resolve_all();
        assert_eq!(t.life(P0), 21, "{by:?}: {}", t.dump_log());
    }
}

#[test]
fn losing_control_ignores_the_player_out_of_range_who_gained_it() {
    cr!("801.7", "801.7a", "603.10d");
    interp!("range-damage-received-events");
    // "When you lose control of ~" on P0's enchantment, which P1 or P2 (out of P0's range)
    // gains control of by an effect of P1's: the enchantment is judged as it was before, when P0 controlled it.
    for thief in [P1, P2] {
        let mut t = ranged(5, 1);
        let def = custom_card(
            "Guarded Prize",
            "Enchantment",
            None,
            "When you lose control of ~, you gain 3 life.",
        );
        let prize = t.custom(P0, def, Zone::Battlefield);
        run_effect(
            &mut t,
            P1,
            None,
            Effect::GainControl {
                what: Sel::Target(0),
                who: PlayerRef::Player(thief),
                duration: Duration::Permanent,
            },
            &[Entity::Object(prize)],
        );
        assert_eq!(t.obj_now(prize).controller, thief);
        t.resolve_all();
        assert_eq!(t.life(P0), 23, "{thief:?}: {}", t.dump_log());
    }
}

#[test]
fn being_attacked_ignores_an_attacker_out_of_range() {
    cr!("801.7", "508.3b", "801.10");
    interp!("range-combat-trigger-events");
    supported("Curse of Opulence");
    // P0's Curse is on P1, whom P2, out of P0's range, attacks: "Whenever enchanted player is
    // attacked, create a Gold token. Each opponent attacking that player does the same." The
    // condition names P1 alone. P2, whom the ability can't affect, makes no Gold.
    // With a range of two seats P2 is within P0's, and does.
    for (range, theirs) in [(1, 0), (2, 1)] {
        let mut t = ranged(5, range);
        let curse = t.battlefield(P0, "Curse of Opulence");
        assert!(t.g.attach(curse, Entity::Player(P1)));
        let bear = bear(&mut t, P2);
        t.set_step(P2, Step::BeginningOfCombat);
        declare(&mut t, &[(bear, Entity::Player(P1))]);
        t.advance_to(P2, Step::DeclareAttackers);
        t.settle();
        t.resolve_all();
        let gold = |p| {
            let all = t.named_on_battlefield("Gold Token");
            all.iter().filter(|o| t.obj(**o).controller == p).count()
        };
        assert_eq!((gold(P0), gold(P1), gold(P2)), (1, 0, theirs), "{range}");
    }
}
