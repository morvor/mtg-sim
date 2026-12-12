//! CR 603.2d: effects that make triggered abilities trigger additional times, with a cause
//! (any event, a creature dying, a legendary permanent or an artifact leaving) and whose
//! abilities (permanents you control matching a filter, the equipped creature, "this
//! creature or an emblem you own"), with an "as long as" condition; each adds one.
mod common;
use common::*;
use mtg_data::{cr, ruling};

fn additional(cause: TriggerCause, abilities_of: AbilitiesOf) -> StaticEffect {
    StaticEffect::AdditionalTrigger {
        cause,
        abilities_of,
        as_long_as: true,
    }
}

fn permanents(filter: Filter) -> AbilitiesOf {
    AbilitiesOf::Permanents { filter }
}

fn dying(mut o: Object) -> Object {
    o.damage = 99;
    o
}

/// "Whenever a creature dies, ..." on a permanent.
fn watcher(o: Object, label: &str) -> Object {
    trigger(
        o,
        label,
        TriggerEvent::Dies {
            filter: creatures(),
        },
    )
}

fn count(s: &State, label: &str) -> usize {
    s.stack.iter().filter(|x| x.label == label).count()
}

fn subtype(s: &str) -> Filter {
    Filter {
        subtypes: vec![s.into()],
        ..Filter::default()
    }
}

/// Drivnod, Carnage Dominus — "If a creature dying causes a triggered ability of a
/// permanent you control to trigger, that ability triggers an additional time."
fn drivnod(id: ObjId, c: PlayerId) -> Object {
    legendary(statics(
        creature(id, "Drivnod, Carnage Dominus", c, 8, 3),
        vec![additional(
            TriggerCause::Dying {
                filter: creatures(),
            },
            AbilitiesOf::default(),
        )],
    ))
}

#[test]
fn drivnod_creature_dying_not_sacrifice_and_itself_dying() {
    cr!("603.2d", "603.10a");
    ruling!("Drivnod, Carnage Dominus", "including Drivnod itself dying");
    ruling!(
        "Drivnod, Carnage Dominus",
        "an ability that triggers \"whenever you sacrifice a creature\" triggers only once"
    );
    let mut s = game(2);
    s.objects.push(dying(drivnod(1, P1)));
    s.objects.push(watcher(
        permanent(2, "Watcher", P1, &[CardType::Enchantment]),
        "watch",
    ));
    s.objects.push(watcher(
        permanent(3, "Their Watcher", P2, &[CardType::Enchantment]),
        "theirs",
    ));
    run(&mut s);
    assert_eq!(count(&s, "watch"), 2);
    assert_eq!(
        count(&s, "theirs"),
        1,
        "only permanents Drivnod's controller controls"
    );
    // A Saga's sacrifice (704.5s) isn't a creature dying; a "whenever you sacrifice"
    // ability of a creature Saga triggers once.
    let mut s = game(2);
    s.objects.push(drivnod(1, P1));
    let mut saga = with_counters(
        permanent(
            2,
            "Creature Saga",
            P1,
            &[CardType::Enchantment, CardType::Creature],
        ),
        "lore",
        1,
    );
    saga.toughness = 1;
    saga.subtypes.push("Saga".into());
    s.objects.push(trigger(
        saga,
        "chapter 1",
        TriggerEvent::Chapter { chapter: 1 },
    ));
    s.objects.push(trigger(
        permanent(3, "Sac Watcher", P1, &[CardType::Enchantment]),
        "sacrificed",
        TriggerEvent::Sacrificed {
            filter: Filter {
                controller: Rel::You,
                ..Filter::default()
            },
        },
    ));
    s.objects.push(watcher(
        permanent(4, "Watcher", P1, &[CardType::Enchantment]),
        "watch",
    ));
    run(&mut s);
    assert_eq!(count(&s, "sacrificed"), 1);
    assert_eq!(count(&s, "watch"), 2);
}

#[test]
fn several_effects_each_add_one() {
    cr!("603.2d");
    ruling!(
        "Drivnod, Carnage Dominus",
        "a creature dying causes abilities to trigger three times, not four"
    );
    // Teysa Karlov and Drivnod: three times.
    let mut s = game(2);
    s.objects.push(drivnod(1, P1));
    s.objects.push(legendary(statics(
        creature(2, "Teysa Karlov", P1, 2, 4),
        vec![StaticEffect::DyingTriggersAdditionalTime],
    )));
    s.objects.push(watcher(
        permanent(3, "Watcher", P1, &[CardType::Enchantment]),
        "watch",
    ));
    s.objects.push(dying(creature(4, "Bear", P2, 2, 2)));
    run(&mut s);
    assert_eq!(count(&s, "watch"), 3);
}

#[test]
fn annie_joins_up_any_event_legendary_creatures() {
    cr!("603.2d", "603.10a", "700.4");
    ruling!(
        "Annie Joins Up",
        "it just causes the ability to trigger an additional time"
    );
    // Annie Joins Up — "If a triggered ability of a legendary creature you control
    // triggers, that ability triggers an additional time." Any trigger event: a dying
    // noncreature permanent, a player losing.
    let mut s = game(3);
    s.objects.push(statics(
        legendary(permanent(1, "Annie Joins Up", P1, &[CardType::Enchantment])),
        vec![additional(
            TriggerCause::Any,
            permanents(Filter {
                types: vec![CardType::Creature],
                supertypes: vec![Supertype::Legendary],
                ..Filter::default()
            }),
        )],
    ));
    s.objects.push(trigger(
        legendary(creature(2, "Legend", P1, 2, 2)),
        "legend sees an artifact",
        TriggerEvent::Dies {
            filter: Filter {
                types: vec![CardType::Artifact],
                ..Filter::default()
            },
        },
    ));
    s.objects.push(trigger(
        legendary(creature(3, "Legend Two", P1, 2, 2)),
        "legend sees a loss",
        TriggerEvent::PlayerLosesGame { player: Rel::Any },
    ));
    s.objects.push(trigger(
        creature(4, "Nonlegendary", P1, 2, 2),
        "plain",
        TriggerEvent::PlayerLosesGame { player: Rel::Any },
    ));
    // An artifact Aura attached to nothing (704.5m); P3 at 0 life.
    let mut aura = permanent(5, "Artifact Aura", P2, &[CardType::Artifact]);
    aura.subtypes.push("Aura".into());
    s.objects.push(aura);
    s.players[2].life = 0;
    run(&mut s);
    assert_eq!(count(&s, "legend sees an artifact"), 2);
    assert_eq!(count(&s, "legend sees a loss"), 2);
    assert_eq!(count(&s, "plain"), 1);
}

#[test]
fn harmonic_prodigy_a_shaman_or_another_wizard() {
    cr!("603.2d");
    // Harmonic Prodigy — "If a triggered ability of a Shaman or another Wizard you control
    // triggers, that ability triggers an additional time."
    let mut s = game(2);
    let mut prodigy = statics(
        creature(1, "Harmonic Prodigy", P1, 1, 3),
        vec![additional(
            TriggerCause::Any,
            permanents(Filter {
                any_of: vec![
                    subtype("Shaman"),
                    Filter {
                        subtypes: vec!["Wizard".into()],
                        this: Some(false),
                        ..Filter::default()
                    },
                ],
                ..Filter::default()
            }),
        )],
    );
    prodigy.subtypes = vec!["Human".into(), "Wizard".into()];
    s.objects.push(watcher(prodigy, "prodigy"));
    let mut shaman = creature(2, "Shaman", P1, 1, 1);
    shaman.subtypes.push("Shaman".into());
    s.objects.push(watcher(shaman, "shaman"));
    let mut wizard = creature(3, "Wizard", P1, 1, 1);
    wizard.subtypes.push("Wizard".into());
    s.objects.push(watcher(wizard, "wizard"));
    s.objects.push(watcher(creature(4, "Elf", P1, 1, 1), "elf"));
    s.objects.push(dying(creature(5, "Bear", P2, 2, 2)));
    run(&mut s);
    assert_eq!(
        [
            count(&s, "prodigy"),
            count(&s, "shaman"),
            count(&s, "wizard"),
            count(&s, "elf")
        ],
        [1, 2, 2, 1]
    );
}

#[test]
fn roaming_throne_two_of_them() {
    cr!("603.2d");
    ruling!(
        "Roaming Throne",
        "If you control two Roaming Thrones with the same chosen creature type, triggered abilities of other creatures you control of the chosen type trigger three times."
    );
    // "If a triggered ability of another creature you control of the chosen type
    // triggers, it triggers an additional time." Chosen type: Elf.
    let throne = |id| {
        let mut t = statics(
            permanent(
                id,
                "Roaming Throne",
                P1,
                &[CardType::Artifact, CardType::Creature],
            ),
            vec![additional(
                TriggerCause::Any,
                permanents(Filter {
                    types: vec![CardType::Creature],
                    subtypes: vec!["Elf".into()],
                    this: Some(false),
                    ..Filter::default()
                }),
            )],
        );
        t.toughness = 4;
        t.subtypes = vec!["Golem".into(), "Elf".into()];
        t
    };
    let mut s = game(2);
    s.objects.push(watcher(throne(1), "throne 1"));
    s.objects.push(throne(2));
    let mut elf = creature(3, "Elf", P1, 1, 1);
    elf.subtypes.push("Elf".into());
    s.objects.push(watcher(elf, "elf"));
    s.objects.push(dying(creature(5, "Bear", P2, 2, 2)));
    run(&mut s);
    assert_eq!(count(&s, "elf"), 3);
    // Throne 1's own ability: only the other Throne applies to it.
    assert_eq!(count(&s, "throne 1"), 2);
}

#[test]
fn delney_power_two_or_less_as_it_was() {
    cr!("603.2d", "603.10a", "122.1a");
    ruling!(
        "Delney, Streetwise Lookout",
        "abilities of creatures you control with power 2 or less trigger three times"
    );
    // "If a triggered ability of a creature you control with power 2 or less triggers, that
    // ability triggers an additional time." Two Delneys (not legendary here, to keep the
    // legend rule out); a 2/2 with a +1/+1 counter is power 3.
    let delney = |id| {
        statics(
            creature(id, "Delney, Streetwise Lookout", P1, 2, 2),
            vec![additional(
                TriggerCause::Any,
                permanents(Filter {
                    types: vec![CardType::Creature],
                    power: Some(Range::at_most(2)),
                    ..Filter::default()
                }),
            )],
        )
    };
    let mut s = game(2);
    s.objects.push(delney(1));
    s.objects.push(delney(2));
    s.objects
        .push(watcher(creature(3, "Small", P1, 1, 1), "small"));
    s.objects.push(with_counters(
        watcher(creature(4, "Grown", P1, 2, 2), "grown"),
        "+1/+1",
        1,
    ));
    s.objects.push(dying(creature(5, "Bear", P2, 2, 2)));
    run(&mut s);
    assert_eq!(count(&s, "small"), 3);
    assert_eq!(count(&s, "grown"), 1);
}

#[test]
fn jabs_permanents_you_control_but_dont_own() {
    cr!("603.2d");
    // Jabs, Mistress of Mockery — "If a triggered ability of a permanent you control but
    // don't own triggers, that ability triggers an additional time."
    let mut s = game(2);
    s.objects.push(legendary(statics(
        creature(1, "Jabs, Mistress of Mockery", P1, 2, 3),
        vec![additional(
            TriggerCause::Any,
            permanents(Filter {
                owner: Rel::NotYou,
                ..Filter::default()
            }),
        )],
    )));
    let mut stolen = watcher(creature(2, "Stolen", P2, 1, 1), "stolen");
    stolen.controller = P1;
    s.objects.push(stolen);
    s.objects.push(watcher(creature(3, "Own", P1, 1, 1), "own"));
    s.objects
        .push(watcher(creature(4, "Theirs", P2, 1, 1), "theirs"));
    s.objects.push(dying(creature(5, "Bear", P2, 2, 2)));
    run(&mut s);
    assert_eq!(
        [count(&s, "stolen"), count(&s, "own"), count(&s, "theirs")],
        [2, 1, 1]
    );
}

#[test]
fn fractured_realm_chapter_abilities_and_state_triggers() {
    cr!("603.2d", "715.2b", "603.8");
    // Fractured Realm — "If a triggered ability of a permanent you control triggers, that
    // ability triggers an additional time." A Saga's chapter ability and a state trigger.
    let mut s = game(2);
    s.objects.push(statics(
        permanent(1, "Fractured Realm", P1, &[CardType::Enchantment]),
        vec![additional(TriggerCause::Any, AbilitiesOf::default())],
    ));
    let mut saga = permanent(2, "Saga", P1, &[CardType::Enchantment]);
    saga.subtypes.push("Saga".into());
    saga.counters.insert("lore".into(), 1);
    let saga = trigger(saga, "chapter 1", TriggerEvent::Chapter { chapter: 1 });
    let saga = trigger(saga, "chapter 2", TriggerEvent::Chapter { chapter: 2 });
    s.objects.push(saga);
    s.objects.push(trigger(
        permanent(3, "Hand Watcher", P1, &[CardType::Enchantment]),
        "empty hand",
        TriggerEvent::State {
            condition: StateCondition::NoCardsInHand,
        },
    ));
    s.events.push(Event::LoreCountersAdded {
        object: 2,
        before: 0,
        after: 1,
    });
    run(&mut s);
    assert_eq!(count(&s, "chapter 1"), 2);
    assert_eq!(count(&s, "empty hand"), 2);
    // Its instances on the stack: it doesn't trigger again.
    run(&mut s);
    assert_eq!(count(&s, "empty hand"), 2);
}

#[test]
fn wizards_staff_equipped_creature() {
    cr!("603.2d", "301.5");
    // Wizard's Staff — "If a triggered ability of equipped creature triggers, that ability
    // triggers an additional time."
    let mut s = game(2);
    s.objects.push(statics(
        equipment(1, "Wizard's Staff", P1, Some(Attachment::Object(2))),
        vec![additional(TriggerCause::Any, AbilitiesOf::Attached)],
    ));
    s.objects
        .push(watcher(creature(2, "Equipped", P1, 1, 1), "equipped"));
    s.objects
        .push(watcher(creature(3, "Other", P1, 1, 1), "other"));
    s.objects.push(dying(creature(5, "Bear", P2, 2, 2)));
    run(&mut s);
    assert_eq!([count(&s, "equipped"), count(&s, "other")], [2, 1]);
}

/// Gandalf the White — "If a legendary permanent or an artifact entering or leaving the
/// battlefield causes a triggered ability of a permanent you control to trigger, that
/// ability triggers an additional time."
fn gandalf(id: ObjId, c: PlayerId) -> Object {
    legendary(statics(
        creature(id, "Gandalf the White", c, 4, 5),
        vec![additional(
            TriggerCause::EnteringOrLeaving {
                filter: Filter {
                    any_of: vec![
                        Filter {
                            supertypes: vec![Supertype::Legendary],
                            ..Filter::default()
                        },
                        Filter {
                            types: vec![CardType::Artifact],
                            ..Filter::default()
                        },
                    ],
                    ..Filter::default()
                },
            },
            AbilitiesOf::default(),
        )],
    ))
}

#[test]
fn gandalf_the_white_legendary_or_artifact_leaving() {
    cr!("603.2d", "603.10a");
    ruling!(
        "Gandalf the White",
        "You don't need to control the permanent entering or leaving the battlefield"
    );
    ruling!(
        "Gandalf the White",
        "would trigger twice if a legendary creature or an artifact creature dies"
    );
    let mut s = game(2);
    s.objects.push(gandalf(1, P1));
    s.objects.push(watcher(
        permanent(2, "Watcher", P1, &[CardType::Enchantment]),
        "watch",
    ));
    s.objects
        .push(dying(legendary(creature(3, "Their Legend", P2, 2, 2))));
    let mut ac = dying(creature(4, "Artifact Creature", P2, 2, 2));
    ac.card_types.push(CardType::Artifact);
    s.objects.push(ac);
    s.objects.push(dying(creature(5, "Bear", P2, 2, 2)));
    run(&mut s);
    assert_eq!(count(&s, "watch"), 2 + 2 + 1);
}

#[test]
fn gandalf_the_white_leaving_at_the_same_time() {
    cr!("603.2d", "603.10a");
    ruling!(
        "Gandalf the White",
        "at the same time as Gandalf the White (including Gandalf the White itself)"
    );
    // Gandalf itself dies: a "whenever a creature dies" ability triggers twice for it.
    let mut s = game(2);
    s.objects.push(dying(gandalf(1, P1)));
    s.objects.push(watcher(
        permanent(2, "Watcher", P1, &[CardType::Enchantment]),
        "watch",
    ));
    run(&mut s);
    assert_eq!(count(&s, "watch"), 2);
}

#[test]
fn the_masamune_this_creature_or_an_emblem_you_own() {
    cr!("603.2d", "114.4");
    ruling!(
        "The Masamune",
        "including the equipped creature itself dying"
    );
    // The Masamune grants equipped creature "If a creature dying causes a triggered ability
    // of this creature or an emblem you own to trigger, that ability triggers an additional
    // time." The equipped creature dies with another creature.
    let mut s = game(2);
    let mut equipped = statics(
        creature(1, "Equipped", P1, 2, 2),
        vec![additional(
            TriggerCause::Dying {
                filter: creatures(),
            },
            AbilitiesOf::ThisOrYourEmblems,
        )],
    );
    equipped = dying(watcher(equipped, "equipped"));
    s.objects.push(equipped);
    s.objects.push(equipment(
        2,
        "The Masamune",
        P1,
        Some(Attachment::Object(1)),
    ));
    let mut emblem = watcher(permanent(3, "Emblem", P1, &[CardType::Emblem]), "emblem");
    emblem.zone = Zone::Command;
    s.objects.push(emblem);
    let mut their_emblem = watcher(
        permanent(4, "Their Emblem", P2, &[CardType::Emblem]),
        "their emblem",
    );
    their_emblem.zone = Zone::Command;
    s.objects.push(their_emblem);
    s.objects
        .push(watcher(creature(5, "Other", P1, 1, 1), "other"));
    run(&mut s);
    assert_eq!(
        [
            count(&s, "equipped"),
            count(&s, "emblem"),
            count(&s, "their emblem"),
            count(&s, "other")
        ],
        [2, 2, 1, 1]
    );
}

#[test]
fn as_long_as_and_inert_causes() {
    cr!("603.2d");
    // Bifur, Melodic Rider — "As long as you have an enduring story, if a triggered ability
    // of a Dwarf you control triggers, that ability triggers an additional time." Without an
    // enduring story (the caller's condition): once.
    let bifur = |story: bool| {
        let mut b = legendary(statics(
            creature(1, "Bifur, Melodic Rider", P1, 4, 5),
            vec![StaticEffect::AdditionalTrigger {
                cause: TriggerCause::Any,
                abilities_of: permanents(subtype("Dwarf")),
                as_long_as: story,
            }],
        ));
        b.subtypes = vec!["Dwarf".into(), "Bard".into()];
        watcher(b, "bifur")
    };
    for (story, n) in [(false, 1), (true, 2)] {
        let mut s = game(2);
        s.objects.push(bifur(story));
        s.objects.push(dying(creature(5, "Bear", P2, 2, 2)));
        run(&mut s);
        assert_eq!(count(&s, "bifur"), n);
    }
    // A cause that doesn't occur here ("dealing combat damage"): no additional instance.
    let mut s = game(2);
    s.objects.push(statics(
        permanent(1, "Inert", P1, &[CardType::Enchantment]),
        vec![additional(
            TriggerCause::Inert {
                event: "combat damage".into(),
            },
            AbilitiesOf::default(),
        )],
    ));
    s.objects.push(watcher(
        permanent(2, "Watcher", P1, &[CardType::Enchantment]),
        "watch",
    ));
    s.objects.push(dying(creature(5, "Bear", P2, 2, 2)));
    run(&mut s);
    assert_eq!(count(&s, "watch"), 1);
}

#[test]
fn additional_trigger_json() {
    cr!("603.2d");
    let input = r#"{ "state": { "players": [ { "id": 1 }, { "id": 2 } ], "active_player": 1,
      "objects": [
        { "id": 1, "name": "Gandalf", "owner": 1, "controller": 1, "card_types": ["creature"],
          "power": 4, "toughness": 5,
          "statics": [ { "effect": { "kind": "additional_trigger",
            "cause": { "kind": "entering_or_leaving",
                       "filter": { "any_of": [ { "supertypes": ["legendary"] }, { "types": ["artifact"] } ] } } } } ],
          "triggers": [ { "label": "watch", "event": { "kind": "dies", "filter": {} } } ] },
        { "id": 2, "name": "Relic", "owner": 2, "controller": 2,
          "card_types": ["artifact", "creature"], "power": 1, "toughness": 0 } ] } }"#;
    let out: Output = serde_json::from_str(&settle_json(input).unwrap()).unwrap();
    assert_eq!(out.state.stack.len(), 2);
}
