//! CR 603.8: "These abilities trigger as soon as the game state matches the condition." The
//! game state between two checks of state-based actions is a game state too (704.3: "If any
//! state-based actions are performed as a result of a check, the check is repeated"), and so
//! is the one before the first check: a state trigger whose condition holds only there
//! triggers all the same, and goes on the stack once the checks stop.
//!
//! Found by nversion-settle-3's review: the engine looked at state triggers after each
//! instruction of a resolving spell or ability and once a check of state-based actions
//! performed nothing, but not before the first check nor between two checks, where the
//! clean-room settle reference looks at the state the loop starts from and after every
//! check (its reading 16).

use crate::r603_audit_common::*;
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::bestow::is_bestowed;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn emperor_crocodile_sees_its_controller_without_another_creature_between_two_checks() {
    cr!("603.8", "704.3", "704.5g", "702.103f");
    ruling!(
        "Emperor Crocodile",
        "only for a brief moment during the resolution of another spell or ability"
    );
    ruling!(
        "Emperor Crocodile",
        "It does not check again on resolution, so gaining control of a creature before then will not save Emperor Crocodile."
    );
    ruling!(
        "Nyxborn Rollicker",
        "Unlike other Auras, an Aura with bestow isn't put into its owner's graveyard if it becomes unattached."
    );
    for name in [
        "Emperor Crocodile",
        "Ambush Commander",
        "Nyxborn Rollicker",
        "Shock",
    ] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    // Ambush Commander: "Forests you control are 1/1 green Elf creatures that are still
    // lands."
    let commander = t.battlefield(P0, "Ambush Commander");
    let forest = t.battlefield(P0, "Forest");
    // Emperor Crocodile: "When you control no other creatures, sacrifice this creature."
    let crocodile = t.battlefield(P0, "Emperor Crocodile");
    // Nyxborn Rollicker ({R} 1/1, bestow {1}{R}, "Enchanted creature gets +1/+1."), cast
    // bestowed on the Forest.
    t.lands(P0, "Mountain", 2);
    let card = t.hand(P0, "Nyxborn Rollicker");
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Bestow))
        .target(forest)
        .go();
    t.resolve_all();
    let aura = t.g.current(card);
    assert!(is_bestowed(&t.g, aura));
    assert_eq!(t.obj_now(aura).attached_to, Some(Entity::Object(forest)));
    assert_eq!(t.pt(forest), (2, 2));
    assert_eq!(t.stack_len(), 0);
    // P1 Shocks the Commander.
    t.lands(P1, "Mountain", 1);
    let shock = t.hand(P1, "Shock");
    t.cast(P1, shock).target(commander).go();
    t.resolve();
    // The first check put the Commander into the graveyard: the Forest was a land only, the
    // Rollicker still a bestowed Aura attached to it, and P0 controlled no creature but the
    // Crocodile. The second check found the Rollicker attached to an illegal object: it
    // became unattached and ceased to be bestowed, an enchantment creature.
    assert_eq!(t.zone(commander), Zone::Graveyard(P0));
    assert!(!t.obj_now(forest).is(CardType::Creature));
    assert!(!is_bestowed(&t.g, aura), "{}", t.dump_log());
    assert!(t.obj_now(aura).is(CardType::Creature));
    assert_eq!(t.obj_now(aura).attached_to, None);
    // Between the two checks the Crocodile's ability triggered.
    assert_eq!(
        triggers_of(&t, "Emperor Crocodile"),
        1,
        "{}",
        t.dump_log()
    );
    // It doesn't look again as it resolves: the Crocodile is sacrificed, the Rollicker
    // notwithstanding.
    t.resolve_all();
    assert_eq!(t.zone(crocodile), Zone::Graveyard(P0), "{}", t.dump_log());
    assert!(t.on_battlefield(aura));
}

/// The state before the first check is a game state too: what the check then changes
/// doesn't undo the triggering. Here a cost made it (Ambush Commander sacrificing itself to
/// its own ability), and the check makes the bestowed Aura a creature.
#[test]
fn emperor_crocodile_sees_its_controller_without_another_creature_before_the_first_check() {
    cr!("603.8", "704.3", "702.103f");
    ruling!(
        "Emperor Crocodile",
        "It does not check again on resolution, so gaining control of a creature before then will not save Emperor Crocodile."
    );
    for name in [
        "Emperor Crocodile",
        "Ambush Commander",
        "Nyxborn Rollicker",
    ] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    // Ambush Commander: "Forests you control are 1/1 green Elf creatures that are still
    // lands. {1}{G}, Sacrifice an Elf: Target creature gets +3/+3 until end of turn."
    let commander = t.battlefield(P0, "Ambush Commander");
    let forest = t.battlefield(P0, "Forest");
    // Emperor Crocodile: "When you control no other creatures, sacrifice this creature."
    let crocodile = t.battlefield(P0, "Emperor Crocodile");
    t.lands(P0, "Mountain", 3);
    let card = t.hand(P0, "Nyxborn Rollicker");
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Bestow))
        .target(forest)
        .go();
    t.resolve_all();
    let aura = t.g.current(card);
    assert!(is_bestowed(&t.g, aura));
    assert_eq!(t.stack_len(), 0);
    // The Commander's ability, sacrificing the Commander, targeting the Crocodile: once the
    // cost is paid, the Forest is a land only and the Rollicker a bestowed Aura on it.
    t.answer_choose(P0, &[Entity::Object(commander)]);
    t.activate(P0, commander, 0, &[Entity::Object(crocodile)])
        .expect("Ambush Commander's ability");
    assert!(!t.on_battlefield(commander));
    t.settle();
    // The first check made the Rollicker an enchantment creature; before it, P0 controlled
    // no creature but the Crocodile.
    assert!(!is_bestowed(&t.g, aura), "{}", t.dump_log());
    assert!(t.obj_now(aura).is(CardType::Creature));
    assert_eq!(
        triggers_of(&t, "Emperor Crocodile"),
        1,
        "{}",
        t.dump_log()
    );
    t.resolve_all();
    assert_eq!(t.zone(crocodile), Zone::Graveyard(P0), "{}", t.dump_log());
}

/// The same with a loss replaced in the first check (the engine also sees this one while
/// the replacement's instructions run).
#[test]
fn lurking_jackals_sees_an_opponent_at_0_life_before_lichs_mirror_replaces_the_loss() {
    cr!("603.8", "704.3", "704.5a");
    ruling!(
        "Lich's Mirror",
        "If a spell causes you to lose the game the next time state-based actions are checked (by dealing damage to you greater than your life total, for example), that spell will already be in the graveyard by the time Lich's Mirror's effect happens."
    );
    ruling!(
        "Lurking Jackals",
        "will not change back into an enchantment if your opponent's life total goes back above 10"
    );
    for name in ["Lurking Jackals", "Lich's Mirror", "Blaze"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    // Lurking Jackals: "When an opponent has 10 or less life, if this permanent is an
    // enchantment, it becomes a 3/2 Jackal creature."
    let jackals = t.battlefield(P0, "Lurking Jackals");
    // Lich's Mirror: "If you would lose the game, instead shuffle your hand, your
    // graveyard, and all permanents you own into your library, then draw seven cards and
    // your life total becomes 20."
    t.battlefield(P1, "Lich's Mirror");
    for _ in 0..10 {
        t.library_top(P1, "Island");
    }
    t.g.players[1].life = 11;
    t.settle();
    assert_eq!(t.stack_len(), 0);
    // Blaze ("Blaze deals X damage to any target.") for 11 at P1: 0 life as it finishes
    // resolving; the first check replaces P1's loss and sets the life total to 20.
    t.lands(P0, "Mountain", 12);
    let blaze = t.hand(P0, "Blaze");
    t.cast(P0, blaze).x(11).target(Entity::Player(P1)).go();
    t.resolve();
    assert!(t.g.player(P1).in_game());
    assert_eq!(t.life(P1), 20, "{}", t.dump_log());
    // At 0 life before that check, P1 was an opponent with 10 or less life.
    assert_eq!(triggers_of(&t, "Lurking Jackals"), 1, "{}", t.dump_log());
    t.resolve_all();
    let o = t.obj_now(jackals);
    assert!(o.is(CardType::Creature) && !o.is(CardType::Enchantment));
}

/// A state between two checks that a replacement effect makes: the engine looked at this
/// one already, as the replacement's instructions run through the effect interpreter.
#[test]
fn lurking_jackals_sees_an_opponent_the_golden_throne_kept_at_1_life_for_one_check() {
    cr!("603.8", "704.3", "704.5c", "800.4a");
    ruling!(
        "The Golden Throne",
        "If you would have lost the game due to having ten or more poison counters, your life total becomes 1, but you will lose the game immediately afterward because you still have ten or more poison counters."
    );
    ruling!(
        "Lurking Jackals",
        "Once it becomes a creature, it is no longer an enchantment."
    );
    supported("Lurking Jackals");
    supported("The Golden Throne");
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    // Lurking Jackals: "When an opponent has 10 or less life, if this permanent is an
    // enchantment, it becomes a 3/2 Jackal creature."
    let jackals = t.battlefield(P0, "Lurking Jackals");
    // The Golden Throne: "If you would lose the game, instead exile The Golden Throne and
    // your life total becomes 1." P1, at 20 life, has ten poison counters.
    t.battlefield(P1, "The Golden Throne");
    t.g.players[1].counters.insert("poison".into(), 10);
    t.settle();
    // The first check replaced P1's loss (life 1); the second made P1 lose for the poison
    // counters, and P1 left the game.
    assert!(!t.g.player(P1).in_game(), "{}", t.dump_log());
    // Between the two checks an opponent of P0's had 1 life: the Jackals triggered.
    assert_eq!(triggers_of(&t, "Lurking Jackals"), 1, "{}", t.dump_log());
    t.resolve_all();
    let o = t.obj_now(jackals);
    assert!(o.is(CardType::Creature) && !o.is(CardType::Enchantment));
    assert_eq!(t.pt(jackals), (3, 2));
}
