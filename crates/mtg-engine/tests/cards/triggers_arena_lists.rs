//! Triggered abilities that MTG Arena lists for these cards (item `seventeen-lands-1`, the
//! check of section 8 of its report) and that no other test makes trigger for them: what makes
//! each trigger, near misses, and what it does.

use super::vg3_common::*;
use super::vg4a_common::modes;
use super::vg4h_common::only_targets;
use super::vg4i_common::*;
use mtg_engine::*;

#[test]
fn triggered_abilities_no_other_test_makes_trigger() {
    cases(&[
        // "Menace. Whenever this creature attacks a battle, double its power until end of turn."
        ("War-Trained Slasher", |t, n| {
            cr!("508.3a", "310.5", "701.10a", "701.10b", "514.2");
            let c = t.battlefield(P0, n);
            let b = board(t);
            let walker = t.battlefield(P1, "Ajani Goldmane");
            t.answer_choose(P0, &[pl(P1)]);
            let siege = etb(t, P0, "Invasion of Segovia");
            t.clear_answers();
            charge(t, &[(c, pl(P1)), (b.mine, obj(siege))], 0);
            end_combat(t);
            my_next(t);
            charge(t, &[(c, obj(walker))], 0);
            my_next(t);
            charge(t, &[(c, obj(siege)), (b.mine, obj(siege))], 1);
            // +X/+0, where X is its power as the ability resolves, and not a power it's set to.
            cast_n(t, P0, "Giant Growth", &[obj(c)], 0);
            t.resolve_all();
            is(t, c, (14, 6), &[K::Menace]);
            casts(t, P0, "Giant Growth", &[obj(c)], 0);
            is(t, c, (17, 9), &[K::Menace]);
            is(t, b.mine, (2, 2), &[]);
            over(t, c, (4, 3), &[K::Menace]);
        }),
        // "Menace. As an additional cost to cast black permanent spells, you may pay 2 life. ...
        // Whenever you cast a black permanent spell, target creature you control gets +1/+1 and
        // gains menace until end of turn."
        ("Defiler of Flesh", |t, n| {
            cr!("603.2", "601.2i", "110.4b", "611.2a", "514.2");
            let c = t.battlefield(P0, n);
            let b = board(t);
            // A black spell that isn't a permanent's, a green one, and the opponent's black one.
            casts(t, P0, "Sign in Blood", &[pl(P0)], 0);
            let more = casts(t, P0, "Grizzly Bears", &[], 0);
            p1_casts(t, "Walking Corpse", &[], 0);
            aim(t, b.mine);
            let corpse = cast_n(t, P0, "Walking Corpse", &[], 1);
            only_targets(t, &[c, b.mine, more]);
            t.resolve();
            is(t, b.mine, (3, 3), &[K::Menace]);
            assert!(t.g.stack.contains(&corpse), "the spell is still there");
            t.resolve_all();
            is(t, t.g.current(corpse), (2, 2), &[]);
            over(t, b.mine, (2, 2), &[]);
        }),
        // "Whenever you face a dilemma, each opponent loses 1 life and you gain 1 life. (You face
        // a dilemma as you choose one or more modes for a spell or ability.)"
        ("Obsidian Order Operative", |t, n| {
            cr!("700.17", "603.2", "119.3");
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            let b = board(t);
            casts(t, P0, "Giant Growth", &[obj(b.mine)], 0);
            // Healing Salve: "Choose one — Target player gains 3 life; or prevent the next 3
            // damage that would be dealt to any target this turn."
            modes(t, &[0]);
            casts(t, P0, "Healing Salve", &[pl(P0)], 1);
            assert_eq!([P0, P1, P2].map(|p| t.life(p)), [24, 19, 19]);
        }),
    ]);
}
