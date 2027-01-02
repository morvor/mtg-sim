//! "If your life total would be reduced to 0 or less, instead ... your life total becomes 3"
//! (Enduring Angel), and "your life total becomes N" with other changes of the life total in
//! the same step (CR 119.5; README reading 25).

use crate::cards_damage::{life_doubler, worship};
use crate::common::*;
use crate::cr614::breeding_pool;

const ANGEL: EffectId = 1;
const OTHER: EffectId = 2;
const SECOND: EffectId = 3;
const ME: Target = Target::Player(P0);

pub fn becomes(n: u32) -> Template {
    Template::SetLife {
        player: PlayerExpr::You,
        amount: AmountExpr::Fixed(n),
    }
}

/// Enduring Angel: "If your life total would be reduced to 0 or less, instead transform this
/// creature and your life total becomes 3. Then if this creature didn't transform this way, you
/// lose the game." (The model doesn't transform it.)
pub fn enduring_angel(s: &mut S, eff: EffectId, id: ObjectId, events: Vec<Template>) {
    s.creature(id, P0, "Enduring Angel", 3, 3);
    let pattern = Pattern::LifeReduced {
        player: PlayerRel::You,
        to: 0,
    };
    let action = Action::ReplaceWith { events };
    s.eff(Effect::static_ability(eff, id, P0, pattern, action));
}

/// P0 at `life`, with Enduring Angel and a creature with lifelink (20), and a creature of P1's
/// (30).
pub fn at(life: i64) -> S {
    let mut s = S::new(2);
    s.player(P0).life = life;
    enduring_angel(&mut s, ANGEL, 10, vec![becomes(3)]);
    s.creature(20, P0, "Lifelinker", 1, 1);
    s.obj(20).chars.keywords = vec!["lifelink".into()];
    s.creature(30, P1, "Attacker", 7, 7);
    s
}

/// Combat damage: `hit` to P0, and `linked` dealt by the creature with lifelink.
pub fn combat(hit: u32, linked: u32) -> Vec<Event> {
    let mut evs = vec![];
    if hit > 0 {
        evs.push(Event::combat_damage(30, ME, hit));
    }
    if linked > 0 {
        evs.push(Event::combat_damage(20, Target::Object(30), linked));
    }
    evs
}

pub fn lose(amount: u32) -> Event {
    Event::LoseLife {
        player: P0,
        amount,
        from_damage: false,
    }
}

pub fn gain(amount: u32) -> Event {
    Event::GainLife {
        player: P0,
        amount,
        source: None,
    }
}

/// P0's gains (positive) and losses of life.
pub fn changes(out: &Outcome) -> Vec<i64> {
    let change = |e: &Event| match e {
        Event::GainLife {
            player: P0, amount, ..
        } => Some(i64::from(*amount)),
        Event::LoseLife {
            player: P0, amount, ..
        }
        | Event::PayLife { player: P0, amount } => Some(-i64::from(*amount)),
        _ => None,
    };
    out.events().into_iter().filter_map(change).collect()
}

pub fn asked(out: &Outcome) -> Vec<Vec<OptionValue>> {
    out.decisions.iter().map(|d| d.options.clone()).collect()
}

pub fn between(ids: &[EffectId]) -> Vec<OptionValue> {
    ids.iter().map(|e| OptionValue::Effect(*e)).collect()
}

pub fn twice(pattern: Pattern) -> Effect {
    let action = Action::ModifyCount {
        multiply: 2,
        divide: 1,
        add: 0,
    };
    Effect::resolved(OTHER, None, P1, pattern, action)
}

/// Bloodletter of Aclazotz on P1's turn: "If an opponent would lose life during your turn, they
/// lose twice that much life instead."
pub fn bloodletter(s: &mut S) {
    s.eff(twice(Pattern::LoseLife {
        player: PlayerRel::Opponent,
        from_damage: None,
    }));
}

/// P1's Tainted Remedy: "If an opponent would gain life, that player loses that much life
/// instead."
pub fn tainted_remedy(s: &mut S) {
    s.bf(31, P1, chars("Tainted Remedy", &[Enchantment]));
    let pattern = Pattern::GainLife {
        player: PlayerRel::Opponent,
    };
    let loss = Template::LoseLife {
        player: PlayerExpr::EventPlayer,
        amount: AmountExpr::EventAmount,
    };
    let action = Action::ReplaceWith { events: vec![loss] };
    s.eff(Effect::static_ability(OTHER, 31, P1, pattern, action));
}

#[test]
fn enduring_angel_looks_at_all_the_damage_event_does() {
    cr!("119.5", "120.4d", "614.1a", "614.6");
    // Life, damage to P0, lifelink; whether the Angel's effect applies, what is gained and lost,
    // and the total. The first is the owner's example: 5 - 7 + 2 = 0.
    let cases: [(i64, u32, u32, bool, &[i64], i64); 8] = [
        (5, 7, 2, true, &[2, -4], 3),
        (5, 5, 0, true, &[-2], 3),
        (5, 4, 0, false, &[-4], 1),
        (5, 7, 3, false, &[3, -7], 1),
        (1, 7, 2, true, &[2], 3),
        (1, 9, 1, true, &[1, 1], 3),
        (1, 8, 6, true, &[6, -4], 3),
        (20, 0, 2, false, &[2], 22),
    ];
    for (before, hit, linked, applies, changed, total) in cases {
        let mut s = at(before);
        s.step(combat(hit, linked));
        let out = s.run();
        let case = (before, hit, linked);
        assert_eq!(life(&out, P0), total, "{case:?}");
        assert_eq!(changes(&out), changed, "{case:?}");
        let applied = if applies { vec![ANGEL] } else { vec![] };
        assert_eq!(out.applied(), applied, "{case:?}");
        // One event, with nothing for P0 to choose.
        assert_eq!(out.groups.len(), 1);
        assert_eq!(out.decisions, vec![]);
    }
}

#[test]
fn all_the_losses_of_the_step_are_replaced_once() {
    cr!("614.5", "614.6", "700.1", "119.5");
    // 3 lost, 1 lost and 2 damage, at 5 life: none of them takes it to 0 alone.
    let mut s = at(5);
    let mut step = vec![lose(3), lose(1)];
    step.extend(combat(2, 0));
    s.step(step);
    let out = s.run();
    assert_eq!(changes(&out), vec![-2]);
    assert_eq!(life(&out, P0), 3);
    let applied: Vec<_> = out
        .applications
        .iter()
        .map(|a| (a.effect, &a.event))
        .collect();
    // The effect replaced one loss of 6.
    assert_eq!(applied, vec![(ANGEL, &lose(6))]);
    // A loss of another player's, and one in the next step, are others.
    let mut s = at(5);
    let theirs = Event::LoseLife {
        player: P1,
        amount: 20,
        from_damage: false,
    };
    s.step(vec![lose(5), theirs]);
    s.step(vec![lose(2)]);
    let out = s.run();
    assert_eq!((life(&out, P0), life(&out, P1)), (1, 0));
    assert_eq!(out.applied(), vec![ANGEL]);
    s.step(vec![lose(1)]);
    assert_eq!(life(&s.run(), P0), 3);
}

#[test]
fn gains_and_losses_count_as_other_effects_leave_them() {
    cr!("119.5", "614.17", "614.5", "616.1f");
    ruling!(
        "Boon Reflection",
        "Boon Reflection will then double the amount of life that effect would cause you to gain."
    );
    // Boon Reflection: 2 life of lifelink are 4, so at 5 life 9 damage takes P0 to 0, and 8
    // doesn't. The Angel's own gain is doubled as well: at 2 life 1 is necessary, 2 are gained.
    for (before, hit, linked, changed, total) in [
        (5, 9, 2, vec![4, -6], 3),
        (5, 8, 2, vec![4, -8], 1),
        (2, 7, 0, vec![2], 4),
    ] {
        let mut s = at(before);
        life_doubler(&mut s, OTHER, 21, P0, "Boon Reflection");
        s.step(combat(hit, linked));
        let out = s.run();
        assert_eq!(changes(&out), changed);
        assert_eq!(life(&out, P0), total);
    }
    // "Players can't gain life": lifelink doesn't help, and the life total can't go up to 3.
    for (before, total) in [(5, 3), (2, 2)] {
        let mut s = at(before);
        s.restrict(Restriction {
            id: 90,
            name: "Players can't gain life.".into(),
            source: None,
            controller: P1,
            origin: Origin::Resolved,
            pattern: Pattern::GainLife {
                player: PlayerRel::Any,
            },
        });
        s.step(combat(6, 2));
        let out = s.run();
        assert_eq!(out.applied(), vec![ANGEL]);
        assert_eq!(life(&out, P0), total);
    }
}

#[test]
fn tainted_remedy_and_the_life_gained_to_get_to_three() {
    cr!("119.5", "614.5");
    ruling!(
        "Tainted Remedy",
        "If more than one replacement effect tries to apply to a life gain event"
    );
    // At 2 life: P0 would gain 1 to get to 3, and loses it instead.
    let mut s = at(2);
    tainted_remedy(&mut s);
    s.step(combat(7, 0));
    let out = s.run();
    assert_eq!(out.applied(), vec![ANGEL, OTHER]);
    assert_eq!(changes(&out), vec![-1]);
    assert_eq!(life(&out, P0), 1);
    // With 1 life of lifelink, which the Remedy makes a loss: that loss is replaced too, so the
    // Remedy has had its opportunity.
    for hit in [7, 1] {
        let mut s = at(2);
        tainted_remedy(&mut s);
        s.step(combat(hit, 1));
        let out = s.run();
        assert_eq!(out.applied(), vec![OTHER, ANGEL]);
        assert_eq!(changes(&out), vec![1]);
        assert_eq!(life(&out, P0), 3);
    }
}

#[test]
fn worship_or_enduring_angel() {
    cr!("616.1", "616.1e", "616.1f", "120.4d", "614.5");
    // At 5 life, 7 damage and 2 life of lifelink. Worship's total of 1 isn't 0 or less.
    // With 1 life lost otherwise at the same time, which Worship doesn't count, it is again.
    for (more, first, changed, total) in [
        (0, OTHER, vec![2, -6], 1),
        (0, ANGEL, vec![2, -4], 3),
        (1, OTHER, vec![2, -4], 3),
        (1, ANGEL, vec![2, -4], 3),
    ] {
        let mut s = at(5);
        worship(&mut s, OTHER, 21, P0);
        let mut step = combat(7, 2);
        if more > 0 {
            step.insert(0, lose(more));
        }
        s.step(step);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(asked(&out), vec![between(&[ANGEL, OTHER])]);
        assert_eq!(life(&out, P0), total, "{more} {first}");
        assert_eq!(changes(&out), changed);
        let mut applied = vec![first];
        if more > 0 && first == OTHER {
            applied.push(ANGEL);
        }
        assert_eq!(out.applied(), applied);
    }
}

#[test]
fn an_effect_on_losing_life_before_or_after() {
    cr!("616.1", "616.1f", "614.5", "119.5");
    // Bloodletter. At 5 life, 6 lost: the Angel first, and the 2 life lost to get to 3 are
    // doubled; Bloodletter first, and it has had its opportunity.
    for (first, changed, total) in [(ANGEL, vec![-4], 1), (OTHER, vec![-2], 3)] {
        let mut s = at(5);
        bloodletter(&mut s);
        s.step(vec![lose(6)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(asked(&out), vec![between(&[ANGEL, OTHER])]);
        assert_eq!(changes(&out), changed);
        assert_eq!(life(&out, P0), total);
    }
    // 2 and 1 lost: only once the 2 are doubled is the total 0 (5 - 4 - 1), and then P0 can still
    // have the 1 doubled first. Either way Bloodletter has applied to a part of what is replaced.
    for (first, replaced) in [(ANGEL, 5), (OTHER, 6)] {
        let mut s = at(5);
        bloodletter(&mut s);
        s.step(vec![lose(2), lose(1)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(asked(&out), vec![between(&[ANGEL, OTHER])]);
        assert_eq!(out.applications.last().unwrap().event, lose(replaced));
        assert_eq!(life(&out, P0), 3);
    }
    // An effect that doubles only life lost to damage: with 2 lost otherwise and 2 damage, the
    // total is 1 until it applies. What is lost otherwise is replaced with the rest.
    let mut s = at(5);
    s.eff(twice(Pattern::LoseLife {
        player: PlayerRel::Opponent,
        from_damage: Some(true),
    }));
    let mut step = vec![lose(2)];
    step.extend(combat(2, 0));
    s.step(step);
    let out = s.run();
    assert_eq!(out.applied(), vec![OTHER, ANGEL]);
    assert_eq!(out.applications.last().unwrap().event, lose(6));
    assert_eq!(changes(&out), vec![-2]);
    assert_eq!(life(&out, P0), 3);
}

#[test]
fn a_loss_replaced_by_something_else_first() {
    cr!("616.1", "616.1f", "614.6", "120.4d");
    // "If you would lose life other than from damage, you gain that much life instead" (no such
    // card). At 5 life, 2 lost and 5 damage: with the 2 gained the total is 2, and the Angel's
    // effect doesn't apply. The Angel first: the 2 life lost to get to 3 are gained instead.
    for (first, applied, total) in [(OTHER, vec![OTHER], 2), (ANGEL, vec![ANGEL, OTHER], 7)] {
        let mut s = at(5);
        let pattern = Pattern::LoseLife {
            player: PlayerRel::You,
            from_damage: Some(false),
        };
        let gains = Template::GainLife {
            player: PlayerExpr::You,
            amount: AmountExpr::EventAmount,
        };
        let action = Action::ReplaceWith {
            events: vec![gains],
        };
        s.eff(Effect::resolved(OTHER, None, P0, pattern, action));
        let mut step = vec![lose(2)];
        step.extend(combat(5, 0));
        s.step(step);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(life(&out, P0), total);
        assert_eq!(out.applied(), applied);
        assert_eq!(asked(&out), vec![between(&[ANGEL, OTHER])]);
    }
}

#[test]
fn two_enduring_angels() {
    cr!("614.5", "616.1", "616.1f");
    let both = |before, hit| {
        let mut s = at(before);
        enduring_angel(&mut s, SECOND, 11, vec![becomes(3)]);
        s.step(combat(hit, 0));
        s
    };
    // P0 chooses one; what is left takes the total to 3, so the other doesn't apply.
    let mut s = both(5, 7);
    s.script(vec![pick_effect(SECOND)]);
    let out = s.run();
    assert_eq!(asked(&out), vec![between(&[ANGEL, SECOND])]);
    assert_eq!(out.applied(), vec![SECOND]);
    assert_eq!(life(&out, P0), 3);
    // At 7 life with Bloodletter: the 4 life lost to get to 3 are doubled, which would take it to
    // -1. With one Angel it does; the other's effect replaces that loss, and Bloodletter has
    // applied to it.
    for (angels, applied, total) in [
        (1, vec![ANGEL, OTHER], -1),
        (2, vec![ANGEL, OTHER, SECOND], 3),
    ] {
        let mut s = both(7, 8);
        bloodletter(&mut s);
        if angels == 1 {
            s.input.effects.retain(|e| e.id != SECOND);
        }
        s.script(vec![pick_effect(ANGEL)]);
        let out = s.run();
        assert_eq!(out.applied(), applied);
        assert_eq!(life(&out, P0), total);
    }
}

#[test]
fn life_paid_takes_the_total_down_too() {
    cr!("119.4", "118.3b", "118.11", "614.12b");
    // 2 life paid at 2 life: the payment is replaced, and P0 gains 1.
    let mut s = at(2);
    let paid = Event::PayLife {
        player: P0,
        amount: 2,
    };
    s.step(vec![paid.clone()]);
    let out = s.run();
    assert_eq!(changes(&out), vec![1]);
    assert_eq!(out.applications[0].event, paid);
    // The cost has been paid all the same: Breeding Pool enters untapped.
    let mut s = at(2);
    breeding_pool(&mut s, OTHER, 11, P0, Zone::Hand);
    s.step(vec![Event::enter(11, Zone::Hand, P0)]);
    s.script(vec![yes()]);
    let out = s.run();
    assert_eq!(life(&out, P0), 3);
    assert!(!out.state.obj(11).unwrap().tapped);
    // At 3 life, with 1 life lost in the same step: the payment is made first and leaves 1, so
    // it isn't replaced; then the loss is.
    let mut s = at(3);
    breeding_pool(&mut s, OTHER, 11, P0, Zone::Hand);
    s.step(vec![lose(1), Event::enter(11, Zone::Hand, P0)]);
    s.script(vec![yes()]);
    let out = s.run();
    assert_eq!(changes(&out), vec![-2, 2]);
    assert_eq!(out.groups.len(), 2);
    assert_eq!(life(&out, P0), 3);
}

#[test]
fn a_life_total_of_zero_or_less_already() {
    cr!("614.1a", "119.5");
    // It can still be reduced; it isn't if more is gained than lost.
    for (before, lost, gained, total) in
        [(0, 2, 0, 3), (-4, 2, 1, 3), (-4, 2, 5, -1), (-4, 2, 2, -4)]
    {
        let mut s = at(before);
        s.step(vec![lose(lost), gain(gained)]);
        assert_eq!(life(&s.run(), P0), total, "{before} {lost} {gained}");
    }
}

#[test]
fn an_enduring_angel_that_doesnt_transform() {
    cr!("614.6", "608.2c", "104.3e");
    ruling!(
        "Enduring Angel",
        "In that situation, you will lose the game."
    );
    let mut s = at(5);
    s.input.effects.clear();
    let you = PlayerExpr::You;
    let events = vec![becomes(3), Template::LoseGame { player: you }];
    enduring_angel(&mut s, ANGEL, 11, events);
    s.step(combat(7, 2));
    let out = s.run();
    assert!(out.state.player(P0).unwrap().lost);
    assert_eq!(changes(&out), vec![2, -4]);
}

#[test]
fn a_life_total_set_with_other_changes_of_the_step() {
    cr!("119.5", "608.2c");
    // "To end up with the new total": whatever the step's order, what else it does to the life
    // total is counted. (No effect asks what becomes of the total.)
    let set = Event::SetLife {
        player: P0,
        amount: 10,
        source: None,
    };
    for i in 0..4 {
        let mut s = at(5);
        s.input.effects.clear();
        let mut step = vec![lose(4), gain(3)];
        step.extend(combat(1, 2));
        step.insert(i, set.clone());
        s.step(step);
        let out = s.run();
        // 5 - 4 + 3 - 1 + 2 = 5.
        assert_eq!(life(&out, P0), 10);
        assert_eq!(changes(&out).last(), Some(&5));
        assert_eq!(out.groups.len(), 1);
    }
    // Of two, the last one decides.
    let mut s = at(5);
    let four = Event::SetLife {
        player: P0,
        amount: 4,
        source: None,
    };
    s.step(vec![set.clone(), four]);
    assert_eq!(life(&s.run(), P0), 4);
    // With the Angel: the total would be 10, so it isn't reduced to 0 or less.
    let mut s = at(5);
    s.step(vec![set, lose(9)]);
    let out = s.run();
    assert!(out.applied().is_empty());
    // (A group's events are in no particular order.)
    assert_eq!(changes(&out), vec![14, -9]);
}

#[test]
fn json_form_of_the_pattern() {
    cr!("119.5");
    let input = r#"{
  "state": {"players": [{"id": 0, "life": 5}, {"id": 1}], "objects": []},
  "effects": [{"id": 1, "controller": 0, "origin": {"kind": "resolved"},
               "pattern": {"kind": "life_reduced", "player": "you", "to": 0},
               "action": {"kind": "replace_with", "events": [
                 {"kind": "set_life", "player": "you", "amount": {"fixed": 3}}]}}],
  "steps": [[{"kind": "lose_life", "player": 0, "amount": 7},
             {"kind": "gain_life", "player": 0, "amount": 2}]]
}"#;
    let out: serde_json::Value = serde_json::from_str(&run_json(input).unwrap()).unwrap();
    assert_eq!(
        out["groups"],
        serde_json::json!([[
            {"kind": "gain_life", "player": 0, "amount": 2, "source": null},
            {"kind": "lose_life", "player": 0, "amount": 4, "from_damage": false}
        ]])
    );
    assert_eq!(out["applications"][0]["event"]["amount"], 7);
    // Both fields can be left out.
    let short = input.replace(r#", "player": "you", "to": 0},"#, r#", "player": "you"},"#);
    assert_ne!(short, input);
    let again: serde_json::Value = serde_json::from_str(&run_json(&short).unwrap()).unwrap();
    assert_eq!(again, out);
}
