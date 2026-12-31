//! Rulings item rulings-oct26-4 — triggered abilities of Star Trek Commander's cards: life
//! gain (Christine Chapel), seek out (Beverly Crusher, Chief Miles O'Brien, Seven of Nine is
//! in `r_oct26_4_abilities.rs`), attacks (Julian Bashir, Kirk, Worf, Janice Rand, melee),
//! spells cast, and last known information (Kes, Stratagem Emulator, Tribble Cluster).

use crate::r_oct26_1_common::{e, named, plus1};
use crate::r_oct26_2_common::{can_respond, named_lands};
use crate::r_oct26_3_common::{dies, gain, FOE, YOU};
use crate::r_p083_common::counter_with;
use crate::r_p114_common::{commander_on_battlefield, make_commander};
use crate::r_s01_common::{attack_with, block_and_finish, supported, tokens};
use crate::r_s02_common::{can_cast, can_play_land, target_candidates};
use crate::r_s04_common::top_of_stack;
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{attach_new, give_control, has_kw};
use crate::r_s17_common::put_onto_battlefield;
use crate::r_s25_common::{abilities_from, cast_new, lands_for_cost};
use crate::r_s26_common::{modify_until_eot, new_tokens};
use crate::r_s29_common::put_counters;
use crate::r_s33_common::life_gains_since;
use mtg_engine::ability::{Modification, Value};
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const P2E: Entity = Entity::Player(P2);

/// `id` gets +`p`/+`q` until end of turn.
fn pump(t: &mut TestGame, id: ObjectId, p: i32, q: i32) {
    modify_until_eot(
        t,
        id,
        vec![Modification::ModifyPT(Value::c(p), Value::c(q))],
    );
}

/// `p` draws `n` cards with one instruction, and what triggers is put on the stack.
fn draw(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.draw_cards(p, n);
    t.g.flush_events();
    t.settle();
}

// ---------------------------------------------------------------------------------------
// Christine Chapel, Combat Medic: "Whenever you gain life, put two +1/+1 counters on
// Christine Chapel."
// ---------------------------------------------------------------------------------------

const CHAPEL: &str = "Christine Chapel, Combat Medic";

fn chapel(t: &mut TestGame) -> ObjectId {
    supported(CHAPEL);
    t.battlefield(P0, CHAPEL)
}

#[test]
fn chapel_triggers_once_for_each_life_gaining_event() {
    cr!("119.9", "603.2c", "119.3");
    ruling!(
        "Christine Chapel, Combat Medic",
        "Christine Chapel's second ability triggers just once for each life-gaining event, whether it's 1 life from Jake Sisko, War Correspondent or 2 life from Elim Garak, Simple Tailor."
    );
    ruling!(
        "Christine Chapel, Combat Medic",
        "If you gain an amount of life \"for each\" of something or \"equal to the number\" of something, that life is gained as one event and Christine Chapel's second ability triggers only once."
    );
    // 1 life from Jake Sisko (landfall), and 1 more with a second land.
    let mut t = TestGame::new(2);
    let medic = chapel(&mut t);
    t.battlefield(P0, "Jake Sisko, War Correspondent");
    for n in [2, 4] {
        enter(&mut t, P0, "Forest");
        t.resolve_all();
        assert_eq!(plus1(&t, medic), n);
    }
    assert_eq!(t.life(P0), 22);
    // 2 life from Elim Garak, for a mode chosen for a spell.
    let mut t = TestGame::new(2);
    let medic = chapel(&mut t);
    t.battlefield(P0, "Elim Garak, Simple Tailor");
    lands_for_cost(&mut t, P0, "Healing Salve");
    let salve = t.hand(P0, "Healing Salve");
    // (The first mode: "Target player gains 3 life." P1 gains it.)
    t.cast(P0, salve).modes(&[0]).target(FOE).go();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (22, 21));
    assert_eq!(plus1(&t, medic), 2);
    // "2 life for each creature on the battlefield."
    let mut t = TestGame::new(2);
    let medic = chapel(&mut t);
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Hill Giant");
    let from = t.g.turn_events.len();
    cast_new(&mut t, P0, "Congregate", &[YOU]);
    t.resolve_all();
    assert_eq!(life_gains_since(&t, from, P0), [6]);
    assert_eq!(plus1(&t, medic), 2);
    // Her own ability: "life equal to the number of differently named lands you control". She's
    // on the battlefield as it resolves, so she sees it; with no land no life is gained.
    for n in [0, 1, 4] {
        let mut t = TestGame::new(2);
        named_lands(&mut t, P0, n);
        t.battlefield(P1, "Forest");
        let from = t.g.turn_events.len();
        let medic = enter(&mut t, P0, CHAPEL);
        t.resolve_all();
        let gained: Vec<u32> = (n > 0).then_some(n as u32).into_iter().collect();
        assert_eq!(life_gains_since(&t, from, P0), gained);
        assert_eq!(plus1(&t, medic), if n > 0 { 2 } else { 0 });
    }
    // Life P1 gains is none of hers.
    let mut t = TestGame::new(2);
    let medic = chapel(&mut t);
    gain(&mut t, P1, 5);
    assert_eq!(t.stack_len(), 0);
    gain(&mut t, P0, 5);
    assert_eq!(abilities_from(&t, medic).len(), 1);
}

#[test]
fn chapel_triggers_for_each_creature_with_lifelink() {
    cr!("119.9", "702.15b", "702.15f", "510.2");
    ruling!(
        "Christine Chapel, Combat Medic",
        "Each creature with lifelink dealing combat damage causes a separate life-gaining event. For example, if two creatures you control with lifelink deal combat damage at the same time, Christine Chapel's second ability will trigger twice. However, if a single creature you control with lifelink deals combat damage to multiple creatures, players, planeswalkers, and/or battles at the same time (perhaps because it has trample or was blocked by more than one creature), the ability will trigger only once."
    );
    // Two creatures with lifelink.
    let mut t = TestGame::new(2);
    let medic = chapel(&mut t);
    let a = t.battlefield(P0, "Ajani's Sunstriker");
    let b = t.battlefield(P0, "Vampire Nighthawk");
    let from = t.g.turn_events.len();
    attack_with(&mut t, &[(a, FOE), (b, FOE)]);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(life_gains_since(&t, from, P0), [2, 2]);
    assert_eq!(abilities_from(&t, medic).len(), 2);
    t.resolve_all();
    assert_eq!(plus1(&t, medic), 4);
    // One with trample (Loxodon Warhammer: +3/+0, trample and lifelink), blocked by two
    // creatures: 6 damage to all three of them.
    let mut t = TestGame::new(2);
    let medic = chapel(&mut t);
    let giant = t.battlefield(P0, "Hill Giant");
    attach_new(&mut t, P0, "Loxodon Warhammer", e(giant));
    let bears = [
        t.battlefield(P1, "Grizzly Bears"),
        t.battlefield(P1, "Grizzly Bears"),
    ];
    let from = t.g.turn_events.len();
    attack_with(&mut t, &[(giant, FOE)]);
    block_and_finish(&mut t, P1, &[(bears[0], giant), (bears[1], giant)]);
    t.resolve_all();
    assert_eq!(life_gains_since(&t, from, P0), [6]);
    assert_eq!(t.life(P1), 18);
    assert!(bears.iter().all(|b| !t.on_battlefield(*b)));
    assert_eq!(plus1(&t, medic), 2);
    // One with double strike deals damage twice.
    let mut t = TestGame::new(2);
    let medic = chapel(&mut t);
    let giant = t.battlefield(P0, "Boros Swiftblade");
    attach_new(&mut t, P0, "Loxodon Warhammer", e(giant));
    let from = t.g.turn_events.len();
    attack_with(&mut t, &[(giant, FOE)]);
    block_and_finish(&mut t, P1, &[]);
    t.resolve_all();
    assert_eq!(life_gains_since(&t, from, P0), [4, 4]);
    assert_eq!(plus1(&t, medic), 4);
}

#[test]
fn chapel_dealt_lethal_damage_as_you_gain_life_dies_first() {
    cr!("704.3", "704.5g", "603.3");
    ruling!(
        "Christine Chapel, Combat Medic",
        "If Christine Chapel is dealt lethal damage at the same time that you gain life, she will die before her second ability would resolve."
    );
    for (wall, survives) in [("Hill Giant", false), ("Llanowar Elves", true)] {
        let mut t = TestGame::new(2);
        let medic = chapel(&mut t);
        let vampire = t.battlefield(P0, "Ajani's Sunstriker");
        let blocker = t.battlefield(P1, wall);
        attack_with(&mut t, &[(medic, FOE), (vampire, FOE)]);
        t.answer(
            P1,
            DecisionKind::Blockers,
            mtg_engine::decision::Answer::Blockers(vec![(blocker, medic)]),
        );
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        // The ability triggered either way.
        assert_eq!(t.life(P0), 22);
        assert_eq!(t.stack_len(), 1);
        assert_eq!(t.on_battlefield(medic), survives, "{wall}");
        t.resolve_all();
        assert_eq!(plus1(&t, medic), if survives { 2 } else { 0 });
        assert_eq!(t.on_battlefield(medic), survives);
    }
    // The same with a spell: Lightning Helix deals its damage to her and P0, its controller,
    // gains the life after that, but she's still there until state-based actions are checked.
    let mut t = TestGame::new(2);
    let medic = chapel(&mut t);
    cast_new(&mut t, P0, "Lightning Helix", &[e(medic)]);
    t.resolve();
    assert_eq!(t.life(P0), 23);
    assert!(!t.on_battlefield(medic));
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert!(t.in_graveyard(P0, CHAPEL));
}

#[test]
fn a_teammates_life_isnt_chapels() {
    cr!("810.9", "119.9");
    ruling!(
        "Christine Chapel, Combat Medic",
        "In a Two-Headed Giant game, life gained by your teammate won't cause Christine Chapel's second ability to trigger, even though it caused your team's life total to increase."
    );
    // P0 and P1 against P2 and P3.
    let mut t = TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]));
    let medic = chapel(&mut t);
    let team = t.life(P0);
    gain(&mut t, P1, 3);
    assert_eq!((t.life(P0), t.life(P1)), (team + 3, team + 3));
    assert_eq!(t.stack_len(), 0);
    // "Each player gains 4 life" (Rain of Riches is no such card; Congregate can choose either
    // teammate): only the player who gains it counts.
    for (who, n) in [(P1, 0), (P0, 2)] {
        cast_new(&mut t, P0, "Congregate", &[Entity::Player(who)]);
        t.resolve_all();
        assert_eq!(plus1(&t, medic), n);
    }
    assert_eq!(t.life(P0), team + 3 + 2 + 2);
}

// ---------------------------------------------------------------------------------------
// Seek out: "Whenever you draw your second card each turn, ..."
// ---------------------------------------------------------------------------------------

const CRUSHER: &str = "Beverly Crusher, Ship's Doctor";

#[test]
fn seek_out_needs_only_the_second_card() {
    cr!("603.2", "121.2", "115.6");
    ruling!(
        "Beverly Crusher, Ship's Doctor",
        "A permanent with a seek out ability doesn't need to have been under your control when the first card is drawn for its ability to trigger. As long as you control it when you draw your second card in a turn, that ability will trigger."
    );
    supported(CRUSHER);
    // One card, then she enters (or comes under P0's control), then the second.
    for stolen in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let theirs = t.battlefield(P1, "Hill Giant");
        let doctor = if stolen {
            let doctor = t.battlefield(P1, CRUSHER);
            draw(&mut t, P0, 1);
            give_control(&mut t, doctor, P0);
            doctor
        } else {
            draw(&mut t, P0, 1);
            enter(&mut t, P0, CRUSHER)
        };
        assert_eq!(t.stack_len(), 0);
        // "up to three target creatures", anyone's.
        t.answer_targets(P0, &[e(bears), e(theirs), e(doctor)]);
        draw(&mut t, P0, 1);
        assert_eq!(abilities_from(&t, doctor).len(), 1);
        t.resolve_all();
        for id in [bears, theirs, doctor] {
            assert_eq!(plus1(&t, id), 1);
        }
        draw(&mut t, P0, 1);
        assert_eq!(t.stack_len(), 0);
    }
    // She enters, or is taken, after the second card: the third isn't the second.
    let mut t = TestGame::new(2);
    draw(&mut t, P0, 2);
    enter(&mut t, P0, CRUSHER);
    draw(&mut t, P0, 1);
    assert_eq!(t.stack_len(), 0);
    // P1 controls her as P0 draws the second.
    let mut t = TestGame::new(2);
    let doctor = t.battlefield(P0, CRUSHER);
    draw(&mut t, P0, 1);
    give_control(&mut t, doctor, P1);
    draw(&mut t, P0, 1);
    assert_eq!(t.stack_len(), 0);
    // Four cards with one instruction: once. No creature need be targeted.
    let mut t = TestGame::new(2);
    let doctor = t.battlefield(P0, CRUSHER);
    t.answer_targets(P0, &[]);
    draw(&mut t, P0, 4);
    assert_eq!(abilities_from(&t, doctor).len(), 1);
    t.resolve_all();
    assert_eq!(plus1(&t, doctor), 0);
}

#[test]
fn chief_obrien_puts_another_counter_for_each() {
    cr!("701.10e", "614.1a", "122.1");
    ruling!(
        "Chief Miles O'Brien",
        "To double the number of each kind of counter on an artifact or creature, put another counter on it for each counter it already has. Effects that interact with counters being put onto artifacts or creatures apply as appropriate."
    );
    supported("Chief Miles O'Brien");
    // What P0 also controls, and the counters after (two +1/+1 and three charge counters on
    // Memnite, an artifact creature).
    for (with, plus, charge) in [
        (None, 4, 6),
        // "that many plus one +1/+1 counters are put on it instead"
        (Some("Hardened Scales"), 5, 6),
        // "that many plus one charge counters are put on it instead"
        (Some("Optimization Annex"), 4, 7),
        // "twice that many of those counters"
        (Some("Doubling Season"), 6, 9),
        // "Counters can't be put on artifacts, creatures, enchantments, or lands."
        (Some("Solemnity"), 2, 3),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Chief Miles O'Brien");
        let memnite = t.battlefield(P0, "Memnite");
        t.battlefield(P1, "Memnite");
        put_counters(&mut t, memnite, counters::PLUS1, 2);
        put_counters(&mut t, memnite, counters::CHARGE, 3);
        if let Some(name) = with {
            t.battlefield(P0, name);
        }
        let from = t.asked().len();
        t.answer_targets(P0, &[e(memnite)]);
        draw(&mut t, P0, 2);
        // "target artifact or creature you control"
        let offered = target_candidates(&t, P0, from);
        assert!(offered[0]
            .iter()
            .all(|x| matches!(x, Entity::Object(o) if t.obj(*o).controller == P0)));
        t.resolve_all();
        assert_eq!(plus1(&t, memnite), plus, "{with:?}");
        assert_eq!(t.counters(memnite, counters::CHARGE), charge, "{with:?}");
    }
}

// ---------------------------------------------------------------------------------------
// Julian Bashir, Frontier Doctor: "Whenever Julian Bashir attacks, return target creature card
// with mana value X or less from your graveyard to the battlefield, where X is Julian
// Bashir's power."
// ---------------------------------------------------------------------------------------

const JULIAN: &str = "Julian Bashir, Frontier Doctor";

#[test]
fn julian_bashirs_power_is_checked_again_as_the_ability_resolves() {
    cr!("608.2b", "608.2h", "603.3d", "202.3e");
    ruling!(
        "Julian Bashir, Frontier Doctor",
        "If the target creature card's mana value is greater than Julian Bashir's power when his last ability resolves (probably because an effect reduced Julian Bashir's power in response), the ability won't resolve and none of its effects will happen. If Julian Bashir is no longer on the battlefield when his last ability resolves, use his power as he last existed on the battlefield to determine whether or not the ability resolves."
    );
    supported(JULIAN);
    // What happens in response (his power changes, and he dies or not), and whether the Bears
    // (mana value 2) come back.
    for (change, dies_too, back) in [
        (0, false, true),
        (-1, false, false),
        (3, false, true),
        (0, true, true),
        (-1, true, false),
        (3, true, true),
    ] {
        let mut t = TestGame::new(2);
        let julian = t.battlefield(P0, JULIAN);
        put_counters(&mut t, julian, counters::PLUS1, 1);
        let bears = t.graveyard(P0, "Grizzly Bears");
        let memnite = t.graveyard(P0, "Memnite");
        t.graveyard(P0, "Hill Giant");
        t.graveyard(P0, "Shock");
        t.graveyard(P1, "Grizzly Bears");
        let from = t.asked().len();
        t.answer_targets(P0, &[e(bears)]);
        attack_with(&mut t, &[(julian, FOE)]);
        let mut offered = target_candidates(&t, P0, from).remove(0);
        offered.sort();
        let mut expected = vec![e(bears), e(memnite)];
        expected.sort();
        assert_eq!(offered, expected);
        if change != 0 {
            pump(&mut t, julian, change, 0);
        }
        if dies_too {
            dies(&mut t, julian);
        }
        t.resolve_all();
        assert_eq!(t.on_battlefield(bears), back, "{change} {dies_too}");
        assert!(!t.on_battlefield(memnite));
    }
    // He dies of what makes his power too small: -2/-2.
    let mut t = TestGame::new(2);
    let julian = t.battlefield(P0, JULIAN);
    put_counters(&mut t, julian, counters::PLUS1, 1);
    let bears = t.graveyard(P0, "Grizzly Bears");
    attack_with(&mut t, &[(julian, FOE)]);
    assert_eq!(abilities_from(&t, julian).len(), 1);
    pump(&mut t, julian, -2, -2);
    assert!(!t.on_battlefield(julian));
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    // He comes back at once as a new object, a 1/1: the ability still uses the power he last
    // had when he attacked, 2.
    let mut t = TestGame::new(2);
    let julian = t.battlefield(P0, JULIAN);
    put_counters(&mut t, julian, counters::PLUS1, 1);
    let bears = t.graveyard(P0, "Grizzly Bears");
    attack_with(&mut t, &[(julian, FOE)]);
    cast_new(&mut t, P0, "Cloudshift", &[e(julian)]);
    t.resolve();
    assert_eq!(t.pt(julian), (1, 1));
    t.resolve_all();
    assert!(t.on_battlefield(bears));
}

// ---------------------------------------------------------------------------------------
// Kirk, Enterprising Captain: "Whenever Kirk attacks while creatures you control have total
// power 8 or greater, exile the top card of your library. You may play that card this turn."
// ---------------------------------------------------------------------------------------

const KIRK: &str = "Kirk, Enterprising Captain";

#[test]
fn kirk_checks_the_total_power_only_as_he_attacks() {
    cr!("508.1m", "603.2", "603.2e");
    ruling!(
        "Kirk, Enterprising Captain",
        "If creatures you controlled had total power 8 or greater at the time you finished declaring attackers, it doesn't matter what the total power of creatures you control is when Kirk's ability resolves. You'll still exile the top card of your library and have permission to play it this turn."
    );
    supported(KIRK);
    // Kirk (4), a Craw Wurm (6) that stays home and dies in response, and Kirk dies too.
    let mut t = TestGame::new(2);
    let kirk = t.battlefield(P0, KIRK);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let land = t.library_top(P0, "Forest");
    attack_with(&mut t, &[(kirk, FOE)]);
    assert_eq!(abilities_from(&t, kirk).len(), 1);
    dies(&mut t, wurm);
    dies(&mut t, kirk);
    t.resolve_all();
    assert_eq!(t.zone(land), Zone::Exile);
    let land = t.g.current(land);
    assert!(!can_play_land(&mut t, P0, land), "in combat");
    t.advance_to(P0, Step::PostcombatMain);
    assert!(can_play_land(&mut t, P0, land));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(!can_play_land(&mut t, P0, land));
    // 7 as he attacks, and more afterwards: nothing.
    let mut t = TestGame::new(2);
    let kirk = t.battlefield(P0, KIRK);
    let giant = t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Craw Wurm");
    attack_with(&mut t, &[(kirk, FOE)]);
    assert_eq!(t.stack_len(), 0);
    pump(&mut t, giant, 3, 3);
    assert_eq!(t.stack_len(), 0);
    // "Attacking creatures you control get +1/+0" counts: he's attacking by then.
    let mut t = TestGame::new(2);
    let kirk = t.battlefield(P0, KIRK);
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P0, "Orcish Oriflamme");
    attack_with(&mut t, &[(kirk, FOE)]);
    assert_eq!(t.pt(kirk), (5, 3));
    assert_eq!(abilities_from(&t, kirk).len(), 1);
}

// ---------------------------------------------------------------------------------------
// Worf, Defiant Commander: "Whenever you attack, exile the top X cards of your library, where
// X is the number of opponents you attacked this turn. Until the end of your next turn, you
// may play those cards."
// ---------------------------------------------------------------------------------------

const WORF: &str = "Worf, Defiant Commander";

#[test]
fn worfs_cards_follow_costs_and_timing() {
    cr!("305.1", "305.2b", "307.1", "601.2f", "611.2a");
    ruling!(
        "Worf, Defiant Commander",
        "You pay all costs and follow all timing rules for cards played this way. For example, if an exiled card is a land card, you may play it only during your main phase while the stack is empty and only if you have an available land play remaining."
    );
    supported(WORF);
    let mut t = TestGame::new(4);
    let worf = t.battlefield(P0, WORF);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let wurm = t.battlefield(P0, "Craw Wurm");
    // P1 and P2 are attacked, P3 isn't: three creatures, two cards... and with a second combat
    // that attacks P3, three more.
    let _below = t.library_top(P0, "Mountain");
    let land = t.library_top(P0, "Forest");
    let shock = t.library_top(P0, "Shock");
    let size = t.library_size(P0);
    attack_with(&mut t, &[(worf, FOE), (bears, P2E), (wurm, P2E)]);
    t.resolve_all();
    assert_eq!(t.library_size(P0), size - 2);
    let (land, shock) = (t.g.current(land), t.g.current(shock));
    assert_eq!((t.zone(land), t.zone(shock)), (Zone::Exile, Zone::Exile));
    // In combat, with no mana.
    assert!(!can_play_land(&mut t, P0, land));
    assert!(!can_cast(&mut t, P0, shock, CastMethod::Normal));
    t.lands(P0, "Mountain", 2);
    assert!(can_cast(&mut t, P0, shock, CastMethod::Normal));
    t.advance_to(P0, Step::PostcombatMain);
    assert!(can_play_land(&mut t, P0, land));
    // Not with a spell on the stack, nor after another land was played.
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(FOE).go();
    assert!(!can_play_land(&mut t, P0, land));
    t.resolve_all();
    let other = t.hand(P0, "Plains");
    t.play_land(P0, other).unwrap();
    assert!(!can_play_land(&mut t, P0, land));
    // In P1's turn: the instant, not the land. In P0's next turn: both, until it ends.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(can_cast(&mut t, P0, shock, CastMethod::Normal));
    assert!(!can_play_land(&mut t, P0, land));
    t.advance_to(P0, Step::PrecombatMain);
    assert!(can_cast(&mut t, P0, shock, CastMethod::Normal));
    assert!(can_play_land(&mut t, P0, land));
    t.advance_to(P1, Step::Upkeep);
    assert!(!can_cast(&mut t, P0, shock, CastMethod::Normal));
    t.advance_to(P0, Step::PrecombatMain);
    assert!(!can_play_land(&mut t, P0, land));
}

#[test]
fn worf_counts_the_opponents_attacked_earlier_in_the_turn() {
    cr!("508.3a", "508.6", "505.1a");
    // Relentless Assault: P1 is attacked first (one card), then P2 (two cards: both were
    // attacked this turn), then nobody new.
    let mut t = TestGame::new(3);
    let worf = t.battlefield(P0, WORF);
    let size = t.library_size(P0);
    attack_with(&mut t, &[(worf, FOE)]);
    t.resolve_all();
    assert_eq!(t.library_size(P0), size - 1);
    t.advance_to(P0, Step::PostcombatMain);
    cast_new(&mut t, P0, "Relentless Assault", &[]);
    t.resolve_all();
    t.answer(
        P0,
        DecisionKind::Attackers,
        mtg_engine::decision::Answer::Attackers(vec![(worf, P2E)]),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
    assert_eq!(t.library_size(P0), size - 3);
}

// ---------------------------------------------------------------------------------------
// Janice Rand, Essential Aide: "Whenever a commander you control enters or attacks, put a
// +1/+1 counter on it, then reveal cards from the top of your library until you reveal a land
// card. Put that card onto the battlefield tapped and the rest on the bottom ..."
// ---------------------------------------------------------------------------------------

#[test]
fn janice_rand_considers_any_commander_you_control() {
    cr!("903.3", "508.3a", "603.6a");
    ruling!(
        "Janice Rand, Essential Aide",
        "Janice Rand's ability considers any commander you control, not only your commander."
    );
    const RAND: &str = "Janice Rand, Essential Aide";
    supported(RAND);
    // P1's commander attacks for P0, together with P0's own, and a creature that isn't one.
    let mut t = TestGame::new(2);
    let rand = t.battlefield(P0, RAND);
    let theirs = commander_on_battlefield(&mut t, P1, "Isamaru, Hound of Konda");
    give_control(&mut t, theirs, P0);
    t.g.objects[theirs.0 as usize].summoning_sick = false;
    let own = commander_on_battlefield(&mut t, P0, "Tajic, Blade of the Legion");
    let bears = t.battlefield(P0, "Grizzly Bears");
    for name in ["Forest", "Shock", "Mountain"] {
        t.library_top(P0, name);
    }
    attack_with(&mut t, &[(theirs, FOE), (own, FOE), (bears, FOE)]);
    assert_eq!(abilities_from(&t, rand).len(), 2);
    t.resolve_all();
    assert_eq!(
        (plus1(&t, theirs), plus1(&t, own), plus1(&t, bears)),
        (1, 1, 0)
    );
    for land in ["Forest", "Mountain"] {
        let put = named(&t, P0, land);
        assert_eq!(put.len(), 1);
        assert!(t.obj(put[0]).tapped);
    }
    // P1's commander enters under P0's control; P0's own enters under P1's.
    let mut t = TestGame::new(2);
    let rand = t.battlefield(P0, RAND);
    let theirs = t.graveyard(P1, "Isamaru, Hound of Konda");
    make_commander(&mut t, theirs);
    let own = t.graveyard(P0, "Tajic, Blade of the Legion");
    make_commander(&mut t, own);
    let theirs = put_onto_battlefield(&mut t, P0, theirs, false).unwrap();
    assert_eq!(abilities_from(&t, rand).len(), 1);
    t.resolve_all();
    assert_eq!(plus1(&t, theirs), 1);
    put_onto_battlefield(&mut t, P1, own, false).unwrap();
    assert_eq!(abilities_from(&t, rand).len(), 0);
}

// ---------------------------------------------------------------------------------------
// Lifelink and melee
// ---------------------------------------------------------------------------------------

#[test]
fn indelicate_healers_lifelink_is_redundant() {
    cr!("702.15f", "119.9");
    ruling!(
        "Indelicate Healer",
        "Multiple instances of lifelink are redundant."
    );
    supported("Indelicate Healer");
    // Two Healers enter (three abilities, each Klingon Warrior seeing itself and the other).
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let one = enter(&mut t, P0, "Indelicate Healer");
    t.resolve_all();
    let two = enter(&mut t, P0, "Indelicate Healer");
    assert_eq!(
        (abilities_from(&t, one).len(), abilities_from(&t, two).len()),
        (1, 1)
    );
    t.resolve_all();
    assert!(has_kw(&t, bears, KeywordKind::Lifelink));
    let from = t.g.turn_events.len();
    attack_with(&mut t, &[(bears, FOE)]);
    block_and_finish(&mut t, P1, &[]);
    t.resolve_all();
    assert_eq!(life_gains_since(&t, from, P0), [2]);
    assert_eq!(t.life(P0), 22);
}

#[test]
fn melee_counts_the_opponents_attacked() {
    cr!("702.121a", "702.121b", "508.6");
    ruling!(
        "Ferocious Colonist",
        "It doesn't matter how many creatures you attacked a player with, only that you attacked a player with at least one creature. For example, if you attack one player with Ferocious Colonist and another player with five creatures, Ferocious Colonist will get +2/+2 until end of turn."
    );
    ruling!(
        "Glory to the Empire!",
        "It doesn't matter how many creatures you attacked a player with, only that you attacked a player with at least one creature. For example, if you attack one player with a creature with melee and another player with five other creatures, the creature with melee will get +2/+2 until end of turn."
    );
    supported("Ferocious Colonist");
    supported("Glory to the Empire!");
    // Four players; Ferocious Colonist attacks P1 and five Bears attack P2.
    for glory in [false, true] {
        let mut t = TestGame::new(4);
        if glory {
            // "a number of 2/1 red Klingon Warrior creature tokens with haste equal to the
            // number of opponents you have"
            enter(&mut t, P0, "Glory to the Empire!");
            t.resolve_all();
            let made = tokens(&t, P0);
            assert_eq!(made.len(), 3);
            assert!(made
                .iter()
                .all(|k| t.pt(*k) == (2, 1) && has_kw(&t, *k, KeywordKind::Haste)));
        }
        let colonist = t.battlefield(P0, "Ferocious Colonist");
        let bears: Vec<ObjectId> = (0..5).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
        let mut attack: Vec<(ObjectId, Entity)> = bears.iter().map(|b| (*b, P2E)).collect();
        attack.push((colonist, FOE));
        attack_with(&mut t, &attack);
        t.resolve_all();
        // With Glory to the Empire! the Colonist has melee twice, and the Bears once.
        assert_eq!(t.pt(colonist), if glory { (4, 5) } else { (2, 3) });
        for b in bears {
            assert_eq!(t.pt(b), if glory { (4, 4) } else { (2, 2) });
        }
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.pt(colonist), (0, 1));
    }
}

// ---------------------------------------------------------------------------------------
// Abilities that trigger when a spell is cast
// ---------------------------------------------------------------------------------------

#[test]
fn abilities_triggered_by_a_spell_resolve_before_it() {
    cr!("601.2i", "603.3", "405.2", "701.6a");
    ruling!(
        "Maturation Chamber",
        "Maturation Chamber's first ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    ruling!(
        "Sam Kirk, Xenoanthropologist",
        "Sam Kirk's ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    ruling!(
        "Type-03 Borg Vessel",
        "Type-03 Borg Vessel's last ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    // P0's card, who casts what that triggers it, what doesn't trigger it.
    type Case = (
        &'static str,
        PlayerId,
        &'static str,
        (PlayerId, &'static str),
    );
    let cases: [Case; 3] = [
        ("Maturation Chamber", P0, "Sol Ring", (P0, "Grizzly Bears")),
        (
            "Sam Kirk, Xenoanthropologist",
            P1,
            "Grizzly Bears",
            (P0, "Grizzly Bears"),
        ),
        ("Type-03 Borg Vessel", P0, "Divination", (P1, "Sol Ring")),
    ];
    // How the ability's effect shows.
    fn done(t: &TestGame, source: ObjectId, name: &str) -> bool {
        match name {
            "Maturation Chamber" => t.counters(source, counters::CHARGE) == 1,
            "Sam Kirk, Xenoanthropologist" => {
                tokens(t, P0).len() == 1 && t.obj(tokens(t, P0)[0]).chars.has_subtype("Clue")
            }
            _ => tokens(t, P0).len() == 1 && t.pt(tokens(t, P0)[0]) == (1, 1),
        }
    }
    for (name, caster, spell, (other, wrong)) in cases {
        supported(name);
        for leaves in ["resolves", "countered", "returned"] {
            let mut t = TestGame::new(2);
            let source = t.battlefield(P0, name);
            if name == "Type-03 Borg Vessel" {
                put_counters(&mut t, source, counters::CHARGE, 7);
            }
            t.set_step(other, Step::PrecombatMain);
            cast_new(&mut t, other, wrong, &[]);
            t.settle();
            assert_eq!(abilities_from(&t, source).len(), 0, "{name}");
            t.resolve_all();
            t.set_step(caster, Step::PrecombatMain);
            let id = cast_new(&mut t, caster, spell, &[]);
            t.settle();
            let ability = abilities_from(&t, source);
            assert_eq!(ability.len(), 1, "{name}");
            assert_eq!(top_of_stack(&t), ability[0]);
            let foe = if caster == P0 { P1 } else { P0 };
            match leaves {
                "countered" => counter_with(&mut t, foe, "Counterspell", id),
                "returned" => {
                    // "Return target spell or permanent an opponent controls to its owner's
                    // hand." (Unsubstantiate: "target spell or creature")
                    cast_new(&mut t, foe, "Unsubstantiate", &[e(id)]);
                    t.resolve();
                }
                _ => {}
            }
            if name == "Sam Kirk, Xenoanthropologist" && leaves != "resolves" {
                // (P0's answer isn't a creature spell of an opponent.)
                assert_eq!(abilities_from(&t, source).len(), 1);
            }
            assert_eq!(t.g.stack.contains(&id), leaves == "resolves", "{name}");
            t.resolve();
            assert!(done(&t, source, name), "{name} {leaves}");
            assert_eq!(t.g.stack.contains(&id), leaves == "resolves", "{name}");
            t.resolve_all();
            assert!(done(&t, source, name), "{name} {leaves}");
        }
    }
}

#[test]
fn qonos_quartermasters_mana_uses_the_stack() {
    cr!("605.1b", "603.3", "500.5");
    ruling!(
        "Qo'noS Quartermaster",
        "Qo'noS Quartermaster's triggered ability isn't a mana ability. It uses the stack and can be responded to."
    );
    const QM: &str = "Qo'noS Quartermaster";
    supported(QM);
    let mut t = TestGame::new(2);
    let qm = t.battlefield(P0, QM);
    attack_with(&mut t, &[(qm, FOE)]);
    assert_eq!(abilities_from(&t, qm).len(), 1);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    assert!(can_respond(&mut t, P1));
    // Killed in response: the mana is added all the same, and stays as steps and phases end.
    dies(&mut t, qm);
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    t.advance_to(P0, Step::End);
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

// ---------------------------------------------------------------------------------------
// Last known information
// ---------------------------------------------------------------------------------------

const KES: &str = "Kes, Evolving Telepath";

#[test]
fn kes_who_left_counts_the_counters_she_had() {
    cr!("608.2h", "608.2c", "400.7");
    ruling!(
        "Kes, Evolving Telepath",
        "If Kes leaves the battlefield while her ability is on the stack, use the number of time counters that were on her as she last existed on the battlefield to determine the value of X."
    );
    supported(KES);
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Then {
        Stays,
        Dies,
        /// Exiled and returned at once: a new object without counters.
        Returns,
    }
    // The counters before, what happens in response, the cards drawn, whether she's still
    // there, and her counters then.
    for (had, then, drawn, there, left) in [
        (0, Then::Stays, 1, true, 1),
        (2, Then::Stays, 3, true, 3),
        (7, Then::Stays, 8, true, 8),
        (8, Then::Stays, 9, false, 0),
        (0, Then::Dies, 0, false, 0),
        (2, Then::Dies, 2, false, 0),
        (9, Then::Dies, 9, false, 0),
        (2, Then::Returns, 2, true, 0),
        (9, Then::Returns, 9, true, 0),
    ] {
        let mut t = TestGame::new(2);
        let kes = t.battlefield(P0, KES);
        put_counters(&mut t, kes, counters::TIME, had);
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(abilities_from(&t, kes).len(), 1);
        match then {
            Then::Stays => {}
            Then::Dies => dies(&mut t, kes),
            Then::Returns => {
                cast_new(&mut t, P0, "Cloudshift", &[e(kes)]);
                t.resolve();
            }
        }
        let hand = t.hand_size(P0);
        t.resolve_all();
        let case = format!("{had} {then:?}");
        assert_eq!(t.hand_size(P0) - hand, drawn, "{case}");
        assert_eq!(t.on_battlefield(kes), there, "{case}");
        assert_eq!(t.counters(kes, counters::TIME), left, "{case}");
    }
    // "twice that many of those counters" (Doubling Season): two are put, and all count.
    let mut t = TestGame::new(2);
    let kes = t.battlefield(P0, KES);
    put_counters(&mut t, kes, counters::TIME, 1);
    t.battlefield(P0, "Doubling Season");
    t.advance_to(P0, Step::End);
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0) - hand, 3);
}

#[test]
fn creatures_that_die_make_tokens_for_their_last_power() {
    cr!("603.10a", "608.2h", "107.1b");
    ruling!(
        "Stratagem Emulator",
        "Use Stratagem Emulator's power as it last existed on the battlefield to determine the value of X."
    );
    ruling!(
        "Tribble Cluster",
        "Use Tribble Cluster's power as it last existed on the battlefield to determine the value of X."
    );
    // The card, its printed power, the tokens' creature type.
    for (name, power, kind) in [
        ("Stratagem Emulator", 2, "Borg"),
        ("Tribble Cluster", 1, "Tribble"),
    ] {
        supported(name);
        // Two +1/+1 counters or not; a change until end of turn; an Anthem or not, which is
        // destroyed at the same time (Akroma's Vengeance).
        for (counters_on, change, anthem) in [
            (0, 0, false),
            (2, 0, false),
            (2, 1, false),
            (0, -5, false),
            (0, 0, true),
        ] {
            let mut t = TestGame::new(2);
            let id = t.battlefield(P0, name);
            put_counters(&mut t, id, counters::PLUS1, counters_on);
            if change != 0 {
                pump(&mut t, id, change, 0);
            }
            if anthem {
                t.battlefield(P0, "Glorious Anthem");
            }
            let x = (power + counters_on as i32 + change + i32::from(anthem)).max(0);
            let before = t.g.battlefield.clone();
            if anthem {
                cast_new(&mut t, P0, "Akroma's Vengeance", &[]);
                t.resolve_all();
                assert!(t.named_on_battlefield("Glorious Anthem").is_empty());
            } else {
                dies(&mut t, id);
                // The card in the graveyard has its printed power; it goes on elsewhere.
                move_to(&mut t, id, Zone::Exile);
                t.resolve_all();
            }
            let made = new_tokens(&t, P0, &before);
            assert_eq!(made.len() as i32, x, "{name}");
            for id in made {
                assert_eq!(t.pt(id), (1, 1));
                assert!(t.obj(id).chars.has_subtype(kind));
                assert_eq!(t.obj(id).is(CardType::Artifact), kind == "Borg");
            }
        }
    }
    // "This token can't block."
    let mut t = TestGame::new(2);
    let cluster = t.battlefield(P0, "Tribble Cluster");
    put_counters(&mut t, cluster, counters::PLUS1, 1);
    dies(&mut t, cluster);
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.set_step(P1, Step::BeginningOfCombat);
    t.attack(&[(giant, YOU)], &[(made[0], giant)]);
    assert_eq!(t.life(P0), 17);
    assert!(t.on_battlefield(made[0]));
}
