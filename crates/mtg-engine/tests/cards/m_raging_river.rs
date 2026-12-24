//! Raging River (compiled: `Effect::LeftRightPiles`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Who chose "left" or "right", in order: P1 for each creature divided into the piles,
/// then P0 for each attacking creature.
fn sides_chosen(t: &TestGame) -> Vec<PlayerId> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseOption { prompt, .. } if prompt.ends_with("left or right?") => Some(p),
            _ => None,
        })
        .collect()
}

#[test]
fn an_attacker_can_be_blocked_only_from_its_side() {
    cr!("509.1b", "700.3");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Raging River");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let wall = t.battlefield(P1, "Wall of Stone");
    let giant = t.battlefield(P1, "Hill Giant");
    // P1: the Wall left, the Giant right. P0: the Bears left.
    t.answer(P1, DecisionKind::Option, Answer::Index(0));
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.attack(&[(bear, Entity::Player(P1))], &[(giant, bear)]);
    // The Giant (right) couldn't block it.
    assert_eq!(t.life(P1), 18);
    let _ = wall;
}

#[test]
fn a_creature_on_the_same_side_can_block() {
    cr!("509.1b");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Raging River");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.attack(&[(bear, Entity::Player(P1))], &[(giant, bear)]);
    assert_eq!(sides_chosen(&t), [P1, P0]);
    assert_eq!(t.life(P1), 20);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
}

/// P1 puts the Giant left; P0 attacks with the Bears and the Ogre, both left; then
/// `late` enters for P1 and P1 declares `blocks`.
fn piles_then_blocks(
    t: &mut TestGame,
    late: &str,
    blocks: impl Fn(ObjectId, ObjectId, ObjectId) -> Vec<(ObjectId, ObjectId)>,
) -> (ObjectId, ObjectId, ObjectId) {
    t.battlefield(P0, "Raging River");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let ogre = t.battlefield(P0, "Gray Ogre");
    t.battlefield(P1, "Hill Giant");
    t.answer(P1, DecisionKind::Option, Answer::Index(0));
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bear, Entity::Player(P1)), (ogre, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
    let late = t.battlefield(P1, late);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(blocks(late, bear, ogre)),
    );
    t.advance_to(P0, Step::EndOfCombat);
    (late, bear, ogre)
}

#[test]
fn a_creature_that_entered_later_cant_block() {
    cr!("509.1b", "700.3");
    ruling!(
        "Raging River",
        "If a creature enters (or something becomes a creature) after the ability resolves, that creature will not be able to block"
    );
    let mut t = TestGame::new(2);
    let (late, bear, _) =
        piles_then_blocks(&mut t, "Grizzly Bears", |late, bear, _| vec![(late, bear)]);
    // Only the Giant was put into a pile, before the Bears entered.
    assert_eq!(sides_chosen(&t), [P1, P0, P0]);
    // The block was illegal: both attackers were unblocked.
    assert!(t.on_battlefield(late) && t.on_battlefield(bear));
    assert_eq!(t.life(P1), 16);
}

#[test]
fn a_creature_with_flying_can_block_either_side() {
    cr!("509.1b", "702.9b");
    let mut t = TestGame::new(2);
    let (_, _, ogre) =
        piles_then_blocks(&mut t, "Wind Drake", |drake, _, ogre| vec![(drake, ogre)]);
    assert_eq!(t.life(P1), 18);
    assert!(!t.on_battlefield(ogre));
}
