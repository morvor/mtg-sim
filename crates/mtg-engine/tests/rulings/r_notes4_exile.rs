//! Notes on cards of Mystery Booster Commander Edition and the Star Trek sets (item
//! rulings-notes-4): playing cards from exile, and casting copies of exiled cards.

use crate::r_notes1_common::*;
use crate::r_p144_common::{next_upkeep, run_cases, to_main, Case, Exiled};
use crate::r_s01_common::{stack_library, supported};
use crate::r_s02_common::can_play_land;
use crate::r_s05_common::{move_to, tokens_with_subtype};
use crate::r_s06_common::activate_containing;
use crate::r_s07_common::cast_methods;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// Casting a spell for an alternative cost another object's ability offers.
const OFFERED: CastMethod =
    CastMethod::Alternative(mtg_engine::kw::offered_costs::OFFERED_ALT_COST);

fn castable(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    !cast_methods(t, p, card).is_empty()
}

fn treasures(t: &TestGame) -> usize {
    tokens_with_subtype(t, P0, "Treasure").len()
}

/// P1 has Lightning Bolt (on P0) on the stack.
fn bolt_waits(t: &mut TestGame) {
    cast_rich(t, P1, "Lightning Bolt", &[P0.into()]);
}

// --- Dragon's Smile -------------------------------------------------------------------------------

const SMILE: &str = "Dragon's Smile";

/// Dragon's Smile (P0's) has dealt 4 combat damage to P1, whose top four cards were `cards`.
fn smile(cards: &[&str; 4]) -> (TestGame, ObjectId, Vec<ObjectId>) {
    supported(SMILE);
    let mut t = TestGame::new(2);
    let ship = t.battlefield(P0, SMILE);
    let top = stack_library(&mut t, P1, cards);
    let crew = t.battlefield(P0, "Hill Giant");
    t.answer_choose(P0, &[e(crew)]);
    activate_containing(&mut t, P0, ship, "Crew").unwrap();
    t.resolve_all();
    t.attack(&[(ship, P1.into())], &[]);
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    assert!(top.iter().all(|c| t.zone(*c) == Zone::Exile));
    (t, ship, top)
}

#[test]
fn cards_dragons_smile_exiled_are_played_at_their_usual_times_and_paid_for() {
    cr!("305.1", "305.2", "307.1", "118.9", "118.9a", "118.9d", "601.2f");
    release_note!("Dragon's Smile", "170719b6");
    let cards = ["Island", "Lava Spike", "Village Rites", "Ancestral Vision"];
    let (mut t, ship, top) = smile(&cards);
    let [island, spike, rites, vision] = [top[0], top[1], top[2], top[3]];
    // Combat, still: an instant could be cast, for {0}, if P0 could pay its additional cost.
    assert_eq!(t.g.turn.step, Step::EndOfCombat);
    rich(&mut t, P0);
    for c in [spike, vision] {
        assert!(!castable(&mut t, P0, c), "a sorcery during combat");
    }
    assert!(!can_play_land(&mut t, P0, island));
    only_mana(&mut t, P0, "");
    assert_eq!(cast_methods(&mut t, P0, rites), vec![OFFERED]);
    let giant = t.named_on_battlefield("Hill Giant")[0];
    move_to(&mut t, giant, Zone::Exile);
    move_to(&mut t, ship, Zone::Hand(P0));
    // Without Dragon's Smile the cards can still be played, but not for {0}; and there is no
    // creature to sacrifice.
    rich(&mut t, P0);
    assert!(!castable(&mut t, P0, rites));
    to_main(&mut t);
    assert!(!castable(&mut t, P0, spike));
    only_mana(&mut t, P0, "R");
    assert_eq!(cast_methods(&mut t, P0, spike), vec![CastMethod::Normal]);
    rich(&mut t, P0);
    assert!(!castable(&mut t, P0, vision), "it has no mana cost to pay");
    assert!(can_play_land(&mut t, P0, island));

    // With it, in the main phase: {0} or the mana cost; a card without a mana cost only for {0}.
    let (mut t, ship, top) = smile(&cards);
    let [island, spike, _, vision] = [top[0], top[1], top[2], top[3]];
    to_main(&mut t);
    assert_eq!(cast_methods(&mut t, P0, spike), vec![OFFERED]);
    assert_eq!(cast_methods(&mut t, P0, vision), vec![OFFERED]);
    only_mana(&mut t, P0, "R");
    let ways = cast_methods(&mut t, P0, spike);
    assert!(ways.len() == 2 && ways.contains(&OFFERED) && ways.contains(&CastMethod::Normal));
    only_mana(&mut t, P0, "");
    // What makes the spell dearer is paid on top of {0}.
    let thalia = t.battlefield(P1, "Thalia, Guardian of Thraben");
    assert!(!castable(&mut t, P0, spike) && !castable(&mut t, P0, vision));
    only_mana(&mut t, P0, "C");
    assert_eq!(cast_methods(&mut t, P0, spike), vec![OFFERED]);
    assert_eq!(cast_methods(&mut t, P0, vision), vec![OFFERED]);
    move_to(&mut t, thalia, Zone::Exile);
    only_mana(&mut t, P0, "");
    // Not with a spell on the stack.
    bolt_waits(&mut t);
    assert!(!castable(&mut t, P0, spike) && !castable(&mut t, P0, vision));
    assert!(!can_play_land(&mut t, P0, island));
    t.resolve_all();
    // One land each turn, and one spell for {0}.
    let island_now = t.g.current(island);
    t.play_land(P0, island_now).unwrap();
    assert_eq!(t.obj_now(island).controller, P0);
    assert_eq!(t.obj_now(island).owner, P1);
    let own = t.hand(P0, "Forest");
    assert!(!can_play_land(&mut t, P0, own));
    let vision_now = t.g.current(vision);
    t.cast(P0, vision_now).target(P0).method(OFFERED).go();
    t.resolve_all();
    assert_eq!(t.zone(vision), Zone::Graveyard(P1));
    assert!(!castable(&mut t, P0, spike));
    only_mana(&mut t, P0, "R");
    assert_eq!(cast_methods(&mut t, P0, spike), vec![CastMethod::Normal]);
    // In P1's turn no card can be played any more.
    t.advance_to(P1, Step::PrecombatMain);
    rich(&mut t, P0);
    rich(&mut t, P1);
    let rites = top[2];
    t.battlefield(P0, "Memnite");
    t.battlefield(P1, "Memnite");
    for p in [P0, P1] {
        assert!(!castable(&mut t, p, rites));
    }
    assert!(t.on_battlefield(ship));
}

#[test]
fn a_card_with_x_is_cast_for_0_with_x_0_and_other_cards_in_exile_cant_be_cast() {
    cr!("107.3b", "118.9", "118.9c", "601.3");
    let (mut t, _, top) = smile(&["Blaze", "Hangarback Walker", "Wastes", "Wastes"]);
    to_main(&mut t);
    let other = t.exile(P0, "Shock");
    assert!(
        !castable(&mut t, P0, other),
        "only how it is paid for changes"
    );
    only_mana(&mut t, P0, "RCCC");
    let blaze = t.g.current(top[0]);
    let from = t.asked().len();
    t.cast(P0, blaze).target(P1).method(OFFERED).go();
    assert!(!t.asked()[from..]
        .iter()
        .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::ChooseX { .. })));
    t.resolve_all();
    assert_eq!((t.life(P1), mana_left(&t, P0)), (16, 4));
    // For its mana cost X is what P0 pays for.
    let walker = t.g.current(top[1]);
    t.cast(P0, walker).x(2).go();
    t.resolve_all();
    assert_eq!((plus1(&t, walker), mana_left(&t, P0)), (2, 0));
}

// --- Sifa Grent -----------------------------------------------------------------------------------

const SIFA: &str = "Sifa Grent";

#[test]
fn cards_sifa_grent_exiled_are_played_at_their_usual_times() {
    cr!("305.1", "305.2", "307.1", "118.9d", "118.5", "107.3b", "606.3");
    release_note!("Sifa Grent", "00a2f0e5");
    supported(SIFA);
    let mut t = TestGame::new(3);
    let sifa = t.battlefield(P0, SIFA);
    t.g.objects[sifa.0 as usize]
        .counters
        .insert(counters::LOYALTY.into(), 6);
    let p1s = stack_library(&mut t, P1, &["Island", "Lava Spike"]);
    let p2s = stack_library(&mut t, P2, &["Village Rites", "Hangarback Walker"]);
    activate_containing(&mut t, P0, sifa, "exiles the top two").unwrap();
    t.resolve_all();
    assert_eq!(
        t.zone(sifa),
        Zone::Graveyard(P0),
        "the cost was all its loyalty"
    );
    let (island, spike, rites, walker) = (p1s[0], p1s[1], p2s[0], p2s[1]);
    for c in [island, spike, rites, walker] {
        assert_eq!(t.zone(c), Zone::Exile);
    }
    // No mana at all: the spells are free, but not Village Rites' sacrifice.
    assert_eq!(mana_left(&t, P0), 0);
    assert!(castable(&mut t, P0, spike) && castable(&mut t, P0, walker));
    assert!(!castable(&mut t, P0, rites));
    assert!(can_play_land(&mut t, P0, island));
    bolt_waits(&mut t);
    assert!(!castable(&mut t, P0, spike) && !castable(&mut t, P0, walker));
    assert!(!can_play_land(&mut t, P0, island));
    let goat = t.battlefield(P0, "Memnite");
    assert!(castable(&mut t, P0, rites));
    t.resolve_all();
    t.set_step(P0, Step::BeginningOfCombat);
    assert!(!castable(&mut t, P0, spike) && !castable(&mut t, P0, walker));
    assert!(!can_play_land(&mut t, P0, island));
    assert!(castable(&mut t, P0, rites));
    to_main(&mut t);
    // P0's land for the turn is from another hand: no second one.
    let forest = t.hand(P0, "Forest");
    t.play_land(P0, forest).unwrap();
    assert!(!can_play_land(&mut t, P0, island));
    // Cast for nothing, one after the other; X is 0.
    let now = t.g.current(walker);
    let way = cast_methods(&mut t, P0, now);
    assert_eq!(way.len(), 1);
    t.cast(P0, now).method(way[0].clone()).go();
    t.resolve_all();
    assert_eq!(t.zone(walker), Zone::Graveyard(P2));
    let now = t.g.current(spike);
    let way = cast_methods(&mut t, P0, now);
    t.cast(P0, now).target(P2).method(way[0].clone()).go();
    t.resolve_all();
    assert_eq!(t.life(P2), 17);
    assert!(t.on_battlefield(goat));
    // Until the end of the turn.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!castable(&mut t, P0, rites) && !castable(&mut t, P2, rites));
    assert!(!can_play_land(&mut t, P1, island));
}

// --- Prosper, Tome-Bound --------------------------------------------------------------------------

const PROSPER: &str = "Prosper, Tome-Bound";

#[test]
fn the_card_prosper_exiled_is_played_at_its_usual_time_for_its_cost() {
    cr!("305.1", "305.2", "307.1", "302.1", "601.2f", "601.2h");
    run_cases(&[Case {
        card: PROSPER,
        cite: || release_note!("Prosper, Tome-Bound", "f1e9e00a"),
        setup: |t, _| {
            t.battlefield(P0, PROSPER);
            t.advance_to(P0, Step::End);
            t.resolve_all();
            next_upkeep(t);
        },
        kinds: &[Exiled::Land, Exiled::Sorcery, Exiled::Creature],
    }]);
}

#[test]
fn any_card_played_from_exile_gives_prosper_a_treasure() {
    cr!("603.2", "603.6", "702.143a", "707.12", "707.10");
    release_note!("Prosper, Tome-Bound", "ffde937e");
    // Cards another ability exiled, of another player: Dragon's Smile's.
    let (mut t, _, top) = smile(&["Island", "Lava Spike", "Wastes", "Wastes"]);
    let prosper = t.battlefield(P0, PROSPER);
    to_main(&mut t);
    let now = t.g.current(top[0]);
    t.play_land(P0, now).unwrap();
    t.settle();
    assert_eq!(waiting(&t, prosper), 1);
    t.resolve_all();
    assert_eq!(treasures(&t), 1);
    let now = t.g.current(top[1]);
    t.cast(P0, now).target(P1).method(OFFERED).go();
    t.settle();
    // The ability triggers on casting: it resolves first, whatever becomes of the spell.
    assert_eq!(waiting(&t, prosper), 1);
    let on_stack = t.g.current(top[1]);
    move_to(&mut t, on_stack, Zone::Hand(P1));
    t.resolve_all();
    assert_eq!(treasures(&t), 2);
    assert_eq!(t.life(P1), 16);

    // A card P0 foretold, and the one Prosper's own ability exiled.
    let mut t = TestGame::new(2);
    let prosper = t.battlefield(P0, PROSPER);
    let saw = t.hand(P0, "Saw It Coming");
    only_mana(&mut t, P0, "CC");
    t.g.turn.priority = Some(P0);
    let foretell = (t.g.legal_actions(P0).into_iter())
        .find(|a| format!("{a:?}").contains("Foretell"))
        .expect("foretell");
    t.g.perform_action(P0, foretell).unwrap();
    t.settle();
    assert_eq!(treasures(&t), 0, "foretelling isn't playing");
    let shock = stack_library(&mut t, P0, &["Shock"])[0];
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(shock), Zone::Exile);
    t.advance_to(P1, Step::PrecombatMain);
    let bears = t.hand(P1, "Grizzly Bears");
    rich(&mut t, P1);
    let spell = t.cast(P1, bears).go();
    only_mana(&mut t, P0, "CU");
    let now = t.g.current(saw);
    let way = cast_methods(&mut t, P0, now);
    t.cast(P0, now).target(e(spell)).method(way[0].clone()).go();
    t.settle();
    assert_eq!(waiting(&t, prosper), 1);
    t.resolve_all();
    assert_eq!((treasures(&t), t.zone(bears)), (1, Zone::Graveyard(P1)));
    only_mana(&mut t, P0, "R");
    let now = t.g.current(shock);
    t.cast(P0, now).target(P1).go();
    t.resolve_all();
    assert_eq!(treasures(&t), 2);
    // A card P1 plays from exile is no business of Prosper's.
    let own = t.hand(P1, "Shock");
    rich(&mut t, P1);
    t.cast(P1, own).target(P0).go();
    t.resolve_all();
    assert_eq!(treasures(&t), 2);
}

// --- Massimo, the Magician ------------------------------------------------------------------------

const MASSIMO: &str = "Massimo, the Magician";

/// The copies of `name` there are anywhere but the real card in exile.
fn copies_of(t: &TestGame, name: &str) -> usize {
    (t.g.objects.iter())
        .filter(|o| {
            o.chars.name == name
                && t.g.is_live(o.id)
                && o.zone != Zone::Nowhere
                && format!("{:?}", o.kind).contains("Copy")
        })
        .count()
}

#[test]
fn massimos_copy_is_cast_as_the_ability_resolves_or_never() {
    cr!("707.12", "707.10a", "704.5e", "608.2g", "117.3b");
    release_note!("Massimo, the Magician", "229e54da");
    release_note!("Massimo, the Magician", "b29fa7df");
    supported(MASSIMO);
    for cast in [true, false] {
        let mut t = TestGame::new(2);
        let prosper = t.battlefield(P0, PROSPER);
        t.battlefield(P0, MASSIMO);
        // A sorcery, cast during combat: only because the ability says so.
        let spike = t.graveyard(P0, "Lava Spike");
        t.answer_targets(P0, &[e(spike)]);
        let bears = t.enter(P0, "Grizzly Bears");
        t.resolve_all();
        assert_eq!(t.zone(spike), Zone::Exile);
        t.g.objects[bears.0 as usize].summoning_sick = false;
        t.answer_yes(P0, cast);
        t.answer_targets(P0, &[P1.into()]);
        t.set_step(P0, Step::BeginningOfCombat);
        t.answer(
            P0,
            DecisionKind::Attackers,
            mtg_engine::decision::Answer::Attackers(vec![(bears, P1.into())]),
        );
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        assert_eq!(waiting(&t, bears), 1);
        t.resolve();
        assert_eq!(t.stack_len(), usize::from(cast));
        assert_eq!(copies_of(&t, "Lava Spike"), usize::from(cast));
        // The card stays in exile, and isn't castable, now or in the main phase.
        assert_eq!(t.zone(spike), Zone::Exile);
        // The copy isn't a card.
        assert_eq!(waiting(&t, prosper), 0);
        t.resolve_all();
        assert_eq!(t.life(P1), 18 - if cast { 3 } else { 0 });
        assert_eq!(copies_of(&t, "Lava Spike"), 0);
        t.advance_to(P0, Step::PostcombatMain);
        rich(&mut t, P0);
        assert!(!castable(&mut t, P0, spike));
    }
}
