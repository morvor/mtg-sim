//! Rulings of "enters" replacements: Grumgully, the Generous (a filter excluding a
//! subtype), Port Town and Theorist's Sanctum (an entering cost that reveals or beholds
//! a card).

use crate::common::*;

/// Grumgully, the Generous: "Each other non-Human creature you control enters with an
/// additional +1/+1 counter on it."
pub fn grumgully(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId, zone: Zone) {
    s.add(
        id,
        controller,
        zone,
        Chars {
            subtypes: vec!["Goblin".into(), "Shaman".into()],
            ..creature_chars("Grumgully, the Generous", 3, 3)
        },
    );
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::enters(
            ObjFilter::typed(Creature)
                .controlled_by(PlayerRel::You)
                .not_subtype("Human")
                .other(),
        ),
        Action::EnterWithCounters {
            counter: "+1/+1".into(),
            amount: 1,
        },
    ));
}

fn typed_creature(name: &str, subtypes: &[&str]) -> Chars {
    Chars {
        subtypes: subtypes.iter().map(|s| s.to_string()).collect(),
        ..creature_chars(name, 2, 2)
    }
}

pub fn plus_one(out: &Outcome, id: ObjectId) -> u32 {
    out.state
        .obj(id)
        .unwrap()
        .counters
        .get("+1/+1")
        .copied()
        .unwrap_or(0)
}

#[test]
fn grumgully_non_humans_only() {
    cr!("614.1c", "122.6");
    ruling!(
        "Grumgully, the Generous",
        "A non-Human creature you control that would enter the battlefield with no +1/+1 counters on it enters with one +1/+1 counter on it."
    );
    let mut s = S::new(2);
    grumgully(&mut s, 1, 20, P0, Zone::Battlefield);
    s.add(
        10,
        P0,
        Zone::Stack,
        typed_creature("Elf", &["Elf", "Druid"]),
    );
    s.add(
        11,
        P0,
        Zone::Stack,
        typed_creature("Soldier", &["Human", "Soldier"]),
    );
    s.add(12, P1, Zone::Stack, typed_creature("Their Elf", &["Elf"]));
    s.add(13, P0, Zone::Stack, creature_chars("No Types", 1, 1));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.step(vec![Event::resolve_permanent(11, P0)]);
    s.step(vec![Event::resolve_permanent(12, P1)]);
    s.step(vec![Event::resolve_permanent(13, P0)]);
    let out = s.run();
    assert_eq!([10, 11, 12, 13].map(|id| plus_one(&out, id)), [1, 0, 0, 1]);
}

#[test]
fn grumgully_looks_at_the_copy_it_enters_as() {
    cr!("614.12", "616.1c");
    ruling!(
        "Grumgully, the Generous",
        "If a non-Human creature enters the battlefield as a copy of a Human creature, it won't get a +1/+1 counter. Similarly, if a Human enters as a non-Human creature, it will get a +1/+1 counter."
    );
    for (copier, copied, counter) in [("Shapeshifter", 31, 0), ("Human", 30, 1)] {
        let mut s = S::new(2);
        grumgully(&mut s, 1, 20, P0, Zone::Battlefield);
        s.bf(30, P1, typed_creature("Bear", &["Bear"]));
        s.bf(31, P1, typed_creature("Knight", &["Human", "Knight"]));
        s.add(10, P0, Zone::Stack, typed_creature("Copier", &[copier]));
        s.eff(Effect::self_ability(
            2,
            10,
            P0,
            Pattern::enters(ObjFilter::this()),
            Action::EnterAsCopy {
                of: ObjFilter::typed(Creature),
                optional: true,
                add_types: vec![],
                tapped: false,
            },
        ));
        s.step(vec![Event::resolve_permanent(10, P0)]);
        s.script(vec![pick_object(copied)]);
        let out = s.run();
        assert_eq!(plus_one(&out, 10), counter, "{copier} copying {copied}");
    }
}

#[test]
fn grumgully_entering_at_the_same_time() {
    cr!("614.12");
    ruling!(
        "Grumgully, the Generous",
        "Any other non-Human creatures that enter the battlefield at the same time as Grumgully won't get a +1/+1 counter."
    );
    let mut s = S::new(2);
    grumgully(&mut s, 1, 20, P0, Zone::Graveyard);
    s.add(10, P0, Zone::Graveyard, typed_creature("Elf", &["Elf"]));
    s.step(vec![
        Event::enter(20, Zone::Graveyard, P0),
        Event::enter(10, Zone::Graveyard, P0),
    ]);
    let out = s.run();
    assert_eq!((plus_one(&out, 10), plus_one(&out, 20)), (0, 0));
}

/// Port Town: "As this land enters, you may reveal a Plains or Island card from your
/// hand. If you don't, this land enters tapped."
fn port_town(s: &mut S, eff: EffectId, id: ObjectId, owner: PlayerId, zone: Zone) {
    s.add(id, owner, zone, chars("Port Town", &[Land]));
    s.eff(Effect::self_ability(
        eff,
        id,
        owner,
        Pattern::enters(ObjFilter::this()),
        Action::EnterOptionalCost {
            cost: vec![Template::Reveal {
                player: PlayerExpr::You,
                filter: ObjFilter::any().subtype("Plains").subtype("Island"),
                behold: false,
            }],
        },
    ));
}

fn land(name: &str, subtypes: &[&str]) -> Chars {
    Chars {
        subtypes: subtypes.iter().map(|s| s.to_string()).collect(),
        ..chars(name, &[Land])
    }
}

#[test]
fn port_town_revealing_a_card_enters_untapped_and_moves_nothing() {
    cr!("614.12a", "701.20b");
    ruling!(
        "Port Town",
        "You may reveal any land card with either or both of the appropriate subtypes."
    );
    let mut s = S::new(2);
    port_town(&mut s, 1, 10, P0, Zone::Hand);
    // A nonbasic land with a Plains subtype.
    s.add(
        20,
        P0,
        Zone::Hand,
        land("Canopy Vista", &["Forest", "Plains"]),
    );
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![yes()]);
    let out = s.run();
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(out.decisions[0].kind, DecisionKind::Optional);
    assert!(!out.state.obj(10).unwrap().tapped);
    assert_eq!(zone_of(&out, 20), Zone::Hand);
    assert_eq!(out.events().len(), 1);

    // Declining: tapped.
    let mut s = S::new(2);
    port_town(&mut s, 1, 10, P0, Zone::Hand);
    s.add(20, P0, Zone::Hand, land("Island", &["Island"]));
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![no()]);
    let out = s.run();
    assert!(out.state.obj(10).unwrap().tapped);
}

#[test]
fn port_town_with_nothing_to_reveal_enters_tapped() {
    cr!("614.12a");
    ruling!(
        "Port Town",
        "Port Town itself is neither a Plains nor an Island"
    );
    // Another Port Town, a Swamp, an opponent's Plains and a Plains on the battlefield
    // can't be revealed: no choice, tapped.
    let mut s = S::new(2);
    port_town(&mut s, 1, 10, P0, Zone::Hand);
    port_town(&mut s, 2, 11, P0, Zone::Hand);
    s.add(20, P0, Zone::Hand, land("Swamp", &["Swamp"]));
    s.add(21, P1, Zone::Hand, land("Plains", &["Plains"]));
    s.bf(22, P0, land("Plains", &["Plains"]));
    s.step(vec![Event::play_land(10, P0)]);
    let out = s.run();
    assert!(out.decisions.is_empty());
    assert!(out.state.obj(10).unwrap().tapped);
}

#[test]
fn port_town_put_onto_the_battlefield_tapped() {
    cr!("614.12a");
    ruling!(
        "Port Town",
        "it will still enter the battlefield tapped even if you reveal a land card from your hand"
    );
    let mut s = S::new(2);
    port_town(&mut s, 1, 10, P0, Zone::Library);
    s.add(20, P0, Zone::Hand, land("Plains", &["Plains"]));
    let Event::ZoneChange(mut z) = Event::enter(10, Zone::Library, P0) else {
        unreachable!()
    };
    z.enter.tapped = true;
    s.step(vec![Event::ZoneChange(z)]);
    s.script(vec![yes()]);
    let out = s.run();
    assert_eq!(out.decisions.len(), 1);
    assert!(out.state.obj(10).unwrap().tapped);
}

#[test]
fn port_town_can_reveal_a_land_entering_from_the_hand_at_the_same_time() {
    cr!("614.12a", "614.13a");
    ruling!(
        "Port Town",
        "If a Plains or Island is entering the battlefield from your hand at the same time as Port Town, you may reveal the other land to have Port Town enter untapped."
    );
    let mut s = S::new(2);
    port_town(&mut s, 1, 10, P0, Zone::Hand);
    s.add(20, P0, Zone::Hand, land("Island", &["Island"]));
    s.step(vec![
        Event::enter(10, Zone::Hand, P0),
        Event::enter(20, Zone::Hand, P0),
    ]);
    s.script(vec![yes()]);
    let out = s.run();
    assert!(!out.state.obj(10).unwrap().tapped);
    // Nothing happens first: both enter together (README reading 18).
    assert_eq!(out.groups.len(), 1);
    assert_eq!(out.groups[0].len(), 2);
}

/// Theorist's Sanctum: "As this land enters, you may behold a Jace. If you don't, this
/// land enters tapped." (Choose a Jace you control or reveal a Jace card from your hand.)
fn theorists_sanctum(s: &mut S, eff: EffectId, id: ObjectId, owner: PlayerId) {
    s.add(id, owner, Zone::Hand, chars("Theorist's Sanctum", &[Land]));
    s.eff(Effect::self_ability(
        eff,
        id,
        owner,
        Pattern::enters(ObjFilter::this()),
        Action::EnterOptionalCost {
            cost: vec![Template::Reveal {
                player: PlayerExpr::You,
                filter: ObjFilter::any().subtype("Jace"),
                behold: true,
            }],
        },
    ));
}

#[test]
fn theorists_sanctum_beholds_a_jace_on_the_battlefield_or_in_hand() {
    cr!("701.4a", "614.12a");
    let jace = || Chars {
        subtypes: vec!["Jace".into()],
        ..chars("Jace", &[Planeswalker])
    };
    // A Jace you control: untapped.
    let mut s = S::new(2);
    theorists_sanctum(&mut s, 1, 10, P0);
    s.bf(20, P0, jace());
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![yes()]);
    let out = s.run();
    assert!(!out.state.obj(10).unwrap().tapped);
    // Only an opponent's Jace: nothing to behold, tapped.
    let mut s = S::new(2);
    theorists_sanctum(&mut s, 1, 10, P0);
    s.bf(20, P1, jace());
    s.step(vec![Event::play_land(10, P0)]);
    let out = s.run();
    assert!(out.decisions.is_empty());
    assert!(out.state.obj(10).unwrap().tapped);
    // A Jace card in hand: untapped; it stays in hand.
    let mut s = S::new(2);
    theorists_sanctum(&mut s, 1, 10, P0);
    s.add(20, P0, Zone::Hand, jace());
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![yes()]);
    let out = s.run();
    assert!(!out.state.obj(10).unwrap().tapped);
    assert_eq!(zone_of(&out, 20), Zone::Hand);
}
