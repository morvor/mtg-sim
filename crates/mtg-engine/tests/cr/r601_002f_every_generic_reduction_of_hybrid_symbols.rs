//! CR 107.4e, 118.7a-d, 601.2b, 601.2f: every reduction of a total cost by an amount of generic
//! mana reduces a monocolored hybrid symbol ({2/R}) announced as its generic half, not only
//! "costs {1} less": affinity, emerge, reductions that leave one mana, and what's left over of
//! a reduction by colored mana (register `hybrid-half-for-a-reduction`).

use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Action;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's main phase.
fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Casts `spell` with P0's `lands`, all of which it takes.
fn costs_these(t: &mut TestGame, spell: ObjectId, method: CastMethod, lands: &[ObjectId]) {
    assert!(can_cast(t, P0, spell, method.clone()));
    let target = t.g.permanents_controlled_by(P1).first().copied();
    let mut cast = t.cast(P0, spell).method(method);
    if let Some(o) = target {
        cast = cast.target(o);
    }
    cast.go();
    assert!(lands.iter().all(|l| is_tapped(t, *l)));
}

/// Sami, Wildcat Captain ("Spells you cast have affinity for artifacts."): with two artifacts,
/// Flame Javelin ({2/R}{2/R}{2/R}) as {2}{R}{R} costs {R}{R}, but as {R}{R}{R} no less.
#[test]
fn affinity() {
    cr!("107.4e", "118.7a", "601.2b", "601.2f", "702.41a");
    ruling!(
        "Flame Javelin",
        "it applies to a monocolored hybrid spell only if you've chosen a method of paying for it that includes generic mana"
    );
    interp!("hybrid-half-for-a-reduction");
    for artifacts in [1, 2] {
        let mut t = main_phase();
        t.battlefield(P0, "Sami, Wildcat Captain");
        for _ in 0..artifacts {
            t.battlefield(P0, "Ornithopter");
        }
        let lands = t.lands(P0, "Mountain", 2);
        t.battlefield(P1, "Grizzly Bears");
        let javelin = t.hand(P0, "Flame Javelin");
        if artifacts == 1 {
            assert!(!can_cast(&mut t, P0, javelin, CastMethod::Normal));
        } else {
            costs_these(&mut t, javelin, CastMethod::Normal, &lands);
        }
    }
}

/// Herigast, Erupting Nullkite ("Each creature spell you cast has emerge. The emerge cost is
/// equal to its mana cost."): Magmablood Archaic ({2/R}{2/R}{2/R}), sacrificing a creature with
/// mana value 2.
#[test]
fn emerge() {
    cr!("107.4e", "118.7a", "601.2f", "702.119a");
    interp!("hybrid-half-for-a-reduction");
    let mut t = main_phase();
    t.battlefield(P0, "Herigast, Erupting Nullkite");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let lands = t.lands(P0, "Mountain", 2);
    let archaic = t.hand(P0, "Magmablood Archaic");
    choose_objects(&mut t, P0, &[bears]);
    costs_these(
        &mut t,
        archaic,
        CastMethod::Keyword(KeywordKind::Emerge),
        &lands,
    );
    assert!(!t.on_battlefield(bears));
}

/// Training Grounds ("Activated abilities of creatures you control cost {2} less to activate.
/// This effect can't reduce the mana in that cost to less than one mana.") with Tazri, Beacon
/// of Unity ("{2/U}{2/B}{2/R}{2/G}: ..."): three mana of the colors of three symbols.
#[test]
fn a_reduction_that_leaves_one_mana() {
    cr!("107.4e", "118.7a", "602.2b");
    ruling!(
        "Tazri, Beacon of Unity",
        "you choose which cost you'll pay for each of the four mana symbols (either {2} or one mana of the appropriate color), add up the total cost, apply any additional costs, then apply any cost reductions"
    );
    interp!("hybrid-half-for-a-reduction");
    for (names, payable) in [
        (vec!["Swamp", "Mountain", "Forest"], true),
        (vec!["Swamp", "Swamp", "Forest"], false),
        (vec!["Swamp", "Mountain"], false),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Training Grounds");
        let tazri = t.battlefield(P0, "Tazri, Beacon of Unity");
        let lands: Vec<ObjectId> = names.iter().flat_map(|l| t.lands(P0, l, 1)).collect();
        t.g.recompute();
        t.g.turn.priority = Some(P0);
        let abilities = &t.g.obj(tazri).chars.abilities;
        let activated = |a: &&ability::Ability| matches!(a.kind, AbilityKind::Activated(_));
        let action = Action::Activate {
            source: tazri,
            ability: abilities.iter().find(activated).unwrap().uid,
        };
        assert_eq!(
            t.g.legal_actions(P0).contains(&action),
            payable,
            "{names:?}"
        );
        assert_eq!(t.activate(P0, tazri, 0, &[]).is_ok(), payable, "{names:?}");
        assert_eq!(
            lands.iter().all(|l| is_tapped(&t, *l)),
            payable,
            "{names:?}"
        );
    }
}

/// Aang, Master of Elements ("Spells you cast cost {W}{U}{B}{R}{G} less to cast. (This can
/// reduce generic costs.)") with Spectral Procession ({2/W}{2/W}{2/W}) as {4}{W}: {0}.
#[test]
fn colored_mana_the_cost_doesnt_have() {
    cr!("107.4e", "118.7b", "118.7c", "601.2f");
    interp!("hybrid-half-for-a-reduction");
    let mut t = main_phase();
    let aang = t.battlefield(P0, "Avatar Aang // Aang, Master of Elements");
    mtg_engine::dfc::transform(&mut t.g, aang);
    t.g.recompute();
    let procession = t.hand(P0, "Spectral Procession");
    costs_these(&mut t, procession, CastMethod::Normal, &[]);
}
