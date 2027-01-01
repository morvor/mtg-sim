//! Avatar Aang airbent himself: what Wizards' rules team answered on Bluesky
//! (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::obj;
use crate::r_s01_common::{supported, tokens};
use crate::r_s17_common::token_copy;
use crate::wizards_common::*;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

const AANG: &str = "Avatar Aang // Aang, Master of Elements";

/// The cards `p` draws as they cast `spell` at `targets` and everything resolves.
fn drawn_by(t: &mut TestGame, p: PlayerId, spell: &str, targets: &[Entity]) -> usize {
    let before = drawn(t, P0);
    rich(t, p);
    let card = t.hand(p, spell);
    t.cast(p, card).targets(targets).go();
    t.resolve_all();
    drawn(t, P0) - before
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3me2ww3jow22i (Jess Dunks, Feb 4, 2026): "Yes,
/// you should draw a card if you airbend Aang." ("Whenever you waterbend, earthbend, firebend, or
/// airbend, draw a card.") With Airbending Lesson ("Airbend target nonland permanent. Draw a card.")
/// that makes two; a token copy of Aang is no different.
#[test]
fn avatar_aang_sees_himself_airbent() {
    cr!("701.65b", "603.10a", "603.6c");
    interp!("airbent-permanent-sees-itself-airbent");
    supported(AANG);
    supported("Airbending Lesson");
    let mut t = game_of(2);
    let aang = t.battlefield(P0, AANG);
    assert_eq!(drawn_by(&mut t, P0, "Airbending Lesson", &[obj(aang)]), 2);
    let aang = t.g.current(aang);
    assert_eq!(t.zone(aang), Zone::Exile);
    // P0 may cast him for {2}.
    no_mana(&mut t, P0);
    crate::r_s04_common::add_mana(&mut t, P0, ManaType::C, 2);
    let airbent = CastMethod::Alternative(mtg_engine::kwa::bending::AIRBEND_METHOD);
    t.cast(P0, aang).method(airbent).go();

    let mut t = game_of(2);
    let original = t.battlefield(P1, AANG);
    let token = token_copy(&mut t, P0, original)[0];
    assert_eq!(drawn_by(&mut t, P0, "Airbending Lesson", &[obj(token)]), 2);
    assert!(tokens(&t, P0).is_empty());
}

/// Airbending him with another creature airbends once.
#[test]
fn airbending_avatar_aang_and_another_creature_triggers_once() {
    cr!("701.65b", "603.2c");
    interp!("airbent-permanent-sees-itself-airbent");
    supported("Whirlwind Technique");
    let mut t = game_of(2);
    let aang = t.battlefield(P0, AANG);
    let bears = t.battlefield(P0, "Grizzly Bears");
    // ("Target player draws two cards, then discards a card. Airbend up to two target creatures.")
    rich(&mut t, P0);
    let card = t.hand(P0, "Whirlwind Technique");
    t.answer_targets(P0, &[pl(P1)]);
    t.answer_targets(P0, &[obj(aang), obj(bears)]);
    t.cast(P0, card).go();
    t.resolve_all();
    assert!(t.in_exile("Avatar Aang") && t.in_exile("Grizzly Bears"));
    assert_eq!(drawn(&t, P0), 1);
}

/// Another creature airbent with Aang on the battlefield: once. By another player: not at all.
#[test]
fn avatar_aang_triggers_only_for_his_controllers_airbending() {
    cr!("701.65b", "603.2");
    let mut t = game_of(2);
    t.battlefield(P0, AANG);
    let bears = t.battlefield(P0, "Grizzly Bears");
    assert_eq!(drawn_by(&mut t, P0, "Airbending Lesson", &[obj(bears)]), 2);
    for p in [P0, P1] {
        let mut t = game_of(2);
        let aang = t.battlefield(P0, AANG);
        let n = drawn_by(&mut t, p, "Airbending Lesson", &[obj(aang)]);
        assert_eq!(n, if p == P0 { 2 } else { 0 });
    }
}
