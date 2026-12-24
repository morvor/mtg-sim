//! Rulings of counter and token replacements and counter restrictions: Doubling Season,
//! Hardened Scales, Vizier of Remedies, Solemnity, Melira.

use crate::common::*;

fn restriction(
    id: EffectId,
    source: ObjectId,
    controller: PlayerId,
    pattern: Pattern,
) -> Restriction {
    Restriction {
        id,
        name: String::new(),
        source: Some(source),
        controller,
        origin: Origin::Static {
            self_only: false,
            zones: vec![Zone::Battlefield],
        },
        pattern,
    }
}

/// Vizier of Remedies: "If one or more -1/-1 counters would be put on a creature you
/// control, that many -1/-1 counters minus one are put on it instead."
pub fn vizier(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.creature(id, controller, "Vizier of Remedies", 2, 1);
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::counters(RecipientFilter::object(you_creature()), Some("-1/-1")),
        Action::ModifyCount {
            multiply: 1,
            divide: 1,
            add: -1,
        },
    ))
}

/// Solemnity: "Players can't get counters. Counters can't be put on artifacts,
/// creatures, enchantments, or lands."
fn solemnity(s: &mut S, first: EffectId, id: ObjectId, controller: PlayerId) {
    s.bf(id, controller, chars("Solemnity", &[Enchantment]));
    s.restrict(restriction(
        first,
        id,
        controller,
        Pattern::counters(RecipientFilter::player(PlayerRel::Any), None),
    ));
    let perms = ObjFilter {
        types: vec![Artifact, Creature, Enchantment, Land],
        zone: Some(Zone::Battlefield),
        ..Default::default()
    };
    s.restrict(restriction(
        first + 1,
        id,
        controller,
        Pattern::counters(RecipientFilter::object(perms), None),
    ));
}

/// Melira, Sylvok Outcast: "You can't get poison counters. Creatures you control can't
/// have -1/-1 counters put on them."
fn melira(s: &mut S, first: EffectId, id: ObjectId, controller: PlayerId) {
    s.creature(id, controller, "Melira, Sylvok Outcast", 2, 2);
    s.restrict(restriction(
        first,
        id,
        controller,
        Pattern::counters(RecipientFilter::player(PlayerRel::You), Some("poison")),
    ));
    s.restrict(restriction(
        first + 1,
        id,
        controller,
        Pattern::counters(RecipientFilter::object(you_creature()), Some("-1/-1")),
    ));
}

fn counters(out: &Outcome, id: ObjectId, kind: &str) -> u32 {
    out.state
        .obj(id)
        .unwrap()
        .counters
        .get(kind)
        .copied()
        .unwrap_or(0)
}

/// "This permanent enters with N [kind] counters" (CR 306.5b, 310.4b, 614.1c).
fn enters_with(eff: EffectId, id: ObjectId, controller: PlayerId, kind: &str, n: u32) -> Effect {
    Effect::self_ability(
        eff,
        id,
        controller,
        Pattern::enters(ObjFilter::this()),
        Action::EnterWithCounters {
            counter: kind.into(),
            amount: n,
        },
    )
}

#[test]
fn doubling_season_two_of_them_quadruple() {
    cr!("614.5", "616.1e");
    ruling!("Doubling Season", "If there are two Doubling Seasons on the battlefield, then the number of tokens or counters is four times");
    let mut s = S::new(2);
    doubling_season(&mut s, 1, 20, P0);
    doubling_season(&mut s, 3, 21, P0);
    s.creature(10, P0, "Bear", 2, 2);
    s.step(vec![Event::put_counters(Target::Object(10), "+1/+1", 1)]);
    s.step(vec![Event::CreateTokens {
        controller: P0,
        count: 1,
        token: TokenSpec {
            chars: creature_chars("Soldier", 1, 1),
            ..Default::default()
        },
        by_effect: true,
    }]);
    let out = s.run();
    assert_eq!(counters(&out, 10, "+1/+1"), 4);
    assert_eq!(out.state.objects.iter().filter(|o| o.token).count(), 4);
}

#[test]
fn doubling_season_battles_and_planeswalkers_enter_with_double() {
    cr!("306.5b", "310.4b", "616.2", "614.16");
    ruling!(
        "Doubling Season",
        "Battles will enter with double the normal number of defense counters."
    );
    ruling!(
        "Doubling Season",
        "Doubling Season affects permanents that enter with counters."
    );
    ruling!("Doubling Season", "Planeswalkers will enter with double the normal number of loyalty counters. However, if you activate an ability whose cost");
    let mut s = S::new(2);
    doubling_season(&mut s, 1, 20, P0);
    s.add(10, P0, Zone::Stack, chars("Battle", &[Battle]));
    s.eff(enters_with(5, 10, P0, "defense", 5));
    s.add(11, P0, Zone::Stack, chars("Planeswalker", &[Planeswalker]));
    s.eff(enters_with(6, 11, P0, "loyalty", 3));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.step(vec![Event::resolve_permanent(11, P0)]);
    // A loyalty cost: not doubled.
    s.step(vec![Event::PutCounters {
        target: Target::Object(11),
        counter: "loyalty".into(),
        amount: 1,
        by_effect: false,
        by: None,
        parts: vec![],
    }]);
    let out = s.run();
    assert_eq!(counters(&out, 10, "defense"), 10);
    assert_eq!(counters(&out, 11, "loyalty"), 7);
}

#[test]
fn doubling_season_extra_tokens_share_the_specification() {
    cr!("614.6");
    ruling!("Doubling Season", "if an effect tells you to create a token \"tapped and attacking,\" the additional tokens will also be tapped and attacking");
    let mut s = S::new(2);
    doubling_season(&mut s, 1, 20, P0);
    s.step(vec![Event::CreateTokens {
        controller: P0,
        count: 1,
        token: TokenSpec {
            chars: creature_chars("Warrior", 1, 1),
            tapped: true,
            attacking: true,
            ..Default::default()
        },
        by_effect: true,
    }]);
    let out = s.run();
    let toks: Vec<&Object> = out.state.objects.iter().filter(|o| o.token).collect();
    assert_eq!(toks.len(), 2);
    assert!(toks.iter().all(|t| t.tapped && t.in_combat));
}

#[test]
fn doubling_season_and_counters_from_wither_damage() {
    cr!("614.16", "120.3d", "120.4c");
    ruling!(
        "Selesnya Loft Gardens",
        "Any -1/-1 counters that are placed on a creature because of wither or infect are also not doubled."
    );
    // README reading 5: -1/-1 counters that are the result of damage aren't put "by an
    // effect", so Doubling Season ("If an effect would put one or more counters ...", the
    // wording of Selesnya Loft Gardens) doubles neither those of combat damage nor those
    // of damage a resolving spell or ability deals (a fight).
    let mut s = S::new(2);
    doubling_season(&mut s, 1, 20, P0);
    s.creature(10, P0, "Big", 9, 9);
    s.creature(30, P1, "Wither", 2, 2);
    s.obj(30).chars.keywords = vec!["wither".into()];
    s.step(vec![Event::combat_damage(30, Target::Object(10), 2)]);
    s.step(vec![Event::damage(30, Target::Object(10), 1)]);
    let out = s.run();
    assert_eq!(counters(&out, 10, "-1/-1"), 2 + 1);
}

#[test]
fn hardened_scales_stack_and_enters_with() {
    cr!("614.5", "122.6");
    ruling!(
        "Hardened Scales",
        "Each additional Hardened Scales you control will increase the number"
    );
    ruling!("Hardened Scales", "If a creature you control would enter the battlefield with a number of +1/+1 counters on it, it enters with that many plus one instead.");
    let mut s = S::new(2);
    hardened_scales(&mut s, 1, 20, P0);
    hardened_scales(&mut s, 2, 21, P0);
    s.creature(10, P0, "Bear", 2, 2);
    s.add(11, P0, Zone::Stack, creature_chars("Hydra", 0, 0));
    s.eff(enters_with(5, 11, P0, "+1/+1", 3));
    s.step(vec![Event::put_counters(Target::Object(10), "+1/+1", 1)]);
    s.step(vec![Event::resolve_permanent(11, P0)]);
    // An opponent's creature: not affected.
    s.creature(12, P1, "Opposing", 2, 2);
    s.step(vec![Event::put_counters(Target::Object(12), "+1/+1", 1)]);
    let out = s.run();
    assert_eq!(counters(&out, 10, "+1/+1"), 3);
    assert_eq!(counters(&out, 11, "+1/+1"), 5);
    assert_eq!(counters(&out, 12, "+1/+1"), 1);

    // Entering with +1/+1 and other counters: only the +1/+1 counters change.
    let mut s = S::new(2);
    hardened_scales(&mut s, 1, 20, P0);
    s.add(13, P0, Zone::Graveyard, creature_chars("Returning", 2, 2));
    let Event::ZoneChange(mut z) = Event::enter(13, Zone::Graveyard, P0) else {
        unreachable!()
    };
    z.enter.counters.insert("+1/+1".into(), 2);
    z.enter.counters.insert("shield".into(), 1);
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    assert_eq!(
        (counters(&out, 13, "+1/+1"), counters(&out, 13, "shield")),
        (3, 1)
    );
}

#[test]
fn hardened_scales_and_doubling_season_in_either_order() {
    cr!("616.1", "616.1e");
    ruling!("Hardened Scales", "If two or more effects attempt to modify how many counters would be put on a creature you control, you choose the order");
    for (first, expect) in [(1, 6), (3, 5)] {
        let mut s = S::new(2);
        hardened_scales(&mut s, 1, 20, P0);
        doubling_season(&mut s, 2, 21, P0);
        s.creature(10, P0, "Bear", 2, 2);
        s.step(vec![Event::put_counters(Target::Object(10), "+1/+1", 2)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(out.decisions[0].chooser, P0);
        assert_eq!(counters(&out, 10, "+1/+1"), expect);
    }
}

#[test]
fn vizier_of_remedies_entering_with_counters() {
    cr!("614.12", "122.6");
    ruling!(
        "Vizier of Remedies",
        "includes that creature entering the battlefield with -1/-1 counters on it"
    );
    ruling!("Vizier of Remedies", "If an effect puts Vizier of Remedies onto the battlefield with one or more -1/-1 counters on it");
    // Under an existing Vizier: one fewer. The Vizier itself (and anything entering
    // with it) isn't affected.
    let mut s = S::new(2);
    vizier(&mut s, 1, 20, P0);
    s.add(
        10,
        P0,
        Zone::Graveyard,
        creature_chars("Persist Creature", 3, 3),
    );
    s.eff(Effect::resolved(
        5,
        None,
        P0,
        Pattern::enters(ObjFilter::is(10)),
        Action::EnterWithCounters {
            counter: "-1/-1".into(),
            amount: 2,
        },
    ));
    s.step(vec![Event::enter(10, Zone::Graveyard, P0)]);
    let out = s.run();
    assert_eq!(counters(&out, 10, "-1/-1"), 1);

    let mut s = S::new(2);
    s.add(
        20,
        P0,
        Zone::Graveyard,
        creature_chars("Vizier of Remedies", 2, 1),
    );
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::counters(RecipientFilter::object(you_creature()), Some("-1/-1")),
        Action::ModifyCount {
            multiply: 1,
            divide: 1,
            add: -1,
        },
    ));
    s.add(10, P0, Zone::Graveyard, creature_chars("Other", 3, 3));
    s.eff(Effect::resolved(
        5,
        None,
        P0,
        Pattern::enters(ObjFilter::typed(Creature)),
        Action::EnterWithCounters {
            counter: "-1/-1".into(),
            amount: 1,
        },
    ));
    s.step(vec![
        Event::enter(20, Zone::Graveyard, P0),
        Event::enter(10, Zone::Graveyard, P0),
    ]);
    let out = s.run();
    assert_eq!(counters(&out, 20, "-1/-1"), 1);
    assert_eq!(counters(&out, 10, "-1/-1"), 1);
}

#[test]
fn vizier_of_remedies_wither_damage() {
    cr!("120.3d", "120.4c", "120.3f");
    ruling!(
        "Vizier of Remedies",
        "Vizier of Remedies causes only one counter fewer to be put on that creature"
    );
    ruling!(
        "Vizier of Remedies",
        "that much damage is dealt, but one fewer -1/-1 counter is put on your creature"
    );
    ruling!(
        "Vizier of Remedies",
        "Each additional Vizier of Remedies you control will decrease the number"
    );
    let mut s = S::new(2);
    vizier(&mut s, 1, 20, P0);
    s.creature(10, P0, "Big", 5, 5);
    for id in [30, 31] {
        s.creature(id, P1, "Wither", 1, 1);
        s.obj(id).chars.keywords = vec!["wither".into()];
    }
    // Two wither creatures at once: one fewer, not two fewer.
    s.step(vec![
        Event::combat_damage(30, Target::Object(10), 1),
        Event::combat_damage(31, Target::Object(10), 1),
    ]);
    // An infect lifelink 2/2 blocked by the Vizier: 2 life gained, one counter.
    s.creature(32, P1, "Infect Lifelink", 2, 2);
    s.obj(32).chars.keywords = vec!["infect".into(), "lifelink".into()];
    s.step(vec![Event::combat_damage(32, Target::Object(20), 2)]);
    let out = s.run();
    assert_eq!(counters(&out, 10, "-1/-1"), 1);
    assert_eq!(counters(&out, 20, "-1/-1"), 1);
    assert_eq!(life(&out, P1), 22);

    // Two Viziers: two fewer.
    let mut s = S::new(2);
    vizier(&mut s, 1, 20, P0);
    vizier(&mut s, 2, 21, P0);
    s.creature(10, P0, "Big", 5, 5);
    s.step(vec![Event::put_counters(Target::Object(10), "-1/-1", 3)]);
    assert_eq!(counters(&s.run(), 10, "-1/-1"), 1);
}

#[test]
fn solemnity_rulings() {
    cr!("614.17", "614.6", "122.6");
    ruling!(
        "Solemnity",
        "remove any counters players or permanents already have"
    );
    ruling!("Solemnity", "Counters can be put on cards that aren't on the battlefield. Notably, suspended cards will still get time counters.");
    ruling!("Solemnity", "Solemnity stops counters from being put on an artifact, creature, enchantment, or land as it enters the battlefield");
    let mut s = S::new(2);
    solemnity(&mut s, 1, 20, P0);
    s.creature(10, P1, "Has Counters", 2, 2);
    s.obj(10).counters.insert("+1/+1".into(), 2);
    s.player(P1).counters.insert("poison".into(), 3);
    s.add(11, P1, Zone::Exile, creature_chars("Suspended", 4, 4));
    s.add(12, P1, Zone::Stack, creature_chars("Hydra", 0, 0));
    s.eff(enters_with(5, 12, P1, "+1/+1", 3));
    s.step(vec![
        Event::put_counters(Target::Object(10), "+1/+1", 1),
        Event::put_counters(Target::Player(P1), "poison", 1),
    ]);
    s.step(vec![Event::put_counters(Target::Object(11), "time", 1)]);
    s.step(vec![Event::resolve_permanent(12, P1)]);
    // Undying: "return it to the battlefield ... with a +1/+1 counter on it". It still
    // returns, without the counter.
    s.add(13, P1, Zone::Graveyard, creature_chars("Undying", 2, 2));
    let Event::ZoneChange(mut z) = Event::enter(13, Zone::Graveyard, P1) else {
        unreachable!()
    };
    z.enter.counters.insert("+1/+1".into(), 1);
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    assert_eq!(counters(&out, 10, "+1/+1"), 2);
    assert_eq!(out.state.player(P1).unwrap().counters["poison"], 3);
    assert_eq!(counters(&out, 11, "time"), 1);
    assert_eq!(zone_of(&out, 12), Zone::Battlefield);
    assert_eq!(counters(&out, 12, "+1/+1"), 0);
    assert_eq!(zone_of(&out, 13), Zone::Battlefield);
    assert_eq!(counters(&out, 13, "+1/+1"), 0);
}

#[test]
fn solemnity_entering_at_the_same_time() {
    cr!("614.17", "614.12");
    ruling!(
        "Solemnity",
        "at the same time that Solemnity enters the battlefield"
    );
    let mut s = S::new(2);
    s.add(20, P0, Zone::Graveyard, chars("Solemnity", &[Enchantment]));
    let perms = ObjFilter {
        types: vec![Artifact, Creature, Enchantment, Land],
        zone: Some(Zone::Battlefield),
        ..Default::default()
    };
    s.restrict(restriction(
        1,
        20,
        P0,
        Pattern::counters(RecipientFilter::object(perms), None),
    ));
    s.add(12, P0, Zone::Graveyard, creature_chars("Hydra", 0, 0));
    s.eff(enters_with(5, 12, P0, "+1/+1", 3));
    s.step(vec![
        Event::enter(20, Zone::Graveyard, P0),
        Event::enter(12, Zone::Graveyard, P0),
    ]);
    let out = s.run();
    assert_eq!(counters(&out, 12, "+1/+1"), 3);
}

#[test]
fn solemnity_infect_and_wither_damage() {
    cr!("120.3b", "120.3d", "120.3f", "614.17");
    ruling!(
        "Solemnity",
        "Damage from a source with infect has no effect on creatures or players."
    );
    ruling!(
        "Solemnity",
        "Damage from a source with wither has no effect on creatures."
    );
    let mut s = S::new(2);
    solemnity(&mut s, 1, 20, P0);
    s.creature(10, P0, "Victim", 2, 2);
    s.creature(30, P1, "Infect Lifelink", 2, 2);
    s.obj(30).chars.keywords = vec!["infect".into(), "lifelink".into()];
    s.creature(31, P1, "Wither", 2, 2);
    s.obj(31).chars.keywords = vec!["wither".into()];
    s.step(vec![
        Event::combat_damage(30, Target::Player(P0), 2),
        Event::combat_damage(31, Target::Object(10), 2),
    ]);
    let out = s.run();
    // The damage is dealt (and lifelink sees it), but has no result on its recipients.
    assert_eq!(damage_dealt(&out).len(), 2);
    assert_eq!(life(&out, P0), 20);
    assert!(!out
        .state
        .player(P0)
        .unwrap()
        .counters
        .contains_key("poison"));
    assert_eq!(counters(&out, 10, "-1/-1"), 0);
    assert_eq!(out.state.obj(10).unwrap().damage, 0);
    assert_eq!(life(&out, P1), 22);
}

#[test]
fn solemnity_and_soul_scar_mage() {
    cr!("614.17", "614.1a");
    ruling!("Solemnity", "If a replacement effect allows a player to modify or replace an event by putting counters on an artifact, creature, enchantment, or land, that player may apply that replacement effect.");
    ruling!(
        "Soul-Scar Mage",
        "Damage that can’t be prevented will be replaced with -1/-1 counters."
    );
    let mut s = S::new(2);
    solemnity(&mut s, 1, 20, P1);
    s.creature(21, P0, "Soul-Scar Mage", 1, 2);
    // "If a source you control would deal noncombat damage to a creature an opponent
    // controls, put that many -1/-1 counters on that creature instead."
    s.eff(Effect::static_ability(
        5,
        21,
        P0,
        Pattern::Damage {
            source: ObjFilter::any().controlled_by(PlayerRel::You),
            recipient: RecipientFilter::object(
                ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent),
            ),
            combat: Some(false),
        },
        Action::ReplaceWith {
            events: vec![Template::PutCounters {
                on: RecipientExpr::EventRecipient,
                counter: "-1/-1".into(),
                amount: AmountExpr::EventAmount,
            }],
        },
    ));
    s.creature(10, P1, "Victim", 3, 3);
    s.creature(11, P1, "Other Victim", 3, 3);
    s.add(
        50,
        P0,
        Zone::Stack,
        Chars {
            colors: vec![Color::Red],
            ..chars("Shock", &[Instant])
        },
    );
    s.obj(50).controller = Some(P0);
    s.step(vec![Event::damage(50, Target::Object(10), 2)]);
    // Without Solemnity's restriction a counter would be placed: the same, but damage
    // that can't be prevented is still replaced.
    s.step(vec![Event::Damage {
        source: 50,
        recipient: Target::Object(11),
        amount: 2,
        combat: false,
        preventable: false,
        produced_by: None,
    }]);
    let out = s.run();
    assert!(damage_dealt(&out).is_empty());
    assert_eq!(counters(&out, 10, "-1/-1"), 0);
    assert_eq!(out.state.obj(10).unwrap().damage, 0);
    assert_eq!(out.applied(), vec![5, 5]);
}

#[test]
fn melira_rulings() {
    cr!("614.17", "120.3b", "120.3c", "120.3f");
    ruling!(
        "Melira, Sylvok Outcast",
        "Melira doesn't remove any poison counters you already have"
    );
    ruling!("Melira, Sylvok Outcast", "abilities that check whether damage was dealt (such as lifelink or Whispering Specter's triggered ability) will still see that damage");
    ruling!(
        "Melira, Sylvok Outcast",
        "Damage dealt to planeswalkers you control causes loyalty counters to be removed from them"
    );
    let mut s = S::new(2);
    melira(&mut s, 1, 20, P0);
    s.player(P0).counters.insert("poison".into(), 4);
    s.creature(10, P0, "My Creature", 3, 3);
    s.bf(11, P0, chars("My Planeswalker", &[Planeswalker]));
    s.obj(11).counters.insert("loyalty".into(), 5);
    // An opponent's creature that gained infect after Melira, with lifelink.
    s.creature(30, P1, "Infected", 2, 2);
    s.obj(30).chars.keywords = vec!["infect".into(), "lifelink".into()];
    s.step(vec![Event::combat_damage(30, Target::Player(P0), 2)]);
    s.step(vec![Event::combat_damage(30, Target::Object(10), 2)]);
    s.step(vec![Event::combat_damage(30, Target::Object(11), 2)]);
    // Kitchen Finks' persist: "return it to the battlefield under its owner's control
    // with a -1/-1 counter on it". It returns, without the counter.
    s.add(
        12,
        P0,
        Zone::Graveyard,
        creature_chars("Kitchen Finks", 3, 2),
    );
    let Event::ZoneChange(mut z) = Event::enter(12, Zone::Graveyard, P0) else {
        unreachable!()
    };
    z.enter.counters.insert("-1/-1".into(), 1);
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 12), Zone::Battlefield);
    assert_eq!(counters(&out, 12, "-1/-1"), 0);
    assert_eq!(out.state.player(P0).unwrap().counters["poison"], 4);
    assert_eq!(life(&out, P0), 20);
    assert_eq!(counters(&out, 10, "-1/-1"), 0);
    assert_eq!(out.state.obj(10).unwrap().damage, 0);
    assert_eq!(counters(&out, 11, "loyalty"), 3);
    assert_eq!(life(&out, P1), 26);
}

#[test]
fn tatterkite_cant_have_counters_even_as_it_enters() {
    cr!("614.17", "122.6", "614.12");
    ruling!(
        "Tatterkite",
        "If Tatterkite would enter with counters on it, it enters but doesn't have those counters."
    );
    ruling!(
        "Tatterkite",
        "If Tatterkite is dealt damage by a creature with wither, that damage has no effect."
    );
    // "This creature can't have counters put on it." (a restriction of its own)
    let tatterkite = |s: &mut S, zone: Zone| {
        s.add(10, P0, zone, creature_chars("Tatterkite", 2, 1));
        s.restrict(Restriction {
            id: 1,
            name: "Tatterkite".into(),
            source: Some(10),
            controller: P0,
            origin: Origin::Static {
                self_only: true,
                zones: vec![Zone::Battlefield],
            },
            pattern: Pattern::counters(RecipientFilter::object(ObjFilter::this()), None),
        });
    };
    // Persist returns it "with a -1/-1 counter on it": it returns without.
    let mut s = S::new(2);
    tatterkite(&mut s, Zone::Graveyard);
    let Event::ZoneChange(mut z) = Event::enter(10, Zone::Graveyard, P0) else {
        unreachable!()
    };
    z.enter.counters.insert("-1/-1".into(), 1);
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(counters(&out, 10, "-1/-1"), 0);

    // On the battlefield: no counters from an effect, none from wither damage.
    let mut s = S::new(2);
    tatterkite(&mut s, Zone::Battlefield);
    s.creature(30, P1, "Wither", 2, 2);
    s.obj(30).chars.keywords = vec!["wither".into()];
    s.step(vec![Event::put_counters(Target::Object(10), "+1/+1", 1)]);
    s.step(vec![Event::combat_damage(30, Target::Object(10), 2)]);
    let out = s.run();
    assert!(out
        .state
        .obj(10)
        .unwrap()
        .counters
        .values()
        .all(|n| *n == 0));
    assert_eq!(out.state.obj(10).unwrap().damage, 0);
}

#[test]
fn counters_that_cant_be_put_as_it_enters_arent_modified() {
    cr!("614.17", "614.17c", "122.6");
    ruling!(
        "Solemnity",
        "Solemnity stops counters from being put on an artifact, creature, enchantment, or land as it enters the battlefield"
    );
    // Found by nversion-replacement-2: the reference offered Hardened Scales and Doubling
    // Season to be ordered for counters a creature would enter with under Solemnity, then
    // removed them. Those counters can't be put (an event that can't happen isn't
    // modified, 614.17c): no effect applies, nothing is asked.
    let mut s = S::new(2);
    solemnity(&mut s, 30, 20, P0);
    hardened_scales(&mut s, 1, 21, P0);
    doubling_season(&mut s, 2, 22, P0);
    s.add(11, P0, Zone::Stack, creature_chars("Hydra", 0, 0));
    s.eff(enters_with(5, 11, P0, "+1/+1", 3));
    s.step(vec![Event::resolve_permanent(11, P0)]);
    let out = s.run();
    assert!(
        out.decisions
            .iter()
            .all(|d| d.kind != DecisionKind::ApplyEffect),
        "{:?}",
        out.decisions
    );
    assert_eq!(counters(&out, 11, "+1/+1"), 0);
}

#[test]
fn one_ability_entering_tapped_with_counters_is_one_effect() {
    cr!("614.1c", "616.1", "616.1e");
    // "This creature enters tapped with two +1/+1 counters on it." (Steel Dromedary) is one
    // replacement effect (CR 614.1c: "Effects that read '[This permanent] enters with . . .'
    // ... are replacement effects"): with another effect on its entering ("Creatures your
    // opponents control enter tapped."), its controller chooses between two effects, not
    // three, and both its parts apply together.
    for first in [5, 6] {
        let mut s = S::new(2);
        s.bf(20, P1, chars("Sunwing", &[Creature]));
        s.eff(Effect::static_ability(
            6,
            20,
            P1,
            Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
            Action::EnterTapped { tapped: true },
        ));
        s.add(11, P0, Zone::Stack, creature_chars("Dromedary", 2, 2));
        s.eff(Effect::self_ability(
            5,
            11,
            P0,
            Pattern::enters(ObjFilter::this()),
            Action::All {
                actions: vec![
                    Action::EnterTapped { tapped: true },
                    Action::EnterWithCounters {
                        counter: "+1/+1".into(),
                        amount: 2,
                    },
                ],
            },
        ));
        s.step(vec![Event::resolve_permanent(11, P0)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(out.decisions.len(), 1);
        assert_eq!(out.decisions[0].chooser, P0);
        assert_eq!(out.decisions[0].options.len(), 2);
        assert_eq!(out.applications.len(), 2);
        assert!(out.state.obj(11).unwrap().tapped);
        assert_eq!(counters(&out, 11, "+1/+1"), 2);
    }
}
