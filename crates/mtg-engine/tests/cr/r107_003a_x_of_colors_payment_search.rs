//! CR 107.3a, 601.2g–h, 602.2b: an X that only mana of particular colors may pay ("Spend only
//! white mana on X.") is paid as a count of interchangeable units, and whether it can be paid
//! is decided at once, however many sources could make the mana. Found by `mtg-sim`'s
//! corpus-biased random games: Atalya, Samite Master with two dozen Plains, Gauntlet of Power
//! and Manascape Refractor made the payment search try every ordering of the Plains, and the
//! game hung.

use crate::r105_util::card_from_text;
use mtg_engine::card::card;
use mtg_engine::decision::Answer;
use mtg_engine::mana::{find_payment, Mana, ManaCost, ManaType, SpendContext, XSpend};
use mtg_engine::mana_abilities::{mana_sources, pay_mana, plan_payment, ManaSource};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::HashSet;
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
    // The color is set directly, not chosen as it enters: recomputed as the game would, so
    // "Creatures of the chosen color get +1/+1" applies to the board too.
    t.g.recompute();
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

/// A land "{T}: Add `mana`." for P0, compiled from its text.
fn custom_land(t: &mut TestGame, name: &str, mana: &str) -> ObjectId {
    let c = card_from_text(name, "", "Land", None, &format!("{{T}}: Add {mana}."));
    t.custom(P0, c, Zone::Battlefield)
}

#[test]
fn x_of_different_colors_tries_each_color_a_mana_could_be() {
    cr!("107.3a", "601.2h", "702.33a");
    // Emblazoned Golem kicked with X = 2: "Spend only colored mana on X. No more than one
    // mana of each color may be spent this way." A land that makes {W} or {U} and one that
    // makes {W} or {C} (listed in that order) pay X only as {U} and {W}: the first must pay
    // it as its second color, as colorless mana can't pay X. Two Wastes pay {2}.
    let mut t = TestGame::new(2);
    custom_land(&mut t, "Test Strand", "{W} or {U}");
    custom_land(&mut t, "Test Flat", "{W} or {C}");
    t.lands(P0, "Wastes", 2);
    let golem = t.hand(P0, "Emblazoned Golem");
    let start = Instant::now();
    t.cast(P0, golem).kicked(true).x(2).go();
    assert!(start.elapsed() < FAST, "{:?}", start.elapsed());
    t.resolve();
    assert_eq!(t.counters(golem, counters::PLUS1), 2);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

/// P0's life total is `n`.
fn set_life(t: &mut TestGame, n: i32) {
    t.g.players[0].life = n;
}

#[test]
fn snow_mana_pays_a_white_x_at_once() {
    cr!("107.3a", "601.2h", "602.2b", "107.4h");
    // Snow mana is white mana from a snow source ("Snow is neither a color nor a type of
    // mana"): Snow-Covered Plains pay a white X. Their mana is snow mana, which the payment
    // from the mana pool told apart from the Plains' mana: it tried every ordering of it
    // for X, each time a land was tapped (X = 11 took seconds, X = 13 minutes).
    let (mut t, atalya) = atalya_with_plains(0);
    t.lands(P0, "Snow-Covered Plains", 16);
    assert!(!atalya_gains(&mut t, atalya, 17));
    assert_eq!(untapped(&t, "Snow-Covered Plains"), 16);
    assert!(atalya_gains(&mut t, atalya, 16));
    t.resolve_all();
    assert_eq!(t.life(P0), 36);
    assert_eq!(untapped(&t, "Snow-Covered Plains"), 0);
    // The same mana already in the pool.
    let (mut t, atalya) = atalya_with_plains(0);
    for _ in 0..16 {
        let mut m = Mana::new(ManaType::W);
        m.snow = true;
        t.g.players[0].mana_pool.add(m);
    }
    assert!(!atalya_gains(&mut t, atalya, 17));
    assert_eq!(t.g.player(P0).mana_pool.total(), 16);
    assert!(atalya_gains(&mut t, atalya, 16));
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

#[test]
fn x_paid_many_ways_beside_a_symbol_nothing_pays_is_refused_at_once() {
    cr!("107.3a", "107.4f", "601.2g", "601.2h");
    // "{X}{B/P}" with X = 20 that only white mana may pay, and no black mana: at 1 life,
    // {B/P} can't be paid whichever white mana pays X. The payment planner finds that once
    // for twenty of thirty Plains, not once for each choice of twenty of them (or each
    // ordering), and likewise for twenty of thirty white mana in the pool and for 20 white
    // mana of 15 Plains under Gauntlet of Power (two each). At 3 life, 2 of it pays {B/P}.
    // (The planner itself: activating an ability with this cost at 1 life is refused before
    // X is announced, as {B/P} can't be paid even with X = 0.)
    let boards: [&dyn Fn(&mut TestGame); 3] = [
        &|t| {
            t.lands(P0, "Plains", 30);
        },
        &|t| {
            t.g.players[0].mana_pool.add_type(ManaType::W, 30);
        },
        &|t| {
            t.lands(P0, "Plains", 15);
            white_gauntlet(t);
        },
    ];
    let cost = ManaCost::parse("{X}{B/P}").unwrap().with_x(20);
    let spend = SpendContext {
        is_ability: true,
        has_x: true,
        x_spend: Some(XSpend {
            amount: 20,
            colors: ColorSet::single(Color::White),
            distinct: false,
        }),
        ..Default::default()
    };
    for (i, board) in boards.iter().enumerate() {
        let mut t = TestGame::new(2);
        board(&mut t);
        t.settle();
        for (life, payable) in [(1, false), (3, true)] {
            set_life(&mut t, life);
            let start = Instant::now();
            let planned = plan_payment(&t.g, P0, &cost, &spend, None).is_some();
            assert!(start.elapsed() < FAST, "board {i}, life {life}");
            assert_eq!(planned, payable, "board {i}, life {life}");
        }
    }
    // Through an activation, at 3 life.
    let mut t = TestGame::new(2);
    let a = adept(&mut t, "{X}{B/P}");
    t.lands(P0, "Plains", 30);
    set_life(&mut t, 3);
    assert!(activate_x(&mut t, a, 0, None, &[], 20));
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    assert_eq!(untapped(&t, "Plains"), 10);
}

#[test]
fn soul_burn_pays_x_with_black_mana_where_it_can() {
    cr!("107.3a", "601.2g", "601.2h");
    interp!("x-of-colors-paid-with-the-first-color-first");
    supported("Soul Burn");
    // Soul Burn ({X}{2}{B}): "Spend only black and/or red mana on X. ... You gain life equal
    // to the damage dealt, but not more than the amount of {B} spent on X ...". X = 2 with
    // three Mountains and three Swamps: the Swamps pay {B} and X, the Mountains {2}, and P0
    // gains 2 life (not 1 or 0, had red mana paid X).
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 3);
    t.lands(P0, "Swamp", 3);
    let burn = t.hand(P0, "Soul Burn");
    t.cast(P0, burn).target(P1).x(2).go();
    t.resolve();
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.life(P0), 22);
    assert_eq!(untapped(&t, "Swamp"), 0);
    // The same from mana in the pool: two red and three black mana.
    let mut t = TestGame::new(2);
    t.g.players[0].mana_pool.add_type(ManaType::R, 2);
    t.g.players[0].mana_pool.add_type(ManaType::B, 3);
    let burn = t.hand(P0, "Soul Burn");
    t.cast(P0, burn).target(P1).x(2).go();
    t.resolve();
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.life(P0), 22);
}

#[test]
fn a_tapped_for_mana_trigger_with_a_condition_is_planned_when_it_holds() {
    cr!("107.3a", "601.2g", "605.4a", "106.12a");
    ruling!(
        "Regal Behemoth",
        "Regal Behemoth's last ability is a triggered mana ability. It doesn't use the stack and can't be responded to."
    );
    supported("Regal Behemoth");
    // Regal Behemoth: "Whenever you tap a land for mana while you're the monarch, add an
    // additional one mana of any color." Ten Plains pay a white X of 20 while P0 is the
    // monarch (each adds {W} and another white mana), and of 10 otherwise.
    for monarch in [true, false] {
        let (mut t, atalya) = atalya_with_plains(10);
        t.battlefield(P0, "Regal Behemoth");
        if monarch {
            t.g.monarch = Some(P0);
        }
        let most: i64 = if monarch { 20 } else { 10 };
        assert!(!atalya_gains(&mut t, atalya, most + 1), "monarch {monarch}");
        assert_eq!(untapped(&t, "Plains"), 10);
        assert!(atalya_gains(&mut t, atalya, most), "monarch {monarch}");
        t.resolve_all();
        assert_eq!(t.life(P0), 20 + most as i32);
        assert_eq!(untapped(&t, "Plains"), 0);
    }
}

// --- Every payment, tried one by one -----------------------------------------------------------

/// A pool of mana a set of mana abilities could make (each unit's type and whether it's snow
/// mana), with the life their costs take and the damage they deal.
type Made = (Vec<(ManaType, bool)>, u32, u32);

/// Each way a source's units could turn out: each run of its units of one type all of one
/// type.
fn unit_choices(s: &ManaSource) -> Vec<Vec<ManaType>> {
    let mut out: Vec<Vec<ManaType>> = vec![vec![]];
    let mut i = 0;
    while i < s.units.len() {
        let len = s
            .one_type
            .iter()
            .find(|r| r.start == i)
            .map_or(1, |r| r.len);
        assert!(s.units[i..i + len].iter().all(|u| *u == s.units[i]));
        out = out
            .iter()
            .flat_map(|r| {
                s.units[i].iter().map(move |t| {
                    let mut r = r.clone();
                    r.extend(vec![*t; len]);
                    r
                })
            })
            .collect();
        i += len;
    }
    out
}

/// Every pool of mana P0's mana abilities could make together (no two that conflict).
fn every_pool(g: &Game) -> HashSet<Made> {
    let sources = mana_sources(g, P0, None);
    let mut objs: Vec<ObjectId> = vec![];
    for s in &sources {
        if !objs.contains(&s.obj) {
            objs.push(s.obj);
        }
    }
    let mut pools: HashSet<Made> = HashSet::from([(vec![], 0, 0)]);
    for o in objs {
        let srcs: Vec<&ManaSource> = sources.iter().filter(|s| s.obj == o).collect();
        // Each set of this permanent's abilities that can be activated together.
        let mut options: Vec<Made> = vec![(vec![], 0, 0)];
        for mask in 1u32..(1 << srcs.len()) {
            let pick: Vec<&ManaSource> = (0..srcs.len())
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| srcs[i])
                .collect();
            if pick
                .iter()
                .enumerate()
                .any(|(i, a)| pick[i + 1..].iter().any(|b| a.conflicts_with(b)))
            {
                continue;
            }
            let mut partial: Vec<Made> = vec![(vec![], 0, 0)];
            for s in pick {
                let snow = g.obj(s.obj).chars.has_supertype(Supertype::Snow);
                let choices = unit_choices(s);
                partial = partial
                    .iter()
                    .flat_map(|(m, life, dmg)| {
                        choices.iter().map(move |c| {
                            let mut m = m.clone();
                            m.extend(c.iter().map(|t| (*t, snow)));
                            (m, life + s.life, dmg + s.damage)
                        })
                    })
                    .collect();
            }
            options.extend(partial);
        }
        pools = pools
            .iter()
            .flat_map(|(m, life, dmg)| {
                options.iter().map(move |(add, l, d)| {
                    let mut m = m.clone();
                    m.extend(add.iter().copied());
                    m.sort();
                    (m, life + l, dmg + d)
                })
            })
            .collect();
    }
    pools
}

/// Whether some pool of mana P0's mana abilities could make pays `cost` (with the mana
/// already in P0's pool, and the life left after the abilities' costs and damage for
/// Phyrexian mana).
fn some_pool_pays(g: &Game, cost: &ManaCost, spend: &SpendContext) -> bool {
    let life = g.player(P0).life.max(0) as u32;
    let floating = &g.player(P0).mana_pool.mana;
    every_pool(g).iter().any(|(made, l, d)| {
        let mut pool = floating.clone();
        pool.extend(made.iter().map(|(t, snow)| {
            let mut m = Mana::new(*t);
            m.snow = *snow;
            m
        }));
        *l <= life && find_payment(&pool, cost, spend, life.saturating_sub(l + d)).is_some()
    })
}

#[test]
fn the_planned_payment_of_an_x_of_colors_is_found_whenever_one_exists() {
    cr!("107.3a", "601.2g", "601.2h");
    // Random boards of up to eight mana sources (lands, dual lands, snow lands, mana
    // creatures, Gilded Lotus, painful and life-costing sources, Gauntlet of Power, Mana
    // Reflection, Chromatic Lantern, Prismatic Omen, Manascape Refractor), and random costs
    // "{X}" plus another symbol with an X that only white, black, black and/or red, red or
    // blue mana may pay, or one mana of each color: the payment planner finds a payment
    // exactly when trying every set of mana abilities, with every choice of their mana,
    // finds one; and the planned payment is then made.
    const SOURCES: &[&str] = &[
        "Plains",
        "Plains",
        "Plains",
        "Island",
        "Swamp",
        "Swamp",
        "Mountain",
        "Forest",
        "Wastes",
        "Snow-Covered Plains",
        "Snow-Covered Swamp",
        "Scrubland",
        "Badlands",
        "Plateau",
        "Underground Sea",
        "City of Brass",
        "Birds of Paradise",
        "Avacyn's Pilgrim",
        "Llanowar Elves",
        "Gilded Lotus",
        "Sol Ring",
        "Lotus Petal",
        "Ancient Tomb",
        "Mana Confluence",
    ];
    const EFFECTS: &[&str] = &[
        "Chromatic Lantern",
        "Prismatic Omen",
        "Gauntlet of Power",
        "Manascape Refractor",
        "Mana Reflection",
    ];
    const OTHER: &[&str] = &[
        "", "{W}", "{B}", "{R}", "{2}", "{1}", "{W}{B}", "{2/B}", "{W/P}", "{B/R}", "{S}", "{C}",
        "{W/U}", "{B}{B}", "{1}{W}",
    ];
    for name in SOURCES.iter().chain(EFFECTS) {
        supported(name);
    }
    let colors = |cs: &[Color]| {
        let mut set = ColorSet::NONE;
        for c in cs {
            set.insert(*c);
        }
        set
    };
    let x_kinds = [
        (colors(&[Color::White]), false),
        (colors(&[Color::Black]), false),
        (colors(&[Color::Black, Color::Red]), false),
        (colors(&[Color::Red]), false),
        (ColorSet::ALL, true),
        (colors(&[Color::Blue]), false),
    ];
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    let mut payable = 0;
    for trial in 0..150 {
        let mut t = TestGame::new(2);
        let mut board = vec![];
        for _ in 0..rng.gen_range(1..=8) {
            let name = SOURCES[rng.gen_range(0..SOURCES.len())];
            t.battlefield(P0, name);
            board.push(name.to_string());
        }
        if rng.gen_bool(0.5) {
            let name = EFFECTS[rng.gen_range(0..EFFECTS.len())];
            let who = if rng.gen_bool(0.8) { P0 } else { P1 };
            let id = t.battlefield(who, name);
            let c = Color::ALL[rng.gen_range(0..5)];
            if name == "Gauntlet of Power" {
                t.g.objects[id.0 as usize].choices.color = Some(c);
                // Set directly, not chosen as it enters: recomputed as the game would (its
                // "+1/+1" for creatures of that color; the layers comparison reads the board).
                t.g.recompute();
            }
            board.push(format!("{name} ({who:?}, {c:?})"));
        }
        if rng.gen_bool(0.2) {
            let ty = [ManaType::W, ManaType::B, ManaType::R, ManaType::C][rng.gen_range(0..4)];
            t.g.players[0].mana_pool.add_type(ty, 1);
            board.push(format!("{ty:?} in the pool"));
        }
        t.settle();
        let text = format!("{{X}}{}", OTHER[rng.gen_range(0..OTHER.len())]);
        let x = rng.gen_range(0..=6u32);
        let (colors, distinct) = x_kinds[rng.gen_range(0..x_kinds.len())];
        let cost = ManaCost::parse(&text).unwrap().with_x(x);
        let spend = SpendContext {
            is_ability: true,
            has_x: true,
            x_spend: Some(XSpend {
                amount: x,
                colors,
                distinct,
            }),
            ..Default::default()
        };
        let exists = some_pool_pays(&t.g, &cost, &spend);
        let start = Instant::now();
        let planned = plan_payment(&t.g, P0, &cost, &spend, None).is_some();
        assert!(start.elapsed() < FAST, "trial {trial}");
        assert_eq!(
            planned, exists,
            "trial {trial}: {board:?}, {text} with X = {x} of {colors:?} (distinct: {distinct})"
        );
        let mut g = t.g.clone();
        assert_eq!(
            pay_mana(&mut g, P0, &cost, &spend, None).is_some(),
            planned,
            "trial {trial}: {board:?}, {text} with X = {x} of {colors:?}: paid as planned"
        );
        payable += exists as usize;
    }
    // Both kinds of cost are among them.
    assert!((40..110).contains(&payable), "{payable} payable");
}
