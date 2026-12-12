//! A player who can't be attacked ([`GameRule::PlayersCantBeAttacked`]): a restriction on
//! the declaration of attackers (CR 508.1b-c), as a static ability ("You can't be
//! attacked [except by ...]") and as a resolved effect for a duration, for "you" or another
//! player ("Until your next turn, target player can't be attacked."; CR 611.2a). Custom
//! cards: Personal Decoy is legal in no format (docs/DEFERRED.md) and Island Sanctuary's
//! instruction is "you" (tests/cards/c4_replacements.rs).

use crate::r105_util::card_from_text;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

#[test]
fn you_cant_be_attacked_except_by_creatures_with_flying() {
    cr!("508.1b", "508.1c");
    interp!("player-cant-be-attacked-at-declaration");
    let mut t = TestGame::new(3);
    let c = card_from_text(
        "Sky Ward",
        "{0}",
        "Enchantment",
        None,
        "You can't be attacked except by creatures with flying.",
    );
    t.custom(P0, c, Zone::Battlefield);
    let jace = t.battlefield(P0, "Jace Beleren");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let crow = t.battlefield(P1, "Storm Crow");
    t.set_step(P1, Step::DeclareAttackers);
    // The Bears can't attack P0, but can attack P2 and P0's planeswalker; the flying Crow
    // can attack P0.
    assert!(!t.g.can_attack_target(bears, pl(P0)));
    assert!(t.g.can_attack_target(bears, pl(P2)));
    assert!(t.g.can_attack_target(bears, Entity::Object(jace)));
    assert!(t.g.can_attack_target(crow, pl(P0)));
}

#[test]
fn you_cant_be_attacked_at_all() {
    cr!("508.1c");
    interp!("player-cant-be-attacked-at-declaration");
    let mut t = TestGame::new(2);
    let c = card_from_text(
        "Decoy Ward",
        "{0}",
        "Enchantment",
        None,
        "You can't be attacked.",
    );
    t.custom(P0, c, Zone::Battlefield);
    let crow = t.battlefield(P1, "Storm Crow");
    t.set_step(P1, Step::DeclareAttackers);
    assert!(!t.g.can_attack_target(crow, pl(P0)));
}

#[test]
fn a_resolved_effect_makes_another_player_unattackable_until_your_next_turn() {
    cr!("508.1c", "611.2a");
    interp!("player-cant-be-attacked-at-declaration");
    // P0 casts "Until your next turn, target player can't be attacked." on P2: during P1's
    // turn P1's Bears can attack P0 but not P2; from P0's next turn on, P2 again.
    let c = card_from_text(
        "Sanctuary Grant",
        "{0}",
        "Instant",
        None,
        "Until your next turn, target player can't be attacked.",
    );
    // The rule is worded for the player it's for (`game_rule_effect`).
    let lines = mtg_engine::oracle::render::render_card(&c)[0].lines.clone();
    assert_eq!(
        lines,
        vec!["Target player can't be attacked until your next turn."]
    );
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let card = t.custom(P0, c, Zone::Hand(P0));
    t.g.turn.priority = Some(P0);
    t.cast(P0, card).target(P2).go();
    t.resolve_all();
    t.set_step(P1, Step::DeclareAttackers);
    t.g.recompute();
    assert!(t.g.can_attack_target(bears, pl(P0)));
    assert!(!t.g.can_attack_target(bears, pl(P2)));
    t.advance_to(P0, Step::Upkeep);
    t.set_step(P1, Step::DeclareAttackers);
    t.g.recompute();
    assert!(t.g.can_attack_target(bears, pl(P2)));
}

#[test]
fn you_cant_be_attacked_except_by_creatures_with_either_quality() {
    cr!("508.1c");
    interp!("player-cant-be-attacked-at-declaration");
    // Island Sanctuary's exception, as a static ability: flying and/or islandwalk.
    let mut t = TestGame::new(2);
    let c = card_from_text(
        "Sea Ward",
        "{0}",
        "Enchantment",
        None,
        "You can't be attacked except by creatures with flying and/or islandwalk.",
    );
    t.custom(P0, c, Zone::Battlefield);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let crow = t.battlefield(P1, "Storm Crow");
    let river = t.battlefield(P1, "River Bear");
    t.set_step(P1, Step::DeclareAttackers);
    assert!(!t.g.can_attack_target(bears, pl(P0)));
    assert!(t.g.can_attack_target(crow, pl(P0)));
    assert!(t.g.can_attack_target(river, pl(P0)));
}

#[test]
fn a_token_entering_attacking_may_attack_a_player_who_cant_be_attacked() {
    cr!("508.4a", "508.4c");
    interp!("player-cant-be-attacked-at-declaration");
    ruling!(
        "Militia's Pride",
        "The token enters attacking. It doesn't trigger \"when a creature attacks\" triggers and is not subject to restrictions on declaring attackers."
    );
    ruling!(
        "Militia's Pride",
        "You choose which player or planeswalker the token is attacking. It doesn't have to attack the same player or planeswalker as the creature that caused the ability to trigger."
    );
    // P0 can't be attacked except by creatures with flying. P1's Grizzly Bears attacks P2;
    // Militia's Pride's Kithkin Soldier token enters attacking P0, which no restriction on
    // the declaration of attackers stops (and the Bears couldn't have been declared so).
    let mut t = TestGame::new(3);
    let c = card_from_text(
        "Sky Ward",
        "{0}",
        "Enchantment",
        None,
        "You can't be attacked except by creatures with flying.",
    );
    t.custom(P0, c, Zone::Battlefield);
    t.battlefield(P1, "Militia's Pride");
    t.lands(P1, "Plains", 1);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.advance_to(P1, Step::BeginningOfCombat);
    assert!(!t.g.can_attack_target(bears, pl(P0)));
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[pl(P0)]);
    t.attack(&[(bears, pl(P2))], &[]);
    let tokens =
        t.g.battlefield
            .iter()
            .filter(|o| {
                let o = t.g.obj(**o);
                o.kind == mtg_engine::object::ObjKind::Token && o.controller == P1
            })
            .count();
    assert_eq!(tokens, 1);
    assert_eq!((t.life(P0), t.life(P2)), (19, 18));
}
