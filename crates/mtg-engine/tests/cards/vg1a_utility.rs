//! verified-gap-1 (half A): activated abilities that draw cards, gain life, tap or untap
//! a target, one row per real card, over many costs (CR 602.2, 118.3), activation
//! restrictions (CR 602.5b) and target filters (CR 115.1). Each row checks the cost,
//! the result, and where cheap, which targets were offered.

use super::structure_activated_2::{act, target_choices};
use super::structure_seed_common::count_subtype;
use super::vg1a_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Activates `src`'s ability containing `text` (targets `targets`), resolves it, and
/// returns the number of cards P0 drew (from the library's size).
fn draws(t: &mut TestGame, src: ObjectId, text: &str, targets: &[Entity]) -> usize {
    let lib = t.library_size(P0);
    act(t, P0, src, text, targets).expect("activating");
    t.resolve_all();
    lib - t.library_size(P0)
}

/// Activates and resolves; returns P0's life gained.
fn gains(t: &mut TestGame, src: ObjectId, text: &str) -> i32 {
    let life = t.life(P0);
    act(t, P0, src, text, &[]).expect("activating");
    t.resolve_all();
    t.life(P0) - life
}

fn last_choice(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    target_choices(t, p).pop().expect("a target choice")
}

/// Activates `src`'s ability containing `text` targeting `target`, checks `not` wasn't
/// offered, resolves it, and checks the target is tapped.
fn taps(t: &mut TestGame, src: ObjectId, text: &str, target: ObjectId, not: &[ObjectId]) {
    assert!(!t.obj_now(target).tapped);
    act(t, P0, src, text, &[Entity::Object(target)]).expect("activating");
    let c = last_choice(t, P0);
    assert!(c.contains(&Entity::Object(target)));
    for n in not {
        assert!(
            !c.contains(&Entity::Object(*n)),
            "{} not offered",
            t.obj_now(*n).chars.name
        );
    }
    t.resolve_all();
    assert!(t.obj_now(target).tapped, "tapped");
}

/// Like `taps`, for untapping a tapped `target`.
fn untaps(t: &mut TestGame, src: ObjectId, text: &str, target: ObjectId, not: &[ObjectId]) {
    t.g.tap(target);
    act(t, P0, src, text, &[Entity::Object(target)]).expect("activating");
    let c = last_choice(t, P0);
    assert!(c.contains(&Entity::Object(target)));
    for n in not {
        assert!(
            !c.contains(&Entity::Object(*n)),
            "{} not offered",
            t.obj_now(*n).chars.name
        );
    }
    t.resolve_all();
    assert!(!t.obj_now(target).tapped, "untapped");
}

fn yard(t: &mut TestGame, p: PlayerId, n: usize) {
    for _ in 0..n {
        t.graveyard(p, "Doom Blade");
    }
}

fn saprolings(t: &mut TestGame) {
    t.lands(P0, "Forest", 2);
    let m = t.hand(P0, "Saproling Migration");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(false));
    t.cast(P0, m).go();
    t.resolve_all();
    assert_eq!(count_subtype(t, P0, "Saproling"), 2);
}

#[test]
fn vg1a_draw_abilities() {
    cr!("602.2", "118.3", "121.1", "602.1b", "602.5d");
    let rows: &[Row] = &[
        ("Masked Meower", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Masked Meower");
            t.hand(P0, "Forest");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(t.in_graveyard(P0, "Forest") && t.in_graveyard(P0, "Masked Meower"));
        }),
        ("Stirge", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stirge");
            pay(&mut t, P0, "1B");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert_eq!(t.life(P0), 19);
            assert!(t.in_graveyard(P0, "Stirge"));
        }),
        ("Sai, Master Thopterist", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sai, Master Thopterist");
            pay(&mut t, P0, "1U");
            let a = t.battlefield(P0, "Ornithopter");
            assert!(act(&mut t, P0, s, "draw", &[]).is_err(), "one artifact");
            t.clear_answers();
            let b = t.battlefield(P0, "Memnite");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
        }),
        ("Infernal Tribute", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Infernal Tribute");
            pay(&mut t, P0, "2");
            let f = t.battlefield(P0, "Forest");
            t.answer_choose(P0, &[Entity::Object(f)]);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(!t.on_battlefield(f));
        }),
        ("Slagdrill Scrapper", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Slagdrill Scrapper");
            pay(&mut t, P0, "2");
            let f = t.battlefield(P0, "Forest");
            t.answer_choose(P0, &[Entity::Object(f)]);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(!t.on_battlefield(f) && t.on_battlefield(s));
        }),
        ("Kingpin's Enforcers", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kingpin's Enforcers");
            pay(&mut t, P0, "2B");
            let o = t.battlefield(P0, "Mind Stone");
            t.answer_choose(P0, &[Entity::Object(o)]);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(!t.on_battlefield(o));
        }),
        ("Thraxodemon", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thraxodemon");
            pay(&mut t, P0, "3");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(!t.on_battlefield(b) && t.on_battlefield(s));
        }),
        ("Cobbled Lancer", || {
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Cobbled Lancer");
            pay(&mut t, P0, "3U");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(t.in_exile("Cobbled Lancer"));
        }),
        ("Soramaro, First to Dream", || {
            let mut t = TestGame::new(2);
            t.hand(P0, "Grizzly Bears");
            let s = t.battlefield(P0, "Soramaro, First to Dream");
            pay(&mut t, P0, "4");
            let f = t.battlefield(P0, "Forest");
            t.answer_choose(P0, &[Entity::Object(f)]);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(t.in_hand(P0, "Forest"), "returned to hand");
            assert_eq!(t.pt(s), (3, 3), "three cards in hand");
        }),
        ("Sprouting Goblin", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sprouting Goblin");
            pay(&mut t, P0, "R");
            let f = t.battlefield(P0, "Forest");
            t.answer_choose(P0, &[Entity::Object(f)]);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(!t.on_battlefield(f));
        }),
        ("Selhoff Entomber", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Selhoff Entomber");
            t.hand(P0, "Forest");
            assert!(act(&mut t, P0, s, "draw", &[]).is_err(), "no creature card");
            t.clear_answers();
            t.hand(P0, "Grizzly Bears");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }),
        ("Brigone, Soldier of Meletis", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Brigone, Soldier of Meletis");
            add_counters(&mut t, s, "+1/+1", 1);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert_eq!(t.counters(s, "+1/+1"), 0);
        }),
        ("Axiom Engraver", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Axiom Engraver");
            add_counters(&mut t, s, "oil", 1);
            t.hand(P0, "Forest");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert_eq!(t.counters(s, "oil"), 0);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Sage of Lat-Nam", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sage of Lat-Nam");
            let o = t.battlefield(P0, "Mind Stone");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(!t.on_battlefield(o));
        }),
        ("Thunderhead Gunner", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thunderhead Gunner");
            t.hand(P0, "Forest");
            t.hand(P0, "Island");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(
                act(&mut t, P0, s, "draw", &[]).is_err(),
                "only once each turn"
            );
        }),
        ("Moonlit Lamenter", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Moonlit Lamenter");
            add_counters(&mut t, s, "-1/-1", 1);
            pay(&mut t, P0, "1W");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(
                act(&mut t, P0, s, "draw", &[]).is_err(),
                "only as a sorcery"
            );
            t.clear_answers();
            t.set_step(P0, Step::PrecombatMain);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert_eq!(t.pt(s), (2, 5), "the -1/-1 counter was removed");
        }),
        ("Talas Researcher", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Talas Researcher");
            t.set_step(P1, Step::PrecombatMain);
            assert!(act(&mut t, P0, s, "draw", &[]).is_err(), "not your turn");
            t.clear_answers();
            t.set_step(P0, Step::PrecombatMain);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
        }),
        ("Merfolk Windrobber", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Merfolk Windrobber");
            yard(&mut t, P1, 7);
            yard(&mut t, P0, 8);
            assert!(
                act(&mut t, P0, s, "draw", &[]).is_err(),
                "the opponent has seven"
            );
            t.clear_answers();
            yard(&mut t, P1, 1);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
        }),
        ("Baxter Building", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Baxter Building");
            pay(&mut t, P0, "4");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Craw Wurm");
            assert!(
                act(&mut t, P0, s, "draw", &[]).is_err(),
                "no toughness 4 creature"
            );
            t.clear_answers();
            t.battlefield(P0, "Craw Wurm");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
        }),
        ("Endless Atlas", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Endless Atlas");
            pay(&mut t, P0, "2");
            t.battlefield(P0, "Forest");
            assert!(
                act(&mut t, P0, s, "draw", &[]).is_err(),
                "two Wastes, one Forest"
            );
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
        }),
        ("Ragamuffyn", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ragamuffyn");
            let f = t.battlefield(P0, "Forest");
            let h = t.hand(P0, "Island");
            assert!(act(&mut t, P0, s, "draw", &[]).is_err(), "hellbent");
            t.clear_answers();
            t.g.players[0].hand.retain(|c| *c != h);
            t.g.objects[h.0 as usize].zone = mtg_engine::object::Zone::Exile;
            t.g.exile.push(h);
            t.answer_choose(P0, &[Entity::Object(f)]);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(!t.on_battlefield(f));
        }),
        ("Tablet of Compleation", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tablet of Compleation");
            pay(&mut t, P0, "1");
            add_counters(&mut t, s, "oil", 4);
            assert!(
                act(&mut t, P0, s, "draw", &[]).is_err(),
                "four oil counters"
            );
            t.clear_answers();
            add_counters(&mut t, s, "oil", 1);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
        }),
        ("Fathom Feeder", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fathom Feeder");
            pay(&mut t, P0, "3UB");
            let lib1 = t.library_size(P1);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert_eq!(
                t.library_size(P1),
                lib1 - 1,
                "each opponent exiles the top card"
            );
        }),
        ("Technodrome", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Technodrome");
            let o = t.battlefield(P0, "Mind Stone");
            t.answer_choose(P0, &[Entity::Object(o)]);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
            assert!(!t.on_battlefield(o) && t.on_battlefield(s));
            assert_eq!(t.counters(s, "+1/+1"), 1);
        }),
        ("Waterbending Scroll", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Waterbending Scroll");
            // The Islands also pay for it: with two it costs {4}, with three {3}.
            t.lands(P0, "Island", 2);
            assert!(
                act(&mut t, P0, s, "draw", &[]).is_err(),
                "costs {{4}} with two Islands"
            );
            t.clear_answers();
            t.lands(P0, "Island", 1);
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
        }),
        ("Tamiyo's Logbook", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tamiyo's Logbook");
            pay(&mut t, P0, "1U");
            for c in ["Ornithopter", "Memnite", "Phyrexian Walker"] {
                t.battlefield(P0, c);
            }
            t.battlefield(P1, "Ornithopter");
            assert!(
                act(&mut t, P0, s, "draw", &[]).is_err(),
                "costs {{2}}{{U}} with three"
            );
            t.clear_answers();
            t.battlefield(P0, "Ornithopter");
            assert_eq!(draws(&mut t, s, "draw", &[]), 1);
        }),
        ("Sinister Monolith", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sinister Monolith");
            assert_eq!(draws(&mut t, s, "draw two", &[]), 2);
            assert_eq!(t.life(P0), 18);
            assert!(t.in_graveyard(P0, "Sinister Monolith"));
        }),
        ("Ior Ruin Expedition", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ior Ruin Expedition");
            add_counters(&mut t, s, "quest", 2);
            assert!(
                act(&mut t, P0, s, "draw two", &[]).is_err(),
                "two quest counters"
            );
            t.clear_answers();
            add_counters(&mut t, s, "quest", 1);
            assert_eq!(draws(&mut t, s, "draw two", &[]), 2);
            assert!(t.in_graveyard(P0, "Ior Ruin Expedition"));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg1a_life_gain_abilities() {
    cr!("602.2", "118.3", "119.3", "602.1b");
    let rows: &[Row] = &[
        ("Ajani Resolute", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ajani Resolute");
            assert_eq!(gains(&mut t, s, "0:"), 1);
            assert_eq!(
                t.counters(s, "loyalty"),
                3,
                "and its trigger added a loyalty counter"
            );
        }),
        ("High Market", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "High Market");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(gains(&mut t, s, "gain 1"), 1);
            assert!(!t.on_battlefield(b));
        }),
        ("Soul Shepherd", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soul Shepherd");
            pay(&mut t, P0, "W");
            t.graveyard(P0, "Grizzly Bears");
            assert_eq!(gains(&mut t, s, "gain 1"), 1);
            assert!(t.in_exile("Grizzly Bears"));
        }),
        ("Shu Farmer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shu Farmer");
            t.set_step(P0, Step::DeclareAttackers);
            assert!(act(&mut t, P0, s, "gain", &[]).is_err(), "after attackers");
            t.clear_answers();
            t.set_step(P0, Step::PrecombatMain);
            assert_eq!(gains(&mut t, s, "gain"), 1);
        }),
        ("Sapseep Forest", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sapseep Forest");
            pay(&mut t, P0, "G");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, s, "gain", &[]).is_err(),
                "one green permanent (the opponent's doesn't count)"
            );
            t.clear_answers();
            t.battlefield(P0, "Elvish Mystic");
            assert_eq!(gains(&mut t, s, "gain"), 1);
        }),
        ("Luxa River Shrine", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Luxa River Shrine");
            pay(&mut t, P0, "1");
            assert_eq!(gains(&mut t, s, "brick counter on"), 1);
            assert_eq!(t.counters(s, "brick"), 1);
        }),
        ("Spike Feeder", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spike Feeder");
            add_counters(&mut t, s, "+1/+1", 2);
            assert_eq!(gains(&mut t, s, "gain 2"), 2);
            assert_eq!(t.counters(s, "+1/+1"), 1);
        }),
        ("Elvish Farmer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elvish Farmer");
            saprolings(&mut t);
            assert_eq!(gains(&mut t, s, "gain 2"), 2);
            assert_eq!(count_subtype(&t, P0, "Saproling"), 1);
        }),
        ("Uurg, Spawn of Turg", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Uurg, Spawn of Turg");
            pay(&mut t, P0, "BG");
            let f = t.battlefield(P0, "Forest");
            t.answer_choose(P0, &[Entity::Object(f)]);
            assert_eq!(gains(&mut t, s, "gain 2"), 2);
            assert!(!t.on_battlefield(f));
        }),
        ("Volrath's Gardens", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Volrath's Gardens");
            pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(gains(&mut t, s, "gain 2"), 2);
            assert!(t.obj_now(b).tapped);
        }),
        ("Stone Docent", || {
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Stone Docent");
            pay(&mut t, P0, "W");
            assert_eq!(gains(&mut t, s, "gain 2"), 2);
            assert!(t.in_exile("Stone Docent"));
            assert_eq!(super::structure_seed_common::surveils(&t), vec![1]);
        }),
        ("Dark Heart of the Wood", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dark Heart of the Wood");
            let f = t.battlefield(P0, "Forest");
            assert_eq!(gains(&mut t, s, "gain 3"), 3);
            assert!(!t.on_battlefield(f));
        }),
        ("Skullmead Cauldron", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skullmead Cauldron");
            t.hand(P0, "Forest");
            assert_eq!(gains(&mut t, s, "gain 3"), 3);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Peace of Mind", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Peace of Mind");
            pay(&mut t, P0, "W");
            t.hand(P0, "Forest");
            assert_eq!(gains(&mut t, s, "gain 3"), 3);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Ghost-Lit Redeemer", || {
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Ghost-Lit Redeemer");
            pay(&mut t, P0, "1W");
            assert_eq!(gains(&mut t, s, "gain 4"), 4);
            assert!(t.in_graveyard(P0, "Ghost-Lit Redeemer"));
        }),
        ("Elixir of Vitality", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elixir of Vitality");
            assert_eq!(gains(&mut t, s, "gain 4"), 4);
            assert!(t.in_graveyard(P0, "Elixir of Vitality"));
        }),
        ("Augur il-Vec", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Augur il-Vec");
            assert!(
                act(&mut t, P0, s, "gain 4", &[]).is_err(),
                "only during your upkeep"
            );
            t.clear_answers();
            t.set_step(P0, Step::Upkeep);
            assert_eq!(gains(&mut t, s, "gain 4"), 4);
        }),
        ("Nomad Stadium", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nomad Stadium");
            pay(&mut t, P0, "W");
            yard(&mut t, P0, 7);
            assert_eq!(gains(&mut t, s, "gain 4"), 4);
            assert!(t.in_graveyard(P0, "Nomad Stadium"));
        }),
        ("Bramble Wurm", || {
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Bramble Wurm");
            pay(&mut t, P0, "2G");
            assert_eq!(gains(&mut t, s, "gain 5"), 5);
            assert!(t.in_exile("Bramble Wurm"));
        }),
        ("Sunspring Expedition", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sunspring Expedition");
            add_counters(&mut t, s, "quest", 3);
            assert_eq!(gains(&mut t, s, "gain 8"), 8);
            assert!(t.in_graveyard(P0, "Sunspring Expedition"));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg1a_tap_and_untap_abilities() {
    cr!("602.2", "118.3", "115.1", "701.26a", "701.26b");
    let rows: &[Row] = &[
        ("Kitsune Diviner", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kitsune Diviner");
            let k = t.battlefield(P1, "Kami of Ancient Law");
            let b = t.battlefield(P1, "Grizzly Bears");
            taps(&mut t, s, "tap target", k, &[b]);
        }),
        ("Glare of Subdual", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Glare of Subdual");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Mind Stone");
            let l = t.battlefield(P1, "Forest");
            taps(&mut t, s, "tap target", o, &[l]);
            assert!(t.obj_now(mine).tapped, "tapped a creature you control");
        }),
        ("Icebind Pillar", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Icebind Pillar");
            t.battlefield(P0, "Snow-Covered Island");
            let w = t.battlefield(P1, "Craw Wurm");
            let l = t.battlefield(P1, "Forest");
            taps(&mut t, s, "tap target", w, &[l]);
        }),
        ("Tamiyo's Immobilizer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tamiyo's Immobilizer");
            add_counters(&mut t, s, "oil", 1);
            let w = t.battlefield(P1, "Craw Wurm");
            taps(&mut t, s, "tap target", w, &[]);
            assert_eq!(t.counters(s, "oil"), 0);
        }),
        ("Touchstone", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Touchstone");
            let mine = t.battlefield(P0, "Mind Stone");
            let o = t.battlefield(P1, "Mind Stone");
            taps(&mut t, s, "tap target", o, &[mine]);
        }),
        ("Vedalken Certarch", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vedalken Certarch");
            let l = t.battlefield(P1, "Forest");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Memnite");
            assert!(
                act(&mut t, P0, s, "tap target", &[Entity::Object(l)]).is_err(),
                "two"
            );
            t.clear_answers();
            t.battlefield(P0, "Mind Stone");
            taps(&mut t, s, "tap target", l, &[]);
        }),
        ("Wanderbrine Trapper", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wanderbrine Trapper");
            pay(&mut t, P0, "1");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            taps(&mut t, s, "tap target", w, &[mine, s]);
            assert!(t.obj_now(mine).tapped && t.obj_now(s).tapped);
        }),
        ("Vectis Dominator", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vectis Dominator");
            let w = t.battlefield(P1, "Craw Wurm");
            t.answer_yes(P1, false);
            taps(&mut t, s, "tap target", w, &[]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vectis Dominator");
            let w = t.battlefield(P1, "Craw Wurm");
            t.answer_yes(P1, true);
            act(&mut t, P0, s, "tap target", &[Entity::Object(w)]).unwrap();
            t.resolve_all();
            assert!(
                !t.obj_now(w).tapped && t.life(P1) == 18,
                "paid 2 life instead"
            );
        }),
        ("Storm Elemental", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Storm Elemental");
            pay(&mut t, P0, "U");
            let a = t.battlefield(P1, "Serra Angel");
            let w = t.battlefield(P1, "Craw Wurm");
            let lib = t.library_size(P0);
            taps(&mut t, s, "tap target", a, &[w]);
            assert_eq!(t.library_size(P0), lib - 1);
        }),
        ("Law-Rune Enforcer", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Law-Rune Enforcer");
            pay(&mut t, P0, "1");
            let b = t.battlefield(P1, "Grizzly Bears");
            let e = t.battlefield(P1, "Elvish Mystic");
            taps(&mut t, s, "tap target", b, &[e]);
        }),
        ("Kor Line-Slinger", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kor Line-Slinger");
            let h = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            taps(&mut t, s, "tap target", h, &[w]);
        }),
        ("Syndicate Guildmage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Syndicate Guildmage");
            pay(&mut t, P0, "1W");
            let h = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            taps(&mut t, s, "tap target", w, &[h]);
        }),
        ("Errant Doomsayers", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Errant Doomsayers");
            let b = t.battlefield(P1, "Grizzly Bears");
            let h = t.battlefield(P1, "Hill Giant");
            taps(&mut t, s, "tap target", b, &[h]);
        }),
        ("Dromoka Dunecaster", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dromoka Dunecaster");
            pay(&mut t, P0, "1W");
            let w = t.battlefield(P1, "Craw Wurm");
            let a = t.battlefield(P1, "Serra Angel");
            taps(&mut t, s, "tap target", w, &[a]);
        }),
        ("Stern Constable", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stern Constable");
            t.hand(P0, "Forest");
            let w = t.battlefield(P1, "Craw Wurm");
            taps(&mut t, s, "tap target", w, &[]);
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        ("Solstice Zealot", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Solstice Zealot");
            t.g.players[0].counters.insert("energy".into(), 1);
            let w = t.battlefield(P1, "Craw Wurm");
            taps(&mut t, s, "tap target", w, &[]);
            assert_eq!(
                t.g.player(P0).counters.get("energy").copied().unwrap_or(0),
                0
            );
        }),
        ("Blinding Souleater", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Blinding Souleater");
            let w = t.battlefield(P1, "Craw Wurm");
            taps(&mut t, s, "tap target", w, &[]);
            assert_eq!(t.life(P0), 18, "{{W/P}} paid with 2 life");
        }),
        ("Homarid Shaman", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Homarid Shaman");
            pay(&mut t, P0, "U");
            let w = t.battlefield(P1, "Craw Wurm");
            let h = t.battlefield(P1, "Hill Giant");
            taps(&mut t, s, "tap target", w, &[h]);
        }),
        ("Blinkmoth Well", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Blinkmoth Well");
            pay(&mut t, P0, "2");
            let o = t.battlefield(P1, "Mind Stone");
            let c = t.battlefield(P1, "Ornithopter");
            taps(&mut t, s, "tap target", o, &[c]);
        }),
        ("Coeurl", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Coeurl");
            pay(&mut t, P0, "1W");
            let w = t.battlefield(P1, "Craw Wurm");
            let e = t.battlefield(P1, "Leafcrown Dryad");
            taps(&mut t, s, "tap target", w, &[e]);
        }),
        ("Ring of the Lucii", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ring of the Lucii");
            pay(&mut t, P0, "2");
            let o = t.battlefield(P1, "Mind Stone");
            let l = t.battlefield(P1, "Forest");
            taps(&mut t, s, "tap target", o, &[l]);
            assert_eq!(t.life(P0), 19);
        }),
        ("Scepter of Dominance", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scepter of Dominance");
            pay(&mut t, P0, "W");
            let l = t.battlefield(P1, "Forest");
            taps(&mut t, s, "tap target", l, &[]);
        }),
        ("Jolting Merfolk", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Jolting Merfolk");
            add_counters(&mut t, s, "fade", 2);
            let w = t.battlefield(P1, "Craw Wurm");
            taps(&mut t, s, "tap target", w, &[]);
            assert_eq!(t.counters(s, "fade"), 1);
        }),
        ("Silkbind Faerie", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Silkbind Faerie");
            t.g.tap(s);
            pay(&mut t, P0, "1W");
            let w = t.battlefield(P1, "Craw Wurm");
            taps(&mut t, s, "tap target", w, &[]);
            assert!(!t.obj_now(s).tapped, "untapped as the cost");
        }),
        ("Wirewood Lodge", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wirewood Lodge");
            pay(&mut t, P0, "G");
            let e = t.battlefield(P0, "Elvish Mystic");
            let b = t.battlefield(P0, "Grizzly Bears");
            untaps(&mut t, s, "untap target", e, &[b]);
        }),
        ("Voltaic Construct", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Voltaic Construct");
            pay(&mut t, P0, "2");
            let o = t.battlefield(P0, "Ornithopter");
            let m = t.battlefield(P0, "Mind Stone");
            untaps(&mut t, s, "untap target", o, &[m]);
        }),
        ("Filigree Sages", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Filigree Sages");
            pay(&mut t, P0, "2U");
            let m = t.battlefield(P0, "Mind Stone");
            let b = t.battlefield(P0, "Grizzly Bears");
            untaps(&mut t, s, "untap target", m, &[b]);
        }),
        ("Earthcraft", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Earthcraft");
            let b = t.battlefield(P0, "Grizzly Bears");
            let f = t.battlefield(P0, "Forest");
            let g = t.battlefield(P0, "Watery Grave");
            t.g.tap(g);
            untaps(&mut t, s, "untap target", f, &[g]);
            assert!(t.obj_now(b).tapped);
        }),
        ("Vigean Graftmage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vigean Graftmage");
            add_counters(&mut t, s, "+1/+1", 2);
            pay(&mut t, P0, "1U");
            let b = t.battlefield(P0, "Grizzly Bears");
            add_counters(&mut t, b, "+1/+1", 1);
            let h = t.battlefield(P0, "Hill Giant");
            t.g.tap(h);
            untaps(&mut t, s, "untap target", b, &[h]);
        }),
        ("Patriar's Seal", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Patriar's Seal");
            pay(&mut t, P0, "1");
            let i = t.battlefield(P0, "Isamaru, Hound of Konda");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(b);
            untaps(&mut t, s, "untap target", i, &[b]);
        }),
        ("Kiora, Behemoth Beckoner", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kiora, Behemoth Beckoner");
            let f = t.battlefield(P0, "Forest");
            untaps(&mut t, s, "-1:", f, &[]);
            assert_eq!(t.counters(s, "loyalty"), 6);
        }),
        ("Rustvine Cultivator", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rustvine Cultivator");
            add_counters(&mut t, s, "oil", 1);
            let f = t.battlefield(P0, "Forest");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(b);
            untaps(&mut t, s, "untap target", f, &[b]);
            assert_eq!(t.counters(s, "oil"), 0);
        }),
    ];
    run_rows(rows);
}
