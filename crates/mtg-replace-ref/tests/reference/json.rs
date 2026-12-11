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
