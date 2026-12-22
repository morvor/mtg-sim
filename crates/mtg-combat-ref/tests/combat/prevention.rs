//! Combat damage under prevention and replacement effects (510.2, 120.4b, 614, 615, 616,
//! 702.16e): protection, "prevent all combat damage", shields, doubling and "plus N", the
//! order the affected player chooses, and the results that follow the damage dealt.

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

fn prevent(sources: Filter, to: Targets) -> Effect {
    Effect::PreventDamage { sources, to }
}

fn shield(to: Target, amount: u32) -> Effect {
    Effect::PreventionShield { to, amount }
}

fn double(sources: Filter, to: Targets, factor: u32) -> Effect {
    Effect::MultiplyDamage {
        sources,
        to,
        factor,
    }
}

/// The damage-effects choices a step made.
fn choices(r: &StepResult) -> Vec<&DamageEffectsRequest> {
    r.damage_effects.iter().map(|(q, _)| q).collect()
}

/// Answers like `FirstLegal`, recording each decision's index and the player who makes it.
#[derive(Default)]
struct Recorder {
    asked: Vec<(usize, PlayerId)>,
}

impl Policy for Recorder {
    fn decide(&mut self, index: usize, decision: &Decision) -> Result<Answer, String> {
        let who = match decision {
            Decision::AssignCombatDamage(r) => r.chooser,
            Decision::ApplyDamageEffects(r) => r.chooser,
        };
        self.asked.push((index, who));
        FirstLegal.decide(index, decision)
    }
}

/// 616.1: the affected player, or the controller of the affected permanent, chooses how the
/// effects apply to it, and when several players choose, they do so in APNAP order: here the
/// attacking player for their blocked creature first, then the defending player for
/// themselves and for their blocking creature.
#[test]
fn who_chooses_and_in_what_order() {
    cr!("616.1", "101.4");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3),
            creature(11, P1, 2, 2),
            creature(20, P2, 2, 4),
        ],
    );
    s.effects.push(double(Filter::Any, Targets::Any, 2));
    for t in [pm(10), pm(20), pl(P2)] {
        s.effects.push(shield(t, 1));
    }
    let c = combat(&s, &attack_p2(&[10, 11]), &block(&[(20, &[10])]));
    let mut policy = Recorder::default();
    let r = damage_step(&s, &c, DamageStep::Only, &mut policy).unwrap();
    let order: Vec<(Target, PlayerId)> = choices(&r)
        .iter()
        .map(|q| (q.recipient, q.chooser))
        .collect();
    assert_eq!(order, vec![(pm(10), P1), (pl(P2), P2), (pm(20), P2)]);
    // Each choice has two outcomes (the shield or the doubling first), so each is asked, after
    // the two damage assignments.
    assert_eq!(
        policy.asked,
        vec![(0, P1), (1, P2), (2, P1), (3, P2), (4, P2)]
    );
    // A choice with one outcome isn't asked and takes no index: all damage to 10 prevented.
    s.effects[1] = prevent(Filter::Any, Targets::Permanent(10));
    let mut policy = Recorder::default();
    let r = damage_step(&s, &c, DamageStep::Only, &mut policy).unwrap();
    assert_eq!(choices(&r)[0].outcomes.len(), 1);
    assert_eq!(policy.asked, vec![(0, P1), (1, P2), (2, P2), (3, P2)]);
}

/// 702.16e: damage from a source with the stated quality is prevented; lifelink and
/// deathtouch follow the damage dealt (none).
#[test]
fn protection_prevents_damage() {
    cr!("702.16e", "702.16j", "702.15b", "702.2b", "120.3f");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3)
                .color(Color::Red)
                .with(Ability::Lifelink)
                .with(Ability::Deathtouch),
            creature(11, P1, 2, 2),
            creature(20, P2, 2, 2).with(Ability::Protection(Filter::Color(Color::Red))),
        ],
    );
    s.players[1].protection = vec![Filter::Any];
    let c = combat(&s, &attack_p2(&[10, 11]), &block(&[(20, &[10])]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt_to(&r, pm(20)), 0);
    assert_eq!(dealt_to(&r, pl(P2)), 0);
    assert_eq!(dealt(&r, 20, pm(10)), 2);
    assert!(r.life_gained.is_empty());
    let after = apply_step(&s, &r);
    assert!(!after.permanent(20).unwrap().deathtouch_damage);
    assert_eq!(after.player(P2).unwrap().life, 20);
    // Every choice had one outcome: no decision was asked.
    assert_eq!(r.decisions.len(), 2);
    assert_eq!(choices(&r).len(), 2);
}

/// Protection prevents only damage from sources with its quality (702.16e); Daunting Defender's
/// "if a source would deal damage to a Cleric creature you control, prevent 1 of that damage"
/// applies to each source's damage separately (615.10); "can't be prevented" covers only the
/// sources it names (615.12).
#[test]
fn prevention_by_quality_and_by_amount() {
    cr!("702.16e", "615.10", "615.12");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).color(Color::Red),
            creature(11, P1, 3, 3).color(Color::Green),
            creature(12, P1, 3, 3).color(Color::Green),
            creature(20, P2, 1, 20)
                .sub("Cleric")
                .with(Ability::Protection(Filter::Color(Color::Red)))
                .with(Ability::CanBlockAdditional(2)),
        ],
    );
    s.effects.push(Effect::PreventSomeDamage {
        sources: Filter::Any,
        to: Targets::Permanents(Filter::All(vec![
            Filter::Subtype("Cleric".into()),
            Filter::ControlledBy(P2),
        ])),
        amount: 1,
    });
    let c = combat(
        &s,
        &attack_p2(&[10, 11, 12]),
        &block(&[(20, &[10, 11, 12])]),
    );
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(
        [10, 11, 12].map(|a| dealt(&r, a, pm(20))),
        [0, 2, 2],
        "{:?}",
        r.events
    );
    s.effects.push(Effect::DamageCantBePrevented {
        sources: Filter::Ids(vec![10]),
    });
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!([10, 11, 12].map(|a| dealt(&r, a, pm(20))), [3, 2, 2]);
    // A player's protection from a quality, likewise.
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).color(Color::Red),
            creature(11, P1, 3, 3).color(Color::Green),
        ],
    );
    s.players[1].protection = vec![Filter::Color(Color::Red)];
    let c = combat(&s, &attack_p2(&[10, 11]), &block(&[]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!((dealt(&r, 10, pl(P2)), dealt(&r, 11, pl(P2))), (0, 3));
}

/// Fog ("Prevent all combat damage that would be dealt this turn") and Fog Bank ("Prevent all
/// combat damage that would be dealt to and dealt by this creature"): the trample check
/// ignores the prevention, the damage is then prevented.
#[test]
fn prevent_all_combat_damage() {
    ruling!(
        "Fog Bank",
        "if it blocks a 5/5 creature with trample, that creature's controller must assign 2 of that creature's combat damage to Fog Bank and the remainder can be assigned to the defending player"
    );
    cr!("615.1a", "615.6", "510.2", "702.19b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5).with(Ability::Trample),
            creature(11, P1, 2, 2),
            creature(20, P2, 0, 2)
                .with(Ability::Defender)
                .with(Ability::Flying),
        ],
    );
    s.effects.push(prevent(Filter::Ids(vec![20]), Targets::Any));
    s.effects.push(prevent(Filter::Any, Targets::Permanent(20)));
    let c = combat(&s, &attack_p2(&[10, 11]), &block(&[(20, &[10])]));
    let req = only_request(&s, &c);
    let over = Assignment::of(&[(10, &[(pm(20), 1), (pl(P2), 4)])]);
    assert!(validate(&s, &req, &over).is_err());
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt_to(&r, pm(20)), 0);
    assert_eq!(dealt(&r, 10, pl(P2)), 3);
    assert_eq!(dealt(&r, 11, pl(P2)), 2);
    // Fog: nothing at all.
    s.effects = vec![prevent(Filter::Any, Targets::Any)];
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert!(r.events.is_empty());
}

/// 615.7: "Prevent the next 3 damage that would be dealt to [player] this turn" against two
/// sources: the player chooses which damage it prevents; what's left carries over to the
/// second combat damage step.
#[test]
fn prevention_shield() {
    cr!("615.7", "616.1", "510.4");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::Lifelink),
            creature(11, P1, 2, 2),
        ],
    );
    s.effects.push(shield(pl(P2), 3));
    let c = combat(&s, &attack_p2(&[10, 11]), &block(&[]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    let req = choices(&r)[0];
    assert_eq!((req.recipient, req.chooser), (pl(P2), P2));
    // 3 of the 4 prevented, split any way: (0,1), (1,0) and both shield leftovers are 0.
    let splits: Vec<Vec<u32>> = req.outcomes.iter().map(|o| o.dealt.clone()).collect();
    assert_eq!(splits, vec![vec![0, 1], vec![1, 0]]);
    // The policy is asked; the lifelinker's controller gains what it dealt.
    let mut policy = Scripted::new([
        Answer::AssignCombatDamage(Assignment::default()),
        Answer::ApplyDamageEffects(req.outcomes[1].clone()),
    ]);
    let r = damage_step(&s, &c, DamageStep::Only, &mut policy).unwrap();
    assert_eq!(dealt(&r, 10, pl(P2)), 1);
    assert_eq!(dealt(&r, 11, pl(P2)), 0);
    assert_eq!(r.life_gained[0].amount, 1);
    assert_eq!(policy.asked.len(), 2);

    // First strike: the shield's remainder applies in the second step.
    s.permanent_mut(10).unwrap().abilities = vec![Ability::FirstStrike];
    let all = run_combat_damage(&s, &c, &mut FirstLegal, &mut destroy_lethal).unwrap();
    assert_eq!(dealt(&all.steps[0], 10, pl(P2)), 0);
    assert_eq!(dealt(&all.steps[1], 11, pl(P2)), 1);
    assert_eq!(all.state.effects[0], shield(pl(P2), 0));
    assert_eq!(all.state.player(P2).unwrap().life, 19);
}

/// 615.7: "Once the shield has been reduced to 0, any remaining damage is dealt normally": a
/// shield used up in the first-strike step no longer applies in the second.
#[test]
fn used_up_shield() {
    cr!("615.7", "510.4");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::FirstStrike),
            creature(11, P1, 2, 2),
        ],
    );
    s.effects.push(shield(pl(P2), 2));
    let c = combat(&s, &attack_p2(&[10, 11]), &block(&[]));
    let all = run_combat_damage(&s, &c, &mut FirstLegal, &mut destroy_lethal).unwrap();
    assert_eq!(choices(&all.steps[0]).len(), 1);
    assert_eq!(dealt(&all.steps[0], 10, pl(P2)), 0);
    assert!(all.steps[1].damage_effects.is_empty());
    assert_eq!(dealt(&all.steps[1], 11, pl(P2)), 2);
    assert_eq!(all.state.player(P2).unwrap().life, 18);
}

/// Furnace of Rath and a shield: the affected player picks the order (Mending Hands example:
/// 5 damage, a 4-point shield: 2 or 6).
#[test]
fn doubling_and_prevention_order() {
    ruling!(
        "Furnace of Rath",
        "That player can either (a) prevent 4 damage first and then let Furnace of Rath double the remaining 1 damage, taking 2 damage, or (b) double the damage to 10 and then prevent 4 damage, taking 6 damage."
    );
    ruling!(
        "Dictate of the Twin Gods",
        "You can either (a) prevent 1 damage first and then let Dictate of the Twin Gods's effect double the remaining 2 damage, for a result of being dealt 4 damage, or (b) double the damage to 6 and then prevent 1 damage, for a result of being dealt 5 damage."
    );
    ruling!(
        "Fiery Emancipation",
        "If multiple replacement or prevention effects try to modify damage that would be dealt to a player or permanent, the player or the controller of the permanent chooses the order in which they apply."
    );
    cr!("616.1", "616.1e", "616.1f", "615.7", "614.1a");
    let mut s = game();
    add(&mut s, [creature(10, P1, 5, 5)]);
    s.effects.push(double(Filter::Any, Targets::Any, 2));
    s.effects.push(shield(pl(P2), 4));
    let c = combat(&s, &attack_p2(&[10]), &block(&[]));
    let req = damage_choices(
        &s,
        &[SourceAssignment {
            source: 10,
            as_though_unblocked: false,
            damage: vec![DamageAmount {
                to: pl(P2),
                amount: 5,
            }],
        }],
    )
    .unwrap();
    let results: Vec<u32> = req[0].outcomes.iter().map(|o| o.dealt[0]).collect();
    assert_eq!(results, vec![2, 6]);
    // A harness replays the damage it saw dealt.
    let mut policy = Scripted::new([Answer::AssignCombatDamage(Assignment::default())]);
    policy.dealt = vec![DealtDamage {
        source: 10,
        to: pl(P2),
        amount: 6,
    }];
    let r = damage_step(&s, &c, DamageStep::Only, &mut policy).unwrap();
    assert_eq!(dealt_to(&r, pl(P2)), 6);
    assert_eq!(r.events[0].assigned, 5);
    // Damage that isn't a legal result is refused.
    let mut policy = Scripted::new([Answer::AssignCombatDamage(Assignment::default())]);
    policy.dealt = vec![DealtDamage {
        source: 10,
        to: pl(P2),
        amount: 10,
    }];
    assert!(matches!(
        damage_step(&s, &c, DamageStep::Only, &mut policy),
        Err(CombatError::PolicyFailed(_))
    ));
}

/// Two Dictates of the Twin Gods (or Furnaces of Rath) multiply by four.
#[test]
fn two_doublers() {
    ruling!(
        "Dictate of the Twin Gods",
        "two of them will end up multiplying the damage by four"
    );
    ruling!(
        "Furnace of Rath",
        "If you have two of these on the battlefield, the damage is multiplied by 4."
    );
    cr!("614.5", "616.1f");
    let mut s = game();
    add(&mut s, [creature(10, P1, 3, 3), creature(20, P2, 2, 20)]);
    s.effects.push(double(Filter::Any, Targets::Any, 2));
    s.effects.push(double(Filter::Any, Targets::Any, 2));
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pm(20)), 12);
    assert_eq!(dealt(&r, 20, pm(10)), 8);
}

/// Fiery Emancipation (triple, sources you control) and Torbran (plus 2, red sources you
/// control, to an opponent or their permanents): damage is assigned unmodified, then each
/// part is modified as it's dealt.
#[test]
fn trample_assigns_before_modification() {
    ruling!(
        "Fiery Emancipation",
        "a 3/3 creature with trample blocked by a 2/2 creature can have 2 damage assigned to the blocking creature and 1 damage assigned to the defending player. It will then deal 6 damage to the blocking creature and 3 damage to the defending player."
    );
    ruling!(
        "Torbran, Thane of Red Fell",
        "you can assign 2 damage to the blocker and 3 damage to the defending player. These amounts are then modified to 4 and 5, respectively."
    );
    ruling!(
        "Furnace of Rath",
        "The trample rules cause damage to be divided before it is doubled."
    );
    cr!("702.19b", "510.1", "510.2", "120.4b");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 3, 3).with(Ability::Trample),
            creature(20, P2, 2, 2),
        ],
    );
    s.effects
        .push(double(Filter::ControlledBy(P1), Targets::Any, 3));
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pm(20)), 6);
    assert_eq!(dealt(&r, 10, pl(P2)), 3);
    assert_eq!(dealt(&r, 20, pm(10)), 2);

    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 5, 5)
                .color(Color::Red)
                .with(Ability::Trample),
            creature(20, P2, 2, 2),
        ],
    );
    let opponents_stuff = Targets::AnyOf(vec![
        Targets::Player(P2),
        Targets::Permanents(Filter::ControlledBy(P2)),
    ]);
    s.effects.push(Effect::AddDamage {
        sources: Filter::All(vec![Filter::Color(Color::Red), Filter::ControlledBy(P1)]),
        to: opponents_stuff,
        amount: 2,
    });
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let r = damage_step(&s, &c, DamageStep::Only, &mut FirstLegal).unwrap();
    assert_eq!(dealt(&r, 10, pm(20)), 4);
    assert_eq!(dealt(&r, 10, pl(P2)), 5);
    assert_eq!(dealt(&r, 20, pm(10)), 2);
}

/// Torbran: "If all of the damage is prevented, Torbran's effect no longer applies."
#[test]
fn nothing_to_add_to_once_prevented() {
    ruling!(
        "Torbran, Thane of Red Fell",
        "If all of the damage is prevented, Torbran's effect no longer applies."
    );
    cr!("614.7a", "615.6");
    let mut s = game();
    add(&mut s, [creature(10, P1, 2, 2).color(Color::Red)]);
    s.effects.push(Effect::AddDamage {
        sources: Filter::Color(Color::Red),
        to: Targets::Player(P2),
        amount: 2,
    });
    s.effects.push(shield(pl(P2), 2));
    let c = combat(&s, &attack_p2(&[10]), &block(&[]));
    let req = &damage_choices(
        &s,
        &[SourceAssignment {
            source: 10,
            as_though_unblocked: false,
            damage: vec![DamageAmount {
                to: pl(P2),
                amount: 2,
            }],
        }],
    )
    .unwrap()[0];
    // Shield first: nothing left to add to (0 dealt, shield used up). Torbran first: 4, then
    // 2 prevented: 2 dealt.
    let outcomes: Vec<(u32, u32)> = req
        .outcomes
        .iter()
        .map(|o| (o.dealt[0], o.shields_left[0]))
        .collect();
    assert_eq!(outcomes, vec![(0, 0), (2, 0)]);
    let _ = c;
}

/// 615.12: damage that can't be prevented isn't prevented, and shields aren't used up. Gideon
/// Jura's ruling: unpreventable damage to him, a creature planeswalker, is marked and removes
/// loyalty counters.
#[test]
fn damage_that_cant_be_prevented() {
    ruling!(
        "Gideon Jura",
        "that damage has all applicable results: specifically, the damage is marked on Gideon Jura (since he's a creature) and that damage causes that many loyalty counters to be removed from him"
    );
    cr!("615.12", "120.3c", "120.3e");
    let mut s = game();
    let mut gideon = creature(20, P2, 6, 6).also(CardType::Planeswalker);
    gideon.loyalty = 6;
    add(&mut s, [creature(10, P1, 4, 4), gideon]);
    s.effects.push(prevent(Filter::Any, Targets::Permanent(20)));
    s.effects.push(shield(pm(20), 2));
    s.effects.push(Effect::DamageCantBePrevented {
        sources: Filter::Any,
    });
    let c = combat(&s, &attack_p2(&[10]), &block(&[(20, &[10])]));
    let all = run_combat_damage(&s, &c, &mut FirstLegal, &mut |_, _| {}).unwrap();
    assert_eq!(dealt(&all.steps[0], 10, pm(20)), 4);
    let g = all.state.permanent(20).unwrap();
    assert_eq!((g.damage, g.loyalty), (4, 2));
    assert_eq!(all.state.effects[1], shield(pm(20), 2));
}

/// Infect, wither, toxic and planeswalkers follow the damage dealt after doubling.
#[test]
fn results_follow_damage_dealt() {
    cr!("120.3b", "120.3c", "120.3d", "120.3g", "510.2");
    let mut s = game();
    add(
        &mut s,
        [
            creature(10, P1, 2, 2).with(Ability::Infect),
            creature(11, P1, 1, 1).with(Ability::Wither),
            creature(12, P1, 1, 1).with(Ability::Toxic(1)),
            creature(13, P1, 2, 2),
            creature(20, P2, 1, 5),
            planeswalker(40, P2, 6),
        ],
    );
    s.effects.push(double(Filter::Any, Targets::Any, 2));
    let c = combat(
        &s,
        &attack(&[(10, pl(P2)), (11, pl(P2)), (12, pl(P2)), (13, pm(40))]),
        &block(&[(20, &[11])]),
    );
    let all = run_combat_damage(&s, &c, &mut FirstLegal, &mut |_, _| {}).unwrap();
    let p2 = all.state.player(P2).unwrap();
    // 4 poison from infect, 1 from toxic; 2 life from the toxic creature.
    assert_eq!((p2.poison, p2.life), (5, 18));
    assert_eq!(all.state.permanent(20).unwrap().toughness, 3);
    assert_eq!(all.state.permanent(40).unwrap().loyalty, 2);
}

/// 615.7: "the player ... chooses which damage the shield prevents": any split of the
/// prevented damage among simultaneous sources, as long as the shield prevents all it can.
#[test]
fn shield_split_among_sources() {
    cr!("615.7");
    let mut s = game();
    add(&mut s, [creature(10, P1, 3, 3), creature(11, P1, 3, 3)]);
    s.effects.push(shield(pl(P2), 2));
    let assigned = [10, 11].map(|source| SourceAssignment {
        source,
        as_though_unblocked: false,
        damage: vec![DamageAmount {
            to: pl(P2),
            amount: 3,
        }],
    });
    let req = &damage_choices(&s, &assigned).unwrap()[0];
    let splits: Vec<Vec<u32>> = req.outcomes.iter().map(|o| o.dealt.clone()).collect();
    assert_eq!(splits, vec![vec![1, 3], vec![2, 2], vec![3, 1]]);
    assert!(req.outcomes.iter().all(|o| o.shields_left == vec![0]));
}
