//! CR 603.2c with 704.3: "whenever one or more [filter] die / leave the battlefield" abilities
//! trigger once per event, and everything one state-based-action check does is one event;
//! players leaving the game (800.4a) are further events. Also "this ability triggers only
//! once each turn", "during your turn", "without dying" and attacking creatures from last
//! known information (603.10a).
mod common;
use common::*;
use mtg_data::{cr, ruling};

fn one_or_more(o: Object, label: &str, what: LeaveKind, filter: Filter) -> Object {
    trigger(o, label, TriggerEvent::OneOrMore { what, filter })
}

fn once_each_turn(mut o: Object) -> Object {
    for t in &mut o.triggers {
        t.once_each_turn = true;
    }
    o
}

fn dying(mut o: Object) -> Object {
    o.damage = 99;
    o
}

fn enchantment(id: ObjId, name: &str, c: PlayerId) -> Object {
    permanent(id, name, c, &[CardType::Enchantment])
}

fn count(s: &State, label: &str) -> usize {
    s.stack.iter().filter(|x| x.label == label).count()
}

/// Nefarious Imp — "Whenever one or more permanents you control leave the battlefield,
/// scry 1." (no once-each-turn limit)
fn nefarious_imp(id: ObjId, c: PlayerId) -> Object {
    one_or_more(
        creature(id, "Nefarious Imp", c, 2, 1),
        "Nefarious Imp",
        LeaveKind::LeavesBattlefield,
        Filter {
            controller: Rel::You,
            ..Filter::default()
        },
    )
}

/// A creature with "other creatures you control get +0/+1", and lethal damage: when it dies
/// (first check), a 1/1 with 1 damage it kept alive dies in the second check.
fn two_checks(s: &mut State, c: PlayerId) {
    let mut lord = statics(
        creature(50, "Lord", c, 1, 1),
        vec![StaticEffect::ModifyPt {
            power: 0,
            toughness: 1,
            affects: Filter {
                types: vec![CardType::Creature],
                controller: Rel::You,
                this: Some(false),
                ..Filter::default()
            },
        }],
    );
    lord.damage = 1;
    s.objects.push(lord);
    let mut kept = creature(51, "Kept Alive", c, 1, 1);
    kept.damage = 1;
    s.objects.push(kept);
}

#[test]
fn xanders_wake_one_trigger_for_one_check() {
    cr!("603.2c", "704.3");
    // "Whenever one or more creatures you control die, ..." Three of P1's creatures and one
    // of P2's die in one check: one trigger.
    let mut s = game(2);
    s.objects.push(one_or_more(
        enchantment(1, "Xander's Wake", P1),
        "Xander's Wake",
        LeaveKind::Dies,
        creatures_you_control(),
    ));
    for i in 0..3 {
        s.objects.push(dying(creature(10 + i, "Mine", P1, 1, 1)));
    }
    s.objects.push(dying(creature(20, "Theirs", P2, 1, 1)));
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Xander's Wake"]);
    assert_eq!(triggered(&r).len(), 1);
    // Only an opponent's creature dies: no trigger.
    let mut s = game(2);
    s.objects.push(one_or_more(
        enchantment(1, "Xander's Wake", P1),
        "Xander's Wake",
        LeaveKind::Dies,
        creatures_you_control(),
    ));
    s.objects.push(dying(creature(20, "Theirs", P2, 1, 1)));
    run(&mut s);
    assert!(s.stack.is_empty());
}

#[test]
fn each_check_is_its_own_event() {
    cr!("603.2c", "704.3", "117.5");
    // Two checks, each with a creature of P1's dying: Nefarious Imp triggers twice.
    let mut s = game(2);
    s.objects.push(nefarious_imp(1, P1));
    two_checks(&mut s, P1);
    let r = run(&mut s);
    assert_eq!(checks(&r).len(), 2);
    assert_eq!(count(&s, "Nefarious Imp"), 2);
}

#[test]
fn once_each_turn_across_checks_and_recorded() {
    cr!("603.2c", "704.3");
    ruling!(
        "G'raha Tia",
        "its last ability will trigger once (as long as it hasn't already triggered this turn)"
    );
    // Vraan, Executioner Thane — "Whenever one or more other creatures you control die, ...
    // This ability triggers only once each turn."
    let vraan = |id| {
        once_each_turn(one_or_more(
            legendary(creature(id, "Vraan, Executioner Thane", P1, 2, 2)),
            "Vraan",
            LeaveKind::Dies,
            Filter {
                types: vec![CardType::Creature],
                controller: Rel::You,
                this: Some(false),
                ..Filter::default()
            },
        ))
    };
    let mut s = game(2);
    s.objects.push(vraan(1));
    two_checks(&mut s, P1);
    let r = run(&mut s);
    assert_eq!(checks(&r).len(), 2);
    assert_eq!(count(&s, "Vraan"), 1);
    assert!(named(&s, "Vraan, Executioner Thane").triggers[0].triggered_this_turn);
    // Already triggered this turn (as given): no trigger.
    let mut s = game(2);
    let mut v = vraan(1);
    v.triggers[0].triggered_this_turn = true;
    s.objects.push(v);
    s.objects.push(dying(creature(10, "Mine", P1, 1, 1)));
    run(&mut s);
    assert!(s.stack.is_empty());
    // G'raha Tia — "Whenever one or more other creatures and/or artifacts you control die,
    // draw a card. This ability triggers only once each turn." It and others die at once.
    let mut s = game(2);
    s.objects.push(dying(once_each_turn(one_or_more(
        legendary(creature(1, "G'raha Tia", P1, 3, 5)),
        "G'raha Tia",
        LeaveKind::Dies,
        Filter {
            types: vec![CardType::Creature, CardType::Artifact],
            controller: Rel::You,
            this: Some(false),
            ..Filter::default()
        },
    ))));
    s.objects.push(dying(creature(10, "Mine", P1, 1, 1)));
    let mut art = permanent(
        11,
        "Artifact Creature",
        P1,
        &[CardType::Artifact, CardType::Creature],
    );
    art.toughness = 0;
    s.objects.push(art);
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["G'raha Tia"]);
    assert_eq!(triggered(&r).len(), 1);
}

#[test]
fn source_dying_with_the_others_still_triggers() {
    cr!("603.10a", "603.6c");
    ruling!(
        "Morbid Opportunist",
        "If Morbid Opportunist dies at the same time as one or more other creatures, Morbid Opportunist's ability still triggers."
    );
    ruling!(
        "Sally Sparrow",
        "If Sally Sparrow leaves the battlefield at the same time as the other creatures, its last ability will trigger."
    );
    // Morbid Opportunist — "Whenever one or more other creatures die, draw a card. This
    // ability triggers only once each turn."
    let mut s = game(2);
    s.objects.push(dying(once_each_turn(one_or_more(
        creature(1, "Morbid Opportunist", P1, 1, 3),
        "Morbid Opportunist",
        LeaveKind::Dies,
        Filter {
            types: vec![CardType::Creature],
            this: Some(false),
            ..Filter::default()
        },
    ))));
    s.objects.push(dying(creature(10, "Theirs", P2, 1, 1)));
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Morbid Opportunist"]);
    // Alone, it doesn't see itself ("other").
    let mut s = game(2);
    s.objects.push(dying(one_or_more(
        creature(1, "Morbid Opportunist", P1, 1, 3),
        "Morbid Opportunist",
        LeaveKind::Dies,
        Filter {
            types: vec![CardType::Creature],
            this: Some(false),
            ..Filter::default()
        },
    )));
    run(&mut s);
    assert!(s.stack.is_empty());
    // Sally Sparrow — "Whenever one or more other creatures you control leave the
    // battlefield, investigate. This ability triggers only once each turn."
    let mut s = game(2);
    s.objects.push(dying(once_each_turn(one_or_more(
        legendary(creature(1, "Sally Sparrow", P1, 2, 3)),
        "Sally Sparrow",
        LeaveKind::LeavesBattlefield,
        Filter {
            types: vec![CardType::Creature],
            controller: Rel::You,
            this: Some(false),
            ..Filter::default()
        },
    ))));
    s.objects.push(dying(creature(10, "Mine", P1, 1, 1)));
    s.objects.push(dying(creature(11, "Mine too", P1, 1, 1)));
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Sally Sparrow"]);
}

#[test]
fn rinoa_and_eomer_attacking_creatures_from_last_known_information() {
    cr!("603.10a", "603.2c");
    ruling!(
        "Rinoa, Angel Wing",
        "Rinoa's last ability will still trigger and see all of those creatures, including Rinoa"
    );
    ruling!(
        "Éomer, Marshal of Rohan",
        "Éomer, Marshal of Rohan's last ability will trigger"
    );
    // Rinoa, Angel Wing — "Whenever one or more attacking creatures you control die, ..."
    let rinoa = |attacking: bool| {
        let mut o = dying(one_or_more(
            legendary(creature(1, "Rinoa, Angel Wing", P1, 2, 4)),
            "Rinoa",
            LeaveKind::Dies,
            Filter {
                types: vec![CardType::Creature],
                controller: Rel::You,
                attacking: Some(true),
                ..Filter::default()
            },
        ));
        o.combat.attacking = attacking;
        o
    };
    let mut s = game(2);
    s.objects.push(rinoa(true));
    let mut other = dying(creature(10, "Attacker", P1, 1, 1));
    other.combat.attacking = true;
    s.objects.push(other);
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Rinoa"]);
    assert_eq!(triggered(&r).len(), 1);
    // A creature that isn't attacking doesn't count.
    let mut s = game(2);
    s.objects.push(rinoa(false));
    s.objects
        .push(dying(creature(10, "Not attacking", P1, 1, 1)));
    run(&mut s);
    assert!(s.stack.is_empty());
    // Éomer — "Whenever one or more other attacking legendary creatures you control die,
    // ... This ability triggers only once each turn."
    let mut s = game(2);
    let mut eomer = dying(once_each_turn(one_or_more(
        legendary(creature(1, "Éomer, Marshal of Rohan", P1, 4, 4)),
        "Éomer",
        LeaveKind::Dies,
        Filter {
            types: vec![CardType::Creature],
            supertypes: vec![Supertype::Legendary],
            controller: Rel::You,
            attacking: Some(true),
            this: Some(false),
            ..Filter::default()
        },
    )));
    eomer.combat.attacking = true;
    s.objects.push(eomer);
    let mut l = dying(legendary(creature(10, "Legend", P1, 1, 1)));
    l.combat.attacking = true;
    s.objects.push(l);
    let mut nl = dying(creature(11, "Not legendary", P1, 1, 1));
    nl.combat.attacking = true;
    s.objects.push(nl);
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Éomer"]);
}

#[test]
fn dour_port_mage_leaving_without_dying() {
    cr!("603.6c", "603.10a", "704.7");
    ruling!(
        "Dour Port-Mage",
        "go to any zone other than the graveyard from the battlefield"
    );
    ruling!("Dour Port-Mage", "its first ability will still trigger");
    // Dour Port-Mage — "Whenever one or more other creatures you control leave the
    // battlefield without dying, draw a card." P1 at 0 life with Lich's Mirror: the Port-Mage
    // and P1's other creature are shuffled into the library (not dying): it triggers once.
    let mut s = game(2);
    s.players[0].life = 0;
    s.objects.push(one_or_more(
        creature(1, "Dour Port-Mage", P1, 1, 3),
        "Dour Port-Mage",
        LeaveKind::LeavesWithoutDying,
        Filter {
            types: vec![CardType::Creature],
            controller: Rel::You,
            this: Some(false),
            ..Filter::default()
        },
    ));
    s.objects.push(creature(2, "Bear", P1, 2, 2));
    s.objects.push(statics(
        permanent(3, "Lich's Mirror", P1, &[CardType::Artifact]),
        vec![StaticEffect::LoseReplacement {
            shuffle_into_library: true,
            life_becomes: Some(20),
        }],
    ));
    let r = run(&mut s);
    assert_eq!(zone(&s, "Bear"), Zone::Library);
    assert_eq!(triggered(&r).len(), 1);
    assert_eq!(triggered(&r)[0].label, "Dour Port-Mage");
    // Dying doesn't count.
    let mut s = game(2);
    s.objects.push(one_or_more(
        creature(1, "Dour Port-Mage", P1, 1, 3),
        "Dour Port-Mage",
        LeaveKind::LeavesWithoutDying,
        Filter {
            types: vec![CardType::Creature],
            controller: Rel::You,
            this: Some(false),
            ..Filter::default()
        },
    ));
    s.objects.push(dying(creature(2, "Bear", P1, 2, 2)));
    run(&mut s);
    assert!(s.stack.is_empty());
}

#[test]
fn players_leaving_are_separate_events() {
    cr!("800.4a", "704.3", "603.2c");
    // Three players. P2 is at 0 life. P1 controls a creature P2 owns, and one of P1's own
    // creatures dies in the same check. Nefarious Imp ("one or more permanents you control
    // leave the battlefield") triggers for the check and again for P2 leaving the game (P2's
    // creature leaves P1's battlefield with its owner).
    let mut s = game(3);
    s.players[1].life = 0;
    s.objects.push(nefarious_imp(1, P1));
    s.objects.push(dying(creature(2, "Mine", P1, 1, 1)));
    let mut borrowed = creature(3, "Borrowed", P2, 1, 1);
    borrowed.controller = P1;
    s.objects.push(borrowed);
    let r = run(&mut s);
    assert_eq!(count(&s, "Nefarious Imp"), 2);
    assert_eq!(triggered(&r).len(), 2);
    // Minthara of the Absolute — "... This ability triggers only once each turn.": once.
    let mut s = game(3);
    s.players[1].life = 0;
    s.objects.push(once_each_turn(one_or_more(
        legendary(creature(1, "Minthara of the Absolute", P1, 2, 4)),
        "Minthara",
        LeaveKind::LeavesBattlefield,
        Filter {
            controller: Rel::You,
            ..Filter::default()
        },
    )));
    s.objects.push(dying(creature(2, "Mine", P1, 1, 1)));
    let mut borrowed = creature(3, "Borrowed", P2, 1, 1);
    borrowed.controller = P1;
    s.objects.push(borrowed);
    run(&mut s);
    assert_eq!(count(&s, "Minthara"), 1);
}

#[test]
fn leaving_then_exiling_what_they_still_control() {
    cr!("800.4a", "603.2c");
    // 800.4a: the leaving player's owned objects leave the game; "then" the objects they
    // still control are exiled — two events. P2 leaves owning a creature and controlling
    // P3's: an ability "whenever one or more creatures leave the battlefield" of P1's
    // triggers for each.
    let mut s = game(3);
    s.players[1].life = 0;
    s.objects.push(one_or_more(
        enchantment(1, "Watcher", P1),
        "watch",
        LeaveKind::LeavesBattlefield,
        creatures(),
    ));
    s.objects.push(creature(2, "P2's own", P2, 1, 1));
    // P2 put it onto the battlefield from P3's library: P2 is its default controller.
    let mut stolen = creature(3, "P3's", P3, 1, 1);
    stolen.controller = P2;
    stolen.default_controller = Some(P2);
    s.objects.push(stolen);
    run(&mut s);
    assert_eq!(zone(&s, "P3's"), Zone::Exile);
    assert_eq!(count(&s, "watch"), 2);
}

#[test]
fn one_or_more_with_teysa_triggers_an_additional_time_per_event() {
    cr!("603.2d", "603.2c");
    ruling!(
        "Teysa Karlov",
        "The trigger event doesn't have to specifically refer to “creatures.”"
    );
    // The Skullspore Nexus — "Whenever one or more nontoken creatures you control die, ..."
    // with Teysa Karlov: two nontoken creatures dying at once trigger it twice (once, plus
    // one additional time), not four times.
    let mut s = game(2);
    s.objects.push(legendary(statics(
        creature(1, "Teysa Karlov", P1, 2, 4),
        vec![StaticEffect::DyingTriggersAdditionalTime],
    )));
    s.objects.push(one_or_more(
        legendary(permanent(
            2,
            "The Skullspore Nexus",
            P1,
            &[CardType::Artifact],
        )),
        "Skullspore",
        LeaveKind::Dies,
        Filter {
            types: vec![CardType::Creature],
            controller: Rel::You,
            token: Some(false),
            ..Filter::default()
        },
    ));
    s.objects.push(dying(creature(10, "A", P1, 1, 1)));
    s.objects.push(dying(creature(11, "B", P1, 1, 1)));
    let mut tok = dying(creature(12, "Token", P1, 1, 1));
    tok.token = true;
    s.objects.push(tok);
    run(&mut s);
    assert_eq!(count(&s, "Skullspore"), 2);
    // Ratchet, Rescue Racer — "Whenever one or more nontoken artifacts you control are put
    // into a graveyard from the battlefield, ..." A noncreature artifact: no additional time
    // (no creature died).
    let mut s = game(2);
    s.objects.push(legendary(statics(
        creature(1, "Teysa Karlov", P1, 2, 4),
        vec![StaticEffect::DyingTriggersAdditionalTime],
    )));
    s.objects.push(one_or_more(
        enchantment(2, "Ratchet", P1),
        "Ratchet",
        LeaveKind::PutIntoGraveyard,
        Filter {
            types: vec![CardType::Artifact],
            controller: Rel::You,
            token: Some(false),
            ..Filter::default()
        },
    ));
    // An artifact Aura attached to nothing (704.5m).
    let mut aura = permanent(10, "Artifact Aura", P1, &[CardType::Artifact]);
    aura.subtypes = vec!["Aura".into()];
    s.objects.push(aura);
    run(&mut s);
    assert_eq!(count(&s, "Ratchet"), 1);
}

#[test]
fn during_your_turn() {
    cr!("603.2c");
    // Oni-Cult Anvil — "Whenever one or more artifacts you control leave the battlefield
    // during your turn, ..."
    let anvil = || {
        let mut o = one_or_more(
            permanent(1, "Oni-Cult Anvil", P1, &[CardType::Artifact]),
            "Anvil",
            LeaveKind::LeavesBattlefield,
            Filter {
                types: vec![CardType::Artifact],
                controller: Rel::You,
                ..Filter::default()
            },
        );
        o.triggers[0].once_each_turn = true;
        o.triggers[0].during_your_turn = true;
        o
    };
    let doomed = || {
        let mut a = permanent(
            2,
            "Artifact Creature",
            P1,
            &[CardType::Artifact, CardType::Creature],
        );
        a.toughness = 0;
        a
    };
    let mut s = game(2);
    s.active_player = P2;
    s.objects.extend([anvil(), doomed()]);
    run(&mut s);
    assert!(s.stack.is_empty());
    let mut s = game(2);
    s.objects.extend([anvil(), doomed()]);
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Anvil"]);
}

#[test]
fn one_or_more_json_shape() {
    cr!("603.2c");
    let input = r#"{
      "state": {
        "players": [ { "id": 1 }, { "id": 2 } ],
        "active_player": 1,
        "objects": [
          { "id": 1, "name": "Xander's Wake", "owner": 1, "controller": 1,
            "card_types": ["enchantment"],
            "triggers": [ { "label": "wake", "once_each_turn": true,
              "event": { "kind": "one_or_more", "what": "dies",
                         "filter": { "types": ["creature"], "controller": "you",
                                     "attacking": true } } } ] },
          { "id": 2, "name": "A", "owner": 1, "controller": 1, "card_types": ["creature"],
            "power": 1, "toughness": 1, "damage": 1, "combat": { "attacking": true } },
          { "id": 3, "name": "B", "owner": 1, "controller": 1, "card_types": ["creature"],
            "power": 1, "toughness": 1, "damage": 1, "combat": { "attacking": true } }
        ]
      }
    }"#;
    let out: Output = serde_json::from_str(&settle_json(input).unwrap()).unwrap();
    assert_eq!(out.state.stack.len(), 1);
    assert!(out.state.objects[0].triggers[0].triggered_this_turn);
}
