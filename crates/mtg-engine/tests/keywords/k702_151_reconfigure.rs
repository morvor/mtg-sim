//! CR 702.151 Reconfigure.

use crate::common_k702_011_017::assert_supported;
use crate::common_k702_052_066::run_effect;
use crate::common_k702_140_152::*;
use mtg_engine::ability::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The two activated abilities reconfigure stands for: (attach, unattach).
fn reconfigure_uids(t: &mut TestGame, eq: ObjectId) -> (u64, u64) {
    t.g.recompute();
    let v: Vec<u64> = t
        .obj(eq)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)) && a.text == "Reconfigure")
        .map(|a| a.uid)
        .collect();
    assert_eq!(v.len(), 2);
    (v[0], v[1])
}

fn attach_with_reconfigure(t: &mut TestGame, eq: ObjectId, to: ObjectId) {
    let (attach, _) = reconfigure_uids(t, eq);
    add_mana(t, P0, ManaType::C, 2);
    t.answer_targets(P0, &[Entity::Object(to)]);
    activate_uid(t, P0, eq, attach).expect("reconfigure");
    t.resolve_all();
}

#[test]
fn reconfigure_attaches_it_to_another_creature_and_it_stops_being_a_creature() {
    cr!("702.151", "702.151a", "702.151b", "301.5c");
    assert_supported("Lizard Blades");
    ruling!(
        "Bronzeplate Boar",
        "Attaching an Equipment with reconfigure to a creature causes that Equipment to stop being a creature until it becomes unattached. It also loses any creature subtypes it had."
    );
    ruling!(
        "Bronzeplate Boar",
        "Reconfigure represents two activated abilities."
    );
    let mut t = TestGame::new(2);
    // Lizard Blades: 1/1 artifact creature — Equipment Lizard, double strike, "Equipped
    // creature has double strike." Reconfigure {2}.
    let blades = t.battlefield(P0, "Lizard Blades");
    let bears = t.battlefield(P0, "Grizzly Bears");
    assert!(t.obj(blades).is_creature());
    attach_with_reconfigure(&mut t, blades, bears);
    assert_eq!(t.obj(blades).attached_to, Some(Entity::Object(bears)));
    let o = t.obj(blades);
    assert!(!o.is_creature());
    assert!(o.is(CardType::Artifact));
    assert!(o.chars.has_subtype("Equipment"));
    assert!(!o.chars.has_subtype("Lizard"));
    assert!(t.obj(bears).chars.has_keyword(KeywordKind::DoubleStrike));
    // Unattached, it's a creature again.
    let (_, unattach) = reconfigure_uids(&mut t, blades);
    add_mana(&mut t, P0, ManaType::C, 2);
    activate_uid(&mut t, P0, blades, unattach).expect("unattach");
    t.resolve_all();
    assert_eq!(t.obj(blades).attached_to, None);
    assert!(t.obj(blades).is_creature());
    assert!(t.obj(blades).chars.has_subtype("Lizard"));
    assert!(!t.obj(bears).chars.has_keyword(KeywordKind::DoubleStrike));
}

#[test]
fn reconfigure_targets_another_creature_you_control_as_a_sorcery() {
    cr!("702.151a");
    ruling!(
        "Bronzeplate Boar",
        "An Equipment creature can never become attached to itself. If an effect tries to do this, nothing happens."
    );
    let mut t = TestGame::new(2);
    let blades = t.battlefield(P0, "Lizard Blades");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Hill Giant");
    let (attach, unattach) = reconfigure_uids(&mut t, blades);
    add_mana(&mut t, P0, ManaType::C, 2);
    let from = t.asked().len();
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.set_step(P0, Step::BeginningOfCombat);
    add_mana(&mut t, P0, ManaType::C, 2);
    assert!(!activatable(&mut t, P0, blades, attach));
    t.set_step(P0, Step::PrecombatMain);
    add_mana(&mut t, P0, ManaType::C, 2);
    assert!(activatable(&mut t, P0, blades, attach));
    // Not attached: the unattach ability can't be activated.
    assert!(!activatable(&mut t, P0, blades, unattach));
    activate_uid(&mut t, P0, blades, attach).unwrap();
    let candidates = t.asked()[from..]
        .iter()
        .find_map(|(_, d)| match d {
            mtg_engine::decision::Decision::ChooseTargets { candidates, .. } => {
                Some(candidates.clone())
            }
            _ => None,
        })
        .unwrap();
    assert!(candidates.contains(&Entity::Object(bears)));
    assert!(!candidates.contains(&Entity::Object(blades)));
    assert!(!candidates.contains(&Entity::Object(theirs)));
    // An effect trying to attach it to itself does nothing.
    t.resolve_all();
    run_effect(
        &mut t,
        Some(blades),
        P0,
        Effect::Attach {
            what: Sel::This,
            to: Sel::This,
        },
        &[],
    );
    assert_eq!(t.obj(blades).attached_to, Some(Entity::Object(bears)));
}

#[test]
fn attached_by_another_effect_it_also_stops_being_a_creature() {
    cr!("702.151b");
    ruling!(
        "Bronzeplate Boar",
        "An Equipment creature with reconfigure can be attached to creatures by effects other than its reconfigure ability, such as the activated ability of Brass Squire."
    );
    let mut t = TestGame::new(2);
    let blades = t.battlefield(P0, "Lizard Blades");
    let bears = t.battlefield(P0, "Grizzly Bears");
    // "Attach target Equipment you control to target creature you control."
    run_effect(
        &mut t,
        Some(blades),
        P0,
        Effect::Attach {
            what: Sel::This,
            to: Sel::Target(0),
        },
        &[Entity::Object(bears)],
    );
    assert_eq!(t.obj(blades).attached_to, Some(Entity::Object(bears)));
    assert!(!t.obj(blades).is_creature());
    // The equipped creature leaving makes it unattached: it's a creature again.
    run_effect(
        &mut t,
        None,
        P1,
        Effect::Destroy {
            what: Sel::Target(0),
            no_regen: false,
        },
        &[Entity::Object(bears)],
    );
    t.settle();
    assert_eq!(t.obj(blades).attached_to, None);
    assert!(t.obj(blades).is_creature());
}

#[test]
fn it_isnt_a_creature_while_attached_even_if_it_loses_its_abilities() {
    cr!("702.151b");
    ruling!(
        "Bronzeplate Boar",
        "If an Equipment with reconfigure somehow loses its abilities while it is attached, the effect causing it to not be a creature continues to apply until it becomes unattached."
    );
    let mut t = TestGame::new(2);
    let blades = t.battlefield(P0, "Lizard Blades");
    let bears = t.battlefield(P0, "Grizzly Bears");
    attach_with_reconfigure(&mut t, blades, bears);
    run_effect(
        &mut t,
        None,
        P1,
        Effect::Modify {
            what: Sel::Target(0),
            mods: vec![Modification::RemoveAllAbilities],
            duration: Duration::EndOfTurn,
        },
        &[Entity::Object(blades)],
    );
    t.settle();
    assert!(!t.obj(blades).chars.has_keyword(KeywordKind::Reconfigure));
    assert!(!t.obj(blades).is_creature());
    assert_eq!(t.obj(blades).attached_to, Some(Entity::Object(bears)));
}

#[test]
fn if_it_is_still_a_creature_after_it_becomes_attached_it_becomes_unattached() {
    cr!("702.151b", "704.5p");
    ruling!(
        "Bronzeplate Boar",
        "If a permanent with reconfigure is somehow still a creature after it becomes attached (perhaps due to an effect like that of March of the Machines), it immediately becomes unattached from the equipped creature."
    );
    let mut t = TestGame::new(2);
    let blades = t.battlefield(P0, "Lizard Blades");
    let bears = t.battlefield(P0, "Grizzly Bears");
    attach_with_reconfigure(&mut t, blades, bears);
    // Mind Transfer Protocol: "Until end of turn, target artifact or creature becomes an
    // artifact creature with base power and toughness 4/5."
    let spell = t.hand(P0, "Mind Transfer Protocol");
    add_mana(&mut t, P0, ManaType::U, 1);
    add_mana(&mut t, P0, ManaType::C, 2);
    t.cast(P0, spell).target(blades).go();
    t.resolve_all();
    assert!(t.obj(blades).is_creature());
    assert_eq!(t.obj(blades).attached_to, None);
    assert_eq!(t.pt(blades), (4, 5));
}

#[test]
fn an_equipment_isnt_tapped_or_untapped_with_the_creature() {
    cr!("702.151a");
    ruling!(
        "Bronzeplate Boar",
        "An Equipment doesn't become tapped when the permanent it's attached to becomes tapped."
    );
    ruling!(
        "Bronzeplate Boar",
        "Similarly, if an Equipment is tapped, its reconfigure abilities may still be activated and it may still become attached to creatures. Becoming attached doesn't untap it."
    );
    let mut t = TestGame::new(2);
    let blades = t.battlefield(P0, "Lizard Blades");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.objects[blades.0 as usize].tapped = true;
    attach_with_reconfigure(&mut t, blades, bears);
    assert!(t.obj(blades).tapped);
    t.g.objects[blades.0 as usize].tapped = false;
    // The Bears attack with double strike; the Equipment stays untapped.
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(bears, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 16);
    assert!(t.obj(bears).tapped);
    assert!(!t.obj(blades).tapped);
    // Unattached after combat, it could block during the opponent's turn.
    t.advance_to(P0, Step::PostcombatMain);
    let (_, unattach) = reconfigure_uids(&mut t, blades);
    add_mana(&mut t, P0, ManaType::C, 2);
    activate_uid(&mut t, P0, blades, unattach).unwrap();
    t.resolve_all();
    assert!(t.obj(blades).is_creature());
    assert!(!t.obj(blades).tapped);
}

#[test]
fn auras_that_can_enchant_only_creatures_fall_off_as_it_stops_being_a_creature() {
    cr!("702.151b", "704.5m");
    ruling!(
        "Bronzeplate Boar",
        "As soon as an Equipment creature with reconfigure stops being a creature, any Equipment and Auras with enchant creature abilities become unattached."
    );
    let mut t = TestGame::new(2);
    let blades = t.battlefield(P0, "Lizard Blades");
    let bears = t.battlefield(P0, "Grizzly Bears");
    // Holy Strength ("Enchant creature. Enchanted creature gets +1/+2.") on the Blades.
    let aura = t.hand(P0, "Holy Strength");
    add_mana(&mut t, P0, ManaType::W, 1);
    t.cast(P0, aura).target(blades).go();
    t.resolve_all();
    assert_eq!(t.pt(blades), (2, 3));
    attach_with_reconfigure(&mut t, blades, bears);
    assert!(!t.obj(blades).is_creature());
    assert!(t.in_graveyard(P0, "Holy Strength"));
}

#[test]
fn reconfigure_isnt_an_equip_ability() {
    cr!("702.151a");
    ruling!(
        "Bronzeplate Boar",
        "Although it causes an Equipment to become attached to a creature, reconfigure is not an “equip ability”"
    );
    let mut t = TestGame::new(2);
    // Bureau Headmaster: "Equip abilities you activate cost {1} less to activate."
    t.battlefield(P0, "Bureau Headmaster");
    let blades = t.battlefield(P0, "Lizard Blades");
    t.battlefield(P0, "Grizzly Bears");
    let (attach, _) = reconfigure_uids(&mut t, blades);
    add_mana(&mut t, P0, ManaType::C, 1);
    assert!(!activatable(&mut t, P0, blades, attach));
    add_mana(&mut t, P0, ManaType::C, 1);
    assert!(activatable(&mut t, P0, blades, attach));
}

/// CR 702.151b: "... causes the Equipment to stop being a creature until it becomes
/// unattached from that creature" — not only while that permanent is a creature. Attached
/// to a permanent that stops being a creature, it stays a noncreature Equipment until 704.5n
/// unattaches it at the next check of state-based actions.
///
/// Found by nversion-settle-3's review: the engine made it a creature again as soon as the
/// permanent it was attached to stopped being one.
#[test]
fn it_isnt_a_creature_until_it_becomes_unattached_from_a_permanent_that_stopped_being_one() {
    cr!("702.151b", "704.5n", "704.3");
    ruling!(
        "Lizard Blades",
        "Attaching an Equipment with reconfigure to a creature causes that Equipment to stop being a creature until it becomes unattached."
    );
    assert_supported("Ambush Commander");
    let mut t = TestGame::new(2);
    // Ambush Commander: "Forests you control are 1/1 green Elf creatures that are still
    // lands."
    let commander = t.battlefield(P0, "Ambush Commander");
    let forest = t.battlefield(P0, "Forest");
    let blades = t.battlefield(P0, "Lizard Blades");
    attach_with_reconfigure(&mut t, blades, forest);
    assert!(!t.obj(blades).is_creature());
    assert!(t.obj(forest).is_creature());
    // Lethal damage for the 2/2 Commander.
    t.g.objects[commander.0 as usize].damage = 2;
    t.g.dirty = true;
    // The check that puts the Commander into the graveyard leaves the Forest a land only,
    // the Blades still attached to it: not a creature.
    assert!(t.g.check_sbas());
    t.g.recompute();
    assert!(t.in_graveyard(P0, "Ambush Commander"));
    assert!(!t.obj(forest).is_creature());
    assert_eq!(t.obj(blades).attached_to, Some(Entity::Object(forest)));
    assert!(!t.obj(blades).is_creature(), "{}", t.dump_log());
    // The next check unattaches it from the illegal permanent: a creature again.
    assert!(t.g.check_sbas());
    t.g.recompute();
    assert_eq!(t.obj(blades).attached_to, None);
    assert!(t.obj(blades).is_creature());
    assert_eq!(t.pt(blades), (1, 1));
}

// --- Attached with it, copied, granted, and entering attached (review of rulings-oct26-2) ---

/// `p` casts the named card for `mana` (chosen targets and modes answered beforehand), and
/// it resolves with everything it causes.
fn cast(t: &mut TestGame, p: PlayerId, name: &str, mana: &[(ManaType, u32)]) -> ObjectId {
    assert_supported(name);
    let card = t.hand(p, name);
    for (ty, n) in mana {
        add_mana(t, p, *ty, *n);
    }
    t.cast(p, card).go();
    t.resolve_all();
    t.g.current(card)
}

/// Where an Equipment is and what it is: (attached to, is it a creature).
fn attached(t: &TestGame, eq: ObjectId) -> (Option<Entity>, bool) {
    (t.obj_now(eq).attached_to, t.obj_now(eq).is_creature())
}

/// "Choose target artifact you control. Each other artifact you control becomes a copy of
/// that artifact until end of turn."
fn masterful_replication(t: &mut TestGame, original: ObjectId) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    t.answer_targets(P0, &[Entity::Object(original)]);
    cast(t, P0, "Masterful Replication", &[(ManaType::U, 6)]);
}

/// CR 702.151b is about attaching an Equipment that has reconfigure. One attached without
/// it that becomes a copy of an Equipment creature with reconfigure is a creature, which
/// state-based actions unattach.
#[test]
fn an_attached_equipment_that_becomes_a_copy_of_one_with_reconfigure_is_a_creature() {
    cr!("702.151b", "704.5p", "707.2");
    interp!("reconfigure-gained-while-attached-doesnt-stop-it-being-a-creature");
    assert_supported("Gwyndala, the Progeny");
    assert_supported("Rabbit Battery");
    let mut t = TestGame::new(2);
    // "When Gwyndala enters, create a colorless Equipment artifact token named Neuroflux
    // Heirloom with "Equipped creature gets +1/+1" and equip {2}. Attach it to Gwyndala.
    // {2}: Each Equipment token you control becomes a copy of target Equipment you control
    // until end of turn."
    let gwyndala = t.enter(P0, "Gwyndala, the Progeny");
    t.resolve_all();
    let heirloom = t.named_on_battlefield("Neuroflux Heirloom")[0];
    let on_gwyndala = Some(Entity::Object(gwyndala));
    assert_eq!(attached(&t, heirloom), (on_gwyndala, false));
    assert_eq!(t.pt(gwyndala), (2, 2));
    // Rabbit Battery: a 1/1 artifact creature with haste, "Equipped creature gets +1/+1 and
    // has haste." and reconfigure {R}.
    let battery = t.battlefield(P0, "Rabbit Battery");
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, gwyndala, 0, &[Entity::Object(battery)])
        .unwrap();
    t.resolve_all();
    assert_eq!(attached(&t, heirloom), (None, true));
    assert_eq!(t.obj(heirloom).chars.name, "Rabbit Battery");
    assert_eq!((t.pt(heirloom), t.pt(gwyndala)), ((1, 1), (1, 1)));
    // Attached now, with the reconfigure it has as a copy, it stops being a creature...
    let (attach, _) = reconfigure_uids(&mut t, heirloom);
    add_mana(&mut t, P0, ManaType::R, 1);
    t.answer_targets(P0, &[Entity::Object(gwyndala)]);
    activate_uid(&mut t, P0, heirloom, attach).unwrap();
    t.resolve_all();
    assert_eq!(attached(&t, heirloom), (on_gwyndala, false));
    assert!(has_kw(&t, gwyndala, KeywordKind::Haste));
    // ...and is still attached once it's the Heirloom again.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.obj(heirloom).chars.name, "Neuroflux Heirloom");
    assert_eq!(attached(&t, heirloom), (on_gwyndala, false));
    assert_eq!(t.pt(gwyndala), (2, 2));

    // The same of an Equipment card, by another card's copy effect.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let bonesplitter = t.battlefield(P0, "Bonesplitter");
    assert!(t.g.attach(bonesplitter, Entity::Object(bears)));
    let battery = t.battlefield(P0, "Rabbit Battery");
    masterful_replication(&mut t, battery);
    assert_eq!(attached(&t, bonesplitter), (None, true));
    assert_eq!((t.pt(bonesplitter), t.pt(bears)), ((1, 1), (2, 2)));
}

/// The other way about: what attaching one that had reconfigure did lasts until it becomes
/// unattached, whatever it becomes a copy of meanwhile.
#[test]
fn attached_with_reconfigure_it_isnt_a_creature_whatever_it_becomes_a_copy_of() {
    cr!("702.151b", "707.2", "301.5c");
    ruling!(
        "Rabbit Battery",
        "If an Equipment with reconfigure somehow loses its abilities while it is attached, the effect causing it to not be a creature continues to apply until it becomes unattached."
    );
    assert_supported("Armed with Proof");
    assert_supported("Red Herring");
    let mut t = TestGame::new(2);
    // "Clues you control are Equipment in addition to their other types and have "Equipped
    // creature gets +2/+0" and equip {2}."
    t.battlefield(P0, "Armed with Proof");
    // A 2/2 Artifact Creature — Clue Fish with haste: an Equipment creature without
    // reconfigure.
    let herring = t.battlefield(P0, "Red Herring");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let battery = t.battlefield(P0, "Rabbit Battery");
    let (attach, _) = reconfigure_uids(&mut t, battery);
    add_mana(&mut t, P0, ManaType::R, 1);
    t.answer_targets(P0, &[Entity::Object(bears)]);
    activate_uid(&mut t, P0, battery, attach).unwrap();
    t.resolve_all();
    let on_bears = Some(Entity::Object(bears));
    assert_eq!(attached(&t, battery), (on_bears, false));
    masterful_replication(&mut t, herring);
    assert_eq!(t.obj(battery).chars.name, "Red Herring");
    assert!(!has_kw(&t, battery, KeywordKind::Reconfigure));
    assert_eq!(attached(&t, battery), (on_bears, false));
    assert!(!t.obj(battery).chars.has_subtype("Fish"));
    assert_eq!(t.pt(bears), (4, 2));
    // Unattached, it's the creature it's a copy of.
    t.g.unattach(battery);
    t.settle();
    assert_eq!(attached(&t, battery), (None, true));
    assert!(t.obj(battery).chars.has_subtype("Fish"));
    assert_eq!((t.pt(battery), t.pt(bears)), ((2, 2), (2, 2)));
}

/// Danitha, Benalia's Hope: "When Danitha enters, you may put an Aura or Equipment card from
/// your hand or graveyard onto the battlefield attached to Danitha." She brings the named
/// Equipment from the graveyard, with `with` under `who`'s control. The game, the Equipment
/// and Danitha.
fn danitha_brings(name: &str, with: &[(PlayerId, &str)]) -> (TestGame, ObjectId, Entity) {
    let mut t = TestGame::new(2);
    for (who, other) in with {
        assert_supported(other);
        t.battlefield(*who, other);
    }
    let eq = t.graveyard(P0, name);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(eq)]);
    let mana = [(ManaType::W, 1), (ManaType::C, 4)];
    let danitha = cast(&mut t, P0, "Danitha, Benalia's Hope", &mana);
    let eq = t.g.current(eq);
    (t, eq, Entity::Object(danitha))
}

/// As it would exist on the battlefield, attached to a creature, an Equipment with
/// reconfigure isn't a creature: effects about creatures entering don't apply to it.
#[test]
fn put_onto_the_battlefield_attached_it_doesnt_enter_as_a_creature() {
    cr!("614.12", "702.151b", "301.5c");
    interp!("reconfigure-entering-attached-isnt-a-creature-as-it-enters");
    ruling!(
        "Containment Priest",
        "Conversely, if a creature card wasn't cast and is entering the battlefield as a noncreature permanent (for example, Heliod, Sun-Crowned with insufficient devotion), it won't be exiled."
    );
    for (who, with, tapped) in [
        // "Creatures your opponents control enter tapped."
        (P1, "Authority of the Consuls", false),
        // "If a nontoken creature would enter and it wasn't cast, exile it instead."
        (P1, "Containment Priest", false),
        // "Each other creature you control enters with a number of additional +1/+1 counters
        // on it equal to this creature's power and as a Mutant in addition to its other
        // types."
        (P0, "Master Biomancer", false),
        // "Artifacts, creatures, and lands your opponents control enter tapped."
        (P1, "Kismet", true),
    ] {
        let (t, battery, danitha) = danitha_brings("Rabbit Battery", &[(who, with)]);
        assert!(t.on_battlefield(battery), "{with}");
        assert_eq!(attached(&t, battery), (Some(danitha), false), "{with}");
        assert_eq!(t.obj(battery).tapped, tapped, "{with}");
        assert_eq!(t.counters(battery, counters::PLUS1), 0, "{with}");
        assert!(!t.obj(battery).chars.has_subtype("Mutant"), "{with}");
    }
    // Nor does it enter as one for abilities that trigger on creatures entering: Soul Warden
    // ("Whenever another creature enters, you gain 1 life.") sees Danitha only.
    let (t, battery, danitha) = danitha_brings("Rabbit Battery", &[(P1, "Soul Warden")]);
    assert_eq!(attached(&t, battery), (Some(danitha), false));
    assert_eq!(t.life(P1), 21);
}

/// Nor does one that enters as a copy of an Equipment with reconfigure (Masterwork of
/// Ingenuity: "You may have this Equipment enter as a copy of any Equipment on the
/// battlefield."), which has it as it enters attached.
#[test]
fn put_onto_the_battlefield_attached_as_a_copy_it_doesnt_enter_as_a_creature() {
    cr!("614.12", "616.1c", "707.5", "702.151b");
    interp!("reconfigure-entering-attached-isnt-a-creature-as-it-enters");
    assert_supported("Masterwork of Ingenuity");
    for with in ["Authority of the Consuls", "Containment Priest"] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, with);
        let battery = t.battlefield(P1, "Rabbit Battery");
        let card = t.graveyard(P0, "Masterwork of Ingenuity");
        for chosen in [card, battery] {
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(chosen)]);
        }
        let mana = [(ManaType::W, 1), (ManaType::C, 4)];
        let danitha = cast(&mut t, P0, "Danitha, Benalia's Hope", &mana);
        let copy = t.g.current(card);
        assert_eq!(t.obj(copy).chars.name, "Rabbit Battery", "{with}");
        let on_her = Some(Entity::Object(danitha));
        assert_eq!(attached(&t, copy), (on_her, false), "{with}");
        assert!(!t.obj(copy).tapped, "{with}");
        assert!(has_kw(&t, danitha, KeywordKind::Haste), "{with}");
    }
}

/// One that can't be attached to that creature enters unattached, a creature.
#[test]
fn put_onto_the_battlefield_attached_to_what_it_cant_equip_it_enters_as_a_creature() {
    cr!("301.5e", "614.12", "702.151b");
    interp!("reconfigure-entering-attached-isnt-a-creature-as-it-enters");
    ruling!(
        "Danitha, Benalia's Hope",
        "Conversely, if you attempt to put a non-Aura Equipment onto the battlefield this way and Danitha is no longer on the battlefield or that Equipment can't legally be attached to Danitha, that Equipment will enter the battlefield unattached."
    );
    ruling!(
        "Containment Priest",
        "If a noncreature card wasn't cast and is entering the battlefield as a creature (due to an effect such as that of March of the Machines), it will be exiled."
    );
    // "All creatures have protection from red."
    let law = (P1, "Absolute Law");
    let authority = (P1, "Authority of the Consuls");
    let (t, battery, _) = danitha_brings("Rabbit Battery", &[law, authority]);
    assert_eq!(attached(&t, battery), (None, true));
    assert!(t.obj(battery).tapped);
    let (t, _, _) = danitha_brings("Rabbit Battery", &[law, (P1, "Containment Priest")]);
    assert!(t.in_exile("Rabbit Battery"));
    // March of the Machines ("Each noncreature artifact is an artifact creature with power
    // and toughness each equal to its mana value.") makes both the attached Battery and the
    // attached Bonesplitter creatures as they'd exist there.
    for name in ["Rabbit Battery", "Bonesplitter"] {
        let march = (P1, "March of the Machines");
        let (t, _, _) = danitha_brings(name, &[march, (P1, "Containment Priest")]);
        assert!(t.in_exile(name), "{name}");
    }
}

/// It's a creature card in the graveyard whatever it would be on the battlefield.
#[test]
fn grafdiggers_cage_stops_the_card_that_would_enter_attached() {
    cr!("109.2a", "614.17d", "702.151b");
    // "Creature cards in graveyards and libraries can't enter the battlefield."
    let cage = [(P1, "Grafdigger's Cage")];
    for (name, stopped) in [("Rabbit Battery", true), ("Bonesplitter", false)] {
        let (t, _, _) = danitha_brings(name, &cage);
        assert_eq!(t.in_graveyard(P0, name), stopped, "{name}");
    }
}

/// A token copy created attached to a creature isn't a creature token as it enters.
#[test]
fn a_token_copy_created_attached_to_a_creature_doesnt_enter_as_a_creature() {
    cr!("614.12", "702.151b", "111.3");
    interp!("reconfigure-entering-attached-isnt-a-creature-as-it-enters");
    assert_supported("Arna Kennerüd, Skycaptain");
    let mut t = TestGame::new(2);
    // "Creatures your opponents control enter tapped. Whenever a creature an opponent
    // controls enters, you gain 1 life."
    t.battlefield(P1, "Authority of the Consuls");
    // "Whenever a modified creature you control attacks, double the number of each kind of
    // counter on it. Then for each nontoken permanent attached to it, create a token that's a
    // copy of that permanent attached to that creature."
    let arna = t.battlefield(P0, "Arna Kennerüd, Skycaptain");
    let blades = t.battlefield(P0, "Lizard Blades");
    attach_with_reconfigure(&mut t, blades, arna);
    declare_attackers(&mut t, &[(arna, Entity::Player(P1))]);
    t.resolve_all();
    let token = t.named_on_battlefield("Lizard Blades");
    let token: Vec<_> = token.into_iter().filter(|b| *b != blades).collect();
    assert_eq!(token.len(), 1);
    assert!(t.obj(token[0]).is_token());
    let on_arna = Some(Entity::Object(arna));
    assert_eq!(attached(&t, token[0]), (on_arna, false));
    assert!(!t.obj(token[0]).tapped);
    assert_eq!(t.life(P1), 20);
}

/// Reconfigure is two activated abilities and what 702.151b says of them, so what has all
/// activated abilities of a card with reconfigure has reconfigure: an Equipment creature
/// can be attached with it (CR 301.5c), and then isn't a creature.
#[test]
fn an_equipment_creature_with_the_activated_abilities_of_one_with_reconfigure_has_it() {
    cr!("702.151a", "702.151b", "301.5c");
    ruling!(
        "Agatha's Soul Cauldron",
        "Agatha's Soul Cauldron grants only activated abilities. It doesn't grant keyword abilities (unless those keyword abilities are activated), triggered abilities, or static abilities."
    );
    assert_supported("Agatha's Soul Cauldron");
    assert_supported("Ensoul Artifact");
    let mut t = TestGame::new(2);
    // "Creatures you control with +1/+1 counters on them have all activated abilities of all
    // creature cards exiled with Agatha's Soul Cauldron. {T}: Exile target card from a
    // graveyard. When a creature card is exiled this way, put a +1/+1 counter on target
    // creature you control."
    let cauldron = t.battlefield(P0, "Agatha's Soul Cauldron");
    let blades = t.graveyard(P1, "Lizard Blades");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let bonesplitter = t.battlefield(P0, "Bonesplitter");
    // "Enchanted artifact is a creature with base power and toughness 5/5 in addition to its
    // other types."
    t.answer_targets(P0, &[Entity::Object(bonesplitter)]);
    cast(&mut t, P0, "Ensoul Artifact", &[(ManaType::U, 2)]);
    assert!(t.obj(bonesplitter).is_creature());
    let exiled = [Entity::Object(blades)];
    t.answer_targets(P0, &exiled);
    t.answer_targets(P0, &[Entity::Object(bonesplitter)]);
    t.activate(P0, cauldron, 0, &exiled).unwrap();
    t.resolve_all();
    assert_eq!(t.pt(bonesplitter), (6, 6));
    assert!(has_kw(&t, bonesplitter, KeywordKind::Reconfigure));
    assert!(!has_kw(&t, bonesplitter, KeywordKind::DoubleStrike));
    attach_with_reconfigure(&mut t, bonesplitter, bears);
    let on_bears = Some(Entity::Object(bears));
    assert_eq!(attached(&t, bonesplitter), (on_bears, false));
    // "Equipped creature gets +2/+0."
    assert_eq!(t.pt(bears), (4, 2));
}

/// Moved by an effect to another creature once it has lost reconfigure, it has become
/// unattached from the first and is a creature again, which can't stay attached.
#[test]
fn moved_to_another_creature_after_losing_reconfigure_it_is_a_creature_again() {
    cr!("702.151b", "701.3d", "704.5p");
    ruling!(
        "Lizard Blades",
        "An Equipment creature with reconfigure can be attached to creatures by effects other than its reconfigure ability, such as the activated ability of Brass Squire."
    );
    assert_supported("Brass Squire");
    assert_supported("Tamiyo's Compleation");
    for lost in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        // "{T}: Attach target Equipment you control to target creature you control."
        let squire = t.battlefield(P0, "Brass Squire");
        let blades = t.battlefield(P0, "Lizard Blades");
        attach_with_reconfigure(&mut t, blades, bears);
        if lost {
            // "When this Aura enters, tap enchanted permanent. If it's an Equipment, unattach
            // it. Enchanted permanent loses all abilities ...": the Squire's ability is
            // activated with that trigger on the stack.
            let aura = t.hand(P1, "Tamiyo's Compleation");
            add_mana(&mut t, P1, ManaType::U, 4);
            t.cast(P1, aura).target(blades).go();
            t.resolve();
            t.settle();
            assert!(!has_kw(&t, blades, KeywordKind::Reconfigure));
            let on_bears = Some(Entity::Object(bears));
            assert_eq!(attached(&t, blades), (on_bears, false));
        }
        let targets = [Entity::Object(blades), Entity::Object(giant)];
        t.activate(P0, squire, 0, &targets).unwrap();
        t.resolve();
        t.settle();
        let on_giant = Some(Entity::Object(giant));
        let expected = if lost {
            (None, true)
        } else {
            (on_giant, false)
        };
        assert_eq!(attached(&t, blades), expected, "lost its abilities: {lost}");
        assert_eq!(has_kw(&t, giant, KeywordKind::DoubleStrike), !lost);
    }
}

/// What attaching it did goes on while it phases out and in, with its creature (CR 702.26g) or
/// alone, and ends if the creature it was attached to has left by then (CR 702.26i).
#[test]
fn phasing_with_its_creature_it_stays_attached_and_isnt_a_creature() {
    cr!("702.26g", "702.26i", "702.151b");
    assert_supported("Reality Ripple");
    // "Target artifact, creature, or land phases out."
    let phase_out = |t: &mut TestGame, what: ObjectId| {
        t.answer_targets(P1, &[Entity::Object(what)]);
        cast(t, P1, "Reality Ripple", &[(ManaType::U, 2)]);
    };
    for (alone, dies) in [(false, false), (true, false), (true, true)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let blades = t.battlefield(P0, "Lizard Blades");
        attach_with_reconfigure(&mut t, blades, bears);
        phase_out(&mut t, if alone { blades } else { bears });
        assert!(t.obj(blades).phased_out);
        assert_eq!(t.obj(bears).phased_out, !alone);
        if dies {
            t.g.objects[bears.0 as usize].damage = 2;
            t.g.dirty = true;
            t.settle();
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        assert!(!t.obj(blades).phased_out);
        let expected = if dies {
            (None, true)
        } else {
            (Some(Entity::Object(bears)), false)
        };
        assert_eq!(attached(&t, blades), expected, "alone: {alone}, {dies}");
    }
}

/// Destroyed together with the creature it equips, it wasn't a creature as it left.
#[test]
fn leaving_with_its_creature_it_doesnt_die_as_a_creature() {
    cr!("702.151b", "603.10a", "700.4");
    assert_supported("Zulaport Cutthroat");
    assert_supported("Planar Cleansing");
    for is_attached in [false, true] {
        let mut t = TestGame::new(2);
        // "Whenever this creature or another creature you control dies, each opponent loses 1
        // life and you gain 1 life."
        t.battlefield(P0, "Zulaport Cutthroat");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let blades = t.battlefield(P0, "Lizard Blades");
        if is_attached {
            attach_with_reconfigure(&mut t, blades, bears);
        }
        // "Destroy all nonland permanents."
        cast(&mut t, P0, "Planar Cleansing", &[(ManaType::W, 6)]);
        assert!(t.in_graveyard(P0, "Lizard Blades"));
        // The Cutthroat and the Bears died, and the Blades if they were a creature.
        let died = if is_attached { 2 } else { 3 };
        assert_eq!(t.life(P0), 20 + died, "attached: {is_attached}");
        // In the graveyard it's a creature card.
        assert!(t.obj_now(blades).is_creature());
    }
}
