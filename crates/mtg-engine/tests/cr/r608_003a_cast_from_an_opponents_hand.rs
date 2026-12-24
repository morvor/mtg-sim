//! "if you cast it from anywhere other than your hand".

use crate::r614_audit_common::{cast, mana_for, supported};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's Sen Triplets lets them cast spells from P1's hand this turn; it's P0's main phase.
fn sen_triplets(names: &[&str]) -> (TestGame, Vec<ObjectId>) {
    supported("Sen Triplets");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Sen Triplets");
    let theirs = names.iter().map(|n| t.hand(P1, n)).collect();
    t.advance_to(P0, Step::Upkeep);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    (t, theirs)
}

/// "Whenever Alex Wilder or another creature you control enters, if you cast it from anywhere
/// other than your hand, it gets +2/+0 and gains haste until end of turn."
#[test]
fn an_opponents_hand_is_other_than_your_hand() {
    cr!("603.4", "601.2a", "402.1");
    ruling!(
        "Virulent Swipe",
        "or from your opponent\u{2019}s hand due to Sen Triplets"
    );
    supported("Alex Wilder, Runaway");
    // Another creature.
    let (mut t, theirs) = sen_triplets(&["Hill Giant"]);
    t.battlefield(P0, "Alex Wilder, Runaway");
    mana_for(&mut t, P0, "Hill Giant");
    let spell = t.cast(P0, theirs[0]).go();
    t.resolve_all();
    let giant = t.g.current(spell);
    assert_eq!(t.obj(giant).controller, P0);
    let giant = (
        t.pt(giant),
        t.obj(giant).chars.has_keyword(KeywordKind::Haste),
    );
    // Alex Wilder themself.
    let (mut t, theirs) = sen_triplets(&["Alex Wilder, Runaway"]);
    mana_for(&mut t, P0, "Alex Wilder, Runaway");
    let spell = t.cast(P0, theirs[0]).go();
    t.resolve_all();
    let alex = t.g.current(spell);
    assert_eq!(t.obj(alex).controller, P0);
    let alex = (
        t.pt(alex),
        t.obj(alex).chars.has_keyword(KeywordKind::Haste),
    );
    // From P0's own hand: neither.
    let (mut t, _) = sen_triplets(&[]);
    t.battlefield(P0, "Alex Wilder, Runaway");
    let own = cast(&mut t, P0, "Hill Giant", &[]);
    t.resolve_all();
    let own = t.g.current(own);
    assert_eq!(t.pt(own), (3, 3));
    assert_eq!((giant, alex), (((5, 3), true), ((3, 3), true)));
}
