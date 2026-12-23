//! Structure-coverage tests (item `verified-gap-5`): modal instants and sorceries with a
//! mode that deals or prevents damage. Every mode is cast and checked on its own (what it
//! does, its decoys, that the other modes' effects don't happen), and "one or both" and
//! entwine with all modes together.

use super::vg5_common::*;
use super::vg5_spell_damage::*;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

/// `src` deals `n` noncombat damage to `to`; returns how much was dealt.
pub fn deal(t: &mut TestGame, src: ObjectId, to: Entity, n: u32) -> i32 {
    deal_as(t, src, to, n, false)
}

/// Like `deal`, for combat damage if `combat`.
pub fn deal_as(t: &mut TestGame, src: ObjectId, to: Entity, n: u32, combat: bool) -> i32 {
    let before = hurt(t, to);
    t.g.deal_damage(src, to, n, combat);
    t.g.flush_events();
    let dealt = hurt(t, to) - before;
    t.settle();
    dealt
}

/// Checks a resolved "prevent the next `n` damage that would be dealt to `to` this turn"
/// (CR 615.7): 1 damage to each of `others` is dealt, `n` of the next `n + 2` damage to `to`
/// are prevented, and the shield is then used up.
pub fn next_n(t: &mut TestGame, src: ObjectId, to: Entity, n: u32, others: &[Entity]) {
    for e in others {
        assert_eq!(deal(t, src, *e, 1), 1, "{e:?} isn't shielded");
    }
    assert_eq!(deal(t, src, to, n + 2), 2, "{n} prevented");
    assert_eq!(deal(t, src, to, 2), 2, "the shield is used up");
}

/// Asserts that P0's most recent mode choice was among `n` modes, one of them or up to
/// `max` different ones, of which `available` could be chosen.
fn chose_modes(t: &TestGame, n: usize, max: u32, available: &[usize]) {
    let c = t.asked().into_iter().rev().find_map(|(p, d)| match d {
        Decision::ChooseModes {
            modes,
            min,
            max,
            allow_repeat: false,
            available,
            ..
        } if p == P0 => Some((modes.len(), min, max, available)),
        _ => None,
    });
    assert_eq!(c, Some((n, 1, max, available.to_vec())), "the mode choice");
}

/// Casts `name` with X = `x` choosing `mode` (paid with `x` extra Wastes) at `target`, and
/// resolves the stack.
fn cast_x_mode(t: &mut TestGame, name: &str, x: i64, mode: usize, target: Entity) {
    let c = pay(t, P0, name);
    t.lands(P0, "Wastes", x as usize);
    t.answer_targets(P0, &[target]);
    t.cast(P0, c).modes(&[mode]).x(x).go();
    t.resolve_all();
}

#[test]
fn modal_damage_only() {
    cr!("700.2", "700.2a", "115.1a", "120.3c", "120.3e");
    cases(&[
        // "Choose one — • Fulminous Forte deals 1 damage to each creature and planeswalker
        // your opponents control. • Fulminous Forte deals 5 damage to target creature or
        // planeswalker."
        ("Fulminous Forte", |t, n| {
            *t = TestGame::new(3);
            let d = dummies(t);
            let other = t.battlefield(P2, "Craw Wurm");
            let mine = t.battlefield(P0, "Craw Wurm");
            let my_pw = t.battlefield(P0, "Karn Liberated");
            let all = [
                obj(d.0),
                obj(d.1),
                obj(other),
                obj(mine),
                obj(my_pw),
                pl(P0),
                pl(P1),
                pl(P2),
            ];
            cast_modes(t, n, &[0], &[]);
            chose_modes(t, 2, 1, &[0, 1]);
            assert!(target_choices(t, P0).is_empty(), "no target");
            assert_eq!(hurts(t, &all), vec![1, 1, 1, 0, 0, 0, 0, 0]);
            cast_modes(t, n, &[1], &[obj(d.0)]);
            offers(
                t,
                &[obj(d.0), obj(d.1), obj(other), obj(mine), obj(my_pw)],
                &[pl(P0), pl(P1), obj(d.2)],
            );
            assert_eq!(hurts(t, &all), vec![6, 1, 1, 0, 0, 0, 0, 0]);
            cast_modes(t, n, &[1], &[obj(my_pw)]);
            assert_eq!(hurt(t, obj(my_pw)), 5, "a planeswalker");
        }),
        // "Choose one — • Hurly-Burly deals 1 damage to each creature without flying.
        // • Hurly-Burly deals 1 damage to each creature with flying."
        ("Hurly-Burly", |t, n| {
            let all = [
                obj(t.battlefield(P1, "Craw Wurm")),
                obj(t.battlefield(P0, "Craw Wurm")),
                obj(t.battlefield(P1, "Sky Ruin Drake")),
                obj(t.battlefield(P0, "Sky Ruin Drake")),
                obj(t.battlefield(P1, "Karn Liberated")),
                pl(P0),
                pl(P1),
            ];
            cast_modes(t, n, &[0], &[]);
            chose_modes(t, 2, 1, &[0, 1]);
            assert_eq!(hurts(t, &all), vec![1, 1, 0, 0, 0, 0, 0]);
            cast_modes(t, n, &[1], &[]);
            assert_eq!(hurts(t, &all), vec![1, 1, 1, 1, 0, 0, 0]);
        }),
        // "Choose one — • Take Down deals 4 damage to target creature with flying. • Take
        // Down deals 1 damage to each creature with flying."
        ("Take Down", |t, n| {
            let f = t.battlefield(P1, "Goliath Sphinx");
            let mine = t.battlefield(P0, "Sky Ruin Drake");
            let w = t.battlefield(P1, "Craw Wurm");
            let all = [obj(f), obj(mine), obj(w), pl(P0), pl(P1)];
            cast_modes(t, n, &[0], &[obj(f)]);
            chose_modes(t, 2, 1, &[0, 1]);
            offers(t, &[obj(f), obj(mine)], &[obj(w), pl(P1)]);
            assert_eq!(hurts(t, &all), vec![4, 0, 0, 0, 0]);
            cast_modes(t, n, &[1], &[]);
            assert_eq!(hurts(t, &all), vec![5, 1, 0, 0, 0]);
            // Without a creature with flying the first mode can't be chosen.
            *t = TestGame::new(2);
            t.battlefield(P1, "Craw Wurm");
            cast_modes(t, n, &[1], &[]);
            chose_modes(t, 2, 1, &[1]);
        }),
        // "Choose one — • Consuming Bonfire deals 4 damage to target non-Elemental creature.
        // • Consuming Bonfire deals 7 damage to target Treefolk creature."
        ("Consuming Bonfire", |t, n| {
            let d = dummies(t);
            let el = t.battlefield(P1, "Vorstclaw");
            let tree = t.battlefield(P1, "Indomitable Ancients");
            cast_modes(t, n, &[0], &[obj(d.0)]);
            chose_modes(t, 2, 1, &[0, 1]);
            offers(
                t,
                &[obj(d.0), obj(tree)],
                &[obj(el), obj(d.1), obj(d.2), pl(P1)],
            );
            assert_eq!(hurts(t, &[obj(d.0), obj(tree), obj(el)]), vec![4, 0, 0]);
            cast_modes(t, n, &[1], &[obj(tree)]);
            offers(t, &[obj(tree)], &[obj(d.0), obj(el), pl(P1)]);
            assert_eq!(hurts(t, &[obj(d.0), obj(tree), obj(el)]), vec![4, 7, 0]);
        }),
    ]);
}

#[test]
fn modal_damage_or_cards_or_life() {
    cr!("700.2", "700.2a", "115.1a", "608.2c");
    cases(&[
        // "Choose one — • Cathartic Pyre deals 3 damage to target creature or planeswalker.
        // • Discard up to two cards, then draw that many cards."
        ("Cathartic Pyre", |t, n| {
            cr!("608.2d", "701.9b");
            interp!("questions-only-for-a-choice");
            let d = dummies(t);
            cast_modes(t, n, &[0], &[obj(d.0)]);
            chose_modes(t, 2, 1, &[0, 1]);
            offers(t, &[obj(d.0), obj(d.1)], &[pl(P1), obj(d.2)]);
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![3, 0, 0]);
            for k in 0..=2 {
                *t = TestGame::new(2);
                let d = dummies(t);
                let hand: Vec<_> = ["Shock", "Forest", "Divination"]
                    .iter()
                    .map(|c| t.hand(P0, c))
                    .collect();
                let es: Vec<_> = hand[..k].iter().map(|h| obj(*h)).collect();
                t.answer_choose(P0, &es);
                let lib = t.library_size(P0);
                cast_modes(t, n, &[1], &[]);
                let asked: Vec<_> = t
                    .asked()
                    .into_iter()
                    .filter_map(|(_, d)| match d {
                        Decision::ChooseEntities { min, max, .. } => Some((min, max)),
                        _ => None,
                    })
                    .collect();
                assert_eq!(asked, [(0, 2)], "up to two, chosen once");
                for (i, h) in hand.iter().enumerate() {
                    let z = if i < k {
                        Zone::Graveyard(P0)
                    } else {
                        Zone::Hand(P0)
                    };
                    assert_eq!(t.zone(*h), z, "{k} discarded");
                }
                assert_eq!(lib - t.library_size(P0), k, "that many drawn");
                assert_eq!(t.hand_size(P0), 3);
                assert_eq!(hurts(t, &[obj(d.0), pl(P1)]), vec![0, 0]);
            }
        }),
        // "Choose one — • Energy Bolt deals X damage to target player or planeswalker.
        // • Target player gains X life."
        ("Energy Bolt", |t, n| {
            cr!("107.3a", "601.2f");
            let d = dummies(t);
            cast_x_mode(t, n, 3, 0, pl(P1));
            chose_modes(t, 2, 1, &[0, 1]);
            offers(t, &[pl(P0), pl(P1), obj(d.1)], &[obj(d.0), obj(d.2)]);
            assert_eq!(open_lands(t, P0), 0);
            assert_eq!(hurts(t, &[pl(P0), pl(P1), obj(d.1)]), vec![0, 3, 0]);
            cast_x_mode(t, n, 2, 0, obj(d.1));
            assert_eq!(hurts(t, &[pl(P1), obj(d.1)]), vec![3, 2]);
            cast_x_mode(t, n, 5, 1, pl(P0));
            offers(t, &[pl(P0), pl(P1)], &[obj(d.0), obj(d.1)]);
            assert_eq!((t.life(P0), t.life(P1)), (25, 17));
            cast_x_mode(t, n, 1, 1, pl(P1));
            assert_eq!((t.life(P0), t.life(P1)), (25, 18));
        }),
        // "Choose one — • Draw four cards. • Splatter Technique deals 4 damage to each
        // creature and planeswalker."
        ("Splatter Technique", |t, n| {
            let d = dummies(t);
            let mine = t.battlefield(P0, "Ancient Brontodon");
            let my_pw = t.battlefield(P0, "Karn Liberated");
            let all = [obj(d.0), obj(d.1), obj(mine), obj(my_pw), pl(P0), pl(P1)];
            cast_modes(t, n, &[0], &[]);
            chose_modes(t, 2, 1, &[0, 1]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (4, 0));
            assert_eq!(hurts(t, &all), vec![0; 6]);
            cast_modes(t, n, &[1], &[]);
            assert_eq!(t.hand_size(P0), 4);
            assert_eq!(hurts(t, &all), vec![4, 4, 4, 4, 0, 0]);
        }),
        // "Choose one — • Target player gains X life. • Prevent the next X damage that would
        // be dealt to any target this turn."
        ("Alabaster Potion", |t, n| {
            cr!("107.3a", "615.7", "514.2");
            let d = dummies(t);
            cast_x_mode(t, n, 3, 0, pl(P1));
            chose_modes(t, 2, 1, &[0, 1]);
            offers(t, &[pl(P0), pl(P1)], &[obj(d.0), obj(d.1)]);
            assert_eq!((t.life(P0), t.life(P1)), (20, 23));
            assert_eq!(deal(t, d.0, pl(P1), 3), 3, "no shield");
            cast_x_mode(t, n, 3, 1, obj(d.0));
            offers_any(t, d);
            assert_eq!(open_lands(t, P0), 0);
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            next_n(t, d.1, obj(d.0), 3, &[pl(P0), pl(P1), obj(d.1)]);
            cast_x_mode(t, n, 3, 1, pl(P0));
            next_turn(t);
            assert_eq!(deal(t, d.0, pl(P0), 3), 3, "this turn");
        }),
    ]);
}

#[test]
fn modal_damage_or_pump_or_tap() {
    cr!("700.2", "700.2a", "115.1a", "608.2c", "514.2");
    cases(&[
        // "Choose one — • Flourishing Strike deals 5 damage to target creature with flying.
        // • Target creature gets +3/+3 until end of turn. Entwine {2}{G}"
        ("Flourishing Strike", |t, n| {
            cr!("702.42a", "702.42b");
            let setup = |t: &mut TestGame| {
                (
                    t.battlefield(P1, "Goliath Sphinx"),
                    t.battlefield(P0, "Craw Wurm"),
                    t.battlefield(P1, "Sol Ring"),
                )
            };
            let (f, w, rock) = setup(t);
            let c = pay(t, P0, n);
            t.cast(P0, c).kicked(false).modes(&[0]).target(obj(f)).go();
            chose_modes(t, 2, 1, &[0, 1]);
            t.resolve_all();
            offers(t, &[obj(f)], &[obj(w), pl(P1)]);
            assert_eq!(hurts(t, &[obj(f), obj(w)]), vec![5, 0]);
            assert_eq!((pt(t, f), pt(t, w)), ((8, 7), (6, 4)), "no pump");
            let c = pay(t, P0, n);
            t.cast(P0, c).kicked(false).modes(&[1]).target(obj(w)).go();
            t.resolve_all();
            offers(t, &[obj(f), obj(w)], &[obj(rock), pl(P1)]);
            assert_eq!((pt(t, f), pt(t, w)), ((8, 7), (9, 7)));
            assert_eq!(hurts(t, &[obj(f), obj(w)]), vec![5, 0]);
            after_turn(t);
            assert_eq!(pt(t, w), (6, 4), "until end of turn");
            // Entwined: both, for {2}{G} more. It isn't offered with one mana less.
            *t = TestGame::new(2);
            let (f, w, _) = setup(t);
            let c = pay(t, P0, n);
            t.lands(P0, "Forest", 2);
            t.cast(P0, c).modes(&[0]).target(obj(f)).go();
            assert!(!extra_cost_offered(t), "one mana short");
            t.resolve_all();
            assert_eq!(pt(t, w), (6, 4), "one mode only");
            *t = TestGame::new(2);
            let (f, w, _) = setup(t);
            let c = pay(t, P0, n);
            t.lands(P0, "Forest", 3);
            let both = t.cast(P0, c).kicked(true).target(obj(f));
            both.target(obj(w)).go();
            assert!(extra_cost_offered(t));
            assert_eq!(open_lands(t, P0), 0, "{{2}}{{G}} more");
            t.resolve_all();
            assert_eq!(hurts(t, &[obj(f), obj(w)]), vec![5, 0]);
            assert_eq!(pt(t, w), (9, 7));
        }),
        // "Choose one — • All creatures get -2/-0 until end of turn. • Tap target creature.
        // • Prevent the next 1 damage that would be dealt to any target this turn."
        ("Ivory Charm", |t, n| {
            cr!("701.26a", "615.7");
            let d = dummies(t);
            let mine = t.battlefield(P0, "Craw Wurm");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_modes(t, n, &[0], &[]);
            chose_modes(t, 3, 1, &[0, 1, 2]);
            assert_eq!((pt(t, d.0), pt(t, mine)), ((7, 9), (4, 4)));
            crewed_later(t, copter);
            let late = t.battlefield(P1, "Hill Giant");
            assert_eq!(pt(t, late), (3, 3), "it wasn't there");
            assert!(!tapped(t, d.0) && !tapped(t, mine));
            assert_eq!(deal(t, mine, pl(P1), 1), 1, "no shield");
            after_turn(t);
            assert_eq!((pt(t, d.0), pt(t, mine)), ((9, 9), (6, 4)));
            *t = TestGame::new(2);
            let d = dummies(t);
            let mine = t.battlefield(P0, "Craw Wurm");
            cast_modes(t, n, &[1], &[obj(d.0)]);
            offers(t, &[obj(d.0), obj(mine)], &[pl(P1), obj(d.1), obj(d.2)]);
            assert!(tapped(t, d.0) && !tapped(t, mine));
            assert_eq!((pt(t, d.0), pt(t, mine)), ((9, 9), (6, 4)));
            cast_modes(t, n, &[2], &[obj(d.1)]);
            offers_any(t, d);
            next_n(t, mine, obj(d.1), 1, &[pl(P0), pl(P1), obj(d.0)]);
            cast_modes(t, n, &[2], &[pl(P0)]);
            next_turn(t);
            assert_eq!(deal(t, mine, pl(P0), 1), 1, "this turn");
        }),
        // "Choose one — • Put target creature on top of its owner's library. • Jeskai Charm
        // deals 4 damage to target opponent or planeswalker. • Creatures you control get
        // +1/+1 and gain lifelink until end of turn."
        ("Jeskai Charm", |t, n| {
            cr!("120.3a", "120.3c");
            let d = dummies(t);
            let mine = t.battlefield(P0, "Craw Wurm");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            // A creature P1 owns and P0 controls goes to P1's library.
            let stolen = t.battlefield(P1, "Hill Giant");
            t.g.objects[stolen.0 as usize].base_controller = P0;
            t.g.objects[stolen.0 as usize].controller = P0;
            t.g.recompute();
            let lib = (t.library_size(P0), t.library_size(P1));
            cast_modes(t, n, &[0], &[obj(stolen)]);
            chose_modes(t, 3, 1, &[0, 1, 2]);
            offers(
                t,
                &[obj(stolen), obj(d.0), obj(mine)],
                &[pl(P1), obj(d.1), obj(d.2)],
            );
            assert_eq!(top(t, P1), t.g.current(stolen), "its owner's library");
            assert_eq!((t.library_size(P0), t.library_size(P1)), (lib.0, lib.1 + 1));
            assert_eq!(hurt(t, pl(P1)), 0);
            cast_modes(t, n, &[1], &[pl(P1)]);
            offers(t, &[pl(P1), obj(d.1)], &[pl(P0), obj(d.0), obj(d.2)]);
            assert_eq!(hurts(t, &[pl(P1), obj(d.1)]), vec![4, 0]);
            cast_modes(t, n, &[1], &[obj(d.1)]);
            assert_eq!(hurts(t, &[pl(P1), obj(d.1)]), vec![4, 4]);
            assert_eq!(pt(t, mine), (6, 4), "not the third mode");
            cast_modes(t, n, &[2], &[]);
            assert_eq!((pt(t, mine), pt(t, d.0)), ((7, 5), (9, 9)));
            assert!(kw(t, mine, K::Lifelink) && !kw(t, d.0, K::Lifelink));
            assert!(!kw(t, copter, K::Lifelink), "not a creature");
            crewed_later(t, copter);
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(pt(t, late), (3, 3), "it wasn't there");
            assert!(!kw(t, late, K::Lifelink));
            assert_eq!(deal(t, mine, obj(d.0), 3), 3);
            assert_eq!(t.life(P0), 23, "lifelink");
            after_turn(t);
            assert_eq!(pt(t, mine), (6, 4), "until end of turn");
            assert!(!kw(t, mine, K::Lifelink));
        }),
        // "Choose one — • Target artifact or creature gains indestructible until end of turn.
        // • Reroute Systems deals 2 damage to target tapped creature."
        ("Reroute Systems", |t, n| {
            let d = dummies(t);
            let f = t.battlefield(P1, "Forest");
            cast_modes(t, n, &[0], &[obj(d.2)]);
            chose_modes(t, 2, 1, &[0]); // no tapped creature to target
            offers(t, &[obj(d.0), obj(d.2)], &[obj(d.1), obj(f), pl(P1)]);
            cast_modes(t, n, &[0], &[obj(d.0)]);
            assert!(kw(t, d.2, K::Indestructible) && kw(t, d.0, K::Indestructible));
            assert_eq!(damage(t, d.0), 0);
            kill(t, d.2);
            kill(t, d.0);
            assert!(t.on_battlefield(d.2) && t.on_battlefield(d.0));
            next_turn(t);
            kill(t, d.2);
            assert!(!t.on_battlefield(d.2), "until end of turn");
            // The second mode.
            *t = TestGame::new(2);
            let d = dummies(t);
            let w = t.battlefield(P1, "Craw Wurm");
            t.g.tap(w);
            t.g.tap(d.2);
            cast_modes(t, n, &[1], &[obj(w)]);
            chose_modes(t, 2, 1, &[0, 1]);
            offers(t, &[obj(w)], &[obj(d.0), obj(d.2), pl(P1)]);
            assert_eq!(hurts(t, &[obj(w), obj(d.0)]), vec![2, 0]);
            assert!(!kw(t, w, K::Indestructible));
        }),
    ]);
}

#[test]
fn both_modes() {
    cr!("700.2", "700.2d", "608.2c", "514.2");
    cases(&[
        // "Choose one — • Regenerate each creature you control. • Wail of the Nim deals 1
        // damage to each creature and each player. Entwine {B}"
        ("Wail of the Nim", |t, n| {
            cr!("701.19a", "702.42a", "702.42b");
            let setup = |t: &mut TestGame| {
                (
                    t.battlefield(P0, "Llanowar Elves"),
                    t.battlefield(P0, "Craw Wurm"),
                    t.battlefield(P1, "Llanowar Elves"),
                    t.battlefield(P1, "Craw Wurm"),
                    t.battlefield(P1, "Karn Liberated"),
                )
            };
            let cast = |t: &mut TestGame, n: &str, mode: usize| {
                let c = pay(t, P0, n);
                t.cast(P0, c).kicked(false).modes(&[mode]).go();
                t.resolve_all();
            };
            let (elf, w, _, w1, _) = setup(t);
            cast(t, n, 0);
            chose_modes(t, 2, 1, &[0, 1]);
            assert_eq!(hurts(t, &[obj(w), obj(w1), pl(P0), pl(P1)]), vec![0; 4]);
            for id in [elf, w, w1] {
                kill(t, id);
            }
            assert!(t.on_battlefield(elf) && t.on_battlefield(w));
            assert!(tapped(t, elf) && tapped(t, w), "regenerated");
            assert!(!t.on_battlefield(w1), "you control");
            kill(t, elf);
            assert!(!t.on_battlefield(elf), "only the next time");
            cast(t, n, 0);
            next_turn(t);
            kill(t, w);
            assert!(!t.on_battlefield(w), "this turn");
            // The second mode.
            *t = TestGame::new(2);
            let (elf, w, elf1, w1, pw) = setup(t);
            cast(t, n, 1);
            assert!(!t.on_battlefield(elf) && !t.on_battlefield(elf1));
            assert_eq!(
                hurts(t, &[obj(w), obj(w1), obj(pw), pl(P0), pl(P1)]),
                vec![1, 1, 0, 1, 1]
            );
            // Entwined: your creatures have their shields before the damage.
            *t = TestGame::new(2);
            let (elf, w, elf1, w1, pw) = setup(t);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Swamp");
            t.cast(P0, c).kicked(true).go();
            assert_eq!(open_lands(t, P0), 0, "{{B}} more");
            t.resolve_all();
            assert!(t.on_battlefield(elf) && tapped(t, elf), "regenerated");
            assert!(!t.on_battlefield(elf1));
            assert_eq!(
                hurts(t, &[obj(elf), obj(w), obj(w1), obj(pw), pl(P0), pl(P1)]),
                vec![0, 1, 1, 0, 1, 1]
            );
        }),
        // "Choose one or both — • Creatures you control get +1/+0 until end of turn.
        // • Target Vampire you control deals damage equal to its power to another target
        // creature."
        ("Markov Retribution", |t, n| {
            cr!("608.2h", "120.3e");
            let setup = |t: &mut TestGame| {
                (
                    t.battlefield(P0, "Vampire Noble"),
                    t.battlefield(P0, "Craw Wurm"),
                    t.battlefield(P1, "Ancient Brontodon"),
                    t.battlefield(P1, "Vampire Noble"),
                )
            };
            let (v, w, b, _) = setup(t);
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_modes(t, n, &[0], &[]);
            chose_modes(t, 2, 2, &[0, 1]);
            assert_eq!((pt(t, v), pt(t, w)), ((4, 2), (7, 4)));
            assert_eq!((pt(t, b), damage(t, b)), ((9, 9), 0));
            let late = t.battlefield(P0, "Craw Wurm");
            assert_eq!(pt(t, late), (6, 4), "it wasn't there");
            crewed_later(t, copter);
            after_turn(t);
            assert_eq!((pt(t, v), pt(t, w)), ((3, 2), (6, 4)));
            *t = TestGame::new(2);
            let (v, w, b, theirs) = setup(t);
            let rock = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[1], &[obj(v), obj(b)]);
            has(
                &slot_from_end(t, 1),
                &[obj(v)],
                &[obj(w), obj(theirs), obj(b), pl(P0)],
            );
            has(
                &slot_from_end(t, 0),
                &[obj(b), obj(w), obj(theirs)],
                &[obj(v), obj(rock), pl(P1)],
            );
            assert_eq!(hurts(t, &[obj(b), obj(w), obj(v)]), vec![3, 0, 0]);
            assert_eq!(pt(t, v), (3, 2), "only the second mode");
            // Both, in order: its power is 4 by then. The Vampire deals the damage
            // (lifelink).
            *t = TestGame::new(2);
            let (_, w, b, _) = setup(t);
            let v = t.battlefield(P0, "Vampire Nighthawk");
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(v)]);
            t.answer_targets(P0, &[obj(w)]);
            t.cast(P0, c).modes(&[0, 1]).go();
            t.resolve_all();
            assert_eq!(pt(t, v), (3, 3));
            assert!(!t.on_battlefield(w), "dealt damage by deathtouch");
            assert_eq!(t.life(P0), 23, "lifelink: 3 damage by the Vampire");
            assert_eq!(damage(t, b), 0);
        }),
    ]);
}
