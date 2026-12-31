//! Situations of the question set No Mercy (docs/question-sets/README.md), in our own
//! words: combat (CR 508, 509, 702.22), attachments, tokens' names, phasing, and what
//! happens to permanents.

use crate::no_mercy_common::*;
use crate::r_s01_common::{attack_with, with_subtype};
use crate::r_s06_common::{attach_new, attached_to};
use crate::r_s11_common::manifest_card;
use crate::r_s21_common::go_to;
use crate::r_s24_common::choose_creature_type;
use crate::rulesguru_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::banding::band_mates;
use mtg_engine::object::{CastMethod, FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_garrison_made_an_equipment_leaves_its_land_before_anyone_can_act() {
    cr!("301.5", "301.6", "704.5n", "704.3", "117.5", "701.3b");
    question!("no-mercy", "1-4");
    for equip in [false, true] {
        let mut t = game(&["Darksteel Garrison", "Bludgeon Brawl", "Wasteland"]);
        let land = t.battlefield(P0, "Tropical Island");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let garrison = attach_new(&mut t, P0, "Darksteel Garrison", land);
        let wasteland = t.battlefield(P1, "Wasteland");
        assert!(has(&mut t, land, KeywordKind::Indestructible));
        let brawl = put_on_stack(&mut t, P0, "Bludgeon Brawl", "RCC", &[]);
        t.resolve();
        t.settle();
        assert!(t.on_battlefield(brawl));
        // The next time a player has priority the land isn't indestructible any more.
        assert_eq!(attached_to(&t, garrison), None);
        assert!(!has(&mut t, land, KeywordKind::Indestructible));
        if equip {
            use_ability(&mut t, P0, garrison, "Equip", "CC", &[obj(bears)]).unwrap();
        }
        let destroys = "Destroy target nonbasic land";
        use_ability(&mut t, P1, wasteland, destroys, "", &[obj(land)]).unwrap();
        t.resolve();
        t.settle();
        assert!(!t.on_battlefield(land));
        assert_eq!(t.stack_len(), usize::from(equip));
    }
}

#[test]
fn a_creature_exiled_by_flickerform_with_a_bestowed_aura() {
    cr!("303.4h", "702.103a", "702.103f", "603.7a");
    question!("no-mercy", "1-5");
    ruling!(
        "Flickerform",
        "will return to the battlefield unattached as creatures"
    );
    let mut t = game(&["Flickerform", "Hopeful Eidolon"]);
    let cadet = t.battlefield(P0, "Eager Cadet");
    let bestow = CastMethod::Keyword(KeywordKind::Bestow);
    let to = [obj(cadet)];
    let eidolon = cast_method(&mut t, P0, "Hopeful Eidolon", "WCCC", bestow, &to);
    t.resolve_all();
    assert_eq!(attached_to(&t, eidolon), Some(obj(cadet)));
    let form = attach_new(&mut t, P0, "Flickerform", cadet);
    use_ability(&mut t, P0, form, "Exile enchanted creature", "WWCC", &[]).unwrap();
    t.resolve_all();
    for o in [cadet, eidolon, form] {
        assert_eq!(t.zone(o), Zone::Exile);
    }
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let back = t.g.current(cadet);
    assert!(t.on_battlefield(back));
    assert_eq!(attached_to(&t, form), Some(obj(back)));
    assert!(t.on_battlefield(eidolon));
    assert_eq!(attached_to(&t, eidolon), None);
    assert!(types(&mut t, eidolon).starts_with("Creature Enchantment"));
    assert_eq!(t.pt(back), (1, 1));
}

#[test]
fn detention_sphere_exiles_both_kinds_of_wurm_tokens_and_no_worm() {
    cr!("111.4", "201.2a");
    question!("no-mercy", "1-6");
    let mut t = game(&["Wurmcoil Engine", "Worm Harvest", "Detention Sphere"]);
    let engine = t.battlefield(P1, "Wurmcoil Engine");
    t.g.destroy(engine, None);
    t.settle();
    t.resolve_all();
    for _ in 0..18 {
        t.graveyard(P1, "Swamp");
    }
    t.set_step(P1, Step::PrecombatMain);
    cast_out(&mut t, P1, "Worm Harvest", "BBBCC", &[]);
    let wurms = with_subtype(&t, P1, "Wurm");
    assert_eq!((wurms.len(), with_subtype(&t, P1, "Worm").len()), (2, 18));
    let deathtouch = wurms.iter().copied();
    let mut deathtouch = deathtouch.filter(|w| has(&mut t, *w, KeywordKind::Deathtouch));
    let target = deathtouch.next().unwrap();
    t.set_step(P0, Step::PrecombatMain);
    let sphere = put_on_stack(&mut t, P0, "Detention Sphere", "WUC", &[]);
    t.answer_targets(P0, &[obj(target)]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.on_battlefield(sphere));
    assert!(with_subtype(&t, P1, "Wurm").is_empty());
    assert_eq!(with_subtype(&t, P1, "Worm").len(), 18);
}

#[test]
fn a_bird_without_flying_can_be_blocked_by_bears() {
    cr!("509.1b", "702.9b");
    question!("no-mercy", "2-1");
    let mut t = game(&["Whippoorwill"]);
    let bird = t.battlefield(P0, "Whippoorwill");
    let bears = t.battlefield(P1, "Grizzly Bears");
    attack_with(&mut t, &[(bird, pl(P1))]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(bears, bird)]),
    );
    go_to(&mut t, Step::DeclareBlockers);
    assert!(t.g.is_blocking(bears));
}

#[test]
fn city_in_a_bottle_leaves_mountains_alone() {
    cr!("206.3a");
    question!("no-mercy", "2-3");
    let mut t = game(&["City in a Bottle"]);
    let mountain = t.battlefield(P1, "Mountain");
    let ape = t.battlefield(P1, "Kird Ape");
    cast_out(&mut t, P0, "City in a Bottle", "CC", &[]);
    assert!(!t.on_battlefield(ape));
    assert!(t.on_battlefield(mountain));
    let next = t.hand(P1, "Mountain");
    t.set_step(P1, Step::PrecombatMain);
    t.play_land(P1, next).unwrap();
    assert!(t.on_battlefield(next));
}

#[test]
fn copies_of_a_wolf_of_the_hunt_under_another_name_make_no_band() {
    cr!("702.22c", "707.9b", "201.2a");
    question!("no-mercy", "2-4");
    // An ability gained by an object with another name keeps the name of the cards it asks
    // for: "a card named" isn't a reference to the object itself (CR 201.5b).
    ruling!(
        "Mirror-Mad Phantasm",
        "If another creature (such as Necrotic Ooze) gains Mirror-Mad Phantasm's activated ability"
    );
    let mut t = game(&[
        "Master of the Hunt",
        "Mirror Gallery",
        "Sakashima the Impostor",
    ]);
    t.battlefield(P0, "Mirror Gallery");
    let master = t.battlefield(P0, "Master of the Hunt");
    use_ability(&mut t, P0, master, "", "GGCC", &[]).unwrap();
    t.resolve_all();
    let wolf = the(&t, "Wolves of the Hunt");
    let copies = [master, wolf].map(|of| {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(of)]);
        let s = cast_out(&mut t, P0, "Sakashima the Impostor", "UUCC", &[]);
        assert_eq!(t.obj_now(s).chars.name, "Sakashima the Impostor");
        s
    });
    assert!(has_text(&mut t, copies[1], "ands with other"));
    let all = [master, wolf, copies[0], copies[1]];
    // Whichever bands are asked for, there's none: only the token is named as the ability
    // of the two that have it says.
    let everything: Vec<Entity> = all.iter().map(|o| obj(*o)).collect();
    for o in all {
        t.g.objects[o.0 as usize].summoning_sick = false;
    }
    for _ in 0..4 {
        t.answer_choose(P0, &everything);
    }
    let attack = all.map(|o| (o, pl(P1)));
    attack_with(&mut t, &attack);
    for o in all {
        assert!(t.g.is_attacking(o));
        assert!(band_mates(&t.g, o).is_empty());
    }
}

#[test]
fn a_phasing_germ_takes_its_batterskull_and_curses_along_and_back() {
    cr!("702.26a", "702.26d", "702.26g", "702.26h");
    question!("no-mercy", "2-6", "2-7");
    let mut t = game(&["Batterskull", "Teferi's Curse"]);
    let skull = cast_out(&mut t, P0, "Batterskull", "CCCCC", &[]);
    let germ = with_subtype(&t, P0, "Germ")[0];
    assert_eq!(attached_to(&t, skull), Some(obj(germ)));
    let curses = [germ, skull].map(|o| attach_new(&mut t, P1, "Teferi's Curse", o));
    let all = [germ, skull, curses[0], curses[1]];
    let out = |t: &TestGame| all.map(|o| t.obj_now(o).phased_out);
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(out(&t), [false; 4]);
    t.advance_to(P0, Step::Upkeep);
    assert_eq!(out(&t), [true; 4]);
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(out(&t), [true; 4]);
    t.advance_to(P0, Step::PrecombatMain);
    // A token goes on existing while it's phased out, so everything comes back with it.
    assert_eq!(out(&t), [false; 4]);
    assert_eq!(attached_to(&t, skull), Some(obj(germ)));
    assert_eq!(attached_to(&t, curses[0]), Some(obj(germ)));
    assert_eq!(attached_to(&t, curses[1]), Some(obj(skull)));
    // And the Equipment can be moved as ever.
    let bears = t.battlefield(P0, "Grizzly Bears");
    use_ability(&mut t, P0, skull, "Equip", "CCCCC", &[obj(bears)]).unwrap();
    t.resolve_all();
    assert_eq!(attached_to(&t, skull), Some(obj(bears)));
    assert!(!t.on_battlefield(germ));
}

#[test]
fn moonmist_doesnt_transform_a_manifested_delver_made_human() {
    cr!("712.12a", "708.2a", "701.27a");
    question!("no-mercy", "2-14");
    let mut t = game(&["Delver of Secrets", "Moonmist", "Imagecrafter"]);
    let crafter = t.battlefield(P0, "Imagecrafter");
    let shown = t.battlefield(P0, "Delver of Secrets");
    let hidden = manifest_card(&mut t, P0, "Delver of Secrets");
    put_on_stack(&mut t, P1, "Moonmist", "GC", &[]);
    choose_creature_type(&mut t, P0, "Human");
    use_ability(&mut t, P0, crafter, "", "", &[obj(hidden)]).unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(shown).chars.name, "Insectile Aberration");
    assert_eq!(types(&mut t, hidden), "Creature — Human");
    let o = t.obj_now(hidden);
    assert!(o.face_down && o.face != FaceState::Back);
    assert_eq!(t.pt(hidden), (2, 2));
}

#[test]
fn a_cumulative_upkeep_paid_in_life_is_one_life_gain_for_each_opponent() {
    cr!("702.24a", "118.1", "603.2c", "810.9a");
    question!("no-mercy", "3-2");
    interp!("a-costs-instructions-are-separate-events");
    interp!("for-each-tokens-counters-life-one-event");
    ruling!(
        "Wall of Shards",
        "you may choose a different opponent for each age counter, or you can choose the same opponent multiple times"
    );
    let mut t = crate::r_p044_common::two_headed_giant();
    let wall = t.battlefield(P0, "Wall of Shards");
    t.g.add_counters(obj(wall), "age", 2, None);
    let bears = [P2, P3].map(|p| {
        t.battlefield(p, "Archangel of Thune");
        t.battlefield(p, "Grizzly Bears")
    });
    upkeep(&mut t, P0, P2);
    t.answer_yes(P0, true);
    for p in [P2, P3, P3] {
        t.answer_choose(P0, &[pl(p)]);
    }
    let life = t.life(P2);
    t.resolve_all();
    assert!(t.on_battlefield(wall));
    assert_eq!(count(&t, wall, "age"), 3);
    assert_eq!(t.life(P2), life + 3);
    assert_eq!(bears.map(|b| count(&t, b, "+1/+1")), [1, 1]);
}

#[test]
fn animate_dead_brings_back_a_progenitus_it_cant_enchant() {
    cr!("702.16c", "704.5m", "603.6c", "303.4j", "614.1a");
    question!("no-mercy", "3-8");
    let mut t = game(&["Animate Dead", "Progenitus"]);
    let progenitus = t.graveyard(P0, "Progenitus");
    let aura = put_on_stack(&mut t, P0, "Animate Dead", "BC", &[obj(progenitus)]);
    t.resolve();
    t.settle();
    assert_eq!(attached_to(&t, aura), Some(obj(progenitus)));
    // Its enters ability returns the creature; the Aura is put into the graveyard, and its
    // other ability triggers.
    t.resolve();
    t.settle();
    assert!(t.on_battlefield(progenitus));
    assert_eq!(t.zone(aura), Zone::Graveyard(P0));
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.zone(progenitus), Zone::Library(P0));
}

#[test]
fn a_blocker_sacrificed_for_mana_to_pay_for_the_blocks_doesnt_block() {
    cr!("509.1a", "509.1d", "509.1e", "509.1f", "509.1g", "509.1h");
    question!("no-mercy", "3-9");
    let mut t = game(&["Archangel of Tithes", "Blood Vassal", "Birds of Paradise"]);
    let angel = t.battlefield(P0, "Archangel of Tithes");
    let bears = [0, 1].map(|_| t.battlefield(P0, "Grizzly Bears"));
    let birds = t.battlefield(P1, "Birds of Paradise");
    let vassals = [0, 1].map(|_| t.battlefield(P1, "Blood Vassal"));
    attack_with(&mut t, &[angel, bears[0], bears[1]].map(|a| (a, pl(P1))));
    let blocks = vec![
        (birds, angel),
        (vassals[0], bears[0]),
        (vassals[1], bears[1]),
    ];
    t.answer(P1, DecisionKind::Blockers, Answer::Blockers(blocks));
    t.answer_yes(P1, true);
    go_to(&mut t, Step::DeclareBlockers);
    let left: Vec<ObjectId> = vassals
        .into_iter()
        .filter(|v| t.on_battlefield(*v))
        .collect();
    assert_eq!(left.len(), 1, "{}", t.dump_log());
    let combat = t.g.combat.as_ref().unwrap();
    assert!(t.obj_now(birds).tapped && t.g.is_blocking(birds));
    assert!(t.g.is_blocking(left[0]) && combat.is_blocked(angel));
    let blocked = bears.iter().filter(|b| combat.is_blocked(**b)).count();
    assert_eq!(blocked, 1);
    let life = t.life(P1);
    go_to(&mut t, Step::EndOfCombat);
    assert_eq!(t.life(P1), life - 2);
}

#[test]
fn the_active_player_may_decline_to_pay_for_an_attack_another_player_chose() {
    cr!("508.1a", "508.1d", "508.1h", "508.1i", "508.1j", "118.3c");
    question!("no-mercy", "4-9");
    interp!("combat-tax-of-zero-is-a-cost");
    ruling!(
        "Master Warcraft",
        "Your choices must be legal within the normal rules for attacking and blocking"
    );
    for pay in [true, false] {
        let mut t = game(&["Master Warcraft", "Ghostly Prison", "Omnath, Locus of Mana"]);
        t.battlefield(P1, "Ghostly Prison");
        let omnath = t.battlefield(P0, "Omnath, Locus of Mana");
        let bears = [0, 1].map(|_| t.battlefield(P0, "Grizzly Bears"));
        add_mana(&mut t, P0, "GGGGGG");
        t.g.dirty = true;
        t.g.recompute();
        assert_eq!(t.pt(omnath), (7, 7));
        t.set_step(P0, Step::BeginningOfCombat);
        cast_out(&mut t, P1, "Master Warcraft", "RRCC", &[]);
        t.answer(
            P1,
            DecisionKind::Attackers,
            Answer::Attackers(vec![(omnath, pl(P1))]),
        );
        // What P0 would like doesn't matter.
        let wish = bears.map(|b| (b, pl(P1))).to_vec();
        t.answer(P0, DecisionKind::Attackers, Answer::Attackers(wish));
        t.answer_yes(P0, pay);
        let from = t.asked().len();
        go_to(&mut t, Step::DeclareAttackers);
        assert!(bears.iter().all(|b| !t.g.is_attacking(*b)));
        assert_eq!(t.g.is_attacking(omnath), pay);
        // Once P0 refuses, P1 chooses again (nothing, here).
        let asked = t.asked();
        let chosen = asked[from..]
            .iter()
            .filter(|(p, d)| *p == P1 && matches!(d, decision::Decision::DeclareAttackers { .. }));
        assert_eq!(chosen.count(), if pay { 1 } else { 2 });
        t.g.dirty = true;
        t.g.recompute();
        assert_eq!(t.pt(omnath), if pay { (5, 5) } else { (7, 7) });
    }
}
