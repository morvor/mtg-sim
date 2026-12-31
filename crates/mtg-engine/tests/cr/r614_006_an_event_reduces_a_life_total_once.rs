//! CR 120.4d, 614.6, 810.9: an effect that looks at what would happen to a life total
//! (Enduring Angel's "If your life total would be reduced to 0 or less, instead ...", Worship's
//! "damage that would reduce your life total to less than 1 ...") looks at all that the event
//! does to it: every loss of life of both players who share it, and the life gained in it, as
//! the effects on them leave them. It replaces that once.

use crate::r614_audit_common::{cast_resolve, pick_replacements, replacement_choices, supported};
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const ANGEL: &str = "Enduring Angel // Angelic Enforcer";

/// P0 and P1, at `life`, against P2 and P3.
fn team_at(life: i32) -> TestGame {
    let mut t = TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]));
    set_life(&mut t, &[P0, P1], life);
    t
}

fn set_life(t: &mut TestGame, players: &[PlayerId], life: i32) {
    for p in players {
        t.g.players[p.idx()].life = life;
    }
}

/// Simultaneous combat damage of each amount to its player, from a creature of `from` each.
fn combat_damage(t: &mut TestGame, from: PlayerId, damage: &[(PlayerId, u32)]) {
    let events = (damage.iter())
        .map(|(p, n)| (t.battlefield(from, "Craw Wurm"), Entity::Player(*p), *n))
        .collect();
    t.g.deal_damage_batch(events, true);
    t.settle();
}

fn transformed(t: &TestGame, angel: ObjectId) -> bool {
    t.obj_now(angel).chars.name == "Angelic Enforcer"
}

#[test]
fn each_player_losing_life_reduces_a_teams_life_total_once() {
    cr!("810.9", "810.9a", "810.9c", "614.5", "614.6", "608.2e", "119.5");
    interp!("life-total-reduced-by-an-event-replaced-once");
    supported(ANGEL);
    // Enduring Angel: "If your life total would be reduced to 0 or less, instead transform this
    // creature and your life total becomes 3." Risky Shortcut's "Each player loses 2 life" has
    // P0's team lose 4: at 4 life or less, that's what is replaced, and the Angel transforms
    // once, not once for each of them (which would turn it back).
    for (life, ends_at, transforms) in [
        (6, 2, false),
        (5, 1, false),
        (4, 3, true),
        (3, 3, true),
        (2, 3, true),
    ] {
        let mut t = team_at(life);
        let angel = t.battlefield(P0, ANGEL);
        t.set_step(P0, Step::PrecombatMain);
        cast_resolve(&mut t, P0, "Risky Shortcut", &[]);
        assert_eq!(transformed(&t, angel), transforms, "at {life} life");
        assert_eq!([t.life(P0), t.life(P1)], [ends_at; 2], "at {life} life");
        assert!(!t.has_lost(P0));
    }
}

#[test]
fn damage_to_both_teammates_reduces_their_life_total_once() {
    cr!("120.4d", "510.2", "810.9", "810.9a", "614.5", "614.6");
    interp!("life-total-reduced-by-an-event-replaced-once");
    // At 5 life, whichever of the two would lose the last of it.
    for (damage, ends_at, transforms) in [
        ([6, 1], 3, true),
        ([1, 6], 3, true),
        ([3, 3], 3, true),
        ([6, 6], 3, true),
        ([2, 2], 1, false),
    ] {
        let mut t = team_at(5);
        let angel = t.battlefield(P0, ANGEL);
        combat_damage(&mut t, P2, &[(P0, damage[0]), (P1, damage[1])]);
        assert_eq!(transformed(&t, angel), transforms, "{damage:?}");
        assert_eq!([t.life(P0), t.life(P1)], [ends_at; 2], "{damage:?}");
        assert!(!t.has_lost(P0));
    }
}

#[test]
fn one_effect_is_chosen_for_what_an_event_does_to_a_life_total() {
    cr!("614.5", "616.1", "616.1f", "810.9a");
    interp!("life-total-reduced-by-an-event-replaced-once");
    // Worship: "If you control a creature, damage that would reduce your life total to less than
    // 1 reduces it to 1 instead." 3 damage to each of two teammates at 5 life would reduce it to
    // -1: Worship or Enduring Angel replaces that, and then the other has nothing to replace.
    for (picked, ends_at) in [("Enduring Angel", 3), ("Worship", 1)] {
        let mut t = team_at(5);
        let angel = t.battlefield(P0, ANGEL);
        t.battlefield(P0, "Worship");
        let pick = usize::from(picked == "Worship");
        for p in [P0, P1] {
            pick_replacements(&mut t, p, &[pick]);
        }
        combat_damage(&mut t, P2, &[(P0, 3), (P1, 3)]);
        let choices = replacement_choices(&t);
        assert_eq!(choices.len(), 1, "{choices:?}");
        assert!(choices[0].1[pick].starts_with(picked), "{choices:?}");
        assert_eq!(t.life(P0), ends_at, "{picked}");
        assert_eq!(transformed(&t, angel), picked == "Enduring Angel");
    }
    // Each of two teammates' Enduring Angels could replace it: one does.
    let mut t = team_at(5);
    let angels = [P0, P1].map(|p| t.battlefield(p, ANGEL));
    combat_damage(&mut t, P2, &[(P0, 6), (P1, 6)]);
    assert_eq!(replacement_choices(&t).len(), 1);
    let turned = angels.iter().filter(|a| transformed(&t, **a)).count();
    assert_eq!((turned, t.life(P0)), (1, 3));
}

#[test]
fn a_later_event_can_be_replaced_too() {
    cr!("614.5", "614.6", "616.1");
    // P0, at 3 life, controls two Enduring Angels. P1's Blood Tithe ("Each opponent loses 3
    // life. You gain life equal to the life lost this way.") would reduce their life total to 0
    // three times: each Angel applies to one of the first two, and then P0 loses. So it is if
    // the first loss is instead of the 4 life they'd gain from Sacred Nectar, for P1's Tainted
    // Remedy.
    for name in ["Blood Tithe", "Sacred Nectar", "Tainted Remedy"] {
        supported(name);
    }
    for remedy in [false, true] {
        let mut t = TestGame::new(2);
        if remedy {
            t.battlefield(P1, "Tainted Remedy");
        }
        let angels = [0, 1].map(|_| t.battlefield(P0, ANGEL));
        set_life(&mut t, &[P0], 3);
        for turned in 1..=2 {
            if remedy && turned == 1 {
                t.set_step(P0, Step::PrecombatMain);
                cast_resolve(&mut t, P0, "Sacred Nectar", &[]);
            } else {
                t.set_step(P1, Step::PrecombatMain);
                cast_resolve(&mut t, P1, "Blood Tithe", &[]);
            }
            assert_eq!([t.life(P0), t.life(P1)], [3, 20], "{remedy} {turned}");
            let enforcers = angels.iter().filter(|a| transformed(&t, **a)).count();
            assert_eq!(enforcers, turned, "{remedy}");
        }
        cast_resolve(&mut t, P1, "Blood Tithe", &[]);
        assert!(t.has_lost(P0), "{remedy}");
    }
}

#[test]
fn life_gained_in_the_event_counts_as_the_effects_on_it_leave_it() {
    cr!("120.4c", "120.4d", "120.3f", "616.1f", "616.2");
    interp!("life-floor-counts-life-gained-in-the-same-damage-event");
    interp!("life-total-reduced-by-an-event-replaced-once");
    // P0, at 5 life, is dealt 6 damage as their Vampire Nighthawk (lifelink) deals 2. The event
    // leaves them at 1. With Boon Reflection ("If you would gain life, you gain twice that much
    // life instead.") it leaves them at 3; with Sulfuric Vortex ("If a player would gain life,
    // that player gains no life instead."), it would at -1.
    for name in ["Worship", "Boon Reflection", "Sulfuric Vortex"] {
        supported(name);
    }
    for (other, unprotected) in [
        (None, 1),
        (Some("Boon Reflection"), 3),
        (Some("Sulfuric Vortex"), -1),
    ] {
        for (protection, reduced_to) in [("Worship", 1), (ANGEL, 3)] {
            let mut t = TestGame::new(2);
            let protection = t.battlefield(P0, protection);
            let nighthawk = t.battlefield(P0, "Vampire Nighthawk");
            if let Some(other) = other {
                t.battlefield(P0, other);
            }
            let wurm = t.battlefield(P1, "Craw Wurm");
            set_life(&mut t, &[P0], 5);
            t.g.deal_damage_batch(
                vec![
                    (wurm, Entity::Player(P0), 6),
                    (nighthawk, Entity::Player(P1), 2),
                ],
                true,
            );
            t.settle();
            let applies = unprotected < 1;
            let ends_at = if applies { reduced_to } else { unprotected };
            assert_eq!(t.life(P0), ends_at, "{other:?}");
            assert_eq!(transformed(&t, protection), applies && reduced_to == 3);
            assert!(!t.has_lost(P0));
        }
    }
    // CR 120.4d's example: at 2 life, P1 is dealt 5 damage by one creature, and Awe Strike
    // prevents another's 5 and has them gain that much. Worship isn't applied, unless they gain
    // no life. So it is with Shadowbane ("The next time a source of your choice would deal damage
    // to you ... this turn, prevent that damage. If damage from a black source is prevented this
    // way, you gain that much life.").
    supported("Shadowbane");
    for (spell, source, vortex, ends_at) in [
        ("Awe Strike", "Shivan Dragon", false, 2),
        ("Awe Strike", "Shivan Dragon", true, 1),
        ("Shadowbane", "Sengir Vampire", false, 2),
        ("Shadowbane", "Shivan Dragon", false, 1),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Worship");
        t.battlefield(P1, "Memnite");
        if vortex {
            t.battlefield(P0, "Sulfuric Vortex");
        }
        let sources = ["Shivan Dragon", source].map(|c| t.battlefield(P0, c));
        set_life(&mut t, &[P1], 2);
        t.set_step(P0, Step::PrecombatMain);
        let prevented = [Entity::Object(sources[1])];
        if spell == "Awe Strike" {
            cast_resolve(&mut t, P1, spell, &prevented);
        } else {
            t.answer_choose(P1, &prevented);
            cast_resolve(&mut t, P1, spell, &[]);
        }
        let damage = sources.map(|d| (d, Entity::Player(P1), 5));
        t.g.deal_damage_batch(damage.to_vec(), true);
        t.settle();
        assert_eq!(t.life(P1), ends_at, "{spell}, {source}, {vortex}");
    }
}

#[test]
fn damage_that_doesnt_cause_you_to_lose_life_causes_your_teammate_to() {
    cr!("810.9", "120.3a", "120.4c");
    ruling!(
        "Archon of Coronation",
        "While Archon of Coronation's last ability applies, damage dealt to you still has all effects other than causing you to lose life."
    );
    interp!("life-total-reduced-by-an-event-replaced-once");
    // Archon of Coronation: "As long as you're the monarch, damage doesn't cause you to lose
    // life." Its controller P1 is dealt 3 damage as P0 is dealt 6: the team loses 6. That's what
    // counts for P0's Enduring Angel.
    supported("Archon of Coronation");
    for (life, ends_at, transforms) in [(8, 2, false), (5, 3, true)] {
        let mut t = team_at(life);
        let angel = t.battlefield(P0, ANGEL);
        t.battlefield(P1, "Archon of Coronation");
        t.g.monarch = Some(P1);
        t.g.dirty = true;
        combat_damage(&mut t, P2, &[(P0, 6), (P1, 3)]);
        assert_eq!(t.life(P0), ends_at, "at {life} life");
        assert_eq!(transformed(&t, angel), transforms, "at {life} life");
    }
}

#[test]
fn life_lost_instead_of_gained_is_part_of_what_the_event_does() {
    cr!("614.5", "614.6", "616.1f", "120.4c", "119.5");
    interp!("life-total-reduced-by-an-event-replaced-once");
    // P1's Tainted Remedy: "If an opponent would gain life, that player loses that much life
    // instead." P0 is dealt 6 damage as their Baneslayer Angel (lifelink) deals 5: they lose 11,
    // which Enduring Angel replaces once, not once for each loss (which would turn it back).
    // With P0 the monarch and Archon of Coronation ("damage doesn't cause you to lose life"),
    // whose effect they choose first, they lose only the 5.
    supported("Tainted Remedy");
    for (archon, life, ends_at, transforms) in [
        (false, 12, 1, false),
        (false, 11, 3, true),
        (false, 6, 3, true),
        (false, 3, 3, true),
        (true, 6, 1, false),
        (true, 5, 3, true),
    ] {
        let mut t = TestGame::new(2);
        let angel = t.battlefield(P0, ANGEL);
        t.battlefield(P1, "Tainted Remedy");
        if archon {
            t.battlefield(P0, "Archon of Coronation");
            t.g.monarch = Some(P0);
            t.g.dirty = true;
            pick_replacements(&mut t, P0, &[1]);
        }
        set_life(&mut t, &[P0], life);
        let baneslayer = t.battlefield(P0, "Baneslayer Angel");
        let wurm = t.battlefield(P1, "Craw Wurm");
        let damage = [
            (wurm, Entity::Player(P0), 6),
            (baneslayer, Entity::Player(P1), 5),
        ];
        t.g.deal_damage_batch(damage.to_vec(), true);
        t.settle();
        let case = format!("at {life} life, Archon of Coronation: {archon}");
        let choices = replacement_choices(&t);
        assert_eq!(choices.len(), usize::from(archon), "{case}: {choices:?}");
        assert!(choices
            .iter()
            .all(|c| c.1[1].starts_with("Archon of Coronation")));
        assert_eq!(t.life(P0), ends_at, "{case}");
        assert_eq!(transformed(&t, angel), transforms, "{case}");
        assert!(!t.has_lost(P0));
    }
}

#[test]
fn what_applied_to_one_of_the_losses_replaced_doesnt_apply_to_what_replaces_them() {
    cr!("614.5", "614.6", "616.1f", "119.5", "120.4c", "810.9a");
    interp!("life-total-reduced-by-an-event-replaced-once");
    // P0, at 1 life, is dealt 3 damage as their Vampire Nighthawk (lifelink) deals 4, and P1's
    // Tainted Remedy has them lose that much life instead of gaining it. Enduring Angel replaces
    // both losses, so the Remedy has had its opportunity to affect what replaces them: the 2
    // life P0 gains to end up at 3. Without the lifelink it applies to that: they lose 2 life
    // instead, which a second Angel can replace in turn, and the Remedy not again.
    for (lifelink, angels, ends_at) in [(4, 1, 3), (0, 1, -1), (0, 2, 3)] {
        let mut t = TestGame::new(2);
        let angels: Vec<ObjectId> = (0..angels).map(|_| t.battlefield(P0, ANGEL)).collect();
        t.battlefield(P1, "Tainted Remedy");
        set_life(&mut t, &[P0], 1);
        let nighthawk = t.battlefield(P0, "Vampire Nighthawk");
        let wurm = t.battlefield(P1, "Craw Wurm");
        let mut damage = vec![(wurm, Entity::Player(P0), 3)];
        if lifelink > 0 {
            damage.push((nighthawk, Entity::Player(P1), lifelink));
        }
        t.g.deal_damage_batch(damage, true);
        assert_eq!(t.life(P0), ends_at, "{lifelink}, {} Angels", angels.len());
        assert!(angels.iter().all(|a| transformed(&t, *a)), "{lifelink}");
    }
    // P2's Bloodletter of Aclazotz: "If an opponent would lose life during your turn, they lose
    // twice that much life instead." It applies to P0's loss of life, and then P1 chooses
    // Enduring Angel for theirs, or, as the monarch, Archon of Coronation ("damage doesn't cause
    // you to lose life"), which leaves P0's for the Angel to replace. What they lose to end up
    // at 3 isn't doubled.
    supported("Bloodletter of Aclazotz");
    for (archon, life) in [(false, 7), (true, 4)] {
        let mut t = team_at(life);
        t.set_step(P2, Step::PrecombatMain);
        let angel = t.battlefield(P0, ANGEL);
        if archon {
            t.battlefield(P1, "Archon of Coronation");
            t.g.monarch = Some(P1);
            t.g.dirty = true;
        }
        t.battlefield(P2, "Bloodletter of Aclazotz");
        pick_replacements(&mut t, P1, &[usize::from(archon)]);
        combat_damage(&mut t, P2, &[(P0, 3), (P1, 3)]);
        let choices = replacement_choices(&t);
        assert_eq!(choices.len(), 1, "{choices:?}");
        let picked = &choices[0].1[usize::from(archon)];
        assert_eq!(picked.starts_with("Archon of Coronation"), archon);
        assert_eq!(picked.starts_with("Enduring Angel"), !archon);
        assert_eq!(t.life(P0), 3, "{archon}");
        assert!(transformed(&t, angel), "{archon}");
    }
}

#[test]
fn life_lost_instead_of_gained_comes_on_top_of_a_life_floor() {
    cr!("614.1a", "614.6", "120.3a", "120.3f", "120.4c");
    interp!("life-total-reduced-by-an-event-replaced-once");
    ruling!(
        "Worship",
        "Worship does not prevent loss of life, so loss of life bypasses Worship."
    );
    // Worship: "If you control a creature, damage that would reduce your life total to less than
    // 1 reduces it to 1 instead." P0 is dealt 6 damage as their Baneslayer Angel deals 5, and P1
    // controls Tainted Remedy: from 3 life, the damage leaves 1, and they lose 5 besides. From 8
    // life, the damage alone doesn't reduce their life total to less than 1. (Platinum Angel
    // keeps them in the game.)
    supported("Worship");
    for (life, ends_at) in [(3, -4), (8, -3)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Worship");
        t.battlefield(P0, "Platinum Angel");
        t.battlefield(P1, "Tainted Remedy");
        set_life(&mut t, &[P0], life);
        let baneslayer = t.battlefield(P0, "Baneslayer Angel");
        let wurm = t.battlefield(P1, "Craw Wurm");
        let damage = [
            (wurm, Entity::Player(P0), 6),
            (baneslayer, Entity::Player(P1), 5),
        ];
        t.g.deal_damage_batch(damage.to_vec(), true);
        t.settle();
        assert_eq!(t.life(P0), ends_at, "at {life} life");
    }
}

#[test]
fn a_life_total_that_cant_change_isnt_reduced() {
    cr!("614.17c", "120.3a", "120.3f", "120.4c");
    ruling!(
        "Platinum Emperion",
        "you won’t lose any life, but its controller will still gain that much life"
    );
    // Platinum Emperion: "Your life total can't change." P0, at 5 life, is dealt 6 damage by
    // Craw Wurm and 2 by Vampire Nighthawk (lifelink). They lose no life, so there's nothing
    // for Enduring Angel to replace; P1 gains 2.
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, ANGEL);
    t.battlefield(P0, "Platinum Emperion");
    set_life(&mut t, &[P0], 5);
    let damage = [("Craw Wurm", 6), ("Vampire Nighthawk", 2)]
        .map(|(c, n)| (t.battlefield(P1, c), Entity::Player(P0), n));
    t.g.deal_damage_batch(damage.to_vec(), true);
    t.settle();
    assert_eq!([t.life(P0), t.life(P1)], [5, 22]);
    assert!(!transformed(&t, angel));
}

/// Both teammates' unspent mana is lost as the step ends (CR 703.4q), and under Yurlok of Scorch
/// Thrash so is their life, at the same time: 3 each at 4 life is one reduction, to be replaced.
#[test]
fn life_lost_with_teammates_unspent_mana_is_one_reduction() {
    cr!("703.4q", "810.9", "614.6", "119.5");
    interp!("life-total-reduced-by-an-event-replaced-once");
    let mut t = team_at(4);
    let angel = t.battlefield(P0, ANGEL);
    t.battlefield(P2, "Yurlok of Scorch Thrash");
    t.battlefield(P2, "Exquisite Blood");
    let theirs = t.life(P2);
    for p in [P0, P1] {
        let pool = &mut t.g.players[p.idx()].mana_pool;
        pool.add_type(mtg_engine::mana::ManaType::R, 3);
    }
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(t.life(P0), 3);
    assert!(transformed(&t, angel));
    assert_eq!(t.life(P2), theirs + 1);
}
