//! Release-note item rulings-notes-2 (Marvel Super Heroes) — costs, mana, and when cards can
//! be played (CR 118, 305, 601, 602): permissions to play cards, X in a mana cost, mana for
//! abilities of some sources, delve, convoke, spree, storm, and power-up abilities activated
//! an additional time.

use crate::r_notes_2_common::next_turn;
use crate::r_oct26_1_common::{cast_resolve, e, named, plus1};
use crate::r_oct26_3_common::FOE;
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s02_common::{can_activate, can_attack, can_cast, can_play_land, destroy};
use crate::r_s04_common::{add_mana, can_cycle, cycle};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, attach_new, give_control, has_kw};
use crate::r_s08_common::mana_value;
use crate::r_s24_common::{pool, tapped};
use crate::r_s25_common::{cast_new, spell_copies, targets_of, x_of};
use crate::r_s29_common::choose_modes;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn empty_pool(t: &mut TestGame) {
    t.g.players[P0.idx()].mana_pool = Default::default();
}

// ---------------------------------------------------------------------------------------
// Permissions to play cards.
// ---------------------------------------------------------------------------------------

#[test]
fn mole_mans_lands_are_played_when_any_land_could_be() {
    cr!("305.1", "305.2a", "305.3", "601.3", "702.29a");
    release_note!("Mole Man, Moloid Master", "59f69797");
    release_note!("Mole Man, Moloid Master", "f8b2976f");
    supported("Mole Man, Moloid Master");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mole Man, Moloid Master");
    let forest = t.graveyard(P0, "Forest");
    let thicket = t.graveyard(P0, "Tranquil Thicket");
    let foreign = t.graveyard(P1, "Forest");
    let spell = t.graveyard(P0, "Memnite");
    let main = |t: &mut TestGame, id| can_play_land(t, P0, id);
    assert!(main(&mut t, forest) && main(&mut t, thicket));
    assert!(!main(&mut t, foreign) && !main(&mut t, spell));
    // Only lands: a creature card that costs {0} stays where it is.
    assert!(!can_cast(&mut t, P0, spell, CastMethod::Normal));
    // Cycling {G} works only from the hand.
    add_mana(&mut t, P0, ManaType::G, 2);
    assert!(!can_cycle(&mut t, P0, thicket));
    let in_hand = t.hand(P0, "Tranquil Thicket");
    assert!(can_cycle(&mut t, P0, in_hand));
    // Not with something on the stack, in another step, or on another player's turn.
    cast_new(&mut t, P0, "Lightning Bolt", &[FOE]);
    assert!(!main(&mut t, forest));
    t.resolve_all();
    assert!(main(&mut t, forest));
    for (p, step) in [
        (P0, Step::Upkeep),
        (P0, Step::BeginningOfCombat),
        (P0, Step::End),
        (P1, Step::PrecombatMain),
    ] {
        t.set_step(p, step);
        assert!(!main(&mut t, forest), "{step:?}");
    }
    // One land each turn, from either zone.
    for first in [forest, in_hand] {
        let mut u = TestGame::new(2);
        u.battlefield(P0, "Mole Man, Moloid Master");
        let yard = [u.graveyard(P0, "Forest"), u.graveyard(P0, "Forest")];
        let hand = u.hand(P0, "Forest");
        let play = if first == forest { yard[0] } else { hand };
        u.play_land(P0, play).unwrap();
        u.resolve_all();
        assert_eq!(tokens(&u, P0).len(), 1, "landfall");
        assert!(!can_play_land(&mut u, P0, yard[1]));
        assert!(!can_play_land(&mut u, P0, hand));
        next_turn(&mut u, P0, Step::PrecombatMain);
        assert!(can_play_land(&mut u, P0, yard[1]));
    }
}

#[test]
fn moonstones_cards_are_played_for_their_costs_at_their_times() {
    cr!("305.1", "305.2a", "307.1", "601.2f", "611.2a");
    release_note!("Moonstone, Harsh Mistress", "eb9d77e7");
    supported("Moonstone, Harsh Mistress");
    // P0 discards a land, a creature, an instant and a sorcery during P1's turn.
    let names = ["Forest", "Grizzly Bears", "Lightning Bolt", "Mind Rot"];
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Moonstone, Harsh Mistress");
    t.set_step(P1, Step::PrecombatMain);
    let cards = names.map(|n| t.hand(P0, n));
    for c in cards {
        t.answer_yes(P0, true);
        t.g.discard(P0, c, None);
        t.g.flush_events();
        t.resolve_all();
        assert_eq!(t.zone(c), Zone::Exile, "{}", t.dump_log());
    }
    let cards = cards.map(|c| t.g.current(c));
    let playable = |t: &mut TestGame| {
        let mut v = vec![];
        for (c, n) in cards.into_iter().zip(names) {
            let ok = if n == "Forest" {
                can_play_land(t, P0, c)
            } else {
                can_cast(t, P0, c, CastMethod::Normal)
            };
            if ok {
                v.push(n);
            }
        }
        v
    };
    // Costs have to be paid: nothing without mana, on P1's turn.
    assert!(playable(&mut t).is_empty());
    let lands: Vec<ObjectId> = ["Mountain", "Forest", "Swamp", "Wastes", "Wastes"]
        .map(|l| t.battlefield(P0, l))
        .to_vec();
    assert_eq!(playable(&mut t), ["Lightning Bolt"]);
    // P0's next turn.
    t.advance_to(P0, Step::Upkeep);
    assert_eq!(playable(&mut t), ["Lightning Bolt"]);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(playable(&mut t), names);
    cast_new(&mut t, P0, "Shock", &[FOE]);
    assert_eq!(playable(&mut t), ["Lightning Bolt"]);
    t.resolve_all();
    // Playing the land is the turn's land play.
    let other = t.hand(P0, "Forest");
    t.play_land(P0, cards[0]).unwrap();
    assert!(!can_play_land(&mut t, P0, other));
    // The creature costs {1}{G}.
    let untapped = |t: &TestGame| lands.iter().filter(|l| !tapped(t, **l)).count();
    let before = untapped(&t) + usize::from(!tapped(&t, t.g.current(cards[0])));
    t.cast(P0, cards[1]).go();
    let after = untapped(&t) + usize::from(!tapped(&t, t.g.current(cards[0])));
    assert_eq!(before - after, 2);
    t.resolve_all();
    // "until the end of your next turn".
    t.advance_to(P0, Step::End);
    assert_eq!(playable(&mut t), ["Lightning Bolt"]);
    t.advance_to(P1, Step::PrecombatMain);
    assert!(playable(&mut t).is_empty());
    // Declined: the card stays in the graveyard, and isn't playable.
    let bolt = t.hand(P0, "Lightning Bolt");
    t.answer_yes(P0, false);
    t.g.discard(P0, bolt, None);
    t.g.flush_events();
    t.resolve_all();
    assert_eq!(t.zone(bolt), Zone::Graveyard(P0));
    // Discarded on P0's own turn: until the end of the turn after.
    t.advance_to(P0, Step::PrecombatMain);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.answer_yes(P0, true);
    t.g.discard(P0, bolt, None);
    t.g.flush_events();
    t.resolve_all();
    let bolt = t.g.current(bolt);
    for (p, ok) in [(P1, true), (P0, true), (P1, false)] {
        t.advance_to(p, Step::Upkeep);
        assert_eq!(can_cast(&mut t, P0, bolt, CastMethod::Normal), ok);
    }
}

#[test]
fn thors_exiled_card_is_played_for_its_cost_at_its_time() {
    cr!("307.1", "304.1", "601.2f", "611.2a");
    release_note!("Thor, God of Thunder", "a27f05de");
    supported("Thor, God of Thunder");
    // (card, castable with the stack empty, castable with a spell on it, its cost)
    for (card, holding, cost) in [
        ("Mind Rot", false, 3),
        ("Lightning Bolt", true, 1),
        ("Bonesplitter", false, 1),
    ] {
        let mut t = TestGame::new(2);
        let c = t.graveyard(P0, card);
        t.answer_targets(P0, &[e(c)]);
        enter(&mut t, P0, "Thor, God of Thunder");
        t.resolve_all();
        assert_eq!(t.zone(c), Zone::Exile);
        let c = t.g.current(c);
        assert!(!can_cast(&mut t, P0, c, CastMethod::Normal), "no mana");
        add_mana(&mut t, P0, ManaType::B, 3);
        add_mana(&mut t, P0, ManaType::R, 3);
        assert!(can_cast(&mut t, P0, c, CastMethod::Normal), "{card}");
        // With another spell on the stack; and at another time.
        cast_new(&mut t, P1, "Shock", &[Entity::Player(P1)]);
        assert_eq!(
            can_cast(&mut t, P0, c, CastMethod::Normal),
            holding,
            "{card}"
        );
        t.resolve_all();
        let before = t.g.player(P0).mana_pool.total();
        t.answer_targets(P0, &[FOE]);
        t.cast(P0, c).go();
        assert_eq!(before - t.g.player(P0).mana_pool.total(), cost);
        t.clear_answers();
    }
}

// ---------------------------------------------------------------------------------------
// X in a mana cost.
// ---------------------------------------------------------------------------------------

#[test]
fn the_scarlet_witch_counts_the_x_that_was_chosen() {
    cr!("202.3e", "601.2b", "601.2f", "107.3a");
    release_note!("The Scarlet Witch", "9a9c6f70");
    supported("The Scarlet Witch");
    // Blaze costs {X}{R}. With the Witch's power 2, it costs {2} less once its mana value is
    // 4. Volcanic Geyser costs {X}{R}{R}.
    for (spell, x, counters, cost) in [
        ("Blaze", 2, 0, 3),
        ("Blaze", 3, 0, 2),
        ("Blaze", 5, 0, 4),
        ("Blaze", 3, 1, 1),
        // The reduction doesn't reach the {R}.
        ("Blaze", 3, 3, 1),
        ("Volcanic Geyser", 1, 0, 3),
        ("Volcanic Geyser", 2, 0, 2),
    ] {
        let mut t = TestGame::new(2);
        let witch = t.battlefield(P0, "The Scarlet Witch");
        crate::r_s29_common::put_counters(&mut t, witch, "+1/+1", counters);
        add_mana(&mut t, P0, ManaType::R, 10);
        let s = t.hand(P0, spell);
        t.cast(P0, s).x(x).target(FOE).go();
        let paid = 10 - pool(&t, P0, ManaType::R);
        assert_eq!(paid, cost, "{spell} for {x}, {counters} counters");
        assert_eq!(x_of(&t, t.g.current(s)), Some(x as i32));
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - x as i32);
    }
}

#[test]
fn x_is_zero_in_a_library_a_graveyard_and_on_the_battlefield() {
    cr!("202.3e", "107.3g", "701.23a");
    release_note!("Vision Quest", "4892d78b");
    release_note!("Iron Man, Titan of Innovation", "951151e6");
    supported("Vision Quest");
    supported("Iron Man, Titan of Innovation");
    // Vision Quest with X = 1 finds Hangarback Walker ({X}{X}), in either zone, but not
    // Ornithopter of Paradise ({2}).
    supported("Hangarback Walker");
    for from_library in [true, false] {
        let mut t = TestGame::new(2);
        t.g.search_finds_by_default = true;
        let zone = if from_library {
            Zone::Library(P0)
        } else {
            Zone::Graveyard(P0)
        };
        let walker = t.place_def(P0, mtg_engine::card::card("Hangarback Walker"), zone);
        let bird = t.place_def(P0, mtg_engine::card::card("Ornithopter of Paradise"), zone);
        // With X = 1, so that it's a 1/1 that stays.
        add_mana(&mut t, P0, ManaType::U, 2);
        add_mana(&mut t, P0, ManaType::R, 1);
        let s = t.hand(P0, "Vision Quest");
        t.cast(P0, s).x(1).go();
        let from = t.asked().len();
        t.resolve_all();
        let offered = crate::r_p154_common::entity_candidates(&t, P0, from);
        assert!(offered.iter().all(|c| !c.contains(&e(bird))), "{offered:?}");
        assert!(t.on_battlefield(walker), "{}", t.dump_log());
        assert_eq!(plus1(&t, walker), 1);
        assert!(!t.on_battlefield(bird));
    }
    // Iron Man: "sacrifice a noncreature artifact ... an artifact card with mana value equal
    // to 1 plus the sacrificed artifact's mana value". An Astral Cornucopia ({X}{X}{X}) with
    // two counters is 0, so a card with mana value 1 is found: not another Cornucopia or a
    // Hangarback Walker, which are 0 too, nor Mind Stone.
    let mut t = TestGame::new(2);
    let iron = t.battlefield(P0, "Iron Man, Titan of Innovation");
    let horn = t.battlefield(P0, "Astral Cornucopia");
    crate::r_s29_common::put_counters(&mut t, horn, "charge", 2);
    assert_eq!(mana_value(&t, horn), 0);
    let library = [
        "Bonesplitter",
        "Astral Cornucopia",
        "Mind Stone",
        "Hangarback Walker",
    ]
    .map(|n| t.library_top(P0, n));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(horn)]);
    t.answer_choose(P0, &[e(library[0])]);
    let from = t.asked().len();
    attack_with(&mut t, &[(iron, FOE)]);
    t.resolve_all();
    assert!(!t.on_battlefield(horn));
    assert!(
        t.on_battlefield(library[0]) && tapped(&t, library[0]),
        "{}",
        t.dump_log()
    );
    let offered = crate::r_p154_common::entity_candidates(&t, P0, from);
    let searched = offered.last().unwrap();
    assert_eq!(searched, &vec![e(library[0])]);
}

// ---------------------------------------------------------------------------------------
// Mana for abilities of some sources, and abilities as though a creature had haste.
// ---------------------------------------------------------------------------------------

fn name_a_color(t: &mut TestGame, c: Color) {
    let i = [
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ]
    .iter()
    .position(|x| *x == c)
    .unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
}

#[test]
fn mana_for_abilities_of_a_kind_of_source_works_in_every_zone() {
    cr!("106.6", "113.7", "702.73a", "109.2");
    release_note!("Shang-Chi, Master of Kung Fu", "6b36ca90");
    release_note!("Villainous Hideout", "535e3901");
    supported("Shang-Chi, Master of Kung Fu");
    supported("Villainous Hideout");
    // Two mana of one color, from Shang-Chi or two Villainous Hideouts. (card, its zone, the
    // color its ability needs, a creature source, a Villain source)
    let cases = [
        // Landcycling and cycling, of cards in hand.
        ("Roxxon Brutes", "hand", Color::Black, true, true),
        ("Barkhide Mauler", "hand", Color::Black, true, false),
        ("Tranquil Thicket", "hand", Color::Green, false, false),
        // From the graveyard.
        (
            "Reassembling Skeleton",
            "graveyard",
            Color::Black,
            true,
            false,
        ),
        // On the battlefield: changeling has every creature type.
        ("Mirror Entity", "battlefield", Color::Black, true, true),
        ("Mind Stone", "battlefield", Color::Black, false, false),
    ];
    for (name, zone, color, creature, villain) in cases {
        supported(name);
        for hideout in [false, true] {
            let mut t = TestGame::new(2);
            let sources: Vec<ObjectId> = if hideout {
                (0..2)
                    .map(|_| t.battlefield(P0, "Villainous Hideout"))
                    .collect()
            } else {
                vec![t.battlefield(P0, "Shang-Chi, Master of Kung Fu")]
            };
            for s in &sources {
                name_a_color(&mut t, color);
                activate_containing(&mut t, P0, *s, "any").unwrap();
                t.g.objects[s.0 as usize].tapped = true;
            }
            assert_eq!(t.g.player(P0).mana_pool.total(), 2, "{name}");
            let c = match zone {
                "hand" => t.hand(P0, name),
                "graveyard" => t.graveyard(P0, name),
                _ => t.battlefield(P0, name),
            };
            t.answer(P0, DecisionKind::X, Answer::Number(2));
            let used = match (zone, name) {
                ("hand", "Tranquil Thicket" | "Barkhide Mauler" | "Roxxon Brutes") => {
                    cycle(&mut t, P0, c, 0).is_ok()
                }
                (_, "Mind Stone") => activate_containing(&mut t, P0, c, "Draw").is_ok(),
                _ => t.activate(P0, c, 0, &[]).is_ok(),
            };
            let want = if hideout { villain } else { creature };
            assert_eq!(used, want, "{name}, hideout: {hideout}");
        }
    }
    // A Villain card in the graveyard: Morbius the Living Vampire's "{U}{B}, Exile this card
    // from your graveyard: Look at the top three cards of your library. ..."
    supported("Morbius the Living Vampire");
    let mut t = TestGame::new(2);
    let morbius = t.graveyard(P0, "Morbius the Living Vampire");
    for color in [Color::Blue, Color::Black] {
        assert!(t.activate(P0, morbius, 0, &[]).is_err());
        let hideout = t.battlefield(P0, "Villainous Hideout");
        name_a_color(&mut t, color);
        activate_containing(&mut t, P0, hideout, "any").unwrap();
    }
    t.activate(P0, morbius, 0, &[]).unwrap();
    assert_eq!(t.zone(morbius), Zone::Exile);
}

#[test]
fn shang_chi_gives_no_haste() {
    cr!("302.6", "609.4", "508.1a");
    release_note!("Shang-Chi, Master of Kung Fu", "6ea11a94");
    let mut t = TestGame::new(2);
    // His own ability too.
    let shang = t.battlefield_sick(P0, "Shang-Chi, Master of Kung Fu");
    let pinger = t.battlefield_sick(P0, "Prodigal Pyromancer");
    let foreign = t.battlefield_sick(P1, "Prodigal Pyromancer");
    let taken = t.battlefield(P1, "Prodigal Pyromancer");
    t.g.recompute();
    assert!(can_activate(&mut t, P0, pinger));
    assert!(!can_activate(&mut t, P1, foreign));
    // As soon as P0 controls it.
    give_control(&mut t, taken, P0);
    t.g.objects[taken.0 as usize].summoning_sick = true;
    assert!(can_activate(&mut t, P0, taken));
    activate_containing(&mut t, P0, shang, "any").expect("his own mana ability");
    t.activate(P0, pinger, 0, &[FOE]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 19);
    assert!([shang, pinger, taken]
        .iter()
        .all(|c| !has_kw(&t, *c, KeywordKind::Haste)));
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(!can_attack(&mut t, shang) && !can_attack(&mut t, taken));
}

// ---------------------------------------------------------------------------------------
// Power-up abilities activated an additional time (Wonder Man).
// ---------------------------------------------------------------------------------------

const WONDER_MAN: &str = "Wonder Man, Hollywood Hero";

/// Whether P0, with plenty of mana, can activate the power-up ability of `c`; if so they do.
fn power_up(t: &mut TestGame, c: ObjectId) -> bool {
    empty_pool(t);
    for ty in [ManaType::R, ManaType::U] {
        add_mana(t, P0, ty, 10);
    }
    t.answer(P0, DecisionKind::X, Answer::Number(1));
    let ok = activate_containing(t, P0, c, "+1/+1 counter").is_ok();
    t.clear_answers();
    t.resolve_all();
    ok
}

/// How many times in a row P0 can activate it.
fn power_ups(t: &mut TestGame, c: ObjectId) -> usize {
    (0..9).take_while(|_| power_up(t, c)).count()
}

#[test]
fn each_wonder_man_allows_one_more_power_up() {
    cr!("702.193a", "602.5b", "611.3a");
    release_note!("Wonder Man, Hollywood Hero", "18c4a5d9");
    release_note!("Wonder Man, Hollywood Hero", "458840f7");
    supported(WONDER_MAN);
    supported("Stature, Size Shifter");
    for n in 0..=3 {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Mirror Gallery");
        let men: Vec<ObjectId> = (0..n).map(|_| t.battlefield(P0, WONDER_MAN)).collect();
        // An opponent's changes nothing.
        t.battlefield(P1, WONDER_MAN);
        let stature = t.battlefield(P0, "Stature, Size Shifter");
        assert_eq!(power_ups(&mut t, stature), 1 + n);
        assert_eq!(plus1(&t, stature) as usize, 1 + n);
        // His own ability as well.
        for m in men {
            assert_eq!(power_ups(&mut t, m), 1 + n);
        }
        // On later turns too: "only once" is for as long as it's on the battlefield.
        next_turn(&mut t, P0, Step::PrecombatMain);
        assert_eq!(power_ups(&mut t, stature), 0);
    }
}

#[test]
fn another_wonder_man_doesnt_start_the_count_again() {
    cr!("702.193a", "602.5b", "400.7");
    release_note!("Wonder Man, Hollywood Hero", "14f2ebd8");
    // (activations with the first Wonder Man, then without, then with a new one)
    for (first, without, with_new) in [(2, 0, 0), (1, 0, 1), (0, 1, 1)] {
        let mut t = TestGame::new(2);
        let man = t.battlefield(P0, WONDER_MAN);
        let stature = t.battlefield(P0, "Stature, Size Shifter");
        for _ in 0..first {
            assert!(power_up(&mut t, stature));
        }
        destroy(&mut t, man);
        assert_eq!(power_ups(&mut t, stature), without, "{first}");
        cast_new(&mut t, P0, WONDER_MAN, &[]);
        t.resolve_all();
        assert_eq!(named(&t, P0, WONDER_MAN).len(), 1);
        assert_eq!(power_ups(&mut t, stature), with_new, "{first}");
        // The new Wonder Man's own ability is a new object's: twice.
        let new = named(&t, P0, WONDER_MAN)[0];
        assert_eq!(power_ups(&mut t, new), 2);
    }
}

// ---------------------------------------------------------------------------------------
// World War Hulk's first chapter: "The next red or green creature spell you cast this turn
// can be cast without paying its mana cost."
// ---------------------------------------------------------------------------------------

#[test]
fn only_the_next_creature_spell_is_free_even_if_its_cost_is_paid() {
    cr!("601.2b", "118.9", "611.2f");
    release_note!("World War Hulk", "5bd180ca");
    supported("World War Hulk");
    for pay in [false, true] {
        let mut t = TestGame::new(2);
        enter(&mut t, P0, "World War Hulk");
        t.resolve_all();
        let (a, b) = (t.hand(P0, "Hill Giant"), t.hand(P0, "Craw Wurm"));
        let blue = t.hand(P0, "Air Elemental");
        let bolt = t.hand(P0, "Lightning Bolt");
        for c in [a, b] {
            assert!(can_cast(&mut t, P0, c, CastMethod::Free));
        }
        for c in [blue, bolt] {
            assert!(!can_cast(&mut t, P0, c, CastMethod::Free));
        }
        // A blue creature spell and a red instant in between aren't the ones meant.
        cast_resolve(&mut t, P0, "Merfolk of the Pearl Trident", &[]);
        cast_resolve(&mut t, P0, "Lightning Bolt", &[FOE]);
        assert!(can_cast(&mut t, P0, a, CastMethod::Free));
        if pay {
            add_mana(&mut t, P0, ManaType::R, 4);
            t.cast(P0, a).method(CastMethod::Normal).go();
            assert_eq!(pool(&t, P0, ManaType::R), 0);
        } else {
            t.cast(P0, a).method(CastMethod::Free).go();
        }
        assert!(!can_cast(&mut t, P0, b, CastMethod::Free), "pay: {pay}");
        t.resolve_all();
        assert!(!can_cast(&mut t, P0, b, CastMethod::Free), "pay: {pay}");
    }
    // Only this turn's.
    let mut t = TestGame::new(2);
    enter(&mut t, P0, "World War Hulk");
    t.resolve_all();
    let a = t.hand(P0, "Hill Giant");
    next_turn(&mut t, P0, Step::PrecombatMain);
    assert!(!can_cast(&mut t, P0, a, CastMethod::Free));
}

// ---------------------------------------------------------------------------------------
// Delve, convoke, spree and storm.
// ---------------------------------------------------------------------------------------

#[test]
fn delve_pays_for_generic_mana_only() {
    cr!("702.66a", "702.66b", "202.3", "601.2h");
    release_note!("Dig Through Time", "ab15ddb2");
    release_note!("Dig Through Time", "32b4c447");
    release_note!("Dig Through Time", "e9fe6fd6");
    supported("Dig Through Time");
    // (cards exiled, blue mana paid, whether Sphere of Resistance adds {1})
    for (exiled, paid, sphere, ok) in [
        (0, 8, false, true),
        (3, 5, false, true),
        (6, 2, false, true),
        // The colored mana can't be paid for by exiling cards.
        (7, 1, false, false),
        (6, 2, true, false),
        (7, 2, true, true),
    ] {
        let mut t = TestGame::new(2);
        if sphere {
            t.battlefield(P1, "Sphere of Resistance");
        }
        let yard: Vec<Entity> = (0..9).map(|_| e(t.graveyard(P0, "Forest"))).collect();
        add_mana(&mut t, P0, ManaType::U, paid);
        let dig = t.hand(P0, "Dig Through Time");
        t.answer_choose(P0, &yard[..exiled]);
        // (With fewer cards exiled than the mana needs, the engine exiles more.)
        let r = t.cast(P0, dig).try_go();
        assert_eq!(r.is_ok(), ok, "{exiled} {paid} {sphere}");
        if ok {
            assert_eq!(pool(&t, P0, ManaType::U), 0);
            assert_eq!(t.graveyard_size(P0), 9 - exiled);
            assert_eq!(mana_value(&t, dig), 8);
            let card = mtg_engine::card::card("Dig Through Time");
            assert_eq!(t.obj(dig).chars.mana_cost, card.front().chars.mana_cost);
        } else {
            assert_eq!(t.graveyard_size(P0), 9);
        }
    }
    // Nor can more cards be exiled than there is generic mana to pay for: six, or seven with
    // the Sphere.
    for sphere in [false, true] {
        let mut t = TestGame::new(2);
        if sphere {
            t.battlefield(P1, "Sphere of Resistance");
        }
        let most = 6 + usize::from(sphere);
        let yard: Vec<Entity> = (0..9).map(|_| e(t.graveyard(P0, "Forest"))).collect();
        add_mana(&mut t, P0, ManaType::U, 2);
        let dig = t.hand(P0, "Dig Through Time");
        let from = t.asked().len();
        t.answer_choose(P0, &yard[..most + 1]);
        t.cast(P0, dig).go();
        let offered: Vec<u32> = t
            .offered_since(from)
            .iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseEntities { max, .. } => Some(*max),
                _ => None,
            })
            .collect();
        assert_eq!(offered, [most as u32]);
        assert_eq!(t.graveyard_size(P0), 9 - most);
    }
}

#[test]
fn convoke_pays_part_of_a_cost_with_x() {
    cr!("702.51a", "702.51b", "601.2b", "601.2f", "601.2h");
    release_note!("Return to the Ranks", "0414729e");
    release_note!("Return to the Ranks", "968251c9");
    supported("Return to the Ranks");
    // X = 3: {3}{W}{W}. A white creature pays {W}, two red ones {2}: {1}{W} is left.
    // (mana available, whether that's enough)
    for (white, colorless, ok) in [(1, 1, true), (2, 0, true), (0, 2, false), (1, 0, false)] {
        let mut t = TestGame::new(2);
        let cards = [0; 3].map(|_| t.graveyard(P0, "Grizzly Bears"));
        let helpers = [
            t.battlefield(P0, "Suntail Hawk"),
            // Summoning sickness doesn't matter: no {T} is paid.
            t.battlefield_sick(P0, "Hill Giant"),
            t.battlefield(P0, "Raging Goblin"),
        ];
        add_mana(&mut t, P0, ManaType::W, white);
        add_mana(&mut t, P0, ManaType::C, colorless);
        let s = t.hand(P0, "Return to the Ranks");
        t.answer(P0, DecisionKind::X, Answer::Number(3));
        t.answer_targets(P0, &cards.map(e));
        t.answer_choose(P0, &helpers.map(e));
        let r = t.cast(P0, s).try_go();
        assert_eq!(r.is_ok(), ok, "{white} {colorless}");
        if ok {
            assert!(helpers.iter().all(|c| tapped(&t, *c)));
            assert_eq!(t.g.player(P0).mana_pool.total(), 0);
            assert_eq!(targets_of(&t, t.g.current(s)).len(), 3);
            t.resolve_all();
            assert_eq!(named(&t, P0, "Grizzly Bears").len(), 3);
        }
    }
    // A white creature can pay for generic mana; a red one can't pay for {W}: with three red
    // creatures and one white mana, X = 2 ({2}{W}{W}) can't be paid.
    for (creature, ok) in [("Suntail Hawk", true), ("Raging Goblin", false)] {
        let mut t = TestGame::new(2);
        let cards = [0; 2].map(|_| t.graveyard(P0, "Grizzly Bears"));
        let helpers = [0; 3].map(|_| t.battlefield(P0, creature));
        add_mana(&mut t, P0, ManaType::W, 1);
        let s = t.hand(P0, "Return to the Ranks");
        t.answer(P0, DecisionKind::X, Answer::Number(2));
        t.answer_targets(P0, &cards.map(e));
        t.answer_choose(P0, &helpers.map(e));
        assert_eq!(t.cast(P0, s).try_go().is_ok(), ok, "{creature}");
    }
}

#[test]
fn spree_costs_are_paid_for_each_mode_chosen() {
    cr!("702.172a", "700.2h", "601.2b", "601.2f");
    release_note!("Final Showdown", "1c88705f");
    release_note!("Three Steps Ahead", "1c88705f");
    // Final Showdown {W}: + {1}, + {1}, + {3}{W}{W}. Three Steps Ahead {U}: + {1}{U} (counter
    // target spell), + {3} (copy a creature you control), + {2} (draw two, discard one).
    type Case = (&'static str, ManaType, &'static [usize], u32);
    let cases: [Case; 10] = [
        ("Final Showdown", ManaType::W, &[0], 2),
        ("Final Showdown", ManaType::W, &[1], 2),
        ("Final Showdown", ManaType::W, &[2], 6),
        ("Final Showdown", ManaType::W, &[0, 1], 3),
        ("Final Showdown", ManaType::W, &[1, 2], 7),
        ("Final Showdown", ManaType::W, &[0, 1, 2], 8),
        ("Three Steps Ahead", ManaType::U, &[0], 3),
        ("Three Steps Ahead", ManaType::U, &[1, 2], 6),
        ("Three Steps Ahead", ManaType::U, &[0, 2], 5),
        ("Three Steps Ahead", ManaType::U, &[0, 1, 2], 8),
    ];
    for (name, ty, modes, cost) in cases {
        supported(name);
        for short in [false, true] {
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let bolt = cast_new(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
            add_mana(&mut t, P0, ty, cost - u32::from(short));
            let s = t.hand(P0, name);
            choose_modes(&mut t, P0, modes);
            if name == "Three Steps Ahead" {
                for m in modes {
                    match m {
                        0 => {
                            t.answer_targets(P0, &[e(bolt)]);
                        }
                        1 => {
                            t.answer_targets(P0, &[e(bears)]);
                        }
                        _ => {}
                    }
                }
            }
            let r = t.cast(P0, s).try_go();
            if short {
                // Not those modes, at least.
                let chosen_all =
                    r.is_ok() && t.obj(s).stack.as_ref().unwrap().chosen.len() == modes.len();
                assert!(!chosen_all, "{name} {modes:?}");
            } else {
                assert!(r.is_ok(), "{name} {modes:?}: {r:?}");
                assert_eq!(t.g.player(P0).mana_pool.total(), 0, "{name} {modes:?}");
                // An additional cost: the mana value is still 1.
                assert_eq!(mana_value(&t, s), 1);
            }
        }
        // One or more modes: with only its mana cost, it can't be cast.
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Grizzly Bears");
        add_mana(&mut t, P0, ty, 1);
        let s = t.hand(P0, name);
        assert!(!can_cast(&mut t, P0, s, CastMethod::Normal), "{name}");
    }
}

#[test]
fn storm_copies_the_spell_for_each_spell_cast_before_it() {
    cr!("702.40a", "707.10c", "611.2f");
    release_note!("Storm, Force of Nature", "5d8c4ccb");
    supported("Storm, Force of Nature");
    for before in 0..=2u32 {
        let mut t = TestGame::new(2);
        let storm = t.battlefield(P0, "Storm, Force of Nature");
        let giant = t.battlefield(P1, "Darksteel Colossus");
        // Spells cast before it this turn, whoever cast them, even one that was countered.
        if before >= 1 {
            let s = cast_new(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
            cast_resolve(&mut t, P0, "Unsubstantiate", &[e(s)]);
        }
        let earlier = 2 * before.min(1) + before.saturating_sub(1);
        if before == 2 {
            cast_resolve(&mut t, P0, "Grizzly Bears", &[]);
        }
        t.set_step(P0, Step::BeginningOfCombat);
        t.attack(&[(storm, FOE)], &[]);
        t.resolve_all();
        assert_eq!(t.life(P1), 17);
        cast_new(&mut t, P0, "Shock", &[FOE]);
        t.settle();
        assert_eq!(t.stack_len(), 2, "the storm ability");
        // The first copy gets a new target, the others keep theirs.
        crate::r_s25_common::change_copy_targets(&mut t, P0, &[Some(e(giant))]);
        for _ in 1..earlier.max(1) {
            crate::r_s25_common::keep_copy_targets(&mut t, P0);
        }
        t.resolve();
        let copies = spell_copies(&t);
        assert_eq!(copies.len() as u32, earlier);
        t.clear_answers();
        t.resolve_all();
        let to_player = 2 * (1 + earlier.saturating_sub(1)) as i32;
        assert_eq!(t.life(P1), 17 - to_player, "{before}");
        assert_eq!(t.obj_now(giant).damage, if earlier > 0 { 2 } else { 0 });
        // The copies weren't cast; the next spell doesn't have storm.
        cast_new(&mut t, P0, "Shock", &[FOE]);
        t.settle();
        assert_eq!(t.stack_len(), 1);
    }
}

// ---------------------------------------------------------------------------------------
// Spider-Woman: "That creature can't become untapped for as long as you control
// Spider-Woman."
// ---------------------------------------------------------------------------------------

/// P0's Spider-Woman enters and taps P1's `card`, which can't become untapped.
fn webbed(t: &mut TestGame, card: ObjectId) -> ObjectId {
    supported("Spider-Woman, Secret Agent");
    t.answer_targets(P0, &[e(card)]);
    let jess = enter(t, P0, "Spider-Woman, Secret Agent");
    t.resolve_all();
    assert!(tapped(t, card));
    jess
}

#[test]
fn a_creature_that_cant_become_untapped_cant_be_untapped_for_a_cost() {
    cr!("118.3", "614.17b", "107.6", "611.2b", "101.2");
    release_note!("Spider-Woman, Secret Agent", "2fda3a3f");
    // Pili-Pala: "{2}, {Q}: Add one mana of any color." Order of Whiteclay: "{1}{W}{W}, {Q}:
    // Return target creature card ...".
    for (name, needle) in [
        ("Pili-Pala", "Add one"),
        ("Order of Whiteclay", "Return target"),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        let c = t.battlefield(P1, name);
        let bears = t.graveyard(P1, "Grizzly Bears");
        let jess = webbed(&mut t, c);
        let untap_for_it = |t: &mut TestGame| {
            add_mana(t, P1, ManaType::W, 3);
            t.answer_targets(P1, &[e(bears)]);
            let ok = activate_containing(t, P1, c, needle).is_ok();
            t.clear_answers();
            ok
        };
        assert!(!untap_for_it(&mut t), "{name}");
        // It doesn't untap in its untap step, or by an effect.
        t.advance_to(P1, Step::Upkeep);
        assert!(tapped(&t, c));
        assert!(!t.g.untap(c));
        t.advance_to(P1, Step::PrecombatMain);
        assert!(!untap_for_it(&mut t), "{name}");
        // Once P0 no longer controls Spider-Woman, it can; and that's the end of the effect,
        // even if P0 controls her again.
        give_control(&mut t, jess, P1);
        give_control(&mut t, jess, P0);
        assert!(untap_for_it(&mut t), "{name}");
        assert!(!tapped(&t, c));
    }
    // "Untap a tapped creature you control" as a cost (Halo Fountain: "{W}, {T}, Untap a
    // tapped creature you control: Create a 1/1 ..."): only another one will do. The same for
    // an additional cost of a spell.
    supported("Halo Fountain");
    let spell = crate::r_s01_common::custom_card(
        "Wake-Up Call",
        "Instant",
        "{W}",
        None,
        "As an additional cost to cast this spell, untap a tapped creature you control.\nYou gain 3 life.",
    );
    let spell = std::sync::Arc::new(spell);
    for as_spell in [false, true] {
        for with_another in [false, true] {
            let mut t = TestGame::new(2);
            let giant = t.battlefield(P1, "Hill Giant");
            let fountain = t.battlefield(P1, "Halo Fountain");
            webbed(&mut t, giant);
            let another = t.battlefield(P1, "Grizzly Bears");
            if with_another {
                t.g.tap(another);
            }
            t.set_step(P1, Step::PrecombatMain);
            add_mana(&mut t, P1, ManaType::W, 1);
            let ok = if as_spell {
                let c = t.place_def(P1, spell.clone(), Zone::Hand(P1));
                t.cast(P1, c).try_go().is_ok()
            } else {
                activate_containing(&mut t, P1, fountain, "Untap a tapped creature").is_ok()
            };
            assert_eq!(ok, with_another, "spell: {as_spell}");
            assert!(tapped(&t, giant));
            assert!(!tapped(&t, another));
        }
    }
    // A resolving effect that lets a player untap it: Soldevi Golem's "you may untap target
    // tapped creature an opponent controls. If you do, untap this creature.", whose choice
    // isn't available.
    supported("Soldevi Golem");
    for webbed_giant in [false, true] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        t.g.tap(giant);
        if webbed_giant {
            webbed(&mut t, giant);
        }
        let golem = t.battlefield(P0, "Soldevi Golem");
        t.g.tap(golem);
        t.set_step(P1, Step::PostcombatMain);
        t.answer_targets(P0, &[e(giant)]);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        t.answer_yes(P0, true);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(tapped(&t, giant), webbed_giant, "{}", t.dump_log());
        assert_eq!(tapped(&t, golem), webbed_giant);
        if webbed_giant {
            assert!(!t.asked()[from..]
                .iter()
                .any(|(_, d)| matches!(d, Decision::YesNo { .. })));
        }
    }
}

#[test]
fn an_untapping_that_cant_happen_isnt_replaced() {
    cr!("614.17c", "614.17b", "122.1d", "502.3");
    // A stun counter: "If a permanent with a stun counter on it would become untapped, instead
    // remove a stun counter from it." Freyalise's Winds: "If a permanent with a wind counter
    // on it would untap during its controller's untap step, remove all wind counters from it
    // instead." While the creature can't become untapped, neither counter is removed, not
    // even to pay {Q}; afterwards they are.
    supported("Freyalise's Winds");
    for counter in ["stun", "wind"] {
        for with_web in [true, false] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Freyalise's Winds");
            let c = t.battlefield(P1, "Order of Whiteclay");
            let bears = t.graveyard(P1, "Grizzly Bears");
            if with_web {
                webbed(&mut t, c);
            } else {
                t.g.tap(c);
            }
            // (Freyalise's Winds put a wind counter on it as it became tapped.)
            t.g.flush_events();
            t.resolve_all();
            for n in ["stun", "wind"] {
                t.g.obj_mut(c)
                    .counters
                    .insert(n.into(), u32::from(n == counter));
            }
            t.advance_to(P1, Step::Upkeep);
            assert!(tapped(&t, c));
            assert_eq!(t.counters(c, counter), u32::from(with_web), "{counter}");
            t.g.obj_mut(c).counters.insert("stun".into(), 1);
            t.set_step(P1, Step::PrecombatMain);
            add_mana(&mut t, P1, ManaType::W, 3);
            t.answer_targets(P1, &[e(bears)]);
            let r = activate_containing(&mut t, P1, c, "Return target");
            assert_eq!(r.is_ok(), !with_web, "{counter}");
            assert_eq!(t.counters(c, "stun"), u32::from(with_web));
        }
    }
}

#[test]
fn a_replacement_that_would_untap_it_can_still_be_applied() {
    cr!("614.1b", "614.10", "614.6", "101.2");
    release_note!("Spider-Woman, Secret Agent", "33c6fa7c");
    // Time Vault: "If you would begin your turn while this artifact is tapped, you may skip
    // that turn instead. If you do, untap this artifact." March of the Machines makes it a
    // creature.
    supported("Time Vault");
    supported("March of the Machines");
    for with_web in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "March of the Machines");
        let vault = t.battlefield(P1, "Time Vault");
        if with_web {
            webbed(&mut t, vault);
        } else {
            t.g.tap(vault);
        }
        t.answer_yes(P1, true);
        let turn = t.g.turn.number;
        t.advance_to_step(Step::Upkeep);
        // P1's turn was skipped: it's P0's again.
        assert_eq!(t.g.turn.active, P0, "{}", t.dump_log());
        assert_eq!(t.g.turn.number, turn + 1);
        assert_eq!(tapped(&t, vault), with_web);
        // Declined the next time: P1's turn begins, and the Vault, still tapped, stays so.
        if with_web {
            t.answer_yes(P1, false);
            t.advance_to(P1, Step::Upkeep);
            assert!(tapped(&t, vault));
        }
        t.clear_answers();
    }
}

#[test]
fn an_equipment_that_untaps_it_does_nothing() {
    cr!("101.2", "608.2d");
    release_note!("Spider-Woman, Secret Agent", "2fda3a3f");
    // Sword of the Paruns: "{3}: You may tap or untap equipped creature."
    supported("Sword of the Paruns");
    for with_web in [false, true] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        let sword = attach_new(&mut t, P1, "Sword of the Paruns", giant);
        if with_web {
            webbed(&mut t, giant);
        } else {
            t.g.tap(giant);
        }
        add_mana(&mut t, P1, ManaType::C, 3);
        activate_containing(&mut t, P1, sword, "You may tap or untap").unwrap();
        t.answer_yes(P1, true);
        t.answer(P1, DecisionKind::Option, Answer::Index(1));
        t.resolve_all();
        assert_eq!(tapped(&t, giant), with_web, "{}", t.dump_log());
    }
}
