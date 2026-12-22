//! CR 701.19b: "If this creature would be destroyed, regenerate it" (Clergy of the Holy
//! Nimbus, Knight of the Holy Nimbus, Mossbridge Troll) replaces each destruction; 701.19c
//! ("can't be regenerated"); 616.1 (choosing between it and a regeneration shield).
mod common;
use common::*;
use mtg_data::{cr, ruling};

fn regenerates(o: Object) -> Object {
    statics(o, vec![StaticEffect::Regenerate { affects: this() }])
}

fn regenerated(r: &SettleResult) -> Vec<(ObjId, Option<ObjId>)> {
    checks(r)
        .iter()
        .flatten()
        .filter_map(|p| match &p.event {
            Event::Regenerated { object, by_static } => Some((*object, *by_static)),
            _ => None,
        })
        .collect()
}

#[test]
fn clergy_of_the_holy_nimbus_regenerates_every_time() {
    cr!("701.19b", "704.5g", "704.5h");
    let mut s = game(2);
    let mut clergy = regenerates(creature(1, "Clergy of the Holy Nimbus", P1, 1, 1));
    clergy.damage = 3;
    clergy.combat.blocking = true;
    s.objects.push(clergy);
    let r = run(&mut s);
    assert_eq!(regenerated(&r), vec![(1, Some(1))]);
    let c = named(&s, "Clergy of the Holy Nimbus");
    assert_eq!(
        (c.zone, c.damage, c.tapped, c.combat.blocking),
        (Zone::Battlefield, 0, true, false)
    );
    // Again (no shield was used up), this time deathtouch damage.
    s.objects[0].damage = 1;
    s.objects[0].deathtouch_damage = true;
    let r = run(&mut s);
    assert_eq!(regenerated(&r), vec![(1, Some(1))]);
    assert_eq!(zone(&s, "Clergy of the Holy Nimbus"), Zone::Battlefield);
}

#[test]
fn only_destruction_is_replaced() {
    cr!("701.19b", "704.5f", "704.5j");
    // Toughness 0 (704.5f) and the legend rule (704.5j) aren't destruction.
    let mut s = game(2);
    s.objects.push(with_counters(
        regenerates(creature(1, "Clergy of the Holy Nimbus", P1, 1, 1)),
        "-1/-1",
        1,
    ));
    let mut a = legendary(regenerates(creature(2, "Legend", P1, 2, 2)));
    a.damage = 2;
    let b = legendary(regenerates(creature(3, "Legend", P1, 2, 2)));
    s.objects.extend([a, b]);
    // Keep the second: the first is both destroyed (lethal damage) and put into the
    // graveyard by the legend rule (reading 17).
    let r = settle_with(&mut s, vec![Answer::Object { id: 3 }]);
    assert!(regenerated(&r).is_empty());
    assert_eq!(zone(&s, "Clergy of the Holy Nimbus"), Zone::Graveyard);
    assert_eq!(zones_of(&s, "Legend").len(), 2);
    assert!(zones_of(&s, "Legend").contains(&Zone::Graveyard));
}

#[test]
fn knight_of_the_holy_nimbus_cant_be_regenerated_wins() {
    cr!("701.19c", "701.19b");
    ruling!(
        "Knight of the Holy Nimbus",
        "This includes its own effect as well as regeneration shields from other sources."
    );
    let mut s = game(2);
    let mut knight = regenerates(creature(1, "Knight of the Holy Nimbus", P1, 2, 2));
    knight.damage = 2;
    knight.cant_be_regenerated = true;
    knight.regeneration_shields = 1;
    s.objects.push(knight);
    let r = run(&mut s);
    assert!(regenerated(&r).is_empty());
    assert_eq!(zone(&s, "Knight of the Holy Nimbus"), Zone::Graveyard);
}

#[test]
fn mossbridge_troll_static_and_a_shield_its_controller_chooses() {
    cr!("616.1", "616.1e", "701.19a", "701.19b", "101.4");
    ruling!(
        "Mossbridge Troll",
        "It retains that shield even if it's used."
    );
    let troll = || {
        let mut t = regenerates(creature(1, "Mossbridge Troll", P2, 5, 5));
        t.damage = 5;
        t.regeneration_shields = 1;
        t
    };
    // Default (first listed): the static ability; the shield stays.
    let mut s = game(2);
    s.objects.push(troll());
    let r = run(&mut s);
    assert_eq!(r.decisions.len(), 1);
    assert_eq!(
        r.decisions[0].decision,
        Decision::RegenerationReplacement {
            player: P2,
            object: 1
        }
    );
    assert_eq!(regenerated(&r), vec![(1, Some(1))]);
    assert_eq!(named(&s, "Mossbridge Troll").regeneration_shields, 1);
    // Choosing the shield uses it up.
    let mut s = game(2);
    s.objects.push(troll());
    let r = settle_with(&mut s, vec![Answer::Yes { yes: false }]);
    assert_eq!(regenerated(&r), vec![(1, None)]);
    assert_eq!(named(&s, "Mossbridge Troll").regeneration_shields, 0);
    assert_eq!(zone(&s, "Mossbridge Troll"), Zone::Battlefield);
}

#[test]
fn a_static_regenerating_other_permanents_while_it_leaves() {
    cr!("701.19b", "704.3");
    // "If a Wall you control would be destroyed, regenerate it" (a filter), from a source
    // destroyed in the same check: the replacement is applied as things were before the
    // check, and the source itself is a Wall too.
    let mut s = game(2);
    let mut src = statics(
        creature(1, "Wall Keeper", P1, 0, 1),
        vec![StaticEffect::Regenerate {
            affects: Filter {
                subtypes: vec!["Wall".into()],
                controller: Rel::You,
                ..Filter::default()
            },
        }],
    );
    src.damage = 1;
    s.objects.push(src);
    let mut wall = creature(2, "Wall", P1, 0, 4);
    wall.subtypes.push("Wall".into());
    wall.damage = 4;
    s.objects.push(wall);
    let mut theirs = creature(3, "Their Wall", P2, 0, 4);
    theirs.subtypes.push("Wall".into());
    theirs.damage = 4;
    s.objects.push(theirs);
    let r = run(&mut s);
    assert_eq!(regenerated(&r), vec![(2, Some(1))]);
    assert_eq!(zone(&s, "Wall Keeper"), Zone::Graveyard);
    assert_eq!(zone(&s, "Their Wall"), Zone::Graveyard);
}

#[test]
fn static_regeneration_json() {
    cr!("701.19b");
    let input = r#"{ "state": { "players": [ { "id": 1 }, { "id": 2 } ], "active_player": 1,
      "objects": [ { "id": 1, "name": "Clergy", "owner": 1, "controller": 1,
        "card_types": ["creature"], "power": 1, "toughness": 1, "damage": 1,
        "statics": [ { "effect": { "kind": "regenerate", "affects": { "this": true } } } ] } ] } }"#;
    let out: Output = serde_json::from_str(&settle_json(input).unwrap()).unwrap();
    assert_eq!(out.state.objects[0].zone, Zone::Battlefield);
    assert!(out.state.objects[0].tapped);
}
