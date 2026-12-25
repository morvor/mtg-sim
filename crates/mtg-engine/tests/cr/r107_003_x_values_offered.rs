//! CR 107.3, 601.2b, 601.2f: the values of X a spell may be cast with. A cost reduction can
//! let X exceed the mana available, also when there is none at all; and when the text
//! defines X (CR 107.3c, "X is the number of ... in an opponent's graveyard as you cast this
//! spell"), a value it doesn't allow is never announced, even if it's the only one the
//! player could pay for (the cost can't be paid and the casting is reversed, CR 601.2h,
//! 734.1). The greatest X a spell could be cast with, offered and the default
//! (`default-numbers`), is judged with the spell having that X: its mana value includes it
//! (CR 202.3e) for the cost changes and prohibitions that look at it. Kills casting.rs
//! mutation survivors of the fresh sample (docs/MUTATION.md, "casting.rs (fresh sample)").

use crate::r601_audit_common::*;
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
