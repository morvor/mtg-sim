//! CR 603.2, 603.10: what a trigger event tells the ability it triggered ("it", "that
//! player", "that many", the kind of counter, the cause), and when an event matches at
//! all. Tests for the survivors of the triggers.rs mutation run, second half (work item
//! mutation-2): real cards where any has the wording, compiled text on a custom card where
//! none does.

use super::r603_audit_common::{stack_triggers, supported, triggers_of};
use super::r703_common::run_effect;
use super::r800_common::*;
use mtg_engine::ability::*;
use mtg_engine::designations::take_initiative;
use mtg_engine::dice::DieRoll;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// A custom enchantment with the given (compiled) text, on `p`'s battlefield.
fn enchantment(t: &mut TestGame, p: PlayerId, text: &str) -> ObjectId {
    let def = custom_card("Watcher", "Enchantment", None, text);
    t.custom(p, def, Zone::Battlefield)
}

/// A custom 1/1 creature with the given (compiled) text, on `p`'s battlefield.
fn creature(t: &mut TestGame, p: PlayerId, text: &str) -> ObjectId {
    let def = custom_card("Watcher", "Creature — Human", Some((1, 1)), text);
    t.custom(p, def, Zone::Battlefield)
}

/// The triggered abilities on the stack whose source is `src`.
fn triggers_from(t: &TestGame, src: ObjectId) -> usize {
    stack_triggers(t).iter().filter(|s| s.0 == src).count()
}

// ---------------------------------------------------------------------------
// Real cards
// ---------------------------------------------------------------------------

#[test]
fn an_enchanted_creature_blocked_by_an_effect_is_it() {
    cr!("509.1h", "509.3c", "603.2");
    ruling!(
        "Curtain of Light",
        "Curtain of Light does trigger bushido abilities."
    );
    supported("Gift of the Woods");
    supported("Curtain of Light");
    // P0's Grizzly Bears with Gift of the Woods ("Whenever enchanted creature blocks or
    // becomes blocked, it gets +0/+3 until end of turn and you gain 1 life.") attack and
    // aren't blocked; Curtain of Light makes them blocked. "It" is the Bears.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let gift = t.battlefield(P0, "Gift of the Woods");
    assert!(t.g.attach(gift, obj(bears)));
    t.set_step(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(bears, Entity::Player(P1))]);
    go_to(&mut t, Step::DeclareBlockers);
    t.lands(P0, "Plains", 2);
    let curtain = t.hand(P0, "Curtain of Light");
    t.cast(P0, curtain).target(bears).go();
    t.resolve_all();
    assert!(is_blocked(&t, bears));
    assert_eq!(t.pt(bears), (2, 5), "{}", t.dump_log());
    assert_eq!(t.life(P0), 21);
}

#[test]
fn deals_combat_damage_to_a_player_or_planeswalker_ignores_damage_to_a_creature() {
    cr!("510.2", "603.2");
    // Psychic Frog: "Whenever this creature deals combat damage to a player or
    // planeswalker, draw a card."
    supported("Psychic Frog");
    for blocked in [true, false] {
        let mut t = TestGame::new(2);
        let frog = t.battlefield(P0, "Psychic Frog");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let hand = t.hand_size(P0);
        t.set_step(P0, Step::PrecombatMain);
        let blocks: Vec<(ObjectId, ObjectId)> = if blocked { vec![(bears, frog)] } else { vec![] };
        t.attack(&[(frog, Entity::Player(P1))], &blocks);
        t.resolve_all();
        assert_eq!(
            t.hand_size(P0),
            hand + usize::from(!blocked),
            "blocked: {blocked}"
        );
    }
}

#[test]
fn mesmeric_orbs_ability_mills_the_untapped_permanents_controller() {
    cr!("603.2", "502.3", "701.17a");
    ruling!(
        "Mesmeric Orb",
        "those abilities wait to be put on the stack until the upkeep starts"
    );
    supported("Mesmeric Orb");
    // "Whenever a permanent becomes untapped, that permanent's controller mills a card."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mesmeric Orb");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.tap(bears);
    t.advance_to(P1, Step::Upkeep);
    // The ability triggered in the untap step, where no player gets priority, and waited:
    // as the upkeep begins the Bears are untapped and nothing has been milled; the ability
    // is put on the stack now.
    assert!(!t.obj_now(bears).tapped);
    assert_eq!((t.stack_len(), t.graveyard_size(P1)), (0, 0));
    t.settle();
    assert_eq!(triggers_of(&t, "Mesmeric Orb"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!((t.graveyard_size(P1), t.graveyard_size(P0)), (1, 0));
}

#[test]
fn mage_hunter_makes_an_opponent_who_copies_a_spell_lose_life() {
    cr!("707.10", "603.2");
    supported("Mage Hunter");
    supported("Twincast");
    // Mage Hunter: "Whenever an opponent casts or copies an instant or sorcery spell, they
    // lose 1 life." P1 copies P0's Shock with Twincast: P1 casts one spell and copies one.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mage Hunter");
    t.lands(P0, "Mountain", 1);
    t.lands(P1, "Island", 2);
    let shock = t.hand(P0, "Shock");
    let s = t.cast(P0, shock).target(Entity::Player(P1)).go();
    let twincast = t.hand(P1, "Twincast");
    t.cast(P1, twincast).target(s).go();
    // Twincast's copy keeps its target.
    t.answer_yes(P1, false);
    t.resolve_all();
    // Shock and its copy: 4 damage; the two triggered abilities: 2.
    assert_eq!(t.life(P1), 14, "{}", t.dump_log());
}

#[test]
fn taking_the_initiative_isnt_shuffling_a_library() {
    cr!("727.2", "603.2");
    ruling!("Cosi's Trickster", "that specifically contains the word");
    supported("Cosi's Trickster");
    // Cosi's Trickster: "Whenever an opponent shuffles their library, you may put a +1/+1
    // counter on this creature." P0 taking the initiative isn't a shuffle (before
    // Undercity's first room, which shuffles, resolves).
    let mut t = TestGame::new(2);
    let trickster = t.battlefield(P1, "Cosi's Trickster");
    take_initiative(&mut t.g, P0);
    t.g.flush_events();
    t.settle();
    assert!(t.stack_len() >= 1, "the venture into Undercity");
    assert_eq!(triggers_from(&t, trickster), 0, "{}", t.dump_log());
}

#[test]
fn a_lose_control_of_itself_ability_ignores_another_permanent_leaving() {
    cr!("603.6c", "603.10a");
    ruling!(
        "Khârn the Betrayer",
        "You lose control of Khârn the Betrayer when it leaves the battlefield or another player gains control of it."
    );
    supported("Khârn the Betrayer");
    // Sigil of Corruption: "When you lose control of Khârn the Betrayer, draw two cards."
    let mut t = TestGame::new(2);
    let kharn = t.battlefield(P1, "Khârn the Betrayer");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let hand = t.hand_size(P1);
    t.g.destroy(bears, None);
    t.settle();
    assert_eq!(triggers_of(&t, "Khârn the Betrayer"), 0);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand);
    t.g.destroy(kharn, None);
    t.settle();
    assert_eq!(triggers_of(&t, "Khârn the Betrayer"), 1);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand + 2);
}

#[test]
fn multanis_presence_ignores_an_opponents_spell_being_countered() {
    cr!("701.6a", "603.2");
    supported("Multani's Presence");
    // "Whenever a spell you've cast is countered, draw a card." P1's spell isn't one.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Multani's Presence");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Forest", 2);
    t.lands(P0, "Island", 2);
    let bears = t.hand(P1, "Grizzly Bears");
    let s = t.cast(P1, bears).go();
    let counterspell = t.hand(P0, "Counterspell");
    t.cast(P0, counterspell).target(s).go();
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert_eq!(t.hand_size(P0), hand, "{}", t.dump_log());
}

#[test]
fn stolen_uniform_looks_back_at_the_equipment_destroyed_while_attached() {
    cr!("603.10a", "603.4", "603.7c");
    supported("Stolen Uniform");
    // Stolen Uniform: "... Gain control of that Equipment until end of turn. Attach it to
    // the chosen creature. When you lose control of that Equipment this turn, if it's
    // attached to a creature you control, unattach it." The Equipment is destroyed while
    // attached to P0's creature: P0 loses control of it, and as it last existed it was
    // attached to a creature P0 controls, so the ability triggers.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let split = t.battlefield(P1, "Bonesplitter");
    t.lands(P0, "Island", 1);
    let uniform = t.hand(P0, "Stolen Uniform");
    t.cast(P0, uniform).targets(&[obj(bears), obj(split)]).go();
    t.resolve_all();
    assert_eq!(t.obj_now(split).controller, P0);
    assert_eq!(t.obj_now(split).attached_to, Some(obj(bears)));
    t.g.destroy(split, None);
    t.settle();
    assert_eq!(triggers_of(&t, "Stolen Uniform"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Bonesplitter"));
    assert_eq!(t.pt(bears), (2, 2));
}

#[test]
fn angelic_cub_isnt_targeted_for_the_first_time_by_a_second_player() {
    cr!("603.2", "707.10");
    ruling!(
        "Angelic Cub",
        "Angelic Cub's first ability will trigger as long as it hasn't yet been the target of a spell or ability this turn."
    );
    supported("Angelic Cub");
    supported("Twincast");
    // Angelic Cub: "Whenever this creature becomes the target of a spell or ability for the
    // first time each turn, put a +1/+1 counter on it." P1 targets it with Giant Growth;
    // P0 copies that with Twincast, and the copy targets it again (a second time, though
    // by another player).
    let mut t = TestGame::new(2);
    let cub = t.battlefield(P0, "Angelic Cub");
    t.lands(P1, "Forest", 1);
    t.lands(P0, "Island", 2);
    let growth = t.hand(P1, "Giant Growth");
    let s = t.cast(P1, growth).target(cub).go();
    t.settle();
    let twincast = t.hand(P0, "Twincast");
    t.cast(P0, twincast).target(s).go();
    t.answer_yes(P0, false);
    t.resolve_all();
    assert_eq!(t.counters(cub, "+1/+1"), 1, "{}", t.dump_log());
}

// ---------------------------------------------------------------------------
// Compiled text on custom cards (no card in the pool has the wording)
// ---------------------------------------------------------------------------

#[test]
fn a_sacrifice_ability_with_alternatives_isnt_stopped_by_hushbringer() {
    cr!("603.2", "701.21a", "700.4");
    ruling!(
        "Hushbringer",
        "An ability that triggers on an event that causes a creature to die will still trigger."
    );
    supported("Hushbringer");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hushbringer");
    let w = enchantment(
        &mut t,
        P0,
        "Whenever you sacrifice a creature or an opponent sacrifices a creature, you gain 1 life.",
    );
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.sacrifice(bears, P0);
    t.settle();
    assert_eq!(triggers_from(&t, w), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
}

#[test]
fn a_qualified_leaving_alternative_isnt_a_permanent_entering() {
    cr!("603.2", "603.6a", "603.10a");
    interp!("ability-triggered-cause-is-the-event");
    supported("Strict Proctor");
    // The Bears card leaving P0's graveyard matched the ability; the other alternatives
    // (a Goblin entering, ~ attacking) didn't. Its leaving the graveyard isn't a permanent
    // entering, so Strict Proctor doesn't trigger.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Strict Proctor");
    let w = creature(
        &mut t,
        P0,
        "Whenever a creature card leaves your graveyard or a Goblin enters under your control during your turn or ~ attacks, you gain 1 life.",
    );
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Swamp", 4);
    let zombify = t.hand(P0, "Zombify");
    t.cast(P0, zombify).target(bears).go();
    t.resolve();
    assert_eq!(triggers_from(&t, w), 1);
    assert_eq!(triggers_of(&t, "Strict Proctor"), 0, "{}", t.dump_log());
}

#[test]
fn the_first_time_each_turn_an_opponent_does_something_is_counted_for_each_opponent() {
    cr!("603.2", "603.2c");
    // "Whenever an opponent gains life for the first time during each of your turns":
    // each opponent's first time.
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    let w = enchantment(
        &mut t,
        P0,
        "Whenever an opponent gains life for the first time during each of your turns, that player loses 2 life.",
    );
    let gain = |who| Effect::GainLife {
        who: PlayerRef::Player(who),
        n: Value::c(1),
    };
    for p in [P1, P2, P1] {
        run_effect(&mut t, p, None, gain(p), &[]);
    }
    t.settle();
    assert_eq!(triggers_from(&t, w), 2, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P2)), (20, 19));
}

#[test]
fn an_aura_becoming_attached_to_an_opponents_creature_names_that_player() {
    cr!("603.2e", "701.3a");
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P0,
        "Whenever an Aura becomes attached to a creature an opponent controls, that player loses 1 life.",
    );
    let bears = t.battlefield(P1, "Grizzly Bears");
    let aura = t.battlefield(P0, "Pacifism");
    assert!(t.g.attach(aura, obj(bears)));
    t.g.flush_events();
    t.resolve_all();
    assert_eq!(t.life(P1), 19, "{}", t.dump_log());
}

#[test]
fn a_creature_phasing_in_is_it() {
    cr!("702.26c", "603.2");
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P0,
        "Whenever a creature phases in, put a +1/+1 counter on it.",
    );
    let bears = t.battlefield(P1, "Grizzly Bears");
    mtg_engine::keyword_impls::phase_out(&mut t.g, vec![bears]);
    t.g.flush_events();
    t.resolve_all();
    mtg_engine::keyword_impls::phase_in(&mut t.g, bears);
    t.g.flush_events();
    t.resolve_all();
    assert_eq!(t.counters(bears, "+1/+1"), 1, "{}", t.dump_log());
}

#[test]
fn a_creature_phasing_out_is_it_and_its_controller_is_that_player() {
    cr!("702.26b", "603.10b");
    // Two enchantments: one reads the creature ("its controller"), the other the event's
    // player ("that player").
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P0,
        "Whenever a creature phases out, its controller loses 1 life.",
    );
    enchantment(
        &mut t,
        P0,
        "Whenever a creature an opponent controls phases out, that player loses 1 life.",
    );
    let bears = t.battlefield(P1, "Grizzly Bears");
    mtg_engine::keyword_impls::phase_out(&mut t.g, vec![bears]);
    t.g.flush_events();
    t.resolve_all();
    assert_eq!(t.life(P1), 18, "{}", t.dump_log());
}

#[test]
fn a_creature_dealt_excess_damage_names_its_controller() {
    cr!("120.10", "603.2");
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P0,
        "Whenever a creature an opponent controls is dealt excess damage, that player loses 1 life.",
    );
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(bears).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert_eq!(t.life(P1), 19, "{}", t.dump_log());
}

#[test]
fn creatures_attacking_a_player_together_are_those_creatures() {
    cr!("508.3e", "603.2");
    let mut t = TestGame::new(2);
    creature(
        &mut t,
        P0,
        "Whenever two or more creatures you control attack a player, those creatures get +1/+0 until end of turn.",
    );
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    t.attack(&[(a, Entity::Player(P1)), (b, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 14, "{}", t.dump_log());
}

#[test]
fn the_same_number_and_kind_of_counters_as_were_put_on_another_creature() {
    cr!("122.6", "603.2");
    let mut t = TestGame::new(2);
    let w = creature(
        &mut t,
        P0,
        "Whenever one or more counters are put on another creature you control, put the same number and kind of counters on this creature.",
    );
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.add_counters(obj(bears), "+1/+1", 2, None);
    t.resolve_all();
    assert_eq!(t.counters(w, "+1/+1"), 2, "{}", t.dump_log());
}

#[test]
fn a_creature_a_counter_is_removed_from_is_it() {
    cr!("122.1", "603.2");
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P0,
        "Whenever a +1/+1 counter is removed from a creature you control, tap it.",
    );
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.add_counters(obj(bears), "+1/+1", 1, None);
    t.resolve_all();
    t.g.remove_counters(obj(bears), "+1/+1", 1);
    t.g.flush_events();
    t.resolve_all();
    assert!(t.obj_now(bears).tapped, "{}", t.dump_log());
}

#[test]
fn an_opponent_who_expends_is_that_player() {
    cr!("700.14", "603.2");
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P0,
        "Whenever an opponent expends 4, they lose 2 life.",
    );
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 4);
    let giant = t.hand(P1, "Hill Giant");
    t.cast(P1, giant).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 18, "{}", t.dump_log());
}

#[test]
fn a_token_you_create_is_it() {
    cr!("111.2", "603.2");
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P0,
        "Whenever you create a creature token, put a +1/+1 counter on it.",
    );
    t.lands(P0, "Plains", 2);
    let alarm = t.hand(P0, "Raise the Alarm");
    t.cast(P0, alarm).go();
    t.resolve_all();
    let soldiers = t.named_on_battlefield("Soldier Token");
    assert_eq!(soldiers.len(), 2);
    for s in soldiers {
        assert_eq!(t.counters(s, "+1/+1"), 1, "{}", t.dump_log());
    }
}

#[test]
fn a_land_tapped_for_a_type_of_mana_names_the_land_its_mana_and_the_player() {
    cr!("106.12a", "605.1b");
    // "Its controller adds one mana of any type that land produced" reads the land and the
    // mana; "that player adds" reads the player.
    for text in [
        "Whenever a land is tapped for {G}, its controller adds one mana of any type that land produced.",
        "Whenever a player taps a land for {G}, that player adds an additional {G}.",
    ] {
        let mut t = TestGame::new(2);
        enchantment(&mut t, P0, text);
        let forest = t.battlefield(P1, "Forest");
        t.activate(P1, forest, 0, &[]).unwrap();
        t.settle();
        let pool = &t.g.player(P1).mana_pool;
        assert_eq!(pool.count(ManaType::G), 2, "{text}");
        assert_eq!(t.stack_len(), 0, "a mana ability");
    }
}

/// `p` cycles Miscalculation ("Cycling {2}") from their hand.
fn cycle_miscalculation(t: &mut TestGame, p: PlayerId) -> ObjectId {
    t.lands(p, "Island", 2);
    let card = t.hand(p, "Miscalculation");
    t.activate(p, card, 0, &[]).unwrap();
    card
}

#[test]
fn the_card_cycled_is_it_and_its_cycler_is_that_player() {
    cr!("702.29a", "603.2");
    let mut t = TestGame::new(2);
    enchantment(&mut t, P0, "Whenever you cycle a card, exile it.");
    enchantment(
        &mut t,
        P0,
        "Whenever a player cycles a card, that player loses 2 life.",
    );
    cycle_miscalculation(&mut t, P0);
    t.resolve_all();
    assert!(t.in_exile("Miscalculation"), "{}", t.dump_log());
    assert_eq!(t.life(P0), 18);
    cycle_miscalculation(&mut t, P1);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Miscalculation"));
    assert_eq!(t.life(P1), 18);
}

#[test]
fn a_player_who_rolls_a_die_is_that_player() {
    cr!("706.1", "603.2");
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P0,
        "Whenever a player rolls a die, that player loses 1 life.",
    );
    run_effect(
        &mut t,
        P1,
        None,
        Effect::RollDice(Box::new(DieRoll::new(6))),
        &[],
    );
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P0)), (19, 20), "{}", t.dump_log());
}

#[test]
fn an_opponent_who_mills_is_that_player() {
    cr!("701.17a", "603.2");
    let mut t = TestGame::new(2);
    creature(
        &mut t,
        P0,
        "Whenever an opponent discards a card or mills one or more cards, that player loses 1 life.",
    );
    run_effect(
        &mut t,
        P1,
        None,
        Effect::Mill {
            who: PlayerRef::You,
            n: Value::c(2),
        },
        &[],
    );
    t.resolve_all();
    assert_eq!(t.graveyard_size(P1), 2);
    assert_eq!(t.life(P1), 19, "{}", t.dump_log());
}

#[test]
fn a_spell_youve_cast_that_is_countered_is_it() {
    cr!("701.6a", "603.10a");
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P0,
        "Whenever a spell you've cast is countered, return it to your hand.",
    );
    t.lands(P0, "Forest", 2);
    t.lands(P1, "Island", 2);
    let bears = t.hand(P0, "Grizzly Bears");
    let s = t.cast(P0, bears).go();
    let counterspell = t.hand(P1, "Counterspell");
    t.cast(P1, counterspell).target(s).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Grizzly Bears"), "{}", t.dump_log());
}

#[test]
fn that_many_creatures_become_blocked_counts_the_creatures_not_their_blockers() {
    cr!("509.3c", "603.2c");
    // One attacker blocked by two creatures is one creature becoming blocked; two
    // attackers each blocked by one are two.
    let text = "Whenever one or more creatures you control become blocked, draw that many cards.";
    for (attackers, expect) in [(1, 1), (2, 2)] {
        let mut t = TestGame::new(2);
        creature(&mut t, P0, text);
        let a: Vec<ObjectId> = (0..attackers)
            .map(|_| t.battlefield(P0, "Hill Giant"))
            .collect();
        let b1 = t.battlefield(P1, "Grizzly Bears");
        let b2 = t.battlefield(P1, "Grizzly Bears");
        let blocks = if attackers == 1 {
            vec![(b1, a[0]), (b2, a[0])]
        } else {
            vec![(b1, a[0]), (b2, a[1])]
        };
        let hand = t.hand_size(P0);
        t.set_step(P0, Step::BeginningOfCombat);
        declare(
            &mut t,
            &a.iter()
                .map(|x| (*x, Entity::Player(P1)))
                .collect::<Vec<_>>(),
        );
        block(&mut t, P1, &blocks);
        go_to(&mut t, Step::DeclareBlockers);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + expect, "{attackers} attackers");
    }
}
