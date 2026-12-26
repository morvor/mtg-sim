//! Captain America, First Avenger: "Throw ... — {3}, Unattach an Equipment from Captain
//! America: He deals damage equal to that Equipment's mana value divided as you choose
//! among one, two, or three targets."

use mtg_engine::decision::{Agent, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::sync::{Arc, Mutex};

/// Answers as the test harness's scripted agent does, recording at each division whether
/// anything had been paid: a tapped permanent, or an Equipment attached to nothing.
struct WatchDivision {
    inner: ScriptedAgent,
    paid: Arc<Mutex<Vec<bool>>>,
}

impl Agent for WatchDivision {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        if matches!(d, Decision::Divide { .. }) {
            let paid = g
                .permanents()
                .any(|o| o.tapped || o.chars.has_subtype("Equipment") && o.attached_to.is_none());
            self.paid.lock().unwrap().push(paid);
        }
        self.inner.decide(g, p, d)
    }

    fn only_choice(&mut self, g: &Game, p: PlayerId, d: &Decision) {
        if matches!(d, Decision::Divide { .. }) {
            let paid = g
                .permanents()
                .any(|o| o.tapped || o.chars.has_subtype("Equipment") && o.attached_to.is_none());
            self.paid.lock().unwrap().push(paid);
        }
        self.inner.only_choice(g, p, d);
    }
}

/// Captain America with `equipment` attached, and {3}. Returns (Captain America, the
/// Equipment, the lands).
fn setup(t: &mut TestGame, equipment: &[&str]) -> (ObjectId, Vec<ObjectId>, Vec<ObjectId>) {
    t.set_step(P0, Step::PrecombatMain);
    let cap = t.battlefield(P0, "Captain America, First Avenger");
    let attached = equipment
        .iter()
        .map(|name| {
            let e = t.battlefield(P0, name);
            assert!(t.g.attach(e, Entity::Object(cap)));
            e
        })
        .collect();
    let lands = t.lands(P0, "Plains", 3);
    (cap, attached, lands)
}

/// The amounts divided, whether P0 was asked how or there was one way to.
fn divided_totals(t: &TestGame) -> Vec<u32> {
    t.offered()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::Divide { total, .. } => Some(total),
            _ => None,
        })
        .collect()
}

#[test]
fn the_unattached_equipments_mana_value_is_divided_among_the_targets() {
    cr!("601.2d", "601.2h");
    interp!("division-names-the-cost-payment-first");
    let mut t = TestGame::new(2);
    // Bonesplitter (mana value 1) and Loxodon Warhammer (mana value 3): the Warhammer
    // is unattached, so 3 damage is divided.
    let (cap, eq, _) = setup(&mut t, &["Bonesplitter", "Loxodon Warhammer"]);
    let (splitter, hammer) = (eq[0], eq[1]);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(a), Entity::Object(b)]);
    // Which Equipment pays the cost is said as the damage is divided.
    t.answer_choose(P0, &[Entity::Object(hammer)]);
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1, 2]));
    t.activate(P0, cap, 0, &[]).expect("activates");
    // The cost was paid: the Warhammer is unattached and stays on the battlefield.
    assert!(t.on_battlefield(hammer));
    assert_eq!(t.obj_now(hammer).attached_to, None);
    assert_eq!(t.obj_now(splitter).attached_to, Some(Entity::Object(cap)));
    // The division was announced with the Warhammer's mana value, once.
    assert_eq!(divided_totals(&t), vec![3]);
    t.resolve_all();
    assert!(t.on_battlefield(a), "1 damage");
    assert_eq!(t.obj_now(a).damage, 1);
    assert!(!t.on_battlefield(b), "2 damage");
}

#[test]
fn a_player_and_a_creature_share_the_damage() {
    cr!("601.2d");
    let mut t = TestGame::new(2);
    let (cap, _, _) = setup(&mut t, &["Loxodon Warhammer"]);
    let a = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Player(P1), Entity::Object(a)]);
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1, 2]));
    t.activate(P0, cap, 0, &[]).expect("activates");
    t.resolve_all();
    assert_eq!(t.life(P1), 19);
    assert!(!t.on_battlefield(a));
}

#[test]
fn an_amount_smaller_than_the_number_of_targets_cant_be_divided() {
    cr!("601.2d", "601.2", "734.1");
    interp!("division-names-the-cost-payment-first");
    let mut t = TestGame::new(2);
    // Bonesplitter's mana value is 1: two targets can't each be dealt at least 1, so the
    // activation is illegal and the game returns to the moment before it (the
    // Equipment stays attached, the mana isn't spent).
    let (cap, eq, lands) = setup(&mut t, &["Bonesplitter"]);
    let splitter = eq[0];
    let a = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Player(P1), Entity::Object(a)]);
    assert!(t.activate(P0, cap, 0, &[]).is_err());
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.obj_now(splitter).attached_to, Some(Entity::Object(cap)));
    assert!(lands.iter().all(|l| !t.obj_now(*l).tapped));
    assert!(divided_totals(&t).is_empty(), "no division was announced");
    // With one target, the 1 damage is dealt to it.
    t.answer_targets(P0, &[Entity::Object(a)]);
    t.activate(P0, cap, 0, &[]).expect("one target");
    assert_eq!(t.obj_now(splitter).attached_to, None);
    assert_eq!(divided_totals(&t), vec![1]);
    t.resolve_all();
    assert_eq!(t.obj_now(a).damage, 1);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn an_equipment_with_mana_value_0_leaves_nothing_to_divide() {
    cr!("601.2d", "601.2");
    interp!("division-names-the-cost-payment-first");
    let mut t = TestGame::new(2);
    // Bone Saw's mana value is 0: no target can be dealt at least 1.
    let (cap, eq, _) = setup(&mut t, &["Bone Saw"]);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    assert!(t.activate(P0, cap, 0, &[]).is_err());
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.obj_now(eq[0]).attached_to, Some(Entity::Object(cap)));
    assert_eq!(t.life(P1), 20);
}

#[test]
fn the_damage_is_divided_before_the_cost_is_paid() {
    cr!("601.2d", "601.2h", "601.5");
    interp!("division-names-the-cost-payment-first");
    let mut t = TestGame::new(2);
    let (cap, eq, _) = setup(&mut t, &["Loxodon Warhammer", "Sword of Feast and Famine"]);
    // The lands are left to pay with; P0's answers: the Warhammer (3), divided 2 and 1.
    let a = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Player(P1), Entity::Object(a)]);
    t.answer_choose(P0, &[Entity::Object(eq[0])]);
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1, 2]));
    let paid = Arc::new(Mutex::new(vec![]));
    let agent = WatchDivision {
        inner: ScriptedAgent {
            player: P0,
            script: t.script.clone(),
        },
        paid: paid.clone(),
    };
    t.g.set_agent(P0, Box::new(agent));
    t.activate(P0, cap, 0, &[]).expect("activates");
    // As the damage was divided, no land was tapped and no Equipment unattached.
    assert_eq!(*paid.lock().unwrap(), vec![false]);
    // The Equipment is chosen once, before the division, and that one is unattached.
    let asked: Vec<&str> = t
        .asked()
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { .. } => Some("equipment"),
            Decision::Divide { .. } => Some("divide"),
            _ => None,
        })
        .collect();
    assert_eq!(asked, vec!["equipment", "divide"]);
    assert_eq!(t.obj_now(eq[0]).attached_to, None);
    assert_eq!(t.obj_now(eq[1]).attached_to, Some(Entity::Object(cap)));
    t.resolve_all();
    assert_eq!(t.life(P1), 19);
    assert!(!t.on_battlefield(a));
}

#[test]
fn only_an_equipment_that_covers_the_targets_can_be_named() {
    cr!("601.2d", "601.5");
    interp!("division-names-the-cost-payment-first");
    // Two targets: Bonesplitter's 1 damage can't be divided among them, so the Warhammer it
    // is, whichever is asked for.
    let mut t = TestGame::new(2);
    let (cap, eq, _) = setup(&mut t, &["Bonesplitter", "Loxodon Warhammer"]);
    let a = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[Entity::Player(P1), Entity::Object(a)]);
    t.activate(P0, cap, 0, &[]).expect("activates");
    assert_eq!(t.obj_now(eq[0]).attached_to, Some(Entity::Object(cap)));
    assert_eq!(t.obj_now(eq[1]).attached_to, None);
    assert_eq!(divided_totals(&t), vec![3]);
}

#[test]
fn the_named_equipment_isnt_sacrificed_for_the_mana() {
    cr!("601.2g", "601.2h", "601.5");
    interp!("division-names-the-cost-payment-first");
    interp!("automatic-mana-payment");
    // {3} from a Plains and Krark-Clan Ironworks ("Sacrifice an artifact: Add {C}{C}."): the
    // Warhammer is named, so another artifact is sacrificed for the mana.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let cap = t.battlefield(P0, "Captain America, First Avenger");
    let hammer = t.battlefield(P0, "Loxodon Warhammer");
    let splitter = t.battlefield(P0, "Bonesplitter");
    for e in [hammer, splitter] {
        assert!(t.g.attach(e, Entity::Object(cap)));
    }
    t.battlefield(P0, "Krark-Clan Ironworks");
    t.lands(P0, "Plains", 1);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_choose(P0, &[Entity::Object(hammer)]);
    t.activate(P0, cap, 0, &[]).expect("activates");
    assert!(t.on_battlefield(hammer));
    assert_eq!(t.obj_now(hammer).attached_to, None);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
}

#[test]
fn captain_america_isnt_sacrificed_for_his_own_cost() {
    cr!("601.2g", "601.2h");
    interp!("automatic-mana-payment");
    // Two Plains and Phyrexian Altar ("Sacrifice a creature: Add one mana of any color."):
    // the Bears are sacrificed, since the Equipment is unattached from Captain America.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let cap = t.battlefield(P0, "Captain America, First Avenger");
    let hammer = t.battlefield(P0, "Loxodon Warhammer");
    assert!(t.g.attach(hammer, Entity::Object(cap)));
    t.battlefield(P0, "Phyrexian Altar");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Plains", 2);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.activate(P0, cap, 0, &[]).expect("activates");
    assert!(t.on_battlefield(cap));
    assert!(!t.on_battlefield(bears));
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
}
