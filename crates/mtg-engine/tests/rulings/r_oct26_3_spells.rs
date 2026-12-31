//! Rulings item rulings-oct26-3 — spells: targets that become illegal, a divided number of
//! counters, doubling a life total, cost reductions, X in a mana cost off the stack, and
//! "beam me up".

use crate::r_oct26_1_common::{e, named, plus1};
use crate::r_oct26_3_common::*;
use crate::r_p007_common::player_hexproof;
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s02_common::{can_cast, target_candidates};
use crate::r_s03_common::respond;
use crate::r_s04_common::{add_mana, untapped_lands};
use crate::r_s05_common::enter;
use crate::r_s06_common::{attach_new, attached_to};
use crate::r_s08_common::is_tapped;
use crate::r_s25_common::{cast_new, lands_for_cost};
use crate::r_s29_common::put_counters;
use crate::r_s33_common::set_life;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const BEAM: CastMethod = CastMethod::Keyword(KeywordKind::BeamMeUp);

/// `p` puts the modal spell `name` into their hand with mana for it and casts it with `mode`
/// and the given targets (one per slot).
fn cast_mode(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    mode: usize,
    targets: &[Entity],
) -> ObjectId {
    supported(name);
    t.answer(p, DecisionKind::Modes, Answer::Indices(vec![mode]));
    cast_new(t, p, name, targets)
}

// ---------------------------------------------------------------------------------------
// Live Long and Prosper
// ---------------------------------------------------------------------------------------

#[test]
fn live_long_and_prosper_gains_or_loses_the_difference() {
    cr!("701.10d", "119.10", "119.3");
    ruling!(
        "Live Long and Prosper",
        "To double your life total, gain as much life as needed so that your life total is twice the number it was before. If your life total is negative, lose that much life as needed instead so that your life total is twice as far below 0 as it was before. Other effects interact with this life gain or loss accordingly."
    );
    supported("Live Long and Prosper");
    // P0's life total, a permanent that takes an interest and its controller, P0's life
    // total afterwards, and what was gained and lost.
    let cases: [(i32, Option<(PlayerId, &str)>, i32, &[(PlayerId, i64)]); 8] = [
        (20, None, 40, &[(P0, 20)]),
        (7, None, 14, &[(P0, 7)]),
        (0, None, 0, &[]),
        (-5, None, -10, &[(P0, -5)]),
        // "If you would gain life, you gain twice that much life instead."
        (7, Some((P0, "Rhox Faithmender")), 21, &[(P0, 14)]),
        // It has nothing to double when life is lost.
        (-5, Some((P0, "Rhox Faithmender")), -10, &[(P0, -5)]),
        // "If an opponent would gain life, that player loses that much life instead."
        (7, Some((P1, "Tainted Remedy")), 0, &[(P0, -7)]),
        // "Whenever an opponent loses life, you gain that much life."
        (-5, Some((P1, "Exquisite Blood")), -10, &[(P0, -5), (P1, 5)]),
    ];
    for (life, other, after, events) in cases {
        let mut t = TestGame::new(2);
        // "You can't lose the game and your opponents can't win the game."
        t.battlefield(P0, "Platinum Angel");
        set_life(&mut t, P0, life);
        if let Some((p, name)) = other {
            supported(name);
            t.battlefield(p, name);
        }
        t.hand(P0, "Forest");
        t.hand(P0, "Forest");
        cast_new(&mut t, P0, "Live Long and Prosper", &[]);
        t.resolve_all();
        assert_eq!(t.life(P0), after, "{life} {other:?}");
        assert_eq!(life_events(&t), events, "{life} {other:?}");
        // "Draw cards equal to the number of cards in your hand."
        assert_eq!(t.hand_size(P0), 4);
    }
}

#[test]
fn live_long_and_prosper_doubles_a_teams_life_total() {
    cr!("701.10d", "810.9", "810.9a");
    // "Your life total" is the team's: P0 gains as much as the team has.
    let mut t = TestGame::with_config(
        4,
        mtg_engine::game::GameConfig::two_headed_giant(vec![0, 0, 1, 1]),
    );
    let life = t.life(P0);
    cast_new(&mut t, P0, "Live Long and Prosper", &[]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (2 * life, 2 * life));
    assert_eq!(life_events(&t), [(P0, i64::from(life))]);
}

// ---------------------------------------------------------------------------------------
// Targets
// ---------------------------------------------------------------------------------------

#[test]
fn locutus_gains_no_life_with_an_illegal_target() {
    cr!("608.2b");
    ruling!(
        "Locutus, the One Who Speaks",
        "If the target creature is an illegal target as Locutus's last ability tries to resolve, it won't resolve and none of its effects will happen. You won't gain life."
    );
    supported("Locutus, the One Who Speaks");
    for illegal in [true, false] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        let locutus = t.hand(P0, "Locutus, the One Who Speaks");
        t.lands(P0, "Plains", 1);
        t.lands(P0, "Swamp", 1);
        t.activate(P0, locutus, 0, &[e(giant)]).unwrap();
        assert_eq!(t.zone(locutus), Zone::Graveyard(P0));
        if illegal {
            cast_new(&mut t, P1, "Ranger's Guile", &[e(giant)]);
            t.resolve();
        }
        t.resolve_all();
        assert_eq!(t.life(P0), if illegal { 20 } else { 22 });
        assert_eq!(t.obj(giant).damage, if illegal { 0 } else { 2 });
    }
}

#[test]
fn make_it_so_does_what_it_can_with_one_legal_target() {
    cr!("601.2c", "608.2b", "700.2c");
    ruling!(
        "Make It So",
        "You must choose both targets, the permanent you control and the player, to choose Make It So's first mode. If only one of the targets is still legal as the spell tries to resolve, the effect affecting the remaining legal target will still happen. If both targets are illegal as the spell tries to resolve, the spell won't resolve and none of its effects will happen. Conversely, Make It So's second mode doesn't require any targets."
    );
    for (permanent_gone, player_gone) in
        [(false, false), (true, false), (false, true), (true, true)]
    {
        let mut t = TestGame::new(2);
        let ingot = t.battlefield(P0, "Darksteel Ingot");
        t.g.tap(ingot);
        cast_mode(&mut t, P0, "Make It So", 0, &[e(ingot), FOE]);
        if permanent_gone {
            // P1 takes the Ingot: it's no longer a permanent P0 controls.
            crate::r_s06_common::give_control(&mut t, ingot, P1);
        }
        if player_gone {
            player_hexproof(&mut t, P1);
        }
        let hand = t.hand_size(P1);
        t.resolve_all();
        assert_eq!(is_tapped(&t, ingot), permanent_gone);
        assert_eq!(t.hand_size(P1), hand + if player_gone { 0 } else { 2 });
        assert_eq!(t.hand_size(P0), 0);
        assert_eq!(t.graveyard_size(P0), 1);
    }
    // With no player to target or no permanent of your own, only the second mode can be
    // chosen.
    let modes = |t: &mut TestGame| {
        let from = t.asked().len();
        let spell = t.hand(P0, "Make It So");
        add_mana(t, P0, ManaType::U, 4);
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
        let _ = t.cast_with(P0, spell, &[]);
        let available = t.offered_since(from).iter().find_map(|(_, d)| match d {
            Decision::ChooseModes { available, .. } => Some(available.clone()),
            _ => None,
        });
        t.clear_answers();
        t.resolve_all();
        (available, tokens(t, P0).len(), t.hand_size(P0))
    };
    for has_permanent in [false, true] {
        let mut t = TestGame::new(2);
        if has_permanent {
            // "You have shroud." (P0, with a permanent to target); "You have hexproof." (P1)
            t.battlefield(P0, "True Believer");
            t.battlefield(P1, "Leyline of Sanctity");
        }
        let (available, officers, drawn) = modes(&mut t);
        assert_eq!(available, Some(vec![1]), "{has_permanent}");
        assert_eq!((officers, drawn), (1, 2));
    }
    // With both, either mode can be chosen.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "True Believer");
    assert_eq!(modes(&mut t).0, Some(vec![0, 1]));
}

#[test]
fn a_test_does_nothing_with_an_illegal_target() {
    cr!("608.2b", "700.2c");
    ruling!(
        "Test of Conviction",
        "If the second mode is chosen and the target opponent is an illegal target as Test of Conviction tries to resolve, it won't resolve and none of its effects will happen. You won't draw any cards."
    );
    for illegal in [true, false] {
        let mut t = TestGame::new(2);
        cast_mode(&mut t, P0, "Test of Conviction", 1, &[FOE]);
        if illegal {
            player_hexproof(&mut t, P1);
        }
        t.resolve_all();
        let drawn = if illegal { (0, 0) } else { (2, 1) };
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), drawn);
    }
    ruling!(
        "Test of Courage",
        "If the first mode is chosen and the target card is an illegal target as Test of Courage tries to resolve, it won't resolve and none of its effects will happen. You won't gain life."
    );
    for illegal in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.graveyard(P1, "Grizzly Bears");
        cast_mode(&mut t, P0, "Test of Courage", 0, &[e(bears)]);
        if illegal {
            let crypt = t.battlefield(P1, "Tormod's Crypt");
            t.activate(P1, crypt, 0, &[FOE]).unwrap();
            t.resolve();
        }
        assert_eq!(t.life(P0), 20);
        t.resolve_all();
        assert_eq!(t.zone(bears), Zone::Exile);
        assert_eq!(t.life(P0), if illegal { 20 } else { 22 });
    }
}

#[test]
fn pure_energys_counters_are_divided_as_its_cast() {
    cr!("601.2c", "601.2d");
    ruling!(
        "Pure Energy",
        "You choose the number of targets and how the counters will be distributed as you cast Pure Energy. Each target must receive at least one counter."
    );
    supported("Pure Energy");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Hill Giant");
    lands_for_cost(&mut t, P0, "Pure Energy");
    let card = t.hand(P0, "Pure Energy");
    let from = t.asked().len();
    // One counter on each is the only division: "two and none" isn't one.
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![2, 0]));
    t.cast(P0, card).targets(&[e(a), e(b)]).go();
    let offered = t.offered_since(from);
    assert!(offered
        .iter()
        .any(|(p, d)| *p == P0 && matches!(d, Decision::ChooseTargets { min: 1, max: 2, .. })));
    assert!(offered
        .iter()
        .all(|(_, d)| !matches!(d, Decision::Divide { min_each: 0, .. })));
    t.clear_answers();
    let from = t.asked().len();
    t.resolve_all();
    // Nothing is chosen as it resolves.
    assert!(t.offered_since(from).is_empty());
    assert_eq!((plus1(&t, a), plus1(&t, b)), (1, 1));
    // One target: both counters.
    cast_new(&mut t, P0, "Pure Energy", &[e(a)]);
    t.resolve_all();
    assert_eq!((plus1(&t, a), plus1(&t, b)), (3, 1));
}

#[test]
fn pure_energys_counter_for_an_illegal_target_is_lost() {
    cr!("601.2d", "608.2b");
    ruling!(
        "Pure Energy",
        "If you choose two targets for Pure Energy, and only one of the creatures remains a legal target as the spell tries to resolve, the original distribution of counters applies and the counter that would have been put on the illegal target is lost. It won't be put on the remaining legal target."
    );
    for gone in 0..2 {
        let mut t = TestGame::new(2);
        let two = [
            t.battlefield(P0, "Grizzly Bears"),
            t.battlefield(P0, "Hill Giant"),
        ];
        lands_for_cost(&mut t, P0, "Pure Energy");
        let card = t.hand(P0, "Pure Energy");
        t.cast(P0, card).targets(&[e(two[0]), e(two[1])]).go();
        cast_new(&mut t, P1, "Unsummon", &[e(two[gone])]);
        t.resolve();
        t.resolve_all();
        assert_eq!(plus1(&t, two[1 - gone]), 1);
        assert_eq!(plus1(&t, two[gone]), 0);
    }
}

// ---------------------------------------------------------------------------------------
// Beam me up
// ---------------------------------------------------------------------------------------

#[test]
fn a_marooned_creature_can_be_the_target_of_a_beamed_up_spell() {
    cr!("702.196a", "702.196b", "115.1");
    ruling!(
        "Marooned",
        "A permanent that \"can't be beamed up\" can't be returned to a player's hand to pay a beam me up cost. It can still be the target of spells that were cast using their beam me up abilities."
    );
    supported("Marooned");
    // Pure Energy in P0's graveyard; Grizzly Bears is marooned.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    attach_new(&mut t, P1, "Marooned", e(bears));
    let card = t.graveyard(P0, "Pure Energy");
    t.lands(P0, "Plains", 3);
    assert!(!can_cast(&mut t, P0, card, BEAM));
    assert!(t.cast(P0, card).method(BEAM).try_go().is_err());
    t.clear_answers();
    // Hill Giant pays, and the marooned creature is the target.
    let giant = t.battlefield(P0, "Hill Giant");
    assert!(can_cast(&mut t, P0, card, BEAM));
    let from = t.asked().len();
    t.answer_choose(P0, &[e(giant)]);
    let card = t.g.current(card);
    t.cast(P0, card).method(BEAM).targets(&[e(bears)]).go();
    for (_, d) in t.offered_since(from) {
        if let Decision::ChooseEntities { candidates, .. } = d {
            assert!(!candidates.contains(&e(bears)));
        }
    }
    assert_eq!(t.zone(giant), Zone::Hand(P0));
    t.resolve_all();
    assert_eq!(t.g.current(bears), bears);
    assert_eq!(plus1(&t, bears), 2);
    assert_eq!(t.zone(card), Zone::Exile);
    // Energize, beamed up by P1, returns it to its owner's hand: that isn't paying a cost.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    attach_new(&mut t, P1, "Marooned", e(bears));
    let giant = t.battlefield(P1, "Hill Giant");
    let card = t.graveyard(P1, "Energize");
    t.lands(P1, "Island", 4);
    t.set_step(P1, Step::PrecombatMain);
    t.answer_choose(P1, &[e(giant)]);
    t.cast(P1, card).method(BEAM).targets(&[e(bears)]).go();
    t.resolve_all();
    assert_eq!(t.zone(giant), Zone::Hand(P1));
    assert_eq!(t.zone(bears), Zone::Hand(P0));
}

// ---------------------------------------------------------------------------------------
// Costs
// ---------------------------------------------------------------------------------------

/// Chooses a flying counter where the kinds of counters to choose from have one.
fn flying_first(_: &mtg_engine::game::Game, d: &Decision) -> Option<Answer> {
    let Decision::ChooseOption { options, .. } = d else {
        return None;
    };
    let flying = options.iter().position(|o| o.contains("flying"))?;
    Some(Answer::Index(flying))
}

#[test]
fn data_removes_three_counters_of_any_kinds_from_any_creatures() {
    cr!("118.3", "602.2b", "122.1");
    ruling!(
        "Lieutenant Commander Data",
        "The counters you remove to pay the cost of Lieutenant Commander Data's last ability don't have to be the same kinds of counters, and they don't all have to be on the same creature. For example, you could remove a stun counter from one creature, a -1/-1 counter from another creature, and a +1/+1 counter from a third creature."
    );
    supported("Lieutenant Commander Data");
    let mut t = TestGame::new(2);
    let data = t.battlefield(P0, "Lieutenant Commander Data");
    let stunned = t.battlefield(P0, "Grizzly Bears");
    let shrunk = t.battlefield(P0, "Hill Giant");
    let grown = t.battlefield(P0, "Serra Angel");
    put_counters(&mut t, stunned, "stun", 1);
    put_counters(&mut t, shrunk, counters::MINUS1, 1);
    // Counters on an opponent's creature or on a noncreature permanent don't count.
    let theirs = t.battlefield(P1, "Grizzly Bears");
    put_counters(&mut t, theirs, counters::PLUS1, 3);
    let ingot = t.battlefield(P0, "Darksteel Ingot");
    put_counters(&mut t, ingot, "charge", 3);
    add_mana(&mut t, P0, ManaType::C, 1);
    assert!(t.activate(P0, data, 0, &[]).is_err());
    put_counters(&mut t, grown, counters::PLUS1, 1);
    t.activate(P0, data, 0, &[]).unwrap();
    for (id, kind) in [
        (stunned, "stun"),
        (shrunk, counters::MINUS1),
        (grown, counters::PLUS1),
    ] {
        assert_eq!(t.counters(id, kind), 0, "{kind}");
    }
    assert_eq!((plus1(&t, theirs), t.counters(ingot, "charge")), (3, 3));
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
    // With more counters than needed, the player chooses which: one of each kind from one
    // creature and one from another, leaving a stun counter and a +1/+1 counter.
    put_counters(&mut t, stunned, "stun", 2);
    put_counters(&mut t, stunned, "flying", 1);
    put_counters(&mut t, grown, counters::PLUS1, 2);
    add_mana(&mut t, P0, ManaType::C, 1);
    for from in [stunned, grown, stunned] {
        t.answer_choose(P0, &[e(from)]);
    }
    respond(&mut t, P0, flying_first);
    t.activate(P0, data, 0, &[]).unwrap();
    assert_eq!(t.counters(stunned, "stun"), 1);
    assert_eq!(t.counters(stunned, "flying"), 0);
    assert_eq!(plus1(&t, grown), 1);
}

#[test]
fn red_alert_costs_less_only_if_you_are_attacked() {
    cr!("601.2f", "508.1b", "506.2");
    ruling!(
        "Red Alert!",
        "The cost reduction ability of Red Alert! doesn't apply if creatures are attacking only planeswalkers you control and/or battles you're protecting."
    );
    supported("Red Alert!");
    // Whom each of P1's attackers attacks: 0 for P0, 1 for P0's planeswalker, 2 for the Siege
    // P0 protects, 3 for P2; and whether Red Alert! costs {R} rather than {2}{R}.
    for (attacks, less) in [
        (vec![0], true),
        (vec![1], false),
        (vec![2], false),
        (vec![1, 2], false),
        (vec![1, 0], true),
        (vec![3], false),
        (vec![3, 1, 0], true),
        (vec![], false),
    ] {
        let mut t = TestGame::new(3);
        let walker = t.battlefield(P0, "Chandra Nalaar");
        let siege = siege(&mut t, P1, P0);
        let whom = [YOU, e(walker), e(siege), Entity::Player(P2)];
        let attackers: Vec<(ObjectId, Entity)> = attacks
            .iter()
            .map(|a| (t.battlefield(P1, "Grizzly Bears"), whom[*a]))
            .collect();
        t.lands(P0, "Mountain", 3);
        let alert = t.hand(P0, "Red Alert!");
        t.set_step(P1, Step::PrecombatMain);
        if attackers.is_empty() {
            t.set_step(P1, Step::BeginningOfCombat);
        } else {
            attack_with(&mut t, &attackers);
        }
        t.cast_with(P0, alert, &[]).unwrap();
        let paid = 3 - untapped_lands(&t, P0);
        assert_eq!(paid, if less { 1 } else { 3 }, "{attacks:?}");
    }
}

// ---------------------------------------------------------------------------------------
// The number of differently named lands; X in the mana cost of a card in a graveyard
// ---------------------------------------------------------------------------------------

#[test]
fn the_destruction_of_praxis_counts_your_lands_once() {
    cr!("608.2h", "611.2c");
    ruling!(
        "The Destruction of Praxis",
        "The value of X is determined only once, as The Destruction of Praxis resolves."
    );
    supported("The Destruction of Praxis");
    // Five names (Swamp and Wastes among them) as it's cast, six as it resolves with Dryad
    // Arbor, a creature that dies from it: X is 6 for both sentences.
    let mut t = TestGame::new(2);
    lands_for_cost(&mut t, P0, "The Destruction of Praxis");
    for land in ["Plains", "Island", "Mountain"] {
        t.battlefield(P0, land);
    }
    let big = t.battlefield(P1, "Darksteel Colossus");
    let praxis = t.hand(P0, "The Destruction of Praxis");
    t.cast_with(P0, praxis, &[]).unwrap();
    let arbor = t.battlefield(P0, "Dryad Arbor");
    t.resolve_all();
    assert_eq!(t.zone(arbor), Zone::Graveyard(P0));
    assert_eq!(t.pt(big), (5, 5));
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 2);
    assert!(made.iter().all(|k| t.pt(*k) == (2, 1)));
    // More names later: the Colossus still gets -6/-6, and a creature that comes later
    // isn't affected.
    t.battlefield(P0, "Forest");
    t.battlefield(P0, "Rogue's Passage");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.settle();
    assert_eq!((t.pt(big), t.pt(bears)), ((5, 5), (2, 2)));
    // With five names, no tokens, though a sixth comes afterwards.
    let mut t = TestGame::new(2);
    for land in ["Plains", "Island", "Mountain"] {
        t.battlefield(P0, land);
    }
    let big = t.battlefield(P1, "Darksteel Colossus");
    cast_new(&mut t, P0, "The Destruction of Praxis", &[]);
    t.resolve_all();
    t.battlefield(P0, "Forest");
    t.settle();
    assert_eq!(t.pt(big), (6, 6));
    assert!(tokens(&t, P0).is_empty());
}

#[test]
fn x_is_0_for_a_card_in_a_graveyard() {
    cr!("107.3g", "202.3e");
    ruling!(
        "Resistance Is Futile",
        "If an artifact creature card in a graveyard has {X} in its cost, X is 0 for the purpose of determining its mana value."
    );
    // "Return target artifact creature card with mana value 3 or less from your graveyard".
    // Stonecoil Serpent ({X}) is one; Steel Hellkite ({6}) isn't.
    let mut t = TestGame::new(2);
    let serpent = t.graveyard(P0, "Stonecoil Serpent");
    let hellkite = t.graveyard(P0, "Steel Hellkite");
    let memnite = t.graveyard(P0, "Memnite");
    let from = t.asked().len();
    cast_mode(&mut t, P0, "Resistance Is Futile", 1, &[e(serpent)]);
    let offered = target_candidates(&t, P0, from).pop().unwrap();
    assert!(offered.contains(&e(serpent)) && offered.contains(&e(memnite)));
    assert!(!offered.contains(&e(hellkite)));
    // It enters with X = 0: a 0/0 that dies.
    t.resolve_all();
    assert_eq!(t.zone(serpent), Zone::Graveyard(P0));
    assert_ne!(t.g.current(serpent), serpent);

    ruling!(
        "U.S.S. Reliant, From Hell's Heart",
        "If a card in a graveyard has {X} in its cost, X is 0 for the purpose of determining its mana value."
    );
    // "return target creature card with mana value 4 or less from your graveyard to the
    // battlefield with a finality counter on it". Mistcutter Hydra ({X}{G}) enters with X =
    // 0 and dies, exiled by the finality counter.
    supported("U.S.S. Reliant, From Hell's Heart");
    let mut t = TestGame::new(2);
    let hydra = t.graveyard(P0, "Mistcutter Hydra");
    let wurm = t.graveyard(P0, "Craw Wurm");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let from = t.asked().len();
    t.answer_targets(P0, &[e(hydra)]);
    enter(&mut t, P0, "U.S.S. Reliant, From Hell's Heart");
    let offered = target_candidates(&t, P0, from).pop().unwrap();
    assert!(offered.contains(&e(hydra)) && offered.contains(&e(bears)));
    assert!(!offered.contains(&e(wurm)));
    t.resolve_all();
    assert_eq!(t.zone(hydra), Zone::Exile);
}

// ---------------------------------------------------------------------------------------
// Test of Priorities; Sacred Foundry
// ---------------------------------------------------------------------------------------

#[test]
fn test_of_priorities_returns_a_new_object() {
    cr!("400.7", "603.7", "704.5m", "704.5n", "122.2");
    ruling!(
        "Test of Priorities",
        "Auras attached to the exiled creature will be put into their owners' graveyards. Any Equipment will become unattached and remain on the battlefield. Any counters on the exiled creature will cease to exist. Once the card returns to the battlefield, it will be a new object with no connection to the card that was exiled."
    );
    // P0 controls P1's Hill Giant, with an Aura of each player's, Equipment and counters.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    crate::r_s06_common::give_control(&mut t, giant, P0);
    let mine = attach_new(&mut t, P0, "Unholy Strength", e(giant));
    let theirs = attach_new(&mut t, P1, "Unholy Strength", e(giant));
    let splitter = attach_new(&mut t, P0, "Bonesplitter", e(giant));
    put_counters(&mut t, giant, counters::PLUS1, 2);
    assert_eq!(t.pt(giant), (11, 7));
    cast_mode(&mut t, P0, "Test of Priorities", 1, &[e(giant)]);
    t.resolve_all();
    assert_eq!(t.zone(giant), Zone::Exile);
    assert_eq!(t.zone(mine), Zone::Graveyard(P0));
    assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
    assert!(t.on_battlefield(splitter));
    assert_eq!(attached_to(&t, splitter), None);
    assert_eq!(plus1(&t, giant), 0);
    // "Return that card ... under its owner's control at the beginning of the next end step."
    t.advance_to(P0, Step::End);
    assert_eq!(t.zone(giant), Zone::Exile);
    t.resolve_all();
    let back = t.g.current(giant);
    assert_ne!(back, giant);
    assert!(t.on_battlefield(back));
    assert_eq!(t.obj(back).controller, P1);
    assert_eq!(t.pt(back), (3, 3));
    assert_eq!((plus1(&t, back), t.graveyard_size(P1)), (0, 1));
    assert_eq!(attached_to(&t, splitter), None);
    // It isn't exiled again at a later end step.
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert_eq!(t.g.current(giant), back);
}

#[test]
fn sacred_foundry_has_basic_land_types_but_isnt_basic() {
    cr!("205.3i", "205.4c", "305.6");
    ruling!(
        "Sacred Foundry",
        "This land has two basic land types. It's not basic, so cards such as Final Frontier can't find it, but it does have the appropriate land types for effects such as that of Mistrise Village (from the Tarkir: Dragonstorm release)."
    );
    supported("Final Frontier");
    supported("Mistrise Village");
    // Final Frontier: "Search your library for a basic land card or Planet card".
    let mut t = TestGame::new(2);
    let foundry = t.library_top(P0, "Sacred Foundry");
    let plains = t.library_top(P0, "Plains");
    let mountain = t.library_top(P0, "Mountain");
    t.answer_choose_moved(P0, &[e(foundry)]);
    let from = t.asked().len();
    cast_new(&mut t, P0, "Final Frontier", &[]);
    t.resolve_all();
    let offered: Vec<Entity> = t
        .offered_since(from)
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(offered.contains(&e(plains)) && offered.contains(&e(mountain)));
    assert!(!offered.contains(&e(foundry)));
    assert!(named(&t, P0, "Sacred Foundry").is_empty());
    // Mistrise Village: "enters tapped unless you control a Mountain or a Forest".
    for (land, tapped) in [("Sacred Foundry", false), ("Plains", true)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, land);
        let village = enter(&mut t, P0, "Mistrise Village");
        assert_eq!(is_tapped(&t, village), tapped, "{land}");
    }
}
