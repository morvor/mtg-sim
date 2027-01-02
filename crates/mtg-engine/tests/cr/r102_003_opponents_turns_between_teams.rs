//! "During an opponent's turn" in a game between teams whose players take turns of their own
//! (CR 808): a teammate's turn isn't yours, but it's no opponent's turn either (CR 102.3).

use super::r601_audit_common::{add_mana, can_cast, options};
use super::r603_audit_common::{supported, tokens_named, triggers_of};
use mtg_engine::game::GameConfig;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const TURNS: [(PlayerId, bool); 4] = [(P0, false), (P1, false), (P2, true), (P3, true)];

/// P0 and P1 against P2 and P3, in `active`'s turn.
fn turn_of(active: PlayerId, step: Step) -> TestGame {
    let mut t = TestGame::with_config(4, GameConfig::team_vs_team(vec![0, 0, 1, 1]));
    t.set_step(active, step);
    t
}

/// Mana of every type for `p`.
fn rich(t: &mut TestGame, p: PlayerId) {
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
        ManaType::C,
    ] {
        add_mana(t, p, ty, 3);
    }
}

#[test]
fn spells_cast_only_in_an_opponents_turn_arent_cast_in_a_teammates() {
    cr!("102.3", "601.3");
    for (name, step) in [
        ("Delirium", Step::PrecombatMain),
        ("Siren's Call", Step::PrecombatMain),
        ("Festival", Step::Upkeep),
        ("Reset", Step::Draw),
        ("Take the Bait", Step::BeginningOfCombat),
        ("Wake the Dead", Step::BeginningOfCombat),
        ("Illusionist's Gambit", Step::DeclareBlockers),
    ] {
        supported(name);
        for (active, theirs) in TURNS {
            let mut t = turn_of(active, step);
            // (Delirium's target: a creature the active player controls.)
            t.battlefield(active, "Hill Giant");
            let card = t.hand(P0, name);
            rich(&mut t, P0);
            let can = can_cast(&mut t, P0, card, CastMethod::Normal);
            assert_eq!(can, theirs, "{name} in {active}'s turn");
        }
    }
    // "If it's not your turn" is true in a teammate's turn.
    supported("Force of Negation");
    for (active, _) in TURNS {
        let mut t = turn_of(active, Step::PrecombatMain);
        let force = t.hand(P0, "Force of Negation");
        t.hand(P0, "Opt");
        t.battlefield(active, "Hill Giant");
        let opt = t.hand(active, "Opt");
        rich(&mut t, active);
        t.cast(active, opt).go();
        t.g.players[0].mana_pool = Default::default();
        let free = (options(&mut t, P0, force).iter()).any(|o| o.method != CastMethod::Normal);
        assert_eq!(free, active != P0, "{active}'s turn");
    }
}

#[test]
fn abilities_activated_only_in_an_opponents_turn_arent_activated_in_a_teammates() {
    cr!("102.3", "602.5");
    for name in [
        "Maddening Imp",
        "Nettling Imp",
        "Lavinia, Foil to Conspiracy",
    ] {
        supported(name);
        for (active, theirs) in TURNS {
            let mut t = turn_of(active, Step::PrecombatMain);
            let giant = t.battlefield(active, "Hill Giant");
            let source = t.battlefield(P0, name);
            t.g.turn.priority = Some(P0);
            let targets: &[Entity] = match name {
                "Nettling Imp" => &[Entity::Object(giant)],
                _ => &[],
            };
            let can = t.activate(P0, source, 0, targets).is_ok();
            assert_eq!(can, theirs, "{name} in {active}'s turn");
        }
    }
    // Lavinia's mana doesn't pay for anything in a teammate's turn.
    for (active, theirs) in TURNS {
        let mut t = turn_of(active, Step::PrecombatMain);
        t.battlefield(P0, "Lavinia, Foil to Conspiracy");
        let myr = t.hand(P0, "Shimmer Myr");
        t.lands(P0, "Island", 1);
        let can = can_cast(&mut t, P0, myr, CastMethod::Normal);
        assert_eq!(can, theirs, "{active}'s turn");
    }
}

#[test]
fn abilities_about_opponents_turns_dont_trigger_in_a_teammates() {
    cr!("102.3", "603.2");
    for name in [
        "Gustha Ebbasdotter",
        "Wavebreak Hippocamp",
        "Alela, Cunning Conqueror",
        "Brineborn Cutthroat",
        "Glen Elendra Pranksters",
    ] {
        supported(name);
        for (active, theirs) in TURNS {
            let mut t = turn_of(active, Step::PrecombatMain);
            t.battlefield(P0, name);
            let opt = t.hand(P0, "Opt");
            rich(&mut t, P0);
            t.cast(P0, opt).go();
            t.settle();
            let n = triggers_of(&t, name);
            assert_eq!(n, usize::from(theirs), "{name} in {active}'s turn");
        }
    }
    supported("The Watcher in the Water");
    for (active, theirs) in TURNS {
        let mut t = turn_of(active, Step::PrecombatMain);
        t.battlefield(P0, "The Watcher in the Water");
        t.g.draw_cards(P0, 1);
        t.resolve_all();
        let n = tokens_named(&t, P0, "Tentacle");
        assert_eq!(n, usize::from(theirs), "{active}'s turn");
    }
}

#[test]
fn final_word_phantom_gives_flash_in_each_opponents_end_step_and_no_teammates() {
    cr!("102.3", "601.3b");
    supported("Final-Word Phantom");
    for (active, theirs) in TURNS {
        for (step, now) in [(Step::End, theirs), (Step::PostcombatMain, active == P0)] {
            let mut t = turn_of(active, step);
            t.battlefield(P0, "Final-Word Phantom");
            let bears = t.hand(P0, "Grizzly Bears");
            rich(&mut t, P0);
            let can = can_cast(&mut t, P0, bears, CastMethod::Normal);
            assert_eq!(can, now, "{active}'s {step:?}");
        }
    }
}

#[test]
fn a_teams_turn_is_an_opponents_turn_for_every_player_of_the_other_team() {
    cr!("102.3", "805.4", "805.4a");
    for (active, theirs) in [(P0, false), (P2, true)] {
        for p in [P0, P1] {
            let mut t = TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]));
            t.set_step(active, Step::PrecombatMain);
            t.battlefield(p, "Gustha Ebbasdotter");
            let lavinia = t.battlefield(p, "Lavinia, Foil to Conspiracy");
            let opt = t.hand(p, "Opt");
            rich(&mut t, p);
            t.g.turn.priority = Some(p);
            let can = t.activate(p, lavinia, 0, &[]).is_ok();
            assert_eq!(can, theirs, "{p} in {active}'s team's turn");
            t.cast(p, opt).go();
            t.settle();
            assert_eq!(triggers_of(&t, "Gustha Ebbasdotter"), usize::from(theirs));
        }
    }
}
