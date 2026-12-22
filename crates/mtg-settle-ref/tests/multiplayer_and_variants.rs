//! CR 104 (end of the game), 800.4 (leaving a multiplayer game) and the variant
//! state-based actions of 704.6.
mod common;
use common::*;
use mtg_data::{cr, cr_example};

fn mind_control(id: ObjId, controller: PlayerId, on: ObjId) -> Object {
    aura(
        id,
        "Mind Control",
        controller,
        Enchant::Permanent(creatures()),
        Attachment::Object(on),
    )
}

#[test]
fn r800_4a_example_mind_control_controller_leaves() {
    cr_example!("800.4a", "Assault Griffin reverts to Bianca");
    // Alex = P1, Bianca = P2, a third player keeps the game going.
    let mut s = game(3);
    let mut griffin = creature(1, "Assault Griffin", P2, 3, 2);
    griffin.controller = P1;
    s.objects.push(griffin);
    s.objects.push(mind_control(2, P1, 1));
    s.players[0].life = 0;
    let r = run(&mut s);
    assert!(player(&s, P1).left_game);
    assert!(!exists(&s, "Mind Control"));
    let g = named(&s, "Assault Griffin");
    assert_eq!((g.zone, g.controller), (Zone::Battlefield, P2));
    assert!(checks(&r)[0]
        .iter()
        .any(|p| matches!(p.event, Event::ControlReverted { from: 1, to: 2, .. })));
}

#[test]
fn r800_4a_example_mind_control_owner_of_creature_leaves() {
    cr_example!("800.4a", "Mind Control is put into Alex");
    let mut s = game(3);
    let mut griffin = creature(1, "Assault Griffin", P2, 3, 2);
    griffin.controller = P1;
    s.objects.push(griffin);
    s.objects.push(mind_control(2, P1, 1));
    s.players[1].life = 0;
    let r = run(&mut s);
    assert!(!exists(&s, "Assault Griffin"));
    assert_eq!(zone(&s, "Mind Control"), Zone::Graveyard);
    // Leaving happened right after the first check; the Aura went in the next one.
    assert_eq!(rules(&checks(&r)[1]), vec!["704.5m"]);
}

#[test]
fn r800_4a_example_act_of_treason_ends() {
    cr_example!("800.4a", "Runeclaw Bears reverts to Bianca");
    let mut s = game(3);
    let mut bears = creature(1, "Runeclaw Bears", P2, 2, 2);
    bears.controller = P1;
    s.objects.push(bears);
    s.players[0].drew_from_empty_library = true;
    run(&mut s);
    assert_eq!(named(&s, "Runeclaw Bears").controller, P2);
}

#[test]
fn r800_4a_example_bribery() {
    cr_example!(
        "800.4a",
        "If, instead, Alex leaves the game, Serra Angel is exiled"
    );
    for (leaver, expect) in [(P2, None), (P1, Some(Zone::Exile))] {
        let mut s = game(3);
        let mut angel = creature(1, "Serra Angel", P2, 4, 4);
        angel.controller = P1;
        angel.default_controller = Some(P1); // put onto the battlefield under Alex's control
        s.objects.push(angel);
        s.players[(leaver - 1) as usize].life = 0;
        run(&mut s);
        assert_eq!(
            s.objects
                .iter()
                .find(|o| o.name == "Serra Angel")
                .map(|o| o.zone),
            expect
        );
    }
}

#[test]
fn r800_4a_example_genesis_chamber_tokens() {
    cr_example!(
        "800.4a",
        "all such Myr tokens that entered the battlefield under Alex"
    );
    let mut s = game(3);
    s.objects
        .push(permanent(1, "Genesis Chamber", P1, &[CardType::Artifact]));
    let mut mine = creature(2, "Alex Myr", P1, 1, 1);
    mine.token = true;
    let mut theirs = creature(3, "Bianca Myr", P2, 1, 1);
    theirs.token = true;
    s.objects.extend([mine, theirs]);
    s.players[0].poison = 10;
    run(&mut s);
    assert!(!exists(&s, "Alex Myr") && !exists(&s, "Genesis Chamber"));
    assert_eq!(zone(&s, "Bianca Myr"), Zone::Battlefield);
}

#[test]
fn r800_4a_stack_objects_of_a_player_who_left() {
    cr!("800.4a");
    let mut s = game(3);
    // P1's spell (P2's card, cast by P1), P1's own spell and P1's ability; P3's ability
    // stays.
    let mut card = permanent(1, "Borrowed Spell", P2, &[CardType::Sorcery]);
    card.controller = P1;
    card.default_controller = Some(P1); // P1 cast it: no control-changing effect
    card.zone = Zone::Stack;
    s.objects.push(card);
    let mut own = permanent(2, "Own Spell", P1, &[CardType::Instant]);
    own.zone = Zone::Stack;
    s.objects.push(own);
    s.stack = vec![
        StackItem {
            kind: StackKind::Spell,
            source: 2,
            controller: P1,
            label: "own spell".into(),
            ..StackItem::default()
        },
        StackItem {
            kind: StackKind::Spell,
            source: 1,
            controller: P1,
            label: "spell".into(),
            ..StackItem::default()
        },
        StackItem {
            kind: StackKind::ActivatedAbility,
            source: 5,
            controller: P1,
            label: "p1 ability".into(),
            ..StackItem::default()
        },
        StackItem {
            kind: StackKind::TriggeredAbility,
            source: 6,
            controller: P3,
            label: "p3 ability".into(),
            ..StackItem::default()
        },
    ];
    s.players[0].life = 0;
    s.priority_player = Some(P1);
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["p3 ability"]);
    assert_eq!(zone(&s, "Borrowed Spell"), Zone::Exile);
    // The card P1 owns left the game, and the spell with it.
    assert!(!exists(&s, "Own Spell"));
    // Priority passes to the next player in turn order (800.4a).
    assert_eq!(r.priority, Some(P2));
}

#[test]
fn r104_4a_all_remaining_players_lose_simultaneously_draw() {
    cr!("104.4a", "704.3");
    let mut s = game(3);
    for p in &mut s.players {
        p.life = 0;
    }
    let r = run(&mut s);
    assert_eq!(
        r.game_over,
        Some(GameOutcome {
            winners: vec![],
            draw: true
        })
    );
}

#[test]
fn r104_2a_last_player_standing_wins_even_if_they_cant_win() {
    cr!("104.2a");
    let mut s = game(3);
    s.players[1].life = 0;
    s.players[2].poison = 12;
    // P2's Platinum Angel-like "your opponents can't win" doesn't stop 104.2a.
    s.objects.push(statics(
        creature(1, "Angel", P2, 4, 4),
        vec![StaticEffect::OpponentsCantWin],
    ));
    let r = run(&mut s);
    assert_eq!(r.game_over.unwrap().winners, vec![P1]);
}

#[test]
fn r104_2c_whole_team_wins_including_a_player_who_lost_earlier() {
    cr!("104.2c", "104.3g");
    let mut s = game(4);
    for p in &mut s.players {
        p.team = Some(if p.id % 2 == 1 { 1 } else { 2 });
    }
    s.players[0].left_game = true;
    s.players[0].lost = true;
    s.players[1].life = 0;
    s.players[3].life = -2;
    let r = run(&mut s);
    assert_eq!(r.game_over.unwrap().winners, vec![P1, P3]);
}

#[test]
fn r704_6a_two_headed_giant_team_life() {
    cr!("704.6a", "810.8c", "810.8a");
    let mut s = two_headed_giant();
    s.teams[1].life = 0;
    let r = run(&mut s);
    let mut l = lost(&r);
    l.sort();
    assert_eq!(l, vec![P3, P4]);
    assert_eq!(r.game_over.unwrap().winners, vec![P1, P2]);
}

#[test]
fn r704_6b_two_headed_giant_team_poison_and_704_5c_ignored() {
    cr!("704.6b", "704.5c", "810.8d");
    let mut s = two_headed_giant();
    s.players[0].poison = 12; // individual counters don't matter in 2HG
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    s.teams[0].poison = 15;
    let r = run(&mut s);
    assert_eq!(r.game_over.unwrap().winners, vec![P3, P4]);
}

#[test]
fn r810_8a_team_loses_when_one_player_draws_from_empty_library() {
    cr!("810.8a", "704.5b");
    let mut s = two_headed_giant();
    s.players[3].drew_from_empty_library = true;
    let r = run(&mut s);
    let mut l = lost(&r);
    l.sort();
    assert_eq!(l, vec![P3, P4]);
}

#[test]
fn r704_6c_commander_damage() {
    cr!("704.6c", "903.10a");
    let mut s = game(3);
    s.variant.commander = true;
    s.players[1].commander_damage.insert("Kaalia".into(), 21);
    s.players[2].commander_damage.insert("Kaalia".into(), 12);
    s.players[2].commander_damage.insert("Edgar".into(), 12);
    let r = run(&mut s);
    assert_eq!(lost(&r), vec![P2]);
    // Not a Commander game: no such rule.
    let mut s = game(3);
    s.players[1].commander_damage.insert("Kaalia".into(), 21);
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
}

#[test]
fn r704_6d_commander_may_go_to_the_command_zone() {
    cr!("704.6d", "903.9a");
    let mut s = game(2);
    s.variant.commander = true;
    let mut c = legendary(creature(1, "Kaalia", P1, 2, 2));
    c.commander = Some("Kaalia".into());
    c.damage = 2;
    s.objects.push(c);
    let mut stays = legendary(creature(2, "Edgar", P2, 2, 2));
    stays.commander = Some("Edgar".into());
    stays.damage = 2;
    s.objects.push(stays);
    // P1 says yes, P2 says no.
    let r = settle_with(
        &mut s,
        vec![Answer::Yes { yes: true }, Answer::Yes { yes: false }],
    );
    assert_eq!(zone(&s, "Kaalia"), Zone::Command);
    assert_eq!(zone(&s, "Edgar"), Zone::Graveyard);
    assert_eq!(r.decisions.len(), 2);
    // Only once: Edgar wasn't put there since the last check.
    let r = run(&mut s);
    assert!(r.decisions.is_empty());
}

#[test]
fn r704_6e_scheme_set_aside_once_its_abilities_left_the_stack() {
    cr!("704.6e");
    let mut s = game(2);
    s.variant.archenemy = true;
    let mut scheme = permanent(1, "All in Good Time", P1, &[CardType::Scheme]);
    scheme.zone = Zone::Command;
    scheme.face_up = true;
    s.objects.push(scheme);
    let mut ongoing = permanent(2, "Ongoing Scheme", P1, &[CardType::Scheme]);
    ongoing.zone = Zone::Command;
    ongoing.face_up = true;
    ongoing.supertypes.push(Supertype::Ongoing);
    s.objects.push(ongoing);
    s.pending_triggers.push(PendingTrigger {
        source: 1,
        controller: P1,
        label: "set in motion".into(),
        from_scheme: true,
        ..PendingTrigger::default()
    });
    run(&mut s);
    assert_eq!(zone(&s, "All in Good Time"), Zone::Command);
    s.stack.clear();
    run(&mut s);
    let sc = named(&s, "All in Good Time");
    assert_eq!((sc.zone, sc.face_up), (Zone::SchemeDeck, false));
    assert_eq!(zone(&s, "Ongoing Scheme"), Zone::Command);
}

#[test]
fn r704_6f_phenomenon_planeswalks() {
    cr!("704.6f");
    let mut s = game(2);
    s.variant.planechase = true;
    s.players[1].planar_controller = true;
    let mut ph = permanent(1, "Chaotic Aether", P1, &[CardType::Phenomenon]);
    ph.zone = Zone::Command;
    ph.face_up = true;
    s.objects.push(ph);
    // Not while it is the source of a triggered ability that hasn't left the stack.
    s.pending_triggers.push(PendingTrigger {
        source: 1,
        controller: P2,
        label: "encounter".into(),
        ..PendingTrigger::default()
    });
    let r = run(&mut s);
    assert!(checks(&r).is_empty());
    assert_eq!(stack_labels(&s), vec!["encounter"]);
    assert_eq!(zone(&s, "Chaotic Aether"), Zone::Command);
    s.stack.clear();
    let r = run(&mut s);
    assert!(checks(&r)[0]
        .iter()
        .any(|p| matches!(p.event, Event::Planeswalked { player: 2, .. })));
    assert_eq!(zone(&s, "Chaotic Aether"), Zone::PlanarDeck);
}

/// Transcendence — "You don't lose the game for having 0 or less life." (the part 810.8a's
/// example quotes).
fn transcendence(id: ObjId, c: PlayerId) -> Object {
    statics(
        permanent(id, "Transcendence", c, &[CardType::Enchantment]),
        vec![StaticEffect::DontLoseForZeroLife],
    )
}

#[test]
fn r810_8a_example_transcendence_keeps_the_whole_team_in() {
    cr_example!("810.8a", "that team doesn’t lose the game");
    cr!("704.6a");
    // Both teams at 0 or less life; a player of team 1 controls Transcendence: only team 2
    // loses, and team 1 wins.
    let mut s = two_headed_giant();
    s.teams[0].life = -3;
    s.teams[1].life = 0;
    s.objects.push(transcendence(1, P2));
    let r = run(&mut s);
    let mut l = lost(&r);
    l.sort();
    assert_eq!(l, vec![P3, P4]);
    assert_eq!(r.game_over.unwrap().winners, vec![P1, P2]);
    // It doesn't stop the other ways to lose: the teammate's attempted draw loses the game
    // for the team (810.8a's second example).
    let mut s = two_headed_giant();
    s.teams[0].life = -3;
    s.players[0].drew_from_empty_library = true;
    s.objects.push(transcendence(1, P2));
    let r = run(&mut s);
    let mut l = lost(&r);
    l.sort();
    assert_eq!(l, vec![P1, P2]);
    assert_eq!(r.game_over.unwrap().winners, vec![P3, P4]);
}

#[test]
fn r810_11_larger_teams_need_more_poison_counters() {
    cr!("810.11", "704.6b");
    // Three-Headed Giant: team 1 = players 1-3, team 2 = players 4-6; 20 poison counters.
    let mut s = game(6);
    for p in &mut s.players {
        p.team = Some(if p.id <= 3 { 1 } else { 2 });
    }
    s.variant.two_headed_giant = true;
    s.teams = vec![
        TeamTotals {
            team: 1,
            life: 45,
            poison: 19,
        },
        TeamTotals {
            team: 2,
            life: 45,
            poison: 0,
        },
    ];
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    s.teams[0].poison = 20;
    let r = run(&mut s);
    let mut l = lost(&r);
    l.sort();
    assert_eq!(l, vec![P1, P2, P3]);
}

#[test]
fn r104_4d_all_remaining_teams_lose_simultaneously_draw() {
    cr!("104.4d", "704.6a", "704.6b");
    let mut s = two_headed_giant();
    s.teams[0].life = 0;
    s.teams[1].poison = 15;
    let r = run(&mut s);
    assert_eq!(
        r.game_over,
        Some(GameOutcome {
            winners: vec![],
            draw: true
        })
    );
}

#[test]
fn r800_4n_cards_in_the_ante_zone_stay() {
    cr!("800.4n", "800.4a", "108.4");
    let mut s = game(3);
    let mut ante = permanent(1, "Ante Card", P2, &[CardType::Creature]);
    ante.zone = Zone::Ante;
    s.objects.push(ante);
    s.objects.push(creature(2, "P2 Bear", P2, 2, 2));
    s.players[1].life = 0;
    let r = run(&mut s);
    assert!(player(&s, P2).left_game);
    assert!(!exists(&s, "P2 Bear"));
    let a = named(&s, "Ante Card");
    assert_eq!((a.id, a.zone), (1, Zone::Ante));
    assert!(!checks(&r)
        .iter()
        .flatten()
        .any(|p| matches!(&p.event, Event::ZoneChange { object: 1, .. })));
}

#[test]
fn r810_9a_state_trigger_reads_the_team_life_total() {
    cr!("810.9a", "603.8");
    // "When you have 5 or less life": in Two-Headed Giant, the team's life total.
    let mut s = two_headed_giant();
    s.teams[0].life = 4;
    s.objects.push(trigger(
        permanent(1, "Watcher", P2, &[CardType::Enchantment]),
        "low life",
        TriggerEvent::State {
            condition: StateCondition::LifeAtMost { life: 5 },
        },
    ));
    s.objects.push(trigger(
        permanent(2, "Other Watcher", P3, &[CardType::Enchantment]),
        "their low life",
        TriggerEvent::State {
            condition: StateCondition::LifeAtMost { life: 5 },
        },
    ));
    s.players[2].life = 3; // individual totals aren't read
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["low life"]);
}

#[test]
fn r102_3_teammates_arent_opponents() {
    cr!("102.3", "704.5f");
    // Elesh Norn, Grand Cenobite — "Creatures your opponents control get -2/-2." In a team
    // game the teammate's creature isn't affected.
    let mut s = two_headed_giant();
    s.objects.push(statics(
        legendary(creature(1, "Elesh Norn, Grand Cenobite", P1, 4, 7)),
        vec![StaticEffect::ModifyPt {
            power: -2,
            toughness: -2,
            affects: Filter {
                types: vec![CardType::Creature],
                controller: Rel::Opponent,
                ..Filter::default()
            },
        }],
    ));
    s.objects.push(creature(2, "Teammate's Bear", P2, 2, 2));
    s.objects.push(creature(3, "Opponent's Bear", P3, 2, 2));
    run(&mut s);
    assert_eq!(zone(&s, "Teammate's Bear"), Zone::Battlefield);
    assert_eq!(zone(&s, "Opponent's Bear"), Zone::Graveyard);
}
