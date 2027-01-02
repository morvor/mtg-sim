//! The counters that go with a copy effect (CR 707.9e; README reading 29), where effects change
//! how many counters are put ("If an effect would put one or more counters on a permanent", CR
//! 614.16; reading 5) and where several players put some (reading 6).

use crate::cards_counters_by::vorinclex;
use crate::common::*;
use crate::mimeoplasm::{altered_ego, essence, mimeoplasm, own, renata};

/// The ids of the effects: that of Altered Ego, or of what else enters as a copy; Essence of the
/// Wild's; Renata's; Doubling Season's on counters; Hardened Scales'; Vorinclex's two; Kismet's;
/// the Mirror's.
const COPY: EffectId = 1;
const ESSENCE: EffectId = 3;
const RENATA: EffectId = 4;
const SEASON: EffectId = 6;
const SCALES: EffectId = 7;
const DOUBLE: EffectId = 8;
const HALVE: EffectId = 9;
const KISMET: EffectId = 10;
const MIRROR: EffectId = 11;

/// The Bear Altered Ego copies.
const BEAR: ObjectId = 31;

type Parts = Vec<(PlayerId, u32)>;

fn season(s: &mut S, controller: PlayerId) {
    doubling_season(s, SEASON - 1, 50, controller);
}

fn scales(s: &mut S) {
    hardened_scales(s, SCALES, 51, P0);
}

/// P1's Kismet: "Artifacts, creatures, and lands your opponents control enter tapped." And a
/// copy effect that applies only after it, P0's Mirror's (no such card): "Tapped creatures you
/// control enter as a copy of this creature."
///
/// Copy effects are chosen before the effects that change a number of counters (CR 616.1c), but
/// for one that becomes applicable later (616.1f, 616.2). With real cards: Dominion Saboteur
/// copies an Idol of False Gods with five +1/+1 counters, so that Essence of the Wild's effect
/// doesn't apply to it, as it isn't a creature. Doubling Season makes them ten counters. With
/// eight or more an Idol is a creature, and now Essence of the Wild's effect applies. No filter
/// of the reference counts counters: "tapped" is in place of "with eight or more".
fn kismet_and_mirror(s: &mut S, mirror: bool) {
    s.bf(60, P1, chars("Kismet", &[Enchantment]));
    let theirs = ObjFilter {
        types: vec![Artifact, Creature, Land],
        ..ObjFilter::any().controlled_by(PlayerRel::Opponent)
    };
    let tapped = Action::EnterTapped { tapped: true };
    s.eff(Effect::static_ability(
        KISMET,
        60,
        P1,
        Pattern::enters(theirs),
        tapped,
    ));
    if mirror {
        s.creature(61, P0, "Mirror", 4, 4);
        let mut filter = you_creature();
        filter.tapped = Some(true);
        let copy = Action::EnterAsCopy {
            of: ObjFilter::is(61),
            optional: false,
            add_types: vec![],
            tapped: false,
        };
        let pattern = Pattern::enters(filter);
        s.eff(Effect::static_ability(MIRROR, 61, P0, pattern, copy));
    }
}

/// "If one or more +1/+1 counters would be put on a permanent" (`by`: "If you would put ..."),
/// the number is changed: times `how.0`, divided by `how.1`, plus `how.2` (no such cards).
fn changed(s: &mut S, by: Option<PlayerRel>, how: (u32, u32, i64)) {
    let pattern = Pattern::PutCounters {
        on: RecipientFilter::any(),
        counter: Some("+1/+1".into()),
        effect_only: false,
        by,
    };
    let (multiply, divide, add) = how;
    let action = Action::ModifyCount {
        multiply,
        divide,
        add,
    };
    s.eff(Effect::resolved(SCALES, None, P0, pattern, action));
}

/// The permanent 10 is put onto the battlefield with these +1/+1 counters, put by the players
/// named, besides what effects give it.
fn with_its_own(s: &mut S, parts: &[(PlayerId, u32)]) {
    let Event::ZoneChange(z) = &mut s.input.steps[0][0] else {
        unreachable!()
    };
    let parts = parts.iter().map(|&(by, n)| CounterPart::new(by, n));
    z.enter
        .counter_parts
        .insert("+1/+1".into(), parts.collect());
}

/// Who put how many +1/+1 counters on the permanent 10 as it entered (without parts: its
/// controller, CR 122.6a).
fn put(out: &Outcome) -> Parts {
    let enter = entered(out, 10).enter;
    let n = enter.counters.get("+1/+1").copied().unwrap_or(0);
    let on_it = &out.state.obj(10).unwrap().counters;
    assert_eq!(on_it.get("+1/+1").copied().unwrap_or(0), n);
    match enter.counter_parts.get("+1/+1") {
        Some(parts) => {
            assert_eq!(parts.iter().map(|p| p.amount).sum::<u32>(), n);
            // An effect puts all of them: nothing to say of any part.
            assert!(parts.iter().all(|p| p.by_effect.is_none()));
            parts.iter().map(|p| (p.by, p.amount)).collect()
        }
        None if n > 0 => vec![(P0, n)],
        None => vec![],
    }
}

fn name(out: &Outcome) -> &str {
    &out.state.obj(10).unwrap().chars.name
}

fn in_part_of(p: PlayerId) -> Answer {
    Answer::Value(OptionValue::Player(p))
}

#[test]
fn an_effect_puts_the_counters_that_go_with_a_copy() {
    cr!("122.6", "614.16", "616.1c", "616.1f");
    ruling!(
        "Doubling Season",
        "Doubling Season affects permanents that enter with counters."
    );
    ruling!(
        "Hardened Scales",
        "it enters with that many plus one instead"
    );
    ruling!(
        "Altered Ego",
        "It won't have +1/+1 counters placed on it by its ability."
    );
    // A creature spell that resolves isn't an effect, but Altered Ego's replacement effect has
    // it enter with the three counters.
    let run = |whose: Option<PlayerId>, with_scales: bool, script: Vec<Answer>| {
        let mut s = altered_ego();
        if let Some(p) = whose {
            season(&mut s, p);
        }
        if with_scales {
            scales(&mut s);
        }
        s.script(script);
        s.run()
    };
    let bear = || pick_object(BEAR);
    let cases = [
        (None, false, vec![bear()], vec![COPY], 3),
        (Some(P0), false, vec![bear()], vec![COPY, SEASON], 3 * 2),
        (Some(P1), false, vec![bear()], vec![COPY], 3),
        (None, true, vec![bear()], vec![COPY, SCALES], 3 + 1),
        (
            Some(P0),
            true,
            vec![bear(), pick_effect(SEASON)],
            vec![COPY, SEASON, SCALES],
            3 * 2 + 1,
        ),
        (
            Some(P0),
            true,
            vec![bear(), pick_effect(SCALES)],
            vec![COPY, SCALES, SEASON],
            (3 + 1) * 2,
        ),
    ];
    for (whose, with_scales, script, applied, n) in cases {
        let out = run(whose, with_scales, script);
        assert_eq!((name(&out), put(&out)), ("Bear", vec![(P0, n)]));
        // The input names no player's share, nor does the outcome.
        assert!(entered(&out, 10).enter.counter_parts.is_empty());
        assert_eq!(out.applied(), applied);
    }
    // Copying nothing, it has no counters, and there is nothing to double or add to.
    let out = run(Some(P0), true, vec![no()]);
    assert_eq!((name(&out), put(&out)), ("Altered Ego", vec![]));
    assert_eq!(out.applied(), vec![COPY]);
}

#[test]
fn x_can_be_0() {
    cr!("614.1c", "616.1f");
    ruling!(
        "Altered Ego",
        "X can be 0. Altered Ego won't enter with any additional +1/+1 counters, and it will just be a copy of the chosen creature."
    );
    let mut s = altered_ego();
    let Action::All { actions } = &mut s.input.effects[0].action else {
        panic!()
    };
    actions[1] = Action::EnterWithCounters {
        counter: "+1/+1".into(),
        amount: 0,
    };
    season(&mut s, P0);
    scales(&mut s);
    s.script(vec![pick_object(BEAR)]);
    let out = s.run();
    assert_eq!(name(&out), "Bear");
    assert!(entered(&out, 10).enter.counters.is_empty());
    assert!(out.state.obj(10).unwrap().counters.is_empty());
    assert_eq!(out.applied(), vec![COPY]);
}

#[test]
fn counters_taken_away_are_not_doubled() {
    cr!("616.1c", "616.1f", "707.9e");
    ruling!(
        "Essence of the Wild",
        "then copy effects (such as the abilities of Essence of the Wild and Clone), then all other effects"
    );
    let game = || {
        let mut s = altered_ego();
        essence(&mut s, ESSENCE);
        season(&mut s, P0);
        scales(&mut s);
        s
    };
    // Both copy effects come first. The second takes the three counters away, and none are left
    // for the other effects.
    let mut s = game();
    s.script(vec![pick_effect(COPY), pick_object(BEAR)]);
    let out = s.run();
    assert_eq!((name(&out), put(&out)), ("Essence of the Wild", vec![]));
    assert_eq!(out.applied(), vec![COPY, ESSENCE]);
    // They change the number of those another permanent's effect gives, one.
    for (first, second, n) in [(SEASON, SCALES, 2 + 1), (SCALES, SEASON, (1 + 1) * 2)] {
        let mut s = game();
        renata(&mut s, RENATA);
        s.script(vec![
            pick_effect(COPY),
            pick_object(BEAR),
            pick_effect(first),
        ]);
        let out = s.run();
        assert_eq!(
            (name(&out), put(&out)),
            ("Essence of the Wild", vec![(P0, n)])
        );
        assert_eq!(out.applied(), vec![COPY, ESSENCE, RENATA, first, second]);
    }
}

#[test]
fn the_controllers_share_has_the_counters_that_go_with_a_copy() {
    cr!("122.6a", "614.16", "616.1", "707.9e");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "If the effect doesn’t specify a player, the object’s controller puts those counters on it."
    );
    // It is put onto the battlefield with a counter of P0's and two of P1's. Altered Ego's three
    // are P0's, who controls it.
    let game = || {
        let mut s = altered_ego();
        with_its_own(&mut s, &[(P0, 1), (P1, 2)]);
        s
    };
    let mut s = game();
    s.script(vec![pick_object(BEAR)]);
    assert_eq!(put(&s.run()), vec![(P0, 1 + 3), (P1, 2)]);
    // Another copy effect takes the three away, from P0's share.
    let mut s = game();
    essence(&mut s, ESSENCE);
    s.script(vec![pick_effect(COPY), pick_object(BEAR)]);
    assert_eq!(put(&s.run()), vec![(P0, 1), (P1, 2)]);
    // Doubling Season doubles every share, whatever the input says of who or what puts it: an
    // effect has it enter with each of them.
    let mut s = game();
    season(&mut s, P0);
    if let Event::ZoneChange(z) = &mut s.input.steps[0][0] {
        for part in z.enter.counter_parts.get_mut("+1/+1").unwrap() {
            part.by_effect = Some(false);
        }
    }
    s.script(vec![pick_object(BEAR)]);
    assert_eq!(put(&s.run()), vec![(P0, 4 * 2), (P1, 2 * 2)]);
    // P1's Vorinclex halves P0's share and doubles P1's.
    let mut s = game();
    vorinclex(&mut s, DOUBLE, 52, P1);
    s.script(vec![pick_object(BEAR), pick_effect(DOUBLE)]);
    assert_eq!(put(&s.run()), vec![(P0, 4 / 2), (P1, 2 * 2)]);
}

/// Altered Ego copies the Bear, `changes` are applied to its counters, and then the Mirror's copy
/// effect. Who puts how many +1/+1 counters without the Mirror, and with it.
fn changed_then_copied(
    its_own: &[(PlayerId, u32)],
    effects: fn(&mut S),
    changes: &[Answer],
) -> (Parts, Parts) {
    let run = |mirror: bool| {
        let mut s = altered_ego();
        with_its_own(&mut s, its_own);
        effects(&mut s);
        kismet_and_mirror(&mut s, mirror);
        s.script([&[pick_object(BEAR)], changes].concat());
        let out = s.run();
        assert!(out.decisions.iter().all(|d| !d.defaulted));
        let last = if mirror { MIRROR } else { KISMET };
        assert_eq!(out.applied().last(), Some(&last));
        assert_eq!(name(&out), if mirror { "Mirror" } else { "Bear" });
        put(&out)
    };
    (run(false), run(true))
}

#[test]
fn what_an_effect_made_of_the_counters_goes_with_them() {
    cr!("614.6", "614.12", "614.16", "616.1c", "616.1f", "616.2", "707.9e");
    let doubled = |s: &mut S| season(s, P0);
    let one_more = |s: &mut S| scales(s);
    let halved = |s: &mut S| {
        vorinclex(s, DOUBLE, 52, P1);
    };
    let both = |s: &mut S| {
        season(s, P0);
        scales(s);
    };
    type Case = (fn(&mut S), Vec<Answer>, fn(u32) -> u32);
    let cases: [Case; 5] = [
        (doubled, vec![pick_effect(SEASON)], |n| n * 2),
        (one_more, vec![pick_effect(SCALES)], |n| n + 1),
        (halved, vec![pick_effect(HALVE)], |n| n / 2),
        (both, vec![pick_effect(SEASON), pick_effect(SCALES)], |n| {
            n * 2 + 1
        }),
        (both, vec![pick_effect(SCALES), pick_effect(SEASON)], |n| {
            (n + 1) * 2
        }),
    ];
    for (effects, changes, f) in cases {
        // Altered Ego's three counters alone: nothing of them is left, nor of what was added to
        // them.
        let (before, after) = changed_then_copied(&[], effects, &changes);
        assert_eq!((before, after), (vec![(P0, f(3))], vec![]));
        // With two others: what the effects make of two counters is left.
        let (before, after) = changed_then_copied(&[(P0, 2)], effects, &changes);
        assert_eq!((before, after), (vec![(P0, f(5))], vec![(P0, f(2))]));
    }
}

#[test]
fn what_an_effect_made_of_each_share_goes_with_it() {
    cr!("616.1", "616.1f", "707.9e");
    // P1's two counters, or one of P0's and two of P1's, and Altered Ego's three, P0's.
    let one_each = [(P0, 1), (P1, 2)];
    let doubled = |s: &mut S| season(s, P0);
    let changes = [pick_effect(SEASON)];
    assert_eq!(
        changed_then_copied(&[(P1, 2)], doubled, &changes),
        (vec![(P0, 6), (P1, 4)], vec![(P1, 4)])
    );
    assert_eq!(
        changed_then_copied(&one_each, doubled, &changes),
        (vec![(P0, 8), (P1, 4)], vec![(P0, 2), (P1, 4)])
    );
    // "That many plus one": the one more stays in the share P0 chose for it.
    let one_more = |s: &mut S| scales(s);
    let in_share = |p| [pick_effect(SCALES), in_part_of(p)];
    assert_eq!(
        changed_then_copied(&[(P1, 2)], one_more, &in_share(P0)),
        (vec![(P0, 4), (P1, 2)], vec![(P0, 1), (P1, 2)])
    );
    assert_eq!(
        changed_then_copied(&[(P1, 2)], one_more, &in_share(P1)),
        (vec![(P0, 3), (P1, 3)], vec![(P1, 3)])
    );
    assert_eq!(
        changed_then_copied(&one_each, one_more, &in_share(P0)),
        (vec![(P0, 5), (P1, 2)], vec![(P0, 2), (P1, 2)])
    );
    assert_eq!(
        changed_then_copied(&one_each, one_more, &in_share(P1)),
        (vec![(P0, 4), (P1, 3)], vec![(P0, 1), (P1, 3)])
    );
    // P1's Vorinclex: each share for itself. Half of P0's one counter is none.
    let halved = |s: &mut S| {
        vorinclex(s, DOUBLE, 52, P1);
    };
    let changes = [pick_effect(HALVE), pick_effect(DOUBLE)];
    assert_eq!(
        changed_then_copied(&one_each, halved, &changes),
        (vec![(P0, 2), (P1, 4)], vec![(P1, 4)])
    );
    // "If you would put one or more +1/+1 counters on a permanent, put that many plus one
    // instead": P0 puts none any more, so there is none to add to.
    let yours = |s: &mut S| changed(s, Some(PlayerRel::You), (1, 1, 1));
    let changes = [pick_effect(SCALES)];
    assert_eq!(
        changed_then_copied(&[(P1, 2)], yours, &changes),
        (vec![(P0, 4), (P1, 2)], vec![(P1, 2)])
    );
    assert_eq!(
        changed_then_copied(&one_each, yours, &changes),
        (vec![(P0, 5), (P1, 2)], vec![(P0, 2), (P1, 2)])
    );
    // "Half that many, rounded down": half of the total. Of 5 and 1 (2 and 1 without Altered
    // Ego's), half is 3, 2 and none with one more in the share P0 chooses; half of the others is
    // 1, as it is without one more.
    let half = |s: &mut S| changed(s, None, (1, 2, 0));
    let its_own = [(P0, 2), (P1, 1)];
    assert_eq!(
        changed_then_copied(&its_own, half, &in_share(P1)),
        (vec![(P0, 2), (P1, 1)], vec![(P0, 1)])
    );
    // Half of 4 and 1 is 2, all P0's. Half of 1 and 1 is 1, and nobody has chosen in whose share:
    // in the first.
    let its_own = [(P0, 1), (P1, 1)];
    assert_eq!(
        changed_then_copied(&its_own, half, &changes),
        (vec![(P0, 2)], vec![(P0, 1)])
    );
    // "Half that many, rounded down, minus one": of 2 and none one is taken from P0's share, as
    // there is none in P1's. Of the others none is left.
    let half_less_1 = |s: &mut S| changed(s, None, (1, 2, -1));
    assert_eq!(
        changed_then_copied(&its_own, half_less_1, &changes),
        (vec![(P0, 1)], vec![])
    );
}

#[test]
fn counters_added_since_stay_as_they_were_changed() {
    cr!("614.5", "616.1e", "616.1f", "707.9e");
    // Renata, who gives it one more counter, Kismet, and P0's Doubling Season or P1's Vorinclex,
    // in each order. Once Kismet's effect is applied, the Mirror's comes next (616.1c).
    let cases = [
        // (3 + 1) x 2: the one of Renata's, doubled, stays.
        ([RENATA, SEASON, KISMET], 2),
        // 3 x 2 + 1, and the one stays.
        ([SEASON, RENATA, KISMET], 1),
        // 3 x 2, and nothing is left. Then Renata's: Doubling Season had its opportunity.
        ([SEASON, KISMET, RENATA], 1),
        // Nothing is left of the 3. Then Renata's is doubled.
        ([KISMET, RENATA, SEASON], 2),
        // (3 + 1) / 2, and nothing is left: of Renata's one alone, half is none.
        ([RENATA, HALVE, KISMET], 0),
        // 3 / 2 + 1, and the one stays.
        ([HALVE, RENATA, KISMET], 1),
    ];
    for (order, n) in cases {
        let mut s = altered_ego();
        if order.contains(&SEASON) {
            season(&mut s, P0);
        } else {
            vorinclex(&mut s, DOUBLE, 52, P1);
        }
        renata(&mut s, RENATA);
        kismet_and_mirror(&mut s, true);
        let mut script = vec![pick_object(BEAR)];
        script.extend(order[..2].iter().map(|e| pick_effect(*e)));
        s.script(script);
        let out = s.run();
        let mut applied = vec![COPY];
        for e in order {
            applied.push(e);
            if e == KISMET {
                applied.push(MIRROR);
            }
        }
        assert_eq!(out.applied(), applied);
        let on_it: Parts = (n > 0).then_some((P0, n)).into_iter().collect();
        assert_eq!((name(&out), put(&out)), ("Mirror", on_it));
    }
    // An "enters with" ability of what it copied first that has been applied: its counters stay
    // too. (The Bear "enters with two +1/+1 counters on it".)
    let mut s = altered_ego();
    let two = Action::EnterWithCounters {
        counter: "+1/+1".into(),
        amount: 2,
    };
    own(&mut s, 12, BEAR, two);
    kismet_and_mirror(&mut s, true);
    s.script(vec![pick_object(BEAR), pick_effect(12)]);
    let out = s.run();
    assert_eq!(out.applied(), vec![COPY, 12, KISMET, MIRROR]);
    assert_eq!(put(&out), vec![(P0, 2)]);
}

#[test]
fn the_mimeoplasms_doubled_counters_go_too() {
    cr!("616.1f", "707.9e");
    // Five for the Giant's power, doubled.
    for (mirror, n) in [(false, vec![(P0, 10)]), (true, vec![])] {
        let mut s = mimeoplasm();
        season(&mut s, P0);
        kismet_and_mirror(&mut s, mirror);
        s.script(vec![yes(), pick_object(20), pick_effect(SEASON)]);
        let out = s.run();
        assert_eq!(put(&out), n);
        for id in [20, 21] {
            assert_eq!(zone_of(&out, id), Zone::Exile);
        }
    }
}

#[test]
fn the_last_copy_effects_own_counters_stay() {
    cr!("614.16", "616.1f", "707.9e");
    ruling!(
        "Spark Double",
        "If it copies a creature, Spark Double enters with a +1/+1 counter on it"
    );
    // P0's Spark Double (33) copied nothing: "You may have this creature enter as a copy of a
    // creature or planeswalker you control, except it enters with an additional +1/+1 counter on
    // it if it's a creature, ...". Altered Ego copies it, and as a Spark Double the Elk (32).
    for (answer, copy, n) in [(pick_object(32), "Elk", 1), (no(), "Spark Double", 3)] {
        for doubled in [false, true] {
            let mut s = altered_ego();
            s.creature(32, P0, "Elk", 3, 3);
            s.creature(33, P0, "Spark Double", 0, 0);
            let copy_yours = Action::EnterAsCopy {
                of: you_creature(),
                optional: true,
                add_types: vec![],
                tapped: false,
            };
            let one = Action::EnterWithCounters {
                counter: "+1/+1".into(),
                amount: 1,
            };
            let actions = vec![copy_yours, one];
            own(&mut s, ESSENCE, 33, Action::All { actions });
            if doubled {
                season(&mut s, P0);
            }
            s.script(vec![pick_object(33), answer.clone()]);
            let out = s.run();
            let n = if doubled { n * 2 } else { n };
            assert_eq!((name(&out), put(&out)), (copy, vec![(P0, n)]));
        }
    }
}

#[test]
fn counters_of_every_kind_that_go_with_a_copy_are_taken_away() {
    cr!("616.1f", "707.9e");
    // Dominion Saboteur: "You may have this creature enter as a copy of any artifact or creature
    // on the battlefield, except it isn't legendary. If you do, it enters with additional
    // counters on it equal to the same number and kinds of counters the copied permanent has on
    // it." Those of the Bear: two +1/+1 counters and a shield counter. It is put onto the
    // battlefield with a shield counter on it besides.
    for (with_essence, doubled, plus, shield) in [
        (false, false, 2, 1 + 1),
        (false, true, 4, 4),
        (true, false, 0, 1),
        (true, true, 0, 2),
    ] {
        let mut s = altered_ego();
        let Action::All { actions } = &mut s.input.effects[0].action else {
            panic!()
        };
        actions.truncate(1);
        for (kind, amount) in [("+1/+1", 2), ("shield", 1)] {
            let counter = kind.into();
            actions.push(Action::EnterWithCounters { counter, amount });
        }
        if let Event::ZoneChange(z) = &mut s.input.steps[0][0] {
            z.enter.counters.insert("shield".into(), 1);
        }
        let mut script = vec![pick_object(BEAR)];
        if with_essence {
            essence(&mut s, ESSENCE);
            script.insert(0, pick_effect(COPY));
        }
        if doubled {
            season(&mut s, P0);
        }
        s.script(script);
        let out = s.run();
        let on_it = &out.state.obj(10).unwrap().counters;
        let n = |kind: &str| on_it.get(kind).copied().unwrap_or(0);
        assert_eq!((n("+1/+1"), n("shield")), (plus, shield));
    }
}
