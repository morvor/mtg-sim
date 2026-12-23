//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that give
//! keywords to several targets, to everything their filter covers, or that let their
//! controller choose a color or modes — each alone keeping a round-trip card from being
//! verified. As in `vg5_spell_keywords`; "each"/"all" effects are also checked against an
//! object that arrives after they resolved (CR 611.2c).

use super::vg5_keywords_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

use KeywordKind as K;

#[test]
fn keywords_for_several_targets() {
    cr!(
        "105.2", "107.3a", "508.1d", "509.1b", "514.2", "601.2c", "601.2f", "611.2a", "611.2c",
        "701.15a", "701.15b", "702.4b", "702.9b", "702.10b", "702.12b", "702.14c", "702.88a",
        "716.3d"
    );
    cases(&[
        // "Strive — This spell costs {1}{W} more to cast for each target beyond the first."
        // "Any number of target creatures each gain double strike until end of turn."
        ("Phalanx Formation", |t, n| {
            // Two targets cost {2}{W} and {1}{W} more: not four mana, nor five with one {W}.
            for (plains, wastes) in [(2, 2), (1, 4)] {
                let mut t = TestGame::new(2);
                let two = [0; 2].map(|_| obj(t.battlefield(P0, "Hill Giant")));
                t.lands(P0, "Plains", plains);
                t.lands(P0, "Wastes", wastes);
                let c = t.hand(P0, n);
                assert!(t.cast(P0, c).targets(&two).try_go().is_err());
            }
            let a = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let not = t.battlefield(P0, "Hill Giant");
            let r = t.battlefield(P0, "Voltaic Key");
            t.lands(P0, "Plains", 2);
            t.lands(P0, "Wastes", 3);
            let c = t.hand(P0, n);
            let s = t.cast(P0, c).targets(&[obj(a), obj(theirs)]).go();
            offers(t, &[obj(not)], &[obj(r)]);
            assert_eq!(target_range(t), (0, 2), "those that can be paid for");
            assert_eq!(untapped_lands(t), 0);
            ruling!("Phalanx Formation", "The mana cost and mana value of strive spells don't change no matter how many targets they have.");
            assert_eq!(t.g.mana_value_of(s), 3);
            t.resolve_all();
            assert!(kw(t, a, K::DoubleStrike) && kw(t, theirs, K::DoubleStrike));
            assert!(!kw(t, not, K::DoubleStrike));
            attack_p1(t, &[a, not]);
            assert_eq!(t.life(P1), 20 - 2 * 3 - 3);
            after_turn(t);
            assert!(!kw(t, a, K::DoubleStrike) && !kw(t, theirs, K::DoubleStrike));
            // Any number: with seven mana, all three creatures.
            *t = TestGame::new(2);
            let all = [0; 3].map(|_| obj(t.battlefield(P0, "Hill Giant")));
            t.lands(P0, "Plains", 3);
            t.lands(P0, "Wastes", 4);
            let c = t.hand(P0, n);
            t.cast(P0, c).targets(&all).go();
            assert_eq!((target_range(t), untapped_lands(t)), ((0, 3), 0));
            // One target: only {2}{W}.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Hill Giant");
            cast_at_all(t, n, &[obj(a)]);
            assert_eq!(untapped_lands(t), 0);
            assert!(kw(t, a, K::DoubleStrike));
        }),
        // "One or two target creatures each gain haste until end of turn. They can't be
        // blocked this turn except by creatures with haste."
        ("Run for Your Life", |t, n| {
            let a = t.battlefield_sick(P0, "Hill Giant");
            let b = t.battlefield_sick(P0, "Hill Giant");
            let not = t.battlefield_sick(P0, "Hill Giant");
            let ready = t.battlefield(P0, "Hill Giant");
            let slow = t.battlefield(P1, "Grizzly Bears");
            let fast = t.battlefield(P1, "Raging Cougar");
            let r = t.battlefield(P0, "Voltaic Key");
            cast_at_all(t, n, &[obj(a), obj(b)]);
            offers(t, &[obj(not), obj(slow)], &[obj(r)]);
            assert_eq!(target_range(t), (1, 2));
            assert!(!may_attack(t, not, pl(P1)));
            declared(t, &[a, b, ready]);
            assert!(t.g.is_attacking(a) && t.g.is_attacking(b), "haste");
            assert!(!t.g.can_block(slow, a) && !t.g.can_block(slow, b));
            assert!(t.g.can_block(fast, a) && t.g.can_block(fast, b));
            assert!(t.g.can_block(slow, ready), "not a target");
            blocked(t, P1, &[(slow, a)]);
            assert!(blockers_of(t, a).is_empty());
            p0_next_main(t);
            assert!(!kw(t, a, K::Haste) && !kw(t, b, K::Haste));
            declared(t, &[a]);
            assert!(t.g.can_block(slow, a), "this turn");
            // One target.
            *t = TestGame::new(2);
            let a = t.battlefield_sick(P0, "Hill Giant");
            let b = t.battlefield_sick(P0, "Hill Giant");
            cast_at_all(t, n, &[obj(a)]);
            assert!(may_attack(t, a, pl(P1)) && !may_attack(t, b, pl(P1)));
        }),
        // Pixie Dust: "Up to three target creatures gain flying until end of turn."
        ("Moonshae Pixie // Pixie Dust", |t, n| {
            let c: Vec<_> = (0..4).map(|_| t.battlefield(P0, "Hill Giant")).collect();
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Voltaic Key");
            let three = [obj(c[0]), obj(c[1]), obj(c[2])];
            cast_adventure(t, n, &["Island", "Wastes"], &three);
            offers(t, &[obj(c[3]), obj(b)], &[obj(r)]);
            assert_eq!(target_range(t), (0, 3));
            declared(t, &c);
            for (i, x) in c.iter().enumerate() {
                assert_eq!(kw(t, *x, K::Flying), i < 3);
                assert_eq!(t.g.can_block(b, *x), i == 3, "flying");
            }
            after_turn(t);
            assert!(c.iter().all(|x| !kw(t, *x, K::Flying)));
        }),
        // "Up to four target permanents you control gain indestructible until end of turn."
        // "Rebound"
        ("Invisible Force Field", |t, n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P0, "Azorius Guildgate");
            let a = t.battlefield(P0, "Voltaic Key");
            let e = t.battlefield(P0, "Glorious Anthem");
            let not = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let their_land = t.battlefield(P1, "Forest");
            t.g.tap(l);
            cast_at_all(t, n, &[obj(c), obj(l), obj(a), obj(e)]);
            offers(t, &[obj(not)], &[obj(theirs), obj(their_land), pl(P0)]);
            assert_eq!(target_range(t), (0, 4));
            for x in [c, l, a, e] {
                assert!(!destroyed(t, x));
            }
            assert!(destroyed(t, not), "not a target");
            assert!(t.in_exile(n), "rebound");
            after_turn(t);
            for x in [c, l, a, e] {
                assert!(destroyed(t, x), "until end of turn");
            }
            // Cast again at the next upkeep, for free, with fewer targets.
            let c = t.battlefield(P0, "Grizzly Bears");
            let not = t.battlefield(P0, "Grizzly Bears");
            t.advance_to(P0, Step::Upkeep);
            let lands = untapped_lands(t);
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(c)]);
            t.resolve_all();
            assert!(!destroyed(t, c) && destroyed(t, not));
            assert_eq!(untapped_lands(t), lands, "without paying its mana cost");
            assert!(t.in_graveyard(P0, n), "no second rebound");
        }),
        // "Up to three target creatures can't block this turn. Goad them."
        ("Coronation of Chaos", |t, n| {
            *t = TestGame::new(3);
            let c: Vec<_> = (0..4).map(|_| t.battlefield(P1, "Grizzly Bears")).collect();
            let mine = t.battlefield(P0, "Hill Giant");
            let r = t.battlefield(P1, "Voltaic Key");
            cast_at_all(t, n, &[obj(c[0]), obj(c[1]), obj(c[2])]);
            offers(t, &[obj(c[3]), obj(mine)], &[obj(r)]);
            assert_eq!(target_range(t), (0, 3));
            declared(t, &[mine]);
            for (i, x) in c.iter().enumerate() {
                assert_eq!(t.g.can_block(*x, mine), i == 3, "can't block");
                assert_eq!(t.g.goaders(*x), if i < 3 { vec![P0] } else { vec![] });
            }
            // On P1's turn they must attack, and not P0.
            t.advance_to(P1, Step::PrecombatMain);
            assert!(t.g.can_block_at_all(c[0]), "this turn");
            declare(t, &[(c[0], pl(P0)), (c[1], pl(P2))]);
            t.advance_to(P1, Step::DeclareAttackers);
            for (i, x) in c.iter().enumerate() {
                let at = t.g.combat.as_ref().unwrap().attack_target(*x);
                assert_eq!(at, (i < 3).then_some(pl(P2)), "goaded");
            }
            t.advance_to(P2, Step::End);
            assert_eq!(t.g.goaders(c[0]), vec![P0], "until your next turn");
            t.advance_to(P0, Step::Upkeep);
            assert!(c.iter().all(|x| t.g.goaders(*x).is_empty()));
        }),
        // "X target creatures can't block this turn."
        ("Wave of Indifference", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let not = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Hill Giant");
            let r = t.battlefield(P1, "Voltaic Key");
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 2);
            t.cast(P0, c).x(2).targets(&[obj(a), obj(b)]).go();
            assert_eq!(untapped_lands(t), 0, "{{2}}{{R}}");
            t.resolve_all();
            offers(t, &[obj(not), obj(mine)], &[obj(r)]);
            assert_eq!(target_range(t), (2, 2), "X targets");
            declared(t, &[mine]);
            assert!(!t.g.can_block(a, mine) && !t.g.can_block(b, mine));
            assert!(t.g.can_block(not, mine));
            blocked(t, P1, &[(a, mine)]);
            assert!(blockers_of(t, mine).is_empty());
            p0_next_main(t);
            declared(t, &[mine]);
            assert!(t.g.can_block(a, mine), "this turn");
        }),
        // "X target creatures gain islandwalk until end of turn."
        ("Part Water", |t, n| {
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            let not = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Voltaic Key");
            // {X}{X}{U} with X = 2. P0's Island doesn't matter.
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 4);
            t.cast(P0, c).x(2).targets(&[obj(a), obj(b)]).go();
            assert_eq!(untapped_lands(t), 0, "{{2}}{{2}}{{U}}");
            t.resolve_all();
            offers(t, &[obj(not), obj(x)], &[obj(r)]);
            assert_eq!(target_range(t), (2, 2), "X targets");
            t.battlefield(P1, "Forest");
            declared(t, &[a, b, not]);
            assert!(t.g.can_block(x, a), "defending player controls no Island");
            t.battlefield(P1, "Island");
            assert!(!t.g.can_block(x, a) && !t.g.can_block(x, b));
            assert!(t.g.can_block(x, not));
            after_turn(t);
            assert!(!kw(t, a, K::Landwalk) && !kw(t, b, K::Landwalk));
        }),
        // "Radiance — Target creature and each other creature that shares a color with it
        // gain haste until end of turn."
        ("Surge of Zeal", |t, n| {
            let c = t.battlefield_sick(P0, "Watchwolf");
            let g = t.battlefield_sick(P0, "Grizzly Bears");
            let w = t.battlefield_sick(P1, "Alaborn Trooper");
            let red = t.battlefield_sick(P0, "Hill Giant");
            let none = t.battlefield_sick(P0, "Stone Golem");
            let ench = t.battlefield(P0, "Glorious Anthem");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(g), obj(w), obj(red), obj(none)], &[obj(ench)]);
            let late = t.battlefield_sick(P0, "Grizzly Bears");
            for (x, haste) in [
                (c, true),
                (g, true),
                (w, true),
                (red, false),
                (none, false),
                (ench, false),
                (late, false),
            ] {
                assert_eq!(kw(t, x, K::Haste), haste, "{}", t.obj_now(x).chars.name);
            }
            assert!(may_attack(t, g, pl(P1)) && !may_attack(t, red, pl(P1)));
            after_turn(t);
            assert!(!kw(t, c, K::Haste) && !kw(t, g, K::Haste) && !kw(t, w, K::Haste));
            // A colorless creature shares a color with nothing, colorless ones included.
            *t = TestGame::new(2);
            let c = t.battlefield_sick(P0, "Stone Golem");
            let same = t.battlefield_sick(P0, "Stone Golem");
            cast_resolve(t, P0, n, &[obj(c)]);
            assert!(kw(t, c, K::Haste) && !kw(t, same, K::Haste));
        }),
    ]);
}

#[test]
fn keywords_with_a_chosen_color() {
    cr!(
        "105.4", "107.3a", "514.2", "601.2c", "608.2c", "608.2d", "611.2c", "613.4c", "702.16b",
        "702.16f"
    );
    cases(&[
        // "Choose a color. All creatures gain protection from the chosen color until end of
        // turn."
        ("Reverent Mantra", |t, n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Voltaic Key");
            choose_color(t, Color::Red);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(last_options(t).len(), 5, "one of the five colors");
            assert_eq!(protected_from(t, c), vec![Color::Red]);
            assert_eq!(protected_from(t, x), vec![Color::Red], "all creatures");
            assert!(!kw(t, r, K::Protection));
            let late = t.battlefield(P0, "Hill Giant");
            assert!(!kw(t, late, K::Protection), "the set is locked in");
            declared(t, &[c]);
            assert!(!t.g.can_block(x, c) && t.g.can_block(y, c), "red blockers");
            after_turn(t);
            assert!(!kw(t, c, K::Protection) && !kw(t, x, K::Protection));
        }),
        // "Choose a color. Creatures you control gain protection from the chosen color
        // until end of turn."
        ("Akroma's Blessing", |t, n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            let d = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P0, "Voltaic Key");
            choose_color(t, Color::Black);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(last_options(t).len(), 5, "one of the five colors");
            assert_eq!(protected_from(t, c), vec![Color::Black]);
            assert_eq!(protected_from(t, d), vec![Color::Black]);
            assert!(!kw(t, x, K::Protection), "you control");
            assert!(!kw(t, r, K::Protection), "creatures");
            let late = t.battlefield(P0, "Hill Giant");
            assert!(!kw(t, late, K::Protection), "the set is locked in");
            after_turn(t);
            assert!(!kw(t, c, K::Protection) && !kw(t, d, K::Protection));
        }),
        // "Choose a color. X target creatures gain protection from the chosen color until
        // end of turn."
        ("Prismatic Boon", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let not = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Voltaic Key");
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 2);
            t.cast(P0, c).x(2).targets(&[obj(a), obj(b)]).go();
            assert_eq!(untapped_lands(t), 0, "{{2}}{{W}}{{U}}");
            offers(t, &[obj(not)], &[obj(r)]);
            assert_eq!(target_range(t), (2, 2), "X targets");
            assert_eq!(options_asked(t), 0, "the color is chosen on resolution");
            choose_color(t, Color::Green);
            t.resolve_all();
            assert_eq!(last_options(t).len(), 5, "one of the five colors");
            assert_eq!(protected_from(t, a), vec![Color::Green]);
            assert_eq!(protected_from(t, b), vec![Color::Green]);
            assert!(!kw(t, not, K::Protection));
            after_turn(t);
            assert!(!kw(t, a, K::Protection) && !kw(t, b, K::Protection));
        }),
        // "Creatures you control get +0/+2 until end of turn."
        // "Threshold — If there are seven or more cards in your graveyard, choose a color.
        // Creatures you control also gain protection from the chosen color until end of
        // turn."
        ("Aven Warcraft", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            gy_n(t, P0, "Forest", 6);
            gy_n(t, P1, "Forest", 7);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(pt(t, c), (3, 5));
            assert_eq!(
                options_asked(t),
                0,
                "six cards, the spell itself on the stack"
            );
            assert_eq!(protected_from(t, c), vec![]);
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            let d = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            gy_n(t, P0, "Forest", 7);
            choose_color(t, Color::Blue);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(last_options(t).len(), 5, "one of the five colors");
            assert_eq!((pt(t, c), pt(t, d), pt(t, x)), ((3, 5), (2, 4), (3, 3)));
            assert_eq!(protected_from(t, c), vec![Color::Blue]);
            assert_eq!(protected_from(t, d), vec![Color::Blue]);
            assert!(!kw(t, x, K::Protection), "you control");
            let land = t.named_on_battlefield("Plains")[0];
            assert!(!kw(t, land, K::Protection), "creatures");
            after_turn(t);
            assert!(!kw(t, c, K::Protection) && !kw(t, d, K::Protection));
            assert_eq!(pt(t, c), (3, 3));
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            gy_n(t, P0, "Forest", 8);
            choose_color(t, Color::Blue);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(protected_from(t, c), vec![Color::Blue], "eight cards");
        }),
    ]);
}

#[test]
fn keywords_for_everything_a_filter_covers() {
    cr!(
        "113.3b", "302.6", "509.1b", "514.2", "601.2h", "605.1a", "608.2c", "611.2a", "611.2c",
        "701.6a", "701.8a", "701.66a", "702.2b", "702.11b", "702.11c", "702.12b", "702.20b",
        "702.111b", "716.3d"
    );
    cases(&[
        // "Black creatures you control can't be blocked this turn except by black
        // creatures."
        ("Dread Charge", |t, n| {
            let k = t.battlefield(P0, "Felhide Minotaur");
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Bane Alley Blackguard");
            let w = t.battlefield(P1, "Alaborn Trooper");
            cast_resolve(t, P0, n, &[]);
            // A rule for the turn, not a change to certain creatures: one that arrives
            // later is covered too.
            let late = t.battlefield(P0, "Felhide Minotaur");
            declared(t, &[k, g, late]);
            for a in [k, late] {
                assert!(t.g.can_block(b, a) && !t.g.can_block(w, a));
            }
            assert!(t.g.can_block(w, g), "black creatures");
            blocked(t, P1, &[(b, k), (w, g)]);
            assert_eq!(blockers_of(t, k), vec![b]);
            assert_eq!(blockers_of(t, g), vec![w]);
            *t = TestGame::new(2);
            let k = t.battlefield(P0, "Felhide Minotaur");
            let w = t.battlefield(P1, "Alaborn Trooper");
            cast_resolve(t, P0, n, &[]);
            p0_next_main(t);
            declared(t, &[k]);
            assert!(t.g.can_block(w, k), "this turn");
            // A nonblack creature's block is refused.
            *t = TestGame::new(2);
            let k = t.battlefield(P0, "Felhide Minotaur");
            let w = t.battlefield(P1, "Alaborn Trooper");
            cast_resolve(t, P0, n, &[]);
            declared(t, &[k]);
            blocked(t, P1, &[(w, k)]);
            assert!(blockers_of(t, k).is_empty());
            // Not an opponent's black creature that attacks this turn (cast on P1's turn).
            *t = TestGame::new(2);
            t.battlefield(P0, "Leyline of Anticipation");
            let w = t.battlefield(P0, "Alaborn Trooper");
            let theirs = t.battlefield(P1, "Felhide Minotaur");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P0, n, &[]);
            p1_declared(t, &[theirs]);
            assert!(t.g.can_block(w, theirs), "you control");
        }),
        // Entropic Cloud: "Creatures you control gain deathtouch until end of turn."
        ("Topaz Dragon // Entropic Cloud", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let d = t.battlefield(P0, "Llanowar Elves");
            let x = t.battlefield(P1, "Canopy Gorger");
            let r = t.battlefield(P0, "Voltaic Key");
            cast_adventure(t, n, &["Swamp", "Wastes"], &[]);
            let late = t.battlefield(P0, "Hill Giant");
            assert!(kw(t, c, K::Deathtouch) && kw(t, d, K::Deathtouch));
            for (id, why) in [(x, "you control"), (r, "creatures"), (late, "locked in")] {
                assert!(!kw(t, id, K::Deathtouch), "{why}");
            }
            t.attack(&[(d, pl(P1))], &[(x, d)]);
            t.resolve_all();
            assert!(!t.on_battlefield(x), "1 damage to a 6/5");
            after_turn(t);
            assert!(!kw(t, c, K::Deathtouch));
        }),
        // "Put a +1/+1 counter on each creature you control."
        // "Adamant — If at least three white mana was spent to cast this spell, creatures
        // you control gain vigilance until end of turn."
        ("Silverflame Ritual", |t, n| {
            for white in [2, 3, 4] {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, "Hill Giant");
                let d = t.battlefield(P0, "Grizzly Bears");
                let x = t.battlefield(P1, "Hill Giant");
                let key = t.battlefield(P0, "Voltaic Key");
                t.lands(P0, "Plains", white);
                t.lands(P0, "Wastes", 4 - white);
                let s = t.hand(P0, n);
                t.cast(P0, s).go();
                t.resolve_all();
                assert_eq!((pt(t, c), pt(t, d), pt(t, x)), ((4, 4), (3, 3), (3, 3)));
                assert_eq!(t.counters(c, "+1/+1"), 1);
                let late = t.battlefield(P0, "Hill Giant");
                let v = white >= 3;
                assert_eq!(kw(t, c, K::Vigilance), v, "{white} white mana");
                assert_eq!(kw(t, d, K::Vigilance), v, "{white} white mana");
                assert!(!kw(t, x, K::Vigilance) && !kw(t, late, K::Vigilance));
                assert!(!kw(t, key, K::Vigilance), "creatures");
                assert_eq!(t.counters(key, "+1/+1"), 0, "each creature");
                declared(t, &[c]);
                assert_eq!(tapped(t, c), !v);
                after_turn(t);
                assert!(!kw(t, c, K::Vigilance));
                assert_eq!(pt(t, c), (4, 4), "the counter stays");
            }
        }),
        // "All creatures gain menace until end of turn."
        // "Threshold — If there are seven or more cards in your graveyard, creatures can't
        // block this turn."
        ("Demoralize", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Grizzly Bears");
            let idle = t.battlefield(P1, "Grizzly Bears");
            gy_n(t, P0, "Forest", 6);
            gy_n(t, P1, "Forest", 7);
            let skiff = t.battlefield(P1, "Sky Skiff");
            cast_resolve(t, P0, n, &[]);
            assert!(!kw(t, skiff, K::Menace), "not a creature");
            for id in [c, x, idle] {
                assert!(kw(t, id, K::Menace), "all creatures");
            }
            declared(t, &[c]);
            assert!(t.g.can_block_at_all(x), "six cards in your graveyard");
            blocked(t, P1, &[(x, c), (y, c)]);
            assert_eq!(blockers_of(t, c).len(), 2, "by two or more");
            after_turn(t);
            assert!(!kw(t, idle, K::Menace));
            // One creature can't block it.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            declared(t, &[c]);
            blocked(t, P1, &[(x, c)]);
            assert!(blockers_of(t, c).is_empty(), "menace");
            // Threshold.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Grizzly Bears");
            gy_n(t, P0, "Forest", 7);
            cast_resolve(t, P0, n, &[]);
            assert!(kw(t, c, K::Menace) && kw(t, x, K::Menace));
            // "Creatures can't block" changes the rules: later creatures can't either.
            let late = t.battlefield(P1, "Grizzly Bears");
            for id in [c, x, y, late] {
                assert!(!t.g.can_block_at_all(id));
            }
            declared(t, &[c]);
            blocked(t, P1, &[(x, c), (y, c)]);
            assert!(blockers_of(t, c).is_empty(), "creatures can't block");
            after_turn(t);
            assert!(t.g.can_block_at_all(x), "this turn");
            *t = TestGame::new(2);
            let x = t.battlefield(P1, "Grizzly Bears");
            gy_n(t, P0, "Forest", 8);
            cast_resolve(t, P0, n, &[]);
            assert!(!t.g.can_block_at_all(x), "eight cards");
        }),
        // "Nonland permanents your opponents control lose indestructible until end of
        // turn. Destroy all nonland permanents."
        ("Exterminatus", |t, n| {
            *t = TestGame::new(3);
            let theirs = t.battlefield(P1, "Darksteel Myr");
            let relic = t.battlefield(P2, "Darksteel Relic");
            let shielded = t.battlefield(P1, "Darksteel Myr");
            let citadel = t.battlefield(P1, "Darksteel Citadel");
            let forest = t.battlefield(P1, "Forest");
            let mine = t.battlefield(P0, "Darksteel Myr");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            cast_resolve(t, P1, "Regenerate", &[obj(shielded)]);
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(theirs) && !t.on_battlefield(relic));
            assert!(!t.on_battlefield(bears) && !t.on_battlefield(anthem));
            assert!(t.on_battlefield(mine), "your opponents control");
            assert!(t.on_battlefield(forest), "nonland");
            assert!(kw(t, citadel, K::Indestructible), "a land keeps it");
            assert!(kw(t, mine, K::Indestructible));
            assert!(t.on_battlefield(shielded), "regenerated");
            assert!(!kw(t, shielded, K::Indestructible));
            after_turn(t);
            assert!(kw(t, shielded, K::Indestructible), "until end of turn");
        }),
        // "Until end of turn, all creatures gain "{T}: Tap target creature.""
        ("Shoving Match", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let sick = t.battlefield_sick(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Voltaic Key");
            cast_resolve(t, P0, n, &[]);
            let e = act(t, P1, c, "tap target creature", &[obj(y)]);
            assert!(e.is_err(), "P0's creature");
            t.clear_answers();
            act(t, P0, c, "tap target creature", &[obj(y)]).expect("{T}");
            offers(t, &[obj(x), obj(sick)], &[obj(r)]);
            assert!(tapped(t, c) && !tapped(t, y), "a cost, then the effect");
            t.resolve_all();
            assert!(tapped(t, y));
            assert!(act(t, P0, c, "tap target creature", &[obj(x)]).is_err());
            t.clear_answers();
            let e = act(t, P0, sick, "tap target creature", &[obj(x)]);
            assert!(e.is_err(), "summoning sick");
            t.clear_answers();
            act(t, P1, x, "tap target creature", &[obj(sick)]).expect("P1's creatures too");
            t.resolve_all();
            assert!(tapped(t, sick) && tapped(t, x));
            let late = t.battlefield(P0, "Hill Giant");
            assert!(activated(t, late).is_empty(), "the set is locked in");
            assert_eq!(activated(t, r).len(), 1, "creatures: only the Key's own");
            after_turn(t);
            assert!(activated(t, c).is_empty() && activated(t, x).is_empty());
        }),
        // "Until end of turn, lands you control gain "{T}: Add one mana of any color.""
        ("Divergent Growth", |t, n| {
            let w = t.battlefield(P0, "Wastes");
            let z = t.battlefield(P0, "Wastes");
            let theirs = t.battlefield(P1, "Wastes");
            let c = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P0, "Wastes");
            assert!(act(t, P1, w, "any color", &[]).is_err(), "P0's land");
            choose_color(t, Color::Blue);
            act(t, P0, w, "any color", &[]).expect("{T}");
            assert_eq!(last_options(t).len(), 5, "any color");
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::U), 1);
            assert!(tapped(t, w));
            let gained =
                |t: &mut TestGame, id| activated(t, id).iter().any(|a| a.contains("any color"));
            assert!(gained(t, z));
            assert!(!gained(t, theirs), "you control");
            assert!(!gained(t, c), "lands");
            assert!(!gained(t, late), "the set is locked in");
            t.set_step(P0, Step::BeginningOfCombat);
            choose_color(t, Color::Red);
            act(t, P0, z, "any color", &[]).expect("in combat, too");
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 1);
            assert_eq!(t.g.player(P1).mana_pool.total(), 0);
            after_turn(t);
            assert!(!gained(t, z), "until end of turn");
        }),
        // "Until end of turn, Wizards you control gain "{T}: Counter target spell.""
        ("Psychic Trance", |t, n| {
            let w = t.battlefield(P0, "Fugitive Wizard");
            let w2 = t.battlefield(P0, "Tolarian Scholar");
            let not = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Fugitive Wizard");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(activated(t, w2).len(), 1);
            assert!(activated(t, not).is_empty(), "Wizards");
            assert!(activated(t, theirs).is_empty(), "you control");
            let late = t.battlefield(P0, "Fugitive Wizard");
            assert!(activated(t, late).is_empty(), "the set is locked in");
            let b = pay(t, P1, "Lightning Bolt");
            let s = t.cast(P1, b).target(pl(P0)).go();
            let e = act(t, P1, w, "counter target spell", &[obj(s)]);
            assert!(e.is_err(), "P0's Wizard");
            t.clear_answers();
            act(t, P0, w, "counter target spell", &[obj(s)]).expect("{T}");
            offers(t, &[obj(s)], &[obj(not), obj(theirs)]);
            assert!(tapped(t, w));
            t.resolve_all();
            assert_eq!(t.life(P0), 20, "countered");
            assert!(t.in_graveyard(P1, "Lightning Bolt"));
            after_turn(t);
            assert!(activated(t, w2).is_empty(), "until end of turn");
        }),
        // "Earthbend 3. Then each creature you control with power less than or equal to
        // that land's power gains hexproof and indestructible until end of turn. You gain
        // hexproof until end of turn."
        ("Earthshape", |t, n| {
            let l = t.battlefield_sick(P0, "Forest");
            let l2 = t.battlefield(P0, "Forest");
            let their_land = t.battlefield(P1, "Forest");
            let three = t.battlefield(P0, "Hill Giant");
            let two = t.battlefield(P0, "Grizzly Bears");
            let four = t.battlefield(P0, "Rumbling Baloth");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Voltaic Key");
            cast_resolve(t, P0, n, &[obj(l)]);
            offers(t, &[obj(l2)], &[obj(their_land), obj(two), obj(r)]);
            assert_eq!((pt(t, l), t.counters(l, "+1/+1")), ((3, 3), 3));
            assert!(t.obj_now(l).chars.is_land() && t.obj_now(l).is_creature());
            works(t, l, &[K::Haste]);
            for (id, gains) in [
                (l, true),
                (three, true),
                (two, true),
                (four, false),
                (theirs, false),
                (r, false),
            ] {
                let name = t.obj_now(id).chars.name.clone();
                assert_eq!(kw(t, id, K::Hexproof), gains, "{name}");
                assert_eq!(kw(t, id, K::Indestructible), gains, "{name}");
            }
            assert!(!destroyed(t, three) && destroyed(t, four));
            let bolt = "Lightning Bolt";
            assert!(
                !can_target(t, P1, bolt, pl(P0), pl(P1)),
                "you have hexproof"
            );
            assert!(!can_target(t, P1, bolt, obj(three), pl(P1)));
            assert!(
                can_target(t, P0, bolt, pl(P0), pl(P1)),
                "not your own spells"
            );
            after_turn(t);
            assert!(!kw(t, three, K::Hexproof) && !kw(t, three, K::Indestructible));
            t.set_step(P1, Step::PrecombatMain);
            assert!(can_target(t, P1, bolt, pl(P0), pl(P1)), "until end of turn");
            // The earthbent land stays a creature, and returns when it dies.
            assert_eq!(pt(t, l), (3, 3));
            kill(t, l);
            assert!(t.on_battlefield(l) && tapped(t, l), "returned tapped");
            assert!(!is_a(t, l, types::CardType::Creature));
            ruling!(
                "Earthshape",
                "If the spell or ability didn't have other targets, it won't resolve."
            );
            *t = TestGame::new(2);
            let l = t.battlefield(P0, "Forest");
            let c = t.battlefield(P0, "Memnite");
            cast_losing_target(t, n, l);
            assert!(!kw(t, c, K::Hexproof) && !kw(t, c, K::Indestructible));
            assert!(can_target(t, P1, bolt, pl(P0), pl(P1)));
            // "That land's power", whatever it is: earthbent again, it's 6/6.
            ruling!(
                "Earthshape",
                "You may target a land that is already a creature, perhaps because of a previous earthbend ability."
            );
            *t = TestGame::new(2);
            let l = t.battlefield(P0, "Forest");
            let six = t.battlefield(P0, "Craw Wurm");
            let nine = t.battlefield(P0, "Ancient Brontodon");
            cast_resolve(t, P0, n, &[obj(l)]);
            assert!(!kw(t, six, K::Hexproof), "power 3");
            cast_resolve(t, P0, n, &[obj(l)]);
            assert_eq!(pt(t, l), (6, 6));
            assert!(kw(t, six, K::Hexproof) && kw(t, six, K::Indestructible));
            assert!(!kw(t, nine, K::Hexproof));
        }),
    ]);
}

/// "Creatures you control also gain protection from the chosen color" with no color chosen
/// (no threshold): the creatures gain no ability at all, not even an empty protection.
#[test]
fn no_protection_is_gained_when_no_color_was_chosen() {
    cr!("607.5a", "608.2c");
    supported("Aven Warcraft");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Hill Giant");
    // "Creatures with no abilities get +2/+2."
    t.battlefield(P0, "Muraganda Petroglyphs");
    gy_n(&mut t, P0, "Forest", 6);
    assert_eq!(pt(&mut t, c), (3 + 2, 3 + 2));
    cast_resolve(&mut t, P0, "Aven Warcraft", &[]);
    assert_eq!(options_asked(&t), 0, "no color is chosen");
    assert_eq!(pt(&mut t, c), (3 + 2, 3 + 2 + 2), "still no abilities");
    assert!(!kw(&mut t, c, K::Protection));
    // Seven cards now, with the first one: a color is chosen, and it's an ability.
    choose_color(&mut t, Color::Black);
    cast_resolve(&mut t, P0, "Aven Warcraft", &[]);
    assert_eq!(pt(&mut t, c), (3, 3 + 2 + 2), "protection from black");
    assert!(kw(&mut t, c, K::Protection));
}
