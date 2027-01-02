//! Rulings item rulings-oct26-2 — triggered abilities: cast triggers that resolve before the
//! spell, counters as they last were, abilities that add mana and use the stack, conditions
//! checked only as an ability triggers, reflexive triggers, and Kobayashi Maru Scenario.

use crate::r_oct26_1_common::{cast_resolve, e, named, plus1};
use crate::r_oct26_2_common::*;
use crate::r_s01_common::{attack_with, stack_library, supported, tokens};
use crate::r_s02_common::{can_cast, can_play_land, destroy};
use crate::r_s03_common::to_blockers;
use crate::r_s04_common::{add_mana, next_upkeep, top_of_stack};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::give_control;
use crate::r_s21_common::legal_blocks;
use crate::r_s24_common::{enter_together, pool};
use crate::r_s25_common::{abilities_from, cast_new, spell_copies};
use crate::r_s29_common::{choose_modes, put_counters};
use mtg_engine::decision::Answer;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// ---------------------------------------------------------------------------------------
// "Whenever you cast ...": the ability resolves before the spell, whatever becomes of it.
// ---------------------------------------------------------------------------------------

/// P0 controls `card` and casts `spell`, which makes `card`'s ability trigger: `done` holds
/// once it has resolved and not before, with the spell still on the stack, countered
/// (Cancel) or back in its owner's hand (Unsubstantiate).
fn resolves_first(
    card: &str,
    spell: &str,
    targets: &[Entity],
    done: fn(&TestGame, ObjectId) -> bool,
) {
    supported(card);
    for answer in [None, Some("Cancel"), Some("Unsubstantiate")] {
        let mut t = TestGame::new(2);
        let source = t.battlefield(P0, card);
        let s = cast_new(&mut t, P0, spell, targets);
        t.settle();
        assert_eq!(abilities_from(&t, source), [top_of_stack(&t)], "{card}");
        assert_eq!(t.stack_len(), 2, "{card}");
        if let Some(answer) = answer {
            cast_new(&mut t, P1, answer, &[e(s)]);
            t.resolve();
            assert_ne!(t.zone(s), Zone::Stack, "{card}");
            assert_eq!(t.stack_len(), 1, "{card}");
        }
        assert!(!done(&t, source), "{card}");
        t.resolve();
        assert!(done(&t, source), "{card}, {answer:?}: {}", t.dump_log());
        assert_eq!(t.stack_len(), usize::from(answer.is_none()), "{card}");
    }
}

#[test]
fn cast_triggers_resolve_before_the_spell_whatever_becomes_of_it() {
    cr!("601.2i", "603.3", "608.1");
    ruling!(
        "Academy Instructor",
        "Academy Instructor's last ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    let bolt = [Entity::Player(P1)];
    resolves_first(
        "Academy Instructor",
        "Lightning Bolt",
        &bolt,
        |t, source| {
            // "+1/+0 for each Officer token you control"
            officers(t, P0) == 1 && t.pt(source) == (1, 3) && t.life(P1) == 20
        },
    );
    ruling!(
        "Anthropological Mission",
        "Anthropological Mission's ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    resolves_first(
        "Anthropological Mission",
        "Lightning Bolt",
        &bolt,
        |t, source| t.counters(source, "quest") == 1 && t.life(P1) == 20,
    );
    ruling!(
        "Captain Jean-Luc Picard",
        "Captain Picard's second ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    // "Whenever you cast a creature or Spacecraft spell": the token gets +1/+1 from him.
    for spell in ["Grizzly Bears", "U.S.S. Voyager, Lone Wanderer"] {
        resolves_first("Captain Jean-Luc Picard", spell, &[], |t, _| {
            let made = tokens(t, P0);
            made.len() == 1
                && t.pt(made[0]) == (2, 2)
                && t.obj(made[0]).chars.has_subtype("Officer")
                && t.named_on_battlefield("Grizzly Bears").is_empty()
        });
    }
    ruling!(
        "Cetacean Ops",
        "Cetacean Ops's last ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    resolves_first("Cetacean Ops", "Lightning Bolt", &bolt, |t, ops| {
        plus1(t, ops) == 1 && t.life(P1) == 20
    });
}

#[test]
fn combadges_copy_resolves_first_even_if_the_spell_is_gone() {
    cr!("601.2i", "707.10", "707.10f", "608.3f", "111.13");
    ruling!(
        "Combadge",
        "Combadge's first ability resolves before Combadge does. It resolves even if Combadge is countered or otherwise leaves the stack without resolving."
    );
    supported("Combadge");
    for answer in [None, Some("Cancel"), Some("Unsubstantiate")] {
        let mut t = TestGame::new(2);
        // The token isn't created: Holo-Engineer ("If one or more tokens would be created under
        // your control, ... Illusion ... tokens are created instead") does nothing about it.
        t.battlefield(P0, "Holo-Engineer");
        let s = cast_new(&mut t, P0, "Combadge", &[]);
        t.settle();
        assert_eq!(abilities_from(&t, s), [top_of_stack(&t)]);
        if let Some(answer) = answer {
            cast_new(&mut t, P1, answer, &[e(s)]);
            t.resolve();
            assert_ne!(t.zone(s), Zone::Stack);
        }
        t.resolve();
        // The copy, which wasn't cast, makes nothing trigger.
        assert_eq!(spell_copies(&t).len(), 1, "{answer:?}: {}", t.dump_log());
        assert_eq!(t.stack_len(), 1 + usize::from(answer.is_none()));
        assert_eq!(spell_copies(&t)[0], top_of_stack(&t));
        t.resolve();
        let badges = named(&t, P0, "Combadge");
        assert_eq!(badges.len(), 1);
        assert!(t.obj(badges[0]).is_token());
        t.resolve_all();
        let cards = named(&t, P0, "Combadge").len() - 1;
        assert_eq!(cards, usize::from(answer.is_none()));
    }
}

#[test]
fn combadges_evasion_lasts_the_turn_once_its_ability_has_resolved() {
    cr!("611.2a", "509.1b");
    ruling!(
        "Combadge",
        "Once the triggered ability that Combadge grants to the equipped creature resolves, that creature won't be able to be blocked that turn, even if it stops being equipped with Combadge or the other creature stops being equipped with a Communicator."
    );
    // The two Combadges leave after the ability resolved, or the other creature has none as
    // the attack is declared.
    for (other_equipped, gone) in [
        (true, None),
        (true, Some(0)),
        (true, Some(1)),
        (false, None),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let wall = t.battlefield(P1, "Wall of Stone");
        let mut badges = vec![crate::r_s06_common::attach_new(
            &mut t, P0, "Combadge", bears,
        )];
        if other_equipped {
            badges.push(crate::r_s06_common::attach_new(
                &mut t, P0, "Combadge", giant,
            ));
        }
        attack_with(&mut t, &[(bears, P1.into())]);
        assert_eq!(t.stack_len(), usize::from(other_equipped));
        t.resolve_all();
        if let Some(i) = gone {
            destroy(&mut t, badges[i]);
        }
        assert_eq!(
            legal_blocks(&mut t, P1, &[(wall, bears)]),
            !other_equipped,
            "{other_equipped} {gone:?}"
        );
        // Until the turn ends.
        if gone.is_some() {
            t.advance_to(P1, Step::PrecombatMain);
            t.advance_to(P0, Step::PrecombatMain);
            attack_with(&mut t, &[(bears, P1.into())]);
            assert!(legal_blocks(&mut t, P1, &[(wall, bears)]));
        }
    }
}

// ---------------------------------------------------------------------------------------
// The number of counters a permanent had as it left the battlefield.
// ---------------------------------------------------------------------------------------

#[test]
fn anthropological_mission_gone_uses_the_counters_it_had() {
    cr!("608.2h", "113.7a");
    ruling!(
        "Anthropological Mission",
        "If Anthropological Mission isn't on the battlefield as its ability resolves, use the number of quest counters it had on it before it left the battlefield to determine whether or not you discard a card, noting that you won't be able to put another quest counter on it for that time the ability resolves."
    );
    // (quest counters as the ability triggers, counters added in response, gone, discards)
    for (n, more, gone, discards) in [
        (1, 0, false, true),
        (2, 0, false, false),
        (2, 0, true, true),
        (3, 0, true, false),
        (2, 1, true, false),
        (0, 0, true, true),
    ] {
        let case = format!("{n}+{more} counters, gone: {gone}");
        let mut t = TestGame::new(2);
        let mission = t.battlefield(P0, "Anthropological Mission");
        put_counters(&mut t, mission, "quest", n);
        let bolt = cast_new(&mut t, P0, "Lightning Bolt", &[P1.into()]);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        put_counters(&mut t, mission, "quest", more);
        if gone {
            destroy(&mut t, mission);
        }
        let library = t.library_size(P0);
        let graveyard = t.graveyard_size(P0);
        t.resolve();
        assert_eq!(t.zone(bolt), Zone::Stack);
        assert_eq!(t.library_size(P0), library - 1, "{case}");
        assert_eq!(t.hand_size(P0), usize::from(!discards), "{case}");
        assert_eq!(
            t.graveyard_size(P0),
            graveyard + usize::from(discards),
            "{case}"
        );
        if !gone {
            assert_eq!(t.counters(mission, "quest"), n + 1);
        }
    }
}

#[test]
fn exploratory_mission_gone_uses_the_counters_it_had() {
    cr!("608.2h", "113.7a", "106.4");
    ruling!(
        "Exploratory Mission",
        "If Exploratory Mission isn't on the battlefield as its ability resolves, use the number of quest counters it had on it before it left the battlefield to determine whether or not you add {R}{R}, noting that you won't be able to put another quest counter on it for that time the ability resolves."
    );
    supported("Exploratory Mission");
    for (n, gone, red) in [
        (3, false, 0),
        (4, false, 2),
        (4, true, 0),
        (5, true, 2),
        (6, true, 2),
    ] {
        let case = format!("{n} counters, gone: {gone}");
        let mut t = TestGame::new(2);
        let mission = t.battlefield(P0, "Exploratory Mission");
        put_counters(&mut t, mission, "quest", n);
        let top = stack_library(&mut t, P0, &["Forest", "Shock", "Island"]);
        enter(&mut t, P0, "Mountain");
        assert_eq!(abilities_from(&t, mission).len(), 1);
        assert_eq!(pool(&t, P0, ManaType::R), 0);
        if gone {
            destroy(&mut t, mission);
        }
        t.resolve();
        assert_eq!(pool(&t, P0, ManaType::R), red, "{case}: {}", t.dump_log());
        // The rest of the ability doesn't need the enchantment.
        assert_eq!(t.zone(top[0]), Zone::Exile);
        assert_eq!(t.zone(top[1]), Zone::Exile);
        assert_eq!(t.zone(top[2]), Zone::Library(P0));
        add_mana(&mut t, P0, ManaType::R, 1);
        let shock = t.g.current(top[1]);
        assert!(can_cast(&mut t, P0, shock, CastMethod::Normal), "{case}");
        let forest = t.g.current(top[0]);
        assert!(!can_play_land(&mut t, P0, forest), "{case}");
    }
}

/// P0's Jadzia with two +1/+1 counters and a charge counter, her ability on the stack at the
/// beginning of P0's first main phase.
fn jadzias_ability() -> (TestGame, ObjectId) {
    supported("Jadzia Dax, Living Legacy");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::Upkeep);
    let jadzia = t.battlefield(P0, "Jadzia Dax, Living Legacy");
    put_counters(&mut t, jadzia, counters::PLUS1, 2);
    put_counters(&mut t, jadzia, counters::CHARGE, 1);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    (t, jadzia)
}

#[test]
fn jadzia_gone_adds_mana_for_the_counters_she_had() {
    cr!("608.2h", "113.7a");
    ruling!(
        "Jadzia Dax, Living Legacy",
        "If Jadzia Dax isn't on the battlefield as her first ability resolves, use the number of counters she had before she left the battlefield to determine how much {G} to add."
    );
    // There: a third +1/+1 counter, so four counters of two kinds.
    let (mut t, jadzia) = jadzias_ability();
    t.resolve();
    assert_eq!(plus1(&t, jadzia), 3);
    assert_eq!(pool(&t, P0, ManaType::G), 4);
    // Gone in response: three counters.
    let (mut t, jadzia) = jadzias_ability();
    cast_new(&mut t, P1, "Lightning Bolt", &[e(jadzia)]);
    t.resolve();
    assert!(!t.on_battlefield(jadzia));
    t.resolve();
    assert_eq!(pool(&t, P0, ManaType::G), 3);
    // More counters before she left: they count too.
    let (mut t, jadzia) = jadzias_ability();
    put_counters(&mut t, jadzia, counters::PLUS1, 2);
    move_to(&mut t, jadzia, Zone::Hand(P0));
    t.resolve();
    assert_eq!(pool(&t, P0, ManaType::G), 5);
}

// ---------------------------------------------------------------------------------------
// Triggered abilities that add mana and aren't mana abilities.
// ---------------------------------------------------------------------------------------

#[test]
fn abilities_that_add_mana_without_being_mana_abilities_use_the_stack() {
    cr!("605.1b", "605.5a", "603.3", "117.3b");
    ruling!(
        "Jadzia Dax, Living Legacy",
        "Jadzia Dax's first ability isn't a mana ability. It uses the stack and can be responded to."
    );
    let (mut t, jadzia) = jadzias_ability();
    assert_eq!(abilities_from(&t, jadzia).len(), 1);
    assert_eq!(pool(&t, P0, ManaType::G), 0);
    assert!(can_respond(&mut t, P1) && can_respond(&mut t, P0));
    t.resolve();
    assert_eq!(pool(&t, P0, ManaType::G), 4);

    ruling!(
        "Culber and Stamets, Star-Crossed",
        "Culber and Stamets's ability isn't a mana ability even if the last mode is chosen. It uses the stack and can be responded to."
    );
    const CULBER: &str = "Culber and Stamets, Star-Crossed";
    supported(CULBER);
    let mut t = TestGame::new(2);
    choose_modes(&mut t, P0, &[1]);
    let culber = enter(&mut t, P0, CULBER);
    assert_eq!(abilities_from(&t, culber).len(), 1);
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0);
    assert!(can_respond(&mut t, P1) && can_respond(&mut t, P0));
    // "any one color": blue.
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.resolve();
    assert_eq!(pool(&t, P0, ManaType::U), 2, "{}", t.dump_log());
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 2);

    ruling!(
        "Dal R'El, Augment Orphan",
        "Dal R'El's landfall ability isn't a mana ability. It uses the stack and can be responded to."
    );
    const DAL: &str = "Dal R'El, Augment Orphan";
    supported(DAL);
    for (index, color) in [(0, ManaType::R), (1, ManaType::G)] {
        let mut t = TestGame::new(2);
        let dal = t.battlefield(P0, DAL);
        let land = t.hand(P0, "Mountain");
        t.play_land(P0, land).unwrap();
        t.settle();
        assert_eq!(abilities_from(&t, dal).len(), 1);
        assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0);
        assert!(can_respond(&mut t, P1) && can_respond(&mut t, P0));
        t.answer(P0, DecisionKind::Option, Answer::Index(index));
        t.resolve();
        assert_eq!(pool(&t, P0, color), 1, "{}", t.dump_log());
        assert_eq!(t.g.player(P0).mana_pool.mana.len(), 1);
    }
}

// ---------------------------------------------------------------------------------------
// "Whenever you attack while creatures you control have total power 8 or greater".
// ---------------------------------------------------------------------------------------

/// P0 attacks with `card` (3/3) alone while controlling Hill Giant and `third`. Returns the
/// game, the attacker and the Giant.
fn attack_with_total_power(card: &str, third: &str) -> (TestGame, ObjectId, ObjectId) {
    supported(card);
    let mut t = TestGame::new(2);
    let source = t.battlefield(P0, card);
    let giant = t.battlefield(P0, "Hill Giant");
    t.battlefield(P0, third);
    t.battlefield(P1, "Craw Wurm");
    stack_library(&mut t, P0, &["Shock"]);
    t.answer_targets(P0, &[e(source)]);
    attack_with(&mut t, &[(source, P1.into())]);
    (t, source, giant)
}

#[test]
fn total_power_is_checked_only_as_attackers_have_been_declared() {
    cr!("508.1m", "603.2");
    ruling!(
        "Hologram Janeway",
        "If creatures you controlled had total power 8 or greater at the time you finished declaring attackers, it doesn't matter what the total power of creatures you control is when Hologram Janeway's ability resolves. You'll still put a +1/+1 counter on the target creature."
    );
    ruling!(
        "Kirk, Commanding Officer",
        "If creatures you controlled had total power 8 or greater at the time you finished declaring attackers, it doesn't matter what the total power of creatures you control is when Kirk's first ability resolves. You'll still exile the top card of your library, and you'll still be able to play it this turn."
    );
    for card in ["Hologram Janeway", "Kirk, Commanding Officer"] {
        let kirk = card.starts_with("Kirk");
        // 3 + 3 + 2, and 2 as the ability resolves (5 without the Giant).
        let (mut t, source, giant) = attack_with_total_power(card, "Grizzly Bears");
        assert_eq!(abilities_from(&t, source).len(), 1, "{card}");
        destroy(&mut t, giant);
        t.resolve();
        if kirk {
            assert!(t.in_exile("Shock"));
            let shock = t.g.exile[0];
            add_mana(&mut t, P0, ManaType::R, 1);
            assert!(can_cast(&mut t, P0, shock, CastMethod::Normal));
            // "this turn"
            t.advance_to(P1, Step::Upkeep);
            add_mana(&mut t, P0, ManaType::R, 1);
            assert!(!can_cast(&mut t, P0, shock, CastMethod::Normal));
        } else {
            assert_eq!(plus1(&t, source), 1);
        }
        // 3 + 3 + 1 as they were declared: no ability, whatever happens next.
        let (mut t, source, giant) = attack_with_total_power(card, "Eager Cadet");
        assert!(abilities_from(&t, source).is_empty(), "{card}");
        cast_resolve(&mut t, P0, "Giant Growth", &[e(giant)]);
        assert_eq!(t.stack_len(), 0);
        assert!(!t.in_exile("Shock") && plus1(&t, source) == 0, "{card}");
    }
}

#[test]
fn cold_blooded_crew_stays_blocked_by_a_creature_that_shrinks() {
    cr!("509.1b", "509.1h", "510.1c");
    ruling!(
        "Cold-Blooded Crew",
        "Once Cold-Blooded Crew has been blocked, reducing the blocking creature's power to 2 or less won't cause Cold-Blooded Crew to become unblocked."
    );
    supported("Cold-Blooded Crew");
    let mut t = TestGame::new(2);
    let crew = t.battlefield(P0, "Cold-Blooded Crew");
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    to_blockers(&mut t, &[(crew, P1.into())], &[(giant, crew)]);
    assert!(!legal_blocks(&mut t, P1, &[(bears, crew)]));
    // Humble: "Target creature loses all abilities and has base power and toughness 0/1 until
    // end of turn."
    cast_resolve(&mut t, P1, "Humble", &[e(giant)]);
    assert_eq!(t.pt(giant), (0, 1));
    assert!(!legal_blocks(&mut t, P1, &[(giant, crew)]));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 20);
    assert!(!t.on_battlefield(giant));
}

// ---------------------------------------------------------------------------------------
// Reflexive triggers and lands entering together.
// ---------------------------------------------------------------------------------------

#[test]
fn dahar_masters_target_is_chosen_after_the_sacrifice() {
    cr!("603.12", "603.3d");
    ruling!(
        "Dahar Master",
        "You don't choose a target for Dahar Master's ability at the time it triggers. Rather, a second \"reflexive\" ability triggers when you sacrifice another nonland permanent this way. You choose a target for that ability as it goes on the stack. Each player may respond to this triggered ability as normal."
    );
    supported("Dahar Master");
    for sacrifice in [true, false] {
        let mut t = TestGame::new(2);
        let ring = t.battlefield(P0, "Sol Ring");
        t.battlefield(P0, "Mountain");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let from = t.asked().len();
        let master = enter(&mut t, P0, "Dahar Master");
        assert_eq!(abilities_from(&t, master).len(), 1);
        assert!(!asked_for_targets(&t, P0, from));
        t.answer_yes(P0, sacrifice);
        if sacrifice {
            t.answer_choose(P0, &[e(ring)]);
        } else {
            t.answer_choose(P0, &[]);
        }
        t.answer_targets(P0, &[e(bears)]);
        t.resolve();
        assert_eq!(t.on_battlefield(ring), !sacrifice, "{}", t.dump_log());
        assert_eq!(asked_for_targets(&t, P0, from), sacrifice);
        assert_eq!(abilities_from(&t, master).len(), usize::from(sacrifice));
        if sacrifice {
            assert!(t.on_battlefield(bears));
            assert!(can_respond(&mut t, P1) && can_respond(&mut t, P0));
            t.resolve();
        }
        assert_eq!(t.on_battlefield(bears), !sacrifice);
    }
}

#[test]
fn lands_entering_together_dont_count_each_other() {
    cr!("614.12", "614.1d", "603.6d");
    ruling!(
        "Federation Outpost",
        "If this land enters the battlefield at the same time as any number of other lands, those other lands are not counted when determining if this land enters tapped or untapped."
    );
    for card in [
        "Federation Outpost",
        "Ni'Var Science Academy",
        "Q Continuum",
        "Quark's Bar",
        "The Unicomplex",
    ] {
        supported(card);
        for (before, tapped) in [(0, true), (1, true), (2, false), (3, false)] {
            let mut t = TestGame::new(2);
            t.lands(P0, "Forest", before);
            t.lands(P1, "Forest", 3);
            choose_modes(&mut t, P0, &[1]);
            choose_modes(&mut t, P0, &[1]);
            let new = enter_together(
                &mut t,
                &[(P0, "Island"), (P0, card), (P0, "Swamp"), (P0, card)],
            );
            for id in [new[1], new[3]] {
                assert_eq!(t.obj(id).tapped, tapped, "{card}, {before} lands");
                // "When this land enters untapped, choose one —"
                let n = abilities_from(&t, id).len();
                assert_eq!(n, usize::from(!tapped), "{card}, {before} lands");
            }
        }
    }
    // Genesis Wave ({X}{G}{G}{G}: "... You may put any number of permanent cards with mana
    // value X or less from among them onto the battlefield") with one land there.
    for before in [1, 2] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Wastes", before);
        let top = stack_library(
            &mut t,
            P0,
            &["Forest", "Federation Outpost", "Island", "Swamp"],
        );
        add_mana(&mut t, P0, ManaType::G, 7);
        let wave = t.hand(P0, "Genesis Wave");
        let all: Vec<Entity> = top.iter().map(|c| e(*c)).collect();
        t.answer_choose_moved(P0, &all);
        t.cast(P0, wave).x(4).go();
        t.resolve_all();
        let outposts = named(&t, P0, "Federation Outpost");
        assert_eq!(outposts.len(), 1, "{}", t.dump_log());
        assert_eq!(named(&t, P0, "Swamp").len(), 1);
        assert_eq!(t.obj(outposts[0]).tapped, before == 1);
    }
}

// ---------------------------------------------------------------------------------------
// Kobayashi Maru Scenario: "choose one that hasn't been chosen".
// ---------------------------------------------------------------------------------------

const MARU: &str = "Kobayashi Maru Scenario";

/// On `p`'s next upkeep the Scenario's ability triggers and `p` chooses `mode`. Returns the
/// modes that were offered.
fn maru_upkeep(t: &mut TestGame, p: PlayerId, mode: usize) -> Vec<usize> {
    let from = t.asked().len();
    choose_modes(t, p, &[mode]);
    next_upkeep(t, p);
    t.clear_answers();
    let offered = modes_offered(t, p, from);
    assert_eq!(offered.len(), 1, "{}", t.dump_log());
    assert_eq!(t.stack_len(), 1);
    let ability = top_of_stack(t);
    assert_eq!(crate::r_s07_common::chosen_modes(t, ability), [mode]);
    offered[0].clone()
}

#[test]
fn a_mode_of_kobayashi_maru_whose_target_became_illegal_has_been_chosen() {
    cr!("603.3c", "700.2b", "608.2b");
    ruling!(
        "Kobayashi Maru Scenario",
        "If you choose the first mode with a target, and that target is illegal as the ability tries to resolve, the ability won't resolve, but that mode has still been chosen for subsequent instances of the ability."
    );
    supported(MARU);
    // The target is gone, there never was one, or it was returned.
    for (target, gone) in [(true, true), (false, false), (true, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, MARU);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        if target {
            t.answer_targets(P0, &[e(bears)]);
        } else {
            t.answer_targets(P0, &[]);
        }
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
        let from = t.asked().len();
        next_upkeep(&mut t, P0);
        assert_eq!(modes_offered(&t, P0, from), [vec![0, 1, 2, 3]]);
        if gone {
            // Dead by the time the ability resolves.
            destroy(&mut t, bears);
        }
        t.resolve_all();
        assert_eq!(t.in_hand(P1, "Grizzly Bears"), target && !gone);
        assert!(t.on_battlefield(giant));
        // The next one can't be Hail, though Hill Giant ({3}{R}) wouldn't be a target
        // anyway; Trained Armodon would.
        let armodon = t.battlefield(P1, "Trained Armodon");
        assert_eq!(maru_upkeep(&mut t, P0, 1), [1, 2, 3], "{target} {gone}");
        t.resolve_all();
        assert!(t.on_battlefield(armodon));
    }
}

#[test]
fn kobayashi_maru_does_nothing_once_every_mode_has_been_chosen() {
    cr!("603.3c", "700.2b", "104.3b");
    ruling!(
        "Kobayashi Maru Scenario",
        "In some unusual situations, you may not be able to choose a mode because all modes have previously been chosen. In this case, the ability is simply removed from the stack with no effect. Clever, Captain."
    );
    // Platinum Angel: "You can't lose the game and your opponents can't win the game."
    let mut t = TestGame::new(2);
    let maru = t.battlefield(P0, MARU);
    t.battlefield(P0, "Platinum Angel");
    for (mode, offered) in [
        (3, vec![0, 1, 2, 3]),
        (1, vec![0, 1, 2]),
        (0, vec![0, 2]),
        (2, vec![2]),
    ] {
        let from = t.asked().len();
        choose_modes(&mut t, P0, &[mode]);
        t.answer_targets(P0, &[]);
        next_upkeep(&mut t, P0);
        t.clear_answers();
        assert_eq!(modes_offered(&t, P0, from), [offered], "{}", t.dump_log());
        t.resolve_all();
        assert!(!t.has_lost(P0));
    }
    assert_eq!(officers(&t, P0), 2);
    // From now on, nothing.
    for _ in 0..2 {
        let from = t.asked().len();
        next_upkeep(&mut t, P0);
        assert!(modes_offered(&t, P0, from).is_empty());
        assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
        assert_eq!(officers(&t, P0), 2);
    }
    // A Scenario that has left and come back is a new object, with every mode to choose.
    cr!("400.7");
    let hand = move_to(&mut t, maru, Zone::Hand(P0)).unwrap();
    move_to(&mut t, hand, Zone::Battlefield);
    assert_eq!(maru_upkeep(&mut t, P0, 2), [0, 1, 2, 3]);
}

#[test]
fn it_doesnt_matter_who_chose_kobayashi_marus_modes() {
    cr!("603.3c", "700.2b", "603.3a");
    ruling!(
        "Kobayashi Maru Scenario",
        "It doesn't matter who has chosen any particular mode. For example, if you have chosen the first three modes and an opponent gains control of that Kobayashi Maru Scenario, they'll be able to choose only the fourth mode. Very clever, Captain."
    );
    let mut t = TestGame::new(2);
    let maru = t.battlefield(P0, MARU);
    for mode in [2, 0, 1] {
        maru_upkeep(&mut t, P0, mode);
        t.resolve_all();
    }
    // P1 gains control of it: they'd rather draw two cards.
    give_control(&mut t, maru, P1);
    let from = t.asked().len();
    choose_modes(&mut t, P1, &[1]);
    let hand = t.hand_size(P1);
    next_upkeep(&mut t, P1);
    assert_eq!(modes_offered(&t, P1, from), [vec![3]], "{}", t.dump_log());
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert!(t.has_lost(P1) && !t.has_lost(P0));
    assert_eq!(t.hand_size(P1), hand);
    // There and back again: P0 chose one, P1 another, and P0 has two left.
    let mut t = TestGame::new(2);
    let maru = t.battlefield(P0, MARU);
    assert_eq!(maru_upkeep(&mut t, P0, 1), [0, 1, 2, 3]);
    t.resolve_all();
    give_control(&mut t, maru, P1);
    assert_eq!(maru_upkeep(&mut t, P1, 2), [0, 2, 3]);
    t.resolve_all();
    assert_eq!((officers(&t, P0), officers(&t, P1)), (0, 2));
    give_control(&mut t, maru, P0);
    assert_eq!(maru_upkeep(&mut t, P0, 0), [0, 3]);
}
