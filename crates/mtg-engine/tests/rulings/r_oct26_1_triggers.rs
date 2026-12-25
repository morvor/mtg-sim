//! Rulings item rulings-oct26-1 — triggered abilities: cast triggers that resolve first,
//! lifelink and "whenever you gain life", intervening "if" clauses, abilities that look back,
//! and Karn, Argent Defender's silence.

use crate::r_oct26_1_common::*;
use crate::r_s01_common::{attack_with, stack_library, supported, tokens};
use crate::r_s02_common::destroy;
use crate::r_s03_common::to_blockers;
use crate::r_s04_common::{add_mana, top_of_stack};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::damage;
use crate::r_s25_common::{abilities_from, cast_new};
use crate::r_s29_common::put_counters;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// ---------------------------------------------------------------------------------------
// "Whenever you cast ...": the ability resolves before the spell, countered or not.
// ---------------------------------------------------------------------------------------

/// P0 controls `card` and casts `spell` at `target`, which makes `card`'s ability trigger:
/// `done` holds once it has resolved, with the spell still on the stack; and also when the
/// spell is countered before the ability resolves.
fn resolves_first(
    card: &str,
    spell: &str,
    target: fn(&mut TestGame) -> Entity,
    done: fn(&TestGame, ObjectId) -> bool,
) {
    supported(card);
    for countered in [false, true] {
        let mut t = TestGame::new(2);
        let source = t.battlefield(P0, card);
        let target = target(&mut t);
        let s = cast_new(&mut t, P0, spell, &[target]);
        t.settle();
        assert_eq!(abilities_from(&t, source).len(), 1, "{card}");
        assert_eq!(abilities_from(&t, source), vec![top_of_stack(&t)]);
        assert!(!done(&t, source), "{card}");
        if countered {
            cast_new(&mut t, P1, "Cancel", &[e(s)]);
            t.resolve();
            assert_eq!(t.zone(s), Zone::Graveyard(P0), "{card}");
            assert_eq!(t.stack_len(), 1, "{card}");
        }
        t.resolve();
        assert!(done(&t, source), "{card}, countered: {countered}");
        if !countered {
            assert_eq!(t.zone(s), Zone::Stack, "{card}");
        }
        assert_eq!(t.stack_len(), usize::from(!countered), "{card}");
    }
}

#[test]
fn cast_triggers_resolve_before_the_spell_even_if_its_countered() {
    cr!("601.2i", "603.3", "608.1");
    ruling!(
        "Danitha, Spear of Agony",
        "Danitha's last ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack."
    );
    resolves_first(
        "Danitha, Spear of Agony",
        "Lightning Bolt",
        |_| Entity::Player(P1),
        |t, danitha| plus1(t, danitha) == 1 && t.life(P1) == 20,
    );
    ruling!(
        "Plan for All Outcomes",
        "The last ability of Plan for All Outcomes resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack."
    );
    resolves_first(
        "Plan for All Outcomes",
        "Lightning Bolt",
        |_| Entity::Player(P1),
        |t, _| jaces(t, P0).len() == 1 && loyalty(t, jaces(t, P0)[0]) == 1 && t.life(P1) == 20,
    );
    ruling!(
        "Vraska, Soul of Stone",
        "Vraska's last ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack."
    );
    resolves_first(
        "Vraska, Soul of Stone",
        "Lightning Bolt",
        |_| Entity::Player(P1),
        |t, _| tokens(t, P0).len() == 1 && t.life(P1) == 20,
    );
    ruling!(
        "Winter, Team Player",
        "Winter's last ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack."
    );
    resolves_first(
        "Winter, Team Player",
        "Lightning Bolt",
        |_| Entity::Player(P1),
        |t, winter| t.pt(winter) == (4, 3) && t.life(P1) == 20,
    );
}

#[test]
fn danitha_counts_each_spell_once() {
    cr!("603.2", "603.2c");
    ruling!(
        "Danitha, Spear of Agony",
        "Danitha's triggered ability triggers only once per spell that targets an opponent or a creature an opponent controls, regardless of how many targets that spell has."
    );
    // Hex: "Destroy six target creatures."
    let mut t = TestGame::new(2);
    let danitha = t.battlefield(P0, "Danitha, Spear of Agony");
    let mut six: Vec<Entity> = (0..5)
        .map(|_| e(t.battlefield(P1, "Grizzly Bears")))
        .collect();
    six.push(e(t.battlefield(P0, "Grizzly Bears")));
    crate::r_s25_common::lands_for_cost(&mut t, P0, "Hex");
    let hex = t.hand(P0, "Hex");
    t.cast(P0, hex).targets(&six).go();
    t.settle();
    assert_eq!(abilities_from(&t, danitha).len(), 1);
    t.resolve_all();
    assert_eq!(plus1(&t, danitha), 1);
    // A spell that targets only your own creature: nothing.
    let mine = t.battlefield(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Giant Growth", &[e(mine)]);
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn plan_for_all_outcomes_doesnt_trigger_the_turn_its_cast() {
    cr!("603.2");
    ruling!(
        "Plan for All Outcomes",
        "The turn you cast Plan for All Outcomes, its second ability won't trigger because you've already cast at least one noncreature spell (Plan for All Outcomes) before it is on the battlefield."
    );
    let mut t = TestGame::new(2);
    cast_new(&mut t, P0, "Plan for All Outcomes", &[]);
    t.answer_targets(P0, &[]);
    t.resolve_all();
    let plan = named(&t, P0, "Plan for All Outcomes")[0];
    cast_new(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    t.settle();
    assert!(abilities_from(&t, plan).is_empty());
    t.resolve_all();
    assert!(jaces(&t, P0).is_empty());
    // On P1's turn, P0's first noncreature spell does, and the second one doesn't.
    t.advance_to(P1, Step::Upkeep);
    for n in [1, 0] {
        cast_new(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
        t.settle();
        assert_eq!(abilities_from(&t, plan).len(), n);
        t.resolve_all();
    }
    assert_eq!(loyalty(&t, jaces(&t, P0)[0]), 1);
    // Put onto the battlefield without being cast, it triggers for the first one that turn.
    let mut t = TestGame::new(2);
    enter(&mut t, P0, "Plan for All Outcomes");
    t.resolve_all();
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(jaces(&t, P0).len(), 1);
}

// ---------------------------------------------------------------------------------------
// "Whenever you gain life": once for each lifelinker, and too late to save the creature.
// ---------------------------------------------------------------------------------------

#[test]
fn each_lifelinker_makes_the_ability_trigger() {
    cr!("510.2", "702.15e", "603.2c");
    ruling!(
        "Lyra, Archangel of Dawn",
        "If more than one creature you control with lifelink deals combat damage at the same time, Lyra's last ability will trigger once for each of those creatures."
    );
    ruling!(
        "Titanbones, Towering Heart",
        "If more than one creature you control with lifelink deals combat damage at the same time, the first triggered ability will trigger once for each of those creatures."
    );
    ruling!(
        "Unflinching Hortimancer",
        "If more than one creature you control with lifelink deals combat damage at the same time, the last ability will trigger once for each of those creatures."
    );
    ruling!(
        "Way of the Mentor",
        "If more than one creature you control with lifelink deals combat damage at the same time, the last ability will trigger once for each of those creatures."
    );
    // The counters each trigger puts on the card itself (Way of the Mentor's go on your
    // planeswalkers).
    for (card, each) in [
        ("Lyra, Archangel of Dawn", 1),
        ("Titanbones, Towering Heart", 2),
        ("Unflinching Hortimancer", 1),
        ("Way of the Mentor", 0),
    ] {
        supported(card);
        let mut t = TestGame::new(2);
        let source = t.battlefield(P0, card);
        let angel = t.battlefield(P0, "Serra Angel");
        let walker = t.battlefield(P0, "The Theorist, Jace Beleren");
        let hawk = t.battlefield(P0, "Healer's Hawk");
        let child = t.battlefield(P0, "Child of Night");
        attack_with(
            &mut t,
            &[(hawk, Entity::Player(P1)), (child, Entity::Player(P1))],
        );
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        assert_eq!(t.life(P0), 23, "{card}");
        assert_eq!(abilities_from(&t, source).len(), 2, "{card}");
        t.resolve_all();
        assert_eq!(plus1(&t, source), 2 * each, "{card}");
        // "put a +1/+1 counter on each Angel you control"
        let lyra = card.starts_with("Lyra");
        assert_eq!(plus1(&t, angel), if lyra { 2 } else { 0 }, "{card}");
        // "put a loyalty counter on each planeswalker you control"
        let mentor = card == "Way of the Mentor";
        assert_eq!(loyalty(&t, walker), if mentor { 5 } else { 3 }, "{card}");
    }
}

#[test]
fn the_counter_comes_too_late_for_a_creature_dealt_lethal_damage() {
    cr!("704.3", "704.5g", "603.3");
    ruling!(
        "Lyra, Archangel of Dawn",
        "If an Angel you control is dealt lethal damage at the same time that you gain life, it won't receive a counter from Lyra's ability in time to save it."
    );
    ruling!(
        "Titanbones, Towering Heart",
        "If Titanbones is dealt lethal damage at the same time that you gain life, he won't receive a counter from his ability in time to save him."
    );
    ruling!(
        "Unflinching Hortimancer",
        "If Unflinching Hortimancer is dealt lethal damage at the same time that you gain life, it won't receive a counter from its ability in time to save it."
    );
    // `victim` blocks a creature that deals it exactly lethal damage while Child of Night
    // (lifelink) blocks another: the life and the damage come at once.
    for (card, victim, attacker) in [
        // Serra Angel (4/4) against a 4/4 (Lyra watches).
        ("Lyra, Archangel of Dawn", "Serra Angel", "Rumbling Baloth"),
        // Titanbones (4/3) against Hill Giant.
        (
            "Titanbones, Towering Heart",
            "Titanbones, Towering Heart",
            "Hill Giant",
        ),
        // The Hortimancer (2/1).
        (
            "Unflinching Hortimancer",
            "Unflinching Hortimancer",
            "Eager Cadet",
        ),
    ] {
        let mut t = TestGame::new(2);
        let source = t.battlefield(P0, card);
        let victim = if victim == card {
            source
        } else {
            t.battlefield(P0, victim)
        };
        let child = t.battlefield(P0, "Child of Night");
        let big = t.battlefield(P1, attacker);
        let small = t.battlefield(P1, "Memnite");
        t.set_step(P1, Step::PrecombatMain);
        to_blockers(
            &mut t,
            &[(big, Entity::Player(P0)), (small, Entity::Player(P0))],
            &[(victim, big), (child, small)],
        );
        t.advance_to(P1, Step::CombatDamage);
        assert_eq!(t.life(P0), 22, "{card}");
        t.settle();
        assert!(!t.on_battlefield(victim), "{card}");
        // The ability triggered all the same.
        assert_eq!(abilities_from(&t, source).len(), 1, "{card}");
        t.resolve_all();
        assert!(!t.on_battlefield(victim), "{card}");
        if victim != source {
            assert_eq!(plus1(&t, source), 1);
        }
        // Life gained earlier does save it: with the counter already there, the same damage
        // isn't lethal.
        let mut t = TestGame::new(2);
        let source = t.battlefield(P0, card);
        let victim = if source_is_victim(card) {
            source
        } else {
            t.battlefield(P0, "Serra Angel")
        };
        t.g.gain_life(P0, 1);
        t.g.flush_events();
        t.resolve_all();
        let hitter = t.battlefield(P1, attacker);
        let n = t.pt(hitter).0;
        damage(&mut t, hitter, n, victim);
        assert!(t.on_battlefield(victim), "{card}");
    }
}

fn source_is_victim(card: &str) -> bool {
    !card.starts_with("Lyra")
}

// ---------------------------------------------------------------------------------------
// Life gained this turn: Enlightened Confidant, Ob Nixilis, Germinate Recruits.
// ---------------------------------------------------------------------------------------

/// `p` gains `n` life outside of any spell, and what that triggers resolves.
fn gain(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.gain_life(p, n);
    t.g.flush_events();
    t.resolve_all();
}

/// P0 surveils `card` (their top card) into the graveyard with Enlightened Confidant.
fn into_graveyard(t: &mut TestGame, card: ObjectId) {
    t.answer(P0, DecisionKind::Surveil, Answer::Split(vec![], vec![card]));
}

#[test]
fn enlightened_confidant_checks_as_it_would_trigger_and_counts_as_it_resolves() {
    cr!("603.2b", "603.4", "608.2h");
    ruling!(
        "Enlightened Confidant",
        "Enlightened Confidant's ability checks at the moment it would trigger to see if you gained life this turn. If you didn't, the ability won't trigger at all. Once your end step begins, it's too late to gain life in order to cause this ability to trigger. However, the last part of the ability will check how much life you've gained as the ability resolves"
    );
    supported("Enlightened Confidant");
    // No life gained: no trigger, and gaining life in the end step doesn't help.
    let mut t = TestGame::new(2);
    let confidant = t.battlefield(P0, "Enlightened Confidant");
    t.advance_to(P0, Step::End);
    t.settle();
    assert!(abilities_from(&t, confidant).is_empty());
    t.g.gain_life(P0, 5);
    t.g.flush_events();
    t.settle();
    assert!(abilities_from(&t, confidant).is_empty());
    // 1 life gained before the end step: it triggers. The top card is a Hill Giant (mana value
    // 4), which goes to the hand only if 4 life has been gained as the ability resolves.
    for more in [0, 2, 3] {
        let mut t = TestGame::new(2);
        let confidant = t.battlefield(P0, "Enlightened Confidant");
        let giant = t.library_top(P0, "Hill Giant");
        gain(&mut t, P0, 1);
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(abilities_from(&t, confidant).len(), 1);
        t.g.gain_life(P0, more);
        into_graveyard(&mut t, giant);
        t.resolve_all();
        let zone = if more == 3 {
            Zone::Hand(P0)
        } else {
            Zone::Graveyard(P0)
        };
        assert_eq!(t.zone(giant), zone, "{more} more life");
    }
}

#[test]
fn x_is_0_in_the_mana_value_enlightened_confidant_checks() {
    cr!("202.3e", "107.3g");
    ruling!(
        "Enlightened Confidant",
        "If a card in your graveyard has an X in its mana cost, X is 0 for the purpose of determining its mana value."
    );
    // Shivan Devastator ({X}{R}): mana value 1, with 1 life gained.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Enlightened Confidant");
    let devastator = t.library_top(P0, "Shivan Devastator");
    gain(&mut t, P0, 1);
    t.advance_to(P0, Step::End);
    into_graveyard(&mut t, devastator);
    t.resolve_all();
    assert_eq!(t.zone(devastator), Zone::Hand(P0));
}

#[test]
fn ob_nixilis_counts_life_gained_whatever_was_lost() {
    cr!("603.4");
    ruling!(
        "Ob Nixilis, the Ascended",
        "The last ability of Ob Nixilis will trigger if you gained any amount of life this turn, even if you also lost life during the same turn. For example, if you gained 2 life this turn but also lost 4 life, you will still create an Angel token."
    );
    supported("Ob Nixilis, the Ascended");
    for (gained, made) in [(2, 1), (0, 0)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Ob Nixilis, the Ascended");
        if gained > 0 {
            gain(&mut t, P0, gained);
        }
        t.g.lose_life(P0, 4);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.life(P0), 16 + gained as i32);
        assert_eq!(tokens(&t, P0).len(), made);
        for a in tokens(&t, P0) {
            assert_eq!(t.pt(a), (4, 4));
            assert!(t.obj(a).chars.has_subtype("Angel"));
        }
    }
}

#[test]
fn germinate_recruits_ignores_life_lost() {
    cr!("608.2h", "608.2i");
    ruling!(
        "Germinate Recruits",
        "Germinate Recruits counts the total amount of life gained without taking into account any life you lost during that turn. For example, if you lost 3 life and gained 3 life earlier in the turn, you'll create three tokens."
    );
    supported("Germinate Recruits");
    let mut t = TestGame::new(2);
    t.g.lose_life(P0, 3);
    gain(&mut t, P0, 2);
    gain(&mut t, P0, 1);
    gain(&mut t, P1, 5);
    assert_eq!(t.life(P0), 20);
    cast_resolve(&mut t, P0, "Germinate Recruits", &[]);
    let cadets = named(&t, P0, "Cadet");
    assert_eq!(cadets.len(), 3);
    for c in cadets {
        assert_eq!(t.pt(c), (2, 2));
        assert!(t.obj(c).chars.colors.is_colorless());
        assert!(t.obj(c).chars.has_subtype("Wizard") && t.obj(c).chars.has_subtype("Soldier"));
    }
}

// ---------------------------------------------------------------------------------------
// Lands entering: Roiling Canopy, Koth, Vraska; attacks: Jiang Yanggu.
// ---------------------------------------------------------------------------------------

/// P0 with Roiling Canopy, `n` Forests and Grizzly Bears (the only creature).
fn canopy(n: usize) -> (TestGame, ObjectId, Vec<ObjectId>, ObjectId) {
    supported("Roiling Canopy");
    let mut t = TestGame::new(2);
    let canopy = t.battlefield(P0, "Roiling Canopy");
    let forests = t.lands(P0, "Forest", n);
    let bears = t.battlefield(P0, "Grizzly Bears");
    (t, canopy, forests, bears)
}

#[test]
fn roiling_canopy_needs_five_other_forests_twice() {
    cr!("603.4");
    ruling!(
        "Roiling Canopy",
        "(1) the ability won't trigger at all unless, at the time a Forest enters under your control, you control five or more Forests other than that new one, and (2) the ability will do nothing if you control fewer than five Forests other than that new one by the time it resolves."
    );
    // Four others: no trigger (even if a fifth comes before anything would resolve:
    // `r_oct26_1_review::roiling_canopy_doesnt_trigger_for_the_fifth_forest`).
    let (mut t, canopy_, _, bears) = canopy(4);
    enter(&mut t, P0, "Forest");
    assert!(abilities_from(&t, canopy_).is_empty());
    assert_eq!(t.pt(bears), (2, 2));
    // Five others.
    let (mut t, canopy_, _, bears) = canopy(5);
    enter(&mut t, P0, "Forest");
    assert_eq!(abilities_from(&t, canopy_).len(), 1);
    t.resolve_all();
    assert_eq!(t.pt(bears), (5, 5));
    // Five others as it triggers, four as it resolves.
    let (mut t, canopy_, forests, bears) = canopy(5);
    enter(&mut t, P0, "Forest");
    assert_eq!(abilities_from(&t, canopy_).len(), 1);
    destroy(&mut t, forests[0]);
    t.resolve_all();
    assert_eq!(t.pt(bears), (2, 2));
}

#[test]
fn roiling_canopy_counts_which_forest_left() {
    cr!("603.4", "608.2h");
    interp!("other-than-trigger-object");
    ruling!(
        "Roiling Canopy",
        "If it was, Roiling Canopy's count isn't affected; if it wasn't, Roiling Canopy's count goes down by one."
    );
    for entering_leaves in [true, false] {
        let (mut t, canopy_, forests, bears) = canopy(5);
        let new = enter(&mut t, P0, "Forest");
        assert_eq!(abilities_from(&t, canopy_).len(), 1);
        destroy(&mut t, if entering_leaves { new } else { forests[0] });
        assert_eq!(named(&t, P0, "Forest").len(), 5);
        t.resolve_all();
        let pt = if entering_leaves { (5, 5) } else { (2, 2) };
        assert_eq!(t.pt(bears), pt);
    }
}

#[test]
fn roiling_canopy_counts_the_forests_that_entered_together() {
    cr!("603.2c", "603.4", "603.6a");
    ruling!(
        "Roiling Canopy",
        "If multiple Forests enter under your control at the same time, Roiling Canopy's second ability could trigger that many times. Each ability takes into consideration the other Forests that entered at the same time as the one that caused it to trigger."
    );
    // Planar Birth: "Return all basic land cards from all graveyards to the battlefield tapped
    // under their owners' control." Three Forests join three: each sees five others.
    for (there, triggers) in [(3, 3), (2, 0)] {
        let (mut t, canopy_, _, bears) = canopy(there);
        for _ in 0..3 {
            t.graveyard(P0, "Forest");
        }
        cast_new(&mut t, P0, "Planar Birth", &[]);
        t.resolve();
        assert_eq!(named(&t, P0, "Forest").len(), there + 3);
        assert_eq!(abilities_from(&t, canopy_).len(), triggers);
        t.resolve_all();
        let n = 2 + 3 * triggers as i32;
        assert_eq!(t.pt(bears), (n, n));
    }
}

#[test]
fn koths_two_abilities_go_on_the_stack_in_the_order_chosen() {
    cr!("603.3b");
    ruling!(
        "Koth of the Homestead",
        "When a Plains you control enters, both of Koth's abilities will trigger. In that case, Koth's controller determines what order those abilities are placed on the stack."
    );
    supported("Koth of the Homestead");
    for gain_first in [true, false] {
        let mut t = TestGame::new(2);
        let koth = t.battlefield(P0, "Koth of the Homestead");
        t.answer(
            P0,
            DecisionKind::Order,
            Answer::Indices(if gain_first { vec![1, 0] } else { vec![0, 1] }),
        );
        t.answer_targets(P0, &[e(koth)]);
        let from = t.asked().len();
        enter(&mut t, P0, "Plains");
        assert_eq!(abilities_from(&t, koth).len(), 2);
        assert!(t.asked()[from..].iter().any(
            |(p, d)| *p == P0 && matches!(d, Decision::Order { items, .. } if items.len() == 2)
        ));
        t.resolve();
        // One has resolved: which one was P0's choice.
        let life_first = t.life(P0) == 21;
        assert_ne!(life_first, plus1(&t, koth) == 1);
        assert_eq!(life_first, gain_first);
        t.resolve();
        assert_eq!((t.life(P0), plus1(&t, koth)), (21, 1));
    }
    // Another land: only the landfall ability.
    let mut t = TestGame::new(2);
    let koth = t.battlefield(P0, "Koth of the Homestead");
    enter(&mut t, P0, "Island");
    assert_eq!(abilities_from(&t, koth).len(), 1);
}

#[test]
fn vraska_the_cutting_glare_checks_her_lands_twice() {
    cr!("603.4");
    ruling!(
        "Vraska, the Cutting Glare",
        "Vraska's last ability checks at the moment it would trigger to see if you control six or more lands. If you don't, the ability won't trigger at all. If it does trigger, the ability will check again as it tries to resolve. If you don't control six or more lands at that time, the ability won't resolve and its effect won't happen."
    );
    supported("Vraska, the Cutting Glare");
    // (lands as she enters, lands as the ability resolves)
    for (first, then) in [(5, 6), (6, 5), (6, 6)] {
        let mut t = TestGame::new(2);
        let lands = t.lands(P0, "Forest", first);
        let giant = t.battlefield(P1, "Hill Giant");
        t.answer_targets(P0, &[e(giant)]);
        let vraska = enter(&mut t, P0, "Vraska, the Cutting Glare");
        assert_eq!(abilities_from(&t, vraska).len(), usize::from(first >= 6));
        if then < first {
            destroy(&mut t, lands[0]);
        } else if then > first {
            enter(&mut t, P0, "Forest");
        }
        t.resolve_all();
        let works = first >= 6 && then >= 6;
        assert_eq!(t.on_battlefield(giant), !works, "{first}, {then}");
        // "They create a Treasure token."
        assert_eq!(tokens(&t, P1).len(), usize::from(works), "{first}, {then}");
        assert!(tokens(&t, P0).is_empty());
    }
}

#[test]
fn jiang_yanggu_counts_the_attackers_of_each_player_alone() {
    cr!("508.1b", "506.6");
    ruling!(
        "Jiang Yanggu, Alone",
        "A creature attacks a player alone if no other creatures are declared as attackers attacking that player. It doesn't matter if other creatures are declared as attackers attacking planeswalkers that player controls, battles they protect, or other players."
    );
    supported("Jiang Yanggu, Alone");
    // (what each of the three Bears attacks, how many trigger): 0 is P1, 1 P1's
    // planeswalker, 2 P2, 3 a battle P1 protects.
    for (attacks, triggers) in [
        (vec![0], 1),
        (vec![0, 0], 0),
        (vec![0, 1], 1),
        (vec![0, 3], 1),
        (vec![0, 2], 2),
        (vec![0, 0, 2], 1),
        (vec![1, 1], 0),
        (vec![1], 0),
        (vec![0, 1, 3], 1),
    ] {
        let mut t = TestGame::new(3);
        let yanggu = t.battlefield(P0, "Jiang Yanggu, Alone");
        let walker = t.battlefield(P1, "The Theorist, Jace Beleren");
        t.answer(
            P0,
            DecisionKind::Entities,
            Answer::Entities(vec![Entity::Player(P1)]),
        );
        let siege = enter(&mut t, P0, "Invasion of Zendikar");
        t.resolve_all();
        t.clear_answers();
        assert_eq!(mtg_engine::battle::protector(&t.g, siege), Some(P1));
        let at = [Entity::Player(P1), e(walker), Entity::Player(P2), e(siege)];
        let bears: Vec<ObjectId> = attacks
            .iter()
            .map(|_| t.battlefield(P0, "Grizzly Bears"))
            .collect();
        let decl: Vec<(ObjectId, Entity)> = bears
            .iter()
            .zip(&attacks)
            .map(|(b, a)| (*b, at[*a]))
            .collect();
        attack_with(&mut t, &decl);
        assert_eq!(abilities_from(&t, yanggu).len(), triggers, "{attacks:?}");
    }
    // The ability: discard, draw, then a counter for each card discarded this turn.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Jiang Yanggu, Alone");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.hand(P0, "Hill Giant");
    attack_with(&mut t, &[(bears, Entity::Player(P1))]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Hill Giant"));
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(plus1(&t, bears), 1);
}

// ---------------------------------------------------------------------------------------
// Creatures that die: Avacyn, Graft Surgeon, Gardenize.
// ---------------------------------------------------------------------------------------

#[test]
fn avacyn_returns_everything_that_died_with_her() {
    cr!("603.10a", "603.7");
    ruling!(
        "Avacyn, Angel of Horror",
        "If Avacyn dies at the same time as another nontoken creature, her ability will trigger for each of them."
    );
    supported("Avacyn, Angel of Horror");
    let mut t = TestGame::new(2);
    let avacyn = t.battlefield(P0, "Avacyn, Angel of Horror");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Hill Giant");
    let token = crate::r_s02_common::create_token(&mut t, P0, "Goblin");
    cast_new(&mut t, P0, "Wrath of God", &[]);
    t.resolve();
    assert!([avacyn, bears, theirs]
        .iter()
        .all(|c| !t.on_battlefield(*c)));
    assert!(!t.on_battlefield(token));
    assert_eq!(abilities_from(&t, avacyn).len(), 2);
    t.resolve_all();
    assert!(!t.on_battlefield(avacyn));
    // They return at the beginning of the next end step.
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(avacyn) && t.on_battlefield(bears));
    assert_eq!(t.obj_now(bears).controller, P0);
    assert!(!t.on_battlefield(theirs));
}

/// Graft Surgeon on the battlefield with the given counters (none of its own), and a
/// Hill Giant P0 also controls.
fn surgeon(kinds: &[(&str, u32)]) -> (TestGame, ObjectId, ObjectId) {
    supported("Graft Surgeon");
    let mut t = TestGame::new(2);
    let surgeon = t.battlefield(P0, "Graft Surgeon");
    let giant = t.battlefield(P0, "Hill Giant");
    for (k, n) in kinds {
        put_counters(&mut t, surgeon, k, *n);
    }
    t.answer_targets(P0, &[e(giant)]);
    (t, surgeon, giant)
}

#[test]
fn graft_surgeon_puts_all_its_kinds_of_counters() {
    cr!("122.8", "603.10a");
    ruling!(
        "Graft Surgeon",
        "Graft Surgeon's second ability puts all counters that were on Graft Surgeon onto the target creature, not just its +1/+1 counters."
    );
    ruling!(
        "Graft Surgeon",
        "Graft Surgeon's second ability doesn't cause you to move counters from Graft Surgeon onto the target creature. Rather, you put the same number of each kind of counter Graft Surgeon had when it died onto the target creature."
    );
    let (mut t, s, giant) = surgeon(&[(counters::PLUS1, 2), ("charge", 3), ("flying", 1)]);
    destroy(&mut t, s);
    assert_eq!(abilities_from(&t, s).len(), 1);
    t.resolve_all();
    assert_eq!(plus1(&t, giant), 2);
    assert_eq!(t.counters(giant, "charge"), 3);
    assert_eq!(t.counters(giant, "flying"), 1);
    // They're put, not moved: Doubling Season ("If an effect would put one or more counters on
    // a permanent you control, it puts twice that many") doubles them, and the card in the
    // graveyard had none to take away.
    let (mut t, s, giant) = surgeon(&[(counters::PLUS1, 2), ("charge", 1)]);
    destroy(&mut t, s);
    t.battlefield(P0, "Doubling Season");
    assert_eq!(plus1(&t, s), 0);
    // Exiled before the ability resolves, it doesn't matter.
    move_to(&mut t, s, Zone::Exile);
    t.resolve_all();
    assert_eq!(plus1(&t, giant), 4);
    assert_eq!(t.counters(giant, "charge"), 2);
}

#[test]
fn graft_surgeon_puts_its_minus_counters_too() {
    cr!("122.8", "704.5f", "704.5q", "603.10a");
    ruling!(
        "Graft Surgeon",
        "If Graft Surgeon has -1/-1 counters on it when it dies, that ability will include those as well. This may result in the recipient of the counters dying."
    );
    ruling!(
        "Graft Surgeon",
        "If enough -1/-1 counters are put on Graft Surgeon at the same time to make its toughness 0 or less, its second ability will see all of the +1/+1 counters it had when it died as well as the -1/-1 counters it had"
    );
    // One -1/-1 counter, and destroyed: a 1/1 of P0's gets it and dies.
    let (mut t, s, _) = surgeon(&[(counters::MINUS1, 1)]);
    t.clear_answers();
    let elf = t.battlefield(P0, "Llanowar Elves");
    t.answer_targets(P0, &[e(elf)]);
    destroy(&mut t, s);
    t.resolve_all();
    assert!(!t.on_battlefield(elf));
    // It enters with its +1/+1 counter and four -1/-1 counters are put on it at once: it dies
    // with both kinds, and the target gets one of the first and four of the second.
    let mut t = TestGame::new(2);
    let s = enter(&mut t, P0, "Graft Surgeon");
    assert_eq!(plus1(&t, s), 1);
    // Colossal Dreadmaw, 6/6.
    let big = t.battlefield(P0, "Colossal Dreadmaw");
    t.answer_targets(P0, &[e(big)]);
    t.g.add_counters(e(s), counters::MINUS1, 4, None);
    t.g.flush_events();
    t.settle();
    assert!(!t.on_battlefield(s));
    assert_eq!(abilities_from(&t, s).len(), 1);
    // Look before state-based actions are checked.
    t.g.resolve_top();
    assert_eq!(plus1(&t, big), 1);
    assert_eq!(t.counters(big, counters::MINUS1), 4);
    t.settle();
    // Then a +1/+1 and a -1/-1 counter are removed as a state-based action.
    assert_eq!(plus1(&t, big), 0);
    assert_eq!(t.counters(big, counters::MINUS1), 3);
    assert_eq!(t.pt(big), (3, 3));
}

#[test]
fn graft_surgeon_and_the_ozolith_both_get_the_counters() {
    cr!("122.8", "603.10a");
    ruling!(
        "Graft Surgeon",
        "if you control The Ozolith (a card from the Ikoria: Lair of Behemoths set) when Graft Surgeon dies, you'll put the appropriate number of each kind of counter onto both The Ozolith and the target creature."
    );
    let (mut t, s, giant) = surgeon(&[(counters::PLUS1, 2), ("charge", 1)]);
    let ozolith = t.battlefield(P0, "The Ozolith");
    destroy(&mut t, s);
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    for id in [ozolith, giant] {
        assert_eq!(plus1(&t, id), 2);
        assert_eq!(t.counters(id, "charge"), 1);
    }
}

#[test]
fn gardenize_uses_its_last_counters() {
    cr!("603.2b", "608.2h", "113.7a");
    ruling!(
        "Gardenize",
        "If Gardenize is no longer on the battlefield at the time its last ability resolves, use the number of counters it had on it the last time it was on the battlefield to determine the amount of {G} to add."
    );
    supported("Gardenize");
    let mut t = TestGame::new(2);
    let gardenize = t.battlefield(P0, "Gardenize");
    for _ in 0..3 {
        let b = t.battlefield(P0, "Grizzly Bears");
        destroy(&mut t, b);
        t.resolve_all();
    }
    assert_eq!(t.counters(gardenize, "charge"), 3);
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!(abilities_from(&t, gardenize).len(), 1);
    // One more counter in response, then it's destroyed.
    let b = t.battlefield(P0, "Grizzly Bears");
    destroy(&mut t, b);
    t.resolve();
    assert_eq!(t.counters(gardenize, "charge"), 4);
    destroy(&mut t, gardenize);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.resolve();
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::G), 4);
}

// ---------------------------------------------------------------------------------------
// Karn, Argent Defender.
// ---------------------------------------------------------------------------------------

#[test]
fn karn_silences_what_enters_with_him() {
    cr!("603.6a");
    ruling!(
        "Karn, Argent Defender",
        "If Karn, Argent Defender and another artifact or creature enter the battlefield at the same time, neither one will cause triggered abilities to trigger when they enter the battlefield."
    );
    supported("Karn, Argent Defender");
    // Soul Warden (another creature enters) and, entering with Karn, Elvish Visionary (a
    // creature) or Ichor Wellspring (an artifact), which draw a card when they enter.
    // Without Karn (with Memnite instead) all of them trigger.
    for (other, triggers) in [("Elvish Visionary", 3), ("Ichor Wellspring", 2)] {
        let mut t = TestGame::new(2);
        let warden = t.battlefield(P1, "Soul Warden");
        let ids = crate::r_s24_common::enter_together(
            &mut t,
            &[(P0, "Karn, Argent Defender"), (P0, other)],
        );
        t.settle();
        assert!(ids.iter().all(|i| t.on_battlefield(*i)));
        assert_eq!(t.stack_len(), 0, "{other}");
        assert!(abilities_from(&t, warden).is_empty());
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Soul Warden");
        crate::r_s24_common::enter_together(&mut t, &[(P0, "Memnite"), (P0, other)]);
        t.settle();
        assert_eq!(t.stack_len(), triggers, "{other}");
    }
}

#[test]
fn karn_leaves_replacement_effects_alone() {
    cr!("614.1c", "614.1d", "603.6d");
    ruling!(
        "Karn, Argent Defender",
        "Replacement effects, such as a permanent entering the battlefield tapped or with counters on it, are unaffected. Abilities that apply \"as [this permanent] enters\" are replacement effects."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Karn, Argent Defender");
    // Enters with a counter; as it enters, choose a creature type; enters tapped.
    let surgeon = enter(&mut t, P0, "Graft Surgeon");
    assert_eq!(plus1(&t, surgeon), 1);
    crate::r_s24_common::choose_creature_type(&mut t, P0, "Elf");
    let automaton = enter(&mut t, P0, "Adaptive Automaton");
    assert!(t.obj(automaton).chars.has_subtype("Elf"));
    let door = enter(&mut t, P0, "Door to Nothingness");
    assert!(t.obj(door).tapped);
}

#[test]
fn karn_stops_triggers_that_dont_mention_artifacts_or_creatures() {
    cr!("603.2", "603.6a");
    ruling!(
        "Karn, Argent Defender",
        "The trigger event doesn't have to specify artifacts or creatures entering the battlefield. For example, Tireless Tracker has an ability that says \"Whenever a land you control enters, investigate.\" If an artifact land or creature land you control enters, that ability won't trigger."
    );
    let mut t = TestGame::new(2);
    let karn = t.battlefield(P0, "Karn, Argent Defender");
    let tracker = t.battlefield(P0, "Tireless Tracker");
    for (land, n) in [("Seat of the Synod", 0), ("Dryad Arbor", 0), ("Forest", 1)] {
        enter(&mut t, P0, land);
        assert_eq!(abilities_from(&t, tracker).len(), n, "{land}");
        t.resolve_all();
    }
    // Without Karn, artifact lands and creature lands make it trigger too.
    move_to(&mut t, karn, Zone::Exile);
    for land in ["Seat of the Synod", "Dryad Arbor"] {
        enter(&mut t, P0, land);
        assert_eq!(abilities_from(&t, tracker).len(), 1, "{land}");
        t.resolve_all();
    }
}

// ---------------------------------------------------------------------------------------
// Scrying and surveilling; Fblthp; split second.
// ---------------------------------------------------------------------------------------

#[test]
fn profts_ability_comes_after_the_scry_or_surveil() {
    cr!("603.3", "701.22d", "701.25d");
    ruling!(
        "Proft, Consulting Detective",
        "Proft's ability goes on the stack after you finish scrying or surveilling, meaning that you've already looked at and moved those cards before choosing whether to pay {2}."
    );
    supported("Proft, Consulting Detective");
    // Opt: "Scry 1. Draw a card." Your Fate Ends Here: "... Surveil 1."
    for surveil in [false, true] {
        let mut t = TestGame::new(2);
        let proft = t.battlefield(P0, "Proft, Consulting Detective");
        let giant = t.battlefield(P1, "Hill Giant");
        let lib = stack_library(&mut t, P0, &["Memnite", "Ornithopter", "Shock"]);
        if surveil {
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![], vec![lib[0]]),
            );
            cast_new(&mut t, P0, "Your Fate Ends Here", &[e(giant)]);
        } else {
            t.answer(P0, DecisionKind::Scry, Answer::Split(vec![], vec![lib[0]]));
            cast_new(&mut t, P0, "Opt", &[]);
        }
        t.settle();
        assert!(abilities_from(&t, proft).is_empty());
        let from = t.asked().len();
        t.resolve();
        // The card has been moved, the ability is on the stack, and P0 hasn't been asked
        // about paying.
        if surveil {
            assert_eq!(t.zone(lib[0]), Zone::Graveyard(P0));
        } else {
            assert_eq!(t.g.player(P0).library.first(), Some(&t.g.current(lib[0])));
            // Then Opt's draw, before the ability.
            assert_eq!(t.zone(lib[1]), Zone::Hand(P0));
        }
        assert_eq!(abilities_from(&t, proft).len(), 1);
        assert!(t.asked()[from..]
            .iter()
            .all(|(_, d)| !matches!(d, Decision::YesNo { .. })));
        add_mana(&mut t, P0, ManaType::C, 2);
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(plus1(&t, proft), 1);
        let drawn = if surveil { lib[1] } else { lib[2] };
        assert_eq!(t.zone(drawn), Zone::Hand(P0));
    }
}

#[test]
fn desperate_futurescribe_puts_one_counter() {
    cr!("603.2b", "608.2c");
    ruling!(
        "Desperate Futurescribe",
        "If you have both scried and surveilled this turn, you will still put only one +1/+1 counter on that creature."
    );
    supported("Desperate Futurescribe");
    for (scried, surveilled) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Desperate Futurescribe");
        let bears = t.battlefield(P0, "Grizzly Bears");
        if scried {
            cast_resolve(&mut t, P0, "Opt", &[]);
        }
        if surveilled {
            crate::r_p030_common::surveil(&mut t, P0, 1);
        }
        t.answer_targets(P0, &[e(bears)]);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.resolve_all();
        assert_eq!(plus1(&t, bears), u32::from(scried || surveilled));
        assert_eq!(t.pt(bears), (3, 3));
    }
}

#[test]
fn fblthp_wins_before_the_empty_library_is_checked() {
    cr!("704.5b", "704.3", "104.2b", "121.4");
    ruling!(
        "Fblthp, Impossibly Lost",
        "Since Fblthp's ability causes you to win the game while that ability is still resolving, this happens before those state-based actions would be checked and performed. Notably, drawing cards from an empty library at any other time while Fblthp is on the battlefield will still cause you to lose the game."
    );
    supported("Fblthp, Impossibly Lost");
    let trim = |t: &mut TestGame, keep: usize| {
        while t.library_size(P0) > keep {
            let top = *t.g.player(P0).library.last().unwrap();
            t.g.move_object(
                top,
                Zone::Exile,
                mtg_engine::events::MoveCause::Effect,
                None,
            );
        }
        t.g.flush_events();
    };
    // Libraries of 0, 1, 2 and 3 cards as two are drawn.
    for (cards, wins) in [(0, true), (1, true), (2, true), (3, false)] {
        let mut t = TestGame::new(2);
        let fblthp = t.battlefield(P0, "Fblthp, Impossibly Lost");
        trim(&mut t, cards);
        attack_with(&mut t, &[(fblthp, Entity::Player(P1))]);
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        assert_eq!(abilities_from(&t, fblthp).len(), 1);
        t.resolve_all();
        assert_eq!(t.g.player(P0).has_won, wins, "{cards} cards");
        assert!(!t.has_lost(P0), "{cards} cards");
        if !wins {
            assert_eq!(t.library_size(P0), 2); // the card left and Fblthp
            assert!(!t.on_battlefield(fblthp));
        }
    }
    // Drawing from an empty library otherwise, with Fblthp there.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Fblthp, Impossibly Lost");
    trim(&mut t, 0);
    t.g.draw_cards(P0, 1);
    t.settle();
    assert!(t.has_lost(P0));
}

#[test]
fn split_second_from_samut_doesnt_stop_triggered_abilities() {
    cr!("702.61a", "702.61b");
    ruling!(
        "Samut, Tyrant of Naktamun",
        "Split second doesn't stop triggered abilities from triggering. If one does, its controller puts it on the stack and chooses targets for it, if any. Those abilities will resolve as normal."
    );
    supported("Samut, Tyrant of Naktamun");
    // Bothersome Quasit: "Whenever you cast a noncreature spell, goad target creature an
    // opponent controls." Eidolon of the Great Revel: "Whenever a player casts a spell with mana
    // value 3 or less, this creature deals 2 damage to that player." (P1's.)
    supported("Bothersome Quasit");
    supported("Eidolon of the Great Revel");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Samut, Tyrant of Naktamun");
    let quasit = t.battlefield(P0, "Bothersome Quasit");
    let eidolon = t.battlefield(P1, "Eidolon of the Great Revel");
    let giant = t.battlefield(P1, "Hill Giant");
    let shock = t.hand(P1, "Shock");
    t.lands(P1, "Mountain", 1);
    assert!(crate::r_s21_common::castable(&mut t, P1, shock));
    let bolt = cast_new(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    t.answer_targets(P0, &[e(giant)]);
    t.settle();
    assert!(!crate::r_s21_common::castable(&mut t, P1, shock));
    assert_eq!(abilities_from(&t, quasit).len(), 1);
    assert_eq!(abilities_from(&t, eidolon).len(), 1);
    let goad = abilities_from(&t, quasit)[0];
    assert_eq!(crate::r_s25_common::targets_of(&t, goad), vec![e(giant)]);
    t.resolve();
    t.resolve();
    assert_eq!(t.life(P0), 18);
    assert!(!t.obj(giant).goaded_by.is_empty());
    assert_eq!(t.zone(bolt), Zone::Stack);
    assert!(!crate::r_s21_common::castable(&mut t, P1, shock));
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert!(crate::r_s21_common::castable(&mut t, P1, shock));
}
