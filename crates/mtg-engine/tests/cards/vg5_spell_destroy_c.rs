//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that destroy
//! (CR 701.8) as one mode among others ("Choose one —", "Choose one or both —", spree), each
//! alone keeping a round-trip card from being verified. Every mode of each card is cast in a
//! game of its own with near misses for its targets, the offered targets are checked, and so
//! is that the modes not chosen do nothing.

use super::vg5_common::*;
use super::vg5_return_2::choices_of;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// One permanent of each kind.
pub struct Kinds {
    /// Hill Giant (red 3/3, mana value 4).
    pub creature: ObjectId,
    /// Ornithopter (0/2, mana value 0).
    pub artifact_creature: ObjectId,
    /// Mind Stone (mana value 2).
    pub artifact: ObjectId,
    /// Intangible Virtue.
    pub enchantment: ObjectId,
    /// Ajani Goldmane (loyalty 4).
    pub planeswalker: ObjectId,
    /// Forest.
    pub land: ObjectId,
    /// Invasion of Segovia (blue, mana value 3).
    pub battle: ObjectId,
}

impl Kinds {
    pub fn all(&self) -> [ObjectId; 7] {
        [
            self.creature,
            self.artifact_creature,
            self.artifact,
            self.enchantment,
            self.planeswalker,
            self.land,
            self.battle,
        ]
    }
    /// Only `gone` left the battlefield.
    pub fn lost(&self, t: &TestGame, gone: &[ObjectId]) {
        for id in self.all() {
            let n = &t.obj_now(id).chars.name;
            assert_eq!(t.on_battlefield(id), !gone.contains(&id), "{n} stays");
        }
    }
}

/// Puts one permanent of each kind onto `p`'s battlefield.
pub fn kinds(t: &mut TestGame, p: PlayerId) -> Kinds {
    Kinds {
        creature: t.battlefield(p, "Hill Giant"),
        artifact_creature: t.battlefield(p, "Ornithopter"),
        artifact: t.battlefield(p, "Mind Stone"),
        enchantment: t.battlefield(p, "Intangible Virtue"),
        planeswalker: t.battlefield(p, "Ajani Goldmane"),
        land: t.battlefield(p, "Forest"),
        battle: t.battlefield(p, "Invasion of Segovia"),
    }
}

/// `ids` as target entities.
pub fn es(ids: &[ObjectId]) -> Vec<Entity> {
    ids.iter().map(|i| obj(*i)).collect()
}

/// P0's most recent target choice offered exactly `yes`, so neither a player nor any other
/// object of the game, such as the near misses `no`.
#[track_caller]
pub fn aims(t: &TestGame, yes: &[ObjectId], no: &[ObjectId]) {
    just(t, &offered(t), yes, no);
}

/// P0's `i`th target choice of the game offered exactly `yes`, and none of `no`.
#[track_caller]
pub fn aims_at(t: &TestGame, i: usize, yes: &[ObjectId], no: &[ObjectId]) {
    just(t, &target_choices(t, P0)[i], yes, no);
}

#[track_caller]
fn just(t: &TestGame, offer: &[Entity], yes: &[ObjectId], no: &[ObjectId]) {
    assert!(no.iter().all(|i| !yes.contains(i)));
    let name = |e: &Entity| match e {
        Entity::Object(i) => t.obj_now(*i).chars.name.to_string(),
        p => format!("{p:?}"),
    };
    let extra: Vec<String> = offer
        .iter()
        .filter(|e| !es(yes).contains(e))
        .map(name)
        .collect();
    assert!(extra.is_empty(), "also offered: {extra:?}");
    for e in es(yes) {
        assert!(offer.contains(&e), "{} not offered", name(&e));
    }
}

/// `id` was put into its owner's graveyard.
pub fn dead(t: &TestGame, id: ObjectId) -> bool {
    let o = t.obj_now(id);
    o.zone == Zone::Graveyard(o.owner)
}

/// The fewest and the most modes P0's most recent mode choice allowed, and the modes that
/// could be chosen.
pub fn modes_asked(t: &TestGame) -> (u32, u32, Vec<usize>) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseModes {
                min,
                max,
                available,
                ..
            } if p == P0 => Some((min, max, available)),
            _ => None,
        })
        .expect("no mode choice")
}

/// Gives `id`, whoever owns it, to `p`.
pub fn give(t: &mut TestGame, id: ObjectId, p: PlayerId) {
    let o = &mut t.g.objects[id.0 as usize];
    o.base_controller = p;
    o.controller = p;
    t.g.recompute();
    assert_eq!(t.obj_now(id).controller, p);
}

/// P1 casts the instant `name` (paid for) with `targets`, leaving it on the stack.
pub fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity]) -> ObjectId {
    let c = pay(t, P1, name);
    for e in targets {
        t.answer_targets(P1, &[*e]);
    }
    let s = t.cast(P1, c).go();
    t.g.current(s)
}

/// P0 casts `name` (paid for) with mode `m` at `target`; it alone resolves, and what is
/// under it stays on the stack.
pub fn respond(t: &mut TestGame, name: &str, m: usize, target: ObjectId) {
    let c = pay(t, P0, name);
    t.cast(P0, c).modes(&[m]).target(target).go();
    t.resolve();
}

#[test]
fn vg5_destroy_modes_with_damage() {
    cr!("700.2a", "700.2c", "701.8a", "115.1a", "120.3c", "120.3e");
    cases(&[
        // "Choose one — / • Rip Apart deals 3 damage to target creature or planeswalker. / •
        // Destroy target artifact or enchantment."
        ("Rip Apart", |t, n| {
            let k = kinds(t, P1);
            let wall = t.battlefield(P1, "Wall of Stone"); // 0/8
            cast_modes(t, n, &[0], &[obj(wall)]);
            aims(
                t,
                &[wall, k.creature, k.artifact_creature, k.planeswalker],
                &[k.artifact, k.enchantment, k.land],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert_eq!(damage(t, wall), 3);
            k.lost(t, &[]);
            cast_modes(t, n, &[0], &[obj(k.planeswalker)]);
            assert_eq!(t.counters(k.planeswalker, "loyalty"), 1);
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let mine = t.battlefield(P0, "Sol Ring");
            cast_modes(&mut t, n, &[1], &[obj(k.artifact)]);
            aims(
                &t,
                &[k.artifact, k.artifact_creature, k.enchantment, mine],
                &[k.creature, k.planeswalker, k.land],
            );
            k.lost(&t, &[k.artifact]);
            assert!(dead(&t, k.artifact));
            cast_modes(&mut t, n, &[1], &[obj(k.enchantment)]);
            k.lost(&t, &[k.artifact, k.enchantment]);
            assert_eq!(damage(&t, k.creature), 0);
        }),
        // "Convoke / Choose one — / • Shatter the Source deals 6 damage to target creature,
        // planeswalker, or battle. / • Destroy target artifact."
        ("Shatter the Source", |t, n| {
            cr!("120.3h");
            let k = kinds(t, P1);
            let wall = t.battlefield(P1, "Wall of Stone"); // 0/8
            let siege = t.battlefield(P0, "Invasion of Alara"); // defense 7
            t.g.add_counters(obj(k.planeswalker), "loyalty", 5, None); // 9
            cast_modes(t, n, &[0], &[obj(wall)]);
            aims(
                t,
                &[
                    wall,
                    k.creature,
                    k.artifact_creature,
                    k.planeswalker,
                    k.battle,
                    siege,
                ],
                &[k.artifact, k.enchantment, k.land],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert_eq!(damage(t, wall), 6);
            cast_modes(t, n, &[0], &[obj(k.planeswalker)]);
            assert_eq!(t.counters(k.planeswalker, "loyalty"), 3);
            cast_modes(t, n, &[0], &[obj(siege)]);
            assert_eq!(t.counters(siege, "defense"), 1);
            k.lost(t, &[]);
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            cast_modes(&mut t, n, &[1], &[obj(k.artifact)]);
            aims(
                &t,
                &[k.artifact, k.artifact_creature],
                &[k.creature, k.enchantment, k.planeswalker, k.land],
            );
            k.lost(&t, &[k.artifact]);
        }),
        // "Choose one — / • Brotherhood's End deals 3 damage to each creature and each
        // planeswalker. / • Destroy all artifacts with mana value 3 or less."
        ("Brotherhood's End", |t, n| {
            let k = kinds(t, P1);
            let mine = kinds(t, P0);
            let wall = t.battlefield(P1, "Wall of Stone");
            let ox = t.battlefield(P0, "Pillarfield Ox"); // 2/4
            cast_modes(t, n, &[0], &[]);
            assert_eq!((damage(t, wall), damage(t, ox)), (3, 3));
            for x in [&k, &mine] {
                x.lost(t, &[x.creature, x.artifact_creature]);
                assert_eq!(t.counters(x.planeswalker, "loyalty"), 1);
                assert_eq!(t.counters(x.battle, "defense"), 4, "a battle is neither");
            }
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            assert_eq!(modes_asked(t).1, 1, "choose one");
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let mine = kinds(&mut t, P0);
            let three = t.battlefield(P1, "Manalith");
            let four = t.battlefield(P1, "Icy Manipulator");
            let citadel = t.battlefield(P1, "Darksteel Citadel");
            let seat = t.battlefield(P1, "Seat of the Synod");
            cast_modes(&mut t, n, &[1], &[]);
            for x in [&k, &mine] {
                x.lost(&t, &[x.artifact, x.artifact_creature]);
                assert_eq!(t.counters(x.planeswalker, "loyalty"), 4);
            }
            assert!(dead(&t, three), "mana value 3");
            assert!(t.on_battlefield(four), "mana value 4");
            assert!(dead(&t, seat), "an artifact land has mana value 0");
            assert!(t.on_battlefield(citadel), "indestructible");
            assert_eq!(damage(&t, k.creature), 0);
        }),
        // "Choose one — / • Thraben Charm deals damage equal to twice the number of creatures
        // you control to target creature. / • Destroy target enchantment. / • Exile any
        // number of target players' graveyards."
        ("Thraben Charm", |t, n| {
            cr!("701.13a");
            let k = kinds(t, P1);
            let wall = t.battlefield(P1, "Wall of Stone");
            let mine = ["Grizzly Bears", "Ornithopter"].map(|c| t.battlefield(P0, c));
            t.battlefield(P0, "Sol Ring");
            cast_modes(t, n, &[0], &[obj(wall)]);
            aims(
                t,
                &[wall, k.creature, k.artifact_creature, mine[0], mine[1]],
                &[k.artifact, k.enchantment, k.planeswalker, k.land],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            // (P1 controls three.)
            assert_eq!(damage(t, wall), 4, "two creatures you control");
            k.lost(t, &[]);
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            cast_modes(&mut t, n, &[1], &[obj(k.enchantment)]);
            aims(
                &t,
                &[k.enchantment],
                &[
                    k.creature,
                    k.artifact_creature,
                    k.artifact,
                    k.planeswalker,
                    k.land,
                ],
            );
            k.lost(&t, &[k.enchantment]);
            // Two of three players.
            fn yards(n: &str, who: &[PlayerId]) -> [usize; 3] {
                let mut t = TestGame::new(3);
                for p in [P0, P1, P2] {
                    t.graveyard(p, "Shock");
                    t.graveyard(p, "Hill Giant");
                }
                let c = pay(&mut t, P0, n);
                let who: Vec<Entity> = who.iter().map(|p| pl(*p)).collect();
                t.answer_targets(P0, &who);
                t.cast(P0, c).modes(&[2]).go();
                t.resolve_all();
                offers(&t, &[pl(P0), pl(P1), pl(P2)], &[]);
                let exiled = t.g.exile.len();
                assert_eq!(exiled, 2 * who.len(), "exiled");
                [P0, P1, P2].map(|p| t.graveyard_size(p))
            }
            // (P0's holds Thraben Charm itself.)
            assert_eq!(yards(n, &[P0, P2]), [1, 2, 0]);
            assert_eq!(yards(n, &[P1]), [3, 0, 2]);
            assert_eq!(yards(n, &[]), [3, 2, 2], "any number");
        }),
        // "Spree / + {2} — Explosive Derailment deals 4 damage to target creature. / + {2} —
        // Destroy target artifact."
        ("Explosive Derailment", |t, n| {
            cr!("702.172a", "700.2h");
            fn cast(
                t: &mut TestGame,
                n: &str,
                wastes: usize,
                m: &[usize],
                to: &[ObjectId],
            ) -> bool {
                t.lands(P0, "Wastes", wastes);
                t.battlefield(P0, "Mountain");
                let c = t.hand(P0, n);
                for e in to {
                    t.answer_targets(P0, &[obj(*e)]);
                }
                let ok = t.cast(P0, c).modes(m).try_go().is_ok();
                if ok {
                    t.resolve_all();
                }
                ok
            }
            // {R}{2} for one mode.
            let k = kinds(t, P1);
            let wall = t.battlefield(P1, "Wall of Stone");
            assert!(cast(t, n, 2, &[0], &[wall]));
            aims(
                t,
                &[wall, k.creature, k.artifact_creature],
                &[k.artifact, k.enchantment, k.planeswalker, k.land],
            );
            assert_eq!(untapped(t, P0, "Wastes") + untapped(t, P0, "Mountain"), 0);
            assert_eq!(damage(t, wall), 4);
            k.lost(t, &[]);
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            assert!(cast(&mut t, n, 2, &[1], &[k.artifact]));
            aims(
                &t,
                &[k.artifact, k.artifact_creature],
                &[k.creature, k.enchantment, k.planeswalker, k.land],
            );
            k.lost(&t, &[k.artifact]);
            assert_eq!(damage(&t, k.creature), 0);
            // Both: {R}{2}{2}.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let wall = t.battlefield(P1, "Wall of Stone");
            assert!(cast(&mut t, n, 4, &[0, 1], &[wall, k.artifact]));
            assert_eq!(untapped(&t, P0, "Wastes") + untapped(&t, P0, "Mountain"), 0);
            assert_eq!(damage(&t, wall), 4);
            k.lost(&t, &[k.artifact]);
            // At least one mode, and its cost, are needed.
            ruling!(
                "Explosive Derailment",
                "You must choose at least one of the listed modes and pay its associated additional cost"
            );
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            assert!(!cast(&mut t, n, 1, &[1], &[k.artifact]), "{{1}} short");
            k.lost(&t, &[]);
        }),
        // "Choose one or both — / • Pinecone Strike deals 3 damage to target creature. If that
        // creature would die this turn, exile it instead. / • Destroy target artifact token."
        ("Pinecone Strike", |t, n| {
            cr!("614.1a", "514.2");
            let k = kinds(t, P1);
            let clue = {
                t.enter(P1, "Thraben Inspector");
                t.resolve_all();
                all_tokens(t, P1)[0]
            };
            let inspector = t.named_on_battlefield("Thraben Inspector")[0];
            cast_modes(t, n, &[0], &[obj(k.creature)]);
            aims(
                t,
                &[k.creature, k.artifact_creature, inspector],
                &[k.artifact, k.enchantment, k.planeswalker, k.land, clue],
            );
            let (lo, hi, _) = modes_asked(t);
            assert_eq!((lo, hi), (1, 2), "one or both");
            assert_eq!(t.zone(k.creature), Zone::Exile, "3 damage; exiled instead");
            assert!(t.on_battlefield(clue));
            // It survives, and is exiled when it would die later this turn; another creature
            // isn't.
            let mut t = TestGame::new(2);
            let ox = t.battlefield(P1, "Pillarfield Ox"); // 2/4
            let other = t.battlefield(P1, "Pillarfield Ox");
            cast_modes(&mut t, n, &[0], &[obj(ox)]);
            assert_eq!(damage(&t, ox), 3);
            kill(&mut t, ox);
            kill(&mut t, other);
            assert_eq!(t.zone(ox), Zone::Exile);
            assert!(dead(&t, other));
            // Next turn it dies as usual.
            let mut t = TestGame::new(2);
            let ox = t.battlefield(P1, "Pillarfield Ox");
            cast_modes(&mut t, n, &[0], &[obj(ox)]);
            after_turn(&mut t);
            kill(&mut t, ox);
            assert!(dead(&t, ox), "this turn");
            // The token alone, then both.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            t.enter(P1, "Thraben Inspector"); // a Clue
            t.enter(P1, "Attended Knight"); // a Soldier
            t.resolve_all();
            let clue = tokens(&t, P1, "Clue")[0];
            let soldier = tokens(&t, P1, "Soldier")[0];
            cast_modes(&mut t, n, &[1], &[obj(clue)]);
            aims(
                &t,
                &[clue],
                &[
                    soldier,
                    k.creature,
                    k.artifact_creature,
                    k.artifact,
                    k.enchantment,
                ],
            );
            assert!(!t.on_battlefield(clue));
            k.lost(&t, &[]);
            t.enter(P1, "Thraben Inspector");
            t.resolve_all();
            let clue = tokens(&t, P1, "Clue")[0];
            cast_modes(&mut t, n, &[0, 1], &[obj(k.creature), obj(clue)]);
            assert_eq!(t.zone(k.creature), Zone::Exile);
            assert!(!t.on_battlefield(clue));
        }),
        // "Choose one or more — / • Destroy target artifact. / • Destroy target creature. / •
        // Kill! Maim! Burn! deals 3 damage to target player."
        ("Kill! Maim! Burn!", |t, n| {
            cr!("120.3a");
            let k = kinds(t, P1);
            let bears = t.battlefield(P0, "Grizzly Bears");
            cast_modes(
                t,
                n,
                &[0, 1, 2],
                &[obj(k.artifact), obj(k.creature), pl(P1)],
            );
            let (lo, hi, _) = modes_asked(t);
            assert_eq!((lo, hi), (1, 3), "one or more");
            aims_at(
                t,
                0,
                &[k.artifact, k.artifact_creature],
                &[k.creature, k.enchantment, k.planeswalker, k.land],
            );
            aims_at(
                t,
                1,
                &[k.creature, k.artifact_creature, bears],
                &[k.artifact, k.enchantment, k.planeswalker, k.land],
            );
            let mut who = offered(t);
            who.sort();
            assert_eq!(who, vec![pl(P0), pl(P1)], "a player, not a planeswalker");
            k.lost(t, &[k.artifact, k.creature]);
            assert_eq!((t.life(P0), t.life(P1)), (20, 17));
            // Each alone.
            for (m, gone, life) in [(0, true, 20), (1, false, 20), (2, false, 17)] {
                let mut t = TestGame::new(2);
                let k = kinds(&mut t, P1);
                let to = [obj(k.artifact), obj(k.creature), pl(P1)][m];
                cast_modes(&mut t, n, &[m], &[to]);
                assert_eq!(dead(&t, k.artifact), gone);
                assert_eq!(dead(&t, k.creature), m == 1);
                assert_eq!((t.life(P0), t.life(P1)), (20, life));
            }
            // Two of the three.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            cast_modes(&mut t, n, &[0, 2], &[obj(k.artifact), pl(P0)]);
            k.lost(&t, &[k.artifact]);
            assert_eq!((t.life(P0), t.life(P1)), (17, 20));
        }),
    ]);
}

#[test]
fn vg5_destroy_modes_with_creatures() {
    cr!("700.2a", "700.2c", "701.8a", "115.1a", "608.2c");
    cases(&[
        // "Choose one — / • Destroy target artifact. / • Destroy target enchantment. / •
        // Destroy target artifact and target enchantment."
        ("Hull Breach", |t, n| {
            let k = kinds(t, P1);
            let not_artifact = [k.creature, k.enchantment, k.planeswalker, k.land];
            let not_ench = [
                k.creature,
                k.artifact_creature,
                k.artifact,
                k.planeswalker,
                k.land,
            ];
            cast_modes(t, n, &[0], &[obj(k.artifact)]);
            aims(t, &[k.artifact, k.artifact_creature], &not_artifact);
            assert_eq!(modes_asked(t).1, 1, "choose one");
            k.lost(t, &[k.artifact]);
            cast_modes(t, n, &[1], &[obj(k.enchantment)]);
            aims(
                t,
                &[k.enchantment],
                &[k.creature, k.artifact_creature, k.planeswalker],
            );
            k.lost(t, &[k.artifact, k.enchantment]);
            let mut t = TestGame::new(2);
            let k2 = kinds(&mut t, P1);
            cast_modes(&mut t, n, &[2], &[obj(k2.artifact), obj(k2.enchantment)]);
            aims_at(&t, 0, &[k2.artifact, k2.artifact_creature], &not_artifact);
            aims_at(&t, 1, &[k2.enchantment], &not_ench);
            k2.lost(&t, &[k2.artifact, k2.enchantment]);
            // With no artifact, only the second mode can be chosen.
            let mut t = TestGame::new(2);
            let e = t.battlefield(P1, "Intangible Virtue");
            cast_modes(&mut t, n, &[1], &[obj(e)]);
            assert_eq!(modes_asked(&t).2, vec![1]);
            assert!(dead(&t, e));
        }),
        // "Choose one — / • Destroy target artifact creature. / • Attacking creatures get
        // +1/+0 until end of turn. / • Target creature with power 2 or less can't be blocked
        // this turn."
        ("Hearth Charm", |t, n| {
            cr!("508.1k", "509.1b", "514.2");
            let k = kinds(t, P1);
            cast_modes(t, n, &[0], &[obj(k.artifact_creature)]);
            aims(
                t,
                &[k.artifact_creature],
                &[
                    k.creature,
                    k.artifact,
                    k.enchantment,
                    k.planeswalker,
                    k.land,
                ],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            k.lost(t, &[k.artifact_creature]);
            // Every attacking creature, also an opponent's.
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let home = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            declare(&mut t, &[(a, pl(P0)), (b, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            cast_modes(&mut t, n, &[1], &[]);
            assert_eq!((pt(&mut t, a), pt(&mut t, b)), ((4, 3), (3, 2)));
            assert_eq!((pt(&mut t, home), pt(&mut t, mine)), ((3, 3), (3, 3)));
            t.advance_to(P1, Step::PostcombatMain);
            assert_eq!(t.life(P0), 13);
            assert_eq!(pt(&mut t, a), (4, 3), "until end of turn");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(pt(&mut t, a), (3, 3));
            // Power 2 at most.
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let bears2 = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let wall = t.battlefield(P1, "Wall of Stone");
            fn may_block(t: &TestGame, blocker: ObjectId) -> Vec<ObjectId> {
                let o = t.asked().into_iter().rev().find_map(|(_, d)| match d {
                    Decision::DeclareBlockers { options } => Some(options),
                    _ => None,
                });
                let o = o.expect("blockers were declared");
                o.into_iter()
                    .find(|(b, _)| *b == blocker)
                    .map_or(vec![], |x| x.1)
            }
            cast_modes(&mut t, n, &[2], &[obj(bears)]);
            aims(&t, &[bears, bears2, wall], &[giant, ring]);
            t.attack(&[(bears, pl(P1)), (bears2, pl(P1))], &[]);
            assert_eq!(may_block(&t, wall), vec![bears2]);
            // Two turns later it can be blocked again.
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            t.attack(&[(bears, pl(P1))], &[]);
            assert_eq!(may_block(&t, wall), vec![bears], "this turn");
        }),
        // "Choose one — / • Destroy target artifact or enchantment. / • Target creature you
        // control explores, then it explores again."
        ("Over the Edge", |t, n| {
            cr!("701.44a");
            let k = kinds(t, P1);
            cast_modes(t, n, &[0], &[obj(k.enchantment)]);
            aims(
                t,
                &[k.artifact, k.artifact_creature, k.enchantment],
                &[k.creature, k.planeswalker, k.land],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            k.lost(t, &[k.enchantment]);
            cast_modes(t, n, &[0], &[obj(k.artifact)]);
            k.lost(t, &[k.enchantment, k.artifact]);
            // A land, then a nonland card.
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let shock = t.library_top(P0, "Shock");
            let forest = t.library_top(P0, "Forest");
            t.answer_yes(P0, true); // into the graveyard
            cast_modes(&mut t, n, &[1], &[obj(bears)]);
            aims(&t, &[bears], &[theirs, ring]);
            assert_eq!(t.zone(forest), Zone::Hand(P0));
            assert_eq!(t.zone(shock), Zone::Graveyard(P0));
            assert_eq!(t.counters(bears, "+1/+1"), 1);
            // The same nonland card twice, left on top.
            ruling!(
                "Over the Edge",
                "If you reveal a nonland card when a creature explores and leave it on top of your library, then the creature explores again immediately afterwards, you'll reveal the same card again."
            );
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let under = t.library_top(P0, "Forest");
            let shock = t.library_top(P0, "Shock");
            t.answer_yes(P0, false);
            t.answer_yes(P0, false);
            cast_modes(&mut t, n, &[1], &[obj(bears)]);
            assert_eq!(t.counters(bears, "+1/+1"), 2);
            assert_eq!(pt(&mut t, bears), (4, 4));
            assert_eq!(top(&t, P0), t.g.current(shock));
            assert_eq!(t.zone(under), Zone::Library(P0));
            assert_eq!(t.hand_size(P0), 0);
        }),
        // "Choose one — / • Destroy target creature. / • Return target creature card from your
        // graveyard to the battlefield. / Entwine—Sacrifice three lands."
        ("Betrayal of Flesh", |t, n| {
            cr!("702.42a");
            let k = kinds(t, P1);
            let mine = t.battlefield(P0, "Hill Giant");
            t.cast_kept(n, &[0], &[obj(k.creature)]);
            aims(
                t,
                &[k.creature, k.artifact_creature, mine],
                &[k.artifact, k.enchantment, k.planeswalker, k.land],
            );
            k.lost(t, &[k.creature]);
            assert_eq!(lands(t, P0), 6, "no entwine cost");
            let mut t = TestGame::new(2);
            let wurm = t.graveyard(P0, "Craw Wurm");
            let ring = t.graveyard(P0, "Sol Ring");
            let theirs = t.graveyard(P1, "Craw Wurm");
            t.cast_kept(n, &[1], &[obj(wurm)]);
            aims(&t, &[wurm], &[ring, theirs]);
            assert!(t.on_battlefield(wurm) && !tapped(&t, wurm));
            assert_eq!(t.obj_now(wurm).controller, P0);
            // Both, sacrificing three of the lands that paid for it.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let mine = kinds(&mut t, P0);
            let wurm = t.graveyard(P0, "Craw Wurm");
            let c = pay(&mut t, P0, n);
            t.answer_targets(P0, &[obj(k.creature)]);
            t.answer_targets(P0, &[obj(wurm)]);
            t.cast(P0, c).kicked(true).go();
            let (o, lo, hi) = choices_of(&t, P0).pop().expect("entwine");
            assert_eq!((o.len(), lo, hi), (7, 3, 3), "P0's lands: {o:?}");
            assert!(o.contains(&obj(mine.land)), "any land");
            assert_eq!(lands(&t, P0), 4, "three lands sacrificed");
            t.resolve_all();
            k.lost(&t, &[k.creature]);
            assert!(t.on_battlefield(wurm));
        }),
        // "Choose one — / • Destroy target creature or planeswalker. / • Return target Zombie
        // creature card from your graveyard to the battlefield tapped."
        ("Deadly Plot", |t, n| {
            let k = kinds(t, P1);
            cast_modes(t, n, &[0], &[obj(k.planeswalker)]);
            aims(
                t,
                &[k.creature, k.artifact_creature, k.planeswalker],
                &[k.artifact, k.enchantment, k.land],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            k.lost(t, &[k.planeswalker]);
            cast_modes(t, n, &[0], &[obj(k.creature)]);
            k.lost(t, &[k.planeswalker, k.creature]);
            let mut t = TestGame::new(2);
            let z = t.graveyard(P0, "Zombie Goliath");
            let bears = t.graveyard(P0, "Grizzly Bears");
            // A Zombie card (changeling) that isn't a creature card.
            let core = t.graveyard(P0, "Firdoch Core");
            let theirs = t.graveyard(P1, "Zombie Goliath");
            cast_modes(&mut t, n, &[1], &[obj(z)]);
            aims(&t, &[z], &[bears, core, theirs]);
            assert!(t.on_battlefield(z) && tapped(&t, z));
            assert_eq!(t.obj_now(z).controller, P0);
        }),
        // "Choose one — / • Look Around — Mill three cards. You may put a permanent card from
        // among them into your hand. You gain 3 life. / • Bring Down — Destroy target creature
        // with flying."
        ("Scout the City", |t, n| {
            cr!("701.17a", "110.4a");
            let mill = |t: &mut TestGame, first: &str, take: Option<usize>| {
                let old = t.graveyard(P0, "Hill Giant");
                let under = t.library_top(P0, "Sol Ring");
                let mut l = [first, "Grizzly Bears", "Shock"]
                    .map(|c| t.library_top(P0, c))
                    .to_vec();
                let es: Vec<Entity> = take.iter().map(|i| obj(l[*i])).collect();
                t.answer_choose_moved(P0, &es);
                cast_modes(t, n, &[0], &[]);
                // The first two, permanent cards, as they were in the graveyard.
                let mut names: Vec<String> = last_offered(t)
                    .iter()
                    .map(|e| t.g.obj(e.object().unwrap()).chars.name.to_string())
                    .collect();
                names.sort();
                let mut want = [first, "Grizzly Bears"];
                want.sort();
                assert_eq!(names, want, "the milled permanent cards");
                let many = t.asked().into_iter().rev().find_map(|(_, d)| match d {
                    Decision::ChooseEntities { min, max, .. } => Some((min, max)),
                    _ => None,
                });
                assert_eq!(many, Some((0, 1)), "you may put one");
                assert_eq!(t.zone(under), Zone::Library(P0), "three cards");
                assert_eq!((t.life(P0), t.life(P1)), (23, 20));
                l.push(old);
                l
            };
            let l = mill(t, "Forest", Some(1));
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert_eq!(t.zone(l[1]), Zone::Hand(P0));
            for i in [0, 2, 3] {
                assert_eq!(t.zone(l[i]), Zone::Graveyard(P0));
            }
            let mut t = TestGame::new(2);
            let l = mill(&mut t, "Invasion of Segovia", None);
            assert!(l.iter().all(|i| t.zone(*i) == Zone::Graveyard(P0)));
            assert_eq!(t.hand_size(P0), 0, "may");
            let mut t = TestGame::new(2);
            let drake = t.battlefield(P1, "Wind Drake");
            let spider = t.battlefield(P1, "Giant Spider"); // reach
            let copter = t.battlefield(P1, "Smuggler's Copter"); // flying, not a creature
            cast_modes(&mut t, n, &[1], &[obj(drake)]);
            aims(&t, &[drake], &[spider, copter]);
            assert!(dead(&t, drake));
            assert_eq!((t.life(P0), t.library_size(P0)), (20, 30));
        }),
        // "Choose one — / • Target creature gains indestructible until end of turn. / •
        // Destroy target creature with toughness 4 or greater."
        ("Valorous Stance", |t, n| {
            cr!("702.12b", "514.2");
            let k = kinds(t, P1);
            let mine = t.battlefield(P0, "Hill Giant");
            cast_modes(t, n, &[0], &[obj(mine)]);
            aims(
                t,
                &[mine, k.creature, k.artifact_creature],
                &[k.artifact, k.enchantment, k.planeswalker, k.land],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert!(kw(t, mine, K::Indestructible) && !kw(t, k.creature, K::Indestructible));
            kill(t, mine);
            assert!(t.on_battlefield(mine), "can't be destroyed");
            after_turn(t);
            assert!(!kw(t, mine, K::Indestructible), "until end of turn");
            kill(t, mine);
            assert!(dead(t, mine));
            let mut t = TestGame::new(2);
            let ox = t.battlefield(P1, "Pillarfield Ox"); // 2/4
            let wall = t.battlefield(P0, "Wall of Stone"); // 0/8
            let goliath = t.battlefield(P1, "Zombie Goliath"); // 4/3
            let copter = t.battlefield(P1, "Consulate Dreadnought"); // 7/11, not a creature
            cast_modes(&mut t, n, &[1], &[obj(ox)]);
            aims(&t, &[ox, wall], &[goliath, copter]);
            assert!(dead(&t, ox) && t.on_battlefield(wall));
        }),
        // "Choose one — / • Target creature you control deals damage equal to its power to
        // target creature an opponent controls. / • Destroy target artifact or enchantment. /
        // Rebound"
        ("It's Clobberin' Time!", |t, n| {
            cr!("120.3e");
            let k = kinds(t, P1);
            let mine = t.battlefield(P0, "Rhox War Monk"); // 3/4, lifelink
            let ox = t.battlefield(P1, "Wall of Stone"); // 0/8
            cast_modes(t, n, &[0], &[obj(mine), obj(ox)]);
            aims_at(t, 0, &[mine], &[k.creature, ox, k.artifact]);
            aims_at(
                t,
                1,
                &[k.creature, k.artifact_creature, ox],
                &[mine, k.artifact, k.planeswalker],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert_eq!((damage(t, ox), damage(t, mine)), (3, 0));
            assert_eq!(t.life(P0), 23, "the creature deals the damage");
            k.lost(t, &[]);
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            t.battlefield(P0, "Zombie Goliath");
            cast_modes(&mut t, n, &[1], &[obj(k.enchantment)]);
            aims(
                &t,
                &[k.artifact, k.artifact_creature, k.enchantment],
                &[k.creature, k.planeswalker, k.land],
            );
            k.lost(&t, &[k.enchantment]);
            cast_modes(&mut t, n, &[1], &[obj(k.artifact)]);
            k.lost(&t, &[k.enchantment, k.artifact]);
            assert_eq!(damage(&t, k.creature), 0);
        }),
        // "Choose one — / • Target creature you control fights target creature an opponent
        // controls. / • Destroy target Vehicle."
        ("Plow Through", |t, n| {
            cr!("701.14a");
            let k = kinds(t, P1);
            let mine = t.battlefield(P0, "Craw Wurm"); // 6/4
            let wall = t.battlefield(P1, "Wall of Stone"); // 0/8
            cast_modes(t, n, &[0], &[obj(mine), obj(k.creature)]);
            aims_at(t, 0, &[mine], &[k.creature, wall, k.artifact]);
            aims_at(
                t,
                1,
                &[k.creature, k.artifact_creature, wall],
                &[mine, k.artifact, k.planeswalker],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert_eq!(damage(t, mine), 3, "each deals damage to the other");
            assert!(dead(t, k.creature));
            let ox = t.battlefield(P0, "Pillarfield Ox"); // 2/4
            cast_modes(t, n, &[0], &[obj(ox), obj(wall)]);
            assert_eq!((damage(t, wall), damage(t, ox)), (2, 0));
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let copter = t.battlefield(P1, "Smuggler's Copter");
            cast_modes(&mut t, n, &[1], &[obj(copter)]);
            aims(&t, &[copter], &k.all());
            assert!(dead(&t, copter));
            k.lost(&t, &[]);
        }),
        // "Choose one — / • You lose 2 life. Destroy target creature or planeswalker. / • You
        // lose 2 life. Empower Jace 6."
        ("Vraska's Final Mercy", |t, n| {
            cr!("701.71a");
            let k = kinds(t, P1);
            cast_modes(t, n, &[0], &[obj(k.planeswalker)]);
            aims(
                t,
                &[k.creature, k.artifact_creature, k.planeswalker],
                &[k.artifact, k.enchantment, k.land],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            k.lost(t, &[k.planeswalker]);
            assert_eq!((t.life(P0), t.life(P1)), (18, 20));
            assert!(all_tokens(t, P0).is_empty());
            cast_modes(t, n, &[0], &[obj(k.creature)]);
            k.lost(t, &[k.planeswalker, k.creature]);
            // A Jace token with six loyalty counters.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            cast_modes(&mut t, n, &[1], &[]);
            let blue = [Color::Blue];
            let j = assert_tokens(&t, P0, 1, "Jace", None, &blue, CardType::Planeswalker)[0];
            assert_eq!(t.counters(j, "loyalty"), 6);
            assert_eq!((t.life(P0), t.life(P1)), (18, 20));
            k.lost(&t, &[]);
            // The same Jace gets six more.
            cast_modes(&mut t, n, &[1], &[]);
            assert_eq!(all_tokens(&t, P0), vec![j]);
            assert_eq!(t.counters(j, "loyalty"), 12);
            assert_eq!(t.life(P0), 16);
            // "[−1]: Surveil 1" and "[−3]: Draw a card."
            t.activate(P0, j, 1, &[]).expect("-3");
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.counters(j, "loyalty")), (1, 9));
            let mut t = TestGame::new(2);
            cast_modes(&mut t, n, &[1], &[]);
            let j = all_tokens(&t, P0)[0];
            t.activate(P0, j, 0, &[]).expect("-1");
            t.resolve_all();
            assert_eq!((surveils(&t), t.counters(j, "loyalty")), (vec![1], 5));
        }),
    ]);
}

/// The number of lands `p` controls.
pub fn lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.chars.is_land())
        .count()
}

/// Casting with an optional cost declined.
trait Kept {
    fn cast_kept(&mut self, name: &str, modes: &[usize], targets: &[Entity]);
}

impl Kept for TestGame {
    /// [`cast_modes`] without paying the entwine cost.
    fn cast_kept(&mut self, name: &str, modes: &[usize], targets: &[Entity]) {
        self.answer(
            P0,
            DecisionKind::OptionalCost,
            mtg_engine::decision::Answer::Bool(false),
        );
        cast_modes(self, name, modes, targets);
    }
}
