//! Rulings of "enters" replacements: Clone, Phyrexian Metamorph, Essence of the Wild,
//! Spelunking, Heart of Yavimaya, Lotus Vale, Mox Diamond, Sheltered Valley, Land
//! Equilibrium, Breeding Pool.

use crate::common::*;
use crate::cr614::breeding_pool;

/// Clone: "You may have this creature enter as a copy of any creature on the
/// battlefield."
fn clone_card(s: &mut S, eff: EffectId, id: ObjectId, owner: PlayerId, zone: Zone) {
    s.add(
        id,
        owner,
        zone,
        Chars {
            subtypes: vec!["Shapeshifter".into()],
            ..creature_chars("Clone", 0, 0)
        },
    );
    s.eff(Effect::self_ability(
        eff,
        id,
        owner,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopy {
            of: ObjFilter::typed(Creature),
            optional: true,
            add_types: vec![],
            tapped: false,
        },
    ));
}

/// Phyrexian Metamorph: "... a copy of any artifact or creature on the battlefield,
/// except it's an artifact in addition to its other types."
fn metamorph(s: &mut S, eff: EffectId, id: ObjectId, owner: PlayerId, zone: Zone) {
    s.add(
        id,
        owner,
        zone,
        Chars {
            types: vec![Artifact, Creature],
            ..creature_chars("Phyrexian Metamorph", 0, 0)
        },
    );
    s.eff(Effect::self_ability(
        eff,
        id,
        owner,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopy {
            of: ObjFilter::any().types(&[Artifact, Creature]),
            optional: true,
            add_types: vec![Artifact],
            tapped: false,
        },
    ));
}

/// Essence of the Wild: "Creatures you control enter as a copy of this creature."
fn essence(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) {
    s.bf(
        id,
        controller,
        Chars {
            subtypes: vec!["Avatar".into()],
            ..creature_chars("Essence of the Wild", 6, 6)
        },
    );
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::enters(you_creature()),
        Action::EnterAsCopy {
            of: ObjFilter::is(id),
            optional: false,
            add_types: vec![],
            tapped: false,
        },
    ));
}

#[test]
fn clone_copying_nothing() {
    cr!("614.1c", "707.2");
    ruling!("Clone", "You can choose not to copy anything. In that case, Clone enters as a 0/0 Shapeshifter creature");
    let mut s = S::new(2);
    clone_card(&mut s, 1, 10, P0, Zone::Stack);
    s.creature(20, P1, "Grizzly Bears", 2, 2);
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![no()]);
    let out = s.run();
    assert_eq!(
        out.decisions[0].options,
        vec![OptionValue::Object(20), OptionValue::No]
    );
    let c = out.state.obj(10).unwrap();
    assert_eq!(
        (c.chars.name.as_str(), c.chars.toughness),
        ("Clone", Some(0))
    );
}

#[test]
fn clone_cant_copy_a_creature_entering_at_the_same_time() {
    cr!("614.12", "614.12a");
    ruling!("Clone", "If Clone somehow enters at the same time as another creature, Clone can't become a copy of that creature.");
    ruling!(
        "Phyrexian Metamorph",
        "Phyrexian Metamorph can't become a copy of that permanent"
    );
    let mut s = S::new(2);
    clone_card(&mut s, 1, 10, P0, Zone::Graveyard);
    metamorph(&mut s, 2, 11, P0, Zone::Graveyard);
    s.add(
        12,
        P0,
        Zone::Graveyard,
        creature_chars("Also Returning", 3, 3),
    );
    s.creature(20, P1, "Already There", 2, 2);
    s.step(vec![
        Event::enter(10, Zone::Graveyard, P0),
        Event::enter(11, Zone::Graveyard, P0),
        Event::enter(12, Zone::Graveyard, P0),
    ]);
    let out = s.run();
    for d in &out.decisions {
        assert_eq!(d.options, vec![OptionValue::Object(20), OptionValue::No]);
    }
}

#[test]
fn clone_gets_the_copied_creatures_as_enters_abilities() {
    cr!("616.2", "614.12", "707.2");
    ruling!("Clone", "abilities of the chosen creature will also work");
    ruling!("Clone", "It doesn't copy whether that creature is tapped or untapped, whether it has any counters on it");
    let mut s = S::new(2);
    clone_card(&mut s, 1, 10, P0, Zone::Stack);
    // A tapped Voice of All-like creature with counters, "As this enters, choose a
    // color" and "This creature enters with a charge counter on it".
    s.creature(20, P1, "Voice", 2, 2);
    s.obj(20).tapped = true;
    s.obj(20).counters.insert("+1/+1".into(), 2);
    s.eff(choose_color_on_enter(2, 20, P1));
    s.eff(Effect::self_ability(
        3,
        20,
        P1,
        Pattern::enters(ObjFilter::this()),
        Action::EnterWithCounters {
            counter: "charge".into(),
            amount: 1,
        },
    ));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    // Its two "as enters" effects: Clone's controller orders them (616.1e).
    s.script(vec![
        pick_object(20),
        pick_effect(2),
        Answer::Value(OptionValue::Color(Color::Green)),
    ]);
    let out = s.run();
    let c = out.state.obj(10).unwrap();
    assert_eq!(c.chars.name, "Voice");
    assert_eq!(c.choices["color"], "green");
    // Its own "enters with" applies; the original's counters and tapped status don't.
    assert_eq!(c.counters.get("charge"), Some(&1));
    assert!(c.counters.get("+1/+1").is_none());
    assert!(!c.tapped);
    // Clone's controller made the choice.
    assert_eq!(out.decisions[1].chooser, P0);
    assert_eq!(out.decisions[1].kind, DecisionKind::ApplyEffect);
}

#[test]
fn clone_copying_a_copy() {
    cr!("707.2", "707.3");
    ruling!(
        "Clone",
        "then Clone enters as whatever that creature copied"
    );
    ruling!("Phyrexian Metamorph", "your Phyrexian Metamorph enters as whatever the chosen creature copied, except it's also an artifact");
    let mut s = S::new(2);
    s.creature(30, P1, "Original", 3, 3);
    s.eff(enters_tapped(5, 30, P1));
    // Creature 20 is a copy of 30 (with a +1/+1 bonus from a non-copy effect).
    s.creature(20, P1, "Original", 4, 4);
    s.obj(20).abilities_from = Some(30);
    s.obj(20).copiable = Some(creature_chars("Original", 3, 3));
    metamorph(&mut s, 1, 10, P0, Zone::Stack);
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![pick_object(20)]);
    let out = s.run();
    let m = out.state.obj(10).unwrap();
    assert_eq!(
        (m.chars.name.as_str(), m.chars.power),
        ("Original", Some(3))
    );
    assert_eq!(m.chars.types, vec![Creature, Artifact]);
    assert_eq!(m.abilities_from, Some(30));
    // The copied "enters tapped" applies.
    assert!(m.tapped);
}

#[test]
fn a_copy_has_the_copied_permanents_own_replacement() {
    cr!("707.2", "614.1a");
    // Progenitus: "If Progenitus would be put into a graveyard from anywhere, reveal
    // Progenitus and shuffle it into its owner's library instead." A Clone that is a
    // copy of it has that ability too; both are destroyed at once and each goes to its
    // owner's library (the reference puts it on top).
    let mut s = S::new(2);
    s.creature(20, P1, "Progenitus", 10, 10);
    s.eff(Effect::self_ability(
        1,
        20,
        P1,
        Pattern::to_graveyard(ObjFilter::this()),
        Action::ChangeDestination {
            to: Zone::Library,
            counters: Default::default(),
        },
    ));
    s.creature(10, P0, "Progenitus", 10, 10);
    s.obj(10).abilities_from = Some(20);
    s.step(vec![Event::destroy(20), Event::destroy(10)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 20), Zone::Library);
    assert_eq!(zone_of(&out, 10), Zone::Library);
    assert_eq!(out.state.player(P0).unwrap().library, vec![10]);
    assert_eq!(out.state.player(P1).unwrap().library, vec![20]);
}

#[test]
fn metamorph_copying_a_noncreature_artifact_or_nothing() {
    cr!("707.2", "614.1c");
    ruling!(
        "Phyrexian Metamorph",
        "If Phyrexian Metamorph copies a noncreature artifact, it is no longer a creature."
    );
    ruling!(
        "Phyrexian Metamorph",
        "simply enters as a 0/0 artifact creature"
    );
    let mut s = S::new(2);
    metamorph(&mut s, 1, 10, P0, Zone::Stack);
    s.bf(20, P1, chars("Sol Ring", &[Artifact]));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![pick_object(20)]);
    let out = s.run();
    assert_eq!(out.state.obj(10).unwrap().chars.types, vec![Artifact]);

    let mut s = S::new(2);
    metamorph(&mut s, 1, 10, P0, Zone::Stack);
    s.bf(20, P1, chars("Sol Ring", &[Artifact]));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![no()]);
    let out = s.run();
    let m = out.state.obj(10).unwrap();
    assert_eq!(
        (m.chars.types.clone(), m.chars.toughness),
        (vec![Artifact, Creature], Some(0))
    );
}

#[test]
fn essence_of_the_wild_and_clone_in_either_order() {
    cr!("616.1c", "616.1f");
    ruling!("Essence of the Wild", "No matter what order these effects are applied, the creature will be a copy of Essence of the Wild when it enters.");
    ruling!(
        "Essence of the Wild",
        "first control-changing effects (such as Gather Specimens), then copy effects"
    );
    for first in [1, 2] {
        let mut s = S::new(2);
        essence(&mut s, 1, 20, P0);
        s.creature(21, P1, "Something Else", 1, 1);
        clone_card(&mut s, 2, 10, P0, Zone::Stack);
        s.eff(enters_tapped(3, 10, P0)); // Clone's own (it has no such ability, but a non-copy rider)
        s.step(vec![Event::resolve_permanent(10, P0)]);
        s.script(vec![pick_effect(first), pick_object(21)]);
        let out = s.run();
        assert_eq!(out.decisions[0].rule, "616.1c");
        assert_eq!(
            out.state.obj(10).unwrap().chars.name,
            "Essence of the Wild",
            "first {first}"
        );
        // Its own "enters tapped" is gone with its abilities.
        assert!(!out.state.obj(10).unwrap().tapped);
    }
}

#[test]
fn essence_of_the_wild_external_effects_and_two_essences() {
    cr!("616.1c", "616.1e");
    ruling!(
        "Essence of the Wild",
        "External abilities may still affect how a creature enters."
    );
    ruling!(
        "Essence of the Wild",
        "enter as an untapped Essence of the Wild"
    );
    ruling!(
        "Essence of the Wild",
        "creatures you control will enter as a copy of the one whose copy effect you apply last"
    );
    let mut s = S::new(2);
    essence(&mut s, 1, 20, P0);
    s.creature(22, P1, "Urabrask", 4, 4);
    s.eff(Effect::static_ability(
        5,
        22,
        P1,
        Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
        Action::EnterTapped { tapped: true },
    ));
    s.add(
        10,
        P0,
        Zone::Stack,
        Chars {
            types: vec![Artifact, Creature],
            ..creature_chars("Rusted Sentinel", 3, 4)
        },
    );
    s.eff(enters_tapped(6, 10, P0));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    let out = s.run();
    let c = out.state.obj(10).unwrap();
    assert_eq!(c.chars.name, "Essence of the Wild");
    assert!(c.tapped); // Urabrask's, not its own
    assert_eq!(out.applied(), vec![1, 5]);

    // Two Essences: the one applied last wins.
    let mut s = S::new(2);
    essence(&mut s, 1, 20, P0);
    s.bf(
        21,
        P0,
        Chars {
            subtypes: vec!["Avatar".into()],
            ..creature_chars("Second Essence", 6, 6)
        },
    );
    s.eff(Effect::static_ability(
        2,
        21,
        P0,
        Pattern::enters(you_creature()),
        Action::EnterAsCopy {
            of: ObjFilter::is(21),
            optional: false,
            add_types: vec![],
            tapped: false,
        },
    ));
    s.add(10, P0, Zone::Stack, creature_chars("Bear", 2, 2));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![pick_effect(2)]);
    let out = s.run();
    assert_eq!(out.state.obj(10).unwrap().chars.name, "Essence of the Wild");
}

/// Spelunking: "Lands you control enter untapped."
fn spelunking(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId, zone: Zone) {
    s.add(id, controller, zone, chars("Spelunking", &[Enchantment]));
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::enters(ObjFilter::typed(Land).controlled_by(PlayerRel::You)),
        Action::EnterTapped { tapped: false },
    ));
}

#[test]
fn spelunking_order_with_a_lands_own_enters_tapped() {
    cr!("616.1e", "614.12");
    ruling!(
        "Spelunking",
        "you choose the order in which that ability's effect and Spelunking's effect apply"
    );
    for (first, tapped) in [(1, true), (2, false)] {
        let mut s = S::new(2);
        spelunking(&mut s, 1, 20, P0, Zone::Battlefield);
        s.add(10, P0, Zone::Hand, chars("Tapland", &[Land]));
        s.eff(enters_tapped(2, 10, P0));
        s.step(vec![Event::play_land(10, P0)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(out.state.obj(10).unwrap().tapped, tapped);
    }
    // "Put onto the battlefield tapped" by the instruction: always untapped.
    let mut s = S::new(2);
    spelunking(&mut s, 1, 20, P0, Zone::Battlefield);
    s.add(10, P0, Zone::Library, chars("Fetched", &[Land]));
    let Event::ZoneChange(mut z) = Event::enter(10, Zone::Library, P0) else {
        unreachable!()
    };
    z.enter.tapped = true;
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    assert!(!out.state.obj(10).unwrap().tapped);
    ruling!("Spelunking", "If a land you control is simply put onto the battlefield tapped without a replacement effect being applied, it always enters untapped");
}

#[test]
fn spelunking_entering_at_the_same_time() {
    cr!("614.12");
    ruling!("Spelunking", "If Spelunking would enter the battlefield at the same time a land you control would enter the battlefield tapped");
    let mut s = S::new(2);
    spelunking(&mut s, 1, 20, P0, Zone::Graveyard);
    s.add(10, P0, Zone::Graveyard, chars("Tapland", &[Land]));
    s.eff(enters_tapped(2, 10, P0));
    s.step(vec![
        Event::enter(20, Zone::Graveyard, P0),
        Event::enter(10, Zone::Graveyard, P0),
    ]);
    let out = s.run();
    assert!(out.state.obj(10).unwrap().tapped);
}

/// "If this would enter, [cost] instead. If you do, put it onto the battlefield. If you
/// don't, put it into its owner's graveyard."
fn if_you_do(
    eff: EffectId,
    id: ObjectId,
    owner: PlayerId,
    optional: bool,
    cost: Template,
) -> Effect {
    Effect::self_ability(
        eff,
        id,
        owner,
        Pattern::enters(ObjFilter::this()),
        Action::IfYouDo {
            optional,
            cost: vec![cost],
            otherwise_to: Zone::Graveyard,
        },
    )
}

pub fn heart_of_yavimaya(s: &mut S, eff: EffectId, id: ObjectId, owner: PlayerId, zone: Zone) {
    s.add(id, owner, zone, chars("Heart of Yavimaya", &[Land]));
    s.eff(if_you_do(
        eff,
        id,
        owner,
        false,
        Template::Sacrifice {
            player: PlayerExpr::You,
            filter: ObjFilter::any().subtype("Forest"),
            count: Some(1),
        },
    ));
}

pub fn forest(s: &mut S, id: ObjectId, controller: PlayerId) {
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
fn heart_of_yavimaya_however_it_enters() {
    cr!("614.1a", "609.3");
    ruling!("Heart of Yavimaya", "You have to sacrifice a forest before this card is put onto the battlefield, and no matter how it is put onto the battlefield.");
    let mut s = S::new(2);
    heart_of_yavimaya(&mut s, 1, 10, P0, Zone::Hand);
    forest(&mut s, 20, P0);
    s.step(vec![Event::play_land(10, P0)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 20), Zone::Graveyard);
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    // The Forest left before the Heart arrived.
    let order: Vec<ObjectId> = zone_changes(&out).iter().map(|z| z.object).collect();
    assert_eq!(order, vec![20, 10]);

    // Put onto the battlefield by an effect with no Forest: it goes to the graveyard.
    let mut s = S::new(2);
    heart_of_yavimaya(&mut s, 1, 10, P0, Zone::Library);
    s.step(vec![Event::enter(10, Zone::Library, P0)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Graveyard);
}

#[test]
fn lotus_vale_never_enters_without_the_sacrifice() {
    cr!("614.1a", "609.3");
    ruling!(
        "Lotus Vale",
        "If you don't sacrifice the lands, Lotus Vale never enters"
    );
    let mut s = S::new(2);
    s.add(10, P0, Zone::Hand, chars("Lotus Vale", &[Land]));
    s.eff(if_you_do(
        1,
        10,
        P0,
        false,
        Template::Sacrifice {
            player: PlayerExpr::You,
            filter: ObjFilter::typed(Land).tapped(false),
            count: Some(2),
        },
    ));
    forest(&mut s, 20, P0);
    forest(&mut s, 21, P0);
    s.obj(21).tapped = true;
    s.step(vec![Event::play_land(10, P0)]);
    let out = s.run();
    // Only one untapped land: it's sacrificed (as much as possible), and Lotus Vale goes
    // to the graveyard without entering (README reading).
    assert_eq!(zone_of(&out, 10), Zone::Graveyard);
    assert!(zone_changes(&out).iter().all(|z| z.to != Zone::Battlefield));
    assert_eq!(zone_of(&out, 20), Zone::Graveyard);

    let mut s = S::new(2);
    s.add(10, P0, Zone::Hand, chars("Lotus Vale", &[Land]));
    s.eff(if_you_do(
        1,
        10,
        P0,
        false,
        Template::Sacrifice {
            player: PlayerExpr::You,
            filter: ObjFilter::typed(Land).tapped(false),
            count: Some(2),
        },
    ));
    for id in [20, 21, 22] {
        forest(&mut s, id, P0);
    }
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![Answer::Indices(vec![0, 2])]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(
        (zone_of(&out, 20), zone_of(&out, 21), zone_of(&out, 22)),
        (Zone::Graveyard, Zone::Battlefield, Zone::Graveyard)
    );
}

pub fn mox_diamond(s: &mut S, eff: EffectId, id: ObjectId, owner: PlayerId) {
    s.add(id, owner, Zone::Stack, chars("Mox Diamond", &[Artifact]));
    s.eff(if_you_do(
        eff,
        id,
        owner,
        true,
        Template::Discard {
            player: PlayerExpr::You,
            filter: ObjFilter::typed(Land),
            count: 1,
        },
    ));
}

#[test]
fn mox_diamond_discard_or_never_enter() {
    cr!("614.1a", "608.2d");
    ruling!(
        "Mox Diamond",
        "If you don't discard a land card, Mox Diamond never enters."
    );
    // Declines: to the graveyard.
    let mut s = S::new(2);
    mox_diamond(&mut s, 1, 10, P0);
    s.add(20, P0, Zone::Hand, chars("Forest", &[Land]));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![no()]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Graveyard);
    assert_eq!(zone_of(&out, 20), Zone::Hand);
    // No land card in hand: no choice offered.
    let mut s = S::new(2);
    mox_diamond(&mut s, 1, 10, P0);
    s.add(20, P0, Zone::Hand, chars("Bolt", &[Instant]));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    let out = s.run();
    assert!(out.decisions.is_empty());
    assert_eq!(zone_of(&out, 10), Zone::Graveyard);
    // Discards (into exile under Rest in Peace: still a discard): enters.
    let mut s = S::new(2);
    mox_diamond(&mut s, 1, 10, P0);
    s.add(20, P0, Zone::Hand, chars("Forest", &[Land]));
    rest_in_peace(&mut s, 5, 30, P1);
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![yes()]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(zone_of(&out, 20), Zone::Exile);
}

fn sheltered_valley(s: &mut S, eff: EffectId, id: ObjectId, zone: Zone) {
    s.add(id, P0, zone, chars("Sheltered Valley", &[Land]));
    s.eff(Effect::self_ability(
        eff,
        id,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::Before {
            events: vec![Template::Sacrifice {
                player: PlayerExpr::You,
                filter: ObjFilter::any().named("Sheltered Valley").other(),
                count: None,
            }],
        },
    ));
}

#[test]
fn sheltered_valley_sacrifices_the_others_first() {
    cr!("614.1a");
    let mut s = S::new(2);
    sheltered_valley(&mut s, 10, 10, Zone::Battlefield);
    sheltered_valley(&mut s, 11, 11, Zone::Battlefield);
    sheltered_valley(&mut s, 12, 12, Zone::Hand);
    s.step(vec![Event::play_land(12, P0)]);
    let out = s.run();
    assert_eq!(
        (zone_of(&out, 10), zone_of(&out, 11), zone_of(&out, 12)),
        (Zone::Graveyard, Zone::Graveyard, Zone::Battlefield)
    );
    assert!(out.decisions.is_empty());
    // "Instead sacrifice ..., then put this land onto the battlefield": the others go
    // first (together), then it enters.
    let order: Vec<ObjectId> = zone_changes(&out).iter().map(|z| z.object).collect();
    assert_eq!(order, vec![10, 11, 12]);
    assert_eq!(out.groups[0].len(), 2);
}

/// Land Equilibrium: "If an opponent who controls at least as many lands as you do
/// would put a land onto the battlefield, that player instead puts that land onto the
/// battlefield then sacrifices a land of their choice."
pub fn land_equilibrium(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) {
    s.bf(id, controller, chars("Land Equilibrium", &[Enchantment]));
    s.eff(
        Effect::static_ability(
            eff,
            id,
            controller,
            Pattern::ZoneChange {
                object: ObjFilter::typed(Land),
                from: vec![],
                to: vec![Zone::Battlefield],
                causes: vec![],
                by: Some(PlayerRel::Opponent),
                object_in_from_zone: false,
            },
            Action::After {
                events: vec![Template::Sacrifice {
                    player: PlayerExpr::Mover,
                    filter: ObjFilter::typed(Land),
                    count: Some(1),
                }],
            },
        )
        .when(Condition::MoverControlsAtLeastAsManyAsYou {
            filter: ObjFilter::typed(Land),
        }),
    );
}

#[test]
fn land_equilibrium_however_and_under_whoever() {
    cr!("614.1a", "614.6");
    ruling!(
        "Land Equilibrium",
        "it doesn't matter under whose control the land enters"
    );
    ruling!("Land Equilibrium", "they may sacrifice that same land");
    let mut s = S::new(2);
    land_equilibrium(&mut s, 1, 20, P0);
    forest(&mut s, 21, P1);
    s.add(10, P1, Zone::Hand, chars("New Land", &[Land]));
    s.step(vec![Event::play_land(10, P1)]);
    s.script(vec![pick_object(10)]);
    let out = s.run();
    // The land enters, then its controller sacrifices a land: possibly that one.
    assert_eq!(
        out.decisions[0].options,
        vec![OptionValue::Object(21), OptionValue::Object(10)]
    );
    assert_eq!(zone_of(&out, 10), Zone::Graveyard);
    assert_eq!(zone_of(&out, 21), Zone::Battlefield);
    // The event was modified (a rider added), not left alone.
    assert_eq!(out.applications[0].result, "modified");

    // Put onto the battlefield under P0's control by P1 (Yavimaya Dryad-like): P1 still
    // sacrifices.
    let mut s = S::new(2);
    land_equilibrium(&mut s, 1, 20, P0);
    forest(&mut s, 21, P1);
    s.add(10, P1, Zone::Library, chars("Given Land", &[Land]));
    let Event::ZoneChange(mut z) = Event::enter(10, Zone::Library, P1) else {
        unreachable!()
    };
    z.enter.controller = Some(P0);
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    assert_eq!(out.state.obj(10).unwrap().controller, Some(P0));
    assert_eq!(zone_of(&out, 21), Zone::Graveyard);
}

#[test]
fn land_equilibrium_and_the_lands_own_replacement() {
    cr!("616.1", "616.1e", "616.1f");
    ruling!(
        "Land Equilibrium",
        "the player who will control that land chooses which replacement effect to apply"
    );
    for first in [1, 2] {
        let mut s = S::new(2);
        land_equilibrium(&mut s, 1, 20, P0);
        heart_of_yavimaya(&mut s, 2, 10, P1, Zone::Hand);
        forest(&mut s, 21, P1);
        forest(&mut s, 22, P1);
        s.step(vec![Event::play_land(10, P1)]);
        // Then: a Forest for the Heart, a land for Land Equilibrium.
        s.script(vec![pick_effect(first), pick_object(21), pick_object(22)]);
        let out = s.run();
        assert_eq!(out.decisions[0].chooser, P1);
        // Both apply whatever the order: a Forest for the Heart, then a land for Land
        // Equilibrium.
        assert_eq!(out.applications.len(), 2);
        assert_eq!(zone_of(&out, 10), Zone::Battlefield);
        let sacrificed = zone_changes(&out)
            .iter()
            .filter(|z| z.cause == Cause::Sacrifice)
            .count();
        assert_eq!(sacrificed, 2);
        // In this order: the Forest (before the Heart enters), the Heart, then the
        // land Land Equilibrium's rider sacrifices (after it entered).
        let order: Vec<ObjectId> = zone_changes(&out).iter().map(|z| z.object).collect();
        assert_eq!(order, vec![21, 10, 22], "first {first}");
    }

    // README reading 12: Land Equilibrium's condition is checked when it's applied. P0
    // controls a land and P1 one Forest. Heart of Yavimaya first: its Forest is
    // sacrificed, then P1 controls fewer lands and Land Equilibrium no longer applies.
    // Land Equilibrium first: it applies, and its rider sacrifices P1's only land left,
    // the Heart.
    for (first, heart) in [(2, Zone::Battlefield), (1, Zone::Graveyard)] {
        let mut s = S::new(2);
        land_equilibrium(&mut s, 1, 20, P0);
        forest(&mut s, 23, P0);
        heart_of_yavimaya(&mut s, 2, 10, P1, Zone::Hand);
        forest(&mut s, 21, P1);
        s.step(vec![Event::play_land(10, P1)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(zone_of(&out, 21), Zone::Graveyard);
        assert_eq!(zone_of(&out, 10), heart, "first {first}");
        assert_eq!(out.applied().contains(&1), first == 1, "first {first}");
    }
}

#[test]
fn breeding_pool_put_onto_the_battlefield_tapped() {
    cr!("614.12a", "119.4");
    ruling!("Breeding Pool", "If an effect puts this land onto the battlefield tapped, you may pay 2 life, but it still enters tapped.");
    let mut s = S::new(2);
    breeding_pool(&mut s, 1, 10, P0, Zone::Library);
    let Event::ZoneChange(mut z) = Event::enter(10, Zone::Library, P0) else {
        unreachable!()
    };
    z.enter.tapped = true;
    s.step(vec![Event::ZoneChange(z)]);
    s.script(vec![yes()]);
    let out = s.run();
    assert_eq!(life(&out, P0), 18);
    assert!(out.state.obj(10).unwrap().tapped);
    // Declining: tapped, no life paid.
    let mut s = S::new(2);
    breeding_pool(&mut s, 1, 10, P0, Zone::Hand);
    s.step(vec![Event::play_land(10, P0)]);
    s.script(vec![no()]);
    let out = s.run();
    assert_eq!(life(&out, P0), 20);
    assert!(out.state.obj(10).unwrap().tapped);
}

#[test]
fn breeding_pool_paid_by_the_player_who_will_control_it() {
    cr!("614.12", "110.2a");
    // README reading 7: P1's Breeding Pool put onto the battlefield from P1's graveyard
    // by P0 enters under P0's control, and the "you" who may pay 2 life is P0.
    let mut s = S::new(2);
    breeding_pool(&mut s, 1, 10, P1, Zone::Graveyard);
    s.step(vec![Event::enter(10, Zone::Graveyard, P0)]);
    s.script(vec![yes()]);
    let out = s.run();
    assert_eq!(out.decisions[0].chooser, P0);
    assert_eq!((life(&out, P0), life(&out, P1)), (18, 20));
    let pool = out.state.obj(10).unwrap();
    assert_eq!(pool.controller, Some(P0));
    assert!(!pool.tapped);
}

fn lotus_vale(s: &mut S, eff: EffectId, id: ObjectId) {
    s.add(id, P0, Zone::Hand, chars("Lotus Vale", &[Land]));
    s.eff(if_you_do(
        eff,
        id,
        P0,
        false,
        Template::Sacrifice {
            player: PlayerExpr::You,
            filter: ObjFilter::typed(Land).tapped(false),
            count: Some(2),
        },
    ));
}

#[test]
fn lotus_vales_entering_together_dont_share_the_lands() {
    cr!("614.13a", "614.13", "609.3");
    // Two Lotus Vales enter together. No land pays for both, and neither Vale can be
    // sacrificed for the other. Which one is paid for first is the order of the input
    // (README reading 22).
    for (first, second) in [(10, 11), (11, 10)] {
        // For each number of other untapped lands: how many Vales enter, and how many of
        // those lands are sacrificed (as many as possible, README reading 4).
        for (lands, enter, gone) in [(2, 1, 2), (3, 1, 3), (4, 2, 4), (5, 2, 4)] {
            let mut s = S::new(2);
            lotus_vale(&mut s, 1, 10);
            lotus_vale(&mut s, 2, 11);
            let others: Vec<ObjectId> = (20..20 + lands).collect();
            for id in &others {
                forest(&mut s, *id, P0);
            }
            s.step(vec![
                Event::enter(first, Zone::Hand, P0),
                Event::enter(second, Zone::Hand, P0),
            ]);
            let out = s.run();
            assert_eq!(zone_of(&out, first), Zone::Battlefield, "{lands}");
            assert_eq!(
                zone_of(&out, second),
                [Zone::Graveyard, Zone::Battlefield][usize::from(enter == 2)],
                "{lands}"
            );
            let sacrificed = |out: &Outcome| -> Vec<ObjectId> {
                let mut v: Vec<ObjectId> = zone_changes(out)
                    .iter()
                    .filter(|z| z.cause == Cause::Sacrifice)
                    .map(|z| z.object)
                    .collect();
                v.sort();
                v
            };
            let paid = sacrificed(&out);
            assert_eq!(paid.len(), gone, "{lands}");
            assert!(paid.iter().all(|o| others.contains(o)), "{paid:?}");
            // Neither Vale is ever offered.
            for d in &out.decisions {
                for v in [10, 11] {
                    assert!(!d.options.contains(&OptionValue::Object(v)));
                }
            }
        }
    }
}

#[test]
fn sheltered_valleys_entering_together_both_enter() {
    cr!("614.12", "614.13", "110.1");
    // Two Sheltered Valleys enter together: neither is a permanent as the other's effect has
    // its controller sacrifice "each other permanent named Sheltered Valley you control".
    // One that was already there is sacrificed (once), and both enter.
    for there in [false, true] {
        let mut s = S::new(2);
        for (eff, id, zone) in [
            (1, 10, Zone::Hand),
            (2, 11, Zone::Hand),
            (
                3,
                12,
                if there {
                    Zone::Battlefield
                } else {
                    Zone::Exile
                },
            ),
        ] {
            sheltered_valley(&mut s, eff, id, zone);
        }
        s.step(vec![
            Event::enter(10, Zone::Hand, P0),
            Event::enter(11, Zone::Hand, P0),
        ]);
        let out = s.run();
        assert_eq!(zone_of(&out, 10), Zone::Battlefield);
        assert_eq!(zone_of(&out, 11), Zone::Battlefield);
        assert_eq!(
            zone_of(&out, 12),
            if there { Zone::Graveyard } else { Zone::Exile }
        );
        assert_eq!(zone_changes(&out).len(), 2 + usize::from(there));
    }
}
