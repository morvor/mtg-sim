//! Situations of RulesGuru's questions tagged "Unsupported answers" (docs/rulesguru/README.md), in
//! our own words: combat, players leaving, turn order, and exchanges of zones.

use crate::r_residue_counters_common::*;
use crate::r_s05_common::move_to;
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s09_common::legal_attack;
use crate::r_s21_common::legal_blocks;
use crate::r_s25_common::abilities_from;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

#[test]
fn premature_burial_before_its_casters_first_turn_ended() {
    cr!("608.2h", "115.1a");
    rulesguru!(303);
    interp!("since-your-last-turn-ended-without-a-last-turn");
    supported("Premature Burial");
    // The starting player's creature, on the other player's first turn: that player has had no
    // turn that ended, so every creature entered since.
    let mut t = game();
    assert_eq!(t.g.turn.number, 1);
    let giant = t.enter(P0, "Hill Giant");
    t.settle();
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(t.g.turn.number, 2);
    t.lands(P1, "Swamp", 2);
    let burial = t.hand(P1, "Premature Burial");
    t.cast(P1, burial).target(giant).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Hill Giant"));
}

#[test]
fn everyone_must_block_a_creature_only_one_can_block() {
    cr!("509.1b", "509.1c");
    rulesguru!(498);
    supported("Nessian Boar");
    supported("Battlefront Krushok");
    // Nessian Boar: "All creatures able to block this creature do so." With a +1/+1 counter and
    // Battlefront Krushok it "can't be blocked by more than one creature": the most requirements
    // that can be obeyed is one.
    let mut t = game();
    let boar = t.battlefield(P0, "Nessian Boar");
    t.battlefield(P0, "Battlefront Krushok");
    t.g.add_counters(obj(boar), "+1/+1", 1, None);
    let a = t.battlefield(P1, "Hill Giant");
    let b = t.battlefield(P1, "Grizzly Bears");
    attack_with(&mut t, &[(boar, Entity::Player(P1))]);
    assert!(legal_blocks(&mut t, P1, &[(a, boar)]));
    assert!(legal_blocks(&mut t, P1, &[(b, boar)]));
    assert!(!legal_blocks(&mut t, P1, &[]));
    assert!(!legal_blocks(&mut t, P1, &[(a, boar), (b, boar)]));
}

#[test]
fn a_required_attacker_that_only_attacks_alone_attacks_alone() {
    cr!("508.1c", "508.1d");
    rulesguru!(1210);
    interp!("conditional-attack-requirements-in-force");
    interp!("required-attacker-takes-a-limited-place");
    supported("Viashino Bey");
    supported("Errantry");
    // Viashino Bey ("If this creature attacks, all creatures you control attack if able") with
    // Errantry ("can only attack alone") must attack each combat: it attacks, alone.
    let mut t = game();
    let bey = t.battlefield(P0, "Viashino Bey");
    let ogres: Vec<ObjectId> = (0..3).map(|_| t.battlefield(P0, "Onakke Ogre")).collect();
    attach_new(&mut t, P0, "Errantry", bey);
    attach_new(&mut t, P0, "Furor of the Bitten", bey);
    t.set_step(P0, Step::BeginningOfCombat);
    let at = |v: &[ObjectId]| -> Vec<(ObjectId, Entity)> {
        v.iter().map(|o| (*o, Entity::Player(P1))).collect()
    };
    assert!(legal_attack(&mut t, &at(&[bey])));
    assert!(!legal_attack(&mut t, &[]));
    assert!(!legal_attack(&mut t, &at(&ogres)));
    assert!(!legal_attack(&mut t, &at(&ogres[..1])));
    assert!(!legal_attack(&mut t, &at(&[bey, ogres[0]])));
}

#[test]
fn one_of_several_required_attackers_attacks_when_only_one_can() {
    cr!("508.1c", "508.1d");
    rulesguru!(1211);
    supported("Avatar of Slaughter");
    supported("Silent Arbiter");
    let mut t = game();
    let avatar = t.battlefield(P0, "Avatar of Slaughter");
    let arbiter = t.battlefield(P0, "Silent Arbiter");
    t.set_step(P0, Step::BeginningOfCombat);
    let p1 = Entity::Player(P1);
    assert!(legal_attack(&mut t, &[(avatar, p1)]));
    assert!(legal_attack(&mut t, &[(arbiter, p1)]));
    assert!(!legal_attack(&mut t, &[]));
    assert!(!legal_attack(&mut t, &[(avatar, p1), (arbiter, p1)]));
}

#[test]
fn a_losing_players_creature_cards_dont_trigger_erebos_titan() {
    cr!("800.4a", "104.3b");
    rulesguru!(312, 1176);
    ruling!(
        "Erebos's Titan",
        "In a multiplayer game, the last ability won't trigger when a player with a creature card in their graveyard leaves the game."
    );
    supported("Erebos's Titan");
    // P1 loses with 0 life, on P0's turn or on another player's: their graveyard leaves the game with
    // them, and nothing triggers.
    for active in [P0, P2] {
        let mut t = TestGame::new(3);
        t.set_step(active, Step::PrecombatMain);
        let titan = t.graveyard(P0, "Erebos's Titan");
        t.graveyard(P1, "Stonework Puma");
        t.hand(P0, "Forest");
        t.g.players[1].life = 0;
        t.settle();
        assert!(t.has_lost(P1));
        assert!(!t.in_graveyard(P1, "Stonework Puma"));
        assert_eq!(t.stack_len(), 0);
        assert_eq!(t.zone(titan), Zone::Graveyard(P0));
    }
}

#[test]
fn duplicant_uses_the_card_still_exiled_when_another_left_exile() {
    cr!("607.2a", "613.4b");
    rulesguru!(1302);
    supported("Duplicant");
    supported("Strionic Resonator");
    // The copy of the imprint ability resolves first and exiles Centaur Courser (3/3), then the
    // original exiles Silvercoat Lion (2/2), which is then put into its owner's graveyard. "Duplicant's
    // static ability looks at the set of cards in the exile zone that were put there by its ETB
    // trigger, and references the creature card currently within that set that's most recently been
    // exiled" (Callum Milne, Rules NetRep, https://apps.magicjudges.org/forum/topic/26386/,
    // April 25, 2016): the Courser.
    let mut t = game();
    let lion = t.battlefield(P1, "Silvercoat Lion");
    let courser = t.battlefield(P1, "Centaur Courser");
    let resonator = t.battlefield(P0, "Strionic Resonator");
    t.lands(P0, "Wastes", 2);
    t.answer_targets(P0, &[obj(lion)]);
    let dup = t.enter(P0, "Duplicant");
    t.settle();
    let trigger = abilities_from(&t, dup)[0];
    t.answer_targets(P0, &[obj(trigger)]);
    activate_containing(&mut t, P0, resonator, "Copy target triggered").expect("Resonator");
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[obj(courser)]);
    t.resolve();
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.in_exile("Silvercoat Lion") && t.in_exile("Centaur Courser"));
    t.g.recompute();
    assert_eq!(t.pt(dup), (2, 2));
    move_to(&mut t, lion, Zone::Graveyard(P1));
    t.g.recompute();
    assert!(t.on_battlefield(dup));
    assert_eq!(t.pt(dup), (3, 3));
    assert!(t.obj_now(dup).chars.has_subtype("Centaur"));
}

#[test]
fn eureka_goes_around_the_table_one_player_at_a_time() {
    cr!("608.2c", "101.4");
    rulesguru!(1365);
    ruling!(
        "Eureka",
        "In a game of N players, the process ends when all N players in sequence (starting with you) choose not to put a card onto the battlefield."
    );
    supported("Eureka");
    supported("Imposing Sovereign");
    // P1's Imposing Sovereign is on the battlefield before P2 puts a creature in: it enters tapped.
    // Had P1 and P2 put theirs in simultaneously, it wouldn't.
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    let sovereign = t.hand(P1, "Imposing Sovereign");
    let giant = t.hand(P2, "Hill Giant");
    t.answer_choose(P1, &[obj(sovereign)]);
    t.answer_choose(P2, &[obj(giant)]);
    cast_new(&mut t, P0, "Eureka", &[]);
    t.resolve_all();
    assert!(!tapped(&t, t.named_on_battlefield("Imposing Sovereign")[0]));
    assert!(tapped(&t, t.named_on_battlefield("Hill Giant")[0]));
}

#[test]
fn an_exchanged_library_is_exiled_under_leyline_of_the_void() {
    cr!("701.12a", "701.12d", "614.6");
    rulesguru!(1640);
    interp!("replacement-effects-modify-an-exchange-of-zones");
    supported("Morality Shift");
    supported("Leyline of the Void");
    let mut t = game();
    t.battlefield(P1, "Leyline of the Void");
    t.g.players[0].library.clear();
    stack_library(&mut t, P0, &["Island", "Forest"]);
    t.graveyard(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Morality Shift", &[]);
    t.resolve_all();
    assert!(t.in_exile("Island") && t.in_exile("Forest"));
    assert_eq!(t.library_size(P0), 1);
    let top = t.g.library_top(P0).unwrap();
    assert_eq!(t.obj_now(top).chars.name, "Grizzly Bears");
    assert_eq!(t.graveyard_size(P0), 0, "the spell itself is exiled too");
}
