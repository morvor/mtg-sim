//! Structure-coverage tests (item `verified-gap-5`): spells and abilities that search
//! their controller's library (CR 701.23), most as one mode of a modal spell whose other
//! modes are checked too. Every search is checked with the exact set of cards offered — a
//! decoy for each word of the filter — how many could be taken, where the cards went (and
//! tapped or not), whether they were revealed, and the shuffle; and once finding nothing,
//! which a search for cards with a stated quality allows (CR 701.23b).

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_return_b::*;
use super::vg5_return_b2::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// How many times `p`'s library was shuffled this turn.
pub fn shuffles(t: &TestGame, p: PlayerId) -> usize {
    t.g.turn_events
        .iter()
        .filter(|e| matches!(e, Event::Shuffled { player } if *player == p))
        .count()
}

/// The last choice of cards found in a search made by `p`.
pub fn found(t: &TestGame, p: PlayerId) -> (Vec<Entity>, u32, u32) {
    choices(t, p, "search").pop().expect("no search")
}

/// Where a search puts the cards.
#[derive(Clone, Copy, PartialEq)]
pub enum To {
    Hand,
    Tapped,
    Untapped,
}

/// What a search of P0's library must be: `yes` are the cards it offers, `no` other cards
/// of the library it doesn't, `take` how many of `yes` (from the last) to take, at most
/// `max`.
pub struct Search {
    pub yes: &'static [&'static str],
    pub no: &'static [&'static str],
    pub take: usize,
    pub max: u32,
    pub to: To,
    pub reveal: bool,
}

/// "a basic land card".
pub const BASIC: Search = Search {
    yes: &["Forest", "Wastes", "Snow-Covered Island"],
    no: &["Tropical Island", "Grizzly Bears", "Sol Ring"],
    take: 1,
    max: 1,
    to: To::Hand,
    reveal: true,
};

/// Runs `play` (which casts the spell or activates the ability, and resolves it) twice,
/// each time in a game made by `setup`: taking cards as `s` says, and finding none.
/// Checks the search; returns the first game and the cards taken.
pub fn searches(
    s: &Search,
    setup: impl Fn(&mut TestGame),
    play: impl Fn(&mut TestGame),
) -> (TestGame, Vec<ObjectId>) {
    let run = |take: usize| {
        let mut t = TestGame::new(2);
        setup(&mut t);
        let yes = lib(&mut t, P0, s.yes);
        let no = lib(&mut t, P0, s.no);
        let theirs = lib(&mut t, P1, s.yes);
        let taken = yes[yes.len() - take..].to_vec();
        t.answer_choose(P0, &objs(&taken));
        play(&mut t);
        assert_eq!(choices(&t, P0, "search").len(), 1, "one search");
        let (o, lo, hi) = found(&t, P0);
        same_set(&o, &objs(&yes), "the cards that can be found");
        assert_eq!((lo, hi), (0, s.max), "how many can be found");
        match s.to {
            To::Hand => moved(&t, &taken, Zone::Hand(P0)),
            To::Tapped => entered(&t, &taken, P0, true),
            To::Untapped => entered(&t, &taken, P0, false),
        }
        for id in yes.iter().chain(&no).chain(&theirs) {
            let took = taken.contains(id);
            assert_eq!(was_revealed(&t, *id), took && s.reveal, "revealed");
            if !took {
                stayed(&t, &[*id]);
            }
        }
        assert_eq!((shuffles(&t, P0), shuffles(&t, P1)), (1, 0), "shuffled");
        (t, taken)
    };
    run(0);
    run(s.take)
}

/// A modal spell's search mode: `searches` with the spell `n` cast choosing `mode`.
fn mode_searches(n: &'static str, mode: usize, s: &Search) -> (TestGame, Vec<ObjectId>) {
    searches(s, |_| {}, |t| cast_modes(t, n, &[mode], &[]))
}

/// "Return target [creature / permanent / ...] card from your graveyard to your hand" as
/// the mode `mode` of `n`: `yes` and `no` are cards in P0's graveyard.
fn mode_returns(n: &str, mode: usize, yes: &[&str], no: &[&str]) {
    let mut t = TestGame::new(2);
    let y: Vec<_> = yes.iter().map(|k| t.graveyard(P0, k)).collect();
    let d: Vec<_> = no.iter().map(|k| t.graveyard(P0, k)).collect();
    t.graveyard(P1, yes[0]);
    cast_modes(&mut t, n, &[mode], &[obj(y[0])]);
    slot(&t, 0, &y, (1, 1));
    moved(&t, &y[..1], Zone::Hand(P0));
    stayed(&t, &y[1..]);
    stayed(&t, &d);
    assert!(choices(&t, P0, "search").is_empty(), "only the chosen mode");
    assert_eq!(shuffles(&t, P0), 0);
}

#[test]
fn choose_a_basic_land_search_or_another_mode() {
    cr!("700.2a", "608.2c", "701.23a", "701.23b", "701.24a", "205.4c");
    cases(&[
        // "Choose one — / • Search your library for a basic land card, reveal it, put it
        // into your hand, then shuffle. / • Proliferate."
        ("Thirsting Roots", |t, n| {
            cr!("701.34a");
            mode_searches("Thirsting Roots", 0, &BASIC);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Hill Giant");
            plus(t, a);
            plus(t, b);
            t.g.add_counters(pl(P1), "poison", 1, None);
            t.answer_choose(P0, &[obj(a), pl(P1)]);
            cast_modes(t, n, &[1], &[]);
            let with = [obj(a), obj(b), pl(P1)];
            same_set(&last_offered(t), &with, "what has a counter");
            assert_eq!((t.counters(a, "+1/+1"), t.counters(b, "+1/+1")), (2, 1));
            assert_eq!(t.g.player(P1).counters.get("poison"), Some(&2));
            assert_eq!(shuffles(t, P0), 0, "only the chosen mode");
        }),
        // "Choose one — / • Search your library for a basic land card, reveal it, put it
        // into your hand, then shuffle. / • Return target creature card from your graveyard
        // to your hand. / • Target creature gains flying until end of turn."
        ("Evolution Charm", |t, n| {
            mode_searches("Evolution Charm", 0, &BASIC);
            mode_returns(
                n,
                1,
                &["Grizzly Bears", "Ornithopter"],
                &["Forest", "Sol Ring", "Shock"],
            );
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            cast_modes(t, n, &[2], &[obj(a)]);
            slot(t, 0, &[a, b], (1, 1));
            works(t, a, &[KeywordKind::Flying]);
            assert!(!kw(t, b, KeywordKind::Flying));
            assert_eq!(shuffles(t, P0), 0);
            after_turn(t);
            assert!(!kw(t, a, KeywordKind::Flying), "until end of turn");
        }),
        // "Choose one — / • Search your library for a basic land card, reveal it, put it
        // into your hand, then shuffle. / • Target creature gets +2/+2 until end of turn."
        ("Go Forth", |t, n| {
            mode_searches("Go Forth", 0, &BASIC);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            cast_modes(t, n, &[1], &[obj(a)]);
            slot(t, 0, &[a, b], (1, 1));
            assert_eq!((pt(t, a), pt(t, b)), ((4, 4), (3, 3)));
            assert_eq!(shuffles(t, P0), 0);
            after_turn(t);
            assert_eq!(pt(t, a), (2, 2), "until end of turn");
        }),
        // "Choose one — / • Search your library for a basic land card, reveal it, put it
        // into your hand, then shuffle. / • Target creature you control fights target
        // creature you don't control."
        ("Bushwhack", |t, n| {
            cr!("701.14a");
            mode_searches("Bushwhack", 0, &BASIC);
            let a = t.battlefield(P0, "Giant Spider");
            let a2 = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Hill Giant");
            let b2 = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[1], &[obj(a), obj(b)]);
            slot(t, 0, &[a, a2], (1, 1));
            slot(t, 1, &[b, b2], (1, 1));
            // Giant Spider is 2/4, Hill Giant 3/3.
            assert_eq!((damage(t, a), damage(t, b)), (3, 2));
            assert_eq!((damage(t, a2), damage(t, b2)), (0, 0));
            assert_eq!(shuffles(t, P0), 0);
        }),
        // "Choose one — / • Journey On — Search your library for up to two basic land
        // cards, reveal them, put them into your hand, then shuffle. / • Make Camp — Return
        // target permanent card from your graveyard to your hand."
        ("You Happen On a Glade", |_, n| {
            let two = Search {
                take: 2,
                max: 2,
                ..BASIC
            };
            mode_searches("You Happen On a Glade", 0, &two);
            // One of the up to two.
            mode_searches("You Happen On a Glade", 0, &Search { max: 2, ..BASIC });
            mode_returns(
                n,
                1,
                &[
                    "Forest",
                    "Grizzly Bears",
                    "Glorious Anthem",
                    "Invasion of Segovia",
                ],
                &["Shock", "Divination"],
            );
        }),
        // "Choose one — / • Search your library for a basic Forest card, put that card onto
        // the battlefield tapped, then shuffle. / • Return target Cave card from your
        // graveyard to the battlefield tapped."
        ("Glimpse the Core", |t, n| {
            mode_searches("Glimpse the Core", 0, &BASIC_FOREST);
            let a = t.graveyard(P0, "Captivating Cave");
            let b = t.graveyard(P0, "Hidden Nursery");
            let d = t.graveyard(P0, "Forest");
            t.graveyard(P1, "Captivating Cave");
            cast_modes(t, n, &[1], &[obj(a)]);
            slot(t, 0, &[a, b], (1, 1));
            entered(t, &[a], P0, true);
            stayed(t, &[b, d]);
            assert_eq!(shuffles(t, P0), 0);
        }),
    ]);
}

/// "Search your library for a basic Forest card, put that card onto the battlefield tapped,
/// then shuffle."
const BASIC_FOREST: Search = Search {
    yes: &["Forest", "Snow-Covered Forest"],
    no: &["Tropical Island", "Island", "Grizzly Bears"],
    take: 1,
    max: 1,
    to: To::Tapped,
    reveal: false,
};

/// "Search your library for a basic land card, put it onto the battlefield tapped, then
/// shuffle."
const BASIC_TAPPED: Search = Search {
    to: To::Tapped,
    reveal: false,
    ..BASIC
};

#[test]
fn search_your_library_for_a_land_card() {
    cr!("608.2c", "701.23a", "701.23b", "701.23e", "701.24a", "205.4c");
    cases(&[
        // "Search your library for a basic Forest card, put that card onto the battlefield
        // tapped, then shuffle. / Learn."
        ("Field Trip", |t, n| {
            cr!("701.48a");
            let c = |t: &mut TestGame| {
                cast_resolve(t, P0, "Field Trip", &[]);
            };
            searches(&BASIC_FOREST, |_| {}, c);
            // Learning a Lesson after it.
            let l = t.place_def(P0, card("Containment Breach"), Zone::Outside(P0));
            let other = t.place_def(P0, card("Shock"), Zone::Outside(P0));
            let h = t.hand(P0, "Hill Giant");
            let f = lib(t, P0, &["Forest"]);
            t.answer_choose(P0, &objs(&f));
            // Nothing, discard and draw, or the Lesson.
            t.answer(P0, DecisionKind::Option, Answer::Index(2));
            cast_resolve(t, P0, n, &[]);
            assert_eq!(last_options(t).len(), 3);
            entered(t, &f, P0, true);
            assert_eq!(t.zone(l), Zone::Hand(P0));
            stayed(t, &[other, h]);
            // Discarding a card to draw one instead.
            let size = t.library_size(P0);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            t.answer_choose(P0, &[obj(h)]);
            cast_resolve(t, P0, n, &[]);
            moved(t, &[h], Zone::Graveyard(P0));
            assert_eq!((t.hand_size(P0), t.library_size(P0)), (2, size - 1));
        }),
        // Flower ({G/W}): "Search your library for a basic Forest or Plains card, reveal
        // it, put it into your hand, then shuffle."
        ("Flower // Flourish", |_, _| {
            let s = Search {
                yes: &[
                    "Forest",
                    "Snow-Covered Forest",
                    "Snow-Covered Plains",
                    "Plains",
                ],
                no: &["Savannah", "Island", "Grizzly Bears"],
                ..BASIC
            };
            for land in ["Forest", "Plains"] {
                let (t, _) = searches(
                    &s,
                    |t| {
                        t.battlefield(P0, land);
                    },
                    |t| {
                        let c = t.hand(P0, "Flower // Flourish");
                        t.cast(P0, c)
                            .method(mtg_engine::object::CastMethod::Half(0))
                            .go();
                        t.resolve_all();
                    },
                );
                assert_eq!(lands_left(&t, P0), 0);
            }
        }),
        // "{1}{G}, Discard this card: Search your library for a basic land card, reveal it,
        // put it into your hand, then shuffle. You gain 3 life."
        ("Herd Migration", |t, n| {
            cr!("602.2b", "119.3");
            let go = |t: &mut TestGame| {
                let c = t.hand(P0, "Herd Migration");
                act(t, P0, c, "search", &[]).unwrap();
                moved(t, &[c], Zone::Graveyard(P0));
                assert_eq!(lands_left(t, P0), 0, "the cost");
                assert_eq!((t.life(P0), shuffles(t, P0)), (20, 0));
                t.resolve_all();
                assert_eq!((t.life(P0), t.life(P1)), (23, 20));
            };
            let two = |t: &mut TestGame| {
                t.battlefield(P0, "Forest");
                t.battlefield(P0, "Wastes");
            };
            searches(&BASIC, two, go);
            // Without the {1}.
            t.battlefield(P0, "Forest");
            let c = t.hand(P0, n);
            assert!(act(t, P0, c, "search", &[]).is_err());
            stayed(t, &[c]);
        }),
        // "Destroy target land. Search your library for a basic land card, put that card
        // onto the battlefield tapped, then shuffle."
        ("Frenzied Tilling", |t, n| {
            ruling!(
                "Frenzied Tilling",
                "you don’t have to find the card if you don’t want to"
            );
            destroy_a_land_and_search(n, &BASIC_TAPPED);
            ruling!(
                "Frenzied Tilling",
                "You won’t search your library for a basic land card."
            );
            let l = t.battlefield(P1, "Forest");
            lib(t, P0, BASIC.yes);
            cast_losing_target(t, n, l);
            assert!(choices(t, P0, "search").is_empty());
            assert_eq!(shuffles(t, P0), 0);
        }),
        // "Destroy target land. Search your library for a Forest card, put that card onto
        // the battlefield tapped, then shuffle."
        ("Mwonvuli Acid-Moss", |_, n| {
            let forest = Search {
                yes: &["Forest", "Snow-Covered Forest", "Tropical Island"],
                no: &["Island", "Treetop Village", "Llanowar Elves"],
                ..BASIC_TAPPED
            };
            destroy_a_land_and_search(n, &forest);
        }),
    ]);
}

/// Casts `n` ("Destroy target land. Search your library ...") at a nonbasic land P1
/// controls and P0 owns, beside other permanents; then at an indestructible land.
fn destroy_a_land_and_search(n: &str, s: &Search) {
    let (t, _) = searches(
        s,
        |_| {},
        |t| {
            let l = stolen(t, P0, "Savannah", P1);
            let other = t.battlefield(P1, "Forest");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(l)]);
            offers(t, &objs(&[l, other]), &objs(&[bear, ring]));
            moved(t, &[l], Zone::Graveyard(P0));
            stayed(t, &[other, bear, ring]);
        },
    );
    drop(t);
    // The search doesn't depend on the land being destroyed.
    let dm = |t: &mut TestGame| {
        let l = t.battlefield(P1, "Darksteel Citadel");
        cast_resolve(t, P0, n, &[obj(l)]);
        stayed(t, &[l]);
    };
    searches(s, |_| {}, dm);
}

#[test]
fn reap_and_sow_and_entwine() {
    cr!("700.2a", "702.42a", "702.42b", "701.8a", "701.23b");
    let n = "Reap and Sow";
    supported(n);
    // "Choose one — / • Destroy target land. / • Search your library for a land card, put
    // that card onto the battlefield, then shuffle." Entwine {1}{G}.
    let land = Search {
        yes: &["Forest", "Tropical Island", "Captivating Cave"],
        no: &["Grizzly Bears", "Sol Ring"],
        to: To::Untapped,
        ..BASIC_TAPPED
    };
    mode_searches("Reap and Sow", 1, &land);
    let mut t = TestGame::new(2);
    let l = t.battlefield(P1, "Tropical Island");
    let bear = t.battlefield(P1, "Grizzly Bears");
    cast_modes(&mut t, n, &[0], &[obj(l)]);
    offers(&t, &[obj(l)], &[obj(bear)]);
    moved(&t, &[l], Zone::Graveyard(P1));
    assert_eq!(shuffles(&t, P0), 0, "only the chosen mode");
    // Entwined, for {4}{G}{G}.
    let (t, _) = searches(
        &land,
        |t| {
            t.lands(P0, "Forest", 6);
        },
        |t| {
            let l = t.battlefield(P1, "Tropical Island");
            let c = t.hand(P0, n);
            t.cast(P0, c).kicked(true).target(l).go();
            assert_eq!(lands_left(t, P0), 0, "{{1}}{{G}} more");
            t.resolve_all();
            moved(t, &[l], Zone::Graveyard(P1));
        },
    );
    assert!(t.in_graveyard(P0, n));
}

#[test]
fn return_from_the_wilds_chooses_two() {
    cr!("700.2d", "608.2c", "701.23b", "111.10");
    let n = "Return from the Wilds";
    supported(n);
    // "Choose two — / • Search your library for a basic land card, put it onto the
    // battlefield tapped, then shuffle. / • Create a 1/1 white Human creature token. /
    // • Create a Food token."
    let human = |t: &TestGame| {
        let ts = tokens(t, P0, "Human");
        assert_eq!(ts.len(), 1);
        let o = t.obj_now(ts[0]);
        assert_eq!(t.pt(ts[0]), (1, 1));
        assert!(o.is(CardType::Creature));
        assert_eq!(o.chars.colors.iter().collect::<Vec<_>>(), [Color::White]);
    };
    let food = |t: &TestGame| tokens(t, P0, "Food");
    let (t, _) = searches(&BASIC_TAPPED, |_| {}, |t| cast_modes(t, n, &[0, 1], &[]));
    human(&t);
    assert_eq!(all_tokens(&t, P0).len(), 1);
    let (t, _) = searches(&BASIC_TAPPED, |_| {}, |t| cast_modes(t, n, &[0, 2], &[]));
    assert_eq!((food(&t).len(), all_tokens(&t, P0).len()), (1, 1));
    let mut t = TestGame::new(2);
    cast_modes(&mut t, n, &[1, 2], &[]);
    human(&t);
    assert_eq!((food(&t).len(), all_tokens(&t, P0).len()), (1, 2));
    assert!(all_tokens(&t, P1).is_empty());
    assert_eq!(shuffles(&t, P0), 0, "only the chosen modes");
    let asked = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseModes { min, max, .. } => Some((min, max)),
        _ => None,
    });
    assert_eq!(asked, Some((2, 2)));
    // "{2}, {T}, Sacrifice this token: You gain 3 life."
    let f = food(&t)[0];
    t.lands(P0, "Wastes", 2);
    act(&mut t, P0, f, "gain 3 life", &[]).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), food(&t).len()), (23, 0));
}

#[test]
fn choose_one_or_both_with_a_search() {
    cr!("700.2d", "608.2c", "701.23b", "701.24a");
    cases(&[
        // "Choose one or both — / • Search your library for an artifact card, reveal it,
        // put it into your hand, then shuffle. / • Return target artifact card from your
        // graveyard to your hand."
        ("Scour for Scrap", |_, n| {
            let artifact = Search {
                yes: &["Sol Ring", "Ornithopter", "Darksteel Citadel"],
                no: &["Grizzly Bears", "Glorious Anthem", "Forest"],
                ..BASIC
            };
            mode_searches("Scour for Scrap", 0, &artifact);
            mode_returns(
                n,
                1,
                &["Sol Ring", "Ornithopter"],
                &["Grizzly Bears", "Glorious Anthem"],
            );
            searches(
                &artifact,
                |_| {},
                |t| {
                    let g = t.graveyard(P0, "Welding Jar");
                    cast_modes(t, "Scour for Scrap", &[0, 1], &[obj(g)]);
                    moved(t, &[g], Zone::Hand(P0));
                },
            );
        }),
        // "Choose one or both — / • ~ deals 3 damage to each creature. / • Destroy target
        // land. Its controller may search their library for a basic land card, put it onto
        // the battlefield tapped, then shuffle."
        ("Avengers Disassembled", |t, n| {
            cr!("120.6", "701.8a");
            let a = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Giant Spider");
            let c = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P1, "Ajani Goldmane");
            let l = t.battlefield(P1, "Tropical Island");
            cast_modes(t, n, &[0], &[]);
            assert_eq!((damage(t, a), damage(t, b)), (3, 3));
            assert_eq!(t.zone(c), Zone::Graveyard(P1));
            assert_eq!(
                (t.life(P0), t.life(P1), t.counters(w, "loyalty")),
                (20, 20, 4)
            );
            stayed(t, &[l]);
            their_basic_search(|t, search| {
                let l = stolen(t, P0, "Tropical Island", P1);
                let b = t.battlefield(P0, "Giant Spider");
                t.answer_yes(P1, search);
                cast_modes(t, n, &[1], &[obj(l)]);
                offers(t, &[obj(l)], &[obj(b)]);
                moved(t, &[l], Zone::Graveyard(P0));
                assert_eq!(damage(t, b), 0, "only the chosen mode");
            });
            their_basic_search(|t, search| {
                let l = t.battlefield(P1, "Tropical Island");
                let b = t.battlefield(P0, "Giant Spider");
                t.answer_yes(P1, search);
                cast_modes(t, n, &[0, 1], &[obj(l)]);
                moved(t, &[l], Zone::Graveyard(P1));
                assert_eq!(damage(t, b), 3, "both");
            });
        }),
    ]);
}

/// Runs `play` with P1 searching their library for a basic land card, finding one, finding
/// none, and declining to search. The land enters tapped under P1's control, unrevealed,
/// and P1 shuffles if they searched.
fn their_basic_search(play: impl Fn(&mut TestGame, bool)) {
    for (search, take) in [(true, 1), (true, 0), (false, 0)] {
        let mut t = TestGame::new(2);
        let yes = lib(&mut t, P1, BASIC.yes);
        let no = lib(&mut t, P1, BASIC.no);
        let mine = lib(&mut t, P0, BASIC.yes);
        t.answer_choose(P1, &objs(&yes[..take]));
        play(&mut t, search);
        assert_eq!(yes_nos(&t, P1), 1, "its controller may search");
        assert_eq!(yes_nos(&t, P0), 0);
        if search {
            let (o, lo, hi) = found(&t, P1);
            same_set(&o, &objs(&yes), "a basic land card");
            assert_eq!((lo, hi), (0, 1));
        } else {
            assert!(choices(&t, P1, "search").is_empty(), "declined");
        }
        entered(&t, &yes[..take], P1, true);
        stayed(&t, &yes[take..]);
        stayed(&t, &no);
        stayed(&t, &mine);
        assert!(yes.iter().all(|i| !was_revealed(&t, *i)));
        assert_eq!((shuffles(&t, P1), shuffles(&t, P0)), (search as usize, 0));
    }
}

#[test]
fn erode_lets_the_controller_search() {
    cr!("608.2c", "701.8a", "701.23b", "110.2a");
    let n = "Erode";
    supported(n);
    // "Destroy target creature or planeswalker. Its controller may search their library for
    // a basic land card, put it onto the battlefield tapped, then shuffle."
    their_basic_search(|t, search| {
        let a = stolen(t, P0, "Hill Giant", P1);
        let w = t.battlefield(P1, "Ajani Goldmane");
        let r = t.battlefield(P1, "Sol Ring");
        let l = t.battlefield(P1, "Forest");
        t.answer_yes(P1, search);
        cast_resolve(t, P0, n, &[obj(a)]);
        slot(t, 0, &[a, w], (1, 1));
        moved(t, &[a], Zone::Graveyard(P0));
        stayed(t, &[w, r, l]);
    });
    their_basic_search(|t, search| {
        let w = t.battlefield(P1, "Ajani Goldmane");
        t.answer_yes(P1, search);
        cast_resolve(t, P0, n, &[obj(w)]);
        moved(t, &[w], Zone::Graveyard(P1));
    });
    ruling!("Erode", "No player will search their library.");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Hill Giant");
    cast_losing_target(&mut t, n, a);
    assert_eq!(yes_nos(&t, P1), 0);
    assert_eq!(shuffles(&t, P1), 0);
}
