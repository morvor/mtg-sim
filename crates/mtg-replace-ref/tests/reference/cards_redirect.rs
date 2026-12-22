//! Rulings of Harm's Way: redirecting part of the damage ("the next 2 damage ... is
//! dealt to any target instead").

use crate::common::*;

/// Harm's Way, resolved with `src` as the chosen source and `to` as its target: "The next
/// 2 damage that a source of your choice would deal to you and/or permanents you control
/// this turn is dealt to any target instead."
fn harms_way(s: &mut S, eff: EffectId, src: ObjectId, to: Target) -> EffectId {
    s.eff(
        Effect::resolved(
            eff,
            None,
            P0,
            Pattern::damage(
                ObjFilter::is(src),
                RecipientFilter::either(
                    PlayerRel::You,
                    ObjFilter::any().controlled_by(PlayerRel::You),
                ),
            ),
            Action::RedirectNext { to },
        )
        .with_shield(2)
        .named("Harm's Way"),
    )
}

fn pyroclasm(s: &mut S, id: ObjectId) {
    s.add(id, P1, Zone::Stack, chars("Pyroclasm", &[Sorcery]));
}

fn shield(out: &Outcome, eff: EffectId) -> Option<u32> {
    out.effects.iter().find(|e| e.id == eff).unwrap().shield
}

#[test]
fn harms_way_redirects_two_of_simultaneous_damage_the_controller_choosing() {
    cr!("614.9", "615.7");
    ruling!("Harm's Way", "will redirect just 2 of that damage");
    ruling!(
        "Harm's Way",
        "If you like, you can choose to redirect 1 damage that would be dealt by the chosen source to each of two different recipients."
    );
    // Pyroclasm deals 2 damage to each of P0's two creatures. P0 redirects 1 of each.
    let mut s = S::new(2);
    pyroclasm(&mut s, 30);
    s.creature(11, P0, "Wall", 0, 4);
    s.creature(12, P0, "Other Wall", 0, 4);
    let hw = harms_way(&mut s, 1, 30, Target::Player(P1));
    s.step(vec![
        Event::damage(30, Target::Object(11), 2),
        Event::damage(30, Target::Object(12), 2),
    ]);
    s.script(vec![Answer::Value(OptionValue::Amount(1))]);
    let out = s.run();
    // One choice: how much of the first event's damage; the rest follows.
    assert_eq!(out.decisions.len(), 1);
    let d = &out.decisions[0];
    assert_eq!(
        (d.chooser, d.kind.clone(), d.rule.as_str()),
        (P0, DecisionKind::ShieldAmount, "614.9")
    );
    assert_eq!(
        d.options,
        vec![
            OptionValue::Amount(2),
            OptionValue::Amount(1),
            OptionValue::Amount(0)
        ]
    );
    let mut dealt = damage_dealt(&out);
    dealt.sort();
    assert_eq!(
        dealt,
        vec![
            (30, Target::Player(P1), 1),
            (30, Target::Player(P1), 1),
            (30, Target::Object(11), 1),
            (30, Target::Object(12), 1),
        ]
    );
    // All of it happened at the same time.
    assert_eq!(out.groups.len(), 1);
    assert_eq!(life(&out, P1), 18);
    assert_eq!(shield(&out, hw), Some(0));

    // The first listed choice: the first creature's 2 damage; the other is dealt 2.
    s.input.policy = Policy::FirstListed;
    let out = s.run();
    assert_eq!(out.state.obj(11).unwrap().damage, 0);
    assert_eq!(out.state.obj(12).unwrap().damage, 2);
    assert_eq!(life(&out, P1), 18);
}

#[test]
fn harms_way_damage_to_you_and_a_permanent_at_once() {
    cr!("614.9");
    ruling!(
        "Harm's Way",
        "or to you and at least one permanent you control (like Earthquake could)"
    );
    let mut s = S::new(2);
    pyroclasm(&mut s, 30);
    s.creature(11, P0, "Wall", 0, 4);
    s.creature(40, P1, "Their Bear", 2, 3);
    harms_way(&mut s, 1, 30, Target::Object(40));
    s.step(vec![
        Event::damage(30, Target::Player(P0), 2),
        Event::damage(30, Target::Object(11), 2),
        // Not "you or a permanent you control": not redirected.
        Event::damage(30, Target::Player(P1), 2),
    ]);
    let out = s.run();
    assert_eq!(life(&out, P0), 20);
    assert_eq!(out.state.obj(11).unwrap().damage, 2);
    assert_eq!(out.state.obj(40).unwrap().damage, 2);
    assert_eq!(life(&out, P1), 18);
}

#[test]
fn harms_way_leaves_a_shield_for_later_damage() {
    cr!("614.9", "615.7");
    ruling!("Harm's Way", "will redirect that damage and still have a");
    ruling!(
        "Harm's Way",
        "will apply to whatever the chosen source tries to deal damage to"
    );
    let mut s = S::new(2);
    pyroclasm(&mut s, 30);
    s.creature(31, P1, "Other Source", 2, 2);
    let hw = harms_way(&mut s, 1, 30, Target::Player(P1));
    s.step(vec![Event::damage(30, Target::Player(P0), 1)]);
    // Another source's damage isn't redirected.
    s.step(vec![Event::damage(31, Target::Player(P0), 1)]);
    // 1 of the 3 is redirected, 2 dealt to P0.
    s.step(vec![Event::damage(30, Target::Player(P0), 3)]);
    // Used up.
    s.step(vec![Event::damage(30, Target::Player(P0), 1)]);
    let out = s.run();
    assert_eq!(
        damage_dealt(&out),
        vec![
            (30, Target::Player(P1), 1),
            (31, Target::Player(P0), 1),
            (30, Target::Player(P1), 1),
            (30, Target::Player(P0), 2),
            (30, Target::Player(P0), 1),
        ]
    );
    assert!(out.decisions.is_empty());
    assert_eq!(shield(&out, hw), Some(0));
    assert_eq!((life(&out, P0), life(&out, P1)), (16, 18));
}

#[test]
fn harms_way_cant_redirect_to_a_creature_that_left() {
    cr!("614.9", "609.7b");
    ruling!("Harm's Way", "It's dealt to the original recipient.");
    let mut s = S::new(2);
    pyroclasm(&mut s, 30);
    s.add(40, P1, Zone::Graveyard, creature_chars("Gone Bear", 2, 2));
    let hw = harms_way(&mut s, 1, 30, Target::Object(40));
    s.step(vec![Event::damage(30, Target::Player(P0), 2)]);
    let out = s.run();
    assert_eq!(damage_dealt(&out), vec![(30, Target::Player(P0), 2)]);
    assert_eq!(out.applications[0].result, "no effect");
    // Nothing redirected: the shield is left whole.
    assert_eq!(shield(&out, hw), Some(2));
}

#[test]
fn harms_way_then_other_effects_on_the_redirected_damage() {
    cr!("616.2", "614.5");
    // The redirected part is damage to the new recipient: a prevention effect for P1
    // then applies to it (616.2), while Harm's Way doesn't apply again to the part left
    // with P0 (614.5).
    let mut s = S::new(2);
    pyroclasm(&mut s, 30);
    harms_way(&mut s, 1, 30, Target::Player(P1));
    s.eff(prevent_next(2, P1, Target::Player(P1), 1));
    s.step(vec![Event::damage(30, Target::Player(P0), 3)]);
    let out = s.run();
    let mut dealt = damage_dealt(&out);
    dealt.sort();
    assert_eq!(
        dealt,
        vec![(30, Target::Player(P0), 1), (30, Target::Player(P1), 1)]
    );
    assert_eq!((life(&out, P0), life(&out, P1)), (19, 19));
    assert_eq!(out.prevented[0].amount, 1);
}
