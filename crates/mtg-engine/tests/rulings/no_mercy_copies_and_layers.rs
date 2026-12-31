//! Situations of the question set No Mercy (docs/question-sets/README.md), in our own
//! words: copies (CR 707), continuous effects and their order (CR 613), and objects that
//! change zones or status with effects on them.

use crate::no_mercy_common::*;
use crate::r_s01_common::stack_library;
use crate::r_s06_common::{attach_new, attached_to};
use crate::r_s11_common::{can_turn_face_up, manifest_card, turn_face_up};
use crate::r_s17_common::transform;
use crate::r_s24_common::controller;
use crate::rulesguru_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_gargantuan_copying_tarmogoyf_has_no_abilities() {
    cr!("707.9d", "707.2", "613.4b", "613.4c");
    question!("no-mercy", "1-11");
    ruling!(
        "Quicksilver Gargantuan",
        "If the chosen creature has a characteristic-defining ability"
    );
    let mut t = game(&[
        "Tarmogoyf",
        "Muraganda Petroglyphs",
        "Quicksilver Gargantuan",
    ]);
    let goyf = t.battlefield(P0, "Tarmogoyf");
    t.battlefield(P0, "Muraganda Petroglyphs");
    t.graveyard(P1, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(goyf)]);
    let copy = cast_out(&mut t, P0, "Quicksilver Gargantuan", "UUCCCCC", &[]);
    assert_eq!(t.obj_now(copy).chars.name, "Tarmogoyf");
    // The ability that would define its power and toughness isn't copied: a 7/7 without
    // abilities, and +2/+2 for that.
    assert_eq!(ability_count(&mut t, copy), 0);
    assert_eq!((t.pt(copy), t.pt(goyf)), ((9, 9), (1, 2)));
}

#[test]
fn a_werewolf_that_became_the_back_face_of_another_transforms_into_it() {
    cr!("701.27a", "701.27f", "707.8", "707.2");
    question!("no-mercy", "1-13");
    let mut t = game(&["Huntmaster of the Fells", "Gatstaf Shepherd", "Mirrorweave"]);
    let ravager = t.battlefield(P1, "Huntmaster of the Fells");
    transform(&mut t, ravager);
    t.resolve_all();
    assert_eq!(t.obj_now(ravager).chars.name, "Ravager of the Fells");
    let shepherd = t.battlefield(P0, "Gatstaf Shepherd");
    upkeep(&mut t, P0, P1);
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    let life = t.life(P1);
    put_on_stack(&mut t, P0, "Mirrorweave", "WWCC", &[obj(ravager)]);
    t.resolve();
    t.settle();
    // It's a copy of the back face, with its own front face up.
    t.g.recompute();
    assert_eq!(t.obj_now(shepherd).chars.name, "Ravager of the Fells");
    assert_eq!(t.obj_now(shepherd).face, object::FaceState::Front);
    // It transforms, is still a copy, and so has "transforms into Ravager of the Fells".
    t.answer_targets(P0, &[pl(P1)]);
    t.answer_targets(P0, &[obj(ravager)]);
    t.resolve_all();
    assert_eq!(t.obj_now(shepherd).face, object::FaceState::Back);
    assert_eq!(t.obj_now(shepherd).chars.name, "Ravager of the Fells");
    assert_eq!(t.life(P1), life - 2, "{}", t.dump_log());
    assert_eq!(t.obj_now(ravager).damage, 2);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.obj_now(shepherd).chars.name, "Gatstaf Howler");
    assert_eq!(t.pt(shepherd), (3, 3));
}

#[test]
fn heliod_turned_into_a_weird_short_of_devotion_is_no_creature() {
    cr!("613.6", "205.3d", "208.3", "702.102a", "700.5");
    question!("no-mercy", "1-16");
    ruling!(
        "Heliod, God of the Sun",
        "If an effect causes a God to lose all abilities, its ability that causes it to stop being a creature still applies if appropriate"
    );
    let mut t = game(&["Heliod, God of the Sun", "Turn // Burn"]);
    let heliod = t.battlefield(P0, "Heliod, God of the Sun");
    let cadets: Vec<ObjectId> = (0..4).map(|_| t.battlefield(P0, "Eager Cadet")).collect();
    assert_eq!(types(&mut t, heliod), "Creature Enchantment — God");
    cast_method(
        &mut t,
        P1,
        "Turn // Burn",
        "URCCC",
        CastMethod::Keyword(KeywordKind::Fuse),
        &[obj(heliod), obj(cadets[0])],
    );
    t.resolve_all();
    assert!(!t.on_battlefield(cadets[0]));
    assert_eq!(types(&mut t, heliod), "Enchantment");
    assert_eq!(colors(&mut t, heliod), "R");
    assert_eq!(ability_count(&mut t, heliod), 0);
    let c = &t.obj_now(heliod).chars;
    assert_eq!(c.name, "Heliod, God of the Sun");
    assert!(c.supertypes.contains(types::Supertype::Legendary));
}

#[test]
fn a_mutavault_mutated_by_an_aura_phases_back_in_with_it() {
    cr!("702.26d", "702.26f", "702.26g", "303.4m", "613.1d", "613.1f");
    question!("no-mercy", "2-5");
    let mut t = game(&["Mutavault", "Darksteel Mutation", "Reality Ripple"]);
    let vault = t.battlefield(P0, "Mutavault");
    use_ability(&mut t, P0, vault, "becomes", "C", &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.pt(vault), (2, 2));
    let aura = cast_out(&mut t, P0, "Darksteel Mutation", "WC", &[obj(vault)]);
    assert_eq!(types(&mut t, vault), "Artifact Creature — Insect");
    cast_out(&mut t, P0, "Reality Ripple", "UC", &[obj(vault)]);
    assert!(t.obj_now(vault).phased_out && t.obj_now(aura).phased_out);
    t.advance_to(P1, Step::Upkeep);
    assert!(t.obj_now(vault).phased_out && t.obj_now(aura).phased_out);
    t.advance_to(P0, Step::Upkeep);
    assert!(!t.obj_now(vault).phased_out && !t.obj_now(aura).phased_out);
    // Its own animation is over; the Aura's effect is on whatever it's attached to.
    assert_eq!(attached_to(&t, aura), Some(obj(vault)));
    assert_eq!(types(&mut t, vault), "Artifact Creature — Insect");
    assert_eq!(t.pt(vault), (0, 1));
    assert!(has(&mut t, vault, KeywordKind::Indestructible));
    assert_eq!(ability_count(&mut t, vault), 1);
}

#[test]
fn an_angler_that_becomes_a_soulflayer_didnt_exile_its_cards_with_that_delve_ability() {
    cr!("607.5", "607.2q", "607.2a", "702.66a");
    question!("no-mercy", "2-12");
    let mut t = game(&[
        "Gurmag Angler",
        "Soulflayer",
        "Blight Herder",
        "Cytoshape",
        "Wind Drake",
        "Thraben Valiant",
        "Anaba Bodyguard",
        "Sedge Scorpion",
    ]);
    let delve = |t: &mut TestGame, name: &str, mana: &str, cards: [&str; 2]| {
        let fuel = cards.map(|c| t.graveyard(P0, c));
        t.answer_choose(P0, &fuel.map(obj));
        let spell = cast_out(t, P0, name, mana, &[]);
        assert!(fuel.iter().all(|c| t.zone(*c) == Zone::Exile), "{name}");
        (spell, fuel)
    };
    let cards = ["Wind Drake", "Thraben Valiant"];
    let (angler, a) = delve(&mut t, "Gurmag Angler", "BCCCC", cards);
    let cards = ["Anaba Bodyguard", "Sedge Scorpion"];
    let (flayer, f) = delve(&mut t, "Soulflayer", "BBCC", cards);
    t.set_step(P1, Step::PrecombatMain);
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[obj(t.g.current(a[0])), obj(t.g.current(f[0]))]);
    cast_out(&mut t, P1, "Blight Herder", "CCCCC", &[]);
    assert!(t.in_graveyard(P0, "Wind Drake") && t.in_graveyard(P0, "Anaba Bodyguard"));
    // Soulflayer keeps what the cards that were exiled gave it.
    assert!(has(&mut t, flayer, KeywordKind::FirstStrike));
    assert!(has(&mut t, flayer, KeywordKind::Deathtouch));
    t.answer_choose(P1, &[obj(flayer)]);
    cast_out(&mut t, P1, "Cytoshape", "GUC", &[obj(angler)]);
    assert_eq!(t.obj_now(angler).chars.name, "Soulflayer");
    assert!(has(&mut t, angler, KeywordKind::Delve));
    assert!(has_text(&mut t, angler, "delve ability"));
    for k in [
        KeywordKind::Flying,
        KeywordKind::Vigilance,
        KeywordKind::FirstStrike,
        KeywordKind::Deathtouch,
    ] {
        assert!(!has(&mut t, angler, k), "{k:?}");
    }
}

#[test]
fn conversion_waits_for_blood_moon_once_there_is_a_land_it_makes_a_mountain() {
    cr!("613.8a", "613.8b", "613.7a", "305.7");
    question!("no-mercy", "2-18");
    let mut t = game(&[
        "Conversion",
        "Blood Moon",
        "Volcanic Island",
        "Underground Sea",
    ]);
    let volcanic = t.battlefield(P0, "Volcanic Island");
    t.battlefield(P0, "Conversion");
    t.battlefield(P0, "Blood Moon");
    // It's a Mountain already: what Conversion applies to doesn't depend on Blood Moon, and
    // Blood Moon is the later one.
    assert_eq!(types(&mut t, volcanic), "Land — Mountain");
    let sea = t.battlefield(P0, "Underground Sea");
    assert_eq!(types(&mut t, volcanic), "Land — Plains");
    assert_eq!(types(&mut t, sea), "Land — Plains");
    assert_eq!(taps_for(&mut t, volcanic), "W");
}

#[test]
fn a_gideon_that_was_a_vampire_is_one_when_he_is_a_creature_again() {
    cr!("611.2a", "613.8a", "205.3d");
    question!("no-mercy", "2-19");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    let mut t = game(&["Olivia Voldaren", "Gideon, Ally of Zendikar"]);
    let olivia = t.battlefield(P1, "Olivia Voldaren");
    let gideon = t.battlefield(P0, "Gideon, Ally of Zendikar");
    let steals = "Gain control of target Vampire";
    let animate = |t: &mut TestGame| {
        t.set_step(P0, Step::PrecombatMain);
        t.activate(P0, gideon, 0, &[]).unwrap();
        t.resolve_all();
    };
    animate(&mut t);
    assert!(!types(&mut t, gideon).contains("Vampire"));
    use_ability(&mut t, P1, olivia, "1 damage", "RC", &[obj(gideon)]).unwrap();
    t.resolve_all();
    let vampire = "Creature Planeswalker — Ally Gideon Human Soldier Vampire";
    assert_eq!(types(&mut t, gideon), vampire);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(types(&mut t, gideon), "Planeswalker — Gideon");
    t.advance_to(P0, Step::PrecombatMain);
    animate(&mut t);
    assert_eq!(types(&mut t, gideon), vampire);
    use_ability(&mut t, P1, olivia, steals, "BBCCC", &[obj(gideon)]).unwrap();
    t.resolve_all();
    assert_eq!(controller(&mut t, gideon), P1);
    // Still hers once he's no creature.
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(types(&mut t, gideon), "Planeswalker — Gideon");
    assert_eq!(controller(&mut t, gideon), P1);
}

#[test]
fn wayward_angel_at_threshold_under_humility() {
    cr!("613.6", "613.7a", "613.1e", "613.1f", "613.4b", "613.4c");
    question!("no-mercy", "2-20");
    for angel_later in [false, true] {
        let mut t = game(&["Humility", "Wayward Angel"]);
        for _ in 0..7 {
            t.graveyard(P0, "Swamp");
        }
        if angel_later {
            t.battlefield(P0, "Humility");
        }
        let angel = t.battlefield(P0, "Wayward Angel");
        if !angel_later {
            t.battlefield(P0, "Humility");
        }
        // Its effect starts to apply with the color, so it goes on applying: 1/1 and +3/+3.
        assert_eq!(colors(&mut t, angel), "B");
        assert_eq!(t.pt(angel), (4, 4));
        assert!(!has(&mut t, angel, KeywordKind::Flying));
        assert!(!has(&mut t, angel, KeywordKind::Vigilance));
        // The abilities it gives have the Angel's timestamp.
        assert_eq!(has(&mut t, angel, KeywordKind::Trample), angel_later);
        assert_eq!(has_text(&mut t, angel, "sacrifice a creature"), angel_later);
    }
}

#[test]
fn a_clone_painted_white_on_the_stack_enters_as_a_white_devoid_creature() {
    cr!("400.7a", "613.3", "613.1e", "702.114a");
    question!("no-mercy", "3-4");
    let mut t = game(&["Clone", "Purelace", "Forerunner of Slaughter"]);
    let forerunner = t.battlefield(P1, "Forerunner of Slaughter");
    let clone = put_on_stack(&mut t, P0, "Clone", "UCCC", &[]);
    put_on_stack(&mut t, P1, "Purelace", "W", &[obj(clone)]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(forerunner)]);
    t.resolve_all();
    let clone = t.g.current(clone);
    assert_eq!(t.obj_now(clone).chars.name, "Forerunner of Slaughter");
    assert!(has(&mut t, clone, KeywordKind::Devoid));
    assert_eq!(colors(&mut t, clone), "W");
    assert_eq!(colors(&mut t, forerunner), "");
}

#[test]
fn stealing_the_older_control_aura_steals_the_creature() {
    cr!("613.8a", "613.8b", "613.7a", "613.1b");
    question!("no-mercy", "3-6");
    let mut t = crate::r_p044_common::two_headed_giant();
    // P0 and P1 against P2 and P3.
    let bears = t.battlefield(P0, "Grizzly Bears");
    let persuasion = attach_new(&mut t, P2, "Persuasion", bears);
    assert_eq!(controller(&mut t, bears), P2);
    let mind = attach_new(&mut t, P3, "Mind Control", bears);
    assert_eq!(controller(&mut t, bears), P3);
    let steal = attach_new(&mut t, P1, "Steal Enchantment", persuasion);
    // Persuasion's effect depends on who controls it, so it applies after Steal
    // Enchantment's, and so after Mind Control's.
    let held = [bears, persuasion, mind, steal].map(|o| controller(&mut t, o));
    assert_eq!(held, [P1, P1, P3, P1]);
}

#[test]
fn volraths_shapeshifter_becomes_whichever_milled_card_is_put_on_top() {
    cr!("404.3", "612.6", "704.5f", "613.1c");
    question!("no-mercy", "3-7");
    for on_top in ["Volrath's Shapeshifter", "Clone"] {
        let mut t = game(&["Volrath's Shapeshifter", "Millstone", "Clone"]);
        t.battlefield(P0, "Grizzly Bears");
        let shifter = t.battlefield(P0, "Volrath's Shapeshifter");
        let millstone = t.battlefield(P0, "Millstone");
        stack_library(&mut t, P0, &["Volrath's Shapeshifter", "Clone"]);
        let clone_last = on_top == "Clone";
        let order = if clone_last { vec![0, 1] } else { vec![1, 0] };
        t.answer(P0, DecisionKind::Order, decision::Answer::Indices(order));
        use_ability(&mut t, P0, millstone, "", "CC", &[pl(P0)]).unwrap();
        t.resolve_all();
        let yard = crate::r_p103_common::graveyard_names(&t, P0);
        let two = 2 + usize::from(clone_last);
        assert_eq!(yard.len(), two, "{yard:?}");
        assert_eq!(yard[1], on_top, "{yard:?}");
        // A Clone on the battlefield that copies nothing is a 0/0.
        assert_eq!(t.on_battlefield(shifter), !clone_last, "{on_top}");
        if !clone_last {
            assert_eq!(t.pt(shifter), (0, 1));
            assert_eq!(t.obj_now(shifter).chars.name, on_top);
            // The full text of the card has the discard ability, and the effect adds another.
            let abilities = &t.obj_now(shifter).chars.abilities;
            let discards = abilities
                .iter()
                .filter(|a| a.text.ends_with("Discard a card."));
            assert_eq!(discards.count(), 2, "{abilities:?}");
        }
    }
}

#[test]
fn a_licid_made_an_enchantment_in_response_becomes_an_aura_that_gives_nothing_yet() {
    cr!("613.7b", "613.1d", "613.1f", "611.2a", "303.4c");
    question!("no-mercy", "3-11");
    let mut t = game(&["Gliding Licid", "Soul Sculptor"]);
    let licid = t.battlefield(P0, "Gliding Licid");
    let sculptor = t.battlefield(P1, "Soul Sculptor");
    use_ability(&mut t, P0, licid, "becomes an Aura", "U", &[obj(sculptor)]).unwrap();
    let ability = "becomes an enchantment";
    use_ability(&mut t, P1, sculptor, ability, "WC", &[obj(licid)]).unwrap();
    t.resolve();
    assert_eq!(types(&mut t, licid), "Enchantment");
    assert_eq!(ability_count(&mut t, licid), 0);
    t.resolve_all();
    assert_eq!(types(&mut t, licid), "Enchantment — Aura");
    assert_eq!(attached_to(&t, licid), Some(obj(sculptor)));
    assert!(has(&mut t, licid, KeywordKind::Enchant));
    assert!(!has(&mut t, sculptor, KeywordKind::Flying));
    // A creature spell is cast: the Licid has its last ability again.
    put_on_stack(&mut t, P0, "Grizzly Bears", "GC", &[]);
    assert!(has(&mut t, sculptor, KeywordKind::Flying));
    assert_eq!(attached_to(&t, licid), Some(obj(sculptor)));
    assert_eq!(types(&mut t, licid), "Enchantment — Aura");
}

#[test]
fn a_copy_of_an_illusion_token_isnt_named_like_the_split_card() {
    cr!("111.4", "709.4a", "201.2a", "707.2");
    question!("no-mercy", "3-13");
    ruling!(
        "Clone",
        "If the copied creature is a token, Clone copies the original characteristics of that token"
    );
    let mut t = game(&[
        "Mask of the Mimic",
        "Summoner's Bane",
        "Illusion // Reality",
    ]);
    let theirs = t.hand(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    let spell = cast_for(&mut t, P1, theirs, "GC", &[]);
    put_on_stack(&mut t, P0, "Summoner's Bane", "UUCC", &[obj(spell)]);
    t.resolve_all();
    assert_eq!(token_names(&t, P0), ["Illusion Token"]);
    let token = the(&t, "Illusion Token");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(token)]);
    let clone = cast_out(&mut t, P0, "Clone", "UCCC", &[]);
    assert_eq!(t.obj_now(clone).chars.name, "Illusion Token");
    let split = t.library_top(P0, "Illusion // Reality");
    let fodder = t.battlefield(P0, "Hill Giant");
    let from = t.asked().len();
    t.answer_choose(P0, &[obj(fodder)]);
    cast_out(&mut t, P0, "Mask of the Mimic", "U", &[obj(clone)]);
    assert!(!t.on_battlefield(fodder));
    let offered = t.asked()[from..].iter().any(|(_, d)| {
        matches!(d, Decision::ChooseEntities { candidates, .. }
            if candidates.contains(&obj(split)))
    });
    assert!(!offered && t.zone(split) == Zone::Library(P0));
}

#[test]
fn cards_manifested_as_copies_of_whisperwood_elemental() {
    cr!("708.10", "613.2b", "701.40b", "701.40g", "708.2a");
    question!("no-mercy", "4-2");
    ruling!(
        "Infinite Reflection",
        "If you control more than one Infinite Reflection, you can apply those copy effects in any order."
    );
    let mut t = game(&["Whisperwood Elemental", "Infinite Reflection"]);
    let elemental = t.battlefield(P0, "Whisperwood Elemental");
    let bears = t.battlefield(P0, "Grizzly Bears");
    for on in [elemental, bears] {
        cast_out(&mut t, P0, "Infinite Reflection", "UCCCCC", &[obj(on)]);
    }
    assert_eq!(t.obj_now(bears).chars.name, "Whisperwood Elemental");
    let creature = manifest_card(&mut t, P0, "Balduvian Bears");
    let instant = manifest_card(&mut t, P0, "Brainstorm");
    for o in [creature, instant] {
        assert_eq!(types(&mut t, o), "Creature");
        assert_eq!((t.pt(o), colors(&mut t, o)), ((2, 2), String::new()));
        assert_eq!(ability_count(&mut t, o), 0);
        assert!(t.obj_now(o).chars.name.is_empty());
    }
    // For the card's own mana cost, not the cost of what it's a copy of.
    assert!(!can_turn_face_up(&mut t, P0, creature));
    add_mana(&mut t, P0, "GC");
    assert!(can_turn_face_up(&mut t, P0, creature));
    assert!(turn_face_up(&mut t, P0, creature));
    t.g.recompute();
    assert_eq!(t.obj_now(creature).chars.name, "Whisperwood Elemental");
    assert_eq!(t.pt(creature), (4, 4));
    add_mana(&mut t, P0, "UUGGCCCC");
    assert!(!can_turn_face_up(&mut t, P0, instant));
}
