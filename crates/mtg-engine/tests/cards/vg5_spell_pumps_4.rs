//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that pump or
//! shrink the creatures one player controls — you, a target player, your opponents — each
//! alone keeping a round-trip card from being verified. Each case checks the affected
//! creatures, another player's, one that came later where it matters, both sides of every
//! condition, and that the effect ends with the turn.

use super::vg5_common::*;
use super::vg5_spell_pumps::{cast_kicked, pts, untapped_lands, use_clue};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::ring::ring_bearer;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

#[test]
fn creatures_target_player_controls() {
    cr!("115.1", "611.2c", "514.2");
    cases(&[
        // "Creatures target player controls get +0/+1 and gain all creature types until end
        // of turn."
        ("Shields of Velis Vel", |t, n| {
            let all = |t: &TestGame, id: ObjectId| {
                mtg_engine::types::subtype_lists()
                    .creature
                    .iter()
                    .all(|x| t.obj_now(id).chars.has_subtype(x))
            };
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Craw Wurm");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[obj(a), obj(mine)]);
            pts(
                t,
                &[(a, (2, 3)), (b, (3, 4)), (mine, (6, 4))],
                "the target player's creatures",
            );
            assert!(all(t, a) && all(t, b), "all creature types");
            assert!(!t.obj_now(mine).chars.has_subtype("Goblin"));
            after_turn(t);
            pts(t, &[(a, (2, 2)), (b, (3, 3))], "until end of turn");
            let o = t.obj_now(a);
            assert!(o.chars.has_subtype("Bear") && !o.chars.has_subtype("Goblin"));
        }),
        // Day ({2}{W}): "Creatures target player controls get +1/+1 until end of turn."
        ("Night // Day", |t, n| {
            cr!("709.3", "709.3b");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Craw Wurm");
            let copter = t.battlefield(P1, "Smuggler's Copter");
            t.battlefield(P0, "Plains");
            t.lands(P0, "Wastes", 2);
            let c = t.hand(P0, n);
            t.cast(P0, c).method(CastMethod::Half(1)).target(P1).go();
            assert_eq!(untapped_lands(t, P0), 0, "{{2}}{{W}} paid");
            offers(t, &[pl(P0), pl(P1)], &[obj(a), obj(mine)]);
            t.resolve_all();
            pts(
                t,
                &[(a, (3, 3)), (b, (4, 4)), (mine, (6, 4))],
                "the target player's creatures",
            );
            crewed_later(t, copter);
            after_turn(t);
            pts(t, &[(a, (2, 2)), (b, (3, 3))], "until end of turn");
        }),
        // "Kicker {3}. Creatures target player controls get -1/-1 until end of turn. If this
        // spell was kicked, those creatures get -2/-2 until end of turn instead."
        ("Marsh Casualties", |t, n| {
            cr!("702.33a", "702.33d");
            for kicked in [false, true] {
                *t = TestGame::new(2);
                let a = t.battlefield(P1, "Craw Wurm");
                let b = t.battlefield(P1, "Hill Giant");
                let mine = t.battlefield(P0, "Craw Wurm");
                let copter = t.battlefield(P1, "Smuggler's Copter");
                cast_kicked(t, n, &["Wastes"; 3], kicked, &[], &[pl(P1)]);
                offers(t, &[pl(P0), pl(P1)], &[obj(a), obj(mine)]);
                crewed_later(t, copter);
                let d = if kicked { 2 } else { 1 };
                pts(
                    t,
                    &[(a, (6 - d, 4 - d)), (b, (3 - d, 3 - d)), (mine, (6, 4))],
                    "the target player's creatures",
                );
                after_turn(t);
                pts(t, &[(a, (6, 4)), (b, (3, 3))], "until end of turn");
            }
        }),
    ]);
}

#[test]
fn creatures_you_control() {
    cr!("611.2c", "514.2", "613.4c");
    cases(&[
        // "Creatures you control get +1/+0 and gain fear until end of turn."
        ("Dance of Shadows", |t, n| {
            cr!("702.36b");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let green = t.battlefield(P1, "Craw Wurm");
            let black = t.battlefield(P1, "Walking Corpse");
            let thopter = t.battlefield(P1, "Ornithopter");
            let ring = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P0, "Hill Giant");
            pts(
                t,
                &[(a, (3, 2)), (b, (4, 3)), (late, (3, 3)), (green, (6, 4))],
                "creatures you control as it resolved",
            );
            assert!(!kw(t, green, K::Fear) && !kw(t, ring, K::Fear));
            declared(t, &[a, b, late]);
            for x in [a, b] {
                assert!(!t.g.can_block(green, x), "neither artifact nor black");
                assert!(t.g.can_block(black, x) && t.g.can_block(thopter, x));
            }
            assert!(t.g.can_block(green, late), "no fear");
            after_turn(t);
            pts(t, &[(a, (2, 2)), (b, (3, 3))], "until end of turn");
            assert!(!kw(t, a, K::Fear));
        }),
        // "Creatures you control get +1/+0 and gain indestructible until end of turn."
        ("Make a Stand", |t, n| {
            cr!("702.12b");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P0, "Hill Giant");
            pts(
                t,
                &[(a, (3, 2)), (b, (4, 3)), (theirs, (6, 4)), (late, (3, 3))],
                "creatures you control as it resolved",
            );
            for id in [a, b, theirs, late, ring] {
                kill(t, id);
            }
            assert!(t.on_battlefield(a) && t.on_battlefield(b), "indestructible");
            assert!(!t.on_battlefield(theirs) && !t.on_battlefield(late));
            assert!(!t.on_battlefield(ring), "not a creature");
            after_turn(t);
            pts(t, &[(b, (3, 3))], "until end of turn");
            kill(t, a);
            assert!(!t.on_battlefield(a), "until end of turn");
        }),
        // "Creatures you control get +2/+2 and gain vigilance and lifelink until end of
        // turn."
        ("For the Emperor!", |t, n| {
            cr!("702.15b", "702.20b");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(a, (4, 4)), (b, (5, 5)), (theirs, (6, 4))],
                "creatures you control",
            );
            for id in [theirs, ring] {
                assert!(!kw(t, id, K::Vigilance) && !kw(t, id, K::Lifelink));
            }
            attack_p1(t, &[a, b]);
            assert_eq!((t.life(P0), t.life(P1)), (29, 11), "lifelink");
            assert!(!tapped(t, a) && !tapped(t, b), "vigilance");
            after_turn(t);
            pts(t, &[(a, (2, 2)), (b, (3, 3))], "until end of turn");
            assert!(!kw(t, a, K::Vigilance) && !kw(t, a, K::Lifelink));
        }),
        // "Kicker {B}. Creatures you control get +1/+1 until end of turn. If this spell was
        // kicked, Zombie creatures you control get an additional +2/+2 until end of turn."
        ("Strength of Night", |t, n| {
            cr!("702.33a", "702.33d");
            for kicked in [false, true] {
                *t = TestGame::new(2);
                let bears = t.battlefield(P0, "Grizzly Bears");
                let zombie = t.battlefield(P0, "Walking Corpse");
                let theirs = t.battlefield(P1, "Walking Corpse");
                let copter = t.battlefield(P0, "Smuggler's Copter");
                cast_kicked(t, n, &["Swamp"], kicked, &[], &[]);
                crewed_later(t, copter);
                let z = if kicked { 5 } else { 3 };
                pts(
                    t,
                    &[(bears, (3, 3)), (zombie, (z, z)), (theirs, (2, 2))],
                    "Zombies you control only if kicked",
                );
                after_turn(t);
                pts(t, &[(bears, (2, 2)), (zombie, (2, 2))], "until end of turn");
            }
        }),
        // "Creatures you control get +2/+0 until end of turn. If it's not your turn, untap
        // those creatures."
        ("Zealous Display", |t, n| {
            for active in [P0, P1] {
                *t = TestGame::new(2);
                t.set_step(active, Step::PrecombatMain);
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Hill Giant");
                let rock = t.battlefield(P0, "Mind Stone");
                let theirs = t.battlefield(P1, "Craw Wurm");
                for id in [a, b, rock, theirs] {
                    t.g.tap(id);
                }
                cast_resolve(t, P0, n, &[]);
                pts(
                    t,
                    &[(a, (4, 2)), (b, (5, 3)), (theirs, (6, 4))],
                    "creatures you control",
                );
                assert_eq!(tapped(t, a), active == P0, "only on another player's turn");
                assert_eq!(tapped(t, b), active == P0);
                assert!(tapped(t, theirs) && tapped(t, rock), "not those creatures");
                after_turn(t);
                pts(t, &[(a, (2, 2)), (b, (3, 3))], "until end of turn");
            }
        }),
        // "Creatures you control get +2/+1 until end of turn. Spell mastery — If there are
        // two or more instant and/or sorcery cards in your graveyard, those creatures also
        // gain vigilance until end of turn."
        ("Kytheon's Tactics", |t, n| {
            ruling!(
                "Kytheon's Tactics",
                "The spell itself won’t count because it’s still on the stack as you make this check."
            );
            for (mine_gy, vigilance) in [
                (&["Shock", "Grizzly Bears"][..], false),
                (&["Shock", "Divination"][..], true),
                (&["Shock", "Shock"][..], true),
            ] {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Hill Giant");
                let theirs = t.battlefield(P1, "Craw Wurm");
                for x in mine_gy {
                    t.graveyard(P0, x);
                }
                t.graveyard(P1, "Shock");
                t.graveyard(P1, "Divination");
                cast_resolve(t, P0, n, &[]);
                pts(
                    t,
                    &[(a, (4, 3)), (b, (5, 4)), (theirs, (6, 4))],
                    "creatures you control",
                );
                assert_eq!(kw(t, a, K::Vigilance), vigilance, "{mine_gy:?}");
                assert_eq!(kw(t, b, K::Vigilance), vigilance);
                if vigilance {
                    works(t, b, &[K::Vigilance]);
                }
                assert!(!kw(t, theirs, K::Vigilance));
                after_turn(t);
                pts(t, &[(a, (2, 2)), (b, (3, 3))], "until end of turn");
                assert!(!kw(t, a, K::Vigilance));
            }
        }),
        // "Creatures you control get +1/+1 until end of turn. Coven — If you control three or
        // more creatures with different powers, creatures you control get +2/+1 until end of
        // turn instead."
        ("Ritual of Hope", |t, n| {
            ruling!(
                "Ritual of Hope",
                "A 1/1 creature, a 2/1 creature, and another 2/1 creature aren't three creatures with different powers"
            );
            let a = t.battlefield(P0, "Fugitive Wizard");
            let b = t.battlefield(P0, "Elite Vanguard");
            let c = t.battlefield(P0, "Savannah Lions");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(a, (2, 2)), (b, (3, 2)), (c, (3, 2)), (theirs, (6, 4))],
                "powers 1, 2 and 2 (an opponent's 6; a Vehicle's 3)",
            );
            crewed_later(t, copter);
            after_turn(t);
            pts(t, &[(a, (1, 1)), (b, (2, 1))], "until end of turn");
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Fugitive Wizard");
            let b = t.battlefield(P0, "Elite Vanguard");
            let c = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(a, (3, 2)), (b, (4, 2)), (c, (5, 4)), (theirs, (6, 4))],
                "powers 1, 2 and 3: +2/+1 instead",
            );
            after_turn(t);
            pts(t, &[(a, (1, 1)), (c, (3, 3))], "until end of turn");
        }),
        // "Creatures you control get +2/+1 until end of turn. Investigate."
        ("On the Job", |t, n| {
            cr!("701.16a");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(a, (4, 3)), (b, (5, 4)), (theirs, (6, 4))],
                "creatures you control",
            );
            crewed_later(t, copter);
            use_clue(t);
            after_turn(t);
            pts(t, &[(a, (2, 2)), (b, (3, 3))], "until end of turn");
        }),
        // "Creatures you control get +X/+X until end of turn, where X is 1 plus the number of
        // cards named Kjeldoran War Cry in all graveyards."
        ("Kjeldoran War Cry", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Craw Wurm");
            t.graveyard(P0, "Shock");
            t.exile(P0, n);
            t.hand(P0, n);
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            crewed_later(t, copter);
            pts(
                t,
                &[(a, (3, 3)), (theirs, (6, 4))],
                "none in a graveyard: X is 1",
            );
            after_turn(t);
            pts(t, &[(a, (2, 2))], "until end of turn");
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Craw Wurm");
            t.graveyard(P0, n);
            t.graveyard(P1, n);
            t.graveyard(P1, n);
            t.graveyard(P1, "Shock");
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(a, (6, 6)), (theirs, (6, 4))],
                "one in yours and two in an opponent's: X is 4",
            );
        }),
        // "Creatures your opponents control get -1/-1 until end of turn. The Ring tempts
        // you."
        ("The Black Breath", |t, n| {
            cr!("701.54a", "701.54c");
            ruling!(
                "The Black Breath",
                "Then your emblem gains its next ability and you choose a creature you control to become (or remain) your Ring-bearer."
            );
            *t = TestGame::new(3);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P1, "Hill Giant");
            let elf = t.battlefield(P1, "Elvish Mystic");
            let d = t.battlefield(P2, "Craw Wurm");
            let copter = t.battlefield(P1, "Smuggler's Copter");
            t.answer_choose(P0, &[obj(a)]);
            cast_resolve(t, P0, n, &[]);
            pts(
                t,
                &[(a, (2, 2)), (b, (3, 3)), (c, (2, 2)), (d, (5, 3))],
                "each opponent's creatures",
            );
            crewed_later(t, copter);
            assert!(!t.on_battlefield(elf), "toughness 0");
            let o = last_offered(t);
            assert_eq!(o.len(), 2, "creatures you control: {o:?}");
            assert!(o.contains(&obj(a)) && o.contains(&obj(b)));
            assert_eq!(ring_bearer(&t.g, P0), Some(a));
            assert_eq!(ring_bearer(&t.g, P1), None);
            assert!(t.obj_now(a).chars.is_legendary() && !t.obj_now(b).chars.is_legendary());
            // The Ring-bearer can't be blocked by creatures with greater power.
            let ox = t.battlefield(P1, "Craw Wurm");
            declared(t, &[a, b]);
            assert!(t.g.can_block(c, a) && !t.g.can_block(ox, a));
            assert!(t.g.can_block(ox, b));
            after_turn(t);
            pts(t, &[(c, (3, 3)), (d, (6, 4))], "until end of turn");
        }),
    ]);
}
