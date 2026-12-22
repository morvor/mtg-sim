//! CR 609.4b: a permission to spend mana as though it were mana of any type "doesn't change
//! that cost": a colored symbol mana of any type may pay is still a colored symbol, not
//! generic mana. What pays only generic mana (delve, CR 702.66a; improvise, CR 702.126a)
//! still can't pay it, and convoke pays it only with a creature of its color (CR 702.51a).
//! North Star: "{4}, {T}: For one spell this turn, you may spend mana as though it were mana
//! of any type to pay that spell's mana cost."

use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 in their main phase has activated North Star (its four Mountains tapped).
fn north_star_used() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let star = t.battlefield(P0, "North Star");
    let mountains = t.lands(P0, "Mountain", 4);
    t.activate(P0, star, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(star).tapped);
    assert!(mountains.iter().all(|m| t.obj_now(*m).tapped));
    t
}

/// Whether casting `card` is among `p`'s legal actions.
fn offered(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    let card = t.g.current(card);
    t.g.legal_actions(p).contains(&Action::Cast {
        card,
        method: CastMethod::Normal,
    })
}

#[test]
fn delve_cant_pay_a_colored_symbol_mana_of_any_type_may_pay() {
    cr!("609.4b", "702.66a");
    interp!("one-spell-spend-permission");
    ruling!(
        "Treasure Cruise",
        "You can exile cards to pay only for generic mana, and you can't exile more cards than the generic mana requirement of a spell with delve. For example, you can't exile more than seven cards from your graveyard to cast Treasure Cruise unless an effect has increased its cost."
    );
    // Treasure Cruise ({7}{U}, delve) with eight cards in the graveyard and no mana: the {U}
    // can't be paid by exiling an eighth card.
    let mut t = north_star_used();
    for _ in 0..8 {
        t.graveyard(P0, "Grizzly Bears");
    }
    let cruise = t.hand(P0, "Treasure Cruise");
    assert!(!offered(&mut t, P0, cruise));
    t.answer_yes(P0, true);
    assert!(t.cast(P0, cruise).try_go().is_err());
    assert_eq!(t.zone(cruise), Zone::Hand(P0));
    assert_eq!(t.graveyard_size(P0), 8);
    // With a Mountain: seven cards exiled, the Mountain's red mana pays the {U}.
    let mountain = t.battlefield(P0, "Mountain");
    assert!(offered(&mut t, P0, cruise));
    t.answer_yes(P0, true);
    t.cast(P0, cruise).go();
    assert!(t.obj_now(mountain).tapped);
    assert_eq!(t.graveyard_size(P0), 1);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 3);
}

#[test]
fn improvise_cant_pay_a_colored_symbol_mana_of_any_type_may_pay() {
    cr!("609.4b", "702.126a");
    interp!("one-spell-spend-permission");
    ruling!(
        "Reverse Engineer",
        "Improvise can't pay for {W}, {U}, {B}, {R}, {G}, or {C} mana symbols in a spell's total cost."
    );
    // Reverse Engineer ({3}{U}{U}, improvise) with five untapped artifacts and no mana.
    let mut t = north_star_used();
    for _ in 0..5 {
        t.battlefield(P0, "Ornithopter");
    }
    let engineer = t.hand(P0, "Reverse Engineer");
    assert!(!offered(&mut t, P0, engineer));
    t.answer_yes(P0, true);
    assert!(t.cast(P0, engineer).try_go().is_err());
    assert_eq!(t.zone(engineer), Zone::Hand(P0));
    // With two Mountains: they pay {U}{U}, three artifacts the {3}.
    let mountains = t.lands(P0, "Mountain", 2);
    assert!(offered(&mut t, P0, engineer));
    t.answer_yes(P0, true);
    t.cast(P0, engineer).go();
    assert!(mountains.iter().all(|m| t.obj_now(*m).tapped));
    let tapped = t
        .named_on_battlefield("Ornithopter")
        .into_iter()
        .filter(|o| t.obj_now(*o).tapped)
        .count();
    assert_eq!(tapped, 3);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 3);
}

#[test]
fn convoke_pays_a_colored_symbol_mana_of_any_type_may_pay_only_with_its_color() {
    cr!("609.4b", "702.51a");
    interp!("one-spell-spend-permission");
    ruling!(
        "Stoke the Flames",
        "Tapping a multicolored creature using convoke will pay for {1} or one mana of your choice of any of that creature's colors."
    );
    // Stoke the Flames ({2}{R}{R}, convoke) with four green creatures and no mana: they pay
    // the {2} but not the {R}{R}.
    let mut t = north_star_used();
    let bears: Vec<ObjectId> = (0..4).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
    let stoke = t.hand(P0, "Stoke the Flames");
    assert!(!offered(&mut t, P0, stoke));
    t.answer_yes(P0, true);
    assert!(t
        .cast(P0, stoke)
        .target(Entity::Player(P1))
        .try_go()
        .is_err());
    assert_eq!(t.zone(stoke), Zone::Hand(P0));
    // Two red and white creatures (Boros Guildmage) pay the {R}{R}, each with one of its
    // colors, and two of the Bears the {2}.
    let guildmages: Vec<ObjectId> = (0..2)
        .map(|_| t.battlefield(P0, "Boros Guildmage"))
        .collect();
    assert!(offered(&mut t, P0, stoke));
    t.answer_yes(P0, true);
    t.cast(P0, stoke).target(Entity::Player(P1)).go();
    assert!(guildmages.iter().all(|g| t.obj_now(*g).tapped));
    assert_eq!(bears.iter().filter(|b| t.obj_now(**b).tapped).count(), 2);
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
}

#[test]
fn convoke_and_mana_of_any_type_pay_a_colored_symbol_together() {
    cr!("609.4b", "702.51a");
    interp!("one-spell-spend-permission");
    // Two Forests' green mana pays Stoke the Flames' {R}{R} under North Star's permission,
    // two green creatures its {2}.
    let mut t = north_star_used();
    let bears: Vec<ObjectId> = (0..2).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
    let forests = t.lands(P0, "Forest", 2);
    let stoke = t.hand(P0, "Stoke the Flames");
    assert!(offered(&mut t, P0, stoke));
    t.answer_yes(P0, true);
    t.cast(P0, stoke).target(Entity::Player(P1)).go();
    assert!(bears.iter().all(|b| t.obj_now(*b).tapped));
    assert!(forests.iter().all(|f| t.obj_now(*f).tapped));
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
}

#[test]
fn a_cost_with_a_colorless_symbol_mana_of_any_type_may_pay_still_contains_it() {
    cr!("609.4b", "106.6");
    interp!("one-spell-spend-permission");
    // Cultivator Drone: "{T}: Add {C}. Spend this mana only to cast a colorless spell,
    // activate an ability of a colorless permanent, or pay a cost that contains {C}." A blue
    // spell costing {C}{U} cast with North Star's permission (a Mountain's red mana pays the
    // {U}): its cost still contains {C}, so the Drone's mana may pay it.
    let mut t = north_star_used();
    let drone = t.battlefield(P0, "Cultivator Drone");
    t.g.objects[drone.0 as usize].summoning_sick = false;
    let mountain = t.battlefield(P0, "Mountain");
    let c = crate::r105_util::card_from_text(
        "Colorless Spark",
        "{C}{U}",
        "Instant",
        None,
        "You gain 3 life.",
    );
    let spark = t.custom(P0, c, Zone::Hand(P0));
    t.answer_yes(P0, true);
    t.cast(P0, spark).go();
    assert!(t.obj_now(drone).tapped);
    assert!(t.obj_now(mountain).tapped);
    t.resolve_all();
    assert_eq!(t.life(P0), 23);
}

#[test]
fn a_colored_symbol_paid_with_mana_of_any_type_rather_than_life_stays_colored() {
    cr!("609.4b", "702.66a");
    interp!("one-spell-spend-permission");
    ruling!(
        "Murderous Cut",
        "You can exile cards to pay only for generic mana, and you can't exile more cards than the generic mana requirement of a spell with delve."
    );
    // K'rrik, Son of Yawgmoth ("For each {B} in a cost, you may pay 2 life rather than pay
    // that mana") and Murderous Cut ({4}{B}, delve) with five cards in the graveyard and a
    // Mountain. P0 chooses to pay the {B} with mana (of any type, under the permission)
    // rather than life: it's still {B}, so delve pays only the {4}.
    let mut t = north_star_used();
    t.battlefield(P0, "K'rrik, Son of Yawgmoth");
    let cards: Vec<Entity> = (0..5)
        .map(|_| Entity::Object(t.graveyard(P0, "Grizzly Bears")))
        .collect();
    let mountain = t.battlefield(P0, "Mountain");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let cut = t.hand(P0, "Murderous Cut");
    t.answer_yes(P0, true);
    // "How will you pay {B}?": either way, with mana, or 2 life.
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    // Delve: four cards exiled, the Mountain's red mana pays the {B}.
    t.answer_choose(P0, &cards[..4]);
    t.cast(P0, cut).target(Entity::Object(bears)).go();
    let delve_max = t.asked().iter().find_map(|(_, d)| match d {
        Decision::ChooseEntities { prompt, max, .. } if prompt.contains("delve") => Some(*max),
        _ => None,
    });
    assert_eq!(delve_max, Some(4));
    assert!(t.obj_now(mountain).tapped);
    assert_eq!(t.graveyard_size(P0), 1);
    assert_eq!(t.life(P0), 20);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
}
