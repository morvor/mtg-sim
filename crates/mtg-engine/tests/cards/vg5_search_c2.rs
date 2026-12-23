//! Structure-coverage tests (item `verified-gap-5`): sorceries and instants that search a
//! library for a card with a stated quality (a color, type, subtype, supertype, name or mana
//! value), for any card (CR 701.23d), for "any number" or "up to X" cards, or for cards
//! "with different names", into a hand, onto the battlefield, into a graveyard, into exile
//! or on top of the library. Each alone kept a round-trip card from being verified. The
//! helpers are `vg5_search_c`'s: every case checks exactly which cards of a library of near
//! misses were offered.

use super::vg5_common::*;
use super::vg5_search_c::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

#[test]
fn vg5_tutors_into_the_hand() {
    cr!("701.23a", "701.23b", "701.20a", "701.24a");
    cases(&[
        // "Undergrowth — Search your library for a black card with mana value less than or
        // equal to the number of creature cards in your graveyard, reveal it, put it into
        // your hand, then shuffle."
        ("Mausoleum Secrets", |t, n| {
            ruling!(
                "Mausoleum Secrets",
                "A land card that produces black mana, even a Swamp, normally has no color."
            );
            ruling!(
                "Mausoleum Secrets",
                "Creature cards with other types, such as artifact creature cards, count for undergrowth abilities."
            );
            ruling!(
                "Mausoleum Secrets",
                "If a card in your library has {X} in its mana cost, X is considered to be 0."
            );
            cr!("202.3e");
            // Two creature cards in P0's graveyard, one of them an artifact creature; an
            // instant there and the opponent's creature cards don't count.
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Ornithopter");
            t.graveyard(P0, "Shock");
            t.graveyard(P1, "Hill Giant");
            // Mana value 1, 2 ({X}{1}{B}), 2 and 1 ({B/G}).
            let yes = ["Duress", "Drain Life", "Bitterblossom", "Deathrite Shaman"];
            let no = ["Hypnotic Specter", "Swamp", "Counterspell", "Sol Ring"];
            find(t, n, &yes, &no, &[2], 1, To::Hand, true);
            // One creature card: a mana value of 2 is too much.
            let mut t = TestGame::new(2);
            t.graveyard(P0, "Grizzly Bears");
            let yes = ["Duress", "Deathrite Shaman"];
            let no = ["Bitterblossom", "Drain Life", "Swamp"];
            find(&mut t, n, &yes, &no, &[1], 1, To::Hand, true);
            find_none(n, &yes, 1, |t| {
                t.graveyard(P0, "Grizzly Bears");
            });
        }),
        // "Search your library for a blue instant card, reveal that card, put it into your
        // hand, then shuffle."
        ("Merchant Scroll", |t, n| {
            let yes = ["Counterspell", "Electrolyze"];
            let no = ["Lightning Bolt", "Ponder", "Air Elemental", "Island"];
            find(t, n, &yes, &no, &[1], 1, To::Hand, true);
            ruling!(
                "Merchant Scroll",
                "you don't have to find the card if you don't want to"
            );
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for a Dragon creature card, reveal it, put it into your hand,
        // then shuffle."
        ("Sarkhan's Triumph", |t, n| {
            let yes = ["Shivan Dragon", "Woodland Changeling"];
            // Firdoch Core is a Dragon card (changeling), but not a creature card.
            let no = ["Firdoch Core", "Hill Giant", "Dragon's Claw"];
            find(t, n, &yes, &no, &[1], 1, To::Hand, true);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for a green creature card, reveal it, put it into your hand,
        // then shuffle. / At the beginning of your next upkeep, pay {2}{G}{G}. If you don't,
        // you lose the game."
        ("Summoner's Pact", |t, n| {
            cr!("603.7a", "104.3e");
            let yes = ["Grizzly Bears", "Dryad Arbor", "Kitchen Finks"];
            let no = ["Hill Giant", "Giant Growth", "Forest", "Ornithopter"];
            find(t, n, &yes, &no, &[1], 1, To::Hand, true);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[2], 1, To::Hand, true);
            for pays in [true, false] {
                let mut t = find_none(n, &yes, 1, plain);
                let l = t.lands(P0, "Forest", 5);
                t.advance_to(P1, Step::Upkeep);
                t.resolve_all();
                assert!(!t.has_lost(P0), "P0's upkeep");
                t.advance_to(P0, Step::Upkeep);
                t.answer_yes(P0, pays);
                t.resolve_all();
                assert_eq!(t.has_lost(P0), !pays);
                let paid = l.iter().filter(|x| tapped(&t, **x)).count();
                assert_eq!(paid, if pays { 4 } else { 0 }, "{{2}}{{G}}{{G}}");
            }
        }),
        // Demand: "Search your library for a multicolored card, reveal it, put it into your
        // hand, then shuffle."
        ("Supply // Demand", |t, n| {
            cr!("105.2b", "709.4b");
            ruling!(
                "Supply // Demand",
                "A split card's characteristics are a combination of its two halves while it is not on the stack."
            );
            fn demand(t: &mut TestGame) {
                t.battlefield(P0, "Wastes");
                t.battlefield(P0, "Plains");
                t.battlefield(P0, "Island");
                let c = t.hand(P0, "Supply // Demand");
                t.cast(P0, c).method(CastMethod::Half(1)).go();
                t.resolve_all();
                assert_eq!(t.zone(c), Zone::Graveyard(P0));
                assert!(all_tokens(t, P0).is_empty(), "Demand, not Supply");
            }
            let _ = n;
            // Hybrid mana makes Safewright Quest green and white; Assault // Battery is red
            // and green in the library.
            let yes = ["Electrolyze", "Safewright Quest", "Assault // Battery"];
            let no = ["Shivan Dragon", "Taiga", "Sol Ring"];
            find_by(t, demand, &yes, &no, &[2], 1, To::Hand, true);
            let mut t = TestGame::new(2);
            find_by(&mut t, demand, &yes, &no, &[1], 1, To::Hand, true);
            let mut t = TestGame::new(2);
            find_by(&mut t, demand, &yes, &no, &[], 1, To::Hand, true);
        }),
        // "Search your library for a Trap card, reveal it, put it into your hand, then
        // shuffle."
        ("Trapmaker's Snare", |t, n| {
            let yes = ["Mindbreak Trap", "Pitfall Trap"];
            // Neither is a Trap by its name.
            let no = ["Springjaw Trap", "Check for Traps", "Counterspell"];
            find(t, n, &yes, &no, &[1], 1, To::Hand, true);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for an Arcane card, reveal that card, put it into your hand,
        // then shuffle."
        ("Eerie Procession", |t, n| {
            let yes = ["Glacial Ray", "Kodama's Reach"];
            let no = ["Arcane Laboratory", "Lightning Bolt", "Cultivate"];
            find(t, n, &yes, &no, &[1], 1, To::Hand, true);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for an artifact card, reveal it, put it into your hand, then
        // shuffle."
        ("Fabricate", |t, n| {
            let yes = ["Sol Ring", "Ornithopter", "Seat of the Synod"];
            let no = ["Glorious Anthem", "Grizzly Bears", "Island"];
            find(t, n, &yes, &no, &[2], 1, To::Hand, true);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for an Equipment card, reveal that card, put it into your
        // hand, then shuffle."
        ("Steelshaper's Gift", |t, n| {
            let yes = ["Bonesplitter", "Bronzeplate Boar", "Moonsilver Spear"];
            let no = ["Sol Ring", "Pacifism", "Grizzly Bears"];
            find(t, n, &yes, &no, &[1], 1, To::Hand, true);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for an instant or sorcery card, reveal it, put it into your
        // hand, then shuffle."
        ("Solve the Equation", |t, n| {
            let yes = ["Shock", "Ponder", "Crib Swap"];
            let no = ["Pacifism", "Grizzly Bears", "Sol Ring", "Island"];
            find(t, n, &yes, &no, &[1], 1, To::Hand, true);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[2], 1, To::Hand, true);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for up to three Aura cards with different names, reveal them,
        // put them into your hand, then shuffle."
        ("Three Dreams", |t, n| {
            cr!("201.2b");
            let yes = [
                "Pacifism",
                "Pacifism",
                "Rancor",
                "Holy Strength",
                "Unholy Strength",
            ];
            let no = ["Glorious Anthem", "Bonesplitter", "Grizzly Bears"];
            find(t, n, &yes, &no, &[1, 2, 4], 3, To::Hand, true);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[3], 3, To::Hand, true);
            find_none(n, &yes, 3, plain);
            // Two Pacifisms can't be found together.
            let mut t = TestGame::new(2);
            let l = lib(&mut t, &yes);
            t.answer_choose(P0, &[obj(l[0]), obj(l[1])]);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(t.g.find_in_zone(Zone::Hand(P0), "Pacifism").len(), 1);
        }),
    ]);
}

#[test]
fn vg5_tutors_onto_the_top_of_the_library() {
    cr!("701.23a", "701.23b", "701.20a", "701.24b", "701.24g");
    cases(&[
        // "Search your library for a planeswalker card, reveal it, then shuffle and put that
        // card on top."
        ("Loyal Tutor", |t, n| {
            let yes = ["Ajani Goldmane", "Jace Beleren"];
            // Its front face is a creature.
            let no = [
                "Nissa, Vastwood Seer // Nissa, Sage Animist",
                "Oath of Ajani",
            ];
            find(t, n, &yes, &no, &[1], 1, To::Top, true);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for a sorcery card, reveal it, then shuffle and put that card
        // on top."
        ("Personal Tutor", |t, n| {
            let yes = ["Ponder", "Duress"];
            let no = ["Opt", "Grizzly Bears", "Pacifism"];
            find(t, n, &yes, &no, &[1], 1, To::Top, true);
            ruling!(
                "Personal Tutor",
                "you don’t have to find the card if you don’t want to"
            );
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for an artifact or enchantment card, reveal it, then shuffle
        // and put that card on top."
        ("Enlightened Tutor", |t, n| {
            let yes = ["Sol Ring", "Pacifism", "Ornithopter"];
            let no = ["Shock", "Plains", "Grizzly Bears", "Ponder"];
            find(t, n, &yes, &no, &[1], 1, To::Top, true);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[2], 1, To::Top, true);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for any number of basic land cards, reveal those cards, then
        // shuffle and put them on top."
        ("Scouting Trek", |t, n| {
            cr!("401.4");
            let yes = ["Plains", "Swamp", "Island", "Snow-Covered Forest"];
            let l = lib(t, &["Scrubland", "Desert", "Grizzly Bears"]);
            let ids = lib(t, &yes);
            let size = t.library_size(P0);
            t.answer_choose(P0, &[obj(ids[1]), obj(ids[2]), obj(ids[3])]);
            // P0 puts them in any order: the Island on top, then the Forest, then the Swamp.
            t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 2, 0]));
            cast_resolve(t, P0, n, &[]);
            sought(t, &ids, 4);
            let order: Vec<String> =
                t.g.player(P0)
                    .library
                    .iter()
                    .rev()
                    .take(3)
                    .map(|i| t.g.obj(*i).chars.name.to_string())
                    .collect();
            assert_eq!(order, ["Island", "Snow-Covered Forest", "Swamp"]);
            assert_eq!(revealed(t), ["Island", "Snow-Covered Forest", "Swamp"]);
            assert_eq!(t.library_size(P0), size);
            assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
            assert!(l.iter().all(|i| t.zone(*i) == Zone::Library(P0)));
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &["Desert"], &[2], 4, To::Top, true);
            find_none(n, &yes, 4, plain);
        }),
    ]);
}

/// The search P0 was asked to make offered the whole library as it was (`all`) and
/// `lo`–`hi` cards of it; it wasn't optional.
fn sought_any(t: &TestGame, all: &[ObjectId], lo: u32, hi: u32) {
    searches_as_told(t);
    let (mut offered, a, b) = searches(t).pop().expect("no search was asked");
    let mut all = all.to_vec();
    offered.sort();
    all.sort();
    assert_eq!(offered, all, "every card of the library");
    assert_eq!((a, b), (lo, hi));
}

#[test]
fn vg5_search_for_any_cards() {
    cr!("701.23a", "701.23d", "701.23e", "701.24a");
    cases(&[
        // "Search your library for a card and put that card into your hand. If this spell was
        // cast from a graveyard, instead search your library for two cards and put those
        // cards into your hand. Then shuffle."
        ("Increasing Ambition", |t, n| {
            cr!("702.34a");
            let l = lib(t, &["Shock", "Forest", "Sol Ring"]);
            let all = t.g.player(P0).library.clone();
            t.answer_choose(P0, &[obj(l[1])]);
            cast_resolve(t, P0, n, &[]);
            sought_any(t, &all, 1, 1);
            went(t, l[1], To::Hand);
            assert_eq!(t.hand_size(P0), 1);
            assert!(revealed(t).is_empty());
            assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
            // A card must be found (CR 701.23d).
            let mut t = TestGame::new(2);
            t.answer_choose(P0, &[]);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 1, "a card must be found");
            // Cast from the graveyard for {7}{B}: two cards, not one more.
            let mut t = TestGame::new(2);
            let l = lib(&mut t, &["Shock", "Forest", "Sol Ring"]);
            let all = t.g.player(P0).library.clone();
            t.lands(P0, "Wastes", 7);
            t.battlefield(P0, "Swamp");
            let c = t.graveyard(P0, n);
            t.answer_choose(P0, &[obj(l[1]), obj(l[2])]);
            t.cast(P0, c).method(CastMethod::Keyword(K::Flashback)).go();
            t.resolve_all();
            assert_eq!(searches(&t).len(), 1, "instead");
            sought_any(&t, &all, 2, 2);
            went(&t, l[1], To::Hand);
            went(&t, l[2], To::Hand);
            assert_eq!(t.hand_size(P0), 2);
            assert!(revealed(&t).is_empty());
            assert_eq!(shuffles(&t, P0), 1);
            assert_eq!(t.zone(c), Zone::Exile, "flashback");
        }),
        // "As an additional cost to cast this spell, discard X cards. / Search your library
        // for X cards, then shuffle and put those cards on top in any order."
        ("Insidious Dreams", |t, n| {
            cr!("601.2b", "701.24b", "701.24g");
            let l = lib(t, &["Shock", "Forest", "Sol Ring"]);
            let all = t.g.player(P0).library.clone();
            let hand: Vec<ObjectId> = (0..3).map(|_| t.hand(P0, "Grizzly Bears")).collect();
            let c = pay(t, P0, n);
            // Discards two of the three cards.
            t.answer_choose(P0, &[obj(hand[0]), obj(hand[2])]);
            t.answer_choose(P0, &[obj(l[1]), obj(l[2])]);
            t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
            t.cast(P0, c).x(2).go();
            assert_eq!(t.zone(hand[0]), Zone::Graveyard(P0), "discarded as a cost");
            assert_eq!(t.zone(hand[2]), Zone::Graveyard(P0));
            assert_eq!(t.hand_size(P0), 1);
            let max = t.asked().into_iter().find_map(|(_, d)| match d {
                Decision::ChooseX { max, .. } => Some(max),
                _ => None,
            });
            assert_eq!(max, Some(3), "no more cards than P0 can discard");
            t.resolve_all();
            sought_any(t, &all, 2, 2);
            let lib_now = &t.g.player(P0).library;
            let tops: Vec<String> = names_in_order(t, &lib_now[lib_now.len() - 2..]);
            assert_eq!(
                tops,
                ["Forest", "Sol Ring"],
                "the Ring on top, then the Forest"
            );
            assert_eq!(lib_now.len(), all.len());
            assert!(revealed(t).is_empty());
            assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
            // X = 0: no card discarded or found.
            let mut t = TestGame::new(2);
            t.hand(P0, "Grizzly Bears");
            cast_x(&mut t, n, 0, &[]);
            assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (1, 1));
        }),
        // "Search your library for a nonlegendary card, put that card into your graveyard,
        // then shuffle."
        ("Unmarked Grave", |t, n| {
            cr!("205.4a");
            let l = lib(
                t,
                &["Shizo, Death's Storehouse", "Thalia, Guardian of Thraben"],
            );
            let yes = lib(t, &["Shock", "Forest", "Hill Giant"]);
            let all = t.g.player(P0).library.clone();
            let nonlegendary: Vec<ObjectId> =
                all.iter().copied().filter(|i| !l.contains(i)).collect();
            t.answer_choose(P0, &[obj(yes[2])]);
            cast_resolve(t, P0, n, &[]);
            sought_any(t, &nonlegendary, 0, 1);
            went(t, yes[2], To::Yard);
            assert_eq!(t.graveyard_size(P0), 2, "with Unmarked Grave");
            assert_eq!(t.library_size(P0), all.len() - 1);
            assert!(revealed(t).is_empty());
            assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
            // "Nonlegendary" is a stated quality: none need be found.
            let mut t = TestGame::new(2);
            t.answer_choose(P0, &[]);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!((t.graveyard_size(P0), t.library_size(P0)), (1, 30));
            assert_eq!(shuffles(&t, P0), 1);
        }),
        // "Search your library for any number of nonland cards, exile them, then shuffle."
        ("Selective Memory", |t, n| {
            let land = lib(t, &["Forest", "Dryad Arbor", "Seat of the Synod"]);
            let yes = lib(t, &["Shock", "Sol Ring", "Hill Giant"]);
            let all = t.g.player(P0).library.clone();
            let nonland: Vec<ObjectId> =
                all.iter().copied().filter(|i| !land.contains(i)).collect();
            t.answer_choose(P0, &[obj(yes[1]), obj(yes[2])]);
            cast_resolve(t, P0, n, &[]);
            sought_any(t, &nonland, 0, nonland.len() as u32);
            went(t, yes[1], To::Exile);
            went(t, yes[2], To::Exile);
            assert_eq!(t.zone(yes[0]), Zone::Library(P0), "not chosen");
            assert_eq!(t.library_size(P0), all.len() - 2);
            assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
            // All of them, and none.
            let mut t = TestGame::new(2);
            let f = lib(&mut t, &["Forest"]);
            let rest: Vec<Entity> = t.g.player(P0).library[..30]
                .iter()
                .map(|i| obj(*i))
                .collect();
            t.answer_choose(P0, &rest);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(t.library_size(P0), 1);
            assert_eq!(t.zone(f[0]), Zone::Library(P0));
            assert_eq!(t.g.exile.len(), 30);
            let mut t = TestGame::new(2);
            t.answer_choose(P0, &[]);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!((t.library_size(P0), t.g.exile.len()), (30, 0));
            assert_eq!(shuffles(&t, P0), 1);
        }),
        // "Search your library for any number of land cards, exile them, then shuffle."
        ("Mana Severance", |t, n| {
            cr!("701.23b");
            let yes = ["Forest", "Dryad Arbor", "Desert", "Seat of the Synod"];
            let no = ["Sol Ring", "Llanowar Elves", "Rampant Growth"];
            find(t, n, &yes, &no, &[1, 2, 3], 4, To::Exile, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[0, 1, 2, 3], 4, To::Exile, false);
            find_none(n, &yes, 4, plain);
        }),
    ]);
}

/// The names of `ids`, in order.
fn names_in_order(t: &TestGame, ids: &[ObjectId]) -> Vec<String> {
    ids.iter()
        .map(|i| t.g.obj(*i).chars.name.to_string())
        .collect()
}

#[test]
fn vg5_search_permanents_onto_the_battlefield() {
    cr!("701.23a", "701.23b", "701.23e", "701.24a");
    cases(&[
        // "Search your library for a Dragon permanent card, put it onto the battlefield, then
        // shuffle. / Storm"
        ("Dragonstorm", |t, n| {
            cr!("110.4a", "702.40a");
            let yes = ["Shivan Dragon", "Firdoch Core", "Dragon Whelp"];
            // Crib Swap is a Dragon card (changeling), but an instant isn't a permanent card.
            let no = ["Crib Swap", "Hill Giant", "Dragon's Claw"];
            find(t, n, &yes, &no, &[1], 1, To::Untapped, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[2], 1, To::Untapped, false);
            find_none(n, &yes, 1, plain);
            // Storm: with one spell cast before it, a copy searches and shuffles too.
            let mut t = TestGame::new(2);
            cast_resolve(&mut t, P0, "Shock", &[pl(P1)]);
            let l = lib(&mut t, &yes);
            t.answer_choose(P0, &[obj(l[2])]);
            t.answer_choose(P0, &[obj(l[1])]);
            cast_resolve(&mut t, P0, n, &[]);
            let s = searches(&t);
            assert_eq!((s[0].0.len(), s[1].0.len()), (3, 2));
            went(&t, l[2], To::Untapped);
            went(&t, l[1], To::Untapped);
            assert_eq!(t.zone(l[0]), Zone::Library(P0));
            assert_eq!(shuffles(&t, P0), 2);
        }),
        // "As an additional cost to cast this spell, sacrifice an artifact. / Search your
        // library for an artifact card, put that card onto the battlefield, then shuffle."
        ("Tinker", |t, n| {
            cr!("601.2b", "601.2h");
            let yes = ["Sol Ring", "Ornithopter", "Seat of the Synod"];
            let no = ["Glorious Anthem", "Grizzly Bears", "Island"];
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Mind Stone");
            // No artifact to sacrifice: it can't be cast.
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).try_go().is_err());
            t.clear_answers();
            let keep = t.battlefield(P0, "Black Lotus");
            let fodder = t.battlefield(P0, "Bonesplitter");
            t.answer_choose(P0, &[obj(fodder)]);
            let l = lib(t, &yes);
            lib(t, &no);
            t.answer_choose(P0, &[obj(l[2])]);
            t.cast(P0, c).go();
            assert_eq!(t.zone(fodder), Zone::Graveyard(P0), "sacrificed as a cost");
            let sacrifice = last_offered(t);
            assert!(sacrifice.contains(&obj(keep)) && sacrifice.contains(&obj(fodder)));
            assert!(!sacrifice.contains(&obj(bears)) && !sacrifice.contains(&obj(theirs)));
            t.resolve_all();
            sought(t, &l, 1);
            went(t, l[2], To::Untapped);
            assert!(t.on_battlefield(keep) && t.on_battlefield(theirs));
            assert!(revealed(t).is_empty());
            assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
            ruling!(
                "Tinker",
                "you don't have to find the card if you don't want to"
            );
            find_none(n, &yes, 1, |t| {
                let stone = t.battlefield(P0, "Mind Stone");
                t.answer_choose(P0, &[obj(stone)]);
            });
        }),
        // "Search your library for up to four Minotaur creature cards with different names,
        // put them onto the battlefield, then shuffle."
        ("Deathbellow War Cry", |t, n| {
            cr!("201.2b");
            let yes = [
                "Felhide Minotaur",
                "Felhide Minotaur",
                "Canyon Minotaur",
                "Labyrinth Minotaur",
                "Undead Minotaur",
                "Woodland Changeling",
            ];
            // Firdoch Core is a Minotaur card (changeling), but not a creature card.
            let no = ["Firdoch Core", "Hill Giant", "Goblin Piker"];
            find(t, n, &yes, &no, &[1, 3, 4, 5], 4, To::Untapped, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[2, 4], 4, To::Untapped, false);
            find_none(n, &yes, 4, plain);
            // Two of one name can't be found together.
            let mut t = TestGame::new(2);
            let l = lib(&mut t, &yes);
            t.answer_choose(P0, &[obj(l[0]), obj(l[1])]);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(t.named_on_battlefield("Felhide Minotaur").len(), 1);
        }),
        // "Search your library for up to X battle cards with different names, put them onto
        // the battlefield, then shuffle."
        ("Begin the Invasion", |t, n| {
            cr!("201.2b", "107.3a", "310.4b", "310.12a");
            let yes = [
                "Invasion of Karsus",
                "Invasion of Karsus",
                "Invasion of Eldraine",
                "Invasion of Regatha",
            ];
            let no = ["Shivan Dragon", "Ajani Goldmane", "Glorious Anthem"];
            fn x2(t: &mut TestGame) {
                cast_x(t, "Begin the Invasion", 2, &[]);
            }
            let l = find_by(t, x2, &yes, &no, &[1, 2], 2, To::Untapped, false);
            assert_eq!(n, "Begin the Invasion");
            for b in [l[1], l[2]] {
                let p = mtg_engine::battle::protector(&t.g, b);
                assert_eq!(p, Some(P1), "an opponent protects a Siege");
            }
            assert_eq!(t.counters(l[1], "defense"), 4, "Invasion of Karsus");
            // Fewer than X.
            let mut t = TestGame::new(2);
            find_by(&mut t, x2, &yes, &no, &[3], 2, To::Untapped, false);
            let mut t = TestGame::new(2);
            find_by(&mut t, x2, &yes, &no, &[], 2, To::Untapped, false);
            // Two of one name can't be found together.
            let mut t = TestGame::new(2);
            let l = lib(&mut t, &yes);
            t.answer_choose(P0, &[obj(l[0]), obj(l[1])]);
            cast_x(&mut t, n, 2, &[]);
            assert_eq!(t.named_on_battlefield("Invasion of Karsus").len(), 1);
        }),
        // "You may sacrifice a planeswalker. If you do, search your library for a planeswalker
        // card, put it onto the battlefield, then shuffle."
        ("Entrust the Spark", |t, n| {
            cr!("118.12", "306.5b");
            let yes = ["Ajani Goldmane", "Garruk Wildspeaker"];
            let no = ["Grizzly Bears", "Glorious Anthem", "Shock"];
            let keep = t.battlefield(P0, "Liliana Vess");
            let gone = t.battlefield(P0, "Jace Beleren");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Chandra Nalaar");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(gone)]);
            let g = find(t, n, &yes, &no, &[1], 1, To::Untapped, false)[1];
            assert_eq!(t.counters(g, "loyalty"), 3, "Garruk's starting loyalty");
            assert_eq!(t.zone(gone), Zone::Graveyard(P0));
            assert!(t.on_battlefield(keep) && t.on_battlefield(theirs));
            let choice = t.asked().into_iter().find_map(|(_, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some(candidates),
                _ => None,
            });
            let mut choice = choice.expect("which planeswalker");
            choice.sort();
            assert_eq!(choice, vec![obj(keep), obj(gone)]);
            assert!(t.on_battlefield(bears));
            // Declined: no search, no shuffle.
            let mut t = TestGame::new(2);
            let j = t.battlefield(P0, "Jace Beleren");
            let l = lib(&mut t, &yes);
            t.answer_yes(P0, false);
            cast_resolve(&mut t, P0, n, &[]);
            assert!(t.on_battlefield(j));
            assert!(l.iter().all(|i| t.zone(*i) == Zone::Library(P0)));
            assert!(searches(&t).is_empty());
            assert_eq!(shuffles(&t, P0), 0);
            // No planeswalker to sacrifice: the same, whatever P0 would like.
            let mut t = TestGame::new(2);
            t.battlefield(P1, "Jace Beleren");
            t.battlefield(P0, "Grizzly Bears");
            lib(&mut t, &yes);
            t.answer_yes(P0, true);
            cast_resolve(&mut t, P0, n, &[]);
            assert!(searches(&t).is_empty());
            assert_eq!(shuffles(&t, P0), 0);
            assert_eq!(count_named(&t, P0, "Grizzly Bears"), 1);
            // Sacrificed, but nothing found.
            find_none_after_sacrifice(n, &yes);
        }),
    ]);
}

/// Entrust the Spark with a planeswalker sacrificed and none found.
fn find_none_after_sacrifice(n: &str, yes: &[&str]) {
    let mut t = TestGame::new(2);
    let j = t.battlefield(P0, "Jace Beleren");
    t.battlefield(P0, "Liliana Vess");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(j)]);
    let cast = |t: &mut TestGame| {
        cast_resolve(t, P0, n, &[]);
    };
    find_by(&mut t, cast, yes, &[], &[], 1, To::Untapped, false);
    assert_eq!(t.zone(j), Zone::Graveyard(P0));
    assert!(!t
        .g
        .permanents()
        .any(|o| o.is(CardType::Planeswalker) && o.id == t.g.current(j)));
}

const SCHEMING: &str = "Vraska, Scheming Gorgon";

#[test]
fn vg5_vraskas_scorn_searches_library_and_or_graveyard() {
    cr!("701.23a", "701.23b", "701.24a", "115.1a", "608.2d");
    // "Target opponent loses 4 life. You may search your library and/or graveyard for a card
    // named Vraska, Scheming Gorgon, reveal it, and put it into your hand. If you search your
    // library this way, shuffle."
    cases(&[("Vraska's Scorn", |t, n| {
        /// A Vraska in P0's library and one in their graveyard, with near misses.
        fn setup(t: &mut TestGame) -> (ObjectId, ObjectId) {
            t.graveyard(P0, "Vraska, Relic Seeker");
            t.graveyard(P1, SCHEMING);
            let g = t.graveyard(P0, SCHEMING);
            let l = lib(t, &["Vraska, Relic Seeker", SCHEMING]);
            (l[1], g)
        }
        // Three players: one opponent is targeted. Both zones are searched, the library's
        // Vraska taken.
        *t = TestGame::new(3);
        let (l, g) = setup(t);
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(l)]);
        cast_resolve(t, P0, n, &[pl(P2)]);
        offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
        assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 20, 16));
        let (mut o, min, max) = searches(t).pop().unwrap();
        o.sort();
        let mut want = vec![l, g];
        want.sort();
        // The library's needn't be found, and the player may say so for both.
        interp!("graveyard-match-must-be-found");
        assert_eq!((o, min, max), (want, 0, 1));
        went(t, l, To::Hand);
        assert_eq!(t.zone(g), Zone::Graveyard(P0));
        assert_eq!(revealed(t), vec![SCHEMING]);
        assert_eq!(t.hand_size(P0), 1);
        assert_eq!(
            (shuffles(t, P0), shuffles(t, P1), shuffles(t, P2)),
            (1, 0, 0)
        );
        // The graveyard alone: no shuffle.
        let mut t = TestGame::new(2);
        let (l, g) = setup(&mut t);
        t.answer_yes(P0, true);
        t.answer_yes(P0, false);
        t.answer_choose(P0, &[obj(g)]);
        cast_resolve(&mut t, P0, n, &[pl(P1)]);
        went(&t, g, To::Hand);
        assert_eq!(t.zone(l), Zone::Library(P0));
        assert_eq!(revealed(&t), vec![SCHEMING]);
        assert_eq!((t.life(P1), shuffles(&t, P0)), (16, 0));
        // Neither: the life is lost all the same.
        let mut t = TestGame::new(2);
        let (l, g) = setup(&mut t);
        t.answer_yes(P0, false);
        cast_resolve(&mut t, P0, n, &[pl(P1)]);
        assert_eq!(
            (t.zone(l), t.zone(g)),
            (Zone::Library(P0), Zone::Graveyard(P0))
        );
        assert!(searches(&t).is_empty() && revealed(&t).is_empty());
        assert_eq!((t.life(P1), shuffles(&t, P0), t.hand_size(P0)), (16, 0, 0));
        // The library searched, the card there not found: still a shuffle.
        let mut t = TestGame::new(2);
        let l = lib(&mut t, &[SCHEMING]);
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[]);
        cast_resolve(&mut t, P0, n, &[pl(P1)]);
        assert_eq!(t.zone(l[0]), Zone::Library(P0));
        assert_eq!((t.life(P1), shuffles(&t, P0), t.hand_size(P0)), (16, 1, 0));
    })]);
}

/// As in `vg5_search_c::verdant_crescendo_must_find_the_card_in_the_graveyard`: a player who
/// chose to search only their graveyard must find the named card there, as a graveyard isn't
/// a hidden zone (CR 701.23b).
#[test]
fn vraskas_scorn_must_find_the_card_in_the_graveyard() {
    cr!("701.23b", "400.2");
    interp!("graveyard-match-must-be-found");
    let mut t = TestGame::new(2);
    let g = t.graveyard(P0, SCHEMING);
    lib(&mut t, &[SCHEMING]);
    t.answer_yes(P0, true);
    t.answer_yes(P0, false);
    t.answer_choose(P0, &[]);
    cast_resolve(&mut t, P0, "Vraska's Scorn", &[pl(P1)]);
    went(&t, g, To::Hand);
    assert_eq!(shuffles(&t, P0), 0);
}

/// Cards with different names (CR 201.2b): of three cards with one name only one can be found,
/// so P0 mustn't be told that up to three may be ("The player can't choose an option that's
/// illegal", CR 608.2d).
#[test]
fn different_names_bound_how_many_cards_can_be_found() {
    cr!("201.2b", "608.2d");
    for (n, c) in [
        ("Deathbellow War Cry", "Felhide Minotaur"),
        ("Three Dreams", "Pacifism"),
    ] {
        let mut t = TestGame::new(2);
        let l = lib(&mut t, &[c, c, c]);
        t.answer_choose(P0, &[obj(l[1])]);
        cast_resolve(&mut t, P0, n, &[]);
        assert_ne!(t.zone(l[1]), Zone::Library(P0));
        assert_eq!(t.zone(l[0]), Zone::Library(P0));
        sought(&t, &l, 1);
    }
    // Two names: two cards at most, and of an answer of all three, the first of each name.
    interp!("together-choice-completed-by-the-player");
    for (n, c, other) in [
        (
            "Deathbellow War Cry",
            "Felhide Minotaur",
            "Minotaur Abomination",
        ),
        ("Three Dreams", "Pacifism", "Holy Strength"),
    ] {
        let mut t = TestGame::new(2);
        let l = lib(&mut t, &[c, other, c]);
        t.answer_choose(P0, &[obj(l[2]), obj(l[0]), obj(l[1])]);
        cast_resolve(&mut t, P0, n, &[]);
        let found = [0, 1, 2].map(|i| t.zone(l[i]) != Zone::Library(P0));
        assert_eq!(found, [false, true, true], "{n}");
        sought(&t, &l, 2);
    }
}
