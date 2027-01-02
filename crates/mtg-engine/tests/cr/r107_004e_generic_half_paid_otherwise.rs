//! CR 107.4e: a monocolored hybrid symbol ({2/W}) can be paid with {2}, generic mana, which
//! improvise (CR 702.126a), delve (CR 702.66a) and assist (CR 702.132a) may then pay part of, as
//! convoke does with creatures of any color (`tests/keywords/k702_051_two_brid_symbols.rs`). As
//! few of the symbols as possible are paid so by default.

use crate::r601_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's main phase.
fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Inspiring Statuary ("Nonartifact spells you cast have improvise."), tapped, and `artifacts`
/// others.
fn statuary(t: &mut TestGame, artifacts: usize) -> Vec<ObjectId> {
    let statuary = t.battlefield(P0, "Inspiring Statuary");
    t.g.obj_mut(statuary).tapped = true;
    (0..artifacts)
        .map(|_| t.battlefield(P0, "Ornithopter"))
        .collect()
}

/// Spectral Procession ({2/W}{2/W}{2/W}) with Plains and artifacts to tap for improvise:
/// {2}{W}{W} with two of each, {2}{2}{W} with one Plains and four artifacts.
#[test]
fn improvise_pays_the_generic_half() {
    cr!("107.4e", "601.2b", "702.126a");
    ruling!(
        "Spectral Procession",
        "you can choose a different way to pay for each symbol"
    );
    for (plains, artifacts, castable) in [
        (3, 0, true),
        (2, 1, false),
        (2, 2, true),
        (1, 3, false),
        (1, 4, true),
        (0, 5, false),
        (0, 6, true),
    ] {
        let mut t = main_phase();
        let artifacts = statuary(&mut t, artifacts);
        let lands = t.lands(P0, "Plains", plains);
        let procession = t.hand(P0, "Spectral Procession");
        let n = artifacts.len();
        assert_eq!(
            can_cast(&mut t, P0, procession, CastMethod::Normal),
            castable,
            "{plains} Plains, {n} artifacts"
        );
        if castable {
            t.cast(P0, procession).go();
            let used = lands.iter().chain(&artifacts);
            assert!(used.clone().all(|o| is_tapped(&t, *o)));
            t.resolve_all();
            assert_eq!(permanents_with_subtype(&t, "Spirit"), 3);
        }
    }
}

/// One mana of a {2} may be paid with mana and the other by tapping an artifact; and no
/// artifact is tapped when the lands alone pay.
#[test]
fn improvise_pays_part_of_the_generic_half_and_nothing_it_neednt() {
    cr!("107.4e", "702.126a");
    interp!("default-cost-helpers");
    let mut t = main_phase();
    let artifacts = statuary(&mut t, 1);
    t.lands(P0, "Plains", 2);
    let island = t.lands(P0, "Island", 1)[0];
    let procession = t.hand(P0, "Spectral Procession");
    assert!(can_cast(&mut t, P0, procession, CastMethod::Normal));
    t.cast(P0, procession).go();
    assert!(is_tapped(&t, artifacts[0]) && is_tapped(&t, island));

    let mut t = main_phase();
    let artifacts = statuary(&mut t, 2);
    t.lands(P0, "Plains", 3);
    let procession = t.hand(P0, "Spectral Procession");
    t.cast(P0, procession).go();
    assert!(artifacts.iter().all(|a| !is_tapped(&t, *a)));
}

/// Which of the symbols is paid with {2} depends on the lands: Defibrillating Current
/// ({2/R}{2/W}{2/B}) with two of the three basic lands.
#[test]
fn improvise_pays_the_generic_half_of_the_symbol_no_land_pays() {
    cr!("107.4e", "702.126a");
    for (a, b) in [
        ("Mountain", "Plains"),
        ("Mountain", "Swamp"),
        ("Plains", "Swamp"),
    ] {
        let mut t = main_phase();
        let artifacts = statuary(&mut t, 2);
        let lands = [t.lands(P0, a, 1)[0], t.lands(P0, b, 1)[0]];
        let giant = t.battlefield(P1, "Hill Giant");
        let current = t.hand(P0, "Defibrillating Current");
        assert!(
            can_cast(&mut t, P0, current, CastMethod::Normal),
            "{a}, {b}"
        );
        t.cast(P0, current).target(giant).go();
        let used = lands.iter().chain(&artifacts);
        assert!(used.clone().all(|o| is_tapped(&t, *o)));
    }
}

/// Creatures tapped for the conspire Wort, the Raidmother gives Flame Javelin
/// ({2/R}{2/R}{2/R}) make no mana for it (Cryptolith Rite: "Creatures you control have '{T}:
/// Add one mana of any color.'"), so as many of the symbols as need be are paid with {2}.
#[test]
fn improvise_pays_the_generic_half_the_tapped_creatures_cant() {
    cr!("107.4e", "118.3", "702.78a", "702.126a");
    ruling!(
        "Flame Javelin",
        "If a cost includes more than one monocolored hybrid mana symbol, you can choose a different way to pay for each symbol."
    );
    for (mountains, artifacts) in [(3, 0), (2, 2), (1, 4)] {
        let mut t = main_phase();
        t.battlefield(P0, "Cryptolith Rite");
        statuary(&mut t, 0);
        let artifacts: Vec<ObjectId> = (0..artifacts)
            .map(|_| t.battlefield(P0, "Bonesplitter"))
            .collect();
        let lands = t.lands(P0, "Mountain", mountains);
        let creatures = ["Wort, the Raidmother", "Goblin Piker"].map(|c| t.battlefield(P0, c));
        let javelin = t.hand(P0, "Flame Javelin");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, javelin).target(P1).go();
        let mut used = creatures.iter().chain(&artifacts).chain(&lands);
        assert!(used.all(|o| is_tapped(&t, *o)), "{mountains} Mountains");
        t.resolve_all();
        assert_eq!(t.life(P1), 12);
    }
}

/// Nor does mana that can't be spent on the spell pay the other half: with Ancient Ziggurat
/// ("Spend this mana only to cast a creature spell.") and two Mountains, two artifacts help.
#[test]
fn improvise_pays_the_generic_half_restricted_mana_cant() {
    cr!("106.6", "107.4e", "601.2b", "702.126a");
    let mut t = main_phase();
    let artifacts = statuary(&mut t, 2);
    let ziggurat = t.battlefield(P0, "Ancient Ziggurat");
    let lands = t.lands(P0, "Mountain", 2);
    let javelin = t.hand(P0, "Flame Javelin");
    t.cast(P0, javelin).target(P1).go();
    assert!(!is_tapped(&t, ziggurat));
    let mut used = artifacts.iter().chain(&lands);
    assert!(used.all(|o| is_tapped(&t, *o)));
}

/// Teval, Arbiter of Virtue ("Spells you cast have delve."): Flame Javelin
/// ({2/R}{2/R}{2/R}) with two Mountains and two cards in the graveyard.
#[test]
fn delve_pays_the_generic_half() {
    cr!("107.4e", "601.2b", "702.66a");
    ruling!(
        "Teval, Arbiter of Virtue",
        "For each generic mana in this spell’s total cost, you may exile a card from your graveyard rather than pay that mana."
    );
    for (mountains, cards, exiled) in [(2, 1, None), (2, 3, Some(2)), (3, 2, Some(0))] {
        let mut t = main_phase();
        t.battlefield(P0, "Teval, Arbiter of Virtue");
        t.lands(P0, "Mountain", mountains);
        for _ in 0..cards {
            t.graveyard(P0, "Grizzly Bears");
        }
        let javelin = t.hand(P0, "Flame Javelin");
        let castable = can_cast(&mut t, P0, javelin, CastMethod::Normal);
        assert_eq!(castable, exiled.is_some(), "{mountains}, {cards}");
        if let Some(n) = exiled {
            t.cast(P0, javelin).target(P1).go();
            assert_eq!(t.g.exile.len(), n);
        }
    }
}

/// Spectral Procession with assist (Yume, Chronicler of Valor, "The first spell you cast during
/// each of your turns has assist.", isn't supported yet).
fn procession_with_assist(t: &mut TestGame) -> ObjectId {
    let mut def = (*card("Spectral Procession")).clone();
    let bring_down = card("Bring Down");
    let assist = &bring_down.front().chars.abilities;
    let assist = assist
        .iter()
        .find(|a| a.keyword().is_some_and(|k| k.kind == KeywordKind::Assist));
    def.faces[0].chars.abilities.push(assist.unwrap().clone());
    t.custom(P0, def, Zone::Hand(P0))
}

/// A teammate's two Islands pay the {2} of {2}{W}{W}.
#[test]
fn assist_pays_the_generic_half() {
    cr!("107.4e", "601.2b", "702.132a");
    for (islands, castable) in [(1, false), (2, true)] {
        let mut t = TestGame::with_config(
            4,
            mtg_engine::game::GameConfig {
                teams: Some(vec![0, 1, 0, 1]),
                ..Default::default()
            },
        );
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, "Plains", 2);
        let lands = t.lands(PlayerId(2), "Island", islands);
        let procession = procession_with_assist(&mut t);
        assert_eq!(
            can_cast(&mut t, P0, procession, CastMethod::Normal),
            castable
        );
        if castable {
            t.cast(P0, procession).go();
            assert!(lands.iter().all(|l| is_tapped(&t, *l)));
        }
    }
}

/// So do an opponent's, if they agree to help: by default they don't.
#[test]
fn an_opponent_may_pay_the_generic_half() {
    cr!("107.4e", "601.2b", "702.132a", "734.1");
    interp!("castability-is-optimistic");
    for helps in [true, false] {
        let mut t = main_phase();
        t.lands(P0, "Plains", 2);
        let lands = t.lands(P1, "Island", 2);
        let procession = procession_with_assist(&mut t);
        assert!(can_cast(&mut t, P0, procession, CastMethod::Normal));
        t.answer_choose(P0, &[Entity::Player(P1)]);
        if helps {
            t.answer(P1, DecisionKind::Number, Answer::Number(2));
        }
        assert_eq!(t.cast(P0, procession).try_go().is_ok(), helps);
        assert!(lands.iter().all(|l| is_tapped(&t, *l) == helps));
    }
}
