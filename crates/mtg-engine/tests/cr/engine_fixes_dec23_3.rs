//! Engine fixes found while researching the interpretation register (Dec 23): a stopped
//! change of control that isn't retried, replacement choices for simultaneous events in
//! APNAP order, the attacking player with shared team turns, a target's card type, a
//! Phyrexian symbol announced as life, cards that can't enter, basic lands from outside the
//! game in limited play, and an endless process.

use crate::r506_common::*;
use crate::r601_audit_common::{can_cast, choose_option, supported, untapped_lands};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::subtype_lists;
use mtg_engine::*;

fn ob(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Lands of every color, `n` of each, for `p`.
fn mana(t: &mut TestGame, p: PlayerId, n: usize) {
    for l in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        t.lands(p, l, n);
    }
}

/// `p` casts `name` in their main phase and lets it resolve.
fn cast_resolve(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) {
    supported(name);
    mana(t, p, 2);
    let c = t.hand(p, name);
    t.set_step(p, Step::PrecombatMain);
    if !targets.is_empty() {
        t.answer_targets(p, targets);
    }
    t.cast(p, c).go();
    t.resolve();
}

fn controller(t: &TestGame, id: ObjectId) -> PlayerId {
    t.obj_now(id).controller
}

// --- 3. Guardian Beast -----------------------------------------------------------------------

#[test]
fn a_change_of_control_guardian_beast_stopped_doesnt_happen_once_its_tapped() {
    cr!("101.2", "611.2c", "613.1b");
    interp!("stopped-control-gain-isnt-retried");
    supported("Guardian Beast");
    for leaves in [false, true] {
        let mut t = TestGame::new(2);
        let beast = t.battlefield(P0, "Guardian Beast");
        let ring = t.battlefield(P0, "Sol Ring");
        cast_resolve(&mut t, P1, "Metallic Mastery", &[ob(ring)]);
        assert_eq!(controller(&t, ring), P0);
        if leaves {
            cast_resolve(&mut t, P1, "Murder", &[ob(beast)]);
            assert!(!t.on_battlefield(beast));
        } else {
            t.g.tap(beast);
            t.settle();
        }
        assert_eq!(controller(&t, ring), P0, "beast gone: {leaves}");
        // A new effect works.
        cast_resolve(&mut t, P1, "Metallic Mastery", &[ob(ring)]);
        assert_eq!(controller(&t, ring), P1);
    }
}

#[test]
fn an_exchange_one_half_of_which_cant_happen_doesnt_happen() {
    cr!("701.12a", "101.2");
    interp!("stopped-control-gain-isnt-retried");
    supported("Gauntlets of Chaos");
    for tapped in [false, true] {
        let mut t = TestGame::new(2);
        let beast = t.battlefield(P0, "Guardian Beast");
        let ring = t.battlefield(P0, "Sol Ring");
        let theirs = t.battlefield(P1, "Sol Ring");
        if tapped {
            t.g.tap(beast);
        }
        mana(&mut t, P1, 1);
        let gauntlets = t.battlefield(P1, "Gauntlets of Chaos");
        t.set_step(P1, Step::PrecombatMain);
        t.activate(P1, gauntlets, 0, &[ob(theirs), ob(ring)])
            .unwrap();
        t.resolve();
        // Guardian Beast stops P1 gaining control of P0's Ring: P0 doesn't gain P1's.
        let now = (controller(&t, ring), controller(&t, theirs));
        assert_eq!(now, if tapped { (P1, P0) } else { (P0, P1) });
        if !tapped {
            t.g.tap(beast);
            t.settle();
            assert_eq!((controller(&t, ring), controller(&t, theirs)), (P0, P1));
        }
    }
}

// --- 6. Several players' permanents destroyed together -----------------------------------------

/// The active player and the other one, and the players in the order their permanents are put
/// onto the battlefield: every combination.
fn active_and_first() -> [([PlayerId; 2], [PlayerId; 2]); 4] {
    let (a, b) = ([P0, P1], [P1, P0]);
    [(a, a), (a, b), (b, a), (b, b)]
}

/// The players asked a decision of the given kind since `from`, in order.
fn who_was_asked(t: &TestGame, from: usize, kind: fn(&Decision) -> bool) -> Vec<PlayerId> {
    t.asked()[from..]
        .iter()
        .filter(|(_, d)| kind(d))
        .map(|(p, _)| *p)
        .collect()
}

#[test]
fn replacement_choices_for_permanents_destroyed_together_are_made_in_apnap_order() {
    cr!("616.1", "101.4", "701.8b", "704.5g");
    supported("Hyena Umbra");
    supported("Drudge Skeletons");
    // Each player's Skeletons have a regeneration shield and umbra armor, whichever was put
    // onto the battlefield first; its controller chooses which applies. A spell destroys
    // them, or state-based actions do (2 damage to a 2/2).
    for sweeper in ["Day of Judgment", "Pyroclasm"] {
        for (turn_order, entered) in active_and_first() {
            let mut t = TestGame::new(2);
            mana(&mut t, P0, 2);
            mana(&mut t, P1, 2);
            for p in entered {
                let s = t.battlefield(p, "Drudge Skeletons");
                let umbra = t.battlefield(p, "Hyena Umbra");
                t.g.attach(umbra, ob(s));
                t.g.turn.priority = Some(p);
                t.activate(p, s, 0, &[]).unwrap();
                t.resolve();
            }
            let from = t.asked().len();
            cast_resolve(&mut t, turn_order[0], sweeper, &[]);
            let order = who_was_asked(&t, from, |d| {
                matches!(d, Decision::ChooseReplacement { .. })
            });
            assert_eq!(
                order,
                turn_order,
                "{sweeper}, {entered:?}: {}",
                t.dump_log()
            );
        }
    }
}

#[test]
fn owners_of_commanders_that_died_together_choose_in_apnap_order() {
    cr!("101.4", "704.6d", "903.9a");
    for (turn_order, entered) in active_and_first() {
        let mut t = TestGame::with_config(
            2,
            GameConfig {
                variant: Variant::Commander,
                ..Default::default()
            },
        );
        for p in entered {
            let dog = t.battlefield(p, "Isamaru, Hound of Konda");
            t.g.objects[dog.0 as usize].is_commander = true;
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P1, false);
        cast_resolve(&mut t, turn_order[0], "Day of Judgment", &[]);
        let order = who_was_asked(&t, from, |d| matches!(d, Decision::YesNo { .. }));
        assert_eq!(order, turn_order, "{entered:?}: {}", t.dump_log());
        assert!(!t.in_graveyard(P0, "Isamaru, Hound of Konda"));
        assert!(t.in_graveyard(P1, "Isamaru, Hound of Konda"));
    }
}

#[test]
fn owners_of_commanders_that_died_one_after_the_other_choose_in_apnap_order() {
    cr!("101.4", "704.3", "704.6d", "903.9a");
    ruling!(
        "Casualties of War",
        "Each target permanent is destroyed in the order specified."
    );
    supported("Casualties of War");
    // It destroys one player's artifact, then the other's creature. The state-based actions
    // that follow find both commanders at once: the active player decides first, whichever
    // went first.
    for (turn_order, [artifact, creature]) in active_and_first() {
        let mut t = TestGame::with_config(
            2,
            GameConfig {
                variant: Variant::Commander,
                ..Default::default()
            },
        );
        let karn = t.battlefield(artifact, "Karn, Silver Golem");
        let dog = t.battlefield(creature, "Isamaru, Hound of Konda");
        for id in [karn, dog] {
            t.g.objects[id.0 as usize].is_commander = true;
        }
        let caster = turn_order[0];
        mana(&mut t, caster, 3);
        let spell = t.hand(caster, "Casualties of War");
        t.set_step(caster, Step::PrecombatMain);
        t.cast(caster, spell)
            .modes(&[0, 1])
            .target(karn)
            .target(dog)
            .go();
        let from = t.asked().len();
        t.answer_yes(artifact, true);
        t.answer_yes(creature, false);
        t.resolve();
        let order = who_was_asked(&t, from, |d| matches!(d, Decision::YesNo { .. }));
        assert_eq!(order, turn_order, "{artifact:?} first: {}", t.dump_log());
        assert!(!t.in_graveyard(artifact, "Karn, Silver Golem"));
        assert!(t.in_graveyard(creature, "Isamaru, Hound of Konda"));
    }
}

// --- 7. The player who attacked, with shared team turns ----------------------------------------

/// A Two-Headed Giant game in which P2, the monarch, controls Emberwilde Captain, and P0
/// and P1 (with 1 and 2 cards in hand) attack with a creature each as given.
fn captain(p0: PlayerId, p1: PlayerId) -> TestGame {
    supported("Emberwilde Captain");
    let mut t = TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]));
    t.enter(P2, "Emberwilde Captain");
    t.resolve_all();
    for p in [P0, P1] {
        t.g.players[p.idx()].hand.clear();
    }
    t.hand(P0, "Island");
    t.hand(P1, "Island");
    t.hand(P1, "Island");
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(a, Entity::Player(p0)), (b, Entity::Player(p1))]);
    go_to(&mut t, Step::DeclareAttackers);
    t.resolve_all();
    t
}

#[test]
fn that_player_is_the_opponent_who_attacked_you_not_the_one_who_attacked_your_teammate() {
    cr!("508.3e", "805.10c", "810.9a");
    ruling!(
        "Emberwilde Captain",
        "The player who attacked you will be dealt damage"
    );
    // P0 attacks P2 (the monarch); P1 attacks only P3: the Captain deals P0 1 damage.
    let t = captain(P2, P3);
    let dealt = |t: &TestGame, p: PlayerId| t.g.history.life_lost.get(&p).copied().unwrap_or(0);
    assert_eq!((dealt(&t, P0), dealt(&t, P1)), (1, 0), "{}", t.dump_log());
    // The other way around: P1 2 damage.
    let t = captain(P3, P2);
    assert_eq!((dealt(&t, P0), dealt(&t, P1)), (0, 2), "{}", t.dump_log());
    // Nobody attacked P2: no trigger.
    let t = captain(P3, P3);
    assert_eq!((dealt(&t, P0), dealt(&t, P1)), (0, 0));
}

// --- 8. A target for a card type ------------------------------------------------------------

#[test]
fn only_the_target_that_lost_its_card_type_is_illegal() {
    cr!("608.2b", "115.1d", "205.2a");
    interp!(
        "one-target-per-card-type",
        "card-type-target-judged-by-its-type"
    );
    supported("Biotransference");
    // Biotransference makes creature cards P0 owns artifacts too: Grizzly Bears is chosen
    // as the artifact card and Hill Giant as the creature card. Then Biotransference leaves.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bio = t.battlefield(P0, "Biotransference");
    mana(&mut t, P0, 3);
    let bears = t.graveyard(P0, "Grizzly Bears");
    let giant = t.graveyard(P0, "Hill Giant");
    let bolt = t.graveyard(P0, "Lightning Bolt");
    let uldaros = t.hand(P0, "Uldaros Theorix");
    t.answer_targets(P0, &[ob(bears), ob(giant), ob(bolt)]);
    t.cast(P0, uldaros).go();
    // Uldaros (and the Biotransference trigger for casting an artifact spell).
    t.g.run_until(10_000, |g| {
        g.stack
            .iter()
            .any(|s| !g.obj(*s).chars.name.contains("Biotransference"))
            && g.battlefield
                .iter()
                .any(|o| g.obj(*o).chars.name == "Uldaros Theorix")
    });
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    mana(&mut t, P1, 1);
    let demystify = t.hand(P1, "Demystify");
    t.g.turn.priority = Some(P1);
    t.cast(P1, demystify).target(bio).go();
    t.resolve();
    assert!(!t.on_battlefield(bio));
    t.resolve_all();
    let left = [bears, giant]
        .iter()
        .filter(|c| t.g.current(**c) == **c)
        .count();
    assert_eq!(left, 1, "one of the two is illegal: {}", t.dump_log());
    assert_ne!(t.g.current(bolt), bolt, "the instant is still legal");
}

// --- 9. A Phyrexian symbol announced as life ----------------------------------------------------

/// P0 controls Morophon, the Boundless with `ty` chosen.
fn morophon(ty: &str) -> TestGame {
    let i = subtype_lists()
        .creature
        .iter()
        .position(|x| x == ty)
        .expect("a creature type");
    let mut t = TestGame::new(2);
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
    t.enter(P0, "Morophon, the Boundless");
    t
}

#[test]
fn a_colored_reduction_leaves_a_phyrexian_symbol_announced_as_life() {
    cr!("601.2b", "601.2f", "118.7", "107.4f");
    interp!("phyrexian-symbol-announced-as-life-isnt-reduced");
    // Vault Skirge {1}{B/P}, Imps cost {W}{U}{B}{R}{G} less; "How will you pay {B/P}?":
    // 1 {B}, 2 two life.
    for (choice, life) in [(1, 20), (2, 18)] {
        let mut t = morophon("Imp");
        t.lands(P0, "Wastes", 1);
        let skirge = t.hand(P0, "Vault Skirge");
        assert!(can_cast(&mut t, P0, skirge, CastMethod::Normal));
        choose_option(&mut t, P0, choice);
        t.cast(P0, skirge).go();
        assert_eq!(untapped_lands(&t, P0), 0);
        assert_eq!(t.life(P0), life, "option {choice}");
    }
    // Thundering Tanadon {4}{G/P}{G/P}, both announced as life: 4 life.
    let mut t = morophon("Beast");
    t.lands(P0, "Wastes", 4);
    let tanadon = t.hand(P0, "Thundering Tanadon");
    choose_option(&mut t, P0, 2);
    choose_option(&mut t, P0, 2);
    t.cast(P0, tanadon).go();
    assert_eq!(untapped_lands(&t, P0), 0);
    assert_eq!(t.life(P0), 16);
}

#[test]
fn a_colored_reduction_takes_the_phyrexian_symbols_left_open_or_announced_as_mana() {
    cr!("601.2b", "601.2f", "107.4f");
    interp!("phyrexian-symbol-announced-as-life-isnt-reduced");
    interp!("phyrexian-symbol-colored-reduction");
    // Thundering Tanadon {4}{G/P}{G/P}, Beasts cost {W}{U}{B}{R}{G} less; for each symbol 0
    // leaves it open, 1 announces {G}, 2 two life. The lands it takes and the life left:
    for (choices, spent, life) in [
        ([0, 0], 5, 20),
        ([1, 1], 5, 20),
        ([1, 2], 4, 18),
        ([2, 1], 4, 18),
        ([0, 2], 4, 18),
        ([2, 0], 4, 18),
        ([2, 2], 4, 16),
    ] {
        let mut t = morophon("Beast");
        t.lands(P0, "Forest", 8);
        let tanadon = t.hand(P0, "Thundering Tanadon");
        for c in choices {
            choose_option(&mut t, P0, c);
        }
        t.cast(P0, tanadon).go();
        assert_eq!(8 - untapped_lands(&t, P0), spent, "{choices:?}");
        assert_eq!(t.life(P0), life, "{choices:?}");
    }
    // Without green mana, a player who announces nothing pays life for the symbol left.
    let mut t = morophon("Beast");
    t.lands(P0, "Wastes", 4);
    let tanadon = t.hand(P0, "Thundering Tanadon");
    t.cast(P0, tanadon).go();
    assert_eq!((untapped_lands(&t, P0), t.life(P0)), (0, 18));

    // Ajani, Sleeper Agent {1}{G}{G/W/P}{W} with two Defilers of Vigor ("... you may pay 2
    // life. Those spells cost {G} less to cast if you paid life this way. This effect
    // reduces only the amount of green mana you pay."): {1}{W}, the hybrid symbol announced
    // as {G} reduced too; announced as life (option 3), the second {G} finds nothing to
    // reduce, and the life paid costs Ajani two loyalty counters (compleated).
    supported("Defiler of Vigor");
    supported("Ajani, Sleeper Agent");
    for (choice, spent, life, loyalty) in [(1, 2, 16, 4), (3, 2, 14, 2)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Defiler of Vigor");
        t.battlefield(P0, "Defiler of Vigor");
        t.lands(P0, "Forest", 3);
        t.lands(P0, "Plains", 3);
        let ajani = t.hand(P0, "Ajani, Sleeper Agent");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        choose_option(&mut t, P0, choice);
        t.cast(P0, ajani).go();
        assert_eq!(6 - untapped_lands(&t, P0), spent, "option {choice}");
        assert_eq!(t.life(P0), life, "option {choice}");
        t.resolve_all();
        let ajani = t.named_on_battlefield("Ajani, Sleeper Agent")[0];
        assert_eq!(t.counters(ajani, "loyalty"), loyalty, "option {choice}");
    }
}

#[test]
fn a_minimum_total_cost_counts_what_the_announcement_and_a_reduction_leave() {
    cr!("601.2b", "601.2f");
    interp!("phyrexian-symbol-announced-as-life-isnt-reduced");
    interp!("minimum-total-cost-counts-symbols-before-the-ways-are-applied");
    // Vault Skirge {1}{B/P} with Morophon ({W}{U}{B}{R}{G} less) and Trinisphere: {1} is the
    // mana left in each case, raised to {3}; 2 life more only if they were announced (option
    // 2), not with {B} announced (1) or the symbol left open (0).
    for (choice, life) in [(0, 20), (1, 20), (2, 18)] {
        let mut t = morophon("Imp");
        t.battlefield(P1, "Trinisphere");
        t.lands(P0, "Wastes", 4);
        let skirge = t.hand(P0, "Vault Skirge");
        choose_option(&mut t, P0, choice);
        t.cast(P0, skirge).go();
        assert_eq!(untapped_lands(&t, P0), 1, "option {choice}");
        assert_eq!(t.life(P0), life, "option {choice}");
    }
}

// --- 10. Cards that can't enter -------------------------------------------------------------------

#[test]
fn a_land_cant_be_chosen_for_show_and_tell_with_worms_of_the_earth_out() {
    cr!("608.2d", "614.17d", "101.3");
    interp!("unenterable-aura-not-chosen");
    supported("Worms of the Earth");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Worms of the Earth");
    let forest = t.hand(P0, "Forest");
    let bears = t.hand(P0, "Grizzly Bears");
    let from = t.asked().len();
    t.answer_choose(P0, &[ob(bears)]);
    cast_resolve(&mut t, P0, "Show and Tell", &[]);
    let offered: Vec<Entity> = t.asked()[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *p == P0 => Some(candidates.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(offered.contains(&ob(bears)), "{offered:?}");
    assert!(!offered.contains(&ob(forest)), "{offered:?}");
    assert!(t.on_battlefield(bears) || !t.named_on_battlefield("Grizzly Bears").is_empty());
}

#[test]
fn an_opponent_who_cant_put_a_land_for_kynaios_and_tiro_draws_a_card() {
    cr!("608.2d", "614.17d");
    interp!("unenterable-aura-not-chosen");
    supported("Kynaios and Tiro of Meletis");
    // Says yes and picks the land, with and without Worms of the Earth out.
    for worms in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Kynaios and Tiro of Meletis");
        if worms {
            t.battlefield(P0, "Worms of the Earth");
        }
        let forest = t.hand(P1, "Forest");
        let hand = t.hand_size(P1);
        t.answer_yes(P0, false).answer_yes(P1, true);
        t.answer_choose(P1, &[ob(forest)]);
        t.set_step(P0, Step::PostcombatMain);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        let entered = !t.named_on_battlefield("Forest").is_empty();
        assert_eq!(entered, !worms);
        assert_eq!(t.hand_size(P1), if worms { hand + 1 } else { hand - 1 });
    }
}

#[test]
fn thieves_auction_goes_on_while_anyone_can_choose_a_card_that_can_enter() {
    cr!("608.2d", "614.17d");
    interp!("unenterable-aura-not-chosen");
    supported("Thieves' Auction");
    // Worms of the Earth is exiled too. P0 chooses it first; from then on lands can't
    // enter, so nobody can choose one, and the creatures are still chosen.
    let mut t = TestGame::new(2);
    let worms = t.battlefield(P0, "Worms of the Earth");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let forest = t.battlefield(P1, "Forest");
    t.answer(
        P0,
        DecisionKind::EntitiesMoved,
        Answer::Entities(vec![ob(worms)]),
    );
    t.lands(P0, "Mountain", 7);
    cast_resolve(&mut t, P0, "Thieves' Auction", &[]);
    assert!(!t.named_on_battlefield("Worms of the Earth").is_empty());
    assert!(t.on_battlefield(bears) && t.on_battlefield(giant));
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
    // The lands stay in exile: they can't enter.
    assert_eq!(t.obj_now(forest).zone, Zone::Exile);
    assert!(
        t.named_on_battlefield("Forest").is_empty(),
        "{}",
        t.dump_log()
    );
}

// --- 13. "One of them at random" -----------------------------------------------------------------

#[test]
fn an_indestructible_target_can_be_the_one_chosen_at_random() {
    cr!("701.8a", "702.12b");
    // Metzali's ruling, about the same choice ("A creature with indestructible can be chosen
    // at random. It won't be destroyed.").
    supported("Wild Swing");
    let mut survived = 0;
    for seed in 0..16 {
        let mut t = TestGame::with_config(
            2,
            GameConfig {
                seed,
                ..Default::default()
            },
        );
        let myr = t.battlefield(P1, "Darksteel Myr");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        cast_resolve(&mut t, P0, "Wild Swing", &[ob(myr), ob(bears), ob(giant)]);
        assert!(t.on_battlefield(myr));
        if t.on_battlefield(bears) && t.on_battlefield(giant) {
            survived += 1;
        }
    }
    assert!((1..16).contains(&survived), "{survived} of 16");
}

// --- 15. Basic lands from outside the game in limited play ------------------------------------------

/// The names of the cards P0 is offered from outside the game by Research // Development,
/// and the game after taking four Forests if offered.
fn research(limited: bool) -> (Vec<String>, TestGame) {
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            limited,
            ..Default::default()
        },
    );
    t.g.add_to_sideboard(P0, vec![card::card("Hill Giant")]);
    let forests: Vec<Entity> =
        t.g.player(P0)
            .sideboard
            .iter()
            .filter(|o| t.obj(**o).chars.name == "Forest")
            .map(|o| ob(*o))
            .collect();
    let from = t.asked().len();
    t.answer_choose(P0, &forests);
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Island", 1);
    let r = t.hand(P0, "Research // Development");
    t.cast(P0, r).method(CastMethod::Half(0)).go();
    t.resolve();
    let mut offered: Vec<String> = t.asked()[from..]
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .flatten()
        .filter_map(|e| match e {
            Entity::Object(o) => Some(t.obj(o).chars.name.to_string()),
            _ => None,
        })
        .collect();
    offered.sort();
    offered.dedup();
    (offered, t)
}

#[test]
fn any_number_of_basic_lands_are_outside_the_game_in_limited() {
    cr!("400.11a", "100.4b");
    interp!("outside-the-game-is-the-sideboard");
    supported("Research // Development");
    let (offered, t) = research(true);
    assert_eq!(
        offered,
        [
            "Forest",
            "Hill Giant",
            "Island",
            "Mountain",
            "Plains",
            "Swamp"
        ]
    );
    let lib = |t: &TestGame| {
        t.g.player(P0)
            .library
            .iter()
            .filter(|o| t.obj(**o).chars.name == "Forest")
            .count()
    };
    assert_eq!(lib(&t), 4, "{}", t.dump_log());
    // As many again.
    let left =
        t.g.player(P0)
            .sideboard
            .iter()
            .filter(|o| t.obj(**o).chars.name == "Forest")
            .count();
    assert_eq!(left, 4);
    // In a constructed game, only the sideboard's cards.
    let (offered, _) = research(false);
    assert_eq!(offered, ["Hill Giant"]);
}

// --- 16. A process repeated without end ----------------------------------------------------------

#[test]
fn an_endless_process_stops_after_a_thousand_passes() {
    cr!("608.2c", "614.1a");
    interp!("repeated-process-stops-after-a-thousand-passes");
    supported("Countryside Crusher");
    supported("Wheel of Sun and Moon");
    let mut t = TestGame::new(2);
    let wheel = t.battlefield(P0, "Wheel of Sun and Moon");
    t.g.attach(wheel, Entity::Player(P0));
    t.battlefield(P0, "Countryside Crusher");
    t.g.player_mut(P0).library.clear();
    for l in ["Forest", "Island", "Swamp"] {
        t.library_top(P0, l);
    }
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    // By CR 104.4b the game would be a draw.
    assert_eq!(t.g.result, None);
    assert_eq!(t.library_size(P0), 3);
    // 1,000 = 333 × 3 + 1 passes: the last card revealed, the top one at first, is at the
    // bottom.
    let bottom = t.g.player(P0).library[0];
    assert_eq!(t.obj(bottom).chars.name, "Swamp", "{:?}", t.g.turn.step);
}
