//! How much life Drain Life gains, as Matt Tabak of Wizards answered on Bluesky
//! (`docs/wizards-answers/index.tsv`), by its Oracle text: "You gain life equal to the damage dealt,
//! but not more life than the player's life total before the damage was dealt, the planeswalker's
//! loyalty before the damage was dealt, or the creature's toughness."

use crate::r_p108_common::{obj, put_counters};
use crate::r_s01_common::{custom_card, supported};
use crate::wizards_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::counters::{DEFENSE, MINUS1, PLUS1};
use mtg_engine::*;

/// P0 casts Drain Life with X at `target`; the life P0 gains.
fn drain(t: &mut TestGame, x: i64, target: ObjectId) -> i32 {
    supported("Drain Life");
    let life = t.life(P0);
    rich(t, P0);
    let card = t.hand(P0, "Drain Life");
    t.cast(P0, card).x(x).target(obj(target)).go();
    t.resolve();
    assert!(t.in_graveyard(P0, "Drain Life"));
    t.life(P0) - life
}

/// The first three of https://bsky.app/profile/wotcmatt.bsky.social/post/3lxs2j7gnv22e (Matt Tabak,
/// Sep 1, 2025): X = 5 at Ugin's Conjurant with eight +1/+1 counters ("If damage would be dealt to
/// this creature while it has a +1/+1 counter on it, prevent that damage and remove that many +1/+1
/// counters from this creature."), none; X = 8 at a 5/5 with Everlasting Torment ("Players can't
/// gain life."), none; X = 8 at a battle with five defense counters, 8, as nothing limits the life
/// for a battle.
#[test]
fn drain_life_at_the_conjurant_under_the_torment_and_at_a_battle() {
    cr!("608.2c", "615.1", "119.7", "120.3h");
    let mut t = game_of(2);
    supported("Ugin's Conjurant");
    supported("Everlasting Torment");
    // (Placed with its counters at once: it's a 0/0 without them.)
    let conjurant = t.custom(
        P1,
        (*card::card("Ugin's Conjurant")).clone(),
        Zone::Battlefield,
    );
    put_counters(&mut t, conjurant, PLUS1, 8);
    assert_eq!(drain(&mut t, 5, conjurant), 0);
    assert_eq!(t.counters(conjurant, PLUS1), 3);
    for torment in [true, false] {
        let mut t = game_of(2);
        if torment {
            t.battlefield(P1, "Everlasting Torment");
        }
        // A 5/5.
        let dragon = t.battlefield(P1, "Baneslayer Angel");
        assert_eq!(t.pt(dragon), (5, 5));
        assert_eq!(drain(&mut t, 8, dragon), if torment { 0 } else { 5 });
        assert!(!t.on_battlefield(dragon));
    }
    supported("Invasion of Tarkir");
    let mut t = game_of(2);
    let battle = t.battlefield(P0, "Invasion of Tarkir");
    assert_eq!(t.counters(battle, DEFENSE), 5);
    assert_eq!(drain(&mut t, 8, battle), 8);
    assert_eq!((t.counters(battle, DEFENSE), t.life(P1)), (0, 20));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lxs6fu54kc2e (Matt Tabak, Sep 1, 2025), in
/// passing ("This would be true if not for the first ability of Everlasting Torment"): X = 5 dealt
/// as though with wither to an 8/8 leaves it a 3/3, and the limit is its toughness as the life is
/// gained, 3. The Oracle text says "before the damage was dealt" of a player's life total and a
/// planeswalker's loyalty, not of a creature's toughness. Everlasting Torment without its first
/// ability is a custom card here.
#[test]
fn drain_life_is_limited_by_the_toughness_left_after_wither() {
    cr!("608.2c", "608.2h", "702.80a", "120.3d");
    for wither in [true, false] {
        let mut t = game_of(2);
        if wither {
            let text = "All damage is dealt as though its source had wither.";
            let torment = custom_card("Withering Torment", "Enchantment", "{2}{B}", None, text);
            t.custom(P1, torment, Zone::Battlefield);
        }
        // An 8/8.
        let wurm = t.battlefield(P1, "Ancient Brontodon");
        put_counters(&mut t, wurm, MINUS1, 1);
        assert_eq!(t.pt(wurm), (8, 8));
        assert_eq!(drain(&mut t, 5, wurm), if wither { 3 } else { 5 });
        assert_eq!(t.pt(wurm), if wither { (3, 3) } else { (8, 8) });
    }
}
