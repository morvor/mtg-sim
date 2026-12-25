//! Situations other engines got wrong (docs/other-engines/index.tsv, source
//! gorge-compliance): characteristics, layers and triggered abilities.

use crate::r_p008_common::hit_player;
use crate::r_p081_common::colors;
use crate::r_s01_common::{creatures, supported, tokens, triggers_on_stack, with_subtype};
use crate::r_s02_common::{create_token, destroy};
use crate::r_s06_common::{activate_containing, attach_new, has_kw};
use crate::r_s17_common::transform;
use crate::r_s24_common::choose_creature_type;
use crate::r_s25_common::{abilities_from, cast_new, name_now};
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn has_type(t: &TestGame, id: ObjectId, subtype: &str) -> bool {
    t.obj_now(id).chars.has_subtype(subtype)
}

fn is_creature(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).is(CardType::Creature)
}

fn declare(t: &mut TestGame, attackers: &[ObjectId]) {
    crate::r_s01_common::attack_with(
        t,
        &attackers
            .iter()
            .map(|a| (*a, Entity::Player(P1)))
            .collect::<Vec<_>>(),
    );
}

/// P0 crews `vehicle` with every other untapped creature they control.
fn crew(t: &mut TestGame, vehicle: ObjectId) {
    let by: Vec<_> = creatures(t, P0).into_iter().map(obj).collect();
    t.answer_choose(P0, &by);
    activate_containing(t, P0, vehicle, "Crew").unwrap();
}

#[test]
fn an_animated_changeling_artifact_is_still_every_creature_type() {
    cr!("702.73a", "205.1b");
    supported("Firdoch Core");
    // "{4}: This artifact becomes a 4/4 artifact creature until end of turn."
    let mut t = game();
    let core = t.battlefield(P0, "Firdoch Core");
    t.lands(P0, "Wastes", 4);
    activate_containing(&mut t, P0, core, "becomes").unwrap();
    t.resolve_all();
    assert!(is_creature(&t, core) && t.obj_now(core).is(CardType::Artifact));
    assert_eq!(t.pt(core), (4, 4));
    for ty in ["Shapeshifter", "Goblin", "Wizard", "Brushwagg"] {
        assert!(has_type(&t, core, ty), "{ty}");
    }
}

#[test]
fn each_mode_of_wild_shape_makes_its_own_creature_type() {
    cr!("700.2a", "205.1a", "613.1d", "613.4b");
    supported("Wild Shape");
    // "Until end of turn, target creature you control has that base power and toughness,
    // becomes that creature type, and gains that ability."
    for (mode, ty, pt, kw) in [
        (0, "Turtle", (1, 3), KeywordKind::Hexproof),
        (1, "Spider", (1, 5), KeywordKind::Reach),
        (2, "Elephant", (3, 3), KeywordKind::Trample),
    ] {
        let mut t = game();
        let memnite = t.battlefield(P0, "Memnite");
        t.lands(P0, "Forest", 1);
        let card = t.hand(P0, "Wild Shape");
        t.cast(P0, card).modes(&[mode]).target(memnite).go();
        t.resolve_all();
        let types: Vec<_> = t.obj_now(memnite).chars.subtypes.to_vec();
        assert_eq!(types, [ty], "no longer a Construct");
        assert_eq!(t.pt(memnite), pt);
        assert!(has_kw(&t, memnite, kw), "{ty}");
    }
}

#[test]
fn an_exhaust_ability_that_adds_mana_doesnt_use_the_stack() {
    cr!("605.1a", "605.3b", "702.177a");
    supported("Loot, the Pathfinder");
    // "Exhaust — {G}, {T}: Add three mana of any one color."
    let mut t = game();
    let loot = t.battlefield(P0, "Loot, the Pathfinder");
    t.lands(P0, "Forest", 2);
    t.lands(P0, "Island", 1);
    activate_containing(&mut t, P0, loot, "Add three mana").unwrap();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.g.player(P0).mana_pool.total(), 3);
    // A mana ability, but still an exhaust ability: only once, also after Loot untaps. Its
    // other exhaust abilities haven't been activated.
    t.g.objects[loot.0 as usize].tapped = false;
    assert!(activate_containing(&mut t, P0, loot, "Add three mana").is_err());
    activate_containing(&mut t, P0, loot, "Draw three cards").unwrap();
    assert_eq!(t.stack_len(), 1);
}

/// March of the World Ooze: "Creatures you control have base power and toughness 6/6 and are
/// Oozes in addition to their other types."
#[test]
fn an_effect_on_creatures_waits_for_the_effect_that_makes_a_vehicle_a_creature() {
    cr!("613.8a", "613.8b", "613.6");
    supported("March of the World Ooze");
    // Crewed after March entered.
    let mut t = game();
    t.battlefield(P0, "March of the World Ooze");
    let drifter = t.battlefield(P0, "Dune Drifter");
    t.battlefield(P0, "Grizzly Bears");
    assert!(!has_type(&t, drifter, "Ooze"));
    crew(&mut t, drifter);
    t.resolve_all();
    assert!(is_creature(&t, drifter));
    assert!(has_type(&t, drifter, "Ooze") && has_type(&t, drifter, "Vehicle"));
    assert_eq!(t.pt(drifter), (6, 6));

    // Animated by another permanent's ability.
    supported("Guidelight Matrix");
    let mut t = game();
    t.battlefield(P0, "March of the World Ooze");
    let matrix = t.battlefield(P0, "Guidelight Matrix");
    let drifter = t.battlefield(P0, "Dune Drifter");
    t.lands(P0, "Wastes", 2);
    t.answer_targets(P0, &[obj(drifter)]);
    activate_containing(&mut t, P0, matrix, "Vehicle").unwrap();
    t.resolve_all();
    assert!(is_creature(&t, drifter) && has_type(&t, drifter, "Ooze"));
    assert_eq!(t.pt(drifter), (6, 6));

    // Midnight Mangler: "During turns other than yours, this Vehicle is an artifact
    // creature", whichever of the two is older.
    supported("Midnight Mangler");
    for march_first in [true, false] {
        let mut t = TestGame::new(2);
        if march_first {
            t.battlefield(P0, "March of the World Ooze");
        }
        let mangler = t.battlefield(P0, "Midnight Mangler");
        if !march_first {
            t.battlefield(P0, "March of the World Ooze");
        }
        t.set_step(P0, Step::PrecombatMain);
        t.g.recompute();
        assert!(!is_creature(&t, mangler) && !has_type(&t, mangler, "Ooze"));
        t.set_step(P1, Step::PrecombatMain);
        t.g.recompute();
        assert!(is_creature(&t, mangler) && has_type(&t, mangler, "Ooze"));
        assert_eq!(t.pt(mangler), (6, 6), "March first: {march_first}");
    }
}

#[test]
fn lifecraft_engine_gives_its_type_to_a_vehicle_crewed_later() {
    cr!("613.8a", "613.8b", "613.4c");
    supported("Lifecraft Engine");
    // "As this Vehicle enters, choose a creature type. Vehicle creatures you control are the
    // chosen creature type in addition to their other types. Each creature you control of
    // the chosen type other than this Vehicle gets +1/+1."
    let mut t = game();
    crate::r_s24_common::choose_creature_type(&mut t, P0, "Goblin");
    let engine = t.enter(P0, "Lifecraft Engine");
    t.settle();
    let drifter = t.battlefield(P0, "Dune Drifter");
    let goblin = t.battlefield(P0, "Raging Goblin");
    t.battlefield(P0, "Hill Giant");
    assert_eq!(t.pt(goblin), (2, 2));
    crew(&mut t, drifter);
    t.resolve_all();
    assert!(has_type(&t, drifter, "Goblin"));
    assert_eq!(t.pt(drifter), (4, 4));
    assert!(!has_type(&t, engine, "Goblin"), "not a creature");
    t.battlefield(P0, "Craw Wurm");
    crew(&mut t, engine);
    t.resolve_all();
    assert!(has_type(&t, engine, "Goblin"));
    assert_eq!(t.pt(engine), (4, 4), "other than this Vehicle");
}

#[test]
fn a_back_faces_loyalty_ability_outlives_the_planeswalker_as_that_face() {
    cr!("113.7a", "704.5i", "712.6a", "712.6d");
    supported("Oko, Lorwyn Liege // Oko, Shadowmoor Scion");
    // −3: "Create two 3/3 green Elk creature tokens."; −6: "Choose a creature type. You get an
    // emblem with 'Creatures you control of the chosen type get +3/+3 and have vigilance and
    // hexproof.'"
    for (loyalty, ability) in [(3, "Elk creature tokens"), (6, "Choose a creature type")] {
        let mut t = game();
        let oko = t.battlefield(P0, "Oko, Lorwyn Liege // Oko, Shadowmoor Scion");
        transform(&mut t, oko);
        t.g.add_counters(obj(oko), "loyalty", loyalty - 3, None);
        assert_eq!(t.counters(oko, "loyalty"), loyalty);
        activate_containing(&mut t, P0, oko, ability).unwrap();
        t.settle();
        // No loyalty is left, so Oko is put into the graveyard, a card with its front face's
        // characteristics; the ability's source was the back face.
        assert!(t.in_graveyard(P0, "Oko, Lorwyn Liege"));
        assert_eq!(abilities_from(&t, oko).len(), 1);
        assert_eq!(t.g.obj(oko).chars.name, "Oko, Shadowmoor Scion");
        if loyalty == 3 {
            t.resolve_all();
            assert_eq!(with_subtype(&t, P0, "Elk").len(), 2);
        } else {
            choose_creature_type(&mut t, P0, "Elk");
            t.resolve_all();
            let elk = create_token(&mut t, P0, "Elk");
            t.g.recompute();
            assert_eq!(t.pt(elk), (4, 4));
            assert!(has_kw(&t, elk, KeywordKind::Vigilance));
        }
    }
}

#[test]
fn a_room_has_only_its_unlocked_halfs_color() {
    cr!("709.5", "709.5d", "202.2");
    use Color::*;
    for (room, halves) in [
        ("Restricted Office // Lecture Hall", [White, Blue]),
        ("Roaring Furnace // Steaming Sauna", [Red, Blue]),
        ("Smoky Lounge // Misty Salon", [Red, Blue]),
    ] {
        supported(room);
        for half in 0..2u8 {
            let mut t = game();
            for land in ["Plains", "Island", "Mountain", "Wastes"] {
                t.lands(P0, land, 5);
            }
            let card = t.hand(P0, room);
            t.cast(P0, card).method(CastMethod::Half(half)).go();
            t.resolve_all();
            assert!(t.on_battlefield(card));
            let it = halves[half as usize];
            assert_eq!(colors(&t, card), [it], "{room}, half {half}");
            // Unlocking the other half gives the permanent that half's mana cost too.
            let room_now = t.g.current(card);
            assert!(rooms::unlock(&mut t.g, room_now, 1 - half as usize, P0));
            t.settle();
            assert_eq!(colors(&t, card).len(), 2, "{room}");
        }
    }
}

#[test]
fn a_spells_own_cast_trigger_doesnt_count_the_spell_as_another() {
    cr!("603.4", "707.10f");
    supported("Sage of the Skies");
    // "When you cast this spell, if you've cast another spell this turn, copy this spell."
    let mut t = game();
    cast_new(&mut t, P0, "Sage of the Skies", &[]);
    t.settle();
    assert_eq!(t.stack_len(), 1, "no trigger");
    t.resolve_all();
    assert_eq!(creatures(&t, P0).len(), 1);
    // As the second spell of the turn.
    cast_new(&mut t, P0, "Sage of the Skies", &[]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert_eq!(creatures(&t, P0).len(), 3);
    assert_eq!(tokens(&t, P0).len(), 1);
    // An opponent's spell isn't one you've cast.
    let mut t = game();
    cast_new(&mut t, P1, "Opt", &[]);
    t.resolve_all();
    cast_new(&mut t, P0, "Sage of the Skies", &[]);
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn sanar_leaves_a_revealed_card_of_a_color_you_dont_have() {
    cr!("105.2", "608.2c");
    supported("Sanar, Innovative First-Year");
    // Sanar alone is blue and red: two nonland cards are revealed, and the green one can't
    // be exiled for either color.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Sanar, Innovative First-Year");
    let ids = crate::r_p144_common::on_top(&mut t, P0, &["Grizzly Bears", "Opt"]);
    t.answer_choose(P0, &[obj(ids[0]), obj(ids[1])]);
    t.answer_choose(P0, &[obj(ids[0])]);
    t.set_step(P0, Step::Draw);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    assert_eq!(t.zone(ids[0]), Zone::Library(P0), "{}", t.dump_log());
    // The blue one can.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Sanar, Innovative First-Year");
    let ids = crate::r_p144_common::on_top(&mut t, P0, &["Grizzly Bears", "Opt"]);
    t.answer_choose(P0, &[obj(ids[1])]);
    t.set_step(P0, Step::Draw);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    assert_eq!(t.zone(ids[0]), Zone::Library(P0));
    assert!(matches!(t.zone(ids[1]), Zone::Exile));
}

#[test]
fn only_the_face_that_is_up_reduces_the_cost() {
    cr!("712.6c", "712.6d", "601.2f");
    supported("Serah Farron // Crystallized Serah");
    // Both faces say "The first legendary creature spell you cast each turn costs {2} less to
    // cast": Yargle, Glutton of Urborg ({4}{B}) costs {2}{B}, not {B}, whichever is up.
    for back in [false, true] {
        for (swamps, castable) in [(2, false), (3, true)] {
            let mut t = game();
            let serah = t.battlefield(P0, "Serah Farron // Crystallized Serah");
            if back {
                transform(&mut t, serah);
                assert_eq!(name_now(&t, serah), "Crystallized Serah");
            }
            t.lands(P0, "Swamp", swamps);
            let yargle = t.hand(P0, "Yargle, Glutton of Urborg");
            assert_eq!(
                t.cast(P0, yargle).try_go().is_ok(),
                castable,
                "back: {back}, {swamps} Swamps"
            );
        }
    }
}

#[test]
fn a_once_each_turn_death_trigger_doesnt_trigger_again_as_its_source_dies() {
    cr!("603.2", "603.10a");
    supported("Grand Nagus Zek");
    // "Whenever another creature dies, create a Treasure token. This ability triggers only
    // once each turn."
    for earlier in [true, false] {
        let mut t = game();
        let zek = t.battlefield(P0, "Grand Nagus Zek");
        let first = t.battlefield(P1, "Grizzly Bears");
        t.battlefield(P1, "Hill Giant");
        if earlier {
            destroy(&mut t, first);
            t.resolve_all();
            assert_eq!(with_subtype(&t, P0, "Treasure").len(), 1);
        }
        cast_new(&mut t, P0, "Day of Judgment", &[]);
        t.resolve_all();
        assert!(!t.on_battlefield(zek));
        // Once in the turn, whether two creatures die at the same time as Zek or one of them
        // died before.
        assert_eq!(with_subtype(&t, P0, "Treasure").len(), 1, "{earlier}");
    }
    // It triggers again in the next turn, and then as it dies with another creature.
    let mut t = game();
    t.battlefield(P0, "Grand Nagus Zek");
    let first = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Hill Giant");
    destroy(&mut t, first);
    t.resolve_all();
    t.advance_to(P1, Step::PrecombatMain);
    cast_new(&mut t, P1, "Day of Judgment", &[]);
    t.resolve_all();
    assert_eq!(with_subtype(&t, P0, "Treasure").len(), 2);
}

#[test]
fn a_return_ability_doesnt_move_the_card_after_it_left_and_came_back() {
    cr!("400.7", "113.7a");
    supported("Reassembling Skeleton");
    supported("Hungry Ghoul");
    // Two return abilities are on the stack. The later one returns the Skeleton, which is
    // sacrificed: the card in the graveyard is a new object, and the first ability can't
    // find it.
    let mut t = game();
    let skeleton = t.graveyard(P0, "Reassembling Skeleton");
    let ghoul = t.battlefield(P0, "Hungry Ghoul");
    t.lands(P0, "Swamp", 5);
    t.activate(P0, skeleton, 0, &[]).unwrap();
    t.activate(P0, skeleton, 0, &[]).unwrap();
    t.resolve();
    assert!(t.on_battlefield(skeleton));
    t.answer_choose_moved(P0, &[obj(skeleton)]);
    t.activate(P0, ghoul, 0, &[]).unwrap();
    assert!(t.in_graveyard(P0, "Reassembling Skeleton"));
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Reassembling Skeleton"));
    assert_eq!(t.counters(ghoul, "+1/+1"), 1);
}

#[test]
fn leaving_the_graveyard_together_doesnt_trigger_a_card_that_left_with_them() {
    cr!("603.10a", "113.6");
    supported("Rot Farm Mortipede");
    supported("Rise of the Dark Realms");
    // "Whenever one or more creature cards leave your graveyard, this creature gets +1/+0 and
    // gains menace and lifelink until end of turn." The event finds it in the graveyard, where
    // the ability doesn't function.
    let mut t = game();
    let mortipede = t.graveyard(P0, "Rot Farm Mortipede");
    t.graveyard(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Rise of the Dark Realms", &[]);
    t.resolve();
    assert!(t.on_battlefield(mortipede));
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.pt(mortipede), (3, 4));
    // One that was on the battlefield already triggers.
    let mut t = game();
    let mortipede = t.battlefield(P0, "Rot Farm Mortipede");
    t.graveyard(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Rise of the Dark Realms", &[]);
    t.resolve_all();
    assert_eq!(t.pt(mortipede), (4, 4));
}

#[test]
fn an_aura_follows_its_creature_into_the_graveyard_in_the_next_check() {
    cr!("704.3", "704.5f", "704.5g", "704.5m", "404.1");
    // The Aura is older than the second creature. Both creatures die in one check of the
    // state-based actions, the Aura only in the next: it ends up on top.
    for (spell, card) in [
        ("Darkness Descends", "toughness 0"),
        ("Pyroclasm", "lethal damage"),
    ] {
        supported(spell);
        let mut t = game();
        let bears = t.battlefield(P1, "Grizzly Bears");
        attach_new(&mut t, P1, "Pacifism", bears);
        t.battlefield(P1, "Goblin Piker");
        cast_new(&mut t, P0, spell, &[]);
        t.resolve_all();
        let names: Vec<_> =
            t.g.player(P1)
                .graveyard
                .iter()
                .map(|c| t.g.obj(*c).chars.name.to_string())
                .collect();
        assert_eq!(names.len(), 3, "{card}");
        assert_eq!(names[2], "Pacifism", "{card}: {names:?}");
    }
}

#[test]
fn a_granted_combat_damage_to_a_player_trigger_ignores_damage_to_a_blocker() {
    cr!("603.2", "510.2");
    supported("Biorganic Carapace");
    // "Equipped creature gets +2/+2 and has 'Whenever this creature deals combat damage to a
    // player, draw a card for each modified creature you control.'"
    for blocked in [true, false] {
        let mut t = game();
        let bears = t.battlefield(P0, "Grizzly Bears");
        attach_new(&mut t, P0, "Biorganic Carapace", bears);
        let wall = t.battlefield(P1, "Wall of Stone");
        let hand = t.hand_size(P0);
        let blocks = [(wall, bears)];
        t.attack(
            &[(bears, Entity::Player(P1))],
            if blocked { &blocks } else { &[] },
        );
        assert_eq!(t.obj_now(wall).damage, if blocked { 4 } else { 0 });
        assert_eq!(t.hand_size(P0), hand + usize::from(!blocked));
    }
}

#[test]
fn valiant_counts_only_its_controllers_targeting() {
    cr!("603.2", "601.2c");
    supported("Nettle Guard");
    // "Valiant — Whenever this creature becomes the target of a spell or ability you control
    // for the first time each turn, it gets +0/+2 until end of turn."
    let mut t = game();
    let guard = t.battlefield(P0, "Nettle Guard");
    cast_new(&mut t, P1, "Giant Growth", &[obj(guard)]);
    t.settle();
    assert_eq!(t.stack_len(), 1, "an opponent's spell");
    t.resolve_all();
    assert_eq!(t.pt(guard), (6, 4));
    cast_new(&mut t, P0, "Giant Growth", &[obj(guard)]);
    t.settle();
    assert_eq!(t.stack_len(), 2, "your first");
    t.resolve_all();
    assert_eq!(t.pt(guard), (9, 9));
    cast_new(&mut t, P0, "Giant Growth", &[obj(guard)]);
    t.settle();
    assert_eq!(t.stack_len(), 1, "your second");
}

#[test]
fn if_its_a_creature_sees_a_stationed_spacecraft() {
    cr!("608.2c", "722.2b");
    supported("Shields Up!");
    supported("Enterprise NX-01");
    // "Target artifact or creature you control gains hexproof and indestructible until end of
    // turn. If it's a creature, put a +1/+1 counter on it." Enterprise NX-01 is a creature
    // only with six or more charge counters.
    for charge in [5, 6] {
        let mut t = game();
        let ship = t.battlefield(P0, "Enterprise NX-01");
        t.g.add_counters(obj(ship), "charge", charge, None);
        t.g.recompute();
        cast_new(&mut t, P0, "Shields Up!", &[obj(ship)]);
        t.resolve_all();
        assert_eq!(is_creature(&t, ship), charge == 6);
        assert_eq!(t.counters(ship, "+1/+1"), u32::from(charge == 6));
        assert!(has_kw(&t, ship, KeywordKind::Hexproof));
        assert!(has_kw(&t, ship, KeywordKind::Indestructible));
    }
    // The other cards that look for a creature see a ship, too: D-7 Battle Cruiser is red and,
    // at 8+, a 3/3 creature.
    for name in [
        "Teyo, Diamondblade Mage",
        "Teyo, Lightshield Expert",
        "Splinter & Leo, Father & Son",
        "Raft Security Officer",
        "Mangara's Equity",
        "Circle of Solace",
    ] {
        supported(name);
        for charge in [7, 8] {
            let mut t = game();
            let ship = t.battlefield(P0, "D-7 Battle Cruiser");
            t.g.add_counters(obj(ship), "charge", charge, None);
            t.g.recompute();
            let seen = match name {
                // "... costs {1} less to activate if it targets a creature with power 3 or less."
                "Raft Security Officer" => {
                    let officer = t.battlefield(P0, name);
                    t.lands(P0, "Wastes", 1);
                    let _ = t.activate(P0, officer, 0, &[obj(ship)]);
                    t.resolve_all();
                    t.obj_now(ship).tapped
                }
                // "Whenever a creature of the chosen color deals damage to you ..."
                "Mangara's Equity" => {
                    t.answer(P0, DecisionKind::Option, Answer::Index(1));
                    t.enter(P0, name);
                    hit_player(&mut t, ship, P0, 2);
                    t.resolve_all();
                    t.obj_now(ship).damage == 2
                }
                // "The next time a creature of the chosen type would deal damage to you ..."
                "Circle of Solace" => {
                    t.battlefield(P0, "Maskwood Nexus");
                    choose_creature_type(&mut t, P0, "Goblin");
                    let circle = t.enter(P0, name);
                    t.lands(P0, "Plains", 2);
                    activate_containing(&mut t, P0, circle, "chosen type").unwrap();
                    t.resolve_all();
                    hit_player(&mut t, ship, P0, 2);
                    t.life(P0) == 20
                }
                // "If it's a creature", and for Splinter & Leo "each other creature".
                _ => {
                    let teyo = name.starts_with("Teyo");
                    let target = if teyo { obj(ship) } else { Entity::Player(P0) };
                    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
                    t.answer_targets(P0, &[target]);
                    t.enter(P0, name);
                    t.resolve_all();
                    t.counters(ship, "+1/+1") == 1
                }
            };
            assert_eq!(seen, charge == 8, "{name}");
        }
    }
}

#[test]
fn a_condition_right_after_the_trigger_event_stops_it_from_triggering() {
    cr!("603.4");
    // Redemptor Dreadnought: "Whenever this creature attacks, if a card is exiled with it, it
    // gets +X/+X until end of turn, where X is the power of the exiled card."
    supported("Redemptor Dreadnought");
    for exile in [false, true] {
        let mut t = game();
        let wurm = t.graveyard(P0, "Craw Wurm");
        t.lands(P0, "Wastes", 5);
        let dread = t.hand(P0, "Redemptor Dreadnought");
        t.answer(
            P0,
            DecisionKind::OptionalCost,
            mtg_engine::decision::Answer::Bool(exile),
        );
        if exile {
            t.answer_choose(P0, &[obj(wurm)]);
        }
        t.cast(P0, dread).go();
        t.resolve_all();
        assert_eq!(t.in_exile("Craw Wurm"), exile);
        let dread = t.g.current(dread);
        t.g.objects[dread.0 as usize].summoning_sick = false;
        declare(&mut t, &[dread]);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(exile));
        t.resolve_all();
        assert_eq!(t.pt(dread), if exile { (10, 10) } else { (4, 4) });
    }
    // Evercoat Ursine: "Whenever this creature deals combat damage to a player, if there are
    // cards exiled with it, you may play one of them ..."
    supported("Evercoat Ursine");
    for hidden in [false, true] {
        let mut t = game();
        // Its hideaway abilities have exiled cards only if it entered with cards to look at.
        let ursine = if hidden {
            crate::r_p144_common::on_top(&mut t, P0, &["Forest", "Grizzly Bears", "Opt"]);
            let ursine = t.enter(P0, "Evercoat Ursine");
            t.resolve_all();
            assert_eq!(t.g.exile.len(), 2);
            t.g.objects[ursine.0 as usize].summoning_sick = false;
            ursine
        } else {
            t.battlefield(P0, "Evercoat Ursine")
        };
        declare(&mut t, &[ursine]);
        t.advance_to(P0, Step::CombatDamage);
        assert_eq!(t.life(P1), 14);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(hidden), "cards exiled: {hidden}");
    }
}

#[test]
fn veteran_survivor_counts_the_cards_exiled_with_this_object() {
    cr!("607.2a", "400.7");
    supported("Veteran Survivor");
    // "Survival — At the beginning of your second main phase, if this creature is tapped,
    // exile up to one target card from a graveyard. As long as there are three or more cards
    // exiled with this creature, it gets +3/+3 and has hexproof."
    let mut t = game();
    let vet = t.battlefield(P0, "Veteran Survivor");
    for n in 1..=3 {
        t.advance_to(P0, Step::BeginningOfCombat);
        let food = t.graveyard(P1, "Shock");
        assert_eq!(t.pt(vet), (2, 1), "{} exiled", n - 1);
        let id = t.g.current(vet);
        t.g.objects[id.0 as usize].tapped = true;
        t.answer_targets(P0, &[obj(food)]);
        t.advance_to(P0, Step::PostcombatMain);
        t.resolve_all();
        assert!(matches!(t.zone(food), Zone::Exile), "{}", t.dump_log());
        if n < 3 {
            t.advance_to(P1, Step::PrecombatMain);
        }
    }
    assert_eq!(t.pt(vet), (5, 4));
    assert!(has_kw(&t, vet, KeywordKind::Hexproof));
    // The three cards aren't exiled with the object it becomes by leaving and returning.
    cast_new(&mut t, P0, "Cloudshift", &[obj(vet)]);
    t.resolve_all();
    assert!(t.on_battlefield(vet));
    assert_eq!(t.pt(vet), (2, 1));
    assert!(!has_kw(&t, vet, KeywordKind::Hexproof));
}

#[test]
fn living_brain_triggers_on_your_turn_only() {
    cr!("603.2b", "603.3d");
    supported("Living Brain, Mechanical Marvel");
    // "At the beginning of combat on your turn, target non-Equipment artifact you control
    // becomes an artifact creature with base power and toughness 3/3 until end of turn. Untap
    // it."
    let mut t = game();
    let brain = t.battlefield(P0, "Living Brain, Mechanical Marvel");
    let ring = t.battlefield(P0, "Sol Ring");
    t.battlefield(P0, "Bonesplitter");
    t.battlefield(P1, "Sol Ring");
    let id = t.g.current(ring);
    t.g.objects[id.0 as usize].tapped = true;
    let from = t.asked().len();
    t.answer_targets(P0, &[obj(ring)]);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(triggers_on_stack(&t, "artifact"), 1);
    let offered = crate::r_s02_common::target_candidates(&t, P0, from);
    assert_eq!(offered[0].len(), 2, "no Equipment, nothing of P1's");
    assert!(offered[0].contains(&obj(brain)) && offered[0].contains(&obj(ring)));
    t.resolve_all();
    assert!(is_creature(&t, ring) && !t.obj_now(ring).tapped);
    assert_eq!(t.pt(ring), (3, 3));
    t.advance_to(P1, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn a_cost_of_x_defined_by_the_exiled_card_cant_be_paid_without_one() {
    cr!("107.3c", "602.2b", "607.2a");
    ruling!(
        "Prototype Portal",
        "You may not activate the second ability if no card has been exiled with Prototype Portal. In that case, the value of {X} is undefined and can't be paid."
    );
    // Soul Foundry: "{X}, {T}: Create a token that's a copy of the exiled card. X is the mana
    // value of that card." Elite Arcanist: "{X}, {T}: Copy the exiled card. ... X is the mana
    // value of the exiled card." The same words as the Portal's, so not {0} (CR 107.2) either.
    for (name, card) in [
        ("Prototype Portal", "Ornithopter"),
        ("Soul Foundry", "Memnite"),
        ("Elite Arcanist", "Shock"),
    ] {
        supported(name);
        // A card that has left exile again is no longer "the exiled card".
        for (exiled, gone) in [(false, false), (true, false), (true, true)] {
            let mut t = game();
            let card_id = t.hand(P0, card);
            t.answer_yes(P0, exiled);
            t.answer_choose_moved(P0, &[obj(card_id)]);
            let it = t.enter(P0, name);
            t.resolve_all();
            assert_eq!(t.in_exile(card), exiled, "{name}");
            t.clear_answers();
            if gone {
                let in_exile = t.g.current(card_id);
                cast_new(&mut t, P0, "Pull from Eternity", &[obj(in_exile)]);
                t.resolve_all();
                assert!(t.in_graveyard(P0, card), "{name}");
            }
            t.g.objects[it.0 as usize].summoning_sick = false;
            t.lands(P0, "Wastes", 3);
            let activated = t.activate(P0, it, 0, &[]).is_ok();
            assert_eq!(activated, exiled && !gone, "{name}");
        }
    }
}

#[test]
fn a_creature_needs_its_tap_symbol_for_an_ability_equipment_gives_it() {
    cr!("602.5a", "302.6", "107.5");
    supported("Lotus Ring");
    // "Equipped creature ... has ... '{T}, Sacrifice this creature: Add three mana of any one
    // color.'"
    let mut t = game();
    let sick = t.battlefield_sick(P0, "Grizzly Bears");
    attach_new(&mut t, P0, "Lotus Ring", sick);
    assert!(activate_containing(&mut t, P0, sick, "Add three").is_err());
    let mut t = game();
    let bears = t.battlefield(P0, "Grizzly Bears");
    attach_new(&mut t, P0, "Lotus Ring", bears);
    t.g.objects[bears.0 as usize].tapped = true;
    assert!(activate_containing(&mut t, P0, bears, "Add three").is_err());
    t.g.objects[bears.0 as usize].tapped = false;
    activate_containing(&mut t, P0, bears, "Add three").unwrap();
    assert_eq!(t.g.player(P0).mana_pool.total(), 3);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
}
