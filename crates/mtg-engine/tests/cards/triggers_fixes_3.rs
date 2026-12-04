//! Work item triggers-fixes-3 (Dec 4): the two reachable trigger gaps register-sweep-5 handed
//! over. A delayed triggered ability on a "one or more" batch checks its intervening "if" as
//! it would trigger (CR 603.4), and a look-back trigger condition comparing a creature with
//! permanents that stayed sees them as they looked immediately before the event (CR 603.10).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Vigorous Charge: "Kicker {W} ... Target creature gains trample until end of turn. Whenever
/// that creature deals combat damage this turn, if this spell was kicked, you gain life equal
/// to that damage." Cast unkicked, its delayed ability doesn't trigger when the creature
/// deals combat damage (CR 603.4: "The ability triggers only if it is; otherwise it does
/// nothing."): nothing goes on the stack. Before the fix the "if" was only in its body, so
/// the ability went on the stack and did nothing as it resolved.
#[test]
fn unkicked_vigorous_charges_delayed_ability_doesnt_trigger() {
    cr!("603.4", "702.33d");
    ruling!(
        "Vigorous Charge",
        "If a spell's kicker cost was paid, the spell is \"kicked.\""
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P0, "Forest", 1);
    let charge = t.hand(P0, "Vigorous Charge");
    t.cast(P0, charge)
        .target(Entity::Object(bears))
        .kicked(false)
        .go();
    t.resolve_all();
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bears, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::CombatDamage);
    assert_eq!(t.life(P1), 18);
    t.settle();
    assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
    assert_eq!(t.life(P0), 20);
}

/// The same, kicked: the delayed ability triggers (the "if" holds as it triggers and as it
/// resolves) and P0 gains life equal to the damage.
#[test]
fn kicked_vigorous_charges_delayed_ability_triggers_and_gains_the_damage() {
    cr!("603.4", "702.33d");
    ruling!(
        "Vigorous Charge",
        "If a spell's kicker cost was paid, the spell is \"kicked.\""
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Plains", 1);
    let charge = t.hand(P0, "Vigorous Charge");
    t.cast(P0, charge)
        .target(Entity::Object(bears))
        .kicked(true)
        .go();
    t.resolve_all();
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bears, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.life(P0), 22);
}

/// A copy of a kicked Vigorous Charge (Twincast: "Copy target instant or sorcery spell. You
/// may choose new targets for the copy.") is kicked too, so its delayed ability's "if" holds
/// as it triggers: both delayed abilities trigger when the creature deals combat damage, and
/// P0 gains the damage twice.
#[test]
fn a_copy_of_a_kicked_vigorous_charge_is_kicked_as_its_delayed_ability_triggers() {
    cr!("603.4", "702.33d", "707.10");
    ruling!(
        "Vigorous Charge",
        "If you copy a kicked spell on the stack, the copy is also kicked."
    );
    ruling!(
        "Twincast",
        "effects based on any alternative or additional costs that were paid for the original spell are copied as though those same costs were paid for the copy"
    );
    ruling!(
        "Twincast",
        "The copy will have the same targets as the spell it's copying unless you choose new ones."
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Plains", 1);
    t.lands(P0, "Island", 2);
    let charge = t.hand(P0, "Vigorous Charge");
    let spell = t
        .cast(P0, charge)
        .target(Entity::Object(bears))
        .kicked(true)
        .go();
    let twin = t.hand(P0, "Twincast");
    t.cast(P0, twin).target(spell).go();
    t.resolve_all();
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bears, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(t.stack_len(), 2, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.life(P0), 24);
}

/// Kraven the Hunter: "Whenever a creature an opponent controls with the greatest power among
/// creatures that player controls dies, draw a card and put a +1/+1 counter on Kraven the
/// Hunter." P1 controls Lord of Atlantis (2/2, "Other Merfolk get +1/+1 and have
/// islandwalk."), Coral Merfolk (2/1, a 3/2 with the Lord) and Grizzly Bears (2/2). The Lord
/// and the Bears die at once and the Coral Merfolk stays. Immediately before the event the
/// Merfolk had 3 power, more than either, so neither had the greatest power among P1's
/// creatures and the ability doesn't trigger (CR 603.10: "using ... the appearance of objects
/// immediately prior to the event"). Before the fix the Merfolk was seen as it is after the
/// event (2 power, without the Lord), and the ability triggered twice, for the Lord and the
/// Bears, each tied for the greatest. Kraven has no rulings.
#[test]
fn kraven_sees_a_surviving_creature_as_the_dying_lord_pumped_it() {
    cr!("603.10", "603.10a");
    interp!("lookback-intervening-if-sees-the-board-before");
    let mut t = TestGame::new(2);
    let kraven = t.battlefield(P0, "Kraven the Hunter");
    let lord = t.battlefield(P1, "Lord of Atlantis");
    let merfolk = t.battlefield(P1, "Coral Merfolk");
    let bears = t.battlefield(P1, "Grizzly Bears");
    assert_eq!(t.pt(merfolk), (3, 2));
    let hand = t.hand_size(P0);
    t.g.destroy_all(vec![lord, bears], None, false);
    t.settle();
    assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
    assert_eq!(t.pt(merfolk), (2, 1));
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand);
    assert_eq!(t.counters(kraven, "+1/+1"), 0);
}

/// The control case: the same deaths without the Lord's pump mattering. P1's Bears (2/2) and
/// Lord (2/2) die and the Coral Merfolk, not a creature the Lord pumped more than the others
/// would need, is replaced by Llanowar Elves (1/1): the Bears and the Lord had the greatest
/// power (tied) immediately before the event, so the ability triggers for each.
#[test]
fn kraven_triggers_for_each_creature_tied_for_the_greatest_power_dying() {
    cr!("603.10", "603.10a");
    let mut t = TestGame::new(2);
    let kraven = t.battlefield(P0, "Kraven the Hunter");
    let lord = t.battlefield(P1, "Lord of Atlantis");
    t.battlefield(P1, "Llanowar Elves");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let hand = t.hand_size(P0);
    t.g.destroy_all(vec![lord, bears], None, false);
    t.settle();
    assert_eq!(t.stack_len(), 2, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 2);
    assert_eq!(t.counters(kraven, "+1/+1"), 2);
}

/// Kraven the Hunter (as above) and Austere Command, cast with "Destroy all creatures with
/// mana value 3 or less." and "Destroy all creatures with mana value 4 or greater.": the
/// modes happen one after the other (CR 608.2c), and the first mode's deaths are checked for
/// triggers before the second happens, so Lord of Atlantis, Grizzly Bears and Kraven die
/// while Headwater Sentries (a 2/5 Merfolk, a 3/6 with the Lord) stays, and the Sentries dies
/// by the later mode. Immediately before the first deaths the Sentries had 3 power, more than
/// the Lord's and the Bears' 2 (CR 603.10: "the appearance of objects immediately prior to the
/// event"), so Kraven's ability, which looks back at its own death with them (CR 603.10a),
/// doesn't trigger; and it doesn't see the Sentries die by the later mode (Austere Command's
/// ruling). Before the fix the Sentries was seen as it is after the first mode (2 power,
/// without the Lord), and the ability triggered for the Lord and the Bears.
#[test]
fn kraven_sees_a_creature_destroyed_by_a_later_mode_as_it_was_before_the_first() {
    cr!("603.10", "603.10a", "608.2c", "700.2");
    interp!("lookback-intervening-if-sees-the-board-before");
    ruling!(
        "Austere Command",
        "Each of the chosen modes happens sequentially. If a permanent has an ability that triggers whenever it or another permanent is destroyed, it will see permanents destroyed at the same time as it or before it, but not permanents destroyed by later modes."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kraven the Hunter");
    t.battlefield(P1, "Lord of Atlantis");
    t.battlefield(P1, "Grizzly Bears");
    let sentries = t.battlefield(P1, "Headwater Sentries");
    assert_eq!(t.pt(sentries), (3, 6));
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P0, "Plains", 6);
    let command = t.hand(P0, "Austere Command");
    let hand = t.hand_size(P0);
    t.cast(P0, command).modes(&[2, 3]).go();
    t.resolve();
    t.settle();
    assert!(!t.on_battlefield(sentries));
    assert!(t.named_on_battlefield("Kraven the Hunter").is_empty());
    assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), hand - 1, "{}", t.dump_log());
}

/// The same comparison when the creature that stayed leaves in a later batch of the same
/// events, before triggers are checked: one atomic action destroys Lord of Atlantis and
/// Grizzly Bears, ends the batch (as an "instead" instruction in the middle of an event
/// does), and destroys Headwater Sentries. Kraven, which stays, looks back at the first
/// deaths with the Sentries as it was immediately before them (3 power, with the Lord; CR
/// 603.10), not as it last existed when it left (2 power, without the Lord), so the ability
/// triggers only for the Sentries' own death. Before the fix it was seen as it last existed,
/// and the ability triggered for the Lord and the Bears too.
#[test]
fn kraven_sees_a_creature_leaving_in_a_later_batch_as_it_was_before_the_first() {
    cr!("603.10", "603.10a");
    interp!("lookback-intervening-if-sees-the-board-before");
    let mut t = TestGame::new(2);
    let kraven = t.battlefield(P0, "Kraven the Hunter");
    let lord = t.battlefield(P1, "Lord of Atlantis");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let sentries = t.battlefield(P1, "Headwater Sentries");
    assert_eq!(t.pt(sentries), (3, 6));
    let hand = t.hand_size(P0);
    t.g.atomically(|g| {
        g.destroy_all(vec![lord, bears], None, false);
        g.end_event_batch();
        g.destroy_all(vec![sentries], None, false);
    });
    t.g.flush_events();
    assert_eq!(t.g.obj(sentries).power(), 2, "its last known information");
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(t.counters(kraven, "+1/+1"), 1);
}

/// (Review.) A permanent that left in a later batch of the same events is seen, by an ability
/// looking back at an earlier batch, as it was immediately before that batch, and as the
/// object that left: with its last known status, still attacking. A custom enchantment,
/// "Whenever a creature dies, if you control an attacking creature, you gain 1 life.", and
/// P0's Grizzly Bears attacking: one atomic action destroys P1's Llanowar Elves, ends the batch
/// (as an "instead" instruction in the middle of an event does), and destroys the Bears.
/// Immediately before the Elves died P0 controlled the attacking Bears (CR 603.10: "the
/// appearance of objects immediately prior to the event"), so the ability triggers for the
/// Elves, and again for the Bears (attacking as they last existed, CR 603.10a); each checks
/// the "if" again as it resolves (CR 603.4), when P0 controls no attacking creature, and does
/// nothing. Before the review the Bears, swapped in for the Elves' look-back with their
/// appearance, were no longer the object that left (live, without their last known
/// information), so their combat status was read from the combat they had been removed from:
/// not attacking, and the ability didn't trigger for the Elves.
#[test]
fn a_creature_leaving_in_a_later_batch_is_still_attacking_for_the_look_back() {
    cr!("603.4", "603.10", "603.10a");
    interp!("lookback-intervening-if-sees-the-board-before");
    let watcher = crate::basic_effects_common::oracle_card(
        "Attack Watcher",
        "Enchantment",
        "Whenever a creature dies, if you control an attacking creature, you gain 1 life.",
    );
    let mut t = TestGame::new(2);
    t.custom(P0, watcher, mtg_engine::object::Zone::Battlefield);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P1, "Llanowar Elves");
    t.advance_to(P0, Step::PrecombatMain);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bears, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.settle();
    assert!(t.g.is_attacking(bears));
    let life = t.life(P0);
    t.g.atomically(|g| {
        g.destroy_all(vec![elves], None, false);
        g.end_event_batch();
        g.destroy_all(vec![bears], None, false);
    });
    t.g.flush_events();
    t.settle();
    assert_eq!(t.stack_len(), 2, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.life(P0), life);
}
