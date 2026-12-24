//! "If you would lose the game, instead ..." replacements (CR 614, 104.3, 704.7) as lists of
//! instructions: Exquisite Archangel, The Golden Throne, Liliana's Other Contract, Puresteel
//! Angel's emblem; one-shot effects (Stunning Reversal, Nira, Hellkite Duelist); the
//! player's choice among several (616.1).
mod common;
use common::*;
use mtg_data::{cr, ruling};

fn loss_replacement(o: Object, instructions: Vec<LossInstruction>) -> Object {
    statics(o, vec![StaticEffect::LossReplacement { instructions }])
}

/// Exquisite Archangel — "If you would lose the game, instead exile this creature and your
/// life total becomes equal to your starting life total."
fn archangel(id: ObjId, c: PlayerId) -> Object {
    loss_replacement(
        creature(id, "Exquisite Archangel", c, 5, 5),
        vec![
            LossInstruction::ExileSource,
            LossInstruction::LifeBecomesStarting,
        ],
    )
}

/// The Golden Throne — "If you would lose the game, instead exile The Golden Throne and your
/// life total becomes 1."
fn golden_throne(id: ObjId, c: PlayerId) -> Object {
    loss_replacement(
        legendary(permanent(id, "The Golden Throne", c, &[CardType::Artifact])),
        vec![
            LossInstruction::ExileSource,
            LossInstruction::LifeBecomes { life: 1 },
        ],
    )
}

fn replaced(r: &SettleResult) -> Vec<(PlayerId, ObjId, Option<usize>)> {
    checks(r)
        .iter()
        .flatten()
        .filter_map(|p| match &p.event {
            Event::LossReplaced { player, by, effect } => Some((*player, *by, *effect)),
            _ => None,
        })
        .collect()
}

#[test]
fn exquisite_archangel_any_loss_and_starting_life() {
    cr!("704.5a", "704.5b", "103.4", "103.4c", "614.1a");
    ruling!(
        "Exquisite Archangel",
        "If you would have lost the game because you tried to draw from an empty library, you won’t lose again until you try to draw again"
    );
    let mut s = game(2);
    s.players[0].life = -4;
    s.objects.push(archangel(1, P1));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(replaced(&r), vec![(P1, 1, None)]);
    assert_eq!(zone(&s, "Exquisite Archangel"), Zone::Exile);
    assert_eq!(player(&s, P1).life, 20);
    // An empty-library draw, starting life 40 (Commander).
    let mut s = game(2);
    s.players[0].drew_from_empty_library = true;
    s.players[0].starting_life = 40;
    s.objects.push(archangel(1, P1));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(player(&s, P1).life, 40);
    assert_eq!(
        checks(&r).len(),
        1,
        "no second loss: the attempted draw is in the past"
    );
}

#[test]
fn exquisite_archangel_cant_lose_first_and_two_of_them() {
    cr!("616.1", "616.1e", "704.7");
    ruling!(
        "Exquisite Archangel",
        "If an effect says that you can’t lose the game, Exquisite Archangel’s effect doesn’t apply."
    );
    ruling!(
        "Exquisite Archangel",
        "If you control two Exquisite Archangels, you choose which one’s effect applies."
    );
    let mut s = game(2);
    s.players[0].life = 0;
    s.objects.push(archangel(1, P1));
    s.objects.push(statics(
        permanent(
            2,
            "Platinum Angel",
            P1,
            &[CardType::Artifact, CardType::Creature],
        ),
        vec![StaticEffect::CantLose],
    ));
    s.objects[1].toughness = 4;
    let r = run(&mut s);
    assert!(replaced(&r).is_empty());
    assert_eq!(zone(&s, "Exquisite Archangel"), Zone::Battlefield);
    // Two Archangels: P1 chooses the second; the first stays.
    let mut s = game(2);
    s.players[0].life = 0;
    s.objects.push(archangel(1, P1));
    s.objects.push(archangel(2, P1));
    let r = settle_with(&mut s, vec![Answer::Index { index: 1 }]);
    assert_eq!(
        r.decisions[0].decision,
        Decision::LossReplacement {
            player: P1,
            options: vec![
                LossReplacementRef::Static { source: 1 },
                LossReplacementRef::Static { source: 2 }
            ]
        }
    );
    assert_eq!(replaced(&r), vec![(P1, 2, None)]);
    assert_eq!(
        zones_of(&s, "Exquisite Archangel"),
        vec![Zone::Battlefield, Zone::Exile]
    );
}

#[test]
fn exquisite_archangel_dying_in_the_same_check() {
    cr!("704.3", "704.5g", "704.7");
    ruling!(
        "Exquisite Archangel",
        "its effect applies and your life total becomes equal to your starting life total"
    );
    // The Archangel is put into the graveyard by the same check: the replacement still
    // applies (it existed when the loss would happen); the exile finds it gone (the ruling's
    // choice of graveyard or exile isn't a decision point: reading 31).
    let mut s = game(2);
    s.players[0].life = 0;
    let mut a = archangel(1, P1);
    a.damage = 5;
    s.objects.push(a);
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(zone(&s, "Exquisite Archangel"), Zone::Graveyard);
    assert_eq!(player(&s, P1).life, 20);
}

#[test]
fn exquisite_archangel_and_golden_throne_in_two_headed_giant() {
    cr!("810.9c", "103.4a", "810.8a");
    ruling!(
        "Exquisite Archangel",
        "causes the team’s life total to become the team’s starting life total (normally 30)"
    );
    ruling!(
        "The Golden Throne",
        "In a Two-Headed Giant game, The Golden Throne's ability set's the team's life total to 1"
    );
    let mut s = two_headed_giant();
    s.teams[0].life = -2;
    s.objects.push(archangel(1, P2));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(s.teams[0].life, 30);
    let mut s = two_headed_giant();
    s.teams[0].life = -2;
    s.objects.push(golden_throne(1, P1));
    run(&mut s);
    assert_eq!(s.teams[0].life, 1);
    assert_eq!(zone(&s, "The Golden Throne"), Zone::Exile);
}

#[test]
fn golden_throne_poison_loses_right_after() {
    cr!("704.5c", "704.3", "704.7");
    ruling!(
        "The Golden Throne",
        "your life total becomes 1, but you will lose the game immediately afterward because you still have ten or more poison counters"
    );
    let mut s = game(3);
    s.players[0].poison = 10;
    s.objects.push(golden_throne(1, P1));
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(replaced(&r).len(), 1);
    assert!(matches!(
        c[1][0].event,
        Event::PlayerLost { player: P1, .. }
    ));
    // Exiled by the replacement in the first check (then gone with P1, 800.4a).
    assert!(c[0].iter().any(|p| matches!(
        &p.event,
        Event::ZoneChange { to: Zone::Exile, lki, .. } if lki.name == "The Golden Throne"
    )));
    assert!(!exists(&s, "The Golden Throne"));
}

/// Liliana's Other Contract — "If you would lose the game, instead exile Liliana's Other
/// Contract, then return it to the battlefield transformed under your control." Its back
/// face, Liliana's Undead Minion: legendary planeswalker, loyalty 5, "You can't lose the
/// game."
fn contract(id: ObjId, c: PlayerId, with_back: bool) -> Object {
    let mut o = loss_replacement(
        permanent(id, "Liliana's Other Contract", c, &[CardType::Enchantment]),
        vec![LossInstruction::ExileSourceReturnTransformed],
    );
    if with_back {
        o.other_face = Some(Box::new(Face {
            name: "Liliana's Undead Minion".into(),
            card_types: vec![CardType::Planeswalker],
            supertypes: vec![Supertype::Legendary],
            subtypes: vec!["You".into()],
            loyalty: Some(5),
            statics: vec![StaticAbility {
                effect: StaticEffect::CantLose,
                condition: None,
            }],
            ..Face::default()
        }));
    }
    o
}

#[test]
fn lilianas_other_contract_returns_transformed() {
    cr!("712.11a", "701.27h", "306.5b", "400.7", "104.3b");
    ruling!(
        "Liliana's Other Contract",
        "nothing can cause you to lose the game"
    );
    let mut s = game(2);
    s.players[0].life = -3;
    s.objects.push(contract(1, P1, true));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    let m = named(&s, "Liliana's Undead Minion");
    assert_eq!(m.zone, Zone::Battlefield);
    assert!(m.transformed);
    assert_eq!(m.controller, P1);
    assert_eq!(m.counters.get("loyalty"), Some(&5));
    assert!(m.id != 1);
    // Still at -3 life, but P1 can't lose the game while controlling it.
    assert_eq!(player(&s, P1).life, -3);
    let moves: Vec<(Zone, Zone)> = checks(&r)[0]
        .iter()
        .filter_map(|p| match &p.event {
            Event::ZoneChange { from, to, .. } => Some((*from, *to)),
            _ => None,
        })
        .collect();
    assert_eq!(
        moves,
        vec![
            (Zone::Battlefield, Zone::Exile),
            (Zone::Exile, Zone::Battlefield)
        ]
    );
    // A single-faced card stays in exile (712.11a); P1 then loses in the next check.
    let mut s = game(3);
    s.players[0].life = -3;
    s.objects.push(contract(1, P1, false));
    let mut p = Scripted::new(Vec::new());
    let r = check_once(&mut s, &mut p);
    assert_eq!(zone(&s, "Liliana's Other Contract"), Zone::Exile);
    assert!(lost(&r).is_empty());
    let r = run(&mut s);
    assert_eq!(lost(&r), vec![P1]);
}

#[test]
fn a_back_face_that_is_a_sorcery_stays_in_exile() {
    // "Put onto the battlefield with an instant or sorcery face up": the card stays in the
    // zone it is in (exile), front face up there (712.6a). No printed card combines the two;
    // the Contract is given a sorcery (or instant) back face.
    cr!("712.11b", "712.6a");
    for t in [CardType::Sorcery, CardType::Instant] {
        let mut s = game(3);
        s.players[0].life = -3;
        let mut o = contract(1, P1, true);
        o.other_face = Some(Box::new(Face {
            name: "Spell Face".into(),
            card_types: vec![t],
            ..Face::default()
        }));
        s.objects.push(o);
        let mut p = Scripted::new(Vec::new());
        let r = check_once(&mut s, &mut p);
        assert!(lost(&r).is_empty(), "the loss was replaced");
        let o = named(&s, "Liliana's Other Contract");
        assert_eq!(o.zone, Zone::Exile);
        assert!(!o.transformed);
        assert!(!exists(&s, "Spell Face"));
    }
}

#[test]
fn a_token_source_doesnt_return_and_ceases_to_exist() {
    // A token copy of Liliana's Other Contract, with both faces: exiled by its replacement,
    // it can't come back onto the battlefield. It stays in exile until the next check.
    cr!("111.8", "111.7", "704.5d");
    let mut s = game(3);
    s.players[0].life = -3;
    let mut o = contract(1, P1, true);
    o.token = true;
    s.objects.push(o);
    let mut p = Scripted::new(Vec::new());
    let r = check_once(&mut s, &mut p);
    assert!(lost(&r).is_empty(), "the loss was replaced");
    assert_eq!(replaced(&r), vec![(P1, 1, None)]);
    assert!(!exists(&s, "Liliana's Undead Minion"));
    assert_eq!(zone(&s, "Liliana's Other Contract"), Zone::Exile);
    let moves = checks(&r)[0]
        .iter()
        .filter(|p| matches!(p.event, Event::ZoneChange { .. }))
        .count();
    assert_eq!(moves, 1, "only into exile");
    // The next check: the token ceases to exist, and P1, still at -3 life, loses (and then
    // leaves the game, 800.4a).
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5a", "704.5d", "800.4a"]);
    assert_eq!(lost(&r), vec![P1]);
    assert!(!exists(&s, "Liliana's Other Contract"));
}

#[test]
fn a_transformed_permanent_leaving_is_its_front_face() {
    cr!("712.6a");
    // Liliana's Undead Minion with 0 loyalty: put into the graveyard (704.5i) as Liliana's
    // Other Contract.
    let mut s = game(2);
    let mut m = contract(1, P1, true);
    mtg_settle_ref::sba::turn_over(&mut m);
    m.counters.insert("loyalty".into(), 0);
    s.objects.push(m);
    run(&mut s);
    let o = named(&s, "Liliana's Other Contract");
    assert_eq!(o.zone, Zone::Graveyard);
    assert!(!o.transformed);
    assert_eq!(o.card_types, vec![CardType::Enchantment]);
}

#[test]
fn stunning_reversal_a_one_shot_effect() {
    cr!("614.1a", "704.5b", "104.2a");
    ruling!(
        "Stunning Reversal",
        "Stunning Reversal’s effect applies any time you would lose the game, even if you’re not losing due to your life total being 0 or less."
    );
    ruling!(
        "Stunning Reversal",
        "If each player would lose the game at the same time, but Stunning Reversal’s effect applies to you losing the game, you win the game"
    );
    // "The next time you would lose the game this turn, instead draw seven cards and your
    // life total becomes 1." Both players lose at once; P1's effect replaces P1's loss.
    let reversal = || LossReplacementEffect {
        label: "Stunning Reversal".into(),
        instructions: vec![
            LossInstruction::Draw { cards: 7 },
            LossInstruction::LifeBecomes { life: 1 },
        ],
    };
    let mut s = game(2);
    s.players[0].drew_from_empty_library = true;
    s.players[0].loss_replacements.push(reversal());
    s.players[1].life = 0;
    let r = run(&mut s);
    assert_eq!(replaced(&r), vec![(P1, 0, Some(0))]);
    assert!(checks(&r)[0].iter().any(|p| matches!(
        p.event,
        Event::CardsDrawn {
            player: P1,
            cards: 7
        }
    )));
    assert_eq!(player(&s, P1).life, 1);
    assert!(player(&s, P1).loss_replacements.is_empty(), "used up");
    assert_eq!(
        r.game_over,
        Some(GameOutcome {
            winners: vec![P1],
            draw: false
        })
    );
}

#[test]
fn nira_and_a_static_replacement_the_player_chooses() {
    cr!("616.1", "704.7");
    // Nira, Hellkite Duelist's effect ("the next time you would lose the game this turn,
    // instead draw three cards and your life total becomes 5") and The Golden Throne: P1
    // chooses Nira's (index 1); the Throne stays, the effect is used up.
    let mut s = game(2);
    s.players[0].life = 0;
    s.objects.push(golden_throne(1, P1));
    s.players[0].loss_replacements.push(LossReplacementEffect {
        label: "Nira".into(),
        instructions: vec![
            LossInstruction::Draw { cards: 3 },
            LossInstruction::LifeBecomes { life: 5 },
        ],
    });
    let r = settle_with(&mut s, vec![Answer::Index { index: 1 }]);
    assert_eq!(replaced(&r), vec![(P1, 0, Some(0))]);
    assert_eq!(player(&s, P1).life, 5);
    assert_eq!(zone(&s, "The Golden Throne"), Zone::Battlefield);
    assert!(player(&s, P1).loss_replacements.is_empty());
}

/// Puresteel Angel's emblem — "If you would lose the game, instead your life total becomes
/// 20, shuffle your graveyard into your library, you lose all poison counters, and you lose
/// this emblem."
fn puresteel_emblem(id: ObjId, c: PlayerId) -> Object {
    let mut e = loss_replacement(
        permanent(id, "Puresteel Angel emblem", c, &[CardType::Emblem]),
        vec![
            LossInstruction::LifeBecomes { life: 20 },
            LossInstruction::ShuffleIntoLibrary {
                hand: false,
                graveyard: true,
                permanents: false,
            },
            LossInstruction::LosePoisonCounters,
            LossInstruction::RemoveSource,
        ],
    );
    e.zone = Zone::Command;
    e
}

#[test]
fn puresteel_angel_emblem() {
    cr!("113.6p", "114.4", "704.5c", "704.7");
    ruling!(
        "Puresteel Angel",
        "If you have more than one of Puresteel Angel’s emblem, you’ll only lose one of them"
    );
    let mut s = game(2);
    s.players[0].poison = 12;
    s.objects.push(puresteel_emblem(1, P1));
    s.objects.push(puresteel_emblem(2, P1));
    let mut gy = permanent(3, "Graveyard Card", P1, &[CardType::Sorcery]);
    gy.zone = Zone::Graveyard;
    s.objects.push(gy);
    let mut hand = permanent(4, "Hand Card", P1, &[CardType::Sorcery]);
    hand.zone = Zone::Hand;
    s.objects.push(hand);
    s.objects.push(creature(5, "Bear", P1, 2, 2));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(r.decisions.len(), 1, "two emblems: P1 chooses one");
    assert_eq!(player(&s, P1).poison, 0);
    assert_eq!(player(&s, P1).life, 20);
    assert_eq!(zones_of(&s, "Puresteel Angel emblem"), vec![Zone::Command]);
    assert_eq!(zone(&s, "Graveyard Card"), Zone::Library);
    assert_eq!(zone(&s, "Hand Card"), Zone::Hand);
    assert_eq!(zone(&s, "Bear"), Zone::Battlefield);
}

#[test]
fn loss_replacement_json() {
    cr!("704.7");
    let input = r#"{ "state": { "players": [ { "id": 1, "life": 0, "starting_life": 40 }, { "id": 2,
        "loss_replacements": [ { "label": "Stunning Reversal",
          "instructions": [ { "kind": "draw", "cards": 7 }, { "kind": "life_becomes", "life": 1 } ] } ] } ],
      "active_player": 1,
      "objects": [ { "id": 1, "name": "Exquisite Archangel", "owner": 1, "controller": 1,
        "card_types": ["creature"], "power": 5, "toughness": 5,
        "statics": [ { "effect": { "kind": "loss_replacement", "instructions": [
          { "kind": "exile_source" }, { "kind": "life_becomes_starting" } ] } } ] } ] } }"#;
    let out: Output = serde_json::from_str(&settle_json(input).unwrap()).unwrap();
    assert_eq!(out.state.players[0].life, 40);
    assert_eq!(out.state.objects[0].zone, Zone::Exile);
    assert_eq!(out.state.players[1].loss_replacements.len(), 1);
}
