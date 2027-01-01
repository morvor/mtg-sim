//! The JSON input format (for nversion-replacement-2's harness): a minimal hand-written
//! input relying on defaults.

use crate::common::*;

const RIP: &str = r#"{
  "state": {
    "players": [{"id": 0, "life": 20}, {"id": 1, "life": 20}],
    "objects": [
      {"id": 10, "owner": 1, "controller": 1, "chars": {"name": "Bear", "types": ["creature"]}},
      {"id": 20, "owner": 0, "controller": 0, "chars": {"name": "Rest in Peace", "types": ["enchantment"]}},
      {"id": 21, "owner": 1, "controller": 1, "chars": {"name": "Shuffler", "types": ["enchantment"]}}
    ]
  },
  "effects": [
    {"id": 1, "source": 20, "controller": 0, "origin": {"kind": "static"},
     "pattern": {"kind": "zone_change", "to": ["graveyard"]},
     "action": {"kind": "change_destination", "to": "exile"}},
    {"id": 2, "source": 21, "controller": 1, "origin": {"kind": "static"},
     "pattern": {"kind": "zone_change", "to": ["graveyard"]},
     "action": {"kind": "change_destination", "to": "library"}}
  ],
  "steps": [[{"kind": "zone_change", "object": 10, "from": "battlefield", "to": "graveyard", "cause": "destroy"}]],
  "policy": {"scripted": [{"value": {"effect": 2}}]}
}"#;

#[test]
fn json_input_and_output() {
    cr!("616.1", "616.1e");
    let out: serde_json::Value = serde_json::from_str(&run_json(RIP).unwrap()).unwrap();
    assert_eq!(out["decisions"][0]["chooser"], 1);
    assert_eq!(
        out["decisions"][0]["options"],
        serde_json::json!([{"effect": 1}, {"effect": 2}])
    );
    assert_eq!(out["decisions"][0]["chosen"], serde_json::json!([1]));
    assert_eq!(out["groups"][0][0]["to"], "library");
    assert_eq!(out["applications"][0]["rule"], "616.1e");
    // And the typed form agrees.
    let input: Input = serde_json::from_str(RIP).unwrap();
    assert_eq!(zone_of(&run(&input), 10), Zone::Library);
}

#[test]
fn json_rejects_unknown_shapes() {
    assert!(run_json(r#"{"steps": [[{"kind": "no_such_event"}]]}"#).is_err());
}

#[test]
fn json_omitted_filters_match_anything() {
    cr!("615.1a");
    // A prevention effect whose pattern names neither a source nor a recipient applies
    // to any damage; one naming only a player recipient doesn't apply to creatures.
    let input = |recipient: &str| {
        format!(
            r#"{{
  "state": {{
    "players": [{{"id": 0, "life": 20}}, {{"id": 1, "life": 20}}],
    "objects": [
      {{"id": 10, "owner": 1, "chars": {{"name": "Hitter", "types": ["creature"]}}}},
      {{"id": 11, "owner": 0, "chars": {{"name": "Blocker", "types": ["creature"]}}}}
    ]
  }},
  "effects": [
    {{"id": 1, "controller": 0, "origin": {{"kind": "resolved"}},
     "pattern": {{"kind": "damage"{recipient}}},
     "action": {{"kind": "prevent", "amount": "all"}}}}
  ],
  "steps": [[
    {{"kind": "damage", "source": 10, "recipient": {{"player": 0}}, "amount": 2}},
    {{"kind": "damage", "source": 10, "recipient": {{"object": 11}}, "amount": 3}}
  ]]
}}"#
        )
    };
    let all: Input = serde_json::from_str(&input("")).unwrap();
    let out = run(&all);
    assert!(damage_dealt(&out).is_empty());
    assert_eq!(out.prevented[0].amount, 5);
    let you: Input = serde_json::from_str(&input(r#", "recipient": {"player": "you"}"#)).unwrap();
    assert_eq!(damage_dealt(&run(&you)), vec![(10, Target::Object(11), 3)]);
}

#[test]
fn json_huge_life_totals_and_counters_dont_panic() {
    cr!("119.5");
    // Life totals at the ends of their range, with a gain, a loss and a payment of the largest
    // amount; "your life total becomes 3", as near as one gain or loss gets; and a permanent that
    // enters with the most counters of two kinds.
    let most = i64::from(u32::MAX);
    for (before, after, near_3) in [
        (i64::MAX, i64::MAX - 2 * most, i64::MAX - most),
        (i64::MIN, i64::MIN, i64::MIN + most),
        (0, -most, 3),
    ] {
        let mut s = S::new(2);
        s.player(P0).life = before;
        let amount = u32::MAX;
        s.step(vec![Event::GainLife {
            player: P0,
            amount,
            source: None,
        }]);
        s.step(vec![Event::LoseLife {
            player: P0,
            amount,
            from_damage: false,
        }]);
        s.step(vec![Event::PayLife { player: P0, amount }]);
        assert_eq!(life(&s.run(), P0), after);
        s.input.steps = vec![vec![Event::SetLife {
            player: P0,
            amount: 3,
            source: None,
        }]];
        assert_eq!(life(&s.run(), P0), near_3);
    }
    let mut s = S::new(2);
    s.add(10, P0, Zone::Stack, creature_chars("Hydra", 1, 1));
    let mut ev = Event::resolve_permanent(10, P0);
    if let Event::ZoneChange(z) = &mut ev {
        for kind in ["+1/+1", "charge"] {
            z.enter.counters.insert(kind.into(), u32::MAX);
        }
    }
    assert_eq!(ev.amount(), u32::MAX);
    s.step(vec![ev]);
    let out = s.run();
    assert_eq!(entered(&out, 10).enter.counters["charge"], u32::MAX);
}

#[test]
fn json_huge_changes_of_counters_dont_panic() {
    cr!("122.6", "614.16");
    // A permanent enters with the most counters of a kind, which one or two players put, and an
    // effect gives it one more. Another changes their number, by numbers at the ends of their
    // ranges. To divide by 0 is to divide by 1.
    let most = u32::MAX;
    for (multiply, divide, add, n) in [
        (2, 1, 0, most),
        (1, 0, 0, most),
        (most, 0, i64::MAX, most),
        (0, most, 5, 5),
        (2, 1, i64::MIN, 0),
    ] {
        for players in [&[][..], &[P0], &[P0, P1]] {
            let mut s = S::new(2);
            s.add(10, P0, Zone::Stack, creature_chars("Hydra", 1, 1));
            let mut ev = Event::resolve_permanent(10, P0);
            if let Event::ZoneChange(z) = &mut ev {
                z.enter.counters.insert("charge".into(), most);
                let parts = players.iter().map(|p| CounterPart::new(*p, most));
                z.enter
                    .counter_parts
                    .insert("charge".into(), parts.collect());
            }
            s.step(vec![ev]);
            let one_more = Action::EnterWithCounters {
                counter: "charge".into(),
                amount: 1,
            };
            let any = Pattern::enters(ObjFilter::any());
            s.eff(Effect::resolved(1, None, P0, any, one_more));
            let change = Action::ModifyCount {
                multiply,
                divide,
                add,
            };
            let any = Pattern::counters(RecipientFilter::any(), None);
            s.eff(Effect::resolved(2, None, P0, any, change));
            let out = s.run();
            assert_eq!(out.applied(), vec![1, 2]);
            let on_it = &out.state.obj(10).unwrap().counters;
            assert_eq!(on_it.get("charge").copied().unwrap_or(0), n);
        }
    }
}

#[test]
fn json_huge_numbers_dont_panic() {
    cr!("614.5");
    // Amounts and ids at the top of their range saturate instead of overflowing: two
    // doublers on the largest damage, two such damage events summed into one life
    // loss, counters on top of counters, and a token created next to the largest id.
    let mut s = S::new(2);
    s.creature(10, P0, "Grizzly", 2, 2);
    for (eff, id) in [(1, 20), (2, 21)] {
        s.bf(id, P0, chars("Doubler", &[Enchantment]));
        s.eff(Effect::static_ability(
            eff,
            id,
            P0,
            Pattern::damage(you_creature(), RecipientFilter::any()),
            Action::MultiplyDamage { factor: 2 },
        ));
    }
    s.bf(u32::MAX, P0, chars("Last Id", &[Artifact]));
    s.obj(u32::MAX).counters.insert("charge".into(), u32::MAX);
    s.step(vec![
        Event::damage(10, Target::Player(P1), u32::MAX),
        Event::damage(10, Target::Player(P1), u32::MAX),
    ]);
    s.step(vec![Event::put_counters(
        Target::Object(u32::MAX),
        "charge",
        5,
    )]);
    s.step(vec![Event::CreateTokens {
        controller: P0,
        count: 1,
        token: TokenSpec {
            chars: creature_chars("Soldier", 1, 1),
            ..Default::default()
        },
        by_effect: true,
    }]);
    let out = s.run();
    assert_eq!(
        damage_dealt(&out),
        vec![(10, Target::Player(P1), u32::MAX); 2]
    );
    assert_eq!(life(&out, P1), 20 - i64::from(u32::MAX));
    assert_eq!(
        out.state.obj(u32::MAX).unwrap().counters["charge"],
        u32::MAX
    );
    let token = out.state.objects.iter().find(|o| o.token).unwrap();
    assert_eq!(token.zone, Zone::Battlefield);
    assert_eq!(
        out.state
            .objects
            .iter()
            .filter(|o| o.id == token.id)
            .count(),
        1
    );
}

/// The JSON forms of the constructs added by nversion-replacement-4, exactly as the README
/// gives them, parse to the constructs the tests build.
#[test]
fn json_forms_of_the_nversion_replacement_4_constructs() {
    cr!("614.1c", "614.17d", "614.9", "702.89a");
    fn parse<T: serde::de::DeserializeOwned>(s: &str) -> T {
        serde_json::from_str(s).unwrap_or_else(|e| panic!("{s}: {e}"))
    }
    // Vesuva.
    let a: Action = parse(
        r#"{"kind": "enter_as_copy", "of": {"types": ["land"]}, "optional": true, "tapped": true}"#,
    );
    assert_eq!(
        a,
        Action::EnterAsCopy {
            of: ObjFilter::typed(Land),
            optional: true,
            add_types: vec![],
            tapped: true,
        }
    );
    // Body Double; one given object.
    let a: Action = parse(
        r#"{"kind": "enter_as_copy", "of": {"types": ["creature"], "zone": "graveyard"}, "optional": true}"#,
    );
    let Action::EnterAsCopy { of, tapped, .. } = a else {
        panic!()
    };
    assert_eq!(
        (of.zone, of.types, tapped),
        (Some(Zone::Graveyard), vec![Creature], false)
    );
    let a: Action = parse(r#"{"kind": "enter_as_copy", "of": {"is": 40}}"#);
    assert!(matches!(a, Action::EnterAsCopy { of, optional: false, .. } if of.is == Some(40)));
    // Grafdigger's Cage.
    let r: Restriction = parse(
        r#"{"id": 9, "source": 50, "controller": 1, "origin": {"kind": "static"},
            "pattern": {"kind": "zone_change", "object": {"types": ["creature"]},
                        "from": ["graveyard", "library"], "to": ["battlefield"],
                        "object_in_from_zone": true}}"#,
    );
    assert!(matches!(
        r.pattern,
        Pattern::ZoneChange {
            object_in_from_zone: true,
            ..
        }
    ));
    // Vorinclex.
    let p: Pattern = parse(
        r#"{"kind": "put_counters", "on": {"player": "any", "object": {"zone": "battlefield"}}, "by": "opponent"}"#,
    );
    assert!(matches!(
        p,
        Pattern::PutCounters {
            by: Some(PlayerRel::Opponent),
            ..
        }
    ));
    let a: Action = parse(r#"{"kind": "modify_count", "multiply": 1, "divide": 2, "add": 0}"#);
    assert_eq!(
        a,
        Action::ModifyCount {
            multiply: 1,
            divide: 2,
            add: 0
        }
    );
    let a: Action = parse(r#"{"kind": "modify_count", "multiply": 2, "add": 0}"#);
    assert!(matches!(a, Action::ModifyCount { divide: 1, .. }));
    let e: Event = parse(
        r#"{"kind": "put_counters", "target": {"object": 30}, "counter": "+1/+1", "amount": 3, "by": 0}"#,
    );
    assert!(matches!(
        e,
        Event::PutCounters {
            by: Some(0),
            by_effect: true,
            ..
        }
    ));
    let e: Event = parse(
        r#"{"kind": "zone_change", "object": 10, "from": "hand", "to": "battlefield", "by": 1,
            "enter": {"counters": {"+1/+1": 3}, "counters_by": {"+1/+1": 0}}}"#,
    );
    let Event::ZoneChange(z) = e else { panic!() };
    assert_eq!(z.enter.counters_by.get("+1/+1"), Some(&0));
    // Harm's Way.
    let eff: Effect = parse(
        r#"{"id": 1, "controller": 0, "origin": {"kind": "resolved"}, "shield": 2,
            "pattern": {"kind": "damage", "source": {"is": 30},
                        "recipient": {"player": "you", "object": {"controller": "you"}}},
            "action": {"kind": "redirect_next", "to": {"player": 1}}}"#,
    );
    assert_eq!(
        (eff.action, eff.shield),
        (
            Action::RedirectNext {
                to: Target::Player(1)
            },
            Some(2)
        )
    );
    // Dauthi Voidwalker.
    let a: Action =
        parse(r#"{"kind": "change_destination", "to": "exile", "counters": {"void": 1}}"#);
    assert!(
        matches!(a, Action::ChangeDestination { to: Zone::Exile, counters } if counters["void"] == 1)
    );
    let a: Action = parse(r#"{"kind": "change_destination", "to": "exile"}"#);
    assert!(matches!(a, Action::ChangeDestination { counters, .. } if counters.is_empty()));
    // Grumgully.
    let f: ObjFilter = parse(
        r#"{"types": ["creature"], "controller": "you", "not_subtypes": ["Human"], "other": true}"#,
    );
    assert_eq!(f.not_subtypes, vec!["Human".to_string()]);
    // Umbra armor.
    let a: Action = parse(
        r#"{"kind": "replace_with", "events": [{"kind": "remove_all_damage", "object": "event_object"},
                                               {"kind": "destroy", "object": "source"}]}"#,
    );
    assert_eq!(
        a,
        Action::ReplaceWith {
            events: vec![
                Template::RemoveAllDamage {
                    object: ObjExpr::EventObject
                },
                Template::Destroy {
                    object: ObjExpr::Source
                },
            ]
        }
    );
    // Port Town, Theorist's Sanctum.
    let a: Action = parse(
        r#"{"kind": "enter_optional_cost", "cost": [{"kind": "reveal", "player": "you",
            "filter": {"subtypes": ["Plains", "Island"]}}]}"#,
    );
    assert!(
        matches!(a, Action::EnterOptionalCost { cost } if matches!(cost[0], Template::Reveal { behold: false, .. }))
    );
    let t: Template = parse(
        r#"{"kind": "reveal", "player": "you", "filter": {"subtypes": ["Jace"]}, "behold": true}"#,
    );
    assert!(matches!(t, Template::Reveal { behold: true, .. }));
}

/// A whole run in JSON: Harm's Way redirecting 2 of Pyroclasm's damage, then Dauthi
/// Voidwalker exiling the opponent's creature it kills with a void counter.
#[test]
fn json_harms_way_and_dauthi_voidwalker_run() {
    cr!("614.9", "614.1a");
    let input = r#"{
  "state": {
    "players": [{"id": 0, "life": 20}, {"id": 1, "life": 20}],
    "objects": [
      {"id": 11, "owner": 0, "controller": 0, "chars": {"name": "Wall", "types": ["creature"], "toughness": 4}},
      {"id": 20, "owner": 0, "controller": 0, "chars": {"name": "Dauthi Voidwalker", "types": ["creature"]}},
      {"id": 30, "owner": 1, "zone": "stack", "chars": {"name": "Pyroclasm", "types": ["sorcery"]}},
      {"id": 40, "owner": 1, "controller": 1, "chars": {"name": "Bear", "types": ["creature"], "toughness": 2}}
    ]
  },
  "effects": [
    {"id": 1, "controller": 0, "origin": {"kind": "resolved"}, "shield": 2,
     "pattern": {"kind": "damage", "source": {"is": 30},
                 "recipient": {"player": "you", "object": {"controller": "you"}}},
     "action": {"kind": "redirect_next", "to": {"object": 40}}},
    {"id": 2, "source": 20, "controller": 0, "origin": {"kind": "static"},
     "pattern": {"kind": "zone_change", "object": {"token": false, "owner": "opponent"}, "to": ["graveyard"]},
     "action": {"kind": "change_destination", "to": "exile", "counters": {"void": 1}}}
  ],
  "steps": [
    [{"kind": "damage", "source": 30, "recipient": {"object": 11}, "amount": 3}],
    [{"kind": "zone_change", "object": 40, "from": "battlefield", "to": "graveyard", "cause": "state_based_destroy"}]
  ]
}"#;
    let out: serde_json::Value = serde_json::from_str(&run_json(input).unwrap()).unwrap();
    let objects = out["state"]["objects"].as_array().unwrap();
    let obj = |id: u64| objects.iter().find(|o| o["id"] == id).unwrap();
    assert_eq!(obj(11)["damage"], 1);
    assert_eq!(obj(40)["zone"], "exile");
    assert_eq!(obj(40)["counters"], serde_json::json!({"void": 1}));
    assert_eq!(out["effects"][0]["shield"], 0);
    let last = out["groups"].as_array().unwrap().last().unwrap();
    assert_eq!(last[0]["kind"], "zone_change");
    assert_eq!(last[0]["with_counters"], serde_json::json!({"void": 1}));
}

#[test]
fn json_forms_of_a_life_condition_and_of_control_by_an_effect() {
    cr!("614.1c", "800.4a");
    let c: Condition =
        serde_json::from_str(r#"{"kind": "a_player_has_life_at_most", "life": 13}"#).unwrap();
    assert_eq!(c, Condition::APlayerHasLifeAtMost { life: 13 });
    // Left out, `control_effect` is false.
    for (text, by_effect) in [("", false), (r#", "control_effect": true"#, true)] {
        let o: Object = serde_json::from_str(&format!(
            r#"{{"id": 1, "owner": 0, "controller": 1{text}}}"#
        ))
        .unwrap();
        assert_eq!(o.control_effect, by_effect);
    }
}

#[test]
fn json_forms_of_instructions_in_order_and_of_removing_counters() {
    cr!("119.5", "608.2c", "614.1c");
    let a: Action =
        serde_json::from_str(r#"{"kind": "enter_remove_counters", "counters_each": ["+1/+1", 1]}"#)
            .unwrap();
    assert_eq!(
        a,
        Action::EnterRemoveCounters {
            filter: ObjFilter::any(),
            counters_each: ("+1/+1".into(), 1),
        }
    );
    // As events of a step.
    let out = run_json(
        r#"{"state": {"players": [{"id": 0, "life": 3}],
                      "objects": [{"id": 5, "owner": 0, "zone": "graveyard"}]},
            "steps": [[{"kind": "set_life", "player": 0, "amount": 10},
                       {"kind": "move_all", "player": 0, "zones": ["graveyard"], "to": "exile"}]]}"#,
    )
    .unwrap();
    let out: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(out["state"]["players"][0]["life"], 10);
    assert_eq!(out["state"]["objects"][0]["zone"], "exile");
}

/// The README's JSON: its `json` blocks, and the code that begins like an object or a list, but
/// for what only shows a form (`{"effect": id}`, `{"kind": "reveal", "filter": {...}}`).
fn json_of_the_readme() -> Vec<(String, serde_json::Value)> {
    let mut found = vec![];
    for (i, text) in include_str!("../../README.md").split("```").enumerate() {
        if i % 2 == 1 {
            let block = text.strip_prefix("json").map(str::trim);
            // One is a field by itself.
            found.extend(block.map(|b| match b.starts_with('"') {
                true => format!("{{{b}}}"),
                false => b.to_owned(),
            }));
        } else {
            let code = text.split('`').skip(1).step_by(2);
            found.extend(
                code.filter(|c| c.starts_with(['{', '[']))
                    .map(str::to_owned),
            );
        }
    }
    let parsed = found.into_iter().filter_map(|text| {
        let value = serde_json::from_str(&text);
        let form = ["...", ": <", " | "].iter().any(|m| text.contains(m));
        let example = text.contains(r#""kind""#) && !form;
        assert!(value.is_ok() || !example, "{text}: {value:?}");
        Some((text, value.ok()?))
    });
    parsed.collect()
}

/// Whether `v` is a `T`, with no field that a `T` doesn't have.
fn is<T: serde::Serialize + serde::de::DeserializeOwned>(v: &serde_json::Value) -> bool {
    fn within(part: &serde_json::Value, whole: &serde_json::Value) -> bool {
        if let (Some(p), Some(w)) = (part.as_object(), whole.as_object()) {
            p.iter()
                .all(|(k, v)| w.get(k).is_some_and(|w| within(v, w)))
        } else if let (Some(p), Some(w)) = (part.as_array(), whole.as_array()) {
            p.len() == w.len() && p.iter().zip(w).all(|(p, w)| within(p, w))
        } else {
            part == whole
        }
    }
    let typed = serde_json::from_value::<T>(v.clone());
    typed.is_ok_and(|t| within(v, &serde_json::to_value(t).unwrap()))
}

#[test]
fn json_examples_in_the_readme_are_in_the_format() {
    let examples = json_of_the_readme();
    assert!(examples.len() > 40, "{}", examples.len());
    for (text, v) in &examples {
        let forms = [
            is::<Input>(v),
            is::<Effect>(v),
            is::<Restriction>(v),
            is::<Pattern>(v),
            is::<Action>(v),
            is::<Template>(v),
            is::<Condition>(v),
            is::<Event>(v),
            is::<Vec<Event>>(v),
            is::<EnterStatus>(&v["enter"]),
            is::<Vec<Zone>>(v),
            is::<Decision>(v),
            is::<Answer>(v),
            is::<OptionValue>(v),
        ];
        assert!(forms.contains(&true), "{text}");
    }
    // A field that the format doesn't have is found.
    let typo = serde_json::json!({"kind": "mill", "player": 0, "number": 1, "count": 1});
    assert!(!is::<Event>(&typo));
}
