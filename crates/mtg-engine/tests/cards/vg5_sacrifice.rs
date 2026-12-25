//! Structure-coverage tests (item `verified-gap-5`): edicts, spells and costs that make
//! players sacrifice permanents, and costs reduced by having sacrificed one — each alone
//! keeping a round-trip card from being verified. Each case checks who sacrifices what,
//! what they could choose among, and a decoy for every filter, player and condition.

use super::vg5_common::*;
use super::vg5_costs_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Creates tokens for `p` by resolving `spell` (Raise the Alarm: two Soldiers) and
/// returns them.
fn soldiers(t: &mut TestGame, p: PlayerId) -> Vec<ObjectId> {
    let before = all_tokens(t, p);
    let c = t.hand(p, "Raise the Alarm");
    t.g.players[p.idx()].mana_pool.add_type(ManaType::W, 2);
    t.cast(p, c).go();
    t.resolve_all();
    let new: Vec<ObjectId> = all_tokens(t, p)
        .into_iter()
        .filter(|i| !before.contains(i))
        .collect();
    assert_eq!(new.len(), 2);
    new
}

/// How many of `ids` are on the battlefield.
fn left(t: &TestGame, ids: &[ObjectId]) -> usize {
    ids.iter().filter(|i| t.on_battlefield(**i)).count()
}

/// Casts `name` choosing mode `m` (no targets), P1 choosing `pick`, and resolves it.
fn mode_p1_picks(t: &mut TestGame, name: &str, m: usize, target: Option<PlayerId>, pick: ObjectId) {
    t.answer_choose(P1, &[obj(pick)]);
    let ts: Vec<Entity> = target.into_iter().map(pl).collect();
    cast_modes(t, name, &[m], &ts);
}

#[test]
fn sacrifice_for_mana() {
    cr!("118.8", "601.2h", "106.3", "202.3");
    cases(&[
        // "As an additional cost to cast this spell, sacrifice a creature. Add X mana in any
        // combination of {B} and/or {R}, where X is the sacrificed creature's mana value."
        ("Burnt Offering", |t, n| {
            ruling!("Burnt Offering", "you cannot cast it without sacrificing a creature, and you cannot sacrifice additional creatures");
            let c = pay(t, P0, n);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Craw Wurm");
            refused(t, c, &[]);
            let a = t.battlefield(P0, "Serra Angel");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(a)]);
            for i in [0, 1, 1, 0, 1] {
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
            }
            t.cast(P0, c).go();
            chose_from(t, &[a, b]);
            assert_eq!(last_bounds(t), (1, 1));
            assert!(!t.on_battlefield(a) && t.on_battlefield(b));
            assert!(t.g.player(P0).mana_pool.is_empty(), "not resolved yet");
            t.resolve_all();
            assert_eq!(last_options(t), vec!["B", "R"]);
            let pool = &t.g.player(P0).mana_pool;
            assert_eq!(pool.total(), 5, "its mana value (it was 4/4)");
            assert_eq!((pool.count(ManaType::B), pool.count(ManaType::R)), (2, 3));
        }),
        // "As an additional cost to cast this spell, sacrifice a creature. Add X mana of any
        // one color, where X is 1 plus the sacrificed creature's mana value. Spend this mana
        // only to cast creature spells."
        ("Metamorphosis", |t, n| {
            cr!("106.6");
            let c = pay(t, P0, n);
            t.battlefield(P1, "Craw Wurm");
            refused(t, c, &[]);
            {
                ruling!("Metamorphosis", "you cannot cast it without sacrificing a creature, and you cannot sacrifice additional creatures");
                let a = t.battlefield(P0, "Serra Angel");
                let b = t.battlefield(P0, "Grizzly Bears");
                t.answer_choose(P0, &[obj(a)]);
                t.answer(P0, DecisionKind::Option, Answer::Index(3));
                t.cast(P0, c).go();
                chose_from(t, &[a, b]);
                assert_eq!(last_bounds(t), (1, 1));
                assert!(!t.on_battlefield(a) && t.on_battlefield(b));
            }
            t.resolve_all();
            let pool = &t.g.player(P0).mana_pool;
            assert_eq!(pool.total(), 6, "1 plus its mana value");
            assert_eq!(pool.count(ManaType::R), 6, "one color");
            // Only creature spells.
            let bolt = t.hand(P0, "Lightning Bolt");
            refused(t, bolt, &[pl(P1)]);
            let g = t.hand(P0, "Hill Giant");
            t.cast(P0, g).go();
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 2);
            t.resolve_all();
            assert!(t.on_battlefield(g));
            {
                ruling!(
                    "Metamorphosis",
                    "This mana may be used on additional costs to cast the spell, such as Kicker"
                );
                *t = TestGame::new(2);
                let c = pay(t, P0, n);
                t.battlefield(P0, "Serra Angel");
                t.answer(P0, DecisionKind::Option, Answer::Index(4));
                t.cast(P0, c).go();
                t.resolve_all();
                assert_eq!(t.g.player(P0).mana_pool.count(ManaType::G), 6);
                let k = t.hand(P0, "Kavu Titan");
                t.cast(P0, k).kicked(true).go();
                assert_eq!(t.g.player(P0).mana_pool.count(ManaType::G), 1);
                t.resolve_all();
                assert_eq!(pt(t, k), (5, 5), "kicked");
            }
        }),
    ]);
}

#[test]
fn sacrifice_edicts() {
    cr!("701.21a", "608.2d");
    cases(&[
        // "Choose one — • Each opponent sacrifices a nontoken creature of their choice. •
        // Each opponent sacrifices a creature token of their choice. • Each opponent
        // sacrifices a planeswalker of their choice."
        ("Sheoldred's Edict", |t, n| {
            cr!("700.2a", "111.1", "101.4");
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let tok = soldiers(t, P1);
            let w1 = t.battlefield(P1, "Garruk Wildspeaker");
            let w2 = t.battlefield(P1, "Liliana of the Veil");
            let r = t.battlefield(P1, "Sol Ring");
            let p2c = t.battlefield(P2, "Hill Giant");
            let p2w = t.battlefield(P2, "Garruk Wildspeaker");
            let mine = t.battlefield(P0, "Hill Giant");
            let mytok = soldiers(t, P0);
            let myw = t.battlefield(P0, "Garruk Wildspeaker");
            mode_p1_picks(t, n, 0, None, b);
            assert_eq!(choosers(t), vec![P1, P2], "in turn order");
            p1_chose_from(t, &[a, b]);
            assert!(!t.on_battlefield(b) && !t.on_battlefield(p2c));
            assert_eq!(left(t, &[a, tok[0], tok[1], w1, w2, r, p2w]), 7);
            mode_p1_picks(t, n, 1, None, tok[1]);
            p1_chose_from(t, &tok);
            assert!(!t.g.battlefield.contains(&tok[1]));
            assert_eq!(left(t, &[a, w1, w2, r, p2w]), 5);
            assert!(t.g.battlefield.contains(&tok[0]));
            mode_p1_picks(t, n, 2, None, w1);
            p1_chose_from(t, &[w1, w2]);
            assert!(!t.on_battlefield(w1) && !t.on_battlefield(p2w));
            assert_eq!(left(t, &[a, w2, r]), 3);
            assert_eq!(left(t, &[mine, mytok[0], mytok[1], myw]), 4, "opponents");
        }),
        // "Choose one — • Target opponent sacrifices a creature of their choice. • Target
        // opponent sacrifices an enchantment of their choice."
        ("Pharika's Libation", |t, n| {
            cr!("700.2a", "115.1");
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let e = t.battlefield(P1, "Glorious Anthem");
            let f = t.battlefield(P1, "Root Cage");
            let r = t.battlefield(P1, "Sol Ring");
            let others = [
                t.battlefield(P2, "Hill Giant"),
                t.battlefield(P2, "Root Cage"),
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P0, "Root Cage"),
            ];
            mode_p1_picks(t, n, 0, Some(P1), a);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            chose_from(t, &[a, b]);
            assert!(!t.on_battlefield(a));
            assert_eq!(left(t, &[b, e, f, r]), 4);
            mode_p1_picks(t, n, 1, Some(P1), f);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            chose_from(t, &[e, f]);
            assert!(!t.on_battlefield(f));
            assert_eq!(left(t, &[b, e, r]), 3);
            assert_eq!(left(t, &others), 4);
        }),
        // "Choose one — • Target player sacrifices an artifact of their choice. • Target
        // player sacrifices a creature of their choice. • Target player sacrifices a
        // planeswalker of their choice."
        ("Angrath's Rampage", |t, n| {
            cr!("700.2a", "115.1");
            let r = t.battlefield(P1, "Sol Ring");
            let m = t.battlefield(P1, "Mind Stone");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let w1 = t.battlefield(P1, "Garruk Wildspeaker");
            let w2 = t.battlefield(P1, "Liliana of the Veil");
            let e = t.battlefield(P1, "Glorious Anthem");
            let mine = t.battlefield(P0, "Sol Ring");
            let mine2 = t.battlefield(P0, "Hill Giant");
            for (i, pick, other) in [(0, m, r), (1, a, b), (2, w2, w1)] {
                mode_p1_picks(t, n, i, Some(P1), pick);
                offers(t, &[pl(P0), pl(P1)], &[obj(a)]);
                chose_from(t, &[pick, other]);
                assert!(!t.on_battlefield(pick) && t.on_battlefield(other));
            }
            assert_eq!(left(t, &[r, b, w1, e, mine, mine2]), 6);
            cast_modes(t, n, &[0], &[pl(P0)]);
            assert!(!t.on_battlefield(mine) && t.on_battlefield(r), "yourself");
        }),
        // "Each opponent sacrifices an artifact or enchantment of their choice."
        ("Tribute to the Wild", |t, n| {
            *t = TestGame::new(3);
            let r = t.battlefield(P1, "Sol Ring");
            let e = t.battlefield(P1, "Glorious Anthem");
            let a = t.battlefield(P1, "Hill Giant");
            let f = t.battlefield(P1, "Forest");
            let r2 = t.battlefield(P2, "Sol Ring");
            let a2 = t.battlefield(P2, "Hill Giant");
            let mine = [
                t.battlefield(P0, "Sol Ring"),
                t.battlefield(P0, "Root Cage"),
            ];
            t.answer_choose(P1, &[obj(e)]);
            cast_resolve(t, P0, n, &[]);
            p1_chose_from(t, &[r, e]);
            assert!(!t.on_battlefield(e) && !t.on_battlefield(r2));
            assert_eq!(left(t, &[r, a, f, a2]), 4);
            assert_eq!(left(t, &mine), 2);
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(r), "the artifact");
            assert_eq!(left(t, &[a, f, a2]), 3);
        }),
        // "Target player sacrifices a creature of their choice with mana value 3 or less."
        ("Exile into Darkness", |t, n| {
            cr!("115.1", "202.3");
            let two = t.battlefield(P1, "Grizzly Bears");
            let three = t.battlefield(P1, "Trained Armodon");
            let four = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P1, &[obj(three)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[obj(two)]);
            chose_from(t, &[two, three]);
            assert!(!t.on_battlefield(three));
            assert_eq!(left(t, &[two, four, r, mine]), 4);
            cast_resolve(t, P0, n, &[pl(P1)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(!t.on_battlefield(two));
            assert_eq!(
                left(t, &[four, r, mine]),
                3,
                "mana value 4: nothing to sacrifice"
            );
        }),
        // "Sacrifice a creature or land." (Then "Draw a card.")
        ("Dredge", |t, n| {
            cr!("608.2c");
            let c = pay(t, P0, n);
            let s = t.named_on_battlefield("Swamp")[0];
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_choose(P0, &[obj(b)]);
            t.cast(P0, c).go();
            assert!(t.on_battlefield(b), "an effect, not a cost");
            t.resolve_all();
            chose_from(t, &[s, b]);
            assert_eq!(last_bounds(t), (1, 1));
            assert!(!t.on_battlefield(b));
            assert_eq!(left(t, &[s, r, theirs]), 3);
            assert_eq!(t.hand_size(P0), 1);
            let c = pay(t, P0, n);
            t.answer_choose(P0, &[obj(s)]);
            t.cast(P0, c).go();
            t.resolve_all();
            assert!(!t.on_battlefield(s), "a land");
            assert_eq!(t.hand_size(P0), 2);
            assert_eq!(left(t, &[r, theirs]), 2);
        }),
        // "Roll a d20. 1—9 | Choose an opponent. That player sacrifices a creature of their
        // choice. 10—19 | Each opponent sacrifices a creature of their choice. 20 | Each
        // opponent sacrifices a creature with the greatest power among creatures that player
        // controls."
        ("Myrkul's Edict", |t, n| {
            cr!("706.3a");
            for roll in [1, 9, 10, 19, 20] {
                *t = TestGame::new(3);
                let small1 = t.battlefield(P1, "Grizzly Bears");
                let big1 = t.battlefield(P1, "Hill Giant");
                let tied1 = t.battlefield(P1, "Trained Armodon");
                let small2 = t.battlefield(P2, "Grizzly Bears");
                let big2 = t.battlefield(P2, "Craw Wurm");
                let r = t.battlefield(P2, "Sol Ring");
                let mine = t.battlefield(P0, "Craw Wurm");
                t.g.dice.loaded.push_back(roll);
                let c = pay(t, P0, n);
                t.cast(P0, c).go();
                match roll {
                    1..=9 => {
                        t.answer_choose(P0, &[pl(P2)]);
                        t.answer_choose(P2, &[obj(small2)]);
                        t.resolve_all();
                        let choices = entity_choices(t, P0);
                        assert_eq!(choices, vec![vec![pl(P1), pl(P2)]], "an opponent");
                        chose_from(t, &[small2, big2]);
                        assert!(!t.on_battlefield(small2), "roll {roll}");
                        assert_eq!(left(t, &[small1, big1, tied1, big2]), 4);
                    }
                    10..=19 => {
                        t.answer_choose(P1, &[obj(small1)]);
                        t.answer_choose(P2, &[obj(small2)]);
                        t.resolve_all();
                        assert!(!t.on_battlefield(small1), "roll {roll}");
                        assert!(!t.on_battlefield(small2), "roll {roll}");
                        assert_eq!(left(t, &[big1, tied1, big2]), 3);
                        assert_eq!(
                            entity_choices(t, P1),
                            vec![vec![obj(small1), obj(big1), obj(tied1)]]
                        );
                    }
                    _ => {
                        t.answer_choose(P1, &[obj(tied1)]);
                        t.resolve_all();
                        assert_eq!(
                            entity_choices(t, P1),
                            vec![vec![obj(big1), obj(tied1)]],
                            "the greatest power among that player's creatures"
                        );
                        assert!(!t.on_battlefield(tied1) && !t.on_battlefield(big2));
                        assert_eq!(left(t, &[small1, big1, small2]), 3);
                    }
                }
                assert_eq!(left(t, &[r, mine]), 2);
            }
        }),
    ]);
}

/// The players asked to choose entities, in the order they were asked.
fn choosers(t: &TestGame) -> Vec<PlayerId> {
    use mtg_engine::decision::Decision;
    t.offered()
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseEntities { .. }))
        .map(|(p, _)| *p)
        .collect()
}

/// The candidates of each "choose entities" decision asked of `p` so far.
fn entity_choices(t: &TestGame, p: PlayerId) -> Vec<Vec<Entity>> {
    use mtg_engine::decision::Decision;
    t.offered()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .collect()
}

/// Asserts that P1's most recent "choose entities" decision offered exactly `want` (named
/// as the objects they were then).
fn p1_chose_from(t: &TestGame, want: &[ObjectId]) {
    let mut got = entity_choices(t, P1).pop().expect("P1 chose nothing");
    let mut want: Vec<Entity> = want.iter().map(|i| obj(*i)).collect();
    got.sort();
    want.sort();
    assert_eq!(got, want, "the objects offered to P1");
}

#[test]
fn sacrifice_lands() {
    cr!("701.21a", "608.2h");
    cases(&[
        // "Each player sacrifices a land of their choice for each card in your hand."
        ("Thoughts of Ruin", |t, n| {
            cr!("101.4");
            *t = TestGame::new(3);
            for _ in 0..2 {
                t.hand(P0, "Shock");
            }
            for _ in 0..3 {
                t.hand(P1, "Shock");
            }
            let l1 = t.lands(P1, "Forest", 4);
            let one = t.battlefield(P2, "Forest");
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P2, "Grizzly Bears");
            t.answer_choose(P1, &[obj(l1[1]), obj(l1[3])]);
            cast_resolve(t, P0, n, &[]); // four lands of P0's pay for it
            let order = choosers(t);
            assert_eq!(order[..2], [P0, P1], "in turn order");
            assert_eq!(lands_of(t, P0), 2);
            assert_eq!(lands_of(t, P1), 2);
            assert!(
                t.on_battlefield(l1[0]) && t.on_battlefield(l1[2]),
                "P1's choice"
            );
            assert!(!t.on_battlefield(one), "as many as they have");
            assert!(t.on_battlefield(r) && t.on_battlefield(b));
        }),
        // "Each player sacrifices X lands of their choice."
        ("Tectonic Break", |t, n| {
            cr!("107.3");
            *t = TestGame::new(3);
            t.hand(P0, "Shock");
            let l1 = t.lands(P1, "Forest", 5);
            t.battlefield(P2, "Forest");
            let r = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P2, "Grizzly Bears");
            t.answer_choose(P1, &[obj(l1[1]), obj(l1[3]), obj(l1[4])]);
            cast_x(t, n, 3, &[]); // {X}{R}{R}: five lands of P0's
            assert_eq!([P0, P1, P2].map(|p| lands_of(t, p)), [2, 2, 0]);
            assert!(
                t.on_battlefield(l1[0]) && t.on_battlefield(l1[2]),
                "P1's choice"
            );
            assert!(t.on_battlefield(r) && t.on_battlefield(b));
        }),
    ]);
}

/// The number of lands `p` controls.
fn lands_of(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|i| t.obj_now(**i).controller == p && t.obj_now(**i).is(CardType::Land))
        .count()
}

#[test]
fn sacrifice_reduces_costs() {
    cr!("118.7", "118.7a", "601.2f", "701.21a");
    cases(&[
        // "This spell costs {3} less to cast if you've sacrificed a permanent this turn."
        ("Count Nefaria", |t, n| {
            let c = t.hand(P0, n);
            t.battlefield(P0, "Swamp");
            t.lands(P0, "Wastes", 3); // {3}{B}
            let theirs = t.battlefield(P1, "Sol Ring");
            t.g.sacrifice(theirs, P1);
            let died = t.battlefield(P0, "Grizzly Bears");
            kill(t, died);
            assert!(!t.on_battlefield(theirs) && !t.on_battlefield(died));
            refused(t, c, &[]); // an opponent sacrificed one; one of yours was destroyed
            let r = t.battlefield(P0, "Glorious Anthem");
            t.g.sacrifice(r, P0);
            let w = t.named_on_battlefield("Wastes")[0];
            t.g.tap(w);
            refused(t, c, &[]); // three lands
            t.g.untap(w);
            let again = t.battlefield(P0, "Sol Ring");
            t.g.sacrifice(again, P0); // once, however many were sacrificed
            t.g.tap(w);
            refused(t, c, &[]);
            main_phase(t, P0);
            refused(t, c, &[]); // another turn
            let f = t.battlefield(P0, "Azorius Guildgate");
            t.g.sacrifice(f, P0);
            t.cast(P0, c).go();
            assert_eq!(untapped(t, P0, "Wastes") + untapped(t, P0, "Swamp"), 0);
            t.resolve_all();
            assert!(t.on_battlefield(c));
        }),
        // "This spell costs {3} less to cast if you've sacrificed an artifact this turn."
        // ("This spell can't be countered. ~ deals 4 damage to target creature.")
        ("Suspicious Detonation", |t, n| {
            let g = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.add_counters(obj(g), "+1/+1", 1, None);
            let c = t.hand(P0, n);
            t.battlefield(P0, "Mountain");
            let w = t.battlefield(P0, "Wastes"); // {1}{R}
            t.g.sacrifice(b, P0);
            let theirs = t.battlefield(P1, "Sol Ring");
            t.g.sacrifice(theirs, P1);
            let broken = t.battlefield(P0, "Sol Ring");
            kill(t, broken);
            refused(t, c, &[obj(g)]);
            let r = t.battlefield(P0, "Darksteel Relic");
            t.g.sacrifice(r, P0);
            assert!(!t.on_battlefield(r));
            t.g.tap(w);
            refused(t, c, &[obj(g)]); // one land
            main_phase(t, P0);
            refused(t, c, &[obj(g)]); // another turn
            let r = t.battlefield(P0, "Ornithopter");
            t.g.sacrifice(r, P0);
            t.cast(P0, c).target(g).go();
            offers(t, &[obj(g)], &[obj(w), pl(P1)]);
            assert_eq!(untapped(t, P0, "Wastes") + untapped(t, P0, "Mountain"), 0);
            t.resolve_all();
            assert_eq!(damage(t, g), 4);
        }),
    ]);
}

#[test]
fn sacrifice_as_a_cost_to_cast() {
    cr!("601.2b", "601.2h", "118.3", "701.21a");
    cases(&[
        // "As an additional cost to cast this spell, sacrifice a creature or pay {1}{B}."
        // (7/6, menace)
        ("Morkrut Behemoth", |t, n| {
            cr!("118.8");
            let c = pay(t, P0, n); // {4}{B}
            t.battlefield(P0, "Sol Ring");
            let r = t.named_on_battlefield("Sol Ring")[0];
            t.g.tap(r);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            refused(t, c, &[]); // no creature of yours, no {1}{B}
            let w = t.battlefield(P0, "Wastes");
            let w2 = t.battlefield(P0, "Wastes");
            refused(t, c, &[]); // {2}, not {1}{B}
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(a)]);
            t.cast(P0, c).go();
            chose_from(t, &[a, b]);
            assert_eq!(last_bounds(t), (1, 1));
            assert!(!t.on_battlefield(a) && t.on_battlefield(b) && t.on_battlefield(theirs));
            t.resolve_all();
            assert_eq!(pt(t, c), (7, 6));
            assert_eq!(untapped(t, P0, "Wastes"), 2, "no more mana");
            // Paying {1}{B}.
            t.g.tap(w2);
            let s = t.battlefield(P0, "Swamp");
            let c = pay(t, P0, n);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            t.cast(P0, c).go();
            assert_eq!(last_options(t).len(), 2);
            assert!(tapped(t, w) && tapped(t, s) && t.on_battlefield(b));
            t.resolve_all();
            assert!(t.on_battlefield(c));
        }),
        // "As an additional cost to cast this spell, sacrifice a creature or planeswalker or
        // pay {3}. Destroy target creature or planeswalker."
        ("Silence the Echo", |t, n| {
            cr!("118.8");
            let g = t.battlefield(P1, "Hill Giant");
            let theirs = t.battlefield(P1, "Garruk Wildspeaker");
            let c = pay(t, P0, n); // {1}{B}
            let relic = t.battlefield(P0, "Darksteel Relic");
            let l = t.lands(P0, "Wastes", 2);
            refused(t, c, &[obj(g)]); // nothing to sacrifice, only {2} more
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P0, "Garruk Wildspeaker");
            t.answer_choose(P0, &[obj(w)]);
            t.cast(P0, c).target(g).go();
            offers(t, &[obj(g), obj(theirs), obj(b)], &[obj(relic), pl(P1)]);
            chose_from(t, &[b, w]);
            assert_eq!(last_bounds(t), (1, 1));
            assert!(!t.on_battlefield(w) && t.on_battlefield(b));
            assert_eq!(tapped_n(t, &l), 0, "no more mana");
            t.resolve_all();
            assert!(!t.on_battlefield(g) && t.on_battlefield(theirs));
            // Paying {3}.
            let mut l = l;
            l.extend(t.lands(P0, "Wastes", 1));
            let c = pay(t, P0, n);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            t.cast(P0, c).target(theirs).go();
            assert_eq!(last_options(t).len(), 2);
            assert_eq!(tapped_n(t, &l), 3);
            assert!(t.on_battlefield(b));
            t.resolve_all();
            assert!(!t.on_battlefield(theirs));
        }),
        // "If it's your turn, you may sacrifice a Mountain rather than pay this spell's mana
        // cost. ~ deals 5 damage to target creature or planeswalker."
        ("Mine Collapse", |t, n| {
            cr!("118.9");
            let w = t.battlefield(P1, "Craw Wurm");
            t.g.add_counters(obj(w), "+1/+1", 2, None);
            let garruk = t.battlefield(P1, "Garruk Wildspeaker");
            let c = t.hand(P0, n);
            t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Mountain");
            alt_refused(t, c, &[obj(w)]); // no Mountain of yours
            let m = t.battlefield(P0, "Mountain");
            let dual = t.battlefield(P0, "Highland Forest");
            t.g.tap(m);
            t.set_step(P1, Step::PrecombatMain);
            alt_refused(t, c, &[obj(w)]); // not your turn
            t.set_step(P0, Step::PrecombatMain);
            refused(t, c, &[obj(w)]); // {3}{R}
            let how = alt(t, c).expect("the alternative cost");
            t.answer_choose(P0, &[obj(dual)]);
            t.cast(P0, c).method(how).target(w).go();
            offers(t, &[obj(w), obj(garruk)], &[obj(theirs), pl(P1)]);
            chose_from(t, &[m, dual]);
            assert_eq!(last_bounds(t), (1, 1));
            assert!(!t.on_battlefield(dual) && t.on_battlefield(m));
            assert_eq!(untapped(t, P0, "Forest"), 1, "no mana paid");
            t.resolve_all();
            assert_eq!(damage(t, w), 5);
            // On an opponent's turn, for its mana cost: no Mountain sacrificed.
            t.set_step(P1, Step::PrecombatMain);
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert!(!t.on_battlefield(g) && t.on_battlefield(m));
        }),
        // "You may sacrifice three black creatures rather than pay this spell's mana cost."
        ("Delraich", |t, n| {
            cr!("118.9");
            let c = t.hand(P0, n);
            let a = t.battlefield(P0, "Scathe Zombies");
            let b = t.battlefield(P0, "Bog Imp");
            let green = t.battlefield(P0, "Grizzly Bears");
            let moon = t.battlefield(P0, "Bad Moon");
            let theirs = t.battlefield(P1, "Scathe Zombies");
            alt_refused(t, c, &[]); // two black creatures of yours
            let d = t.battlefield(P0, "Black Knight");
            let e = t.battlefield(P0, "Scathe Zombies");
            let how = alt(t, c).expect("the alternative cost");
            t.answer_choose(P0, &[obj(b), obj(d), obj(e)]);
            t.cast(P0, c).method(how).go();
            chose_from(t, &[a, b, d, e]);
            assert_eq!(last_bounds(t), (3, 3));
            assert_eq!(left(t, &[b, d, e]), 0);
            assert_eq!(left(t, &[a, green, moon, theirs]), 4);
            t.resolve_all();
            assert_eq!(pt(t, c), (7, 7), "6/6 and Bad Moon");
            works(t, c, &[KeywordKind::Trample]);
            // For its mana cost: nothing sacrificed.
            let before = t.g.battlefield.len();
            cast_resolve(t, P0, n, &[]);
            assert_eq!(count_named(t, P0, n), 2);
            assert_eq!(t.g.battlefield.len(), before + 8, "seven lands and it");
        }),
    ]);
}
