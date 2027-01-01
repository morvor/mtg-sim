//! Release-note item rulings-notes-2 (Marvel Super Heroes) — reflexive triggered abilities
//! (CR 603.12), modes chosen as an ability triggers (CR 700.2), and copies of abilities
//! (CR 707.10).

use crate::r_notes_2_common::{abilities_of, hurt};
use crate::r_oct26_1_common::{e, plus1};
use crate::r_oct26_3_common::FOE;
use crate::r_p130_common::{no_target_yet, resolve_into_reflexive};
use crate::r_s01_common::supported;
use crate::r_s02_common::{create_token, target_candidates};
use crate::r_s04_common::{add_mana, can_cycle, cycle};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, has_kw};
use crate::r_s24_common::tapped;
use crate::r_s25_common::{cast_new, change_copy_targets, keep_copy_targets, targets_of};
use crate::r_s29_common::choose_modes;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{StackKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn red_hulks_damage_is_a_second_ability_with_its_own_target() {
    cr!("603.12", "603.3d", "608.2h", "115.4");
    release_note!("Red Hulk", "ceece1d3");
    supported("Red Hulk");
    let mut t = TestGame::new(2);
    let hulk = t.battlefield(P0, "Red Hulk");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let from = t.asked().len();
    hurt(&mut t, bears, e(hulk), 2);
    t.settle();
    no_target_yet(&t, P0, from);
    t.answer_targets(P0, &[e(bears)]);
    let reflexive = resolve_into_reflexive(&mut t, &[e(bears)]);
    assert_eq!(plus1(&t, hulk), 1);
    // "any other target": not himself.
    let offered = target_candidates(&t, P0, from);
    assert!(offered[0].contains(&FOE) && !offered[0].contains(&e(hulk)));
    // Players can respond: the number of counters is counted as it resolves.
    assert_eq!(t.obj(reflexive).controller, P0);
    crate::r_s29_common::put_counters(&mut t, hulk, "+1/+1", 1);
    cast_new(&mut t, P1, "Giant Growth", &[e(bears)]);
    t.resolve();
    t.resolve();
    assert_eq!(t.obj_now(bears).damage, 2);
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn red_hulk_deals_no_damage_unless_he_gets_a_counter() {
    cr!("603.12", "704.5g", "608.2h", "614.17");
    release_note!("Red Hulk", "61e22356");
    // Lethal damage: he's gone, and the ability resolves without doing anything. Likewise
    // when he can't have counters.
    supported("Solemnity");
    for (n, solemn) in [(7, false), (2, true), (6, false)] {
        let mut t = TestGame::new(2);
        let hulk = t.battlefield(P0, "Red Hulk");
        let bears = t.battlefield(P1, "Grizzly Bears");
        if solemn {
            t.battlefield(P1, "Solemnity");
        }
        t.answer_targets(P0, &[FOE]);
        hurt(&mut t, bears, e(hulk), n);
        t.settle();
        assert_eq!(t.on_battlefield(hulk), n < 7);
        assert_eq!(abilities_of(&t, hulk).len(), 1);
        t.resolve();
        let reflexive = n < 7 && !solemn;
        assert_eq!(t.stack_len(), usize::from(reflexive), "{n} {solemn}");
        // The counter was put on him: if he leaves now, the damage is still dealt.
        if reflexive {
            move_to(&mut t, hulk, Zone::Hand(P0));
        }
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - i32::from(reflexive));
    }
}

#[test]
fn rewrite_historys_cards_are_targeted_after_the_sacrifice() {
    cr!("603.12", "701.21a", "603.3d");
    release_note!("Rewrite History", "d88caba1");
    supported("Rewrite History");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let plan = t.battlefield(P0, "Rewrite History");
        let bolt = t.graveyard(P0, "Lightning Bolt");
        let rot = t.graveyard(P0, "Mind Rot");
        let bears = t.graveyard(P0, "Grizzly Bears");
        t.g.objects[plan.0 as usize]
            .counters
            .insert("plan".into(), 3);
        let from = t.asked().len();
        crate::r_s29_common::put_counters(&mut t, plan, "plan", 1);
        no_target_yet(&t, P0, from);
        if gone {
            // It can't be sacrificed: no second ability.
            move_to(&mut t, plan, Zone::Hand(P0));
            t.resolve();
            assert_eq!(t.stack_len(), 0);
            assert_eq!(t.graveyard_size(P0), 3);
            continue;
        }
        // An instant put into the graveyard in response can be a target.
        cast_new(&mut t, P0, "Shock", &[FOE]);
        t.resolve();
        t.answer_targets(P0, &[e(bolt), e(rot)]);
        resolve_into_reflexive(&mut t, &[e(bolt), e(rot)]);
        assert!(t.in_graveyard(P0, "Rewrite History"));
        // (The first choice was the Shock's.)
        let offered = target_candidates(&t, P0, from);
        assert_eq!(offered[1].len(), 3, "the Shock too: {offered:?}");
        assert!(!offered[1].contains(&e(bears)));
        // In response one of them leaves the graveyard.
        move_to(&mut t, rot, Zone::Exile);
        t.resolve();
        assert_eq!(t.zone(bolt), Zone::Hand(P0));
        assert_eq!(t.zone(rot), Zone::Exile);
    }
}

#[test]
fn speeds_target_is_chosen_once_the_mana_is_paid() {
    cr!("603.12", "603.3d", "509.1b");
    release_note!("Speed, Young Avenger", "1cbf47b5");
    supported("Speed, Young Avenger");
    for pay in [false, true] {
        let mut t = TestGame::new(2);
        let speed = t.battlefield(P0, "Speed, Young Avenger");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let goblin = t.battlefield(P0, "Raging Goblin");
        let from = t.asked().len();
        cast_new(&mut t, P0, "Mind Stone", &[]);
        t.settle();
        assert_eq!(abilities_of(&t, speed).len(), 1);
        no_target_yet(&t, P0, from);
        add_mana(&mut t, P0, ManaType::R, 1);
        t.answer_yes(P0, pay);
        if pay {
            t.answer_targets(P0, &[e(goblin)]);
            resolve_into_reflexive(&mut t, &[e(goblin)]);
            assert_eq!(t.g.player(P0).mana_pool.total(), 0);
            let offered = target_candidates(&t, P0, from);
            assert!(offered[0].contains(&e(speed)) && !offered[0].contains(&e(bears)));
        } else {
            t.resolve();
            assert_eq!(
                t.g.player(P0).mana_pool.total(),
                1,
                "{:?} {}",
                t.offered_since(from),
                t.dump_log()
            );
        }
        // The Mind Stone is under it.
        assert_eq!(t.stack_len(), 1 + usize::from(pay));
        t.resolve_all();
        let blocker = t.battlefield(P1, "Hill Giant");
        let hasty = t.battlefield(P1, "Raging Goblin");
        crate::r_s01_common::attack_with(&mut t, &[(goblin, FOE), (speed, FOE)]);
        crate::r_s21_common::go_to(&mut t, Step::DeclareAttackers);
        let legal = |t: &mut TestGame, b, a| crate::r_s21_common::legal_blocks(t, P1, &[(b, a)]);
        assert_eq!(legal(&mut t, blocker, goblin), !pay);
        assert!(legal(&mut t, hasty, goblin) && legal(&mut t, blocker, speed));
    }
}

#[test]
fn spider_man_taps_before_the_creature_is_chosen() {
    cr!("603.12", "603.3d", "508.1k");
    release_note!("Spider-Man, To the Rescue", "87585538");
    supported("Spider-Man, To the Rescue");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let attacker = t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Hill Giant");
    crate::r_s01_common::attack_with(&mut t, &[(attacker, FOE)]);
    let from = t.asked().len();
    let spidey = enter(&mut t, P0, "Spider-Man, To the Rescue");
    no_target_yet(&t, P0, from);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[e(bears)]);
    resolve_into_reflexive(&mut t, &[e(bears)]);
    assert!(tapped(&t, spidey));
    let offered = target_candidates(&t, P0, from);
    assert_eq!(offered[0], vec![e(bears)]);
    // Players can respond before it's indestructible.
    assert!(!has_kw(&t, bears, KeywordKind::Indestructible));
    t.resolve();
    assert!(has_kw(&t, bears, KeywordKind::Indestructible));
    // Not tapped (declined, or tapped already): no second ability.
    for already in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Grizzly Bears");
        let spidey = enter(&mut t, P0, "Spider-Man, To the Rescue");
        if already {
            t.g.tap(spidey);
        }
        t.answer_yes(P0, already);
        t.resolve();
        assert_eq!(t.stack_len(), 0, "{already}");
    }
}

// ---------------------------------------------------------------------------------------
// The Ruinous Wrecking Crew.
// ---------------------------------------------------------------------------------------

/// P0 casts the Crew for X with `modes`; the mode choices offered (number of modes, the
/// most that can be chosen).
fn crew(t: &mut TestGame, x: u32, modes: &[usize]) -> Vec<(usize, usize)> {
    supported("The Ruinous Wrecking Crew");
    add_mana(t, P0, ManaType::B, 1);
    add_mana(t, P0, ManaType::R, 1 + x);
    let c = t.hand(P0, "The Ruinous Wrecking Crew");
    let from = t.asked().len();
    t.cast(P0, c).x(x as i64).go();
    choose_modes(t, P0, modes);
    t.resolve();
    assert_eq!(plus1(t, c), x);
    t.offered_since(from)
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseModes {
                available,
                max,
                allow_repeat,
                ..
            } => {
                assert!(!allow_repeat);
                Some((available.len(), *max as usize))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_wrecking_crew_does_each_thing_once_in_the_printed_order() {
    cr!("700.2d", "700.2", "608.2c", "107.3m");
    release_note!("The Ruinous Wrecking Crew", "a903d6a2");
    release_note!("The Ruinous Wrecking Crew", "3bfcb35b");
    // X = 6: at most four modes, and the same one can't be chosen twice.
    let mut t = TestGame::new(2);
    t.hand(P0, "Forest");
    // (No token to destroy: the third isn't available.)
    let offered = crew(&mut t, 6, &[1]);
    assert_eq!(offered, [(3, 3)]);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    let mut t = TestGame::new(2);
    create_token(&mut t, P1, "Soldier");
    let offered = crew(&mut t, 6, &[1, 1]);
    assert_eq!(offered, [(4, 4)]);
    t.resolve_all();
    assert!(t.life(P1) >= 18, "at most once");

    // Modes three and four, however they're announced: the token is destroyed, and P1 then
    // sacrifices another creature.
    for announced in [[2, 3], [3, 2]] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let token = create_token(&mut t, P1, "Soldier");
        t.answer_targets(P0, &[e(token)]);
        let mine = t.battlefield(P0, "Hill Giant");
        t.answer_choose(P0, &[e(mine)]);
        crew(&mut t, 2, &announced);
        t.answer_choose(P1, &[e(token)]);
        t.resolve_all();
        assert!(!t.on_battlefield(token), "{}", t.dump_log());
        assert!(!t.on_battlefield(bears));
        assert!(!t.on_battlefield(mine));
    }
    // X = 1: one mode.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let offered = crew(&mut t, 1, &[1, 3]);
    assert_eq!(offered, [(3, 1)]);
    t.resolve_all();
    assert!(t.life(P1) == 20 || t.on_battlefield(bears), "not both");
}

// ---------------------------------------------------------------------------------------
// Scientist Supreme of A.I.M.: "Pay 2 life: Copy target activated or triggered ability you
// control from an artifact source. You may choose new targets for the copy. Activate only
// during your turn and only once each turn."
// ---------------------------------------------------------------------------------------

/// P0's Scientist Supreme copies `ability`, and its ability resolves. The copy.
/// The copy's targets are changed to `new` unless that's empty.
fn copy_ability(t: &mut TestGame, ability: ObjectId, new: &[Entity]) -> ObjectId {
    supported("Scientist Supreme of A.I.M.");
    let s = t.battlefield(P0, "Scientist Supreme of A.I.M.");
    activate_containing(t, P0, s, "Copy target").unwrap();
    let on_stack = *t.g.stack.last().unwrap();
    assert_eq!(targets_of(t, on_stack), vec![e(ability)]);
    if new.is_empty() {
        keep_copy_targets(t, P0);
    } else {
        change_copy_targets(t, P0, &new.iter().map(|x| Some(*x)).collect::<Vec<_>>());
    }
    let before = t.stack_len();
    t.resolve();
    t.clear_answers();
    // One more instance on the stack, above the original.
    assert_eq!(t.stack_len(), before);
    let copy = *t.g.stack.last().unwrap();
    assert_ne!(copy, ability);
    assert!(t.g.stack.contains(&ability));
    copy
}

fn source_of(t: &TestGame, ability: ObjectId) -> ObjectId {
    match &t.obj(ability).stack.as_ref().unwrap().kind {
        StackKind::Activated { source, .. } | StackKind::Triggered { source, .. } => *source,
        k => panic!("not an ability: {k:?}"),
    }
}

#[test]
fn scientist_supreme_copies_the_ability_with_its_source_and_nothing_else() {
    cr!("707.10", "707.10b", "707.10c", "113.7");
    release_note!("Scientist Supreme of A.I.M.", "f44f0542");
    release_note!("Scientist Supreme of A.I.M.", "676cea39");
    release_note!("Scientist Supreme of A.I.M.", "288a62f0");
    // An activated ability with a target: Rod of Ruin ("{3}, {T}: This artifact deals 1
    // damage to any target"), whose source deals the copy's damage too.
    let mut t = TestGame::new(3);
    let rod = t.battlefield(P0, "Rod of Ruin");
    let abilities = t.obj(rod).chars.abilities.len();
    add_mana(&mut t, P0, ManaType::C, 3);
    let ping = t.activate(P0, rod, 0, &[FOE]).unwrap().unwrap();
    let copy = copy_ability(&mut t, ping, &[Entity::Player(P2)]);
    assert_eq!((source_of(&t, copy), t.obj(copy).controller), (rod, P0));
    assert_eq!(targets_of(&t, copy), vec![Entity::Player(P2)]);
    assert_eq!(targets_of(&t, ping), vec![FOE]);
    // No permanent gained an ability.
    assert_eq!(t.obj(rod).chars.abilities.len(), abilities);
    t.resolve_all();
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [18, 19, 19]);
    let from_rod =
        t.g.history
            .damage_sources
            .iter()
            .filter(|(s, _)| *s == rod)
            .count();
    assert!(from_rod >= 1);

    // Without targets: Mind Stone's draw, whose source was sacrificed; and a triggered
    // ability, Elsewhere Flask's "When this artifact enters, draw a card."
    let mut t = TestGame::new(2);
    let stone = t.battlefield(P0, "Mind Stone");
    add_mana(&mut t, P0, ManaType::C, 1);
    activate_containing(&mut t, P0, stone, "Draw").unwrap();
    let draw = *t.g.stack.last().unwrap();
    let copy = copy_ability(&mut t, draw, &[]);
    assert_eq!(source_of(&t, copy), source_of(&t, draw));
    t.resolve_all();
    assert_eq!(t.library_size(P0), 28);
    assert!(t.in_graveyard(P0, "Mind Stone"));

    let mut t = TestGame::new(2);
    let flask = enter(&mut t, P0, "Elsewhere Flask");
    let draw = abilities_of(&t, flask)[0];
    let copy = copy_ability(&mut t, draw, &[]);
    assert_eq!(source_of(&t, copy), flask);
    t.resolve_all();
    assert_eq!(t.library_size(P0), 28);
}

#[test]
fn an_artifact_source_can_be_a_card_in_any_zone() {
    cr!("113.7", "113.7a", "702.29a", "109.2");
    release_note!("Scientist Supreme of A.I.M.", "0bf85a34");
    supported("Runaway Boulder");
    // Cycling an artifact card, or a creature card.
    for (card, ok) in [("Runaway Boulder", true), ("Barkhide Mauler", false)] {
        let mut t = TestGame::new(2);
        let s = t.battlefield(P0, "Scientist Supreme of A.I.M.");
        let c = t.hand(P0, card);
        add_mana(&mut t, P0, ManaType::C, 2);
        assert!(can_cycle(&mut t, P0, c));
        cycle(&mut t, P0, c, 0).unwrap();
        assert_eq!(t.zone(c), Zone::Graveyard(P0));
        let from = t.asked().len();
        let r = activate_containing(&mut t, P0, s, "Copy target");
        assert_eq!(
            r.is_ok(),
            ok,
            "{card}: {:?}",
            target_candidates(&t, P0, from)
        );
        t.resolve_all();
        assert_eq!(t.library_size(P0), 29 - usize::from(ok), "{card}");
    }
    // An artifact card in a graveyard: Scrapheap Scrounger ("{1}{B}, Exile another creature
    // card from your graveyard: Return this card from your graveyard to the battlefield").
    supported("Scrapheap Scrounger");
    let mut t = TestGame::new(2);
    let scrounger = t.graveyard(P0, "Scrapheap Scrounger");
    t.graveyard(P0, "Grizzly Bears");
    add_mana(&mut t, P0, ManaType::B, 2);
    activate_containing(&mut t, P0, scrounger, "from your graveyard").unwrap();
    let ability = *t.g.stack.last().unwrap();
    copy_ability(&mut t, ability, &[]);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Scrapheap Scrounger").len(), 1);
}

#[test]
fn a_copied_imprint_ability_exiles_a_second_land() {
    cr!("607.2a", "607.2", "707.10", "607.1");
    release_note!("Scientist Supreme of A.I.M.", "edb67032");
    supported("Extraplanar Lens");
    // Extraplanar Lens: a Forest and an Island are exiled.
    for copied in [false, true] {
        let mut t = TestGame::new(2);
        let exiled = ["Forest", "Island"].map(|n| t.battlefield(P0, n));
        let lands = ["Forest", "Island", "Swamp"].map(|n| t.battlefield(P0, n));
        let theirs = t.battlefield(P1, "Forest");
        t.answer_targets(P0, &[e(exiled[0])]);
        let lens = enter(&mut t, P0, "Extraplanar Lens");
        let imprint = abilities_of(&t, lens)[0];
        if copied {
            let copy = copy_ability(&mut t, imprint, &[e(exiled[1])]);
            assert_eq!(targets_of(&t, copy), vec![e(exiled[1])]);
        }
        t.answer_yes(P0, true).answer_yes(P0, true);
        t.resolve_all();
        t.clear_answers();
        assert_eq!(t.zone(exiled[0]), Zone::Exile);
        assert_eq!(t.zone(exiled[1]) == Zone::Exile, copied);
        // A land with the same name as either one gives one more mana, a Forest and an
        // Island alike; its controller adds it.
        for (land, extra) in lands.into_iter().zip([true, copied, false]) {
            t.g.players[P0.idx()].mana_pool = Default::default();
            t.activate(P0, land, 0, &[]).unwrap();
            t.settle();
            assert_eq!(
                t.g.player(P0).mana_pool.total(),
                1 + usize::from(extra),
                "{} copied: {copied}",
                t.obj(land).chars.name
            );
        }
        t.activate(P1, theirs, 0, &[]).unwrap();
        t.settle();
        assert_eq!(t.g.player(P1).mana_pool.total(), 2);
    }
}
