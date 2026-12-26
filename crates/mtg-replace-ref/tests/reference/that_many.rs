//! "Prevent that damage and [remove / put] that many ..." when the damage can't be prevented
//! (CR 615.12; README reading 28), and "sacrifice that many permanents instead" (reading 3).

use crate::common::*;

const P: ObjectId = 10;

/// "If damage would be dealt to ~ [while it has a +1/+1 counter on it], prevent that damage and
/// [remove/put] that many +1/+1 counters" (`amount`: "that many" or "for each 1 damage
/// prevented this way"), on P0's creature with `counters` of them.
fn hydra(counters: u32, needs_one: bool, remove: bool, amount: AmountExpr) -> S {
    let mut s = S::new(2);
    s.creature(P, P0, "Hydra", 0, 0);
    s.obj(P).counters.insert("+1/+1".into(), counters);
    let on = RecipientExpr::Object(ObjExpr::Source);
    let counter = "+1/+1".to_string();
    s.eff(Effect::self_ability(
        1,
        P,
        P0,
        Pattern::damage(
            ObjFilter::any(),
            RecipientFilter::object(ObjFilter {
                has_counter: needs_one.then(|| counter.clone()),
                ..ObjFilter::this()
            }),
        ),
        Action::Prevent {
            amount: PreventAmount::All,
            then: vec![if remove {
                Template::RemoveCounters {
                    on,
                    counter,
                    amount,
                }
            } else {
                Template::PutCounters {
                    on,
                    counter,
                    amount,
                }
            }],
        },
    ));
    for id in [20, 21] {
        s.creature(id, P1, "Source", 3, 3);
    }
    s
}

pub fn hit(source: ObjectId, amount: u32, preventable: bool) -> Event {
    Event::Damage {
        source,
        recipient: Target::Object(P),
        amount,
        combat: false,
        preventable,
        produced_by: None,
    }
}

fn counters(out: &Outcome) -> u32 {
    out.state.obj(P).unwrap().counters["+1/+1"]
}

#[test]
fn polukranos_loses_that_many_counters_for_damage_that_cant_be_prevented() {
    cr!("615.12", "615.5", "615.12a");
    ruling!(
        "Polukranos, Unchained",
        "If damage that can't be prevented is dealt to Polukranos, the damage is dealt and you'll simultaneously remove that many +1/+1 counters from it, all before the game checks for lethal damage."
    );
    ruling!(
        "Protean Hydra",
        "it will also remove that many +1/+1 counters from Protean Hydra."
    );
    for (preventable, marked) in [(true, 0), (false, 2)] {
        let mut s = hydra(6, true, true, AmountExpr::EventDamage);
        s.step(vec![hit(20, 2, preventable)]);
        let out = s.run();
        assert_eq!(counters(&out), 4);
        assert_eq!(out.state.obj(P).unwrap().damage, marked);
        assert_eq!(out.applied(), vec![1]);
    }
}

#[test]
fn more_damage_than_counters_removes_them_all() {
    cr!("615.5", "609.3", "615.12");
    ruling!(
        "Polukranos, Unchained",
        "If an amount of damage would be dealt to Polukranos greater than the number of +1/+1 counters on it, all of that damage is prevented, and all of those counters are removed."
    );
    ruling!(
        "Protean Hydra",
        "If the amount of damage that would be dealt to Protean Hydra is greater than the number of +1/+1 counters on it, all the +1/+1 counters on Protean Hydra are removed from it."
    );
    for preventable in [true, false] {
        let mut s = hydra(2, true, true, AmountExpr::EventDamage);
        s.step(vec![hit(20, 5, preventable)]);
        // With no counter left, more damage isn't prevented.
        s.step(vec![hit(20, 1, true)]);
        let out = s.run();
        assert_eq!(counters(&out), 0);
        let marked = if preventable { 1 } else { 6 };
        assert_eq!(out.state.obj(P).unwrap().damage, marked);
        assert_eq!(out.applied(), vec![1]);
    }
}

#[test]
fn jared_and_gatta_put_that_many_counters() {
    cr!("615.12", "615.5");
    ruling!(
        "Jared Carthalion, True Heir",
        "If damage that can't be prevented is dealt to Jared Carthalion while you're the monarch, the damage is dealt and you'll simultaneously put that many +1/+1 counters on it"
    );
    ruling!(
        "Gatta and Luzzu",
        "If damage that can't be prevented is dealt to the target creature after Gatta and Luzzu's last ability resolves, you still put that many +1/+1 counters on it."
    );
    // Gatta and Luzzu's is a resolved effect.
    for resolved in [false, true] {
        let mut s = hydra(1, false, false, AmountExpr::EventDamage);
        if resolved {
            s.input.effects[0].origin = Origin::Resolved;
        }
        s.step(vec![hit(20, 3, false)]);
        let out = s.run();
        assert_eq!(counters(&out), 4);
        assert_eq!(out.state.obj(P).unwrap().damage, 3);
    }
}

#[test]
fn some_of_the_damage_at_once_cant_be_prevented() {
    cr!("615.5", "615.12", "615.12a");
    ruling!(
        "Unstable Footing",
        "Such effects are applied only once per source of damage."
    );
    // 2 damage that can be prevented and 3 that can't, from two sources at once: 5 counters
    // in all, whichever comes first.
    for reversed in [false, true] {
        let mut s = hydra(9, true, true, AmountExpr::EventDamage);
        let mut step = vec![hit(20, 2, true), hit(21, 3, false)];
        if reversed {
            step.reverse();
        }
        s.step(step);
        let out = s.run();
        assert_eq!(counters(&out), 4);
        assert_eq!(out.state.obj(P).unwrap().damage, 3);
        assert_eq!(out.prevented.len(), 1);
        assert_eq!(out.prevented[0].amount, 2);
    }
}

#[test]
fn for_each_damage_prevented_counts_only_that() {
    cr!("615.12", "615.5");
    ruling!(
        "Phyrexian Hydra",
        "it will be dealt as normal and won’t cause Phyrexian Hydra to put -1/-1 counters on itself."
    );
    ruling!(
        "Stormwild Capridor",
        "If damage that can’t be prevented is dealt to Stormwild Capridor, it doesn’t get +1/+1 counters for that damage."
    );
    ruling!(
        "Stormwild Capridor",
        "it gets +1/+1 counters for the prevented damage before checking to see if it dies from the damage that couldn’t be prevented."
    );
    // "Put a +1/+1 counter on this creature for each 1 damage prevented this way."
    let mut s = hydra(1, false, false, AmountExpr::EventAmount);
    s.step(vec![hit(20, 3, false)]);
    let out = s.run();
    assert_eq!(counters(&out), 1);
    let mut s = hydra(1, false, false, AmountExpr::EventAmount);
    s.step(vec![hit(20, 3, false), hit(21, 2, true)]);
    assert_eq!(counters(&s.run()), 3);
}

#[test]
fn sekki_removes_counters_and_creates_that_many_spirits() {
    cr!("615.12", "615.5", "609.3");
    ruling!(
        "Sekki, Seasons' Guide",
        "Damage that can't be prevented still causes counters to be removed from Sekki and puts creature tokens onto the battlefield."
    );
    ruling!(
        "Sekki, Seasons' Guide",
        "Creature tokens are put onto the battlefield even if there are no more +1/+1 counters to remove."
    );
    for preventable in [true, false] {
        let mut s = hydra(8, false, true, AmountExpr::EventDamage);
        let Action::Prevent { then, .. } = &mut s.input.effects[0].action else {
            unreachable!()
        };
        then.push(Template::CreateTokens {
            controller: PlayerExpr::You,
            count: AmountExpr::EventDamage,
            token: TokenSpec {
                chars: creature_chars("Spirit", 1, 1),
                ..Default::default()
            },
        });
        s.step(vec![hit(20, 9, preventable)]);
        let out = s.run();
        assert_eq!(counters(&out), 0);
        let spirits = out.state.objects.iter().filter(|o| o.token).count();
        assert_eq!(spirits, 9);
    }
}

#[test]
fn that_many_is_the_damage_the_effect_was_applied_to() {
    cr!("616.1", "615.12", "614.5");
    // Under Furnace of Rath, 2 damage that can't be prevented is dealt to Polukranos, whose
    // controller chooses the order: "that damage" is 2 or 4, and 4 are dealt.
    for (first, removed) in [(1, 2), (2, 4)] {
        let mut s = hydra(9, true, true, AmountExpr::EventDamage);
        furnace(&mut s, 2, 30, P1);
        s.step(vec![hit(20, 2, false)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(out.decisions[0].chooser, P0);
        assert_eq!(counters(&out), 9 - removed);
        assert_eq!(out.state.obj(P).unwrap().damage, 4);
    }
}

#[test]
fn gloom_surgeon_exiles_that_many_cards() {
    cr!("615.12", "615.5", "609.3");
    ruling!(
        "Gloom Surgeon",
        "If damage that can’t be prevented (such as the damage Malignus deals) is dealt to Gloom Surgeon, you’ll still exile cards from your library."
    );
    ruling!(
        "Gloom Surgeon",
        "Combat damage that would be dealt to Gloom Surgeon will be prevented even if you can’t exile that many cards from the top of your library."
    );
    for (cards, preventable) in [(5, false), (2, true)] {
        let mut s = S::new(2);
        s.creature(P, P0, "Gloom Surgeon", 2, 1);
        s.creature(20, P1, "Malignus", 3, 3);
        let library = s.library(P0, 100, cards);
        s.eff(Effect::self_ability(
            1,
            P,
            P0,
            Pattern::Damage {
                source: ObjFilter::any(),
                recipient: RecipientFilter::object(ObjFilter::this()),
                combat: Some(true),
            },
            Action::Prevent {
                amount: PreventAmount::All,
                then: vec![Template::ExileTop {
                    player: PlayerExpr::You,
                    count: AmountExpr::EventDamage,
                }],
            },
        ));
        s.step(vec![Event::Damage {
            source: 20,
            recipient: Target::Object(P),
            amount: 3,
            combat: true,
            preventable,
            produced_by: None,
        }]);
        let out = s.run();
        let exiled = library
            .iter()
            .filter(|c| zone_of(&out, **c) == Zone::Exile)
            .count();
        assert_eq!(exiled as u32, cards.min(3));
        let marked = if preventable { 0 } else { 3 };
        assert_eq!(out.state.obj(P).unwrap().damage, marked);
    }
}

#[test]
fn json_form_of_event_damage() {
    let t: Template = serde_json::from_str(
        r#"{"kind": "remove_counters", "on": {"object": "source"}, "counter": "+1/+1",
            "amount": "event_damage"}"#,
    )
    .unwrap();
    assert_eq!(
        t,
        Template::RemoveCounters {
            on: RecipientExpr::Object(ObjExpr::Source),
            counter: "+1/+1".into(),
            amount: AmountExpr::EventDamage,
        }
    );
}

/// Dralnu, Lich Lord (object 10, P0's), with `relics` other permanents (100, 101, ...):
/// "If damage would be dealt to Dralnu, sacrifice that many permanents instead."
pub fn dralnu(relics: u32) -> S {
    let mut s = S::new(2);
    s.creature(P, P0, "Dralnu, Lich Lord", 3, 3);
    s.eff(Effect::self_ability(
        1,
        P,
        P0,
        Pattern::damage(ObjFilter::any(), RecipientFilter::object(ObjFilter::this())),
        Action::ReplaceWith {
            events: vec![Template::SacrificeThatMany {
                player: PlayerExpr::You,
                filter: ObjFilter::any(),
            }],
        },
    ));
    for i in 0..relics {
        s.bf(100 + i, P0, chars("Relic", &[Artifact]));
    }
    for id in [20, 21] {
        s.creature(id, P1, "Source", 3, 3);
    }
    s
}

/// How many of P0's permanents are left, and how many were sacrificed.
fn sacrificed(out: &Outcome) -> usize {
    let mine = |zone| {
        let objects = out.state.objects.iter();
        objects.filter(|o| o.owner == P0 && o.zone == zone).count()
    };
    assert_eq!(out.state.obj(P).unwrap().damage, 0);
    assert!(mine(Zone::Battlefield) + mine(Zone::Graveyard) > 0);
    mine(Zone::Graveyard)
}

#[test]
fn dralnu_sacrifices_as_many_permanents_as_the_damage() {
    cr!("614.6", "701.21a", "609.3");
    ruling!(
        "Dralnu, Lich Lord",
        "Dralnu may be one of the permanents you sacrifice while applying its replacement effect."
    );
    ruling!(
        "Dralnu, Lich Lord",
        "If Dralnu would be dealt more damage than the number of permanents you control, instead you sacrifice all permanents you control."
    );
    for (damage, relics) in [(1, 5), (3, 5), (6, 5), (9, 5)] {
        let mut s = dralnu(relics);
        s.step(vec![hit(20, damage, true)]);
        let out = s.run();
        assert_eq!(sacrificed(&out) as u32, damage.min(relics + 1));
        assert!(damage_dealt(&out).is_empty());
        // A choice only if some would be left.
        assert_eq!(out.decisions.len(), usize::from(damage <= relics));
        for d in &out.decisions {
            assert_eq!(
                (d.chooser, d.min, d.max),
                (P0, damage as usize, damage as usize)
            );
        }
        assert_eq!(out.ignored.len(), usize::from(damage > relics + 1));
    }
}

#[test]
fn dralnu_dealt_damage_by_two_sources_at_once() {
    cr!("616.1", "700.1", "701.21a", "609.3");
    // 2 and 3 damage: five permanents, chosen at once. (Until engine-fixes-dec24-2 her effect
    // was applied to each source's damage. "If damage would be dealt to Dralnu" doesn't tell
    // the sources apart, as Force Bubble's "If damage would be dealt to you" doesn't: "one
    // choice, not one per source", its ruling of 2004-10-04. README reading 32.)
    let mut s = dralnu(6);
    s.step(vec![hit(20, 2, true), hit(21, 3, true)]);
    let out = s.run();
    assert_eq!(sacrificed(&out), 5);
    assert_eq!(out.applied(), vec![1, 1]);
    assert_eq!(out.groups.len(), 1);
    let sizes: Vec<_> = out
        .decisions
        .iter()
        .map(|d| (d.options.len(), d.max))
        .collect();
    assert_eq!(sizes, vec![(7, 5)]);
    // With four permanents, all of them.
    let mut s = dralnu(3);
    s.step(vec![hit(20, 2, true), hit(21, 3, true)]);
    assert_eq!(sacrificed(&s.run()), 4);
}

#[test]
fn damage_to_dralnu_is_doubled_only_before_her_effect() {
    cr!("616.1", "616.1f", "614.6");
    // Furnace of Rath and Dralnu both apply to 2 damage: Dralnu's controller chooses.
    for (first, count, applied) in [(1, 2, vec![1]), (2, 4, vec![2, 1])] {
        let mut s = dralnu(6);
        furnace(&mut s, 2, 30, P1);
        s.step(vec![hit(20, 2, true)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(out.decisions[0].chooser, P0);
        assert_eq!(out.applied(), applied);
        assert_eq!(sacrificed(&out), count);
    }
}

#[test]
fn a_permanent_sacrificed_for_dralnu_still_deals_its_damage() {
    cr!("614.6", "510.2");
    ruling!(
        "Dralnu, Lich Lord",
        "If any of the sacrificed permanents would deal or be dealt damage at the same time as Dralnu, they deal or are dealt damage at the same time that they're sacrificed."
    );
    // Combat: Dralnu and a Bear block two creatures; the Bear is the permanent sacrificed.
    let mut s = dralnu(0);
    s.creature(11, P0, "Bear", 2, 2);
    s.step(vec![
        hit(20, 1, true),
        Event::damage(21, Target::Object(11), 3),
        Event::damage(11, Target::Object(21), 2),
    ]);
    s.script(vec![pick_object(11)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 11), Zone::Graveyard);
    let dealt = damage_dealt(&out);
    assert!(dealt.contains(&(21, Target::Object(11), 3)));
    assert!(dealt.contains(&(11, Target::Object(21), 2)));
    assert_eq!(out.groups.len(), 1);
}

#[test]
fn json_form_of_sacrifice_that_many() {
    let t: Template =
        serde_json::from_str(r#"{"kind": "sacrifice_that_many", "player": "you"}"#).unwrap();
    assert_eq!(
        t,
        Template::SacrificeThatMany {
            player: PlayerExpr::You,
            filter: ObjFilter::any(),
        }
    );
}
