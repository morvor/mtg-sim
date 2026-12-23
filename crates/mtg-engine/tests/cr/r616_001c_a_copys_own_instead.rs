//! CR 616.1c, 614.12, 707.5: a permanent that would enter as a copy of one whose own effect
//! replaces its entering ("If this artifact would enter, you may discard a land card
//! instead. If you do, put this artifact onto the battlefield. If you don't, put it into
//! its owner's graveyard.", Mox Diamond) has that effect as it enters, and what it puts
//! onto the battlefield is the copy.

use crate::r614_audit_common::{cast, mana_for, obj, supported};
use mtg_data::{cr, interp};
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn sculpting_steel_copying_mox_diamond_enters_as_the_mox_its_effect_puts_there() {
    cr!("707.5", "616.1c", "614.12", "614.6");
    interp!("copy-effect-stays-through-the-copys-own-instead");
    supported("Mox Diamond");
    for discard in [true, false] {
        let mut t = TestGame::new(2);
        let mox = t.battlefield(P1, "Mox Diamond");
        let forest = t.hand(P0, "Forest");
        t.answer_choose(P0, &[obj(mox)]);
        t.answer_yes(P0, discard);
        t.answer_choose(P0, &[obj(forest)]);
        let steel = cast(&mut t, P0, "Sculpting Steel", &[]);
        t.resolve_all();
        let moxen = t.named_on_battlefield("Mox Diamond");
        assert_eq!(moxen.len(), if discard { 2 } else { 1 }, "{}", t.dump_log());
        assert_eq!(t.in_graveyard(P0, "Forest"), discard);
        assert_eq!(t.in_graveyard(P0, "Sculpting Steel"), !discard);
        if discard {
            let steel = t.g.current(steel);
            assert!(moxen.contains(&steel));
            let abilities = &t.obj_now(steel).chars.abilities;
            assert!(abilities.iter().any(|a| a.is_mana_ability()));
        }
    }
}

#[test]
fn vesuva_copying_lotus_vale_enters_tapped_as_the_land_its_effect_puts_there() {
    cr!("707.5", "616.1c", "614.12", "614.6");
    interp!("copy-effect-stays-through-the-copys-own-instead");
    supported("Vesuva");
    supported("Lotus Vale");
    let mut t = TestGame::new(2);
    let vale = t.battlefield(P1, "Lotus Vale");
    let lands = t.lands(P0, "Island", 3);
    let vesuva = t.hand(P0, "Vesuva");
    t.answer_choose(P0, &[obj(vale)]);
    t.answer_choose(P0, &[obj(lands[0]), obj(lands[1])]);
    t.play_land(P0, vesuva).unwrap();
    t.settle();
    // "You may have this land enter tapped as a copy of any land on the battlefield."
    let vesuva = t.g.current(vesuva);
    assert!(
        t.named_on_battlefield("Lotus Vale").contains(&vesuva),
        "{}",
        t.dump_log()
    );
    assert!(t.obj_now(vesuva).tapped);
    assert_eq!(t.named_on_battlefield("Island").len(), 1);
}

#[test]
fn a_token_copy_of_mox_diamond_enters_if_a_land_card_is_discarded() {
    cr!("707.5", "614.12", "614.6", "701.7a", "111.7", "704.5d");
    supported("Saheeli's Artistry");
    for discard in [true, false] {
        let mut t = TestGame::new(2);
        let mox = t.battlefield(P1, "Mox Diamond");
        let forest = t.hand(P0, "Forest");
        t.answer_yes(P0, discard);
        t.answer_choose(P0, &[obj(forest)]);
        mana_for(&mut t, P0, "Saheeli's Artistry");
        let artistry = t.hand(P0, "Saheeli's Artistry");
        t.cast(P0, artistry).modes(&[0]).target(mox).go();
        t.resolve_all();
        let moxen = t.named_on_battlefield("Mox Diamond");
        assert_eq!(moxen.len(), if discard { 2 } else { 1 }, "{}", t.dump_log());
        assert_eq!(t.in_graveyard(P0, "Forest"), discard);
        // (Without a discard it's put into P0's graveyard instead and ceases to exist.)
        assert!(!t.in_graveyard(P0, "Mox Diamond"));
        let created = t.g.history.tokens_created.get(&P0).copied();
        assert_eq!(created.unwrap_or(0), u32::from(discard));
    }
}
