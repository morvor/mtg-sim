//! verified-gap-5: modal spells (choose one, spree, choose one or more) with a mode that
//! puts +1/+1 counters: every mode of each is cast in a game of its own, with its target
//! restrictions checked against decoys. Also Draconautics Engineer's exhaust ability.

use super::vg5_damage_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

/// The creatures of a [`boost`] test.
pub struct Board {
    /// The spell's target.
    pub target: ObjectId,
    pub mine: ObjectId,
    pub theirs: ObjectId,
}

/// What a spell that puts +1/+1 counters on a target creature and gives it keywords until
/// end of turn does.
pub struct Boost {
    /// The mode chosen, for a modal spell.
    pub mode: Option<usize>,
    /// "Target creature you control" (P0's Hill Giant is targeted), or any creature (P1's).
    pub yours: bool,
    pub counters: u32,
    pub untaps: bool,
    pub keywords: &'static [K],
}

/// P0 casts `n` at one of two tapped Hill Giants (P0's and P1's): the target gets the
/// counters and the keywords, which work, and is untapped or not as `b` says, the other Hill
/// Giant gets nothing, only creatures (that P0 controls) are offered. Then `during` checks
/// what the turn is for, and on the next turn the counters are left and the keywords gone.
pub fn boost(t: &mut TestGame, n: &str, b: Boost, during: impl Fn(&mut TestGame, &Board)) {
    let mine = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Hill Giant");
    let axe = t.battlefield(P0, "Bonesplitter");
    let card = t.graveyard(P0, "Hill Giant");
    let (target, other) = if b.yours {
        (mine, theirs)
    } else {
        (theirs, mine)
    };
    t.g.tap(mine);
    t.g.tap(theirs);
    match b.mode {
        Some(m) => cast_modes(t, n, &[m], &[obj(target)]),
        None => {
            cast_resolve(t, P0, n, &[obj(target)]);
        }
    }
    if b.yours {
        offers(t, &[obj(mine)], &[obj(theirs), obj(axe), obj(card), pl(P0)]);
    } else {
        offers(t, &[obj(mine), obj(theirs)], &[obj(axe), obj(card), pl(P0)]);
    }
    assert_eq!((plus(t, target), plus(t, other)), (b.counters, 0));
    let k = b.counters as i32;
    assert_eq!((pt(t, target), pt(t, other)), ((3 + k, 3 + k), (3, 3)));
    assert_eq!(tapped(t, target), !b.untaps, "untapped or not");
    assert!(tapped(t, other));
    works(t, target, b.keywords);
    for w in b.keywords {
        assert!(!kw(t, other, *w), "{w:?} only for the target");
    }
    during(
        t,
        &Board {
            target,
            mine,
            theirs,
        },
    );
    after_turn(t);
    assert_eq!(plus(t, target), b.counters, "the counters stay");
    for w in b.keywords {
        assert!(!kw(t, target, *w), "{w:?} until end of turn");
    }
}

/// While `target` has indestructible, neither "destroy" nor lethal damage destroys it.
pub fn holds(t: &mut TestGame, b: &Board) {
    let src = if b.target == b.mine { b.theirs } else { b.mine };
    assert!(!destroyed(t, b.target), "indestructible");
    assert_eq!(deal(t, src, obj(b.target), 9, false), 9);
    assert!(t.on_battlefield(b.target), "lethal damage");
    assert!(destroyed(t, src), "another creature isn't");
}

/// `target` has hexproof: P1 can't target it, P0 can.
pub fn hexproof(t: &mut TestGame, b: &Board) {
    assert!(!can_target(t, P1, b.target), "hexproof");
    assert!(can_target(t, P0, b.target));
}

/// Damage `target` deals gains its controller that much life.
pub fn lifelinks(t: &mut TestGame, b: &Board) {
    let p = t.obj_now(b.target).controller;
    let life = t.life(p);
    let wurm = t.battlefield(P1, "Craw Wurm");
    assert_eq!(deal(t, b.target, obj(wurm), 2, false), 2);
    assert_eq!(t.life(p), life + 2, "lifelink");
}

/// The other creature is hit by `target`'s 1 damage of deathtouch, and dies.
pub fn deathtouches(t: &mut TestGame, b: &Board) {
    let wurm = t.battlefield(P1, "Craw Wurm");
    assert_eq!(deal(t, b.target, obj(wurm), 1, false), 1);
    assert!(!t.on_battlefield(wurm), "deathtouch");
}

#[test]
fn vg5_modal_counter_spells() {
    cr!("700.2a", "122.1a", "613.4c", "514.2");
    cases(&[
        ("Konstrari Charm", |t, n| {
            // "Choose one — / • Konstrari Charm deals 6 damage to target creature with flying. /
            // • Put two +1/+1 counters on target creature. It gains trample until end of turn. /
            // • Add {C}{C}{C}."
            cr!("106.4");
            let flyer = with_p1p1(t, P1, "Storm Crow", 9);
            let own = t.battlefield(P0, "Storm Crow");
            let giant = t.battlefield(P1, "Hill Giant");
            cast_modes(t, n, &[0], &[obj(flyer)]);
            offers(t, &[obj(flyer), obj(own)], &[obj(giant), pl(P1)]);
            assert_eq!((damage(t, flyer), plus(t, flyer)), (6, 9));
            let mut t = TestGame::new(2);
            boost(
                &mut t,
                n,
                Boost {
                    mode: Some(1),
                    yours: false,
                    counters: 2,
                    untaps: false,
                    keywords: &[K::Trample],
                },
                |_, _| {},
            );
            let mut t = TestGame::new(2);
            cast_modes(&mut t, n, &[2], &[]);
            let pool = &t.g.player(P0).mana_pool;
            assert_eq!((pool.count(ManaType::C), pool.total()), (3, 3));
            assert_eq!(t.g.player(P1).mana_pool.total(), 0);
        }),
        ("Charge the Sanctum", |t, n| {
            // "Choose one — / • Creatures you control get +2/+0 until end of turn. / • Target
            // creature gets +2/+0 and gains first strike until end of turn. Put a +1/+1 counter
            // on it."
            cr!("611.2c");
            let [a, b] = ["Hill Giant", "Grizzly Bears"].map(|x| t.battlefield(P0, x));
            let theirs = t.battlefield(P1, "Hill Giant");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_modes(t, n, &[0], &[]);
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(
                [a, b, theirs, late].map(|x| pt(t, x)),
                [(5, 3), (4, 2), (3, 3), (3, 3)]
            );
            crewed_later(t, copter);
            assert!(!kw(t, a, K::FirstStrike) && plus(t, a) == 0);
            after_turn(t);
            assert_eq!([a, b].map(|x| pt(t, x)), [(3, 3), (2, 2)]);
            let mut t = TestGame::new(2);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            cast_modes(&mut t, n, &[1], &[obj(theirs)]);
            offers(&t, &[obj(mine), obj(theirs)], &[obj(axe), pl(P1)]);
            assert_eq!([mine, theirs].map(|x| pt(&mut t, x)), [(3, 3), (6, 4)]);
            assert_eq!([mine, theirs].map(|x| plus(&t, x)), [0, 1]);
            works(&mut t, theirs, &[K::FirstStrike]);
            assert!(!kw(&mut t, mine, K::FirstStrike));
            after_turn(&mut t);
            assert_eq!(pt(&mut t, theirs), (4, 4), "the counter stays");
            assert!(!kw(&mut t, theirs, K::FirstStrike));
        }),
        ("Origin of Metalbending", |t, n| {
            // "Choose one — / • Destroy target artifact or enchantment. / • Put a +1/+1 counter
            // on target creature you control. It gains indestructible until end of turn."
            cr!("701.8a", "702.12b");
            for hit in [0, 1] {
                let mut t = TestGame::new(2);
                let two = ["Bonesplitter", "Glorious Anthem"].map(|x| t.battlefield(P1, x));
                let own = t.battlefield(P0, "Bonesplitter");
                let creature = t.battlefield(P1, "Hill Giant");
                let land = t.battlefield(P1, "Forest");
                cast_modes(&mut t, n, &[0], &[obj(two[hit])]);
                offers(
                    &t,
                    &[obj(two[0]), obj(two[1]), obj(own)],
                    &[obj(creature), obj(land), pl(P1)],
                );
                assert!(!t.on_battlefield(two[hit]) && t.on_battlefield(two[1 - hit]));
            }
            boost(
                t,
                n,
                Boost {
                    mode: Some(1),
                    yours: true,
                    counters: 1,
                    untaps: false,
                    keywords: &[K::Indestructible],
                },
                holds,
            );
        }),
        ("Warg Tactics", |t, n| {
            // "Choose one — / • Destroy target creature with flying. / • Put a +1/+1 counter on
            // target creature you control. It gains trample and hexproof until end of turn."
            cr!("701.8a", "702.11b");
            let [crow, giant] = ["Storm Crow", "Hill Giant"].map(|x| t.battlefield(P1, x));
            let own = t.battlefield(P0, "Storm Crow");
            cast_modes(t, n, &[0], &[obj(crow)]);
            offers(t, &[obj(crow), obj(own)], &[obj(giant), pl(P1)]);
            assert_eq!(
                [crow, giant, own].map(|x| t.on_battlefield(x)),
                [false, true, true]
            );
            let mut t = TestGame::new(2);
            boost(
                &mut t,
                n,
                Boost {
                    mode: Some(1),
                    yours: true,
                    counters: 1,
                    untaps: false,
                    keywords: &[K::Trample, K::Hexproof],
                },
                hexproof,
            );
        }),
        ("Archenemy's Charm", |t, n| {
            // "Choose one — / • Exile target creature or planeswalker. / • Return one or two
            // target creature and/or planeswalker cards from your graveyard to your hand. / • Put
            // two +1/+1 counters on target creature you control. It gains lifelink until end of
            // turn."
            cr!("601.2c", "702.15b");
            for hit in [0, 1] {
                let mut t = TestGame::new(2);
                let two = ["Hill Giant", "Jace Beleren"].map(|x| t.battlefield(P1, x));
                let own = t.battlefield(P0, "Hill Giant");
                let axe = t.battlefield(P1, "Bonesplitter");
                cast_modes(&mut t, n, &[0], &[obj(two[hit])]);
                offers(
                    &t,
                    &[obj(two[0]), obj(two[1]), obj(own)],
                    &[obj(axe), pl(P1)],
                );
                assert_eq!(t.zone(two[hit]), Zone::Exile);
                assert!(t.on_battlefield(two[1 - hit]));
            }
            for k in [1, 2] {
                let mut t = TestGame::new(2);
                let [a, b, c] =
                    ["Hill Giant", "Jace Beleren", "Craw Wurm"].map(|x| t.graveyard(P0, x));
                let axe = t.graveyard(P0, "Bonesplitter");
                let theirs = t.graveyard(P1, "Hill Giant");
                let live = t.battlefield(P0, "Hill Giant");
                let s = pay(&mut t, P0, n);
                t.answer_targets(P0, &[obj(a), obj(b)][..k]);
                t.cast(P0, s).modes(&[1]).go();
                assert_eq!(target_range(&t), (1, 2));
                offers(
                    &t,
                    &[obj(a), obj(b), obj(c)],
                    &[obj(axe), obj(theirs), obj(live)],
                );
                t.resolve_all();
                assert_eq!(t.zone(a), Zone::Hand(P0));
                let bz = if k == 2 {
                    Zone::Hand(P0)
                } else {
                    Zone::Graveyard(P0)
                };
                assert_eq!((t.zone(b), t.zone(c)), (bz, Zone::Graveyard(P0)));
            }
            boost(
                t,
                n,
                Boost {
                    mode: Some(2),
                    yours: true,
                    counters: 2,
                    untaps: false,
                    keywords: &[K::Lifelink],
                },
                lifelinks,
            );
        }),
        ("Professor's Warning", |t, n| {
            // "Choose one — / • Put a +1/+1 counter on target creature. / • Target creature gains
            // indestructible until end of turn."
            cr!("702.12b");
            for (mode, counters, keywords) in [(0, 1, &[][..]), (1, 0, &[K::Indestructible][..])] {
                *t = TestGame::new(2);
                boost(
                    t,
                    n,
                    Boost {
                        mode: Some(mode),
                        yours: false,
                        counters,
                        untaps: false,
                        keywords,
                    },
                    |t, b| {
                        assert_eq!(kw(t, b.target, K::Indestructible), counters == 0);
                        if counters == 0 {
                            holds(t, b);
                        }
                    },
                );
            }
        }),
        ("Light the Way", |t, n| {
            // "Choose one — / • Put a +1/+1 counter on target creature or Vehicle. Untap it. / •
            // Return target permanent you control to its owner's hand."
            cr!("701.26b", "301.7");
            for hit in [0, 1] {
                let mut t = TestGame::new(2);
                let two = ["Hill Giant", "Smuggler's Copter"].map(|x| t.battlefield(P1, x));
                let own = t.battlefield(P0, "Smuggler's Copter");
                let ring = t.battlefield(P1, "Sol Ring");
                for x in two {
                    t.g.tap(x);
                }
                cast_modes(&mut t, n, &[0], &[obj(two[hit])]);
                offers(
                    &t,
                    &[obj(two[0]), obj(two[1]), obj(own)],
                    &[obj(ring), pl(P1)],
                );
                assert_eq!((plus(&t, two[hit]), plus(&t, two[1 - hit])), (1, 0));
                assert!(!tapped(&t, two[hit]) && tapped(&t, two[1 - hit]));
            }
            let land = t.battlefield(P0, "Forest");
            // P0 controls it, P1 owns it.
            let borrowed = owned_by(t, P1, P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Hill Giant");
            cast_modes(t, n, &[1], &[obj(borrowed)]);
            offers(t, &[obj(land), obj(borrowed)], &[obj(theirs), pl(P0)]);
            assert_eq!(t.zone(borrowed), Zone::Hand(P1), "its owner's hand");
            assert!(t.on_battlefield(land));
        }),
        ("Spectacular Tactics", |t, n| {
            // "Choose one — / • Put a +1/+1 counter on target creature you control. It gains
            // hexproof until end of turn. / • Destroy target creature with power 4 or greater."
            cr!("701.8a", "702.11b");
            let four = t.battlefield(P1, "Alpine Grizzly");
            let own = t.battlefield(P0, "Craw Wurm");
            let three = t.battlefield(P1, "Hill Giant");
            // Toughness 4 isn't power 4.
            let tough = t.battlefield(P1, "Wall of Ice");
            cast_modes(t, n, &[1], &[obj(four)]);
            offers(t, &[obj(four), obj(own)], &[obj(three), obj(tough), pl(P1)]);
            assert_eq!(
                [four, own, three].map(|x| t.on_battlefield(x)),
                [false, true, true]
            );
            let mut t = TestGame::new(2);
            boost(
                &mut t,
                n,
                Boost {
                    mode: Some(0),
                    yours: true,
                    counters: 1,
                    untaps: false,
                    keywords: &[K::Hexproof],
                },
                hexproof,
            );
        }),
        ("Silverquill Charm", |t, n| {
            // "Choose one — / • Put two +1/+1 counters on target creature. / • Exile target
            // creature with power 2 or less. / • Each opponent loses 3 life and you gain 3 life."
            cr!("119.3");
            boost(
                t,
                n,
                Boost {
                    mode: Some(0),
                    yours: false,
                    counters: 2,
                    untaps: false,
                    keywords: &[],
                },
                |_, _| {},
            );
            let mut t = TestGame::new(2);
            let two = t.battlefield(P1, "Grizzly Bears");
            let own = t.battlefield(P0, "Wall of Ice");
            let three = t.battlefield(P1, "Balduvian Barbarians");
            cast_modes(&mut t, n, &[1], &[obj(two)]);
            offers(&t, &[obj(two), obj(own)], &[obj(three), pl(P1)]);
            assert_eq!(t.zone(two), Zone::Exile);
            assert!(t.on_battlefield(own) && t.on_battlefield(three));
            let mut t = TestGame::new(3);
            cast_modes(&mut t, n, &[2], &[]);
            assert_eq!([P0, P1, P2].map(|p| t.life(p)), [23, 17, 17]);
        }),
        ("Graceful Restoration", |_, n| {
            // "Choose one — / • Return target creature card from your graveyard to the
            // battlefield with an additional +1/+1 counter on it. / • Return up to two target
            // creature cards with power 2 or less from your graveyard to the battlefield."
            cr!("122.6", "115.6");
            for (name, counters) in [("Craw Wurm", 1), ("Spike Colony", 5)] {
                let mut t = TestGame::new(2);
                let c = t.graveyard(P0, name);
                let other = t.graveyard(P0, "Hill Giant");
                let theirs = t.graveyard(P1, "Hill Giant");
                let axe = t.graveyard(P0, "Bonesplitter");
                cast_modes(&mut t, n, &[0], &[obj(c)]);
                offers(&t, &[obj(c), obj(other)], &[obj(theirs), obj(axe)]);
                assert!(t.on_battlefield(c));
                assert_eq!(t.obj_now(c).controller, P0);
                assert_eq!(plus(&t, c), counters, "{name}: an additional counter");
                assert_eq!(t.zone(other), Zone::Graveyard(P0));
            }
            for k in [0, 1, 2] {
                let mut t = TestGame::new(2);
                let [a, b, big] = ["Grizzly Bears", "Wall of Ice", "Balduvian Barbarians"]
                    .map(|x| t.graveyard(P0, x));
                let third = t.graveyard(P0, "Llanowar Elves");
                let theirs = t.graveyard(P1, "Grizzly Bears");
                let axe = t.graveyard(P0, "Bonesplitter");
                let s = pay(&mut t, P0, n);
                t.answer_targets(P0, &[obj(a), obj(b)][..k]);
                t.cast(P0, s).modes(&[1]).go();
                assert_eq!(target_range(&t), (0, 2));
                offers(
                    &t,
                    &[obj(a), obj(b), obj(third)],
                    &[obj(big), obj(theirs), obj(axe)],
                );
                t.resolve_all();
                assert_eq!([a, b].map(|x| t.on_battlefield(x)), [k > 0, k > 1]);
                assert_eq!([a, b].map(|x| plus(&t, x)), [0, 0], "no counters");
            }
        }),
        ("Vigorbloom Charm", |t, n| {
            // "Choose one — / • Target permanent you control gains hexproof and indestructible
            // until end of turn. / • You draw a card and gain 3 life. / • Put a +1/+1 counter on
            // target creature you control. Then it fights target creature an opponent controls."
            cr!("701.14a", "702.11b", "702.12b", "608.2b", "121.1", "119.3");
            let [land, giant] = ["Forest", "Hill Giant"].map(|x| t.battlefield(P0, x));
            let theirs = t.battlefield(P1, "Hill Giant");
            cast_modes(t, n, &[0], &[obj(giant)]);
            offers(t, &[obj(land), obj(giant)], &[obj(theirs), pl(P0)]);
            assert!(kw(t, giant, K::Hexproof) && kw(t, giant, K::Indestructible));
            assert!(!kw(t, land, K::Hexproof) && plus(t, giant) == 0);
            let b = Board {
                target: giant,
                mine: giant,
                theirs,
            };
            hexproof(t, &b);
            holds(t, &b);
            after_turn(t);
            assert!(!kw(t, giant, K::Hexproof) && !kw(t, giant, K::Indestructible));
            let mut t = TestGame::new(2);
            cast_modes(&mut t, n, &[1], &[]);
            assert_eq!(
                [P0, P1].map(|p| (t.hand_size(p), t.life(p))),
                [(1, 23), (0, 20)]
            );
            // `gone`: 1, P0's creature is exiled first; 2, P1's is.
            let fight = |gone: u8| {
                let mut t = TestGame::new(2);
                let mine = t.battlefield(P0, "Hill Giant");
                let theirs = t.battlefield(P1, "Alpine Grizzly");
                let wurm = t.battlefield(P1, "Craw Wurm");
                let c = pay(&mut t, P0, n);
                t.answer_targets(P0, &[obj(mine)]);
                t.answer_targets(P0, &[obj(wurm)]);
                t.cast(P0, c).modes(&[2]).go();
                let slots = target_choices(&t, P0);
                assert_eq!(slots.len(), 2);
                assert_eq!(slots[0], [obj(mine)], "a creature you control");
                offers(&t, &[obj(theirs), obj(wurm)], &[obj(mine), pl(P1)]);
                match gone {
                    1 => {
                        t.g.move_object(mine, Zone::Exile, events::MoveCause::Effect, None)
                    }
                    2 => {
                        t.g.move_object(wurm, Zone::Exile, events::MoveCause::Effect, None)
                    }
                    _ => None,
                };
                t.g.resolve_top();
                assert_eq!(damage(&t, theirs), 0);
                [mine, wurm].map(|c| (plus(&t, c), damage(&t, c)))
            };
            assert_eq!(fight(0), [(1, 6), (0, 4)], "power 4 with the counter");
            assert_eq!(fight(1), [(0, 0), (0, 0)], "no counter and no fight");
            assert_eq!(fight(2), [(1, 0), (0, 0)], "the counter, but no fight");
        }),
        ("Light of Hope", |t, n| {
            // "Choose one — / • You gain 4 life. / • Destroy target enchantment. / • Put a +1/+1
            // counter on target creature."
            cr!("119.3", "701.8a");
            cast_modes(t, n, &[0], &[]);
            assert_eq!((t.life(P0), t.life(P1)), (24, 20));
            let mut t = TestGame::new(2);
            let theirs = t.battlefield(P1, "Glorious Anthem");
            let own = t.battlefield(P0, "Glorious Anthem");
            let axe = t.battlefield(P1, "Bonesplitter");
            let giant = t.battlefield(P1, "Hill Giant");
            cast_modes(&mut t, n, &[1], &[obj(theirs)]);
            offers(
                &t,
                &[obj(theirs), obj(own)],
                &[obj(axe), obj(giant), pl(P1)],
            );
            assert!(!t.on_battlefield(theirs) && t.on_battlefield(own));
            assert_eq!(t.life(P0), 20);
            let mut t = TestGame::new(2);
            boost(
                &mut t,
                n,
                Boost {
                    mode: Some(2),
                    yours: false,
                    counters: 1,
                    untaps: false,
                    keywords: &[],
                },
                |_, _| {},
            );
        }),
        ("Methods of the Mighty", |_, n| {
            // "Choose one or more — / • Destroy target artifact. / • Destroy target tapped
            // creature. / • Put a +1/+1 counter on each creature you control."
            cr!("601.2b", "608.2c", "701.8a");
            let run = |modes: &[usize]| {
                let mut t = TestGame::new(2);
                let axe = t.battlefield(P1, "Bonesplitter");
                let own_axe = t.battlefield(P0, "Sol Ring");
                let tapped = t.battlefield(P1, "Hill Giant");
                t.g.tap(tapped);
                let upright = t.battlefield(P1, "Hill Giant");
                let mine = ["Grizzly Bears", "Craw Wurm"].map(|x| t.battlefield(P0, x));
                t.g.tap(mine[0]);
                let anthem = t.battlefield(P1, "Glorious Anthem");
                let targets: Vec<Entity> = [(0, obj(axe)), (1, obj(tapped))]
                    .into_iter()
                    .filter(|(m, _)| modes.contains(m))
                    .map(|(_, e)| e)
                    .collect();
                cast_modes(&mut t, n, modes, &targets);
                assert_eq!(mode_range(&t), (1, 3), "one or more");
                let slots = target_choices(&t, P0);
                assert_eq!(slots.len(), targets.len());
                let mut slots = slots.into_iter();
                if modes.contains(&0) {
                    let s = slots.next().unwrap();
                    assert!(s.contains(&obj(axe)) && s.contains(&obj(own_axe)));
                    assert!(!s.contains(&obj(tapped)) && !s.contains(&obj(anthem)));
                }
                if modes.contains(&1) {
                    let s = slots.next().unwrap();
                    assert!(s.contains(&obj(tapped)) && s.contains(&obj(mine[0])));
                    assert!(!s.contains(&obj(upright)) && !s.contains(&obj(axe)));
                }
                assert!(t.on_battlefield(upright) && t.on_battlefield(own_axe));
                assert_eq!(plus(&t, upright), 0, "you control");
                assert_eq!(plus(&t, own_axe), 0, "creatures only");
                (
                    !t.on_battlefield(axe),
                    !t.on_battlefield(tapped),
                    mine.map(|x| plus(&t, x)),
                )
            };
            assert_eq!(run(&[0]), (true, false, [0, 0]));
            assert_eq!(run(&[1]), (false, true, [0, 0]));
            assert_eq!(run(&[2]), (false, false, [1, 1]));
            assert_eq!(run(&[0, 2]), (true, false, [1, 1]));
            assert_eq!(run(&[0, 1, 2]), (true, true, [1, 1]));
        }),
    ]);
}

#[test]
fn vg5_trash_the_town() {
    cr!("702.172a", "601.2f", "115.3", "514.2", "121.1");
    cases(&[(
        "Trash the Town",
        // {G} "Spree / + {2} — Put two +1/+1 counters on target creature. / + {1} — Target
        // creature gains trample until end of turn. / + {1} — Until end of turn, target
        // creature gains "Whenever this creature deals combat damage to a player, draw two
        // cards.""
        |t, n| {
            ruling!(
                "Trash the Town",
                "You must choose at least one of the listed modes and pay its associated additional cost in order to cast a spell with spree."
            );
            // Casts it with `mana` Forests and these modes, all at P0's Hill Giant; whether
            // that's possible, and what the Giant has then.
            let run = |mana: usize, modes: &[usize]| {
                let mut t = TestGame::new(2);
                let giant = t.battlefield(P0, "Hill Giant");
                let other = t.battlefield(P0, "Hill Giant");
                let theirs = t.battlefield(P1, "Wall of Ice");
                let axe = t.battlefield(P0, "Bonesplitter");
                t.lands(P0, "Forest", mana);
                let c = t.hand(P0, n);
                for _ in modes {
                    t.answer_targets(P0, &[obj(giant)]);
                }
                if t.cast(P0, c).modes(modes).try_go().is_err() {
                    return None;
                }
                assert_eq!(open_mana(&t, P0), 0, "{modes:?}: all {mana} spent");
                let slots = target_choices(&t, P0);
                assert_eq!(slots.len(), modes.len());
                for s in &slots {
                    assert!([giant, other, theirs].iter().all(|x| s.contains(&obj(*x))));
                    assert!(!s.contains(&obj(axe)) && !s.contains(&pl(P0)));
                }
                t.resolve_all();
                assert_eq!(plus(&t, other), 0);
                assert!(!kw(&mut t, other, K::Trample));
                let k = plus(&t, giant);
                let trample = kw(&mut t, giant, K::Trample);
                if trample {
                    works(&mut t, giant, &[K::Trample]);
                }
                attack_p1(&mut t, &[giant, other]);
                assert_eq!(t.life(P1), 20 - 3 - 3 - k as i32);
                let drawn = t.hand_size(P0);
                p0_next_main(&mut t);
                assert_eq!(plus(&t, giant), k, "the counters stay");
                assert!(!kw(&mut t, giant, K::Trample));
                let hand = t.hand_size(P0);
                attack_p1(&mut t, &[giant]);
                assert_eq!(t.life(P1), 20 - 9 - 2 * k as i32);
                assert_eq!(t.hand_size(P0), hand, "until end of turn");
                Some((k, trample, drawn))
            };
            assert_eq!(run(3, &[0]), Some((2, false, 0)));
            assert_eq!(run(2, &[1]), Some((0, true, 0)));
            assert_eq!(run(2, &[2]), Some((0, false, 2)));
            assert_eq!(run(5, &[0, 1, 2]), Some((2, true, 2)));
            assert_eq!(run(2, &[0]), None, "{{G}} + {{2}}");
            assert_eq!(run(4, &[0, 1, 2]), None, "{{G}} + {{2}} + {{1}} + {{1}}");
            assert_eq!(run(1, &[1]), None, "at least one mode's cost");
            assert_eq!(run(1, &[]), None, "at least one mode");
            // Different targets for the modes.
            let [a, b] = [0, 1].map(|_| t.battlefield(P1, "Hill Giant"));
            t.lands(P0, "Forest", 4);
            let c = t.hand(P0, n);
            t.answer_targets(P0, &[obj(a)]);
            t.answer_targets(P0, &[obj(b)]);
            t.cast(P0, c).modes(&[0, 1]).go();
            t.resolve_all();
            assert_eq!([a, b].map(|x| plus(t, x)), [2, 0]);
            assert_eq!([a, b].map(|x| kw(t, x, K::Trample)), [false, true]);
        },
    )]);
}

#[test]
fn vg5_draconautics_engineer() {
    cr!("702.177a", "602.5b", "611.2c", "514.2", "400.7");
    cases(&[(
        "Draconautics Engineer",
        // "Exhaust — {R}: Other creatures you control gain haste until end of turn. Put a
        // +1/+1 counter on this creature. / Exhaust — {3}{R}: Create a 4/4 red Dinosaur Dragon
        // creature token with flying."
        |t, n| {
            ruling!(
                "Draconautics Engineer",
                "it becomes a new object so its exhaust ability can be activated again."
            );
            let text = "gain haste";
            let c = t.battlefield(P0, n);
            let [a, b] = ["Hill Giant", "Craw Wurm"].map(|x| t.battlefield(P0, x));
            let theirs = t.battlefield(P1, "Hill Giant");
            let forest = t.battlefield(P0, "Forest");
            assert!(refused(t, P0, c, text, &[]), "{{R}}");
            t.lands(P0, "Mountain", 1);
            act(t, P0, c, text, &[]).expect("{R}");
            assert_eq!(open_mana(t, P0), 1, "the Forest");
            t.resolve_all();
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(
                [a, b, c, theirs, late].map(|x| kw(t, x, K::Haste)),
                [true, true, false, false, false]
            );
            works(t, a, &[K::Haste]);
            assert!(!kw(t, forest, K::Haste), "not a creature");
            assert_eq!([a, b, c, theirs].map(|x| plus(t, x)), [0, 0, 1, 0]);
            // Only once, on a later turn too; the other exhaust ability is a different one.
            t.lands(P0, "Mountain", 5);
            assert!(refused(t, P0, c, text, &[]), "only once");
            p0_next_main(t);
            assert!(!kw(t, a, K::Haste), "until end of turn");
            assert_eq!(plus(t, c), 1);
            assert!(refused(t, P0, c, text, &[]), "only once, ever");
            act(t, P0, c, "4/4 red", &[]).expect("{3}{R}");
            t.resolve_all();
            let red = &[types::Color::Red];
            let tok = assert_tokens(
                t,
                P0,
                1,
                "Dinosaur",
                Some((4, 4)),
                red,
                types::CardType::Creature,
            )[0];
            assert!(t.obj_now(tok).chars.has_subtype("Dragon"));
            works(t, tok, &[K::Flying]);
            // Exiled and returned, it's a new object.
            cast_resolve(t, P0, "Cloudshift", &[obj(c)]);
            let again = t.g.current(c);
            assert!(again != c && plus(t, again) == 0);
            t.lands(P0, "Mountain", 1);
            act(t, P0, again, text, &[]).expect("a new object");
            t.resolve_all();
            assert_eq!(plus(t, again), 1);
            assert!(kw(t, a, K::Haste));
        },
    )]);
}
