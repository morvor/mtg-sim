//! CR 107.3, 601.2b, 601.2f: the values of X a spell may be cast with. A cost reduction can
//! let X exceed the mana available, also when there is none at all; and when the text
//! defines X (CR 107.3c, "X is the number of ... in an opponent's graveyard as you cast this
//! spell"), a value it doesn't allow is never announced, even if it's the only one the
//! player could pay for (the cost can't be paid and the casting is reversed, CR 601.2h,
//! 734.1). The greatest X a spell could be cast with, offered and the default
//! (`default-numbers`), is judged with the spell having that X: its mana value includes it
//! (CR 202.3e) for the cost changes and prohibitions that look at it. Kills casting.rs
//! mutation survivors of the fresh sample (docs/MUTATION.md, "casting.rs (fresh sample)").

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn;
use mtg_engine::types::*;
use mtg_engine::*;

/// `2099:33` (`avail + 64` became `avail * 64`): with no mana at all the search for the
/// greatest X a reduction lets the player pay for found none.
#[test]
fn a_cost_reduction_lets_x_exceed_the_mana_available_with_no_mana_at_all() {
    cr!("601.2f", "601.2b", "107.3m");
    interp!("default-numbers");
    ruling!(
        "Etherium Sculptor",
        "This effect doesn't change the mana cost or mana value of an artifact spell. Rather, it reduces the total cost of the spell"
    );
    supported("Stonecoil Serpent");
    supported("Etherium Sculptor");
    let mut t = TestGame::new(2);
    t.set_step(P0, turn::Step::PrecombatMain);
    t.battlefield(P0, "Etherium Sculptor");
    let serpent = t.hand(P0, "Stonecoil Serpent");
    // X = 1 costs {1}, which the Sculptor reduces to {0}: the greatest X P0 can pay for
    // with no mana, offered and taken by default (`default-numbers`).
    let spell = t.cast(P0, serpent).go();
    assert_eq!(offered_x_max(&t, P0), Some(1));
    assert_eq!(x_of(&t, spell), Some(1));
    // Its mana value is still 1 (X = 1), though it cost {0}.
    assert_eq!(t.g.mana_value_of(spell), 1);
    t.resolve();
    let perm = t.g.current(serpent);
    assert!(t.on_battlefield(perm), "it enters with a +1/+1 counter");
    assert_eq!(t.counters(perm, counters::PLUS1), 1);
    assert_eq!(t.pt(perm), (1, 1));
}

/// "X can't be 0": the least value that may be chosen is looked for beyond the mana there
/// is, since a reduction may pay for all of it.
#[test]
fn a_reduction_alone_pays_for_an_x_that_cant_be_0() {
    cr!("107.3a", "601.2f", "602.2b");
    let can = |t: &mut TestGame, id: ObjectId| {
        let is = |a: &decision::Action| matches!(a, decision::Action::Activate { source, .. } if *source == id);
        t.g.legal_actions(P0).iter().any(is)
    };
    for less in [false, true] {
        // "{X}, {T}: ...", with no mana at all: X = 2 costs {0}.
        let mut t = TestGame::new(2);
        let helm = t.battlefield(P0, "Helm of Obedience");
        if less {
            t.battlefield(P0, "Tezzeret, Betrayer of Flesh");
        }
        assert_eq!(can(&mut t, helm), less);
        t.answer(P0, DecisionKind::X, Answer::Number(2));
        let done = t.activate(P0, helm, 0, &[Entity::Player(P1)]);
        assert_eq!(done.is_ok(), less);
        t.resolve_all();
        assert_eq!(t.graveyard_size(P1), if less { 2 } else { 0 });
        // "{X}{X}, {T}: Copy target activated or triggered ability you control X times":
        // X = 1 costs {1}{1}, less {2}.
        let mut t = TestGame::new(2);
        let gogo = t.battlefield(P0, "Gogo, Master of Mimicry");
        t.battlefield(P0, "Encroaching Mycosynth");
        if less {
            t.battlefield(P0, "Tezzeret, Betrayer of Flesh");
        }
        t.battlefield(P0, "Soul Warden");
        t.enter(P1, "Memnite");
        t.settle();
        let gains = *t.g.stack.last().expect("Soul Warden's trigger");
        assert_eq!(can(&mut t, gogo), less);
        let done = t.activate(P0, gogo, 0, &[Entity::Object(gains)]);
        assert_eq!(done.is_ok(), less);
        t.resolve_all();
        assert_eq!(t.life(P0), if less { 22 } else { 21 });
    }
}

/// `2206:55` (`x > cap || !x_ok(x)` became `&&`): when no allowed value of X can be paid
/// for, the value the casting falls back to isn't an allowed one either, and the casting
/// is illegal instead of going ahead with it.
#[test]
fn x_defined_by_an_opponents_graveyard_cant_be_another_value_even_one_you_can_pay_for() {
    cr!("107.3c", "601.2b", "601.2f", "601.2h", "734.1");
    ruling!(
        "Spoils of War",
        "You can’t choose a higher or lower value for X."
    );
    ruling!(
        "Goblin Electromancer",
        "Goblin Electromancer's effect reduces only generic mana in the spell's total cost."
    );
    supported("Spoils of War");
    supported("Goblin Electromancer");
    for in_graveyard in [2, 3] {
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        t.battlefield(P0, "Goblin Electromancer");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Swamp", 2);
        for _ in 0..in_graveyard {
            t.graveyard(P1, "Grizzly Bears");
        }
        let spoils = t.hand(P0, "Spoils of War");
        // X must be the number in P1's graveyard. With two Swamps and the Electromancer's
        // {1} less, X = 2 costs {1}{B}, X = 3 costs {2}{B}.
        let r = t.cast(P0, spoils).target(bears).try_go();
        if in_graveyard == 3 {
            assert!(r.is_err(), "X can only be 3, which P0 can't pay for: {r:?}");
            assert!(t.in_hand(P0, "Spoils of War"), "the casting is reversed");
            assert_eq!(untapped_lands(&t, P0), 2);
        } else {
            let spell = r.expect("X = 2 is cast");
            assert_eq!(x_of(&t, spell), Some(2));
            t.resolve();
            assert_eq!(t.counters(bears, counters::PLUS1), 2);
        }
    }
}

const REIDANE: &str = "Reidane, God of the Worthy // Valkmira, Protector's Shield";

/// The review's engine fix: the greatest X is judged with the spell having that X, whose
/// mana value includes it (CR 202.3e), so a cost increase from mana value 4 on counts.
/// Blaze ({X}{R}) with five Mountains under an opponent's Reidane ("Noncreature spells your
/// opponents cast with mana value 4 or greater cost {2} more to cast."): X = 2 (mana value
/// 3) costs {2}{R}; X = 3 or 4 costs {2} more than the Mountains can pay. The search judged
/// every X at mana value 1 and offered and defaulted to 4, a casting that failed.
#[test]
fn the_greatest_x_counts_a_cost_increase_for_the_mana_value_it_gives() {
    cr!("202.3e", "601.2b", "601.2f");
    interp!("default-numbers");
    ruling!(
        "Reidane, God of the Worthy // Valkmira, Protector's Shield",
        "If a spell has {X} in its mana cost, use the value of X to determine whether its mana value is 4 or greater. If it is, Reidane's last ability will apply. If not, it won't."
    );
    supported(REIDANE);
    supported("Blaze");
    let mut t = TestGame::new(2);
    t.set_step(P0, turn::Step::PrecombatMain);
    t.battlefield(P1, REIDANE);
    t.lands(P0, "Mountain", 5);
    let blaze = t.hand(P0, "Blaze");
    let spell = t.cast(P0, blaze).target(P1).go();
    assert_eq!(offered_x_max(&t, P0), Some(2));
    assert_eq!(x_of(&t, spell), Some(2));
    assert_eq!(untapped_lands(&t, P0), 2);
    t.resolve();
    assert_eq!(t.life(P1), 18);
}

/// The review's engine fix: a reduction from a mana value on can make a greater X cheaper
/// than a smaller one, so every X up to the bound is looked at. Krosan Drover ("Creature
/// spells you cast with mana value 6 or greater cost {2} less to cast.") and four Forests:
/// Endless One ({X}) with X = 5 costs {5}, but with X = 6 it costs {4} (with X = 7, {5}).
/// The search judged every X at mana value 0, stopped at the first X the Forests couldn't
/// cover, and offered and defaulted to 4.
#[test]
fn the_greatest_x_counts_a_reduction_from_a_mana_value_on() {
    cr!("202.3e", "601.2b", "601.2f", "107.3m");
    interp!("default-numbers");
    supported("Krosan Drover");
    supported("Endless One");
    let mut t = TestGame::new(2);
    t.set_step(P0, turn::Step::PrecombatMain);
    t.battlefield(P0, "Krosan Drover");
    t.lands(P0, "Forest", 4);
    let one = t.hand(P0, "Endless One");
    let spell = t.cast(P0, one).go();
    assert_eq!(offered_x_max(&t, P0), Some(6));
    assert_eq!(x_of(&t, spell), Some(6));
    assert_eq!(untapped_lands(&t, P0), 0);
    t.resolve();
    let perm = t.g.current(one);
    assert_eq!(t.counters(perm, counters::PLUS1), 6);
}

/// The review's engine fix: a value of X with which the proposed spell can't be cast isn't
/// the greatest X it could be cast with (CR 601.2e). Void Winnower ("Your opponents can't
/// cast spells with even mana values.") and six Wastes: Endless One with X = 6 can't be
/// cast, with X = 5 it can (the ruling's own example). The search ignored the prohibition
/// and defaulted to 6, a casting that failed.
#[test]
fn the_greatest_x_isnt_one_a_prohibition_on_its_mana_value_forbids() {
    cr!("202.3e", "601.3a", "601.2e");
    interp!("default-numbers");
    ruling!(
        "Void Winnower",
        "For spells with {X} in their mana costs, use the value chosen for X to determine if the spell's mana value is even or not. For example, your opponent could cast Endless One (with mana cost {X}) with X equal to 5, but not with X equal to 6."
    );
    supported("Void Winnower");
    supported("Endless One");
    let setup = || {
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        t.battlefield(P1, "Void Winnower");
        t.lands(P0, "Wastes", 6);
        let one = t.hand(P0, "Endless One");
        (t, one)
    };
    let (mut t, one) = setup();
    // Some X makes its mana value odd, so it may begin to be cast (CR 601.3a).
    assert!(can_cast(&mut t, P0, one, CastMethod::Normal));
    let spell = t.cast(P0, one).go();
    assert_eq!(offered_x_max(&t, P0), Some(5));
    assert_eq!(x_of(&t, spell), Some(5));
    assert_eq!(untapped_lands(&t, P0), 1);
    // Announced anyway, X = 6 makes the proposed spell illegal (CR 601.2e).
    let (mut t, one) = setup();
    assert!(t.cast(P0, one).x(6).try_go().is_err());
    assert_eq!(untapped_lands(&t, P0), 6);
}

/// `2166:25` (the search for the greatest X stopped requiring the Shoal's alternative cost to
/// be payable with that X), killable since the review's engine fix: Blazing Shoal ("You may
/// exile a red card with mana value X from your hand rather than pay this spell's mana
/// cost.") with Crimson Kobolds (mana value 0) and Goblin Piker (2) in hand and no lands.
/// Without Reidane, X is 2 (the Piker). Under an opponent's Reidane, X = 2 makes it a spell
/// with mana value 4 that costs {2} more, and no card pays for X = 1, so X is 0 (the
/// Kobolds); the mutant offered and defaulted to 1, which no card pays for.
#[test]
fn a_shoals_greatest_x_is_one_its_alternative_cost_can_be_paid_with() {
    cr!("107.3a", "118.9", "202.3e", "601.2b", "601.2f");
    interp!("default-numbers");
    ruling!(
        "Reidane, God of the Worthy // Valkmira, Protector's Shield",
        "If a spell has {X} in its mana cost, use the value of X to determine whether its mana value is 4 or greater. If it is, Reidane's last ability will apply. If not, it won't."
    );
    supported("Blazing Shoal");
    supported("Crimson Kobolds");
    supported("Goblin Piker");
    for reidane in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        if reidane {
            t.battlefield(P1, REIDANE);
        }
        let bears = t.battlefield(P0, "Grizzly Bears");
        let shoal = t.hand(P0, "Blazing Shoal");
        t.hand(P0, "Crimson Kobolds");
        t.hand(P0, "Goblin Piker");
        let alt = t
            .cast_options(P0, shoal)
            .into_iter()
            .map(|o| o.method)
            .find(|m| matches!(m, CastMethod::Alternative(_)))
            .expect("the Shoal's alternative cost");
        let spell = t.cast(P0, shoal).method(alt).target(bears).go();
        let (x, exiled, kept) = if reidane {
            (0, "Crimson Kobolds", "Goblin Piker")
        } else {
            (2, "Goblin Piker", "Crimson Kobolds")
        };
        assert_eq!(offered_x_max(&t, P0), Some(x), "Reidane: {reidane}");
        assert_eq!(x_of(&t, spell), Some(x as i32), "Reidane: {reidane}");
        assert!(t.in_exile(exiled), "Reidane: {reidane}");
        assert!(t.in_hand(P0, kept), "Reidane: {reidane}");
        t.resolve();
        assert_eq!(t.pt(bears), (2 + x as i32, 2), "Reidane: {reidane}");
    }
}

/// Convoke, improvise and delve help pay the total cost determined with X (CR 702.51b,
/// 702.126b, 702.66b: they apply "only after the total cost ... is determined"; their
/// rulings: X is chosen first): the greatest X offered, and the default (`default-numbers`),
/// counts what they could pay. Before the review of work item nversion-costs-2 it counted
/// mana only (Chord of Calling with three Forests and four green creatures was offered X up
/// to 0; found by the costs reference's check of X + 1).
#[test]
fn the_greatest_x_counts_what_convoke_improvise_and_delve_could_pay() {
    cr!("107.3a", "601.2b", "702.51a", "702.51b", "702.126a", "702.126b", "702.66a", "702.66b");
    interp!("default-numbers");
    ruling!(
        "Chord of Calling",
        "That choice, plus any cost increases or decreases, will determine the spell's total cost. Then you can tap creatures you control to help pay that cost."
    );
    ruling!(
        "Whir of Invention",
        "Then you can tap artifacts you control to help pay that cost."
    );
    ruling!(
        "Logic Knot",
        "To cast Logic Knot, you choose a value for X, determine the total cost, then pay the total cost with some combination of mana and exiling cards."
    );
    supported("Chord of Calling");
    supported("Whir of Invention");
    supported("Logic Knot");
    // Chord of Calling {X}{G}{G}{G} (convoke), three Forests and four green creatures: X = 4,
    // {4}{G}{G}{G}.
    let mut t = TestGame::new(2);
    t.set_step(P0, turn::Step::PrecombatMain);
    t.lands(P0, "Forest", 3);
    let bears: Vec<ObjectId> = (0..4).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
    let chord = t.hand(P0, "Chord of Calling");
    let spell = t.cast(P0, chord).go();
    assert_eq!(offered_x_max(&t, P0), Some(4));
    assert_eq!(x_of(&t, spell), Some(4));
    assert!(bears.iter().all(|b| is_tapped(&t, *b)));
    assert_eq!(untapped_lands(&t, P0), 0);
    // Whir of Invention {X}{U}{U}{U} (improvise), four Islands and four artifacts: X = 5,
    // {5}{U}{U}{U}.
    let mut t = TestGame::new(2);
    t.set_step(P0, turn::Step::PrecombatMain);
    t.lands(P0, "Island", 4);
    let arts: Vec<ObjectId> = (0..4).map(|_| t.battlefield(P0, "Ornithopter")).collect();
    t.library_top(P0, "Memnite");
    let whir = t.hand(P0, "Whir of Invention");
    let spell = t.cast(P0, whir).go();
    assert_eq!(offered_x_max(&t, P0), Some(5));
    assert_eq!(x_of(&t, spell), Some(5));
    assert!(arts.iter().all(|a| is_tapped(&t, *a)));
    assert_eq!(untapped_lands(&t, P0), 0);
    // Logic Knot {X}{U}{U} (delve), two Islands and five cards in the graveyard: X = 5,
    // {5}{U}{U}.
    let mut t = TestGame::new(2);
    t.set_step(P1, turn::Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let target = t.cast(P1, bolt).target(P0).go();
    t.lands(P0, "Island", 2);
    for _ in 0..5 {
        t.graveyard(P0, "Grizzly Bears");
    }
    let knot = t.hand(P0, "Logic Knot");
    let spell = t.cast(P0, knot).target(target).go();
    assert_eq!(offered_x_max(&t, P0), Some(5));
    assert_eq!(x_of(&t, spell), Some(5));
    assert!(t.player(P0).graveyard.is_empty());
    assert_eq!(untapped_lands(&t, P0), 0);
}

/// Mana that may be spent as though it were mana of another type to cast a spell (CR 609.4b,
/// 118.14) pays the colored symbols beside its {X}: the greatest X offered, and the default
/// (`default-numbers`), counts it, as the list of the spells a player can cast does. With four
/// Swamps, X = 3 for {X}{G} and {X}{R}. Before the review of work item property-tests-3 no value
/// seemed payable, so the default was the mana available, X = 4, which can't be paid for: the
/// casting was reversed (found by property 14, with Vizier of the Menagerie).
#[test]
fn the_greatest_x_counts_mana_spent_as_though_it_were_of_another_type() {
    cr!("107.3a", "601.2b", "601.2h", "609.4b", "118.14");
    interp!("default-numbers");
    ruling!(
        "Vizier of the Menagerie",
        "You may spend mana as though it were mana of any type to cast any creature spell, not just creature spells that you cast from the top of your library."
    );
    ruling!(
        "Gonti, Lord of Luxury",
        "You may look at and cast that card (and spend mana as though it were mana of any type to do so) even if Gonti leaves the battlefield."
    );
    ruling!(
        "Draugr Necromancer",
        "You must pay its costs, and you must follow all applicable timing rules."
    );
    let boards = [
        ("Vizier of the Menagerie", "Hungering Hydra", "Swamp"),
        ("Gonti, Lord of Luxury", "Blaze", "Swamp"),
        (
            "Draugr Necromancer",
            "Hungering Hydra",
            "Snow-Covered Swamp",
        ),
    ];
    for (permission, x_spell, land) in boards {
        supported(permission);
        supported(x_spell);
        let mut t = TestGame::new(2);
        let card = match permission {
            // "You can spend mana of any type to cast creature spells."
            "Vizier of the Menagerie" => {
                t.battlefield(P0, permission);
                t.hand(P0, x_spell)
            }
            // "... exile one of them face down ... You may cast that card for as long as it
            // remains exiled, and mana of any type can be spent to cast that spell."
            "Gonti, Lord of Luxury" => {
                let card = t.library_top(P1, x_spell);
                t.answer_targets(P0, &[Entity::Player(P1)]);
                t.answer_choose_moved(P0, &[Entity::Object(card)]);
                t.enter(P0, permission);
                card
            }
            // P1's Hydra, a 0/0, is exiled with an ice counter: "... you may spend mana from
            // snow sources as though it were mana of any color to cast those spells."
            _ => {
                t.battlefield(P0, permission);
                t.battlefield(P1, x_spell)
            }
        };
        t.resolve_all();
        t.set_step(P0, turn::Step::PrecombatMain);
        t.lands(P0, land, 4);
        let card = t.g.current(card);
        let mut cast = t.cast(P0, card);
        if x_spell == "Blaze" {
            cast = cast.target(P1);
        }
        let spell = cast.go();
        assert_eq!(offered_x_max(&t, P0), Some(3), "{permission}");
        assert_eq!(x_of(&t, spell), Some(3), "{permission}");
        assert_eq!(untapped_lands(&t, P0), 0, "{permission}");
        t.resolve();
        if x_spell == "Blaze" {
            assert_eq!(t.life(P1), 17);
        } else {
            assert_eq!(t.pt(t.g.current(card)), (3, 3), "{permission}");
        }
    }
}

/// The default X (`default-numbers`: the greatest the spell could be cast with) is paid for with
/// mana that may be spent on the spell (CR 106.6): with three Mountains and Mishra's Workshop
/// ("Spend this mana only to cast artifact spells."), X = 2 for Blaze and X = 6 for Stonecoil
/// Serpent. The values offered count the Workshop's mana for both, as the list of the spells
/// that can be cast does (`castability-is-optimistic`). Before the review of work item
/// property-tests-3 the default did too, and casting Blaze by default was reversed (found by
/// property 14).
#[test]
fn the_default_x_is_paid_for_with_mana_that_may_be_spent_on_the_spell() {
    cr!("106.6", "107.3a", "601.2b", "601.2h");
    interp!("default-numbers");
    for (name, x) in [("Blaze", 2), ("Stonecoil Serpent", 6)] {
        supported(name);
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        t.lands(P0, "Mountain", 3);
        t.battlefield(P0, "Mishra's Workshop");
        let card = t.hand(P0, name);
        let mut cast = t.cast(P0, card);
        if name == "Blaze" {
            cast = cast.target(P1);
        }
        let spell = cast.go();
        assert_eq!(x_of(&t, spell), Some(x), "{name}");
        assert_eq!(untapped_lands(&t, P0), usize::from(x == 2), "{name}");
    }
}

/// The default X (`default-numbers`) is one that can be paid for with each permanent tapped once:
/// for mana, or for convoke or improvise (CR 601.2g-h: a creature tapped for its mana can't be
/// tapped again as the total cost is paid). Chord of Calling ({X}{G}{G}{G}) with three Forests,
/// Llanowar Elves and Grizzly Bears: X = 2. The values offered count the Elves for both, as the
/// list of the spells that can be cast does (`castability-is-optimistic`). Before the review of
/// work item property-tests-3 the default did too, and casting a convoke or improvise spell
/// with {X} by default was reversed whenever such a permanent was there.
#[test]
fn the_default_x_taps_each_permanent_for_mana_or_to_convoke_or_improvise() {
    cr!("107.3a", "601.2g", "601.2h", "702.51a", "702.126a");
    interp!("default-numbers", "castability-is-optimistic");
    ruling!(
        "Chord of Calling",
        "activating that ability while casting a spell with convoke will result in the creature being tapped before you pay the spell's costs. You won't be able to tap it again for convoke."
    );
    ruling!(
        "Whir of Invention",
        "activating that ability while casting a spell with improvise will result in the artifact being tapped when you pay the spell's costs. You won't be able to tap it again for improvise."
    );
    let (chord, whir) = ("Chord of Calling", "Whir of Invention");
    // The spell, the lands, the other permanents, the default X, and the greatest offered.
    type Board<'a> = (&'a str, (&'a str, usize), &'a [(&'a str, usize)], i32, i64);
    let boards: [Board; 6] = [
        (
            chord,
            ("Forest", 3),
            &[("Llanowar Elves", 1), ("Grizzly Bears", 1)],
            2,
            3,
        ),
        (
            chord,
            ("Forest", 5),
            &[("Llanowar Elves", 10), ("Grizzly Bears", 1)],
            13,
            23,
        ),
        // Sol Ring makes {C}{C}, more than it pays by improvising.
        (whir, ("Island", 3), &[("Sol Ring", 1)], 2, 3),
        (
            whir,
            ("Island", 4),
            &[("Sol Ring", 1), ("Ornithopter", 1)],
            4,
            5,
        ),
        // Pentad Prism's counters make its mana, without tapping it: it's used for both.
        (whir, ("Island", 3), &[("Pentad Prism", 1)], 3, 3),
        // Lotus Petal is sacrificed for mana, so it isn't there to be tapped.
        (whir, ("Island", 3), &[("Lotus Petal", 2)], 2, 4),
    ];
    for (name, (land, lands), others, x, offered) in boards {
        supported(name);
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        t.lands(P0, land, lands);
        for (other, n) in others {
            for _ in 0..*n {
                let o = t.battlefield(P0, other);
                if *other == "Pentad Prism" {
                    t.g.add_counters(Entity::Object(o), counters::CHARGE, 2, None);
                }
            }
        }
        let card = t.hand(P0, name);
        let spell = t.cast(P0, card).go();
        assert_eq!(x_of(&t, spell), Some(x), "{name} with {others:?}");
        assert_eq!(
            offered_x_max(&t, P0),
            Some(offered),
            "{name} with {others:?}"
        );
        assert!(
            t.g.permanents_controlled_by(P0)
                .iter()
                .all(|o| t.g.obj(*o).tapped),
            "{name} with {others:?}: everything is tapped"
        );
    }
}

/// The greatest X offered, and a spell's default (`default-numbers`), counts what a mana ability
/// that costs mana adds (CR 605.3a: it may be activated as the spell is cast, its {2} paid with
/// other mana): with five Swamps and Cabal Coffers ("{2}, {T}: Add {B} for each Swamp you
/// control.") there's {B}{B}{B} and {B}{B}{B}{B}{B}, X = 6 for Consume Spirit ({X}{1}{B}) and for
/// Drana's {X}{B}{B}. Before the review of work item property-tests-3 the values offered stopped
/// at the mana available without it, 5.
#[test]
fn the_greatest_x_counts_a_mana_ability_that_costs_mana() {
    cr!("107.3a", "601.2b", "601.2g", "602.2b", "605.3a");
    interp!("default-numbers");
    let (consume, drana) = ("Consume Spirit", "Drana, Kalastria Bloodchief");
    supported(consume);
    supported(drana);
    supported("Cabal Coffers");
    let board = || {
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        t.lands(P0, "Swamp", 5);
        t.battlefield(P0, "Cabal Coffers");
        t
    };
    let mut t = board();
    let card = t.hand(P0, consume);
    let spell = t.cast(P0, card).target(P1).go();
    assert_eq!(offered_x_max(&t, P0), Some(6));
    assert_eq!(x_of(&t, spell), Some(6));
    assert_eq!(untapped_lands(&t, P0), 0);
    let mut t = board();
    let drana = t.battlefield(P0, drana);
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer(P0, DecisionKind::X, Answer::Number(6));
    t.activate(P0, drana, 0, &[Entity::Object(giant)])
        .expect("X = 6 can be paid for");
    assert!(offered_x_max(&t, P0) >= Some(6));
    assert_eq!(untapped_lands(&t, P0), 0);
    t.resolve_all();
    // "Target creature gets -0/-X until end of turn and Drana gets +X/+0 until end of turn."
    assert!(!t.on_battlefield(giant));
    assert_eq!(t.pt(drana), (10, 4));
}

/// So does what a mana ability that makes no more than it costs lets another make: Selvala, Heart of
/// the Wilds, "{G}, {T}: Add X mana in any combination of colors, where X is the greatest power
/// among creatures you control.", with Shivan Dragon (5/5), a Swamp and Prismatic Lens ("{T}: Add
/// {C}. {1}, {T}: Add one mana of any color."): the Lens makes the {G} from the Swamp's {B}, and
/// Selvala five mana, X = 4 for Blaze ({X}{R}). The values offered stopped at 2, as if there were
/// nothing to make {G} with. (Found by the review of property-tests-3 after its merge.)
#[test]
fn the_greatest_x_counts_a_mana_ability_that_another_makes_the_color_for() {
    cr!("107.3a", "601.2b", "601.2g", "605.3a");
    interp!("default-numbers");
    for lens in ["Prismatic Lens", "Shimmering Grotto"] {
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        for c in [
            "Selvala, Heart of the Wilds",
            "Shivan Dragon",
            "Swamp",
            lens,
        ] {
            supported(c);
            t.battlefield(P0, c);
        }
        let blaze = t.hand(P0, "Blaze");
        let spell = t.cast(P0, blaze).target(P1).go();
        assert_eq!(offered_x_max(&t, P0), Some(4), "{lens}");
        assert_eq!(x_of(&t, spell), Some(4), "{lens}");
        t.resolve();
        assert_eq!(t.life(P1), 16, "{lens}");
    }
}

/// The default X (`default-numbers`) counts the cards that mana abilities put into the graveyard for
/// delve, also where there's mana that can't be spent on the spell (CR 106.6): with four Swamps and
/// Lotus Petal, X = 1 for Empty the Pits ({X}{X}{B}{B}{B}{B}), paid with the Petal's mana and its
/// card. Mishra's Workshop ("Spend this mana only to cast artifact spells.") doesn't change
/// that; the default was 0 with it, as if its mana did without the card. (Found on random boards by
/// the review of property-tests-3 after its merge.)
#[test]
fn the_default_x_counts_cards_fed_to_delve_beside_mana_it_cant_use() {
    cr!("106.6", "107.3a", "601.2b", "601.2g", "601.2h", "702.66a");
    interp!("default-numbers", "default-cost-helpers");
    for workshop in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        t.lands(P0, "Swamp", 4);
        let petal = t.battlefield(P0, "Lotus Petal");
        if workshop {
            t.battlefield(P0, "Mishra's Workshop");
        }
        supported("Empty the Pits");
        let pits = t.hand(P0, "Empty the Pits");
        let spell = t.cast(P0, pits).go();
        assert_eq!(x_of(&t, spell), Some(1), "{workshop}");
        assert_eq!(t.g.obj(t.g.current(petal)).zone, Zone::Exile);
        t.resolve();
        assert_eq!(t.named_on_battlefield("Zombie Token").len(), 1);
    }
}

/// The default X (`default-numbers`) of a spell cast by returning a tapped creature counts one that
/// has to be tapped for mana first (web-slinging, CR 702.188a), though its mana can't be spent on
/// the spell: with a tapped Composite Golem ("Sacrifice this creature: Add {W}{U}{B}{R}{G}.") and
/// Unblinking Observer ("{T}: Add {U}. Spend this mana only to ... cast an instant or sorcery
/// spell."), X = 2 for "Web-slinging {X}{1}{G}{U}", the Observer tapped and returned. The default
/// was 3, for the six mana there are, and the cast was reversed. (Found on random boards by the
/// review of property-tests-3 after its merge.)
#[test]
fn the_default_x_counts_a_creature_tapped_for_mana_to_be_returned() {
    cr!("106.6", "107.3a", "601.2b", "601.2g", "601.2h", "702.188a");
    interp!("default-numbers", "castability-is-optimistic");
    let text = "Web-slinging {X}{1}{G}{U}";
    let spider = card_from_text(
        "Test Spider",
        "{9}{W}",
        "Creature — Spider Hero",
        Some((2, 2)),
        text,
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, turn::Step::PrecombatMain);
    supported("Unblinking Observer");
    let observer = t.battlefield(P0, "Unblinking Observer");
    let golem = t.battlefield(P0, "Composite Golem");
    t.g.obj_mut(golem).tapped = true;
    let spider = t.custom(P0, spider, Zone::Hand(P0));
    let method = CastMethod::Keyword(KeywordKind::WebSlinging);
    assert!(can_cast(&mut t, P0, spider, method.clone()));
    let spell = t.cast(P0, spider).method(method).go();
    assert_eq!(x_of(&t, spell), Some(2));
    assert_eq!(t.zone(observer), Zone::Hand(P0));
    assert_eq!(t.zone(golem), Zone::Graveyard(P0));
}

/// The greatest X offered counts mana for any spell, and a permanent both for its mana and for
/// convoke or improvise (`castability-is-optimistic`); the default is the greatest that's paid for.
#[test]
fn the_default_x_is_the_greatest_that_can_be_paid_for() {
    cr!("106.6", "107.3a", "118.3", "601.2b", "601.2g", "601.2h", "702.51a", "702.126a");
    interp!("default-numbers");
    interp!("castability-is-optimistic");
    ruling!(
        "Chord of Calling",
        "If a creature you control has a mana ability with {T} in the cost, activating that ability while casting a spell with convoke will result in the creature being tapped before you pay the spell's costs. You won't be able to tap it again for convoke."
    );
    ruling!(
        "Whir of Invention",
        "If an artifact you control has a mana ability with {T} in the cost, activating that ability while casting a spell with improvise will result in the artifact being tapped when you pay the spell's costs. You won't be able to tap it again for improvise."
    );
    type Case<'a> = (&'a str, &'a [(&'a str, usize)], i64, i32);
    let cases: [Case; 7] = [
        // {X}{R}; "Spend this mana only to cast a creature spell."
        ("Blaze", &[("Mountain", 2), ("Ancient Ziggurat", 1)], 2, 1),
        // {X}{R}; "{T}: Add {C}{C}. Spend this mana only to cast colorless Eldrazi spells ..."
        ("Fireball", &[("Mountain", 2), ("Eldrazi Temple", 1)], 3, 2),
        // {X}{G}{G}{G}, convoke.
        (
            "Chord of Calling",
            &[("Forest", 3), ("Llanowar Elves", 3)],
            6,
            3,
        ),
        // {X}{U}{U}{U}, improvise.
        (
            "Whir of Invention",
            &[("Island", 3), ("Mox Sapphire", 2)],
            4,
            2,
        ),
        // "Nonartifact spells you cast have improvise."
        (
            "Blaze",
            &[("Mountain", 2), ("Mox Ruby", 1), ("Inspiring Statuary", 1)],
            4,
            3,
        ),
        // Many permanents to tap, and many values.
        (
            "Chord of Calling",
            &[("Forest", 3), ("Llanowar Elves", 3), ("Grizzly Bears", 4)],
            10,
            7,
        ),
        (
            "Blaze",
            &[("Mountain", 18), ("Ancient Ziggurat", 3)],
            20,
            17,
        ),
    ];
    for (name, there, offered, x) in cases {
        supported(name);
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        for (n, count) in there {
            for _ in 0..*count {
                t.battlefield(P0, n);
            }
        }
        let card = t.hand(P0, name);
        let spell = t.cast(P0, card).go();
        let seen = (offered_x_max(&t, P0), x_of(&t, spell));
        assert_eq!(seen, (Some(offered), Some(x)), "{name}");
    }
}

/// Where many permanents could be tapped to convoke or to improvise, or for each other's mana
/// abilities, the default X is found without trying everything: a value with which the spell is
/// paid for, if not always the greatest. (Judging every value took half a minute here, optimized.)
#[test]
fn the_default_x_is_found_fast_where_many_permanents_could_be_tapped() {
    cr!("107.3a", "601.2b", "601.2g", "601.2h", "702.51a", "702.126a");
    interp!("default-numbers");
    let start = std::time::Instant::now();
    for (name, there, least) in [
        // "Tap two untapped Elves you control: Add one mana of any color.", "Tap three untapped
        // Elves you control: Add {G}{G}{G}." and "Sacrifice a creature: Add one mana of any color."
        (
            "Chord of Calling",
            &[
                ("Forest", 4),
                ("Birchlore Rangers", 5),
                ("Heritage Druid", 2),
                ("Llanowar Elves", 4),
                ("Phyrexian Altar", 2),
            ][..],
            17,
        ),
        // "{T}, Tap an untapped creature you control: Add one mana of any color." and "Sacrifice
        // an artifact: Add {C}{C}."
        (
            "Whir of Invention",
            &[
                ("Island", 5),
                ("Mox Sapphire", 2),
                ("Krark-Clan Ironworks", 2),
                ("Springleaf Drum", 3),
                ("Ornithopter", 6),
                ("Bonesplitter", 4),
            ],
            30,
        ),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        for (n, count) in there {
            for _ in 0..*count {
                t.battlefield(P0, n);
            }
        }
        let card = t.hand(P0, name);
        let spell = t.cast(P0, card).go();
        let x = x_of(&t, spell);
        assert!(x.is_some_and(|x| x >= least), "{name}: {x:?}");
    }
    assert!(start.elapsed() < std::time::Duration::from_secs(60));
}
