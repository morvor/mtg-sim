//! Which mana abilities pay a cost (CR 601.2g) where every payment costs more than permanents
//! tapped for mana: the player is asked, the cheapest first (register `automatic-mana-payment`).

use crate::r105_util::card_from_text;
use crate::r700_common::run;
use mtg_engine::ability::*;
use mtg_engine::decision::{Action, Answer, Decision, PaymentOption, SpecialAction};
use mtg_engine::mana::{Mana, ManaCost, ManaType, SpendContext};
use mtg_engine::mana_abilities::{pay_mana, payments::MAX_OFFERED};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn float(t: &mut TestGame, p: PlayerId, types: &[ManaType]) {
    for ty in types {
        t.g.players[p.idx()].mana_pool.add(Mana::new(*ty));
    }
    t.g.dirty = true;
    t.g.recompute();
}

/// The payments offered, each time one was asked for.
fn offered(t: &TestGame) -> Vec<(PlayerId, Vec<PaymentOption>)> {
    let of = |(p, d): (PlayerId, Decision)| match d {
        Decision::ChoosePayment { options, .. } => Some((p, options)),
        _ => None,
    };
    t.asked().into_iter().filter_map(of).collect()
}

/// The texts of the payments offered the only time `p` was asked for one.
fn asked_once(t: &TestGame, p: PlayerId) -> Vec<String> {
    let all = offered(t);
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].0, p);
    all[0].1.iter().map(|o| o.text.clone()).collect()
}

/// `P0` casts Disfigure ({B}) on a creature of `P1`'s with `answer` for the payment.
fn disfigure(t: &mut TestGame, answer: Option<Answer>) {
    let bears = t.battlefield(P1, "Grizzly Bears");
    let spell = t.hand(P0, "Disfigure");
    if let Some(a) = answer {
        t.answer(P0, DecisionKind::Payment, a);
    }
    t.cast(P0, spell).target(bears).go();
    t.resolve_all();
    let resolved = !t.on_battlefield(bears) || t.has_lost(P0);
    assert!(resolved, "{}", t.dump_log());
}

const DAMAGE: &str = "1 damage from Caves of Koilos";
const PET: &str = "sacrifice Blood Pet";
const TREASURE: &str = "sacrifice Treasure Token";

fn treasure(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let effect = Effect::CreateToken {
        spec: mtg_engine::tokens::predefined("Treasure").expect("Treasure"),
        count: Value::c(1),
        controller: PlayerRef::You,
        tapped: false,
        attacking: false,
    };
    run(t, p, None, effect);
    t.named_on_battlefield("Treasure Token")[0]
}

// --- The question and its default -------------------------------------------------------------

#[test]
fn a_pain_land_or_a_creature_sacrificed_for_mana() {
    cr!("601.2g", "601.2h", "605.3a");
    interp!("automatic-mana-payment");
    let cases = [
        (None, 0),
        (Some(Answer::Default), 0),
        (Some(Answer::Index(0)), 0),
        (Some(Answer::Index(1)), 1),
        (Some(Answer::Index(2)), 0),
        (Some(Answer::Bool(true)), 0),
    ];
    for (answer, paid) in cases {
        let mut t = main_phase();
        let caves = t.battlefield(P0, "Caves of Koilos");
        let pet = t.battlefield(P0, "Blood Pet");
        disfigure(&mut t, answer);
        assert_eq!(asked_once(&t, P0), [DAMAGE, PET]);
        let options = &offered(&t)[0].1;
        assert_eq!((options[0].life, options[0].takes.as_slice()), (1, &[][..]));
        assert_eq!(
            (options[1].life, options[1].takes.as_slice()),
            (0, &[pet][..])
        );
        assert_eq!(t.obj_now(caves).tapped, paid == 0);
        assert_eq!(t.on_battlefield(pet), paid == 0);
        assert_eq!(t.life(P0), if paid == 0 { 19 } else { 20 });
    }
}

#[test]
fn damage_that_would_kill_is_the_last_resort() {
    cr!("601.2g", "704.5a");
    interp!("automatic-mana-payment");
    for die in [false, true] {
        let mut t = main_phase();
        t.battlefield(P0, "Caves of Koilos");
        let pet = t.battlefield(P0, "Blood Pet");
        t.g.players[0].life = 1;
        let answer = die.then_some(Answer::Index(1));
        disfigure(&mut t, answer);
        assert_eq!(asked_once(&t, P0), [PET, DAMAGE]);
        assert_eq!(t.has_lost(P0), die);
        assert_eq!(t.on_battlefield(pet), die);
    }
    // City of Brass's damage once its ability resolves, too.
    let mut t = main_phase();
    t.battlefield(P0, "City of Brass");
    t.battlefield(P0, "Blood Pet");
    t.g.players[0].life = 1;
    disfigure(&mut t, None);
    assert_eq!(asked_once(&t, P0), [PET, "1 damage from City of Brass"]);
    assert_eq!(t.life(P0), 1);
}

#[test]
fn a_treasure_goes_before_damage_and_damage_before_anything_else() {
    cr!("601.2g", "111.10a");
    interp!("automatic-mana-payment", "made-for-its-mana");
    let mut t = main_phase();
    t.battlefield(P0, "Caves of Koilos");
    t.battlefield(P0, "Blood Pet");
    let token = treasure(&mut t, P0);
    disfigure(&mut t, None);
    assert_eq!(asked_once(&t, P0), [TREASURE, DAMAGE, PET]);
    assert!(!t.on_battlefield(token));
    assert_eq!(t.life(P0), 20);
    // At 1 life as well: what's left before the damage.
    let mut t = main_phase();
    t.battlefield(P0, "Caves of Koilos");
    t.battlefield(P0, "Blood Pet");
    treasure(&mut t, P0);
    t.g.players[0].life = 1;
    disfigure(&mut t, Some(Answer::Index(1)));
    assert_eq!(asked_once(&t, P0), [TREASURE, PET, DAMAGE]);
    assert_eq!(t.life(P0), 1);
}

/// Beside Caves of Koilos for Disfigure: what does nothing but make mana by being used up goes
/// first, what's a creature, a land or has another use only after the damage.
#[test]
fn what_is_made_for_its_mana() {
    cr!("601.2g", "605.3a");
    interp!("made-for-its-mana");
    for (name, first) in [
        ("Lotus Petal", true),
        ("Black Lotus", true),
        // "{1}, {T}, Sacrifice this artifact: Add one mana of any color. When this artifact is
        // put into a graveyard from the battlefield, draw a card."
        ("Chromatic Star", true),
        // "This artifact enters tapped. {2}, {T}, Sacrifice this artifact: Add two mana in any
        // combination of colors. ..."
        ("Terrarion", true),
        // "Sacrifice this creature: Add {B}."
        ("Blood Pet", false),
        // "{T}: Add {C}. {T}, Sacrifice this land: Add one mana of any color."
        ("Archaeological Dig", false),
        // "{T}: Add {B}. Sacrifice this artifact: Add {B}.", tapped.
        ("Skull of Ramos", false),
        // What's worth something while it's there.
        ("Artifact — Equipment: Equip {1}", false),
        ("Artifact: Creatures you control get +1/+1.", false),
        ("Artifact: This artifact enters tapped.", true),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Wastes");
        t.battlefield(P0, "Caves of Koilos");
        let (made, name) = match name.split_once(": ") {
            Some((types, text)) => {
                let text = format!("{text}\nSacrifice this artifact: Add {{B}}.");
                let def = card_from_text("Test Relic", "{1}", types, None, &text);
                (t.custom(P0, def, Zone::Battlefield), "Test Relic")
            }
            None => (t.battlefield(P0, name), name),
        };
        if name == "Skull of Ramos" {
            t.g.tap(made);
        }
        disfigure(&mut t, None);
        let gone = format!("sacrifice {name}");
        let expected = match first {
            true => [&gone, DAMAGE],
            false => [DAMAGE, &gone],
        };
        assert_eq!(asked_once(&t, P0), expected);
        assert_eq!(!t.on_battlefield(made), first, "{name}");
    }
}

#[test]
fn permanents_tapped_for_mana_are_no_question() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment", "questions-only-for-a-choice");
    // A Swamp, a creature tapped for mana, or the mana in the pool.
    for with in ["Swamp", "Birds of Paradise", "pool"] {
        let mut t = main_phase();
        match with {
            "pool" => float(&mut t, P0, &[ManaType::B]),
            name => {
                t.battlefield(P0, name);
            }
        }
        t.battlefield(P0, "Caves of Koilos");
        let pet = t.battlefield(P0, "Blood Pet");
        let token = treasure(&mut t, P0);
        disfigure(&mut t, None);
        assert_eq!(offered(&t).len(), 0, "{with}");
        assert!(t.on_battlefield(token) && t.on_battlefield(pet));
        assert_eq!(t.life(P0), 20);
    }
}

#[test]
fn a_payment_only_several_mana_abilities_that_cost_mana_make_is_no_question() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    // {1}{U}{R}: the Mountain pays for the Golgari Signet, whose {B} pays for the Izzet Signet:
    // {U}{R} and {G}. Memnite needn't be sacrificed to the Altar.
    let mut t = main_phase();
    t.battlefield(P0, "Mountain");
    t.battlefield(P0, "Izzet Signet");
    t.battlefield(P0, "Golgari Signet");
    t.battlefield(P0, "Ashnod's Altar");
    let memnite = t.battlefield(P0, "Memnite");
    let cost = ManaCost::parse("{1}{U}{R}").unwrap();
    let paid = pay_mana(&mut t.g, P0, &cost, &SpendContext::default(), None);
    assert!(paid.is_some());
    assert!(t.on_battlefield(memnite));
    assert_eq!(offered(&t).len(), 0);
}

#[test]
fn payments_that_cost_the_same_are_one() {
    cr!("601.2g");
    interp!(
        "automatic-mana-payment",
        "questions-only-for-a-choice",
        "payments-offered"
    );
    // One payment, or two that nothing tells apart: no question.
    for permanents in [
        &["Caves of Koilos"][..],
        &["Caves of Koilos", "Caves of Koilos"],
        &["Blood Pet", "Blood Pet"],
    ] {
        let mut t = main_phase();
        for name in permanents {
            t.battlefield(P0, name);
        }
        disfigure(&mut t, Some(Answer::Index(1)));
        assert_eq!(offered(&t).len(), 0, "{permanents:?}");
    }
    // Two Blood Pets, one with a counter and one with an Equipment.
    let mut t = main_phase();
    let plain = t.battlefield(P0, "Blood Pet");
    t.battlefield(P0, "Blood Pet");
    let grown = t.battlefield(P0, "Blood Pet");
    t.g.objects[grown.0 as usize]
        .counters
        .insert("+1/+1".into(), 1);
    t.g.dirty = true;
    t.g.recompute();
    disfigure(&mut t, Some(Answer::Index(1)));
    let texts = asked_once(&t, P0);
    assert_eq!(
        texts,
        [
            "sacrifice Blood Pet (1/1)",
            "sacrifice Blood Pet (with a +1/+1 counter, 2/2)"
        ]
    );
    assert!(t.on_battlefield(plain) && !t.on_battlefield(grown));
    // Two different pain lands deal different damage; with both and {B}{B}, there's one payment.
    let mut t = main_phase();
    t.battlefield(P0, "Caves of Koilos");
    t.battlefield(P0, "Underground River");
    disfigure(&mut t, None);
    let river = "1 damage from Underground River";
    assert_eq!(asked_once(&t, P0), [DAMAGE, river]);
}

#[test]
fn a_payment_that_costs_all_of_another_and_more_isnt_offered() {
    cr!("601.2g");
    interp!("automatic-mana-payment");
    // {1}{B}: the Caves' {C} and the Pet's {B}; not a Treasure and the Pet, nor the damage and the
    // Treasure, when the Treasure alone or the Pet alone does with the Wastes or the Caves' {C}.
    let mut t = main_phase();
    t.battlefield(P0, "Caves of Koilos");
    t.battlefield(P0, "Wastes");
    t.battlefield(P0, "Blood Pet");
    treasure(&mut t, P0);
    let cost = ManaCost::parse("{1}{B}").unwrap();
    pay_mana(&mut t.g, P0, &cost, &SpendContext::default(), None).unwrap();
    assert_eq!(asked_once(&t, P0), [TREASURE, DAMAGE, PET]);
    // {B}{B}: two of the three.
    let mut t = main_phase();
    t.battlefield(P0, "Caves of Koilos");
    t.battlefield(P0, "Blood Pet");
    treasure(&mut t, P0);
    let cost = ManaCost::parse("{B}{B}").unwrap();
    t.answer(P0, DecisionKind::Payment, Answer::Index(2));
    pay_mana(&mut t.g, P0, &cost, &SpendContext::default(), None).unwrap();
    assert_eq!(
        asked_once(&t, P0),
        [
            "1 damage from Caves of Koilos and sacrifice Treasure Token",
            "sacrifice Treasure Token and sacrifice Blood Pet",
            "1 damage from Caves of Koilos and sacrifice Blood Pet",
        ]
    );
    assert_eq!(t.life(P0), 19);
    assert_eq!(t.named_on_battlefield("Treasure Token").len(), 1);
    assert_eq!(t.named_on_battlefield("Blood Pet").len(), 0);
}

#[test]
fn the_number_of_payments_offered_is_bounded() {
    cr!("601.2g");
    interp!("payments-offered");
    // {B}{B}{B} with six creatures that differ and make it: twenty ways, of which some are offered.
    let mut t = main_phase();
    for n in 0..6 {
        let pet = t.battlefield(P0, "Blood Pet");
        let counters = &mut t.g.objects[pet.0 as usize].counters;
        counters.insert("+1/+1".into(), n);
    }
    t.g.dirty = true;
    t.g.recompute();
    let cost = ManaCost::parse("{B}{B}{B}").unwrap();
    pay_mana(&mut t.g, P0, &cost, &SpendContext::default(), None).unwrap();
    assert_eq!(asked_once(&t, P0).len(), MAX_OFFERED);
    assert_eq!(t.named_on_battlefield("Blood Pet").len(), 3);
}

#[test]
fn life_paid_for_a_symbol_is_a_payment_too() {
    cr!("107.4f", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    // {1}{B/P}{B/P}, "either way" for both: the Wastes and the Swamp, and for the other {B/P} the
    // Caves' damage or 2 life.
    for (answer, life) in [(None, 19), (Some(Answer::Index(1)), 18)] {
        let mut t = main_phase();
        t.battlefield(P0, "Wastes");
        t.battlefield(P0, "Swamp");
        let caves = t.battlefield(P0, "Caves of Koilos");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let spell = t.hand(P0, "Dismember");
        let tapped = answer.is_none();
        if let Some(a) = answer {
            t.answer(P0, DecisionKind::Payment, a);
        }
        t.cast(P0, spell).target(bears).go();
        assert_eq!(asked_once(&t, P0), [DAMAGE, "pay 2 life"]);
        assert_eq!(t.life(P0), life);
        assert_eq!(t.obj_now(caves).tapped, tapped);
    }
    // With only a Wastes and a Blood Pet: 2 life for each {B/P}, or the Pet for one of them.
    for (k, life) in [(0, 16), (1, 18)] {
        let mut t = main_phase();
        t.battlefield(P0, "Wastes");
        let pet = t.battlefield(P0, "Blood Pet");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let spell = t.hand(P0, "Dismember");
        t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        t.cast(P0, spell).target(bears).go();
        let with_pet = "pay 2 life and sacrifice Blood Pet";
        assert_eq!(asked_once(&t, P0), ["pay 4 life", with_pet]);
        assert_eq!((t.life(P0), t.on_battlefield(pet)), (life, k == 0));
    }
}

#[test]
fn a_mana_abilitys_own_permanent_can_be_sacrificed_for_its_cost() {
    cr!("113.7a", "601.2g", "602.2b", "605.3a");
    interp!("payments-offered");
    // What makes the mana for Nomadic Elf's "{1}{G}: Add one mana of any color." or Blood
    // Celebrant's "{B}, Pay 1 life: Add one mana of any color." sacrifices a Memnite, or that
    // creature itself once its ability is being activated.
    let elf = ["Nomadic Elf", "Ashnod's Altar", "Forest", "Swamp"];
    let celebrant = ["Blood Celebrant", "Phyrexian Tower"];
    for (board, spell, life) in [
        (&elf[..], "Zealous Persecution", None),
        (&celebrant[..], "Raise the Alarm", Some("pay 1 life and ")),
    ] {
        let paid = life.unwrap_or_default();
        let each = ["Memnite", board[0]];
        for k in [0, 1] {
            let mut t = main_phase();
            for name in board.iter().chain(&["Memnite"]) {
                t.battlefield(P0, name);
            }
            let spell = t.hand(P0, spell);
            t.answer(P0, DecisionKind::Payment, Answer::Index(k));
            t.cast(P0, spell).go();
            let offered = each.map(|name| format!("{paid}sacrifice {name}"));
            assert_eq!(asked_once(&t, P0), offered);
            assert_eq!(t.life(P0), 20 - i32::from(life.is_some()));
            let left = each.map(|name| t.named_on_battlefield(name).len());
            assert_eq!(left, [k, 1 - k], "{board:?}");
        }
    }
}

// --- Everywhere mana is paid -------------------------------------------------------------------

const PETAL: &str = "sacrifice Lotus Petal";
const CITY: &str = "1 damage from City of Brass";

/// A Lotus Petal and a City of Brass: two payments of one mana of any color.
fn petal_and_city(t: &mut TestGame, p: PlayerId) -> ObjectId {
    t.battlefield(p, "City of Brass");
    t.battlefield(p, "Lotus Petal")
}

#[test]
fn activating_an_ability_asks() {
    cr!("602.2b", "601.2g");
    interp!("automatic-mana-payment");
    let mut t = main_phase();
    let petal = petal_and_city(&mut t, P0);
    let dragon = t.battlefield(P0, "Shivan Dragon");
    t.answer(P0, DecisionKind::Payment, Answer::Index(1));
    t.activate(P0, dragon, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(asked_once(&t, P0), [PETAL, CITY]);
    assert_eq!(t.pt(dragon), (6, 5));
    assert!(t.on_battlefield(petal));
    assert_eq!(t.life(P0), 19);
}

#[test]
fn turning_a_creature_face_up_asks() {
    cr!("116.2b", "601.2g", "702.37e");
    interp!("automatic-mana-payment");
    let mut t = main_phase();
    t.lands(P0, "Wastes", 3);
    let morph = t.hand(P0, "Willbender");
    t.cast(P0, morph)
        .method(mtg_engine::object::CastMethod::FaceDown(
            mtg_engine::keywords::KeywordKind::Morph,
        ))
        .go();
    t.resolve_all();
    let morph = t.g.current(morph);
    t.battlefield(P0, "Wastes");
    let petal = petal_and_city(&mut t, P0);
    let up = SpecialAction::TurnFaceUp { obj: morph };
    t.g.take_action(P0, Action::Special(up));
    t.g.recompute();
    assert_eq!(t.obj_now(morph).name(), "Willbender", "{}", t.dump_log());
    assert_eq!(asked_once(&t, P0), [PETAL, CITY]);
    assert!(!t.on_battlefield(petal));
}

#[test]
fn a_tax_to_attack_asks() {
    cr!("508.1h", "508.1i", "508.1j", "605.3a");
    interp!("automatic-mana-payment");
    let mut t = main_phase();
    t.battlefield(P1, "Ghostly Prison");
    t.battlefield(P0, "Wastes");
    let petal = petal_and_city(&mut t, P0);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer(P0, DecisionKind::Payment, Answer::Index(1));
    t.attack(&[(bears, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 18, "{}", t.dump_log());
    assert_eq!(asked_once(&t, P0), [PETAL, CITY]);
    assert!(t.on_battlefield(petal));
    assert_eq!(t.life(P0), 19);
}

/// Archangel of Tithes: "As long as this creature is attacking, creatures can't block unless their
/// controller pays {1} for each of those creatures."
#[test]
fn a_tax_to_block_asks_the_defending_player() {
    cr!("509.1d", "509.1e", "509.1f", "605.3a");
    interp!("automatic-mana-payment");
    let mut t = main_phase();
    let archangel = t.battlefield(P0, "Archangel of Tithes");
    let attacker = t.battlefield(P0, "Grizzly Bears");
    let petal = petal_and_city(&mut t, P1);
    let blocker = t.battlefield(P1, "Hill Giant");
    t.answer(P1, DecisionKind::Payment, Answer::Index(1));
    let attacks = [archangel, attacker].map(|a| (a, Entity::Player(P1)));
    t.attack(&attacks, &[(blocker, attacker)]);
    assert!(!t.on_battlefield(attacker), "{}", t.dump_log());
    assert_eq!(asked_once(&t, P1), [PETAL, CITY]);
    assert!(t.on_battlefield(petal));
    // 3 from the Archangel, and 1 from City of Brass.
    assert_eq!(t.life(P1), 16);
}

#[test]
fn a_cost_paid_as_a_spell_resolves_asks_whoever_pays() {
    cr!("118.12", "605.3a", "608.2d");
    interp!("automatic-mana-payment");
    // "Counter target spell unless its controller pays {3}."
    let mut t = main_phase();
    t.battlefield(P0, "Forest");
    t.battlefield(P0, "Forest");
    let bears = t.hand(P0, "Grizzly Bears");
    let spell = t.cast(P0, bears).go();
    t.lands(P0, "Wastes", 2);
    let petal = petal_and_city(&mut t, P0);
    t.lands(P1, "Island", 2);
    let leak = t.hand(P1, "Mana Leak");
    t.cast(P1, leak).target(spell).go();
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Payment, Answer::Index(1));
    t.resolve_all();
    assert!(t.on_battlefield(t.g.current(bears)), "{}", t.dump_log());
    assert_eq!(asked_once(&t, P0), [PETAL, CITY]);
    assert!(t.on_battlefield(petal));
}

#[test]
fn cumulative_upkeep_asks() {
    cr!("702.24a", "605.3a");
    interp!("automatic-mana-payment");
    let mut t = main_phase();
    let remora = t.battlefield(P0, "Mystic Remora");
    let petal = petal_and_city(&mut t, P0);
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Payment, Answer::Index(1));
    t.advance_to(P0, Step::Draw);
    assert!(t.on_battlefield(remora), "{}", t.dump_log());
    assert_eq!(asked_once(&t, P0), [PETAL, CITY]);
    assert!(t.on_battlefield(petal));
}

#[test]
fn a_player_who_assists_is_asked_how_they_pay() {
    cr!("702.132a", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    // Huddle Up ({2}{U}, assist): with an Island, P0 pays {1}{U} and P1 {1}. Each has a Lotus Petal
    // and a City of Brass for the {1}, and each chooses for themselves, once.
    let mut t = main_phase();
    t.battlefield(P0, "Island");
    let petals = [P0, P1].map(|p| petal_and_city(&mut t, p));
    let spell = t.hand(P0, "Huddle Up");
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Number, Answer::Number(1));
    t.answer(P1, DecisionKind::Payment, Answer::Index(1));
    t.cast(P0, spell)
        .targets(&[Entity::Player(P0), Entity::Player(P1)])
        .go();
    t.resolve_all();
    let asked: Vec<(PlayerId, Vec<String>)> = offered(&t)
        .into_iter()
        .map(|(p, options)| (p, options.into_iter().map(|o| o.text).collect()))
        .collect();
    let options = vec![PETAL.to_string(), CITY.to_string()];
    assert_eq!(asked, [(P1, options.clone()), (P0, options)]);
    assert_eq!(petals.map(|o| t.on_battlefield(o)), [false, true]);
    assert_eq!([P0, P1].map(|p| t.life(p)), [20, 19]);
}

// --- Not twice -----------------------------------------------------------------------------------

#[test]
fn a_payment_tried_in_another_order_is_asked_about_once() {
    cr!("601.2g", "601.2h", "602.2b");
    interp!("automatic-mana-payment");
    // Halo Fountain: "{W}, {T}, Untap a tapped creature you control". The Elves are tapped for
    // mana that isn't needed, so that they can be untapped; the {W} is paid as chosen all the same.
    let mut t = main_phase();
    let fountain = t.battlefield(P0, "Halo Fountain");
    let petal = petal_and_city(&mut t, P0);
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.answer(P0, DecisionKind::Payment, Answer::Index(1));
    t.activate(P0, fountain, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(asked_once(&t, P0), [PETAL, CITY]);
    assert!(t.on_battlefield(petal));
    assert!(!t.obj_now(elves).tapped);
    assert_eq!(t.life(P0), 19);
}

#[test]
fn which_payment_and_whether_the_mana_comes_last_are_one_question() {
    cr!("601.2g", "601.2h", "613.4c");
    interp!(
        "automatic-mana-payment",
        "mana-paid-last-asked-where-unspent-mana-counts"
    );
    let orders = |t: &TestGame| {
        let options = |d: &Decision| {
            matches!(d, Decision::ChooseOption { prompt, .. }
            if prompt.contains("order to pay"))
        };
        t.asked().iter().filter(|(_, d)| options(d)).count()
    };
    // Mana in the pool that pays for everything, with a permanent that counts it: only the order
    // is asked, though a Treasure and a Blood Pet are there.
    let mut t = main_phase();
    let omnath = t.battlefield(P0, "Omnath, Locus of Mana");
    treasure(&mut t, P0);
    t.battlefield(P0, "Blood Pet");
    let fall = t.hand(P0, "Momentous Fall");
    float(&mut t, P0, &[ManaType::G; 4]);
    t.answer_choose(P0, &[Entity::Object(omnath)]);
    t.cast(P0, fall).go();
    assert_eq!((orders(&t), offered(&t).len()), (1, 0));
    // The mana doesn't pay for everything: only the payment is asked.
    let mut t = main_phase();
    let omnath = t.battlefield(P0, "Omnath, Locus of Mana");
    petal_and_city(&mut t, P0);
    let fall = t.hand(P0, "Momentous Fall");
    float(&mut t, P0, &[ManaType::G; 3]);
    t.answer_choose(P0, &[Entity::Object(omnath)]);
    t.cast(P0, fall).go();
    assert_eq!((orders(&t), offered(&t).len()), (0, 1));
    // It does, but the creature card to exile from the graveyard is a creature sacrificed for
    // mana (Vault Robber: "{1}, {T}, Exile a creature card from your graveyard"): the payments
    // and the order in one question.
    for (k, left) in [
        (0, "Wild Cantor"),
        (1, "Wild Cantor"),
        (2, "Blood Pet"),
        (3, "Blood Pet"),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Omnath, Locus of Mana");
        let robber = t.battlefield(P0, "Vault Robber");
        t.battlefield(P0, "Blood Pet");
        t.battlefield(P0, "Wild Cantor");
        float(&mut t, P0, &[ManaType::G]);
        t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        t.activate(P0, robber, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(orders(&t), 0);
        assert_eq!(
            asked_once(&t, P0),
            [
                "sacrifice Blood Pet; pay the mana first",
                "sacrifice Blood Pet; pay the mana last",
                "sacrifice Wild Cantor; pay the mana first",
                "sacrifice Wild Cantor; pay the mana last",
            ]
        );
        assert_eq!(t.named_on_battlefield("Treasure Token").len(), 1);
        assert_eq!(t.named_on_battlefield(left).len(), 1);
        assert_eq!(
            t.named_on_battlefield("Blood Pet").len(),
            usize::from(k > 1)
        );
    }
    // The order is the one chosen: Omnath (1/1) "gets +1/+1 for each unspent green mana you have",
    // and it's sacrificed with the {G} unspent, or spent. (None of the others can be, nor is its card
    // the one exiled.)
    let text = "{G}, Exile a creature card with mana value 1 from your graveyard, Sacrifice a \
                legendary creature: You gain life equal to the sacrificed creature's power.";
    for (k, gained) in [(0, 1), (1, 2), (2, 1), (3, 2)] {
        let mut t = main_phase();
        let omnath = t.battlefield(P0, "Omnath, Locus of Mana");
        t.battlefield(P0, "Blood Pet");
        t.battlefield(P0, "Wild Cantor");
        let def = card_from_text("Test Altar", "{1}", "Artifact", None, text);
        let altar = t.custom(P0, def, Zone::Battlefield);
        float(&mut t, P0, &[ManaType::G]);
        t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        t.answer_choose(P0, &[Entity::Object(omnath)]);
        t.activate(P0, altar, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!((orders(&t), asked_once(&t, P0).len()), (0, 4));
        assert!(!t.on_battlefield(omnath));
        assert_eq!(t.life(P0), 20 + gained, "{k}");
    }
}

#[test]
fn judging_what_can_be_cast_asks_nothing() {
    cr!("601.2g");
    interp!("automatic-mana-payment");
    let mut t = main_phase();
    petal_and_city(&mut t, P0);
    t.battlefield(P1, "Grizzly Bears");
    t.hand(P0, "Disfigure");
    t.hand(P0, "Blaze");
    let before = t.asked().len();
    assert!(!t.g.legal_actions(P0).is_empty());
    assert_eq!(t.asked().len(), before);
}

#[test]
fn a_permission_is_asked_for_before_the_payment_is_chosen() {
    cr!("601.2e", "601.2g", "601.6");
    interp!("automatic-mana-payment");
    // Lurrus of the Dream-Den: "During each of your turns, you may cast one permanent spell with
    // mana value 2 or less from your graveyard." Walking Ballista ({X}{X}) is cast with X = 1,
    // though 2 could be paid for. Whether it may be is asked for each X and again of the spell as
    // proposed, and then once how it's paid for. Lurrus can be sacrificed for it (Ashnod's Altar):
    // "It doesn't matter if a rule or effect would make the casting of the spell illegal while
    // determining and paying that spell's costs".
    let name = "Lurrus of the Dream-Den";
    for k in [0, 1] {
        let mut t = main_phase();
        t.battlefield(P0, name);
        t.battlefield(P0, "Ashnod's Altar");
        for _ in 0..4 {
            t.battlefield(P0, "Mana Confluence");
        }
        let ballista = t.graveyard(P0, "Walking Ballista");
        t.answer(P0, DecisionKind::Payment, Answer::Index(k));
        t.cast(P0, ballista).go();
        let sacrificed = format!("sacrifice {name}");
        assert_eq!(asked_once(&t, P0), ["pay 2 life", &sacrificed]);
        assert_eq!(t.life(P0), [18, 20][k]);
        assert_eq!(t.named_on_battlefield(name).len(), 1 - k);
        t.resolve_all();
        let ballista = t.named_on_battlefield("Walking Ballista")[0];
        assert_eq!(t.counters(ballista, "+1/+1"), 1);
    }
}

// --- What pays beside mana by default ------------------------------------------------------------

#[test]
fn creatures_convoke_before_life_and_a_petal_pay() {
    cr!("702.51a", "601.2g", "601.2h");
    interp!("default-cost-helpers", "helpers-pay-before-a-treasure");
    // {2}{R}{R} with two Mountains: the two Pikers rather than 1 life and the Petal.
    let mut t = main_phase();
    t.lands(P0, "Mountain", 2);
    t.battlefield(P0, "Mana Confluence");
    let petal = t.battlefield(P0, "Lotus Petal");
    let pikers = [0, 1].map(|_| t.battlefield(P0, "Goblin Piker"));
    let stoke = t.hand(P0, "Stoke the Flames");
    t.cast(P0, stoke).target(Entity::Player(P1)).go();
    assert!(pikers.iter().all(|p| t.obj_now(*p).tapped));
    assert!(t.on_battlefield(petal));
    assert_eq!(t.life(P0), 20);
    assert_eq!(offered(&t).len(), 0);
    // With four Mountains, none of them.
    let mut t = main_phase();
    t.lands(P0, "Mountain", 4);
    let piker = t.battlefield(P0, "Goblin Piker");
    let stoke = t.hand(P0, "Stoke the Flames");
    t.cast(P0, stoke).target(Entity::Player(P1)).go();
    assert!(!t.obj_now(piker).tapped);
    // With one Piker, it and the Petal; not the life too.
    let mut t = main_phase();
    t.lands(P0, "Mountain", 2);
    t.battlefield(P0, "Mana Confluence");
    let petal = t.battlefield(P0, "Lotus Petal");
    let piker = t.battlefield(P0, "Goblin Piker");
    let stoke = t.hand(P0, "Stoke the Flames");
    t.cast(P0, stoke).target(Entity::Player(P1)).go();
    assert!(t.obj_now(piker).tapped && !t.on_battlefield(petal));
    assert_eq!(t.life(P0), 20);
    assert_eq!(asked_once(&t, P0), [PETAL, "pay 1 life"]);
}

#[test]
fn cards_are_delved_before_life_and_a_petal_pay() {
    cr!("702.66a", "601.2g", "601.2h");
    interp!("default-cost-helpers", "helpers-pay-before-a-treasure");
    // {5}{G} with two Forests and four cards in the graveyard: all four.
    let mut t = main_phase();
    t.lands(P0, "Forest", 2);
    t.battlefield(P0, "Mana Confluence");
    let petal = t.battlefield(P0, "Lotus Petal");
    for _ in 0..4 {
        t.graveyard(P0, "Shock");
    }
    let ape = t.hand(P0, "Hooting Mandrills");
    t.cast(P0, ape).go();
    assert_eq!(t.graveyard_size(P0), 0);
    assert!(t.on_battlefield(petal));
    assert_eq!(t.life(P0), 20);
    assert_eq!(offered(&t).len(), 0);
}

#[test]
fn artifacts_improvise_before_a_petal_is_sacrificed() {
    cr!("702.126a", "601.2g", "601.2h");
    interp!("default-cost-helpers", "helpers-pay-before-a-treasure");
    // {2}{U} with two Islands: the Petal is tapped for {1}, not sacrificed.
    let mut t = main_phase();
    t.lands(P1, "Forest", 2);
    t.set_step(P1, Step::PrecombatMain);
    let bears = t.hand(P1, "Grizzly Bears");
    let spell = t.cast(P1, bears).go();
    t.lands(P0, "Island", 2);
    let petal = t.battlefield(P0, "Lotus Petal");
    let rebuke = t.hand(P0, "Metallic Rebuke");
    t.cast(P0, rebuke).target(spell).go();
    assert!(t.on_battlefield(petal) && t.obj_now(petal).tapped);
}

#[test]
fn creatures_are_tapped_for_heirloom_epic_before_a_petal_is_sacrificed() {
    cr!("602.2b", "601.2g", "601.2h");
    interp!("default-cost-helpers", "helpers-pay-before-a-treasure");
    let mut t = main_phase();
    t.lands(P0, "Wastes", 3);
    let epic = t.battlefield(P0, "Heirloom Epic");
    let petal = t.battlefield(P0, "Lotus Petal");
    let piker = t.battlefield(P0, "Goblin Piker");
    t.activate(P0, epic, 0, &[]).unwrap();
    assert!(t.on_battlefield(petal) && t.obj_now(piker).tapped);
}
