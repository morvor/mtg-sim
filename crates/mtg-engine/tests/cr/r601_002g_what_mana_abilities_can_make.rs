//! CR 601.2g, 605.3a: a payment is planned with the mana abilities that may be activated for it,
//! each making what it can make: one that may be activated only at certain times (Vivi Ornitier)
//! then only, "two mana of different colors" (Firemind Vessel) never as two of one color, and all
//! the mana of an ability whose options make different amounts (Adarkar Unicorn) or that counts a
//! counter it puts on its source first (Empowered Autogenerator). (Found by the review of item
//! engine-fixes-dec23, which compared what the planner thought every mana ability could make with
//! what it made: until then a payment with Vivi's mana on another player's turn, or {U}{U} from
//! the Vessel, was planned and then failed, and the mana the others make wasn't all counted.)
//! Mana a triggered mana ability adds is planned as its own source's (CR 106.3): the plan took it
//! for the tapped permanent's, with that permanent's restrictions, and so offered Imperiosaur for
//! mana a Wild Growth made, and didn't find Kinnan's for Myr Superion.

use mtg_engine::card::card;
use mtg_engine::decision::{Action, Answer};
use mtg_engine::mana::{ManaCost, ManaType, SpendContext};
use mtg_engine::mana_abilities::{pay_mana, plan_payment};
use mtg_engine::object::{CastMethod, Zone};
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
    cr!("602.1b", "602.5", "602.5e", "601.2g", "605.3a");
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
    // "Activate only as an instant" (Lion's Eye Diamond, Rhystic Cave): not while a cost is
    // being paid. (A custom card: the engine plans no payment with those cards' abilities.)
    let relic = |text: &str| {
        let c = crate::r506_common::custom_card("Instant Relic", "Artifact", None, text);
        let mut t = TestGame::new(2);
        t.custom(P0, c, Zone::Battlefield);
        t
    };
    check(&relic("{T}: Add {C}."), &["{1}"], &["{2}"]);
    let instant = relic("{T}: Add {C}. Activate only as an instant.");
    check(&instant, &[], &["{1}"]);
}

#[test]
fn an_offer_taken_for_a_payment_leaves_the_types_planned_for_another() {
    // Channel: "Until end of turn, any time you could activate a mana ability, you may pay 1 life.
    // If you do, add {C}." Taken for a cost paid while the mana of another payment is made (the
    // types planned for that mana are in `mana_hint`), it leaves that plan alone.
    cr!("116.2c", "601.2g", "605.3a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 2);
    let channel = t.hand(P0, "Channel");
    t.cast(P0, channel).go();
    t.resolve_all();
    let planned = Some(vec![ManaType::U]);
    t.g.mana_hint = planned.clone();
    assert!(pays(&mut t, "{2}"));
    assert_eq!(t.life(P0), 18);
    assert_eq!(t.g.mana_hint, planned);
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
fn a_land_that_leaves_as_it_makes_mana_is_used_last_and_once() {
    cr!("601.2g", "605.3a", "605.3b", "118.3", "602.5b");
    let last_counter = |t: &mut TestGame, land: ObjectId, kind: &str, n: u32| {
        t.g.objects[land.0 as usize].counters.clear();
        t.g.add_counters(Entity::Object(land), kind, n, None);
        t.g.objects[land.0 as usize].tapped = false;
        t.settle();
    };
    // Peat Bog: "{T}, Remove a depletion counter from this land: Add {B}{B}. If there are no
    // depletion counters on this land, sacrifice it." It's one of the lands Temple of the False
    // God needs: "{T}: Add {C}{C}. Activate only if you control five or more lands."
    let mut t = TestGame::new(2);
    let bog = put(&mut t, P0, "Peat Bog");
    put(&mut t, P0, "Temple of the False God");
    t.lands(P0, "Swamp", 2);
    last_counter(&mut t, bog, "depletion", 1);
    check(&t, &["{B}{B}{B}{B}"], &["{C}"]);
    t.lands(P0, "Swamp", 1);
    check(
        &t,
        &["{C}{C}{B}{B}{B}{B}{B}"],
        &["{C}{C}{B}{B}{B}{B}{B}{B}"],
    );
    // Gemstone Mine ("{T}, Remove a mining counter from this land: Add one mana of any color. If
    // there are no mining counters on this land, sacrifice it.") is sacrificed to Squandered
    // Resources ("Sacrifice a land: Add one mana of any type the sacrificed land could
    // produce.") once it's tapped, unless its last counter made that mana.
    let mut t = TestGame::new(2);
    put(&mut t, P0, "Squandered Resources");
    let mine = put(&mut t, P0, "Gemstone Mine");
    last_counter(&mut t, mine, "mining", 2);
    check(&t, &["{W}{U}"], &["{W}{U}{B}"]);
    last_counter(&mut t, mine, "mining", 1);
    check(&t, &["{W}"], &["{W}{U}"]);
}

#[test]
fn a_mana_ability_that_exiles_its_source_pays_as_a_last_resort() {
    cr!("601.2g", "605.3a", "118.3", "113.6m");
    interp!("never-exerted-for-mana-automatically");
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
    // Elvish Spirit Guide's "Exile this card from your hand: Add {G}" can't be activated while
    // it's on the battlefield (CR 113.6m).
    let mut t = TestGame::new(2);
    put(&mut t, P0, "Elvish Spirit Guide");
    check(&t, &[], &["{G}", "{1}"]);
}

/// Whether casting `card` from P0's hand is one of the legal actions.
fn offered(t: &mut TestGame, card: ObjectId) -> bool {
    t.g.recompute();
    t.g.legal_actions(P0).contains(&Action::Cast {
        card,
        method: CastMethod::Normal,
    })
}

#[test]
fn a_permanent_is_exerted_for_mana_only_by_its_player() {
    // Oasis Ritualist: "{T}: Add one mana of any color. / {T}, Exert this creature: Add two
    // mana of any one color."
    cr!("601.2g", "605.3a", "701.43a");
    interp!("never-exerted-for-mana-automatically");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let druid = put(&mut t, P0, "Oasis Ritualist");
    // Its first ability pays, the second never does.
    check(&t, &["{B}", "{G}", "{1}"], &["{B}{B}", "{1}{G}", "{2}"]);
    let bears = t.hand(P0, "Grizzly Bears");
    assert!(!offered(&mut t, bears));
    assert!(t.cast(P0, bears).try_go().is_err());
    assert!(t.in_hand(P0, "Grizzly Bears"));
    assert!(!t.g.obj(druid).tapped && !t.g.obj(druid).exerted);
    // Once its controller has activated it, with priority, the mana pays.
    // (White, blue, black, red, green.)
    t.answer(P0, DecisionKind::Option, Answer::Index(4));
    t.activate(P0, druid, 1, &[]).unwrap();
    assert!(t.g.obj(druid).exerted);
    assert_eq!(pool(&t), [ManaType::G, ManaType::G]);
    assert!(offered(&mut t, bears));
    t.cast(P0, bears).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);

    // Arena of Glory: "{T}: Add {R}. / {R}, {T}, Exert this land: Add {R}{R}. If any of that
    // mana is spent on a creature spell, it gains haste until end of turn."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let arena = put(&mut t, P0, "Arena of Glory");
    let mountains = t.lands(P0, "Mountain", 2);
    // Three mana with the three lands tapped, not four with the Arena exerted.
    check(&t, &["{R}{R}{R}"], &["{R}{R}{R}{R}", "{3}{R}"]);
    let giant = t.hand(P0, "Hill Giant");
    assert!(!offered(&mut t, giant));
    let piker = t.hand(P0, "Goblin Piker");
    assert!(offered(&mut t, piker));
    t.activate(P0, arena, 1, &[]).unwrap();
    assert!(t.g.obj(arena).exerted);
    let tapped = mountains.iter().filter(|m| t.g.obj(**m).tapped).count();
    assert_eq!(tapped, 1);
    // {R}{R} and a Mountain: the Piker with the Arena's mana, still not the Giant ({3}{R}).
    assert!(offered(&mut t, piker) && !offered(&mut t, giant));
    t.lands(P0, "Mountain", 1);
    assert!(offered(&mut t, giant));
    t.cast(P0, giant).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
}

/// Whether P0 can cast `name` from their hand with the mana their permanents make: it's then one
/// of the legal actions.
fn castable(t: &mut TestGame, name: &str) -> bool {
    let c = card(name);
    let gaps = c.unsupported_text();
    assert!(c.is_fully_supported(), "{name}: unsupported {gaps:?}");
    let card = t.hand(P0, name);
    let offered = t.g.legal_actions(P0).contains(&Action::Cast {
        card,
        method: CastMethod::Normal,
    });
    let cast = t.cast(P0, card).try_go().is_ok();
    assert!(offered || !cast, "{name}");
    cast
}

#[test]
fn mana_a_trigger_adds_is_its_own_sources() {
    cr!("106.3", "106.6", "107.4h", "601.2g", "605.4a");
    ruling!(
        "Imperiosaur",
        "that additional mana is produced by the source of the triggered mana ability, not by that basic land."
    );
    ruling!(
        "Myr Superion",
        "Myr Superion can be cast only with mana produced by the abilities of one or more creatures on the battlefield"
    );
    ruling!(
        "Kinnan, Bonder Prodigy",
        "The additional mana is produced by Kinnan, not by the nonland permanent that you tapped for mana."
    );
    ruling!(
        "Kinnan, Bonder Prodigy",
        "The additional mana Kinnan produces won’t have any restrictions or riders."
    );
    ruling!(
        "Heartbeat of Spring",
        "It just produces one mana of the appropriate type, with no restrictions or riders."
    );
    // Imperiosaur, {2}{G}{G}: "Spend only mana produced by basic lands to cast this spell." Wild
    // Growth: "Whenever enchanted land is tapped for mana, its controller adds an additional {G}."
    for forests in [3, 4] {
        let mut t = TestGame::new(2);
        let growth = put(&mut t, P0, "Wild Growth");
        let lands = t.lands(P0, "Forest", forests);
        assert!(t.g.attach(growth, Entity::Object(lands[0])));
        t.settle();
        assert_eq!(castable(&mut t, "Imperiosaur"), forests == 4);
    }
    // Myr Superion, {2}: "Spend only mana produced by creatures to cast this spell." Mind Stone:
    // "{T}: Add {C}." Kinnan: "Whenever you tap a nonland permanent for mana, add one mana of any
    // type that permanent produced."
    let mut t = TestGame::new(2);
    put(&mut t, P0, "Kinnan, Bonder Prodigy");
    for stones in [1, 2] {
        put(&mut t, P0, "Mind Stone");
        assert_eq!(castable(&mut t, "Myr Superion"), stones == 2);
    }
    // Vedalken Engineer: "{T}: Add two mana of any one color. Spend this mana only to cast artifact
    // spells or activate abilities of artifacts." Ancient Ziggurat: "{T}: Add one mana of any
    // color. Spend this mana only to cast a creature spell."
    for (source, extra) in [
        ("Vedalken Engineer", "Kinnan, Bonder Prodigy"),
        ("Ancient Ziggurat", "Heartbeat of Spring"),
    ] {
        let mut t = TestGame::new(2);
        put(&mut t, P0, source);
        assert!(!castable(&mut t, "Opt"), "{source}");
        put(&mut t, P0, extra);
        assert!(!castable(&mut t, "Divination"), "{source}, {extra}");
        assert!(castable(&mut t, "Opt"), "{source}, {extra}");
    }
    // {S} is paid with mana from a snow source: Glittering Frost ("Enchanted land is snow. Whenever
    // enchanted land is tapped for mana, its controller adds an additional one mana of any color.")
    // is one, Heartbeat of Spring isn't.
    let mut t = TestGame::new(2);
    put(&mut t, P0, "Snow-Covered Forest");
    put(&mut t, P1, "Heartbeat of Spring");
    check(&t, &["{S}{G}", "{1}{S}"], &["{S}{S}"]);
    let mut t = TestGame::new(2);
    let frost = put(&mut t, P0, "Glittering Frost");
    let forest = put(&mut t, P0, "Forest");
    assert!(t.g.attach(frost, Entity::Object(forest)));
    t.settle();
    check(&t, &["{S}{S}", "{S}{U}"], &["{S}{S}{S}", "{U}{U}"]);
}
