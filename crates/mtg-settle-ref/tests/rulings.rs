//! Card rulings about simultaneous state-based actions and the order of triggered
//! abilities. Each card is modeled from its Oracle text (quoted above its builder).
mod common;
use common::*;
use mtg_data::{cr, ruling};

// ---------------------------------------------------------------------------------------
// Cards

/// Platinum Angel — "You can't lose the game and your opponents can't win the game."
fn platinum_angel(id: ObjId, c: PlayerId) -> Object {
    let mut o = statics(
        creature(id, "Platinum Angel", c, 4, 4),
        vec![StaticEffect::CantLose, StaticEffect::OpponentsCantWin],
    );
    o.card_types.insert(0, CardType::Artifact);
    o
}

/// Gideon of the Trials's emblem — "As long as you control a Gideon planeswalker, you can't
/// lose the game and your opponents can't win the game."
fn gideon_emblem(id: ObjId, c: PlayerId) -> Object {
    let mut o = permanent(id, "Gideon of the Trials emblem", c, &[CardType::Emblem]);
    o.zone = Zone::Command;
    let cond = Some(Condition::YouControl {
        filter: Filter {
            types: vec![CardType::Planeswalker],
            subtypes: vec!["Gideon".into()],
            ..Filter::default()
        },
    });
    o.statics = vec![
        StaticAbility {
            effect: StaticEffect::CantLose,
            condition: cond.clone(),
        },
        StaticAbility {
            effect: StaticEffect::OpponentsCantWin,
            condition: cond,
        },
    ];
    o
}

fn gideon(id: ObjId, name: &str, c: PlayerId, loyalty: u32) -> Object {
    let mut g = legendary(planeswalker(id, name, c, loyalty));
    g.subtypes.push("Gideon".into());
    g
}

/// Blood Artist — "Whenever this creature or another creature dies, target player loses 1
/// life and you gain 1 life."
fn blood_artist(id: ObjId, c: PlayerId) -> Object {
    trigger(
        creature(id, "Blood Artist", c, 0, 1),
        "Blood Artist",
        TriggerEvent::Dies {
            filter: creatures(),
        },
    )
}

/// Zulaport Cutthroat — "Whenever this creature or another creature you control dies, each
/// opponent loses 1 life and you gain 1 life."
fn zulaport(id: ObjId, c: PlayerId) -> Object {
    trigger(
        creature(id, "Zulaport Cutthroat", c, 1, 1),
        "Zulaport Cutthroat",
        TriggerEvent::Dies {
            filter: creatures_you_control(),
        },
    )
}

/// Grave Pact — "Whenever a creature you control dies, each other player sacrifices a
/// creature of their choice."
fn grave_pact(id: ObjId, c: PlayerId) -> Object {
    trigger(
        permanent(id, "Grave Pact", c, &[CardType::Enchantment]),
        "Grave Pact",
        TriggerEvent::Dies {
            filter: creatures_you_control(),
        },
    )
}

/// Butcher of Malakir — "Whenever this creature or another creature you control dies, each
/// opponent sacrifices a creature of their choice."
fn butcher(id: ObjId, c: PlayerId) -> Object {
    trigger(
        creature(id, "Butcher of Malakir", c, 5, 4),
        "Butcher of Malakir",
        TriggerEvent::Dies {
            filter: creatures_you_control(),
        },
    )
}

/// Teysa Karlov — "If a creature dying causes a triggered ability of a permanent you
/// control to trigger, that ability triggers an additional time."
fn teysa(id: ObjId, c: PlayerId) -> Object {
    legendary(statics(
        creature(id, "Teysa Karlov", c, 2, 4),
        vec![StaticEffect::DyingTriggersAdditionalTime],
    ))
}

fn dying(mut o: Object) -> Object {
    o.damage = 99;
    o
}

fn labels_on_stack(s: &State, label: &str) -> usize {
    s.stack.iter().filter(|t| t.label == label).count()
}

fn legend_rule_doesnt_apply(o: Object, affects: Filter) -> Object {
    statics(o, vec![StaticEffect::LegendRuleDoesntApply { affects }])
}

// ---------------------------------------------------------------------------------------
// Losing the game

#[test]
fn platinum_angel_no_state_based_loss_while_you_control_it() {
    cr!("704.5a", "704.5b", "704.5c");
    ruling!("Platinum Angel", "matter whether you have 0 or less life");
    let mut s = game(2);
    s.players[0].life = -5;
    s.players[0].poison = 12;
    s.players[0].drew_from_empty_library = true;
    s.objects.push(platinum_angel(1, P1));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert!(r.game_over.is_none());
    // The Angel leaves: the life total and the poison counters still count; the attempted
    // draw was already checked (704.5b's "since the last time").
    s.objects[0].zone = Zone::Graveyard;
    let r = run(&mut s);
    let reasons = checks(&r)[0]
        .iter()
        .find_map(|p| match &p.event {
            Event::PlayerLost { reasons, .. } => Some(reasons.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(reasons, vec![LossReason::ZeroLife, LossReason::Poison]);
}

#[test]
fn platinum_angel_two_headed_giant_team_cant_lose() {
    cr!("810.8a", "704.6a", "704.5b");
    ruling!(
        "Platinum Angel",
        "Platinum Angel in a Two-Headed Giant game"
    );
    let mut s = two_headed_giant();
    s.teams[0].life = 0;
    s.players[1].drew_from_empty_library = true; // the teammate
    s.objects.push(platinum_angel(1, P1));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
}

#[test]
fn gideon_emblem_while_you_control_a_gideon() {
    cr!("704.5a", "704.5b", "704.5c", "113.6p");
    ruling!(
        "Gideon of the Trials",
        "matter whether you have 0 or less life"
    );
    let mut s = game(2);
    s.players[0].life = 0;
    s.players[0].poison = 10;
    s.players[0].drew_from_empty_library = true;
    s.objects.push(gideon_emblem(1, P1));
    s.objects.push(gideon(2, "Gideon of the Trials", P1, 3));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    // Not controlling a Gideon: the emblem does nothing.
    let mut s = game(2);
    s.players[0].life = 0;
    s.objects.push(gideon_emblem(1, P1));
    s.objects.push(gideon(2, "Gideon of the Trials", P2, 3));
    let r = run(&mut s);
    assert_eq!(lost(&r), vec![P1]);
}

#[test]
fn gideon_emblem_and_gideon_dying_in_the_same_check() {
    cr!("704.3", "704.5i", "704.5a");
    ruling!(
        "Gideon of the Trials",
        "Its effect will apply again later if another Gideon comes under your control"
    );
    // Gideon with no loyalty and a player at 0 life: the first check sees Gideon on the
    // battlefield, so only Gideon goes; the repeated check finds the player losing.
    let mut s = game(2);
    s.players[0].life = 0;
    s.objects.push(gideon_emblem(1, P1));
    s.objects.push(gideon(2, "Gideon of the Trials", P1, 0));
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(rules(&c[0]), vec!["704.5i"]);
    assert_eq!(rules(&c[1]), vec!["704.5a"]);
    // With another Gideon still there, the emblem keeps applying.
    let mut s = game(2);
    s.players[0].life = 0;
    s.objects.push(gideon_emblem(1, P1));
    s.objects.push(gideon(2, "Gideon of the Trials", P1, 0));
    s.objects.push(gideon(3, "Gideon, Ally of Zendikar", P1, 4));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(zone(&s, "Gideon of the Trials"), Zone::Graveyard);
    // You keep the emblem after Gideon is gone; it applies again once another Gideon comes
    // under your control.
    let mut s = game(2);
    s.objects.push(gideon_emblem(1, P1));
    s.objects.push(gideon(2, "Gideon of the Trials", P1, 0));
    run(&mut s);
    assert_eq!(zone(&s, "Gideon of the Trials"), Zone::Graveyard);
    assert_eq!(zone(&s, "Gideon of the Trials emblem"), Zone::Command);
    s.players[0].life = 0;
    s.objects.push(gideon(20, "Gideon Jura", P1, 6));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
}

#[test]
fn gideon_creature_with_indestructible_and_no_loyalty() {
    cr!("704.5i", "704.5g", "702.12b");
    ruling!(
        "Gideon of the Trials",
        "if Gideon has no loyalty counters on him"
    );
    let mut s = game(2);
    let mut g = gideon(1, "Gideon of the Trials", P1, 0);
    g.card_types.push(CardType::Creature);
    g.subtypes.extend(["Human".into(), "Soldier".into()]);
    g.power = 4;
    g.toughness = 4;
    g.indestructible = true;
    g.damage = 5;
    s.objects.push(g);
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5i"]);
    assert_eq!(zone(&s, "Gideon of the Trials"), Zone::Graveyard);
}

#[test]
fn gideon_emblem_in_two_headed_giant() {
    cr!("810.8a", "704.6a");
    ruling!(
        "Gideon of the Trials",
        "If your teammate controls a Gideon planeswalker but you do not"
    );
    let mut s = two_headed_giant();
    s.teams[0].life = 0;
    s.objects.push(gideon_emblem(1, P1));
    s.objects.push(gideon(2, "Gideon of the Trials", P2, 3)); // the teammate's
    let r = run(&mut s);
    let mut l = lost(&r);
    l.sort();
    assert_eq!(l, vec![P1, P2]);
    // You control the Gideon: your team can't lose.
    let mut s = two_headed_giant();
    s.teams[0].life = 0;
    s.objects.push(gideon_emblem(1, P1));
    s.objects.push(gideon(2, "Gideon of the Trials", P1, 3));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
}

/// Phyrexian Unlife — "You don't lose the game for having 0 or less life."
fn phyrexian_unlife(id: ObjId, c: PlayerId) -> Object {
    statics(
        permanent(id, "Phyrexian Unlife", c, &[CardType::Enchantment]),
        vec![StaticEffect::DontLoseForZeroLife],
    )
}

#[test]
fn phyrexian_unlife_leaving_and_other_reasons() {
    cr!("704.5a", "704.5c");
    ruling!(
        "Phyrexian Unlife",
        "0 or less life and Phyrexian Unlife leaves the battlefield"
    );
    ruling!(
        "Phyrexian Unlife",
        "including having ten or more poison counters or drawing a card from a library with no cards in it"
    );
    let mut s = game(2);
    s.players[0].life = -2;
    s.objects.push(phyrexian_unlife(1, P1));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    s.objects[0].zone = Zone::Graveyard;
    let r = run(&mut s);
    assert_eq!(lost(&r), vec![P1]);
    for poisoned in [true, false] {
        let mut s = game(2);
        s.players[0].life = -2;
        if poisoned {
            s.players[0].poison = 10;
        } else {
            s.players[0].drew_from_empty_library = true;
        }
        s.objects.push(phyrexian_unlife(1, P1));
        let r = run(&mut s);
        assert_eq!(lost(&r), vec![P1]);
    }
}

/// Lich — "You don't lose the game for having 0 or less life." ... "When this enchantment is
/// put into a graveyard from the battlefield, you lose the game."
fn lich(id: ObjId, c: PlayerId) -> Object {
    trigger(
        statics(
            permanent(id, "Lich", c, &[CardType::Enchantment]),
            vec![StaticEffect::DontLoseForZeroLife],
        ),
        "you lose the game",
        TriggerEvent::PutIntoGraveyardFromBattlefield { filter: this() },
    )
}

#[test]
fn lich_stolen_you_lose_for_zero_life() {
    cr!("704.5a");
    ruling!(
        "Lich",
        "you will lose the game due to a zero life total as a State-Based Action"
    );
    let mut s = game(2);
    s.players[0].life = 0;
    let mut l = lich(1, P1);
    l.controller = P2;
    s.objects.push(l);
    let r = run(&mut s);
    assert_eq!(lost(&r), vec![P1]);
}

#[test]
fn lich_leaving_you_lose_before_its_ability_goes_on_the_stack() {
    cr!("704.5a", "117.5", "603.10a");
    ruling!(
        "Lich",
        "causing you to lose as a State-Based Action before the last ability can even go on the stack"
    );
    let mut s = game(2);
    s.players[0].life = -3;
    s.objects.push(lich(1, P1));
    let e = left_battlefield(&mut s, "Lich", Zone::Graveyard, false);
    s.events.push(e);
    let r = run(&mut s);
    assert_eq!(triggered(&r).len(), 1, "the ability triggered");
    assert!(s.stack.is_empty(), "but never went on the stack");
    assert_eq!(r.game_over.unwrap().winners, vec![P2]);
}

#[test]
fn lich_put_into_a_graveyard_not_exiled() {
    cr!("603.6c", "603.10a");
    ruling!("Lich", "at the time the Lich is put into the graveyard");
    // With 5 life, Lich put into the graveyard: its last ability triggers all the same.
    let mut s = game(2);
    s.players[0].life = 5;
    s.objects.push(lich(1, P1));
    let e = left_battlefield(&mut s, "Lich", Zone::Graveyard, false);
    s.events.push(e);
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["you lose the game"]);
    // Exiled, it isn't put into a graveyard; Nefarious Lich's "leaves the battlefield" is.
    let mut s = game(2);
    s.players[0].life = 5;
    s.objects.push(lich(1, P1));
    s.objects.push(trigger(
        permanent(2, "Nefarious Lich", P1, &[CardType::Enchantment]),
        "Nefarious Lich",
        TriggerEvent::LeavesBattlefield { filter: this() },
    ));
    let e1 = left_battlefield(&mut s, "Lich", Zone::Exile, false);
    let e2 = left_battlefield(&mut s, "Nefarious Lich", Zone::Exile, false);
    s.events = vec![e1, e2];
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Nefarious Lich"]);
}

#[test]
fn nefarious_lich_doesnt_stop_losing_for_zero_life() {
    cr!("704.5a");
    ruling!(
        "Nefarious Lich",
        "This card will not prevent you from losing the game due to zero or less life"
    );
    // Its abilities are a damage replacement, a life-gain replacement and a leaves trigger:
    // none is about losing for 0 life.
    let mut s = game(2);
    s.players[0].life = 0;
    s.objects.push(trigger(
        permanent(1, "Nefarious Lich", P1, &[CardType::Enchantment]),
        "you lose the game",
        TriggerEvent::LeavesBattlefield { filter: this() },
    ));
    let r = run(&mut s);
    assert_eq!(lost(&r), vec![P1]);
}

/// Lich's Mirror — "If you would lose the game, instead shuffle your hand, your graveyard,
/// and all permanents you own into your library, then draw seven cards and your life total
/// becomes 20."
fn lichs_mirror(id: ObjId, c: PlayerId) -> Object {
    statics(
        permanent(id, "Lich's Mirror", c, &[CardType::Artifact]),
        vec![StaticEffect::LoseReplacement {
            shuffle_into_library: true,
            life_becomes: Some(20),
        }],
    )
}

#[test]
fn lichs_mirror_replaces_all_simultaneous_losses_once() {
    cr!("704.7", "704.5a", "704.5b");
    ruling!(
        "Lich's Mirror",
        "a single Lich's Mirror will replace all of them"
    );
    let mut s = game(2);
    s.players[0].life = -1;
    s.players[0].drew_from_empty_library = true;
    s.objects.push(lichs_mirror(1, P1));
    s.objects.push(creature(2, "Bear", P1, 2, 2));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    let replaced = checks(&r)[0]
        .iter()
        .filter(|p| matches!(p.event, Event::LossReplaced { .. }))
        .count();
    assert_eq!(replaced, 1);
    assert_eq!(zone(&s, "Bear"), Zone::Library);
    assert_eq!(player(&s, P1).life, 20);
}

#[test]
fn lichs_mirror_what_it_shuffles_away() {
    cr!("704.5a", "704.5d");
    ruling!("Lich's Mirror", "regardless of who controls them");
    ruling!("Lich's Mirror", "permanents you control but don't own");
    ruling!(
        "Lich's Mirror",
        "shuffles tokens you own into your library, too"
    );
    ruling!(
        "Lich's Mirror",
        "If it's in your graveyard, it will be shuffled into your library"
    );
    let mut s = game(2);
    s.players[0].life = -2;
    s.objects.push(lichs_mirror(1, P1));
    // P1's creature that P2 controls; P2's creature that P1 controls.
    let mut lent = creature(2, "Lent Bear", P1, 2, 2);
    lent.controller = P2;
    s.objects.push(lent);
    let mut borrowed = creature(3, "Borrowed Bear", P2, 2, 2);
    borrowed.controller = P1;
    s.objects.push(borrowed);
    let mut tok = creature(4, "Soldier Token", P1, 1, 1);
    tok.token = true;
    s.objects.push(tok);
    // The spell that dealt the damage, already in P1's graveyard; an exiled card stays.
    let mut spell = permanent(5, "Bolt", P1, &[CardType::Instant]);
    spell.zone = Zone::Graveyard;
    s.objects.push(spell);
    let mut exiled = permanent(6, "Exiled Card", P1, &[CardType::Sorcery]);
    exiled.zone = Zone::Exile;
    s.objects.push(exiled);
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(zone(&s, "Lent Bear"), Zone::Library);
    assert_eq!(zone(&s, "Bolt"), Zone::Library);
    assert_eq!(zone(&s, "Borrowed Bear"), Zone::Battlefield);
    assert_eq!(zone(&s, "Exiled Card"), Zone::Exile);
    // The token went to the library and ceased to exist in the next check.
    assert!(!exists(&s, "Soldier Token"));
    assert_eq!(rules(&checks(&r)[1]), vec!["704.5d"]);
}

#[test]
fn lichs_mirror_cant_help_a_second_time() {
    cr!("704.5c", "704.3");
    ruling!("Lich's Mirror", "it can't help you a second time");
    // Ten poison counters: Lich's Mirror replaces the loss and shuffles itself away; the
    // poison counters stay, and the next check loses the game.
    let mut s = game(2);
    s.players[0].poison = 10;
    s.objects.push(lichs_mirror(1, P1));
    let r = run(&mut s);
    let c = checks(&r);
    assert!(c[0]
        .iter()
        .any(|p| matches!(p.event, Event::LossReplaced { player: 1, .. })));
    assert!(c[1]
        .iter()
        .any(|p| matches!(p.event, Event::PlayerLost { player: 1, .. })));
    assert_eq!(r.game_over.unwrap().winners, vec![P2]);
}

#[test]
fn lichs_mirror_and_a_creature_dying_in_the_same_check() {
    cr!("704.5a", "704.5g", "603.10a");
    ruling!(
        "Lich's Mirror",
        "If the creature is put into your graveyard, it isn't shuffled into your library"
    );
    // The ruling lets the creature's controller choose between your graveyard and your
    // library; the model always takes the graveyard (README, "Not covered"), and the
    // creature's dies abilities trigger.
    let mut s = game(2);
    s.players[0].life = 0;
    s.objects.push(lichs_mirror(1, P1));
    s.objects.push(dying(trigger(
        creature(2, "Doomed Bear", P1, 2, 2),
        "dies",
        TriggerEvent::Dies { filter: this() },
    )));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(zone(&s, "Lich's Mirror"), Zone::Library);
    assert_eq!(zone(&s, "Doomed Bear"), Zone::Graveyard);
    assert_eq!(stack_labels(&s), vec!["dies"]);
}

#[test]
fn lichs_mirror_does_nothing_if_you_cant_lose() {
    cr!("704.5a");
    ruling!("Lich's Mirror", "you control a Platinum Angel");
    let mut s = game(2);
    s.players[0].life = -1;
    s.objects.push(lichs_mirror(1, P1));
    s.objects.push(platinum_angel(2, P1));
    let r = run(&mut s);
    assert!(checks(&r).is_empty());
    assert_eq!(player(&s, P1).life, -1);
    assert_eq!(zone(&s, "Lich's Mirror"), Zone::Battlefield);
}

#[test]
fn lichs_mirror_two_headed_giant_teammate_does_nothing() {
    cr!("704.6a", "810.8a", "704.7");
    ruling!(
        "Lich's Mirror",
        "if your team would lose the game and you control Lich"
    );
    let mut s = two_headed_giant();
    s.teams[0].life = -4;
    s.objects.push(lichs_mirror(1, P2));
    s.objects.push(creature(2, "P1 Bear", P1, 2, 2));
    s.objects.push(creature(3, "P2 Bear", P2, 2, 2));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(s.teams[0].life, 20);
    assert_eq!(zone(&s, "P2 Bear"), Zone::Library);
    assert_eq!(zone(&s, "P1 Bear"), Zone::Battlefield);
    // The same when the reason is that the teammate attempted to draw from an empty library;
    // the team's life total becomes 20 from above, too.
    let mut s = two_headed_giant();
    s.players[0].drew_from_empty_library = true;
    s.objects.push(lichs_mirror(1, P2));
    s.objects.push(creature(2, "P1 Bear", P1, 2, 2));
    s.objects.push(creature(3, "P2 Bear", P2, 2, 2));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(s.teams[0].life, 20);
    assert_eq!(zone(&s, "P2 Bear"), Zone::Library);
    assert_eq!(zone(&s, "P1 Bear"), Zone::Battlefield);
}

#[test]
fn lichs_mirror_everyone_else_loses_and_its_controller_wins() {
    cr!("704.5a", "104.2a");
    ruling!("Lich's Mirror", "and everyone else loses");
    let mut s = game(3);
    for p in &mut s.players {
        p.life = 0;
    }
    s.objects.push(lichs_mirror(1, P2));
    let r = run(&mut s);
    let mut l = lost(&r);
    l.sort();
    assert_eq!(l, vec![P1, P3]);
    assert_eq!(
        r.game_over,
        Some(GameOutcome {
            winners: vec![P2],
            draw: false
        })
    );
}

#[test]
fn lichs_mirror_leaves_phased_out_permanents_alone() {
    cr!("702.26b", "704.5a");
    let mut s = game(2);
    s.players[0].life = 0;
    s.objects.push(lichs_mirror(1, P1));
    let mut phased = creature(2, "Phased Bear", P1, 2, 2);
    phased.phased_out = true;
    s.objects.push(phased);
    run(&mut s);
    assert_eq!(zone(&s, "Lich's Mirror"), Zone::Library);
    let b = named(&s, "Phased Bear");
    assert_eq!((b.id, b.zone, b.phased_out), (2, Zone::Battlefield, true));
}

#[test]
fn incite_rebellion_all_players_at_zero_is_a_draw() {
    cr!("104.4a", "704.5a");
    ruling!(
        "Incite Rebellion",
        "If this causes all players to have 0 or less life, the game is a draw"
    );
    let mut s = game(2);
    let mut spell = permanent(1, "Incite Rebellion", P1, &[CardType::Sorcery]);
    spell.zone = Zone::Graveyard; // it has resolved
    s.objects.push(spell);
    s.players[0].life = 0;
    s.players[1].life = -1;
    let r = run(&mut s);
    assert!(r.game_over.unwrap().draw);
}

#[test]
fn bone_picker_player_loses_while_their_creatures_die() {
    cr!("704.3", "704.5a", "704.5g");
    ruling!(
        "Bone Picker",
        "a player may lose the game at the same time that their creatures die"
    );
    let mut s = game(3);
    let mut bp = creature(1, "Bone Picker", P1, 3, 2);
    bp.zone = Zone::Hand;
    s.objects.push(bp);
    s.players[1].life = 0;
    s.objects.push(dying(creature(2, "Their Bear", P2, 2, 2)));
    let r = run(&mut s);
    let first = &checks(&r)[0];
    assert!(first.iter().any(|p| matches!(
        &p.event,
        Event::ZoneChange { lki, to: Zone::Graveyard, .. } if lki.name == "Their Bear"
    )));
    assert!(first
        .iter()
        .any(|p| matches!(p.event, Event::PlayerLost { player: 2, .. })));
}

/// Sengir, the Dark Baron — "Whenever another creature dies, put two +1/+1 counters on
/// Sengir. Whenever another player loses the game, you gain life equal to that player's
/// life total as the turn began."
fn sengir(id: ObjId, c: PlayerId) -> Object {
    let o = legendary(creature(id, "Sengir, the Dark Baron", c, 4, 4));
    let o = trigger(
        o,
        "Sengir counters",
        TriggerEvent::Dies {
            filter: Filter {
                types: vec![CardType::Creature],
                this: Some(false),
                ..Filter::default()
            },
        },
    );
    trigger(
        o,
        "Sengir life",
        TriggerEvent::PlayerLosesGame {
            player: Rel::NotYou,
        },
    )
}

#[test]
fn sengir_losing_at_the_same_time_as_another_player() {
    cr!("603.10f", "800.4d", "104.5");
    ruling!(
        "Sengir, the Dark Baron",
        "If you and another player lose the game at the same time"
    );
    let mut s = game(4);
    s.objects.push(sengir(1, P1));
    s.players[0].life = 0;
    s.players[1].life = 0;
    let r = run(&mut s);
    // It triggered (for P2) but its controller left: not put on the stack.
    let t = triggered(&r);
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].about_player, Some(P2));
    assert!(s.stack.is_empty());
    // P3 and P4 are still playing.
    assert!(r.game_over.is_none());
}

#[test]
fn sengir_dies_with_other_creatures() {
    cr!("603.10a", "704.5g");
    ruling!(
        "Sengir, the Dark Baron",
        "dealt lethal damage at the same time as other creatures"
    );
    let mut s = game(2);
    s.objects.push(dying(sengir(1, P1)));
    s.objects.push(dying(creature(2, "Bear", P1, 2, 2)));
    s.objects.push(dying(creature(3, "Wolf", P2, 2, 2)));
    run(&mut s);
    assert_eq!(zone(&s, "Sengir, the Dark Baron"), Zone::Graveyard);
    assert_eq!(labels_on_stack(&s, "Sengir counters"), 2);
}

#[test]
fn blood_tyrant_sees_a_state_based_loss() {
    cr!("603.10f", "704.5a");
    ruling!("Blood Tyrant", "due to a state-based action");
    let mut s = game(3);
    s.objects.push(trigger(
        creature(1, "Blood Tyrant", P1, 5, 5),
        "Blood Tyrant",
        TriggerEvent::PlayerLosesGame { player: Rel::Any },
    ));
    s.players[2].poison = 10;
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Blood Tyrant"]);
}

// ---------------------------------------------------------------------------------------
// Dying together and triggering

#[test]
fn blood_artist_dies_with_other_creatures() {
    cr!("603.10a", "704.5g", "704.3");
    ruling!(
        "Blood Artist",
        "If Blood Artist and one or more other creatures die at the same time"
    );
    let mut s = game(2);
    s.objects.push(dying(blood_artist(1, P1)));
    s.objects.push(dying(creature(2, "Bear", P1, 2, 2)));
    s.objects.push(creature(3, "Wolf", P2, 2, 0));
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "Blood Artist"), 3);
}

#[test]
fn zulaport_cutthroat_dies_with_another_creature_you_control() {
    cr!("603.10a", "704.5f");
    ruling!(
        "Zulaport Cutthroat",
        "dies at the same time as Zulaport Cutthroat"
    );
    let mut s = game(2);
    s.objects.push(creature_0(zulaport(1, P1)));
    s.objects.push(creature(2, "Bear", P1, 2, 0));
    s.objects.push(creature(3, "Their Bear", P2, 2, 0));
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "Zulaport Cutthroat"), 2);
    assert!(s.stack.iter().all(|t| t.controller == P1));
}

fn creature_0(mut o: Object) -> Object {
    o.toughness = 0;
    o
}

#[test]
fn grave_pact_triggers_once_per_creature_dying_together() {
    cr!("603.10a", "603.2c");
    ruling!(
        "Grave Pact",
        "If multiple creatures you control die at the same time"
    );
    let mut s = game(2);
    s.objects.push(grave_pact(1, P1));
    for id in 2..=4 {
        s.objects
            .push(creature(id, &format!("Bear {id}"), P1, 2, 0));
    }
    s.objects.push(creature(5, "Their Bear", P2, 2, 0));
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "Grave Pact"), 3);
}

#[test]
fn grave_pact_two_headed_giant_teammates_creature() {
    cr!("603.10a", "810.5");
    ruling!(
        "Grave Pact",
        "trigger when a creature your teammate controls dies"
    );
    let mut s = two_headed_giant();
    s.objects.push(grave_pact(1, P1));
    s.objects.push(creature(2, "Teammate's Bear", P2, 2, 0));
    run(&mut s);
    assert!(s.stack.is_empty());
}

#[test]
fn grave_pact_chain_reaction() {
    cr!("603.2", "603.10a");
    ruling!("Grave Pact", "a chain reaction happens");
    // P1's Grave Pact resolved and P2 sacrificed a creature: P2's Grave Pact triggers.
    let mut s = game(2);
    s.objects.push(grave_pact(1, P1));
    s.objects.push(grave_pact(2, P2));
    s.objects.push(creature(3, "P2 Bear", P2, 2, 2));
    let e = left_battlefield(&mut s, "P2 Bear", Zone::Graveyard, true);
    s.events.push(e);
    run(&mut s);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].controller, P2);
}

#[test]
fn butcher_of_malakir_dying_with_another_creature_and_two_butchers() {
    cr!("603.10a", "603.2c");
    ruling!(
        "Butcher of Malakir",
        "(possibly including Butcher of Malakir itself)"
    );
    ruling!(
        "Butcher of Malakir",
        "abilities will trigger. Each opponent will sacrifice"
    );
    let mut s = game(2);
    s.objects.push(dying(butcher(1, P1)));
    s.objects.push(dying(creature(2, "Bear", P1, 2, 2)));
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "Butcher of Malakir"), 2);
    // Two Butchers that stay, one creature dies: each Butcher triggers.
    let mut s = game(2);
    s.objects.push(butcher(1, P1));
    s.objects.push(butcher(2, P1));
    s.objects.push(dying(creature(3, "Bear", P1, 2, 2)));
    run(&mut s);
    let sources: Vec<ObjId> = s.stack.iter().map(|t| t.source).collect();
    assert_eq!(sources, vec![1, 2]);
}

// ---------------------------------------------------------------------------------------
// Teysa Karlov

fn death_watcher(id: ObjId, c: PlayerId) -> Object {
    trigger(
        permanent(id, "Death Watcher", c, &[CardType::Enchantment]),
        "watch",
        TriggerEvent::Dies {
            filter: creatures(),
        },
    )
}

#[test]
fn teysa_dying_at_the_same_time() {
    cr!("603.2d", "603.10a");
    ruling!("Teysa Karlov", "including Teysa itself dying");
    let mut s = game(2);
    s.objects.push(death_watcher(1, P1));
    s.objects.push(creature_0(teysa(2, P1)));
    s.objects.push(creature(3, "Bear", P2, 2, 0));
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "watch"), 4);
}

#[test]
fn teysa_two_of_them_and_the_legend_rule() {
    cr!("603.2d", "704.5j", "603.10a");
    ruling!("Teysa Karlov", "triggers three times");
    let mut s = game(2);
    s.objects.push(death_watcher(1, P1));
    s.objects.push(teysa(2, P1));
    s.objects.push(teysa(3, P1));
    let r = run(&mut s);
    assert_eq!(r.decisions.len(), 2); // legend rule, then trigger order
    assert_eq!(labels_on_stack(&s, "watch"), 3);
}

#[test]
fn teysa_leaves_the_battlefield_abilities_and_another_permanent_leaving() {
    cr!("603.2d", "603.6c", "603.10a");
    ruling!(
        "Teysa Karlov",
        "will trigger twice if that creature leaves the battlefield by dying"
    );
    ruling!(
        "Teysa Karlov",
        "at the same time that another permanent you control leaves the battlefield"
    );
    let mut s = game(2);
    s.objects.push(teysa(1, P1));
    s.objects.push(trigger(
        creature(2, "Leaver", P1, 1, 0),
        "left",
        TriggerEvent::LeavesBattlefield { filter: this() },
    ));
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "left"), 2);
    // A noncreature permanent with "whenever a creature dies" destroyed at the same time as
    // a creature (input events from a resolving spell).
    let mut s = game(2);
    s.objects.push(teysa(1, P1));
    s.objects.push(death_watcher(2, P1));
    s.objects.push(creature(3, "Bear", P1, 2, 2));
    let e1 = left_battlefield(&mut s, "Death Watcher", Zone::Graveyard, false);
    let e2 = left_battlefield(&mut s, "Bear", Zone::Graveyard, false);
    s.events = vec![e1, e2];
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "watch"), 2);
}

#[test]
fn teysa_land_creature_and_artifact_creature() {
    cr!("603.2d", "700.4");
    ruling!("Teysa Karlov", "if a land that has become a creature dies");
    ruling!(
        "Teysa Karlov",
        "whenever an artifact is put into a graveyard from the battlefield"
    );
    let mut s = game(2);
    s.objects.push(teysa(1, P1));
    let mut land = trigger(
        permanent(
            2,
            "Animated Land",
            P1,
            &[CardType::Land, CardType::Creature],
        ),
        "land died",
        TriggerEvent::Dies { filter: this() },
    );
    land.toughness = 0;
    s.objects.push(land);
    s.objects.push(trigger(
        permanent(3, "Artifact Watcher", P1, &[CardType::Enchantment]),
        "artifact",
        TriggerEvent::PutIntoGraveyardFromBattlefield {
            filter: Filter {
                types: vec![CardType::Artifact],
                ..Filter::default()
            },
        },
    ));
    let mut golem = creature(4, "Golem", P2, 3, 0);
    golem.card_types.insert(0, CardType::Artifact);
    s.objects.push(golem);
    let mut rock = permanent(5, "Rock", P2, &[CardType::Artifact]);
    rock.attached_to = None;
    s.objects.push(rock);
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "land died"), 2);
    assert_eq!(labels_on_stack(&s, "artifact"), 2);
}

#[test]
fn teysa_sacrifice_trigger_only_once() {
    cr!("603.2d", "603.10a");
    ruling!("Teysa Karlov", "triggers only once");
    let mut s = game(2);
    s.objects.push(teysa(1, P1));
    s.objects.push(death_watcher(2, P1));
    s.objects.push(trigger(
        permanent(3, "Sac Watcher", P1, &[CardType::Enchantment]),
        "sacrificed",
        TriggerEvent::Sacrificed {
            filter: Filter {
                types: vec![CardType::Creature],
                controller: Rel::You,
                ..Filter::default()
            },
        },
    ));
    s.objects.push(creature(4, "Bear", P1, 2, 2));
    let e = left_battlefield(&mut s, "Bear", Zone::Graveyard, true);
    s.events.push(e);
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "sacrificed"), 1);
    assert_eq!(labels_on_stack(&s, "watch"), 2);
}

#[test]
fn teysa_doesnt_affect_an_emblems_ability() {
    cr!("603.2d", "114.4", "603.10a");
    // Sephiroth, One-Winged Angel's emblem — "Whenever a creature dies, target opponent loses
    // 1 life and you gain 1 life." Teysa's "a triggered ability of a permanent you control":
    // an emblem isn't a permanent, so its ability triggers once; a permanent's twice.
    let mut s = game(2);
    s.objects.push(teysa(1, P1));
    let mut emblem = trigger(
        permanent(2, "Sephiroth emblem", P1, &[CardType::Emblem]),
        "emblem",
        TriggerEvent::Dies {
            filter: creatures(),
        },
    );
    emblem.zone = Zone::Command;
    s.objects.push(emblem);
    s.objects.push(death_watcher(3, P1));
    s.objects.push(creature(4, "Bear", P2, 2, 0));
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "emblem"), 1);
    assert_eq!(labels_on_stack(&s, "watch"), 2);
}

#[test]
fn teysa_a_creatures_own_dies_ability() {
    cr!("603.2d", "603.10a");
    ruling!("Teysa Karlov", "a creature's own");
    let mut s = game(2);
    s.objects.push(teysa(1, P1));
    s.objects.push(trigger(
        creature(2, "Doomed Sage", P1, 1, 0),
        "own dies",
        TriggerEvent::Dies { filter: this() },
    ));
    // An opponent's creature: an ability of a permanent P1 doesn't control triggers once.
    s.objects.push(trigger(
        creature(3, "Their Sage", P2, 1, 0),
        "their dies",
        TriggerEvent::Dies { filter: this() },
    ));
    run(&mut s);
    assert_eq!(labels_on_stack(&s, "own dies"), 2);
    assert_eq!(labels_on_stack(&s, "their dies"), 1);
}

#[test]
fn sephiroth_dies_with_other_creatures() {
    cr!("603.10a", "704.5f");
    ruling!(
        "Sephiroth, Fabled SOLDIER // Sephiroth, One-Winged Angel",
        "its last ability will trigger for each of those other creatures"
    );
    // Sephiroth, Fabled SOLDIER — "Whenever another creature dies, target opponent loses 1
    // life and you gain 1 life. ..."
    let mut s = game(2);
    s.objects.push(trigger(
        legendary(creature(1, "Sephiroth, Fabled SOLDIER", P1, 3, 0)),
        "Sephiroth",
        TriggerEvent::Dies {
            filter: Filter {
                types: vec![CardType::Creature],
                this: Some(false),
                ..Filter::default()
            },
        },
    ));
    s.objects.push(creature(2, "Bear", P1, 2, 0));
    s.objects.push(creature(3, "Wolf", P2, 2, 0));
    let r = run(&mut s);
    assert_eq!(labels_on_stack(&s, "Sephiroth"), 2);
    let mut about: Vec<ObjId> = triggered(&r)
        .iter()
        .filter_map(|t| t.about_object)
        .collect();
    about.sort();
    assert_eq!(about, vec![2, 3]);
}

// ---------------------------------------------------------------------------------------
// The legend rule

#[test]
fn kokusho_legend_rule_dies_trigger() {
    // Kokusho, the Evening Star — "When Kokusho dies, each opponent loses 5 life. You gain
    // life equal to the life lost this way." (Oracle text; no ruling)
    cr!("704.5j", "603.10a", "700.4");
    let mut s = game(2);
    for id in [1, 2] {
        s.objects.push(trigger(
            legendary(creature(id, "Kokusho, the Evening Star", P1, 5, 5)),
            "Kokusho",
            TriggerEvent::Dies { filter: this() },
        ));
    }
    let r = settle_with(&mut s, vec![Answer::Object { id: 2 }]);
    assert_eq!(stack_labels(&s), vec!["Kokusho"]);
    assert_eq!(triggered(&r)[0].about_object, Some(1));
}

#[test]
fn mayhem_devil_legend_rule_isnt_a_sacrifice_but_a_saga_is() {
    cr!("704.5j", "704.5s", "603.10a");
    ruling!(
        "Mayhem Devil",
        "A legendary permanent that is put into a graveyard because of the"
    );
    // Mayhem Devil — "Whenever a player sacrifices a permanent, this creature deals 1 damage
    // to any target."
    let devil = || {
        trigger(
            creature(1, "Mayhem Devil", P1, 3, 3),
            "Mayhem Devil",
            TriggerEvent::Sacrificed { filter: filter() },
        )
    };
    let mut s = game(2);
    s.objects.push(devil());
    s.objects.push(legendary(creature(2, "Isamaru", P2, 2, 2)));
    s.objects.push(legendary(creature(3, "Isamaru", P2, 2, 2)));
    run(&mut s);
    assert!(s.stack.is_empty());
    let mut s = game(2);
    s.objects.push(devil());
    let mut saga = with_counters(
        permanent(2, "Saga", P2, &[CardType::Enchantment]),
        "lore",
        3,
    );
    saga.subtypes.push("Saga".into());
    saga = trigger(saga, "chapter 3", TriggerEvent::Chapter { chapter: 3 });
    s.objects.push(saga);
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Mayhem Devil"]);
}

#[test]
fn mirror_gallery_leaving_legend_rule_applies_at_the_next_check() {
    cr!("704.3", "704.5j", "704.5f");
    ruling!(
        "Mirror Gallery",
        "will apply the next time state-based actions are performed"
    );
    // Mirror Gallery — "The 'legend rule' doesn't apply." Here it is a 0-toughness artifact
    // creature, so it leaves in the first check, which still sees it.
    let mut s = game(2);
    let mut g = legend_rule_doesnt_apply(creature(1, "Mirror Gallery", P1, 0, 0), filter());
    g.card_types.insert(0, CardType::Artifact);
    s.objects.push(g);
    s.objects.push(legendary(creature(2, "Isamaru", P1, 2, 2)));
    s.objects.push(legendary(creature(3, "Isamaru", P1, 2, 2)));
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(rules(&c[0]), vec!["704.5f"]);
    assert_eq!(rules(&c[1]), vec!["704.5j"]);
}

/// Brothers Yamazaki — "If there are exactly two permanents named Brothers Yamazaki on the
/// battlefield, the 'legend rule' doesn't apply to them."
fn brothers(id: ObjId, c: PlayerId) -> Object {
    let named = Filter {
        name: Some("Brothers Yamazaki".into()),
        ..Filter::default()
    };
    let mut o = legendary(creature(id, "Brothers Yamazaki", c, 2, 1));
    o.statics.push(StaticAbility {
        effect: StaticEffect::LegendRuleDoesntApply {
            affects: named.clone(),
        },
        condition: Some(Condition::ExactlyOnBattlefield {
            filter: named,
            count: 2,
        }),
    });
    o
}

#[test]
fn brothers_yamazaki_two_but_not_three() {
    cr!("704.5j");
    ruling!(
        "Brothers Yamazaki",
        "If a third Brothers Yamazaki enters the battlefield, the legend rule will apply"
    );
    ruling!(
        "Brothers Yamazaki",
        "The two Brothers could be controlled by different players"
    );
    let mut s = game(2);
    s.objects.push(brothers(1, P1));
    s.objects.push(brothers(2, P1));
    let r = run(&mut s);
    assert!(checks(&r).is_empty());
    s.objects.push(brothers(3, P2));
    let r = run(&mut s);
    // Only P1, who controls two, chooses; P2's stays.
    assert_eq!(r.decisions.len(), 1);
    assert_eq!(r.decisions[0].decision.player(), P1);
    assert_eq!(
        zones_of(&s, "Brothers Yamazaki")
            .iter()
            .filter(|z| **z == Zone::Battlefield)
            .count(),
        2
    );
    assert_eq!(named(&s, "Brothers Yamazaki").zone, Zone::Battlefield);
}

#[test]
fn sakashima_of_a_thousand_faces_leaving() {
    cr!("704.3", "704.5j", "704.5f");
    ruling!(
        "Sakashima of a Thousand Faces",
        "perhaps because Sakashima of a Thousand Faces leaves the battlefield"
    );
    let mut s = game(2);
    s.objects.push(legend_rule_doesnt_apply(
        legendary(creature(1, "Sakashima of a Thousand Faces", P1, 3, 0)),
        Filter {
            controller: Rel::You,
            ..Filter::default()
        },
    ));
    s.objects.push(legendary(creature(2, "Isamaru", P1, 2, 2)));
    s.objects.push(legendary(creature(3, "Isamaru", P1, 2, 2)));
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(rules(&c[0]), vec!["704.5f"]);
    assert_eq!(rules(&c[1]), vec!["704.5j"]);
}

#[test]
fn mirror_box_leaving() {
    cr!("704.5j");
    ruling!(
        "Mirror Box",
        "perhaps because Mirror Box leaves the battlefield"
    );
    let mut s = game(2);
    s.objects.push(legend_rule_doesnt_apply(
        permanent(1, "Mirror Box", P1, &[CardType::Artifact]),
        Filter {
            controller: Rel::You,
            ..Filter::default()
        },
    ));
    s.objects.push(legendary(creature(2, "Isamaru", P1, 2, 2)));
    s.objects.push(legendary(creature(3, "Isamaru", P1, 2, 2)));
    assert!(checks(&run(&mut s)).is_empty());
    s.objects[0].zone = Zone::Graveyard;
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5j"]);
}

#[test]
fn cadric_tokens_are_exempt() {
    cr!("704.5j");
    ruling!(
        "Cadric, Soul Kindler",
        "a token legendary permanent and a single nontoken legendary permanent with the same name"
    );
    ruling!(
        "Cadric, Soul Kindler",
        "the legend rule applies to only the nontoken permanents"
    );
    // Cadric — "The 'legend rule' doesn't apply to tokens you control."
    let cadric = || {
        legend_rule_doesnt_apply(
            legendary(creature(1, "Cadric, Soul Kindler", P1, 4, 3)),
            Filter {
                controller: Rel::You,
                token: Some(true),
                ..Filter::default()
            },
        )
    };
    let tok = |id: ObjId| {
        let mut t = legendary(creature(id, "Isamaru", P1, 2, 2));
        t.token = true;
        t
    };
    let mut s = game(2);
    s.objects.push(cadric());
    s.objects.push(tok(2));
    s.objects.push(legendary(creature(3, "Isamaru", P1, 2, 2)));
    assert!(checks(&run(&mut s)).is_empty());
    let mut s = game(2);
    s.objects.push(cadric());
    s.objects.push(tok(2));
    s.objects.push(legendary(creature(3, "Isamaru", P1, 2, 2)));
    s.objects.push(legendary(creature(4, "Isamaru", P1, 2, 2)));
    let r = run(&mut s);
    assert_eq!(
        r.decisions[0].decision,
        Decision::LegendRule {
            player: P1,
            name: "Isamaru".into(),
            options: vec![3, 4]
        }
    );
    assert_eq!(
        zones_of(&s, "Isamaru")
            .iter()
            .filter(|z| **z == Zone::Battlefield)
            .count(),
        2
    );
}

#[test]
fn spider_verse_spiders_are_exempt() {
    cr!("704.5j");
    ruling!(
        "Spider-Verse",
        "a legendary Spider permanent and a single legendary non-Spider permanent"
    );
    ruling!(
        "Spider-Verse",
        "the legend rule applies to only the non-Spider permanents"
    );
    // Spider-Verse — "The 'legend rule' doesn't apply to Spiders you control." (Cadric's
    // ruling with a subtype instead of tokens.)
    let verse = || {
        legend_rule_doesnt_apply(
            permanent(1, "Spider-Verse", P1, &[CardType::Enchantment]),
            Filter {
                subtypes: vec!["Spider".into()],
                controller: Rel::You,
                ..Filter::default()
            },
        )
    };
    let spider = |id: ObjId| {
        let mut c = legendary(creature(id, "Peter Parker", P1, 1, 1));
        c.subtypes.extend(["Human".into(), "Spider".into()]);
        c
    };
    let human = |id: ObjId| {
        let mut c = legendary(creature(id, "Peter Parker", P1, 1, 1));
        c.subtypes.push("Human".into());
        c
    };
    let mut s = game(2);
    s.objects.extend([verse(), spider(2), human(3)]);
    assert!(checks(&run(&mut s)).is_empty());
    let mut s = game(2);
    s.objects.extend([verse(), spider(2), human(3), human(4)]);
    let r = run(&mut s);
    assert_eq!(
        r.decisions[0].decision,
        Decision::LegendRule {
            player: P1,
            name: "Peter Parker".into(),
            options: vec![3, 4]
        }
    );
    let kept: Vec<ObjId> = s
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.name == "Peter Parker")
        .map(|o| o.id)
        .collect();
    assert_eq!(kept, vec![2, 3]);
}

fn anthem(id: ObjId, name: &str, c: PlayerId, pt: i64, affects: Filter) -> Object {
    legendary(statics(
        permanent(id, name, c, &[CardType::Enchantment]),
        vec![StaticEffect::ModifyPt {
            power: pt,
            toughness: pt,
            affects,
        }],
    ))
}

#[test]
fn night_of_souls_betrayal_second_copy() {
    cr!("704.3", "704.5j", "704.5f");
    ruling!(
        "Night of Souls' Betrayal",
        "at the same time that any creatures getting -2/-2"
    );
    // "All creatures get -1/-1."
    let mut s = game(2);
    s.objects
        .push(anthem(1, "Night of Souls' Betrayal", P1, -1, creatures()));
    s.objects
        .push(anthem(2, "Night of Souls' Betrayal", P1, -1, creatures()));
    s.objects.push(creature(3, "Bear", P2, 2, 2));
    s.objects.push(creature(4, "Giant", P2, 3, 3));
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(c.len(), 1);
    let mut gone = moved(&c[0]);
    gone.sort();
    assert_eq!(gone, vec!["Bear", "Night of Souls' Betrayal"]);
    assert_eq!(zone(&s, "Giant"), Zone::Battlefield);
}

#[test]
fn crovax_second_copy() {
    cr!("704.5j", "704.5f");
    ruling!(
        "Crovax, Ascendant Hero",
        "If a second Crovax, Ascendant Hero comes under your control"
    );
    // "Other white creatures get +1/+1. Nonwhite creatures get -1/-1."
    let crovax = |id: ObjId| {
        let mut c = legendary(creature(id, "Crovax, Ascendant Hero", P1, 4, 4));
        c.colors.push(Color::White);
        statics(
            c,
            vec![StaticEffect::ModifyPt {
                power: -1,
                toughness: -1,
                affects: Filter {
                    types: vec![CardType::Creature],
                    not_colors: vec![Color::White],
                    ..Filter::default()
                },
            }],
        )
    };
    let mut s = game(2);
    s.objects.push(crovax(1));
    s.objects.push(crovax(2));
    let mut bear = creature(3, "Green Bear", P2, 2, 2);
    bear.colors.push(Color::Green);
    s.objects.push(bear);
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(c.len(), 1);
    assert_eq!(rules(&c[0]).len(), 2);
}

#[test]
fn elesh_norn_second_copy() {
    cr!("704.5j", "704.5f");
    ruling!("Elesh Norn, Grand Cenobite", "creatures getting -4/-4");
    // "Other creatures you control get +2/+2. Creatures your opponents control get -2/-2."
    let norn = |id: ObjId| {
        statics(
            legendary(creature(id, "Elesh Norn, Grand Cenobite", P1, 4, 7)),
            vec![
                StaticEffect::ModifyPt {
                    power: 2,
                    toughness: 2,
                    affects: Filter {
                        types: vec![CardType::Creature],
                        controller: Rel::You,
                        this: Some(false),
                        ..Filter::default()
                    },
                },
                StaticEffect::ModifyPt {
                    power: -2,
                    toughness: -2,
                    affects: Filter {
                        types: vec![CardType::Creature],
                        controller: Rel::Opponent,
                        ..Filter::default()
                    },
                },
            ],
        )
    };
    let mut s = game(2);
    s.objects.push(norn(1));
    s.objects.push(norn(2));
    s.objects.push(creature(3, "Big Bear", P2, 4, 4));
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(c.len(), 1);
    assert!(moved(&c[0]).contains(&"Big Bear".to_string()));
}

#[test]
fn kaervek_second_copy() {
    cr!("704.5j", "704.5f", "704.5g");
    ruling!(
        "Kaervek, the Spiteful",
        "those creatures die at the same time that the"
    );
    // "Other creatures get -1/-1."
    let k = |id: ObjId| {
        statics(
            legendary(creature(id, "Kaervek, the Spiteful", P1, 3, 2)),
            vec![StaticEffect::ModifyPt {
                power: -1,
                toughness: -1,
                affects: Filter {
                    types: vec![CardType::Creature],
                    this: Some(false),
                    ..Filter::default()
                },
            }],
        )
    };
    let mut s = game(2);
    s.objects.push(k(1));
    s.objects.push(k(2));
    let mut hurt = creature(3, "Hurt Giant", P2, 3, 4);
    hurt.damage = 2; // toughness 2 under two Kaerveks: lethal damage
    s.objects.push(hurt);
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(c.len(), 1);
    let mut gone = moved(&c[0]);
    gone.sort();
    assert_eq!(gone, vec!["Hurt Giant", "Kaervek, the Spiteful"]);
}

#[test]
fn in_bolass_clutches_two_legend_rule_choices_at_once() {
    cr!("704.5j", "704.5m");
    ruling!(
        "In Bolas's Clutches",
        "applies to the enchanted permanents and to In Bolas"
    );
    // "Enchant permanent / You control enchanted permanent. / Enchanted permanent is
    // legendary." Two copies on two of P2's Bear Cubs.
    let mut s = game(2);
    for (id, aura_id) in [(1, 3), (2, 4)] {
        let mut cub = legendary(creature(id, "Bear Cub", P2, 2, 2));
        cub.controller = P1;
        s.objects.push(cub);
        let mut clutches = legendary(aura(
            aura_id,
            "In Bolas's Clutches",
            P1,
            Enchant::Permanent(filter()),
            Attachment::Object(id),
        ));
        clutches.card_types = vec![CardType::Enchantment];
        s.objects.push(clutches);
    }
    // Keep Bear Cub 2 and the Clutches on it (4).
    let r = settle_with(
        &mut s,
        vec![Answer::Object { id: 2 }, Answer::Object { id: 4 }],
    );
    assert_eq!(r.decisions.len(), 2);
    let c = checks(&r);
    assert_eq!(c.len(), 1, "both choices in one check, nothing left over");
    assert_eq!(rules(&c[0]), vec!["704.5j", "704.5j"]);
    let kept: Vec<ObjId> = s
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield)
        .map(|o| o.id)
        .collect();
    assert_eq!(kept, vec![2, 4]);
    // Keeping the Clutches that enchants the other Bear Cub: it is then attached to nothing
    // and goes in the next check (704.5m).
    let mut s = game(2);
    for (id, aura_id) in [(1, 3), (2, 4)] {
        let mut cub = legendary(creature(id, "Bear Cub", P2, 2, 2));
        cub.controller = P1;
        s.objects.push(cub);
        s.objects.push(legendary(aura(
            aura_id,
            "In Bolas's Clutches",
            P1,
            Enchant::Permanent(filter()),
            Attachment::Object(id),
        )));
    }
    let r = settle_with(
        &mut s,
        vec![Answer::Object { id: 2 }, Answer::Object { id: 3 }],
    );
    let c = checks(&r);
    // The kept Clutches became unattached when its Bear Cub left (701.3d), in that check.
    assert_eq!(rules(&c[0]), vec!["704.5j", "704.5j", "701.3d"]);
    assert_eq!(rules(&c[1]), vec!["704.5m"]);
    assert_eq!(
        zones_of(&s, "In Bolas's Clutches"),
        vec![Zone::Graveyard; 2]
    );
}

#[test]
fn in_bolass_clutches_only_one_legendary() {
    cr!("704.5j");
    ruling!("In Bolas's Clutches", "but only one is legendary");
    let mut s = game(2);
    let mut cub = legendary(creature(1, "Bear Cub", P2, 2, 2));
    cub.controller = P1;
    s.objects.push(cub);
    s.objects.push(legendary(aura(
        2,
        "In Bolas's Clutches",
        P1,
        Enchant::Permanent(filter()),
        Attachment::Object(1),
    )));
    s.objects.push(creature(3, "Bear Cub", P1, 2, 2));
    assert!(checks(&run(&mut s)).is_empty());
}

#[test]
fn inalla_triggered_abilities_go_on_the_stack_after_the_legend_rule() {
    cr!("704.5j", "117.5", "603.3");
    ruling!(
        "Inalla, Archmage Ritualist",
        "Those abilities will be put on the stack after the"
    );
    legend_copy_etb_case("Inalla, Archmage Ritualist");
}

#[test]
fn primevals_glorious_rebirth_triggers_after_the_legend_rule() {
    cr!("704.5j", "117.5", "603.3");
    ruling!(
        "Primevals' Glorious Rebirth",
        "those abilities will be put onto the stack after applying the"
    );
    legend_copy_etb_case("Primevals' Glorious Rebirth");
}

#[test]
fn dual_nature_legend_rule_before_any_player_can_act() {
    cr!("704.5j", "117.5");
    ruling!("Dual Nature", "before any player can take any actions");
    legend_copy_etb_case("Dual Nature");
}

/// A card put two legendary permanents with the same name onto the battlefield; one has an
/// enters ability that triggered. The legend rule is applied first; then the ability goes
/// on the stack (even though its source may be gone), and only then does a player get
/// priority.
fn legend_copy_etb_case(card: &str) {
    let mut s = game(2);
    let mut c = permanent(9, card, P1, &[CardType::Enchantment]);
    if card == "Primevals' Glorious Rebirth" {
        c.zone = Zone::Graveyard;
        c.card_types = vec![CardType::Sorcery];
    }
    s.objects.push(c);
    s.objects
        .push(legendary(creature(1, "Wizard Lord", P1, 2, 2)));
    let mut tok = legendary(creature(2, "Wizard Lord", P1, 2, 2));
    tok.token = true;
    s.objects.push(tok);
    s.pending_triggers.push(PendingTrigger {
        source: 2,
        controller: P1,
        label: "Wizard Lord enters".into(),
        ..PendingTrigger::default()
    });
    let r = settle_with(&mut s, vec![Answer::Object { id: 1 }]);
    let kinds: Vec<&str> = r
        .log
        .iter()
        .map(|e| match e {
            LogEntry::Check { .. } => "check",
            LogEntry::PutOnStack { .. } => "put",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds, vec!["check", "check", "put"]); // legend rule, token ceases, stack
    assert_eq!(stack_labels(&s), vec!["Wizard Lord enters"]);
    assert_eq!(r.priority, Some(P1));
}

// ---------------------------------------------------------------------------------------
// Sagas, Roles, battles, Auras, Equipment, world rule

#[test]
fn the_eldest_reborn_sacrificed_after_its_chapter_ability_left_the_stack() {
    cr!("704.5s", "714.2b", "714.4");
    ruling!(
        "The Eldest Reborn",
        "sacrifices it as soon as its chapter ability has left the stack"
    );
    let mut s = game(2);
    let mut saga = with_counters(
        permanent(1, "The Eldest Reborn", P1, &[CardType::Enchantment]),
        "lore",
        3,
    );
    saga.subtypes.push("Saga".into());
    for n in 1..=3 {
        saga = trigger(
            saga,
            &format!("chapter {n}"),
            TriggerEvent::Chapter { chapter: n },
        );
    }
    s.objects.push(saga);
    s.events.push(Event::LoreCountersAdded {
        object: 1,
        before: 2,
        after: 3,
    });
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["chapter 3"]);
    assert_eq!(
        s.stack[0].ability_kind,
        AbilityKind::Chapter {
            chapter: 3,
            final_chapter: true
        }
    );
    assert_eq!(zone(&s, "The Eldest Reborn"), Zone::Battlefield);
    s.stack.clear(); // it resolved
    run(&mut s);
    assert_eq!(zone(&s, "The Eldest Reborn"), Zone::Graveyard);
}

fn role(id: ObjId, name: &str, c: PlayerId, on: ObjId, ts: u64) -> Object {
    let mut r = aura(
        id,
        name,
        c,
        Enchant::Permanent(creatures()),
        Attachment::Object(on),
    );
    r.subtypes.push("Role".into());
    r.token = true;
    r.timestamp = ts;
    r
}

#[test]
fn witchs_mark_roles() {
    cr!("704.5z", "303.7a");
    ruling!("Witch's Mark", "that player chooses which one to keep");
    ruling!(
        "Witch's Mark",
        "if each one is controlled by a different player"
    );
    ruling!(
        "Witch's Mark",
        "except the one with the most recent timestamp"
    );
    let mut s = game(2);
    let mut wm = permanent(9, "Witch's Mark", P1, &[CardType::Sorcery]);
    wm.zone = Zone::Graveyard;
    s.objects.push(wm);
    s.objects.push(creature(1, "Knight", P1, 2, 2));
    s.objects.push(role(2, "Wicked Role", P1, 1, 7));
    s.objects.push(role(3, "Monster Role", P1, 1, 7));
    s.objects.push(role(4, "Young Hero Role", P1, 1, 3));
    s.objects.push(role(5, "Cursed Role", P2, 1, 1));
    let r = settle_with(&mut s, vec![Answer::Object { id: 3 }]);
    assert_eq!(
        r.decisions[0].decision,
        Decision::RoleToKeep {
            player: P1,
            attached_to: 1,
            options: vec![2, 3]
        }
    );
    assert!(exists(&s, "Monster Role") && exists(&s, "Cursed Role"));
    assert!(!exists(&s, "Wicked Role") && !exists(&s, "Young Hero Role"));
}

/// Invasion of Azgol — a Siege ("As a Siege enters, choose an opponent to protect it.").
fn invasion(id: ObjId, c: PlayerId, protector: Option<PlayerId>, defense: u32) -> Object {
    let mut b = with_counters(
        permanent(id, "Invasion of Azgol", c, &[CardType::Battle]),
        "defense",
        defense,
    );
    b.subtypes.push("Siege".into());
    b.protector = protector;
    b
}

#[test]
fn invasion_protector_leaves_the_game() {
    cr!("704.5x", "800.4a", "310.11");
    ruling!(
        "Invasion of Azgol // Ashen Reaper",
        "if the protector of a battle leaves the game and that battle is not currently being attacked"
    );
    for attacked in [false, true] {
        let mut s = game(3);
        let mut b = invasion(1, P1, Some(P2), 5);
        b.combat.attacked = attacked;
        s.objects.push(b);
        s.players[1].life = 0;
        let r = settle_with(&mut s, vec![Answer::Player { id: P3 }]);
        if attacked {
            assert!(r.decisions.is_empty());
            assert_eq!(named(&s, "Invasion of Azgol").protector, Some(P2));
        } else {
            assert_eq!(named(&s, "Invasion of Azgol").protector, Some(P3));
        }
    }
}

#[test]
fn invasion_protector_gains_control() {
    cr!("704.5y", "310.12a");
    ruling!(
        "Invasion of Azgol // Ashen Reaper",
        "protector ever gains control of it"
    );
    let mut s = game(3);
    let mut b = invasion(1, P1, Some(P2), 5);
    b.controller = P2;
    s.objects.push(b);
    let r = run(&mut s);
    assert_eq!(
        r.decisions[0].decision,
        Decision::Protector {
            player: P2,
            battle: 1,
            options: vec![P1, P3]
        }
    );
    assert_eq!(named(&s, "Invasion of Azgol").protector, Some(P1));
}

#[test]
fn invasion_no_defense_counters_and_its_triggered_ability() {
    cr!("704.5v");
    ruling!(
        "Invasion of Azgol // Ashen Reaper",
        "has no defense counters, and it"
    );
    let mut s = game(2);
    s.objects.push(invasion(1, P1, Some(P2), 0));
    s.pending_triggers.push(PendingTrigger {
        source: 1,
        controller: P1,
        label: "exile it, then cast it transformed".into(),
        ..PendingTrigger::default()
    });
    run(&mut s);
    assert_eq!(zone(&s, "Invasion of Azgol"), Zone::Battlefield);
    s.stack.clear();
    run(&mut s);
    assert_eq!(zone(&s, "Invasion of Azgol"), Zone::Graveyard);
}

/// A Curse: "Enchant player".
fn curse(id: ObjId, c: PlayerId, on: PlayerId) -> Object {
    let mut o = aura(
        id,
        "Curse of Opulence",
        c,
        Enchant::Player(Rel::Any),
        Attachment::Player(on),
    );
    o.subtypes.push("Curse".into());
    o.colors.push(Color::Red);
    o
}

#[test]
fn teferis_protection_auras_and_curses() {
    cr!("704.5m", "702.16c", "702.16j");
    ruling!(
        "Teferi's Protection",
        "The same is true with Auras attached to players"
    );
    ruling!(
        "Teferi's Protection",
        "Auras can't be attached to that player"
    );
    let mut s = game(2);
    let mut tp = permanent(9, "Teferi's Protection", P2, &[CardType::Instant]);
    tp.zone = Zone::Exile;
    s.objects.push(tp);
    s.players[1].protections.push(Protection::Everything);
    s.objects.push(curse(1, P1, P2));
    // An Aura that phased in unattached.
    let mut unattached = aura(
        2,
        "Pacifism",
        P1,
        Enchant::Permanent(creatures()),
        Attachment::Object(5),
    );
    unattached.attached_to = None;
    s.objects.push(unattached);
    // "The same is true with Auras attached to players": a Curse that phased in unattached.
    let mut unattached_curse = curse(3, P2, P1);
    unattached_curse.name = "Curse of the Pierced Heart".into();
    unattached_curse.attached_to = None;
    s.objects.push(unattached_curse);
    // A Curse on a player without protection stays.
    let mut kept = curse(4, P2, P1);
    kept.name = "Curse of Shallow Graves".into();
    s.objects.push(kept);
    run(&mut s);
    assert_eq!(zone(&s, "Curse of Opulence"), Zone::Graveyard);
    assert_eq!(zone(&s, "Pacifism"), Zone::Graveyard);
    assert_eq!(zone(&s, "Curse of the Pierced Heart"), Zone::Graveyard);
    assert_eq!(zone(&s, "Curse of Shallow Graves"), Zone::Battlefield);
}

/// Psychic Possession — "Enchant opponent".
fn psychic_possession(id: ObjId, owner: PlayerId, on: Attachment) -> Object {
    aura(
        id,
        "Psychic Possession",
        owner,
        Enchant::Player(Rel::Opponent),
        on,
    )
}

#[test]
fn psychic_possession_enchant_opponent() {
    cr!("704.5m", "303.4c", "800.4a");
    ruling!(
        "Psychic Possession",
        "controller ever happens to be the player it's enchanting"
    );
    ruling!(
        "Psychic Possession",
        "if the enchanted opponent leaves the game, Psychic Possession will be put into its owner's graveyard"
    );
    ruling!(
        "Psychic Possession",
        "If Psychic Possession's owner leaves the game, Psychic Possession immediately leaves the game"
    );
    ruling!("Psychic Possession", "can't be attached to a permanent");
    // On an opponent: stays. Its controller becomes the enchanted player: graveyard.
    let mut s = game(3);
    s.objects
        .push(psychic_possession(1, P1, Attachment::Player(P2)));
    let mut taken = psychic_possession(2, P1, Attachment::Player(P2));
    taken.name = "Taken Possession".into();
    taken.controller = P2;
    s.objects.push(taken);
    s.objects.push(creature(3, "Bear", P2, 2, 2));
    let mut on_permanent = psychic_possession(4, P1, Attachment::Object(3));
    on_permanent.name = "Possession On A Bear".into();
    s.objects.push(on_permanent);
    let r = run(&mut s);
    assert_eq!(zone(&s, "Psychic Possession"), Zone::Battlefield);
    assert_eq!(zone(&s, "Taken Possession"), Zone::Graveyard);
    assert_eq!(zone(&s, "Possession On A Bear"), Zone::Graveyard);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5m", "704.5m"]);
    // The enchanted opponent leaves: graveyard in the next check (a state-based action).
    let mut s = game(3);
    s.objects
        .push(psychic_possession(1, P1, Attachment::Player(P2)));
    s.players[1].life = 0;
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[1]), vec!["704.5m"]);
    assert_eq!(zone(&s, "Psychic Possession"), Zone::Graveyard);
    // Its owner leaves: it leaves the game at once, not by a state-based action.
    let mut s = game(3);
    s.objects
        .push(psychic_possession(1, P1, Attachment::Player(P2)));
    s.players[0].life = 0;
    let r = run(&mut s);
    assert!(!exists(&s, "Psychic Possession"));
    assert!(checks(&r)[0]
        .iter()
        .any(|p| matches!(&p.event, Event::LeftGameWithOwner { object: 1, .. })));
    assert_eq!(checks(&r).len(), 1);
}

#[test]
fn dying_wish_enchant_creature_you_control() {
    cr!("704.5m", "303.4c");
    ruling!(
        "Dying Wish",
        "If another player gains control of either Dying Wish or the enchanted creature"
    );
    // Dying Wish — "Enchant creature you control".
    let you_control = Enchant::Permanent(Filter {
        types: vec![CardType::Creature],
        controller: Rel::You,
        ..Filter::default()
    });
    // (Aura controller, creature controller) -> stays?
    for (aura_c, creature_c, stays) in [
        (P1, P1, true),
        (P1, P2, false),
        (P2, P1, false),
        (P2, P2, true),
    ] {
        let mut s = game(2);
        let mut bear = creature(1, "Bear", P1, 2, 2);
        bear.controller = creature_c;
        s.objects.push(bear);
        let mut wish = aura(
            2,
            "Dying Wish",
            P1,
            you_control.clone(),
            Attachment::Object(1),
        );
        wish.controller = aura_c;
        s.objects.push(wish);
        run(&mut s);
        let z = zone(&s, "Dying Wish");
        assert_eq!(z == Zone::Battlefield, stays, "{aura_c} {creature_c}");
    }
}

#[test]
fn lynde_curse_on_a_player_who_left() {
    cr!("704.5m", "303.4c", "800.4a", "603.10a");
    ruling!(
        "Lynde, Cheerful Tormentor",
        "if a player enchanted by one of your Curses leaves the game"
    );
    // Lynde — "Whenever a Curse is put into your graveyard from the battlefield, return it to
    // the battlefield attached to you at the beginning of the next end step."
    let mut s = game(3);
    s.objects.push(trigger(
        legendary(creature(1, "Lynde, Cheerful Tormentor", P1, 2, 4)),
        "Lynde",
        TriggerEvent::PutIntoGraveyardFromBattlefield {
            filter: Filter {
                subtypes: vec!["Curse".into()],
                owner: Rel::You,
                ..Filter::default()
            },
        },
    ));
    s.objects.push(curse(2, P1, P3));
    s.players[2].life = 0;
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(rules(&c[1]), vec!["704.5m"]);
    assert_eq!(zone(&s, "Curse of Opulence"), Zone::Graveyard);
    assert_eq!(stack_labels(&s), vec!["Lynde"]);
}

#[test]
fn grafted_wargear_unattached_after_the_creature_left() {
    cr!("704.5n", "603.10c");
    ruling!(
        "Grafted Wargear",
        "if the equipped creature leaves the battlefield"
    );
    // "Whenever this Equipment becomes unattached from a permanent, sacrifice that
    // permanent."
    let mut s = game(2);
    s.objects.push(creature(1, "Bear", P1, 2, 2));
    s.objects.push(trigger(
        equipment(2, "Grafted Wargear", P1, Some(Attachment::Object(1))),
        "Grafted Wargear",
        TriggerEvent::BecomesUnattached,
    ));
    let e = left_battlefield(&mut s, "Bear", Zone::Graveyard, false);
    s.events.push(e);
    run(&mut s);
    assert_eq!(named(&s, "Grafted Wargear").attached_to, None);
    assert_eq!(stack_labels(&s), vec!["Grafted Wargear"]);
    assert_eq!(s.stack.len(), 1);
    // "if Grafted Wargear leaves the battlefield": destroyed while attached, it becomes
    // unattached and its ability triggers, looking back to the Bear it equipped.
    let mut s = game(2);
    s.objects.push(creature(1, "Bear", P1, 2, 2));
    s.objects.push(trigger(
        equipment(2, "Grafted Wargear", P1, Some(Attachment::Object(1))),
        "Grafted Wargear",
        TriggerEvent::BecomesUnattached,
    ));
    let e = left_battlefield(&mut s, "Grafted Wargear", Zone::Graveyard, false);
    s.events.push(e);
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Grafted Wargear"]);
    assert_eq!(triggered(&r)[0].about_object, Some(1));
    // "if the equipped creature ceases to be a creature": 704.5n unattaches it.
    let mut s = game(2);
    s.objects
        .push(permanent(1, "Former Creature", P1, &[CardType::Artifact]));
    s.objects.push(trigger(
        equipment(2, "Grafted Wargear", P1, Some(Attachment::Object(1))),
        "Grafted Wargear",
        TriggerEvent::BecomesUnattached,
    ));
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5n"]);
    assert_eq!(stack_labels(&s), vec!["Grafted Wargear"]);
    // An Equipment staying attached: nothing.
    let mut s = game(2);
    s.objects.push(creature(1, "Bear", P1, 2, 2));
    s.objects.push(trigger(
        equipment(2, "Grafted Wargear", P1, Some(Attachment::Object(1))),
        "Grafted Wargear",
        TriggerEvent::BecomesUnattached,
    ));
    let r = run(&mut s);
    assert!(checks(&r).is_empty() && s.stack.is_empty());
}

#[test]
fn mystic_decree_two_world_permanents_entering_together() {
    cr!("704.5k");
    ruling!(
        "Mystic Decree",
        "If two world permanents enter at the same time"
    );
    let mut s = game(2);
    for id in [1, 2] {
        let mut w = permanent(id, "Mystic Decree", id, &[CardType::Enchantment]);
        w.supertypes.push(Supertype::World);
        w.world_since = 10;
        s.objects.push(w);
    }
    run(&mut s);
    assert_eq!(zones_of(&s, "Mystic Decree"), vec![Zone::Graveyard; 2]);
}

#[test]
fn space_beleren_sector_order() {
    cr!("704.5u", "702.158c");
    ruling!("Space Beleren", "in turn order assign their creatures");
    let mut s = game(3);
    s.active_player = P3;
    let mut sb = planeswalker(1, "Space Beleren", P1, 3);
    sb.space_sculptor = true;
    s.objects.push(sb);
    for (id, p) in [(2, P1), (3, P2), (4, P3)] {
        s.objects.push(creature(id, &format!("C{id}"), p, 1, 1));
    }
    let r = run(&mut s);
    let order: Vec<PlayerId> = r.decisions.iter().map(|d| d.decision.player()).collect();
    assert_eq!(order, vec![P3, P2, P1]);
}

#[test]
fn glimpse_of_tomorrow_triggers_in_apnap_order() {
    cr!("603.3b", "101.4");
    ruling!(
        "Glimpse of Tomorrow",
        "then each other player in turn order does the same"
    );
    let mut s = game(3);
    s.active_player = P3;
    let mut g = permanent(9, "Glimpse of Tomorrow", P3, &[CardType::Sorcery]);
    g.zone = Zone::Graveyard;
    s.objects.push(g);
    for (src, p) in [(1, P1), (2, P2), (3, P3)] {
        s.pending_triggers.push(PendingTrigger {
            source: src,
            controller: p,
            label: format!("P{p} enters"),
            ..PendingTrigger::default()
        });
    }
    run(&mut s);
    assert_eq!(
        stack_labels(&s),
        vec!["P3 enters", "P1 enters", "P2 enters"]
    );
}

#[test]
fn lichs_mastery_second_copy_triggers_while_you_still_cant_lose() {
    // Lich's Mastery — "You can't lose the game. ... When Lich's Mastery leaves the
    // battlefield, you lose the game." (Oracle text; no ruling on this.)
    cr!("704.5j", "603.6c", "603.10a", "704.5a");
    let mastery = |id: ObjId| {
        trigger(
            legendary(statics(
                permanent(id, "Lich's Mastery", P1, &[CardType::Enchantment]),
                vec![StaticEffect::CantLose],
            )),
            "you lose the game",
            TriggerEvent::LeavesBattlefield { filter: this() },
        )
    };
    let mut s = game(2);
    s.players[0].life = -5;
    s.objects.push(mastery(1));
    s.objects.push(mastery(2));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    assert_eq!(stack_labels(&s), vec!["you lose the game"]);
    assert_eq!(s.stack[0].source, 2);
}
