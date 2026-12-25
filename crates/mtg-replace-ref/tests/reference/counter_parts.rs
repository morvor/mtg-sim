//! Counters several players put on one creature or player at the same time: one event with a
//! part for each player (README reading 6).

use crate::cards_counters::vizier;
use crate::cards_counters_by::vorinclex;
use crate::common::*;
use crate::mimeoplasm::mimeoplasm;

const WALL: Target = Target::Object(10);

fn count(out: &Outcome, t: Target, k: &str) -> u32 {
    let m = match t {
        Target::Player(p) => &out.state.player(p).unwrap().counters,
        Target::Object(o) => &out.state.obj(o).unwrap().counters,
    };
    m.get(k).copied().unwrap_or(0)
}

/// A 0/10 of P0's (10), and a creature with a keyword for each player from the second on
/// (30 + the player).
fn wall_and(players: u32, keyword: &str) -> S {
    let mut s = S::new(players);
    s.creature(10, P0, "Wall", 0, 10);
    for p in 1..players {
        s.creature(30 + p, p, keyword, 1, 1);
        s.obj(30 + p).chars.keywords = vec![keyword.into()];
    }
    s
}

/// The counters events that happened: who put how many (one player's event: one part).
fn put(out: &Outcome) -> Vec<Vec<(PlayerId, u32)>> {
    out.events()
        .into_iter()
        .filter_map(|e| match e {
            Event::PutCounters {
                amount, by, parts, ..
            } => Some(match by {
                Some(p) => {
                    assert!(parts.is_empty());
                    vec![(*p, *amount)]
                }
                None => {
                    assert!(parts.len() > 1);
                    assert_eq!(parts.iter().map(|p| p.amount).sum::<u32>(), *amount);
                    parts.iter().map(|p| (p.by, p.amount)).collect()
                }
            }),
            _ => None,
        })
        .collect()
}

fn in_part_of(p: PlayerId) -> Answer {
    Answer::Value(OptionValue::Player(p))
}

fn modify(multiply: u32, add: i64) -> Action {
    Action::ModifyCount {
        multiply,
        divide: 1,
        add,
    }
}

/// Melira, the Living Cure: "If you would get one or more poison counters, instead you get
/// one poison counter and you can't get additional poison counters this turn." (The rest of
/// the turn isn't modeled.)
fn living_cure(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) {
    s.creature(id, controller, "Melira, the Living Cure", 3, 3);
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::counters(RecipientFilter::player(PlayerRel::You), Some("poison")),
        modify(0, 1),
    ));
}

#[test]
fn vizier_takes_one_counter_from_two_players_wither() {
    cr!("120.3d", "120.4c", "614.5", "616.1");
    ruling!(
        "Vizier of Remedies",
        "Its effect doesn’t apply separately for each creature dealing damage."
    );
    for (from, left) in [(P1, vec![(P1, 1), (P2, 3)]), (P2, vec![(P1, 2), (P2, 2)])] {
        let mut s = wall_and(3, "wither");
        vizier(&mut s, 1, 20, P0);
        s.step(vec![Event::damage(31, WALL, 2), Event::damage(32, WALL, 3)]);
        s.script(vec![in_part_of(from)]);
        let out = s.run();
        assert_eq!(count(&out, WALL, "-1/-1"), 4);
        assert_eq!(put(&out), vec![left]);
        assert_eq!(out.applied(), vec![1]);
        // The controller of the creature chooses in which part the change is made.
        let d = &out.decisions[..];
        assert_eq!(d.len(), 1);
        assert_eq!(
            (d[0].chooser, d[0].kind.clone()),
            (P0, DecisionKind::CounterPart)
        );
        assert_eq!(d[0].rule, "616.1");
        assert_eq!(
            d[0].options,
            vec![OptionValue::Player(P1), OptionValue::Player(P2)]
        );
        assert!(!d[0].defaulted);
    }
}

#[test]
fn a_part_reduced_to_nothing_is_gone() {
    cr!("614.5", "616.1f");
    // One counter from each: Vizier leaves one player's, an ordinary event of theirs. A
    // second Vizier takes that one too, without a choice of parts, and nothing happens.
    for (viziers, left) in [(1, vec![vec![(P1, 1)]]), (2, vec![])] {
        let mut s = wall_and(3, "infect");
        for i in 0..viziers {
            vizier(&mut s, 1 + i, 20 + i, P0);
        }
        s.step(vec![Event::damage(31, WALL, 1), Event::damage(32, WALL, 1)]);
        let first = pick_effect(1);
        s.script([vec![first; viziers as usize - 1], vec![in_part_of(P2)]].concat());
        let out = s.run();
        assert_eq!(put(&out), left);
        let parts = |d: &&Decision| d.kind == DecisionKind::CounterPart;
        assert_eq!(out.decisions.iter().filter(parts).count(), 1);
    }
}

#[test]
fn vorinclex_halves_each_opponents_part() {
    cr!("120.3d", "614.1a", "616.1");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "Vorinclex cares deeply about who is putting the counters on the permanent or player"
    );
    // 1 and 1: each half is rounded down on its own, 0 in all. 3 and 5: 1 and 2. Nothing to
    // choose.
    for (a, b, left) in [(1, 1, vec![]), (3, 5, vec![vec![(P1, 1), (P2, 2)]])] {
        let mut s = wall_and(3, "wither");
        vorinclex(&mut s, 1, 20, P0);
        s.step(vec![Event::damage(31, WALL, a), Event::damage(32, WALL, b)]);
        let out = s.run();
        assert_eq!(put(&out), left);
        assert_eq!(out.applied(), vec![2]);
        assert_eq!(out.decisions, vec![]);
    }
}

#[test]
fn vorinclex_doubles_your_part_and_halves_theirs_in_one_event() {
    cr!("616.1", "616.1e");
    // P1 controls the creature and orders Vorinclex's two abilities, whose result is the same.
    for first in [1, 2] {
        let mut s = S::new(2);
        vorinclex(&mut s, 1, 20, P0);
        s.creature(10, P1, "Wall", 0, 10);
        s.step(vec![Event::put_counters_by(
            WALL,
            "+1/+1",
            &[(P0, 3), (P1, 3)],
        )]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(put(&out), vec![vec![(P0, 6), (P1, 1)]]);
        assert_eq!(out.decisions.len(), 1);
        assert_eq!(out.decisions[0].chooser, P1);
    }
}

#[test]
fn vizier_and_vorinclex_in_either_order() {
    cr!("616.1", "616.1e", "616.1f");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "you choose the order to apply those effects, no matter who controls the sources of those effects"
    );
    // P1's 2 and P2's 3. Vizier first: (1, 3) halved is (0, 1), (2, 2) halved is (1, 1).
    // Vorinclex first: (1, 1), and Vizier takes one of them.
    let cases = [
        (5, P1, vec![(P2, 1)]),
        (5, P2, vec![(P1, 1), (P2, 1)]),
        (2, P1, vec![(P2, 1)]),
        (2, P2, vec![(P1, 1)]),
    ];
    for (first, from, left) in cases {
        let mut s = wall_and(3, "wither");
        vorinclex(&mut s, 1, 20, P0);
        vizier(&mut s, 5, 21, P0);
        s.step(vec![Event::damage(31, WALL, 2), Event::damage(32, WALL, 3)]);
        s.script(vec![pick_effect(first), in_part_of(from)]);
        let out = s.run();
        assert_eq!(put(&out), vec![left], "{first} first, {from}'s part");
        let kinds: Vec<_> = out.decisions.iter().map(|d| d.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![DecisionKind::ApplyEffect, DecisionKind::CounterPart]
        );
    }
}

#[test]
fn an_effect_that_does_not_ask_who_applies_to_the_whole() {
    cr!("614.5", "614.16");
    ruling!("Hardened Scales", "Each additional Hardened Scales you control will increase the number of +1/+1 counters placed on a creature you control by one.");
    let parts = [(P1, 1), (P2, 2)];
    let on = || RecipientFilter::object(you_creature());
    // A doubler: every part doubled, nothing to choose. Then one more in all, and both.
    let run = |effects: &[Action], script: Vec<Answer>| {
        let mut s = wall_and(3, "none");
        s.bf(20, P0, chars("Source", &[Enchantment]));
        for (i, a) in effects.iter().enumerate() {
            let pattern = Pattern::counters(on(), Some("+1/+1"));
            let id = i as EffectId + 1;
            s.eff(Effect::static_ability(id, 20, P0, pattern, a.clone()));
        }
        s.step(vec![Event::put_counters_by(WALL, "+1/+1", &parts)]);
        s.script(script);
        s.run()
    };
    let out = run(&[modify(2, 0)], vec![]);
    assert_eq!(put(&out), vec![vec![(P1, 2), (P2, 4)]]);
    assert_eq!(out.decisions, vec![]);
    let out = run(&[modify(1, 1)], vec![in_part_of(P2)]);
    assert_eq!(put(&out), vec![vec![(P1, 1), (P2, 3)]]);
    // Scales first: 4 doubled; the doubler first: 6 plus one.
    let both = [modify(2, 0), modify(1, 1)];
    let out = run(&both, vec![pick_effect(2), in_part_of(P1)]);
    assert_eq!(put(&out), vec![vec![(P1, 4), (P2, 4)]]);
    let out = run(&both, vec![pick_effect(1), in_part_of(P1)]);
    assert_eq!(put(&out), vec![vec![(P1, 3), (P2, 4)]]);
}

#[test]
fn winding_constrictor_adds_one_of_each_kind_to_a_player() {
    cr!("614.5", "616.1");
    ruling!(
        "Winding Constrictor",
        "If you would get counters of multiple kinds at the same time, Winding Constrictor increases the number of each of those kinds of counters by one."
    );
    let mut s = S::new(3);
    s.creature(20, P0, "Winding Constrictor", 2, 3);
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::counters(RecipientFilter::player(PlayerRel::You), None),
        modify(1, 1),
    ));
    let me = Target::Player(P0);
    s.step(vec![
        Event::put_counters_by(me, "poison", &[(P1, 1), (P2, 1)]),
        Event::put_counters_by(me, "rad", &[(P1, 2), (P2, 2)]),
    ]);
    let out = s.run();
    assert_eq!(count(&out, me, "poison"), 3);
    assert_eq!(count(&out, me, "rad"), 5);
    // The affected player chooses for each kind; first listed: the first player's part.
    assert_eq!(out.decisions.len(), 2);
    assert!(out.decisions.iter().all(|d| d.chooser == P0));
    assert_eq!(
        put(&out),
        vec![vec![(P1, 2), (P2, 1)], vec![(P1, 3), (P2, 2)]]
    );
}

#[test]
fn melira_leaves_one_poison_counter_of_two_players_infect() {
    cr!("120.3b", "614.5", "616.1");
    ruling!(
        "Melira, the Living Cure",
        "the player receiving the counters chooses which one to apply first, regardless of who controls what permanents"
    );
    let me = Target::Player(P0);
    let dealt = || vec![Event::damage(31, me, 3), Event::damage(32, me, 2)];
    let mut s = wall_and(3, "infect");
    living_cure(&mut s, 5, 21, P0);
    s.step(dealt());
    s.script(vec![in_part_of(P2)]);
    let out = s.run();
    assert_eq!(count(&out, me, "poison"), 1);
    assert_eq!(put(&out), vec![vec![(P2, 1)]]);
    assert_eq!(out.decisions[0].chooser, P0);

    // With P1's Vorinclex: P1's part is doubled, P2's halved. Melira last leaves one. First,
    // the one left is P1's (two in all) or P2's (none).
    let run = |script: Vec<Answer>| {
        let mut s = wall_and(3, "infect");
        vorinclex(&mut s, 1, 20, P1);
        living_cure(&mut s, 5, 21, P0);
        s.step(dealt());
        s.script(script);
        count(&s.run(), me, "poison")
    };
    let last = vec![pick_effect(1), pick_effect(2), in_part_of(P1)];
    assert_eq!(run(last), 1);
    assert_eq!(run(vec![pick_effect(5), in_part_of(P1)]), 2);
    assert_eq!(run(vec![pick_effect(5), in_part_of(P2)]), 0);
}

#[test]
fn toxic_counters_join_those_of_infect() {
    cr!("120.3a", "120.3b", "120.3g", "702.164c");
    ruling!(
        "All Will Be One",
        "If more than one creature with toxic deals combat damage to a player at the same time, those counters are placed as a single event"
    );
    let me = Target::Player(P0);
    let mut s = wall_and(3, "infect");
    // P1's other creature has toxic 2 and P2's toxic 1 besides its infect.
    s.creature(41, P1, "Toxic", 3, 3);
    s.obj(41).chars.toxic = 2;
    s.obj(32).chars.toxic = 1;
    s.step(vec![
        Event::combat_damage(31, me, 1),
        Event::combat_damage(32, me, 4),
        Event::combat_damage(41, me, 3),
    ]);
    // Noncombat damage and damage to a creature: no toxic counters.
    s.step(vec![
        Event::damage(41, me, 3),
        Event::combat_damage(41, WALL, 3),
    ]);
    let out = s.run();
    assert_eq!(put(&out), vec![vec![(P1, 3), (P2, 5)]]);
    assert_eq!(life(&out, P0), 14);
}

#[test]
fn a_change_larger_than_a_part_takes_the_rest_from_another() {
    cr!("614.1a", "616.1");
    // "That many minus three" (no such card): 2 of P2's, then 1 of P1's or P3's.
    let mut s = wall_and(4, "none");
    s.eff(Effect::resolved(
        1,
        None,
        P0,
        Pattern::counters(RecipientFilter::object(ObjFilter::is(10)), None),
        modify(1, -3),
    ));
    let parts = [(P1, 2), (P2, 2), (3, 2)];
    s.step(vec![Event::put_counters_by(WALL, "-1/-1", &parts)]);
    s.script(vec![in_part_of(P2), in_part_of(3)]);
    let out = s.run();
    assert_eq!(put(&out), vec![vec![(P1, 2), (3, 1)]]);
    assert_eq!(
        out.decisions[1].options,
        vec![OptionValue::Player(P1), OptionValue::Player(3)]
    );
}

#[test]
fn an_effect_about_who_puts_them_replaces_or_stops_only_those_parts() {
    cr!("614.1a", "614.6", "614.17");
    let by_opponents = Pattern::PutCounters {
        on: RecipientFilter::any(),
        counter: None,
        effect_only: false,
        by: Some(PlayerRel::Opponent),
    };
    let ev = || Event::put_counters_by(WALL, "+1/+1", &[(P0, 1), (P1, 2), (P2, 3)]);
    // "If an opponent would put one or more counters on a permanent, you gain that much life
    // instead." (no such card)
    let mut s = wall_and(3, "none");
    s.eff(Effect::resolved(
        1,
        None,
        P0,
        by_opponents.clone(),
        Action::ReplaceWith {
            events: vec![Template::GainLife {
                player: PlayerExpr::You,
                amount: AmountExpr::EventAmount,
            }],
        },
    ));
    s.step(vec![ev()]);
    let out = s.run();
    assert_eq!(put(&out), vec![vec![(P0, 1)]]);
    assert_eq!(life(&out, P0), 25);
    // "Your opponents can't put counters on permanents."
    let mut s = wall_and(3, "none");
    s.restrict(Restriction {
        id: 9,
        name: String::new(),
        source: None,
        controller: P0,
        origin: Origin::Resolved,
        pattern: by_opponents,
    });
    s.step(vec![ev()]);
    let out = s.run();
    assert_eq!(put(&out), vec![vec![(P0, 1)]]);
    assert_eq!(out.ignored.len(), 2);
}

#[test]
fn only_the_part_an_effect_has_changed_is_put_by_an_effect() {
    cr!("614.16", "614.5", "616.1f");
    // P1's and P2's infect creatures put 1 and 3 counters on P0's Wall. Doubling Season ("If
    // an effect would put ...") doesn't apply to a player's until Vorinclex, P1's, has changed
    // how many that player puts, and it applies once.
    let damage = [Event::damage(31, WALL, 1), Event::damage(32, WALL, 3)];
    let (double, halve, season) = (10, 11, 2);
    for (order, left) in [
        ([double, season], [(P1, 1 * 2 * 2), (P2, 1)]),
        ([halve, season], [(P1, 1 * 2), (P2, 1 * 2)]),
        ([double, halve], [(P1, 1 * 2 * 2), (P2, 1 * 2)]),
        ([halve, double], [(P1, 1 * 2 * 2), (P2, 1 * 2)]),
    ] {
        let mut s = wall_and(3, "infect");
        assert_eq!(doubling_season(&mut s, 1, 20, P0).1, season);
        assert_eq!(vorinclex(&mut s, double, 21, P1), (double, halve));
        s.step(damage.to_vec());
        s.script(order.map(pick_effect).to_vec());
        let out = s.run();
        assert_eq!(put(&out), vec![left.to_vec()], "{order:?}");
        assert_eq!(out.applied()[..2], order);
    }
    // With an effect on P1's only, P2's are the result of damage to the end.
    let mut s = wall_and(3, "infect");
    doubling_season(&mut s, 1, 20, P0);
    let talent = vorinclex(&mut s, double, 21, P1).0;
    s.input.effects.retain(|e| e.id != halve);
    s.step(damage.to_vec());
    let out = s.run();
    assert_eq!(out.applied(), vec![talent, season]);
    assert_eq!(put(&out), vec![vec![(P1, 4), (P2, 3)]]);
    let part = |by, amount, by_effect| CounterPart {
        by,
        amount,
        by_effect,
    };
    let half = [part(P1, 4, true), part(P2, 3, false)];
    let happened = Event::put_counter_parts(WALL, "-1/-1", &half);
    assert!(out.events().contains(&&happened), "{:?}", out.events());
}

/// P0's creature entering with counters, `put` by the players named.
fn entering(s: &mut S, put: &[(PlayerId, u32)]) {
    s.add(11, P0, Zone::Graveyard, creature_chars("Returning", 4, 4));
    let Event::ZoneChange(mut z) = Event::enter(11, Zone::Graveyard, P0) else {
        unreachable!()
    };
    let parts = put.iter().map(|&(by, amount)| CounterPart::new(by, amount));
    z.enter
        .counter_parts
        .insert("+1/+1".into(), parts.collect());
    s.step(vec![Event::ZoneChange(z)]);
}

fn entered_with(out: &Outcome) -> (u32, Vec<(PlayerId, u32)>) {
    let z = entered(out, 11);
    let n = z.enter.counters.get("+1/+1").copied().unwrap_or(0);
    assert_eq!(count(out, Target::Object(11), "+1/+1"), n);
    let parts = z.enter.counter_parts.get("+1/+1");
    let parts = parts.map_or(vec![], |v| v.iter().map(|p| (p.by, p.amount)).collect());
    (n, parts)
}

#[test]
fn counters_several_players_have_a_permanent_enter_with() {
    cr!("122.6", "122.6a", "614.12", "616.1");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "If the effect doesn’t specify a player, the object’s controller puts those counters on it."
    );
    ruling!(
        "Hardened Scales",
        "it enters with that many plus one instead"
    );
    // One more in all, in the part its controller chooses.
    let mut s = S::new(2);
    hardened_scales(&mut s, 5, 21, P0);
    entering(&mut s, &[(P0, 2), (P1, 2)]);
    s.script(vec![in_part_of(P1)]);
    let out = s.run();
    assert_eq!(entered_with(&out), (5, vec![(P0, 2), (P1, 3)]));
    let d = &out.decisions[0];
    assert_eq!((d.chooser, d.kind.clone()), (P0, DecisionKind::CounterPart));
    // What it's about is the counters of the kind.
    let about: Event = serde_json::from_str(&d.about).unwrap();
    assert_eq!(
        about,
        Event::put_counters_by(Target::Object(11), "+1/+1", &[(P0, 2), (P1, 2)])
    );

    // P1's Vorinclex: P0's part halved, P1's doubled.
    let mut s = S::new(2);
    vorinclex(&mut s, 1, 20, P1);
    entering(&mut s, &[(P0, 1), (P1, 2)]);
    assert_eq!(entered_with(&s.run()), (4, vec![(P1, 4)]));

    // P1's counters, and one another effect adds, which its controller P0 puts: each is
    // changed for the player who puts it.
    let mut s = S::new(2);
    vorinclex(&mut s, 2, 20, P1);
    s.eff(Effect::resolved(
        1,
        None,
        P0,
        Pattern::enters(ObjFilter::is(11)),
        Action::EnterWithCounters {
            counter: "+1/+1".into(),
            amount: 3,
        },
    ));
    entering(&mut s, &[(P1, 1)]);
    s.script(vec![pick_effect(1)]);
    assert_eq!(entered_with(&s.run()), (3, vec![(P0, 1), (P1, 2)]));
}

#[test]
fn counters_for_the_other_exiled_card_are_a_part() {
    cr!("122.6a", "616.1c", "616.1f");
    // The Mimeoplasm enters with a counter that P1 puts. It copies the Ogre and gets five more
    // for the Giant's power, put by P0, who controls it; P1's Vorinclex then halves P0's part
    // and doubles P1's.
    let mut s = mimeoplasm();
    vorinclex(&mut s, 2, 40, P1);
    if let Event::ZoneChange(z) = &mut s.input.steps[0][0] {
        let part = vec![CounterPart::new(P1, 1)];
        z.enter.counter_parts.insert("+1/+1".into(), part);
    }
    s.script(vec![yes(), pick_object(20)]);
    let out = s.run();
    let enter = entered(&out, 10).enter;
    assert_eq!(enter.copy_of, Some(20));
    let parts = [(P0, 2), (P1, 2)].map(|(by, amount)| CounterPart::new(by, amount));
    assert_eq!(enter.counter_parts["+1/+1"], parts);
    assert_eq!(count(&out, Target::Object(10), "+1/+1"), 4);
}

#[test]
fn json_forms_of_parts() {
    cr!("616.1");
    // Input: the total may be left out; parts of one player are one, empty ones none.
    let input = r#"{
  "state": {"players": [{"id": 0}, {"id": 1}, {"id": 2}],
            "objects": [{"id": 10, "owner": 0, "controller": 0, "chars": {"types": ["creature"]}}]},
  "effects": [{"id": 1, "source": 10, "controller": 0, "origin": {"kind": "static"},
               "pattern": {"kind": "put_counters", "counter": "-1/-1"},
               "action": {"kind": "modify_count", "multiply": 1, "add": -1}}],
  "steps": [[{"kind": "put_counters", "target": {"object": 10}, "counter": "-1/-1", "by_effect": false,
              "parts": [{"by": 2, "amount": 1}, {"by": 1, "amount": 2}, {"by": 2, "amount": 1},
                        {"by": 0, "amount": 0}]}],
            [{"kind": "put_counters", "target": {"object": 10}, "counter": "charge", "amount": 1, "by": 1}]],
  "policy": {"scripted": [{"value": {"player": 2}}]}
}"#;
    let out: serde_json::Value = serde_json::from_str(&run_json(input).unwrap()).unwrap();
    assert_eq!(
        out["groups"][0][0],
        serde_json::json!({"kind": "put_counters", "target": {"object": 10}, "counter": "-1/-1",
            "amount": 3, "by_effect": true, "by": null,
            "parts": [{"by": 1, "amount": 2}, {"by": 2, "amount": 1}]})
    );
    assert_eq!(out["decisions"][0]["kind"], "counter_part");
    assert_eq!(
        out["decisions"][0]["options"],
        serde_json::json!([{"player": 1}, {"player": 2}])
    );
    // One player's event has no `parts`.
    assert_eq!(
        out["groups"][1][0],
        serde_json::json!({"kind": "put_counters", "target": {"object": 10}, "counter": "charge",
            "amount": 1, "by_effect": true, "by": 1})
    );
    let e: Event = serde_json::from_str(
        r#"{"kind": "zone_change", "object": 10, "from": "hand", "to": "battlefield",
            "enter": {"counter_parts": {"+1/+1": [{"by": 0, "amount": 1}, {"by": 1, "amount": 2}]}}}"#,
    )
    .unwrap();
    let Event::ZoneChange(z) = e else { panic!() };
    assert_eq!(z.enter.counter_parts["+1/+1"][1].amount, 2);
}

/// Separate events of the input stay separate, whoever puts the counters.
#[test]
fn separate_counters_events_of_a_step_are_not_joined() {
    cr!("614.5");
    ruling!(
        "Winding Constrictor",
        "Winding Constrictor's effect applies to each of those instructions"
    );
    let mut s = S::new(2);
    hardened_scales(&mut s, 1, 20, P0);
    s.creature(10, P0, "Bear", 2, 2);
    let one = |p| Event::put_counters_by(WALL, "+1/+1", &[(p, 1)]);
    s.step(vec![one(P0), one(P1)]);
    let out = s.run();
    assert_eq!(put(&out), vec![vec![(P0, 2)], vec![(P1, 2)]]);
    assert_eq!(out.decisions, vec![]);
}
