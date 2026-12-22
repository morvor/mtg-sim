//! Rulings of copy-as-it-enters effects beyond Clone's and of "can't enter the
//! battlefield": Vesuva, Body Double, Grafdigger's Cage (with Sculpting Steel and
//! Phyrexian Metamorph).

use crate::common::*;

/// Vesuva: "You may have this land enter tapped as a copy of any land on the
/// battlefield."
fn vesuva(s: &mut S, eff: EffectId, id: ObjectId, owner: PlayerId, zone: Zone) {
    s.add(id, owner, zone, chars("Vesuva", &[Land]));
    s.eff(Effect::self_ability(
        eff,
        id,
        owner,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopy {
            of: ObjFilter::typed(Land),
            optional: true,
            add_types: vec![],
            tapped: true,
        },
    ));
}

fn forest(s: &mut S, id: ObjectId, controller: PlayerId) {
    s.bf(
        id,
        controller,
        Chars {
            subtypes: vec!["Forest".into()],
            ..chars("Forest", &[Land])
        },
    );
}

#[test]
fn vesuva_declining_enters_untapped_as_itself() {
    cr!("614.1c", "616.1c");
    ruling!(
        "Vesuva",
        "If you don't choose a land on the battlefield, Vesuva enters the battlefield untapped as itself"
    );
    let mut s = S::new(2);
    vesuva(&mut s, 1, 10, P0, Zone::Hand);
    forest(&mut s, 20, P1);
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![no()]);
    let out = s.run();
    assert_eq!(
        out.decisions[0].options,
        vec![OptionValue::Object(20), OptionValue::No]
    );
    let v = out.state.obj(10).unwrap();
    assert_eq!(v.chars.name, "Vesuva");
    assert!(!v.tapped);
    assert_eq!(out.applications[0].result, "no effect");

    // No other land on the battlefield: nothing to choose, untapped as itself.
    let mut s = S::new(2);
    vesuva(&mut s, 1, 10, P0, Zone::Hand);
    s.step(vec![Event::play_land(10, P0)]);
    let out = s.run();
    assert!(out.decisions.is_empty());
    let v = out.state.obj(10).unwrap();
    assert_eq!((v.chars.name.as_str(), v.tapped), ("Vesuva", false));
}

#[test]
fn vesuva_copying_enters_tapped_as_the_copy() {
    cr!("614.1c", "707.2");
    ruling!(
        "Vesuva",
        "It doesn't copy whether a land is tapped or untapped, whether it has any counters on it"
    );
    ruling!(
        "Vesuva",
        "Any \"As [this land] enters the battlefield\" or \"[This land] enters the battlefield with\" abilities of the copied land will also work."
    );
    let mut s = S::new(2);
    vesuva(&mut s, 1, 10, P0, Zone::Hand);
    // An untapped land with counters and "This land enters with a charge counter on it."
    s.bf(20, P1, chars("Charged Land", &[Land]));
    s.obj(20).counters.insert("charge".into(), 3);
    s.eff(Effect::self_ability(
        2,
        20,
        P1,
        Pattern::enters(ObjFilter::this()),
        Action::EnterWithCounters {
            counter: "charge".into(),
            amount: 1,
        },
    ));
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![pick_object(20)]);
    let out = s.run();
    let v = out.state.obj(10).unwrap();
    assert_eq!(v.chars.name, "Charged Land");
    // Tapped by its own effect, though the original is untapped; the copied "enters
    // with" applies, the original's counters aren't copied.
    assert!(v.tapped);
    assert_eq!(v.counters.get("charge"), Some(&1));
    assert_eq!(v.abilities_from, Some(20));
    assert_eq!(out.applied(), vec![1, 2]);
}

#[test]
fn vesuva_cant_copy_a_land_entering_at_the_same_time() {
    cr!("614.12", "614.12a");
    ruling!(
        "Vesuva",
        "If Vesuva somehow enters the battlefield at the same time as another land, Vesuva can't become a copy of that land."
    );
    let mut s = S::new(2);
    vesuva(&mut s, 1, 10, P0, Zone::Graveyard);
    s.add(11, P0, Zone::Graveyard, chars("Swamp", &[Land]));
    forest(&mut s, 20, P1);
    s.step(vec![
        Event::enter(10, Zone::Graveyard, P0),
        Event::enter(11, Zone::Graveyard, P0),
    ]);
    s.script(vec![pick_object(20)]);
    let out = s.run();
    assert_eq!(
        out.decisions[0].options,
        vec![OptionValue::Object(20), OptionValue::No]
    );
    let v = out.state.obj(10).unwrap();
    assert_eq!((v.chars.name.as_str(), v.tapped), ("Forest", true));
}

#[test]
fn vesuva_under_spelunking_the_copy_comes_first() {
    cr!("616.1c", "616.1f");
    // Spelunking: "Lands you control enter untapped." Vesuva's copy effect is applied
    // first (616.1c), entering tapped as the copy; Spelunking then applies to the
    // event as modified and it enters untapped.
    let mut s = S::new(2);
    vesuva(&mut s, 1, 10, P0, Zone::Hand);
    forest(&mut s, 20, P0);
    s.bf(21, P0, chars("Spelunking", &[Enchantment]));
    s.eff(Effect::static_ability(
        2,
        21,
        P0,
        Pattern::enters(ObjFilter::typed(Land).controlled_by(PlayerRel::You)),
        Action::EnterTapped { tapped: false },
    ));
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![pick_object(20)]);
    let out = s.run();
    assert_eq!(out.applications[0].rule, "616.1c");
    let v = out.state.obj(10).unwrap();
    assert_eq!((v.chars.name.as_str(), v.tapped), ("Forest", false));
}

#[test]
fn vesuva_copying_a_land_with_its_own_copy_ability_stays_tapped() {
    cr!("616.2", "707.9e");
    // README reading 14: Vesuva copies a land that reads "You may have this land enter
    // as a copy of any land on the battlefield"; that ability then applies too (616.2)
    // and Vesuva becomes a Forest, still tapped: being tapped isn't an exception of the
    // first copy effect that the second cancels.
    let mut s = S::new(2);
    vesuva(&mut s, 1, 10, P0, Zone::Hand);
    s.bf(20, P1, chars("Shifting Land", &[Land]));
    s.eff(Effect::self_ability(
        2,
        20,
        P1,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopy {
            of: ObjFilter::typed(Land),
            optional: true,
            add_types: vec![],
            tapped: false,
        },
    ));
    forest(&mut s, 21, P1);
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![pick_object(20), pick_object(21)]);
    let out = s.run();
    assert_eq!(out.applied(), vec![1, 2]);
    let v = out.state.obj(10).unwrap();
    assert_eq!((v.chars.name.as_str(), v.tapped), ("Forest", true));
}

/// Body Double: "You may have this creature enter as a copy of any creature card in a
/// graveyard."
fn body_double(s: &mut S, eff: EffectId, id: ObjectId, owner: PlayerId, zone: Zone) {
    s.add(id, owner, zone, creature_chars("Body Double", 0, 0));
    s.eff(Effect::self_ability(
        eff,
        id,
        owner,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopy {
            of: ObjFilter {
                zone: Some(Zone::Graveyard),
                ..ObjFilter::typed(Creature)
            },
            optional: true,
            add_types: vec![],
            tapped: false,
        },
    ));
}

#[test]
fn body_double_copies_a_creature_card_in_any_graveyard() {
    cr!("614.1c", "707.2", "614.12");
    ruling!(
        "Body Double",
        "Treat Body Double as though it were the chosen card entering."
    );
    let mut s = S::new(2);
    body_double(&mut s, 1, 10, P0, Zone::Stack);
    // Candidates: creature cards in graveyards (P1's too), not a creature on the
    // battlefield, a noncreature card in a graveyard or a creature card in exile.
    s.add(30, P1, Zone::Graveyard, creature_chars("Dead Voice", 2, 2));
    s.add(31, P0, Zone::Graveyard, chars("Bolt", &[Instant]));
    s.add(32, P0, Zone::Exile, creature_chars("Exiled Bear", 2, 2));
    s.creature(33, P1, "Live Bear", 2, 2);
    s.add(34, P0, Zone::Graveyard, creature_chars("Own Bear", 2, 2));
    // The graveyard card's "As this enters, choose a color" and "This creature enters
    // with two +1/+1 counters on it" work for Body Double.
    s.eff(choose_color_on_enter(2, 30, P1));
    s.eff(Effect::self_ability(
        3,
        30,
        P1,
        Pattern::enters(ObjFilter::this()),
        Action::EnterWithCounters {
            counter: "+1/+1".into(),
            amount: 2,
        },
    ));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![
        pick_object(30),
        pick_effect(2),
        Answer::Value(OptionValue::Color(Color::Blue)),
    ]);
    let out = s.run();
    assert_eq!(
        out.decisions[0].options,
        vec![
            OptionValue::Object(30),
            OptionValue::Object(34),
            OptionValue::No
        ]
    );
    let b = out.state.obj(10).unwrap();
    assert_eq!(b.chars.name, "Dead Voice");
    assert_eq!(b.abilities_from, Some(30));
    assert_eq!(b.choices["color"], "blue");
    assert_eq!(b.counters.get("+1/+1"), Some(&2));
    // Body Double's controller chose, and the card stayed in its graveyard.
    assert_eq!(out.decisions[1].chooser, P0);
    assert_eq!(zone_of(&out, 30), Zone::Graveyard);
}

#[test]
fn body_double_copying_nothing_is_a_0_0() {
    cr!("614.1c");
    ruling!(
        "Body Double",
        "You don't have to choose a card to copy. If you don't, Body Double enters as a 0/0 creature"
    );
    let mut s = S::new(2);
    body_double(&mut s, 1, 10, P0, Zone::Stack);
    s.add(30, P1, Zone::Graveyard, creature_chars("Dead Bear", 2, 2));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![no()]);
    let out = s.run();
    let b = out.state.obj(10).unwrap();
    assert_eq!(
        (b.chars.name.as_str(), b.chars.toughness, b.abilities_from),
        ("Body Double", Some(0), None)
    );
}

#[test]
fn entering_as_a_copy_of_one_given_card_in_another_zone() {
    cr!("614.1c", "707.2");
    // "... enters as a copy of the exiled card": one object, wherever it is; a
    // mandatory copy with one candidate isn't a decision. Its copiable values are those
    // given, not the characteristics a non-copy effect gives it.
    let mut s = S::new(2);
    s.add(10, P0, Zone::Stack, creature_chars("Mimic", 0, 0));
    s.add(40, P1, Zone::Exile, creature_chars("Exiled Giant", 5, 5));
    s.obj(40).copiable = Some(creature_chars("Exiled Giant", 4, 4));
    s.eff(Effect::self_ability(
        1,
        10,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopy {
            of: ObjFilter::is(40),
            optional: false,
            add_types: vec![],
            tapped: false,
        },
    ));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    let out = s.run();
    assert!(out.decisions.is_empty());
    let m = out.state.obj(10).unwrap();
    assert_eq!(
        (m.chars.name.as_str(), m.chars.power),
        ("Exiled Giant", Some(4))
    );
    assert_eq!(zone_of(&out, 40), Zone::Exile);
}

#[test]
fn body_double_can_copy_a_card_leaving_the_graveyard_at_the_same_time() {
    cr!("614.12");
    // README reading 15: a card in a graveyard is still there as the choice is made,
    // even if it is returning to the battlefield at the same time (unlike a permanent
    // entering at the same time, which isn't on the battlefield yet).
    let mut s = S::new(2);
    body_double(&mut s, 1, 10, P0, Zone::Graveyard);
    s.add(
        30,
        P0,
        Zone::Graveyard,
        creature_chars("Fellow Zombie", 3, 3),
    );
    s.step(vec![
        Event::enter(10, Zone::Graveyard, P0),
        Event::enter(30, Zone::Graveyard, P0),
    ]);
    s.script(vec![pick_object(30)]);
    let out = s.run();
    assert_eq!(
        out.decisions[0].options,
        vec![OptionValue::Object(30), OptionValue::No]
    );
    assert_eq!(out.state.obj(10).unwrap().chars.name, "Fellow Zombie");
    assert_eq!(zone_of(&out, 30), Zone::Battlefield);
}

/// Grafdigger's Cage: "Creature cards in graveyards and libraries can't enter the
/// battlefield." `in_from_zone`: checked on the card as it is there (its ruling); else
/// on the permanent as it would exist (CR 614.17d's general wording).
fn cant_enter(s: &mut S, id: EffectId, source: ObjectId, in_from_zone: bool) {
    s.restrict(Restriction {
        id,
        name: "Grafdigger's Cage".into(),
        source: Some(source),
        controller: P1,
        origin: Origin::Static {
            self_only: false,
            zones: vec![Zone::Battlefield],
        },
        pattern: Pattern::ZoneChange {
            object: ObjFilter::typed(Creature),
            from: vec![Zone::Graveyard, Zone::Library],
            to: vec![Zone::Battlefield],
            causes: vec![],
            by: None,
            object_in_from_zone: in_from_zone,
        },
    });
}

/// "You may have this [artifact] enter as a copy of any [artifact or creature] on the
/// battlefield" (Sculpting Steel: artifacts; Phyrexian Metamorph: artifacts or
/// creatures, and it's an artifact in addition).
fn copier(s: &mut S, eff: EffectId, id: ObjectId, name: &str, creature: bool) {
    let mut c = chars(name, &[Artifact]);
    let mut of = vec![Artifact];
    let mut add = vec![];
    if creature {
        c = Chars {
            types: vec![Artifact, Creature],
            ..creature_chars(name, 0, 0)
        };
        of.push(Creature);
        add.push(Artifact);
    }
    s.add(id, P0, Zone::Graveyard, c);
    s.eff(Effect::self_ability(
        eff,
        id,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopy {
            of: ObjFilter::any().types(&of),
            optional: true,
            add_types: add,
            tapped: false,
        },
    ));
}

#[test]
fn grafdiggers_cage_looks_at_the_card_in_the_graveyard() {
    cr!("614.17", "614.17c");
    ruling!(
        "Grafdigger's Cage",
        "Look at the card as it exists in your graveyard to determine whether it can enter the battlefield."
    );
    ruling!(
        "Grafdigger's Cage",
        "Sculpting Steel can be put onto the battlefield as a copy of a creature, but Phyrexian Metamorph can't be put onto the battlefield, even if it would copy a noncreature artifact."
    );
    let mut s = S::new(2);
    s.bf(50, P1, chars("Grafdigger's Cage", &[Artifact]));
    cant_enter(&mut s, 9, 50, true);
    copier(&mut s, 1, 10, "Sculpting Steel", false);
    copier(&mut s, 2, 11, "Phyrexian Metamorph", true);
    s.bf(
        20,
        P1,
        Chars {
            types: vec![Artifact, Creature],
            ..creature_chars("Steel Golem", 3, 4)
        },
    );
    s.bf(21, P1, chars("Sol Ring", &[Artifact]));
    s.step(vec![Event::enter(10, Zone::Graveyard, P0)]);
    s.step(vec![Event::enter(11, Zone::Graveyard, P0)]);
    s.script(vec![pick_object(20), pick_object(21)]);
    let out = s.run();
    // Sculpting Steel enters as a copy of an artifact creature.
    let st = out.state.obj(10).unwrap();
    assert_eq!(st.zone, Zone::Battlefield);
    assert_eq!(st.chars.name, "Steel Golem");
    // Phyrexian Metamorph can't enter: only self-replacement effects could modify the
    // event (614.17c), so its copy effect isn't offered; it stays in the graveyard.
    assert_eq!(zone_of(&out, 11), Zone::Graveyard);
    assert_eq!(out.decisions.len(), 1);
    assert!(out.applied().iter().all(|e| *e != 2));
    assert!(out.ignored.iter().any(|i| matches!(&i.event,
        Event::ZoneChange(z) if z.object == 11 && i.reason.contains("restriction 9"))));
}

#[test]
fn grafdiggers_cage_only_from_graveyards_and_libraries() {
    cr!("614.17");
    let mut s = S::new(2);
    s.bf(50, P1, chars("Grafdigger's Cage", &[Artifact]));
    cant_enter(&mut s, 9, 50, true);
    s.add(10, P0, Zone::Library, creature_chars("Library Bear", 2, 2));
    s.add(11, P0, Zone::Hand, creature_chars("Hand Bear", 2, 2));
    s.add(12, P0, Zone::Exile, creature_chars("Exiled Bear", 2, 2));
    s.add(13, P0, Zone::Graveyard, chars("Graveyard Land", &[Land]));
    s.add(14, P1, Zone::Graveyard, creature_chars("Their Bear", 2, 2));
    s.step(vec![
        Event::enter(10, Zone::Library, P0),
        Event::enter(11, Zone::Hand, P0),
        Event::enter(12, Zone::Exile, P0),
        Event::enter(13, Zone::Graveyard, P0),
        Event::enter(14, Zone::Graveyard, P0),
    ]);
    let out = s.run();
    assert_eq!(
        [10, 11, 12, 13, 14].map(|id| zone_of(&out, id)),
        [
            Zone::Library,
            Zone::Battlefield,
            Zone::Battlefield,
            Zone::Battlefield,
            Zone::Graveyard
        ]
    );
    assert_eq!(out.state.player(P0).unwrap().library, vec![10]);
}

#[test]
fn r614_17d_cant_enter_checked_as_it_would_exist() {
    cr!("614.17d", "614.17c", "616.1c");
    // The general wording of 614.17d: the permanent as it would exist on the
    // battlefield, taking into account the replacement effects already applied
    // (README reading 19). Sculpting Steel copying a creature would be a creature: it
    // can't enter, and stays in the graveyard. Copying a noncreature artifact, it can.
    for (pick, entered) in [(20, false), (21, true)] {
        let mut s = S::new(2);
        s.bf(50, P1, chars("Creature Ban", &[Enchantment]));
        cant_enter(&mut s, 9, 50, false);
        copier(&mut s, 1, 10, "Sculpting Steel", false);
        s.bf(
            20,
            P1,
            Chars {
                types: vec![Artifact, Creature],
                ..creature_chars("Steel Golem", 3, 4)
            },
        );
        s.bf(21, P1, chars("Sol Ring", &[Artifact]));
        s.step(vec![Event::enter(10, Zone::Graveyard, P0)]);
        s.script(vec![pick_object(pick)]);
        let out = s.run();
        assert_eq!(
            zone_of(&out, 10) == Zone::Battlefield,
            entered,
            "copying {pick}"
        );
    }
    // A creature card that would enter as a noncreature (an effect the caller gives
    // as `enter.chars`) can enter.
    let mut s = S::new(2);
    s.bf(50, P1, chars("Creature Ban", &[Enchantment]));
    cant_enter(&mut s, 9, 50, false);
    s.add(10, P0, Zone::Graveyard, creature_chars("Bear", 2, 2));
    let Event::ZoneChange(mut z) = Event::enter(10, Zone::Graveyard, P0) else {
        unreachable!()
    };
    z.enter.chars = Some(chars("Bear", &[Artifact]));
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
}
