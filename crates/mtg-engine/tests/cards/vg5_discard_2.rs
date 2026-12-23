//! Structure-coverage tests (item `verified-gap-5`): spells that make a player discard a
//! number of cards of their choice, cards at random, or every card of a kind, each alone
//! keeping a round-trip card from being verified. Each case checks who may be targeted, who
//! chooses (nobody, for a random discard) and among which cards, how many cards go and
//! where the number changes, short and empty hands, and every rider.

use super::vg5_discard_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;

const ANYONE: [Entity; 2] = [Entity::Player(P0), Entity::Player(P1)];
const OPPONENT: [Entity; 1] = [Entity::Player(P1)];

/// P0 casts `name` at P1 with lands other than the ones `pay` adds: one each of `lands`.
fn plays_with(t: &mut TestGame, name: &str, lands: &[&str]) {
    for l in lands {
        t.battlefield(P0, l);
    }
    let c = t.hand(P0, name);
    t.cast(P0, c).target(pl(P1)).go();
    t.resolve_all();
    assert_eq!(t.zone(c), Zone::Graveyard(P0), "{name} resolved");
}

#[test]
fn discards_a_number_of_cards() {
    cr!("701.9a", "701.9b", "608.2c", "608.2d", "115.1");
    cases(&[
        // "Any number of target players each discard a number of cards equal to the greatest
        // mana value among permanents you control."
        ("Cabal Conditioning", |t, n| {
            cr!("601.2c", "202.3a", "101.4");
            *t = TestGame::new(3);
            t.battlefield(P0, "Gray Ogre");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Shivan Dragon");
            t.graveyard(P0, "Hill Giant");
            let h0 = in_hand(t, P0, &["Shock", "Forest", "Opt"]);
            let h1 = in_hand(t, P1, &["Shock", "Forest", "Opt", "Pacifism"]);
            let h2 = in_hand(t, P2, &["Shock", "Forest"]);
            let c = pay(t, P0, n);
            t.answer_choose(P1, &ents(&h1[1..]));
            t.answer_targets(P0, &[pl(P1), pl(P2)]);
            t.cast(P0, c).go();
            t.resolve_all();
            legal_n(t, &[pl(P0), pl(P1), pl(P2)], (0, 3));
            chose_from(t, P1, &h1, (3, 3));
            binned(t, P1, &h1[1..]);
            kept(t, P1, &h1[..1]);
            binned(t, P2, &h2);
            kept(t, P0, &h0);
            // Every player, P0 included; and no player.
            let h1 = in_hand(t, P1, &["Forest", "Opt"]);
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[]);
            t.cast(P0, c).go();
            t.resolve_all();
            kept(t, P0, &h0);
            kept(t, P1, &h1);
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[pl(P0), pl(P1), pl(P2)]);
            t.cast(P0, c).go();
            t.resolve_all();
            binned(t, P0, &h0);
            assert_eq!([t.hand_size(P1), t.hand_size(P2)], [0, 0]);
            // Only lands: the greatest mana value is 0.
            let mut t = TestGame::new(2);
            let h1 = in_hand(&mut t, P1, &["Shock", "Forest"]);
            plays(&mut t, n, &[], &[pl(P1)]);
            kept(&t, P1, &h1);
        }),
        // "Target opponent discards two cards. Then if you control a Rat, surveil 2."
        ("Psychic Whorl", |t, n| {
            cr!("701.25a");
            let their_rat: Setup = |t| {
                t.battlefield(P1, "Typhoid Rats");
                t.battlefield(P0, "Grizzly Bears");
            };
            drops(t, n, &[], &OPPONENT, 2, their_rat);
            assert!(surveils(t).is_empty(), "you control no Rat");
            for hand in [2, 0] {
                let mut t = TestGame::new(2);
                t.battlefield(P0, "Typhoid Rats");
                let theirs = in_hand(&mut t, P1, &["Shock", "Forest"][..hand]);
                let deep = t.library_top(P0, "Opt");
                let next = t.library_top(P0, "Forest");
                t.answer(
                    P0,
                    DecisionKind::Surveil,
                    Answer::Split(vec![deep], vec![next]),
                );
                plays(&mut t, n, &[], &[pl(P1)]);
                binned(&t, P1, &theirs);
                assert_eq!(surveils(&t), vec![2], "even if nothing was discarded");
                assert_eq!(t.zone(next), Zone::Graveyard(P0));
                assert_eq!(top(&t, P0), deep);
            }
        }),
        // "Domain — Target player discards a card for each basic land type among lands you
        // control."
        ("Voices from the Void", |t, n| {
            cr!("205.3i");
            ruling!(
                "Voices from the Void",
                "not how many lands you control or how many of any type"
            );
            ruling!(
                "Voices from the Void",
                "Land types other than basic land types (such as Desert) don't contribute"
            );
            // Paid with a Swamp and Wastes: Swamp, Forest and Island make three.
            let three: Setup = |t| {
                t.battlefield(P0, "Tropical Island");
                t.battlefield(P0, "Island");
                t.battlefield(P0, "Azorius Guildgate");
                t.battlefield(P0, "Wall of Stone");
                t.battlefield(P1, "Mountain");
            };
            drops(t, n, &[], &ANYONE, 3, three);
            drops(&mut TestGame::new(2), n, &[], &ANYONE, 1, nothing);
            // No basic land type: no card.
            let mut t = TestGame::new(2);
            let theirs = in_hand(&mut t, P1, &["Shock", "Forest"]);
            treasure(&mut t, P0);
            plays_with(&mut t, n, &["Wastes"; 4]);
            kept(&t, P1, &theirs);
        }),
        // "Target player discards two cards. / Morbid — If a creature died this turn,
        // instead that player reveals their hand, you choose two cards from it, then that
        // player discards those cards."
        ("Gruesome Discovery", |t, n| {
            cr!("700.4", "701.20a");
            // A creature that died the turn before, or an artifact that went to the
            // graveyard this turn, doesn't count.
            let not: Setup = |t| {
                let bear = t.battlefield(P1, "Grizzly Bears");
                kill(t, bear);
                next_own_turn(t);
                for p in [P0, P1] {
                    for c in hand_ids(t, p) {
                        gone(t, c);
                    }
                }
                let stone = t.battlefield(P1, "Mind Stone");
                kill(t, stone);
            };
            drops(t, n, &[], &ANYONE, 2, not);
            for size in [4, 1] {
                let mut t = TestGame::new(2);
                let bear = t.battlefield(P1, "Grizzly Bears");
                kill(&mut t, bear);
                let theirs = in_hand(&mut t, P1, &["Forest", "Shock", "Opt", "Pacifism"][..size]);
                let go = if size == 4 { [0, 2].to_vec() } else { vec![0] };
                let go: Vec<_> = go.iter().map(|i| theirs[*i]).collect();
                t.answer_choose(P0, &ents(&go));
                plays(&mut t, n, &[], &[pl(P1)]);
                showed(&t, P1, &theirs);
                not_asked(&t, P1);
                if size == 4 {
                    chose_from(&t, P0, &theirs, (2, 2));
                }
                discarded(&t, P1, &go, Some(P0));
            }
        }),
        // "Target player discards two cards. If you cast this spell during your main phase,
        // that player discards four cards instead."
        ("Haunting Hymn", |t, n| {
            cr!("505.1");
            let when = [
                (P0, Step::PrecombatMain, 4),
                (P0, Step::PostcombatMain, 4),
                (P1, Step::PrecombatMain, 2),
                (P0, Step::Upkeep, 2),
                (P0, Step::DeclareAttackers, 2),
            ];
            drops(t, n, &[], &ANYONE, 4, nothing);
            drops(&mut TestGame::new(2), n, &[], &ANYONE, 2, |t| {
                t.set_step(P0, Step::Upkeep)
            });
            for (p, step, k) in when {
                let mut t = TestGame::new(2);
                t.set_step(p, step);
                in_hand(
                    &mut t,
                    P1,
                    &["Shock", "Forest", "Opt", "Pacifism", "Mind Stone"],
                );
                plays(&mut t, n, &[], &[pl(P1)]);
                assert_eq!(t.hand_size(P1), 5 - k, "{p:?}'s {step:?}");
                showed(&t, P1, &[]);
            }
        }),
        // "Target player discards two cards. You gain 3 life for each land card discarded
        // this way."
        ("Gerrard's Verdict", |t, n| {
            cr!("119.3");
            drops(t, n, &[], &ANYONE, 2, nothing);
            // (The cards P1 discards; the life P0 gains.) Dryad Arbor is a land card.
            let hands: [(&[&str], i32); 5] = [
                (&["Forest", "Dryad Arbor"], 6),
                (&["Forest", "Shock"], 3),
                (&["Shock", "Grizzly Bears"], 0),
                (&["Forest"], 3),
                (&[], 0),
            ];
            for (go, life) in hands {
                let mut t = TestGame::new(2);
                t.graveyard(P1, "Forest");
                let go = in_hand(&mut t, P1, go);
                if go.len() == 2 {
                    in_hand(&mut t, P1, &["Forest", "Shock"]);
                }
                t.answer_choose(P1, &ents(&go));
                plays(&mut t, n, &[], &[pl(P1)]);
                discarded(&t, P1, &go, Some(P0));
                assert_eq!((t.life(P0), t.life(P1)), (20 + life, 20));
            }
        }),
        // "Target player discards X cards, where X is one plus the number of cards named
        // Mind Burst in all graveyards."
        ("Mind Burst", |t, n| {
            cr!("201.2a");
            // The spell itself isn't in a graveyard yet.
            drops(t, n, &[], &ANYONE, 1, |t| {
                t.graveyard(P0, "Mind Stone");
                t.graveyard(P1, "Mind Rot");
                t.exile(P0, "Mind Burst");
                t.hand(P1, "Mind Burst");
                let c = hand_ids(t, P1)[0];
                gone(t, c);
            });
            drops(&mut TestGame::new(2), n, &[], &ANYONE, 3, |t| {
                t.graveyard(P0, "Mind Burst");
                t.graveyard(P1, "Mind Burst");
            });
        }),
        // "Converge — Target player discards X cards, where X is the number of colors of
        // mana spent to cast this spell."
        ("Arcane Omens", |t, n| {
            cr!("105.1", "707.10");
            // One Swamp and four Wastes.
            ruling!("Arcane Omens", "Colorless is not a color.");
            drops(t, n, &[], &ANYONE, 1, nothing);
            for (lands, k) in [
                (["Swamp", "Island", "Forest", "Wastes", "Wastes"], 3),
                (["Swamp", "Swamp", "Island", "Island", "Island"], 2),
                (["Swamp", "Island", "Forest", "Mountain", "Plains"], 5),
            ] {
                let mut t = TestGame::new(2);
                in_hand(&mut t, P1, &["Shock"; 6]);
                plays_with(&mut t, n, &lands);
                discarded_n(&t, P1, k);
            }
            // Cast without paying its mana cost: no color, no card.
            ruling!(
                "Arcane Omens",
                "then the number of colors spent to cast it will be zero"
            );
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Omniscience");
            let theirs = in_hand(&mut t, P1, &["Shock", "Forest"]);
            let c = t.hand(P0, n);
            let free = methods(&mut t, P0, c);
            assert_eq!(free.len(), 1, "only for free");
            t.cast(P0, c).method(free[0].clone()).target(pl(P1)).go();
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            kept(&t, P1, &theirs);
            // A copy: no mana was spent to cast it.
            ruling!(
                "Arcane Omens",
                "no mana was spent to cast the copy, so the number of colors of mana spent to cast the spell will be zero"
            );
            let mut t = TestGame::new(2);
            in_hand(&mut t, P1, &["Shock"; 6]);
            t.lands(P0, "Swamp", 1);
            t.lands(P0, "Island", 4);
            let c = t.hand(P0, n);
            let s = t.cast(P0, c).target(pl(P1)).go();
            assert!(t.g.permanents().all(|o| o.tapped), "every land pays for it");
            let r = pay(&mut t, P0, "Reverberate");
            t.cast(P0, r).target(obj(s)).go();
            t.resolve();
            assert_eq!(t.stack_len(), 2, "the copy and the spell");
            t.resolve();
            discarded_n(&t, P1, 0);
            t.resolve();
            discarded_n(&t, P1, 2);
        }),
        // "Target player loses 1 life, discards a card, then sacrifices a permanent of their
        // choice."
        ("Undercity Plague", |t, n| {
            cr!("119.3", "701.21a");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P1, "Forest");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = in_hand(t, P1, &["Shock", "Opt", "Forest"]);
            let mine = in_hand(t, P0, &["Shock"]);
            t.answer_choose(P1, &[obj(theirs[1])]);
            t.answer_choose(P1, &[obj(land)]);
            plays(t, n, &[], &[pl(P1)]);
            legal(t, &ANYONE);
            assert_eq!((t.life(P0), t.life(P1)), (20, 19));
            let asked = choices(t, P1);
            assert_eq!(asked.len(), 2, "a card, then a permanent");
            same(&asked[0].0, &ents(&theirs), "a card in their hand");
            same(
                &asked[1].0,
                &ents(&[bear, land]),
                "a permanent they control",
            );
            assert_eq!((asked[0].1, asked[0].2), (1, 1));
            assert_eq!((asked[1].1, asked[1].2), (1, 1));
            not_asked(t, P0);
            discarded(t, P1, &theirs[1..2], Some(P0));
            assert_eq!(t.zone(land), Zone::Graveyard(P1));
            assert!(t.on_battlefield(bear) && t.on_battlefield(stone));
            kept(t, P0, &mine);
            // An empty hand: the rest happens. No permanent either: the life is lost.
            let mut t = TestGame::new(2);
            let bear = t.battlefield(P1, "Grizzly Bears");
            plays(&mut t, n, &[], &[pl(P1)]);
            assert_eq!(t.life(P1), 19);
            assert_eq!(t.zone(bear), Zone::Graveyard(P1));
            plays(&mut t, n, &[], &[pl(P1)]);
            assert_eq!(t.life(P1), 18);
        }),
    ]);
}

/// The ways `p` could cast `card` now.
fn methods(t: &mut TestGame, p: PlayerId, card: ObjectId) -> Vec<CastMethod> {
    actions(t, p)
        .into_iter()
        .filter_map(|a| match a {
            decision::Action::Cast { card: c, method } if c == card => Some(method),
            _ => None,
        })
        .collect()
}

/// P0 casts `name` after `setup` at P1, who has a hand of four cards, in ten games with
/// different random numbers: P1 discards `n` cards each time, unrevealed, the last `chosen`
/// of them of their choice and the others at random (nobody chooses them, and they aren't
/// the same ones in every game).
fn at_random(name: &str, n: usize, chosen: usize, setup: Setup) {
    let mut seen: BTreeSet<Vec<String>> = BTreeSet::new();
    for seed in 1..=10 {
        let config = GameConfig {
            seed,
            ..GameConfig::default()
        };
        let mut t = TestGame::with_config(2, config);
        setup(&mut t);
        let theirs = in_hand(&mut t, P1, &["Shock", "Forest", "Opt", "Pacifism"]);
        let mine = in_hand(&mut t, P0, &["Shock", "Forest"]);
        plays(&mut t, name, &[], &[pl(P1)]);
        legal(&t, &OPPONENT);
        not_asked(&t, P0);
        assert_eq!(choices(&t, P1).len(), chosen, "P1's choices");
        discarded_n(&t, P1, n);
        showed(&t, P1, &[]);
        kept(&t, P0, &mine);
        // The random discard comes first: a card chosen isn't part of it.
        let first = &discards(&t, P1)[..n - chosen];
        let mut names: Vec<String> = first
            .iter()
            .map(|(c, _)| t.obj_now(*c).chars.name.to_string())
            .collect();
        names.sort();
        seen.insert(names);
        assert_eq!(
            theirs
                .iter()
                .filter(|c| t.zone(**c) == Zone::Hand(P1))
                .count(),
            4 - n
        );
    }
    assert!(seen.len() > 1, "always {seen:?}: not at random");
}

#[test]
fn discards_at_random_or_every_card_of_a_kind() {
    cr!("701.9a", "701.9b", "608.2c", "115.1");
    cases(&[
        // "Target opponent discards a card at random. / Delirium — If there are four or more
        // card types among cards in your graveyard, that player discards two cards at random
        // instead."
        ("Whispers of Emrakul", |t, n| {
            cr!("205.2a", "207.2c");
            // Artifact, creature and land: three types (P1's instant doesn't count).
            at_random(n, 1, 0, |t| {
                t.graveyard(P0, "Ornithopter");
                t.graveyard(P0, "Forest");
                t.graveyard(P0, "Grizzly Bears");
                t.graveyard(P1, "Shock");
            });
            at_random(n, 2, 0, |t| {
                t.graveyard(P0, "Ornithopter");
                t.graveyard(P0, "Forest");
                t.graveyard(P0, "Shock");
            });
            // With fewer cards, all of them.
            for c in ["Ornithopter", "Forest", "Shock"] {
                t.graveyard(P0, c);
            }
            let theirs = in_hand(t, P1, &["Opt"]);
            plays(t, n, &[], &[pl(P1)]);
            discarded(t, P1, &theirs, Some(P0));
            plays(t, n, &[], &[pl(P1)]);
            discarded_n(t, P1, 1);
        }),
        // "Target opponent discards a card at random, then discards a card."
        ("Stupor", |t, n| {
            at_random(n, 2, 1, nothing);
            let theirs = in_hand(t, P1, &["Shock", "Forest", "Opt"]);
            plays(t, n, &[], &[pl(P1)]);
            let gone = discards(t, P1);
            assert_eq!(gone.len(), 2);
            let first = t.g.current(gone[0].0);
            let left: Vec<_> = theirs
                .iter()
                .copied()
                .filter(|c| t.g.current(*c) != first)
                .collect();
            chose_from(t, P1, &left, (1, 1)); // From what the random discard left.
            for size in [1, 0] {
                let mut t = TestGame::new(2);
                let theirs = in_hand(&mut t, P1, &["Shock"][..size]);
                plays(&mut t, n, &[], &[pl(P1)]);
                discarded(&t, P1, &theirs, Some(P0));
            }
        }),
        // "Target player reveals their hand and discards all nonland cards."
        ("Amnesia", |t, n| {
            cr!("701.20a");
            ruling!(
                "Amnesia",
                "you must reveal your entire hand to the other players"
            );
            all_of(
                t,
                n,
                &["Shock", "Grizzly Bears", "Mind Stone"],
                &["Forest", "Dryad Arbor"],
            );
        }),
        // "Target player reveals their hand and discards all Trap cards."
        ("Trapfinder's Trick", |t, n| {
            cr!("701.20a", "205.3k");
            all_of(
                t,
                n,
                &["Mindbreak Trap", "Archive Trap"],
                &[
                    "Trap Essence",
                    "Trap Digger",
                    "Forest",
                    "Nameless Inversion",
                ],
            );
        }),
    ]);
}

/// "Target player reveals their hand and discards all [`go`-like] cards.": the cards named
/// `go` are discarded and the ones named `stay` aren't, the whole hand revealed, whether P0
/// targets P1 or P0.
fn all_of(t: &mut TestGame, name: &str, go: &[&str], stay: &[&str]) {
    for p in [P1, P0] {
        let q = if p == P1 { P0 } else { P1 };
        if p == P0 {
            *t = TestGame::new(2);
        }
        let stay = in_hand(t, p, stay);
        let go_ = in_hand(t, p, go);
        let other = in_hand(t, q, go);
        plays(t, name, &[], &[pl(p)]);
        legal(t, &ANYONE);
        showed(t, p, &[&stay[..], &go_[..]].concat());
        showed(t, q, &[]);
        not_asked(t, P0);
        not_asked(t, P1);
        discarded(t, p, &go_, Some(P0));
        binned(t, p, &go_);
        kept(t, p, &stay);
        kept(t, q, &other);
    }
}

#[test]
fn discards_as_you_choose() {
    cr!("701.9a", "701.9b", "608.2c", "608.2d");
    cases(&[
        // "Discard any number of cards. Creatures you control get +0/+1 until end of turn
        // for each card discarded this way."
        ("Sacred Rites", |t, n| {
            cr!("611.2c", "514.2");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let mine = in_hand(t, P0, &["Shock", "Forest", "Opt"]);
            t.answer_choose(P0, &ents(&mine[1..]));
            plays(t, n, &[], &[]);
            chose_from(t, P0, &mine, (0, 3));
            discarded(t, P0, &mine[1..], Some(P0));
            kept(t, P0, &mine[..1]);
            assert_eq!((pt(t, a), pt(t, b)), ((2, 4), (3, 5)));
            assert_eq!(pt(t, theirs), (2, 2), "creatures you control");
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pt(t, late), (2, 2), "it came later");
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, b)), ((2, 2), (3, 3)));
            // None.
            t.answer_choose(P0, &[]);
            plays(t, n, &[], &[]);
            chose_from(t, P0, &mine[..1], (0, 1));
            kept(t, P0, &mine[..1]);
            assert_eq!(pt(t, a), (2, 2));
        }),
        // "As an additional cost to cast this spell, discard X cards. / Look at target
        // opponent's hand and choose X cards from it. That player discards those cards."
        ("Abandon Hope", |t, n| {
            cr!("107.3a", "118.8", "601.2b", "601.2h");
            let mine = in_hand(t, P0, &["Shock", "Forest", "Opt"]);
            let theirs = in_hand(t, P1, &["Shock", "Forest", "Opt", "Pacifism"]);
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 9);
            t.answer_choose(P0, &ents(&mine[1..]));
            t.answer_choose(P0, &[obj(theirs[1]), obj(theirs[3])]);
            t.cast(P0, c).x(2).target(pl(P1)).go();
            assert_eq!(x_bounds(t), (0, 3), "three cards could be discarded");
            legal(t, &OPPONENT);
            chose_from(t, P0, &mine, (2, 2));
            discarded(t, P0, &mine[1..], None);
            kept(t, P0, &mine[..1]);
            assert_eq!(untapped(t, P0, "Wastes"), 10 - 3, "{{1}} and {{X}}, X 2");
            discarded_n(t, P1, 0);
            t.resolve_all();
            chose_from(t, P0, &theirs, (2, 2));
            not_asked(t, P1);
            showed(t, P1, &[]); // P0 looks: the hand isn't revealed.
            discarded(t, P1, &[theirs[1], theirs[3]], Some(P0));
            kept(t, P0, &mine[..1]);
            // X is 2 and one card in the opponent's hand; and X is 0.
            let mut t = TestGame::new(2);
            let mine = in_hand(&mut t, P0, &["Shock", "Forest"]);
            let theirs = in_hand(&mut t, P1, &["Shock"]);
            let c = pay(&mut t, P0, n);
            t.lands(P0, "Wastes", 2);
            t.cast(P0, c).x(2).target(pl(P1)).go();
            t.resolve_all();
            discarded(&t, P0, &mine, None);
            discarded(&t, P1, &theirs, Some(P0));
            let mut t = TestGame::new(2);
            let theirs = in_hand(&mut t, P1, &["Shock"]);
            let c = pay(&mut t, P0, n);
            t.lands(P0, "Wastes", 9);
            t.cast(P0, c).target(pl(P1)).go();
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            kept(&t, P1, &theirs);
        }),
    ]);
}

/// The least and greatest X P0 was last offered (none asked: only 0).
fn x_bounds(t: &TestGame) -> (i64, i64) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseX { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("X is announced")
}

/// The choice of the card another player will discard says what it's for.
#[test]
fn bug_prompt_of_the_card_to_be_discarded() {
    cr!("701.9b");
    // "Target opponent reveals their hand. You choose a creature card from it. That player
    // discards that card."
    let mut t = TestGame::new(2);
    let theirs = in_hand(&mut t, P1, &["Grizzly Bears", "Hill Giant"]);
    plays(&mut t, "Ostracize", &[], &[pl(P1)]);
    let prompt = t
        .asked()
        .into_iter()
        .find_map(|(p, d)| match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if p == P0 && candidates.len() == theirs.len() => Some(prompt),
            _ => None,
        })
        .expect("P0 chooses");
    assert_ne!(prompt, "Choose", "it says what is chosen, or why");
}
