//! Structure-coverage tests (item `verified-gap-5`): sorceries and instants that search a
//! library for lands (CR 701.23) — basic lands, lands of a type, "and/or" kinds, "up to N"
//! and "up to X" — onto the battlefield or into a hand, with what else the spell does. Each
//! alone kept a round-trip card from being verified. Every case checks exactly which cards of
//! a library full of near misses the search offered, how many may be found, where the found
//! cards went (tapped or not), whether they were revealed, that the library was shuffled
//! once, and what happens when nothing is found.

use super::vg5_common::*;
use super::vg5_return::open_lands;
use mtg_engine::decision::Decision;
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// Where a search puts the cards found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum To {
    Hand,
    Tapped,
    Untapped,
    Yard,
    Exile,
    Top,
}

/// Puts `names` on top of P0's library, `names[0]` on top.
pub fn lib(t: &mut TestGame, names: &[&str]) -> Vec<ObjectId> {
    let mut ids: Vec<ObjectId> = names.iter().rev().map(|n| t.library_top(P0, n)).collect();
    ids.reverse();
    ids
}

/// The searches P0 was asked to find cards in: the cards offered, the fewest and the most
/// that may be found.
pub fn searches(t: &TestGame) -> Vec<(Vec<ObjectId>, u32, u32)> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                prompt,
                candidates,
                min,
                max,
                ..
            } if p == P0 && prompt.starts_with("Search") => Some((
                candidates.iter().filter_map(|e| e.object()).collect(),
                min,
                max,
            )),
            _ => None,
        })
        .collect()
}

/// The names in `ids`, sorted.
pub fn names(t: &TestGame, ids: &[ObjectId]) -> Vec<String> {
    let mut v: Vec<String> = ids
        .iter()
        .map(|i| t.g.obj(*i).chars.name.to_string())
        .collect();
    v.sort();
    v
}

/// Nobody was asked whether to search: only "you may search" offers that.
pub fn searches_as_told(t: &TestGame) {
    let asked = |(_, d): &(PlayerId, Decision)| matches!(d, Decision::YesNo { prompt, .. } if prompt.starts_with("Search"));
    assert!(!t.asked().iter().any(asked), "the search isn't optional");
}

/// P0's most recent search offered exactly the cards `yes` (nothing else of the library),
/// of which none need be found (CR 701.23b) and at most `max` may; it wasn't optional.
pub fn sought(t: &TestGame, yes: &[ObjectId], max: u32) {
    searches_as_told(t);
    let (offered, lo, hi) = searches(t).pop().expect("no search was asked");
    let (mut a, mut b) = (offered.clone(), yes.to_vec());
    a.sort();
    b.sort();
    assert_eq!(a, b, "offered {:?}, not {:?}", names(t, &a), names(t, &b));
    assert_eq!((lo, hi), (0, max), "the fewest and the most cards found");
}

/// The cards revealed this turn, by name, sorted.
pub fn revealed(t: &TestGame) -> Vec<String> {
    let ids: Vec<ObjectId> =
        t.g.turn_events
            .iter()
            .filter_map(|e| match e {
                Event::Custom {
                    name, obj: Some(o), ..
                } if name.as_str() == mtg_engine::reveal::REVEALED => Some(*o),
                _ => None,
            })
            .collect();
    names(t, &ids)
}

/// How many times `p`'s library was shuffled this turn.
pub fn shuffles(t: &TestGame, p: PlayerId) -> usize {
    t.g.turn_events
        .iter()
        .filter(|e| matches!(e, Event::Shuffled { player } if *player == p))
        .count()
}

/// Asserts `id` (as it is now) is where `to` says, under P0's control on the battlefield.
pub fn went(t: &TestGame, id: ObjectId, to: To) {
    let o = t.obj_now(id);
    let n = &o.chars.name;
    match to {
        To::Hand => assert_eq!(o.zone, Zone::Hand(P0), "{n} into P0's hand"),
        To::Tapped | To::Untapped => {
            assert_eq!(o.zone, Zone::Battlefield, "{n} onto the battlefield");
            assert_eq!(o.controller, P0, "{n} under P0's control");
            assert_eq!(o.tapped, to == To::Tapped, "{n} tapped");
        }
        To::Yard => assert_eq!(o.zone, Zone::Graveyard(P0), "{n} into P0's graveyard"),
        To::Exile => assert_eq!(o.zone, Zone::Exile, "{n} exiled"),
        To::Top => assert_eq!(top(t, P0), o.id, "{n} on top of P0's library"),
    }
}

/// [`find_by`], casting `n` for its mana cost from P0's hand with no targets.
#[allow(clippy::too_many_arguments)]
pub fn find(
    t: &mut TestGame,
    n: &str,
    yes: &[&str],
    no: &[&str],
    take: &[usize],
    max: u32,
    to: To,
    reveal: bool,
) -> Vec<ObjectId> {
    let cast = |t: &mut TestGame| {
        cast_resolve(t, P0, n, &[]);
    };
    find_by(t, cast, yes, no, take, max, to, reveal)
}

/// Casts and resolves a spell (`cast`) with P0's library topped by the near misses `no` and
/// then by `yes`, finding `yes[i]` for each `i` in `take` (never what the engine would take by default, unless
/// `yes` has nothing else). Checks that the search offered exactly `yes` and let at most
/// `max` be found, that the found cards went to `to`, that every other card stayed, that
/// exactly the found cards were revealed if `reveal` (and none if not), and that P0's
/// library alone was shuffled, once. Returns the cards of `yes` as they are now.
#[allow(clippy::too_many_arguments)]
pub fn find_by(
    t: &mut TestGame,
    cast: impl FnOnce(&mut TestGame),
    yes: &[&str],
    no: &[&str],
    take: &[usize],
    max: u32,
    to: To,
    reveal: bool,
) -> Vec<ObjectId> {
    let miss = lib(t, no);
    let ids = lib(t, yes);
    let taken: Vec<ObjectId> = take.iter().map(|i| ids[*i]).collect();
    let es: Vec<Entity> = taken.iter().map(|i| obj(*i)).collect();
    let (lib_before, hand_before) = (t.library_size(P0), t.hand_size(P0));
    t.answer_choose(P0, &es);
    cast(t);
    sought(t, &ids, max);
    for id in &taken {
        went(t, *id, to);
    }
    for id in ids.iter().filter(|i| !taken.contains(i)).chain(&miss) {
        assert_eq!(t.zone(*id), Zone::Library(P0), "the others stay");
    }
    let left = if to == To::Top { 0 } else { take.len() };
    assert_eq!(t.library_size(P0), lib_before - left);
    let drawn = if to == To::Hand { take.len() } else { 0 };
    assert_eq!(t.hand_size(P0), hand_before + drawn);
    let shown = if reveal { names(t, &taken) } else { vec![] };
    assert_eq!(revealed(t), shown, "the cards revealed");
    assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0), "shuffles");
    ids.iter().map(|i| t.g.current(*i)).collect()
}

/// Casts `n` in a new game (after `setup`) with `yes` in P0's library, finding nothing
/// though the cards were offered (CR 701.23b): they stay and the library is still shuffled.
/// Returns the game.
pub fn find_none(n: &str, yes: &[&str], max: u32, setup: fn(&mut TestGame)) -> TestGame {
    let mut t = TestGame::new(2);
    setup(&mut t);
    let ids = lib(&mut t, yes);
    let before = t.library_size(P0);
    t.answer_choose(P0, &[]);
    cast_resolve(&mut t, P0, n, &[]);
    sought(&t, &ids, max);
    for id in &ids {
        assert_eq!(t.zone(*id), Zone::Library(P0), "nothing found");
    }
    assert_eq!(t.library_size(P0), before);
    assert!(revealed(&t).is_empty(), "nothing revealed");
    assert_eq!(shuffles(&t, P0), 1, "still shuffled");
    t
}

pub fn plain(_: &mut TestGame) {}

/// The number of lands P0 controls.
fn lands_of(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.chars.is_land())
        .count()
}

#[test]
fn vg5_search_a_basic_land_and_more() {
    cr!("701.23a", "701.23b", "701.23e", "701.24a", "205.4c", "608.2c");
    cases(&[
        // "Search your library for a basic land card or Gate card, reveal it, put it into
        // your hand, then shuffle."
        ("Open the Gates", |t, n| {
            let yes = ["Island", "Azorius Guildgate", "Snow-Covered Forest"];
            let no = ["Taiga", "Llanowar Elves", "Gatekeeper of Malakir"];
            find(t, n, &yes, &no, &[1], 1, To::Hand, true);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[2], 1, To::Hand, true);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for a basic land card, put it onto the battlefield tapped,
        // then shuffle. Bolster 1."
        ("Map the Wastes", |t, n| {
            cr!("701.39a");
            // The least toughness, not the least power; an opponent's creature isn't chosen.
            let wide = t.battlefield(P0, "Wall of Wood"); // 0/3
            let frail = t.battlefield(P0, "Goblin Piker"); // 2/1
            let theirs = t.battlefield(P1, "Mons's Goblin Raiders"); // 1/1
            let yes = ["Plains", "Snow-Covered Island"];
            let no = ["Tundra", "Desert", "Grizzly Bears"];
            find(t, n, &yes, &no, &[1], 1, To::Tapped, false);
            assert_eq!(t.counters(frail, "+1/+1"), 1);
            assert_eq!(pt(t, frail), (3, 2));
            assert_eq!(t.counters(wide, "+1/+1"), 0);
            assert_eq!(t.counters(theirs, "+1/+1"), 0);
            // Bolstering doesn't depend on finding a land.
            let t = find_none(n, &yes, 1, |t| {
                t.battlefield(P0, "Hill Giant");
            });
            let g = t.named_on_battlefield("Hill Giant")[0];
            assert_eq!(t.counters(g, "+1/+1"), 1);
        }),
        // "Search your library for a basic land card, put it onto the battlefield tapped,
        // then shuffle. Investigate."
        ("They Went This Way", |t, n| {
            cr!("701.16a", "111.10f");
            let yes = ["Plains", "Swamp"];
            let no = ["Scrubland", "Desert", "Grizzly Bears"];
            find(t, n, &yes, &no, &[1], 1, To::Tapped, false);
            let c = assert_tokens(t, P0, 1, "Clue", None, &[], CardType::Artifact)[0];
            assert!(!is_a(t, c, CardType::Creature));
            assert!(all_tokens(t, P1).is_empty());
            // "{2}, Sacrifice this token: Draw a card."
            assert!(t.activate(P0, c, 0, &[]).is_err(), "{{2}} can't be paid");
            t.lands(P0, "Wastes", 2);
            t.activate(P0, c, 0, &[]).expect("the Clue's ability");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            assert!(!t.on_battlefield(c), "sacrificed");
            assert_eq!(untapped(t, P0, "Wastes"), 0, "{{2}} paid");
            let t = find_none(n, &yes, 1, plain);
            assert_eq!(all_tokens(&t, P0).len(), 1, "still investigates");
        }),
        // "Search your library for a basic land card, put it onto the battlefield tapped,
        // then shuffle. Open an Attraction."
        ("Coming Attraction", |t, n| {
            cr!("701.51a", "701.51b");
            fn deck(t: &mut TestGame, p: PlayerId, card: &str) -> ObjectId {
                let id = t.command(p, card);
                t.g.objects[id.0 as usize].face_down = true;
                id
            }
            let top = deck(t, P0, "Information Booth");
            let next = deck(t, P0, "Kiddie Coaster");
            let theirs = deck(t, P1, "Ferris Wheel");
            let yes = ["Plains", "Swamp"];
            let no = ["Scrubland", "Desert", "Grizzly Bears"];
            find(t, n, &yes, &no, &[1], 1, To::Tapped, false);
            assert!(t.on_battlefield(top), "the top card is opened");
            assert!(!t.obj_now(top).face_down);
            assert_eq!(t.obj_now(top).controller, P0);
            assert_eq!(t.zone(next), Zone::Command, "only one");
            assert_eq!(t.zone(theirs), Zone::Command);
            // No basic land found: the Attraction is opened all the same.
            let t = find_none(n, &yes, 1, |t| {
                deck(t, P0, "Information Booth");
            });
            assert_eq!(t.named_on_battlefield("Information Booth").len(), 1);
            // Without an Attraction deck nothing is opened.
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[1], 1, To::Tapped, false);
            assert_eq!(count_subtype(&t, P0, "Attraction"), 0);
        }),
        // "Search your library for a basic land card, put it onto the battlefield, then
        // shuffle. Until end of turn, that land becomes a 4/3 Insect creature with reach and
        // haste. It's still a land."
        ("Rampaging Growth", |t, n| {
            let other = t.battlefield(P0, "Island");
            let yes = ["Plains", "Island"];
            let no = ["Tundra", "Desert", "Grizzly Bears"];
            let land = find(t, n, &yes, &no, &[1], 1, To::Untapped, false)[1];
            assert_eq!(pt(t, land), (4, 3));
            assert!(is_a(t, land, CardType::Creature) && is_a(t, land, CardType::Land));
            let o = t.obj_now(land);
            assert!(o.chars.has_subtype("Insect") && o.chars.has_subtype("Island"));
            assert_eq!(o.chars.colors.iter().count(), 0, "no color");
            works(t, land, &[K::Reach]);
            assert!(!is_a(t, other, CardType::Creature), "only that land");
            // Haste: it attacks the turn it entered.
            assert!(kw(t, land, K::Haste));
            attack_p1(t, &[land]);
            assert_eq!(t.life(P1), 16);
            after_turn(t);
            assert!(!is_a(t, land, CardType::Creature), "until end of turn");
            assert!(!t.obj_now(land).chars.has_subtype("Insect"));
            assert!(!kw(t, land, K::Reach) && !kw(t, land, K::Haste));
            assert!(is_a(t, land, CardType::Land) && t.on_battlefield(land));
            // It's still a land: it taps for mana.
            let mut t = TestGame::new(2);
            let land = find(&mut t, n, &yes, &no, &[1], 1, To::Untapped, false)[1];
            let u = t.g.player(P0).mana_pool.count(ManaType::U);
            t.activate(P0, land, 0, &[]).expect("{T}: Add {U}");
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::U), u + 1);
            // Nothing found: nothing becomes a creature.
            let t = find_none(n, &yes, 1, |t| {
                t.battlefield(P0, "Island");
            });
            assert!(t.g.permanents().all(|o| !o.is(CardType::Creature)));
        }),
        // "Search your library for a basic land card, put that card onto the battlefield
        // tapped, then shuffle. Threshold — If there are seven or more cards in your
        // graveyard, instead search your library for up to three basic land cards, put them
        // onto the battlefield tapped, then shuffle."
        ("Far Wanderings", |t, n| {
            let yes = ["Plains", "Swamp", "Island", "Snow-Covered Forest"];
            let no = ["Scrubland", "Desert", "Grizzly Bears"];
            // Six cards in P0's graveyard (Far Wanderings itself isn't there as it
            // resolves), seven in the opponent's.
            for _ in 0..6 {
                t.graveyard(P0, "Shock");
            }
            for _ in 0..7 {
                t.graveyard(P1, "Shock");
            }
            find(t, n, &yes, &no, &[2], 1, To::Tapped, false);
            // Seven: up to three, instead of one (a single search).
            let mut t = TestGame::new(2);
            for _ in 0..7 {
                t.graveyard(P0, "Shock");
            }
            find(&mut t, n, &yes, &no, &[1, 2, 3], 3, To::Tapped, false);
            assert_eq!(searches(&t).len(), 1, "instead");
            let mut t = TestGame::new(2);
            for _ in 0..7 {
                t.graveyard(P0, "Shock");
            }
            find(&mut t, n, &yes, &no, &[1, 3], 3, To::Tapped, false);
            find_none(n, &yes, 1, plain);
            find_none(n, &yes, 3, |t| {
                for _ in 0..7 {
                    t.graveyard(P0, "Shock");
                }
            });
        }),
        // "Search your library for a basic land card, put that card onto the battlefield
        // tapped, then shuffle. Then if there are three or more basic land types among lands
        // you control, scry 1."
        ("Path to the Festival", |t, n| {
            cr!("701.22a", "305.6");
            // {2}{G} is paid with two Wastes and a Forest: Forest, Island (found) and the
            // opponent's Swamp and Mountain aren't three types P0 controls.
            t.battlefield(P1, "Swamp");
            t.battlefield(P1, "Mountain");
            let yes = ["Plains", "Island"];
            let no = ["Tundra", "Desert", "Grizzly Bears"];
            find(t, n, &yes, &no, &[1], 1, To::Tapped, false);
            assert!(scries(t).is_empty(), "two basic land types");
            // The land found counts: Forest, Swamp and Island.
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Swamp");
            find(&mut t, n, &yes, &no, &[1], 1, To::Tapped, false);
            assert_eq!(scries(&t), vec![1], "three basic land types");
            // Two lands can have three types between them, whether or not a land is found.
            let t = find_none(n, &yes, 1, |t| {
                t.battlefield(P0, "Tundra");
            });
            assert_eq!(scries(&t), vec![1], "Forest, Plains and Island");
            let t = find_none(n, &yes, 1, |t| {
                t.battlefield(P0, "Swamp");
                t.battlefield(P0, "Swamp");
            });
            assert!(scries(&t).is_empty(), "types are counted, not lands");
        }),
        // "Search your library for a basic land card, reveal it, put it into your hand, then
        // shuffle. Create a Food token."
        ("Many Partings", |t, n| {
            cr!("111.10b");
            let yes = ["Plains", "Swamp"];
            let no = ["Scrubland", "Desert", "Grizzly Bears"];
            find(t, n, &yes, &no, &[1], 1, To::Hand, true);
            let f = assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact)[0];
            assert!(all_tokens(t, P1).is_empty());
            // "{2}, {T}, Sacrifice this token: You gain 3 life."
            t.lands(P0, "Wastes", 1);
            assert!(t.activate(P0, f, 0, &[]).is_err(), "{{2}} can't be paid");
            t.lands(P0, "Wastes", 1);
            t.activate(P0, f, 0, &[]).expect("the Food's ability");
            assert_eq!(open_lands(t, P0), 0, "{{2}}");
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (23, 20));
            assert!(!t.on_battlefield(f), "sacrificed");
            let t = find_none(n, &yes, 1, plain);
            assert_eq!(all_tokens(&t, P0).len(), 1, "a Food all the same");
        }),
    ]);
}

#[test]
fn vg5_verdant_crescendo_finds_two_cards_in_one_search() {
    cr!("701.23a", "701.23b", "701.23e", "701.23h", "701.24a");
    // "Search your library for a basic land card and put it onto the battlefield tapped.
    // Search your library and graveyard for a card named Nissa, Nature's Artisan, reveal it,
    // put it into your hand, then shuffle."
    const NISSA: &str = "Nissa, Nature's Artisan";
    cases(&[("Verdant Crescendo", |t, n| {
        // The Nissa in the library.
        let l = lib(t, &["Taiga", "Nissa, Worldwaker", "Plains", "Swamp", NISSA]);
        let theirs = t.graveyard(P1, NISSA);
        let other = t.graveyard(P0, "Nissa, Genesis Mage");
        t.answer_choose(P0, &[obj(l[3])]);
        t.answer_choose(P0, &[obj(l[4])]);
        cast_resolve(t, P0, n, &[]);
        let s = searches(t);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0], (vec![l[2], l[3]], 0, 1), "basic land cards");
        assert_eq!(s[1], (vec![l[4]], 0, 1), "that name, in P0's zones");
        went(t, l[3], To::Tapped);
        went(t, l[4], To::Hand);
        assert_eq!(revealed(t), vec![NISSA], "the land isn't revealed");
        assert_eq!(
            (shuffles(t, P0), shuffles(t, P1)),
            (1, 0),
            "once, at the end"
        );
        assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
        assert_eq!(t.zone(other), Zone::Graveyard(P0));
        // One in each zone: the one in the graveyard is found, the other stays; the land
        // needn't be found.
        let mut t = TestGame::new(2);
        let l = lib(&mut t, &["Plains", NISSA]);
        let g = t.graveyard(P0, NISSA);
        t.answer_choose(P0, &[]);
        t.answer_choose(P0, &[obj(g)]);
        cast_resolve(&mut t, P0, n, &[]);
        let (mut offered, min, max) = searches(&t).pop().unwrap();
        offered.sort();
        let mut both = vec![l[1], g];
        both.sort();
        assert_eq!((offered, min, max), (both, 1, 1), "a card must be found");
        went(&t, g, To::Hand);
        assert_eq!(t.zone(l[0]), Zone::Library(P0), "no land found");
        assert_eq!(t.zone(l[1]), Zone::Library(P0));
        assert_eq!(revealed(&t), vec![NISSA]);
        assert_eq!(shuffles(&t, P0), 1);
        // Only in the library: it needn't be found.
        let mut t = TestGame::new(2);
        let l = lib(&mut t, &["Plains", NISSA]);
        t.answer_choose(P0, &[obj(l[0])]);
        t.answer_choose(P0, &[]);
        cast_resolve(&mut t, P0, n, &[]);
        went(&t, l[0], To::Tapped);
        assert_eq!(t.zone(l[1]), Zone::Library(P0));
        assert_eq!((t.hand_size(P0), shuffles(&t, P0)), (0, 1));
        searches_as_told(&t);
    })]);
}

/// CR 701.23b lets a player leave a card with the stated quality only in a hidden zone. A
/// graveyard is a public zone, so with the named card in the graveyard P0 can't find
/// nothing (they may find the one in their library instead). Counterbore's and Thought
/// Hemorrhage's rulings say the same of their searches: "The cards you're searching for must
/// be found if they're in the graveyard, because that's a zone everyone can see."
#[test]
fn verdant_crescendo_must_find_the_card_in_the_graveyard() {
    cr!("701.23b", "400.2");
    interp!("graveyard-match-must-be-found");
    const NISSA: &str = "Nissa, Nature's Artisan";
    let mut t = TestGame::new(2);
    let g = t.graveyard(P0, NISSA);
    t.answer_choose(P0, &[]);
    cast_resolve(&mut t, P0, "Verdant Crescendo", &[]);
    went(&t, g, To::Hand);
    assert_eq!(revealed(&t), vec![NISSA]);
    // In both zones: one of the two must be found, whichever P0 likes.
    let mut t = TestGame::new(2);
    let l = lib(&mut t, &[NISSA]);
    t.graveyard(P0, NISSA);
    t.answer_choose(P0, &[obj(l[0])]);
    cast_resolve(&mut t, P0, "Verdant Crescendo", &[]);
    let s = searches(&t).pop().unwrap();
    assert_eq!((s.0.len(), s.1, s.2), (2, 1, 1), "one must be found");
    went(&t, l[0], To::Hand);
}

#[test]
fn vg5_ruin_in_their_wake_asks_only_with_a_wastes() {
    cr!("701.23a", "701.23b", "701.24a", "608.2d", "205.4c");
    // "Search your library for a basic land card and reveal it. You may put that card onto
    // the battlefield tapped if you control a land named Wastes. Otherwise, put that card
    // into your hand. Then shuffle."
    const N: &str = "Ruin in Their Wake";
    supported(N);
    /// Casts it with two Forests (and P1 controlling a Wastes), finding a Swamp and
    /// answering `yes`; returns the Swamp.
    fn ruin(t: &mut TestGame, yes: bool) -> ObjectId {
        t.battlefield(P1, "Wastes");
        let l = lib(t, &["Scrubland", "Grizzly Bears", "Plains", "Swamp"]);
        t.lands(P0, "Forest", 2);
        let c = t.hand(P0, N);
        t.answer_choose(P0, &[obj(l[3])]);
        t.answer_yes(P0, yes);
        t.cast(P0, c).go();
        t.resolve_all();
        sought(t, &l[2..], 1);
        assert_eq!(revealed(t), vec!["Swamp"]);
        assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
        l[3]
    }
    let asked = |t: &TestGame| {
        t.asked()
            .iter()
            .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
            .count()
    };
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Wastes");
    let s = ruin(&mut t, true);
    went(&t, s, To::Tapped);
    assert_eq!((asked(&t), t.hand_size(P0)), (1, 0));
    // Declined: into the hand.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Wastes");
    let s = ruin(&mut t, false);
    went(&t, s, To::Hand);
    assert_eq!(asked(&t), 1);
    // Only the opponent controls a Wastes: into the hand, whatever P0 would like.
    let mut t = TestGame::new(2);
    let s = ruin(&mut t, true);
    went(&t, s, To::Hand);
    assert_eq!(asked(&t), 0, "no choice");
    // Finding nothing.
    let t = find_none(N, &["Plains", "Swamp"], 1, plain);
    assert_eq!((t.hand_size(P0), lands_of(&t, P0)), (0, 2));
}

#[test]
fn vg5_search_lands_of_a_kind() {
    cr!("701.23a", "701.23b", "701.23e", "701.24a", "205.4c", "305.6");
    cases(&[
        // "Search your library for a snow land card, put it onto the battlefield tapped,
        // then shuffle."
        ("Into the North", |t, n| {
            cr!("205.4g");
            let yes = ["Snow-Covered Forest", "Scrying Sheets", "Arctic Treeline"];
            // A snow creature and a nonsnow basic land.
            let no = ["Boreal Druid", "Forest", "Grizzly Bears"];
            find(t, n, &yes, &no, &[1], 1, To::Tapped, false);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for a Forest or Plains card, reveal it, put it into your
        // hand, then shuffle."
        ("Safewright Quest", |t, n| {
            let yes = ["Plains", "Snow-Covered Forest", "Bayou", "Tundra"];
            let no = ["Island", "Underground Sea", "Llanowar Elves"];
            find(t, n, &yes, &no, &[2], 1, To::Hand, true);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[3], 1, To::Hand, true);
            find_none(n, &yes, 1, plain);
        }),
        // "Search your library for a Mountain card, reveal it, put it into your hand, then
        // shuffle. Create a 2/2 green Bird creature token with "Whenever a land you control
        // enters, this token gets +1/+0 until end of turn.""
        ("Call the Mountain Chocobo", |t, n| {
            let yes = ["Mountain", "Taiga"];
            let no = ["Forest", "Hill Giant", "Goblin Balloon Brigade"];
            find(t, n, &yes, &no, &[1], 1, To::Hand, true);
            let two = Some((2, 2));
            let b = assert_tokens(t, P0, 1, "Bird", two, &[Color::Green], CardType::Creature)[0];
            assert!(all_tokens(t, P1).is_empty());
            t.enter(P1, "Forest");
            t.enter(P0, "Grizzly Bears");
            t.resolve_all();
            assert_eq!(pt(t, b), (2, 2), "a land you control");
            t.enter(P0, "Forest");
            t.resolve_all();
            assert_eq!(pt(t, b), (3, 2));
            t.enter(P0, "Wastes");
            t.resolve_all();
            assert_eq!(pt(t, b), (4, 2), "each land");
            after_turn(t);
            assert_eq!(pt(t, b), (2, 2), "until end of turn");
            let t = find_none(n, &yes, 1, plain);
            assert_eq!(all_tokens(&t, P0).len(), 1, "a Bird all the same");
        }),
        // "Search your library for up to two Forest cards, put them onto the battlefield
        // tapped, then shuffle."
        ("Ranger's Path", |t, n| {
            let yes = ["Forest", "Taiga", "Snow-Covered Forest"];
            let no = ["Mountain", "Tundra", "Llanowar Elves"];
            find(t, n, &yes, &no, &[1, 2], 2, To::Tapped, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[1], 2, To::Tapped, false);
            find_none(n, &yes, 2, plain);
        }),
        // "Search your library for up to two basic land cards and/or Desert cards, put them
        // onto the battlefield tapped, then shuffle."
        ("Map the Frontier", |t, n| {
            let yes = ["Plains", "Swamp", "Desert", "Sunscorched Desert"];
            let no = ["Scrubland", "Azorius Guildgate", "Desert Drake"];
            find(t, n, &yes, &no, &[1, 2], 2, To::Tapped, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[2, 3], 2, To::Tapped, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[0, 1], 2, To::Tapped, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[3], 2, To::Tapped, false);
            find_none(n, &yes, 2, plain);
        }),
        // "Search your library for up to two basic land cards and/or Gate cards, put them
        // onto the battlefield tapped, then shuffle."
        ("Circuitous Route", |t, n| {
            let yes = ["Plains", "Swamp", "Azorius Guildgate", "Boros Guildgate"];
            let no = ["Scrubland", "Desert", "Gatekeeper of Malakir"];
            find(t, n, &yes, &no, &[1, 2], 2, To::Tapped, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[2, 3], 2, To::Tapped, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[0, 1], 2, To::Tapped, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[3], 2, To::Tapped, false);
            find_none(n, &yes, 2, plain);
        }),
        // "Search your library for up to ten land cards, put them onto the battlefield
        // tapped, then shuffle."
        ("Reshape the Earth", |t, n| {
            let yes = [
                "Plains", "Island", "Swamp", "Mountain", "Forest", "Wastes", "Desert", "Taiga",
                "Tundra", "Bayou", "Badlands", "Savannah",
            ];
            let miss = ["Grizzly Bears", "Sol Ring"];
            let ten: Vec<usize> = (2..12).collect();
            find(t, n, &yes, &miss, &ten, 10, To::Tapped, false);
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &miss, &[3, 11], 10, To::Tapped, false);
            find_none(n, &yes, 10, plain);
        }),
        // "Search your library for up to three basic land cards, put them onto the
        // battlefield tapped, then shuffle. You gain 7 life."
        ("Nissa's Renewal", |t, n| {
            let yes = ["Plains", "Swamp", "Island", "Snow-Covered Forest"];
            let no = ["Scrubland", "Desert", "Grizzly Bears"];
            find(t, n, &yes, &no, &[1, 2, 3], 3, To::Tapped, false);
            assert_eq!((t.life(P0), t.life(P1)), (27, 20));
            let mut t = TestGame::new(2);
            find(&mut t, n, &yes, &no, &[2, 3], 3, To::Tapped, false);
            let t = find_none(n, &yes, 3, plain);
            assert_eq!(t.life(P0), 27, "nothing found: 7 life all the same");
        }),
    ]);
}

/// The choice P0 made between the found cards ("one ... and the other ...").
fn split_choice(t: &TestGame) -> Option<Vec<Entity>> {
    t.asked().into_iter().rev().find_map(|(p, d)| match d {
        Decision::ChooseEntities {
            prompt, candidates, ..
        } if p == P0 && !prompt.starts_with("Search") => Some(candidates),
        _ => None,
    })
}

#[test]
fn vg5_search_two_cards_for_two_places() {
    cr!("701.23a", "701.23b", "701.24a", "205.4c", "608.2d");
    cases(&[
        // Claim Territory: "Search your library for up to two basic Forest cards, reveal
        // them, put one onto the battlefield tapped and the other into your hand, then
        // shuffle. (Also shuffle this card.)"
        ("Bloomvine Regent", |t, n| {
            cr!("721.3d");
            fn claim(
                t: &mut TestGame,
                n: &str,
                find: &[usize],
                bf: Option<usize>,
            ) -> Vec<ObjectId> {
                let l = lib(
                    t,
                    &[
                        "Island",
                        "Taiga",
                        "Llanowar Elves",
                        "Forest",
                        "Snow-Covered Forest",
                        "Forest",
                    ],
                );
                t.lands(P0, "Forest", 3);
                let c = t.hand(P0, n);
                let es: Vec<Entity> = find.iter().map(|i| obj(l[*i])).collect();
                t.answer_choose(P0, &es);
                if let Some(b) = bf {
                    t.answer_choose(P0, &[obj(l[b])]);
                }
                t.cast(P0, c)
                    .method(mtg_engine::object::CastMethod::Half(1))
                    .go();
                t.resolve_all();
                sought(t, &l[3..], 2);
                // "An omen's controller shuffles it into its owner's library instead."
                assert_eq!(t.zone(c), Zone::Library(P0), "shuffled into the library");
                assert_eq!((shuffles(t, P0), shuffles(t, P1)), (2, 0), "searched, then");
                l
            }
            ruling!(
                "Bloomvine Regent // Claim Territory",
                "its controller shuffles it into its owner’s library instead of putting it into its owner’s graveyard as it resolves"
            );
            let l = claim(t, n, &[4, 5], Some(5));
            assert_eq!(split_choice(t), Some(vec![obj(l[4]), obj(l[5])]));
            went(t, l[5], To::Tapped);
            went(t, l[4], To::Hand);
            assert_eq!(revealed(t), vec!["Forest", "Snow-Covered Forest"]);
            // The other way round.
            let mut t = TestGame::new(2);
            let l = claim(&mut t, n, &[4, 5], Some(4));
            went(&t, l[4], To::Tapped);
            went(&t, l[5], To::Hand);
            // One card found is the "one" put onto the battlefield.
            let mut t = TestGame::new(2);
            let l = claim(&mut t, n, &[4], None);
            went(&t, l[4], To::Tapped);
            assert_eq!(t.hand_size(P0), 0);
            let mut t = TestGame::new(2);
            claim(&mut t, n, &[], None);
            assert_eq!((t.hand_size(P0), lands_of(&t, P0)), (0, 3));
        }),
        // "Search your library for up to two basic land cards and reveal them. Put one into
        // your hand and the other into your graveyard. Then shuffle."
        ("Fork in the Road", |t, n| {
            fn fork(
                t: &mut TestGame,
                n: &str,
                find: &[usize],
                hand: Option<usize>,
            ) -> Vec<ObjectId> {
                let l = lib(
                    t,
                    &["Scrubland", "Grizzly Bears", "Plains", "Swamp", "Island"],
                );
                let es: Vec<Entity> = find.iter().map(|i| obj(l[*i])).collect();
                t.answer_choose(P0, &es);
                if let Some(h) = hand {
                    t.answer_choose(P0, &[obj(l[h])]);
                }
                cast_resolve(t, P0, n, &[]);
                sought(t, &l[2..], 2);
                assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
                l
            }
            let l = fork(t, n, &[3, 4], Some(4));
            assert_eq!(split_choice(t), Some(vec![obj(l[3]), obj(l[4])]));
            went(t, l[4], To::Hand);
            went(t, l[3], To::Yard);
            assert_eq!(revealed(t), vec!["Island", "Swamp"]);
            let mut t = TestGame::new(2);
            let l = fork(&mut t, n, &[3, 4], Some(3));
            went(&t, l[3], To::Hand);
            went(&t, l[4], To::Yard);
            // One card found is the "one" put into the hand.
            let mut t = TestGame::new(2);
            let l = fork(&mut t, n, &[3], None);
            went(&t, l[3], To::Hand);
            assert_eq!(t.graveyard_size(P0), 1, "Fork in the Road alone");
            let mut t = TestGame::new(2);
            fork(&mut t, n, &[], None);
            assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (0, 1));
        }),
    ]);
}

#[test]
fn vg5_search_up_to_x_basic_lands() {
    cr!("701.23a", "701.23b", "701.24a", "205.4c", "107.3c");
    const YES: [&str; 5] = [
        "Plains",
        "Swamp",
        "Island",
        "Snow-Covered Forest",
        "Mountain",
    ];
    const NO: [&str; 3] = ["Scrubland", "Desert", "Grizzly Bears"];
    cases(&[
        // "Search your library for up to X basic land cards, where X is the greatest power
        // among creatures you control. Put those cards onto the battlefield tapped, then
        // shuffle."
        ("Traverse the Outlands", |t, n| {
            t.battlefield(P0, "Llanowar Elves"); // 1/1
            t.battlefield(P0, "Hill Giant"); // 3/3
            t.battlefield(P0, "Wall of Stone"); // 0/8
            t.battlefield(P0, "Consulate Dreadnought"); // 7/11, but not a creature
            t.battlefield(P1, "Craw Wurm"); // 6/4
            find(t, n, &YES, &NO, &[1, 2, 3], 3, To::Tapped, false);
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Hill Giant");
            find(&mut t, n, &YES, &NO, &[4], 3, To::Tapped, false);
            find_none(n, &YES, 3, |t| {
                t.battlefield(P0, "Hill Giant");
            });
            // No creatures: X is 0, but the library is searched and shuffled.
            let mut t = TestGame::new(2);
            t.battlefield(P1, "Craw Wurm");
            let l = lib(&mut t, &YES);
            cast_resolve(&mut t, P0, n, &[]);
            assert!(l.iter().all(|i| t.zone(*i) == Zone::Library(P0)));
            assert_eq!(shuffles(&t, P0), 1);
        }),
        // "Search your library for up to X basic land cards, where X is the number of tapped
        // creatures you control, put those cards onto the battlefield tapped, then shuffle."
        ("Harvest Season", |t, n| {
            fn tap(t: &mut TestGame, p: PlayerId, c: &str) {
                let id = t.battlefield(p, c);
                t.g.objects[id.0 as usize].tapped = true;
            }
            tap(t, P0, "Hill Giant");
            tap(t, P0, "Llanowar Elves");
            t.battlefield(P0, "Grizzly Bears"); // untapped
            tap(t, P0, "Sol Ring");
            tap(t, P1, "Hill Giant");
            find(t, n, &YES, &NO, &[2, 3], 2, To::Tapped, false);
            let mut t = TestGame::new(2);
            tap(&mut t, P0, "Hill Giant");
            tap(&mut t, P0, "Llanowar Elves");
            find(&mut t, n, &YES, &NO, &[4], 2, To::Tapped, false);
            find_none(n, &YES, 1, |t| {
                tap(t, P0, "Hill Giant");
            });
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Hill Giant");
            let l = lib(&mut t, &YES);
            cast_resolve(&mut t, P0, n, &[]);
            assert!(l.iter().all(|i| t.zone(*i) == Zone::Library(P0)), "X is 0");
            assert_eq!(shuffles(&t, P0), 1);
        }),
        // "Search your library for up to X basic land cards, where X is the number of
        // creatures attacking you, put those cards onto the battlefield tapped, then
        // shuffle. / Prevent all combat damage that would be dealt this turn."
        ("Jaheira's Respite", |t, n| {
            cr!("508.1b");
            *t = TestGame::new(3);
            let pw = t.battlefield(P0, "Ajani Goldmane");
            t.set_step(P1, Step::PrecombatMain);
            let a: Vec<ObjectId> = (0..5).map(|_| t.battlefield(P1, "Hill Giant")).collect();
            t.battlefield(P1, "Hill Giant"); // stays home
                                             // Two attack P0, two P2 and one P0's planeswalker.
            let atk = [
                (a[0], pl(P0)),
                (a[1], pl(P0)),
                (a[2], pl(P2)),
                (a[3], pl(P2)),
                (a[4], obj(pw)),
            ];
            declare(t, &atk);
            t.advance_to(P1, Step::DeclareAttackers);
            find(t, n, &YES, &NO, &[2, 3], 2, To::Tapped, false);
            // Only combat damage is prevented.
            cast_resolve(t, P1, "Shock", &[pl(P0)]);
            t.advance_to(P1, Step::EndOfCombat);
            t.resolve_all();
            assert_eq!(
                (t.life(P0), t.life(P2)),
                (18, 20),
                "combat damage prevented"
            );
            assert_eq!(t.counters(pw, "loyalty"), 4, "to a planeswalker too");
            // "This turn": not in P0's next turn.
            t.advance_to(P2, Step::PrecombatMain);
            t.advance_to(P0, Step::PrecombatMain);
            let mine = t.battlefield(P0, "Hill Giant");
            attack_p1(t, &[mine]);
            assert_eq!(t.life(P1), 17);
            // Fewer than X.
            fn attacked(t: &mut TestGame) {
                t.set_step(P1, Step::PrecombatMain);
                let a: Vec<_> = (0..3)
                    .map(|_| (t.battlefield(P1, "Hill Giant"), pl(P0)))
                    .collect();
                declare(t, &a);
                t.advance_to(P1, Step::DeclareAttackers);
            }
            let mut t = TestGame::new(2);
            attacked(&mut t);
            find(&mut t, n, &YES, &NO, &[4], 3, To::Tapped, false);
            find_none(n, &YES, 3, attacked);
        }),
    ]);
}
