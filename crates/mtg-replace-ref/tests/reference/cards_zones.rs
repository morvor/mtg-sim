//! Rulings of graveyard-hate and "enters" exile replacements: Rest in Peace, Leyline of
//! the Void, Anafenza, Kalitas, Containment Priest.

use crate::common::*;

/// Leyline of the Void: "If a card would be put into an opponent's graveyard from
/// anywhere, exile it instead."
fn leyline(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.bf(id, controller, chars("Leyline of the Void", &[Enchantment]));
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::to_graveyard(ObjFilter::any().token(false).owned_by(PlayerRel::Opponent)),
        exile_instead(),
    ))
}

/// Anafenza, the Foremost: "If a nontoken creature an opponent owns would die or a
/// creature card not on the battlefield would be put into an opponent's graveyard,
/// exile that card instead."
fn anafenza(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.creature(id, controller, "Anafenza, the Foremost", 4, 2);
    let creature_opp = ObjFilter::typed(Creature)
        .token(false)
        .owned_by(PlayerRel::Opponent);
    let pattern = Pattern::AnyOf {
        patterns: vec![
            Pattern::dies(creature_opp.clone()),
            Pattern::ZoneChange {
                object: creature_opp,
                from: vec![
                    Zone::Library,
                    Zone::Hand,
                    Zone::Stack,
                    Zone::Exile,
                    Zone::Command,
                ],
                to: vec![Zone::Graveyard],
                causes: vec![],
                by: None,
            },
        ],
    };
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        pattern,
        exile_instead(),
    ))
}

/// Kalitas, Traitor of Ghet: "If a nontoken creature an opponent controls would die,
/// instead exile that card and create a 2/2 black Zombie creature token."
fn kalitas(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.creature(id, controller, "Kalitas, Traitor of Ghet", 3, 4);
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::dies(
            ObjFilter::typed(Creature)
                .token(false)
                .controlled_by(PlayerRel::Opponent),
        ),
        Action::ReplaceWith {
            events: vec![
                Template::MoveEventObject { to: Zone::Exile },
                Template::CreateTokens {
                    controller: PlayerExpr::You,
                    count: AmountExpr::Fixed(1),
                    token: TokenSpec {
                        chars: Chars {
                            colors: vec![Color::Black],
                            subtypes: vec!["Zombie".into()],
                            ..creature_chars("Zombie", 2, 2)
                        },
                        ..Default::default()
                    },
                },
            ],
        },
    ))
}

/// Containment Priest: "If a nontoken creature would enter and it wasn't cast, exile
/// it instead."
fn containment_priest(
    s: &mut S,
    eff: EffectId,
    id: ObjectId,
    controller: PlayerId,
    zone: Zone,
) -> EffectId {
    s.add(
        id,
        controller,
        zone,
        creature_chars("Containment Priest", 2, 2),
    );
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::enters(ObjFilter::typed(Creature).token(false).cast(false)),
        exile_instead(),
    ))
}

fn graveyard_moves(out: &Outcome) -> usize {
    zone_changes(out)
        .iter()
        .filter(|z| z.to == Zone::Graveyard)
        .count()
}

#[test]
fn rest_in_peace_cards_and_tokens_never_reach_a_graveyard() {
    cr!("614.1a", "614.6");
    ruling!(
        "Rest in Peace",
        "cards and tokens are never put into a player's graveyard"
    );
    let mut s = S::new(2);
    rest_in_peace(&mut s, 1, 20, P0);
    s.creature(10, P1, "Card Creature", 2, 2);
    s.token_creature(11, P0, "Token Creature");
    s.add(12, P1, Zone::Library, chars("Milled", &[Sorcery]));
    s.step(vec![Event::destroy(10), Event::destroy(11)]);
    s.step(vec![Event::Mill {
        player: P1,
        count: 1,
    }]);
    let out = s.run();
    assert_eq!(graveyard_moves(&out), 0);
    for id in [10, 11, 12] {
        assert_eq!(zone_of(&out, id), Zone::Exile);
    }
}

#[test]
fn rest_in_peace_discard_is_still_a_discard() {
    cr!("614.6");
    ruling!(
        "Rest in Peace",
        "abilities that function when a card is discarded (such as madness) still work"
    );
    let mut s = S::new(2);
    rest_in_peace(&mut s, 1, 20, P0);
    s.add(10, P1, Zone::Hand, chars("Madness Card", &[Instant]));
    s.step(vec![Event::Discard {
        player: P1,
        filter: ObjFilter::any(),
        count: 1,
    }]);
    let out = s.run();
    let z = &zone_changes(&out)[0];
    assert_eq!(
        (z.cause, z.from, z.to),
        (Cause::Discard, Zone::Hand, Zone::Exile)
    );
}

#[test]
fn rest_in_peace_destroyed_by_a_spell() {
    cr!("614.6", "608.2n");
    ruling!(
        "Rest in Peace",
        "Rest in Peace will be exiled and then the spell will be put into its owner's graveyard"
    );
    let mut s = S::new(2);
    rest_in_peace(&mut s, 1, 20, P0);
    s.add(50, P1, Zone::Stack, chars("Disenchant", &[Instant]));
    s.step(vec![Event::destroy(20)]);
    // The spell is put into its owner's graveyard as the last step of its resolution.
    s.step(vec![Event::zone_change(
        50,
        Zone::Stack,
        Zone::Graveyard,
        Cause::Resolve,
    )]);
    let out = s.run();
    assert_eq!(zone_of(&out, 20), Zone::Exile);
    assert_eq!(zone_of(&out, 50), Zone::Graveyard);
}

#[test]
fn leyline_of_the_void_rulings() {
    cr!("614.1a", "616.1");
    ruling!(
        "Leyline of the Void",
        "Tokens can still die while Leyline of the Void is on the battlefield."
    );
    ruling!(
        "Leyline of the Void",
        "nontoken creatures your opponents control won't die. They'll be exiled instead."
    );
    ruling!(
        "Leyline of the Void",
        "If your opponent discards a card while you control Leyline of the Void"
    );
    let mut s = S::new(2);
    leyline(&mut s, 1, 20, P0);
    s.creature(10, P1, "Opposing Creature", 2, 2);
    s.token_creature(11, P1, "Opposing Token");
    s.creature(12, P0, "My Creature", 2, 2);
    s.add(13, P1, Zone::Hand, chars("Discarded", &[Sorcery]));
    s.step(vec![
        Event::destroy(10),
        Event::destroy(11),
        Event::destroy(12),
    ]);
    s.step(vec![Event::discard(13)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    assert_eq!(zone_of(&out, 11), Zone::Graveyard);
    assert_eq!(zone_of(&out, 12), Zone::Graveyard);
    let d = zone_changes(&out)
        .into_iter()
        .find(|z| z.object == 13)
        .unwrap();
    assert_eq!((d.cause, d.to), (Cause::Discard, Zone::Exile));
}

#[test]
fn anafenza_checks_the_card_in_the_zone_it_leaves() {
    cr!("614.12", "700.4");
    ruling!(
        "Anafenza, the Foremost",
        "cares only what the card would be in the zone it's moving from"
    );
    let mut s = S::new(2);
    anafenza(&mut s, 1, 20, P0);
    // A land card animated into a creature dies: exiled.
    s.bf(10, P1, chars("Animated Land", &[Land, Creature]));
    // A bestow creature card that is an Aura on the battlefield: graveyard.
    s.bf(11, P1, chars("Bestowed Aura", &[Enchantment]));
    s.step(vec![Event::destroy(10), Event::destroy(11)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    assert_eq!(zone_of(&out, 11), Zone::Graveyard);
}

#[test]
fn anafenza_discard_and_tokens() {
    cr!("614.6");
    ruling!(
        "Anafenza, the Foremost",
        "If your opponent discards a creature card while Anafenza is on the battlefield"
    );
    ruling!(
        "Anafenza, the Foremost",
        "Token creatures will still go to the graveyard briefly before ceasing to exist."
    );
    let mut s = S::new(2);
    anafenza(&mut s, 1, 20, P0);
    s.add(
        10,
        P1,
        Zone::Hand,
        creature_chars("Discarded Creature", 2, 2),
    );
    s.add(12, P1, Zone::Hand, chars("Discarded Sorcery", &[Sorcery]));
    s.token_creature(11, P1, "Token");
    s.step(vec![Event::discard(10), Event::discard(12)]);
    s.step(vec![Event::destroy(11)]);
    let out = s.run();
    let d = zone_changes(&out)
        .into_iter()
        .find(|z| z.object == 10)
        .unwrap();
    assert_eq!((d.cause, d.to), (Cause::Discard, Zone::Exile));
    assert_eq!(zone_of(&out, 12), Zone::Graveyard);
    assert_eq!(zone_of(&out, 11), Zone::Graveyard);
}

#[test]
fn kalitas_rulings() {
    cr!("614.1a", "614.16");
    ruling!(
        "Kalitas, Traitor of Ghet",
        "won't trigger unless that creature is a token"
    );
    ruling!("Kalitas, Traitor of Ghet", "If a creature token an opponent controls dies, it goes to that player's graveyard as normal");
    let mut s = S::new(2);
    kalitas(&mut s, 1, 20, P0);
    s.creature(10, P1, "Opposing Creature", 2, 2);
    s.token_creature(11, P1, "Opposing Token");
    s.step(vec![Event::destroy(10), Event::destroy(11)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    assert_eq!(zone_of(&out, 11), Zone::Graveyard);
    let zombies: Vec<&Object> = out
        .state
        .objects
        .iter()
        .filter(|o| o.chars.name == "Zombie")
        .collect();
    assert_eq!(zombies.len(), 1);
    assert_eq!(
        (zombies[0].controller, zombies[0].zone),
        (Some(P0), Zone::Battlefield)
    );
    // The creature never went to the graveyard.
    assert!(zone_changes(&out)
        .iter()
        .all(|z| z.object != 10 || z.to == Zone::Exile));
}

#[test]
fn kalitas_dying_at_the_same_time() {
    cr!("614.1a", "616.1");
    ruling!(
        "Kalitas, Traitor of Ghet",
        "If Kalitas dies at the same time as creatures your opponents control"
    );
    let mut s = S::new(2);
    kalitas(&mut s, 1, 20, P0);
    s.creature(10, P1, "A", 2, 2);
    s.creature(11, P1, "B", 2, 2);
    s.step(vec![
        Event::destroy(20),
        Event::destroy(10),
        Event::destroy(11),
    ]);
    let out = s.run();
    assert_eq!(zone_of(&out, 20), Zone::Graveyard);
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    assert_eq!(zone_of(&out, 11), Zone::Exile);
    assert_eq!(
        out.state
            .objects
            .iter()
            .filter(|o| o.chars.name == "Zombie" && o.zone == Zone::Battlefield)
            .count(),
        2
    );
}

#[test]
fn containment_priest_itself_and_cast_creatures() {
    cr!("614.12", "614.1a");
    ruling!("Containment Priest", "its ability won't exile itself");
    ruling!(
        "Containment Priest",
        "including ones cast from unusual zones such as your graveyard"
    );
    // Priest put onto the battlefield without being cast: not exiled.
    let mut s = S::new(2);
    containment_priest(&mut s, 1, 10, P0, Zone::Graveyard);
    s.step(vec![Event::enter(10, Zone::Graveyard, P0)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);

    // A creature cast from a graveyard resolves: not exiled. One reanimated: exiled.
    let mut s = S::new(2);
    containment_priest(&mut s, 1, 20, P0, Zone::Battlefield);
    s.add(
        10,
        P1,
        Zone::Stack,
        creature_chars("Cast From Graveyard", 2, 2),
    );
    s.add(11, P1, Zone::Graveyard, creature_chars("Reanimated", 2, 2));
    s.step(vec![Event::resolve_permanent(10, P1)]);
    s.step(vec![Event::enter(11, Zone::Graveyard, P1)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(zone_of(&out, 11), Zone::Exile);
}

#[test]
fn containment_priest_entering_at_the_same_time() {
    cr!("614.12");
    ruling!(
        "Containment Priest",
        "If Containment Priest enters the battlefield at the same time as other creatures"
    );
    let mut s = S::new(2);
    containment_priest(&mut s, 1, 10, P0, Zone::Graveyard);
    s.add(11, P0, Zone::Graveyard, creature_chars("Other", 2, 2));
    s.step(vec![
        Event::enter(10, Zone::Graveyard, P0),
        Event::enter(11, Zone::Graveyard, P0),
    ]);
    let out = s.run();
    assert_eq!(zone_of(&out, 11), Zone::Battlefield);
}

#[test]
fn containment_priest_checks_the_permanent_as_it_would_enter() {
    cr!("614.12");
    ruling!(
        "Containment Priest",
        "If a noncreature card wasn't cast and is entering the battlefield as a creature"
    );
    let mut s = S::new(2);
    containment_priest(&mut s, 1, 20, P0, Zone::Battlefield);
    // A noncreature card entering as a creature (March of the Machines).
    s.add(
        10,
        P1,
        Zone::Graveyard,
        chars("Animated Artifact", &[Artifact]),
    );
    // A creature card entering as a noncreature permanent (Heliod without devotion).
    s.add(
        11,
        P1,
        Zone::Graveyard,
        Chars {
            types: vec![Enchantment, Creature],
            ..creature_chars("Heliod", 5, 5)
        },
    );
    let Event::ZoneChange(mut a) = Event::enter(10, Zone::Graveyard, P1) else {
        unreachable!()
    };
    a.enter.chars = Some(Chars {
        types: vec![Artifact, Creature],
        ..creature_chars("Animated Artifact", 2, 2)
    });
    let Event::ZoneChange(mut b) = Event::enter(11, Zone::Graveyard, P1) else {
        unreachable!()
    };
    b.enter.chars = Some(chars("Heliod", &[Enchantment]));
    s.step(vec![Event::ZoneChange(a)]);
    s.step(vec![Event::ZoneChange(b)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    assert_eq!(zone_of(&out, 11), Zone::Battlefield);
}

#[test]
fn kalitas_sacrificed_at_the_same_time() {
    cr!("614.1a", "701.21a", "101.4");
    ruling!(
        "Kalitas, Traitor of Ghet",
        "If Kalitas dies at the same time as creatures your opponents control"
    );
    // "Each player sacrifices a creature": P0's only creature is Kalitas. The
    // sacrifices happen at the same time, so Kalitas sees P1's creature die.
    let mut s = S::new(2);
    kalitas(&mut s, 1, 20, P0);
    s.creature(10, P1, "A", 2, 2);
    let each = |p| Event::Sacrifice {
        player: p,
        filter: ObjFilter::typed(Creature),
        count: Some(1),
    };
    s.step(vec![each(P0), each(P1)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 20), Zone::Graveyard);
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    let zombies = out
        .state
        .objects
        .iter()
        .filter(|o| o.chars.name == "Zombie" && o.zone == Zone::Battlefield)
        .count();
    assert_eq!(zombies, 1);
}
