//! Bugs the properties 9 to 14 of `docs/PROPERTIES.md` found (work item property-tests-3).

use crate::r105_util::card_from_text;
use crate::r601_audit_common::{add_mana, can_cast, options, supported, untapped_lands};
use crate::r800_common::ranged;
use mtg_engine::decision::{Action, Answer, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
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

/// Additional costs other than kicker choose between targets too: gift ("Return target creature
/// an opponent controls to its owner's hand. If the gift was promised, instead return target
/// nonland permanent an opponent controls ...", Into the Flood Maw) and teamwork. The player
/// announces that they'll pay them before choosing targets (601.2b–c), so with only a target that
/// comes with one, the spell can be cast that way. The engine, once it had looked for one of the
/// two targets ([`a_spell_with_one_of_two_targets_is_offered_only_if_one_of_them_is_there`]), left
/// these out (review of the item).
#[test]
fn a_spell_whose_only_target_comes_with_an_additional_cost_is_offered() {
    cr!("601.2b", "601.2c", "702.174m", "702.194c");
    // (the spell, its lands, P0's creature, P1's permanent, whether it can be cast)
    let cases = [
        // {U}.
        ("Into the Flood Maw", "Island", 1, None, "Forest", false),
        ("Into the Flood Maw", "Island", 1, None, "Sol Ring", true),
        // {2}{B}, teamwork 2: "Exile target creature with mana value 3 or less. If this spell was
        // cast using teamwork, instead exile target creature and you gain 3 life."
        ("Cruel Alliance", "Swamp", 3, None, "Serra Angel", false),
        // (Mana value 4 and power 1: neither a target without teamwork nor enough for it.)
        (
            "Cruel Alliance",
            "Swamp",
            3,
            Some("Kami of Old Stone"),
            "Serra Angel",
            false,
        ),
        (
            "Cruel Alliance",
            "Swamp",
            3,
            Some("Craw Wurm"),
            "Serra Angel",
            true,
        ),
    ];
    for (card, land, n, mine, theirs, ok) in cases {
        supported(card);
        let mut t = main_phase(&[], &vec![land; n]);
        if let Some(name) = mine {
            t.battlefield(P0, name);
        }
        let target = t.battlefield(P1, theirs);
        let c = t.hand(P0, card);
        let offered = can_cast(&mut t, P0, c, CastMethod::Normal);
        assert_eq!(offered, ok, "{card} with {mine:?}, {theirs}");
        if ok {
            t.cast(P0, c).kicked(true).target(target).go();
            t.resolve_all();
            assert!(!t.on_battlefield(target), "{card} with {mine:?}, {theirs}");
        }
    }
}

/// The same for a card cast face down from exile: Dream Devourer gives Tear Asunder ({1}{G},
/// kicker {1}{B}: "Exile target artifact or enchantment. If this spell was kicked, exile target
/// nonland permanent instead.") foretell {G}. Its additional costs are those of the spell it
/// becomes (601.2b, 702.143a), not of the card without characteristics in exile.
#[test]
fn a_foretold_spell_whose_only_target_comes_with_its_kicker_is_offered() {
    cr!("601.2b", "601.2c", "702.33a", "702.143a");
    for c in ["Dream Devourer", "Tear Asunder"] {
        supported(c);
    }
    for (lands, ok) in [
        (&["Forest", "Swamp", "Swamp"][..], true),
        (&["Forest"], false),
    ] {
        let mut t = main_phase(&["Dream Devourer"], lands);
        let angel = t.battlefield(P1, "Serra Angel");
        let c = t.hand(P0, "Tear Asunder");
        add_mana(&mut t, P0, ManaType::C, 2);
        t.g.recompute();
        t.g.turn.priority = Some(P0);
        t.g.take_action(P0, Action::Special(SpecialAction::Foretell { card: c }));
        let c = t.g.current(c);
        assert!(t.g.obj(c).face_down);
        t.resolve_all();
        t.advance_to(P1, Step::PrecombatMain);
        t.advance_to(P0, Step::PrecombatMain);
        let foretold = CastMethod::Keyword(KeywordKind::Foretell);
        assert_eq!(can_cast(&mut t, P0, c, foretold.clone()), ok, "{lands:?}");
        if ok {
            t.cast(P0, c)
                .method(foretold)
                .kicked(true)
                .target(angel)
                .go();
            t.resolve_all();
            assert!(!t.on_battlefield(angel));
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

/// Security Rhox: "You may pay {R}{G} rather than pay this spell's mana cost. Spend only mana
/// produced by Treasures to cast it this way." The restriction is on that way of casting it
/// alone. The engine offered it with any mana (review of the item).
#[test]
fn an_alternative_cost_only_some_mana_pays_is_offered_only_with_that_mana() {
    cr!("118.9", "601.2h");
    supported("Security Rhox"); // {2}{R}{G}
    supported("Strike It Rich"); // {R}: "Create a Treasure token."
                                 // (Treasures, Mountains and Forests, cast for {2}{R}{G}, for {R}{G})
    for (treasures, lands, normal, alternative) in [
        (0, 1, false, false),
        (0, 2, true, false),
        (1, 1, false, false),
        (2, 0, false, true),
        (2, 1, true, true),
    ] {
        let mut t = main_phase(&[], &vec!["Mountain"; lands]);
        t.lands(P0, "Forest", lands);
        for _ in 0..treasures {
            let strike = t.hand(P0, "Strike It Rich");
            add_mana(&mut t, P0, ManaType::R, 1);
            t.cast(P0, strike).go();
            t.resolve_all();
        }
        let c = t.hand(P0, "Security Rhox");
        let other = options(&mut t, P0, c)
            .into_iter()
            .find(|o| o.alt_cost.is_some())
            .expect("its alternative cost")
            .method;
        let what = format!("{treasures} Treasures, {lands} of each land");
        assert_eq!(
            can_cast(&mut t, P0, c, CastMethod::Normal),
            normal,
            "{what}"
        );
        assert_eq!(can_cast(&mut t, P0, c, other), alternative, "{what}");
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

/// What the mana abilities leave of the life a cost takes depends on what they really do to the
/// life total: Mana Confluence costs 1 life, Karplusan Forest deals 1 damage, Pristine Talisman
/// gains 1 life first; Glacial Chasm prevents the damage (615.6), Furnace of Rath doubles it, and
/// with Ashiok, Wicked Manipulator a payment of life is replaced, though the player must have that
/// much life. The engine counted what each ability says, and left out spells that could be cast
/// (review of the item; property 14, payment, now has costs that take life).
#[test]
fn a_cost_that_takes_life_counts_the_life_mana_abilities_leave() {
    cr!("119.4", "601.2g", "601.2h", "614.6", "615.6");
    interp!("automatic-mana-payment");
    ruling!(
        "Ashiok, Wicked Manipulator",
        "doesn't allow you to attempt to pay an amount of life greater than your current life total"
    );
    const ASHIOK: &str = "Ashiok, Wicked Manipulator";
    // (what P0 has, the mana cost, P0's life, the life left if it can be cast)
    let cases: [(&[&str], &str, i32, Option<i32>); 22] = [
        (&["Mana Confluence"], "{B}", 2, None),
        (&["Mana Confluence"], "{B}", 3, Some(0)),
        (&["Mana Confluence", ASHIOK], "{B}", 1, None),
        (&["Mana Confluence", ASHIOK], "{B}", 2, Some(2)),
        (&["Karplusan Forest"], "{R}", 2, None),
        (&["Karplusan Forest"], "{R}", 3, Some(0)),
        // The damage isn't replaced: it leaves 1 life, not enough to pay 2.
        (&["Karplusan Forest", ASHIOK], "{R}", 2, None),
        (&["Karplusan Forest", ASHIOK], "{R}", 3, Some(2)),
        (&["Karplusan Forest", "Glacial Chasm"], "{R}", 2, Some(0)),
        (&["Karplusan Forest", "Furnace of Rath"], "{R}", 3, None),
        (&["Karplusan Forest", "Furnace of Rath"], "{R}", 4, Some(0)),
        (&["Mana Confluence", "Pristine Talisman"], "{1}{B}", 1, None),
        (
            &["Mana Confluence", "Pristine Talisman"],
            "{1}{B}",
            2,
            Some(0),
        ),
        (&["Pristine Talisman"], "{1}{B/P}", 2, None),
        (&["Pristine Talisman"], "{1}{B/P}", 3, Some(0)),
        // The Talisman is activated for the life alone, unless the total cost includes no mana
        // payment once {B/P} is to be paid with life (601.2g).
        (&["Mana Confluence", "Pristine Talisman"], "{B}", 1, None),
        (&["Mana Confluence", "Pristine Talisman"], "{B}", 2, Some(0)),
        (&["Pristine Talisman"], "{B/P}", 3, None),
        // The life it gains is there when the 2 life are paid.
        (&["Pristine Talisman"], "{1}", 1, Some(0)),
        (&["Pristine Talisman"], "{0}", 1, None),
        // Trinisphere raises the cost by {2} as {B/P} is paid with life. Each payment of 2 life
        // is replaced.
        (
            &["Wastes", "Wastes", "Wastes", "Trinisphere", ASHIOK],
            "{1}{B/P}",
            2,
            Some(2),
        ),
        (&["K'rrik, Son of Yawgmoth"], "{B}", 4, Some(0)),
    ];
    for (board, cost, life, left) in cases {
        let mut t = main_phase(board, &[]);
        let text = "As an additional cost to cast this spell, pay 2 life.\nDraw a card.";
        let spell = card_from_text("Dear Price", cost, "Sorcery", None, text);
        let c = t.custom(P0, spell, Zone::Hand(P0));
        t.g.players[0].life = life;
        let offered = can_cast(&mut t, P0, c, CastMethod::Normal);
        assert_eq!(offered, left.is_some(), "{board:?}, {cost}, life {life}");
        if let Some(left) = left {
            t.cast(P0, c).go();
            assert_eq!(t.life(P0), left, "{board:?}, {cost}, life {life}");
        }
    }
    // Though mana there already pays for all of it.
    let mut t = main_phase(&["Pristine Talisman"], &[]);
    let c = t.hand(P0, "Toxic Deluge"); // {2}{B}, "pay X life"
    add_mana(&mut t, P0, ManaType::B, 3);
    t.g.players[0].life = 3;
    t.cast(P0, c).x(4).go();
    assert_eq!(t.life(P0), 0);
}

/// With Ashiok, Wicked Manipulator there ("If you would pay life while your library has at least that
/// many cards in it, exile that many cards from the top of your library instead.") life paid for
/// mana isn't gone: at 1 life two Mana Confluences pay for Night's Whisper ({1}{B}). The damage
/// Caves of Koilos deals for {B} is: of 3 life it leaves too little for Bitter Triumph's "pay 3 life".
/// (Both were listed as gaps by work item engine-fixes-dec23-6.)
#[test]
fn life_paid_for_mana_isnt_gone_with_ashiok_but_damage_is() {
    cr!("119.4", "601.2g", "601.2h", "614.6");
    interp!("automatic-mana-payment");
    let ashiok = "Ashiok, Wicked Manipulator";
    for (with, ok) in [(&[ashiok][..], true), (&[], false)] {
        let mut t = main_phase(with, &["Mana Confluence", "Mana Confluence"]);
        t.g.players[0].life = 1;
        let whisper = t.hand(P0, "Night's Whisper");
        assert_eq!(can_cast(&mut t, P0, whisper, CastMethod::Normal), ok);
        if ok {
            let library = t.library_size(P0);
            t.cast(P0, whisper).go();
            assert_eq!((t.life(P0), library - t.library_size(P0)), (1, 2));
        }
    }
    for (life, left) in [(3, None), (4, Some(3))] {
        let mut t = main_phase(&[ashiok], &["Caves of Koilos", "Caves of Koilos"]);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.players[0].life = life;
        let triumph = t.hand(P0, "Bitter Triumph");
        let ok = can_cast(&mut t, P0, triumph, CastMethod::Normal);
        assert_eq!(ok, left.is_some(), "{life} life");
        if let Some(left) = left {
            t.cast(P0, triumph).target(bears).go();
            assert_eq!(t.life(P0), left);
        }
    }
}

/// A cost that takes a tapped creature takes one tapped for the mana (601.2g before 601.2h), also
/// where the mana goes through a filter ("{1}, {T}: Add {W}{U}."), or comes from a permanent that
/// can make less once it's used (Gemstone Mine's counters): only payments with neither were found.
#[test]
fn a_creature_tapped_for_mana_is_returned_or_untapped_beside_a_filter() {
    cr!("601.2g", "601.2h", "602.2b", "605.3a", "702.188a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    ruling!(
        "Spider-Sense",
        "if you tap a creature with a mana ability to pay part of the spell's web-slinging cost, you could also return that creature to your hand"
    );
    ruling!(
        "Halo Fountain",
        "Activating mana abilities is done before paying costs when activating an ability."
    );
    let web = CastMethod::Keyword(KeywordKind::WebSlinging);
    let [birds, elves, signet] = ["Birds of Paradise", "Llanowar Elves", "Azorius Signet"];
    // Web-slinging {2}{W} (Spider-UK), {R}{G} (Scarlet Spider) and {W} (Spider-Man): "... if you
    // also return a tapped creature you control to its owner's hand."
    let [uk, scarlet] = ["Spider-UK", "Scarlet Spider, Ben Reilly"];
    let man = "Spider-Man, Web-Slinger";
    for (spider, mine, hand, returned) in [
        (uk, vec![birds, signet, "Plains"], None, Some(birds)),
        (uk, vec![birds, signet], None, None),
        (uk, vec!["Memnite", signet, "Plains", "Plains"], None, None),
        (
            uk,
            vec![birds, "Gemstone Mine"],
            Some("Simian Spirit Guide"),
            Some(birds),
        ),
        (uk, vec![birds, "Gemstone Mine"], None, None),
        // Its {G} pays for the Signet, or for "{R/G}, {T}: Add {R}{R}, {R}{G}, or {G}{G}."
        (man, vec![elves, signet], None, Some(elves)),
        (scarlet, vec![elves, "Fire-Lit Thicket"], None, Some(elves)),
        (
            scarlet,
            vec!["Memnite", "Mountain", "Fire-Lit Thicket"],
            None,
            None,
        ),
        // Its {U} "can't be spent to cast a nonartifact spell": the Island's pays for the Signet.
        (
            man,
            vec!["Hydraulic Helper", signet, "Island"],
            None,
            Some("Hydraulic Helper"),
        ),
        // "{T}, Sacrifice this creature: Add {C}{C}." leaves nothing to return.
        (man, vec!["Generator Servant", signet], None, None),
    ] {
        supported(spider);
        let mut t = main_phase(&mine, &[]);
        for land in t.named_on_battlefield("Gemstone Mine") {
            t.g.obj_mut(land).counters.insert("mining".into(), 3);
        }
        hand.map(|name| t.hand(P0, name));
        let spell = t.hand(P0, spider);
        t.g.dirty = true;
        t.g.recompute();
        let ok = can_cast(&mut t, P0, spell, web.clone());
        assert_eq!(ok, returned.is_some(), "{spider} with {mine:?}");
        let cast = t.cast(P0, spell).method(web.clone()).try_go();
        assert_eq!(cast.is_ok(), ok, "{spider} with {mine:?}: {cast:?}");
        if let Some(name) = returned {
            assert!(t.in_hand(P0, name), "{mine:?}\n{}", t.dump_log());
        }
    }
    // "{W}, {T}, Untap a tapped creature you control: Create a 1/1 green and white Citizen
    // creature token."
    for (mine, ok) in [
        (vec![elves, signet], true),
        (vec!["Memnite", "Island", signet], false),
    ] {
        let mut t = main_phase(&mine, &[]);
        let fountain = t.battlefield(P0, "Halo Fountain");
        t.g.turn.priority = Some(P0);
        let of = |a: &Action| matches!(a, Action::Activate { source, .. } if *source == fountain);
        assert_eq!(t.g.legal_actions(P0).iter().any(of), ok, "{mine:?}");
        let done = t.activate(P0, fountain, 0, &[]);
        assert_eq!(done.is_ok(), ok, "{mine:?}: {done:?}");
        let creature = t.named_on_battlefield(mine[0])[0];
        assert!(!t.g.obj(creature).tapped);
        t.resolve_all();
        let citizens = t.named_on_battlefield("Citizen Token").len();
        assert_eq!(citizens, usize::from(ok), "{}", t.dump_log());
    }
}

/// Hex Parasite: "{X}{B/P}: Remove up to X counters from target permanent. ..." Pristine
/// Talisman: "{T}: Add {C}. You gain 1 life." With 1 life, X = 1 leaves mana to pay, and so a
/// chance to activate the Talisman, before 2 life are paid for {B/P}; X = 0 doesn't (601.2b,
/// 601.2g, 602.2b). The engine looked only at X = 0 (property 14, payment, in the item's review).
#[test]
fn an_x_that_leaves_mana_to_pay_lets_mana_abilities_gain_life_for_the_rest() {
    cr!("107.4f", "601.2b", "601.2g", "602.2b");
    interp!("castability-is-optimistic");
    for (life, x, ok) in [(1, None, true), (1, Some(1), true), (1, Some(0), false)] {
        let mut t = main_phase(&["Hex Parasite", "Pristine Talisman"], &[]);
        let parasite = t.named_on_battlefield("Hex Parasite")[0];
        t.g.players[0].life = life;
        let offered = t.g.legal_actions(P0);
        let of_it =
            |a: &Action| matches!(a, Action::Activate { source, .. } if *source == parasite);
        assert!(offered.iter().any(of_it));
        if let Some(x) = x {
            t.answer(P0, DecisionKind::X, Answer::Number(x));
        }
        let done = t.activate(P0, parasite, 0, &[Entity::Object(parasite)]);
        assert_eq!(done.is_ok(), ok, "X = {x:?}: {done:?}");
        assert_eq!(t.life(P0), if ok { 0 } else { life }, "X = {x:?}");
    }
    // Without the Talisman, no X does.
    let mut t = main_phase(&["Hex Parasite", "Wastes"], &[]);
    t.g.players[0].life = 1;
    let parasite = t.named_on_battlefield("Hex Parasite")[0];
    let offered = t.g.legal_actions(P0);
    assert!(!offered
        .iter()
        .any(|a| matches!(a, Action::Activate { source, .. } if *source == parasite)));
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

/// Such a creature may be tapped for a cost with more to it, or none of its own {T}: Rasputin, the
/// Oneiromancer ("{T}, Remove one or more dream counters from Rasputin: Add that much {C}."),
/// Haruspex ("{T}, Remove X +1/+1 counters from this creature: Add X mana of any one color."), Hazel
/// of the Rootbloom ("{T}, Pay 2 life, Tap X untapped tokens you control: Add X mana in any
/// combination of colors."), Seton, Krosan Protector ("Tap an untapped Druid you control: Add {G}.",
/// a Druid itself) and Grand Architect ("Tap an untapped blue creature you control: Add {C}{C}. ...",
/// itself blue). They weren't counted. (Found on random boards by the review of property-tests-3
/// after its merge.)
#[test]
fn a_creature_whose_mana_costs_more_than_its_tap_is_tapped_first() {
    cr!("107.3a", "601.2g", "601.2h", "602.2b", "605.3a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    let [rasputin, haruspex] = ["Rasputin, the Oneiromancer", "Haruspex"];
    let [hazel, seton, architect] = [
        "Hazel of the Rootbloom",
        "Seton, Krosan Protector",
        "Grand Architect",
    ];
    // Halo Fountain: "{W}, {T}, Untap a tapped creature you control: Create a 1/1 green and white
    // Citizen creature token." and "{W}{W}, {T}, Untap two tapped creatures you control: Draw a
    // card."
    let fountain = "Halo Fountain";
    supported(fountain);
    for (creatures, counters, food, plains, one, two) in [
        (&[rasputin][..], Some(("dream", 1)), false, 1, true, false),
        (&[rasputin], None, false, 1, false, false),
        (&[haruspex], Some(("+1/+1", 1)), false, 0, true, false),
        (
            &[haruspex, "Llanowar Elves"],
            Some(("+1/+1", 2)),
            false,
            0,
            true,
            true,
        ),
        (&[hazel], None, true, 0, true, false),
        (&[hazel], None, false, 1, false, false),
        (&[seton], None, false, 1, true, false),
        (&[seton], None, false, 0, false, false),
        (&[architect], None, false, 1, true, false),
        (
            &[architect, "Merfolk of the Pearl Trident"],
            None,
            false,
            2,
            true,
            true,
        ),
        (
            &["Merfolk of the Pearl Trident"],
            None,
            false,
            2,
            false,
            false,
        ),
        // "{T}, Tap an untapped permanent you control: Add one mana of any color."
        (&["Gene Pollinator"], None, true, 0, true, false),
        (
            &["Gene Pollinator", "Birds of Paradise"],
            None,
            true,
            0,
            true,
            true,
        ),
        (&["Gene Pollinator", "Memnite"], None, false, 1, true, true),
    ] {
        let what = format!("{creatures:?} {counters:?} {food} {plains}");
        for (index, payable) in [(0, one), (1, two)] {
            let mut t = main_phase(&[fountain], &[]);
            t.lands(P0, "Plains", plains);
            for name in creatures {
                supported(name);
                let id = t.battlefield(P0, name);
                if let Some((kind, n)) = counters.filter(|_| creatures[0] == *name) {
                    t.g.obj_mut(id).counters.insert(kind.into(), n);
                }
            }
            if food {
                let food = CardDb::global().token("Food").unwrap();
                let id = t.place_def(P0, food, Zone::Battlefield);
                t.g.obj_mut(id).kind = ObjKind::Token;
            }
            t.library_top(P0, "Shock");
            t.g.dirty = true;
            t.g.recompute();
            let fountain = t.named_on_battlefield(fountain)[0];
            let ability = t.g.obj(fountain).chars.abilities[index].uid;
            let act = Action::Activate {
                source: fountain,
                ability,
            };
            let listed = t.g.legal_actions(P0).contains(&act);
            assert_eq!(listed, payable, "{what}, ability {index}");
            let done = t.g.perform_action(P0, act).is_ok();
            assert_eq!(done, payable, "{what}, ability {index}");
        }
    }
}
