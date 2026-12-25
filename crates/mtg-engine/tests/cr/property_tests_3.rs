//! Bugs the properties 9 to 14 of `docs/PROPERTIES.md` found (work item property-tests-3).

use crate::r105_util::card_from_text;
use crate::r601_audit_common::{can_cast, supported, untapped_lands};
use crate::r800_common::ranged;
use mtg_engine::decision::{Action, Answer};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase(battlefield: &[&str], lands: &[&str]) -> TestGame {
    let mut t = TestGame::new(2);
    for c in battlefield {
        supported(c);
        t.battlefield(P0, c);
    }
    for l in lands {
        t.lands(P0, l, 1);
    }
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Chromatic Orrery: "You may spend mana as though it were mana of any color." Mycosynth
/// Lattice: "Players may spend mana as though it were mana of any color." A Phyrexian mana
/// symbol is a colored mana symbol, paid with one mana of its color or 2 life (107.4f), so any
/// mana pays it; the engine left Phyrexian symbols out (property 14, payment).
#[test]
fn mana_spent_as_though_any_color_pays_phyrexian_symbols() {
    cr!("107.4f", "609.4b");
    supported("Vault Skirge"); // {1}{B/P}
    supported("Ajani, Sleeper Agent"); // {1}{G}{G/W/P}{W}
    for any in ["Chromatic Orrery", "Mycosynth Lattice"] {
        for (card, lands, life) in [
            ("Vault Skirge", 2, 1),
            ("Vault Skirge", 1, 3),
            ("Ajani, Sleeper Agent", 4, 1),
            ("Ajani, Sleeper Agent", 3, 3),
        ] {
            let mut t = main_phase(&[any], &vec!["Island"; lands]);
            for o in t.named_on_battlefield("Chromatic Orrery") {
                t.g.tap(o);
            }
            t.g.players[0].life = life;
            let c = t.hand(P0, card);
            assert!(
                can_cast(&mut t, P0, c, CastMethod::Normal),
                "{card} with {any}, {lands} Islands"
            );
            t.cast(P0, c).go();
            assert_eq!(untapped_lands(&t, P0), 0);
            // The mana of the lands pays all of it, or 2 life the Phyrexian symbol.
            assert_eq!(t.life(P0), 1, "{card} with {any}, {lands} Islands");
        }
    }
    // Without it, Islands pay only the {1}.
    let mut t = main_phase(&[], &["Island"; 2]);
    t.g.players[0].life = 1;
    let c = t.hand(P0, "Vault Skirge");
    assert!(!can_cast(&mut t, P0, c, CastMethod::Normal));
}

/// Training Grounds: "Activated abilities of creatures you control cost {2} less to activate.
/// This effect can't reduce the mana in that cost to less than one mana." Hex Parasite: "{X}{B/P}:
/// Remove up to X counters from target permanent. ..." with X = 2: {B}, or, paying 2 life for
/// {B/P} (announced before the total cost is determined, 601.2b, 602.2b), {1} and 2 life. The
/// engine let the automatic payment pay 2 life alone (property 14, payment).
#[test]
fn a_minimum_of_one_mana_counts_a_phyrexian_symbol_only_if_mana_pays_it() {
    cr!("107.4f", "601.2b", "601.2f", "602.2b");
    interp!("one-mana-minimum-counts-the-mana-announced");
    supported("Hex Parasite");
    // (lands, how {B/P} is announced: 0 leaves it to the automatic payment, 1 mana, 2 life;
    // whether X = 2 can be paid, and the life paid)
    for (lands, way, paid) in [
        (&["Swamp"][..], 0, Some(0)),
        (&["Swamp"], 1, Some(0)),
        (&["Swamp"], 2, Some(2)),
        (&["Island"], 0, Some(2)),
        (&["Island"], 1, None),
        (&["Island"], 2, Some(2)),
        (&[], 0, None),
        (&[], 2, None),
    ] {
        let mut t = main_phase(&["Training Grounds"], lands);
        let hex = t.battlefield(P0, "Hex Parasite");
        t.answer(P0, DecisionKind::X, Answer::Number(2));
        t.answer(P0, DecisionKind::Option, Answer::Index(way));
        let done = t.activate(P0, hex, 0, &[Entity::Object(hex)]);
        assert_eq!(done.is_ok(), paid.is_some(), "{lands:?}, announced {way}");
        if let Some(life) = paid {
            assert_eq!(t.life(P0), 20 - life, "{lands:?}, announced {way}");
            assert_eq!(untapped_lands(&t, P0), 0, "{lands:?}, announced {way}");
        }
    }
    // With X = 0 there's no generic mana to reduce: 2 life pays it all.
    let mut t = main_phase(&["Training Grounds"], &[]);
    let hex = t.battlefield(P0, "Hex Parasite");
    t.answer(P0, DecisionKind::X, Answer::Number(0));
    t.activate(P0, hex, 0, &[Entity::Object(hex)])
        .expect("2 life");
    assert_eq!(t.life(P0), 18);
}

/// Two Phyrexian symbols: Tekuthal, Inquiry Dominus's "{1}{U/P}{U/P}, Remove three counters
/// ...": with Training Grounds, {U}{U}, {U} and 2 life, or {1} and 4 life.
#[test]
fn a_minimum_of_one_mana_with_two_phyrexian_symbols() {
    cr!("107.4f", "601.2b", "601.2f", "602.2b");
    interp!("one-mana-minimum-counts-the-mana-announced");
    supported("Tekuthal, Inquiry Dominus");
    for (lands, life) in [
        (&["Island", "Island"][..], Some(0)),
        (&["Island"], Some(2)),
        (&["Swamp"], Some(4)),
        (&[], None),
    ] {
        let mut t = main_phase(&["Training Grounds"], lands);
        let god = t.battlefield(P0, "Tekuthal, Inquiry Dominus");
        let ring = t.battlefield(P0, "Sol Ring");
        t.g.tap(ring);
        t.g.objects[ring.0 as usize]
            .counters
            .insert("charge".into(), 3);
        t.g.dirty = true;
        let done = t.activate(P0, god, 0, &[]);
        assert_eq!(done.is_ok(), life.is_some(), "{lands:?}");
        if let Some(n) = life {
            assert_eq!(t.life(P0), 20 - n, "{lands:?}");
            assert_eq!(untapped_lands(&t, P0), 0, "{lands:?}");
        }
    }
}

/// Migratory Greathorn: "Mutate {2}{G}". Casting it for its mutate cost needs a non-Human
/// creature its owner owns to target (702.140a, 601.2c): the engine offered it with none, and
/// every attempt was reversed (property 9, legal actions).
#[test]
fn a_spell_is_offered_for_its_mutate_cost_only_with_a_creature_to_target() {
    cr!("601.2c", "702.140a");
    supported("Migratory Greathorn");
    let mutate = CastMethod::Keyword(KeywordKind::Mutate);
    // (whose creature it is, its name, whether it can be the target)
    for (creature, ok) in [
        (None, false),
        (Some((P0, "Grizzly Bears")), true),
        (Some((P1, "Grizzly Bears")), false),
        // A Human.
        (Some((P0, "Savannah Lions")), true),
        (Some((P0, "Elite Vanguard")), false),
    ] {
        let mut t = main_phase(&[], &["Forest"; 4]);
        if let Some((p, name)) = creature {
            t.battlefield(p, name);
        }
        let c = t.hand(P0, "Migratory Greathorn");
        assert_eq!(can_cast(&mut t, P0, c, mutate.clone()), ok, "{creature:?}");
        assert!(can_cast(&mut t, P0, c, CastMethod::Normal), "{creature:?}");
    }
}

/// Divine Intervention: "When you remove the last intervention counter from this enchantment,
/// the game is a draw." With a range of influence of one, in a game of four, the game is a draw
/// for its controller and both neighbors, who leave together (104.4e, 104.5), and the last
/// player has won at once (104.2a): nobody's objects leave a game that's over, whatever the seats
/// (limited-range games, property 1, seat symmetry). The engine took the objects of the first of
/// them to leave, not of the last.
#[test]
fn players_for_whom_the_game_is_a_draw_leave_it_together() {
    cr!("104.2a", "104.4e", "104.5");
    supported("Divine Intervention");
    for seat in 0..4 {
        let mut t = ranged(4, 1);
        let p = |i: u8| PlayerId((seat + i) % 4);
        for i in 0..4 {
            t.battlefield(p(i), "Grizzly Bears");
            t.lands(p(i), "Forest", 2);
        }
        let di = t.battlefield(p(0), "Divine Intervention");
        t.g.objects[di.0 as usize]
            .counters
            .insert("intervention".into(), 1);
        t.set_step(p(3), Step::End);
        t.advance_to(p(0), Step::Upkeep);
        t.resolve_all();
        assert_eq!(
            t.g.result,
            Some(mtg_engine::game::GameResult::Win(vec![p(2)]))
        );
        for i in [3, 0, 1] {
            assert!(t.g.drew_game(p(i)), "seat {seat}: {i}");
            assert!(t.g.player(p(i)).left_game, "seat {seat}: {i}");
        }
        for i in 0..4 {
            let bears = t.g.find_in_zone(Zone::Battlefield, "Grizzly Bears");
            let theirs = bears.iter().filter(|b| t.g.obj(**b).owner == p(i));
            assert_eq!(theirs.count(), 1, "seat {seat}: {i}");
        }
    }
}

/// A player who takes an illegal action, which is reversed, keeps priority and may take another
/// one (734.1, 734.2). Being asked again isn't a repetition: when each player of four tried two
/// illegal actions before passing, with something on the stack and nothing else they could do,
/// the engine took it for a loop of mandatory actions and the game was a draw (property 3,
/// rollback, in games with a range of influence and Grand Melee games).
#[test]
fn illegal_actions_reversed_arent_a_loop_of_mandatory_actions() {
    cr!("104.4b", "734.1", "734.2");
    let mut t = TestGame::new(4);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 1);
    let theirs = t.battlefield(P3, "Forest");
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    let illegal = Answer::Action(Action::PlayLand { card: theirs });
    for p in [P0, P1, P2, P3] {
        for _ in 0..2 {
            t.answer(p, DecisionKind::Priority, illegal.clone());
        }
        t.answer(p, DecisionKind::Priority, Answer::Action(Action::Pass));
    }
    t.g.run_until(20, |g| g.stack.is_empty() || g.is_over());
    assert_eq!(t.g.result, None);
    assert_eq!(t.life(P1), 17);
}

/// Expel the Unworthy: "Choose target creature with mana value 3 or less. If this spell was
/// kicked, instead choose target creature." One of the two targets is always required, so it
/// can't be cast without any creature to target (601.2c), and it can with a bigger one, kicked.
/// The engine took each for a target of a choice that might not be made and offered the spell
/// with no creature there (property 9, legal actions).
#[test]
fn a_spell_with_one_of_two_targets_is_offered_only_if_one_of_them_is_there() {
    cr!("601.2b", "601.2c");
    let cases = [
        // {1}{W}, Kicker {2}{W}.
        ("Expel the Unworthy", None, 5, false),
        ("Expel the Unworthy", Some("Grizzly Bears"), 2, true),
        ("Expel the Unworthy", Some("Serra Angel"), 5, true),
        // Its only target is one for the spell kicked, and that can't be paid for.
        ("Expel the Unworthy", Some("Serra Angel"), 4, false),
        // {W}, Kicker {2}{W}: "Target creature you control gains indestructible until end of
        // turn. If this spell was kicked, instead any number of target creatures you control
        // ...": none is a number.
        ("Divine Resilience", None, 4, true),
        ("Divine Resilience", None, 3, false),
    ];
    for (card, creature, lands, ok) in cases {
        supported(card);
        let mut t = main_phase(&[], &vec!["Plains"; lands]);
        if let Some(name) = creature {
            t.battlefield(P1, name);
        }
        let c = t.hand(P0, card);
        let offered = can_cast(&mut t, P0, c, CastMethod::Normal);
        assert_eq!(offered, ok, "{card}, {creature:?}, {lands} Plains");
        if ok && creature != Some("Grizzly Bears") {
            t.cast(P0, c).kicked(true).go();
            assert_eq!(t.g.stack.len(), 1);
        }
    }
}

/// Imperiosaur: "Spend only mana produced by basic lands to cast this spell." With other lands
/// it can't be paid for (601.2h), whatever is chosen, and the engine offered it (property 9,
/// legal actions). Myr Superion's mana comes from creatures the same way.
#[test]
fn a_spell_only_some_mana_pays_for_is_offered_only_with_that_mana() {
    cr!("601.2h");
    let cases: [(&str, &str, usize, bool); 5] = [
        ("Imperiosaur", "Forest", 4, true),
        ("Imperiosaur", "Forest", 3, false),
        ("Imperiosaur", "Tranquil Thicket", 4, false),
        ("Myr Superion", "Llanowar Elves", 2, true),
        ("Myr Superion", "Forest", 2, false),
    ];
    for (card, source, n, ok) in cases {
        supported(card);
        let mut t = main_phase(&vec![source; n], &[]);
        let c = t.hand(P0, card);
        assert_eq!(
            can_cast(&mut t, P0, c, CastMethod::Normal),
            ok,
            "{card}, {n} {source}"
        );
        // Mana already in the pool counts only if one of those made it.
        for o in t.named_on_battlefield(source) {
            t.activate(P0, o, 0, &[]).unwrap();
        }
        assert_eq!(t.g.player(P0).mana_pool.total() as usize, n);
        let from_pool = can_cast(&mut t, P0, c, CastMethod::Normal);
        assert_eq!(from_pool, ok, "{card}, {n} {source} tapped for mana");
    }
}

/// Mana abilities are activated before costs are paid (601.2g, 601.2h), so the damage they deal
/// leaves less life to pay (119.4). At 2 life, with Karplusan Forest ("{T}: Add {C}. / {T}: Add
/// {R} or {G}. This land deals 1 damage to you.") and Swamp, a spell costing {2/R}{U/P} can be
/// paid for with {C}{B} and 2 life, not with {R}, one land and 2 life. The engine chose {R} for
/// the hybrid symbol and couldn't pay the life (property 14, payment). At 3 life either will do.
#[test]
fn mana_that_costs_life_is_left_when_the_cost_takes_the_life() {
    cr!("107.4f", "119.4", "601.2g", "601.2h");
    supported("Karplusan Forest");
    for (life, ok) in [(2, true), (3, true), (1, false)] {
        let mut t = main_phase(&["Karplusan Forest"], &["Swamp"]);
        let spell = card_from_text("Dear Price", "{2/R}{U/P}", "Sorcery", None, "Draw a card.");
        let c = t.custom(P0, spell, Zone::Hand(P0));
        t.g.players[0].life = life;
        assert_eq!(
            can_cast(&mut t, P0, c, CastMethod::Normal),
            ok,
            "life {life}"
        );
        if ok {
            t.cast(P0, c).go();
            assert!(matches!(t.life(P0), 0 | 1), "life {life}: {}", t.life(P0));
        }
    }
}

/// Ghostfire Blade: "Equip {3} / This Equipment's equip ability costs {2} less to activate if it
/// targets a colorless creature." The targets are chosen before the total cost is determined
/// (601.2c, 601.2f, 602.2b), so with one land it can be activated only if there's a colorless
/// creature to target. The engine offered it with a green creature alone (property 9, legal
/// actions; a spell's own reductions already looked for such a target).
#[test]
fn a_reduction_for_a_target_counts_only_if_there_is_such_a_target() {
    cr!("601.2c", "601.2f", "602.2b");
    interp!("castability-is-optimistic");
    supported("Ghostfire Blade");
    for (creature, lands, ok) in [
        ("Grizzly Bears", 1, false),
        ("Grizzly Bears", 3, true),
        ("Ornithopter", 1, true),
    ] {
        let mut t = main_phase(&["Ghostfire Blade", creature], &vec!["Plains"; lands]);
        let blade =
            t.g.battlefield
                .iter()
                .copied()
                .find(|id| t.g.obj(*id).chars.name == "Ghostfire Blade")
                .unwrap();
        t.g.recompute();
        let listed =
            t.g.legal_actions(P0)
                .iter()
                .any(|a| matches!(a, Action::Activate { source, .. } if *source == blade));
        assert_eq!(listed, ok, "{creature}, {lands} lands");
    }
}
