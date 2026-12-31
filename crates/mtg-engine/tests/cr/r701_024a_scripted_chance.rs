//! What is left to chance in a scripted game ([`Agent::chance`]): the agent of the player it
//! happens to may say how it turns out, and only what could have happened is taken from it.

use crate::r107_planechase::{add_planar_deck, planechase_game};
use mtg_engine::decision::{Agent, Answer, Chance, Decision};
use mtg_engine::object::Zone;
use mtg_engine::planechase::{self, PlanarFace};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;
use std::sync::{Arc, Mutex};

/// Answers what is left to chance with `says`, and nothing else.
struct Loaded {
    says: Box<dyn FnMut(&Game, &Chance) -> Option<Answer> + Send>,
}

fn loaded(says: impl FnMut(&Game, &Chance) -> Option<Answer> + Send + 'static) -> Box<Loaded> {
    Box::new(Loaded {
        says: Box::new(says),
    })
}

impl Agent for Loaded {
    fn decide(&mut self, _: &Game, _: PlayerId, _: &Decision) -> Answer {
        Answer::Default
    }

    fn scripts_chance(&self) -> bool {
        true
    }

    fn chance(&mut self, g: &Game, _: PlayerId, c: &Chance) -> Option<Answer> {
        (self.says)(g, c)
    }
}

fn entities(v: impl Iterator<Item = ObjectId>) -> Option<Answer> {
    Some(Answer::Entities(v.map(Entity::Object).collect()))
}

/// Cards in the order of their names, face-down ones too.
fn by_name(g: &Game, v: &[ObjectId]) -> Vec<ObjectId> {
    let mut v = v.to_vec();
    v.sort_by_key(|o| g.obj(*o).card.as_ref().map(|c| c.name.clone()));
    v
}

/// The library is in the order said, the top card first; an order that leaves a card out isn't
/// one of that library (CR 701.24a).
#[test]
fn a_stacked_shuffle() {
    cr!("701.24a");
    let shuffled = |says: fn(&Game, &Chance) -> Option<Answer>| {
        let mut t = TestGame::new(2);
        let soldier = t.battlefield(P0, "Soldier of Fortune");
        t.battlefield(P0, "Mountain");
        let mut sorted = t.g.player(P1).library.clone();
        sorted.sort_unstable();
        t.activate(P0, soldier, 0, &[Entity::Player(P1)]).unwrap();
        t.g.set_agent(P1, loaded(says));
        t.resolve();
        let top_first: Vec<ObjectId> = t.g.player(P1).library.iter().rev().copied().collect();
        (sorted, top_first)
    };
    let (sorted, library) = shuffled(|_, c| match c {
        Chance::Shuffle { cards } => {
            let mut v = cards.clone();
            v.sort_unstable();
            entities(v.into_iter())
        }
        _ => None,
    });
    assert_eq!(library, sorted);
    let (sorted, mut library) = shuffled(|_, c| match c {
        Chance::Shuffle { cards } => entities(cards.iter().skip(1).copied()),
        _ => None,
    });
    library.sort_unstable();
    assert_eq!(library, sorted, "no card is lost");
}

/// So is a face-down pile (CR 701.24a). Mangara's Tome: "search your library for five cards,
/// exile them in a face-down pile, and shuffle that pile. Then shuffle your library.", "The
/// next time you would draw a card this turn, instead put the top card of the exiled pile into
/// its owner's hand."
#[test]
fn a_stacked_pile() {
    cr!("701.24a");
    for reverse in [false, true] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 2);
        let names = ["Shock", "Forest", "Plains", "Swamp", "Mountain"];
        let found = names.map(|n| Entity::Object(t.library_top(P0, n)));
        t.g.set_agent(
            P0,
            loaded(move |g, c| match c {
                Chance::Shuffle { cards } if g.obj(cards[0]).zone == Zone::Exile => {
                    let mut v = by_name(g, cards);
                    if reverse {
                        v.reverse();
                    }
                    entities(v.into_iter())
                }
                _ => None,
            }),
        );
        let tome = t.enter(P0, "Mangara's Tome");
        t.resolve();
        assert_eq!(
            found
                .iter()
                .filter(|e| t.zone(e.object().unwrap()) == Zone::Exile)
                .count(),
            5
        );
        t.activate(P0, tome, 0, &[]).unwrap();
        t.resolve();
        t.g.draw_cards(P0, 1);
        assert!(t.in_hand(P0, if reverse { "Swamp" } else { "Forest" }));
        assert_eq!(t.hand_size(P0), 1);
    }
}

/// Nobody else is asked, and what isn't said is as random as ever: the same numbers are drawn
/// whether anyone could say or not (CR 701.24a).
#[test]
fn a_shuffle_nobody_has_stacked() {
    cr!("701.24a");
    struct Bystander;
    impl Agent for Bystander {
        fn decide(&mut self, _: &Game, _: PlayerId, _: &Decision) -> Answer {
            Answer::Default
        }
        fn chance(&mut self, _: &Game, _: PlayerId, c: &Chance) -> Option<Answer> {
            panic!("asked about {c:?}")
        }
    }
    let shuffled = |agent: Box<dyn Agent>| {
        let mut t = TestGame::new(2);
        let before = t.g.player(P1).library.clone();
        t.g.set_agent(P1, agent);
        t.g.shuffle_library(P1);
        assert_ne!(t.g.player(P1).library, before);
        (
            t.g.player(P1).library.clone(),
            t.g.random_range(0, 1_000_000),
        )
    };
    let usual = shuffled(Box::new(Bystander));
    assert_eq!(shuffled(loaded(|_, _| None)), usual);
    assert_eq!(shuffled(loaded(|_, _| Some(Answer::Bool(true)))), usual);
}

/// The die shows the number said, if it has that many sides (CR 706.2).
#[test]
fn a_loaded_die() {
    cr!("706.2");
    let drawn = |says: fn(&Game, &Chance) -> Option<Answer>| {
        let mut t = TestGame::new(2);
        (0..4).for_each(|_| {
            t.battlefield(P0, "Island");
        });
        let spell = t.hand(P0, "Contact Other Plane");
        t.cast(P0, spell).go();
        t.g.set_agent(P0, loaded(says));
        t.resolve();
        t.hand_size(P0)
    };
    // "20 | Scry 3, then draw three cards", "1-9 | Draw two cards."
    assert_eq!(
        drawn(|_, c| matches!(c, Chance::Die { sides: 20 }).then_some(Answer::Number(20))),
        3
    );
    assert_eq!(
        drawn(|_, c| matches!(c, Chance::Die { sides: 20 }).then_some(Answer::Number(1))),
        2
    );
    let n = drawn(|_, _| Some(Answer::Number(21)));
    assert!(n == 2 || n == 3, "rolled as if nothing had been said: {n}");
}

/// The planar die shows the face with the number said (CR 901.9a-c).
#[test]
fn a_loaded_planar_die() {
    cr!("901.9a", "901.9b", "901.9c");
    let rolled = |n: i64| {
        let mut t = planechase_game(2, false);
        add_planar_deck(&mut t, P0, &["Goldmeadow", "Krosa"]);
        planechase::set_starting_plane(&mut t.g);
        t.g.set_agent(
            P0,
            loaded(move |_, c| matches!(c, Chance::PlanarDie).then_some(Answer::Number(n))),
        );
        let face = planechase::roll_planar_die(&mut t.g, P0);
        t.settle();
        (face, t.stack_len())
    };
    assert_eq!(rolled(1), (PlanarFace::Planeswalker, 1));
    // "Whenever chaos ensues, create three 0/1 white Goat creature tokens."
    assert_eq!(rolled(2), (PlanarFace::Chaos, 1));
    assert_eq!(rolled(6), (PlanarFace::Blank, 0));
}

/// A mode chosen at random is the one whose number is said (CR 700.2b).
#[test]
fn a_mode_chosen_at_random() {
    cr!("700.2b");
    ruling!("Outlaws' Merriment", "you choose a mode at random");
    // "3/1 Human Warrior", "2/1 Human Cleric", "1/2 Human Rogue".
    for (n, pt) in [(1, (3, 1)), (2, (2, 1)), (3, (1, 2))] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Outlaws' Merriment");
        t.advance_to(P1, Step::Upkeep);
        t.g.set_agent(
            P0,
            loaded(move |_, c| match c {
                Chance::Number { from } if *from == [1, 2, 3] => Some(Answer::Number(n)),
                _ => None,
            }),
        );
        t.advance_to(P0, Step::Upkeep);
        t.resolve();
        let token =
            t.g.battlefield
                .iter()
                .copied()
                .find(|o| t.g.obj(*o).is_token());
        assert_eq!(t.pt(token.unwrap()), pt);
    }
}

/// A target chosen at random is any that would be legal (CR 115.1c), here the one said.
#[test]
fn a_target_chosen_at_random() {
    cr!("115.1c");
    ruling!(
        "Goblin Test Pilot",
        "all possible legal targets (including creatures and players) must have an equal chance"
    );
    for (say, life) in [(true, 18), (false, 20)] {
        let mut t = TestGame::new(2);
        let pilot = t.battlefield(P0, "Goblin Test Pilot");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let all = [
            Entity::Object(pilot),
            Entity::Object(bears),
            Entity::Player(P0),
            Entity::Player(P1),
        ];
        let said = if say { Entity::Player(P1) } else { all[1] };
        t.g.set_agent(
            P0,
            loaded(move |_, c| match c {
                Chance::Pick { from, n: 1 }
                    if from.len() == 4 && all.iter().all(|e| from.contains(e)) =>
                {
                    Some(Answer::Entities(vec![said]))
                }
                _ => None,
            }),
        );
        t.activate(P0, pilot, 0, &[]).unwrap();
        t.resolve();
        assert_eq!((t.life(P1), t.on_battlefield(bears)), (life, say));
    }
}

/// A pile chosen at random is the one whose number is said, by the player whose pile it is; an
/// empty one is as good as any (CR 700.3d).
#[test]
fn a_pile_chosen_at_random() {
    cr!("700.3d");
    ruling!(
        "Whims of the Fates",
        "To choose a pile at random, each pile must have an equal chance of being chosen"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 6);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    // (By default all of a player's permanents are in the third pile.)
    for (p, n) in [(P0, 1), (P1, 3)] {
        t.g.set_agent(
            p,
            loaded(move |_, c| match c {
                Chance::Number { from } if *from == [1, 2, 3] => Some(Answer::Number(n)),
                _ => None,
            }),
        );
    }
    let whims = t.hand(P0, "Whims of the Fates");
    t.cast(P0, whims).go();
    t.resolve();
    assert!(t.on_battlefield(bears) && !t.on_battlefield(giant));
}

/// A coin comes up as said (CR 705.1); the player calls it by default, so what they win is
/// the same as what it shows or the opposite, never both.
#[test]
fn a_loaded_coin() {
    cr!("705.1");
    let kept = |says: fn(&Game, &Chance) -> Option<Answer>| {
        let mut t = TestGame::new(2);
        (0..3).for_each(|_| {
            t.battlefield(P0, "Mountain");
        });
        let spell = t.hand(P0, "Molten Birth");
        t.cast(P0, spell).go();
        t.g.set_agent(P0, loaded(says));
        t.resolve();
        t.hand_size(P0) == 1
    };
    let heads = kept(|_, c| matches!(c, Chance::Coin).then_some(Answer::Bool(true)));
    let tails = kept(|_, c| matches!(c, Chance::Coin).then_some(Answer::Bool(false)));
    assert_ne!(heads, tails);
}

/// Cards discarded at random are those said, as many as the effect takes (CR 701.9b).
#[test]
fn a_random_discard() {
    cr!("701.9b");
    let mut t = TestGame::new(2);
    (0..2).for_each(|_| {
        t.battlefield(P0, "Swamp");
    });
    let spell = t.hand(P0, "Hymn to Tourach");
    let hand = ["Shock", "Forest", "Island", "Plains"].map(|n| t.hand(P1, n));
    t.cast(P0, spell).target(P1).go();
    t.g.set_agent(
        P1,
        loaded(|g, c| match c {
            Chance::Pick { from, n: 2 } => {
                let named = |e: &&Entity| {
                    let o = e.object();
                    o.is_some_and(|o| ["Forest", "Plains"].contains(&&*g.obj(o).chars.name))
                };
                Some(Answer::Entities(
                    from.iter().filter(named).copied().collect(),
                ))
            }
            _ => None,
        }),
    );
    t.resolve();
    assert_eq!(t.g.player(P1).hand, vec![hand[0], hand[2]]);
}

/// What can't have been chosen at random isn't: one card where there must be two, the same one
/// twice, or one that isn't there (CR 701.9b).
#[test]
fn a_random_discard_that_cant_be() {
    cr!("701.9b");
    let wrong: [fn(&[Entity]) -> Vec<Entity>; 3] = [
        |from| from[..1].to_vec(),
        |from| vec![from[0]; 2],
        |from| vec![from[0], Entity::Player(P0)],
    ];
    for says in wrong {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", 2);
        let spell = t.hand(P0, "Hymn to Tourach");
        for n in ["Shock", "Forest", "Island", "Plains"] {
            t.hand(P1, n);
        }
        t.cast(P0, spell).target(P1).go();
        t.g.set_agent(
            P1,
            loaded(move |_, c| match c {
                Chance::Pick { from, .. } => Some(Answer::Entities(says(from))),
                _ => None,
            }),
        );
        t.resolve();
        assert_eq!((t.hand_size(P1), t.graveyard_size(P1)), (2, 2));
    }
}

/// "On the bottom of your library in a random order": the order said, the bottom card first.
/// (The card before them is the one the die's result says, CR 706.2.)
#[test]
fn a_random_order_on_the_bottom() {
    cr!("706.2");
    let mut t = TestGame::new(2);
    let bag = t.battlefield(P0, "Bag of Tricks");
    (0..5).for_each(|_| {
        t.battlefield(P0, "Forest");
    });
    // From the bottom up: the d8 shows a 2, so the Bears end the reveal.
    for n in ["Grizzly Bears", "Swamp", "Plains", "Island"] {
        t.library_top(P0, n);
    }
    t.activate(P0, bag, 0, &[]).unwrap();
    t.g.set_agent(
        P0,
        loaded(|g, c| match c {
            Chance::Die { sides: 8 } => Some(Answer::Number(2)),
            Chance::Bottom { cards } => entities(by_name(g, cards).into_iter()),
            _ => None,
        }),
    );
    t.resolve();
    let library = &t.g.player(P0).library;
    let names: Vec<&str> = library
        .iter()
        .take(3)
        .map(|o| &*t.g.obj(*o).chars.name)
        .collect();
    assert_eq!(names, ["Island", "Plains", "Swamp"]);
    let bears =
        t.g.battlefield
            .iter()
            .any(|o| &*t.g.obj(*o).chars.name == "Grizzly Bears");
    assert!(bears);
}

/// Where a scripted game says which sources a player taps, no others pay for the spell, and
/// one that can't be paid for with them isn't cast (CR 601.2g, 118.3a).
#[test]
fn mana_from_the_sources_said() {
    cr!("601.2g", "118.3a");
    let mut t = TestGame::new(2);
    let [first, second] = ["Mountain", "Mountain"].map(|n| t.battlefield(P0, n));
    let shock = t.hand(P0, "Shock");
    let from = Arc::new(Mutex::new([(P0, vec![second])].into_iter().collect()));
    t.g.special.mana_from = Some(from.clone());
    t.cast(P0, shock).target(P1).go();
    assert!(t.g.obj(second).tapped && !t.g.obj(first).tapped);
    let another = t.hand(P0, "Shock");
    assert!(
        t.cast(P0, another).target(P1).try_go().is_err(),
        "the other Mountain isn't one of them"
    );
    from.lock().unwrap().insert(P0, vec![first]);
    assert_eq!(t.g.obj(another).zone, Zone::Hand(P0));
    t.cast(P0, another).target(P1).go();
    assert!(t.g.obj(first).tapped);
}

/// A source pays no more often than it's among them: an ability that doesn't tap it could make
/// mana again (CR 605.3a), but wasn't activated again.
#[test]
fn mana_from_a_source_as_often_as_said() {
    cr!("605.3a");
    let mut t = TestGame::new(2);
    // "Sacrifice a creature: Add {C}{C}."
    let altar = t.battlefield(P0, "Ashnod's Altar");
    let bears = ["Grizzly Bears", "Grizzly Bears"].map(|n| t.battlefield(P0, n));
    // "{4}"
    let archive = t.hand(P0, "Hedron Archive");
    let from = Arc::new(Mutex::new([(P0, vec![altar])].into_iter().collect()));
    t.g.special.mana_from = Some(from.clone());
    let left = |t: &TestGame| bears.iter().filter(|b| t.on_battlefield(**b)).count();
    assert!(t.cast(P0, archive).try_go().is_err());
    assert_eq!(left(&t), 2);
    from.lock().unwrap().insert(P0, vec![altar; 2]);
    t.cast(P0, archive).go();
    assert_eq!(left(&t), 0);
}
