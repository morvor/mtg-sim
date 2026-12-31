//! cards7-combat, further situations: what the rules decide for its cards (`combat_7.rs`)
//! in games with more players or teams, with other replacement effects, and when something
//! changes while an ability waits; the cards whose compiled form changed with the grammar
//! (Obsidian Fireheart, Mathas and Makeshift Mannequin; the cards that conjure one; Kitt
//! Kanto); and "a creature that fought this way" after several fights. Sokenzan and Valor's
//! Reach are in `tests/rulings/sokenzan.rs`.

use super::combat2_common::{attacks_now, declare, legal_attack};
use super::combat_7::*;
use super::combat_7_wordings::custom_card;
use super::libraries_7::{activate, asked, casts, rich};
use super::structure_seed_common::supported;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Decision;
use mtg_engine::keyword_impls::phase_in;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::*;

fn two_headed_giant() -> TestGame {
    TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]))
}

/// How many triggered abilities `id` has.
fn triggered(t: &TestGame, id: ObjectId) -> usize {
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Triggered(_)))
        .count()
}

/// P2's Geode Rager ("Landfall — Whenever a land you control enters, goad each creature
/// target player controls.") goads P1's creatures.
fn p2_goads_p1s_creatures(t: &mut TestGame) {
    supported("Geode Rager");
    t.battlefield(P2, "Geode Rager");
    t.answer_targets(P2, &[pl(P1)]);
    t.enter(P2, "Forest");
    t.settle();
    t.resolve_all();
}

/// The next step in which a player gets priority.
fn next_step(t: &mut TestGame) -> Step {
    let n = t.g.turn.step_log.len();
    let ok = t.g.run_until(1000, |g| {
        g.turn.step_log.len() != n && g.turn.stage == Stage::Priority
    });
    assert!(ok);
    t.g.turn.step
}

// --- Balefang the Unslayable ---------------------------------------------------------

#[test]
fn balefangs_angel_stays_goaded_once_the_player_who_goaded_it_has_left() {
    cr!("611.2a", "701.15b", "508.1d", "800.4a");
    // "For the rest of the game": P0 leaving takes Balefang, not the effect on P1's Angel.
    // There's no player it can't attack any more, and it must attack.
    let mut t = TestGame::new(4);
    let (b, angels) = balefang(&mut t);
    t.g.lose_game(P0);
    t.settle();
    assert!(!t.on_battlefield(b));
    for _ in 0..2 {
        t.advance_to(P1, Step::BeginningOfCombat);
        assert!(!legal_attack(&mut t, &[]));
        assert!(legal_attack(&mut t, &[(angels[0], pl(P2))]));
        assert!(legal_attack(&mut t, &[(angels[0], pl(P3))]));
        t.advance_to(P2, Step::Upkeep);
    }
}

#[test]
fn balefangs_token_is_tapped_and_goaded_whatever_it_is_and_whoever_gets_it() {
    cr!("614.1a", "701.15b", "111.2");
    ruling!(
        "Divine Visitation",
        "Anything else specified in the effect creating the token (such as tapped, attacking, \"That token gains haste,\" or \"Exile that token at end of combat\") still applies."
    );
    // P1's Divine Visitation: "If one or more creature tokens would be created under your
    // control, that many 4/4 white Angel creature tokens with flying and vigilance are
    // created instead."
    supported("Divine Visitation");
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Divine Visitation");
    let (_, baneslayers) = balefang(&mut t);
    assert!(baneslayers.is_empty());
    let angels = t.named_on_battlefield("Angel Token");
    let [angel] = angels[..] else {
        panic!("{angels:?}")
    };
    assert_eq!(t.pt(angel), (4, 4));
    assert_eq!(t.obj_now(angel).controller, P1);
    assert!(t.obj_now(angel).tapped);
    assert_eq!(t.g.goaders(angel), vec![P0]);
    // P2's Crafty Cutpurse: "When this creature enters, each token that would be created
    // under an opponent's control this turn is created under your control instead." P1
    // creates and owns it, but it's P2's to control, and P2 must attack P1 with it.
    interp!("who-creates-a-token-that-enters-under-another-players-control");
    supported("Crafty Cutpurse");
    let mut t = TestGame::new(3);
    t.enter(P2, "Crafty Cutpurse");
    t.resolve_all();
    let (_, angels) = balefang(&mut t);
    let [angel] = angels[..] else {
        panic!("{angels:?}")
    };
    let o = t.obj_now(angel);
    assert_eq!((o.owner, o.controller), (P1, P2));
    assert!(o.tapped);
    assert_eq!(t.g.goaders(angel), vec![P0]);
    t.advance_to(P2, Step::BeginningOfCombat);
    assert!(!legal_attack(&mut t, &[]));
    assert!(!legal_attack(&mut t, &[(angel, pl(P0))]));
    assert!(legal_attack(&mut t, &[(angel, pl(P1))]));
}

// --- Kang, Suspicious Captain --------------------------------------------------------

#[test]
fn kang_lost_and_back_while_its_ability_waits_goads_nothing() {
    cr!("611.2b", "702.26f");
    interp!("for-as-long-as-checked-continually-from-activation");
    interp!("phasing-out-ends-a-waiting-for-as-long-as-duration");
    for phase in [false, true] {
        let mut t = TestGame::new(3);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let k = kang(&mut t, bears);
        if phase {
            phase_out(&mut t, k);
            phase_in(&mut t.g, k);
            t.settle();
        } else {
            give(&mut t, k, P1);
            give(&mut t, k, P0);
        }
        assert!(!phased_out(&t, k));
        assert_eq!((t.obj_now(k).controller, t.stack_len()), (P0, 1));
        t.resolve_all();
        assert!(t.g.goaders(k).is_empty(), "phase: {phase}");
        assert!(t.g.goaders(bears).is_empty(), "phase: {phase}");
    }
}

#[test]
fn kangs_other_creature_phasing_out_stays_goaded() {
    cr!("702.26d", "702.26f", "611.2b");
    // The duration is about Kang. The Bears, phased out and in again, is still goaded.
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    kang(&mut t, bears);
    t.resolve_all();
    phase_out(&mut t, bears);
    t.advance_to(P1, Step::BeginningOfCombat);
    assert!(!phased_out(&t, bears));
    assert_eq!(t.g.goaders(bears), vec![P0]);
    assert!(!legal_attack(&mut t, &[]));
    assert!(!legal_attack(&mut t, &[(bears, pl(P0))]));
}

#[test]
fn kang_counts_one_attack_of_any_goaded_creatures() {
    cr!("603.2c", "508.1m", "701.15b", "701.15c");
    // "Whenever one or more goaded creatures attack": P1's Bears is goaded by P0 (Kang) and
    // P2, P1's Giant by P2 only; P2's Turtle by nobody.
    for (attack, triggers) in [
        (vec![0, 1], 1),
        (vec![1], 1),
        (vec![0], 1),
        (vec![2], 0),
        (vec![], 0),
    ] {
        let mut t = TestGame::new(3);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let k = kang(&mut t, bears);
        t.resolve_all();
        let giant = t.battlefield(P1, "Hill Giant");
        p2_goads_p1s_creatures(&mut t);
        assert_eq!(t.g.goaders(bears), vec![P2, P0]);
        assert_eq!(t.g.goaders(giant), vec![P2]);
        let turtle = t.battlefield(P2, "Horned Turtle");
        let mine = [bears, giant, turtle];
        let p = if attack == [2] { P2 } else { P1 };
        // The other goaded creatures can't attack (they're tapped).
        for (i, x) in mine.iter().enumerate() {
            t.g.objects[x.0 as usize].tapped = !attack.contains(&i);
        }
        super::combat2_common::to_combat(&mut t, p);
        let decl: Vec<_> = attack.iter().map(|i| (mine[*i], pl(P0))).collect();
        assert!(legal_attack(&mut t, &decl), "{attack:?}");
        if attack.is_empty() {
            continue;
        }
        t.answer_targets(P0, &[ob(k)]);
        assert_eq!(declare(&mut t, p, &decl).len(), attack.len());
        t.settle();
        assert_eq!(t.stack_len(), triggers, "{attack:?}");
        t.resolve_all();
        assert_eq!(t.counters(k, "+1/+1"), triggers as u32, "{attack:?}");
    }
}

#[test]
fn a_creature_the_same_player_goaded_twice_stays_goaded_until_the_later_end() {
    cr!("701.15a", "701.15b", "701.15c", "701.15d", "611.2a");
    interp!("goaded-again-by-the-same-player-for-longer");
    // P0 goads P1's Bears until P0's next turn (Disrupt Decorum) and, before or after that,
    // for as long as P0 controls Kang.
    supported("Disrupt Decorum");
    for kang_first in [false, true] {
        let mut t = TestGame::new(3);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let mut k = None;
        for with_kang in [kang_first, !kang_first] {
            if with_kang {
                k = Some(kang(&mut t, bears));
            } else {
                casts(&mut t, P0, "Disrupt Decorum", None);
            }
            t.resolve_all();
            assert_eq!(t.g.goaders(bears), vec![P0]);
        }
        let k = k.unwrap();
        // Goaded by P0 once, all the same: with P2 goading it too, P1 may attack either.
        p2_goads_p1s_creatures(&mut t);
        t.advance_to(P1, Step::BeginningOfCombat);
        assert!(!legal_attack(&mut t, &[]));
        assert!(legal_attack(&mut t, &[(bears, pl(P0))]));
        assert!(legal_attack(&mut t, &[(bears, pl(P2))]));
        if kang_first {
            // Kang leaves: the sorcery's goad lasts until P0's next turn, as it says.
            destroy(&mut t, k);
            t.advance_to(P2, Step::End);
            assert_eq!(t.g.goaders(bears), vec![P0]);
            t.advance_to(P0, Step::Upkeep);
            assert!(t.g.goaders(bears).is_empty());
        } else {
            // P0's next turn ends the sorcery's goad, not Kang's.
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(t.g.goaders(bears), vec![P0]);
            destroy(&mut t, k);
            assert!(t.g.goaders(bears).is_empty());
        }
    }
}

// --- Tuvok, Chief Tactical Officer ---------------------------------------------------

#[test]
fn tuvok_ignores_requirements_and_restrictions_on_attacking() {
    cr!("508.7b", "508.1c", "701.15b");
    ruling!(
        "Tuvok, Chief Tactical Officer",
        "Reselecting which player or permanent a creature is attacking ignores all requirements, restrictions, and costs associated with attacking."
    );
    // P2 goaded P1's Bears, which so attacks a player other than P2 if able, and has a Form
    // of the Dragon ("Creatures without flying can't attack you.").
    supported("Form of the Dragon");
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P2, "Form of the Dragon");
    p2_goads_p1s_creatures(&mut t);
    super::combat2_common::to_combat(&mut t, P1);
    assert!(!legal_attack(&mut t, &[(bears, pl(P2))]));
    tuvok(&mut t, &[(bears, pl(P0))], &[bears]);
    t.answer_choose(P0, &[pl(P2)]);
    t.resolve_all();
    assert_eq!(attacks_now(&t), vec![(bears, pl(P2))]);
}

#[test]
fn tuvok_leaves_a_creature_removed_from_combat_alone() {
    cr!("608.2b", "506.4", "508.7");
    // Two targets, of which the first is removed from combat while the ability waits: only
    // the other is redirected (one choice). Then both of them.
    for removed in [1, 2] {
        let mut t = TestGame::new(3);
        let giant = t.battlefield(P1, "Hill Giant");
        let bears = t.battlefield(P1, "Grizzly Bears");
        tuvok(&mut t, &[(giant, pl(P0)), (bears, pl(P0))], &[giant, bears]);
        for x in &[giant, bears][..removed] {
            mtg_engine::combat::remove_from_combat(&mut t.g, *x);
        }
        let choices = |t: &TestGame| asked(t, P0, |d| matches!(d, Decision::ChooseEntities { .. }));
        let before = choices(&t);
        t.answer_choose(P0, &[pl(P2)]);
        t.resolve_all();
        assert_eq!(choices(&t) - before, 2 - removed);
        let still = if removed == 1 {
            vec![(bears, pl(P2))]
        } else {
            vec![]
        };
        assert_eq!(attacks_now(&t), still);
    }
}

// --- T'Pring, Never Parted -----------------------------------------------------------

#[test]
fn tprings_creatures_fight_without_power_and_count_if_they_die_as_creatures() {
    cr!("701.14a", "603.2", "603.10a", "700.4");
    // Two Walls of Stone (0/8) fight: no damage, but they fought. One becomes a Food that
    // isn't a creature (Sugar Coat) and is destroyed: no creature died. The rulings read
    // "whenever a creature with a coin counter on it dies" (Athreos, Shroud-Veiled) and
    // "whenever a creature dealt damage by this creature this turn dies" (Sengir Vampire)
    // the same way: as a creature dies, was it one of those?
    supported("Sugar Coat");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Wall of Stone");
    let b = t.battlefield(P1, "Wall of Stone");
    tpring(&mut t, a, b);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!((t.obj_now(a).damage, t.obj_now(b).damage), (0, 0));
    casts(&mut t, P1, "Sugar Coat", Some(ob(a)));
    t.resolve_all();
    assert!(!t.obj_now(a).is_creature());
    destroy(&mut t, a);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 0);
    destroy(&mut t, b);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn every_creature_that_fought_in_any_of_the_fights_fought_this_way() {
    cr!("701.14a", "603.7a", "608.2c");
    let spell = |text: &str| custom_card("Brawl Drill", "Sorcery", None, text);
    // Ezuri's Predation's fights, one pair after another: tokens 4/4 against a Grizzly
    // Bears, a Craw Wurm (6/4) and a Horned Turtle (1/4). The three and one token die.
    let mut t = TestGame::new(2);
    for n in ["Grizzly Bears", "Craw Wurm", "Horned Turtle"] {
        t.battlefield(P1, n);
    }
    let c = spell("For each creature your opponents control, create a 4/4 green Phyrexian Beast creature token. Each of those tokens fights a different one of those creatures. Whenever a creature that fought this way dies this turn, draw a card.");
    let c = t.custom(P0, c, Zone::Hand(P0));
    t.cast(P0, c).go();
    t.resolve_all();
    let left: Vec<_> = t.g.permanents().map(|o| o.controller).collect();
    assert_eq!(left, vec![P0, P0]);
    assert_eq!(t.hand_size(P0), 4);
    // Two fights: a Hill Giant against a Grizzly Bears, then the other way round. Both
    // Bears die now, and a Giant later in the turn.
    let mut t = TestGame::new(2);
    let mine = ["Hill Giant", "Grizzly Bears"].map(|n| t.battlefield(P0, n));
    let theirs = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P1, n));
    let c = spell("Target creature you control fights target creature you don't control. Then another target creature you control fights another target creature you don't control. Whenever a creature that fought this way dies this turn, draw a card.");
    let c = t.custom(P0, c, Zone::Hand(P0));
    for x in [mine[0], theirs[0], mine[1], theirs[1]] {
        t.answer_targets(P0, &[ob(x)]);
    }
    t.cast(P0, c).go();
    t.resolve_all();
    assert!(!t.on_battlefield(mine[1]) && !t.on_battlefield(theirs[0]));
    assert_eq!(t.hand_size(P0), 2);
    destroy(&mut t, mine[0]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 3);
}

// --- Merciful Mandate ----------------------------------------------------------------

/// P1 attacks P0 with `attacker`; P0 casts Merciful Mandate once what triggered has
/// resolved, and ends the combat phase. The step the turn goes on to.
fn mandate_ends_combat(t: &mut TestGame, attacker: ObjectId) -> Step {
    supported("Merciful Mandate");
    let turn = t.g.turn.number;
    declare(t, P1, &[(attacker, pl(P0))]);
    t.resolve_all();
    casts(t, P0, "Merciful Mandate", None);
    t.answer_yes(P0, true);
    t.resolve_all();
    let step = next_step(t);
    assert_eq!(t.g.turn.number, turn);
    // The beginning of the next combat phase: what triggers there resolves first.
    if step == Step::BeginningOfCombat {
        t.resolve_all();
    }
    step
}

#[test]
fn merciful_mandate_with_additional_phases_goes_on_to_the_next_one() {
    cr!("725.2d", "500.8", "505.1a");
    ruling!(
        "Merciful Mandate",
        "(In some unusual cases involving additional combats and main phases, the game may skip straight to the next combat, a third or subsequent postcombat main phase, or the end step.)"
    );
    // P1's Aurelia: "Whenever Aurelia attacks for the first time each turn, untap all
    // creatures you control. After this phase, there is an additional combat phase." The
    // second combat phase follows the first one with no main phase between them.
    supported("Aurelia, the Warleader");
    let mut t = TestGame::new(2);
    let aurelia = t.battlefield(P1, "Aurelia, the Warleader");
    assert_eq!(
        mandate_ends_combat(&mut t, aurelia),
        Step::BeginningOfCombat
    );
    assert_eq!(mandate_ends_combat(&mut t, aurelia), Step::PostcombatMain);
    // In that main phase P1 casts Relentless Assault ("After this main phase, there is an
    // additional combat phase followed by an additional main phase."): the main phase after
    // it is the turn's third.
    supported("Relentless Assault");
    casts(&mut t, P1, "Relentless Assault", None);
    t.resolve_all();
    assert_eq!(next_step(&mut t), Step::BeginningOfCombat);
    assert_eq!(mandate_ends_combat(&mut t, aurelia), Step::PostcombatMain);
    // And then Full Throttle ("After this main phase, there are two additional combat
    // phases."): a combat phase, another one, and the end step.
    casts(&mut t, P1, "Full Throttle", None);
    t.resolve_all();
    assert_eq!(next_step(&mut t), Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(
        mandate_ends_combat(&mut t, aurelia),
        Step::BeginningOfCombat
    );
    assert_eq!(mandate_ends_combat(&mut t, aurelia), Step::End);
    assert_eq!(t.life(P0), 20);
}

// --- Peace in Our Time ---------------------------------------------------------------

#[test]
fn peace_in_our_time_with_teams_stops_only_the_player_who_draws() {
    cr!("805.4d", "805.10a", "805.10b", "508.6");
    // P2 and P3 take their turn together: one ability for each of them. P2 draws, P3
    // doesn't: only creatures P2 controls can't attack.
    let mut t = two_headed_giant();
    let e = peace(&mut t);
    let a = t.battlefield(P2, "Grizzly Bears");
    let b = t.battlefield(P3, "Hill Giant");
    t.set_step(P2, Step::PrecombatMain);
    t.advance_to(P2, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    let hands = (t.hand_size(P2), t.hand_size(P3));
    t.answer_yes(P2, true);
    t.answer_yes(P3, false);
    t.resolve_all();
    assert_eq!((t.hand_size(P2), t.hand_size(P3)), (hands.0 + 1, hands.1));
    assert_eq!(t.counters(e, "peace"), 1);
    assert!(!legal_attack(&mut t, &[(a, pl(P0))]));
    assert!(!legal_attack(&mut t, &[(a, pl(P0)), (b, pl(P1))]));
    assert!(legal_attack(&mut t, &[(b, pl(P1))]));
}

#[test]
fn peace_in_our_time_with_the_draw_replaced_they_still_cant_attack() {
    cr!("118.12", "702.52a", "508.1c");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // P1 chooses to draw and dredges a Stinkweed Imp instead ("Dredge 5").
    let mut t = TestGame::new(2);
    let e = peace(&mut t);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    t.graveyard(P1, "Stinkweed Imp");
    t.advance_to(P1, Step::BeginningOfCombat);
    let hand = t.hand_size(P1);
    t.answer_yes(P1, true);
    t.answer_yes(P1, true);
    t.resolve_all();
    assert!(t.in_hand(P1, "Stinkweed Imp"));
    assert_eq!((t.hand_size(P1), t.graveyard_size(P1)), (hand + 1, 5));
    assert_eq!(t.counters(e, "peace"), 1);
    assert!(!legal_attack(&mut t, &[(bears, pl(P0))]));
}

#[test]
fn peace_in_our_time_gone_before_the_player_draws() {
    cr!("113.7a", "508.1c", "608.2c");
    // The ability resolves without it: P1 may draw, and then can't attack. A card in the
    // graveyard isn't "this enchantment" and gets no counter.
    let mut t = TestGame::new(2);
    let e = peace(&mut t);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    destroy(&mut t, e);
    let hand = t.hand_size(P1);
    t.answer_yes(P1, true);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand + 1);
    assert!(!legal_attack(&mut t, &[(bears, pl(P0))]));
    assert!(t.in_graveyard(P0, "Peace in Our Time"));
    assert_eq!(t.counters(e, "peace"), 0);
}

// --- Teferi's Reproach ---------------------------------------------------------------

#[test]
fn teferis_reproach_with_an_illegal_target_does_nothing_and_isnt_exiled() {
    cr!("608.2b", "702.18a");
    // P1 gains shroud in response (Gilded Light).
    supported("Gilded Light");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    casts(&mut t, P0, "Teferi's Reproach", Some(pl(P1)));
    casts(&mut t, P1, "Gilded Light", None);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Teferi's Reproach"));
    assert!(!phased_out(&t, bears));
    t.g.gain_life(P1, 1);
    assert_eq!(t.life(P1), 21);
}

#[test]
fn teferis_reproach_on_one_player_of_a_team() {
    cr!("810.9g", "810.9h", "702.16b", "702.16e", "810.9");
    // The team's life total can't change, but only P2 has protection, and only what P2
    // controls phases out.
    let mut t = two_headed_giant();
    let theirs = t.battlefield(P2, "Grizzly Bears");
    let partners = t.battlefield(P3, "Grizzly Bears");
    let mine = t.battlefield(P0, "Hill Giant");
    let life = t.life(P2);
    casts(&mut t, P0, "Teferi's Reproach", Some(pl(P2)));
    t.resolve_all();
    assert!(phased_out(&t, theirs) && !phased_out(&t, partners));
    for p in [P2, P3] {
        t.g.gain_life(p, 3);
        assert_eq!((t.life(P2), t.life(P3)), (life, life));
        t.g.lose_life(p, 3);
        assert_eq!((t.life(P2), t.life(P3)), (life, life));
        assert!(!t.g.can_pay_life(p, 1) && t.g.can_pay_life(p, 0));
    }
    for (p, dealt) in [(P2, false), (P3, true)] {
        let from = t.g.turn_events.len();
        t.g.deal_damage(mine, pl(p), 3, false);
        t.settle();
        let damaged = t.g.turn_events[from..].iter().any(
            |e| matches!(e, mtg_engine::events::Event::Damage { target, .. } if *target == pl(p)),
        );
        assert_eq!(damaged, dealt, "{p}");
        assert_eq!(t.life(P2), life);
    }
    // Their next turn ends it.
    t.advance_to(P2, Step::Upkeep);
    assert!(!phased_out(&t, theirs));
    t.g.lose_life(P3, 3);
    assert_eq!(t.life(P2), life - 3);
}

// --- U.S.S. Defiant, Mirror Migrant ---------------------------------------------------

#[test]
fn uss_defiant_phased_out_and_in_is_the_same_permanent() {
    cr!("702.26d", "702.26a");
    // Its ability doesn't trigger again as it phases in, its counters stay, and phasing in
    // under its own effect it can attack if it's a creature by then.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[ob(bears)]);
    let d = t.enter(P0, "U.S.S. Defiant, Mirror Migrant");
    t.settle();
    t.g.add_counters(ob(d), "charge", 8, None);
    t.resolve_all();
    assert!(phased_out(&t, d) && phased_out(&t, bears));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    assert!(!phased_out(&t, d) && !phased_out(&t, bears));
    assert_eq!(t.counters(d, "charge"), 8);
    assert!(t.obj_now(d).is_creature() && t.obj_now(d).has_keyword(KeywordKind::Flying));
    assert!(legal_attack(&mut t, &[(d, pl(P1)), (bears, pl(P1))]));
}

// --- Selenia, the Cursed Heart -------------------------------------------------------

#[test]
fn selenias_curse_doubles_life_paid_and_the_difference_to_a_lower_total() {
    cr!("119.4", "119.5", "614.1a");
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Selenia, the Cursed Heart");
    selenia_dies(&mut t, s).expect("a Curse");
    // P1's Arguel's Blood Fast: "{1}{B}, Pay 2 life: Draw a card." Paying life is losing it.
    let fast = t.battlefield(P1, "Arguel's Blood Fast");
    rich(&mut t, P1);
    assert!(activate(&mut t, P1, fast, &[]));
    assert_eq!(t.life(P1), 16);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), 1);
    // P0's Sorin Markov: "Target opponent's life total becomes 10." P1 would lose 6 life.
    let sorin = t.battlefield(P0, "Sorin Markov");
    t.g.add_counters(ob(sorin), "loyalty", 4, None);
    t.activate(P0, sorin, 1, &[pl(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 4);
}

#[test]
fn selenias_curse_has_its_name_whatever_the_dying_creature_is_called() {
    cr!("111.3", "111.4", "707.2");
    // P0's Sakashima the Impostor enters as a copy of P1's Selenia, "except its name is
    // Sakashima the Impostor". The name in its ability isn't its own.
    supported("Sakashima the Impostor");
    let mut t = TestGame::new(2);
    let real = t.battlefield(P1, "Selenia, the Cursed Heart");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[ob(real)]);
    let copy = t.enter(P0, "Sakashima the Impostor");
    t.settle();
    assert_eq!(t.obj_now(copy).chars.name, "Sakashima the Impostor");
    let c = selenia_dies(&mut t, copy).expect("a token with that name");
    let o = t.obj_now(c);
    assert_eq!((o.controller, o.attached_to), (P0, Some(pl(P1))));
    t.g.lose_life(P1, 1);
    assert_eq!(t.life(P1), 18);
}

#[test]
fn selenias_curse_under_the_cursed_players_control_still_curses_them() {
    cr!("111.2", "303.4b", "614.1a");
    interp!("who-creates-a-token-that-enters-under-another-players-control");
    // P1's Crafty Cutpurse takes the token P0 creates: P1 controls the Curse attached to
    // P1, which P0 owns, and P1 is the player who loses twice as much.
    supported("Crafty Cutpurse");
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Selenia, the Cursed Heart");
    t.enter(P1, "Crafty Cutpurse");
    t.resolve_all();
    let c = selenia_dies(&mut t, s).expect("a Curse");
    let o = t.obj_now(c);
    assert_eq!((o.owner, o.controller), (P0, P1));
    assert_eq!(o.attached_to, Some(pl(P1)));
    t.g.lose_life(P0, 1);
    t.g.lose_life(P1, 1);
    assert_eq!((t.life(P0), t.life(P1)), (19, 18));
}

// --- Olinda the Oblivious ------------------------------------------------------------

#[test]
fn two_of_olindas_abilities_choosing_one_creature_give_it_one_ability() {
    cr!("608.2b", "115.1", "603.2");
    // P0's Panharmonicon: the ability triggers twice, both times choosing P1's Bears. The
    // first puts an odor counter on it, so the second has an illegal target.
    supported("Panharmonicon");
    supported("Olinda the Oblivious");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Panharmonicon");
    let a = t.battlefield(P1, "Grizzly Bears");
    for _ in 0..2 {
        t.answer_targets(P0, &[ob(a)]);
    }
    t.enter(P0, "Olinda the Oblivious");
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert_eq!(t.counters(a, ODOR), 1);
    assert_eq!(upkeep(&mut t, P1), 1);
    assert_eq!(t.life(P1), 18);
}

#[test]
fn a_creature_with_an_odor_counter_that_phases_out_or_is_copied() {
    cr!("702.26f", "707.2", "611.2b");
    // Phased out and in, it still has the counter; the effect has ended.
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    olinda(&mut t, &[a]);
    assert_eq!(triggered(&t, a), 1);
    phase_out(&mut t, a);
    assert_eq!(upkeep(&mut t, P1), 0);
    assert!(!phased_out(&t, a));
    assert_eq!((t.counters(a, ODOR), triggered(&t, a)), (1, 0));
    assert_eq!(t.life(P1), 20);
    // P1's Clone copies the Bears: neither the counter nor the ability is copied, and
    // giving the Clone an odor counter doesn't give it the ability.
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    olinda(&mut t, &[a]);
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[ob(a)]);
    let clone = t.enter(P1, "Clone");
    t.settle();
    assert_eq!(t.obj_now(clone).chars.name, "Grizzly Bears");
    assert_eq!(t.counters(clone, ODOR), 0);
    t.g.add_counters(ob(clone), ODOR, 1, None);
    assert_eq!((triggered(&t, clone), triggered(&t, a)), (0, 1));
    assert_eq!(upkeep(&mut t, P1), 1);
}

// --- The Unluckiest Planeswalker (the second half of its last ability) -----------------

#[test]
fn unluckiest_moves_all_the_auras_at_once() {
    cr!("608.2f", "613.7e", "613.7m");
    // P1's Aura came first, then P0's: both become attached at the same time, so the active
    // player's gets the earlier timestamp.
    let mut t = TestGame::new(2);
    let a = curse_on(&mut t, P1, "Curse of Vitality", P0);
    let b = curse_on(&mut t, P0, "Curse of Leeches", P0);
    assert!(t.obj_now(a).timestamp < t.obj_now(b).timestamp);
    unload(&mut t, &[]);
    assert_eq!((on(&t, a), on(&t, b)), (Some(pl(P1)), Some(pl(P1))));
    assert!(t.obj_now(b).timestamp < t.obj_now(a).timestamp);
}

#[test]
fn unluckiest_with_an_aura_that_enchants_its_controllers_opponents() {
    cr!("702.5a", "303.4j", "701.3b");
    // P1's Psychic Possession ("Enchant opponent") on P0. With three players, P2 is the only
    // opponent of P0's that is one of P1's too. With two there is none, and it stays.
    for players in [3, 2] {
        let mut t = TestGame::new(players);
        let a = curse_on(&mut t, P1, "Psychic Possession", P0);
        unload(&mut t, &[]);
        let expected = if players == 3 { P2 } else { P0 };
        assert_eq!(on(&t, a), Some(pl(expected)));
        assert!(t.on_battlefield(a));
    }
}

// --- The Guardian of Forever ----------------------------------------------------------

#[test]
fn guardian_of_forever_returns_both_cards_of_a_melded_permanent() {
    cr!("713.8", "713.8c", "400.7j");
    // Chittering Host, melded from Graf Rats and Midnight Scavengers.
    let mut t = TestGame::new(2);
    let rats = t.exile(P0, "Graf Rats");
    let scavengers = t.exile(P0, "Midnight Scavengers");
    let host = mtg_engine::merge::meld(&mut t.g, rats, scavengers, card("Chittering Host"), P0)
        .expect("meld");
    t.g.recompute();
    t.settle();
    t.resolve_all();
    guardian(&mut t, host);
    assert!(t.in_graveyard(P0, "Graf Rats") && t.in_graveyard(P0, "Midnight Scavengers"));
    t.advance_to(P0, Step::End);
    t.answer_targets(P0, &[]);
    t.resolve_all();
    for n in ["Graf Rats", "Midnight Scavengers"] {
        assert_eq!(t.named_on_battlefield(n).len(), 1, "{n}");
    }
    assert!(t.named_on_battlefield("Chittering Host").is_empty());
}

// --- "For as long as it has a [kind] counter on it" on the cards that had another form ---

/// P0's Obsidian Fireheart puts a blaze counter on P1's Mountain (if one can be put).
fn blazed(t: &mut TestGame) -> (ObjectId, ObjectId) {
    supported("Obsidian Fireheart");
    let fireheart = t.battlefield(P0, "Obsidian Fireheart");
    let land = t.battlefield(P1, "Mountain");
    rich(t, P0);
    assert!(activate(t, P0, fireheart, &[ob(land)]));
    t.resolve_all();
    (fireheart, land)
}

/// P0 returns a Grizzly Bears with Makeshift Mannequin.
fn mannequin(t: &mut TestGame) -> ObjectId {
    supported("Makeshift Mannequin");
    let card = t.graveyard(P0, "Grizzly Bears");
    casts(t, P0, "Makeshift Mannequin", Some(ob(card)));
    t.resolve_all();
    t.named_on_battlefield("Grizzly Bears")[0]
}

/// Whether P0's creature `id` is sacrificed as it becomes the target of a Giant Growth.
fn sacrificed_if_targeted(t: &mut TestGame, id: ObjectId) -> bool {
    casts(t, P0, "Giant Growth", Some(ob(id)));
    t.settle();
    t.resolve_all();
    !t.on_battlefield(id)
}

#[test]
fn a_counter_taken_away_and_put_back_doesnt_bring_the_ability_back() {
    cr!("611.2b", "603.2");
    let put = |t: &mut TestGame, id: ObjectId, kind: &str, again: bool| {
        assert_eq!(t.g.remove_counters(ob(id), kind, 1), 1);
        t.settle();
        if again {
            t.g.add_counters(ob(id), kind, 1, None);
            t.settle();
        }
    };
    // Obsidian Fireheart: the land no longer burns P1, until the Fireheart does it again.
    let mut t = TestGame::new(2);
    let (fireheart, land) = blazed(&mut t);
    assert_eq!(triggered(&t, land), 1);
    put(&mut t, land, "blaze", true);
    assert_eq!(triggered(&t, land), 0);
    assert_eq!(upkeep(&mut t, P1), 0);
    put(&mut t, land, "blaze", false);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(activate(&mut t, P0, fireheart, &[ob(land)]));
    t.resolve_all();
    assert_eq!(triggered(&t, land), 1);
    assert_eq!(upkeep(&mut t, P1), 1);
    assert_eq!(t.life(P1), 19);
    // Makeshift Mannequin: the creature is no longer sacrificed.
    for (removed, sacrificed) in [(false, true), (true, false)] {
        let mut t = TestGame::new(2);
        let bears = mannequin(&mut t);
        assert_eq!(t.counters(bears, "mannequin"), 1);
        if removed {
            put(&mut t, bears, "mannequin", true);
            assert_eq!(t.counters(bears, "mannequin"), 1);
        }
        assert_eq!(sacrificed_if_targeted(&mut t, bears), sacrificed);
    }
}

#[test]
fn if_no_counter_can_be_put_the_ability_never_begins() {
    cr!("611.2b", "614.17");
    // Solemnity: "Counters can't be put on artifacts, creatures, enchantments, or lands." It
    // leaves, and each gets the counter from elsewhere: too late.
    let later = |t: &mut TestGame, solemnity: ObjectId, id: ObjectId, kind: &str| {
        assert_eq!(t.counters(id, kind), 0);
        destroy(t, solemnity);
        t.g.add_counters(ob(id), kind, 1, None);
        t.settle();
        assert_eq!((t.counters(id, kind), triggered(t, id)), (1, 0), "{kind}");
    };
    let mut t = TestGame::new(2);
    let solemnity = t.battlefield(P0, "Solemnity");
    let (_, land) = blazed(&mut t);
    later(&mut t, solemnity, land, "blaze");
    assert_eq!(upkeep(&mut t, P1), 0);

    let mut t = TestGame::new(2);
    let solemnity = t.battlefield(P0, "Solemnity");
    let bears = mannequin(&mut t);
    later(&mut t, solemnity, bears, "mannequin");
    assert!(!sacrificed_if_targeted(&mut t, bears));

    supported("Mathas, Fiend Seeker");
    let mut t = TestGame::new(2);
    let solemnity = t.battlefield(P0, "Solemnity");
    t.battlefield(P0, "Mathas, Fiend Seeker");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[ob(bears)]);
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    later(&mut t, solemnity, bears, "bounty");
    destroy(&mut t, bears);
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.life(P0)), (0, 20));
}

#[test]
fn a_land_that_copies_the_burning_one_doesnt_burn() {
    cr!("707.2", "611.2b", "702.26f");
    // P1's Thespian's Stage: "{2}, {T}: This land becomes a copy of target land, except it
    // has this ability."
    supported("Thespian's Stage");
    let mut t = TestGame::new(2);
    let (_, land) = blazed(&mut t);
    let stage = t.battlefield(P1, "Thespian's Stage");
    rich(&mut t, P1);
    t.activate(P1, stage, 1, &[ob(land)]).unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(stage).chars.name, "Mountain");
    assert_eq!((t.counters(stage, "blaze"), triggered(&t, stage)), (0, 0));
    assert_eq!(triggered(&t, land), 1);
    // And the burning land, phased out and in, still has the counter but burns no more.
    phase_out(&mut t, land);
    assert_eq!(upkeep(&mut t, P1), 0);
    assert!(!phased_out(&t, land));
    assert_eq!((t.counters(land, "blaze"), triggered(&t, land)), (1, 0));
}

// --- "It" after conjuring a card (digital only; the sentences are compiled) --------------

#[test]
fn hangarback_assembler_puts_the_counter_on_the_walker() {
    cr!("608.2c", "704.3", "704.5f");
    // "When this artifact enters, conjure a card named Hangarback Walker onto the
    // battlefield, then put a +1/+1 counter on it." The Walker, a 0/0, survives.
    let mut t = TestGame::new(2);
    let assembler = t.enter(P0, "Hangarback Assembler");
    t.resolve_all();
    let walkers = t.named_on_battlefield("Hangarback Walker");
    let [walker] = walkers[..] else {
        panic!("{walkers:?}")
    };
    assert_eq!(t.pt(walker), (1, 1));
    assert_eq!(t.counters(walker, "+1/+1"), 1);
    assert_eq!(t.counters(assembler, "+1/+1"), 0);
}

#[test]
fn high_marshal_arguel_transforms_the_conjured_enchantment() {
    cr!("608.2c", "701.27a", "608.2d");
    // "When High Marshal Arguel dies, conjure a card named Arguel's Blood Fast onto the
    // battlefield and you may transform it. If you control an enchantment named Arguel's
    // Blood Fast and a land named Temple of Aclazotz, instead create two 4/3 white and black
    // Vampire Demon creature tokens with flying."
    let mut t = TestGame::new(2);
    let dies = |t: &mut TestGame, transform: bool| {
        let a = t.battlefield(P0, "High Marshal Arguel");
        destroy(t, a);
        t.answer_yes(P0, transform);
        t.resolve_all();
        t.clear_answers();
    };
    let count = |t: &TestGame| {
        [
            "Arguel's Blood Fast",
            "Temple of Aclazotz",
            "Vampire Demon Token",
        ]
        .map(|n| t.named_on_battlefield(n).len())
    };
    dies(&mut t, true);
    assert_eq!(count(&t), [0, 1, 0]);
    dies(&mut t, false);
    assert_eq!(count(&t), [1, 1, 0]);
    dies(&mut t, true);
    assert_eq!(count(&t), [1, 1, 2]);
}

#[test]
fn tend_to_the_kilns_flamebraider_is_what_is_sacrificed() {
    cr!("608.2c", "603.2b");
    // "Whenever you cast an Elemental spell, put a flame counter on this enchantment. Then if
    // it has three or more flame counters on it, remove them, conjure a card named
    // Flamebraider onto the battlefield, and it gains haste and "At the beginning of the end
    // step, sacrifice this creature.""
    let mut t = TestGame::new(2);
    let kiln = t.battlefield(P0, "Tend to the Kiln");
    for n in 1..=3 {
        for l in t.g.battlefield.clone() {
            t.g.untap(l);
        }
        casts(&mut t, P0, "Air Elemental", None);
        t.resolve_all();
        assert_eq!(t.counters(kiln, "flame"), if n == 3 { 0 } else { n });
    }
    let braiders = t.named_on_battlefield("Flamebraider");
    let [braider] = braiders[..] else {
        panic!("{braiders:?}")
    };
    assert!(t.obj_now(braider).has_keyword(KeywordKind::Haste));
    assert_eq!(triggered(&t, braider), 1);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(braider) && t.on_battlefield(kiln));
}

// --- Kitt Kanto, Mayhem Diva ----------------------------------------------------------

#[test]
fn kitt_kanto_goads_a_creature_of_the_player_whose_combat_it_is() {
    cr!("603.12", "115.1", "701.15a", "514.2");
    // "At the beginning of combat on each player's turn, you may tap two untapped creatures
    // you control. When you do, target creature that player controls gets +2/+2 and gains
    // trample until end of turn. Goad that creature."
    supported("Kitt Kanto, Mayhem Diva");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Kitt Kanto, Mayhem Diva");
    let mine = [
        t.battlefield(P0, "Grizzly Bears"),
        t.battlefield(P0, "Hill Giant"),
    ];
    let one = t.battlefield(P1, "Horned Turtle");
    let two = t.battlefield(P2, "Horned Turtle");
    t.set_step(P1, Step::PrecombatMain);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &mine.map(ob));
    t.answer_targets(P0, &[ob(one)]);
    let from = t.offered().len();
    t.resolve_all();
    for (p, d) in &t.offered()[from..] {
        if let Decision::ChooseTargets { candidates, .. } = d {
            assert_eq!((*p, candidates), (P0, &vec![ob(one)]));
        }
    }
    assert_eq!((t.pt(one), t.pt(two)), ((3, 6), (1, 4)));
    assert!(t.obj_now(one).has_keyword(KeywordKind::Trample));
    assert_eq!(t.g.goaders(one), vec![P0]);
    assert!(!legal_attack(&mut t, &[(one, pl(P0))]));
    assert!(legal_attack(&mut t, &[(one, pl(P2))]));
    // The bonus ends with the turn, the goad with P0's next turn.
    t.advance_to(P2, Step::Upkeep);
    assert_eq!(t.pt(one), (1, 4));
    assert!(!t.obj_now(one).has_keyword(KeywordKind::Trample));
    assert_eq!(t.g.goaders(one), vec![P0]);
    t.advance_to(P0, Step::Upkeep);
    assert!(t.g.goaders(one).is_empty());
    // On P0's own turn the target is P0's, goaded by P0.
    t.advance_to(P0, Step::BeginningOfCombat);
    let kitt = t.named_on_battlefield("Kitt Kanto, Mayhem Diva")[0];
    t.answer_yes(P0, true);
    t.answer_choose(P0, &mine.map(ob));
    t.answer_targets(P0, &[ob(kitt)]);
    t.resolve_all();
    assert_eq!(t.g.goaders(kitt), vec![P0]);
    assert!(!legal_attack(&mut t, &[]));
}
