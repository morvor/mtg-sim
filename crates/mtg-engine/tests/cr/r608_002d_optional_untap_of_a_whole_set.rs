//! CR 608.2d, 118.12: "you may untap all lands you control. If you do, you can't cast spells
//! until your next turn" (Innocuous Researcher). The untapping is a cost, paid as the ability
//! resolves, so it can't be chosen when every one of those lands is untapped already (118.3,
//! 701.26b). Found by judge audit 3 beside the like case of Pygmy Hippo
//! (`tests/cards/m_pygmy_hippo.rs`).

use crate::r300_common::can_cast;
use crate::r603_audit_common::supported;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's end step with Innocuous Researcher and two Mountains, `tapped` of them tapped; P0 says
/// yes if asked. Whether P0 was asked, how many of the lands are untapped afterwards, and
/// whether P0 could then cast a spell.
fn end_step(tapped: usize) -> (bool, usize, bool) {
    supported("Innocuous Researcher");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Innocuous Researcher");
    let lands = t.lands(P0, "Mountain", 2);
    for l in &lands[..tapped] {
        t.g.tap(*l);
    }
    let bolt = t.hand(P0, "Lightning Bolt");
    t.answer_yes(P0, true);
    t.set_step(P0, Step::PostcombatMain);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let asked = t
        .asked()
        .iter()
        .any(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }));
    let untapped = lands.iter().filter(|l| !t.obj_now(**l).tapped).count();
    let castable = can_cast(&mut t, P0, bolt);
    (asked, untapped, castable)
}

#[test]
fn an_untap_of_lands_that_are_all_untapped_cant_be_chosen() {
    cr!("118.3", "118.12", "608.2d", "701.26b");
    assert_eq!(end_step(0), (false, 2, true));
    assert_eq!(end_step(2), (true, 2, false));
}

#[test]
fn an_untap_of_lands_of_which_one_is_tapped_can_be_chosen() {
    cr!("118.12", "609.3");
    interp!("optional-action-on-each-when-some-cant");
    assert_eq!(end_step(1), (true, 2, false));
}
