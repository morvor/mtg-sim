//! Arboria (compiled: `Restriction::CantAttackPlayer` for players who did nothing during
//! their last turn, `TriggerCond::PutOntoBattlefield`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_player_who_did_nothing_last_turn_cant_be_attacked() {
    cr!("508.1c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Arboria");
    let b = t.battlefield(P1, "Grizzly Bears");
    let a = t.battlefield(P0, "Grizzly Bears");
    // P0's turn 2: P0 does nothing.
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::PrecombatMain);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 20);
    let _ = a;
}

#[test]
fn a_player_who_cast_a_spell_last_turn_can_be_attacked() {
    cr!("508.1c");
    ruling!(
        "Arboria",
        "If a player cast a spell during their last turn but that spell was countered"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Arboria");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    let spell = t.cast(P0, bolt).target(P1).go();
    // The spell is countered: what counts is that it was cast.
    t.lands(P1, "Island", 2);
    let cs = t.hand(P1, "Counterspell");
    t.cast(P1, cs).target(spell).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    assert!(t.in_graveyard(P0, "Lightning Bolt"));
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn playing_a_land_counts() {
    cr!("508.1c", "305.1");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Arboria");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::PrecombatMain);
    let land = t.hand(P0, "Forest");
    t.play_land(P0, land).unwrap();
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn planeswalkers_can_still_be_attacked() {
    cr!("508.1c", "506.2");
    ruling!(
        "Arboria",
        "Arboria doesn’t stop creatures from attacking planeswalkers"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Arboria");
    let jace = t.battlefield(P0, "Jace Beleren");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::PrecombatMain);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Object(jace))], &[]);
    assert_eq!(t.obj_now(jace).loyalty(), 1);
}

#[test]
fn a_permanent_put_onto_the_battlefield_by_an_effect_counts() {
    cr!("508.1c");
    ruling!(
        "Arboria",
        "It’s unusual for an ability to care who put a permanent onto the battlefield"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Arboria");
    let scout = t.battlefield(P0, "Sakura-Tribe Scout");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::PrecombatMain);
    // "{T}: You may put a land card from your hand onto the battlefield." (no spell cast,
    // no land played).
    let forest = t.hand(P0, "Forest");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(forest)]);
    t.activate(P0, scout, 0, &[]).unwrap();
    t.resolve_all();
    assert!(!t.in_hand(P0, "Forest"));
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn a_token_doesnt_count() {
    cr!("508.1c", "111.1");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Arboria");
    // "At the beginning of your upkeep, you lose 1 life and create a 1/1 ... token".
    t.battlefield(P0, "Bitterblossom");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.life(P0), 19);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 19);
}

#[test]
fn a_permanent_that_left_the_battlefield_that_turn_still_counts() {
    cr!("508.1c", "305.1");
    ruling!(
        "Arboria",
        "The same is true if a player put a nontoken permanent onto the battlefield during their last turn, but that permanent left the battlefield before their turn ended."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Arboria");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::PrecombatMain);
    let land = t.hand(P0, "Forest");
    t.play_land(P0, land).unwrap();
    let forest = t.g.current(land);
    t.g.destroy(forest, None);
    t.settle();
    assert!(!t.on_battlefield(land));
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn the_player_who_puts_it_there_counts_not_the_abilitys_controller() {
    cr!("508.1c");
    ruling!(
        "Arboria",
        "who put a permanent onto the battlefield, as opposed to under whose control it entered"
    );
    // P1's Oath of Druids: "At the beginning of each player's upkeep, that player chooses
    // target player who controls more creatures than they do and is their opponent. The
    // first player may reveal cards from the top of their library until they reveal a
    // creature card. If the first player does, that player puts that card onto the
    // battlefield ...": in P0's upkeep, P0 puts it there (P0 cast nothing, played nothing).
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Arboria");
    t.battlefield(P1, "Oath of Druids");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.library_top(P0, "Hill Giant");
    t.set_step(P1, Step::End);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 18);
    // P0's Eldrazi Displacer: "{2}{C}: Exile another target creature, then return it to the
    // battlefield tapped under its owner's control." P0 puts P1's Hill Giant there, though it
    // enters under P1's control: during P0's turn, P0 did it that turn; during P1's turn, P1
    // did nothing.
    for (turn, attackable) in [(P0, true), (P1, false)] {
        let next = if turn == P0 { P1 } else { P0 };
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Arboria");
        let displacer = t.battlefield(P0, "Eldrazi Displacer");
        t.lands(P0, "Wastes", 3);
        let giant = t.battlefield(P1, "Hill Giant");
        let b = t.battlefield(next, "Grizzly Bears");
        t.set_step(next, Step::End);
        t.advance_to(turn, Step::PrecombatMain);
        t.activate(P0, displacer, 0, &[Entity::Object(giant)])
            .unwrap();
        t.resolve_all();
        assert_ne!(t.g.current(giant), giant);
        assert_eq!(t.obj_now(giant).controller, P1);
        t.advance_to(next, Step::BeginningOfCombat);
        t.attack(&[(b, Entity::Player(turn))], &[]);
        let life = if attackable { 18 } else { 20 };
        assert_eq!(t.life(turn), life, "{turn:?}");
    }
}

#[test]
fn in_multiplayer_each_players_own_last_turn_counts() {
    cr!("508.1c", "802.1");
    // P0 plays a land during their turn; P1's turn follows, in which P1 does nothing; on
    // P2's turn P0 may be attacked (their last turn wasn't the game's last turn), P1 not.
    for (defender, attackable) in [(P0, true), (P1, false)] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Arboria");
        let c = t.battlefield(P2, "Grizzly Bears");
        t.set_step(P2, Step::End);
        t.advance_to(P0, Step::PrecombatMain);
        let land = t.hand(P0, "Forest");
        t.play_land(P0, land).unwrap();
        t.advance_to(P2, Step::BeginningOfCombat);
        t.attack(&[(c, Entity::Player(defender))], &[]);
        let life = if attackable { 18 } else { 20 };
        assert_eq!(t.life(defender), life, "{defender:?}");
    }
}
