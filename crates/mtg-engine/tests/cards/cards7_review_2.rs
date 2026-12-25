//! Cards of the autumn 2026 sets whose rendered text couldn't be matched with their Oracle
//! text (work item cards7-review, part 2): what they do, with their rulings, and a fault the
//! reading found: a triggered ability of an artifact spell counted as a spell for "can't be
//! the target of abilities from artifact sources" and "... of spells".

use mtg_engine::card::CardDef;
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{counters, CardType, Supertype, TypeLine};
use mtg_engine::*;
use std::sync::{Arc, Mutex};

fn named(t: &TestGame, name: &str) -> usize {
    t.named_on_battlefield(name).len()
}

/// Casting a spell for an alternative cost another object's ability offers.
const FOR_0: mtg_engine::object::CastMethod =
    mtg_engine::object::CastMethod::Alternative(mtg_engine::kw::offered_costs::OFFERED_ALT_COST);

/// Permanents with `sub` on the battlefield under `p`'s control.
fn of_type(t: &TestGame, p: PlayerId, sub: &str) -> Vec<ObjectId> {
    t.g.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = t.g.obj(*id);
            o.controller == p && o.chars.has_subtype(sub)
        })
        .collect()
}

fn set_counters(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.objects[id.0 as usize].counters.insert(kind.into(), n);
    t.g.recompute();
}

fn color(t: &mut TestGame, p: PlayerId, index: usize) {
    t.answer(p, DecisionKind::Option, Answer::Index(index));
}

/// Answers as scripted, noting how many permanents of `kind` there are each time a color is
/// asked for.
struct ColorWatch {
    inner: ScriptedAgent,
    kind: &'static str,
    seen: Arc<Mutex<Vec<usize>>>,
}

impl Agent for ColorWatch {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        if matches!(d, Decision::ChooseOption { prompt, .. } if prompt == "Choose a color") {
            let n = g
                .battlefield
                .iter()
                .filter(|id| g.obj(**id).chars.has_subtype(self.kind))
                .count();
            self.seen.lock().unwrap().push(n);
        }
        self.inner.decide(g, p, d)
    }
}

fn watch_colors(t: &mut TestGame, p: PlayerId, kind: &'static str) -> Arc<Mutex<Vec<usize>>> {
    let seen = Arc::new(Mutex::new(vec![]));
    let inner = ScriptedAgent {
        player: p,
        script: t.script.clone(),
    };
    t.g.set_agent(
        p,
        Box::new(ColorWatch {
            inner,
            kind,
            seen: seen.clone(),
        }),
    );
    seen
}

/// A sorcery with this text, compiled as a card's is.
fn sorcery(name: &str, text: &str) -> CardDef {
    use mtg_engine::oracle::{compile, CompileContext};
    let tl = TypeLine::parse("Sorcery");
    let compiled = compile(
        text,
        &CompileContext {
            card_name: name,
            full_name: name,
            type_line: &tl,
            layout: mtg_engine::card::Layout::Normal,
            face_index: 0,
            keywords: &[],
            power: None,
            toughness: None,
        },
    );
    assert!(compiled.unsupported.is_empty(), "{text}");
    CardDef::custom(mtg_engine::object::Characteristics {
        name: name.into(),
        mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
        card_types: tl.card_types,
        abilities: compiled.abilities,
        rules_text: text.into(),
        ..Default::default()
    })
}

// --- Which permanents "Officers, ..., and Spacecraft creatures" are ---------------------

#[test]
fn kirk_pumps_only_creatures() {
    cr!("109.2", "722.2");
    let mut t = TestGame::new(2);
    let kirk = t.battlefield(P0, "Kirk, Man of Action");
    let ship = t.battlefield(P0, "U.S.S. Voyager, Lone Wanderer");
    let officer = t.battlefield(P0, "Beckett Mariner, Impetuous Ensign");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Beckett Mariner, Impetuous Ensign");
    // A Spacecraft that isn't a creature isn't a "Spacecraft creature".
    t.g.recompute();
    assert!(!t.g.obj(ship).chars.is(CardType::Creature));
    assert_eq!(t.pt(kirk), (3, 3), "other creatures");
    assert_eq!(t.pt(officer), (4, 3));
    assert_eq!(t.pt(bears), (2, 2));
    assert_eq!(t.pt(theirs), (2, 1));
    // As a creature it is.
    set_counters(&mut t, ship, counters::CHARGE, 8);
    assert_eq!(t.pt(ship), (5, 5));
}

#[test]
fn a_spacecraft_creature_in_a_list_is_a_spacecraft_that_is_a_creature() {
    // Kirk's list, in an instruction that a Spacecraft that isn't a creature would show
    // (its power and toughness can't: it has none).
    cr!("109.2", "205.3g", "722.2");
    let mut t = TestGame::new(2);
    let ship = t.battlefield(P1, "U.S.S. Voyager, Lone Wanderer");
    let flying = t.battlefield(P1, "U.S.S. Prometheus, Prototype");
    set_counters(&mut t, flying, counters::CHARGE, 12);
    let officer = t.battlefield(P1, "Beckett Mariner, Impetuous Ensign");
    let bears = t.battlefield(P1, "Grizzly Bears");
    assert!(!t.g.obj(ship).chars.is(CardType::Creature));
    assert!(t.g.obj(flying).chars.is(CardType::Creature));
    let s = t.custom(
        P0,
        sorcery(
            "Ground the Fleet",
            "Destroy all Officers, Pilots, and Spacecraft creatures.",
        ),
        Zone::Hand(P0),
    );
    t.cast(P0, s).go();
    t.resolve_all();
    assert!(!t.on_battlefield(officer), "{}", t.dump_log());
    assert!(!t.on_battlefield(flying));
    assert!(t.on_battlefield(bears));
    assert!(t.on_battlefield(ship), "no creature");
}

// --- "abilities from artifact sources" --------------------------------------------------

#[test]
fn species_8472_cant_be_the_target_of_an_artifact_spells_ability() {
    // Cityscape Leveler is an artifact spell with "When you cast this spell ..., destroy up
    // to one target nonland permanent." The trigger is an ability from an artifact source.
    cr!("113.7a", "113.3c", "115.1");
    let mut t = TestGame::new(2);
    let species = t.battlefield(P0, "Species 8472");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 8);
    let leveler = t.hand(P1, "Cityscape Leveler");
    t.cast(P1, leveler).go();
    t.settle();
    let candidates: Vec<Entity> = t
        .asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates),
            _ => None,
        })
        .next_back()
        .expect("the trigger's target");
    assert!(candidates.contains(&Entity::Object(bears)));
    assert!(!candidates.contains(&Entity::Object(species)));
    // Its own controller's artifact sources may target it.
    let mut t = TestGame::new(2);
    let species = t.battlefield(P0, "Species 8472");
    t.lands(P0, "Mountain", 8);
    let leveler = t.hand(P0, "Cityscape Leveler");
    t.answer_targets(P0, &[Entity::Object(species)]);
    t.cast(P0, leveler).go();
    t.resolve_all();
    assert!(!t.on_battlefield(species), "{}", t.dump_log());
}

/// The candidates `p` was last given for a target.
fn last_candidates(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseTargets { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .next_back()
        .expect("a target")
}

#[test]
fn an_artifact_spell_can_target_species_8472_but_no_artifacts_ability_can() {
    cr!("112.1", "113.7", "113.7a", "115.1");
    // With Encroaching Mycosynth, P1's Aura spell is an artifact spell, not an ability.
    let mut t = TestGame::new(2);
    let species = t.battlefield(P0, "Species 8472");
    let warded = t.battlefield(P0, "Grizzly Bears");
    let ward = t.battlefield(P0, "Artifact Ward");
    t.g.attach(ward, Entity::Object(warded));
    t.battlefield(P1, "Encroaching Mycosynth");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Plains", 4);
    for creature in [species, warded] {
        let pacifism = t.hand(P1, "Pacifism");
        let spell = t.cast(P1, pacifism).target(creature).go();
        assert!(t.g.obj(spell).chars.is(CardType::Artifact));
        t.resolve_all();
        let aura = t.named_on_battlefield("Pacifism");
        assert!(
            aura.iter()
                .any(|a| t.g.obj(*a).attached_to == Some(Entity::Object(creature))),
            "{}",
            t.dump_log()
        );
    }
    // The ability of an artifact on the battlefield, and of an artifact card in a hand
    // (channel: Twinshot Sniper is in the graveyard by then).
    t.lands(P1, "Mountain", 7);
    let rod = t.battlefield(P1, "Rod of Ruin");
    let sniper = t.hand(P1, "Twinshot Sniper");
    let giant = t.battlefield(P0, "Hill Giant");
    for source in [rod, sniper] {
        t.activate(P1, source, 0, &[Entity::Object(giant)]).unwrap();
        let c = last_candidates(&t, P1);
        assert!(c.contains(&Entity::Object(giant)));
        assert!(!c.contains(&Entity::Object(species)), "{source:?}");
        assert!(!c.contains(&Entity::Object(warded)), "{source:?}");
    }
    t.resolve_all();
    assert!(!t.on_battlefield(giant), "{}", t.dump_log());
    // Dense Foliage is about spells: neither ability is one, wherever its source is.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dense Foliage");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 2);
    let sniper = t.hand(P1, "Twinshot Sniper");
    t.activate(P1, sniper, 0, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(bears), "{}", t.dump_log());
}

#[test]
fn a_restriction_about_spells_doesnt_stop_a_spells_triggered_ability() {
    // "Creatures can't be the targets of spells." The trigger isn't a spell (CR 112.1).
    cr!("112.1", "113.3c", "113.7a");
    let mut t = TestGame::new(2);
    let foliage = t.battlefield(P0, "Dense Foliage");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 9);
    let leveler = t.hand(P1, "Cityscape Leveler");
    t.answer_targets(P1, &[Entity::Object(bears)]);
    t.cast(P1, leveler).go();
    t.resolve_all();
    assert!(t.on_battlefield(foliage));
    assert!(!t.on_battlefield(bears), "{}", t.dump_log());
    // A spell can't.
    let bears = t.battlefield(P0, "Grizzly Bears");
    let slash = t.hand(P1, "Flame Slash");
    assert!(t.cast(P1, slash).target(bears).try_go().is_err());
}

#[test]
fn an_ability_is_no_spell_after_its_source_left_the_stack_nor_is_its_copy() {
    // "Creatures can't be the targets of spells." The spell is countered while its trigger
    // waits; as the trigger resolves, its source's last known information says "spell on
    // the stack", but what targets is still an ability.
    cr!("113.7a", "608.2b", "707.10", "707.10c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dense Foliage");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let species = t.battlefield(P0, "Species 8472");
    t.lands(P0, "Island", 2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 10);
    let resonator = t.battlefield(P1, "Strionic Resonator");
    let leveler = t.hand(P1, "Cityscape Leveler");
    t.answer_targets(P1, &[Entity::Object(bears)]);
    let spell = t.cast(P1, leveler).go();
    t.settle();
    let trigger = *t.g.stack.last().unwrap();
    assert_ne!(trigger, spell);
    // The copy may target what the trigger could, and no more.
    t.activate(P1, resonator, 0, &[Entity::Object(trigger)])
        .unwrap();
    t.answer_yes(P1, true);
    t.answer_targets(P1, &[Entity::Object(giant)]);
    t.resolve();
    let c = last_candidates(&t, P1);
    assert!(c.contains(&Entity::Object(giant)), "{}", t.dump_log());
    assert!(!c.contains(&Entity::Object(bears)), "asked for a new one");
    assert!(!c.contains(&Entity::Object(species)));
    let counterspell = t.hand(P0, "Counterspell");
    t.g.turn.priority = Some(P0);
    t.cast(P0, counterspell).target(spell).go();
    t.resolve();
    assert!(t.in_graveyard(P1, "Cityscape Leveler"));
    assert!(t.on_battlefield(bears) && t.on_battlefield(giant));
    t.resolve_all();
    assert!(!t.on_battlefield(bears), "{}", t.dump_log());
    assert!(!t.on_battlefield(giant), "{}", t.dump_log());
    assert!(t.on_battlefield(species));
}

#[test]
fn no_card_that_names_spells_stops_a_spells_triggered_ability() {
    cr!("112.1", "113.3c", "113.7a");
    ruling!(
        "Bartel Runeaxe",
        "Bartel Runeaxe can be targeted by the abilities of enchantments, including Auras."
    );
    ruling!(
        "Tetsuo Umezawa",
        "Tetsuo Umezawa can be targeted by abilities from Auras."
    );
    // The Beast is a black and red spell with "When you cast this spell, gain control of
    // target creature"; Supernatural Rescue an Aura spell with "When you cast this spell,
    // tap up to two target creatures you don't control."
    let beast = ("The Beast, Deathless Prince", "Swamp", "Mountain");
    let rescue = ("Supernatural Rescue", "Plains", "Plains");
    for (creature, enchantment, (spell, land, other), stopped) in [
        ("Fiendslayer Paladin", None, beast, "Terminate"),
        ("Karplusan Strider", None, beast, "Doom Blade"),
        ("Lurker", None, beast, "Swords to Plowshares"),
        (
            "Grizzly Bears",
            Some("Anti-Magic Aura"),
            beast,
            "Swords to Plowshares",
        ),
        ("Bartel Runeaxe", None, rescue, "Pacifism"),
        ("Tetsuo Umezawa", None, rescue, "Pacifism"),
    ] {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, creature);
        if let Some(e) = enchantment {
            let e = t.battlefield(P0, e);
            t.g.attach(e, Entity::Object(c));
        }
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, land, 3);
        t.lands(P1, other, 3);
        let mine = t.battlefield(P1, "Hill Giant");
        let s = t.hand(P1, spell);
        t.answer_targets(P1, &[Entity::Object(c)]);
        if spell == rescue.0 {
            t.clear_answers();
            t.answer_targets(P1, &[Entity::Object(mine)]);
            t.answer_targets(P1, &[Entity::Object(c)]);
        }
        t.cast(P1, s).go();
        t.settle();
        assert!(
            last_candidates(&t, P1).contains(&Entity::Object(c)),
            "{creature}: {}",
            t.dump_log()
        );
        t.resolve_all();
        let o = t.obj_now(c);
        assert!(
            if spell == beast.0 {
                o.controller == P1
            } else {
                o.tapped
            },
            "{creature}: {}",
            t.dump_log()
        );
        // A spell of the kind the card names can't target it (P0 has it again).
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, creature);
        if let Some(e) = enchantment {
            let e = t.battlefield(P0, e);
            t.g.attach(e, Entity::Object(c));
        }
        t.set_step(P1, Step::PrecombatMain);
        for l in ["Swamp", "Mountain", "Plains"] {
            t.lands(P1, l, 2);
        }
        let s = t.hand(P1, stopped);
        assert!(
            t.cast(P1, s).target(c).try_go().is_err(),
            "{creature} {stopped}"
        );
        let giant = t.battlefield(P0, "Hill Giant");
        assert!(t.cast(P1, s).target(giant).try_go().is_ok(), "{stopped}");
    }
}

#[test]
fn autumns_veil_and_display_of_dominance_stop_spells_not_abilities_of_spells() {
    cr!("112.1", "113.3c", "701.6a");
    ruling!(
        "Autumn's Veil",
        "After it resolves, spells you control may be countered by abilities from blue or black sources, and creatures you control may be targeted by abilities from blue or black sources."
    );
    ruling!(
        "Display of Dominance",
        "Permanents you control may be the targets of abilities from blue or black sources controlled by your opponents."
    );
    for (protection, land) in [
        ("Autumn's Veil", "Forest"),
        ("Display of Dominance", "Forest"),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, land, 2);
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Swamp", 4);
        t.lands(P1, "Mountain", 2);
        t.g.turn.priority = Some(P0);
        let veil = t.hand(P0, protection);
        if protection == "Autumn's Veil" {
            t.cast(P0, veil).go();
        } else {
            t.cast(P0, veil).modes(&[1]).go();
        }
        t.resolve_all();
        t.set_step(P1, Step::PrecombatMain);
        // A black spell can't target the Bears; the ability of a black spell can.
        let blade = t.hand(P1, "Doom Blade");
        assert!(t.cast(P1, blade).target(bears).try_go().is_err());
        let beast = t.hand(P1, "The Beast, Deathless Prince");
        t.answer_targets(P1, &[Entity::Object(bears)]);
        t.cast(P1, beast).go();
        t.resolve_all();
        assert_eq!(t.g.obj(bears).controller, P1, "{}", t.dump_log());
    }
    // "Spells you control can't be countered by blue or black spells this turn": the
    // ability of a blue card counters one, Counterspell doesn't. (Hope-Ender Coatl has no
    // color; Mystic Snake's ability is that of a green and blue permanent.)
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 5);
    t.lands(P1, "Island", 6);
    let veil = t.hand(P0, "Autumn's Veil");
    t.cast(P0, veil).go();
    t.resolve_all();
    let first = t.hand(P0, "Grizzly Bears");
    let spell = t.cast(P0, first).go();
    let counterspell = t.hand(P1, "Counterspell");
    t.g.turn.priority = Some(P1);
    t.cast(P1, counterspell).target(spell).go();
    t.resolve_all();
    assert_eq!(named(&t, "Grizzly Bears"), 1, "{}", t.dump_log());
    let second = t.hand(P0, "Runeclaw Bear");
    let spell = t.cast(P0, second).go();
    t.lands(P1, "Forest", 1);
    let snake = t.hand(P1, "Mystic Snake");
    t.g.turn.priority = Some(P1);
    t.answer_targets(P1, &[Entity::Object(spell)]);
    t.cast(P1, snake).go();
    t.resolve_all();
    assert_eq!(named(&t, "Runeclaw Bear"), 0, "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Runeclaw Bear"));
}

#[test]
fn what_a_spells_trigger_targets_became_the_target_of_an_ability() {
    // The same distinction in trigger conditions. Labyrinth Guardian: "When ~ becomes the
    // target of a spell, sacrifice it."; Loki: "Whenever a player or permanent becomes the
    // target of an ability you control, draw a card."; Supernatural Rescue: "When you cast
    // this spell, tap up to two target creatures you don't control."
    cr!("112.1", "113.3c", "603.2");
    let mut t = TestGame::new(2);
    let guardian = t.battlefield(P0, "Labyrinth Guardian");
    let loki = t.battlefield(P1, "Loki, God of Mischief");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Plains", 7);
    let strength = t.hand(P1, "Holy Strength");
    t.cast(P1, strength).target(loki).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P1), 0, "a spell is no ability");
    let rescue = t.hand(P1, "Supernatural Rescue");
    t.answer_targets(P1, &[Entity::Object(loki)]);
    t.answer_targets(P1, &[Entity::Object(guardian)]);
    t.cast(P1, rescue).go();
    t.resolve_all();
    assert!(t.on_battlefield(guardian), "{}", t.dump_log());
    assert!(t.g.obj(guardian).tapped);
    assert_eq!(t.hand_size(P1), 1);
    let pacifism = t.hand(P1, "Pacifism");
    t.cast(P1, pacifism).target(guardian).go();
    t.resolve_all();
    assert!(!t.on_battlefield(guardian), "a spell");
}

#[test]
fn protection_is_about_the_source_of_an_ability_also_on_the_stack() {
    // Unlike "can't be the target of spells", "protection from [spells that are one or more
    // colors]" also stops the abilities of such a source: Supernatural Rescue's trigger is
    // the ability of a white spell.
    cr!("702.16b", "113.7", "113.7a");
    ruling!(
        "Emrakul, the Aeons Torn",
        "triggered abilities of permanents entering the battlefield (such as that of Banishing Light) can target it"
    );
    let mut t = TestGame::new(2);
    let emrakul = t.battlefield(P0, "Emrakul, the Aeons Torn");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let mine = t.battlefield(P1, "Hill Giant");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Plains", 7);
    let rescue = t.hand(P1, "Supernatural Rescue");
    t.answer_targets(P1, &[Entity::Object(mine)]);
    t.cast(P1, rescue).go();
    t.settle();
    let c = last_candidates(&t, P1);
    assert!(c.contains(&Entity::Object(bears)), "{}", t.dump_log());
    assert!(!c.contains(&Entity::Object(emrakul)));
    t.resolve_all();
    let light = t.hand(P1, "Banishing Light");
    t.answer_targets(P1, &[Entity::Object(emrakul)]);
    t.cast(P1, light).go();
    t.resolve_all();
    assert!(t.in_exile("Emrakul, the Aeons Torn"), "{}", t.dump_log());
}

#[test]
fn ulamogs_trigger_can_target_spectral_shields_creature_but_not_shanna() {
    cr!("112.1", "113.3c", "113.7a");
    ruling!(
        "Spectral Shield",
        "The enchanted creature can still be the target of abilities."
    );
    ruling!(
        "Shanna, Sisay's Legacy",
        "Spells your opponents control can target Shanna."
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let shield = t.battlefield(P0, "Spectral Shield");
    t.g.attach(shield, Entity::Object(bears));
    let shanna = t.battlefield(P0, "Shanna, Sisay's Legacy");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 12);
    let ulamog = t.hand(P1, "Ulamog, the Infinite Gyre");
    t.answer_targets(P1, &[Entity::Object(bears)]);
    t.cast(P1, ulamog).go();
    t.settle();
    let candidates: Vec<Entity> = t
        .asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates),
            _ => None,
        })
        .next_back()
        .expect("the trigger's target");
    assert!(candidates.contains(&Entity::Object(bears)));
    assert!(!candidates.contains(&Entity::Object(shanna)));
    t.resolve_all();
    assert!(!t.on_battlefield(bears), "{}", t.dump_log());
    // A spell can target Shanna.
    let slash = t.hand(P1, "Flame Slash");
    assert!(t.cast(P1, slash).target(shanna).try_go().is_ok());
}

// --- Triggers and counters ----------------------------------------------------------------

#[test]
fn beckett_mariner_removes_all_three_and_deals_damage() {
    cr!("608.2c", "122.1");
    let mut t = TestGame::new(3);
    let m = t.battlefield(P0, "Beckett Mariner, Impetuous Ensign");
    for n in 1..=3 {
        t.g.tap(m);
        t.resolve_all();
        assert_eq!(t.counters(m, "promotion"), if n < 3 { n } else { 0 });
        assert_eq!(t.life(P1), if n < 3 { 20 } else { 18 }, "{}", t.dump_log());
        t.g.untap(m);
    }
    assert_eq!((t.life(P0), t.life(P2)), (20, 18));
}

#[test]
fn brad_boimler_adds_one_counter_of_each_kind_for_each_resolution() {
    cr!("614.1a", "122.6");
    ruling!(
        "Brad Boimler, Eager Ensign",
        "has resolved twice this turn, the number of counters put on a permanent you control is increased by two"
    );
    ruling!(
        "Brad Boimler, Eager Ensign",
        "it enters with that many counters plus one of each of those kinds of counters instead"
    );
    let mut t = TestGame::new(2);
    let brad = t.battlefield(P0, "Brad Boimler, Eager Ensign");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let put = |t: &mut TestGame, id: ObjectId, n: u32| {
        t.g.add_counters(Entity::Object(id), counters::PLUS1, n, None);
        t.settle();
        t.counters(id, counters::PLUS1)
    };
    assert_eq!(put(&mut t, bears, 1), 1);
    t.g.tap(brad);
    t.resolve_all();
    assert_eq!(put(&mut t, bears, 1), 1 + 2);
    assert_eq!(put(&mut t, theirs, 1), 1, "a permanent you control");
    // Triskelion enters with three +1/+1 counters.
    let triskelion = t.enter(P0, "Triskelion");
    assert_eq!(t.counters(triskelion, counters::PLUS1), 4);
    t.g.untap(brad);
    t.g.tap(brad);
    t.resolve_all();
    assert_eq!(put(&mut t, bears, 1), 3 + 3);
    // Only this turn.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(put(&mut t, bears, 1), 7);
}

#[test]
fn conquest_mission_creates_two_tokens_from_the_sixth_counter_on() {
    cr!("608.2c", "111.1");
    let mut t = TestGame::new(2);
    let quest = t.battlefield(P0, "Conquest Mission");
    set_counters(&mut t, quest, "quest", 4);
    t.enter(P0, "Sol Ring");
    t.resolve_all();
    assert_eq!(
        (t.counters(quest, "quest"), of_type(&t, P0, "Borg").len()),
        (5, 1)
    );
    // The Borg tokens are artifacts, but tokens.
    t.enter(P0, "Sol Ring");
    t.resolve_all();
    assert_eq!(
        (t.counters(quest, "quest"), of_type(&t, P0, "Borg").len()),
        (6, 3)
    );
}

#[test]
fn conquest_mission_gone_uses_the_counters_it_had() {
    cr!("608.2h");
    ruling!(
        "Conquest Mission",
        "use the number of quest counters it had on it before it left the battlefield"
    );
    for (had, tokens) in [(5, 1), (6, 2)] {
        let mut t = TestGame::new(2);
        let quest = t.battlefield(P0, "Conquest Mission");
        set_counters(&mut t, quest, "quest", had);
        t.enter(P0, "Sol Ring");
        t.settle();
        t.g.destroy(quest, None);
        t.resolve_all();
        assert_eq!(of_type(&t, P0, "Borg").len(), tokens, "{}", t.dump_log());
    }
}

#[test]
fn jett_reno_checks_her_power_as_she_last_was() {
    cr!("608.2h", "701.25a");
    ruling!(
        "Jett Reno, Problem Solver",
        "use her power as she last existed on the battlefield to determine whether to draw a card or surveil 1"
    );
    // (+1/+1 counters, whether she left the battlefield first)
    for (n, gone) in [(2, false), (3, false), (2, true), (3, true)] {
        let mut t = TestGame::new(2);
        let jett = t.battlefield(P0, "Jett Reno, Problem Solver");
        set_counters(&mut t, jett, counters::PLUS1, n);
        t.g.tap(jett);
        t.settle();
        if gone {
            t.g.destroy(jett, None);
        }
        t.resolve_all();
        let surveiled = t
            .asked()
            .iter()
            .any(|(_, d)| matches!(d, Decision::Surveil { .. }));
        assert_eq!(
            (t.hand_size(P0) == 1, surveiled),
            (n == 3, n == 2),
            "{n} {gone}"
        );
    }
}

#[test]
fn gowron_draws_only_for_a_klingon() {
    cr!("608.2c", "602.2b");
    let mut t = TestGame::new(2);
    let gowron = t.battlefield(P0, "Gowron, Eager for Battle");
    for (name, klingon) in [("Grizzly Bears", false), ("The Duras Sisters", true)] {
        let c = t.battlefield(P0, name);
        let (hand, life) = (t.hand_size(P0), t.life(P0));
        t.answer_choose(P0, &[Entity::Object(c)]);
        t.activate(P0, gowron, 0, &[]).unwrap();
        t.resolve_all();
        assert!(t.g.obj(gowron).chars.has_keyword(KeywordKind::Trample));
        let k = usize::from(klingon);
        assert_eq!(t.hand_size(P0), hand + k, "{name}: {}", t.dump_log());
        assert_eq!(t.life(P0), life - k as i32);
    }
    assert_eq!(t.counters(gowron, counters::PLUS1), 2);
    // The Duras Sisters left a 2/1 Klingon Warrior with haste.
    let k: Vec<ObjectId> = of_type(&t, P0, "Klingon")
        .into_iter()
        .filter(|id| *id != gowron)
        .collect();
    assert_eq!(k.len(), 1);
    assert_eq!(t.pt(k[0]), (2, 1));
    assert!(t.g.obj(k[0]).chars.has_keyword(KeywordKind::Haste));
}

#[test]
fn dathon_puts_another_counter_and_burns_for_sagas() {
    cr!("608.2c", "715.2b");
    ruling!(
        "Dathon, His Heart Open",
        "Dathon's first ability resolves before the spell that caused it to trigger."
    );
    let mut t = TestGame::new(3);
    let dathon = t.battlefield(P0, "Dathon, His Heart Open");
    t.lands(P0, "Island", 10);
    let saga = t.hand(P0, "Those Old Scientists");
    let saga = t.cast(P0, saga).go();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    assert_eq!(t.hand_size(P0), 1, "{}", t.dump_log());
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 18, 18]);
    t.resolve();
    let saga = t.g.current(saga);
    assert_eq!(t.counters(saga, "lore"), 1);
    t.resolve_all();
    t.activate(P0, dathon, 0, &[Entity::Object(saga)]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(saga, "lore"), 2, "{}", t.dump_log());
    // An enchantment that isn't a Saga: only the card.
    t.lands(P0, "Forest", 3);
    let life = t.life(P1);
    let e = t.hand(P0, "Stable Wormhole");
    t.cast(P0, e).go();
    t.resolve_all();
    assert_eq!(t.life(P1), life);
}

#[test]
fn rikala_removes_every_tide_counter_at_four() {
    cr!("608.2c", "605.1b");
    let mut t = TestGame::new(2);
    let r = t.battlefield(P0, "Rikala, Homarid King");
    set_counters(&mut t, r, "tide", 2);
    assert_eq!(t.pt(r), (2, 4));
    let island = t.battlefield(P0, "Island");
    let mana = |t: &mut TestGame, land: ObjectId| {
        t.g.untap(land);
        t.g.players[0].mana_pool.empty();
        t.activate(P0, land, 0, &[]).unwrap();
        t.settle();
        t.g.players[0].mana_pool.mana.len()
    };
    assert_eq!(mana(&mut t, island), 1);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(r, "tide"), 3);
    assert_eq!(t.pt(r), (3, 4));
    assert_eq!(mana(&mut t, island), 2, "an additional {{U}}");
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(r, "tide"), 0, "{}", t.dump_log());
    assert_eq!(t.pt(r), (0, 4));
}

// --- Tokens -------------------------------------------------------------------------------

#[test]
fn holo_engineer_replaces_the_tokens_and_keeps_the_rest_of_the_effect() {
    cr!("614.1a", "111.1");
    ruling!(
        "Holo-Engineer",
        "Anything else specified in the effect creating the token (such as tapped, attacking, "
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Holo-Engineer");
    t.battlefield(P0, "Stable Wormhole");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.attack(&[(bears, Entity::Player(P1))], &[]);
    // "Create a tapped Planet land token named New Planet with ...": a tapped Illusion.
    assert_eq!(named(&t, "New Planet"), 0);
    let ill = of_type(&t, P0, "Illusion");
    assert_eq!(ill.len(), 1, "{}", t.dump_log());
    let o = t.g.obj(ill[0]);
    assert!(o.tapped && o.chars.abilities.is_empty());
    assert!(!o.chars.is(CardType::Land));
    assert_eq!(t.pt(ill[0]), (3, 3));
    // Another player's tokens stay what they are.
    t.battlefield(P1, "Conquest Mission");
    t.enter(P1, "Sol Ring");
    t.resolve_all();
    assert_eq!(of_type(&t, P1, "Borg").len(), 1);
}

#[test]
fn dominion_infiltration_copies_each_target_until_the_end_step() {
    cr!("707.2", "603.7", "107.3a");
    ruling!(
        "Dominion Infiltration",
        "abilities of a copied creature will trigger when the token enters"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 5);
    let a = t.battlefield(P1, "Elvish Visionary");
    let b = t.battlefield(P1, "Hill Giant");
    let spell = t.hand(P0, "Dominion Infiltration");
    t.cast(P0, spell)
        .x(2)
        .targets(&[Entity::Object(a), Entity::Object(b)])
        .go();
    t.resolve_all();
    let mine: Vec<ObjectId> = ["Elvish Visionary", "Hill Giant"]
        .iter()
        .flat_map(|n| t.named_on_battlefield(n))
        .filter(|id| t.g.obj(*id).controller == P0)
        .collect();
    assert_eq!(mine.len(), 2, "{}", t.dump_log());
    for id in &mine {
        let c = &t.g.obj(*id).chars;
        assert!(c.has_keyword(KeywordKind::Changeling) && c.has_subtype("Elf"));
        assert!(c.has_keyword(KeywordKind::Haste));
    }
    assert_eq!(t.hand_size(P0), 1, "Elvish Visionary's token drew a card");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(mine.iter().all(|id| !t.on_battlefield(*id)));
    assert!(t.on_battlefield(a) && t.on_battlefield(b));
}

#[test]
fn mirror_universe_intrusion_kicked_targets_only_the_opponent() {
    cr!("702.33a", "115.1", "707.2");
    ruling!(
        "Mirror Universe Intrusion",
        "If Mirror Universe Intrusion is kicked, it targets an opponent and doesn't target any creatures."
    );
    for kicked in [false, true] {
        let mut t = TestGame::new(3);
        t.lands(P0, "Island", 4);
        t.lands(P0, "Swamp", 5);
        let a = t.battlefield(P1, "Hill Giant");
        // Hexproof: it can't be the target, but the kicked spell copies it.
        t.battlefield(P1, "Gladecover Scout");
        t.battlefield(P2, "Grizzly Bears");
        let spell = t.hand(P0, "Mirror Universe Intrusion");
        let target = if kicked {
            Entity::Player(P1)
        } else {
            Entity::Object(a)
        };
        t.cast(P0, spell).kicked(kicked).target(target).go();
        t.resolve_all();
        let mine: Vec<ObjectId> =
            t.g.battlefield
                .iter()
                .copied()
                .filter(|id| {
                    let o = t.g.obj(*id);
                    o.controller == P0 && o.chars.is(CardType::Creature)
                })
                .collect();
        assert_eq!(mine.len(), if kicked { 2 } else { 1 }, "{}", t.dump_log());
        for id in mine {
            assert!(t.g.obj(id).chars.has_keyword(KeywordKind::Menace));
        }
    }
}

#[test]
fn uugguu_makes_two_nonlegendary_2_2_copies() {
    cr!("707.2", "707.9b", "603.10a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Uugguu, the Omniplasm");
    let acidic = t.battlefield(P0, "Acidic Slime");
    let the = t.battlefield(P0, "The Mimeoplasm");
    set_counters(&mut t, the, counters::PLUS1, 3);
    t.answer_targets(P0, &[Entity::Object(acidic)]);
    t.g.destroy(the, None);
    t.settle();
    t.answer_yes(P0, false);
    t.answer_yes(P0, false);
    t.resolve_all();
    let copies = t.named_on_battlefield("The Mimeoplasm");
    assert_eq!(copies.len(), 2, "not legendary: {}", t.dump_log());
    for id in &copies {
        assert_eq!(t.pt(*id), (2, 2));
        assert!(!t.g.obj(*id).chars.supertypes.contains(Supertype::Legendary));
    }
    // A token Ooze doesn't trigger it.
    t.g.destroy(copies[0], None);
    t.resolve_all();
    assert_eq!(named(&t, "The Mimeoplasm"), 1);
}

#[test]
fn right_of_vengeance_works_through_indestructible() {
    cr!("603.7a", "603.7d", "702.12b");
    ruling!(
        "Right of Vengeance",
        "The Klingon Warrior creature token is created even if the creature isn't destroyed"
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let god = t.battlefield(P1, "Darksteel Sentinel");
    t.lands(P0, "Plains", 4);
    t.set_step(P1, Step::BeginningOfCombat);
    let spell = t.hand(P0, "Right of Vengeance");
    t.cast(P0, spell).go();
    t.resolve_all();
    t.attack(
        &[(bears, Entity::Player(P0)), (god, Entity::Player(P0))],
        &[],
    );
    assert!(!t.on_battlefield(bears) && t.on_battlefield(god));
    assert_eq!(of_type(&t, P0, "Klingon").len(), 2, "{}", t.dump_log());
}

// --- Lands and libraries --------------------------------------------------------------------

/// `n` land cards under two Shocks on top of P0's library.
fn library(t: &mut TestGame, lands: usize) {
    for i in 0..lands {
        t.library_top(P0, "Forest");
        if i == 0 {
            t.library_top(P0, "Shock");
        }
    }
    t.library_top(P0, "Shock");
}

#[test]
fn voyager_reveals_until_two_lands_or_the_whole_library() {
    cr!("701.20a");
    for lands in [3, 1, 0] {
        let mut t = TestGame::new(2);
        library(&mut t, lands);
        let size = t.library_size(P0);
        let ship = t.enter(P0, "U.S.S. Voyager, Lone Wanderer");
        t.resolve_all();
        let forests = t.named_on_battlefield("Forest");
        assert_eq!(forests.len(), lands.min(2), "{}", t.dump_log());
        assert!(forests.iter().all(|f| t.g.obj(*f).tapped));
        assert_eq!(t.library_size(P0), size - forests.len());
        assert!(!t.g.obj(ship).chars.is(CardType::Creature));
    }
}

#[test]
fn will_riker_sacrifices_only_those_lands() {
    cr!("603.7", "603.7c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Will Riker, First in the Field");
    let own = t.battlefield(P0, "Forest");
    library(&mut t, 2);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    let all = t.named_on_battlefield("Forest");
    assert_eq!(all.len(), 3, "{}", t.dump_log());
    assert!(all.iter().all(|f| !t.g.obj(*f).tapped));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Forest"), vec![own]);
}

#[test]
fn deep_space_9_puts_out_every_permanent_card() {
    cr!("608.2c", "110.4a");
    let mut t = TestGame::new(2);
    for c in ["Shock", "Grizzly Bears", "Forest", "Sol Ring", "Shock"] {
        t.library_top(P0, c);
    }
    let station = t.enter(P0, "Deep Space 9");
    t.resolve_all();
    for c in ["Grizzly Bears", "Forest", "Sol Ring"] {
        assert_eq!(named(&t, c), 1, "{c}: {}", t.dump_log());
    }
    assert!(t.in_exile("Shock"));
    set_counters(&mut t, station, counters::CHARGE, 9);
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    assert_eq!(t.pt(bears), (5, 5));
}

#[test]
fn temporal_conqueror_creates_a_treasure_only_without_a_land_card() {
    cr!("101.3", "608.2c");
    ruling!(
        "Temporal Conqueror",
        "Returning a land card from your graveyard to your hand isn't optional."
    );
    for land in [true, false] {
        let mut t = TestGame::new(2);
        if land {
            t.library_top(P0, "Forest");
        }
        t.enter(P0, "Temporal Conqueror");
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Forest"), land, "{}", t.dump_log());
        assert_eq!(of_type(&t, P0, "Treasure").len(), usize::from(!land));
        assert_eq!(t.graveyard_size(P0), if land { 2 } else { 3 });
    }
}

#[test]
fn genesis_device_searches_for_as_many_as_were_sacrificed() {
    cr!("608.2c", "701.23a");
    ruling!(
        "Genesis Device",
        "You choose how many lands you're sacrificing, which lands you're sacrificing, and then sacrifice the lands all as part of the resolution"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 5);
    let device = t.battlefield(P0, "Genesis Device");
    let libs: Vec<ObjectId> = (0..3).map(|_| t.library_top(P0, "Island")).collect();
    let forests = t.named_on_battlefield("Forest");
    t.activate(P0, device, 0, &[]).unwrap();
    assert_eq!(named(&t, "Forest"), 5);
    t.answer_choose(
        P0,
        &[Entity::Object(forests[0]), Entity::Object(forests[1])],
    );
    let two: Vec<Entity> = libs[..2].iter().map(|i| Entity::Object(*i)).collect();
    t.answer_choose(P0, &two);
    t.resolve_all();
    assert_eq!(
        (named(&t, "Forest"), named(&t, "Island")),
        (3, 2),
        "{}",
        t.dump_log()
    );
    let max = t
        .asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities {
                candidates, max, ..
            } if candidates.contains(&two[0]) => Some(max),
            _ => None,
        })
        .next_back();
    assert_eq!(max, Some(2));
}

#[test]
fn those_old_scientists_shuffle_each_card_into_its_owners_library() {
    cr!("701.24a", "400.3");
    let mut t = TestGame::new(2);
    let mine = t.graveyard(P0, "Shock");
    let theirs = t.graveyard(P1, "Grizzly Bears");
    let saga = t.battlefield(P0, "Those Old Scientists");
    set_counters(&mut t, saga, "lore", 2);
    let sizes = (t.library_size(P0), t.library_size(P1));
    t.answer_targets(P0, &[Entity::Object(mine), Entity::Object(theirs)]);
    t.g.add_counters(Entity::Object(saga), "lore", 1, None);
    t.resolve_all();
    assert_eq!(
        t.zone(t.g.current(mine)),
        Zone::Library(P0),
        "{}",
        t.dump_log()
    );
    assert_eq!(t.zone(t.g.current(theirs)), Zone::Library(P1));
    assert_eq!(
        (t.library_size(P0), t.library_size(P1)),
        (sizes.0 + 1, sizes.1 + 1)
    );
}

#[test]
fn muad_dib_plays_from_the_top_with_delirium() {
    cr!("305.1", "611.3a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Muad'Dib, Prophet Foretold");
    for c in ["Shock", "Grizzly Bears", "Sol Ring"] {
        t.graveyard(P0, c);
    }
    let forest = t.library_top(P0, "Forest");
    assert!(t.play_land(P0, forest).is_err());
    t.graveyard(P0, "Island");
    t.g.recompute();
    t.play_land(P0, forest).unwrap();
    // Landfall: "you may mill a card".
    t.answer_yes(P0, true);
    let gy = t.graveyard_size(P0);
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), gy + 1);
}

#[test]
fn benjamin_sisko_plays_lands_and_creatures_only() {
    cr!("305.1", "601.2a");
    ruling!(
        "Benjamin Sisko, Besieged",
        "doesn't allow you to play more than one land during each of your turns"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Benjamin Sisko, Besieged");
    t.lands(P0, "Forest", 2);
    let shock = t.library_top(P0, "Shock");
    t.lands(P0, "Mountain", 1);
    assert!(t.cast(P0, shock).target(P1).try_go().is_err());
    t.clear_answers();
    let second = t.library_top(P0, "Forest");
    let bears = t.library_top(P0, "Grizzly Bears");
    let first = t.library_top(P0, "Forest");
    t.play_land(P0, first).unwrap();
    // (A card revealed on top of a library is a new object: `current`.)
    let bears = t.g.current(bears);
    t.cast(P0, bears).go();
    t.resolve_all();
    assert_eq!(named(&t, "Grizzly Bears"), 1);
    let second = t.g.current(second);
    assert_eq!(t.g.players[0].library.last(), Some(&second));
    assert!(t.play_land(P0, second).is_err());
}

#[test]
fn worzel_and_theres_coffee_take_only_what_they_say() {
    cr!("608.2c", "701.20a");
    let taken = |t: &TestGame, ids: &[ObjectId]| -> Vec<bool> {
        let c = t
            .asked()
            .into_iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some(candidates),
                _ => None,
            })
            .next_back()
            .expect("a choice");
        ids.iter()
            .map(|i| c.contains(&Entity::Object(*i)))
            .collect()
    };
    let names = [
        "Plains",
        "Forest",
        "Scattered Groves",
        "Grizzly Bears",
        "Shock",
        "Ajani, Caller of the Pride",
    ];
    // "a planeswalker or basic Plains card"
    let mut t = TestGame::new(2);
    let w = t.battlefield(P0, "Worzel, the Protector");
    let ids: Vec<ObjectId> = names.iter().map(|n| t.library_top(P0, n)).collect();
    t.activate(P0, w, 1, &[]).unwrap();
    t.answer_choose(P0, &[Entity::Object(ids[5])]);
    t.resolve_all();
    assert_eq!(taken(&t, &ids), [true, false, false, false, false, true]);
    assert!(t.in_hand(P0, "Ajani, Caller of the Pride"));
    // "a Plains card or nonland permanent card with mana value 3 or less" (five cards)
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 2);
    let ids: Vec<ObjectId> = [
        "Plains",
        "Scattered Groves",
        "Grizzly Bears",
        "Shock",
        "Hill Giant",
    ]
    .iter()
    .map(|n| t.library_top(P0, n))
    .collect();
    let s = t.hand(P0, "There's Coffee in that Nebula");
    t.cast(P0, s).go();
    t.answer_choose(P0, &[Entity::Object(ids[1])]);
    t.resolve_all();
    assert_eq!(taken(&t, &ids), [true, true, true, false, false]);
    assert!(t.in_hand(P0, "Scattered Groves"));
}

// --- Another player's cards --------------------------------------------------------------------

#[test]
fn the_borg_queen_leaves_the_rest_in_that_players_library() {
    cr!("608.2c", "400.3");
    ruling!(
        "The Borg Queen",
        "The assimilated creature or creature card loses any other creature types it has"
    );
    let mut t = TestGame::new(2);
    t.library_top(P1, "Dryad Arbor");
    t.library_top(P1, "Shock");
    t.library_top(P1, "Forest");
    let size = t.library_size(P1);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.enter(P0, "The Borg Queen");
    t.resolve_all();
    let arbor = t.named_on_battlefield("Dryad Arbor")[0];
    let o = t.g.obj(arbor);
    assert_eq!(o.controller, P0, "{}", t.dump_log());
    assert!(o.chars.is(CardType::Artifact) && o.chars.is(CardType::Land));
    assert!(o.chars.has_subtype("Borg") && o.chars.has_subtype("Forest"));
    assert!(!o.chars.has_subtype("Dryad"));
    assert_eq!(t.pt(arbor), (1 + 1 + 2, 1 + 1 + 2));
    assert_eq!(t.library_size(P1), size - 1);
    assert!(!t.in_exile("Shock") && !t.in_exile("Forest"));
    // On the bottom: `library` is ordered from bottom to top.
    let bottom: Vec<String> = t.g.players[1].library[..2]
        .iter()
        .map(|c| t.g.obj(*c).chars.name.to_string())
        .collect();
    assert!(bottom.contains(&"Shock".into()) && bottom.contains(&"Forest".into()));
}

#[test]
fn lieutenant_uhura_casts_one_and_returns_the_rest() {
    cr!("608.2g", "118.9");
    ruling!(
        "Lieutenant Nyota Uhura",
        "only if its English name isn't exactly the same as another land you've already counted this way"
    );
    let mut t = TestGame::new(2);
    let u = t.battlefield(P0, "Lieutenant Nyota Uhura");
    t.lands(P0, "Forest", 2);
    t.lands(P0, "Island", 1);
    t.lands(P0, "Swamp", 1);
    t.library_top(P1, "Shock");
    let bolt = t.library_top(P1, "Lightning Bolt");
    t.library_top(P1, "Grizzly Bears");
    t.library_top(P1, "Shock");
    let size = t.library_size(P1);
    t.activate(P0, u, 0, &[Entity::Player(P1)]).unwrap();
    t.answer_choose_moved(P0, &[Entity::Object(bolt)]);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.resolve_all();
    assert_eq!(t.life(P1), 17, "{}", t.dump_log());
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
    // Three names: three cards exiled, two of them back in the library.
    assert_eq!(t.library_size(P1), size - 1);
    assert!(!t.in_exile("Shock") && !t.in_exile("Grizzly Bears"));
}

#[test]
fn dragons_smile_exiles_as_many_cards_as_damage_and_casts_one_for_0() {
    cr!("118.9", "608.2h");
    let mut t = TestGame::new(2);
    let smile = t.battlefield(P0, "Dragon's Smile");
    let crew = t.battlefield(P0, "Hill Giant");
    let a = t.library_top(P1, "Hill Giant");
    let b = t.library_top(P1, "Grizzly Bears");
    t.library_top(P1, "Forest");
    t.library_top(P1, "Shock");
    let size = t.library_size(P1);
    t.answer_choose(P0, &[Entity::Object(crew)]);
    t.activate(P0, smile, 0, &[]).unwrap();
    t.resolve_all();
    t.attack(&[(smile, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    assert_eq!(t.library_size(P1), size - 4, "{}", t.dump_log());
    t.advance_to(P0, Step::PostcombatMain);
    // No mana: one of them may be cast for {0}, and only one.
    let (a, b) = (t.g.current(a), t.g.current(b));
    t.cast(P0, a).method(FOR_0).go();
    t.resolve_all();
    assert_eq!(t.g.obj(t.g.current(a)).controller, P0);
    assert!(t.cast(P0, b).method(FOR_0).try_go().is_err());
}

#[test]
fn zeros_exiled_card_stays_playable_for_its_owner_at_two_more() {
    cr!("601.2f", "601.3");
    let mut t = TestGame::new(2);
    let bears = t.hand(P1, "Grizzly Bears");
    let forest = t.hand(P1, "Forest");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.enter(P0, "Zero, Incorporeal Sensate");
    t.settle();
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.resolve_all();
    let bears = t.g.current(bears);
    assert_eq!(t.zone(bears), Zone::Exile, "{}", t.dump_log());
    let offered = t.asked().into_iter().any(|(_, d)| {
        matches!(d, Decision::ChooseEntities { candidates, .. } if candidates.contains(&Entity::Object(forest)))
    });
    assert!(!offered, "a nonland card");
    t.advance_to(P1, Step::PrecombatMain);
    t.lands(P1, "Forest", 3);
    assert!(t.cast(P1, bears).try_go().is_err());
    t.lands(P1, "Forest", 1);
    t.cast(P1, bears).go();
    t.resolve_all();
    assert_eq!(named(&t, "Grizzly Bears"), 1);
}

#[test]
fn zagorka_keeps_who_took_a_sanctum_from_attacking_you_next_turn() {
    cr!("508.1c", "608.2c", "611.2c");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Zagorka, Mother of Sanctum");
    let b1 = t.battlefield(P1, "Grizzly Bears");
    let b2 = t.battlefield(P2, "Grizzly Bears");
    t.advance_to(P0, Step::End);
    t.answer_yes(P0, true);
    t.answer_yes(P1, true);
    t.answer_yes(P2, false);
    t.resolve_all();
    let s = t.named_on_battlefield("Sanctum");
    assert_eq!(s.len(), 2, "{}", t.dump_log());
    assert!(s.iter().all(|x| t.g.obj(*x).tapped));
    // Whom each of P1's and P2's creatures may attack, as they declare attackers.
    let options = |t: &mut TestGame, p: PlayerId| -> Vec<(ObjectId, Vec<Entity>)> {
        t.advance_to(p, Step::EndOfCombat);
        t.asked()
            .into_iter()
            .filter_map(|(q, d)| match d {
                Decision::DeclareAttackers { options, .. } if q == p => Some(options),
                _ => None,
            })
            .next_back()
            .unwrap_or_default()
    };
    // The effect is about the player: a creature that came after it began can't either.
    let later = t.battlefield(P1, "Hill Giant");
    let one = options(&mut t, P1);
    assert_eq!(one.len(), 2);
    for (c, may) in one {
        assert!([b1, later].contains(&c));
        assert_eq!(may, vec![Entity::Player(P2)]);
    }
    let two = options(&mut t, P2);
    assert_eq!(two.len(), 1);
    assert_eq!(two[0].0, b2);
    let two = &two[0].1;
    assert!(two.contains(&Entity::Player(P0)) && two.contains(&Entity::Player(P1)));
}

#[test]
fn tell_me_what_you_see_costs_the_opponent_life_if_they_decline() {
    cr!("608.2c", "118.12a");
    for draw in [true, false] {
        let mut t = TestGame::new(2);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.enter(P0, "Tell Me What You See");
        t.answer_yes(P1, draw);
        t.resolve_all();
        assert_eq!(t.life(P1), if draw { 20 } else { 16 }, "{}", t.dump_log());
        assert_eq!(t.hand_size(P0), usize::from(draw));
        let surveiled = t
            .asked()
            .iter()
            .any(|(p, d)| *p == P0 && matches!(d, Decision::Surveil { .. }));
        assert_eq!(surveiled, !draw);
    }
}

// --- Life ------------------------------------------------------------------------------------------

#[test]
fn gul_dukat_gains_what_was_lost_to_his_ability() {
    cr!("119.3", "614.1a");
    ruling!(
        "Gul Dukat, Colonial Prefect",
        "the life you gain is based on the amount of life lost as a result of Gul Dukat's last ability"
    );
    for doubled in [false, true] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Gul Dukat, Colonial Prefect");
        t.g.lose_life(P1, 3);
        t.g.lose_life(P2, 1);
        if doubled {
            t.battlefield(P0, "Bloodletter of Aclazotz");
        }
        t.advance_to(P0, Step::End);
        t.resolve_all();
        let k = if doubled { 2 } else { 1 };
        assert_eq!(t.life(P1), 20 - 3 - 3 * k, "{}", t.dump_log());
        assert_eq!(t.life(P2), 20 - 1 - k);
        assert_eq!(t.life(P0), 20 + 4 * k);
    }
}

#[test]
fn georgiou_checks_the_life_total_after_the_loss() {
    cr!("104.3b", "704.5a");
    ruling!(
        "Georgiou, Terran Emperor",
        "If you're at 0 or less life and Georgiou leaves the battlefield, you'll lose the game"
    );
    let mut t = TestGame::new(2);
    let g = t.battlefield(P0, "Georgiou, Terran Emperor");
    t.g.lose_life(P0, 13);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!((t.life(P0), t.hand_size(P0)), (4, 1));
    assert!(of_type(&t, P0, "Officer").is_empty());
    t.g.lose_life(P0, 1);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.life(P0), 0);
    assert_eq!(of_type(&t, P0, "Officer").len(), 10, "{}", t.dump_log());
    assert!(!t.has_lost(P0));
    t.g.destroy(g, None);
    t.settle();
    assert!(t.has_lost(P0));
}

// --- One-off instructions ---------------------------------------------------------------------------

#[test]
fn common_goal_with_one_illegal_source() {
    cr!("608.2b", "120.1");
    ruling!(
        "Common Goal",
        "the creature you control that's still a legal target will still deal damage to the creature an opponent controls"
    );
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 2);
        let a = t.battlefield(P0, "Grizzly Bears");
        let b = t.battlefield(P0, "Hill Giant");
        let wall = t.battlefield(P1, "Wall of Stone");
        let s = t.hand(P0, "Common Goal");
        t.cast(P0, s)
            .targets(&[Entity::Object(a), Entity::Object(b)])
            .target(wall)
            .go();
        if gone {
            t.g.destroy(a, None);
        }
        t.resolve_all();
        assert_eq!(t.g.obj(wall).damage, if gone { 3 } else { 5 });
    }
}

#[test]
fn genesis_effect_creates_the_planet_without_the_destroyed_land() {
    cr!("608.2b", "608.2c");
    ruling!(
        "Genesis Effect",
        "As long as Genesis Effect resolves, you'll still create the New Planet token even if the land you control isn't destroyed."
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 5);
    let land = t.battlefield(P0, "Darksteel Citadel");
    let wall = t.battlefield(P1, "Wall of Stone");
    let s = t.hand(P0, "Genesis Effect");
    t.cast(P0, s).target(wall).target(land).go();
    t.resolve_all();
    assert!(t.on_battlefield(land));
    assert_eq!(t.g.obj(wall).damage, 6);
    let planet = t.named_on_battlefield("New Planet")[0];
    let o = t.g.obj(planet);
    assert!(o.tapped && o.chars.is(CardType::Land) && o.chars.has_subtype("Planet"));
}

#[test]
fn borg_incursion_protects_the_new_tokens_from_a_color_chosen_after_them() {
    cr!("608.2c", "608.2d", "702.16a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 3);
    let ring = t.battlefield(P0, "Sol Ring");
    let s = t.hand(P0, "Borg Incursion");
    t.cast(P0, s).go();
    color(&mut t, P0, 3);
    // How many Borg there are as the color is asked for: the tokens come first.
    let seen = watch_colors(&mut t, P0, "Borg");
    t.resolve_all();
    assert_eq!(*seen.lock().unwrap(), vec![2], "{}", t.dump_log());
    let borg = of_type(&t, P0, "Borg");
    assert_eq!(borg.len(), 2);
    let protected =
        |t: &TestGame, id: ObjectId| t.g.obj(id).chars.has_keyword(KeywordKind::Protection);
    assert!(borg.iter().all(|b| protected(&t, *b)), "{}", t.dump_log());
    assert!(!protected(&t, ring), "artifact creatures");
    // Red was chosen.
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let slash = t.hand(P1, "Flame Slash");
    assert!(t.cast(P1, slash).target(borg[0]).try_go().is_err());
}

#[test]
fn a_type_chosen_for_a_target_is_chosen_with_it_whatever_follows() {
    // Not a printed wording: the choice belongs to the target as well as to what comes
    // after, so it's made with the target, not between the two instructions.
    cr!("601.2c", "608.2c", "608.2d");
    let mut t = TestGame::new(2);
    let elf = t.battlefield(P1, "Llanowar Elves");
    let other_elf = t.battlefield(P1, "Elvish Mystic");
    let goblin = t.battlefield(P1, "Raging Goblin");
    let def = sorcery(
        "Name a Tribe",
        "Tap target creature of the creature type of your choice, then destroy each other creature of the chosen type.",
    );
    let s = t.custom(P0, def, Zone::Hand(P0));
    // The type is asked for as the spell is cast, and not again as it resolves.
    t.answer(P0, DecisionKind::Option, Answer::Default);
    t.cast(P0, s).target(elf).go();
    let asked = t.asked().len();
    t.resolve_all();
    let again = t.asked()[asked..]
        .iter()
        .any(|(_, d)| matches!(d, Decision::ChooseOption { .. }));
    assert!(!again, "{}", t.dump_log());
    assert!(t.obj_now(elf).tapped, "{}", t.dump_log());
    assert!(t.on_battlefield(elf));
    assert!(!t.on_battlefield(other_elf), "{}", t.dump_log());
    assert!(t.on_battlefield(goblin));
}

#[test]
fn de_evolve_makes_it_a_salamander_and_exiles_it_at_threshold() {
    cr!("205.1a", "603.4", "303.4");
    ruling!(
        "De-evolve",
        "checks your graveyard at the moment it would trigger to see if there are seven or more cards in your graveyard"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 2);
    let giant = t.battlefield(P1, "Hill Giant");
    let aura = t.hand(P0, "De-evolve");
    t.cast(P0, aura).target(giant).go();
    t.resolve_all();
    let o = t.g.obj(giant);
    assert_eq!(t.pt(giant), (-1, 3));
    assert!(o.chars.has_subtype("Salamander") && !o.chars.has_subtype("Giant"));
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.attack(&[(bears, Entity::Player(P1))], &[(giant, bears)]);
    assert_eq!(t.life(P1), 18, "it can't block");
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert!(t.on_battlefield(giant));
    for _ in 0..7 {
        t.graveyard(P0, "Shock");
    }
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(t.in_exile("Hill Giant"), "{}", t.dump_log());
}

#[test]
fn miles_obrien_draws_for_a_permanent_returned_before_the_end_step() {
    cr!("603.4");
    ruling!(
        "Miles O'Brien, Transporter Ops",
        "Returning a permanent to your hand from the battlefield during an end step won't cause this ability to trigger."
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Sol Ring");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.enter(P0, "Miles O'Brien, Transporter Ops");
    t.resolve_all();
    assert!(t.in_hand(P0, "Grizzly Bears"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 2, "{}", t.dump_log());
    // Nothing this turn: it doesn't trigger, even if something is returned in the end step.
    t.advance_to(P1, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    let hand = t.hand_size(P0);
    let elf = t.battlefield(P0, "Elvish Visionary");
    t.g.move_object(
        elf,
        Zone::Hand(P0),
        mtg_engine::events::MoveCause::Effect,
        None,
    );
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
}

#[test]
fn queens_diamond_makes_mana_for_your_commander_only() {
    cr!("106.6");
    let mut t = TestGame::new(2);
    let d = t.battlefield(P0, "Queen's Diamond");
    set_counters(&mut t, d, counters::CHARGE, 3);
    color(&mut t, P0, 4);
    t.activate(P0, d, 0, &[]).unwrap();
    assert_eq!(t.g.players[0].mana_pool.mana.len(), 3);
    assert_eq!(t.g.players[0].mana_pool.count(ManaType::G), 3, "the color");
    let bears = t.hand(P0, "Grizzly Bears");
    assert!(t.cast(P0, bears).try_go().is_err());
    let commander = t.hand(P0, "Runeclaw Bear");
    t.g.objects[commander.0 as usize].is_commander = true;
    t.cast(P0, commander).go();
    t.resolve_all();
    assert_eq!(named(&t, "Runeclaw Bear"), 1, "{}", t.dump_log());
}

#[test]
fn nyota_uhura_counts_x_and_not_what_was_paid() {
    cr!("202.3e", "614.12a");
    ruling!(
        "Nyota Uhura, Communications",
        "For spells with {X} in their mana costs, use the value of X"
    );
    ruling!(
        "Nyota Uhura, Communications",
        "The numbers you may choose for Nyota Uhura's first ability include 0 and 10."
    );
    let mut t = TestGame::new(2);
    t.answer(P0, DecisionKind::Number, Answer::Number(4));
    t.enter(P0, "Nyota Uhura, Communications");
    let range = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseNumber { min, max, .. } => Some((min, max)),
        _ => None,
    });
    assert_eq!(range, Some((0, 10)));
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 7);
    let blaze = t.hand(P1, "Blaze");
    t.cast(P1, blaze).x(3).target(P0).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1, "{}", t.dump_log());
    let blaze = t.hand(P1, "Blaze");
    t.cast(P1, blaze).x(2).target(P0).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn padishah_emperor_destroys_only_the_greatest_power() {
    cr!("601.2c", "726.1");
    let mut t = TestGame::new(3);
    let small = t.battlefield(P1, "Grizzly Bears");
    let big = t.battlefield(P2, "Hill Giant");
    let own = t.battlefield(P0, "Siege Mastodon");
    t.enter(P0, "Padishah Emperor Shaddam IV");
    t.resolve_all();
    assert_eq!(t.g.monarch, Some(P0));
    t.answer_yes(P0, true);
    t.g.destroy(own, None);
    t.resolve_all();
    assert_eq!((t.life(P0), of_type(&t, P0, "Treasure").len()), (19, 1));
    t.advance_to(P0, Step::End);
    t.settle();
    let c = t
        .asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates),
            _ => None,
        })
        .next_back()
        .unwrap();
    assert_eq!(c, vec![Entity::Object(big)]);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert!(!t.on_battlefield(big) && t.on_battlefield(small));
}

// --- New Planet -------------------------------------------------------------------------

/// Checks that `p` has just one New Planet, tapped, a Planet land that taps for a mana of any
/// color.
fn one_new_planet(t: &TestGame, p: PlayerId) {
    let planets = t.named_on_battlefield("New Planet");
    assert_eq!(planets.len(), 1, "{}", t.dump_log());
    let o = t.g.obj(planets[0]);
    assert!(o.tapped && o.is_token() && o.controller == p);
    assert!(o.chars.is(CardType::Land) && o.chars.has_subtype("Planet"));
    assert_eq!(o.chars.abilities.len(), 1);
}

#[test]
fn the_anomalies_become_a_new_planet() {
    cr!("111.4", "602.2b", "601.2h");
    for (card, basic, n) in [
        ("Artificial Anomaly", "Swamp", 4),
        ("Gaseous Anomaly", "Island", 6),
        ("Spatial Anomaly", "Mountain", 5),
        ("Subspace Anomaly", "Plains", 5),
        ("Temporal Anomaly", "Forest", 4),
    ] {
        let mut t = TestGame::new(2);
        t.lands(P0, basic, n);
        let land = t.battlefield(P0, card);
        let giant = t.battlefield(P1, "Hill Giant");
        t.library_top(P0, "Shock");
        t.library_top(P0, "Shock");
        let ring = t.library_top(P0, "Sol Ring");
        t.library_top(P0, "Shock");
        let targets = if card == "Spatial Anomaly" {
            vec![Entity::Object(giant)]
        } else {
            vec![]
        };
        // "You may put a permanent card from among them into your hand."
        t.answer_choose_moved(P0, &[Entity::Object(ring)]);
        t.activate(P0, land, 1, &targets).unwrap();
        // Sacrificed as a cost.
        assert!(t.in_graveyard(P0, card), "{card}");
        assert_eq!(named(&t, "New Planet"), 0);
        t.resolve_all();
        one_new_planet(&t, P0);
        let lost = if card == "Artificial Anomaly" { 2 } else { 0 };
        assert_eq!((t.life(P0), t.life(P1)), (20 + lost, 20 - lost), "{card}");
        let drawn = match card {
            "Gaseous Anomaly" => 2,
            "Temporal Anomaly" => 1,
            _ => 0,
        };
        assert_eq!(t.hand_size(P0), drawn, "{card}: {}", t.dump_log());
        if card == "Temporal Anomaly" {
            assert!(t.in_hand(P0, "Sol Ring"), "the permanent card");
        }
        let marked = if card == "Spatial Anomaly" { 2 } else { 0 };
        assert_eq!(t.obj_now(giant).damage, marked, "{card}");
        let officers = of_type(&t, P0, "Officer");
        let made = if card == "Subspace Anomaly" { 2 } else { 0 };
        assert_eq!(officers.len(), made, "{card}");
        for o in officers {
            assert_eq!(t.pt(o), (1, 1));
        }
    }
}

#[test]
fn spatial_anomaly_makes_no_planet_when_its_target_is_gone() {
    cr!("608.2b");
    ruling!(
        "Spatial Anomaly",
        "If the target creature is an illegal target as Spatial Anomaly's last ability tries to resolve"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 5);
    let land = t.battlefield(P0, "Spatial Anomaly");
    let giant = t.battlefield(P1, "Hill Giant");
    t.activate(P0, land, 1, &[Entity::Object(giant)]).unwrap();
    t.g.exile_object(giant, None);
    t.resolve_all();
    assert_eq!(named(&t, "New Planet"), 0, "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Spatial Anomaly"));
}

#[test]
fn a_new_planet_gives_saurian_explorer_its_landfall() {
    cr!("603.6a", "602.5d");
    ruling!(
        "Saurian Explorer",
        "A landfall ability triggers whenever a land you control enters for any reason."
    );
    let mut t = TestGame::new(2);
    let dino = t.battlefield(P0, "Saurian Explorer");
    t.enter(P0, "David and Carol Marcus, Creators");
    t.resolve_all();
    one_new_planet(&t, P0);
    assert_eq!(t.pt(dino), (6, 5), "{}", t.dump_log());
    // Its own planet, and only as a sorcery.
    t.lands(P0, "Forest", 6);
    t.set_step(P0, Step::Upkeep);
    assert!(t.activate(P0, dino, 0, &[]).is_err());
    t.set_step(P0, Step::PrecombatMain);
    t.activate(P0, dino, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(named(&t, "New Planet"), 2);
    assert_eq!(t.pt(dino), (8, 7), "{}", t.dump_log());
}

// --- Entering as a copy of a card in a graveyard ----------------------------------------

#[test]
fn ezri_dax_copies_only_a_creature_card_of_yours_that_died_this_turn() {
    cr!("614.12a", "707.9b");
    ruling!(
        "Ezri Dax, Newly Joined",
        "Treat Ezri Dax as though she were the chosen card entering the battlefield"
    );
    let mut t = TestGame::new(2);
    // In the graveyard without having been on the battlefield, and an opponent's.
    let discarded = t.graveyard(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Serra Angel");
    t.g.destroy(theirs, None);
    let visionary = t.battlefield(P0, "Elvish Visionary");
    let other = t.battlefield(P0, "Grizzly Bears");
    t.g.destroy(visionary, None);
    t.g.destroy(other, None);
    t.settle();
    let other = t.g.current(other);
    let visionary = t.g.current(visionary);
    let theirs = t.g.current(theirs);
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(visionary)]);
    let ezri = t.enter(P0, "Ezri Dax, Newly Joined");
    let offered = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseEntities { candidates, .. }
            if candidates.contains(&Entity::Object(visionary)) =>
        {
            Some(candidates)
        }
        _ => None,
    });
    let offered = offered.expect("a card to copy is chosen");
    assert!(offered.contains(&Entity::Object(other)));
    assert!(!offered.contains(&Entity::Object(discarded)));
    assert!(!offered.contains(&Entity::Object(theirs)));
    t.resolve_all();
    let ezri = t.g.current(ezri);
    let o = t.g.obj(ezri);
    assert_eq!(o.chars.name.as_str(), "Ezri Dax, Newly Joined");
    assert!(o.chars.supertypes.contains(Supertype::Legendary));
    for sub in ["Trill", "Elf", "Shaman"] {
        assert!(o.chars.has_subtype(sub), "{sub}");
    }
    assert!(!o.chars.has_subtype("Advisor"));
    assert_eq!(t.pt(ezri), (1, 1));
    // Elvish Visionary's "When this creature enters" works.
    assert_eq!(t.hand_size(P0), hand + 1, "{}", t.dump_log());
}

#[test]
fn ezri_dax_has_nothing_to_copy_when_nothing_of_yours_died() {
    cr!("614.12a");
    let mut t = TestGame::new(2);
    t.graveyard(P0, "Hill Giant");
    t.answer_yes(P0, true);
    let ezri = t.enter(P0, "Ezri Dax, Newly Joined");
    t.resolve_all();
    let ezri = t.g.current(ezri);
    assert_eq!(t.pt(ezri), (2, 2), "{}", t.dump_log());
    assert!(t.g.obj(ezri).chars.has_subtype("Advisor"));
}

#[test]
fn voq_copies_a_creature_card_in_any_graveyard() {
    cr!("614.12a", "707.9a");
    ruling!(
        "Voq, Torchbearer",
        "Treat Voq as though he were the chosen card entering the battlefield, except he's also a Klingon Spy and has menace."
    );
    let mut t = TestGame::new(2);
    let trisk = t.graveyard(P1, "Triskelion");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(trisk)]);
    let voq = t.enter(P0, "Voq, Torchbearer");
    t.resolve_all();
    let voq = t.g.current(voq);
    let o = t.g.obj(voq);
    assert_eq!(o.chars.name.as_str(), "Triskelion", "{}", t.dump_log());
    assert!(!o.chars.supertypes.contains(Supertype::Legendary));
    for sub in ["Construct", "Klingon", "Spy"] {
        assert!(o.chars.has_subtype(sub), "{sub}");
    }
    assert!(o.chars.has_keyword(KeywordKind::Menace));
    // "This creature enters with three +1/+1 counters on it" works.
    assert_eq!(t.counters(voq, counters::PLUS1), 3);
    assert_eq!(t.zone(trisk), Zone::Graveyard(P1), "only copied");
}

// --- Khan and Spot ----------------------------------------------------------------------

#[test]
fn khan_damages_every_opponent_and_their_creatures_only() {
    cr!("603.6a", "120.3");
    let mut t = TestGame::new(3);
    let p2 = PlayerId(2);
    let mine = t.battlefield(P0, "Hill Giant");
    let theirs = [
        t.battlefield(P1, "Hill Giant"),
        t.battlefield(p2, "Hill Giant"),
    ];
    let khan = t.enter(P0, "Khan, Despot by Design");
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1), t.life(p2)), (20, 19, 19));
    assert_eq!((t.obj_now(mine).damage, t.obj_now(khan).damage), (0, 0));
    for c in theirs {
        assert_eq!(t.obj_now(c).damage, 1, "{}", t.dump_log());
    }
}

#[test]
fn spot_makes_food_for_nontoken_legendary_permanents() {
    cr!("603.6a", "601.2h");
    ruling!(
        "Spot, Felis catus",
        "If an effect refers to a Food, it means any Food artifact, not just a Food artifact token."
    );
    let mut t = TestGame::new(2);
    let spot = t.enter(P0, "Spot, Felis catus");
    t.resolve_all();
    assert_eq!(of_type(&t, P0, "Food").len(), 1, "Spot itself");
    t.enter(P0, "Grizzly Bears");
    t.enter(P1, "Isamaru, Hound of Konda");
    t.resolve_all();
    assert_eq!(of_type(&t, P0, "Food").len(), 1, "{}", t.dump_log());
    t.enter(P0, "Isamaru, Hound of Konda");
    t.resolve_all();
    assert_eq!(of_type(&t, P0, "Food").len(), 2, "{}", t.dump_log());
    // A Food that isn't a token pays for the last ability.
    let tea = t.battlefield(P0, "Tea, Earl Grey, Hot");
    let ring = t.battlefield(P1, "Sol Ring");
    t.lands(P0, "Plains", 4);
    t.answer_choose(P0, &[Entity::Object(tea)]);
    t.activate(P0, spot, 0, &[Entity::Object(ring)]).unwrap();
    assert!(
        t.in_graveyard(P0, "Tea, Earl Grey, Hot"),
        "{}",
        t.dump_log()
    );
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Sol Ring"));
}

// --- The other abilities of cards above -------------------------------------------------

#[test]
fn worzels_cat_adds_loyalty_and_the_last_ability_makes_ten_sprites() {
    cr!("606.4", "111.1");
    let mut t = TestGame::new(2);
    let w = t.battlefield(P0, "Worzel, the Protector");
    let theirs = t.battlefield(P1, "Ajani, Caller of the Pride");
    set_counters(&mut t, w, counters::LOYALTY, 3);
    set_counters(&mut t, theirs, counters::LOYALTY, 4);
    t.activate(P0, w, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(w, counters::LOYALTY), 3, "0");
    let cats = of_type(&t, P0, "Cat");
    assert_eq!(cats.len(), 1);
    assert_eq!(t.pt(cats[0]), (1, 1));
    // "{T}": not until your next turn (CR 302.6).
    assert!(t.activate(P0, cats[0], 0, &[]).is_err());
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.activate(P0, cats[0], 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(w, counters::LOYALTY), 4, "{}", t.dump_log());
    assert_eq!(t.counters(theirs, counters::LOYALTY), 4);
    set_counters(&mut t, w, counters::LOYALTY, 9);
    t.activate(P0, w, 2, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(w, counters::LOYALTY), 1);
    let sprites = t.named_on_battlefield("Scryb Sprites");
    assert_eq!(sprites.len(), 10, "{}", t.dump_log());
    for s in sprites {
        let o = t.g.obj(s);
        assert!(o.is_token() && o.controller == P0);
        assert!(o.chars.has_subtype("Faerie") && o.chars.has_keyword(KeywordKind::Flying));
        assert_eq!(t.pt(s), (1, 1));
    }
}

#[test]
fn genesis_device_finds_a_basic_land_or_planet_card() {
    cr!("603.6a", "701.23a");
    let mut t = TestGame::new(2);
    let forest = t.library_top(P0, "Forest");
    let groves = t.library_top(P0, "Scattered Groves");
    let planet = t.library_top(P0, "Evendo, Waking Haven");
    t.enter(P0, "Genesis Device");
    t.answer_choose(P0, &[Entity::Object(planet)]);
    t.resolve_all();
    let candidates = t
        .asked()
        .into_iter()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. }
                if candidates.contains(&Entity::Object(planet)) =>
            {
                Some(candidates)
            }
            _ => None,
        })
        .expect("the search");
    assert!(candidates.contains(&Entity::Object(forest)));
    assert!(!candidates.contains(&Entity::Object(groves)));
    let found = t.named_on_battlefield("Evendo, Waking Haven");
    assert_eq!(found.len(), 1, "{}", t.dump_log());
    assert!(t.g.obj(found[0]).tapped);
    assert_eq!(named(&t, "Forest"), 0);
}

#[test]
fn facing_a_dilemma_triggers_before_the_modal_spell_resolves() {
    cr!("603.2", "700.17");
    ruling!(
        "Jett Reno, Problem Solver",
        "An ability that triggers whenever a player faces a dilemma will resolve before the spell or ability that caused it to trigger."
    );
    ruling!(
        "Tell Me What You See",
        "An ability that triggers whenever a player faces a dilemma will resolve before the spell or ability that caused it to trigger."
    );
    let mut t = TestGame::new(2);
    let jett = t.battlefield(P0, "Jett Reno, Problem Solver");
    let theirs = t.battlefield(P1, "Jett Reno, Problem Solver");
    t.battlefield(P0, "Tell Me What You See");
    t.lands(P0, "Plains", 2);
    // Not modal.
    let wall = t.hand(P0, "Savannah Lions");
    t.cast(P0, wall).go();
    t.resolve_all();
    assert_eq!(t.counters(jett, counters::PLUS1), 0);
    let salve = t.hand(P0, "Healing Salve");
    t.answer_yes(P0, true);
    t.cast(P0, salve).modes(&[0]).target(P0).go();
    t.settle();
    assert_eq!(t.stack_len(), 3, "{}", t.dump_log());
    t.resolve();
    t.resolve();
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.counters(jett, counters::PLUS1), 1, "{}", t.dump_log());
    assert_eq!(t.counters(theirs, counters::PLUS1), 0);
    assert!(t.in_hand(P0, "Tell Me What You See"));
    t.resolve_all();
    assert_eq!(t.life(P0), 23);
}

#[test]
fn queens_diamond_is_a_creature_at_eight() {
    cr!("722.2");
    ruling!(
        "Queen's Diamond",
        "it's not a creature unless it has the appropriate number of charge counters on it"
    );
    let mut t = TestGame::new(2);
    let d = t.battlefield(P0, "Queen's Diamond");
    set_counters(&mut t, d, counters::CHARGE, 7);
    assert!(!t.g.obj(d).chars.is(CardType::Creature));
    set_counters(&mut t, d, counters::CHARGE, 8);
    assert!(t.g.obj(d).chars.is(CardType::Creature));
    assert_eq!(t.pt(d), (5, 5));
    for k in [
        KeywordKind::Flying,
        KeywordKind::Vigilance,
        KeywordKind::Haste,
    ] {
        assert!(t.g.obj(d).chars.has_keyword(k));
    }
}

#[test]
fn hundred_battle_veteran_counts_kinds_of_counters_among_your_creatures() {
    cr!("611.3a", "122.1");
    let mut t = TestGame::new(2);
    let v = t.battlefield(P0, "Hundred-Battle Veteran");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    set_counters(&mut t, bears, counters::PLUS1, 2);
    set_counters(&mut t, bears, counters::STUN, 1);
    set_counters(&mut t, theirs, counters::CHARGE, 1);
    // Two kinds among yours, however many counters.
    set_counters(&mut t, v, counters::STUN, 1);
    assert_eq!(t.pt(v), (4, 2));
    set_counters(&mut t, v, counters::CHARGE, 1);
    assert_eq!(t.pt(v), (6, 6));
}

// --- "a Doctor spell or creature spell with doctor's companion" -------------------------

#[test]
fn rose_noble_draws_for_any_doctor_and_for_companion_creatures() {
    // What the second phrase's spells have ("with doctor's companion") is said of them
    // alone: no Doctor has it, being whose companion the others are (CR 702.124m).
    cr!("603.2", "702.124m");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Rose Noble");
    for (land, n) in [("Island", 5), ("Mountain", 5), ("Plains", 5), ("Forest", 2)] {
        t.lands(P0, land, n);
    }
    let mut cast = |name: &str| -> usize {
        let c = t.hand(P0, name);
        let before = t.hand_size(P0);
        t.cast(P0, c).go();
        t.resolve_all();
        assert_eq!(named(&t, name), 1, "{}", t.dump_log());
        t.hand_size(P0) + 1 - before
    };
    assert_eq!(cast("The War Doctor"), 1, "a Doctor");
    assert_eq!(
        cast("Sarah Jane Smith"),
        1,
        "a creature with doctor's companion"
    );
    assert_eq!(cast("Grizzly Bears"), 0, "neither");
}

// --- The Wrath of Khan ------------------------------------------------------------------

#[test]
fn the_wrath_of_khans_last_chapter_takes_a_nontoken_permanent_from_each_opponent() {
    cr!("101.4", "701.21a", "715.2b", "715.4");
    let mut t = TestGame::new(4);
    let saga = t.battlefield(P0, "The Wrath of Khan");
    set_counters(&mut t, saga, "lore", 2);
    let mine = t.battlefield(P0, "Hill Giant");
    // P1 has a land, a creature and a token; P2 only a token; P3 one artifact.
    let forest = t.battlefield(P1, "Forest");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let token = |t: &mut TestGame, p: PlayerId| -> ObjectId {
        let tc = mtg_engine::replacement::TokenCreate {
            chars: t.obj_now(bears).chars.clone(),
            card: None,
            tapped: false,
            attacking: None,
            copy_of: None,
            copy_exceptions: vec![],
        };
        t.g.create_tokens(p, tc, 1, None)[0]
    };
    let tokens = [token(&mut t, P1), token(&mut t, P2)];
    let ring = t.battlefield(P3, "Sol Ring");
    t.g.add_counters(Entity::Object(saga), "lore", 1, None);
    t.answer_choose(P1, &[Entity::Object(bears)]);
    let asked = t.asked().len();
    t.resolve_all();
    // Each chose among their nontoken permanents of any type; P2 has none.
    let offered: Vec<(PlayerId, Vec<Entity>)> = t
        .offered_since(asked)
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some((*p, candidates.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        offered,
        [
            (P1, vec![Entity::Object(forest), Entity::Object(bears)]),
            (P3, vec![Entity::Object(ring)]),
        ]
    );
    assert!(!t.on_battlefield(bears) && t.on_battlefield(forest));
    assert!(!t.on_battlefield(ring), "P3's only permanent");
    assert!(tokens.iter().all(|x| t.on_battlefield(*x)), "tokens stay");
    assert!(t.on_battlefield(mine), "{}", t.dump_log());
    // Its controller sacrifices the Saga itself after its last chapter.
    assert!(t.in_graveyard(P0, "The Wrath of Khan"));
}

// --- "each deal damage equal to their power" --------------------------------------------

#[test]
fn creatures_that_each_deal_damage_do_it_at_the_same_time() {
    cr!("120.4", "603.2c", "608.2c");
    ruling!(
        "Ripjaw Raptor",
        "If multiple sources deal damage to a creature with an enrage ability at the same time, most likely because multiple creatures blocked that creature, the enrage ability triggers only once."
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 3);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P0, "Llanowar Elves");
    let raptor = t.battlefield(P1, "Ripjaw Raptor");
    let hand = t.hand_size(P1);
    let s = t.hand(P0, "Allies at Last");
    t.cast(P0, s)
        .targets(&[Entity::Object(bears), Entity::Object(elves)])
        .target(raptor)
        .go();
    t.resolve_all();
    assert_eq!(t.g.obj(raptor).damage, 3, "{}", t.dump_log());
    assert_eq!(t.hand_size(P1), hand + 1, "one trigger");
}

// --- The round trip tells a misreading of these cards apart -----------------------------

/// `name` with `find` replaced by `replace` in one of its abilities, in JSON with sorted keys
/// (as `mtg-tools referent-sweep --dump-ast` prints them).
fn misread(name: &str, find: &str, replace: &str) -> CardDef {
    let mut def = (*mtg_engine::card::card(name)).clone();
    let abilities = def.faces.iter_mut().flat_map(|f| &mut f.chars.abilities);
    for a in abilities {
        let json = serde_json::to_value(a.as_ref()).unwrap().to_string();
        if json.contains(find) {
            let json = json.replacen(find, replace, 1);
            *a = Arc::new(serde_json::from_str(&json).unwrap());
            return def;
        }
    }
    panic!("{name}: no ability has {find}");
}

/// Compiled forms that say something else than the cards' texts, which the comparison took
/// for them when these cards first passed it (or takes them for if a wording it accepts
/// becomes too wide).
#[test]
fn misread_forms_of_cards_do_not_pass_the_round_trip() {
    use mtg_engine::oracle::render::compare::check_card;
    let kicked = r#"{"CostPaid":"kicker"}"#;
    let not_kicked = format!(r#""condition":{{"Not":{kicked}}},"distinct_from""#);
    let only_kicked = format!(r#""condition":{kicked},"distinct_from""#);
    let companion = r#"{"Custom":"dig:card with doctor's companion"}"#;
    let any_doctor = r#"{"Subtype":"Doctor"},"Spell""#;
    let onto_battlefield = concat!(
        r#""flipped":false,"noted_counters":false,"position":"Top","position_choice":[],"#,
        r#""tapped":false,"transformed":false,"with_counters":[],"with_mods":[],"zone":"Battlefield""#,
    );
    let forms: &[(&str, &str, &str, &str)] = &[
        (
            "the counter goes on her, not on the creature she copies",
            "Irma, Part-Time Mutant",
            r#""n":{"Const":1},"what":"This""#,
            r#""n":{"Const":1},"what":{"Target":0}"#,
        ),
        (
            "each creature's own power",
            "Band Together",
            r#"{"PowerOf":{"Var":3341}}"#,
            r#"{"PowerOf":{"Target":0}}"#,
        ),
        (
            "all the permanent cards, not any number of them",
            "Deep Space 9",
            r#""zone":"Battlefield"},"up_to":false"#,
            r#""zone":"Battlefield"},"up_to":true"#,
        ),
        (
            "a card from the hand looked at",
            "Elite Spellbinder",
            r#"{"InZone":"Hand"},{"OwnedBy":{"Target":0}}"#,
            r#"{"InZone":"Hand"},{"OwnedBy":"You"}"#,
        ),
        (
            "the planeswalker's controller, not yours",
            "Liliana's Defeat",
            r#"{"LoseLife":{"n":{"Const":3},"who":{"ControllerOf":{"Target":0}}}}"#,
            r#"{"LoseLife":{"n":{"Const":3},"who":{"ControllerOf":"This"}}}"#,
        ),
        (
            "the promotion counters, no others",
            "Beckett Mariner, Impetuous Ensign",
            r#"{"RemoveCounters":{"kind":"promotion""#,
            r#"{"RemoveCounters":{"kind":"+1/+1""#,
        ),
        (
            "the color is chosen each time",
            "Queen's Diamond",
            r#"{"Choose":{"kind":"Color","who":"You"}},"#,
            "",
        ),
        (
            "any Doctor spell",
            "Rose Noble",
            any_doctor,
            &format!("{any_doctor},{companion}"),
        ),
        (
            "any Plains card",
            "There's Coffee in that Nebula",
            r#"{"Subtype":"Plains"},"Card""#,
            r#"{"Subtype":"Plains"},"Card",{"ManaValue":["Le",{"Const":3}]}"#,
        ),
        (
            "only the creatures of the opponents who did",
            "Zagorka, Mother of Sanctum",
            r#"{"And":[{"Type":"Creature"},{"ControlledByPlayer":"Iterated"}]}"#,
            r#"{"Type":"Creature"}"#,
        ),
        (
            "for their next turn only",
            "Zagorka, Mother of Sanctum",
            r#"{"AddRestriction":{"duration":"EndOfTurn""#,
            r#"{"AddRestriction":{"duration":"Permanent""#,
        ),
        (
            "no target creature if it was kicked",
            "Mirror Universe Intrusion",
            &not_kicked,
            r#""condition":null,"distinct_from""#,
        ),
        (
            "no target creature unless it wasn't kicked",
            "Mirror Universe Intrusion",
            &not_kicked,
            &only_kicked,
        ),
        (
            "the opponent who controlled it, not its owner",
            "Rules of Acquisition",
            r#"{"Players":{"ControllerOf":{"Target":0}}}"#,
            r#"{"Players":{"OwnerOf":{"Target":0}}}"#,
        ),
        (
            "the opponent who controlled it, not who controls it now",
            "Rules of Acquisition",
            r#""who":{"Var":6617}"#,
            r#""who":{"ControllerOf":{"Target":0}}"#,
        ),
        (
            "the player whose zones were searched",
            "The End",
            r#""n":{"CountSel":{"Var":7033}},"who":{"ControllerOf":{"Target":0}}"#,
            r#""n":{"CountSel":{"Var":7033}},"who":{"OwnerOf":{"Target":0}}"#,
        ),
        (
            "only when you do",
            "Saheeli, Radiant Creator",
            r#""cond":"PrevHappened","otherwise":"Noop","then":{"Reflexive""#,
            r#""cond":"Always","otherwise":"Noop","then":{"Reflexive""#,
        ),
        (
            "each time a creature attacks, not once",
            "Tamiyo, Inquisitive Student // Tamiyo, Seasoned Scholar",
            r#""once":false,"trigger":{"UntilYourNextTurn""#,
            r#""once":true,"trigger":{"UntilYourNextTurn""#,
        ),
        (
            "it tempts you",
            "The Ring Goes South",
            r#"{"action":"TheRingTemptsYou","n":{"Const":1},"what":"None","who":"You"}"#,
            r#"{"action":"TheRingTemptsYou","n":{"Const":1},"what":"None","who":"EachPlayer"}"#,
        ),
        (
            "artifacts and creatures, not only artifact creatures",
            "Damping Matrix",
            r#"{"Or":[{"Type":"Artifact"},{"Type":"Creature"}]}"#,
            r#"{"And":[{"Type":"Artifact"},{"Type":"Creature"}]}"#,
        ),
        (
            "one creature spell",
            "Chainer, Nightmare Adept",
            r#""later_turn":false,"limit":1"#,
            r#""later_turn":false,"limit":null"#,
        ),
        (
            "any number of creature spells",
            "Benjamin Sisko, Besieged",
            r#""later_turn":false,"limit":null"#,
            r#""later_turn":false,"limit":1"#,
        ),
        (
            "each card while it's on top, not one of them",
            "The Lunar Whale",
            r#""later_turn":false,"limit":null"#,
            r#""later_turn":false,"limit":1"#,
        ),
        (
            "as many as the player likes",
            "The End",
            r#""up_to":true"#,
            r#""up_to":false"#,
        ),
        (
            "face up",
            "Auspicious Starrix",
            &format!(r#""face_down":false,{onto_battlefield}"#),
            &format!(r#""face_down":true,{onto_battlefield}"#),
        ),
    ];
    for (right, name, find, wrong) in forms {
        let r = check_card(&mtg_engine::card::card(name));
        assert!(r.pass, "{name}: {:?}", r.unmatched_rendered);
        let r = check_card(&misread(name, find, wrong));
        assert!(!r.pass, "{name} ({right}): {:?}", r.faces);
    }
}
