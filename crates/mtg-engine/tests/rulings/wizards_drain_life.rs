//! How much life Drain Life gains, as Matt Tabak of Wizards answered on Bluesky
//! (`docs/wizards-answers/index.tsv`), by its Oracle text: "You gain life equal to the damage dealt,
//! but not more life than the player's life total before the damage was dealt, the planeswalker's
//! loyalty before the damage was dealt, or the creature's toughness."

use crate::r_p108_common::put_counters;
use crate::r_s01_common::{custom_card, supported};
use crate::wizards_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::counters::{DEFENSE, LOYALTY, MINUS1, PLUS1};
use mtg_engine::*;

/// P0 casts Drain Life with X at `target`; by how much P0's life changes.
fn drain(t: &mut TestGame, x: i64, target: impl Into<Entity>) -> i32 {
    supported("Drain Life");
    let life = t.life(P0);
    rich(t, P0);
    let card = t.hand(P0, "Drain Life");
    t.cast(P0, card).x(x).target(target.into()).go();
    t.settle();
    // (What triggers on casting it resolves first.)
    while t.stack_len() > 0 && !t.in_graveyard(P0, "Drain Life") {
        t.resolve();
    }
    assert!(t.in_graveyard(P0, "Drain Life"));
    t.life(P0) - life
}

/// P1 controls an enchantment with the last of Everlasting Torment's three abilities alone, so that
/// life can be gained.
fn withering_torment(t: &mut TestGame) {
    let text = "All damage is dealt as though its source had wither.";
    let torment = custom_card("Withering Torment", "Enchantment", "{2}{B}", None, text);
    t.custom(P1, torment, Zone::Battlefield);
}

/// The first three of https://bsky.app/profile/wotcmatt.bsky.social/post/3lxs2j7gnv22e (Matt Tabak,
/// Sep 1, 2025): X = 5 at Ugin's Conjurant with eight +1/+1 counters ("If damage would be dealt to
/// this creature while it has a +1/+1 counter on it, prevent that damage and remove that many +1/+1
/// counters from this creature."), none; X = 8 at a 5/5 with Everlasting Torment ("Players can't
/// gain life."), none; X = 8 at a battle with five defense counters, 8, as nothing limits the life
/// for a battle.
#[test]
fn drain_life_at_the_conjurant_under_the_torment_and_at_a_battle() {
    cr!("608.2c", "615.1", "101.2", "120.3h");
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
        let angel = t.battlefield(P1, "Baneslayer Angel");
        assert_eq!(t.pt(angel), (5, 5));
        assert_eq!(drain(&mut t, 8, angel), if torment { 0 } else { 5 });
        assert!(!t.on_battlefield(angel));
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
/// planeswalker's loyalty, not of a creature's toughness. "Withering Torment" is a custom card with
/// the wither ability alone; with Everlasting Torment itself no life is gained.
#[test]
fn drain_life_is_limited_by_the_toughness_left_after_wither() {
    cr!("608.2c", "608.2h", "702.80a", "120.3d", "101.2");
    for (torment, gained, left) in [
        (None, 5, (8, 8)),
        (Some("Withering Torment"), 3, (3, 3)),
        (Some("Everlasting Torment"), 0, (3, 3)),
    ] {
        let mut t = game_of(2);
        match torment {
            Some("Everlasting Torment") => {
                t.battlefield(P1, "Everlasting Torment");
            }
            Some(_) => withering_torment(&mut t),
            None => {}
        }
        // An 8/8.
        let wurm = t.battlefield(P1, "Ancient Brontodon");
        put_counters(&mut t, wurm, MINUS1, 1);
        assert_eq!(t.pt(wurm), (8, 8));
        assert_eq!(drain(&mut t, 5, wurm), gained, "{torment:?}");
        assert_eq!(t.pt(wurm), left, "{torment:?}");
    }
}

/// What an effect replaces with counters isn't dealt, unlike the damage of a source with wither:
/// P0's Soul-Scar Mage ("If a source you control would deal noncombat damage to a creature an
/// opponent controls, put that many -1/-1 counters on that creature instead.") and X = 5 at an 8/8
/// of P1, which is a 3/3 then, or at P0's own.
#[test]
fn drain_life_gains_nothing_for_damage_replaced_with_counters() {
    cr!("608.2c", "614.6", "120.3e");
    supported("Soul-Scar Mage");
    for (p, gained, left) in [(P1, 0, (3, 3)), (P0, 5, (8, 8))] {
        let mut t = game_of(2);
        t.battlefield(P0, "Soul-Scar Mage");
        let wurm = t.battlefield(p, "Ancient Brontodon");
        put_counters(&mut t, wurm, MINUS1, 1);
        assert_eq!(drain(&mut t, 5, wurm), gained);
        assert_eq!(t.pt(wurm), left);
        assert_eq!(t.obj(wurm).damage, gained as u32);
    }
}

/// See above: no life for a creature that has no toughness left once the damage is dealt. For a
/// planeswalker and a player the limit is what they had before it, also for the caster, who is at
/// -3 in between.
#[test]
fn drain_lifes_limit_is_looked_up_after_the_damage_only_for_a_creature() {
    cr!("608.2c", "608.2h", "107.1b", "120.3a", "120.3c", "120.3d");
    for x in [5, 8] {
        let mut t = game_of(2);
        withering_torment(&mut t);
        // A 5/5: a 0/0 or a -3/-3 by then.
        let angel = t.battlefield(P1, "Baneslayer Angel");
        assert_eq!(drain(&mut t, x, angel), 0, "{x}");
        assert!(!t.on_battlefield(angel));
    }
    for (x, gained) in [(2, 2), (8, 3)] {
        let mut t = game_of(2);
        let jace = t.battlefield(P1, "Jace Beleren");
        assert_eq!(t.counters(jace, LOYALTY), 3);
        assert_eq!(drain(&mut t, x, jace), gained, "{x}");
    }
    let mut t = game_of(2);
    t.g.lose_life(P1, 16);
    assert_eq!(drain(&mut t, 7, P1), 4);
    let mut t = game_of(2);
    t.g.lose_life(P0, 16);
    assert_eq!(drain(&mut t, 7, P0), 4 - 7);
    assert_eq!(t.life(P0), 1);
    assert!(!t.g.is_over());
}
