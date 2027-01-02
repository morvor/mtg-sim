//! Release-note item rulings-notes-2 (Marvel Super Heroes) — "whenever you cast ..." and
//! "when you cast this spell": such an ability resolves before the spell, whatever becomes
//! of the spell; Photon Blast Barrage's copies; Ancestral Communion and the commander.

use crate::r_notes_2_common::abilities_of;
use crate::r_oct26_1_common::{e, plus1};
use crate::r_oct26_2_common::can_respond;
use crate::r_s01_common::{attack_with, supported, tokens, with_subtype};
use crate::r_s02_common::destroy;
use crate::r_s04_common::{graveyard_names, top_of_stack};
use crate::r_s05_common::move_to;
use crate::r_s06_common::has_kw;
use crate::r_s13_common::commander_game;
use crate::r_s21_common::legal_blocks;
use crate::r_s24_common::tapped;
use crate::r_s25_common::{
    cast_new, change_copy_targets, keep_copy_targets, lands_for_cost, spell_copies, targets_of,
    x_of,
};
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const P1_FACE: Entity = Entity::Player(P1);

/// What becomes of the spell before the triggered ability resolves: nothing, or it is
/// countered (Cancel), or returned to its owner's hand (Unsubstantiate).
const FATES: [Option<&str>; 3] = [None, Some("Cancel"), Some("Unsubstantiate")];

/// P0's permanent with the ability, P0's Grizzly Bears and P1's Hill Giant.
struct Board {
    source: ObjectId,
    mine: ObjectId,
    theirs: ObjectId,
}

/// P0 controls `card` and casts `spell` (for X = `x`) with `targets`; `answers` queues the
/// choices for the triggered ability. `done` holds once that ability has resolved, not
/// before, whether the spell is still waiting on the stack, was countered, or went back to
/// its owner's hand. Returns the games, for more checks.
fn resolves_first(
    card: &str,
    (spell, x): (&str, i64),
    targets: fn(&Board) -> Vec<Entity>,
    answers: fn(&mut TestGame, &Board),
    done: fn(&TestGame, &Board) -> bool,
) -> Vec<(TestGame, Board)> {
    supported(card);
    let mut games = vec![];
    for fate in FATES {
        let mut t = TestGame::new(2);
        let source = t.battlefield(P0, card);
        if card.contains("Photon, Living Light") {
            assert!(mtg_engine::dfc::transform(&mut t.g, source));
            t.g.recompute();
        }
        let b = Board {
            source,
            mine: t.battlefield(P0, "Grizzly Bears"),
            theirs: t.battlefield(P1, "Hill Giant"),
        };
        lands_for_cost(&mut t, P0, spell);
        t.lands(P0, "Mountain", x as usize);
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        let s = t.hand(P0, spell);
        let s = t.cast_with(P0, s, &targets(&b)).unwrap();
        t.clear_answers();
        answers(&mut t, &b);
        t.settle();
        let triggers = abilities_of(&t, source).len();
        assert!(triggers > 0, "{card}: no trigger for {spell}");
        assert_eq!(t.stack_len(), 1 + triggers, "{card}");
        if let Some(fate) = fate {
            cast_new(&mut t, P1, fate, &[e(s)]);
            t.resolve();
            assert_ne!(t.zone(s), Zone::Stack, "{card}");
        }
        assert!(!done(&t, &b), "{card}: too early");
        while !t.g.stack.is_empty() && top_of_stack(&t) != s {
            t.resolve();
        }
        assert!(done(&t, &b), "{card}, {fate:?}: {}", t.dump_log());
        assert_eq!(t.stack_len(), usize::from(fate.is_none()), "{card}");
        games.push((t, b));
    }
    games
}

#[test]
fn the_ability_resolves_before_the_spell_that_targets_your_creature() {
    cr!("601.2i", "603.3", "608.1", "608.2h");
    let bears: fn(&Board) -> Vec<Entity> = |b| vec![e(b.mine)];
    release_note!("Mockingbird, Ace Agent", "9229303a");
    resolves_first(
        "Mockingbird, Ace Agent",
        ("Giant Growth", 0),
        bears,
        |_, _| {},
        |t, b| plus1(t, b.source) == 1 && t.pt(b.mine) == (2, 2),
    );
    release_note!("Ms. Marvel, Kamala Khan", "0fa4a977");
    // She draws a card, and her base power is the number of cards in hand (among them the
    // spell, when it went back there).
    resolves_first(
        "Ms. Marvel, Kamala Khan",
        ("Giant Growth", 0),
        bears,
        |_, _| {},
        |t, b| {
            t.library_size(P0) == 29
                && t.pt(b.source) == (t.hand_size(P0) as i32, 4)
                && t.pt(b.mine) == (2, 2)
        },
    );
    release_note!("Speedball, New Warrior", "a631932f");
    resolves_first(
        "Speedball, New Warrior",
        ("Giant Growth", 0),
        |b| vec![e(b.source)],
        |_, _| {},
        |t, b| t.pt(b.source) == (4, 4),
    );
    release_note!("Storm, Windrider", "bcc74e29");
    // "a spell that targets one or more creatures, those creatures": both targets, whoever
    // controls them; with the spell gone, those it had (last known information).
    for (t, b) in resolves_first(
        "Storm, Windrider",
        ("Schismotivate", 0),
        |b| vec![e(b.mine), e(b.theirs)],
        |_, _| {},
        |t, b| {
            has_kw(t, b.mine, KeywordKind::Flying)
                && has_kw(t, b.theirs, KeywordKind::Flying)
                && t.pt(b.mine) == (2, 2)
        },
    ) {
        let mut t = t;
        t.advance_to(P1, Step::Upkeep);
        assert!(
            !has_kw(&t, b.mine, KeywordKind::Flying),
            "until end of turn"
        );
    }
}

#[test]
fn the_ability_resolves_before_the_noncreature_spell() {
    cr!("601.2i", "603.3", "608.1", "608.2h", "202.3e");
    release_note!("Monica Rambeau // Photon, Living Light", "527f0cb5");
    resolves_first(
        "Monica Rambeau // Photon, Living Light",
        ("Lightning Bolt", 0),
        |_| vec![P1_FACE],
        |_, _| {},
        // Prowess is the other ability that triggers.
        |t, b| plus1(t, b.mine) == 1 && t.pt(b.source) == (5, 5) && t.life(P1) == 20,
    );
    release_note!("Namor the Sub-Mariner", "56233784");
    // Concentrate costs {2}{U}{U}: two Merfolk, whether or not it's still a spell.
    resolves_first(
        "Namor the Sub-Mariner",
        ("Concentrate", 0),
        |_| vec![],
        |_, _| {},
        |t, b| {
            with_subtype(t, P0, "Merfolk").len() == 3
                && tokens(t, P0).len() == 2
                && t.pt(b.source) == (3, 4)
                && t.library_size(P0) == 30
        },
    );
    release_note!("Quake, Agent of S.H.I.E.L.D.", "a753cf4b");
    resolves_first(
        "Quake, Agent of S.H.I.E.L.D.",
        ("Lightning Bolt", 0),
        |_| vec![P1_FACE],
        |t, b| {
            t.answer_targets(P0, &[e(b.theirs)]);
        },
        |t, b| tapped(t, b.theirs) && t.life(P1) == 20,
    );
    release_note!("Thor, God of Thunder", "606cee94");
    // The spell's mana value, X included, even once it has left the stack.
    for (spell, x, damage) in [("Concentrate", 0, 4), ("Blaze", 3, 4), ("Blaze", 6, 7)] {
        let games = resolves_first(
            "Thor, God of Thunder",
            (spell, x),
            if x == 0 {
                |_| vec![]
            } else {
                |b| vec![e(b.theirs)]
            },
            |t, _| {
                t.answer_targets(P0, &[P1_FACE]);
            },
            |t, b| t.life(P1) < 20 && t.obj_now(b.theirs).damage == 0,
        );
        for (t, _) in games {
            assert_eq!(t.life(P1), 20 - damage, "{spell}, {x}");
        }
    }
    release_note!("Wiccan, Rising Magician", "c785216f");
    for (mut t, b) in resolves_first(
        "Wiccan, Rising Magician",
        ("Lightning Bolt", 0),
        |_| vec![P1_FACE],
        |t, b| {
            t.answer_targets(P0, &[e(b.theirs)]);
        },
        |t, b| t.zone(b.theirs) == Zone::Exile && t.life(P1) == 20,
    ) {
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.zone(b.theirs), Zone::Battlefield);
        assert_eq!(t.obj_now(b.theirs).controller, P1);
    }
}

#[test]
fn speed_pays_and_picks_a_target_before_the_spell_resolves() {
    cr!("601.2i", "603.12", "608.1", "509.1b");
    release_note!("Speed, Young Avenger", "cc12b2ff");
    supported("Speed, Young Avenger");
    for fate in FATES {
        let mut t = TestGame::new(2);
        let speed = t.battlefield(P0, "Speed, Young Avenger");
        let slow = t.battlefield(P1, "Hill Giant");
        let fast = t.battlefield(P1, "Raging Goblin");
        attack_with(&mut t, &[(speed, P1_FACE)]);
        t.lands(P0, "Wastes", 1);
        let s = cast_new(&mut t, P0, "Lightning Bolt", &[P1_FACE]);
        t.settle();
        assert_eq!(abilities_of(&t, speed).len(), 1);
        if let Some(fate) = fate {
            cast_new(&mut t, P1, fate, &[e(s)]);
            t.resolve();
            assert_ne!(t.zone(s), Zone::Stack);
        }
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[e(speed)]);
        t.resolve();
        // {1} was paid; the second ability is on the stack, and does nothing yet.
        assert_eq!(targets_of(&t, top_of_stack(&t)), [e(speed)]);
        assert!(legal_blocks(&mut t, P1, &[(slow, speed)]));
        t.resolve();
        assert!(!legal_blocks(&mut t, P1, &[(slow, speed)]), "{fate:?}");
        assert!(legal_blocks(&mut t, P1, &[(fast, speed)]));
        assert_eq!(t.life(P1), 20);
        assert_eq!(t.stack_len(), usize::from(fate.is_none()));
    }
}

// ---------------------------------------------------------------------------------------
// Photon Blast Barrage: "When you cast this spell, copy it X times."
// ---------------------------------------------------------------------------------------

/// P0 casts Photon Blast Barrage with X = `x` on `target`; its first ability is on the
/// stack above it.
fn barrage(t: &mut TestGame, x: i64, target: ObjectId) -> ObjectId {
    supported("Photon Blast Barrage");
    lands_for_cost(t, P0, "Photon Blast Barrage");
    t.lands(P0, "Mountain", x as usize);
    let s = t.hand(P0, "Photon Blast Barrage");
    let s = t.cast(P0, s).x(x).target(target).go();
    t.settle();
    assert_eq!(abilities_of(t, s).len(), 1);
    s
}

#[test]
fn photon_blast_barrages_copies_arent_cast_and_come_before_it() {
    cr!("707.10", "601.2i", "608.1", "603.2");
    release_note!("Photon Blast Barrage", "d0beb456");
    release_note!("Photon Blast Barrage", "47ca9e84");
    for fate in FATES {
        let mut t = TestGame::new(2);
        // "Whenever you cast an instant or sorcery spell, create a 1/1": once.
        let pyromancer = t.battlefield(P0, "Young Pyromancer");
        let wall = t.battlefield(P1, "Wall of Stone");
        let s = barrage(&mut t, 3, wall);
        assert_eq!(t.stack_len(), 3);
        if let Some(fate) = fate {
            cast_new(&mut t, P1, fate, &[e(s)]);
            t.resolve();
            assert_ne!(t.zone(s), Zone::Stack);
        }
        for _ in 0..3 {
            keep_copy_targets(&mut t, P0);
        }
        // (Photon Blast Barrage's ability is above Young Pyromancer's.)
        t.resolve();
        let copies = spell_copies(&t);
        assert_eq!(copies.len(), 3, "{fate:?}: {}", t.dump_log());
        assert_eq!(t.stack_len(), 4 + usize::from(fate.is_none()));
        for c in &copies {
            assert_eq!(targets_of(&t, *c), [e(wall)]);
            assert_eq!(x_of(&t, *c), Some(3));
        }
        // No ability triggered for the copies: neither theirs nor Young Pyromancer's.
        assert_eq!(abilities_of(&t, pyromancer).len(), 1);
        assert!(can_respond(&mut t, P1), "before each copy resolves");
        for n in 1..=3 {
            assert_eq!(top_of_stack(&t), copies[3 - n]);
            t.resolve();
            assert_eq!(t.obj_now(wall).damage, n as u32);
        }
        assert_eq!(t.stack_len(), 1 + usize::from(fate.is_none()));
        t.resolve_all();
        assert_eq!(t.obj_now(wall).damage, 3 + u32::from(fate.is_none()));
        assert_eq!(tokens(&t, P0).len(), 1);
    }
}

#[test]
fn each_copy_of_photon_blast_barrage_can_get_another_target() {
    cr!("707.10c", "115.7d", "608.2b");
    release_note!("Photon Blast Barrage", "3078123f");
    // Three copies: one for the Elves, one for the Goblin, and one keeps the Giant.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let elves = t.battlefield(P1, "Llanowar Elves");
    let goblin = t.battlefield(P1, "Raging Goblin");
    barrage(&mut t, 3, giant);
    change_copy_targets(&mut t, P0, &[Some(e(elves))]);
    change_copy_targets(&mut t, P0, &[Some(e(goblin))]);
    keep_copy_targets(&mut t, P0);
    t.resolve();
    let mut got: Vec<Vec<Entity>> = spell_copies(&t)
        .iter()
        .map(|c| targets_of(&t, *c))
        .collect();
    got.sort_by_key(|v| format!("{v:?}"));
    let mut want = vec![vec![e(giant)], vec![e(elves)], vec![e(goblin)]];
    want.sort_by_key(|v| format!("{v:?}"));
    assert_eq!(got, want);
    t.resolve_all();
    assert!(!t.on_battlefield(elves) && !t.on_battlefield(goblin));
    assert_eq!(t.obj_now(giant).damage, 2);

    // The only creature is gone when the copies are made: they keep the illegal target,
    // and nothing happens. With another creature by then, that one can be chosen.
    for other in [false, true] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        barrage(&mut t, 2, giant);
        move_to(&mut t, giant, Zone::Hand(P1));
        let wurm = other.then(|| t.battlefield(P1, "Craw Wurm"));
        for _ in 0..2 {
            change_copy_targets(&mut t, P0, &[wurm.map(e)]);
        }
        t.resolve();
        let copies = spell_copies(&t);
        assert_eq!(copies.len(), 2);
        for c in copies {
            assert_eq!(targets_of(&t, c), [e(wurm.unwrap_or(giant))]);
        }
        t.resolve_all();
        if let Some(w) = wurm {
            assert_eq!(t.obj_now(w).damage, 2);
        }
        assert_eq!(graveyard_names(&t, P0), ["Photon Blast Barrage"]);
    }
}

// ---------------------------------------------------------------------------------------
// Ancestral Communion: "When you cast this spell while you control your commander, ..."
// ---------------------------------------------------------------------------------------

/// A Commander game with P0's commander, Isamaru, on the battlefield, and two creature
/// cards in P0's graveyard.
fn communion_game() -> (TestGame, ObjectId, [ObjectId; 2]) {
    supported("Ancestral Communion");
    let mut t = commander_game();
    let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
    t.g.objects[dog.0 as usize].is_commander = true;
    t.g.players[P0.idx()]
        .commander_names
        .push("Isamaru, Hound of Konda".into());
    let a = t.graveyard(P0, "Hill Giant");
    let b = t.graveyard(P0, "Craw Wurm");
    (t, dog, [a, b])
}

#[test]
fn ancestral_communion_looks_for_your_commander_once_it_has_been_cast() {
    cr!("601.2h", "601.2i", "603.2", "903.3");
    release_note!("Ancestral Communion", "e9d3e4f6");
    // Cast with Forests: the ability triggers, and copies the spell even though the
    // commander is gone by the time it resolves.
    let (mut t, dog, [a, b]) = communion_game();
    let s = cast_new(&mut t, P0, "Ancestral Communion", &[e(a)]);
    t.settle();
    assert_eq!(abilities_of(&t, s).len(), 1);
    destroy(&mut t, dog);
    assert!(!t.on_battlefield(dog));
    change_copy_targets(&mut t, P0, &[Some(e(b))]);
    t.resolve();
    assert_eq!(spell_copies(&t).len(), 1);
    t.resolve_all();
    assert!(t.in_hand(P0, "Hill Giant") && t.in_hand(P0, "Craw Wurm"));

    // The generic mana comes from sacrificing the commander to Ashnod's Altar: P0 controlled
    // it as the casting began, but not once it was finished.
    let (mut t, dog, [a, _]) = communion_game();
    t.battlefield(P0, "Ashnod's Altar");
    t.lands(P0, "Forest", 1);
    let s = t.hand(P0, "Ancestral Communion");
    let s = t.cast(P0, s).target(a).go();
    assert!(!t.on_battlefield(dog), "{}", t.dump_log());
    t.settle();
    assert_eq!(abilities_of(&t, s).len(), 0);
    t.resolve_all();
    assert!(t.in_hand(P0, "Hill Giant") && !t.in_hand(P0, "Craw Wurm"));

    // Another creature sacrificed instead: P0 still controls the commander.
    let (mut t, dog, [a, _]) = communion_game();
    t.battlefield(P0, "Ashnod's Altar");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[e(bears)]);
    t.lands(P0, "Forest", 1);
    let s = t.hand(P0, "Ancestral Communion");
    let s = t.cast(P0, s).target(a).go();
    assert!(t.on_battlefield(dog) && !t.on_battlefield(bears));
    t.settle();
    assert_eq!(abilities_of(&t, s).len(), 1);
    // The commander is P0's, but an opponent controls it.
    let (mut t, dog, [a, _]) = communion_game();
    crate::r_s06_common::give_control(&mut t, dog, P1);
    let s = cast_new(&mut t, P0, "Ancestral Communion", &[e(a)]);
    t.settle();
    assert_eq!(abilities_of(&t, s).len(), 0);
}
