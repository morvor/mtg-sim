//! Rulings item `rulings-oct26-1` — spells and activated abilities of Reality Fracture and
//! its Commander decks: what's checked as they resolve, illegal targets, X in a mana cost
//! that isn't being cast, cards cast from a graveyard and from exile.

use crate::r_oct26_1_common::*;
use crate::r_s01_common::{attack_with, stack_library, supported};
use crate::r_s02_common::{can_activate, can_cast, destroy};
use crate::r_s04_common::{ability_targets, add_mana, spell_targets};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::activate_containing;
use crate::r_s07_common::damage_on;
use crate::r_s21_common::legal_blocks;
use crate::r_s25_common::cast_new;
use crate::r_s26_common::modify_until_eot;
use crate::r_s29_common::{choose_modes, put_counters};
use mtg_engine::ability::{AbilityKind, Modification, Value};
use mtg_engine::card::card;
use mtg_engine::deck::{check_constructed, check_format_legality, check_limited, DeckProblem};
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use mtg_engine::*;
use std::sync::Arc;

/// +`p`/+`t` until end of turn.
fn pump(t: &mut TestGame, id: ObjectId, p: i32, tough: i32) {
    modify_until_eot(
        t,
        id,
        vec![Modification::ModifyPT(Value::Const(p), Value::Const(tough))],
    );
}

// --- Illegal targets ----------------------------------------------------------------------------

#[test]
fn blazing_crescendo_exiles_nothing_if_its_target_is_gone() {
    cr!("608.2b");
    ruling!(
        "Blazing Crescendo",
        "If the target creature is an illegal target by the time the spell tries to resolve (most likely because it has left the battlefield in response), it won't resolve and none of its effects will happen. No card will be exiled."
    );
    supported("Blazing Crescendo");
    for gone in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let top = stack_library(&mut t, P0, &["Forest"])[0];
        let n = t.library_size(P0);
        cast_new(&mut t, P0, "Blazing Crescendo", &[e(bears)]);
        if gone {
            cast_new(&mut t, P1, "Unsummon", &[e(bears)]);
            t.resolve();
            assert!(t.in_hand(P0, "Grizzly Bears"));
        }
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Blazing Crescendo"));
        if gone {
            assert_eq!(t.library_size(P0), n);
            assert_eq!(t.zone(top), Zone::Library(P0));
        } else {
            assert_eq!(t.pt(bears), (5, 3));
            assert_eq!(t.zone(top), Zone::Exile);
        }
    }
}

#[test]
fn craftwork_crushers_other_mode_does_nothing_if_the_target_is_gone() {
    cr!("608.2b", "700.2b");
    ruling!(
        "Craftwork Crusher",
        "If the first mode is chosen and the target creature or planeswalker becomes an illegal target before the ability resolves, then the ability will be removed from the stack and none of its other effects will happen."
    );
    supported("Craftwork Crusher");
    // Modes: 4 damage to target creature or planeswalker; a Cadet; draw a card.
    for (other, gone) in [(1, true), (2, true), (1, false), (2, false)] {
        for victim in ["Hill Giant", "Teferi, Hero of Dominaria"] {
            let mut t = TestGame::new(2);
            let v = t.battlefield(P1, victim);
            choose_modes(&mut t, P0, &[0, other]);
            t.answer_targets(P0, &[e(v)]);
            enter(&mut t, P0, "Craftwork Crusher");
            assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
            let hand = t.hand_size(P0);
            if gone {
                move_to(&mut t, v, Zone::Hand(P1));
            }
            t.resolve_all();
            let cadets = crate::r_s01_common::tokens(&t, P0).len();
            let drawn = t.hand_size(P0) - hand;
            let expected = match (gone, other) {
                (true, _) => (0, 0),
                (false, 1) => (1, 0),
                _ => (0, 1),
            };
            assert_eq!(
                (cadets, drawn),
                expected,
                "{victim}, mode {other}, gone: {gone}"
            );
            assert!(!t.on_battlefield(v), "{victim}");
        }
    }
}

#[test]
fn eardrum_rattlers_target_is_checked_until_the_ability_resolves_only() {
    cr!("608.2b", "611.2c");
    ruling!(
        "Eardrum Rattler",
        "If the target creature's power changes to be greater than 2 before Eardrum Rattler's ability resolves, the ability does nothing because the target is no longer legal. However, once the ability has resolved, that creature won't be able to be blocked even if its power increases above 2."
    );
    supported("Eardrum Rattler");
    for before in [true, false] {
        let mut t = TestGame::new(2);
        let rattler = t.battlefield(P0, "Eardrum Rattler");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let wall = t.battlefield(P1, "Wall of Stone");
        assert!(!ability_targets(&mut t, rattler, 0).contains(&e(giant)));
        add_mana(&mut t, P0, ManaType::C, 1);
        t.activate(P0, rattler, 0, &[e(bears)]).unwrap();
        if before {
            cast_new(&mut t, P0, "Giant Growth", &[e(bears)]);
            t.resolve_all();
        } else {
            t.resolve_all();
            cast_resolve(&mut t, P0, "Giant Growth", &[e(bears)]);
        }
        assert_eq!(t.pt(bears), (5, 5));
        attack_with(&mut t, &[(bears, P1.into())]);
        assert_eq!(
            legal_blocks(&mut t, P1, &[(wall, bears)]),
            before,
            "blockable: the power grew before it resolved: {before}"
        );
    }
}

#[test]
fn compel_brutality_checks_power_or_loyalty_as_it_resolves() {
    cr!("608.2h", "608.2b");
    ruling!(
        "Compel Brutality",
        "The power of the creature or the loyalty of the planeswalker is checked as the spell resolves. If that creature or planeswalker is no longer on the battlefield at the time the spell resolves, no damage is dealt."
    );
    supported("Compel Brutality");
    const TEFERI: &str = "Teferi, Hero of Dominaria";
    // A creature (mode 0): Grizzly Bears, 2 power, 5 as the spell resolves, or gone.
    // A planeswalker (mode 1): Teferi, 4 loyalty, 6 as it resolves, or gone.
    for (mode, dealer, dealt) in [(0, "Grizzly Bears", 5), (1, TEFERI, 6)] {
        for gone in [false, true] {
            let mut t = TestGame::new(2);
            let d = t.enter(P0, dealer);
            let victim = t.battlefield(P1, "Wall of Stone");
            choose_modes(&mut t, P0, &[mode]);
            cast_new(&mut t, P0, "Compel Brutality", &[e(d), e(victim)]);
            if gone {
                destroy(&mut t, d);
            } else if mode == 0 {
                cast_new(&mut t, P0, "Giant Growth", &[e(d)]);
                t.resolve();
            } else {
                set_loyalty(&mut t, d, 6);
            }
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Compel Brutality"));
            let expected = if gone { 0 } else { dealt };
            assert_eq!(damage_on(&t, victim), expected, "{dealer}, gone: {gone}");
        }
    }
}

// --- What's determined as the spell resolves ----------------------------------------------------

#[test]
fn break_under_pressure_targets_the_opponent_only() {
    cr!("115.1", "701.21a", "702.11b");
    ruling!(
        "Break Under Pressure",
        "Break Under Pressure targets only the opponent, not any permanent. A permanent with hexproof may be sacrificed this way if its mana value is the greatest, for example."
    );
    supported("Break Under Pressure");
    let mut t = TestGame::new(2);
    // Carnage Tyrant (mana value 6, hexproof).
    let tyrant = t.battlefield(P1, "Carnage Tyrant");
    let giant = t.battlefield(P1, "Hill Giant");
    assert_eq!(
        spell_targets(&mut t, P0, "Break Under Pressure"),
        [Entity::Player(P1)]
    );
    cast_resolve(&mut t, P0, "Break Under Pressure", &[P1.into()]);
    assert!(!t.on_battlefield(tyrant), "{}", t.dump_log());
    assert!(t.on_battlefield(giant));
    assert_eq!(t.life(P0), 22);
}

#[test]
fn break_under_pressure_compares_creatures_and_planeswalkers_together() {
    cr!("701.21a", "202.3");
    ruling!(
        "Break Under Pressure",
        "Consider all creatures and planeswalkers the target opponent controls as one group to see which one has the greatest mana value. For example, if the opponent controls a creature with mana value 3 and a planeswalker with mana value 5, they must sacrifice the planeswalker."
    );
    // Trained Armodon (3) and Teferi, Hero of Dominaria (5); a creature of mana value 6
    // turns it around.
    let mut t = TestGame::new(2);
    let armodon = t.battlefield(P1, "Trained Armodon");
    let teferi = t.battlefield(P1, "Teferi, Hero of Dominaria");
    // P0's own permanents and other permanents don't matter.
    let wurm = t.battlefield(P0, "Craw Wurm");
    let lattice = t.battlefield(P1, "Gilded Lotus");
    // P1 would rather sacrifice the Armodon.
    t.answer_choose(P1, &[e(armodon)]);
    cast_resolve(&mut t, P0, "Break Under Pressure", &[P1.into()]);
    assert!(!t.on_battlefield(teferi) && t.on_battlefield(armodon));
    assert!(t.on_battlefield(wurm) && t.on_battlefield(lattice));
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let teferi = t.battlefield(P1, "Teferi, Hero of Dominaria");
    t.answer_choose(P1, &[e(teferi)]);
    cast_resolve(&mut t, P0, "Break Under Pressure", &[P1.into()]);
    assert!(t.on_battlefield(teferi) && !t.on_battlefield(wurm));
}

#[test]
fn break_under_pressures_sacrifice_is_determined_as_it_resolves() {
    cr!("608.2h", "701.21a");
    ruling!(
        "Break Under Pressure",
        "Which creature or planeswalker will be sacrificed is determined as Break Under Pressure resolves."
    );
    // Craw Wurm has the greatest mana value as the spell is cast; in response it leaves, or
    // a creature with a greater one enters.
    for leaves in [true, false] {
        let mut t = TestGame::new(2);
        let wurm = t.battlefield(P1, "Craw Wurm");
        let giant = t.battlefield(P1, "Hill Giant");
        let bears = t.battlefield(P1, "Grizzly Bears");
        cast_new(&mut t, P0, "Break Under Pressure", &[P1.into()]);
        if leaves {
            move_to(&mut t, wurm, Zone::Hand(P1));
        }
        let colossus = (!leaves).then(|| enter(&mut t, P1, "Darksteel Colossus"));
        t.resolve_all();
        if leaves {
            assert!(!t.on_battlefield(giant), "{}", t.dump_log());
        } else {
            assert!(!t.on_battlefield(colossus.unwrap()), "{}", t.dump_log());
            assert!(t.on_battlefield(wurm) && t.on_battlefield(giant));
        }
        assert!(t.on_battlefield(bears));
    }
}

// --- X in a mana cost ---------------------------------------------------------------------------

/// Fblthp, Knows the Way: {X}{G}{G}, */2 ("power is equal to the number of basic land types
/// among lands you control"): mana value 2, and a permanent with X announced as 3 or not.
const FBLTHP: &str = "Fblthp, Knows the Way";

/// P1 casts Fblthp with X = 3 (mana value 5 as a spell), and he resolves.
fn fblthp_cast_for_three(t: &mut TestGame) -> ObjectId {
    supported(FBLTHP);
    t.set_step(P1, Step::PrecombatMain);
    add_mana(t, P1, ManaType::G, 5);
    let f = t.hand(P1, FBLTHP);
    let spell = t.cast(P1, f).x(3).go();
    assert_eq!(t.g.mana_value_of(spell), 5);
    t.resolve_all();
    let f = t.g.current(f);
    assert!(t.on_battlefield(f));
    f
}

#[test]
fn x_is_zero_in_the_mana_value_of_a_permanent_or_a_card_in_a_graveyard() {
    cr!("202.3e", "107.3g");
    ruling!(
        "Your Fate Ends Here",
        "If a creature or planeswalker has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
    );
    ruling!(
        "Vindictive Triumph",
        "If the permanent had {X} in its mana cost, X is 0 for the purpose of determining its mana value."
    );
    ruling!(
        "Rewrite Regrets",
        "If a card in your graveyard has an {X} in its mana cost, X is 0 for the purpose of determining its mana value."
    );
    for n in [
        "Your Fate Ends Here",
        "Vindictive Triumph",
        "Rewrite Regrets",
    ] {
        supported(n);
    }
    // "Destroy target creature or planeswalker with mana value 3 or greater": Fblthp cast
    // with X = 3 has mana value 2; Nissa, Steward of Elements ({X}{G}{U}) too, whatever her
    // loyalty; Hill Giant ({3}{R}) is a target.
    let mut t = TestGame::new(2);
    let f = fblthp_cast_for_three(&mut t);
    let nissa = t.battlefield(P1, "Nissa, Steward of Elements");
    set_loyalty(&mut t, nissa, 5);
    let giant = t.battlefield(P1, "Hill Giant");
    assert_eq!(t.g.mana_value_of(f), 2);
    assert_eq!(spell_targets(&mut t, P0, "Your Fate Ends Here"), [e(giant)]);
    // "Exile target creature or planeswalker. If that permanent's mana value was 3 or less,
    // return it to the battlefield tapped under your control. Exile it at the beginning of
    // the next end step."
    cast_resolve(&mut t, P0, "Vindictive Triumph", &[e(f)]);
    let back = t.named_on_battlefield(FBLTHP);
    assert_eq!(back.len(), 1, "{}", t.dump_log());
    assert_eq!(t.obj(back[0]).controller, P0);
    assert!(t.obj(back[0]).tapped);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(t.in_exile(FBLTHP));
    // A mana value of 4 isn't 3 or less.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Vindictive Triumph", &[e(giant)]);
    assert!(t.in_exile("Hill Giant"));
    // "Return target creature or planeswalker card with mana value 6 or less from your
    // graveyard": Voracious Hydra ({X}{G}{G}) and Nissa are 2; Triplicate Titan is 9.
    let mut t = TestGame::new(2);
    let hydra = t.graveyard(P0, "Voracious Hydra");
    let nissa = t.graveyard(P0, "Nissa, Steward of Elements");
    let titan = t.graveyard(P0, "Triplicate Titan");
    let ts = spell_targets(&mut t, P0, "Rewrite Regrets");
    assert!(ts.contains(&e(hydra)) && ts.contains(&e(nissa)), "{ts:?}");
    assert!(!ts.contains(&e(titan)));
    cast_resolve(&mut t, P0, "Rewrite Regrets", &[e(hydra)]);
    // It enters with no counters (X is 0) as a 0/1.
    let h = t.named_on_battlefield("Voracious Hydra")[0];
    assert_eq!(t.pt(h), (0, 1));
}

/// The copies of cards made so far, by name.
fn copy_named(t: &TestGame, name: &str) -> Entity {
    let c =
        t.g.objects
            .iter()
            .find(|o| o.kind == ObjKind::CardCopy && o.chars.name == name)
            .unwrap_or_else(|| panic!("no copy of {name}"));
    e(c.id)
}

#[test]
fn x_is_zero_for_the_copies_uldaros_theorix_lets_you_cast() {
    cr!("107.3b", "601.2b", "202.3e", "118.9");
    ruling!(
        "Uldaros Theorix",
        "If you cast a spell with {X} in its mana cost without paying its mana cost, you must choose 0 as the value for X. This means that X will also be 0 when calculating the mana value of that spell."
    );
    // Earthquake ({X}{R}, a sorcery: mana value 1 with X = 0), Fblthp, Knows the Way
    // ({X}{G}{G}: 2) and Thirst for Knowledge ({2}{U}, an
    // instant: 3): total 6, so all three can be cast.
    const CARDS: [&str; 3] = ["Earthquake", FBLTHP, "Thirst for Knowledge"];
    supported("Uldaros Theorix");
    supported("Earthquake");
    let setup = || {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Island", 1);
        t.lands(P0, "Swamp", 2);
        t.lands(P0, "Wastes", 3);
        let cards: Vec<Entity> = CARDS.iter().map(|c| e(t.graveyard(P0, c))).collect();
        let uldaros = t.hand(P0, "Uldaros Theorix");
        t.answer_targets(P0, &cards);
        t.cast(P0, uldaros).go();
        t.resolve();
        t.settle();
        assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
        t
    };
    // A first run, casting nothing, names the copies.
    let mut t = setup();
    t.resolve();
    let ids: Vec<Entity> = CARDS.iter().map(|n| copy_named(&t, n)).collect();
    let mut t = setup();
    for id in &ids {
        t.answer_choose(P0, &[*id]);
        // P0 would like X to be 4 (an answer that is never asked for, or refused).
        t.answer(P0, DecisionKind::X, mtg_engine::decision::Answer::Number(4));
    }
    t.resolve();
    let on_stack: Vec<(String, u32, Option<i32>)> =
        t.g.stack
            .iter()
            .map(|s| {
                (
                    t.g.obj(*s).chars.name.to_string(),
                    t.g.mana_value_of(*s),
                    crate::r_s25_common::x_of(&t, *s),
                )
            })
            .collect();
    assert_eq!(on_stack.len(), 3, "{on_stack:?} {}", t.dump_log());
    assert_eq!((on_stack[0].0.as_str(), on_stack[0].1), ("Earthquake", 1));
    assert_eq!((on_stack[1].0.as_str(), on_stack[1].1), (FBLTHP, 2));
    assert_eq!(on_stack[0].2.unwrap_or(0), 0);
    assert_eq!(on_stack[1].2.unwrap_or(0), 0);
    t.clear_answers();
    t.resolve_all();
    assert_eq!(t.life(P1), 20, "Earthquake for 0");
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

// --- Sizes --------------------------------------------------------------------------------------

#[test]
fn multiply_by_zero_overrides_base_power_and_toughness_only() {
    cr!("613.4a", "613.4b", "613.4c", "613.7a", "704.5f");
    ruling!(
        "Multiply by Zero",
        "The effect of Multiply by Zero overrides any other effect that sets a creature's base power and toughness, as well as any characteristic-defining abilities that set base power and toughness (such as that of Fblthp, Knows the Way, another card in Reality Fracture). However, if any other effects are increasing that creature's toughness, such as a +1/+1 counter or an effect that gave the creature +1/+1 until end of turn, those will still apply, and in that case, the creature will not die due to having 0 toughness."
    );
    supported("Multiply by Zero");
    supported(FBLTHP);
    // Fblthp's power is set by a characteristic-defining ability: with a +1/+1 counter he's
    // 1/1 however many basic land types there are, and with none he dies.
    for counters in [1, 0] {
        let mut t = TestGame::new(2);
        let f = t.battlefield(P1, FBLTHP);
        for l in ["Forest", "Island", "Swamp"] {
            t.lands(P1, l, 1);
        }
        if counters > 0 {
            put_counters(&mut t, f, counters::PLUS1, counters);
        }
        assert_eq!(t.pt(f), (3 + counters as i32, 2 + counters as i32));
        cast_resolve(&mut t, P0, "Multiply by Zero", &[e(f)]);
        if counters > 0 {
            assert!(t.on_battlefield(f));
            assert_eq!(t.pt(f), (1, 1));
        } else {
            assert!(t.in_graveyard(P1, FBLTHP));
        }
    }
    // An effect that sets base power and toughness (Lignify, 0/4) is overridden too.
    supported("Lignify");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    crate::r_s06_common::attach_new(&mut t, P1, "Lignify", bears);
    assert_eq!(t.pt(bears), (0, 4));
    cast_resolve(&mut t, P0, "Multiply by Zero", &[e(bears)]);
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    // +1/+1 until end of turn, given before or after.
    for before in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        cast_new(&mut t, P0, "Multiply by Zero", &[e(bears)]);
        if before {
            pump(&mut t, bears, 1, 1);
            t.resolve_all();
        } else {
            // An anthem keeps it alive meanwhile.
            t.battlefield(P1, "Glorious Anthem");
            t.resolve_all();
            pump(&mut t, bears, 1, 1);
            assert_eq!(t.pt(bears), (2, 2));
            continue;
        }
        assert!(t.on_battlefield(bears));
        assert_eq!(t.pt(bears), (1, 1));
    }
}

#[test]
fn cryotheory_adept_puts_a_stun_counter_on_a_tapped_creature() {
    cr!("701.26a", "122.1d", "609.3");
    ruling!(
        "Cryotheory Adept",
        "The target creature doesn't need to be untapped to put a stun counter on it."
    );
    supported("Cryotheory Adept");
    for tapped in [true, false] {
        let mut t = TestGame::new(2);
        let adept = t.graveyard(P0, "Cryotheory Adept");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.objects[bears.0 as usize].tapped = tapped;
        add_mana(&mut t, P0, ManaType::U, 4);
        t.answer_targets(P0, &[e(bears)]);
        activate_containing(&mut t, P0, adept, "stun counter").unwrap();
        t.resolve_all();
        assert_eq!(t.zone(adept), Zone::Exile);
        assert!(t.obj(bears).tapped);
        assert_eq!(t.counters(bears, "stun"), 1);
        // P1's untap step removes the counter instead.
        t.advance_to(P1, Step::Upkeep);
        assert!(t.obj(bears).tapped);
        assert_eq!(t.counters(bears, "stun"), 0);
    }
}

// --- Casting and activating from other zones ----------------------------------------------------

#[test]
fn grim_repriser_can_return_after_damage_dealt_before_it_died() {
    cr!("602.5");
    ruling!(
        "Grim Repriser",
        "Grim Repriser doesn't need to have been in your graveyard at the time the damage was dealt. For example, if you cast a spell that deals damage to an opponent before combat, then Grim Repriser dies due to combat damage, you can activate its ability the same turn."
    );
    supported("Grim Repriser");
    for shocked in [true, false] {
        let mut t = TestGame::new(2);
        let gr = t.battlefield(P0, "Grim Repriser");
        let wall = t.battlefield(P1, "Hill Giant");
        let other = t.battlefield(P0, "Grizzly Bears");
        if shocked {
            cast_resolve(&mut t, P0, "Shock", &[P1.into()]);
            assert_eq!(t.life(P1), 18);
        }
        // It attacks and is blocked by Hill Giant (prowess made it 3/3 if a Shock was cast);
        // the Bears' combat damage isn't noncombat damage.
        t.attack(&[(gr, P1.into()), (other, P1.into())], &[(wall, gr)]);
        assert!(t.in_graveyard(P0, "Grim Repriser"), "{}", t.dump_log());
        t.advance_to(P0, Step::PostcombatMain);
        add_mana(&mut t, P0, ManaType::B, 1);
        add_mana(&mut t, P0, ManaType::R, 1);
        assert_eq!(can_activate(&mut t, P0, gr), shocked);
        if shocked {
            let card = t.g.current(gr);
            activate_containing(&mut t, P0, card, "finality").unwrap();
            t.resolve_all();
            assert!(t.on_battlefield(gr));
            assert_eq!(t.counters(gr, "finality"), 1);
        }
    }
}

#[test]
fn proft_cast_from_the_graveyard_needs_seven_other_cards_there() {
    cr!("601.2a", "601.2e", "601.3", "601.6");
    ruling!(
        "Proft, Sinister Mastermind",
        "If an effect allows you to cast this card from your graveyard, there need to be seven other cards in your graveyard to cast it."
    );
    supported("Proft, Sinister Mastermind");
    // Karador, Ghost Chieftain: "Once during each of your turns, you may cast a creature
    // spell from your graveyard." Chainer: "Discard a card: You may cast a creature spell
    // from your graveyard this turn."
    for lets in ["Karador, Ghost Chieftain", "Chainer, Nightmare Adept"] {
        supported(lets);
        for others in [5, 6, 7] {
            let mut t = TestGame::new(2);
            let by = t.battlefield(P0, lets);
            let proft = t.graveyard(P0, "Proft, Sinister Mastermind");
            let discarded = usize::from(lets.starts_with("Chainer"));
            for _ in 0..others - discarded {
                t.graveyard(P0, "Forest");
            }
            if discarded == 1 {
                t.hand(P0, "Forest");
                t.activate(P0, by, 0, &[]).unwrap();
                t.resolve_all();
            }
            assert_eq!(t.graveyard_size(P0), others + 1);
            add_mana(&mut t, P0, ManaType::B, 3);
            let ok = others >= 7;
            assert_eq!(
                can_cast(&mut t, P0, proft, CastMethod::Normal),
                ok,
                "{lets}: {others} other cards"
            );
            assert_eq!(t.cast(P0, proft).try_go().is_ok(), ok, "{lets}: {others}");
            if ok {
                t.resolve_all();
                assert!(t.on_battlefield(proft));
            } else {
                assert_eq!(t.zone(proft), Zone::Graveyard(P0));
            }
        }
    }
    // From the hand, seven cards in the graveyard are enough.
    for n in [6, 7] {
        let mut t = TestGame::new(2);
        let proft = t.hand(P0, "Proft, Sinister Mastermind");
        for _ in 0..n {
            t.graveyard(P0, "Forest");
        }
        add_mana(&mut t, P0, ManaType::B, 3);
        assert_eq!(can_cast(&mut t, P0, proft, CastMethod::Normal), n == 7);
    }
}

#[test]
fn a_card_doesnt_count_itself_for_its_own_casting_condition() {
    cr!("601.2a", "601.2e", "601.3", "601.6");
    // The spell has to be legal once it's on the stack, so it's not among the cards of the
    // zone it was cast from. (No printed card has these wordings.)
    let grave = crate::r_s01_common::custom_card(
        "Patient Shade",
        "Creature — Shade",
        "{B}",
        Some((2, 2)),
        "Cast this spell only if there are three or more cards in your graveyard.",
    );
    let hand = crate::r_s01_common::custom_card(
        "Hoarding Imp",
        "Creature — Imp",
        "{B}",
        Some((2, 2)),
        "Cast this spell only if you have two or more cards in hand.",
    );
    for others in [1, 2, 3] {
        // From the graveyard with Karador: three other cards.
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Karador, Ghost Chieftain");
        let shade = t.custom(P0, grave.clone(), Zone::Graveyard(P0));
        for _ in 0..others {
            t.graveyard(P0, "Forest");
        }
        add_mana(&mut t, P0, ManaType::B, 1);
        let ok = others >= 3;
        assert_eq!(can_cast(&mut t, P0, shade, CastMethod::Normal), ok);
        assert_eq!(t.cast(P0, shade).try_go().is_ok(), ok, "{others} others");
        // From the hand: two other cards there.
        let mut t = TestGame::new(2);
        let imp = t.custom(P0, hand.clone(), Zone::Hand(P0));
        for _ in 0..others {
            t.hand(P0, "Forest");
        }
        add_mana(&mut t, P0, ManaType::B, 1);
        let ok = others >= 2;
        assert_eq!(can_cast(&mut t, P0, imp, CastMethod::Normal), ok);
        assert_eq!(t.cast(P0, imp).try_go().is_ok(), ok, "{others} others");
    }
}

/// The number of mana abilities the land has.
fn mana_abilities(t: &TestGame, land: ObjectId) -> usize {
    t.obj_now(land)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(&a.kind, AbilityKind::Activated(x) if x.is_mana_ability))
        .count()
}

/// P0 exiles Emrakul, the Exigent Doom from their hand ("{3}, Exile this card from your
/// hand: Target land gains "{T}: Add {C}{C}" until this card is cast from exile. You may
/// cast this card for as long as it remains exiled."), targeting a Forest.
fn exile_emrakul(t: &mut TestGame) -> (ObjectId, ObjectId) {
    supported("Emrakul, the Exigent Doom");
    let emrakul = t.hand(P0, "Emrakul, the Exigent Doom");
    let forest = t.battlefield(P0, "Forest");
    add_mana(t, P0, ManaType::C, 3);
    t.answer_targets(P0, &[e(forest)]);
    activate_containing(t, P0, emrakul, "from your hand").unwrap();
    t.resolve_all();
    assert_eq!(t.zone(emrakul), Zone::Exile);
    assert_eq!(mana_abilities(t, forest), 2);
    (emrakul, forest)
}

#[test]
fn emrakuls_land_keeps_its_ability_if_she_leaves_exile_uncast() {
    cr!("611.2b", "611.2a");
    ruling!(
        "Emrakul, the Exigent Doom",
        "If Emrakul is removed from exile without being cast, the land will continue to have this ability."
    );
    let mut t = TestGame::new(2);
    let (emrakul, forest) = exile_emrakul(&mut t);
    move_to(&mut t, emrakul, Zone::Graveyard(P0));
    t.g.recompute();
    assert_eq!(mana_abilities(&t, forest), 2);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(mana_abilities(&t, forest), 2, "the next turn");
    // Even when she's cast from somewhere else after that: it's no longer the exiled card.
    move_to(&mut t, emrakul, Zone::Hand(P0));
    t.set_step(P0, Step::PrecombatMain);
    add_mana(&mut t, P0, ManaType::C, 10);
    t.cast(P0, t.g.current(emrakul)).go();
    t.resolve_all();
    assert!(t.on_battlefield(emrakul));
    assert_eq!(mana_abilities(&t, forest), 2);
}

#[test]
fn emrakuls_land_can_pay_for_her() {
    cr!("601.2g", "605.3a", "601.2i", "611.2b");
    ruling!(
        "Emrakul, the Exigent Doom",
        "You may use the mana ability Emrakul grants to the land while casting Emrakul from exile."
    );
    // {10}: eight Wastes and the two colorless mana of the Forest.
    let mut t = TestGame::new(2);
    let (emrakul, forest) = exile_emrakul(&mut t);
    t.lands(P0, "Wastes", 7);
    assert!(!can_cast(&mut t, P0, emrakul, CastMethod::Normal), "9 mana");
    t.lands(P0, "Wastes", 1);
    assert!(can_cast(&mut t, P0, emrakul, CastMethod::Normal));
    t.cast(P0, t.g.current(emrakul)).go();
    assert_eq!(t.zone(emrakul), Zone::Stack);
    assert!(t.obj(forest).tapped);
    // Cast: the land has lost the ability.
    assert_eq!(mana_abilities(&t, forest), 1);
    // "When you cast this spell, untap all lands you control."
    t.resolve();
    assert!(!t.obj(forest).tapped);
}

#[test]
fn omnipresence_leaves_you_with_priority_before_anyone_can_remove_it() {
    cr!("117.3b", "608.3");
    ruling!(
        "Omnipresence",
        "Once you cast Omnipresence, if it's your turn, you'll have priority immediately after it resolves. You can cast another spell before any player can attempt to remove Omnipresence with spells or abilities."
    );
    supported("Omnipresence");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P0, "Hill Giant");
    t.lands(P1, "Forest", 2);
    t.hand(P1, "Naturalize");
    let bears = t.hand(P0, "Grizzly Bears");
    let om = cast_new(&mut t, P0, "Omnipresence", &[]);
    let from = t.asked().len();
    let ok = t.g.run_until(10_000, |g| {
        g.stack.is_empty() && g.turn.stage == Stage::Priority && g.turn.priority.is_some()
    });
    assert!(ok && t.on_battlefield(om));
    // The priority decisions since: both players' passes for Omnipresence itself, and
    // nobody's since it resolved. It's P0's turn to act.
    assert_eq!(priorities_since(&t, from), 2, "{:?}", &t.asked()[from..]);
    assert_eq!(t.g.turn.priority, Some(P0));
    // P0 casts Grizzly Bears (mana value 2, two creatures) without paying.
    assert!(can_cast(&mut t, P0, bears, CastMethod::Free));
    t.cast(P0, bears).method(CastMethod::Free).go();
    assert_eq!(t.zone(bears), Zone::Stack);
    assert!(t.on_battlefield(om));
}

#[test]
fn extrapolate_the_impossibles_other_card_stays_outside_the_game() {
    cr!("400.11", "400.11b", "608.2c");
    ruling!(
        "Extrapolate the Impossible",
        "The other card stays outside the game."
    );
    supported("Extrapolate the Impossible");
    for chosen in [0, 1] {
        let mut t = TestGame::new(2);
        let cards =
            ["Shock", "Craw Wurm"].map(|n| t.custom(P0, (*card(n)).clone(), Zone::Outside(P0)));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(cards[0]), e(cards[1])]);
        t.answer_choose(P1, &[e(cards[chosen])]);
        cast_resolve(&mut t, P0, "Extrapolate the Impossible", &[]);
        assert_eq!(t.zone(cards[chosen]), Zone::Hand(P0), "{}", t.dump_log());
        assert_eq!(t.zone(cards[1 - chosen]), Zone::Outside(P0));
        assert_eq!(t.hand_size(P0), 1);
    }
}

#[test]
fn sphinxs_approach_ignores_the_four_of_rule_but_not_legality() {
    cr!("100.2a", "100.2b", "100.6", "113.6n");
    ruling!(
        "Sphinx's Approach",
        "The last ability of Sphinx's Approach lets you ignore the \"four-of\" rule. It doesn't let you ignore format legality. For example, during a Reality Fracture Limited event, you can't add cards named Sphinx's Approach from your personal collection."
    );
    const NAME: &str = "Sphinx's Approach";
    supported(NAME);
    let deck = |n: usize, rest: usize| -> Vec<Arc<_>> {
        (0..n)
            .map(|_| card(NAME))
            .chain((0..rest).map(|_| card("Island")))
            .collect()
    };
    assert!(check_constructed(&deck(20, 40)).is_empty());
    // A Limited pool with two of them: a third isn't allowed.
    let pool = deck(2, 0);
    assert!(check_limited(&deck(2, 38), &pool).is_empty());
    assert_eq!(
        check_limited(&deck(3, 37), &pool),
        vec![DeckProblem::NotInPool {
            name: NAME.into(),
            have: 3,
            available: 2
        }]
    );
    // A format it isn't legal in.
    let problems = check_format_legality(&deck(20, 40), &[], "oldschool");
    assert!(
        problems
            .iter()
            .any(|p| matches!(p, DeckProblem::NotLegalInFormat { name, .. } if name == NAME)),
        "{problems:?}"
    );
}
