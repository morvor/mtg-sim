//! Situations of the question set No Mercy (docs/question-sets/README.md), in our own
//! words: replacement effects (CR 614, 616), what enters and how, draws, shuffles and loops.

use crate::no_mercy_common::*;
use crate::r_p103_common::library_of;
use crate::r_s01_common::{stack_library, triggers_on_stack};
use crate::r_s24_common::choose_creature_type;
use crate::rulesguru_common::*;
use crate::rulesguru_rg11a_common::prefer;
use mtg_engine::game::GameResult;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn bears_that_will_be_warriors_enter_with_bramblewood_paragons_counter() {
    cr!("614.12", "613.1d");
    question!("no-mercy", "1-8");
    ruling!(
        "Conspiracy",
        "a Runeclaw Bear would enter the battlefield with an additional +1/+1 counter"
    );
    let mut t = game(&["Conspiracy", "Bramblewood Paragon"]);
    t.battlefield(P0, "Bramblewood Paragon");
    choose_creature_type(&mut t, P0, "Warrior");
    t.enter(P0, "Conspiracy");
    t.settle();
    let bears = cast_out(&mut t, P0, "Grizzly Bears", "GC", &[]);
    assert_eq!(types(&mut t, bears), "Creature — Warrior");
    assert_eq!((count(&t, bears, "+1/+1"), t.pt(bears)), (1, (3, 3)));
    assert!(has(&mut t, bears, KeywordKind::Trample));
}

/// P0's Chromatic Sphere, activated with a Swamp's mana for {G} while P0 has two Swamps, a
/// Chains of Mephistopheles and two Wren's Run Vanquishers in hand, with `top` on top of
/// their library. Returns the cards in hand.
fn sphere_under_chains(top: &str) -> (TestGame, [ObjectId; 2], ObjectId) {
    let mut t = game(&[
        "Chromatic Sphere",
        "Chains of Mephistopheles",
        "Wren's Run Vanquisher",
    ]);
    t.lands(P0, "Swamp", 2);
    t.battlefield(P0, "Chains of Mephistopheles");
    let sphere = t.battlefield(P0, "Chromatic Sphere");
    let hand = [0, 1].map(|_| t.hand(P0, "Wren's Run Vanquisher"));
    let top = stack_library(&mut t, P0, &[top])[0];
    // The Sphere's ability isn't a mana ability: it can't be activated to pay for a spell,
    // so there's no green mana for one.
    assert!(hand.iter().all(|c| !castable(&mut t, P0, *c)));
    use_ability(&mut t, P0, sphere, "", "", &[]).unwrap();
    assert_eq!(t.stack_len(), 1);
    (t, hand, top)
}

#[test]
fn a_sphere_used_beforehand_under_chains_pays_for_a_vanquisher_only_with_an_elf_on_top() {
    cr!("605.1a", "601.2b", "601.2g", "614.11", "701.20a");
    question!("no-mercy", "1-15");
    ruling!(
        "Chromatic Sphere",
        "it can’t be activated in the middle of paying for a cost"
    );
    for (top, elf) in [
        ("Llanowar Elves", true),
        ("Eyeblight's Ending", true),
        ("Grizzly Bears", false),
        ("Forest", false),
    ] {
        let (mut t, hand, top_card) = sphere_under_chains(top);
        pick(&mut t, P0, 4);
        t.answer_choose(P0, &[obj(hand[0])]);
        t.resolve();
        t.settle();
        assert_eq!(t.g.players[0].mana_pool.count(ManaType::G), 1, "{top}");
        assert!(t.in_graveyard(P0, "Wren's Run Vanquisher"));
        assert_eq!(t.zone(top_card), Zone::Hand(P0));
        // One Vanquisher, {G} and a Swamp: the cost can only be paid by revealing an Elf card.
        assert_eq!(castable(&mut t, P0, hand[1]), elf, "{top}");
        if elf {
            t.g.turn.priority = Some(P0);
            t.cast(P0, hand[1]).go();
            t.resolve_all();
            the(&t, "Wren's Run Vanquisher");
            assert_eq!(t.zone(top_card), Zone::Hand(P0));
        }
    }
}

#[test]
fn doubling_season_goes_before_or_after_the_counter_bloodied_ghost_enters_with() {
    cr!("614.1c", "614.12", "614.5", "616.1e", "616.1f", "122.6");
    question!("no-mercy", "1-19");
    interp!("entering-counter-modifiers-after-enters-with");
    ruling!(
        "Doubling Season",
        "Doubling Season affects permanents that enter with counters"
    );
    // (Doubling Season's place, -1/-1 counters)
    for (order, n) in [
        (Some(["Bloodied Ghost", "Doubling Season"]), 2),
        (Some(["Doubling Season", "Bloodied Ghost"]), 1),
        (None, 1),
    ] {
        let mut t = game(&["Makeshift Mannequin", "Bloodied Ghost", "Doubling Season"]);
        if let Some(order) = &order {
            t.battlefield(P0, "Doubling Season");
            prefer(&mut t, P0, order);
        }
        let ghost = t.graveyard(P0, "Bloodied Ghost");
        cast_out(&mut t, P0, "Makeshift Mannequin", "BCCC", &[obj(ghost)]);
        let mannequin = 1 + u32::from(order.is_some());
        assert_eq!(count(&t, ghost, "mannequin"), mannequin, "{order:?}");
        assert_eq!(count(&t, ghost, "-1/-1"), n, "{order:?}");
        assert_eq!(t.pt(t.g.current(ghost)), (3 - n as i32, 3 - n as i32));
    }
}

#[test]
fn the_active_players_laboratory_maniac_wins_first() {
    cr!("121.2c", "101.4", "104.2b", "614.11");
    question!("no-mercy", "2-10");
    let mut t = game(&["Laboratory Maniac", "Burning Inquiry"]);
    t.battlefield(P0, "Laboratory Maniac");
    t.battlefield(P1, "Laboratory Maniac");
    library_of(&mut t, P0, "Island", 2);
    let last = library_of(&mut t, P1, "Island", 1)[0];
    cast_out(&mut t, P0, "Burning Inquiry", "R", &[]);
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P0])));
    // P1 hadn't begun to draw.
    assert_eq!(t.zone(last), Zone::Library(P1));
}

#[test]
fn tempt_with_glory_with_two_additive_effects_for_two_opponents() {
    cr!("616.1", "614.5", "608.2f", "810.1");
    question!("no-mercy", "2-13");
    interp!("for-each-tokens-counters-life-one-event");
    // One counter, then one event of two counters for the two opponents who accept.
    for (order, total) in [
        (["Hardened Scales", "Doubling Season"], 4 + 6),
        (["Doubling Season", "Hardened Scales"], 3 + 5),
    ] {
        let mut t = crate::r_p044_common::two_headed_giant();
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Doubling Season");
        t.battlefield(P0, "Hardened Scales");
        let bears = cast_out(&mut t, P0, "Grizzly Bears", "GC", &[]);
        assert_eq!(count(&t, bears, "+1/+1"), 0);
        for p in [P2, P3] {
            t.battlefield(p, "Hill Giant");
            t.answer_yes(p, true);
        }
        prefer(&mut t, P0, &order);
        cast_out(&mut t, P0, "Tempt with Glory", "WCCCCC", &[]);
        assert_eq!(count(&t, bears, "+1/+1"), total, "{order:?}");
        let giants = t.named_on_battlefield("Hill Giant");
        assert!(giants.iter().all(|g| count(&t, *g, "+1/+1") == 1));
    }
}

#[test]
fn a_borrowed_lichs_mirror_and_ten_poison_counters_draw_the_game() {
    cr!("104.4b", "704.3", "704.5a", "704.5c", "614.1a");
    question!("no-mercy", "2-15");
    ruling!(
        "Lich's Mirror",
        "An involuntary infinite loop will be created, and the game will end in a draw."
    );
    let mut t = game(&["Lich's Mirror", "Word of Seizing", "Caress of Phyrexia"]);
    let mirror = t.battlefield(P0, "Lich's Mirror");
    t.g.players[1].life = 3;
    t.g.players[1].counters.insert("poison".into(), 7);
    put_on_stack(&mut t, P0, "Caress of Phyrexia", "BBCCC", &[pl(P1)]);
    put_on_stack(&mut t, P1, "Word of Seizing", "RRCCC", &[obj(mirror)]);
    t.resolve_all();
    assert_eq!(t.g.result, Some(GameResult::Draw), "{}", t.dump_log());
}

#[test]
fn sindbads_draw_replaced_by_two_draws_discards_nothing() {
    cr!("614.11b", "121.6c", "614.6");
    question!("no-mercy", "3-5");
    ruling!(
        "Sindbad",
        "If the draw is replaced by another effect, none of the rest of Sindbad’s ability applies, even if the draw is replaced by another draw"
    );
    let mut t = game(&["Sindbad", "Thought Reflection"]);
    let sindbad = t.battlefield(P0, "Sindbad");
    t.battlefield(P0, "Thought Reflection");
    stack_library(&mut t, P0, &["Grizzly Bears", "Forest", "Island"]);
    use_ability(&mut t, P0, sindbad, "", "", &[]).unwrap();
    t.resolve_all();
    assert!(t.in_hand(P0, "Grizzly Bears") && t.in_hand(P0, "Forest"));
    assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (2, 0));
}

#[test]
fn an_opponents_elixir_has_its_controller_shuffle_both_libraries() {
    cr!("701.24a", "701.24c", "701.24d", "119.3");
    question!("no-mercy", "3-15");
    interp!("shuffle-into-owners-library-by-the-instructions-player");
    let mut t = game(&[
        "Word of Seizing",
        "Elixir of Immortality",
        "Psychogenic Probe",
    ]);
    let elixir = t.battlefield(P1, "Elixir of Immortality");
    t.battlefield(P1, "Psychogenic Probe");
    t.g.players[0].life = 2;
    t.g.players[1].life = 2;
    cast_out(&mut t, P0, "Word of Seizing", "RRCCC", &[obj(elixir)]);
    use_ability(&mut t, P0, elixir, "gain 5 life", "CC", &[]).unwrap();
    t.resolve();
    t.settle();
    assert_eq!(t.zone(elixir), Zone::Library(P1));
    assert_eq!(t.graveyard_size(P0), 0);
    // P0 shuffled P1's library too, but only their own is "their library".
    assert_eq!(triggers_on_stack(&t, "shuffle"), 1);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (5, 2), "{}", t.dump_log());
    assert_eq!(t.g.result, None);
}

#[test]
fn two_progenituses_discarded_together_are_two_shuffles() {
    cr!("701.24f", "614.1a", "603.2c");
    question!("no-mercy", "4-3");
    let mut t = game(&["Psychogenic Probe", "Mind Rot", "Progenitus"]);
    t.battlefield(P0, "Psychogenic Probe");
    let cards = [0, 1].map(|_| t.hand(P1, "Progenitus"));
    cast_out(&mut t, P0, "Mind Rot", "BCC", &[pl(P1)]);
    assert!(cards.iter().all(|c| t.zone(*c) == Zone::Library(P1)));
    assert_eq!((t.life(P0), t.life(P1)), (20, 16));
}
