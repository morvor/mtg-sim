//! Structure-coverage tests (item `verified-gap-5`): spells that have a player reveal their
//! hand for the caster to choose the card discarded ("You choose a [...] card from it"), and
//! modal spells with a discard mode, each alone keeping a round-trip card from being
//! verified. Each case checks who may be targeted, that the hand is revealed (or isn't), who
//! chooses and among exactly which cards (with a card failing each word of the filter), what
//! is discarded, a hand with no such card, an empty hand, and every other mode.

use super::vg5_discard_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

const ANYONE: [Entity; 2] = [Entity::Player(P0), Entity::Player(P1)];
const OPPONENT: [Entity; 1] = [Entity::Player(P1)];

#[test]
fn you_choose_from_a_revealed_hand() {
    cr!("701.9a", "701.9b", "701.20a", "701.20b", "608.2d", "115.1");
    cases(&[
        // "Choose a color. Target player reveals their hand and you choose a card of that
        // color from it. That player discards that card."
        ("Addle", |t, n| {
            cr!("105.4");
            let red: Setup = |t| option(t, P0, 3);
            picks(
                t,
                n,
                &[],
                &ANYONE,
                &["Shock", "Lightning Helix"],
                &["Grizzly Bears", "Mind Stone", "Mountain"],
                red,
            );
            assert_eq!(last_options(t), ["white", "blue", "black", "red", "green"]);
        }),
        // "Target opponent reveals their hand. You choose a card from it with mana value 3
        // or greater. That player discards that card."
        ("Pelakka Predation // Pelakka Caverns", |t, _| {
            cr!("202.3", "712.6a");
            ruling!(
                "Pelakka Predation // Pelakka Caverns",
                "has {X} in its mana cost, X is considered to be 0"
            );
            ruling!(
                "Pelakka Predation // Pelakka Caverns",
                "In all other zones, consider only the front face."
            );
            // Earthquake is {X}{R}; Valki, God of Lies is {1}{B}, its back face {5}{B}{R}.
            picks(
                t,
                "Pelakka Predation",
                &[],
                &OPPONENT,
                &["Hill Giant", "Gray Ogre"],
                &[
                    "Grizzly Bears",
                    "Forest",
                    "Earthquake",
                    "Valki, God of Lies",
                ],
                nothing,
            );
        }),
        // "Target opponent reveals their hand. You choose a creature card from it. That
        // player discards that card."
        ("Ostracize", |t, n| {
            picks(
                t,
                n,
                &[],
                &OPPONENT,
                &["Grizzly Bears", "Dryad Arbor", "Ornithopter"],
                &["Mind Stone", "Tarfire", "Forest", "Jace Beleren"],
                nothing,
            );
        }),
        // "Target opponent reveals their hand. You choose a creature or planeswalker card
        // from it. That player discards that card."
        ("Despise", |t, n| {
            picks(
                t,
                n,
                &[],
                &OPPONENT,
                &["Grizzly Bears", "Jace Beleren"],
                &["Mind Stone", "Shock", "Forest", "Pacifism"],
                nothing,
            );
        }),
        // "Target opponent reveals their hand. You choose a nonland permanent card from it.
        // That player discards that card. / Empower Jace 1."
        ("Solve for Disappointment", |t, n| {
            picks(
                t,
                n,
                &[],
                &OPPONENT,
                &["Pacifism", "Mind Stone", "Jace Beleren", "Grizzly Bears"],
                &["Shock", "Kodama's Reach", "Forest", "Dryad Arbor"],
                nothing,
            );
            let jace = tokens(t, P0, "Jace");
            assert_eq!(jace.len(), 1, "a Jace token");
            assert!(is_a(t, jace[0], CardType::Planeswalker));
            let colors: Vec<_> = t.obj_now(jace[0]).chars.colors.iter().collect();
            assert_eq!(colors, [Color::Blue]);
            assert_eq!(t.counters(jace[0], "loyalty"), 1);
            // A Jace token is there now: it gets the counter.
            plays(t, n, &[], &[pl(P1)]);
            assert_eq!(tokens(t, P0, "Jace"), jace, "no other token");
            assert_eq!(t.counters(jace[0], "loyalty"), 2);
            // "[-1]: Surveil 1"
            uses(t, P0, jace[0], "surveil 1", &[]);
            t.resolve_all();
            assert_eq!(surveils(t), [1]);
            assert_eq!(t.counters(jace[0], "loyalty"), 1);
            // "[-3]: Draw a card": not with one counter, in a later turn either.
            assert!(has_ability(t, jace[0], "draw a card"));
            next_own_turn(t);
            refused(t, P0, jace[0], "draw a card", &[]);
            t.g.add_counters(obj(jace[0]), "loyalty", 2, None);
            let hand = t.hand_size(P0);
            uses(t, P0, jace[0], "draw a card", &[]);
            assert_eq!(t.counters(jace[0], "loyalty"), 0, "three counters removed");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + 1);
            assert!(!t.on_battlefield(jace[0]));
        }),
        // "Target opponent reveals their hand. You choose a nonlegendary, nonland card from
        // it. That player discards that card."
        ("Lay Bare the Heart", |t, n| {
            picks(
                t,
                n,
                &[],
                &OPPONENT,
                &["Shock", "Grizzly Bears"],
                &["Isamaru, Hound of Konda", "Mox Amber", "Forest"],
                nothing,
            );
        }),
        // "Target opponent reveals their hand. You choose an artifact card from it. That
        // player discards that card."
        ("Shattered Dreams", |t, n| {
            picks(
                t,
                n,
                &[],
                &OPPONENT,
                &["Mind Stone", "Seat of the Synod", "Ornithopter"],
                &["Grizzly Bears", "Pacifism", "Forest", "Shock"],
                nothing,
            );
        }),
        // "Target player reveals their hand. You choose a card from it. That player discards
        // that card."
        ("Nightmare Void", |t, n| {
            ruling!(
                "Nightmare Void",
                "you must reveal your entire hand to the other players"
            );
            picks(
                t,
                n,
                &[],
                &ANYONE,
                &["Shock", "Grizzly Bears", "Forest"],
                &[],
                nothing,
            );
        }),
        // "Target player reveals their hand. You choose a Spirit or Arcane card from it.
        // That player discards that card."
        ("Psychic Spear", |t, n| {
            cr!("205.3m", "205.3k");
            ruling!(
                "Psychic Spear",
                "you must reveal your entire hand to the other players"
            );
            // Nameless Inversion has changeling: it's a Spirit card.
            picks(
                t,
                n,
                &[],
                &ANYONE,
                &["Nameless Inversion", "Glacial Ray", "Kami of Ancient Law"],
                &["Shock", "Grizzly Bears", "Forest"],
                nothing,
            );
        }),
        // "Target player reveals their hand. You choose an artifact or creature card from
        // it. That player discards that card."
        ("Divest", |t, n| {
            picks(
                t,
                n,
                &[],
                &ANYONE,
                &["Mind Stone", "Grizzly Bears"],
                &["Shock", "Forest", "Pacifism", "Jace Beleren"],
                nothing,
            );
        }),
        // "Target opponent reveals their hand. You may choose a creature or battle card from
        // it. If you do, that player discards that card. If you don't, incubate 3."
        ("Traumatic Revelation", |t, n| {
            cr!("701.53a", "111.10i", "118.12");
            let hand = [
                "Shock",
                "Mind Stone",
                "Forest",
                "Grizzly Bears",
                "Invasion of Ixalan",
            ];
            let theirs = in_hand(t, P1, &hand);
            let mine = t.hand(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(theirs[4])]);
            plays(t, n, &[], &[pl(P1)]);
            legal(t, &OPPONENT);
            showed(t, P1, &theirs);
            chose_from(t, P0, &theirs[3..], (0, 1));
            not_asked(t, P1);
            binned(t, P1, &theirs[4..]);
            kept(t, P1, &theirs[..4]);
            kept(t, P0, &[mine]);
            assert_eq!(all_tokens(t, P0), vec![], "you did: no incubate");
            // Declined, and with no such card in the hand.
            for k in [5, 3] {
                let mut t = TestGame::new(2);
                let theirs = in_hand(&mut t, P1, &hand[..k]);
                t.answer_choose(P0, &[]);
                plays(&mut t, n, &[], &[pl(P1)]);
                showed(&t, P1, &theirs);
                kept(&t, P1, &theirs);
                if k == 5 {
                    chose_from(&t, P0, &theirs[3..], (0, 1));
                } else {
                    not_asked(&t, P0);
                }
                t.clear_answers();
                let inc = all_tokens(&t, P0);
                assert_eq!(inc.len(), 1, "an Incubator token");
                assert!(t.obj_now(inc[0]).chars.has_subtype("Incubator"));
                assert!(is_a(&mut t, inc[0], CardType::Artifact));
                assert!(!is_a(&mut t, inc[0], CardType::Creature));
                assert_eq!(t.counters(inc[0], "+1/+1"), 3);
                t.lands(P0, "Wastes", 2);
                uses(&mut t, P0, inc[0], "transform", &[]);
                t.resolve_all();
                assert!(is_a(&mut t, inc[0], CardType::Creature));
                assert!(is_a(&mut t, inc[0], CardType::Artifact));
                assert!(t.obj_now(inc[0]).chars.has_subtype("Phyrexian"));
                assert_eq!(pt(&mut t, inc[0]), (3, 3), "a 0/0 with three counters");
            }
        }),
        // "Target opponent discards a card. If mana from a Treasure was spent to cast this
        // spell, instead that player reveals their hand, you choose a nonland card from it,
        // then that player discards that card."
        ("Devour Intellect", |t, n| {
            cr!("608.2c");
            // Paid with a Swamp; the Treasure P0 has isn't used.
            let idle: Setup = |t| {
                let tr = treasure(t, P0);
                t.g.objects[tr.0 as usize].tapped = true;
            };
            drops(t, n, &[], &OPPONENT, 1, idle);
            assert_eq!(tokens(t, P0, "Treasure").len(), 1);
            // Paid with a Treasure.
            let mut t = TestGame::new(2);
            let tr = treasure(&mut t, P0);
            let c = t.hand(P0, n);
            let theirs = in_hand(&mut t, P1, &["Forest", "Shock", "Grizzly Bears"]);
            t.answer_choose(P0, &[obj(theirs[2])]);
            t.cast(P0, c).target(pl(P1)).go();
            legal(&t, &OPPONENT);
            assert!(!t.on_battlefield(tr), "the Treasure paid for it");
            t.resolve_all();
            showed(&t, P1, &theirs);
            chose_from(&t, P0, &theirs[1..], (1, 1));
            not_asked(&t, P1);
            discarded_n(&t, P1, 1);
            binned(&t, P1, &theirs[2..]);
            // Only a land in hand: revealed, and nothing is discarded.
            let mut t = TestGame::new(2);
            treasure(&mut t, P0);
            let c = t.hand(P0, n);
            let theirs = in_hand(&mut t, P1, &["Forest"]);
            t.cast(P0, c).target(pl(P1)).go();
            t.resolve_all();
            showed(&t, P1, &theirs);
            kept(&t, P1, &theirs);
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::B), 0);
        }),
    ]);
}

/// Asserts that the last mode choice was of exactly one mode, all of `all` available.
fn one_of(t: &TestGame, all: &[usize]) {
    assert_eq!(modes_offered(t), (all.to_vec(), 1, 1), "choose one");
}

/// Mode `mode` of `name`: "Target creature gets +`dp`/+`dt` until end of turn.", with
/// players and a noncreature permanent no targets; ends at the end of the turn.
fn pumps(t: &mut TestGame, name: &str, mode: usize, (dp, dt): (i32, i32)) {
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P1, "Hill Giant");
    t.battlefield(P1, "Mind Stone");
    plays(t, name, &[mode], &[obj(b)]);
    legal(t, &ents(&[a, b]));
    assert_eq!(pt(t, b), (3 + dp, 3 + dt));
    assert_eq!(pt(t, a), (3, 3), "only the target");
    after_turn(t);
    assert_eq!(pt(t, b), (3, 3), "until end of turn");
}

#[test]
fn modal_discards() {
    cr!("700.2a", "601.2c", "701.9b", "701.20a", "115.1", "514.2");
    cases(&[
        // "Choose one — / • All creatures get -1/-1 until end of turn. / • Target player
        // reveals their hand. You choose an artifact or creature card from it. That player
        // discards that card."
        ("Poison the Waters", |t, n| {
            picks(
                t,
                n,
                &[1],
                &ANYONE,
                &["Mind Stone", "Grizzly Bears"],
                &["Shock", "Forest", "Pacifism"],
                nothing,
            );
            one_of(t, &[0, 1]);
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let small = t.battlefield(P1, "Metallic Sliver");
            let train = t.battlefield(P1, "Aradara Express");
            plays(&mut t, n, &[0], &[]);
            assert_eq!((pt(&mut t, a), pt(&mut t, b)), ((1, 1), (2, 2)));
            crewed_later(&mut t, train);
            assert_eq!(t.zone(small), Zone::Graveyard(P1), "0 toughness");
            let late = t.battlefield(P1, "Hill Giant");
            assert_eq!(pt(&mut t, late), (3, 3), "it came later");
            after_turn(&mut t);
            assert_eq!((pt(&mut t, a), pt(&mut t, b)), ((2, 2), (3, 3)));
        }),
        // "Choose one — / • Target creature gains islandwalk until end of turn. / • Target
        // creature gets +2/-1 until end of turn. / • Target player discards a card."
        ("Piracy Charm", |t, n| {
            cr!("702.14c");
            t.battlefield(P0, "Hill Giant");
            drops(t, n, &[2], &ANYONE, 1, nothing);
            one_of(t, &[0, 1, 2]);
            pumps(&mut TestGame::new(2), n, 1, (2, -1));
            // Islandwalk: unblockable while the defending player controls an Island.
            for island in [true, false] {
                let mut t = TestGame::new(2);
                let a = t.battlefield(P0, "Grizzly Bears");
                let w = t.battlefield(P1, "Wall of Stone");
                t.battlefield(P1, if island { "Island" } else { "Forest" });
                t.battlefield(P0, "Island");
                t.battlefield(P0, "Mind Stone");
                plays(&mut t, n, &[0], &[obj(a)]);
                legal(&t, &ents(&[a, w]));
                assert!(kw(&mut t, a, K::Landwalk), "islandwalk");
                assert!(!kw(&mut t, w, K::Landwalk));
                t.attack(&[(a, pl(P1))], &[(w, a)]);
                assert_eq!(t.life(P1), if island { 18 } else { 20 });
                after_turn(&mut t);
                assert!(!kw(&mut t, a, K::Landwalk), "until end of turn");
            }
        }),
        // "Choose one — / • Target opponent discards two cards. / • Creatures your opponents
        // control get -1/-1 until end of turn."
        ("Seeker's Folly", |t, n| {
            drops(t, n, &[0], &OPPONENT, 2, nothing);
            one_of(t, &[0, 1]);
            let mut t = TestGame::new(3);
            let mine = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P2, "Hill Giant");
            let train = t.battlefield(P1, "Aradara Express");
            plays(&mut t, n, &[1], &[]);
            assert_eq!((pt(&mut t, b), pt(&mut t, c)), ((2, 2), (2, 2)));
            crewed_later(&mut t, train);
            assert_eq!(pt(&mut t, mine), (3, 3), "your opponents control");
            after_turn(&mut t);
            assert_eq!((pt(&mut t, b), pt(&mut t, c)), ((3, 3), (3, 3)));
            // One target opponent of two.
            let mut t = TestGame::new(3);
            in_hand(&mut t, P1, &["Shock", "Forest"]);
            let other = in_hand(&mut t, P2, &["Shock", "Forest"]);
            plays(&mut t, n, &[0], &[pl(P1)]);
            legal(&t, &[pl(P1), pl(P2)]);
            assert_eq!(t.hand_size(P1), 0);
            kept(&t, P2, &other);
        }),
        // "Choose one — / • Target opponent discards two cards. / • Target opponent reveals
        // their hand. You choose a nonland card from it. That player discards that card."
        ("Cerebral Confiscation", |t, n| {
            drops(t, n, &[0], &OPPONENT, 2, nothing);
            one_of(t, &[0, 1]);
            picks(
                &mut TestGame::new(2),
                n,
                &[1],
                &OPPONENT,
                &["Shock", "Mind Stone", "Grizzly Bears"],
                &["Forest", "Dryad Arbor"],
                nothing,
            );
        }),
        // "Choose one — / • Target opponent reveals their hand. You choose a nonland
        // permanent card from it. That player discards that card. / • Target creature gets
        // -2/-2 until end of turn."
        ("Auntie's Sentence", |t, n| {
            picks(
                t,
                n,
                &[0],
                &OPPONENT,
                &["Pacifism", "Mind Stone", "Jace Beleren", "Grizzly Bears"],
                &["Shock", "Kodama's Reach", "Forest", "Dryad Arbor"],
                nothing,
            );
            one_of(t, &[0]); // No creature to target for the other mode.
            let mut t = TestGame::new(2);
            pumps(&mut t, n, 1, (-2, -2));
            one_of(&t, &[0, 1]);
        }),
        // "Choose one — / • Target player discards two cards. / • Target player reveals
        // their hand. You choose a card from it. That player discards that card."
        ("Splitting Headache", |t, n| {
            drops(t, n, &[0], &ANYONE, 2, nothing);
            one_of(t, &[0, 1]);
            picks(
                &mut TestGame::new(2),
                n,
                &[1],
                &ANYONE,
                &["Shock", "Grizzly Bears", "Forest"],
                &[],
                nothing,
            );
        }),
        // "Delirium — Choose one. If there are four or more card types among cards in your
        // graveyard, choose one or more instead. / • Creatures your opponents control get
        // -1/-1 until end of turn. / • Each opponent discards two cards. / • Each opponent
        // loses 3 life and you gain 3 life."
        ("Let's Play a Game", |t, n| {
            cr!("700.2", "205.2a", "101.4");
            *t = TestGame::new(3);
            t.graveyard(P0, "Ornithopter");
            t.graveyard(P0, "Forest");
            t.graveyard(P1, "Shock");
            let mine = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P2, "Hill Giant");
            let train = t.battlefield(P1, "Aradara Express");
            let h0 = in_hand(t, P0, &["Shock", "Forest", "Opt"]);
            let h1 = in_hand(t, P1, &["Shock", "Forest", "Opt"]);
            let h2 = in_hand(t, P2, &["Shock", "Forest", "Opt"]);
            // Three card types: choose one.
            t.answer_choose(P1, &ents(&h1[1..]));
            t.answer_choose(P2, &ents(&h2[..2]));
            plays(t, n, &[1], &[]);
            one_of(t, &[0, 1, 2]);
            chose_from(t, P1, &h1, (2, 2));
            chose_from(t, P2, &h2, (2, 2));
            not_asked(t, P0);
            binned(t, P1, &h1[1..]);
            binned(t, P2, &h2[..2]);
            kept(t, P0, &h0);
            assert_eq!((pt(t, b), t.life(P1)), ((3, 3), 20), "one mode");
            // The first copy, a sorcery card, now makes four.
            in_hand(t, P1, &["Shock", "Forest"]);
            plays(t, n, &[0, 1, 2], &[]);
            assert_eq!(modes_offered(t), (vec![0, 1, 2], 1, 3), "one or more");
            assert_eq!((pt(t, b), pt(t, c)), ((2, 2), (2, 2)));
            assert_eq!(pt(t, mine), (3, 3));
            crewed_later(t, train);
            assert_eq!((t.hand_size(P1), t.hand_size(P2)), (1, 0));
            kept(t, P0, &h0);
            let lives = [t.life(P0), t.life(P1), t.life(P2)];
            assert_eq!(lives, [23, 17, 17], "you gain 3 once");
            after_turn(t);
            assert_eq!((pt(t, b), pt(t, c)), ((3, 3), (3, 3)));
            // With four types, one or two may still be chosen.
            t.advance_to(P0, turn::Step::PrecombatMain);
            plays(t, n, &[0], &[]);
            assert_eq!((pt(t, b), t.life(P1)), ((2, 2), 17));
        }),
    ]);
}
