//! CR 601.2g, 605.3a: a payment is planned with the mana abilities that may be activated for it,
//! each making what it can make: one that may be activated only at certain times (Vivi Ornitier)
//! then only, "two mana of different colors" (Firemind Vessel) never as two of one color, and all
//! the mana of an ability whose options make different amounts (Adarkar Unicorn) or that counts a
//! counter it puts on its source first (Empowered Autogenerator). (Found by the review of item
//! engine-fixes-dec23, which compared what the planner thought every mana ability could make with
//! what it made: until then a payment with Vivi's mana on another player's turn, or {U}{U} from
//! the Vessel, was planned and then failed, and the mana the others make wasn't all counted.)

use mtg_engine::card::card;
use mtg_engine::decision::Answer;
use mtg_engine::mana::{ManaCost, ManaType, SpendContext};
use mtg_engine::mana_abilities::{pay_mana, plan_payment};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn put(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let c = card(name);
    let gaps = c.unsupported_text();
    assert!(c.is_fully_supported(), "{name}: unsupported {gaps:?}");
    t.battlefield(p, name)
}

fn pays(t: &mut TestGame, cost: &str) -> bool {
    let cost = ManaCost::parse(cost).unwrap();
    pay_mana(&mut t.g, P0, &cost, &SpendContext::default(), None).is_some()
}

/// Whether P0 can pay `cost` (a planned payment), and whether the payment is then made, on
/// a copy of the game: both must agree.
fn payable(t: &TestGame, cost: &str) -> bool {
    let c = ManaCost::parse(cost).unwrap();
    let spend = SpendContext::default();
    let planned = plan_payment(&t.g, P0, &c, &spend, None).is_some();
    let mut g = t.g.clone();
    let paid = pay_mana(&mut g, P0, &c, &spend, None).is_some();
    assert_eq!(planned, paid, "{cost}: planned {planned}, paid {paid}");
    planned
}

fn check(t: &TestGame, yes: &[&str], no: &[&str]) {
    for c in yes {
        assert!(payable(t, c), "{c} should be payable");
    }
    for c in no {
        assert!(!payable(t, c), "{c} shouldn't be payable");
    }
}

fn pool(t: &TestGame) -> Vec<ManaType> {
    let mana = &t.g.player(P0).mana_pool.mana;
    mana.iter().map(|m| m.ty).collect()
}

#[test]
fn a_mana_ability_is_planned_only_when_it_may_be_activated() {
    cr!("602.1b", "602.5", "601.2g", "605.3a");
    // Vivi Ornitier (0/3): "{0}: Add X mana in any combination of {U} and/or {R}, where X is
    // Vivi Ornitier's power. Activate only during your turn and only once each turn."
    let mut t = TestGame::new(2);
    let vivi = put(&mut t, P0, "Vivi Ornitier");
    t.g.add_counters(Entity::Object(vivi), "+1/+1", 2, None);
    t.set_step(P0, Step::PrecombatMain);
    check(&t, &["{U}{R}", "{R}{R}", "{2}"], &["{3}", "{G}"]);
    t.set_step(P1, Step::PrecombatMain);
    check(&t, &[], &["{U}{R}", "{1}"]);
    t.set_step(P0, Step::PrecombatMain);
    assert!(pays(&mut t, "{U}{R}"));
    check(&t, &[], &["{1}"]);
    // Lavinia, Foil to Conspiracy: "{T}: Add {C}{C}. Activate only during an opponent's turn."
    let mut t = TestGame::new(2);
    put(&mut t, P0, "Lavinia, Foil to Conspiracy");
    t.set_step(P0, Step::PrecombatMain);
    check(&t, &[], &["{1}"]);
    t.set_step(P1, Step::PrecombatMain);
    check(&t, &["{C}{C}"], &["{3}"]);
}

#[test]
fn two_mana_of_different_colors_are_never_planned_as_one_color() {
    cr!("601.2g", "605.3b", "608.2d", "106.12b");
    // Firemind Vessel: "{T}: Add two mana of different colors."
    let mut t = TestGame::new(2);
    put(&mut t, P0, "Firemind Vessel");
    let colors = ["W", "U", "B", "R", "G"];
    for a in colors {
        for b in colors {
            assert_eq!(payable(&t, &format!("{{{a}}}{{{b}}}")), a != b, "{a}{b}");
        }
    }
    check(&t, &["{2}", "{1}{G}"], &["{C}", "{3}"]);
    // The color a payment doesn't need is the player's choice, among the others: not {U}.
    // (W, B, R, G.)
    t.answer(P0, DecisionKind::Option, Answer::Index(2));
    assert!(pays(&mut t, "{U}"));
    assert_eq!(pool(&t), vec![ManaType::R]);
    // Doubled, it's two mana of each of two colors.
    let mut t = TestGame::new(2);
    put(&mut t, P0, "Mana Reflection");
    put(&mut t, P0, "Firemind Vessel");
    let no = ["{U}{U}{U}", "{W}{U}{B}", "{5}"];
    check(&t, &["{U}{U}{R}{R}", "{W}{G}{2}", "{4}"], &no);
}

#[test]
fn options_that_make_different_amounts_are_each_planned() {
    cr!("601.2g", "605.3a", "106.6", "702.24a");
    // Adarkar Unicorn: "{T}: Add {U} or {C}{U}. Spend this mana only to pay cumulative upkeep
    // costs." Illusions of Grandeur: "Cumulative upkeep {2}".
    let mut t = TestGame::new(2);
    let unicorn = put(&mut t, P0, "Adarkar Unicorn");
    let illusions = put(&mut t, P0, "Illusions of Grandeur");
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.answer_yes(P0, true);
    t.resolve();
    assert!(t.on_battlefield(illusions), "{}", t.dump_log());
    assert!(t.g.obj(unicorn).tapped);
    assert_eq!(t.counters(illusions, "age"), 1);
}

#[test]
fn a_counter_an_ability_puts_first_counts_for_its_mana() {
    cr!("601.2g", "605.3b", "608.2c");
    ruling!(
        "Empowered Autogenerator",
        "Empowered Autogenerator's activated ability is a mana ability."
    );
    // "{T}: Put a charge counter on this artifact. Add X mana of any one color, where X is the
    // number of charge counters on this artifact."
    let mut t = TestGame::new(2);
    let generator = put(&mut t, P0, "Empowered Autogenerator");
    check(&t, &["{R}", "{1}"], &["{2}", "{C}"]);
    assert_eq!(t.counters(generator, "charge"), 0);
    t.g.add_counters(Entity::Object(generator), "charge", 2, None);
    check(&t, &["{G}{G}{G}", "{1}{U}{U}"], &["{4}", "{R}{G}"]);
    // Doubling Season: "If an effect would put one or more counters on a permanent you control,
    // it puts twice that many of those counters on that permanent instead."
    put(&mut t, P0, "Doubling Season");
    check(&t, &["{G}{G}{G}{G}"], &["{5}"]);
    // Solemnity: "Counters can't be put on artifacts, creatures, enchantments, or lands."
    put(&mut t, P1, "Solemnity");
    check(&t, &["{G}{G}"], &["{3}"]);
}

#[test]
fn a_mana_ability_that_exiles_or_exerts_its_source_pays_as_a_last_resort() {
    cr!("601.2g", "605.3a", "118.3", "701.43a", "113.6m");
    // Ether: "{T}, Exile this artifact: Add {U}. When you next cast an instant or sorcery spell
    // this turn, copy that spell. You may choose new targets for the copy."
    let mut t = TestGame::new(2);
    let ether = put(&mut t, P0, "Ether");
    check(&t, &["{U}"], &["{U}{U}", "{R}"]);
    let island = put(&mut t, P0, "Island");
    assert!(pays(&mut t, "{U}"));
    assert!(t.on_battlefield(ether) && t.g.obj(island).tapped);
    assert!(pays(&mut t, "{U}"));
    assert_eq!(t.g.obj(t.g.current(ether)).zone, Zone::Exile);
    // Oasis Ritualist: "{T}: Add one mana of any color. / {T}, Exert this creature: Add two
    // mana of any one color."
    let mut t = TestGame::new(2);
    let druid = put(&mut t, P0, "Oasis Ritualist");
    check(&t, &["{B}", "{B}{B}", "{1}{G}"], &["{B}{G}", "{3}"]);
    let once = |t: &TestGame, cost: &str| {
        let mut g = t.g.clone();
        let cost = ManaCost::parse(cost).unwrap();
        assert!(pay_mana(&mut g, P0, &cost, &SpendContext::default(), None).is_some());
        g.obj(druid).exerted
    };
    assert!(!once(&t, "{B}"));
    assert!(once(&t, "{B}{B}"));
    // Elvish Spirit Guide's "Exile this card from your hand: Add {G}" can't be activated while
    // it's on the battlefield (CR 113.6m).
    let mut t = TestGame::new(2);
    put(&mut t, P0, "Elvish Spirit Guide");
    check(&t, &[], &["{G}", "{1}"]);
}
