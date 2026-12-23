//! Rulings of Dauthi Voidwalker (a change of destination with a counter on the moved
//! card) and umbra armor (Hyena Umbra: destroy the Aura instead).

use crate::common::*;
use std::collections::BTreeMap;

/// Dauthi Voidwalker: "If a card would be put into an opponent's graveyard from
/// anywhere, instead exile it with a void counter on it."
fn dauthi(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.creature(id, controller, "Dauthi Voidwalker", 3, 2);
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::to_graveyard(ObjFilter::any().token(false).owned_by(PlayerRel::Opponent)),
        Action::ChangeDestination {
            to: Zone::Exile,
            counters: BTreeMap::from([("void".to_string(), 1)]),
        },
    ))
}

#[test]
fn dauthi_voidwalker_exiles_opponents_cards_with_a_void_counter() {
    cr!("614.1a", "122.1", "400.7");
    ruling!(
        "Dauthi Voidwalker",
        "nontoken creatures your opponents control won't die. They'll be exiled instead."
    );
    ruling!(
        "Dauthi Voidwalker",
        "Tokens still die while Dauthi Voidwalker is on the battlefield."
    );
    let mut s = S::new(2);
    dauthi(&mut s, 1, 20, P0);
    s.creature(10, P1, "Their Bear", 2, 2);
    s.obj(10).counters.insert("+1/+1".into(), 2);
    s.token_creature(11, P1, "Their Token");
    s.creature(12, P0, "My Bear", 2, 2);
    s.step(vec![
        Event::destroy(10),
        Event::destroy(11),
        Event::destroy(12),
    ]);
    let out = s.run();
    let bear = out.state.obj(10).unwrap();
    assert_eq!(bear.zone, Zone::Exile);
    // A new object, with only the void counter (CR 400.7).
    assert_eq!(bear.counters, BTreeMap::from([("void".to_string(), 1)]));
    assert_eq!(zone_of(&out, 11), Zone::Graveyard);
    assert_eq!(zone_of(&out, 12), Zone::Graveyard);
    assert!(out.state.obj(12).unwrap().counters.is_empty());
    // The event that happened: a destruction into exile, with the counter.
    let z = zone_changes(&out)
        .into_iter()
        .find(|z| z.object == 10)
        .unwrap();
    assert_eq!((z.to, z.cause), (Zone::Exile, Cause::Destroy));
    assert_eq!(z.with_counters.get("void"), Some(&1));
}

#[test]
fn dauthi_voidwalker_from_anywhere_still_discarded() {
    cr!("614.1a", "122.1");
    ruling!(
        "Dauthi Voidwalker",
        "abilities that function when that card is discarded still work, even though that card never reaches that player's graveyard"
    );
    let mut s = S::new(2);
    dauthi(&mut s, 1, 20, P0);
    s.add(30, P1, Zone::Hand, chars("Their Card", &[Sorcery]));
    s.library(P1, 40, 2);
    s.add(50, P0, Zone::Hand, chars("My Card", &[Sorcery]));
    s.step(vec![Event::discard(30), Event::discard(50)]);
    s.step(vec![Event::Mill {
        player: P1,
        count: 2,
    }]);
    let out = s.run();
    let z = zone_changes(&out)
        .into_iter()
        .find(|z| z.object == 30)
        .unwrap();
    assert_eq!((z.to, z.cause), (Zone::Exile, Cause::Discard));
    for id in [30, 40, 41] {
        let o = out.state.obj(id).unwrap();
        assert_eq!((o.zone, o.counters.get("void")), (Zone::Exile, Some(&1)));
    }
    assert_eq!(zone_of(&out, 50), Zone::Graveyard);
}

/// CR 122.2: "Counters on an object are not retained if that object moves from one zone to
/// another. The counters are not "removed"; they simply cease to exist." Between any two
/// zones, not only from the battlefield: a card suspended with time counters (702.62a).
#[test]
fn counters_cease_to_exist_between_zones_other_than_the_battlefield() {
    cr!("122.2", "400.7");
    let suspended = |s: &mut S, id: ObjectId, owner: PlayerId| {
        s.add(id, owner, Zone::Exile, chars("Suspended Card", &[Sorcery]));
        s.obj(id).counters.insert("time".into(), 3);
    };
    let moved = |id: ObjectId, to: Zone| {
        Event::ZoneChange(ZoneChange::new(id, Zone::Exile, to, Cause::Effect))
    };
    for to in [Zone::Hand, Zone::Graveyard, Zone::Library, Zone::Stack] {
        let mut s = S::new(2);
        suspended(&mut s, 10, P1);
        s.step(vec![moved(10, to)]);
        let out = s.run();
        let card = out.state.obj(10).unwrap();
        assert_eq!(card.zone, to);
        assert!(card.counters.is_empty(), "{to:?}: {:?}", card.counters);
        // They aren't "removed": the move is all that happens.
        assert_eq!(out.events().len(), 1);
    }
}

/// The same with a replacement effect that changes where the card goes: exiled (from
/// exile, a new object, CR 400.7) with the counter that effect gives it and no other.
#[test]
fn a_suspended_card_dauthi_voidwalker_exiles_again_has_the_void_counter_only() {
    cr!("122.2", "400.7", "614.1a");
    let mut s = S::new(2);
    dauthi(&mut s, 1, 20, P0);
    s.add(10, P1, Zone::Exile, chars("Suspended Card", &[Sorcery]));
    s.obj(10).counters.insert("time".into(), 3);
    s.step(vec![Event::ZoneChange(ZoneChange::new(
        10,
        Zone::Exile,
        Zone::Graveyard,
        Cause::Effect,
    ))]);
    let out = s.run();
    assert_eq!(out.applied(), vec![1]);
    let card = out.state.obj(10).unwrap();
    assert_eq!(card.zone, Zone::Exile);
    assert_eq!(card.counters, BTreeMap::from([("void".to_string(), 1)]));
}

/// Hyena Umbra enchanting `creature`: "Umbra armor (If enchanted creature would be
/// destroyed, instead remove all damage from it and destroy this Aura.)" (CR 702.89a).
pub fn umbra(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId, creature: ObjectId) {
    s.bf(id, controller, chars("Hyena Umbra", &[Enchantment]));
    s.obj(id).chars.subtypes = vec!["Aura".into()];
    s.eff(
        Effect::static_ability(
            eff,
            id,
            controller,
            Pattern::destroyed(ObjFilter::is(creature)),
            Action::ReplaceWith {
                events: vec![
                    Template::RemoveAllDamage {
                        object: ObjExpr::EventObject,
                    },
                    Template::Destroy {
                        object: ObjExpr::Source,
                    },
                ],
            },
        )
        .named("umbra armor"),
    );
}

fn damaged_attacker(s: &mut S, id: ObjectId) {
    s.creature(id, P0, "Bear", 2, 2);
    s.obj(id).damage = 1;
    s.obj(id).in_combat = true;
}

#[test]
fn umbra_armor_destroys_the_aura_instead_and_is_not_regeneration() {
    cr!("702.89a", "614.1a", "701.8a");
    ruling!(
        "Hyena Umbra",
        "Umbra armor's effect is not regeneration. Specifically, if umbra armor's effect is applied, the enchanted creature does not become tapped and is not removed from combat as a result."
    );
    ruling!(
        "Hyena Umbra",
        "that spell or ability is what causes the Aura to be destroyed instead"
    );
    ruling!("Hyena Umbra", "Umbra armor's effect is mandatory.");
    let mut s = S::new(2);
    damaged_attacker(&mut s, 10);
    umbra(&mut s, 1, 30, P0, 10);
    let Event::ZoneChange(mut z) = Event::destroy(10) else {
        unreachable!()
    };
    z.produced_by = Some(99); // the destroying spell
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    let c = out.state.obj(10).unwrap();
    assert_eq!(c.zone, Zone::Battlefield);
    assert_eq!(c.damage, 0);
    assert!(!c.tapped);
    assert!(c.in_combat);
    assert_eq!(zone_of(&out, 30), Zone::Graveyard);
    // The Aura is destroyed by that spell.
    let a = zone_changes(&out)
        .into_iter()
        .find(|z| z.object == 30)
        .unwrap();
    assert_eq!((a.cause, a.produced_by), (Cause::Destroy, Some(99)));
    assert!(out.decisions.is_empty());
    assert!(!out
        .events()
        .iter()
        .any(|e| matches!(e, Event::Tap { .. } | Event::RemoveFromCombat { .. })));
}

#[test]
fn umbra_armor_applies_though_it_cant_be_regenerated() {
    cr!("702.89a", "701.19c");
    ruling!(
        "Hyena Umbra",
        "Effects that say the enchanted creature can't be regenerated won't prevent umbra armor's effect from being applied."
    );
    let mut s = S::new(2);
    damaged_attacker(&mut s, 10);
    umbra(&mut s, 1, 30, P0, 10);
    let Event::ZoneChange(mut z) = Event::destroy(10) else {
        unreachable!()
    };
    z.cant_be_regenerated = true;
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(zone_of(&out, 30), Zone::Graveyard);
}

#[test]
fn umbra_armor_and_lethal_damage() {
    cr!("702.89a", "704.5g", "701.8b");
    ruling!(
        "Hyena Umbra",
        "the game rules regarding lethal damage cause the Aura to be destroyed, not that spell or ability"
    );
    ruling!(
        "Hyena Umbra",
        "umbra armor's effect will replace all of them and save the creature"
    );
    // Destroyed twice at once by state-based actions (lethal damage and deathtouch):
    // both are replaced; the Aura is destroyed once, by the state-based action.
    let mut s = S::new(2);
    damaged_attacker(&mut s, 10);
    s.obj(10).damage = 2;
    umbra(&mut s, 1, 30, P0, 10);
    s.step(vec![Event::destroy_sba(10), Event::destroy_sba(10)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(out.state.obj(10).unwrap().damage, 0);
    let aura: Vec<ZoneChange> = zone_changes(&out)
        .into_iter()
        .filter(|z| z.object == 30)
        .collect();
    assert_eq!(aura.len(), 1);
    assert_eq!(aura[0].cause, Cause::StateBasedDestroy);
}

#[test]
fn umbra_armor_when_the_aura_is_destroyed_at_the_same_time() {
    cr!("702.89a", "614.6");
    ruling!(
        "Hyena Umbra",
        "will destroy the Aura in two different ways at the same time, but the result is the same as destroying it once"
    );
    let mut s = S::new(2);
    damaged_attacker(&mut s, 10);
    umbra(&mut s, 1, 30, P0, 10);
    s.step(vec![Event::destroy(10), Event::destroy(30)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(zone_of(&out, 30), Zone::Graveyard);
    assert_eq!(
        zone_changes(&out).iter().filter(|z| z.object == 30).count(),
        1
    );
}

#[test]
fn umbra_armor_only_one_of_several_auras() {
    cr!("702.89a", "616.1", "616.1e");
    ruling!("Hyena Umbra", "one of those Auras is destroyed instead");
    ruling!(
        "Hyena Umbra",
        "You choose which one because you control the enchanted creature."
    );
    let mut s = S::new(2);
    damaged_attacker(&mut s, 10);
    // An opponent's Aura with umbra armor, and P0's own.
    umbra(&mut s, 1, 30, P1, 10);
    umbra(&mut s, 2, 31, P0, 10);
    s.step(vec![Event::destroy(10)]);
    s.script(vec![pick_effect(1)]);
    let out = s.run();
    assert_eq!(out.decisions[0].chooser, P0);
    assert_eq!(
        (zone_of(&out, 10), zone_of(&out, 30), zone_of(&out, 31)),
        (Zone::Battlefield, Zone::Graveyard, Zone::Battlefield)
    );
}

#[test]
fn umbra_armor_not_for_other_ways_to_the_graveyard() {
    cr!("702.89a", "701.8b");
    ruling!(
        "Hyena Umbra",
        "Umbra armor has no effect if the enchanted creature is put into a graveyard for any other reason"
    );
    let mut s = S::new(2);
    damaged_attacker(&mut s, 10);
    umbra(&mut s, 1, 30, P0, 10);
    s.step(vec![Event::sacrifice(10)]);
    s.step(vec![Event::dies_sba(10)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Graveyard);
    assert_eq!(zone_of(&out, 30), Zone::Battlefield);
    assert!(out.applications.is_empty());
}

#[test]
fn umbra_armors_destruction_of_the_aura_is_a_destruction() {
    cr!("702.89a", "701.19a", "614.8");
    // "Destroy this Aura" is a destruction: a regeneration shield on the Aura replaces
    // it; both stay on the battlefield.
    let mut s = S::new(2);
    damaged_attacker(&mut s, 10);
    umbra(&mut s, 1, 30, P0, 10);
    s.eff(
        Effect::resolved(
            2,
            None,
            P0,
            Pattern::destroyed(ObjFilter::is(30)),
            Action::Regenerate,
        )
        .once(),
    );
    s.step(vec![Event::destroy(10)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(zone_of(&out, 30), Zone::Battlefield);
    assert!(out.state.obj(30).unwrap().tapped);
    assert!(!out.state.obj(10).unwrap().tapped);
    assert_eq!(out.applied(), vec![1, 2]);
}

#[test]
fn a_change_of_destination_onto_the_battlefield_with_counters() {
    cr!("614.1a", "122.6");
    // "If this card would be put into a graveyard from your hand, put it onto the
    // battlefield with a +1/+1 counter on it instead": counters it enters with, which
    // Hardened Scales (P0's) modifies.
    let mut s = S::new(2);
    s.add(10, P0, Zone::Hand, creature_chars("Returner", 1, 1));
    s.eff(Effect::self_ability(
        1,
        10,
        P0,
        Pattern::ZoneChange {
            object: ObjFilter::this(),
            from: vec![Zone::Hand],
            to: vec![Zone::Graveyard],
            causes: vec![],
            by: None,
            object_in_from_zone: false,
        },
        Action::ChangeDestination {
            to: Zone::Battlefield,
            counters: BTreeMap::from([("+1/+1".to_string(), 1)]),
        },
    ));
    s.obj(10).controller = None;
    if let Some(Effect {
        origin: Origin::Static { zones, .. },
        ..
    }) = s.input.effects.last_mut()
    {
        *zones = vec![Zone::Hand];
    }
    hardened_scales(&mut s, 2, 20, P0);
    s.step(vec![Event::discard(10)]);
    let out = s.run();
    let o = out.state.obj(10).unwrap();
    assert_eq!(o.zone, Zone::Battlefield);
    assert_eq!(o.counters.get("+1/+1"), Some(&2));
}
