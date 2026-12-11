//! CR 107.3a, 601.2g–h, 602.2b: an X that only mana of particular colors may pay ("Spend only
//! white mana on X.") is paid as a count of interchangeable units, and whether it can be paid
//! is decided at once, however many sources could make the mana. Found by `mtg-sim`'s
//! corpus-biased random games: Atalya, Samite Master with two dozen Plains, Gauntlet of Power
//! and Manascape Refractor made the payment search try every ordering of the Plains, and the
//! game hung.

use crate::r105_util::card_from_text;
use mtg_engine::card::card;
use mtg_engine::decision::Answer;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;
use std::time::{Duration, Instant};

fn supported(name: &str) {
    let c = card(name);
    assert!(
        c.is_fully_supported(),
        "{name}: unsupported {:?}",
        c.unsupported_text()
    );
}

/// Far less than the time a game waits for a decision.
const FAST: Duration = Duration::from_secs(1);

/// Activates P0's ability `index` of `obj` with `x` (choosing mode `mode`, if modal);
/// whether it could be paid, checked to have been decided in well under a second.
fn activate_x(
    t: &mut TestGame,
    obj: ObjectId,
    index: usize,
    mode: Option<usize>,
    targets: &[Entity],
    x: i64,
) -> bool {
    t.clear_answers();
    if let Some(m) = mode {
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![m]));
    }
    t.answer(P0, DecisionKind::X, Answer::Number(x));
    let start = Instant::now();
    let ok = t.activate(P0, obj, index, targets).is_ok();
    let took = start.elapsed();
    assert!(took < FAST, "X = {x}: deciding the payment took {took:?}");
    t.clear_answers();
    ok
}

/// Atalya's "You gain X life." with `x`.
fn atalya_gains(t: &mut TestGame, atalya: ObjectId, x: i64) -> bool {
    activate_x(t, atalya, 0, Some(1), &[], x)
}

/// How many permanents named `name` are untapped.
fn untapped(t: &TestGame, name: &str) -> usize {
    t.g.battlefield
        .iter()
        .filter(|o| t.obj_now(**o).chars.name == name && !t.obj_now(**o).tapped)
        .count()
}

/// Atalya, Samite Master and `plains` Plains for P0.
fn atalya_with_plains(plains: usize) -> (TestGame, ObjectId) {
    supported("Atalya, Samite Master");
    let mut t = TestGame::new(2);
    let atalya = t.battlefield(P0, "Atalya, Samite Master");
    t.lands(P0, "Plains", plains);
    (t, atalya)
}

/// Gauntlet of Power naming white: "Whenever a basic land is tapped for mana of the chosen
/// color, its controller adds an additional one mana of that color."
fn white_gauntlet(t: &mut TestGame) {
    supported("Gauntlet of Power");
    let gauntlet = t.battlefield(P0, "Gauntlet of Power");
    t.g.objects[gauntlet.0 as usize].choices.color = Some(Color::White);
}

/// Atalya, 20 Plains, Gauntlet of Power naming white (a Plains tapped for {W} adds another
/// {W}), Manascape Refractor (untapped: it has the Plains' "{T}: Add {W}" twenty times over,
/// and the Mountains' "{T}: Add {R}"; it isn't a basic land) and `mountains` Mountains: 41
/// white mana at most.
fn atalya_with_refractor_and_gauntlet(mountains: usize) -> (TestGame, ObjectId) {
    supported("Manascape Refractor");
    let (mut t, atalya) = atalya_with_plains(20);
    white_gauntlet(&mut t);
    t.battlefield(P0, "Manascape Refractor");
    t.lands(P0, "Mountain", mountains);
    t.settle();
    (t, atalya)
}

#[test]
fn twenty_plains_pay_an_x_of_twenty_white_and_not_twenty_five() {
    cr!("107.3a", "601.2h", "602.2b");
    let (mut t, atalya) = atalya_with_plains(20);
    assert!(!atalya_gains(&mut t, atalya, 25));
    assert!(!atalya_gains(&mut t, atalya, 21));
    assert_eq!(untapped(&t, "Plains"), 20);
    assert!(!t.obj_now(atalya).tapped);
    assert!(atalya_gains(&mut t, atalya, 20));
    t.resolve_all();
    assert_eq!(t.life(P0), 40);
    assert_eq!(untapped(&t, "Plains"), 0);
}

#[test]
fn gauntlet_of_power_and_manascape_refractor_make_forty_one_white_for_x() {
    cr!("107.3a", "601.2g", "601.2h", "602.2b", "605.4a", "106.12a");
    let (mut t, atalya) = atalya_with_refractor_and_gauntlet(0);
    assert!(!atalya_gains(&mut t, atalya, 42));
    assert!(!atalya_gains(&mut t, atalya, 50));
    assert_eq!(untapped(&t, "Plains"), 20);
    assert!(atalya_gains(&mut t, atalya, 41));
    t.resolve_all();
    assert_eq!(t.life(P0), 61);
    assert_eq!(untapped(&t, "Plains"), 0);
    assert_eq!(untapped(&t, "Manascape Refractor"), 0);
    // X = 25 takes 13 Plains (or 12 and Manascape Refractor), each making {W}{W}.
    let (mut t, atalya) = atalya_with_refractor_and_gauntlet(0);
    assert!(atalya_gains(&mut t, atalya, 25));
    t.resolve_all();
    assert_eq!(t.life(P0), 45);
    assert!(untapped(&t, "Plains") >= 7);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

#[test]
fn red_sources_dont_pay_a_white_x() {
    cr!("107.3a", "601.2h", "602.2b");
    // Ten Mountains (and Manascape Refractor's "{T}: Add {R}" from each) make red mana that
    // can't pay X: still 41 white mana at most.
    let (mut t, atalya) = atalya_with_refractor_and_gauntlet(10);
    assert!(!atalya_gains(&mut t, atalya, 42));
    assert!(!atalya_gains(&mut t, atalya, 51));
    assert_eq!(untapped(&t, "Mountain"), 10);
    assert!(atalya_gains(&mut t, atalya, 41));
    t.resolve_all();
    assert_eq!(t.life(P0), 61);
    assert_eq!(untapped(&t, "Mountain"), 10);
    // Without Gauntlet of Power and Manascape Refractor: 20 Plains and 20 Mountains.
    let (mut t, atalya) = atalya_with_plains(20);
    t.lands(P0, "Mountain", 20);
    assert!(!atalya_gains(&mut t, atalya, 21));
    assert!(!atalya_gains(&mut t, atalya, 40));
    assert!(atalya_gains(&mut t, atalya, 20));
    assert_eq!(untapped(&t, "Mountain"), 20);
}

#[test]
fn mana_in_the_pool_pays_x_alongside_the_lands() {
    cr!("107.3a", "601.2h", "602.2b");
    // Ten white and five red mana in the pool, and 20 Plains: X = 30 takes the white mana
    // and the Plains; X = 31 can't be paid, as red mana can't pay X.
    let (mut t, atalya) = atalya_with_plains(20);
    t.g.players[0].mana_pool.add_type(ManaType::W, 10);
    t.g.players[0].mana_pool.add_type(ManaType::R, 5);
    assert!(!atalya_gains(&mut t, atalya, 31));
    assert_eq!(t.g.players[0].mana_pool.total(), 15);
    assert!(atalya_gains(&mut t, atalya, 30));
    assert_eq!(t.g.players[0].mana_pool.count(ManaType::R), 5);
    assert_eq!(t.g.players[0].mana_pool.count(ManaType::W), 0);
}

/// A 1/1 with "`cost`, {T}: You gain X life. Spend only white mana on X." for P0.
fn adept(t: &mut TestGame, cost: &str) -> ObjectId {
    let text = format!("{cost}, {{T}}: You gain X life. Spend only white mana on X.");
    let c = card_from_text(
        "Test Adept",
        "{W}",
        "Creature — Human Cleric",
        Some((1, 1)),
        &text,
    );
    t.custom(P0, c, Zone::Battlefield)
}

#[test]
fn a_white_symbol_beside_x_takes_one_of_the_white_mana() {
    cr!("107.3a", "601.2h", "602.2b");
    // "{X}{W}": with 20 Plains under Gauntlet of Power (40 white mana), the {W} takes one
    // and X the rest; the Plains whose first mana paid {W} pays X with its second.
    let mut t = TestGame::new(2);
    let a = adept(&mut t, "{X}{W}");
    t.lands(P0, "Plains", 20);
    white_gauntlet(&mut t);
    assert!(!activate_x(&mut t, a, 0, None, &[], 40));
    assert_eq!(untapped(&t, "Plains"), 20);
    assert!(activate_x(&mut t, a, 0, None, &[], 39));
    t.resolve_all();
    assert_eq!(t.life(P0), 59);
    assert_eq!(untapped(&t, "Plains"), 0);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

#[test]
fn x_leaves_the_only_black_source_for_a_later_symbol() {
    cr!("107.3a", "601.2h", "602.2b", "107.4e");
    supported("Avacyn's Pilgrim");
    supported("Scrubland");
    // "{X}{2/B}": Scrubland ({T}: Add {W} or {B}) comes first among the sources (a land; the
    // Pilgrims are creatures), but if it paid X, {2/B} would need two more mana. X = 2 is
    // paid with the two Avacyn's Pilgrims ({T}: Add {W}), and {2/B} with Scrubland's {B}.
    let mut t = TestGame::new(2);
    let a = adept(&mut t, "{X}{2/B}");
    t.battlefield(P0, "Scrubland");
    t.battlefield(P0, "Avacyn's Pilgrim");
    t.battlefield(P0, "Avacyn's Pilgrim");
    assert!(!activate_x(&mut t, a, 0, None, &[], 3));
    assert_eq!(untapped(&t, "Scrubland"), 1);
    assert!(activate_x(&mut t, a, 0, None, &[], 2));
    assert_eq!(untapped(&t, "Scrubland"), 0);
    assert_eq!(untapped(&t, "Avacyn's Pilgrim"), 0);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
}

#[test]
fn a_cost_increase_beside_a_red_x_is_paid_with_the_other_lands() {
    cr!("107.3a", "601.2f", "601.2h", "602.2b");
    supported("Crimson Hellkite");
    supported("Suppression Field");
    // Crimson Hellkite: "{X}, {T}: This creature deals X damage to target creature. Spend
    // only red mana on X." Under Suppression Field ("Activated abilities cost {2} more to
    // activate unless they're mana abilities.") the cost is {X}{2}. With 12 Mountains and
    // 2 Plains: X = 12 takes the Mountains and the Plains pay {2}; X = 13 is too much red.
    let mut t = TestGame::new(2);
    let kite = t.battlefield(P0, "Crimson Hellkite");
    t.battlefield(P1, "Suppression Field");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Mountain", 12);
    t.lands(P0, "Plains", 2);
    let target = [Entity::Object(bears)];
    assert!(!activate_x(&mut t, kite, 0, None, &target, 13));
    assert_eq!(untapped(&t, "Mountain"), 12);
    assert!(activate_x(&mut t, kite, 0, None, &target, 12));
    assert_eq!(untapped(&t, "Mountain"), 0);
    assert_eq!(untapped(&t, "Plains"), 0);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
}

#[test]
fn x_of_different_colors_is_at_most_the_number_of_colors() {
    cr!("107.3a", "601.2h", "702.33a");
    supported("Emblazoned Golem");
    // Emblazoned Golem ({2}, kicker {X}): "Spend only colored mana on X. No more than one
    // mana of each color may be spent this way." Eight lands of each basic type: X = 5 is
    // one mana of each color; X = 6 can't be paid.
    let mut t = TestGame::new(2);
    for land in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        t.lands(P0, land, 8);
    }
    let golem = t.hand(P0, "Emblazoned Golem");
    let start = Instant::now();
    assert!(t.cast(P0, golem).kicked(true).x(6).try_go().is_err());
    assert!(start.elapsed() < FAST, "{:?}", start.elapsed());
    assert!(t.in_hand(P0, "Emblazoned Golem"));
    t.clear_answers();
    let start = Instant::now();
    t.cast(P0, golem).kicked(true).x(5).go();
    assert!(start.elapsed() < FAST, "{:?}", start.elapsed());
    t.resolve();
    assert_eq!(t.counters(golem, counters::PLUS1), 5);
    for land in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        assert!(untapped(&t, land) <= 7, "{land}");
    }
}
