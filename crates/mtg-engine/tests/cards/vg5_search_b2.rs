//! Structure-coverage tests (item `verified-gap-5`): searches for any card ("a card",
//! "three cards": a quantity, which must be found, CR 701.23d), for cards with a given
//! name, in several zones ("your library and/or graveyard": the library is shuffled only
//! if it was searched), and searches of an opponent's or a target player's library. Each
//! case checks who chose among which cards, how many, where they went and under whose
//! control, whether they were revealed, and whose library was shuffled.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_return_b::*;
use super::vg5_return_b2::*;
use super::vg5_search_b::*;
use super::vg5_search_c::searches_as_told;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The library of `p` as entities.
fn library(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    objs(&t.g.player(p).library.clone())
}

/// Asserts none of `ids` was revealed this turn.
fn unrevealed(t: &TestGame, ids: &[ObjectId]) {
    assert!(ids.iter().all(|i| !was_revealed(t, *i)), "not revealed");
}

/// `p`'s hand as entities.
fn hand_of(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    objs(&hand_ids(t, p))
}

#[test]
fn search_for_any_cards() {
    cr!("608.2c", "701.23d", "701.23e", "701.24a");
    cases(&[
        // "{T}, Sacrifice three Clues: Search your library for a card, put that card into
        // your hand, then shuffle."
        ("Tamiyo's Journal", |t, n| {
            cr!("602.2b", "701.21a");
            ruling!(
                "Tamiyo's Journal",
                "If an effect refers to a Clue, it means any Clue artifact, not just a Clue artifact token."
            );
            let j = t.battlefield(P0, n);
            let wrench = t.battlefield(P0, "Wrench");
            let note = t.battlefield(P0, "Ransom Note");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Wrench");
            let c = lib(t, P0, &["Shock", "Forest"]);
            assert!(act(t, P0, j, "search", &[]).is_err(), "two Clues");
            assert!(!tapped(t, j));
            etb(t, P0, "Thraben Inspector");
            let clue = tokens(t, P0, "Clue")[0];
            let extra = t.battlefield(P0, "Ransom Note");
            t.clear_answers();
            t.answer_choose(P0, &objs(&[wrench, note, clue]));
            t.answer_choose(P0, &[obj(c[1])]);
            act(t, P0, j, "search", &[]).unwrap();
            let (o, lo, hi) = last_choice(t, P0);
            same_set(&o, &objs(&[wrench, note, clue, extra]), "Clues you control");
            assert_eq!((lo, hi), (3, 3));
            assert!(tapped(t, j));
            moved(t, &[wrench, note], Zone::Graveyard(P0));
            assert!(tokens(t, P0, "Clue").is_empty());
            stayed(t, &[ring, theirs, extra, j]);
            let all = library(t, P0);
            t.resolve_all();
            let (o, lo, hi) = found(t, P0);
            same_set(&o, &all, "a card");
            assert_eq!((lo, hi), (1, 1), "a card must be found");
            moved(t, &[c[1]], Zone::Hand(P0));
            unrevealed(t, &c);
            assert_eq!(shuffles(t, P0), 1);
            // It's tapped now, whatever Clues there are.
            t.lands(P0, "Wastes", 1);
            for _ in 0..3 {
                t.battlefield(P0, "Ransom Note");
            }
            assert!(act(t, P0, j, "search", &[]).is_err());
        }),
        // "Discard your hand. Search your library for three cards, put them into your hand,
        // then shuffle."
        ("Behold the Beyond", |t, n| {
            cr!("701.9a");
            let h = [t.hand(P0, "Hill Giant"), t.hand(P0, "Forest")];
            let theirs = t.hand(P1, "Forest");
            let c = lib(t, P0, &["Shock", "Forest", "Sol Ring", "Craw Wurm"]);
            let all = library(t, P0);
            t.answer_choose(P0, &objs(&c[1..]));
            cast_resolve(t, P0, n, &[]);
            let (o, lo, hi) = found(t, P0);
            same_set(&o, &all, "any cards");
            assert_eq!((lo, hi), (3, 3));
            moved(t, &h, Zone::Graveyard(P0));
            moved(t, &c[1..], Zone::Hand(P0));
            stayed(t, &[theirs, c[0]]);
            assert_eq!(t.hand_size(P0), 3, "the hand was discarded first");
            unrevealed(t, &c);
            assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
        }),
        // "Choose one — / • Search your library for a card, put it into your hand, then
        // shuffle. / • Put a card you own from outside the game into your hand."
        ("Mastermind's Acquisition", |t, n| {
            cr!("700.2a", "400.11b");
            let c = lib(t, P0, &["Shock", "Forest"]);
            let side = t.place_def(P0, card("Sol Ring"), Zone::Outside(P0));
            let side2 = t.place_def(P0, card("Swamp"), Zone::Outside(P0));
            t.place_def(P1, card("Sol Ring"), Zone::Outside(P1));
            let all = library(t, P0);
            t.answer_choose(P0, &[obj(c[1])]);
            cast_modes(t, n, &[0], &[]);
            let (o, lo, hi) = found(t, P0);
            same_set(&o, &all, "a card in your library");
            assert_eq!((lo, hi), (1, 1));
            moved(t, &[c[1]], Zone::Hand(P0));
            unrevealed(t, &c);
            assert_eq!(shuffles(t, P0), 1);
            stayed(t, &[side, side2]);
            ruling!(
                "Mastermind's Acquisition",
                "In a tournament event, a card you choose from outside the game must come from your sideboard."
            );
            t.answer_choose(P0, &[obj(side2)]);
            cast_modes(t, n, &[1], &[]);
            let (o, lo, hi) = last_choice(t, P0);
            same_set(&o, &objs(&[side, side2]), "cards you own outside the game");
            assert_eq!((lo, hi), (1, 1), "it isn't a search: a card must be chosen");
            moved(t, &[side2], Zone::Hand(P0));
            stayed(t, &[side]);
            assert_eq!(shuffles(t, P0), 1, "only the chosen mode");
            assert_eq!(t.hand_size(P0), 2);
        }),
        // Spree. "+ {2} — Search your library for a card, then shuffle and put that card on
        // top. / + {B}{B} — Target player draws three cards and loses 3 life." {B}.
        ("Insatiable Avarice", |t, n| {
            cr!("702.172a", "701.24b", "601.2f");
            let c = lib(t, P0, &["Shock", "Forest", "Craw Wurm"]);
            let all = library(t, P0);
            t.lands(P0, "Swamp", 2);
            let s = t.hand(P0, n);
            assert!(t.cast(P0, s).modes(&[0]).try_go().is_err(), "{{2}} more");
            t.clear_answers();
            t.lands(P0, "Swamp", 1);
            t.answer_choose(P0, &[obj(c[2])]);
            t.cast(P0, s).modes(&[0]).go();
            t.resolve_all();
            assert_eq!(lands_left(t, P0), 0);
            let (o, lo, hi) = found(t, P0);
            same_set(&o, &all, "a card");
            assert_eq!((lo, hi), (1, 1));
            assert_eq!(top(t, P0), c[2], "on top, the same object");
            assert_eq!((t.library_size(P0), t.hand_size(P0)), (33, 0));
            assert_eq!(shuffles(t, P0), 1);
            unrevealed(t, &c);
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            // The other mode.
            let mut t2 = TestGame::new(2);
            t2.lands(P0, "Swamp", 3);
            let s = t2.hand(P0, n);
            t2.cast(P0, s).modes(&[1]).target(P1).go();
            same_set(&offered(&t2), &[pl(P0), pl(P1)], "target player");
            assert_eq!(lands_left(&t2, P0), 0);
            t2.resolve_all();
            assert_eq!((t2.hand_size(P0), t2.hand_size(P1)), (0, 3));
            assert_eq!((t2.life(P0), t2.life(P1)), (20, 17));
            assert_eq!(shuffles(&t2, P0), 0);
            // Both, in the order written: the card found is drawn.
            ruling!(
                "Insatiable Avarice",
                "you always follow the instructions in the order they are written."
            );
            let mut t3 = TestGame::new(2);
            let c = lib(&mut t3, P0, &["Shock", "Forest", "Craw Wurm"]);
            t3.lands(P0, "Swamp", 4);
            let s = t3.hand(P0, n);
            assert!(t3.cast(P0, s).modes(&[0, 1]).target(P0).try_go().is_err());
            t3.clear_answers();
            t3.lands(P0, "Swamp", 1);
            t3.answer_choose(P0, &[obj(c[2])]);
            t3.cast(P0, s).modes(&[0, 1]).target(P0).go();
            t3.resolve_all();
            moved(&t3, &[c[2]], Zone::Hand(P0));
            assert_eq!((t3.hand_size(P0), t3.life(P0), t3.life(P1)), (3, 17, 20));
        }),
        // "Reveal a card from your hand. Search your library for a card with the same name
        // as that card, reveal it, put it into your hand, then shuffle. / Hellbent — If you
        // have no cards in hand, instead search your library for a card, put it into your
        // hand, then shuffle."
        ("Infernal Tutor", |t, n| {
            cr!("201.2a", "701.23b", "701.20a");
            for find in [true, false] {
                *t = TestGame::new(2);
                let h = [t.hand(P0, "Shock"), t.hand(P0, "Forest")];
                let c = lib(t, P0, &["Shock", "Forest", "Shock", "Sol Ring"]);
                lib(t, P1, &["Shock"]);
                t.answer_choose(P0, &[obj(h[0])]);
                t.answer_choose(P0, &objs(&c[2..2 + find as usize]));
                cast_resolve(t, P0, n, &[]);
                let (o, lo, hi) = choices(t, P0, "").remove(0);
                same_set(&o, &objs(&h), "a card from your hand");
                assert_eq!((lo, hi), (1, 1));
                assert!(was_revealed(t, h[0]) && !was_revealed(t, h[1]));
                let (o, lo, hi) = found(t, P0);
                same_set(&o, &objs(&[c[0], c[2]]), "the same name");
                assert_eq!((lo, hi), (0, 1));
                stayed(t, &[h[0], h[1], c[0], c[1], c[3]]);
                assert_eq!(was_revealed(t, c[2]), find);
                assert_eq!(t.hand_size(P0), 2 + find as usize);
                assert_eq!(t.zone(c[2]) == Zone::Hand(P0), find);
                assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
            }
            // Hellbent: the Tutor itself is on the stack, the opponent's hand doesn't count.
            let mut t2 = TestGame::new(2);
            t2.hand(P1, "Forest");
            let c = lib(&mut t2, P0, &["Shock", "Forest"]);
            let all = library(&t2, P0);
            t2.answer_choose(P0, &[obj(c[1])]);
            cast_resolve(&mut t2, P0, n, &[]);
            assert_eq!(choices(&t2, P0, "").len(), 1, "instead");
            let (o, lo, hi) = found(&t2, P0);
            same_set(&o, &all, "any card");
            assert_eq!((lo, hi), (1, 1));
            moved(&t2, &[c[1]], Zone::Hand(P0));
            unrevealed(&t2, &c);
            assert_eq!(shuffles(&t2, P0), 1);
        }),
        // "Exile target nonland card from your graveyard. Search your library for any
        // number of cards with the same name as that card, reveal them, put them into your
        // hand, then shuffle."
        ("Secret Salvage", |_, n| {
            cr!("201.2a", "701.23b");
            for k in [0, 2] {
                let mut t = TestGame::new(2);
                let s = t.graveyard(P0, "Shock");
                let b = t.graveyard(P0, "Grizzly Bears");
                t.graveyard(P0, "Forest");
                t.graveyard(P1, "Shock");
                let c = lib(&mut t, P0, &["Shock", "Shock", "Shock", "Grizzly Bears"]);
                lib(&mut t, P1, &["Shock"]);
                t.answer_choose(P0, &objs(&c[..k]));
                cast_resolve(&mut t, P0, n, &[obj(s)]);
                slot(&t, 0, &[s, b], (1, 1));
                moved(&t, &[s], Zone::Exile);
                let (o, lo, hi) = found(&t, P0);
                same_set(&o, &objs(&c[..3]), "the same name");
                assert_eq!((lo, hi), (0, 3), "any number");
                moved(&t, &c[..k], Zone::Hand(P0));
                assert!(c[..k].iter().all(|i| was_revealed(&t, *i)));
                unrevealed(&t, &c[k..]);
                stayed(&t, &c[k..]);
                assert_eq!((shuffles(&t, P0), shuffles(&t, P1)), (1, 0));
            }
        }),
        // {X}{G}{G}: "Each player may search their library for up to X creature cards,
        // reveal those cards, put them into their hand, then shuffle."
        ("Weird Harvest", |_, n| {
            cr!("701.23b", "101.4");
            for p1 in [true, false] {
                let mut t = TestGame::new(3);
                let names = [
                    "Grizzly Bears",
                    "Ornithopter",
                    "Hill Giant",
                    "Firdoch Core",
                    "Forest",
                ];
                let a = lib(&mut t, P0, &names);
                let b = lib(&mut t, P1, &names);
                let c = lib(&mut t, P2, &names);
                t.answer_yes(P0, true);
                t.answer_yes(P1, p1);
                t.answer_yes(P2, true);
                t.answer_choose(P0, &objs(&a[..2]));
                t.answer_choose(P1, &objs(&b[2..3]));
                t.answer_choose(P2, &[]);
                t.lands(P0, "Forest", 4);
                let s = t.hand(P0, n);
                t.cast(P0, s).x(2).go();
                assert_eq!(lands_left(&t, P0), 0);
                t.resolve_all();
                for (p, ids) in [(P0, &a), (P1, &b), (P2, &c)] {
                    if p == P1 && !p1 {
                        assert!(choices(&t, p, "search").is_empty(), "declined");
                        continue;
                    }
                    let (o, lo, hi) = found(&t, p);
                    same_set(&o, &objs(&ids[..3]), "their creature cards");
                    assert_eq!((lo, hi), (0, 2), "up to X");
                }
                moved(&t, &a[..2], Zone::Hand(P0));
                stayed(&t, &a[2..]);
                stayed(&t, &c);
                assert!(was_revealed(&t, a[0]) && was_revealed(&t, a[1]));
                unrevealed(&t, &a[2..]);
                assert_eq!(was_revealed(&t, b[2]), p1);
                assert_eq!(hand_of(&t, P1).len(), p1 as usize);
                let sh = [P0, P1, P2].map(|p| shuffles(&t, p));
                assert_eq!(sh, [1, p1 as usize, 1], "each who searched shuffles");
            }
        }),
    ]);
}

/// The answers for a "search ... library and/or graveyard" of `p`: whether to search the
/// library too, and the card to take.
fn both_zones(t: &mut TestGame, p: PlayerId, library: bool, take: &[ObjectId]) {
    t.answer_yes(p, library);
    t.answer_choose(p, &objs(take));
}

#[test]
fn search_your_library_and_or_graveyard() {
    cr!("608.2c", "701.23a", "701.23b", "701.24a", "201.2a");
    // With only their graveyard searched, a player must find a card there that matches.
    interp!("graveyard-match-must-be-found");
    cases(&[
        // "This spell costs {2} less to cast if a creature left the battlefield under your
        // control this turn. / Search your library and/or graveyard for an Ally creature
        // card, reveal it, and put it into your hand. If you search your library this way,
        // shuffle."
        ("Tale of Momo", |t, n| {
            cr!("601.2f");
            let setup = |t: &mut TestGame| {
                // Every creature type, but an artifact.
                t.graveyard(P0, "Firdoch Core");
                t.graveyard(P0, "Grizzly Bears");
                t.graveyard(P1, "Kyoshi Warrior Guard");
                let l = lib(t, P0, &["Reckless Cohort", "Firdoch Core", "Hill Giant"]);
                (l[0], t.graveyard(P0, "Kyoshi Warrior Guard"))
            };
            // From the library, from the graveyard with the library searched too, and from
            // the graveyard alone.
            for (library, from_library) in [(true, true), (true, false), (false, false)] {
                *t = TestGame::new(2);
                let (l, g) = setup(t);
                let take = if from_library { l } else { g };
                both_zones(t, P0, library, &[take]);
                cast_resolve(t, P0, n, &[]);
                let (o, lo, hi) = found(t, P0);
                let want = if library { vec![l, g] } else { vec![g] };
                same_set(&o, &objs(&want), "an Ally creature card");
                assert_eq!((lo, hi), (!library as u32, 1));
                moved(t, &[take], Zone::Hand(P0));
                assert!(was_revealed(t, take));
                assert_eq!(t.hand_size(P0), 1);
                assert_eq!((shuffles(t, P0), shuffles(t, P1)), (library as usize, 0));
            }
            // Exactly {W}.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, "Plains");
            let a = t2.battlefield(P0, "Grizzly Bears");
            let b = t2.battlefield(P1, "Grizzly Bears");
            let r = t2.battlefield(P0, "Sol Ring");
            t2.g.objects[r.0 as usize].tapped = true;
            let c = t2.hand(P0, n);
            kill(&mut t2, b);
            kill(&mut t2, r);
            assert!(t2.cast(P0, c).try_go().is_err(), "no creature of yours");
            // Leaving is enough: it needn't die.
            cast_resolve(&mut t2, P1, "Unsummon", &[obj(a)]);
            assert_eq!(t2.zone(a), Zone::Hand(P0));
            let mut later = TestGame::new(2);
            let a = later.battlefield(P0, "Grizzly Bears");
            let c2 = later.hand(P0, n);
            kill(&mut later, a);
            later.advance_to(P1, Step::Upkeep);
            later.advance_to(P0, Step::PrecombatMain);
            later.battlefield(P0, "Plains");
            assert!(later.cast(P0, c2).try_go().is_err(), "this turn");
            t2.cast(P0, c).go();
            assert_eq!(lands_left(&t2, P0), 0);
        }),
        // {X}{U}{R}: "Search your library and/or graveyard for an artifact creature card
        // with mana value X or less and put it onto the battlefield with X additional +1/+1
        // counters on it. If X is 4 or greater, it gains haste until end of turn. If you
        // search your library this way, shuffle."
        ("Vision Quest", |t, n| {
            cr!("202.3", "122.6", "107.3a");
            for (x, library) in [(3, true), (4, true), (4, false)] {
                *t = TestGame::new(2);
                let names = [
                    "Cobalt Golem",
                    "Brass Secretary",
                    "Glass Golem",
                    "Manalith",
                    "Hill Giant",
                ];
                let l = lib(t, P0, &names);
                let g: Vec<_> = names.iter().map(|k| t.graveyard(P0, k)).collect();
                t.graveyard(P1, "Brass Secretary");
                let take = if library { l[1] } else { g[1] };
                both_zones(t, P0, library, &[take]);
                t.battlefield(P0, "Island");
                t.battlefield(P0, "Mountain");
                t.lands(P0, "Wastes", x);
                let s = t.hand(P0, n);
                t.cast(P0, s).x(x as i64).go();
                assert_eq!(lands_left(t, P0), 0);
                t.resolve_all();
                // Brass Secretary has mana value 3, Cobalt Golem 4, Glass Golem 5.
                let mut want = vec![g[1]];
                if library {
                    want.push(l[1]);
                }
                if x == 4 {
                    want.push(g[0]);
                    if library {
                        want.push(l[0]);
                    }
                }
                let (o, lo, hi) = found(t, P0);
                same_set(&o, &objs(&want), "artifact creature cards, X or less");
                assert_eq!((lo, hi), (!library as u32, 1));
                entered(t, &[take], P0, false);
                unrevealed(t, &[take]);
                assert_eq!(t.counters(take, "+1/+1"), x as u32);
                let x = x as i32;
                assert_eq!(pt(t, take), (2 + x, 1 + x));
                assert_eq!(kw(t, take, KeywordKind::Haste), x >= 4);
                if x >= 4 {
                    works(t, take, &[KeywordKind::Haste]);
                }
                let other = t.battlefield(P0, "Brass Secretary");
                assert!(!kw(t, other, KeywordKind::Haste) && pt(t, other) == (2, 1));
                assert_eq!(shuffles(t, P0), library as usize);
                after_turn(t);
                assert!(!kw(t, take, KeywordKind::Haste), "until end of turn");
                assert_eq!(pt(t, take), (2 + x, 1 + x));
            }
        }),
        // "Return target creature to its owner's hand. You may search your library and/or
        // graveyard for a card named Ral, Caller of Storms, reveal it, and put it into your
        // hand. If you search your library this way, shuffle."
        ("Ral's Dispersal", |t, n| {
            let ral = "Ral, Caller of Storms";
            for (search, library) in [(true, true), (true, false), (false, false)] {
                *t = TestGame::new(2);
                let a = stolen(t, P0, "Hill Giant", P1);
                let b = t.battlefield(P0, "Grizzly Bears");
                t.battlefield(P1, "Sol Ring");
                let l = lib(t, P0, &[ral, "Ral Zarek"]);
                let g = t.graveyard(P0, ral);
                t.graveyard(P0, "Ral Zarek");
                t.graveyard(P1, ral);
                t.answer_yes(P0, search);
                let take = if library { l[0] } else { g };
                both_zones(t, P0, library, &[take]);
                cast_resolve(t, P0, n, &[obj(a)]);
                slot(t, 0, &[a, b], (1, 1));
                moved(t, &[a], Zone::Hand(P0));
                if search {
                    let want = if library { vec![l[0], g] } else { vec![g] };
                    let (o, lo, hi) = found(t, P0);
                    same_set(&o, &objs(&want), "named Ral, Caller of Storms");
                    assert_eq!((lo, hi), (!library as u32, 1));
                    moved(t, &[take], Zone::Hand(P0));
                    assert!(was_revealed(t, take));
                } else {
                    assert!(choices(t, P0, "search").is_empty(), "you may");
                    stayed(t, &[l[0], g]);
                }
                assert_eq!(t.hand_size(P0), 1 + search as usize);
                assert_eq!(shuffles(t, P0), library as usize);
            }
            ruling!(
                "Ral's Dispersal",
                "You don’t search for Ral, Caller of Storms."
            );
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Hill Giant");
            let g = t2.graveyard(P0, ral);
            cast_losing_target(&mut t2, n, a);
            assert_eq!(yes_nos(&t2, P0), 0);
            stayed(&t2, &[g]);
        }),
        // "Choose one or both — / • Return target creature to its owner's hand. / • Target
        // player searches their library and/or graveyard for a card named Ezio, Blade of
        // Vengeance, reveals it, and puts it into their hand. If they search their library
        // this way, they shuffle."
        ("Auditore Ambush", |t, n| {
            cr!("700.2d");
            let ezio = "Ezio, Blade of Vengeance";
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = stolen(t, P0, "Hill Giant", P1);
            t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[0], &[obj(b)]);
            slot(t, 0, &[a, b], (1, 1));
            moved(t, &[b], Zone::Hand(P0));
            assert!(choices(t, P0, "search").is_empty() && choices(t, P1, "search").is_empty());
            for (who, library, both) in [
                (P0, true, false),
                (P1, true, false),
                (P1, false, false),
                (P1, true, true),
            ] {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P1, "Hill Giant");
                let other = if who == P0 { P1 } else { P0 };
                let l = lib(&mut t, who, &[ezio, "Black Widow, Natasha Romanoff"]);
                let g = t.graveyard(who, ezio);
                t.graveyard(who, "Shock");
                let theirs = [t.graveyard(other, ezio), t.library_top(other, ezio)];
                let take = if library { l[0] } else { g };
                both_zones(&mut t, who, library, &[take]);
                if both {
                    cast_modes(&mut t, n, &[0, 1], &[obj(c), pl(who)]);
                    moved(&t, &[c], Zone::Hand(P1));
                } else {
                    cast_modes(&mut t, n, &[1], &[pl(who)]);
                    stayed(&t, &[c]);
                }
                same_set(&offered(&t), &[pl(P0), pl(P1)], "target player");
                let want = if library { vec![l[0], g] } else { vec![g] };
                let (o, lo, hi) = found(&t, who);
                same_set(&o, &objs(&want), "a card named Ezio, Blade of Vengeance");
                assert_eq!((lo, hi), (!library as u32, 1));
                moved(&t, &[take], Zone::Hand(who));
                assert!(was_revealed(&t, take));
                assert!(choices(&t, other, "search").is_empty());
                stayed(&t, &theirs);
                assert_eq!(shuffles(&t, who), library as usize);
                assert_eq!(shuffles(&t, other), 0);
            }
        }),
        // "Search your library and graveyard for a basic land card and a card named Jiang
        // Yanggu, reveal them, put them into your hand, then shuffle."
        ("Journey for the Elixir", |t, n| {
            let jy = "Jiang Yanggu";
            for from_library in [true, false] {
                *t = TestGame::new(2);
                let names = ["Forest", jy, "Tropical Island", "Jiang Yanggu, Wildcrafter"];
                let l = lib(t, P0, &names);
                let g: Vec<_> = names.iter().map(|k| t.graveyard(P0, k)).collect();
                t.graveyard(P1, "Forest");
                t.graveyard(P1, jy);
                // One from each zone.
                let (land, named) = if from_library {
                    (l[0], g[1])
                } else {
                    (g[0], l[1])
                };
                t.answer_choose(P0, &[obj(land)]);
                t.answer_choose(P0, &[obj(named)]);
                cast_resolve(t, P0, n, &[]);
                assert_eq!(yes_nos(t, P0), 0, "both zones");
                let s = choices(t, P0, "search");
                assert_eq!(s.len(), 2);
                same_set(&s[0].0, &objs(&[l[0], g[0]]), "a basic land card");
                same_set(&s[1].0, &objs(&[l[1], g[1]]), "a card named Jiang Yanggu");
                // One of each is in the graveyard: one must be found (CR 701.23b).
                assert_eq!((s[0].1, s[0].2), (1, 1));
                assert_eq!((s[1].1, s[1].2), (1, 1));
                moved(t, &[land, named], Zone::Hand(P0));
                assert!(was_revealed(t, land) && was_revealed(t, named));
                assert_eq!(t.hand_size(P0), 2);
                assert_eq!((shuffles(t, P0), shuffles(t, P1)), (1, 0));
            }
        }),
    ]);
}

/// With the only matching cards in the library, a hidden zone, none needs to be found
/// (CR 701.23b); the library was searched, so it's shuffled all the same.
#[test]
fn cards_in_the_library_neednt_be_found() {
    cr!("701.23b", "701.24a", "608.2c");
    let run = |n: &str, names: &[&str], x: u32, targets: &dyn Fn(&mut TestGame) -> Vec<Entity>| {
        supported(n);
        let mut t = TestGame::new(2);
        let c = lib(&mut t, P0, names);
        let g = t.graveyard(P0, "Hill Giant");
        let hand = t.hand(P0, "Forest");
        let to = targets(&mut t);
        // (Every "may" and the library: yes; no card chosen.)
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[]);
        t.answer_choose(P0, &[]);
        match n {
            "Vision Quest" => {
                t.lands(P0, "Volcanic Island", 2 + x as usize);
                let s = t.hand(P0, n);
                t.cast(P0, s).x(x as i64).go();
                t.resolve_all();
            }
            "Auditore Ambush" => cast_modes(&mut t, n, &[1], &to),
            _ => {
                cast_resolve(&mut t, P0, n, &to);
            }
        }
        let s = choices(&t, P0, "search");
        assert_eq!(s.len(), names.len(), "{n}");
        for (i, (o, lo, hi)) in s.into_iter().enumerate() {
            same_set(&o, &[obj(c[i])], n);
            assert_eq!((lo, hi), (0, 1), "{n}");
        }
        stayed(&t, &c);
        stayed(&t, &[g, hand]);
        unrevealed(&t, &c);
        assert_eq!((shuffles(&t, P0), shuffles(&t, P1)), (1, 0), "{n}");
    };
    let none = |_: &mut TestGame| vec![];
    run("Tale of Momo", &["Reckless Cohort"], 0, &none);
    run("Vision Quest", &["Brass Secretary"], 3, &none);
    run(
        "Journey for the Elixir",
        &["Forest", "Jiang Yanggu"],
        0,
        &none,
    );
    run("Ral's Dispersal", &["Ral, Caller of Storms"], 0, &|t| {
        vec![obj(t.battlefield(P1, "Hill Giant"))]
    });
    run("Auditore Ambush", &["Ezio, Blade of Vengeance"], 0, &|_| {
        vec![pl(P0)]
    });
}

/// "Search your library and/or graveyard for an Ally creature card": searching only the
/// graveyard, a player finds a card that matches (CR 701.23a). Only in a hidden zone may
/// cards with a stated quality be left (CR 701.23b), and a graveyard is a public zone (CR
/// 400.2).
#[test]
fn tale_of_momo_must_find_a_card_in_the_graveyard_it_alone_searches() {
    cr!("701.23a", "701.23b", "400.2");
    interp!("graveyard-match-must-be-found");
    let mut t = TestGame::new(2);
    let g = t.graveyard(P0, "Kyoshi Warrior Guard");
    both_zones(&mut t, P0, false, &[]);
    cast_resolve(&mut t, P0, "Tale of Momo", &[]);
    moved(&t, &[g], Zone::Hand(P0));
}

/// Asserts that P0 searched the library of `whose` (nobody else searched, and it wasn't
/// optional), choosing among `yes`, `min` to `max` of them, and that only that player
/// shuffled, once.
fn searched_theirs(t: &TestGame, whose: PlayerId, yes: &[Entity], (min, max): (u32, u32)) {
    searches_as_told(t);
    let (o, lo, hi) = found(t, P0);
    same_set(&o, yes, "the cards that can be found");
    assert_eq!((lo, hi), (min, max), "how many");
    for i in 0..t.g.players.len() {
        let p = PlayerId(i as u8);
        assert_eq!(shuffles(t, p), (p == whose) as usize, "{p:?} shuffled");
        assert!(p == P0 || choices(t, p, "search").is_empty(), "P0 searches");
    }
}

#[test]
fn search_another_players_library() {
    cr!("608.2c", "701.23a", "701.24a", "115.1a");
    cases(&[
        // "Search target opponent's library for an artifact card and put that card onto the
        // battlefield under your control. Then that player shuffles."
        ("Acquire", |_, n| {
            cr!("701.23b", "110.2a", "108.3");
            for take in [1, 0] {
                let mut t = TestGame::new(3);
                let names = [
                    "Sol Ring",
                    "Ornithopter",
                    "Grizzly Bears",
                    "Glorious Anthem",
                    "Forest",
                ];
                let a = lib(&mut t, P0, &names);
                let c = lib(&mut t, P1, &names);
                lib(&mut t, P2, &names);
                t.answer_choose(P0, &objs(&c[..take]));
                cast_resolve(&mut t, P0, n, &[pl(P1)]);
                same_set(&offered(&t), &[pl(P1), pl(P2)], "target opponent");
                searched_theirs(&t, P1, &objs(&c[..2]), (0, 1));
                entered(&t, &c[..take], P0, false);
                assert!(c[..take].iter().all(|i| t.obj_now(*i).owner == P1));
                stayed(&t, &c[take..]);
                stayed(&t, &a);
                unrevealed(&t, &c);
            }
        }),
        // "Search target opponent's library for an artifact, creature, enchantment, or land
        // card. Put that card onto the battlefield under your control. Then that player
        // shuffles. / Epic"
        ("Eternal Dominion", |t, n| {
            cr!("701.23b", "110.2a", "702.50a");
            *t = TestGame::new(3);
            let names = [
                "Sol Ring",
                "Grizzly Bears",
                "Glorious Anthem",
                "Forest",
                "Shock",
                "Divination",
                "Ajani Goldmane",
            ];
            let c = lib(t, P1, &names);
            let d = lib(t, P2, &names);
            t.answer_choose(P0, &[obj(c[3])]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            same_set(&offered(t), &[pl(P1), pl(P2)], "target opponent");
            searched_theirs(t, P1, &objs(&c[..4]), (0, 1));
            entered(t, &[c[3]], P0, false);
            assert_eq!(t.obj_now(c[3]).owner, P1);
            stayed(t, &c[..3]);
            unrevealed(t, &c);
            // Epic: a copy each of P0's upkeeps, with a new target.
            let bolt = t.hand(P0, "Shock");
            t.battlefield(P0, "Mountain");
            assert!(t.cast(P0, bolt).target(P1).try_go().is_err());
            t.clear_answers();
            cast_resolve(t, P1, "Shock", &[pl(P0)]);
            assert_eq!(t.life(P0), 18, "only P0 can't cast spells");
            t.advance_to(P2, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(
                choices(t, P0, "search").len(),
                1,
                "no copy in other upkeeps"
            );
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[pl(P2)]);
            t.answer_choose(P0, &[obj(d[1])]);
            t.resolve_all();
            assert_eq!(choices(t, P0, "search").len(), 2, "one copy");
            assert_eq!(t.zone(d[0]), Zone::Hand(P2), "drawn in their turn");
            searched_theirs(t, P2, &objs(&d[1..4]), (0, 1));
            entered(t, &[d[1]], P0, false);
        }),
        // "Search target player's library for up to seven cards and exile them. Then that
        // player shuffles."
        ("Denying Wind", |_, n| {
            for k in [7, 0] {
                let mut t = TestGame::new(2);
                let c = lib(
                    &mut t,
                    P1,
                    &[
                        "Shock", "Forest", "Sol Ring", "Swamp", "Opt", "Shock", "Island", "Plains",
                    ],
                );
                let all = library(&t, P1);
                t.answer_choose(P0, &objs(&c[..k]));
                cast_resolve(&mut t, P0, n, &[pl(P1)]);
                same_set(&offered(&t), &[pl(P0), pl(P1)], "target player");
                searched_theirs(&t, P1, &all, (0, 7));
                moved(&t, &c[..k], Zone::Exile);
                stayed(&t, &c[k..]);
                assert_eq!(t.library_size(P1), 38 - k);
            }
        }),
        // "Search target player's library for up to three cards, exile them, then that
        // player shuffles. If this spell was kicked, instead search that player's library
        // for up to fifteen cards, exile them, then that player shuffles." Kicker {7}.
        ("Sadistic Sacrament", |_, n| {
            cr!("702.33a");
            for (kicked, k, max) in [(false, 3, 3), (true, 5, 15), (true, 15, 15)] {
                let mut t = TestGame::new(2);
                let c = lib(&mut t, P1, &["Shock"; 16]);
                let all = library(&t, P1);
                t.lands(P0, "Swamp", 10);
                let s = t.hand(P0, n);
                t.answer_choose(P0, &objs(&c[..k]));
                t.cast(P0, s).kicked(kicked).target(P1).go();
                assert_eq!(lands_left(&t, P0), if kicked { 0 } else { 7 });
                t.resolve_all();
                same_set(&offered(&t), &[pl(P0), pl(P1)], "target player");
                assert_eq!(choices(&t, P0, "search").len(), 1, "instead");
                searched_theirs(&t, P1, &all, (0, max));
                moved(&t, &c[..k], Zone::Exile);
                stayed(&t, &c[k..]);
                assert_eq!(t.library_size(P1), 46 - k);
            }
        }),
        // "Search target player's library for up to three cards with flashback and put them
        // into that player's graveyard. Then the player shuffles."
        ("Quiet Speculation", |_, n| {
            cr!("701.23b", "702.34a", "400.3");
            for (who, k) in [(P1, 3), (P0, 2), (P1, 0)] {
                let mut t = TestGame::new(2);
                let c = lib(
                    &mut t,
                    who,
                    &[
                        "Think Twice",
                        "Howling Gale",
                        "Daydream",
                        "Think Twice",
                        "Shock",
                        "Slickshot Lockpicker",
                    ],
                );
                t.answer_choose(P0, &objs(&c[..k]));
                cast_resolve(&mut t, P0, n, &[pl(who)]);
                same_set(&offered(&t), &[pl(P0), pl(P1)], "target player");
                searched_theirs(&t, who, &objs(&c[..4]), (0, 3));
                moved(&t, &c[..k], Zone::Graveyard(who));
                stayed(&t, &c[k..]);
                unrevealed(&t, &c);
            }
        }),
        // "Search target player's library for X cards, where X is the number of cards in
        // your hand, and exile them. Then that player shuffles. / Epic"
        ("Neverending Torment", |t, n| {
            cr!("701.23d", "702.50a");
            for _ in 0..2 {
                t.hand(P0, "Forest");
            }
            for _ in 0..5 {
                t.hand(P1, "Forest");
            }
            let c = lib(t, P1, &["Shock", "Swamp", "Opt", "Island"]);
            let all = library(t, P1);
            t.answer_choose(P0, &objs(&c[1..3]));
            cast_resolve(t, P0, n, &[pl(P1)]);
            same_set(&offered(t), &[pl(P0), pl(P1)], "target player");
            searched_theirs(t, P1, &all, (2, 2));
            moved(t, &c[1..3], Zone::Exile);
            stayed(t, &[c[0], c[3]]);
            assert_eq!(t.library_size(P1), 32);
            // Epic: only P0 can't cast spells.
            let shock = pay(t, P0, "Shock");
            assert!(t.cast(P0, shock).target(P1).try_go().is_err());
            t.clear_answers();
            cast_resolve(t, P1, "Shock", &[pl(P0)]);
            assert_eq!(t.life(P0), 18);
            // The copy in P0's next upkeep counts the cards then in hand.
            t.hand(P0, "Forest");
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            t.clear_answers();
            let before = t.library_size(P1);
            assert_eq!(before, 31, "P1 drew a card; no copy in P1's upkeep");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 4);
            let (_, lo, hi) = found(t, P0);
            assert_eq!((lo, hi), (4, 4));
            assert_eq!(t.library_size(P1), before - 4);
        }),
    ]);
}

#[test]
fn unmoored_ego_exiles_up_to_four_and_redraws_from_the_hand() {
    cr!("201.4", "701.23a", "701.23b", "701.24a", "608.2c");
    let n = "Unmoored Ego";
    supported(n);
    // "Choose a card name. Search target opponent's graveyard, hand, and library for up to
    // four cards with that name and exile them. That player shuffles, then draws a card for
    // each card exiled from their hand this way."
    for take in [&[0, 1, 2, 3][..], &[0][..], &[3, 4][..], &[][..]] {
        let mut t = TestGame::new(3);
        let mut c = vec![
            t.hand(P1, "Shock"),
            t.hand(P1, "Shock"),
            t.graveyard(P1, "Shock"),
        ];
        c.extend(lib(&mut t, P1, &["Shock", "Shock", "Opt"]));
        let others = [
            t.hand(P1, "Opt"),
            t.graveyard(P1, "Opt"),
            t.hand(P0, "Shock"),
            t.graveyard(P0, "Shock"),
            t.graveyard(P2, "Shock"),
            c.pop().unwrap(),
        ];
        let taken: Vec<_> = take.iter().map(|i| c[*i]).collect();
        t.answer(P0, DecisionKind::Name, Answer::Text("Shock".into()));
        t.answer_choose(P0, &objs(&taken));
        cast_resolve(&mut t, P0, n, &[pl(P1)]);
        assert!(t
            .asked()
            .iter()
            .any(|(p, d)| *p == P0 && matches!(d, Decision::NameCard { .. })));
        same_set(&offered(&t), &[pl(P1), pl(P2)], "target opponent");
        searched_theirs(&t, P1, &objs(&c), (0, 4));
        moved(&t, &taken, Zone::Exile);
        let from_hand = take.iter().filter(|i| **i < 2).count();
        let from_library = take.iter().filter(|i| **i > 2).count();
        // Three cards in hand, less those exiled, and as many drawn.
        assert_eq!(t.hand_size(P1), 3, "draws for each exiled from their hand");
        assert_eq!(t.library_size(P1), 33 - from_library - from_hand);
        stayed(&t, &others[..5]);
        assert_eq!((t.hand_size(P0), t.hand_size(P2)), (1, 0));
    }
}
