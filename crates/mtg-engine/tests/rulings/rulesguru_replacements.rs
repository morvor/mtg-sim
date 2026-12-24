//! Situations of RulesGuru's questions of batch rg-10 (docs/rulesguru/README.md), in our own
//! words: replacement and prevention effects on moves, draws, turns, tokens, mana and damage.

use crate::r_p008_common::damage_events;
use crate::r_p055_common::next_turns;
use crate::r_p103_common::{graveyard_names, pl};
use crate::r_residue_counters_common::*;
use crate::r_s05_common::{colors, tokens_with_subtype};
use crate::r_s06_common::{activate_containing, has_kw};
use crate::r_s09_common::legal_attack;
use crate::r_s11_common::{empty_library, manifest_card, turn_face_up};
use crate::r_s24_common::pool;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::player_control::decider;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{Color, ColorSet};
use mtg_engine::*;

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// P0's upkeep in a turn with a draw step (the first turn of the game has none, CR 103.8a).
fn upkeep(t: &mut TestGame) {
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
}

/// P0 casts Pain, half of a split card: "Target player discards a card.", at P1.
fn pain(t: &mut TestGame) {
    t.lands(P0, "Swamp", 1);
    let card = t.hand(P0, "Pain // Suffering");
    t.cast(P0, card)
        .method(CastMethod::Half(0))
        .target(pl(P1))
        .go();
}

/// How often `p` was asked a yes/no question since `from`.
fn yes_no(t: &TestGame, p: PlayerId, from: usize) -> usize {
    t.asked()[from..]
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// `p` chooses this object as the source when an effect asks for one.
fn choose_source(t: &mut TestGame, p: PlayerId, source: ObjectId) {
    t.answer_choose(p, &[obj(source)]);
}

#[test]
fn a_face_down_creature_dies_before_its_cards_own_replacement_exists() {
    cr!("614.4", "708.2a", "701.40a");
    rulesguru!(50, 51, 52);
    supported("Dryad Militant");
    supported("Firestorm Phoenix");
    // Dryad Militant looks for an instant or sorcery card; Blightsteel Colossus and Firestorm
    // Phoenix would replace their own move, but face down they have no such ability.
    for (manifested, blocker) in [
        ("Terashi's Verdict", "Highborn Vampire"),
        ("Blightsteel Colossus", "Goblin Piker"),
        ("Firestorm Phoenix", "Carnage Tyrant"),
    ] {
        let mut t = game();
        t.battlefield(P0, "Dryad Militant");
        let m = manifest_card(&mut t, P0, manifested);
        t.obj_mut(m).summoning_sick = false;
        let b = t.battlefield(P1, blocker);
        attack_with(&mut t, &[(m, pl(P1))]);
        block_and_finish(&mut t, P1, &[(b, m)]);
        t.settle();
        assert_eq!(graveyard_names(&t, P0), vec![manifested.to_string()]);
        assert!(!t.in_exile(manifested) && !t.in_hand(P0, manifested));
    }
}

#[test]
fn kirtars_wrath_counts_the_graveyard_before_it_destroys_and_moves() {
    cr!("608.2c", "608.2n");
    rulesguru!(135);
    supported("Kirtar's Wrath");
    for (cards, spirits) in [(6, 0), (7, 2)] {
        let mut t = game();
        for _ in 0..cards {
            t.graveyard(P0, "Opt");
        }
        let bear = t.battlefield(P0, "Leopard-Spotted Jiao");
        cast_new(&mut t, P0, "Kirtar's Wrath", &[]);
        t.resolve_all();
        assert!(!t.on_battlefield(bear));
        assert_eq!(tokens_with_subtype(&t, P0, "Spirit").len(), spirits);
        assert_eq!(t.graveyard_size(P0), cards + 2);
    }
}

#[test]
fn a_paradise_returned_in_the_untap_step_keeps_gibbering_descents_upkeep() {
    cr!("614.10", "502.3");
    rulesguru!(262);
    supported("Gibbering Descent");
    supported("Undiscovered Paradise");
    // Hellbent as the upkeep step would begin is what counts.
    for tapped_for_mana in [true, false] {
        let mut t = game();
        t.battlefield(P0, "Gibbering Descent");
        let land = t.battlefield(P0, "Undiscovered Paradise");
        if tapped_for_mana {
            t.activate(P0, land, 0, &[]).unwrap();
        }
        t.advance_to(P1, Step::PostcombatMain);
        assert_eq!((t.hand_size(P0), t.life(P0)), (0, 20));
        t.advance_to(P0, Step::Draw);
        let lost = i32::from(tapped_for_mana);
        assert_eq!(t.life(P0), 20 - lost);
        assert_eq!(
            t.in_graveyard(P0, "Undiscovered Paradise"),
            tapped_for_mana,
            "returned, then discarded"
        );
        assert_eq!(t.on_battlefield(land), !tapped_for_mana);
    }
}

#[test]
fn a_destroyed_rest_in_peace_is_exiled_and_the_sorcery_isnt() {
    cr!("614.4", "608.2n");
    rulesguru!(407);
    supported("Ondu Inversion // Ondu Skyruins");
    let mut t = game();
    t.battlefield(P0, "Rest in Peace");
    t.battlefield(P0, "Orazca Raptor");
    cast_new(&mut t, P0, "Ondu Inversion // Ondu Skyruins", &[]);
    t.resolve_all();
    assert!(t.in_exile("Rest in Peace") && t.in_exile("Orazca Raptor"));
    assert_eq!(graveyard_names(&t, P0), vec!["Ondu Inversion".to_string()]);
}

#[test]
fn damping_sphere_after_mana_reflection_makes_one_colorless() {
    cr!("614.5", "616.1f", "616.2", "106.12b");
    rulesguru!(564);
    supported("Mana Reflection");
    supported("Damping Sphere");
    for sphere in [true, false] {
        let mut t = game();
        t.battlefield(P0, "Mana Reflection");
        if sphere {
            t.battlefield(P1, "Damping Sphere");
        }
        let land = t.battlefield(P0, "Hammerheim");
        t.activate(P0, land, 0, &[]).unwrap();
        let (r, c) = if sphere { (0, 1) } else { (2, 0) };
        assert_eq!(pool(&t, P0, ManaType::R), r);
        assert_eq!(pool(&t, P0, ManaType::C), c);
    }
}

#[test]
fn a_life_gain_that_cant_happen_isnt_replaced_by_lich() {
    cr!("119.7", "614.17", "614.17c");
    rulesguru!(619);
    ruling!(
        "Leyline of Punishment",
        "Effects that would replace gaining life with some other effect won’t be able to do anything because it’s impossible for players to gain life."
    );
    supported("Lich");
    for (leyline, drawn) in [(true, 0), (false, 4)] {
        let mut t = game();
        if leyline {
            t.battlefield(P0, "Leyline of Punishment");
        }
        t.battlefield(P1, "Lich");
        let life = t.life(P1);
        t.enter(P1, "Honey Mammoth");
        t.resolve_all();
        assert_eq!(t.life(P1), life);
        assert_eq!(t.hand_size(P1), drawn);
    }
}

#[test]
fn two_chains_of_mephistopheles_leave_sylvan_library_nothing_to_put_back() {
    cr!("614.5", "616.1", "614.11", "121.2");
    rulesguru!(647);
    supported("Chains of Mephistopheles");
    supported("Sylvan Library");
    let mut t = game();
    t.battlefield(P0, "Sylvan Library");
    t.battlefield(P1, "Chains of Mephistopheles");
    t.battlefield(P1, "Chains of Mephistopheles");
    upkeep(&mut t);
    stack_library(&mut t, P0, &["Island", "Swamp", "Mountain", "Forest"]);
    let size = t.library_size(P0);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Draw);
    // The first draw of the draw step isn't replaced.
    assert!(t.in_hand(P0, "Island"));
    t.resolve_all();
    // First additional draw: one Chains has the Island discarded and a card drawn, which the
    // other replaces: no card to discard, so a card is milled. Second: a card is milled.
    let mut names = graveyard_names(&t, P0);
    names.sort();
    assert_eq!(names, ["Island", "Mountain", "Swamp"]);
    assert_eq!(t.hand_size(P0), 0);
    assert_eq!(t.library_size(P0), size - 3);
    assert_eq!(t.life(P0), 20);
}

#[test]
fn enduring_renewal_with_keranos_and_sindbad() {
    cr!("614.11b", "614.6", "121.6c");
    rulesguru!(650);
    supported("Enduring Renewal");
    supported("Sindbad");
    supported("Keranos, God of Storms");
    // (top card, in hand after, Keranos triggers)
    for (top, drawn) in [
        ("Grizzly Bears", false),
        ("Island", true),
        ("Divination", true),
    ] {
        let mut t = game();
        t.battlefield(P0, "Enduring Renewal");
        t.battlefield(P0, "Keranos, God of Storms");
        let sindbad = t.battlefield(P0, "Sindbad");
        upkeep(&mut t);
        // The next card, for Keranos's land trigger, is a land.
        stack_library(&mut t, P0, &[top, "Swamp"]);
        t.answer_targets(P0, &[pl(P1)]);
        t.activate(P0, sindbad, 0, &[]).unwrap();
        t.resolve();
        assert_eq!(t.in_graveyard(P0, top), !drawn, "{top}");
        // Sindbad's "if it isn't a land card, discard it" finds no card it drew.
        assert_eq!(t.in_hand(P0, top), drawn, "{top}");
        assert_eq!(t.stack_len(), usize::from(drawn), "{top}");
        t.resolve_all();
        assert_eq!(t.life(P1), if top == "Divination" { 17 } else { 20 });
        assert_eq!(t.in_hand(P0, "Swamp"), top == "Island");
    }
}

#[test]
fn the_player_themself_may_skip_the_turn_mindslaver_would_control() {
    cr!("724.1", "614.10", "614.10b");
    rulesguru!(719);
    ruling!(
        "Mindslaver",
        "If the targeted player skips their next turn, you’ll control the next turn the affected player actually takes."
    );
    let mut t = game();
    let vault = t.battlefield(P1, "Time Vault");
    t.g.tap(vault);
    let slaver = t.battlefield(P0, "Mindslaver");
    t.lands(P0, "Island", 4);
    t.activate(P0, slaver, 0, &[pl(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(decider(&t.g, P1), P1);
    // P1's own answer: they skip the turn.
    let from = t.asked().len();
    t.answer_yes(P1, true);
    assert_eq!(next_turns(&mut t, 1), vec![P0]);
    assert_eq!(yes_no(&t, P1, from), 1);
    assert_eq!(decider(&t.g, P1), P1);
    t.advance_to(P0, Step::Upkeep);
    assert!(!tapped(&t, vault));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(decider(&t.g, P1), P0, "the next turn P1 takes");
}

#[test]
fn an_angel_from_legion_warboss_has_haste_and_must_attack() {
    cr!("614.6", "508.1d");
    rulesguru!(871);
    supported("Legion Warboss");
    supported("Divine Visitation");
    let mut t = game();
    t.battlefield(P0, "Divine Visitation");
    t.battlefield(P0, "Legion Warboss");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert!(tokens_with_subtype(&t, P0, "Goblin").is_empty());
    let angels = tokens_with_subtype(&t, P0, "Angel");
    assert_eq!(angels.len(), 1);
    let angel = angels[0];
    assert_eq!(t.pt(angel), (4, 4));
    assert_eq!(colors(&t, angel), ColorSet::single(Color::White));
    for kw in [
        KeywordKind::Flying,
        KeywordKind::Vigilance,
        KeywordKind::Haste,
    ] {
        assert!(has_kw(&t, angel, kw), "{kw:?}");
    }
    assert!(!legal_attack(&mut t, &[]));
    assert!(legal_attack(&mut t, &[(angel, pl(P1))]));
}

#[test]
fn nexus_of_fate_is_shuffled_in_before_the_second_explore() {
    cr!("701.44a", "614.6", "608.2c");
    rulesguru!(879);
    supported("Jadelight Ranger");
    supported("Nexus of Fate");
    // The library is just the Nexus, so the second explore reveals it only if it is back.
    let mut t = game();
    empty_library(&mut t, P0);
    t.library_top(P0, "Nexus of Fate");
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer_yes(P0, false);
    let ranger = t.enter(P0, "Jadelight Ranger");
    t.resolve_all();
    assert_eq!(yes_no(&t, P0, from), 2, "it was revealed twice");
    assert_eq!(plus1(&t, ranger), 2);
    assert_eq!(t.library_size(P0), 1);
    assert_eq!(t.graveyard_size(P0), 0);
}

#[test]
fn kalitas_dying_together_with_the_blocker_still_exiles_it() {
    cr!("704.3", "614.4", "614.6");
    rulesguru!(890);
    supported("Kalitas, Traitor of Ghet");
    let mut t = game();
    let kalitas = t.battlefield(P0, "Kalitas, Traitor of Ghet");
    let ogre = t.battlefield(P1, "Ogre Siegebreaker");
    attack_with(&mut t, &[(kalitas, pl(P1))]);
    block_and_finish(&mut t, P1, &[(ogre, kalitas)]);
    t.settle();
    assert!(t.in_graveyard(P0, "Kalitas, Traitor of Ghet"));
    assert!(t.in_exile("Ogre Siegebreaker"));
    assert_eq!(tokens_with_subtype(&t, P0, "Zombie").len(), 1);
}

#[test]
fn dredge_or_asmodeus_whichever_the_player_chooses() {
    cr!("616.1", "702.52a", "614.11");
    rulesguru!(963);
    supported("Asmodeus the Archfiend");
    for dredge in [true, false] {
        let mut t = game();
        t.battlefield(P0, "Asmodeus the Archfiend");
        t.graveyard(P0, "Shambling Shell");
        upkeep(&mut t);
        let size = t.library_size(P0);
        prefer_replacement(
            &mut t,
            P0,
            if dredge {
                "Shambling Shell"
            } else {
                "Asmodeus"
            },
        );
        t.answer_yes(P0, dredge);
        t.advance_to(P0, Step::Draw);
        assert_eq!(t.in_hand(P0, "Shambling Shell"), dredge);
        assert_eq!(t.library_size(P0), size - if dredge { 3 } else { 1 });
        assert_eq!(t.graveyard_size(P0), if dredge { 3 } else { 1 });
        let face_down = t.g.exile.iter().filter(|id| t.obj(**id).face_down).count();
        assert_eq!(face_down, usize::from(!dredge));
    }
}

#[test]
fn legacy_weapon_discarded_to_pain_is_a_shuffle_the_spell_caused() {
    cr!("614.6", "603.2");
    rulesguru!(1012);
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    supported("Psychogenic Probe");
    supported("Legacy Weapon");
    let mut t = game();
    t.battlefield(P0, "Psychogenic Probe");
    t.hand(P1, "Legacy Weapon");
    let size = t.library_size(P1);
    pain(&mut t);
    t.resolve_all();
    assert_eq!(t.library_size(P1), size + 1);
    assert_eq!((t.life(P0), t.life(P1)), (20, 18));
}

#[test]
fn a_skipped_draw_shows_keranos_no_card() {
    cr!("614.10", "614.11");
    rulesguru!(1119);
    supported("Possessed Portal");
    let mut t = game();
    t.battlefield(P0, "Possessed Portal");
    t.battlefield(P0, "Keranos, God of Storms");
    upkeep(&mut t);
    let size = t.library_size(P0);
    let from = t.asked().len();
    t.advance_to(P0, Step::Draw);
    t.settle();
    assert_eq!(t.library_size(P0), size);
    assert_eq!(t.hand_size(P0), 0);
    assert_eq!(t.stack_len(), 0);
    assert_eq!(yes_no(&t, P0, from), 0, "nothing to reveal");
}

#[test]
fn a_counter_that_cant_be_put_is_a_cost_that_cant_be_paid() {
    cr!("118.11", "614.17b", "614.17c");
    rulesguru!(1124);
    supported("Barrenton Medic");
    supported("Vizier of Remedies");
    for solemnity in [true, false] {
        let mut t = game();
        if solemnity {
            t.battlefield(P1, "Solemnity");
        }
        t.battlefield(P0, "Vizier of Remedies");
        let medic = t.battlefield(P0, "Barrenton Medic");
        t.g.tap(medic);
        assert_eq!(t.activate(P0, medic, 1, &[]).is_err(), solemnity);
        t.resolve_all();
        assert_eq!(tapped(&t, medic), solemnity);
        assert_eq!(t.counters(medic, "-1/-1"), 0);
    }
}

#[test]
fn hooded_hydra_turned_up_gets_eleven_or_twelve_counters() {
    cr!("614.1e", "614.16", "616.1", "708.11");
    rulesguru!(1163);
    supported("Hooded Hydra");
    for (first, n) in [("Hardened Scales", 12), ("Doubling Season", 11)] {
        let mut t = game();
        t.battlefield(P0, "Hardened Scales");
        t.battlefield(P0, "Doubling Season");
        t.lands(P0, "Forest", 8);
        let card = t.hand(P0, "Hooded Hydra");
        t.cast(P0, card)
            .method(CastMethod::FaceDown(KeywordKind::Morph))
            .go();
        t.resolve();
        let hydra = t.g.current(card);
        assert!(t.obj(hydra).face_down);
        prefer_replacement(&mut t, P0, first);
        assert!(turn_face_up(&mut t, P0, hydra));
        assert_eq!(plus1(&t, hydra), n, "{first} first");
    }
}

#[test]
fn narset_stops_the_draw_dredge_would_replace() {
    cr!("614.17", "614.17c", "121.2b", "702.52a");
    rulesguru!(1197);
    ruling!(
        "Narset, Parter of Veils",
        "Replacement effects (such as that of Underrealm Lich or the first ability of Jace, Wielder of Mysteries) can't be used to replace draws that Narset disallows."
    );
    supported("Necroplasm");
    let mut t = game();
    t.battlefield(P1, "Narset, Parter of Veils");
    t.battlefield(P0, "Sylvan Library");
    upkeep(&mut t);
    t.advance_to(P0, Step::Draw);
    assert_eq!(t.hand_size(P0), 1);
    t.graveyard(P0, "Necroplasm");
    let size = t.library_size(P0);
    let from = t.asked().len();
    for _ in 0..3 {
        t.answer_yes(P0, true);
    }
    t.resolve_all();
    // P0 can't choose to draw two more cards (CR 121.2b), so there is no draw to replace.
    assert_eq!(yes_no(&t, P0, from), 0);
    assert!(t.in_graveyard(P0, "Necroplasm"));
    assert_eq!(t.library_size(P0), size);
    assert_eq!((t.hand_size(P0), t.life(P0)), (1, 20));

    // Divination has P0 draw, whether they can or not: the draws Narset disallows aren't
    // replaced either. Without her the first is, with dredge 2.
    for narset in [true, false] {
        let mut t = game();
        if narset {
            t.battlefield(P1, "Narset, Parter of Veils");
        }
        upkeep(&mut t);
        t.advance_to(P0, Step::PrecombatMain);
        assert_eq!(t.hand_size(P0), 1);
        t.graveyard(P0, "Necroplasm");
        let size = t.library_size(P0);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        cast_new(&mut t, P0, "Divination", &[]);
        t.resolve_all();
        assert_eq!(yes_no(&t, P0, from), usize::from(!narset));
        assert_eq!(t.in_hand(P0, "Necroplasm"), !narset);
        assert_eq!(t.library_size(P0), size - if narset { 0 } else { 3 });
        assert_eq!(t.hand_size(P0), if narset { 1 } else { 3 });
    }
}

#[test]
fn only_an_opalescence_that_is_a_creature_as_it_is_destroyed_is_exiled() {
    cr!("614.4", "700.4");
    rulesguru!(1252);
    supported("Anger of the Gods");
    supported("Pawpatch Formation");
    let mut t = game();
    let a = t.battlefield(P0, "Opalescence");
    let b = t.battlefield(P0, "Opalescence");
    t.g.recompute();
    assert_eq!(t.pt(a), (4, 4));
    t.set_step(P1, Step::PrecombatMain);
    cast_new(&mut t, P1, "Anger of the Gods", &[]);
    t.resolve_all();
    assert_eq!((marked(&t, a), marked(&t, b)), (3, 3));
    for target in [a, b] {
        t.lands(P1, "Forest", 2);
        let card = t.hand(P1, "Pawpatch Formation");
        t.cast(P1, card).modes(&[1]).target(target).go();
        t.resolve_all();
        assert!(!t.on_battlefield(target));
    }
    use mtg_engine::object::Zone;
    assert_eq!(t.zone(a), Zone::Exile);
    // The second is no creature any more once the first is gone.
    assert_eq!(t.zone(b), Zone::Graveyard(P0));
}

#[test]
fn chains_of_mephistopheles_lets_one_card_be_dredged_three_times() {
    cr!("614.5", "616.2", "702.52a", "121.2");
    rulesguru!(1559);
    supported("Rapturous Moment");
    let mut t = game();
    t.battlefield(P0, "Chains of Mephistopheles");
    t.hand(P0, "Shenanigans");
    let size = t.library_size(P0);
    let from = t.asked().len();
    for _ in 0..3 {
        t.answer_yes(P0, true);
    }
    cast_new(&mut t, P0, "Rapturous Moment", &[]);
    t.resolve_all();
    // Each draw: Shenanigans is discarded, and the draw Chains gives is replaced by its
    // dredge. Then it is discarded by the spell.
    assert_eq!(yes_no(&t, P0, from), 3);
    assert_eq!(t.library_size(P0), size - 3);
    assert_eq!(t.hand_size(P0), 0);
    assert!(t.in_graveyard(P0, "Shenanigans"));
    assert_eq!(t.graveyard_size(P0), 3 + 2);
}

#[test]
fn a_stranglehold_cast_after_the_extra_turn_was_given_skips_it() {
    cr!("614.10", "614.4", "500.7");
    rulesguru!(1966);
    ruling!(
        "Stranglehold",
        "An “extra turn” means a turn created by a spell or ability."
    );
    supported("Leyline of Anticipation");
    let mut t = game();
    t.battlefield(P1, "Leyline of Anticipation");
    cast_new(&mut t, P0, "Temporal Manipulation", &[]);
    t.resolve_all();
    cast_new(&mut t, P1, "Stranglehold", &[]);
    t.resolve_all();
    assert_eq!(next_turns(&mut t, 2), vec![P1, P0]);
}

#[test]
fn combat_damage_redirected_to_a_capridor_stays_combat_damage() {
    cr!("614.9", "615.1", "120.2a");
    rulesguru!(2099);
    ruling!(
        "Gideon's Sacrifice",
        "Gideon's Sacrifice doesn't change the source of the damage or whether the damage is combat damage."
    );
    supported("Stormwild Capridor");
    supported("Gideon's Sacrifice");
    // The Capridor prevents noncombat damage: Lightning Bolt's, redirected the same way.
    for combat in [true, false] {
        let mut t = game();
        let jedit = t.battlefield(P0, "Jedit Ojanen");
        let capridor = t.battlefield(P1, "Stormwild Capridor");
        attack_with(&mut t, &[(jedit, pl(P1))]);
        t.answer_choose(P1, &[obj(capridor)]);
        cast_new(&mut t, P1, "Gideon's Sacrifice", &[]);
        t.resolve_all();
        if combat {
            t.advance_to(P0, Step::CombatDamage);
            assert_eq!(damage_events(&t, 0), [(jedit, obj(capridor), 5, true)]);
            assert_eq!(plus1(&t, capridor), 0);
            t.settle();
            assert!(t.in_graveyard(P1, "Stormwild Capridor"));
        } else {
            cast_new(&mut t, P0, "Lightning Bolt", &[pl(P1)]);
            t.resolve_all();
            assert!(damage_events(&t, 0).is_empty());
            assert_eq!(plus1(&t, capridor), 3);
        }
        assert_eq!(t.life(P1), 20);
    }
}

#[test]
fn a_gemrazer_merged_with_ghostly_castigator_is_exiled_with_it() {
    cr!("731.3d", "702.140e", "614.6");
    rulesguru!(2497);
    supported("Covetous Castaway // Ghostly Castigator");
    supported("Gemrazer");
    for on_top in [true, false] {
        let mut t = game();
        t.lands(P0, "Island", 5);
        let card = t.graveyard(P0, "Covetous Castaway // Ghostly Castigator");
        t.cast(P0, card)
            .method(CastMethod::Keyword(KeywordKind::Disturb))
            .go();
        t.resolve_all();
        let castigator = t.named_on_battlefield("Ghostly Castigator")[0];
        t.lands(P0, "Forest", 3);
        let gem = t.hand(P0, "Gemrazer");
        t.cast(P0, gem)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(castigator)
            .go();
        t.answer(
            P0,
            DecisionKind::Option,
            Answer::Index(usize::from(!on_top)),
        );
        t.resolve_all();
        assert!(t.on_battlefield(castigator));
        destroy(&mut t, castigator);
        t.settle();
        assert_eq!(t.graveyard_size(P0), 0, "on top: {on_top}");
        assert!(t.in_exile("Gemrazer") && t.in_exile("Covetous Castaway"));
    }
}

#[test]
fn a_discarded_card_exiled_instead_isnt_in_a_graveyard_for_tergrid() {
    cr!("614.6", "701.9a", "400.7e");
    rulesguru!(3057);
    supported("Tergrid, God of Fright // Tergrid's Lantern");
    for rest in [true, false] {
        let mut t = game();
        t.battlefield(P0, "Tergrid, God of Fright // Tergrid's Lantern");
        if rest {
            t.battlefield(P0, "Rest in Peace");
        }
        t.hand(P1, "Bat Whisperer");
        t.answer_yes(P0, true);
        pain(&mut t);
        t.resolve_all();
        assert_eq!(t.in_exile("Bat Whisperer"), rest);
        assert_eq!(
            t.named_on_battlefield("Bat Whisperer").len(),
            usize::from(!rest)
        );
    }
}

#[test]
fn a_draw_from_an_empty_library_replaced_by_words_of_wind_loses_nothing() {
    cr!("614.11", "704.5b", "121.6a");
    rulesguru!(3242);
    supported("Words of Wind");
    for activated in [true, false] {
        let mut t = game();
        let words = t.battlefield(P0, "Words of Wind");
        t.battlefield(P1, "Mountain");
        t.lands(P0, "Island", 1);
        empty_library(&mut t, P0);
        upkeep(&mut t);
        if activated {
            t.activate(P0, words, 0, &[]).unwrap();
            t.resolve_all();
        }
        t.advance_to(P0, Step::Draw);
        t.settle();
        assert_eq!(t.has_lost(P0), !activated);
        // Each player returned a permanent.
        assert_eq!(t.hand_size(P0), usize::from(activated));
        assert_eq!(t.in_hand(P1, "Mountain"), activated);
    }
}

#[test]
fn angels_from_chandra_have_haste_and_are_sacrificed() {
    cr!("614.6", "603.7");
    rulesguru!(3670);
    ruling!(
        "Divine Visitation",
        "Anything else specified in the effect creating the token (such as tapped, attacking, \"That token gains haste,\" or \"Exile that token at end of combat\") still applies."
    );
    supported("Chandra, Acolyte of Flame");
    let mut t = game();
    t.battlefield(P0, "Divine Visitation");
    let chandra = t.battlefield(P0, "Chandra, Acolyte of Flame");
    put_counters(&mut t, chandra, "loyalty", 1);
    activate_containing(&mut t, P0, chandra, "Create two").unwrap();
    t.resolve_all();
    let angels = tokens_with_subtype(&t, P0, "Angel");
    assert_eq!(angels.len(), 2);
    assert!(tokens_with_subtype(&t, P0, "Elemental").is_empty());
    for a in &angels {
        assert_eq!(t.pt(*a), (4, 4));
        assert!(has_kw(&t, *a, KeywordKind::Haste) && has_kw(&t, *a, KeywordKind::Flying));
        assert_eq!(colors(&t, *a), ColorSet::single(Color::White));
    }
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(tokens_with_subtype(&t, P0, "Angel").is_empty());
}

#[test]
fn a_deflecting_palm_deflected_by_another() {
    cr!("615.5", "615.8", "609.7a");
    rulesguru!(4825, 6913);
    ruling!(
        "Deflecting Palm",
        "Deflecting Palm doesn't target any permanent or player. You choose a source of damage as Deflecting Palm resolves."
    );
    supported("Deflecting Palm");
    supported("Carbonize");
    // Carbonize at P1; P1's Palm chooses it, and P0's Palm chooses P1's. Each prevents one
    // instance of damage and is used up, so what P1 is dealt is the damage of P0's Palm.
    let mut t = game();
    let carbonize = cast_new(&mut t, P0, "Carbonize", &[pl(P1)]);
    let theirs = cast_new(&mut t, P1, "Deflecting Palm", &[]);
    let own = cast_new(&mut t, P0, "Deflecting Palm", &[]);
    choose_source(&mut t, P0, theirs);
    choose_source(&mut t, P1, carbonize);
    t.resolve_all();
    assert_eq!(damage_events(&t, 0), [(own, pl(P1), 3, false)]);
    assert_eq!((t.life(P0), t.life(P1)), (20, 17));

    // The same with an unblocked Blind Phantasm (2/3).
    let mut t = game();
    let phantasm = t.battlefield(P0, "Blind Phantasm");
    attack_with(&mut t, &[(phantasm, pl(P1))]);
    let theirs = cast_new(&mut t, P1, "Deflecting Palm", &[]);
    let own = cast_new(&mut t, P0, "Deflecting Palm", &[]);
    choose_source(&mut t, P0, theirs);
    choose_source(&mut t, P1, phantasm);
    t.resolve_all();
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(damage_events(&t, 0), [(own, pl(P1), 2, false)]);
    assert_eq!((t.life(P0), t.life(P1)), (20, 18));
}

#[test]
fn prevented_damage_is_neither_dealt_nor_excess() {
    cr!("120.10", "615.1", "615.6", "603.2g");
    rulesguru!(6132);
    supported("Aegar, the Freezing Flame");
    supported("Bubble Matrix");
    // Bubble Matrix prevents only the damage to creatures. Without it, both creatures are
    // dealt excess damage by P0's spell, and both abilities trigger.
    for matrix in [true, false] {
        let mut t = game();
        if matrix {
            t.battlefield(P0, "Bubble Matrix");
        }
        let aegar = t.battlefield(P0, "Aegar, the Freezing Flame");
        let toralf = t.battlefield(P1, "Toralf, God of Fury // Toralf's Hammer");
        cast_new(&mut t, P0, "Fire Tempest", &[]);
        t.resolve();
        assert_eq!((t.life(P0), t.life(P1)), (14, 14));
        assert_eq!(t.on_battlefield(aegar), matrix);
        assert_eq!(t.on_battlefield(toralf), matrix);
        assert_eq!(t.stack_len(), if matrix { 0 } else { 2 });
        if matrix {
            assert_eq!((marked(&t, aegar), marked(&t, toralf)), (0, 0));
        }
    }
}

#[test]
fn skullcrack_stops_the_prevention_of_solitary_confinement() {
    cr!("615.12");
    rulesguru!(6332);
    supported("Solitary Confinement");
    for skullcrack in [true, false] {
        let mut t = game();
        t.battlefield(P1, "Solitary Confinement");
        let changeling = t.battlefield(P0, "War-Spike Changeling");
        attack_with(&mut t, &[(changeling, pl(P1))]);
        if skullcrack {
            // Solitary Confinement's controller has shroud; its caster targets themself.
            cast_new(&mut t, P0, "Skullcrack", &[pl(P0)]);
            t.resolve_all();
        }
        t.advance_to(P0, Step::EndOfCombat);
        let n = if skullcrack { 3 } else { 0 };
        assert_eq!((t.life(P0), t.life(P1)), (20 - n, 20 - n));
    }
}

#[test]
fn a_spitebellows_exiled_by_sanctifier_leaves_but_doesnt_die() {
    cr!("614.6", "700.4", "702.74a", "603.6c");
    rulesguru!(6450);
    supported("Sanctifier en-Vec");
    supported("Feign Death");
    for sanctifier in [true, false] {
        let mut t = game();
        if sanctifier {
            t.battlefield(P1, "Sanctifier en-Vec");
        }
        let wurm = t.battlefield(P1, "Craw Wurm");
        t.lands(P0, "Mountain", 3);
        let card = t.hand(P0, "Spitebellows");
        t.cast(P0, card)
            .method(CastMethod::Keyword(KeywordKind::Evoke))
            .go();
        t.resolve();
        let bellows = t.g.current(card);
        cast_new(&mut t, P0, "Feign Death", &[obj(bellows)]);
        t.answer_targets(P0, &[obj(wurm)]);
        t.resolve_all();
        assert_eq!(t.in_exile("Spitebellows"), sanctifier);
        assert_eq!(
            t.named_on_battlefield("Spitebellows").len(),
            usize::from(!sanctifier)
        );
        assert!(t.in_graveyard(P1, "Craw Wurm"), "the 6 damage was dealt");
    }
}

#[test]
fn entish_restoration_looks_for_power_four_after_the_sacrifice() {
    cr!("608.2c", "614.15");
    rulesguru!(6489);
    supported("Entish Restoration");
    supported("Rubblehulk");
    // Rubblehulk's power is the number of lands: 4 lands leave 3 after the sacrifice.
    for (lands, found) in [(4, 2), (5, 3)] {
        let mut t = game();
        t.battlefield(P0, "Rubblehulk");
        let mountains = t.lands(P0, "Mountain", lands);
        let library = stack_library(&mut t, P0, &["Forest", "Island", "Swamp"]);
        let es: Vec<Entity> = library.iter().take(found).map(|i| obj(*i)).collect();
        for _ in 0..3 {
            t.g.players[0].mana_pool.add_type(ManaType::G, 1);
        }
        let card = t.hand(P0, "Entish Restoration");
        t.cast(P0, card).go();
        t.answer_choose(P0, &[obj(mountains[1])]);
        t.answer_choose(P0, &es);
        let from = t.asked().len();
        t.resolve_all();
        let max = t.asked()[from..].iter().find_map(|(p, d)| match d {
            Decision::ChooseEntities {
                candidates, max, ..
            } if *p == P0 && candidates.contains(&obj(library[0])) => Some(*max),
            _ => None,
        });
        assert_eq!(max, Some(found as u32));
        assert!(!t.on_battlefield(mountains[1]));
        for card in &library[..found] {
            assert!(tapped(&t, t.g.current(*card)));
        }
        assert_eq!(t.g.permanents_controlled_by(P0).len(), lands + found);
    }
}

#[test]
fn a_dead_mauhur_adds_nothing_to_ugluks_two_counters() {
    cr!("614.4", "603.10a");
    rulesguru!(7204);
    supported("Uglúk of the White Hand");
    supported("Mauhúr, Uruk-hai Captain");
    let mut t = game();
    let ugluk = t.battlefield(P0, "Uglúk of the White Hand");
    let mauhur = t.battlefield(P0, "Mauhúr, Uruk-hai Captain");
    destroy(&mut t, mauhur);
    t.resolve_all();
    assert_eq!(plus1(&t, ugluk), 2);
    // While Mauhúr is there, another Orc that dies gives three.
    t.battlefield(P0, "Mauhúr, Uruk-hai Captain");
    let orc = t.battlefield(P0, "Orcish Artillery");
    destroy(&mut t, orc);
    t.resolve_all();
    assert_eq!(plus1(&t, ugluk), 5);
}
