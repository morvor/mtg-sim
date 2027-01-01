//! Notes on Marvel Super Heroes (item rulings-notes-1): casting spells and playing cards that
//! effects allow (Baron Helmut Zemo, Cosmic Cube, exiled cards, the top card of a library),
//! modal double-faced cards, timing, and mana with restrictions.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, stack_library, supported};
use crate::r_s02_common::{can_activate, can_play_land, create_token, destroy};
use crate::r_s05_common::{enter, move_to};
use crate::r_s07_common::cast_methods;
use crate::r_s25_common::cast_new;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::player_control::can_see;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Whether `p` could cast the card now in any way.
fn castable(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    !cast_methods(t, p, card).is_empty()
}

// --- Baron Helmut Zemo ---------------------------------------------------------------------

/// P0's Baron Helmut Zemo has attacked P1 this turn; the named cards are in P0's graveyard.
fn zemo(t: &mut TestGame, cards: &[&str]) -> (ObjectId, Vec<ObjectId>) {
    supported("Baron Helmut Zemo");
    let zemo = t.battlefield(P0, "Baron Helmut Zemo");
    let cards = cards.iter().map(|c| t.graveyard(P0, c)).collect();
    attack_with(t, &[(zemo, P1.into())]);
    (zemo, cards)
}

/// P0 activates the boast ability exiling `cards`, and will cast the copies with the names
/// `cast`, in order. It hasn't resolved.
fn boast(t: &mut TestGame, zemo: ObjectId, cards: &[ObjectId], cast: &[&[&'static str]]) -> Picks {
    t.answer(P0, DecisionKind::X, Answer::Number(cards.len() as i64));
    let exiled: Vec<Entity> = cards.iter().map(|c| e(*c)).collect();
    t.answer_choose(P0, &exiled);
    t.activate(P0, zemo, 0, &[]).expect("boast");
    assert!(cards.iter().all(|c| t.zone(*c) == Zone::Exile));
    picks(t, P0, cast)
}

fn stack_names(t: &TestGame) -> Vec<String> {
    (t.g.stack.iter())
        .map(|s| t.g.obj(*s).chars.name.to_string())
        .collect()
}

#[test]
fn hybrid_symbols_that_are_black_count_for_zemo() {
    cr!("107.4e", "107.4f", "202.2d");
    release_note!("Baron Helmut Zemo", "16fb987e");
    // Divinity of Pride has five {W/B}, Beseech the Queen three {2/B}, Dismember two {B/P} (and
    // {1}).
    for (cards, enough) in [
        (vec!["Divinity of Pride"; 3], true),
        (vec!["Divinity of Pride"; 2], false),
        (
            vec![
                "Divinity of Pride",
                "Divinity of Pride",
                "Beseech the Queen",
            ],
            false,
        ),
        (
            vec![
                "Divinity of Pride",
                "Divinity of Pride",
                "Beseech the Queen",
                "Dismember",
            ],
            true,
        ),
        // Serra Angel isn't black.
        (
            vec!["Divinity of Pride", "Divinity of Pride", "Serra Angel"],
            false,
        ),
    ] {
        let mut t = TestGame::new(2);
        let (zemo, ids) = zemo(&mut t, &cards);
        assert_eq!(can_activate(&mut t, P0, zemo), enough, "{cards:?}");
        if enough {
            boast(&mut t, zemo, &ids, &[&[]]);
            assert_eq!(t.stack_len(), 1);
        }
    }
}

#[test]
fn zemos_copies_are_cast_as_the_ability_resolves_or_not_at_all() {
    cr!("707.12", "707.12a", "608.2g", "704.5e", "707.10a");
    release_note!("Baron Helmut Zemo", "7a62764b");
    release_note!("Baron Helmut Zemo", "7f1f1a26");
    // During combat: a sorcery and a creature are cast from the resolving ability anyway. The
    // copies not cast are gone, and the exiled cards can't be cast.
    const CARDS: [&str; 5] = [
        "Phyrexian Obliterator",
        "Phyrexian Obliterator",
        "Necropotence",
        "Dread Shade",
        "Sign in Blood",
    ];
    for cast in [
        &[&["Sign in Blood"][..], &["Dread Shade"][..], &[][..]][..],
        &[&[][..]][..],
    ] {
        let mut t = TestGame::new(2);
        let (zemo, cards) = zemo(&mut t, &CARDS);
        boast(&mut t, zemo, &cards, cast);
        t.answer_targets(P0, &[P1.into()]);
        assert_eq!(t.g.turn.step, Step::DeclareAttackers);
        t.resolve();
        let want: Vec<&str> = cast.iter().flat_map(|c| c.iter().copied()).collect();
        assert_eq!(stack_names(&t), want);
        let copies: Vec<ObjectId> =
            t.g.objects
                .iter()
                .filter(|o| o.kind == mtg_engine::object::ObjKind::CardCopy && t.g.is_live(o.id))
                .filter(|o| !t.g.stack.contains(&o.id))
                .map(|o| o.id)
                .collect();
        assert_eq!(copies, vec![], "copies left: {:?}", t.dump_log());
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Dread Shade").len(), want.len() / 2);
        t.advance_to(P0, Step::PostcombatMain);
        rich(&mut t, P0);
        assert!(t.g.exile.len() == cards.len());
        for c in t.g.exile.clone() {
            assert!(!castable(&mut t, P0, c));
        }
    }
}

#[test]
fn a_free_copy_has_x_zero_no_alternative_cost_and_its_additional_costs() {
    cr!("107.3b", "118.9a", "118.9d", "601.2b", "601.2h", "608.2d");
    interp!("impossible-choice-options-not-offered");
    release_note!("Baron Helmut Zemo", "6681d15a");
    release_note!("Baron Helmut Zemo", "73068f6e");
    const FILL: [&str; 4] = ["Phyrexian Obliterator"; 4];
    let with = |t: &mut TestGame, name| {
        let mut cards = FILL.to_vec();
        cards.push(name);
        zemo(t, &cards)
    };
    // Exsanguinate ({X}{B}{B}), "Each opponent loses X life."
    let mut t = TestGame::new(2);
    let (z, cards) = with(&mut t, "Exsanguinate");
    boast(&mut t, z, &cards, &[&["Exsanguinate"], &[]]);
    rich(&mut t, P0);
    let mana = mana_left(&t, P0);
    t.answer(P0, DecisionKind::X, Answer::Number(5));
    t.resolve();
    assert_eq!(crate::r_s25_common::x_of(&t, t.g.stack[0]).unwrap_or(0), 0);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    assert_eq!(mana_left(&t, P0), mana);
    // Shriekmaw (evoke {1}{B}) isn't evoked: it stays.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let (z, cards) = with(&mut t, "Shriekmaw");
    boast(&mut t, z, &cards, &[&["Shriekmaw"], &[]]);
    rich(&mut t, P0);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.resolve();
    assert_eq!(mana_left(&t, P0), mana);
    t.clear_answers();
    t.answer_targets(P0, &[e(bears)]);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Shriekmaw").len(), 1);
    assert!(!t.on_battlefield(bears));
    // Cruel Alliance ("Exile target creature with mana value 3 or less. If this spell was cast
    // using teamwork, instead exile target creature and you gain 3 life.") may use teamwork.
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let (z, cards) = with(&mut t, "Cruel Alliance");
    boast(
        &mut t,
        z,
        &cards,
        &[&["Cruel Alliance"], &["Grizzly Bears"], &[]],
    );
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.answer_targets(P0, &[e(wurm)]);
    t.resolve();
    assert!(tapped(&t, bears));
    t.resolve_all();
    assert!(!t.on_battlefield(wurm));
    assert_eq!(t.life(P0), 23);
    // Titania ("As an additional cost to cast this spell, discard a card or pay {2}"): with
    // neither a card nor mana her copy can't be cast, so it's none of those to choose from; a card
    // is discarded for it.
    for card in [false, true] {
        let mut t = TestGame::new(2);
        let (z, cards) = with(&mut t, "Titania, Rugged Rumbler");
        if card {
            t.hand(P0, "Island");
        }
        let first: &[&str] = match card {
            true => &["Titania, Rugged Rumbler"],
            false => &[],
        };
        let picks = boast(&mut t, z, &cards, &[first, &[], &[]]);
        only_mana(&mut t, P0, "");
        t.resolve();
        let copies = picks.lock().unwrap().seen[0].clone();
        let name = |c: &Entity| t.g.obj(c.object().unwrap()).chars.name.to_string();
        let mut names: Vec<String> = copies.iter().map(name).collect();
        names.sort();
        let mut want = FILL.to_vec();
        want.extend(first);
        assert_eq!(names, want);
        t.clear_answers();
        t.resolve_all();
        let titania = t.named_on_battlefield("Titania, Rugged Rumbler");
        assert_eq!(titania.len(), usize::from(card));
        assert_eq!(t.in_graveyard(P0, "Island"), card);
    }
}

#[test]
fn a_second_boast_copies_only_the_cards_exiled_for_it() {
    cr!("400.7j", "607.2a", "702.142a");
    release_note!("Baron Helmut Zemo", "6cac7b97");
    let mut t = TestGame::new(2);
    let (z, first) = zemo(&mut t, &["Divinity of Pride"; 3]);
    boast(&mut t, z, &first, &[&[]]);
    t.resolve_all();
    // Next turn, with other cards.
    let second: Vec<ObjectId> = (0..4)
        .map(|_| t.graveyard(P0, "Phyrexian Obliterator"))
        .collect();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.g.untap(z);
    attack_with(&mut t, &[(z, P1.into())]);
    t.answer(P0, DecisionKind::X, Answer::Number(4));
    let exiled: Vec<Entity> = second.iter().map(|c| e(*c)).collect();
    t.answer_choose(P0, &exiled);
    t.activate(P0, z, 0, &[]).unwrap();
    let copies_seen = crate::r_s01_common::watch(
        &mut t,
        P0,
        |d| matches!(d, Decision::ChooseEntities { .. }),
        |g| {
            g.objects
                .iter()
                .filter(|o| o.kind == mtg_engine::object::ObjKind::CardCopy && g.is_live(o.id))
                .map(|o| o.chars.name.to_string())
                .collect::<Vec<_>>()
        },
    );
    t.resolve();
    let seen = copies_seen.lock().unwrap();
    assert_eq!(seen[0], vec!["Phyrexian Obliterator"; 4]);
}

// --- Cosmic Cube ---------------------------------------------------------------------------

#[test]
fn cosmic_cube_casts_from_among_the_six_as_its_ability_resolves() {
    cr!("608.2g", "117.1a");
    release_note!("Cosmic Cube", "16c940b8");
    // Attacking with an Air Elemental (power 4) and a Bears: Divination (3), Hill Giant (4) or
    // Opt (1) can be cast, in the declare attackers step; Craw Wurm (6) and the lands can't.
    for cast in [Some("Divination"), Some("Hill Giant"), None] {
        supported("Cosmic Cube");
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Cosmic Cube");
        let six = stack_library(
            &mut t,
            P0,
            &[
                "Divination",
                "Hill Giant",
                "Craw Wurm",
                "Forest",
                "Opt",
                "Island",
            ],
        );
        let air = t.battlefield(P0, "Air Elemental");
        let bears = t.battlefield(P0, "Grizzly Bears");
        attack_with(&mut t, &[(air, P1.into()), (bears, P1.into())]);
        assert_eq!(t.stack_len(), 1);
        let want: Vec<&'static str> = cast.into_iter().collect();
        let picks = picks(&mut t, P0, &[&want]);
        t.resolve();
        let mut offered = picks.lock().unwrap().seen[0].clone();
        offered.sort();
        let mut three = [six[0], six[1], six[4]].map(e);
        three.sort();
        assert_eq!(offered, three);
        assert_eq!(stack_names(&t), want);
        t.resolve_all();
        // What wasn't cast is in the library again, not castable later in the turn.
        t.advance_to(P0, Step::PostcombatMain);
        rich(&mut t, P0);
        let in_library = six.iter().filter(|c| t.zone(**c) == Zone::Library(P0));
        assert_eq!(in_library.count(), 6 - want.len());
        for c in six {
            if t.zone(c) == Zone::Library(P0) {
                let c = t.g.current(c);
                assert!(!castable(&mut t, P0, c));
            }
        }
    }
}

// --- Exiled cards that may be played -----------------------------------------------------------

#[test]
fn black_widow_lets_the_exiled_card_be_cast_at_its_usual_time_for_its_cost() {
    cr!("601.3", "307.1", "609.4b");
    release_note!("Black Widow, Super Spy", "c65e42c0");
    const WIDOW: &str = "Black Widow, Super Spy";
    supported(WIDOW);
    // "... that player exiles cards from the top of their library until they exile a nonland
    // card. You may put a +1/+1 counter on Black Widow. If you don't, you may cast the exiled
    // nonland card until end of turn and mana of any type can be spent to cast that spell."
    for (card, sorcery) in [
        ("Divination", true),
        ("Counsel of the Soratami", true),
        ("Opt", false),
    ] {
        let mut t = TestGame::new(2);
        let widow = t.battlefield(P0, WIDOW);
        let cards = stack_library(&mut t, P1, &["Forest", card]);
        attack_with(&mut t, &[(widow, P1.into())]);
        t.advance_to(P0, Step::CombatDamage);
        t.answer_yes(P0, false);
        t.resolve_all();
        assert_eq!(plus1(&t, widow), 0);
        assert!(cards.iter().all(|c| t.zone(*c) == Zone::Exile));
        let spell = t.g.current(cards[1]);
        // Without the mana it can't be cast; with mana of the wrong color it can, but a sorcery
        // not during combat.
        only_mana(&mut t, P0, "");
        assert!(!castable(&mut t, P0, spell), "{card}");
        only_mana(&mut t, P0, "RRR");
        assert_eq!(castable(&mut t, P0, spell), !sorcery, "{card}");
        t.advance_to(P0, Step::PostcombatMain);
        only_mana(&mut t, P0, "RRR");
        assert!(castable(&mut t, P0, spell), "{card}");
        // Not a sorcery while another spell is on the stack.
        cast_new(&mut t, P1, "Shock", &[P1.into()]);
        assert_eq!(castable(&mut t, P0, spell), !sorcery, "{card}");
        t.resolve_all();
        t.cast(P0, spell).go();
        assert_eq!(mana_left(&t, P0), if card == "Opt" { 2 } else { 0 });
        t.resolve_all();
        // The land exiled on the way can't be played.
        assert!(!can_play_land(&mut t, P0, cards[0]));
    }
    // Taking the counter instead: no casting.
    let mut t = TestGame::new(2);
    let widow = t.battlefield(P0, WIDOW);
    let opt = t.library_top(P1, "Opt");
    attack_with(&mut t, &[(widow, P1.into())]);
    t.advance_to(P0, Step::CombatDamage);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(plus1(&t, widow), 1);
    rich(&mut t, P0);
    let opt = t.g.current(opt);
    assert!(!castable(&mut t, P0, opt));
}

/// P0 has exiled Forest, Mountain, Divination and Opt, and may play them this turn because
/// of `by`; it is P0's precombat main phase. Returns the exiled cards.
fn exiled_to_play(t: &mut TestGame, by: &str) -> Vec<ObjectId> {
    supported(by);
    const CARDS: [&str; 4] = ["Forest", "Mountain", "Divination", "Opt"];
    let cards: Vec<ObjectId>;
    match by {
        "Hex Magic" => {
            cards = CARDS.iter().map(|c| t.hand(P0, c)).collect();
            cast_rich(t, P0, by, &[]);
            t.resolve_all();
        }
        "Jessica Jones, Private Eye" => {
            cards = stack_library(t, P0, &CARDS);
            let jessica = t.battlefield(P0, by);
            grow(t, P0, jessica, 2);
            t.activate(P0, jessica, 0, &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.counters(jessica, "stun"), 1);
        }
        _ => {
            cards = stack_library(t, P0, &CARDS);
            t.battlefield(P0, by);
            // "Whenever a source you control deals noncombat damage to an opponent, you may
            // exile that many cards from the top of your library."
            cast_rich(t, P0, "Flame Javelin", &[P1.into()]);
            t.answer_yes(P0, true);
            t.resolve_all();
        }
    }
    assert!(cards.iter().all(|c| t.zone(*c) == Zone::Exile), "{by}");
    only_mana(t, P0, "");
    cards.iter().map(|c| t.g.current(*c)).collect()
}

#[test]
fn cards_an_effect_lets_you_play_keep_their_timing_and_costs() {
    cr!("601.3", "305.1", "305.2", "307.1", "116.2a");
    release_note!("Hex Magic", "646d1f5f");
    release_note!("Jessica Jones, Private Eye", "646d1f5f");
    release_note!("Thor, Guardian of Midgard", "646d1f5f");
    for by in [
        "Hex Magic",
        "Jessica Jones, Private Eye",
        "Thor, Guardian of Midgard",
    ] {
        let mut t = TestGame::new(2);
        let [forest, mountain, divination, opt] = exiled_to_play(&mut t, by)[..] else {
            panic!()
        };
        // Costs: nothing without mana.
        assert!(!castable(&mut t, P0, divination) && !castable(&mut t, P0, opt));
        only_mana(&mut t, P0, "UUUU");
        assert!(
            castable(&mut t, P0, divination) && castable(&mut t, P0, opt),
            "{by}"
        );
        assert!(can_play_land(&mut t, P0, forest), "{by}");
        // With a spell on the stack: only the instant.
        cast_new(&mut t, P1, "Shock", &[P1.into()]);
        assert!(
            !castable(&mut t, P0, divination) && castable(&mut t, P0, opt),
            "{by}"
        );
        assert!(!can_play_land(&mut t, P0, forest), "{by}");
        t.resolve_all();
        // The land is this turn's land.
        t.play_land(P0, forest).unwrap();
        assert!(t.on_battlefield(forest));
        assert!(!can_play_land(&mut t, P0, mountain), "{by}");
        // In combat: no land, no sorcery.
        t.advance_to(P0, Step::BeginningOfCombat);
        only_mana(&mut t, P0, "UUUU");
        assert!(
            !castable(&mut t, P0, divination) && castable(&mut t, P0, opt),
            "{by}"
        );
        t.advance_to(P0, Step::PostcombatMain);
        only_mana(&mut t, P0, "UUU");
        t.cast(P0, divination).go();
        assert_eq!(mana_left(&t, P0), 0);
        t.resolve_all();
        // Hex Magic: until the end of P0's next turn; the others: this turn.
        t.advance_to(P0, Step::PrecombatMain);
        only_mana(&mut t, P0, "U");
        let hex = by == "Hex Magic";
        assert_eq!(castable(&mut t, P0, opt), hex, "{by}");
        assert_eq!(can_play_land(&mut t, P0, mountain), hex, "{by}");
    }
}

#[test]
fn jessica_joness_power_is_looked_at_once_as_her_ability_resolves() {
    cr!("608.2h", "113.7a");
    release_note!("Jessica Jones, Private Eye", "9d2a01d4");
    release_note!("Jessica Jones, Private Eye", "2ddf45d6");
    const JESSICA: &str = "Jessica Jones, Private Eye";
    // Power 2; +1/+1 counters in response, or after; or she leaves in response with power 5.
    for (grown, gone, exiled) in [(0, false, 2), (3, false, 5), (3, true, 5), (0, true, 2)] {
        let mut t = TestGame::new(2);
        let jessica = t.battlefield(P0, JESSICA);
        let library = t.library_size(P0);
        t.activate(P0, jessica, 0, &[]).unwrap();
        if grown > 0 {
            grow(&mut t, P0, jessica, grown);
        }
        if gone {
            destroy(&mut t, jessica);
        }
        t.resolve();
        assert_eq!(library - t.library_size(P0), exiled);
        assert_eq!(t.g.exile.len(), exiled);
        if !gone {
            grow(&mut t, P0, jessica, 4);
            assert_eq!(t.g.exile.len(), exiled);
        }
    }
}

// --- The top card of the library ------------------------------------------------------------------

#[test]
fn the_top_card_can_be_looked_at_any_time_by_its_owner_only() {
    cr!("401.5", "701.20e");
    release_note!("Daredevil, Man Without Fear", "c2849900");
    release_note!("Iron Lad, Diverging Destiny", "4a6e0ab5");
    release_note!("Ka-Zar of the Savage Land", "40ca71f6");
    for name in [
        "Daredevil, Man Without Fear",
        "Iron Lad, Diverging Destiny",
        "Ka-Zar of the Savage Land",
    ] {
        supported(name);
        let mut t = TestGame::new(3);
        let second = t.library_top(P0, "Island");
        let top = t.library_top(P0, "Forest");
        assert!(!can_see(&t.g, P0, top), "{name}");
        let id = t.battlefield(P0, name);
        // Without priority, on other players' turns, with spells on the stack, and as others
        // make their choices; nothing goes on the stack for it.
        let looks = |t: &TestGame| {
            assert!(can_see(&t.g, P0, top), "{name}");
            assert!(!can_see(&t.g, P0, second), "{name}");
            assert!(!can_see(&t.g, P1, top) && !can_see(&t.g, P2, top), "{name}");
        };
        looks(&t);
        t.g.turn.priority = Some(P1);
        looks(&t);
        cast_new(&mut t, P1, "Brainstorm", &[]);
        assert_eq!(t.stack_len(), 1);
        looks(&t);
        let seen = crate::r_s01_common::watch(
            &mut t,
            P1,
            |d| !matches!(d, Decision::Priority { .. }),
            |g| can_see(g, P0, g.library_top(P0).unwrap()),
        );
        t.resolve();
        let seen = seen.lock().unwrap().clone();
        assert!(!seen.is_empty() && seen.iter().all(|s| *s), "{name}");
        t.advance_to(P1, Step::Upkeep);
        looks(&t);
        // It is P0's knowledge like their hand's: P0's opponents have no part in it, and it ends
        // with the permanent.
        destroy(&mut t, id);
        assert!(!can_see(&t.g, P0, top), "{name}");
    }
}

#[test]
fn daredevils_exiled_card_can_be_played_whatever_it_is() {
    cr!("608.2c", "601.3", "305.1");
    release_note!("Daredevil, Man Without Fear", "b7722107");
    const DAREDEVIL: &str = "Daredevil, Man Without Fear";
    for (card, hero) in [
        ("Captain America, Living Legend", true),
        ("Divination", false),
        ("Forest", false),
    ] {
        let mut t = TestGame::new(2);
        let daredevil = t.battlefield(P0, DAREDEVIL);
        let top = t.library_top(P0, card);
        attack_with(&mut t, &[(daredevil, P1.into())]);
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(t.zone(top), Zone::Exile);
        assert_eq!(
            t.pt(daredevil),
            if hero { (5, 5) } else { (3, 4) },
            "{card}"
        );
        let top = t.g.current(top);
        t.advance_to(P0, Step::PostcombatMain);
        rich(&mut t, P0);
        if card == "Forest" {
            assert!(can_play_land(&mut t, P0, top));
            t.play_land(P0, top).unwrap();
        } else {
            assert!(castable(&mut t, P0, top), "{card}");
            t.cast(P0, top).go();
            t.resolve_all();
        }
        assert_ne!(t.zone(top), Zone::Exile, "{card}");
    }
    // This turn only.
    let mut t = TestGame::new(2);
    let daredevil = t.battlefield(P0, DAREDEVIL);
    let top = t.library_top(P0, "Opt");
    attack_with(&mut t, &[(daredevil, P1.into())]);
    t.answer_yes(P0, true);
    t.resolve();
    let top = t.g.current(top);
    t.advance_to(P1, Step::Upkeep);
    rich(&mut t, P0);
    assert!(!castable(&mut t, P0, top));
}

#[test]
fn a_land_put_onto_the_battlefield_isnt_played() {
    cr!("305.4", "305.2");
    release_note!("H.E.R.B.I.E. Scout Unit", "9667ebe9");
    const SCOUT: &str = "H.E.R.B.I.E. Scout Unit";
    supported(SCOUT);
    for played_first in [true, false] {
        let mut t = TestGame::new(2);
        let lands = [
            t.hand(P0, "Forest"),
            t.hand(P0, "Island"),
            t.hand(P0, "Swamp"),
        ];
        if played_first {
            t.play_land(P0, lands[0]).unwrap();
        }
        enter(&mut t, P0, SCOUT);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(lands[1])]);
        t.resolve_all();
        assert!(t.on_battlefield(lands[1]) && tapped(&t, lands[1]));
        assert_eq!(can_play_land(&mut t, P0, lands[2]), !played_first);
    }
    // On an opponent's turn too.
    let mut t = TestGame::new(2);
    let land = t.hand(P0, "Forest");
    t.set_step(P1, Step::PrecombatMain);
    enter(&mut t, P0, SCOUT);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(land)]);
    t.resolve_all();
    assert!(t.on_battlefield(land));
}

// --- Timing ------------------------------------------------------------------------------------

#[test]
fn sneak_is_for_your_declare_blockers_step_only() {
    cr!("702.190a", "702.190b", "506.4");
    release_note!("Elektra, Daughter of the Hand", "406fec7d");
    const ELEKTRA: &str = "Elektra, Daughter of the Hand";
    supported(ELEKTRA);
    let sneak = CastMethod::Keyword(KeywordKind::Sneak);
    // Two attackers, one blocked.
    let mut t = TestGame::new(2);
    let blocked = t.battlefield(P0, "Hill Giant");
    let free = t.battlefield(P0, "Llanowar Elves");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let elektra = t.hand(P0, ELEKTRA);
    let can = |t: &mut TestGame| {
        only_mana(t, P0, "BBB");
        cast_methods(t, P0, elektra).contains(&sneak)
    };
    assert!(!can(&mut t));
    attack_with(&mut t, &[(blocked, P1.into()), (free, P1.into())]);
    // Nobody has blocked yet, but blockers haven't been declared.
    assert!(!can(&mut t));
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(theirs, blocked)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    assert!(can(&mut t));
    // At instant speed: with an opponent's spell on the stack.
    cast_new(&mut t, P1, "Shock", &[P0.into()]);
    assert!(can(&mut t));
    t.answer_targets(P0, &[e(theirs)]);
    t.cast(P0, elektra).method(sneak.clone()).go();
    assert_eq!(t.zone(free), Zone::Hand(P0));
    t.resolve();
    assert!(tapped(&t, elektra) && t.g.is_attacking(t.g.current(elektra)));
    t.resolve_all();
    assert!(!t.on_battlefield(theirs));
    // The combat damage step is too late.
    let mut t = TestGame::new(2);
    let free = t.battlefield(P0, "Llanowar Elves");
    let elektra = t.hand(P0, ELEKTRA);
    let can = |t: &mut TestGame| {
        only_mana(t, P0, "BBB");
        cast_methods(t, P0, elektra).contains(&sneak)
    };
    attack_with(&mut t, &[(free, P1.into())]);
    t.advance_to(P0, Step::DeclareBlockers);
    assert!(can(&mut t));
    t.advance_to(P0, Step::CombatDamage);
    assert!(!can(&mut t));
    // On an opponent's turn P0 has no attacker, so there is nothing to return for the cost: an
    // unblocked attacker of P1's that P0 has gained control of would have left combat.
    let mut t = TestGame::new(2);
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let elektra = t.hand(P0, ELEKTRA);
    t.set_step(P1, Step::BeginningOfCombat);
    attack_with(&mut t, &[(theirs, P0.into())]);
    t.advance_to(P1, Step::DeclareBlockers);
    crate::r_s06_common::give_control(&mut t, theirs, P0);
    assert!(!t.g.is_attacking(theirs));
    only_mana(&mut t, P0, "BBB");
    assert!(!cast_methods(&mut t, P0, elektra).contains(&sneak));
}

#[test]
fn captain_mar_vell_counts_spells_cast_before_he_came() {
    cr!("609.4", "702.8a");
    release_note!("Captain Mar-Vell, Space-Born", "f076bd62");
    const MARVELL: &str = "Captain Mar-Vell, Space-Born";
    supported(MARVELL);
    // P1's turn; P0 has a sorcery and a creature.
    for (theirs, before) in [(true, true), (true, false), (false, true)] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        let cards = [t.hand(P0, "Divination"), t.hand(P0, "Grizzly Bears")];
        let can = |t: &mut TestGame| {
            rich(t, P0);
            cards.map(|c| castable(t, P0, c))
        };
        let caster = if theirs { P1 } else { P0 };
        let mut marvell = None;
        if !before {
            marvell = Some(t.battlefield(P0, MARVELL));
        }
        assert_eq!(can(&mut t), [false; 2]);
        cast_rich(&mut t, caster, "Opt", &[]);
        t.resolve_all();
        if before {
            assert_eq!(can(&mut t), [false; 2]);
            marvell = Some(t.battlefield(P0, MARVELL));
        }
        assert_eq!(can(&mut t), [theirs; 2]);
        // Only while P0 controls him, and only that turn.
        t.advance_to(P1, Step::End);
        assert_eq!(can(&mut t), [theirs; 2]);
        crate::r_s06_common::give_control(&mut t, marvell.unwrap(), P1);
        assert_eq!(can(&mut t), [false; 2]);
        crate::r_s06_common::give_control(&mut t, marvell.unwrap(), P0);
        t.advance_to(P0, Step::Upkeep);
        assert_eq!(can(&mut t), [false; 2]);
    }
    // In response to P1's spell.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.battlefield(P0, MARVELL);
    cast_rich(&mut t, P1, "Opt", &[]);
    let bears = cast_rich(&mut t, P0, "Grizzly Bears", &[]);
    t.resolve();
    assert!(t.on_battlefield(bears));
    assert_eq!(stack_names(&t), ["Opt"]);
}

// --- Modal double-faced cards --------------------------------------------------------------------

#[test]
fn only_the_face_being_cast_is_looked_at() {
    cr!("712.8b", "712.8c", "601.3e");
    release_note!("Bruce Banner // The Incredible Hulk", "f23aa866");
    release_note!("Bruce Banner // The Incredible Hulk", "d17181c1");
    const BANNER: &str = "Bruce Banner // The Incredible Hulk";
    supported(BANNER);
    let hulk = CastMethod::Half(1);
    let ways = |t: &mut TestGame, card| {
        rich(t, P0);
        let ways = cast_methods(t, P0, card);
        [ways.iter().any(|m| *m != hulk), ways.contains(&hulk)]
    };
    // Brisela, P1's: "Your opponents can't cast spells with mana value 3 or less." Bruce Banner
    // is {U}, The Incredible Hulk {2}{R}{R}{G}{G}.
    let mut t = TestGame::new(2);
    let card = t.hand(P0, BANNER);
    assert_eq!(ways(&mut t, card), [true, true]);
    let brisela = t.battlefield(P1, "Brisela, Voice of Nightmares");
    assert_eq!(ways(&mut t, card), [false, true]);
    destroy(&mut t, brisela);
    move_to(&mut t, brisela, Zone::Exile);
    // Lurrus: "Once during each of your turns, you may cast a permanent spell with mana value 2
    // or less from your graveyard." Bruce Banner only.
    let mut t = TestGame::new(2);
    let card = t.graveyard(P0, BANNER);
    assert_eq!(ways(&mut t, card), [false, false]);
    t.battlefield(P0, "Lurrus of the Dream-Den");
    assert_eq!(ways(&mut t, card), [true, false]);
    // Yeva: "You may cast green creature spells as though they had flash."
    let mut t = TestGame::new(2);
    let card = t.hand(P0, BANNER);
    t.battlefield(P0, "Yeva, Nature's Herald");
    t.set_step(P1, Step::End);
    assert_eq!(ways(&mut t, card), [false, true]);
    // Chandra, Dressed to Kill's −7: "Exile the top five cards of your library. You may cast red
    // spells from among them this turn." The Hulk is red, Bruce Banner isn't.
    let mut t = TestGame::new(2);
    let card = t.library_top(P0, BANNER);
    let chandra = t.battlefield(P0, "Chandra, Dressed to Kill");
    t.g.add_counters(e(chandra), "loyalty", 5, None);
    t.activate(P0, chandra, 2, &[]).unwrap();
    t.resolve_all();
    let card = t.g.current(card);
    assert_eq!(t.g.obj(card).zone, Zone::Exile);
    assert_eq!(ways(&mut t, card), [false, true]);
    t.cast(P0, card).method(hulk).go();
    t.resolve_all();
    assert_eq!(t.pt(card), (8, 8));
}

#[test]
fn elsewhere_the_card_has_only_its_front_face() {
    cr!("712.6a", "712.6e", "712.11");
    release_note!("Bruce Banner // The Incredible Hulk", "12548710");
    const BANNER: &str = "Bruce Banner // The Incredible Hulk";
    let mut t = TestGame::new(2);
    let card = t.hand(P0, BANNER);
    rich(&mut t, P0);
    t.cast(P0, card).method(CastMethod::Half(1)).go();
    t.resolve_all();
    let hulk = t.obj_now(card);
    assert_eq!(hulk.chars.name, "The Incredible Hulk");
    assert_eq!(t.pt(card), (8, 8));
    for zone in [
        Zone::Graveyard(P0),
        Zone::Hand(P0),
        Zone::Exile,
        Zone::Library(P0),
    ] {
        move_to(&mut t, card, zone);
        let o = t.obj_now(card);
        assert_eq!(o.chars.name, "Bruce Banner", "{zone:?}");
        assert_eq!(o.chars.colors, ColorSet::single(Color::Blue), "{zone:?}");
        assert_eq!((o.power(), o.toughness()), (1, 1), "{zone:?}");
        assert_eq!(t.g.mana_value_of(t.g.current(card)), 1, "{zone:?}");
        assert!(!o.chars.has_subtype("Berserker"), "{zone:?}");
    }
    // Chandra, Dressed to Kill's second +1: "Exile the top card of your library. If it's red, you
    // may cast it this turn." In exile the card is Bruce Banner, who is blue.
    let mut t = TestGame::new(2);
    let card = t.library_top(P0, BANNER);
    let chandra = t.battlefield(P0, "Chandra, Dressed to Kill");
    t.activate(P0, chandra, 1, &[]).unwrap();
    t.resolve_all();
    let card = t.g.current(card);
    assert_eq!(t.g.obj(card).zone, Zone::Exile);
    rich(&mut t, P0);
    assert_eq!(cast_methods(&mut t, P0, card), vec![]);
    // Put onto the battlefield, it is Bruce Banner.
    let back = move_to(&mut t, card, Zone::Battlefield).unwrap();
    assert_eq!(t.obj_now(back).chars.name, "Bruce Banner");
}

// --- Mana with restrictions ------------------------------------------------------------------------

/// P0 taps `id` for mana with its `i`th activated ability.
fn tap_for_mana(t: &mut TestGame, id: ObjectId, i: usize) {
    let before = mana_left(t, P0);
    t.activate(P0, id, i, &[]).unwrap();
    assert_eq!(mana_left(t, P0), before + 1);
}

#[test]
fn mana_that_cant_be_spent_on_nonartifact_spells_pays_for_everything_else() {
    cr!("106.6", "111.10w", "702.21a", "118.12");
    release_note!("T'Challa, the Black Panther", "72901400");
    release_note!("T'Challa, the Black Panther", "16f01732");
    release_note!("Hydraulic Helper", "1eb7f5b0");
    // T'Challa: "create a tapped Vibranium token."
    supported("T'Challa, the Black Panther");
    let mut t = TestGame::new(2);
    enter(&mut t, P0, "T'Challa, the Black Panther");
    t.resolve_all();
    let token = crate::r_s01_common::tokens(&t, P0)[0];
    let o = t.obj_now(token);
    assert!(o.is(CardType::Artifact) && !o.is(CardType::Creature) && o.tapped);
    assert_eq!(o.chars.subtypes.to_vec(), vec!["Vibranium"]);
    assert!(o.chars.colors.is_colorless());
    assert!(o.has_keyword(KeywordKind::Indestructible));
    destroy(&mut t, token);
    assert!(t.on_battlefield(token));
    // Two such mana (from two Vibranium tokens, or two Hydraulic Helpers).
    for helper in [false, true] {
        let start = |t: &mut TestGame| {
            for _ in 0..2 {
                let source = if helper {
                    supported("Hydraulic Helper");
                    t.battlefield(P0, "Hydraulic Helper")
                } else {
                    create_token(t, P0, "Vibranium")
                };
                tap_for_mana(t, source, 0);
            }
            assert_eq!(mana_left(t, P0), 2);
        };
        // Artifact spells ({2}), a creature among them; not {2}{U} or {2}{G} for a nonartifact
        // one, with a {U} or a {G} more.
        for (card, more, ok) in [
            ("Mind Stone", None, true),
            ("Bronze Sable", None, true),
            ("Divination", Some(mtg_engine::mana::ManaType::U), false),
            (
                "Centaur Courser",
                Some(mtg_engine::mana::ManaType::G),
                false,
            ),
        ] {
            let mut t = TestGame::new(2);
            start(&mut t);
            if let Some(color) = more {
                t.g.players[0].mana_pool.add_type(color, 1);
            }
            let spell = t.hand(P0, card);
            assert_eq!(t.cast(P0, spell).try_go().is_ok(), ok, "{card}");
            assert_eq!(mana_left(&t, P0), if ok { 0 } else { 3 }, "{card}");
        }
        // Abilities of a land and of an artifact.
        let mut t = TestGame::new(2);
        start(&mut t);
        let forest = t.battlefield(P1, "Forest");
        let stage = t.battlefield(P0, "Thespian's Stage");
        t.activate(P0, stage, 1, &[e(forest)]).unwrap();
        assert_eq!(mana_left(&t, P0), 0);
        let mut t = TestGame::new(2);
        start(&mut t);
        let top = t.battlefield(P0, "Jayemdae Tome");
        assert!(t.activate(P0, top, 0, &[]).is_err());
        start_more(&mut t);
        t.activate(P0, top, 0, &[]).unwrap();
        // Ward {2} of P1's Cosmic Cube, for a red spell: the mana pays, and Smash to Smithereens
        // resolves.
        for pay in [true, false] {
            let mut t = TestGame::new(2);
            let cube = t.battlefield(P1, "Cosmic Cube");
            t.lands(P0, "Mountain", 2);
            let smash = t.hand(P0, "Smash to Smithereens");
            t.cast(P0, smash).target(cube).go();
            t.settle();
            assert_eq!(t.stack_len(), 2);
            if pay {
                start(&mut t);
            }
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(t.on_battlefield(cube), !pay);
            assert_eq!(mana_left(&t, P0), 0);
        }
    }
}

/// Two more Vibranium mana.
fn start_more(t: &mut TestGame) {
    for _ in 0..2 {
        let v = create_token(t, P0, "Vibranium");
        tap_for_mana(t, v, 0);
    }
}

#[test]
fn mana_for_heroes_pays_for_abilities_of_hero_and_changeling_cards_in_any_zone() {
    cr!("106.6", "109.2c", "702.73a");
    release_note!("Avengers Tower", "9f7b44bd");
    supported("Avengers Tower");
    // "Add one mana of any color. Spend this mana only to cast a Hero spell or to activate an
    // ability of a Hero source."
    let towers = |t: &mut TestGame, n: usize, color: usize| {
        only_mana(t, P0, "");
        for _ in 0..n {
            let tower = t.battlefield(P0, "Avengers Tower");
            t.answer(P0, DecisionKind::Option, Answer::Index(color));
            tap_for_mana(t, tower, 1);
        }
    };
    // What P0 does with seven mana: activates an ability of a permanent with changeling, of a
    // Hero card in the graveyard ("{3}{G}, Exile this card from your graveyard: ..."), or of a
    // changeling card in hand (P1's Homing Sliver: "Each Sliver card in each player's hand has
    // slivercycling {3}."), or casts a Hero or a changeling. Mana from Towers doesn't pay for the
    // abilities of an artifact, of a Human who isn't a Hero or of a Sliver card, nor for a Bear.
    supported("Homing Sliver");
    let (activates, casts) = (false, true);
    for (name, zone, cast, hero) in [
        ("Barkform Harvester", Zone::Battlefield, activates, true),
        (
            "White Tiger, Amulet Keeper",
            Zone::Graveyard(P0),
            activates,
            true,
        ),
        ("Woodland Changeling", Zone::Hand(P0), activates, true),
        ("White Tiger, Amulet Keeper", Zone::Hand(P0), casts, true),
        ("Woodland Changeling", Zone::Hand(P0), casts, true),
        ("Jayemdae Tome", Zone::Battlefield, activates, false),
        ("Bold Biochemist", Zone::Battlefield, activates, false),
        ("Plated Sliver", Zone::Hand(P0), activates, false),
        ("Runeclaw Bear", Zone::Hand(P0), casts, false),
    ] {
        supported(name);
        let (color, plain) = match name {
            "Bold Biochemist" => (1, "UUUUUUU"),
            _ => (4, "GGGGGGG"),
        };
        for from_towers in [true, false] {
            let mut t = TestGame::new(2);
            t.battlefield(P1, "Homing Sliver");
            let island = t.graveyard(P0, "Island");
            let id = t.place_def(P0, mtg_engine::card::card(name), zone);
            if from_towers {
                towers(&mut t, 7, color);
            } else {
                only_mana(&mut t, P0, plain);
            }
            let done = if cast {
                t.cast(P0, id).try_go().is_ok()
            } else if name == "Barkform Harvester" {
                t.activate(P0, id, 0, &[e(island)]).is_ok()
            } else {
                t.activate(P0, id, 0, &[]).is_ok()
            };
            assert_eq!(done, hero || !from_towers, "{name} {cast} {from_towers}");
            assert_eq!(t.stack_len(), usize::from(done), "{name}");
            assert_eq!(mana_left(&t, P0) == 7, !done, "{name}");
        }
    }
    // A Hero that lost its creature types is no Hero. Amoeboid Changeling: "{T}: Target creature
    // loses all creature types until end of turn."
    let mut t = TestGame::new(2);
    let lad = t.battlefield(P0, "Barkform Harvester");
    t.graveyard(P0, "Island");
    let amoeboid = old(&mut t, P1, "Amoeboid Changeling");
    t.activate(P1, amoeboid, 1, &[e(lad)]).unwrap();
    t.resolve_all();
    towers(&mut t, 2, 4);
    assert!(t.activate(P0, lad, 0, &[]).is_err());
    only_mana(&mut t, P0, "GG");
    t.activate(P0, lad, 0, &[]).unwrap();
}

#[test]
fn an_artifact_tapped_for_improvise_can_then_be_sacrificed() {
    cr!("702.126a", "601.2h", "601.2g");
    release_note!("Ironheart, Clever Champion", "afad1857");
    supported("Ironheart, Clever Champion");
    // Deadly Dispute ({1}{B}): "As an additional cost to cast this spell, sacrifice an artifact or
    // creature." With one black mana, the {1} is paid by tapping the Ornithopter.
    for ironheart in [true, false] {
        let mut t = TestGame::new(2);
        if ironheart {
            let hero = t.battlefield(P0, "Ironheart, Clever Champion");
            t.g.tap(hero);
        }
        let thopter = t.battlefield(P0, "Ornithopter");
        let dispute = t.hand(P0, "Deadly Dispute");
        only_mana(&mut t, P0, "B");
        assert_eq!(castable(&mut t, P0, dispute), ironheart);
        if !ironheart {
            continue;
        }
        t.answer(
            P0,
            DecisionKind::EntitiesMoved,
            Answer::Entities(vec![e(thopter)]),
        );
        t.answer(
            P0,
            DecisionKind::EntitiesMoved,
            Answer::Entities(vec![e(thopter)]),
        );
        t.cast(P0, dispute).go();
        assert!(t.in_graveyard(P0, "Ornithopter"));
        assert_eq!(mana_left(&t, P0), 0);
        // It was tapped as it was sacrificed.
        assert!(t.g.obj(thopter).tapped);
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + 2);
    }
}
