//! CR 704: each state-based action the model expresses, and the examples of rule 704.
mod common;
use common::*;
use mtg_data::{cr, cr_example, ruling};

#[test]
fn r704_3_all_applicable_actions_are_one_event_then_the_check_repeats() {
    cr!("704.3", "111.7");
    // A token creature with lethal damage and a player at 0 life (three players, so the
    // game goes on): one check performs both; the token goes to the graveyard, and the
    // repeated check makes it cease to exist.
    let mut s = game(3);
    let mut tok = creature(10, "Soldier", P2, 1, 1);
    tok.token = true;
    tok.damage = 1;
    s.objects.push(tok);
    s.players[2].life = 0;
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(c.len(), 2, "{:#?}", r.log);
    assert!(rules(&c[0]).contains(&"704.5a".to_string()));
    assert!(rules(&c[0]).contains(&"704.5g".to_string()));
    assert_eq!(rules(&c[1]), vec!["704.5d"]);
    assert!(!exists(&s, "Soldier"));
    assert!(player(&s, P3).left_game);
    assert_eq!(r.priority, Some(P1));
    // Three checks: two that performed something and the final empty one.
    assert_eq!(r.checks, 3);
}

#[test]
fn r704_4_state_based_actions_look_only_at_the_state_when_checked() {
    cr_example!(
        "704.4",
        "Maro will survive when state-based actions are checked"
    );
    // Maro's toughness was 0 in the middle of the resolution; when the check happens it is 7.
    let mut s = game(2);
    s.objects.push(creature(1, "Maro", P1, 7, 7));
    let r = run(&mut s);
    assert!(checks(&r).is_empty());
    assert_eq!(zone(&s, "Maro"), Zone::Battlefield);
}

#[test]
fn r704_5a_zero_or_less_life_loses() {
    cr!("704.5a", "104.3b", "104.2a");
    for (life, loses) in [(1, false), (0, true), (-3, true)] {
        let mut s = game(2);
        s.players[1].life = life;
        let r = run(&mut s);
        assert_eq!(lost(&r), if loses { vec![P2] } else { vec![] });
        if loses {
            assert_eq!(
                r.game_over,
                Some(GameOutcome {
                    winners: vec![P1],
                    draw: false
                })
            );
            assert_eq!(r.priority, None);
        }
    }
}

#[test]
fn r704_5b_drawing_from_an_empty_library_loses_once_checked() {
    cr!("704.5b", "104.3c");
    let mut s = game(2);
    s.players[0].drew_from_empty_library = true;
    let r = run(&mut s);
    assert_eq!(lost(&r), vec![P1]);
    assert_eq!(r.game_over.unwrap().winners, vec![P2]);
}

#[test]
fn r704_5c_ten_poison_counters_lose() {
    cr!("704.5c", "104.3d");
    for (poison, loses) in [(9, false), (10, true)] {
        let mut s = game(2);
        s.players[0].poison = poison;
        let r = run(&mut s);
        assert_eq!(!lost(&r).is_empty(), loses);
    }
}

#[test]
fn r704_5d_tokens_off_the_battlefield_cease_to_exist() {
    cr!("704.5d", "111.7");
    let mut s = game(2);
    let mut t = creature(1, "Goblin", P1, 1, 1);
    t.token = true;
    t.zone = Zone::Exile;
    s.objects.push(t);
    let mut on_bf = creature(2, "Elf", P1, 1, 1);
    on_bf.token = true;
    s.objects.push(on_bf);
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5d"]);
    assert!(!exists(&s, "Goblin"));
    assert!(exists(&s, "Elf"));
}

#[test]
fn r111_8_a_token_off_the_battlefield_cant_change_zones() {
    cr!("111.8");
    use mtg_settle_ref::sba::move_object;
    for from in [Zone::Exile, Zone::Graveyard, Zone::Hand] {
        for to in [Zone::Battlefield, Zone::Library, Zone::Command] {
            let mut s = game(2);
            let mut t = creature(1, "Goblin", P1, 1, 1);
            t.token = true;
            t.zone = from;
            s.objects.push(t);
            let before = s.clone();
            assert_eq!(move_object(&mut s, 1, to, false), None);
            assert_eq!(s, before, "it remains in its current zone");
            // A card there can move.
            s.objects[0].token = false;
            assert!(move_object(&mut s, 1, to, false).is_some());
            assert_eq!(zone(&s, "Goblin"), to);
        }
    }
    // Leaving the battlefield is the move a token can make.
    let mut s = game(2);
    let mut t = creature(1, "Goblin", P1, 1, 1);
    t.token = true;
    s.objects.push(t);
    assert!(move_object(&mut s, 1, Zone::Exile, false).is_some());
    assert_eq!(zone(&s, "Goblin"), Zone::Exile);
}

#[test]
fn r704_5e_copies_cease_to_exist_outside_their_zones() {
    cr!("704.5e", "707.10a");
    let mut s = game(2);
    let mut spell = permanent(1, "Copied Shock", P1, &[CardType::Instant]);
    spell.spell_copy = true;
    spell.zone = Zone::Graveyard;
    let mut on_stack = permanent(2, "Copied Bolt", P1, &[CardType::Instant]);
    on_stack.spell_copy = true;
    on_stack.zone = Zone::Stack;
    let mut card = permanent(3, "Copied Card", P1, &[CardType::Sorcery]);
    card.card_copy = true;
    card.zone = Zone::Exile;
    let mut card_bf = permanent(4, "Copied Permanent", P1, &[CardType::Artifact]);
    card_bf.card_copy = true;
    s.objects.extend([spell, on_stack, card, card_bf]);
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5e", "704.5e"]);
    assert!(!exists(&s, "Copied Shock") && !exists(&s, "Copied Card"));
    assert!(exists(&s, "Copied Bolt") && exists(&s, "Copied Permanent"));
}

#[test]
fn r704_5f_zero_toughness_isnt_regenerated_or_stopped_by_indestructible() {
    cr!("704.5f", "702.12b", "701.19a");
    let mut s = game(2);
    let mut c = creature(1, "Shade", P1, 2, 0);
    c.regeneration_shields = 1;
    c.indestructible = true;
    s.objects.push(c);
    let r = run(&mut s);
    // Put into the graveyard by the first check: the shield isn't used.
    assert_eq!(checks(&r).len(), 1);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5f"]);
    assert!(matches!(
        checks(&r)[0][0].event,
        Event::ZoneChange {
            to: Zone::Graveyard,
            ..
        }
    ));
    assert_eq!(zone(&s, "Shade"), Zone::Graveyard);
    // Counters count toward toughness (122.1a).
    let mut s = game(2);
    s.objects
        .push(with_counters(creature(1, "Bear", P1, 2, 2), "-1/-1", 2));
    run(&mut s);
    assert_eq!(zone(&s, "Bear"), Zone::Graveyard);
}

#[test]
fn r704_5g_lethal_damage_destroys() {
    cr!("704.5g", "120.6", "702.12b", "701.19a", "701.19c");
    let mut s = game(2);
    let mut a = creature(1, "Hurt", P1, 2, 3);
    a.damage = 3;
    let mut b = creature(2, "Scratched", P1, 2, 3);
    b.damage = 2;
    let mut c = creature(3, "Darksteel", P1, 2, 3);
    c.damage = 5;
    c.indestructible = true;
    let mut d = creature(4, "Regenerator", P1, 2, 3);
    d.damage = 4;
    d.regeneration_shields = 1;
    d.combat.attacking = true;
    // A shield doesn't apply to a permanent that can't be regenerated (701.19c).
    let mut e = creature(5, "Cursed Regenerator", P1, 2, 3);
    e.damage = 3;
    e.regeneration_shields = 1;
    e.cant_be_regenerated = true;
    s.objects.extend([a, b, c, d, e]);
    let r = run(&mut s);
    assert_eq!(zone(&s, "Hurt"), Zone::Graveyard);
    assert_eq!(zone(&s, "Cursed Regenerator"), Zone::Graveyard);
    assert_eq!(zone(&s, "Scratched"), Zone::Battlefield);
    assert_eq!(zone(&s, "Darksteel"), Zone::Battlefield);
    // Regeneration: damage removed, tapped, removed from combat, shield used.
    let regen = named(&s, "Regenerator");
    assert_eq!(regen.zone, Zone::Battlefield);
    assert_eq!(
        (
            regen.damage,
            regen.tapped,
            regen.combat.attacking,
            regen.regeneration_shields
        ),
        (0, true, false, 0)
    );
    assert!(checks(&r)[0]
        .iter()
        .any(|p| matches!(p.event, Event::Regenerated { .. })));
}

#[test]
fn r704_5h_deathtouch_damage_destroys_and_is_forgotten_after_a_check() {
    cr!("704.5h", "702.2b", "702.12b");
    let mut s = game(2);
    let mut a = creature(1, "Wall", P1, 0, 8);
    a.damage = 1;
    a.deathtouch_damage = true;
    let mut b = creature(2, "Indestructible Wall", P1, 0, 8);
    b.damage = 1;
    b.deathtouch_damage = true;
    b.indestructible = true;
    s.objects.extend([a, b]);
    run(&mut s);
    assert_eq!(zone(&s, "Wall"), Zone::Graveyard);
    assert_eq!(zone(&s, "Indestructible Wall"), Zone::Battlefield);
    assert!(!named(&s, "Indestructible Wall").deathtouch_damage);
    // It stays forgotten: losing indestructible later doesn't destroy it.
    s.objects
        .iter_mut()
        .find(|o| o.name == "Indestructible Wall")
        .unwrap()
        .indestructible = false;
    run(&mut s);
    assert_eq!(zone(&s, "Indestructible Wall"), Zone::Battlefield);
}

#[test]
fn r704_7_one_regeneration_shield_replaces_lethal_and_deathtouch_destruction() {
    cr!("704.7", "704.5g", "704.5h", "701.19a");
    let mut s = game(2);
    let mut a = creature(1, "Troll", P1, 2, 2);
    a.damage = 2;
    a.deathtouch_damage = true;
    a.regeneration_shields = 1;
    s.objects.push(a);
    let r = run(&mut s);
    assert_eq!(zone(&s, "Troll"), Zone::Battlefield);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5g+704.5h"]);
}

#[test]
fn r704_5i_planeswalker_with_zero_loyalty() {
    cr!("704.5i", "306.9");
    let mut s = game(2);
    s.objects.push(planeswalker(1, "Jace", P1, 0));
    s.objects.push(planeswalker(2, "Chandra", P1, 1));
    run(&mut s);
    assert_eq!(zone(&s, "Jace"), Zone::Graveyard);
    assert_eq!(zone(&s, "Chandra"), Zone::Battlefield);
}

#[test]
fn r704_5j_legend_rule_controller_chooses_which_to_keep() {
    cr!("704.5j");
    let mut s = game(2);
    s.objects.push(legendary(creature(1, "Isamaru", P1, 2, 2)));
    s.objects.push(legendary(creature(2, "Isamaru", P1, 2, 2)));
    s.objects.push(legendary(creature(3, "Isamaru", P1, 2, 2)));
    // Same name, other controller: not affected.
    s.objects.push(legendary(creature(4, "Isamaru", P2, 2, 2)));
    // Same name, not legendary: not affected.
    s.objects.push(creature(5, "Ghost", P1, 1, 1));
    s.objects.push(legendary(creature(6, "Ghost", P1, 1, 1)));
    let r = settle_with(&mut s, vec![Answer::Object { id: 2 }]);
    assert_eq!(r.decisions.len(), 1);
    assert_eq!(
        r.decisions[0].decision,
        Decision::LegendRule {
            player: P1,
            name: "Isamaru".into(),
            options: vec![1, 2, 3]
        }
    );
    let isamarus: Vec<(PlayerId, Zone)> = s
        .objects
        .iter()
        .filter(|o| o.name == "Isamaru" && o.zone == Zone::Battlefield)
        .map(|o| (o.controller, o.zone))
        .collect();
    assert_eq!(isamarus.len(), 2);
    assert!(s
        .objects
        .iter()
        .any(|o| o.id == 2 && o.zone == Zone::Battlefield));
    assert_eq!(
        zones_of(&s, "Ghost"),
        vec![Zone::Battlefield, Zone::Battlefield]
    );
    // Put into the graveyard, not sacrificed.
    assert!(checks(&r)[0].iter().all(|p| matches!(
        p.event,
        Event::ZoneChange {
            sacrificed: false,
            ..
        }
    )));
}

#[test]
fn r704_5j_choices_are_made_in_apnap_order() {
    cr!("704.5j", "101.4");
    let mut s = game(3);
    s.active_player = P2;
    for (id, p) in [(1, P1), (2, P1), (3, P2), (4, P2), (5, P3), (6, P3)] {
        s.objects.push(legendary(creature(id, "Twin", p, 1, 1)));
    }
    let r = run(&mut s);
    let order: Vec<PlayerId> = r.decisions.iter().map(|d| d.decision.player()).collect();
    assert_eq!(order, vec![P2, P3, P1]);
}

#[test]
fn r704_5j_permanents_with_no_name_have_no_name_in_common() {
    cr!("704.5j", "201.2a");
    // Two face-down creatures made legendary (say, by In Bolas's Clutches): they have no
    // name, so they don't have the same name, and the legend rule doesn't apply.
    let mut s = game(2);
    s.objects.push(legendary(creature(1, "", P1, 2, 2)));
    s.objects.push(legendary(creature(2, "", P1, 2, 2)));
    let r = run(&mut s);
    assert!(checks(&r).is_empty() && r.decisions.is_empty());
}

#[test]
fn r704_5k_world_rule() {
    cr!("704.5k");
    let mut s = game(2);
    let mut a = permanent(1, "Old World", P1, &[CardType::Enchantment]);
    a.supertypes.push(Supertype::World);
    a.world_since = 5;
    let mut b = permanent(2, "New World", P2, &[CardType::Enchantment]);
    b.supertypes.push(Supertype::World);
    b.world_since = 9;
    s.objects.extend([a, b]);
    let r = run(&mut s);
    assert!(r.decisions.is_empty(), "the world rule involves no choice");
    assert_eq!(zone(&s, "Old World"), Zone::Graveyard);
    assert_eq!(zone(&s, "New World"), Zone::Battlefield);
    // A tie for the shortest time: all go.
    let mut s = game(2);
    for (id, name) in [(1, "A World"), (2, "B World"), (3, "C World")] {
        let mut w = permanent(id, name, P1, &[CardType::Enchantment]);
        w.supertypes.push(Supertype::World);
        w.world_since = if id == 1 { 3 } else { 7 };
        s.objects.push(w);
    }
    run(&mut s);
    for n in ["A World", "B World", "C World"] {
        assert_eq!(zone(&s, n), Zone::Graveyard, "{n}");
    }
}

#[test]
fn r704_5m_auras_attached_illegally_or_to_nothing() {
    cr!("704.5m", "303.4c", "303.4d", "702.16c");
    let mut s = game(2);
    s.objects.push(creature(1, "Bear", P2, 2, 2));
    let mut pro_red = creature(2, "Pro-Red Knight", P2, 2, 2);
    pro_red.protections.push(Protection::Color(Color::Red));
    s.objects.push(pro_red);
    s.objects
        .push(permanent(3, "Rock", P2, &[CardType::Artifact]));
    let enchant_creature = Enchant::Permanent(creatures());
    s.objects.push(aura(
        10,
        "Legal Aura",
        P1,
        enchant_creature.clone(),
        Attachment::Object(1),
    ));
    let mut red = aura(
        11,
        "Red Aura",
        P1,
        enchant_creature.clone(),
        Attachment::Object(2),
    );
    red.colors.push(Color::Red);
    s.objects.push(red);
    s.objects.push(aura(
        12,
        "On A Rock",
        P1,
        enchant_creature.clone(),
        Attachment::Object(3),
    ));
    s.objects.push(aura(
        13,
        "On Nothing",
        P1,
        enchant_creature.clone(),
        Attachment::Object(99),
    ));
    let mut unattached = aura(
        14,
        "Unattached",
        P1,
        enchant_creature.clone(),
        Attachment::Object(1),
    );
    unattached.attached_to = None;
    s.objects.push(unattached);
    s.objects.push(aura(
        15,
        "On Itself",
        P1,
        Enchant::Permanent(filter()),
        Attachment::Object(15),
    ));
    let r = run(&mut s);
    let mut gone = moved(&checks(&r)[0]);
    gone.sort();
    assert_eq!(
        gone,
        vec![
            "On A Rock",
            "On Itself",
            "On Nothing",
            "Red Aura",
            "Unattached"
        ]
    );
    assert_eq!(zone(&s, "Legal Aura"), Zone::Battlefield);
}

#[test]
fn r704_5m_an_aura_creature_becomes_unattached_and_goes_to_the_graveyard() {
    cr!("704.5m", "704.5p", "303.4d");
    // Two checks: unattached, then put into the graveyard as an Aura attached to nothing
    // (nversion-settle-2 found the reference doing both in one check).
    ruling!(
        "Mycosynth Lattice",
        "It’s unattached the next time state-based actions are checked, and then immediately put into its owner’s graveyard as a second state-based action."
    );
    ruling!(
        "Encroaching Mycosynth",
        "It's unattached the next time state-based actions are checked, and then immediately put into its owner's graveyard as a second state-based action."
    );
    let mut s = game(2);
    s.objects.push(creature(1, "Bear", P1, 2, 2));
    let mut a = aura(
        2,
        "Animated Aura",
        P1,
        Enchant::Permanent(creatures()),
        Attachment::Object(1),
    );
    a.card_types.push(CardType::Creature);
    a.toughness = 3;
    s.objects.push(a);
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5p"]);
    assert_eq!(rules(&checks(&r)[1]), vec!["704.5m"]);
    assert_eq!(zone(&s, "Animated Aura"), Zone::Graveyard);
}

#[test]
fn r704_5n_equipment_and_fortifications_become_unattached() {
    cr!("704.5n", "301.5c", "301.6", "702.16d");
    let mut s = game(2);
    s.objects.push(creature(1, "Bear", P1, 2, 2));
    s.objects
        .push(permanent(2, "Not A Creature", P1, &[CardType::Artifact]));
    let mut pro_artifacts = creature(3, "Pro-Artifacts", P1, 2, 2);
    pro_artifacts
        .protections
        .push(Protection::CardType(CardType::Artifact));
    s.objects.push(pro_artifacts);
    s.objects
        .push(permanent(4, "Plains", P1, &[CardType::Land]));
    s.objects.push(equipment(
        10,
        "Legal Sword",
        P1,
        Some(Attachment::Object(1)),
    ));
    s.objects.push(equipment(
        11,
        "On Artifact",
        P1,
        Some(Attachment::Object(2)),
    ));
    s.objects
        .push(equipment(12, "On Player", P1, Some(Attachment::Player(P2))));
    s.objects.push(equipment(
        13,
        "On Protected",
        P1,
        Some(Attachment::Object(3)),
    ));
    let mut fort = permanent(14, "Fort", P1, &[CardType::Artifact]);
    fort.subtypes.push("Fortification".into());
    fort.attached_to = Some(Attachment::Object(4));
    s.objects.push(fort);
    let mut bad_fort = permanent(15, "Bad Fort", P1, &[CardType::Artifact]);
    bad_fort.subtypes.push("Fortification".into());
    bad_fort.attached_to = Some(Attachment::Object(1));
    s.objects.push(bad_fort);
    let r = run(&mut s);
    let unattached: Vec<ObjId> = checks(&r)[0]
        .iter()
        .filter_map(|p| match p.event {
            Event::Unattached { object, .. } => Some(object),
            _ => None,
        })
        .collect();
    assert_eq!(unattached, vec![11, 12, 13, 15]);
    for n in ["On Artifact", "On Player", "On Protected", "Bad Fort"] {
        assert_eq!(named(&s, n).attached_to, None, "{n}");
        assert_eq!(zone(&s, n), Zone::Battlefield, "{n}");
    }
    assert_eq!(
        named(&s, "Legal Sword").attached_to,
        Some(Attachment::Object(1))
    );
    assert_eq!(named(&s, "Fort").attached_to, Some(Attachment::Object(4)));
}

#[test]
fn r704_5p_equipment_that_is_a_creature_becomes_unattached() {
    cr!("704.5p", "301.5c");
    // An Equipment that's also a creature can't equip a creature (an attached Equipment with
    // reconfigure stops being a creature, 702.151b, so it isn't passed as one).
    let mut s = game(2);
    s.objects.push(creature(1, "Bear", P1, 2, 2));
    let mut eq = equipment(2, "Living Gear", P1, Some(Attachment::Object(1)));
    eq.card_types.push(CardType::Creature);
    eq.toughness = 1;
    s.objects.push(eq);
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5p"]);
    let g = named(&s, "Living Gear");
    assert_eq!((g.attached_to, g.zone), (None, Zone::Battlefield));
}

#[test]
fn r704_5p_creatures_battles_and_other_permanents_become_unattached() {
    cr!("704.5p", "310.10");
    let mut s = game(2);
    s.objects.push(creature(1, "Host", P1, 2, 2));
    let mut c = creature(2, "Clinging Creature", P1, 1, 1);
    c.attached_to = Some(Attachment::Object(1));
    let mut a = permanent(3, "Clinging Artifact", P1, &[CardType::Artifact]);
    a.attached_to = Some(Attachment::Player(P2));
    let mut b = permanent(4, "Clinging Battle", P1, &[CardType::Battle]);
    b.attached_to = Some(Attachment::Object(1));
    b.counters.insert("defense".into(), 3);
    b.protector = Some(P1);
    s.objects.extend([c, a, b]);
    let r = run(&mut s);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5p"; 3]);
    for n in ["Clinging Creature", "Clinging Artifact", "Clinging Battle"] {
        assert_eq!(named(&s, n).attached_to, None);
        assert_eq!(zone(&s, n), Zone::Battlefield);
    }
}

#[test]
fn r704_5q_plus_and_minus_counters_annihilate() {
    cr!("704.5q", "122.3");
    let mut s = game(2);
    let c = with_counters(
        with_counters(creature(1, "Hydra", P1, 1, 1), "+1/+1", 3),
        "-1/-1",
        2,
    );
    s.objects.push(c);
    run(&mut s);
    let h = named(&s, "Hydra");
    assert_eq!(h.counters.get("+1/+1"), Some(&1));
    assert_eq!(h.counters.get("-1/-1"), None);
}

#[test]
fn r704_5q_and_704_5r_together_leave_the_maximum() {
    cr!("704.5q", "704.5r");
    // Reading 20: performed together, 704.5r counts the +1/+1 counters 704.5q leaves, so the
    // permanent ends with N of them (here 1), not fewer.
    let mut s = game(2);
    let mut c = with_counters(
        with_counters(creature(1, "Capped Hydra", P1, 1, 1), "+1/+1", 3),
        "-1/-1",
        1,
    );
    c.max_counters.insert("+1/+1".into(), 1);
    s.objects.push(c);
    let r = run(&mut s);
    assert_eq!(checks(&r).len(), 1);
    let h = named(&s, "Capped Hydra");
    assert_eq!(h.counters.get("+1/+1"), Some(&1));
    assert_eq!(h.counters.get("-1/-1"), None);
}

#[test]
fn r704_5r_counters_over_a_maximum_are_removed() {
    cr!("704.5r");
    let mut s = game(2);
    let mut c = with_counters(creature(1, "Capped", P1, 1, 1), "charge", 5);
    c.max_counters.insert("charge".into(), 3);
    s.objects.push(c);
    let r = run(&mut s);
    assert_eq!(named(&s, "Capped").counters.get("charge"), Some(&3));
    assert!(matches!(
        &checks(&r)[0][0].event,
        Event::CountersRemoved { amount: 2, .. }
    ));
}

fn saga(id: ObjId, controller: PlayerId, lore: u32) -> Object {
    let mut o = with_counters(
        permanent(
            id,
            "The Eldest Reborn",
            controller,
            &[CardType::Enchantment],
        ),
        "lore",
        lore,
    );
    o.subtypes.push("Saga".into());
    for n in 1..=3 {
        o = trigger(
            o,
            &format!("chapter {n}"),
            TriggerEvent::Chapter { chapter: n },
        );
    }
    o
}

#[test]
fn r704_5s_saga_is_sacrificed_once_its_chapter_ability_left_the_stack() {
    cr!("704.5s", "715.4", "715.2d");
    // A chapter ability of it on the stack: not yet.
    let mut s = game(2);
    s.objects.push(saga(1, P1, 3));
    s.stack.push(StackItem {
        kind: StackKind::TriggeredAbility,
        source: 1,
        controller: P1,
        label: "chapter 3".into(),
        ability_kind: AbilityKind::Chapter {
            chapter: 3,
            final_chapter: true,
        },
        ..StackItem::default()
    });
    run(&mut s);
    assert_eq!(zone(&s, "The Eldest Reborn"), Zone::Battlefield);
    // It resolved: sacrificed.
    s.stack.clear();
    let r = run(&mut s);
    assert_eq!(zone(&s, "The Eldest Reborn"), Zone::Graveyard);
    assert!(matches!(
        checks(&r)[0][0].event,
        Event::ZoneChange {
            sacrificed: true,
            ..
        }
    ));
    // Fewer lore counters, or no chapter abilities: stays.
    let mut s = game(2);
    s.objects.push(saga(1, P1, 2));
    let mut abilityless = with_counters(
        permanent(2, "Blank Saga", P1, &[CardType::Enchantment]),
        "lore",
        9,
    );
    abilityless.subtypes.push("Saga".into());
    s.objects.push(abilityless);
    run(&mut s);
    assert_eq!(zone(&s, "The Eldest Reborn"), Zone::Battlefield);
    assert_eq!(zone(&s, "Blank Saga"), Zone::Battlefield);
}

#[test]
fn r704_5t_completed_dungeon_is_removed_after_its_room_ability_left_the_stack() {
    cr!("704.5t", "309.6");
    let mut s = game(2);
    let mut d = permanent(1, "Lost Mine of Phandelver", P1, &[CardType::Dungeon]);
    d.zone = Zone::Command;
    d.venture_on_bottommost_room = true;
    s.objects.push(d);
    s.pending_triggers.push(PendingTrigger {
        source: 1,
        controller: P1,
        label: "Temple of Dumathoin".into(),
        kind: AbilityKind::Room,
        ..PendingTrigger::default()
    });
    run(&mut s);
    assert!(exists(&s, "Lost Mine of Phandelver"));
    s.stack.clear();
    let r = run(&mut s);
    assert!(!exists(&s, "Lost Mine of Phandelver"));
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5t"]);
}

#[test]
fn r704_5u_sectors_players_without_space_sculptor_choose_first() {
    cr!("704.5u", "702.158c");
    let mut s = game(3);
    let mut beleren = planeswalker(1, "Space Beleren", P2, 3);
    beleren.space_sculptor = true;
    s.objects.push(beleren);
    s.objects.push(creature(2, "P2 Bear", P2, 2, 2));
    s.objects.push(creature(3, "P1 Bear", P1, 2, 2));
    s.objects.push(creature(4, "P3 Bear", P3, 2, 2));
    let mut placed = creature(5, "Placed", P1, 2, 2);
    placed.sector = Some(Sector::Gamma);
    s.objects.push(placed);
    let r = settle_with(
        &mut s,
        vec![
            Answer::Sector {
                sector: Sector::Beta,
            },
            Answer::Sector {
                sector: Sector::Gamma,
            },
            Answer::Sector {
                sector: Sector::Alpha,
            },
        ],
    );
    let asked: Vec<(PlayerId, ObjId)> = r
        .decisions
        .iter()
        .map(|d| match d.decision {
            Decision::Sector { player, object } => (player, object),
            _ => panic!(),
        })
        .collect();
    assert_eq!(asked, vec![(P1, 3), (P3, 4), (P2, 2)]);
    assert_eq!(named(&s, "P1 Bear").sector, Some(Sector::Beta));
    assert_eq!(named(&s, "P3 Bear").sector, Some(Sector::Gamma));
    assert_eq!(named(&s, "P2 Bear").sector, Some(Sector::Alpha));
}

fn battle(id: ObjId, name: &str, controller: PlayerId, siege: bool, defense: u32) -> Object {
    let mut b = with_counters(
        permanent(id, name, controller, &[CardType::Battle]),
        "defense",
        defense,
    );
    if siege {
        b.subtypes.push("Siege".into());
    }
    b
}

#[test]
fn r704_5v_siege_with_no_defense_waits_for_its_triggered_ability() {
    cr!("704.5v", "310.7", "122.1g");
    let mut s = game(2);
    let mut b = battle(1, "Invasion", P1, true, 0);
    b.protector = Some(P2);
    s.objects.push(b);
    s.pending_triggers.push(PendingTrigger {
        source: 1,
        controller: P1,
        label: "defeated".into(),
        ..PendingTrigger::default()
    });
    run(&mut s);
    assert_eq!(zone(&s, "Invasion"), Zone::Battlefield);
    assert_eq!(stack_labels(&s), vec!["defeated"]);
    s.stack.clear();
    run(&mut s);
    assert_eq!(zone(&s, "Invasion"), Zone::Graveyard);
}

#[test]
fn r704_5w_non_siege_battle_with_no_defense() {
    cr!("704.5w", "310.8", "122.1g");
    let mut s = game(2);
    let mut b = battle(1, "Plain Battle", P1, false, 0);
    b.protector = Some(P1);
    s.objects.push(b);
    // Even with a triggered ability of it waiting.
    s.pending_triggers.push(PendingTrigger {
        source: 1,
        controller: P1,
        label: "x".into(),
        ..PendingTrigger::default()
    });
    run(&mut s);
    assert_eq!(zone(&s, "Plain Battle"), Zone::Graveyard);
    // One with no protector either: no protector is chosen for it on its way out (reading 3).
    let mut s = game(2);
    s.objects.push(battle(1, "Plain Battle", P1, false, 0));
    let r = run(&mut s);
    assert!(r.decisions.is_empty());
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5w"]);
}

#[test]
fn r704_5x_battle_without_protector_gets_one_or_goes() {
    cr!("704.5x", "310.11", "310.12a", "310.9a");
    let mut s = game(3);
    s.objects.push(battle(1, "Siege", P1, true, 3));
    s.objects.push(battle(2, "Typeless", P2, false, 3));
    let mut attacked = battle(3, "Attacked Siege", P1, true, 3);
    attacked.combat.attacked = true;
    s.objects.push(attacked);
    let r = settle_with(&mut s, vec![Answer::Player { id: P3 }]);
    let asked: Vec<Decision> = r.decisions.iter().map(|d| d.decision.clone()).collect();
    assert_eq!(
        asked,
        vec![
            Decision::Protector {
                player: P1,
                battle: 1,
                options: vec![P2, P3]
            },
            Decision::Protector {
                player: P2,
                battle: 2,
                options: vec![P2]
            },
        ]
    );
    assert_eq!(named(&s, "Siege").protector, Some(P3));
    assert_eq!(named(&s, "Typeless").protector, Some(P2));
    // Being attacked: not now.
    assert_eq!(named(&s, "Attacked Siege").protector, None);
    // No player can be chosen: graveyard.
    let mut s = game(2);
    for p in &mut s.players {
        p.team = Some(1);
    }
    s.objects.push(battle(1, "Lonely Siege", P1, true, 3));
    run(&mut s);
    assert_eq!(zone(&s, "Lonely Siege"), Zone::Graveyard);
}

#[test]
fn r704_5y_protector_who_cant_be_its_protector() {
    cr!("704.5y", "310.11", "310.12a");
    let mut s = game(3);
    let mut b = battle(1, "Siege", P1, true, 3);
    b.protector = Some(P1);
    b.combat.attacked = true;
    s.objects.push(b);
    let r = settle_with(&mut s, vec![Answer::Player { id: P3 }]);
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5y"]);
    assert_eq!(named(&s, "Siege").protector, Some(P3));
}

#[test]
fn r704_5z_roles_all_but_the_newest_of_one_controller() {
    cr!("704.5z", "303.7a");
    let mut s = game(2);
    s.objects.push(creature(1, "Knight", P1, 2, 2));
    let role = |id: ObjId, name: &str, c: PlayerId, ts: u64| {
        let mut r = aura(
            id,
            name,
            c,
            Enchant::Permanent(creatures()),
            Attachment::Object(1),
        );
        r.subtypes.push("Role".into());
        r.token = true;
        r.timestamp = ts;
        r
    };
    s.objects.push(role(2, "Old Role", P1, 5));
    s.objects.push(role(3, "New Role", P1, 8));
    s.objects.push(role(4, "Their Role", P2, 1));
    run(&mut s);
    assert!(!exists(&s, "Old Role")); // graveyard, then ceased to exist (704.5d)
    assert_eq!(zone(&s, "New Role"), Zone::Battlefield);
    assert_eq!(zone(&s, "Their Role"), Zone::Battlefield);
}

#[test]
fn r704_5aa_start_your_engines_gives_speed_one() {
    cr!("704.5aa", "702.179a");
    let mut s = game(3);
    let mut car = creature(1, "Racer", P1, 2, 2);
    car.start_your_engines = true;
    s.objects.push(car);
    let mut car2 = creature(2, "Racer Two", P2, 2, 2);
    car2.start_your_engines = true;
    s.objects.push(car2);
    s.players[1].speed = Some(3);
    run(&mut s);
    assert_eq!(player(&s, P1).speed, Some(1));
    assert_eq!(player(&s, P2).speed, Some(3));
    // A player who controls no such permanent gets no speed.
    assert_eq!(player(&s, P3).speed, None);
}

#[test]
fn r704_7_example_one_replacement_for_both_losses() {
    cr_example!("704.7", "replaces that game loss and you keep playing");
    let mut s = game(2);
    s.players[0].life = -1;
    s.players[0].drew_from_empty_library = true;
    s.objects.push(statics(
        permanent(1, "Lich's Mirror", P1, &[CardType::Artifact]),
        vec![StaticEffect::LoseReplacement {
            shuffle_into_library: true,
            life_becomes: Some(20),
        }],
    ));
    let r = run(&mut s);
    assert!(lost(&r).is_empty());
    let replaced = checks(&r)[0]
        .iter()
        .filter(|p| matches!(p.event, Event::LossReplaced { .. }))
        .count();
    assert_eq!(replaced, 1);
    assert_eq!(player(&s, P1).life, 20);
    assert_eq!(zone(&s, "Lich's Mirror"), Zone::Library);
    assert!(r.game_over.is_none());
}

#[test]
fn r704_8_example_young_wolf_last_known_information() {
    cr_example!("704.8", "so undying will not trigger");
    let mut s = game(2);
    let wolf = trigger(
        with_counters(
            with_counters(creature(1, "Young Wolf", P1, 1, 1), "+1/+1", 1),
            "-1/-1",
            3,
        ),
        "undying",
        TriggerEvent::Dies {
            filter: Filter {
                this: Some(true),
                without_counter: Some("+1/+1".into()),
                ..Filter::default()
            },
        },
    );
    s.objects.push(wolf);
    let r = run(&mut s);
    // 704.5f and 704.5q apply together; the wolf leaves with its +1/+1 counter.
    assert_eq!(rules(&checks(&r)[0]), vec!["704.5q", "704.5q", "704.5f"]);
    assert_eq!(zone(&s, "Young Wolf"), Zone::Graveyard);
    assert!(triggered(&r).is_empty());
    // Without the +1/+1 counter, undying triggers.
    let mut s = game(2);
    let wolf = trigger(
        with_counters(creature(1, "Young Wolf", P1, 1, 1), "-1/-1", 1),
        "undying",
        TriggerEvent::Dies {
            filter: Filter {
                this: Some(true),
                without_counter: Some("+1/+1".into()),
                ..Filter::default()
            },
        },
    );
    s.objects.push(wolf);
    let r = run(&mut s);
    assert_eq!(triggered(&r).len(), 1);
    assert_eq!(stack_labels(&s), vec!["undying"]);
}

#[test]
fn r400_7_new_objects_get_ids_nothing_else_names() {
    cr!("400.7", "704.5f");
    // An ability on the stack whose source (50) has already left, and a waiting ability
    // about object 60: the creature put into the graveyard becomes a new object with an id
    // above both, so the harness can't confuse them.
    let mut s = game(2);
    s.objects.push(creature(1, "Bear", P1, 2, 0));
    s.stack.push(StackItem {
        kind: StackKind::TriggeredAbility,
        source: 50,
        controller: P2,
        label: "old".into(),
        ..StackItem::default()
    });
    s.pending_triggers.push(PendingTrigger {
        source: 7,
        controller: P2,
        label: "waiting".into(),
        about_object: Some(60),
        ..PendingTrigger::default()
    });
    let r = run(&mut s);
    let new_id = checks(&r)[0]
        .iter()
        .find_map(|p| match p.event {
            Event::ZoneChange {
                object: 1, new_id, ..
            } => Some(new_id),
            _ => None,
        })
        .unwrap();
    assert_eq!(new_id, 61);
    assert_eq!(named(&s, "Bear").id, 61);
}
