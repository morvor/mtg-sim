//! Teferi's Reproach ("Choose target opponent. Until that player's next turn, they gain
//! protection from everything and their life total can't change. All nonland permanents they
//! control phase out."): its rulings (batches P124, P125), each played with P1 as the
//! target opponent of P0's Reproach. The grammar's own tests are in
//! `tests/cards/combat_7.rs`.

use crate::r_p124_common::*;
use crate::r_s02_common::can_attack;
use crate::r_s06_common::attached_to;
use crate::r_s30_common::damage_events;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const REPROACH: &str = "Teferi's Reproach";
const AT_P1: [Entity; 1] = [Entity::Player(P1)];

/// P0 casts Teferi's Reproach targeting P1, and everything on the stack resolves.
fn reproach(t: &mut TestGame) {
    cast_resolve(t, P0, REPROACH, &AT_P1);
}

/// Whether `p` could be the target of a Lightning Bolt `by` casts now.
fn can_bolt(t: &mut TestGame, by: PlayerId, p: PlayerId) -> bool {
    lands_for_cost(t, by, "Lightning Bolt");
    let bolt = t.hand(by, "Lightning Bolt");
    let from = t.asked().len();
    let ok = t.cast_with(by, bolt, &[Entity::Player(p)]).is_ok();
    let on_it = t.offered_since(from).iter().any(|(_, d)| match d {
        Decision::ChooseTargets { candidates, .. } => candidates.contains(&Entity::Player(p)),
        _ => false,
    });
    t.clear_answers();
    ok && on_it
}

#[test]
fn creatures_that_phase_in_can_attack_and_use_tap_abilities_that_turn() {
    cr!("702.26a", "702.26d", "302.6");
    ruling!(
        "Teferi's Reproach",
        "Any creatures that phase in under their control as their next untap step begins will be able to attack and pay a cost of {T} during that turn."
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    // "{T}: This creature deals 1 damage to any target."
    let sorcerer = t.battlefield_sick(P1, "Prodigal Sorcerer");
    reproach(&mut t);
    assert!(phased_out(&t, bears) && phased_out(&t, sorcerer));
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!phased_out(&t, bears) && !phased_out(&t, sorcerer));
    assert!(can_activate(&mut t, P1, sorcerer));
    t.advance_to(P1, Step::BeginningOfCombat);
    assert!(can_attack(&mut t, bears) && can_attack(&mut t, sorcerer));
}

#[test]
fn what_is_attached_to_a_permanent_phases_out_and_in_with_it() {
    cr!("702.26g", "702.26h", "702.26d");
    ruling!(
        "Teferi's Reproach",
        "Each Aura and Equipment that phases out attached to a permanent that's phasing out phases in with that permanent and is still attached to it."
    );
    // P1's Bears wears P1's Bonesplitter (which would also phase out directly) and P0's
    // Pacifism (which P1 doesn't control: it phases out only with the Bears).
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let splitter = attach_new(&mut t, P1, "Bonesplitter", bears);
    let pacifism = attach_new(&mut t, P0, "Pacifism", bears);
    let all = [bears, splitter, pacifism];
    reproach(&mut t);
    for x in all {
        assert!(phased_out(&t, x));
    }
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    for x in all {
        assert!(!phased_out(&t, x));
    }
    for x in [splitter, pacifism] {
        assert_eq!(attached_to(&t, x), Some(Entity::Object(bears)));
    }
}

#[test]
fn an_event_replaced_by_gaining_life_is_replaced_by_nothing() {
    cr!("614.1a", "614.6", "614.11", "614.17");
    ruling!(
        "Teferi's Reproach",
        "Effects that replace an event with having that player gain life (like Words of Worship's effect does) or having them lose life will apply and end up replacing the event with nothing."
    );
    // Words of Worship: "{1}: The next time you would draw a card this turn, you gain 5
    // life instead."
    let mut t = TestGame::new(2);
    let words = t.battlefield(P1, "Words of Worship");
    t.lands(P1, "Wastes", 1);
    t.activate(P1, words, 0, &[]).unwrap();
    t.resolve();
    reproach(&mut t);
    t.g.draw_cards(P1, 1);
    assert_eq!(t.hand_size(P1), 0, "the draw was replaced");
    assert_eq!(t.life(P1), 20);
    t.g.draw_cards(P1, 1);
    assert_eq!(t.hand_size(P1), 1, "used up");
}

#[test]
fn a_replacement_of_that_player_gaining_life_cant_apply() {
    cr!("119.7", "614.17c");
    ruling!(
        "Teferi's Reproach",
        "Effects that would replace having that player gain life with some other event won't be able to be applied because it's impossible for them to gain life. The same is true for effects that would replace having them lose life with some other event."
    );
    // Lich (P1's, there only after the Reproach): "If you would gain life, draw that many
    // cards instead."
    let mut t = TestGame::new(2);
    reproach(&mut t);
    t.battlefield(P1, "Lich");
    t.g.gain_life(P1, 3);
    t.settle();
    assert_eq!(t.hand_size(P1), 0, "no cards drawn");
    assert_eq!(t.life(P1), 20);
}

#[test]
fn a_spell_on_the_stack_loses_that_player_as_a_target() {
    cr!("702.16b", "608.2b");
    ruling!(
        "Teferi's Reproach",
        "Gaining protection from everything causes a spell or ability on the stack to have an illegal target if it targets that player. As a spell or ability tries to resolve, if all its targets are illegal, that spell or ability doesn't resolve and none of its effects happen, including effects unrelated to the target. If at least one target is still legal, the spell or ability does as much as it can to the remaining legal targets, and its other effects still happen."
    );
    // Electrolyze: "deals 2 damage divided as you choose among one or two targets. Draw a
    // card."
    for both in [false, true] {
        let mut t = TestGame::new(3);
        let elves = t.battlefield(P2, "Llanowar Elves");
        let targets: Vec<Entity> = if both {
            vec![Entity::Player(P1), Entity::Object(elves)]
        } else {
            vec![Entity::Player(P1)]
        };
        lands_for_cost(&mut t, P0, "Electrolyze");
        let electrolyze = t.hand(P0, "Electrolyze");
        t.answer_targets(P0, &targets);
        if both {
            t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1, 1]));
        }
        t.cast(P0, electrolyze).go();
        reproach(&mut t);
        assert_eq!(t.life(P1), 20);
        assert_eq!(t.on_battlefield(elves), !both);
        assert_eq!(
            t.hand_size(P0),
            usize::from(both),
            "drew only if it resolved"
        );
    }
}

#[test]
fn a_cost_of_that_player_gaining_life_cant_be_paid() {
    cr!("119.7", "118.3");
    ruling!(
        "Teferi's Reproach",
        "If a cost includes causing that player to gain life (like the alternative cost of an opponent's Invigorate does), that cost can't be paid."
    );
    // P0's Invigorate: "If you control a Forest, rather than pay this spell's mana cost,
    // you may have an opponent gain 3 life." P1 is P0's only opponent.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    t.battlefield(P0, "Grizzly Bears");
    let invigorate = t.hand(P0, "Invigorate");
    let free = |t: &mut TestGame| {
        t.g.turn.priority = Some(P0);
        t.g.legal_actions(P0).iter().any(|a| {
            matches!(a, Action::Cast { card, method: CastMethod::Alternative(_) } if *card == invigorate)
        })
    };
    assert!(free(&mut t));
    reproach(&mut t);
    assert!(!free(&mut t));
}

#[test]
fn a_token_phases_in_as_its_controllers_next_untap_step_begins() {
    cr!("702.26a", "702.26d");
    ruling!(
        "Teferi's Reproach",
        "If a token is phased out, it will phase in as its controller's next untap step begins."
    );
    let mut t = TestGame::new(3);
    let token = create_token(&mut t, P1, "Servo");
    reproach(&mut t);
    t.settle();
    assert!(phased_out(&t, token) && t.on_battlefield(token));
    // It isn't affected by P0's own untap steps, only P1's: P1 is next in turn order.
    t.advance_to(P0, Step::End);
    assert!(phased_out(&t, token));
    t.advance_to(P1, Step::Upkeep);
    assert!(!phased_out(&t, token) && t.on_battlefield(token));
}

#[test]
fn that_players_life_total_isnt_exchanged() {
    cr!("119.7", "119.8", "701.12a", "701.12c");
    ruling!(
        "Teferi's Reproach",
        "If an effect would cause that player to exchange life totals with another player, the exchange won't happen. Neither player's life total changes."
    );
    // Cast in P1's upkeep, it lasts until P1's turn after this one. P1 then uses a Magus of
    // the Mirror ("{T}, Sacrifice this creature: Exchange life totals with target opponent.
    // Activate only during your upkeep.").
    for (p1, p0) in [(5, 12), (12, 5)] {
        let mut t = TestGame::new(2);
        set_life(&mut t, P1, p1);
        set_life(&mut t, P0, p0);
        t.set_step(P1, Step::Upkeep);
        reproach(&mut t);
        let magus = t.battlefield(P1, "Magus of the Mirror");
        t.activate(P1, magus, 0, &[Entity::Player(P0)]).unwrap();
        t.resolve_all();
        assert!(t.in_graveyard(P1, "Magus of the Mirror"));
        assert_eq!((t.life(P1), t.life(P0)), (p1, p0));
    }
}

#[test]
fn that_players_life_total_isnt_set() {
    cr!("119.5", "614.17", "101.3");
    ruling!(
        "Teferi's Reproach",
        "If an effect would set that player's life total to a certain number that's different than their current life total, that part of the effect won't do anything."
    );
    // Repay in Kind: "Each player's life total becomes the lowest life total among all
    // players."
    let mut t = TestGame::new(3);
    set_life(&mut t, P2, 5);
    reproach(&mut t);
    cast_resolve(&mut t, P0, "Repay in Kind", &[]);
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (5, 20, 5));
    // Arbiter of Knollridge: "each player's life total becomes the highest life total among
    // all players."
    let mut t = TestGame::new(3);
    set_life(&mut t, P2, 30);
    reproach(&mut t);
    cast_resolve(&mut t, P0, "Arbiter of Knollridge", &[]);
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (30, 20, 30));
}

/// P1 takes P0's Grizzly Bears with Act of Treason on P1's turn; then P0 casts Teferi's
/// Reproach on P1, which phases it out.
fn stolen_bears_phased_out(players: usize) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(players);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(&mut t, P1, "Act of Treason", &[Entity::Object(bears)]);
    assert_eq!(t.obj_now(bears).controller, P1);
    reproach(&mut t);
    assert!(phased_out(&t, bears));
    (t, bears)
}

#[test]
fn a_stolen_permanent_phases_in_at_that_players_untap_step_under_its_owner() {
    cr!("702.26a", "702.26f", "702.26n", "800.4a");
    ruling!(
        "Teferi's Reproach",
        "If the target player gains control of another player's permanent and it phases out, if the duration of the control-change effect expires before it phases in, that permanent phases in under that other player's control as the target player's next untap step begins. If the target player leaves the game before their next untap step, it phases in as the next untap step begins after their turn would have begun."
    );
    let (mut t, bears) = stolen_bears_phased_out(2);
    // Act of Treason ends this turn, but P0's untap step isn't when the Bears phases in.
    t.advance_to(P0, Step::Upkeep);
    assert!(phased_out(&t, bears));
    t.advance_to(P1, Step::Upkeep);
    t.g.recompute();
    assert!(!phased_out(&t, bears));
    assert_eq!(t.obj_now(bears).controller, P0);
    // P1 leaves the game in P2's turn: P1's next turn would begin after P0's, so the Bears
    // phases in during P2's untap step after that.
    let (mut t, bears) = stolen_bears_phased_out(3);
    t.advance_to(P2, Step::Upkeep);
    t.g.lose_game(P1);
    t.settle();
    assert!(phased_out(&t, bears));
    t.advance_to(P0, Step::Upkeep);
    assert!(phased_out(&t, bears));
    t.advance_to(P2, Step::Upkeep);
    t.g.recompute();
    assert!(!phased_out(&t, bears));
    assert_eq!(t.obj_now(bears).controller, P0);
}

#[test]
fn with_that_players_untap_step_skipped_only_the_phasing_waits() {
    cr!("702.26m", "611.2a", "614.10");
    ruling!(
        "Teferi's Reproach",
        "If the target player's untap step is somehow skipped as their next turn begins, their phased-out permanents won't phase in until the next untap step they actually have, but they'll no longer have protection from everything and their life total can change again."
    );
    // P0's Stasis: "Players skip their untap steps."
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let stasis = t.battlefield(P0, "Stasis");
    reproach(&mut t);
    assert!(!can_bolt(&mut t, P0, P1));
    t.advance_to(P1, Step::Upkeep);
    assert!(phased_out(&t, bears));
    assert!(can_bolt(&mut t, P0, P1));
    t.resolve();
    assert_eq!(t.life(P1), 17);
    destroy(&mut t, stasis);
    t.advance_to(P0, Step::Upkeep);
    assert!(phased_out(&t, bears));
    t.advance_to(P1, Step::Upkeep);
    assert!(!phased_out(&t, bears));
}

#[test]
fn nothing_else_is_prevented() {
    cr!("702.16b", "702.16e", "508.1b");
    ruling!(
        "Teferi's Reproach",
        "Nothing other than the specified events are prevented or illegal. An effect that doesn't target a player with protection from everything could still cause them to discard cards, for example. Creatures can still attack a player while they have protection from everything, although combat damage that they would deal to that player will be prevented."
    );
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    for _ in 0..3 {
        t.hand(P1, "Grizzly Bears");
    }
    reproach(&mut t);
    // "Each opponent discards two cards."
    cast_resolve(&mut t, P0, "Unnerve", &[]);
    assert_eq!(t.hand_size(P1), 1);
    t.advance_to(P0, Step::BeginningOfCombat);
    assert!(can_attack(&mut t, giant));
    t.attack(&[(giant, Entity::Player(P1))], &[]);
    assert!(damage_events(&t).is_empty(), "prevented");
    assert_eq!(t.life(P1), 20);
}

#[test]
fn damage_that_cant_be_prevented_has_its_other_effects() {
    cr!("702.16e", "615.12", "119.8", "702.15b", "702.90b");
    ruling!(
        "Teferi's Reproach",
        "Protection from everything will usually prevent damage if it would be dealt to that player, but some damage can't be prevented. In this case, because their life total also can't change, that damage has any other effects that it may have aside from causing them to lose that much life (such as effects from lifelink or infect) and triggers and effects can see that damage was dealt even though their life total didn't change."
    );
    let mut t = TestGame::new(2);
    let nighthawk = t.battlefield(P0, "Vampire Nighthawk");
    let elf = t.battlefield(P0, "Glistener Elf");
    reproach(&mut t);
    // "Damage can't be prevented this turn."
    cast_resolve(&mut t, P0, "Unstable Footing", &[]);
    t.attack(
        &[(nighthawk, Entity::Player(P1)), (elf, Entity::Player(P1))],
        &[],
    );
    let dealt: u32 = damage_events(&t)
        .iter()
        .filter(|(_, to, _, combat)| *to == Entity::Player(P1) && *combat)
        .map(|(_, _, n, _)| *n)
        .sum();
    assert_eq!(dealt, 3);
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.life(P0), 22, "lifelink");
    assert_eq!(
        t.g.player(P1).counter(mtg_engine::types::counters::POISON),
        1,
        "infect"
    );
}

#[test]
fn spells_that_would_change_that_players_life_total_still_resolve() {
    cr!("101.3", "614.17", "608.2c");
    ruling!(
        "Teferi's Reproach",
        "Spells and abilities that would normally cause that player to gain or lose life still resolve while their life total can't change, but the life-gain or life-loss part simply has no effect."
    );
    release_note!("Teferi's Reproach", "9829afa1");
    // Siege Rhino: "each opponent loses 3 life and you gain 3 life." P1's Lightning Helix:
    // "deals 3 damage to any target and you gain 3 life."
    let mut t = TestGame::new(3);
    reproach(&mut t);
    cast_resolve(&mut t, P0, "Siege Rhino", &[]);
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (23, 20, 17));
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_resolve(&mut t, P1, "Lightning Helix", &[Entity::Object(bears)]);
    assert!(!t.on_battlefield(bears));
    assert_eq!(t.life(P1), 20);
}

#[test]
fn that_player_cant_pay_life_other_than_zero() {
    cr!("119.4", "119.8", "107.3a");
    ruling!(
        "Teferi's Reproach",
        "The affected player can't pay a cost that includes the payment of any amount of life other than 0 life."
    );
    // P1's Toxic Deluge ("As an additional cost to cast this spell, pay X life."), on the
    // turn in which P0's Reproach was cast in P1's upkeep.
    for x in [1, 0] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::Upkeep);
        reproach(&mut t);
        t.advance_to(P1, Step::PrecombatMain);
        lands_for_cost(&mut t, P1, "Toxic Deluge");
        let deluge = t.hand(P1, "Toxic Deluge");
        let cast = t.cast(P1, deluge).x(x).try_go();
        assert_eq!(cast.is_ok(), x == 0, "X={x}");
        assert_eq!(t.life(P1), 20);
    }
    // P0 isn't affected.
    let mut t = TestGame::new(2);
    reproach(&mut t);
    lands_for_cost(&mut t, P0, "Toxic Deluge");
    let deluge = t.hand(P0, "Toxic Deluge");
    assert!(t.cast(P0, deluge).x(1).try_go().is_ok());
    assert_eq!(t.life(P0), 19);
}

#[test]
fn phased_out_permanents_do_nothing_and_cant_be_chosen() {
    cr!("702.26b", "702.26d");
    release_note!("Teferi's Reproach", "5b130826");
    // P1's Glorious Anthem ("Creatures you control get +1/+1") and Underworld Dreams
    // ("Whenever an opponent draws a card, this enchantment deals 1 damage to that player").
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Glorious Anthem");
    t.battlefield(P1, "Underworld Dreams");
    let forest = t.battlefield(P1, "Forest");
    let giant = t.battlefield(P0, "Hill Giant");
    reproach(&mut t);
    assert!(!phased_out(&t, forest), "nonland permanents only");
    assert!(!phased_out(&t, giant), "that player's only");
    let late = t.battlefield(P1, "Centaur Courser");
    t.g.recompute();
    assert_eq!(t.pt(late), (3, 3), "no Anthem");
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_eq!(t.stack_len(), 0, "no trigger");
    lands_for_cost(&mut t, P0, "Murder");
    let murder = t.hand(P0, "Murder");
    let from = t.asked().len();
    let _ = t.cast_with(P0, murder, &[Entity::Object(bears)]);
    let offered = crate::r_s02_common::target_candidates(&t, P0, from);
    assert!(!offered.is_empty());
    assert!(offered.iter().all(|c| !c.contains(&Entity::Object(bears))));
    t.clear_answers();
    t.g.stack.clear();
    // Only the Courser could block.
    t.advance_to(P0, Step::BeginningOfCombat);
    attack_with(&mut t, &[(giant, Entity::Player(P1))]);
    assert!(legal_blocks(&mut t, P1, &[(late, giant)]));
    assert!(!legal_blocks(&mut t, P1, &[(bears, giant)]));
}

#[test]
fn protection_from_everything_means_three_things() {
    cr!("702.16b", "702.16c", "702.16e", "702.16j", "704.5m", "303.4c");
    release_note!("Teferi's Reproach", "b2c2a043");
    let mut t = TestGame::new(2);
    let curse = attach_new(&mut t, P0, "Curse of Vitality", Entity::Player(P1));
    let giant = t.battlefield(P0, "Hill Giant");
    reproach(&mut t);
    // An Aura can't be attached to the player: P0's own Curse (which didn't phase out, as P1
    // doesn't control it) is put into the graveyard.
    assert!(!t.on_battlefield(curse));
    let other = t.battlefield(P0, "Curse of Vitality");
    assert!(!mtg_engine::attach::can_attach(
        &t.g,
        other,
        Entity::Player(P1)
    ));
    // Neither player can target them, themselves included.
    assert!(!can_bolt(&mut t, P0, P1));
    assert!(!can_bolt(&mut t, P1, P1));
    // Damage is prevented, combat damage or not.
    t.g.stack.clear();
    t.g.deal_damage(giant, Entity::Player(P1), 5, false);
    assert_eq!(t.life(P1), 20);
}
