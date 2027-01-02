//! Rulings of Vorinclex, Monstrous Raider: replacement effects that look at who puts the
//! counters, and halving rounded down.

use crate::common::*;

/// Vorinclex, Monstrous Raider: "If you would put one or more counters on a permanent or
/// player, put twice that many of each of those kinds of counters on that permanent or
/// player instead. If an opponent would put one or more counters on a permanent or
/// player, they put half that many of each of those kinds of counters on that permanent
/// or player instead, rounded down."
pub fn vorinclex(
    s: &mut S,
    eff: EffectId,
    id: ObjectId,
    controller: PlayerId,
) -> (EffectId, EffectId) {
    s.creature(id, controller, "Vorinclex, Monstrous Raider", 6, 6);
    let on = RecipientFilter::either(
        PlayerRel::Any,
        ObjFilter {
            zone: Some(Zone::Battlefield),
            ..ObjFilter::any()
        },
    );
    let a = s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::PutCounters {
            on: on.clone(),
            counter: None,
            effect_only: false,
            by: Some(PlayerRel::You),
        },
        Action::ModifyCount {
            multiply: 2,
            divide: 1,
            add: 0,
        },
    ));
    let b = s.eff(Effect::static_ability(
        eff + 1,
        id,
        controller,
        Pattern::PutCounters {
            on,
            counter: None,
            effect_only: false,
            by: Some(PlayerRel::Opponent),
        },
        Action::ModifyCount {
            multiply: 1,
            divide: 2,
            add: 0,
        },
    ));
    (a, b)
}

fn put(target: Target, counter: &str, amount: u32, by: PlayerId) -> Event {
    Event::PutCounters {
        target,
        counter: counter.into(),
        amount,
        by_effect: true,
        by: Some(by),
        parts: vec![],
    }
}

fn count(out: &Outcome, t: Target, k: &str) -> u32 {
    let m = match t {
        Target::Player(p) => &out.state.player(p).unwrap().counters,
        Target::Object(o) => &out.state.obj(o).unwrap().counters,
    };
    m.get(k).copied().unwrap_or(0)
}

#[test]
fn vorinclex_looks_at_who_puts_the_counters() {
    cr!("614.1a", "122.6");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "Vorinclex cares deeply about who is putting the counters on the permanent or player"
    );
    let mut s = S::new(2);
    vorinclex(&mut s, 1, 20, P0);
    s.creature(30, P1, "Their Bear", 2, 2);
    s.creature(31, P1, "Their Other Bear", 2, 2);
    s.creature(32, P0, "My Bear", 2, 2);
    // P0 on an opponent's creature: doubled. P1 on their own: halved, rounded down. P1
    // putting one on P0's creature: none (no event). Players: doubled and halved.
    s.step(vec![put(Target::Object(30), "+1/+1", 3, P0)]);
    s.step(vec![put(Target::Object(31), "+1/+1", 3, P1)]);
    s.step(vec![put(Target::Object(32), "+1/+1", 1, P1)]);
    s.step(vec![put(Target::Player(P1), "poison", 2, P0)]);
    s.step(vec![put(Target::Player(P0), "experience", 3, P1)]);
    let out = s.run();
    assert_eq!(count(&out, Target::Object(30), "+1/+1"), 6);
    assert_eq!(count(&out, Target::Object(31), "+1/+1"), 1);
    assert_eq!(count(&out, Target::Object(32), "+1/+1"), 0);
    assert_eq!(count(&out, Target::Player(P1), "poison"), 4);
    assert_eq!(count(&out, Target::Player(P0), "experience"), 1);
    // The halved-to-nothing counters are no event (CR 614.7a).
    assert!(out.events().iter().all(|e| !matches!(
        e,
        Event::PutCounters {
            target: Target::Object(32),
            ..
        }
    )));
}

#[test]
fn vorinclex_counters_a_permanent_enters_with() {
    cr!("122.6", "122.6a", "614.12");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "If the effect doesn't specify a player, the object's controller puts those counters on it."
    );
    // P1's creature entering with three +1/+1 and two charge counters: P1 puts them,
    // each kind is halved.
    let mut s = S::new(2);
    vorinclex(&mut s, 1, 20, P0);
    s.add(10, P1, Zone::Hand, creature_chars("Their Hydra", 0, 0));
    let Event::ZoneChange(mut z) = Event::enter(10, Zone::Hand, P1) else {
        unreachable!()
    };
    z.enter.counters.insert("+1/+1".into(), 3);
    z.enter.counters.insert("charge".into(), 2);
    s.step(vec![Event::ZoneChange(z.clone())]);
    let out = s.run();
    assert_eq!(count(&out, Target::Object(10), "+1/+1"), 1);
    assert_eq!(count(&out, Target::Object(10), "charge"), 1);

    // The effect giving the +1/+1 counters names P0 as the player putting them: those
    // are doubled, the charge counters (P1's) halved.
    let mut s = S::new(2);
    vorinclex(&mut s, 1, 20, P0);
    s.add(10, P1, Zone::Hand, creature_chars("Their Hydra", 0, 0));
    z.enter.counters_by.insert("+1/+1".into(), P0);
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    assert_eq!(count(&out, Target::Object(10), "+1/+1"), 6);
    assert_eq!(count(&out, Target::Object(10), "charge"), 1);
    assert_eq!(out.applied().len(), 2);
}

/// Only the ability that would modify the event is applicable (CR 616.1): counters an
/// opponent puts are for the second ability alone, so there is nothing to choose between,
/// and the first neither applies nor is offered, whatever a policy would answer.
#[test]
fn vorinclex_offers_only_the_ability_that_applies() {
    cr!("616.1", "616.1e", "122.6a");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "to determine which of its two last abilities applies"
    );
    ruling!(
        "Vorinclex, Monstrous Raider",
        "If the effect doesn't specify a player, the object's controller puts those counters on it."
    );
    for (putter, applies, left) in [(P1, 2, 2), (P0, 1, 10)] {
        for script in [vec![], vec![pick_effect(1)], vec![pick_effect(2)]] {
            let mut s = S::new(2);
            assert_eq!(vorinclex(&mut s, 1, 20, P0), (1, 2));
            // A permanent of the putter's entering with five counters (its controller
            // puts them), and one already on the battlefield getting five.
            s.add(10, putter, Zone::Hand, creature_chars("Hydra", 0, 0));
            s.creature(11, putter, "Bear", 2, 2);
            let Event::ZoneChange(mut z) = Event::enter(10, Zone::Hand, putter) else {
                unreachable!()
            };
            z.enter.counters.insert("+1/+1".into(), 5);
            s.step(vec![Event::ZoneChange(z)]);
            s.step(vec![put(Target::Object(11), "+1/+1", 5, putter)]);
            s.script(script);
            let out = s.run();
            assert_eq!(out.decisions, vec![]);
            // One application for each event, of that ability.
            assert_eq!(out.applied(), vec![applies, applies]);
            assert!(out.applications.iter().all(|a| a.result == "modified"));
            assert_eq!(count(&out, Target::Object(10), "+1/+1"), left);
            assert_eq!(count(&out, Target::Object(11), "+1/+1"), left);
        }
    }
}

#[test]
fn vorinclex_and_another_effect_in_the_permanents_controllers_order() {
    cr!("616.1", "616.1e", "616.1f");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "you choose the order to apply those effects, no matter who controls the sources of those effects"
    );
    // P1 puts one +1/+1 counter on their creature, with their Hardened Scales: Scales
    // then Vorinclex, (1 + 1) / 2 = 1; Vorinclex then Scales, 1 / 2 = 0 and nothing is
    // left for Scales to modify.
    for (first, n) in [(5, 1), (2, 0)] {
        let mut s = S::new(2);
        vorinclex(&mut s, 1, 20, P0);
        hardened_scales(&mut s, 5, 21, P1);
        s.creature(30, P1, "Their Bear", 2, 2);
        s.step(vec![put(Target::Object(30), "+1/+1", 1, P1)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(out.decisions[0].chooser, P1);
        assert_eq!(
            out.decisions[0].options,
            vec![OptionValue::Effect(2), OptionValue::Effect(5)]
        );
        assert_eq!(count(&out, Target::Object(30), "+1/+1"), n, "first {first}");
    }
}

#[test]
fn vorinclex_and_counters_from_damage() {
    cr!("120.3b", "120.3d");
    // Damage results: the source's controller puts the poison and -1/-1 counters. One
    // creature dealt wither damage by sources of two players gets one event with a part for
    // each (README reading 6): P0's 2 doubled, P1's 2 halved. Both abilities apply to that
    // event, so its controller orders them.
    let mut s = S::new(2);
    vorinclex(&mut s, 1, 20, P0);
    let kw = |s: &mut S, id: ObjectId, owner: PlayerId, k: &str| {
        s.creature(id, owner, k, 1, 1);
        s.obj(id).chars.keywords = vec![k.into()];
    };
    kw(&mut s, 40, P0, "infect");
    kw(&mut s, 41, P1, "infect");
    kw(&mut s, 42, P1, "wither");
    kw(&mut s, 43, P0, "wither");
    s.creature(32, P0, "My Wall", 0, 10);
    s.creature(33, P1, "Their Wall", 0, 10);
    s.step(vec![
        Event::damage(40, Target::Player(P1), 2),
        Event::damage(41, Target::Player(P0), 3),
        Event::damage(42, Target::Object(32), 3),
        Event::damage(42, Target::Object(33), 2),
        Event::damage(43, Target::Object(33), 2),
    ]);
    let out = s.run();
    assert_eq!(count(&out, Target::Player(P1), "poison"), 4);
    assert_eq!(count(&out, Target::Player(P0), "poison"), 1);
    assert_eq!(count(&out, Target::Object(32), "-1/-1"), 1);
    assert_eq!(count(&out, Target::Object(33), "-1/-1"), 5);
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(out.decisions[0].kind, DecisionKind::ApplyEffect);
    assert_eq!(out.decisions[0].chooser, P1);
}
