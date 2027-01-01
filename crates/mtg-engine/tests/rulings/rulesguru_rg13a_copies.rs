//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-13), in our own
//! words: copies of permanents and spells (CR 707).

use crate::r_p021_common::legendary;
use crate::r_s01_common::{stack_library, triggers_on_stack};
use crate::r_s06_common::attach_new;
use crate::r_s17_common::{enter_transformed, face, name_of};
use crate::r_s25_common::change_copy_targets;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg12a_common::choices;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::FaceState;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// P0 controls the double-faced creature `original`, enchanted by an Infinite Reflection
/// that made their other creature, `other`, a copy of it.
fn reflected(t: &mut TestGame, original: &str, other: &str) -> (ObjectId, ObjectId) {
    let first = t.battlefield(P0, original);
    let second = t.battlefield(P0, other);
    cast_out(t, P0, "Infinite Reflection", "UCCCCC", &[o(first)]);
    assert_eq!(name_of(t, second), name_of(t, first));
    (first, second)
}

#[test]
fn a_double_faced_copy_of_a_werewolf_turns_over_and_stays_the_front_face() {
    cr!("701.27c", "712.15", "707.8");
    rulesguru!(291);
    let mut t = game(&["Lambholt Elder", "Reckless Waif", "Infinite Reflection"]);
    let (elder, waif) = reflected(&mut t, "Lambholt Elder", "Reckless Waif");
    // P1's turn passes without a spell.
    t.advance_to(P1, Step::PrecombatMain);
    t.settle();
    assert_eq!(face(&t, elder), FaceState::Front);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    assert_eq!(name_of(&t, elder), "Silverpelt Werewolf");
    assert_eq!(t.pt(elder), (4, 5));
    // The other one turned over too, and the copy effect still applies to it.
    assert_eq!(face(&t, waif), FaceState::Back);
    assert_eq!(name_of(&t, waif), "Lambholt Elder");
    assert_eq!(t.pt(waif), (1, 2));
    assert_eq!(types(&mut t, waif), "Creature — Human Werewolf");
}

#[test]
fn a_populated_heat_shimmer_token_is_exiled_too() {
    cr!("707.2", "707.9a", "701.36a");
    ruling!(
        "Horncaller's Chant",
        "The new creature token copies the characteristics of the original token as stated by the effect that created the original token."
    );
    rulesguru!(396);
    let mut t = game(&["Blind Phantasm", "Heat Shimmer", "Horncaller's Chant"]);
    let phantasm = t.battlefield(P0, "Blind Phantasm");
    cast_out(&mut t, P0, "Heat Shimmer", "RCC", &[o(phantasm)]);
    let token = crate::r_s01_common::tokens(&t, P0)[0];
    t.answer_choose(P0, &[o(token)]);
    cast_out(&mut t, P0, "Horncaller's Chant", "GCCCCCCC", &[]);
    assert_eq!(
        token_names(&t, P0),
        ["Blind Phantasm", "Blind Phantasm", "Rhino Token"]
    );
    for id in crate::r_s01_common::tokens(&t, P0) {
        let phantasm = name_of(&t, id) == "Blind Phantasm";
        assert_eq!(has(&mut t, id, KeywordKind::Haste), phantasm);
    }
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    assert_eq!(token_names(&t, P0), ["Rhino Token"]);
    assert!(t.on_battlefield(phantasm));
}

#[test]
fn a_twincast_copy_aimed_elsewhere_never_targets_phantasmal_dragon() {
    cr!("707.10c", "603.2");
    ruling!(
        "Twincast",
        "The copy will have the same targets as the spell it's copying unless you choose new ones."
    );
    rulesguru!(458);
    for elsewhere in [true, false] {
        let mut t = game(&["Phantasmal Dragon", "Sarkhan's Resolve", "Twincast"]);
        let dragon = t.battlefield(P0, "Phantasmal Dragon");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let resolve = t.hand(P0, "Sarkhan's Resolve");
        add_mana(&mut t, P0, "GC");
        let spell = t.cast(P0, resolve).modes(&[0]).target(dragon).go();
        t.settle();
        assert_eq!(waiting(&t), 1);
        let twincast = t.hand(P0, "Twincast");
        cast_for(&mut t, P0, twincast, "UU", &[o(spell)]);
        let new = elsewhere.then_some(o(bears));
        change_copy_targets(&mut t, P0, &[new]);
        t.resolve();
        // Twice only if the copy is left aimed at the Dragon.
        assert_eq!(waiting(&t), if elsewhere { 1 } else { 2 });
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Phantasmal Dragon"));
        assert_eq!(t.pt(bears), if elsewhere { (5, 5) } else { (2, 2) });
    }
}

#[test]
fn a_scholar_copying_ulrich_transforms_into_ulrich_of_the_krallenhorde() {
    cr!("701.27c", "701.27f", "712.15");
    rulesguru!(667);
    let mut t = game(&[
        "Ulrich of the Krallenhorde",
        "Infinite Reflection",
        "Civilized Scholar",
        "Waxing Moon",
    ]);
    // Without the "legend rule" both of them stay.
    t.battlefield(P0, "Mirror Gallery");
    let (ulrich, scholar) = reflected(&mut t, "Ulrich of the Krallenhorde", "Civilized Scholar");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[o(scholar)]);
    t.answer_targets(P0, &[o(bears)]);
    let moon = t.hand(P0, "Waxing Moon");
    cast_for(&mut t, P0, moon, "GC", &[]);
    t.resolve();
    assert_eq!(face(&t, scholar), FaceState::Back);
    assert_eq!(name_of(&t, scholar), "Ulrich of the Krallenhorde");
    assert_eq!(t.pt(scholar), (4, 4));
    // It transformed into Ulrich of the Krallenhorde: the ability that says so triggers.
    assert_eq!(waiting(&t), 1);
    t.resolve_all();
    assert_eq!(t.pt(bears), (6, 6));
    for id in [ulrich, scholar, bears] {
        assert!(has(&mut t, id, KeywordKind::Trample));
    }
}

#[test]
fn a_single_faced_copy_of_a_werewolf_doesnt_turn_over_when_the_original_does() {
    cr!("701.27a", "701.27d", "707.2b", "707.2c");
    ruling!(
        "Metamorphic Alteration",
        "The copiable values granted by Metamorphic Alteration are locked in as the creature is chosen."
    );
    rulesguru!(751);
    let mut t = game(&[
        "Scathe Zombies",
        "Metamorphic Alteration",
        "Hinterland Hermit",
        "Divination",
    ]);
    let zombies = t.battlefield(P0, "Scathe Zombies");
    let hermit = t.battlefield(P0, "Hinterland Hermit");
    t.answer_choose(P0, &[o(hermit)]);
    cast_out(&mut t, P0, "Metamorphic Alteration", "UC", &[o(zombies)]);
    assert_eq!(name_of(&t, zombies), "Hinterland Hermit");
    // P1 casts a spell in their turn, and P0 none in theirs.
    sorcery(&mut t, P1, "Divination", "UCC", &[]);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!(name_of(&t, hermit), "Hinterland Hermit");
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    assert_eq!(name_of(&t, hermit), "Hinterland Scourge");
    assert_eq!(t.pt(hermit), (3, 2));
    assert_eq!(name_of(&t, zombies), "Hinterland Hermit");
    assert_eq!(t.pt(zombies), (2, 1));
}

#[test]
fn radiate_copies_a_spell_with_two_targets_only_for_what_both_could_be() {
    cr!("707.10d", "115.3");
    ruling!(
        "Mirrorwing Dragon",
        "If the spell has multiple targets, a given creature must be a legal target for all of them or else a copy won't be created for that creature."
    );
    rulesguru!(992);
    for other in [None, Some("Ornithopter")] {
        let mut t = game(&[
            "Kaslem's Stonetree // Kaslem's Strider",
            "Izzet Guildgate",
            "Gruul Keyrune",
            "Omniscience",
            "Casualties of War",
            "Radiate",
        ]);
        let strider = enter_transformed(&mut t, P1, "Kaslem's Stonetree // Kaslem's Strider");
        let gate = t.battlefield(P1, "Izzet Guildgate");
        let keyrune = t.battlefield(P1, "Gruul Keyrune");
        let omniscience = t.battlefield(P0, "Omniscience");
        // An artifact creature, a legal target for both.
        let thopter = other.map(|c| t.battlefield(P1, c));
        let war = t.hand(P0, "Casualties of War");
        add_mana(&mut t, P0, "BBGGCC");
        let spell = t.cast(P0, war).modes(&[0, 1]);
        let spell = spell.target(strider).target(strider).go();
        let radiate = t.hand(P0, "Radiate");
        cast_for(&mut t, P0, radiate, "RRCCC", &[o(spell)]);
        t.resolve();
        assert_eq!(t.stack_len(), 1 + usize::from(other.is_some()));
        t.resolve_all();
        assert!(!t.on_battlefield(strider));
        for stays in [gate, keyrune, omniscience] {
            assert!(t.on_battlefield(stays));
        }
        assert!(thopter.is_none_or(|c| !t.on_battlefield(c)));
    }
}

#[test]
fn a_spark_double_copied_on_gets_only_the_last_copy_effects_counter() {
    cr!("707.9e", "616.1c", "616.1f");
    rulesguru!(999, 1024);
    // Spark Double copies a Clever Impersonator that copied nothing, and by its ability then
    // copies Gideon's Resolve.
    let mut t = game(&["Gideon's Resolve", "Clever Impersonator", "Spark Double"]);
    let resolve = t.battlefield(P0, "Gideon's Resolve");
    let impersonator = t.battlefield(P0, "Clever Impersonator");
    assert_eq!(t.pt(impersonator), (1, 1));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(impersonator)]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(resolve)]);
    let double = cast_out(&mut t, P0, "Spark Double", "UCCC", &[]);
    assert_eq!(name_of(&t, double), "Gideon's Resolve");
    assert_eq!(types(&mut t, double), "Enchantment");
    assert_eq!(t.counters(double, "+1/+1"), 0);
    assert_eq!(t.pt(impersonator), (2, 2));

    // Clone copies a Spark Double that copied nothing, and then copies it over and over by
    // the ability it has from it.
    for more in [1, 3] {
        let mut t = game(&["Clone", "Spark Double"]);
        let spark = t.battlefield(P0, "Spark Double");
        t.g.add_counters(o(spark), "+1/+1", 1, None);
        t.g.recompute();
        t.clear_answers();
        for _ in 0..1 + more {
            t.answer_choose(P0, &[o(spark)]);
        }
        let from = t.asked().len();
        let clone = cast_out(&mut t, P0, "Clone", "UCCC", &[]);
        assert_eq!(name_of(&t, clone), "Spark Double");
        // It was copied each of those times, and then it could have been once more.
        assert_eq!(choices(&t, P0, from), vec![vec![o(spark)]; 1 + more + 1]);
        assert_eq!(t.counters(clone, "+1/+1"), 1, "{more} more times");
    }
}

#[test]
fn imposter_mech_doesnt_copy_what_leyline_of_singularity_makes_of_a_creature() {
    cr!("707.2", "205.4b", "611.3a");
    rulesguru!(1034);
    let mut t = game(&["Leyline of Singularity", "Imposter Mech", "Wu Infantry"]);
    let leyline = t.battlefield(P1, "Leyline of Singularity");
    let infantry = t.battlefield(P1, "Wu Infantry");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(infantry)]);
    let mech = cast_out(&mut t, P0, "Imposter Mech", "UC", &[]);
    assert_eq!(name_of(&t, mech), "Wu Infantry");
    assert!(legendary(&t, mech) && legendary(&t, infantry));
    t.g.destroy(leyline, None);
    t.resolve_all();
    assert!(!legendary(&t, mech) && !legendary(&t, infantry));
    assert_eq!(types(&mut t, mech), "Artifact — Vehicle");
}

#[test]
fn each_epic_copy_of_undying_flames_has_the_spliced_text() {
    cr!("702.50a", "702.47c", "707.10");
    ruling!(
        "Splicer's Skill",
        "If a spell is copied, choices made while casting it are copied, so the copy will have the same abilities spliced onto it as the original."
    );
    rulesguru!(1043);
    let mut t = game(&["Undying Flames", "Splicer's Skill"]);
    let flames = t.hand(P0, "Undying Flames");
    let skill = t.hand(P0, "Splicer's Skill");
    stack_library(
        &mut t,
        P0,
        &["Hill Giant", "Grizzly Bears", "Shock", "Island"],
    );
    add_mana(&mut t, P0, "RRCCCCWCCC");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.cast(P0, flames).target(P1).go();
    t.resolve_all();
    assert_eq!(t.zone(skill), mtg_engine::object::Zone::Hand(P0));
    assert_eq!(t.life(P1), 20 - 4);
    assert_eq!(token_names(&t, P0).len(), 1);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(&t), 1);
    t.resolve_all();
    assert_eq!(t.life(P1), 20 - 4 - 2);
    assert_eq!(token_names(&t, P0).len(), 2);
    // No second epic ability: one copy each upkeep.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(&t), 1);
}

/// "Create a token that's a copy of equipped creature, except the token isn't legendary. That
/// token gains haste." Mirror Gallery ("The "legend rule" doesn't apply.") has no part in what
/// the token is.
#[test]
fn a_helm_of_the_host_token_isnt_legendary_with_a_mirror_gallery_either() {
    cr!("707.9b", "707.2", "704.5j");
    rulesguru!(844);
    for gallery in [true, false] {
        let mut t = game(&[
            "Isamaru, Hound of Konda",
            "Helm of the Host",
            "Mirror Gallery",
        ]);
        if gallery {
            t.battlefield(P0, "Mirror Gallery");
        }
        let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
        let helm = attach_new(&mut t, P0, "Helm of the Host", isamaru);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.resolve_all();
        assert!(t.on_battlefield(isamaru) && legendary(&t, isamaru));
        assert_eq!(t.obj_now(helm).attached_to, Some(o(isamaru)));
        let tokens = crate::r_s01_common::tokens(&t, P0);
        assert_eq!(tokens.len(), 1);
        let token = tokens[0];
        assert_eq!(name_of(&t, token), "Isamaru, Hound of Konda");
        assert_eq!(types(&mut t, token), "Creature — Dog");
        assert_eq!(colors(&mut t, token), "W");
        assert_eq!((t.pt(token), t.g.mana_value_of(token)), ((2, 2), 1));
        assert!(!legendary(&t, token) && has(&mut t, token, KeywordKind::Haste));
    }
}

#[test]
fn lazav_the_multifarious_takes_the_masterminds_name_with_its_ability() {
    cr!("707.9a", "707.9b", "201.5");
    rulesguru!(1191);
    let mut t = game(&[
        "Lazav, the Multifarious",
        "Lazav, Dimir Mastermind",
        "Watchwolf",
    ]);
    let lazav = t.battlefield(P0, "Lazav, the Multifarious");
    let mastermind = t.graveyard(P0, "Lazav, Dimir Mastermind");
    add_mana(&mut t, P0, "CCCC");
    t.answer(P0, DecisionKind::X, Answer::Number(4));
    activate_containing_at(&mut t, P0, lazav, "becomes a copy", &[o(mastermind)])
        .expect("activated");
    t.resolve_all();
    assert_eq!(name_of(&t, lazav), "Lazav, the Multifarious");
    assert_eq!(t.pt(lazav), (3, 3));
    // P1 discards down to their maximum hand size.
    let wolf = t.hand(P1, "Watchwolf");
    while t.hand_size(P1) < 8 {
        t.hand(P1, "Island");
    }
    t.answer_choose(P1, &[o(wolf)]);
    t.answer_yes(P0, true);
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Watchwolf"));
    assert_eq!(name_of(&t, lazav), "Lazav, Dimir Mastermind");
    assert!(legendary(&t, lazav) && has(&mut t, lazav, KeywordKind::Hexproof));
    assert_eq!(types(&mut t, lazav), "Creature — Wolf");
    assert!(has_text(&mut t, lazav, "put into an opponent's graveyard"));
    assert!(!has_text(&mut t, lazav, "{X}"));
}

#[test]
fn a_clone_of_a_vehicle_dance_of_the_manse_made_a_creature_isnt_one() {
    cr!("707.2");
    rulesguru!(1235);
    let mut t = game(&["Dance of the Manse", "Guidelight Pathmaker", "Clone"]);
    let card = t.graveyard(P0, "Guidelight Pathmaker");
    let dance = t.hand(P0, "Dance of the Manse");
    add_mana(&mut t, P0, "WUCCCCCC");
    t.answer_yes(P0, false);
    t.cast(P0, dance).x(6).target(card).go();
    t.resolve_all();
    let vehicle = t.named_on_battlefield("Guidelight Pathmaker")[0];
    assert_eq!(types(&mut t, vehicle), "Artifact Creature — Vehicle");
    assert_eq!(t.pt(vehicle), (4, 4));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(vehicle)]);
    t.answer_yes(P0, false);
    let clone = cast_out(&mut t, P0, "Clone", "UCCC", &[]);
    assert_eq!(name_of(&t, clone), "Guidelight Pathmaker");
    assert_eq!(types(&mut t, clone), "Artifact — Vehicle");
}

#[test]
fn a_nonlegendary_copy_is_legendary_under_leyline_of_singularity() {
    cr!("707.9b", "205.4b", "613.1d", "704.5j");
    rulesguru!(1264);
    let mut t = game(&["Leyline of Singularity", "Willow Elf", "Helm of the Host"]);
    let elf = t.battlefield(P0, "Willow Elf");
    attach_new(&mut t, P0, "Helm of the Host", elf);
    let leyline = t.battlefield(P0, "Leyline of Singularity");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(waiting(&t), 1);
    // The "legend rule" applies to the two: P0 keeps the token.
    let asked = t.asked().len();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Willow Elf").len(), 1);
    assert!(
        asked_of(&t, P0, asked, |d| matches!(
            d,
            Decision::ChooseEntities { .. }
        )) > 0
    );
    let left = t.named_on_battlefield("Willow Elf")[0];
    assert!(legendary(&t, left));
    t.g.destroy(leyline, None);
    t.resolve_all();
    assert!(!legendary(&t, left));

    // (With Mirror Gallery both stay, and both are legendary.)
    let mut t = game(&["Mirror Gallery"]);
    let elf = t.battlefield(P0, "Willow Elf");
    attach_new(&mut t, P0, "Helm of the Host", elf);
    t.battlefield(P0, "Leyline of Singularity");
    t.battlefield(P0, "Mirror Gallery");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    let elves = t.named_on_battlefield("Willow Elf");
    assert_eq!(elves.len(), 2);
    assert!(elves.iter().all(|e| legendary(&t, *e)));
}

#[test]
fn spark_double_copies_what_the_impersonator_copied_and_keeps_its_counter() {
    cr!("707.3", "707.2", "707.9e");
    ruling!(
        "Clever Impersonator",
        "If the chosen permanent is a copy of something else (for example, if the chosen permanent is another Clever Impersonator), then your Clever Impersonator enters the battlefield as whatever the chosen permanent copied."
    );
    rulesguru!(1390);
    let mut t = game(&[
        "Clever Impersonator",
        "Hollowhenge Beast",
        "Spark Double",
        "Lumithread Field",
    ]);
    let beast = t.battlefield(P1, "Hollowhenge Beast");
    let field = t.battlefield(P0, "Lumithread Field");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(beast)]);
    let copy = cast_out(&mut t, P0, "Clever Impersonator", "UUCC", &[]);
    assert_eq!(name_of(&t, copy), "Hollowhenge Beast");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(copy)]);
    // What it copies has no ability to copy the Field with.
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(field)]);
    let double = cast_out(&mut t, P0, "Spark Double", "UCCC", &[]);
    assert_eq!(name_of(&t, double), "Hollowhenge Beast");
    assert_eq!(t.counters(double, "+1/+1"), 1);
}

#[test]
fn a_populated_copy_of_seances_token_stays() {
    cr!("707.2", "603.7", "701.36a");
    ruling!(
        "Séance",
        "The delayed triggered ability that exiles the token isn’t a characteristic of the token. If an effect such as populate copies the token, the new copy won’t be exiled."
    );
    rulesguru!(1535);
    let mut t = game(&["Séance", "Ghired's Belligerence", "Hill Giant"]);
    t.battlefield(P0, "Séance");
    let card = t.graveyard(P0, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[o(card)]);
    t.answer_yes(P0, true);
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    let first = t.named_on_battlefield("Hill Giant")[0];
    let spell = t.hand(P0, "Ghired's Belligerence");
    add_mana(&mut t, P0, "RRCC");
    t.cast(P0, spell).x(2).target(bears).go();
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    assert_eq!(token_names(&t, P0), ["Hill Giant", "Hill Giant"]);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(first));
    let left = t.named_on_battlefield("Hill Giant");
    assert_eq!(left.len(), 1);
    assert_eq!(types(&mut t, left[0]), "Creature — Giant Spirit");
}

#[test]
fn grip_of_chaos_triggers_on_a_copy_of_a_spell() {
    cr!("707.10", "603.2");
    rulesguru!(1545);
    let mut t = game(&["Grip of Chaos", "Get the Point", "Kitsa, Otterball Elite"]);
    let kitsa = t.battlefield(P0, "Kitsa, Otterball Elite");
    t.g.add_counters(o(kitsa), "+1/+1", 2, None);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P0, "Grip of Chaos");
    let spell = t.hand(P0, "Get the Point");
    cast_for(&mut t, P0, spell, "BRCCC", &[o(bears)]);
    t.settle();
    let grips = |t: &TestGame| triggers_on_stack(t, "reselect its target");
    assert_eq!(grips(&t), 1);
    while waiting(&t) > 0 {
        t.resolve();
    }
    assert_eq!(t.stack_len(), 1);
    // Its own ability has a single target too.
    add_mana(&mut t, P0, "CC");
    let on_stack = o(t.g.current(spell));
    activate_containing_at(&mut t, P0, kitsa, "Copy target", &[on_stack]).expect("activated");
    t.settle();
    assert_eq!(grips(&t), 1);
    t.resolve();
    assert_eq!(grips(&t), 0);
    t.answer_yes(P0, false);
    t.resolve();
    t.settle();
    // The spell, its copy and the trigger about the copy.
    assert_eq!(t.stack_len(), 3);
    assert_eq!(grips(&t), 1);
}

#[test]
fn a_copy_of_estrids_invocation_can_be_exiled_in_the_upkeep_too() {
    cr!("707.9a", "707.3");
    rulesguru!(1679);
    let mut t = game(&["Copy Enchantment", "Estrid's Invocation", "Sunbond"]);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let sunbond = attach_new(&mut t, P0, "Sunbond", bears);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(sunbond)]);
    t.answer_choose(P0, &[o(bears)]);
    let estrid = cast_out(&mut t, P0, "Estrid's Invocation", "UCC", &[]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(estrid)]);
    t.answer_choose(P0, &[o(bears)]);
    let copy = cast_out(&mut t, P0, "Copy Enchantment", "UCC", &[]);
    for id in [estrid, copy] {
        assert_eq!(name_of(&t, id), "Sunbond");
        assert!(has_text(&mut t, id, "you may exile"));
    }
    assert!(!has_text(&mut t, sunbond, "you may exile"));
    t.clear_answers();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(&t), 2);
    // Both are exiled and come back, copying nothing.
    for _ in 0..2 {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[]);
    }
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Estrid's Invocation").len(), 1);
    assert_eq!(t.named_on_battlefield("Copy Enchantment").len(), 1);
    assert_eq!(t.named_on_battlefield("Sunbond"), [sunbond]);
}

#[test]
fn protean_thaumaturge_copies_the_shepherd_under_the_elk() {
    cr!("707.2", "707.9a", "716.2b");
    ruling!(
        "Protean Thaumaturge",
        "It won’t copy counters on that creature or effects that have changed its power, toughness, types, color, or so on."
    );
    rulesguru!(1819);
    let mut t = game(&[
        "Protean Thaumaturge",
        "Kenrith's Transformation",
        "Shepherd of the Flock // Usher to Safety",
    ]);
    let thaumaturge = t.battlefield(P0, "Protean Thaumaturge");
    let shepherd = t.battlefield(P0, "Shepherd of the Flock // Usher to Safety");
    let aura = t.hand(P0, "Kenrith's Transformation");
    cast_for(&mut t, P0, aura, "GC", &[o(shepherd)]);
    t.answer_targets(P0, &[o(shepherd)]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(types(&mut t, shepherd), "Creature — Elk");
    assert_eq!(t.pt(shepherd), (3, 3));
    assert_eq!(name_of(&t, thaumaturge), "Shepherd of the Flock");
    assert_eq!(types(&mut t, thaumaturge), "Creature — Human Peasant");
    assert_eq!(colors(&mut t, thaumaturge), "W");
    assert_eq!(t.pt(thaumaturge), (3, 1));
    assert_eq!(t.g.mana_value_of(thaumaturge), 2);
    assert!(has_text(
        &mut t,
        thaumaturge,
        "Whenever an enchantment you control enters"
    ));
}
