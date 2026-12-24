//! Review of the engine fixes of Dec 23 (`engine_fixes_dec23_3.rs`), further boards: cards
//! put in a library position as others shuffle themselves in, cards that weren't put into
//! the graveyard "this way", Comet's extra activations, trample over planeswalkers as a
//! variant of trample, and basic lands outside a limited game.

use crate::r_p007_common::{loyalty, pw};
use crate::r_s01_common::{stack_library, supported};
use crate::r_s04_common::add_mana;
use crate::r_s25_common::{change_copy_targets, lands_for_cost};
use mtg_engine::decision::Answer;
use mtg_engine::game::GameConfig;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn ob(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn seeded(seed: u64) -> TestGame {
    TestGame::with_config(
        2,
        GameConfig {
            seed,
            ..Default::default()
        },
    )
}

/// `p` casts `name` with lands for its cost and lets it and what it causes resolve.
fn cast_resolve(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) {
    supported(name);
    lands_for_cost(t, p, name);
    let c = t.hand(p, name);
    t.g.turn.priority = Some(p);
    t.cast(p, c).targets(targets).go();
    t.resolve_all();
}

/// The names of the top `n` cards of `p`'s library, the top one first.
fn top_names(t: &TestGame, p: PlayerId, n: usize) -> Vec<String> {
    let lib = &t.g.player(p).library;
    lib.iter()
        .rev()
        .take(n)
        .map(|o| t.obj(*o).chars.name.to_string())
        .collect()
}

/// `p` controls `name` with the creature type `ty` chosen.
fn with_type_chosen(t: &mut TestGame, p: PlayerId, name: &str, ty: &str) {
    let types = &mtg_engine::types::subtype_lists().creature;
    let i = types.iter().position(|x| x == ty).expect("a creature type");
    t.answer(p, DecisionKind::Option, Answer::Index(i));
    t.enter(p, name);
}

// --- 2. Cards put in the library as another shuffles itself in ------------------------------

#[test]
fn two_surveiled_cards_shuffle_themselves_in_under_the_cards_kept_on_top() {
    cr!("701.24g", "701.25a", "614.1a");
    for seed in 0..3 {
        let mut t = seeded(seed);
        t.battlefield(P0, "Enhanced Surveillance");
        // The top card is revealed: a new object once the library is shuffled (701.20d).
        t.battlefield(P0, "Courser of Kruphix");
        let whisperer = t.battlefield(P0, "Doom Whisperer");
        let c = stack_library(
            &mut t,
            P0,
            &["Island", "Nexus of Fate", "Progenitus", "Forest"],
        );
        t.answer_yes(P0, true);
        t.answer(
            P0,
            DecisionKind::Surveil,
            Answer::Split(vec![c[3], c[0]], vec![c[1], c[2]]),
        );
        t.activate(P0, whisperer, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(top_names(&t, P0, 2), ["Forest", "Island"], "seed {seed}");
        assert_eq!(t.graveyard_size(P0), 0);
        assert_eq!(t.library_size(P0), 34);
    }
}

#[test]
fn starving_revenant_draws_the_card_it_kept() {
    cr!("701.24g", "701.25a");
    supported("Starving Revenant");
    for seed in 0..3 {
        let mut t = seeded(seed);
        t.battlefield(P0, "Courser of Kruphix");
        let c = stack_library(&mut t, P0, &["Island", "Nexus of Fate"]);
        t.answer(
            P0,
            DecisionKind::Surveil,
            Answer::Split(vec![c[0]], vec![c[1]]),
        );
        t.enter(P0, "Starving Revenant");
        t.resolve_all();
        assert!(t.in_hand(P0, "Island"), "seed {seed}: {}", t.dump_log());
        assert_eq!((t.hand_size(P0), t.life(P0)), (1, 17));
    }
}

#[test]
fn the_rest_of_the_revealed_cards_go_to_the_bottom_as_a_doctor_shuffles_itself_in() {
    cr!("701.24g", "614.1a");
    interp!("rest-put-in-the-library-at-the-same-time");
    supported("The Fourteenth Doctor");
    supported("Arcane Adaptation");
    for seed in 0..4 {
        // "Put all Doctor cards revealed this way into your graveyard and the rest on the
        // bottom of your library in a random order." Progenitus is a Doctor card.
        let mut t = seeded(seed);
        with_type_chosen(&mut t, P0, "Arcane Adaptation", "Doctor");
        let mut top = vec!["Progenitus"];
        top.extend(["Forest"; 13]);
        stack_library(&mut t, P0, &top);
        cast_resolve(&mut t, P0, "The Fourteenth Doctor", &[]);
        assert!(!t.in_graveyard(P0, "Progenitus"), "{}", t.dump_log());
        let bottom = t.g.player(P0).library[..13].iter();
        let forests = bottom.filter(|o| t.obj(**o).chars.name == "Forest").count();
        assert_eq!(forests, 13, "seed {seed}: {}", t.dump_log());
    }
}

#[test]
fn cruel_fate_puts_the_rest_on_top_as_a_card_shuffles_itself_in() {
    cr!("701.24g", "614.1a");
    interp!("rest-put-in-the-library-at-the-same-time");
    supported("Courser of Kruphix");
    for seed in 0..3 {
        for revealed in [false, true] {
            let mut t = seeded(seed);
            if revealed {
                // P1 plays with the top card of their library revealed.
                t.battlefield(P1, "Courser of Kruphix");
            }
            let c = stack_library(
                &mut t,
                P1,
                &["Island", "Swamp", "Nexus of Fate", "Mountain", "Forest"],
            );
            t.answer_choose(P0, &[ob(c[2])]);
            cast_resolve(&mut t, P0, "Cruel Fate", &[Entity::Player(P1)]);
            assert_eq!(t.graveyard_size(P1), 0, "{}", t.dump_log());
            let mut top = top_names(&t, P1, 4);
            top.sort();
            assert_eq!(
                top,
                ["Forest", "Island", "Mountain", "Swamp"],
                "seed {seed}, revealed {revealed}: {}",
                t.dump_log()
            );
        }
    }
}

#[test]
fn scion_of_halaster_draws_the_card_put_back_as_the_other_shuffles_itself_in() {
    cr!("701.24g", "614.1a");
    supported("Scion of Halaster");
    for seed in 0..3 {
        for revealed in [false, true] {
            let mut t = seeded(seed);
            t.battlefield(P0, "Scion of Halaster");
            if revealed {
                t.battlefield(P0, "Courser of Kruphix");
            }
            let commander = t.battlefield(P0, "Grizzly Bears");
            t.g.objects[commander.0 as usize].is_commander = true;
            t.g.dirty = true;
            let c = stack_library(&mut t, P0, &["Island", "Nexus of Fate"]);
            t.answer_choose(P0, &[ob(c[1])]);
            t.g.draw_cards(P0, 1);
            t.settle();
            assert_eq!(t.graveyard_size(P0), 0);
            assert!(
                t.in_hand(P0, "Island"),
                "seed {seed}, revealed {revealed}: {}",
                t.dump_log()
            );
        }
    }
}

#[test]
fn dimir_charm_puts_one_back_as_the_others_shuffle_themselves_in() {
    cr!("701.24g", "614.1a");
    supported("Dimir Charm");
    for seed in 0..3 {
        let mut t = seeded(seed);
        let c = stack_library(&mut t, P1, &["Nexus of Fate", "Island", "Progenitus"]);
        lands_for_cost(&mut t, P0, "Dimir Charm");
        let charm = t.hand(P0, "Dimir Charm");
        t.answer_choose(P0, &[ob(c[1])]);
        t.cast(P0, charm)
            .modes(&[2])
            .targets(&[Entity::Player(P1)])
            .go();
        t.resolve_all();
        assert_eq!(top_names(&t, P1, 1), ["Island"], "{}", t.dump_log());
        assert_eq!((t.graveyard_size(P1), t.library_size(P1)), (0, 33));
    }
}

#[test]
fn moment_of_truth_puts_one_on_the_bottom_as_another_shuffles_itself_in() {
    cr!("701.24g", "614.1a");
    supported("Moment of Truth");
    for seed in 0..3 {
        let mut t = seeded(seed);
        let c = stack_library(&mut t, P0, &["Island", "Nexus of Fate", "Swamp"]);
        t.answer_choose(P0, &[ob(c[0])]);
        t.answer_choose(P0, &[ob(c[1])]);
        cast_resolve(&mut t, P0, "Moment of Truth", &[]);
        assert!(t.in_hand(P0, "Island"));
        assert!(!t.in_graveyard(P0, "Nexus of Fate"), "{}", t.dump_log());
        let bottom = t.g.player(P0).library[0];
        assert_eq!(t.obj(bottom).chars.name, "Swamp", "{}", t.dump_log());
    }
}

#[test]
fn revealed_cards_go_to_the_graveyard_as_others_of_them_shuffle_themselves_in() {
    cr!("701.20d", "701.24f", "614.1a");
    // Hermit Druid: "Put that card into your hand and all other cards revealed this way
    // into your graveyard."
    supported("Hermit Druid");
    supported("Cosi's Trickster");
    let mut t = TestGame::new(2);
    let trickster = t.battlefield(P1, "Cosi's Trickster");
    let druid = t.battlefield(P0, "Hermit Druid");
    let library = [
        "Nexus of Fate",
        "Grizzly Bears",
        "Progenitus",
        "Lightning Bolt",
        "Forest",
    ];
    stack_library(&mut t, P0, &library);
    add_mana(&mut t, P0, ManaType::G, 1);
    t.answer_yes(P1, true);
    t.answer_yes(P1, true);
    t.activate(P0, druid, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_hand(P0, "Forest"));
    assert!(t.in_graveyard(P0, "Grizzly Bears"), "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Lightning Bolt"), "{}", t.dump_log());
    assert_eq!((t.graveyard_size(P0), t.library_size(P0)), (2, 32));
    // Nexus of Fate and Progenitus are each shuffled in: two shuffles.
    assert_eq!(t.counters(trickster, "+1/+1"), 2, "{}", t.dump_log());
}

#[test]
fn the_rest_go_to_the_hand_as_a_chosen_card_shuffles_itself_in() {
    cr!("701.20d", "701.24b", "614.1a");
    interp!("rest-put-in-the-library-at-the-same-time");
    // "Put the chosen cards into your graveyard and the rest into your hand."
    supported("Gifts Ungiven");
    let mut t = TestGame::new(2);
    let library = [
        "Nexus of Fate",
        "Grizzly Bears",
        "Lightning Bolt",
        "Hill Giant",
    ];
    let c = stack_library(&mut t, P0, &library);
    t.answer_choose(P0, &[ob(c[0]), ob(c[1]), ob(c[2]), ob(c[3])]);
    t.answer_choose(P1, &[ob(c[0]), ob(c[1])]);
    cast_resolve(&mut t, P0, "Gifts Ungiven", &[Entity::Player(P1)]);
    assert!(t.in_graveyard(P0, "Grizzly Bears"), "{}", t.dump_log());
    assert!(t.in_hand(P0, "Lightning Bolt"), "{}", t.dump_log());
    assert!(t.in_hand(P0, "Hill Giant"));
    assert_eq!((t.hand_size(P0), t.library_size(P0)), (2, 31));
    // "Put that card into your graveyard and the rest into your hand."
    supported("Murmurs from Beyond");
    let mut t = TestGame::new(2);
    let c = stack_library(&mut t, P0, &["Island", "Progenitus", "Swamp"]);
    t.answer_choose(P1, &[ob(c[1])]);
    cast_resolve(&mut t, P0, "Murmurs from Beyond", &[]);
    assert!(t.in_hand(P0, "Island") && t.in_hand(P0, "Swamp"));
    assert_eq!((t.hand_size(P0), t.library_size(P0)), (2, 31));
}

#[test]
fn instructions_in_separate_sentences_are_followed_in_order() {
    cr!("608.2c", "614.1a", "701.20d");
    interp!("rest-put-in-the-library-at-the-same-time");
    // Telemin Performance: "... puts all noncreature cards revealed this way into their
    // graveyard, then you put the creature card onto the battlefield": Nexus of Fate is
    // shuffled in first, so the revealed creature card is lost track of.
    supported("Telemin Performance");
    let mut t = TestGame::new(2);
    let top = ["Swamp", "Nexus of Fate", "Island", "Hill Giant"];
    stack_library(&mut t, P1, &top);
    cast_resolve(&mut t, P0, "Telemin Performance", &[Entity::Player(P1)]);
    assert_eq!(t.graveyard_size(P1), 2, "{}", t.dump_log());
    assert_eq!(t.library_size(P1), 32);
    assert!(t.named_on_battlefield("Hill Giant").is_empty());
    // Sage of Days: "You may put one of those cards back on top of your library. Put the
    // rest into your graveyard." The card put back is shuffled as Nexus of Fate is
    // shuffled into the library afterward. Bamboozle: "... put them into that player's
    // graveyard. Put the rest on top of their library in any order." The rest were
    // revealed: as Nexus is shuffled in, they're lost track of.
    supported("Sage of Days");
    let (mut kept, mut rest) = (0, 0);
    for seed in 0..12 {
        let mut t = seeded(seed);
        let c = stack_library(&mut t, P0, &["Island", "Nexus of Fate", "Swamp"]);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[ob(c[0])]);
        t.enter(P0, "Sage of Days");
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Swamp"), "{}", t.dump_log());
        assert_eq!(t.graveyard_size(P0), 1);
        kept += usize::from(top_names(&t, P0, 1) == ["Island"]);

        let mut t = seeded(seed);
        let c = stack_library(
            &mut t,
            P1,
            &["Island", "Nexus of Fate", "Swamp", "Mountain"],
        );
        t.answer_choose(P0, &[ob(c[1]), ob(c[2])]);
        cast_resolve(&mut t, P0, "Bamboozle", &[Entity::Player(P1)]);
        assert!(t.in_graveyard(P1, "Swamp"), "{}", t.dump_log());
        let mut top = top_names(&t, P1, 2);
        top.sort();
        rest += usize::from(top == ["Island", "Mountain"]);
    }
    assert!(kept < 6 && rest < 6, "on top {kept} and {rest} of 12 times");
}

#[test]
fn a_card_put_elsewhere_instead_wasnt_put_into_the_graveyard_this_way() {
    cr!("614.6", "701.25a", "608.2c");
    // Chandra: "Surveil 1. If you put a noncreature, nonland card into your graveyard this
    // way, put that card into your hand."
    supported("Chandra, Chill of Compliance");
    supported("Leyline of the Void");
    for (card, leyline) in [("Nexus of Fate", false), ("Lightning Bolt", true)] {
        let mut t = TestGame::new(2);
        if leyline {
            t.battlefield(P1, "Leyline of the Void");
        }
        let chandra = pw(&mut t, P0, "Chandra, Chill of Compliance", 3);
        let c = stack_library(&mut t, P0, &[card]);
        t.answer(P0, DecisionKind::Surveil, Answer::Split(vec![], vec![c[0]]));
        loyalty(&mut t, P0, chandra, 0, &[]);
        t.resolve_all();
        assert_eq!(t.graveyard_size(P0), 0);
        assert!(!t.in_hand(P0, card), "{card}: {}", t.dump_log());
        assert_eq!(t.in_exile(card), leyline);
    }
}

// --- 4. Loyalty abilities activated more than once --------------------------------------------

/// How often P0 can activate the `index`th ability of `walker` now, resolving each (at most
/// eight times).
fn times(t: &mut TestGame, walker: ObjectId, index: usize) -> usize {
    (0..8)
        .take_while(|_| {
            let ok = t.activate(P0, walker, index, &[]).is_ok();
            t.resolve_all();
            ok
        })
        .count()
}

/// P0 controls Comet with loyalty 9; the next die roll is a 6, the others are 1s.
fn comet_rolls_a_6(t: &mut TestGame) -> ObjectId {
    let comet = pw(t, P0, "Comet, Stellar Pup", 9);
    t.g.dice.loaded.push_back(6);
    t.g.dice.loaded.extend([1; 12]);
    comet
}

#[test]
fn a_comet_that_left_and_came_back_is_a_new_object() {
    cr!("400.7", "606.3");
    supported("Flicker");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Vedalken Orrery");
    let comet = comet_rolls_a_6(&mut t);
    loyalty(&mut t, P0, comet, 0, &[]);
    lands_for_cost(&mut t, P0, "Flicker");
    let flicker = t.hand(P0, "Flicker");
    t.cast(P0, flicker).target(comet).go();
    t.resolve();
    let comet = t.named_on_battlefield("Comet, Stellar Pup")[0];
    t.resolve_all();
    // The first ability has resolved with a 6; this Comet isn't the one it's about.
    assert_eq!(t.counters(comet, "loyalty"), 5, "{}", t.dump_log());
    assert_eq!(times(&mut t, comet, 0), 1, "{}", t.dump_log());
}

#[test]
fn other_effects_that_allow_more_activations_add_to_comets() {
    cr!("606.3");
    supported("Oath of Teferi");
    supported("The Chain Veil");
    // The 6 allows two more times.
    let mut t = TestGame::new(2);
    let comet = comet_rolls_a_6(&mut t);
    assert_eq!(times(&mut t, comet, 0), 3);
    // Oath of Teferi: twice rather than once, and two more times.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Oath of Teferi");
    let comet = comet_rolls_a_6(&mut t);
    assert_eq!(times(&mut t, comet, 0), 4);
    // One of Oath's two may be Ichormoon Gauntlet's "[0]: Proliferate", but only one.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Oath of Teferi");
    t.battlefield(P0, "Ichormoon Gauntlet");
    let comet = comet_rolls_a_6(&mut t);
    loyalty(&mut t, P0, comet, 0, &[]);
    t.resolve_all();
    assert_eq!(times(&mut t, comet, 1), 1);
    assert_eq!(times(&mut t, comet, 0), 2);
    // The Chain Veil: once more, whichever ability it is.
    let mut t = TestGame::new(2);
    let veil = t.battlefield(P0, "The Chain Veil");
    t.battlefield(P0, "Ichormoon Gauntlet");
    let comet = comet_rolls_a_6(&mut t);
    add_mana(&mut t, P0, ManaType::C, 4);
    t.activate(P0, veil, 0, &[]).unwrap();
    t.resolve_all();
    loyalty(&mut t, P0, comet, 0, &[]);
    t.resolve_all();
    assert_eq!(times(&mut t, comet, 0), 3, "{}", t.dump_log());
    assert_eq!(times(&mut t, comet, 1), 0);
}

#[test]
fn a_copy_of_comets_ability_allows_two_more_activations_too() {
    cr!("606.3", "707.10");
    supported("Rowan's Talent");
    // "Whenever you activate a loyalty ability of enchanted planeswalker, copy that
    // ability." The copy and the ability both roll a 6: four more times.
    let mut t = TestGame::new(2);
    let comet = pw(&mut t, P0, "Comet, Stellar Pup", 9);
    cast_resolve(&mut t, P0, "Rowan's Talent", &[ob(comet)]);
    t.g.dice.loaded.extend([6, 6]);
    t.g.dice.loaded.extend([1; 16]);
    assert_eq!(times(&mut t, comet, 0), 5, "{}", t.dump_log());
    assert!(t.activate(P0, comet, 1, &[]).is_err());
}

#[test]
fn a_copy_of_comet_has_its_own_activations() {
    cr!("606.3", "707.2", "201.5");
    supported("Spark Double");
    let mut t = TestGame::new(2);
    let comet = comet_rolls_a_6(&mut t);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[ob(comet)]);
    let double = t.enter(P0, "Spark Double");
    t.resolve_all();
    assert_eq!(t.obj_now(double).chars.name, "Comet, Stellar Pup");
    loyalty(&mut t, P0, comet, 0, &[]);
    t.resolve_all();
    assert_eq!(times(&mut t, double, 0), 1, "{}", t.dump_log());
    assert_eq!(times(&mut t, comet, 0), 2);
}

#[test]
fn nicol_bolas_with_comets_ability_may_activate_that_one_two_more_times() {
    cr!("606.3", "201.5b");
    supported("Nicol Bolas, Dragon-God");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Comet, Stellar Pup");
    let bolas = pw(&mut t, P0, "Nicol Bolas, Dragon-God", 4);
    t.g.dice.loaded.push_back(6);
    t.g.dice.loaded.extend([1; 6]);
    // Bolas's own abilities are +1, −3 and −8; then Comet's.
    loyalty(&mut t, P0, bolas, 3, &[]);
    t.resolve_all();
    assert_eq!(t.counters(bolas, "loyalty"), 5, "{}", t.dump_log());
    assert!(t.activate(P0, bolas, 0, &[]).is_err());
    assert_eq!(times(&mut t, bolas, 3), 2);
    assert!(t.activate(P0, bolas, 0, &[]).is_err());
}

#[test]
fn the_chain_veil_sees_an_ability_the_planeswalker_has_lost_since() {
    cr!("606.3", "603.4");
    supported("The Chain Veil");
    // "At the beginning of your end step, if you didn't activate a loyalty ability of a
    // planeswalker this turn, you lose 2 life."
    for activated in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "The Chain Veil");
        let jace = pw(&mut t, P0, "Jace Beleren", 3);
        cast_resolve(&mut t, P0, "Elspeth's Talent", &[ob(jace)]);
        if activated {
            // Jace's own abilities are +2, −1 and −10; then the Aura's.
            loyalty(&mut t, P0, jace, 3, &[]);
            t.resolve_all();
            assert_eq!(t.named_on_battlefield("Soldier Token").len(), 3);
        }
        let aura = t.named_on_battlefield("Elspeth's Talent")[0];
        cast_resolve(&mut t, P0, "Demystify", &[ob(aura)]);
        assert!(!t.on_battlefield(aura));
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.life(P0), if activated { 20 } else { 18 });
    }
}

// --- 11. Trample over planeswalkers as a variant of trample --------------------------------------

#[test]
fn super_adaptoid_gets_a_counter_of_each_trample_variant() {
    cr!("702.1c", "702.19c", "122.1b");
    interp!("keyword-counter-of-each-variant");
    supported("Super-Adaptoid");
    supported("Thrasta, Tempest's Roar");
    let mut t = TestGame::new(2);
    let thrasta = t.battlefield(P0, "Thrasta, Tempest's Roar");
    t.answer_targets(P0, &[ob(thrasta)]);
    let robot = t.enter(P0, "Super-Adaptoid");
    t.resolve_all();
    let counters = |t: &TestGame| {
        ["trample", "trample over planeswalkers", "haste", "flying"].map(|k| t.counters(robot, k))
    };
    assert_eq!(counters(&t), [1, 1, 1, 0], "{}", t.dump_log());
    // With only trample, only that counter.
    let mut t = TestGame::new(2);
    let whisperer = t.battlefield(P1, "Doom Whisperer");
    t.answer_targets(P0, &[ob(whisperer)]);
    let robot = t.enter(P0, "Super-Adaptoid");
    t.resolve_all();
    let counters =
        ["trample", "trample over planeswalkers", "haste", "flying"].map(|k| t.counters(robot, k));
    assert_eq!(counters, [1, 0, 0, 1], "{}", t.dump_log());
}

#[test]
fn trample_shared_among_creatures_is_shared_with_its_variant() {
    cr!("702.1c", "702.19c");
    // Odric: "... creatures you control gain first strike until end of turn if a creature
    // you control has first strike. The same is true for ..., trample, and vigilance."
    // Cairn Wanderer: "As long as a creature card with flying is in a graveyard, this
    // creature has flying. The same is true for ..., trample, and vigilance."
    use mtg_engine::keywords::KeywordKind;
    let tramples =
        |t: &TestGame, o: ObjectId| t.obj_now(o).chars.keywords_of(KeywordKind::Trample).count();
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Odric, Lunarch Marshal");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Thrasta, Tempest's Roar");
    let wanderer = t.battlefield(P1, "Cairn Wanderer");
    t.graveyard(P1, "Thrasta, Tempest's Roar");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(tramples(&t, bears), 2, "{}", t.dump_log());
    assert_eq!(tramples(&t, wanderer), 2);
    // Bears (2/2) attack a planeswalker with loyalty 1: 1 damage to its controller.
    let jace = pw(&mut t, P1, "Jace Beleren", 1);
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 1]));
    t.attack(&[(bears, ob(jace))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    assert!(!t.on_battlefield(jace));
    assert_eq!(t.life(P1), 19, "{}", t.dump_log());
}

// --- 8. Targets for a card type each ----------------------------------------------------------------

/// P0 casts Uldaros Theorix with `cards` in their graveyard; his ability is on the stack
/// targeting the `targets`th of them.
fn uldaros(t: &mut TestGame, cards: &[&str], targets: &[usize]) -> Vec<ObjectId> {
    supported("Uldaros Theorix");
    let cards: Vec<ObjectId> = cards.iter().map(|c| t.graveyard(P0, c)).collect();
    lands_for_cost(t, P0, "Uldaros Theorix");
    let c = t.hand(P0, "Uldaros Theorix");
    let ts: Vec<Entity> = targets.iter().map(|i| ob(cards[*i])).collect();
    t.answer_targets(P0, &ts);
    t.cast(P0, c).go();
    // (Biotransference triggers as an artifact spell is cast.)
    while t.named_on_battlefield("Uldaros Theorix").is_empty() {
        t.resolve();
    }
    t.settle();
    cards
}

#[test]
fn a_copy_with_new_targets_has_card_types_of_its_own() {
    cr!("707.10c", "115.1d", "115.7e", "608.2b");
    interp!("card-type-target-judged-by-its-type");
    supported("Strionic Resonator");
    let copy_with = |cards: &[&str], targets: &[usize], new: &[Option<usize>]| {
        let mut t = TestGame::new(2);
        let resonator = t.battlefield(P0, "Strionic Resonator");
        let cards = uldaros(&mut t, cards, targets);
        let trigger = t.g.stack[0];
        add_mana(&mut t, P0, ManaType::C, 2);
        t.activate(P0, resonator, 0, &[ob(trigger)]).unwrap();
        let new: Vec<Option<Entity>> = new.iter().map(|n| n.map(|i| ob(cards[i]))).collect();
        change_copy_targets(&mut t, P0, &new);
        // Strionic Resonator's ability, then the copy.
        t.resolve();
        t.resolve();
        let exiled: Vec<bool> = cards.iter().map(|c| t.zone(*c) == Zone::Exile).collect();
        assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
        exiled
    };
    // The creature card's place is taken by an instant card.
    let exiled = copy_with(&["Grizzly Bears", "Lightning Bolt"], &[0], &[Some(1)]);
    assert_eq!(exiled, [false, true]);
    // Sol Ring's place as the artifact card is taken by Grizzly Bears, the creature card:
    // Ornithopter, which stays, is now the artifact card.
    let cards = ["Ornithopter", "Sol Ring", "Grizzly Bears"];
    let exiled = copy_with(&cards, &[0, 1], &[None, Some(2)]);
    assert_eq!(exiled, [true, false, true]);
}

#[test]
fn a_target_reselected_at_random_can_be_a_card_of_another_type() {
    cr!("115.1d", "115.7e");
    interp!("card-type-target-judged-by-its-type");
    ruling!(
        "Grip of Chaos",
        "If there are multiple legal targets, it may still choose the original one."
    );
    supported("Grip of Chaos");
    let mut exiled = [0; 4];
    for seed in 0..16 {
        let mut t = seeded(seed);
        t.battlefield(P0, "Grip of Chaos");
        let names = ["Grizzly Bears", "Lightning Bolt", "Divination", "Sol Ring"];
        let cards = uldaros(&mut t, &names, &[0]);
        t.resolve_all();
        let gone: Vec<usize> = (0..4).filter(|i| !t.g.is_live(cards[*i])).collect();
        assert_eq!(gone.len(), 1, "{}", t.dump_log());
        exiled[gone[0]] += 1;
    }
    assert!(exiled.iter().all(|n| *n > 0), "{exiled:?}");
}

#[test]
fn the_card_type_a_target_was_chosen_for_is_judged_as_the_ability_resolves() {
    cr!("608.2b", "115.1d");
    interp!("card-type-target-judged-by-its-type");
    for (back, both) in [(false, false), (true, true)] {
        // Grizzly Bears and Hill Giant, one of them as the artifact card.
        let mut t = TestGame::new(2);
        let bio = t.battlefield(P0, "Biotransference");
        let cards = uldaros(&mut t, &["Grizzly Bears", "Hill Giant"], &[0, 1]);
        let bio = t.g.current(bio);
        lands_for_cost(&mut t, P1, "Demystify");
        let demystify = t.hand(P1, "Demystify");
        t.g.turn.priority = Some(P1);
        t.cast(P1, demystify).target(bio).go();
        t.resolve();
        assert!(!t.on_battlefield(bio));
        if back {
            t.battlefield(P0, "Biotransference");
        }
        t.resolve_all();
        let left = cards.iter().filter(|c| t.g.is_live(**c)).count();
        assert_eq!(left, usize::from(!both), "{}", t.dump_log());
    }
    // A single target is chosen for a type of its own, not for the one an effect adds.
    let mut t = TestGame::new(2);
    let bio = t.battlefield(P0, "Biotransference");
    let cards = uldaros(&mut t, &["Grizzly Bears"], &[0]);
    lands_for_cost(&mut t, P1, "Demystify");
    let demystify = t.hand(P1, "Demystify");
    t.g.turn.priority = Some(P1);
    t.cast(P1, demystify).target(bio).go();
    t.resolve();
    assert!(!t.on_battlefield(bio));
    t.resolve_all();
    assert!(!t.g.is_live(cards[0]), "{}", t.dump_log());
}

// --- 13. "One of them at random" -----------------------------------------------------------------------

#[test]
fn capricious_efreet_may_pick_an_indestructible_target() {
    cr!("701.8a", "702.12b");
    // "Choose target nonland permanent you control and up to two target nonland permanents
    // you don't control. Destroy one of them at random."
    supported("Capricious Efreet");
    let mut none = 0;
    for seed in 0..12 {
        let mut t = seeded(seed);
        let efreet = t.battlefield(P0, "Capricious Efreet");
        let myr = t.battlefield(P1, "Darksteel Myr");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_targets(P0, &[ob(efreet)]);
        t.answer_targets(P0, &[ob(myr), ob(bears)]);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        assert!(t.on_battlefield(myr));
        let destroyed = [efreet, bears].map(|o| usize::from(!t.on_battlefield(o)));
        let destroyed: usize = destroyed.iter().sum();
        assert!(destroyed < 2);
        none += usize::from(destroyed == 0);
    }
    assert!((1..12).contains(&none), "{none} of 12");
}

// --- 15. Basic lands outside a limited game ---------------------------------------------------------------

fn limited(limited: bool) -> TestGame {
    TestGame::with_config(
        2,
        GameConfig {
            limited,
            ..Default::default()
        },
    )
}

/// The cards named `name` `p` has outside the game.
fn outside(t: &TestGame, p: PlayerId, name: &str) -> Vec<ObjectId> {
    let side = &t.g.player(p).sideboard;
    side.iter()
        .copied()
        .filter(|o| t.obj(*o).chars.name == name)
        .collect()
}

#[test]
fn wish_plays_a_basic_land_from_outside_a_limited_game() {
    cr!("400.11b", "305.2");
    interp!("outside-the-game-is-the-sideboard");
    ruling!(
        "Wish",
        "In Limited events, your sideboard includes an arbitrary number of basic lands."
    );
    supported("Wish");
    let mut t = limited(true);
    cast_resolve(&mut t, P0, "Wish", &[]);
    let forest = outside(&t, P0, "Forest")[0];
    t.play_land(P0, forest).unwrap();
    assert_eq!(t.named_on_battlefield("Forest").len(), 1);
    assert!(outside(&t, P0, "Snow-Covered Forest").is_empty());
    assert!(outside(&t, P0, "Wastes").is_empty());
}

#[test]
fn north_wind_avatar_finds_a_basic_land_outside_a_limited_game() {
    cr!("400.11b");
    interp!("outside-the-game-is-the-sideboard");
    ruling!(
        "North Wind Avatar",
        "In Limited events, your sideboard also includes an arbitrary number of basic lands."
    );
    for (is_limited, found) in [(true, true), (false, false)] {
        let mut t = limited(is_limited);
        let islands: Vec<Entity> = outside(&t, P0, "Island").into_iter().map(ob).collect();
        t.answer_yes(P0, true);
        if let Some(i) = islands.first() {
            t.answer_choose(P0, &[*i]);
        }
        cast_resolve(&mut t, P0, "North Wind Avatar", &[]);
        assert_eq!(t.in_hand(P0, "Island"), found, "{}", t.dump_log());
    }
}
