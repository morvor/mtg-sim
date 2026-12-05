//! CR 106.6, 601.2g–h, 602.2b, 605.3: what mana may pay, and whether a cost can be paid, as
//! the engine judges it for an activated mana ability's cost and for the casting a player is
//! offered. Kills casting.rs mutation survivors of the fresh sample (docs/MUTATION.md,
//! "casting.rs (fresh sample)").

use crate::r601_audit_common::*;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// `3342:17` (the activated mana ability's spending context lost the source's card types):
/// mana that may be spent only on abilities of artifacts pays an artifact's mana ability.
#[test]
fn artifact_only_mana_pays_the_cost_of_an_artifacts_mana_ability() {
    cr!("106.6", "605.3a", "602.2b", "601.2g");
    ruling!(
        "Grand Architect",
        "to pay the cost of Grand Architect's mana ability. This includes Grand Architect itself."
    );
    supported("Grand Architect");
    supported("Prismite");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    // Grand Architect: "Tap an untapped blue creature you control: Add {C}{C}. Spend this
    // mana only to cast artifact spells or activate abilities of artifacts." Prismite, an
    // artifact creature: "{2}: Add one mana of any color."
    let architect = t.battlefield_sick(P0, "Grand Architect");
    let prismite = t.battlefield(P0, "Prismite");
    t.activate(P0, prismite, 0, &[])
        .expect("the Architect's {C}{C} pays Prismite's {2}");
    assert!(
        is_tapped(&t, architect),
        "the Architect was tapped for the {{C}}{{C}}"
    );
    assert_eq!(
        pool_total(&t, P0),
        1,
        "Prismite's one mana, the {{C}}{{C}} spent"
    );
}

/// `3868:17` (the optimistic payability check lost what the cost is for): under Yasharn a
/// spell whose only payment left is 2 life for a Phyrexian symbol isn't offered; nor is it
/// at 1 life, without Yasharn.
#[test]
fn a_phyrexian_spell_payable_only_with_life_isnt_offered_under_yasharn() {
    cr!("107.4f", "119.4", "601.2h");
    // "Players can't pay life or sacrifice nonland permanents to cast spells or activate
    // abilities." With no mana, Mutagenic Growth's {G/P} could be paid only with 2 life.
    ruling!(
        "Yasharn, Implacable Earth",
        "that spell or ability can’t be cast or activated."
    );
    ruling!(
        "Mutagenic Growth",
        "If you're at 1 life or less, you can't pay 2 life."
    );
    supported("Yasharn, Implacable Earth");
    supported("Mutagenic Growth");
    for (yasharn, life, castable) in [(false, 20, true), (true, 20, false), (false, 1, false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Grizzly Bears");
        if yasharn {
            t.battlefield(P1, "Yasharn, Implacable Earth");
        }
        t.g.players[P0.idx()].life = life;
        let growth = t.hand(P0, "Mutagenic Growth");
        assert_eq!(
            can_cast(&mut t, P0, growth, CastMethod::Normal),
            castable,
            "Yasharn: {yasharn}, life {life}"
        );
    }
}
