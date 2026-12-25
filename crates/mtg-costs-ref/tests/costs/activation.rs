//! Activated abilities (CR 602.2, 602.5, 606): the activation cost as the mana cost's
//! analog, cost changes to abilities, restrictions, loyalty abilities.

use crate::helpers::*;
use mtg_costs_ref::*;
use mtg_data::{cr, cr_example, ruling};

fn creature_ability_reducer(
    id: u32,
    name: &str,
    amount: u64,
    floor: bool,
    controller: Who,
) -> Permanent {
    let scope = AbilityScope {
        source: Filter {
            controller,
            ..Filter::types(&[CardType::Creature])
        },
        ..AbilityScope::default()
    };
    static_perm(
        id,
        P0,
        name,
        &[CardType::Enchantment],
        CostEffect::abilities(
            scope,
            EffectKind::ReduceGeneric {
                amount,
                per: Count::One,
                max: None,
                floor_one: floor,
            },
        ),
    )
}

fn training_grounds(id: u32) -> Permanent {
    oracle("Training Grounds", "Activated abilities of creatures you control cost {2} less to activate. This effect can't reduce the mana in that cost to less than one mana.");
    creature_ability_reducer(id, "Training Grounds", 2, true, Who::You)
}

fn heartstone(id: u32) -> Permanent {
    oracle("Heartstone", "Activated abilities of creatures cost {1} less to activate. This effect can't reduce the mana in that cost to less than one mana.");
    creature_ability_reducer(id, "Heartstone", 1, true, Who::Any)
}

fn with_ability(mut p: Permanent, ab: ActivatedAbility) -> Permanent {
    p.abilities.push(ab);
    p
}

fn mana_ab(cost: &str) -> ActivatedAbility {
    ActivatedAbility::new(cost, CostSpec::mana(mc(cost)))
}

fn ab_cost(g: &Game, src: u32, i: usize, a: &Announcement) -> TotalCost {
    ability_total_cost(g, P0, ObjId(src), i, a, &mut Policy::First)
        .unwrap()
        .total
}

#[test]
fn activation_cost_is_the_mana_cost_analog() {
    cr_example!("602.1a", "{2}, {T}: You gain 1 life");
    cr!("602.2b", "107.5");
    let mut g = Game::two_player();
    let p = with_ability(
        artifact(20, P0, "Lifegain Rock"),
        ActivatedAbility::new("gain", CostSpec::mana(mc("{2}")).with(NonManaCost::TapSelf)),
    );
    g.add_permanent(p);
    lands(&mut g, P0, 10, &[ManaType::R, ManaType::G]);
    let out = activate(&g, P0, ObjId(20), 0, &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.total.mana.to_string(), "{2}");
    assert_eq!(out.payment.shape.tapped, vec![ObjId(20)]);
    // Already tapped: the {T} can't be paid.
    assert!(matches!(
        activate(&out.game, P0, ObjId(20), 0, &ann(), &mut Policy::First),
        Err(ActivationError::Pay(PayError::Unpayable))
    ));
}

#[test]
fn training_grounds_one_mana_floor() {
    ruling!("Training Grounds", "If an activation cost is {2}{G}, you'd have to pay only {G}. If an activation cost is {2}, though, you'd still have to pay {1}.");
    ruling!(
        "Training Grounds",
        "it won't increase the cost to include a mana payment of {1}"
    );
    ruling!("Training Grounds", "If you control Training Grounds and you activate the ability with X equal to 5, you'll have to pay only {3}{B}{B}.");
    ruling!("Training Grounds", "This is true even if the ability states that {X} must be paid with a certain color of mana, as Crimson Hellkite's ability does.");
    ruling!("Training Grounds", "Training Grounds won't affect the part of an activation cost represented by colored mana symbols or snow mana symbols.");
    cr!("602.2b", "601.2f", "118.7a");
    let mut g = Game::two_player();
    g.add_permanent(training_grounds(60));
    let mut c = creature(20, P0, "Shaman", &[Color::B], 1);
    for cost in [
        "{2}{G}",
        "{2}",
        "{R}{R}",
        "{0}",
        "{X}{B}{B}",
        "{3}{S}",
        "{2}{S}",
    ] {
        c.abilities.push(mana_ab(cost));
    }
    g.add_permanent(c);
    assert_eq!(ab_cost(&g, 20, 0, &ann()).mana.to_string(), "{G}");
    assert_eq!(ab_cost(&g, 20, 1, &ann()).mana.to_string(), "{1}");
    assert_eq!(ab_cost(&g, 20, 2, &ann()).mana.to_string(), "{R}{R}");
    assert_eq!(ab_cost(&g, 20, 3, &ann()).mana.to_string(), "{0}");
    assert_eq!(ab_cost(&g, 20, 4, &ann_x(5)).mana.to_string(), "{3}{B}{B}");
    assert_eq!(ab_cost(&g, 20, 5, &ann()).mana.to_string(), "{1}{S}");
    // The {S} is one mana of the cost (reading 2): {2}{S} goes down to {S}.
    assert_eq!(ab_cost(&g, 20, 6, &ann()).mana.to_string(), "{S}");
    // Crimson Hellkite: {X}, {T} with "Spend only red mana on X".
    oracle("Crimson Hellkite", "Spend only red mana on X.");
    let mut hk = creature(21, P0, "Crimson Hellkite", &[Color::R], 6);
    let mut ab = ActivatedAbility::new("hk", CostSpec::mana(mc("{X}")).with(NonManaCost::TapSelf));
    ab.x_colors = Some(vec![Color::R]);
    hk.abilities.push(ab);
    g.add_permanent(hk);
    let tc = ab_cost(&g, 21, 0, &ann_x(5));
    assert_eq!((tc.mana.restricted, tc.mana.generic), (3, 0));
    // An opponent's creature isn't affected.
    let mut theirs = creature(22, P1, "Theirs", &[], 1);
    theirs.abilities.push(mana_ab("{2}{G}"));
    g.add_permanent(theirs);
    let tc = ability_total_cost(&g, P1, ObjId(22), 0, &ann(), &mut Policy::First)
        .unwrap()
        .total;
    assert_eq!(tc.mana.to_string(), "{2}{G}");
}

#[test]
fn training_grounds_and_suppression_field() {
    oracle(
        "Suppression Field",
        "Activated abilities cost {2} more to activate unless they're mana abilities.",
    );
    ruling!("Training Grounds", "Since activating Urabrask's activated ability would now cost {2}{R}, Training Grounds reduces that cost back to {R}.");
    ruling!("Suppression Field", "Suppression Field’s ability doesn’t affect static abilities, triggered abilities, or mana abilities.");
    cr!("601.2f", "602.2b");
    let mut g = Game::two_player();
    g.add_permanent(static_perm(
        61,
        P1,
        "Suppression Field",
        &[CardType::Enchantment],
        CostEffect::abilities(AbilityScope::default(), more(2)),
    ));
    let mut urabrask = creature(20, P0, "Urabrask", &[Color::R], 4);
    urabrask.abilities.push(mana_ab("{R}"));
    g.add_permanent(urabrask);
    assert_eq!(ab_cost(&g, 20, 0, &ann()).mana.to_string(), "{2}{R}");
    g.add_permanent(training_grounds(60));
    assert_eq!(ab_cost(&g, 20, 0, &ann()).mana.to_string(), "{R}");
    // Mana abilities are activated while paying, unaffected.
    let mut elf = creature(21, P0, "Elf", &[Color::G], 1);
    elf.mana_abilities
        .push(ManaAbility::tap_for(&[ManaType::G]));
    let mut mana_ab =
        ActivatedAbility::new("elf-mana", CostSpec::nothing().with(NonManaCost::TapSelf));
    mana_ab.mana_ability = true;
    elf.abilities.push(mana_ab);
    g.add_permanent(elf);
    assert_eq!(
        can_begin_activation(&g, P0, ObjId(21), 0).unwrap_err(),
        ActivationError::ManaAbility
    );
    let c = card(1, "Bear", "{1}{G}", &[CardType::Creature]);
    lands(&mut g, P0, 10, &[ManaType::G]);
    assert!(can_pay(&g, &total(&g, &c, Zone::Hand, &ann()).total).unwrap());
}

#[test]
fn heartstone_rulings() {
    ruling!(
        "Heartstone",
        "It will not add a {1} to abilities with no generic mana in their activation cost."
    );
    ruling!(
        "Heartstone",
        "It will never reduce any colored mana portion of an activation cost."
    );
    ruling!("Heartstone", "Can’t reduce Snow mana costs.");
    ruling!(
        "Heartstone",
        "The cost reduction can be applied to additional costs."
    );
    cr!("601.2f", "602.2b", "107.4h");
    let mut g = Game::two_player();
    g.add_permanent(heartstone(60));
    let mut c = creature(20, P1, "Theirs", &[], 1);
    for cost in ["{G}", "{1}{G}", "{2}", "{S}{S}"] {
        c.abilities.push(mana_ab(cost));
    }
    g.add_permanent(c);
    let tc = |i: usize, g: &Game| {
        ability_total_cost(g, P1, ObjId(20), i, &ann(), &mut Policy::First)
            .unwrap()
            .total
            .mana
            .to_string()
    };
    assert_eq!(tc(0, &g), "{G}");
    assert_eq!(tc(1, &g), "{G}");
    assert_eq!(tc(2, &g), "{1}");
    assert_eq!(tc(3, &g), "{S}{S}");
    // It reduces a Suppression Field increase.
    g.add_permanent(static_perm(
        61,
        P1,
        "Suppression Field",
        &[CardType::Enchantment],
        CostEffect::abilities(AbilityScope::default(), more(2)),
    ));
    assert_eq!(tc(0, &g), "{1}{G}");
}

#[test]
fn order_of_reductions_matters_with_a_floor() {
    // CR 601.2f: "If multiple cost reductions apply, the player may apply them in any order."
    cr!("601.2f");
    let mut g = Game::two_player();
    g.add_permanent(heartstone(60));
    let mut plain = creature_ability_reducer(61, "Plain Reducer", 1, false, Who::Any);
    plain.types = vec![CardType::Artifact];
    g.add_permanent(plain);
    let mut c = creature(20, P0, "Shaman", &[], 1);
    c.abilities.push(mana_ab("{2}"));
    g.add_permanent(c);
    let all = all_ability_total_costs(&g, P0, ObjId(20), 0, &ann()).unwrap();
    let mut strs: Vec<String> = all.iter().map(|t| t.mana.to_string()).collect();
    strs.sort();
    // Heartstone first: {2} -> {1} -> {0}; the plain reduction first: {2} -> {1}, then
    // Heartstone can't go below one mana.
    assert_eq!(strs, vec!["{0}", "{1}"]);
    // The decision is offered to the policy.
    let mut p = Policy::scripted([Choice::ApplyReduction(1)]);
    let out = ability_total_cost(&g, P0, ObjId(20), 0, &ann(), &mut p).unwrap();
    assert_eq!(out.total.mana.to_string(), "{1}");
    assert_eq!(out.trace[0].decision.kind, DecisionKind::ReductionOrder);
}

#[test]
fn gloom_on_white_enchantments() {
    oracle(
        "Gloom",
        "Activated abilities of white enchantments cost {3} more to activate.",
    );
    ruling!(
        "Gloom",
        "The extra mana is not considered part of the activation cost. It is a separate cost."
    );
    cr!("601.2f", "602.2b");
    let mut g = Game::two_player();
    let scope = AbilityScope {
        source: Filter::types(&[CardType::Enchantment]).and_colors(&[Color::W]),
        ..AbilityScope::default()
    };
    g.add_permanent(static_perm(
        60,
        P1,
        "Gloom",
        &[CardType::Enchantment],
        CostEffect::abilities(scope, more(3)),
    ));
    let mut ench = Permanent::new(20, P0, "White Ench", &[CardType::Enchantment]);
    ench.colors = vec![Color::W];
    ench.abilities.push(mana_ab("{W}"));
    g.add_permanent(ench);
    assert_eq!(ab_cost(&g, 20, 0, &ann()).mana.to_string(), "{3}{W}");
}

#[test]
fn self_reducing_ability_pteramander() {
    oracle("Pteramander", "This ability costs {1} less to activate for each instant and sorcery card in your graveyard.");
    ruling!(
        "Pteramander",
        "Pteramander's activated ability can't reduce itself to less than {U} to activate."
    );
    cr!("601.2f", "602.2b");
    let mut g = Game::two_player();
    let mut ab = mana_ab("{7}{U}");
    ab.self_effects.push(CostEffect::abilities(
        AbilityScope::default(),
        EffectKind::ReduceGeneric {
            amount: 1,
            per: Count::Fixed(9),
            max: None,
            floor_one: false,
        },
    ));
    g.add_permanent(with_ability(
        creature(20, P0, "Pteramander", &[Color::U], 1),
        ab,
    ));
    assert_eq!(ab_cost(&g, 20, 0, &ann()).mana.to_string(), "{U}");
}

#[test]
fn ghostfire_blade_reduction_depends_on_the_target() {
    oracle("Ghostfire Blade", "This Equipment's equip ability costs {2} less to activate if it targets a colorless creature.");
    cr!("601.2c", "601.2f", "602.2b");
    let mut g = Game::two_player();
    let mut ab = mana_ab("{3}");
    ab.keyword = Some("Equip".into());
    ab.timing = Timing::Sorcery;
    ab.self_effects.push(CostEffect::abilities(
        AbilityScope {
            keyword: Some("Equip".into()),
            target: Some(Filter::types(&[CardType::Creature]).and_colorless(true)),
            ..AbilityScope::default()
        },
        less(2),
    ));
    g.add_permanent(with_ability(artifact(20, P0, "Ghostfire Blade"), ab));
    let colorless = creature(21, P0, "Golem", &[], 3).chars();
    let red = creature(22, P0, "Goblin", &[Color::R], 1).chars();
    let at = |c: Chars| Announcement {
        targets: vec![Target::Object(c)],
        ..ann()
    };
    assert_eq!(ab_cost(&g, 20, 0, &at(colorless)).mana.to_string(), "{1}");
    assert_eq!(ab_cost(&g, 20, 0, &at(red)).mana.to_string(), "{3}");
    // Equip is sorcery-speed.
    g.stack_empty = false;
    assert_eq!(
        can_begin_activation(&g, P0, ObjId(20), 0).unwrap_err(),
        ActivationError::Timing
    );
}

fn walker(id: u32, loyalty: u64) -> Permanent {
    let mut p = Permanent::new(id, P0, "Walker", &[CardType::Planeswalker]);
    p.counters.insert("loyalty".into(), loyalty);
    for (k, d) in [("plus1", 1), ("zero", 0), ("minus4", -4), ("minus6", -6)] {
        p.abilities.push(ActivatedAbility::new(
            k,
            CostSpec::nothing().with_loyalty(d),
        ));
    }
    p.abilities.push(ActivatedAbility::new(
        "minusX",
        CostSpec::nothing().with_loyalty_minus_x(),
    ));
    p
}

fn carth(id: u32) -> Permanent {
    oracle(
        "Carth the Lion",
        "Planeswalkers' loyalty abilities you activate cost an additional [+1] to activate.",
    );
    let scope = AbilityScope {
        source: Filter::types(&[CardType::Planeswalker]),
        activator: Who::You,
        loyalty_only: true,
        ..AbilityScope::default()
    };
    static_perm(
        id,
        P0,
        "Carth the Lion",
        &[CardType::Creature],
        CostEffect::abilities(
            scope,
            EffectKind::Increase {
                cost: CostSpec::nothing().with_loyalty(1),
                per: Count::One,
            },
        ),
    )
}

#[test]
fn carth_example_of_606_5() {
    cr_example!("606.5", "they put two loyalty counters on it");
    cr!("606.4", "606.5");
    ruling!("Carth the Lion", "If a loyalty ability normally costs [-3] to activate, you do not remove three counters from it and then put one counter on it. You remove two counters at one time when you pay the cost.");
    ruling!(
        "Carth the Lion",
        "A cost of [0] would become [+1], and a cost of [-6] would become [-5]."
    );
    ruling!(
        "Carth the Lion",
        "In total, loyalty abilities will cost an additional [+2] to activate."
    );
    let mut g = Game::two_player();
    g.add_permanent(carth(60));
    g.add_permanent(walker(20, 3));
    let out = activate(&g, P0, ObjId(20), 0, &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.total.loyalty, Some(2));
    assert_eq!(out.game.permanent(ObjId(20)).unwrap().counter("loyalty"), 5);
    let out = activate(&g, P0, ObjId(20), 2, &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.total.loyalty, Some(-3));
    assert_eq!(
        out.payment.shape.counters_removed,
        vec![(ObjId(20), "loyalty".to_string(), 3)]
    );
    assert_eq!(out.game.permanent(ObjId(20)).unwrap().counter("loyalty"), 0);
    assert_eq!(ab_cost(&g, 20, 1, &ann()).loyalty, Some(1));
    assert_eq!(ab_cost(&g, 20, 3, &ann()).loyalty, Some(-5));
    g.add_permanent(carth(61));
    assert_eq!(ab_cost(&g, 20, 1, &ann()).loyalty, Some(2));
}

#[test]
fn negative_loyalty_needs_the_counters() {
    cr!("606.6", "107.3a");
    let mut g = Game::two_player();
    g.add_permanent(walker(20, 3));
    assert_eq!(
        activate(&g, P0, ObjId(20), 2, &ann(), &mut Policy::First).unwrap_err(),
        ActivationError::NotEnoughLoyalty
    );
    assert!(activate(&g, P0, ObjId(20), 4, &ann_x(3), &mut Policy::First).is_ok());
    assert_eq!(
        activate(&g, P0, ObjId(20), 4, &ann_x(4), &mut Policy::First).unwrap_err(),
        ActivationError::NotEnoughLoyalty
    );
    // With Carth, -4 at three loyalty is -3: allowed.
    g.add_permanent(carth(60));
    assert!(activate(&g, P0, ObjId(20), 2, &ann(), &mut Policy::First).is_ok());
}

#[test]
fn loyalty_abilities_once_per_turn_at_sorcery_speed() {
    cr!("606.3");
    ruling!("Oath of Teferi", "you may activate the same ability of a planeswalker twice, or you may activate two different abilities of that planeswalker");
    ruling!("The Chain Veil", "The timing rules for when you can activate loyalty abilities apply each time; it must be your main phase and the stack must be empty.");
    let mut g = Game::two_player();
    g.add_permanent(walker(20, 3));
    let out = activate(&g, P0, ObjId(20), 0, &ann(), &mut Policy::First).unwrap();
    assert_eq!(
        can_begin_activation(&out.game, P0, ObjId(20), 1).unwrap_err(),
        ActivationError::LoyaltyAlreadyActivated
    );
    // Oath of Teferi: twice each turn.
    let mut g2 = out.game.clone();
    g2.permanent_mut(ObjId(20))
        .unwrap()
        .loyalty_activations_allowed = 2;
    let again = activate(&g2, P0, ObjId(20), 0, &ann(), &mut Policy::First).unwrap();
    assert!(can_begin_activation(&again.game, P0, ObjId(20), 1).is_err());
    // Not on an opponent's turn, not with a nonempty stack, not outside a main phase.
    for f in [
        |g: &mut Game| g.active_players = vec![P1],
        |g: &mut Game| g.stack_empty = false,
        |g: &mut Game| g.main_phase = false,
    ] {
        let mut g3 = g.clone();
        f(&mut g3);
        assert_eq!(
            can_begin_activation(&g3, P0, ObjId(20), 0).unwrap_err(),
            ActivationError::Timing
        );
    }
}

#[test]
fn eidolon_of_obstruction_adds_mana_not_loyalty() {
    oracle(
        "Eidolon of Obstruction",
        "Loyalty abilities of planeswalkers your opponents control cost {1} more to activate.",
    );
    ruling!(
        "Eidolon of Obstruction",
        "It just adds a mana component to the ability’s activation cost."
    );
    ruling!("Eidolon of Obstruction", "Loyalty abilities cost just {1} more to activate, no matter how much loyalty they cost to activate.");
    cr!("606.4", "601.2f");
    let mut g = Game::two_player();
    let scope = AbilityScope {
        source: Filter::types(&[CardType::Planeswalker]).opponents(),
        loyalty_only: true,
        ..AbilityScope::default()
    };
    g.add_permanent(static_perm(
        60,
        P1,
        "Eidolon of Obstruction",
        &[CardType::Creature],
        CostEffect::abilities(scope, more(1)),
    ));
    g.add_permanent(walker(20, 3));
    let tc = ab_cost(&g, 20, 2, &ann());
    assert_eq!(
        (tc.mana.to_string(), tc.loyalty),
        ("{1}".to_string(), Some(-4))
    );
    let tc = ab_cost(&g, 20, 0, &ann());
    assert_eq!(
        (tc.mana.to_string(), tc.loyalty),
        ("{1}".to_string(), Some(1))
    );
    assert!(activate(&g, P0, ObjId(20), 0, &ann(), &mut Policy::First).is_err());
    lands(&mut g, P0, 10, &[ManaType::C]);
    assert!(activate(&g, P0, ObjId(20), 0, &ann(), &mut Policy::First).is_ok());
}

#[test]
fn summoning_sickness_for_tap_and_untap_abilities() {
    cr!("602.5a", "302.6", "107.6");
    let mut g = Game::two_player();
    let mut c = creature(20, P0, "Prodigal", &[Color::U], 1);
    c.summoning_sick = true;
    c.abilities.push(ActivatedAbility::new(
        "ping",
        CostSpec::nothing().with(NonManaCost::TapSelf),
    ));
    c.abilities.push(ActivatedAbility::new(
        "q",
        CostSpec::nothing().with(NonManaCost::UntapSelf),
    ));
    c.abilities.push(mana_ab("{0}"));
    g.add_permanent(c);
    assert_eq!(
        can_begin_activation(&g, P0, ObjId(20), 0).unwrap_err(),
        ActivationError::SummoningSick
    );
    assert_eq!(
        can_begin_activation(&g, P0, ObjId(20), 1).unwrap_err(),
        ActivationError::SummoningSick
    );
    assert!(can_begin_activation(&g, P0, ObjId(20), 2).is_ok());
    g.permanent_mut(ObjId(20)).unwrap().haste = true;
    assert!(can_begin_activation(&g, P0, ObjId(20), 0).is_ok());
    // A noncreature artifact isn't affected.
    let mut rock = artifact(21, P0, "Rock");
    rock.summoning_sick = true;
    rock.abilities.push(ActivatedAbility::new(
        "t",
        CostSpec::nothing().with(NonManaCost::TapSelf),
    ));
    g.add_permanent(rock);
    assert!(can_begin_activation(&g, P0, ObjId(21), 0).is_ok());
    // {Q} needs the permanent tapped.
    g.permanent_mut(ObjId(20)).unwrap().tapped = false;
    assert!(matches!(
        activate(&g, P0, ObjId(20), 1, &ann(), &mut Policy::First),
        Err(ActivationError::Pay(PayError::Unpayable))
    ));
}

#[test]
fn once_each_turn_follows_the_object() {
    cr!("602.5b", "602.5c", "602.2");
    let mut g = Game::two_player();
    let mut ab = mana_ab("{0}");
    ab.key = "boast@20".into();
    ab.max_per_turn = Some(1);
    let mut c = creature(20, P0, "Boaster", &[], 1);
    c.abilities.push(ab.clone());
    // The same ability acquired from another object counts separately.
    let mut acquired = ab;
    acquired.key = "boast@99".into();
    c.abilities.push(acquired);
    g.add_permanent(c);
    let out = activate(&g, P0, ObjId(20), 0, &ann(), &mut Policy::First).unwrap();
    let mut g2 = out.game;
    assert_eq!(
        can_begin_activation(&g2, P0, ObjId(20), 0).unwrap_err(),
        ActivationError::LimitReached
    );
    assert!(can_begin_activation(&g2, P0, ObjId(20), 1).is_ok());
    // A new controller can't activate it again this turn; the old one can't at all.
    g2.permanent_mut(ObjId(20)).unwrap().controller = P1;
    assert_eq!(
        can_begin_activation(&g2, P1, ObjId(20), 0).unwrap_err(),
        ActivationError::LimitReached
    );
    assert_eq!(
        can_begin_activation(&g2, P0, ObjId(20), 1).unwrap_err(),
        ActivationError::NotController
    );
}

/// Chainer, Nightmare Adept's "Discard a card: ... Activate only once each turn", as the
/// `acquisition`-th copy of it that a permanent acquired from object 40.
fn chainers_ability(acquisition: u32) -> ActivatedAbility {
    let mut ab = ActivatedAbility::new(
        &format!("chainer/0 from 40, acquisition {acquisition}"),
        CostSpec::nothing().with(NonManaCost::Discard {
            filter: Filter::any(),
            count: 1,
        }),
    );
    ab.max_per_turn = Some(1);
    ab
}

/// A game where P0's permanent 20 became a copy of Chainer and has already activated the
/// copied ability this turn; both players have cards left to discard.
fn copied_chainer_activated() -> Game {
    oracle(
        "Chainer, Nightmare Adept",
        "Discard a card: You may cast a creature spell from your graveyard this turn. Activate only once each turn.",
    );
    let mut g = Game::two_player();
    for i in 0..3 {
        put_in_hand(
            &mut g,
            card(200 + i, "Discarded", "{1}", &[CardType::Artifact]),
        );
        let mut theirs = card(300 + i, "Discarded", "{1}", &[CardType::Artifact]);
        theirs.owner = P1;
        put_in_hand(&mut g, theirs);
    }
    g.add_permanent(with_ability(
        creature(20, P0, "Shapeshifter", &[Color::U], 1),
        chainers_ability(1),
    ));
    activate(&g, P0, ObjId(20), 0, &ann(), &mut Policy::First)
        .unwrap()
        .game
}

/// Reading 23: the ability activated, then acquired again from the same object, can be
/// activated once more, "and so on".
#[test]
fn an_ability_acquired_again_has_its_own_allowance() {
    cr!("602.5b", "602.5c");
    ruling!("Volrath, the Shapestealer", "If Volrath then becomes a copy of that same creature, you can activate that ability another time, and so on.");
    ruling!("Likeness Looter", "copying that card a second time will allow you to activate the new instance of that ability");
    ruling!("Lazav, the Multifarious", "copying that card a second time will allow you to activate the new instance of that ability");
    let mut g = copied_chainer_activated();
    for acquisition in 2..4 {
        assert_eq!(
            can_begin_activation(&g, P0, ObjId(20), 0).unwrap_err(),
            ActivationError::LimitReached
        );
        // The same permanent becomes a copy of the same object again.
        g.permanent_mut(ObjId(20)).unwrap().abilities = vec![chainers_ability(acquisition)];
        g = activate(&g, P0, ObjId(20), 0, &ann(), &mut Policy::First)
            .unwrap()
            .game;
    }
    assert_eq!(
        can_begin_activation(&g, P0, ObjId(20), 0).unwrap_err(),
        ActivationError::LimitReached
    );
}

/// Reading 23: an ability the permanent kept is the same one, whatever else it gained.
#[test]
fn an_ability_not_acquired_again_keeps_its_count() {
    cr!("602.5b", "602.5c");
    let mut g = copied_chainer_activated();
    // It gains another ability; the restricted one moves to index 1 but is the same instance.
    g.permanent_mut(ObjId(20))
        .unwrap()
        .abilities
        .insert(0, mana_ab("{0}"));
    assert!(can_begin_activation(&g, P0, ObjId(20), 0).is_ok());
    assert_eq!(
        activate(&g, P0, ObjId(20), 1, &ann(), &mut Policy::First).unwrap_err(),
        ActivationError::LimitReached
    );
}

/// Reading 23: a new controller finds the acquired ability used up, and gets the allowance of
/// an acquisition that happens afterwards.
#[test]
fn an_acquired_abilitys_count_survives_a_change_of_controller() {
    cr!("602.5b", "602.5c");
    let mut g = copied_chainer_activated();
    g.permanent_mut(ObjId(20)).unwrap().controller = P1;
    assert_eq!(
        activate(&g, P1, ObjId(20), 0, &ann(), &mut Policy::First).unwrap_err(),
        ActivationError::LimitReached
    );
    g.permanent_mut(ObjId(20)).unwrap().abilities = vec![chainers_ability(2)];
    let out = activate(&g, P1, ObjId(20), 0, &ann(), &mut Policy::First).unwrap();
    // Back under the first controller, the second acquisition is used up too.
    let mut g = out.game;
    g.permanent_mut(ObjId(20)).unwrap().controller = P0;
    assert_eq!(
        can_begin_activation(&g, P0, ObjId(20), 0).unwrap_err(),
        ActivationError::LimitReached
    );
}

#[test]
fn sacrifice_self_and_counters_as_costs() {
    cr!("602.2b", "601.2h", "118.3");
    let mut g = Game::two_player();
    let mut c = artifact(20, P0, "Clue");
    c.abilities.push(ActivatedAbility::new(
        "draw",
        CostSpec::mana(mc("{2}")).with(NonManaCost::SacrificeSelf),
    ));
    c.abilities.push(ActivatedAbility::new(
        "charge",
        CostSpec::nothing().with(NonManaCost::RemoveCountersSelf {
            kind: "charge".into(),
            count: 2,
        }),
    ));
    g.add_permanent(c);
    lands(&mut g, P0, 10, &[ManaType::U, ManaType::U]);
    assert!(activate(&g, P0, ObjId(20), 1, &ann(), &mut Policy::First).is_err());
    g.permanent_mut(ObjId(20))
        .unwrap()
        .counters
        .insert("charge".into(), 2);
    let out = activate(&g, P0, ObjId(20), 1, &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.game.permanent(ObjId(20)).unwrap().counter("charge"), 0);
    let out = activate(&g, P0, ObjId(20), 0, &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.sacrificed, vec![ObjId(20)]);
    assert!(out.game.permanent(ObjId(20)).is_none());
    assert_eq!(out.game.player(P0).unwrap().graveyard.len(), 1);
}

#[test]
fn x_not_applicable_to_an_ability_without_x() {
    cr!("107.3a");
    let mut g = Game::two_player();
    g.add_permanent(with_ability(artifact(20, P0, "Rock"), mana_ab("{1}")));
    assert_eq!(
        ability_total_cost(&g, P0, ObjId(20), 0, &ann_x(2), &mut Policy::First).unwrap_err(),
        CostError::XNotApplicable
    );
}

/// Reading 22: summoning sickness stops only a creature's own {T}/{Q} abilities; a cost that
/// taps an untapped creature (without the tap symbol) can tap a summoning-sick one, even the
/// source itself.
#[test]
fn tapping_a_creature_for_a_cost_ignores_summoning_sickness() {
    oracle(
        "Selesnya Evangel",
        "{1}, {T}, Tap an untapped creature you control: Create a 1/1 green Saproling creature token.",
    );
    ruling!("Selesnya Evangel", "You can tap any untapped creature you control, including one you haven't controlled continuously since the beginning of your most recent turn, to pay the cost of Selesnya Evangel's activated ability. You must have controlled Selesnya Evangel continuously since the beginning of your most recent turn, however.");
    oracle(
        "Llanowar Behemoth",
        "Tap an untapped creature you control: This creature gets +1/+1 until end of turn.",
    );
    ruling!("Llanowar Behemoth", "you can tap a creature (including Llanowar Behemoth itself) that hasn't been under your control since your most recent turn began to pay the cost");
    cr!("302.6", "602.5a", "107.5", "118.3");
    let mut g = Game::two_player();
    let mut evangel = creature(20, P0, "Selesnya Evangel", &[Color::G, Color::W], 1);
    evangel.abilities.push(ActivatedAbility::new(
        "saproling",
        CostSpec::mana(mc("{1}"))
            .with(NonManaCost::TapSelf)
            .with(NonManaCost::TapUntapped {
                filter: Filter::types(&[CardType::Creature]),
                count: 1,
            }),
    ));
    g.add_permanent(evangel);
    let mut new_bear = creature(21, P0, "New Bear", &[Color::G], 2);
    new_bear.summoning_sick = true;
    g.add_permanent(new_bear);
    lands(&mut g, P0, 10, &[ManaType::G]);
    let out = activate(&g, P0, ObjId(20), 0, &ann(), &mut Policy::First).unwrap();
    let mut tapped = out.payment.shape.tapped.clone();
    tapped.sort();
    assert_eq!(tapped, vec![ObjId(20), ObjId(21)]);
    // The Evangel can't also be the creature tapped for the second part of the cost.
    let mut alone = g.clone();
    alone.battlefield.retain(|p| p.id != ObjId(21));
    assert_eq!(
        activate(&alone, P0, ObjId(20), 0, &ann(), &mut Policy::First).unwrap_err(),
        ActivationError::Pay(PayError::Unpayable)
    );
    // A summoning-sick Evangel can't activate it ({T}).
    g.permanent_mut(ObjId(20)).unwrap().summoning_sick = true;
    assert_eq!(
        can_begin_activation(&g, P0, ObjId(20), 0).unwrap_err(),
        ActivationError::SummoningSick
    );
    // A summoning-sick Behemoth taps itself for its own cost.
    let mut behemoth = creature(30, P0, "Llanowar Behemoth", &[Color::G], 4);
    behemoth.summoning_sick = true;
    behemoth.abilities.push(ActivatedAbility::new(
        "pump",
        CostSpec::nothing().with(NonManaCost::TapUntapped {
            filter: Filter::types(&[CardType::Creature]),
            count: 1,
        }),
    ));
    let mut g2 = Game::two_player();
    g2.add_permanent(behemoth);
    let out = activate(&g2, P0, ObjId(30), 0, &ann(), &mut Policy::First).unwrap();
    assert_eq!(out.payment.shape.tapped, vec![ObjId(30)]);
}
