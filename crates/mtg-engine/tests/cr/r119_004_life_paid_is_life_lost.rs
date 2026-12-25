//! A player who pays life loses that much life (CR 119.4), so effects that replace losing life
//! apply to it, and the cost has been paid whatever they make of it (CR 118.11).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(names: &[&str]) {
    for name in names {
        let c = card(name);
        let u = c.unsupported_text();
        assert!(u.is_empty(), "{name}: {u:?}");
    }
}

/// P0's Enduring Angel transforms as P0 pays their last 2 life for Greed, and the card is
/// drawn.
#[test]
fn paying_the_last_life_transforms_enduring_angel() {
    cr!("119.4", "118.11", "614.6");
    ruling!(
        "Enduring Angel // Angelic Enforcer",
        "Enduring Angel's last ability is a replacement effect"
    );
    supported(&["Enduring Angel // Angelic Enforcer", "Greed"]);
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, "Enduring Angel // Angelic Enforcer");
    let greed = t.battlefield(P0, "Greed");
    t.lands(P0, "Swamp", 1);
    t.g.players[0].life = 2;
    let hand = t.hand_size(P0);
    t.activate(P0, greed, 0, &[]).unwrap();
    assert_eq!(t.life(P0), 3, "instead, P0's life total becomes 3");
    assert_eq!(t.obj_now(angel).chars.name, "Angelic Enforcer");
    t.resolve_all();
    assert!(!t.has_lost(P0));
    assert_eq!(t.hand_size(P0), hand + 1, "the cost was paid");
}

/// "If an opponent would lose life during your turn, they lose twice that much life instead":
/// also the life they pay.
#[test]
fn bloodletter_doubles_the_life_an_opponent_pays() {
    cr!("119.4", "118.11", "614.6");
    supported(&["Bloodletter of Aclazotz", "Greed"]);
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bloodletter of Aclazotz");
    let greed = t.battlefield(P1, "Greed");
    t.lands(P1, "Swamp", 3);
    t.set_step(P0, Step::PrecombatMain);
    t.activate(P1, greed, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    // The payment is of 2 life: it's possible with 3.
    t.g.players[1].life = 3;
    let hand = t.hand_size(P1);
    t.activate(P1, greed, 0, &[]).unwrap();
    assert!(t.hand_size(P1) == hand && t.life(P1) == -1);
    // Not during another player's turn.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bloodletter of Aclazotz");
    let greed = t.battlefield(P1, "Greed");
    t.lands(P1, "Swamp", 1);
    t.set_step(P1, Step::PrecombatMain);
    t.activate(P1, greed, 0, &[]).unwrap();
    assert_eq!(t.life(P1), 18);
}

/// Sylvan Library: "For each of those cards, pay 4 life or put the card on top of your
/// library." Both are decided before either happens, and what's decided happens at the same
/// time: for both cards it's one payment of 8 life, which Ashiok makes the top eight cards
/// exiled if there are as many. With one of them put back, it's the four cards that were on top
/// that are exiled. (Question 21 of the judges' quiz of
/// https://blogs.magicjudges.org/nametherule/rules-quiz-sos/.)
#[test]
fn life_paid_for_each_of_two_cards_is_paid_at_once() {
    cr!("608.2c", "608.2f", "119.4", "614.1a");
    supported(&["Sylvan Library", "Ashiok, Wicked Manipulator"]);
    const PUT_BACK: usize = 0;
    const PAY: usize = 1;
    for (choices, library, life, exiled) in [
        ([PAY, PAY], 20, 20, 8),
        ([PAY, PAY], 7, 12, 0),
        ([PAY, PUT_BACK], 20, 20, 4),
        ([PUT_BACK, PAY], 20, 20, 4),
        ([PUT_BACK, PAY], 3, 16, 0),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Sylvan Library");
        t.battlefield(P0, "Ashiok, Wicked Manipulator");
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Draw);
        t.settle();
        // After the two cards drawn as the ability resolves.
        t.g.players[0].library.truncate(library + 2);
        let top = t.g.player(P0).library[library - exiled..library].to_vec();
        t.answer_yes(P0, true);
        for c in choices {
            t.answer(P0, DecisionKind::Option, Answer::Index(c));
        }
        let hand = t.hand_size(P0) + 2;
        t.g.resolve_top();
        t.settle();
        let back = choices.iter().filter(|c| **c == PUT_BACK).count();
        assert_eq!(t.life(P0), life, "{choices:?} with {library} cards");
        assert_eq!(t.library_size(P0), library - exiled + back, "{choices:?}");
        assert_eq!(t.hand_size(P0), hand - back);
        let in_exile = |c: &ObjectId| t.g.obj(t.g.current(*c)).zone == object::Zone::Exile;
        assert!(top.iter().all(in_exile), "the cards that were on top");
    }
}

/// An effect on paying life ("If you would pay life ...", Ashiok) applies to the payment, which
/// contains the loss of that life: an effect on losing life waits for it, and applies if there's
/// still life to lose.
#[test]
fn an_effect_on_paying_life_comes_before_those_on_losing_it() {
    cr!("119.4", "118.3b", "616.1g", "118.11");
    interp!("effects-on-paying-life-come-before-effects-on-losing-it");
    supported(&[
        "Ashiok, Wicked Manipulator",
        "Bloodletter of Aclazotz",
        "Enduring Angel // Angelic Enforcer",
        "Greed",
    ]);
    // P0 pays 2 life for Greed during P1's turn, with this many cards in their library.
    for (library, life, exiled) in [(10, 20, 2), (1, 16, 0)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Ashiok, Wicked Manipulator");
        t.battlefield(P1, "Bloodletter of Aclazotz");
        let greed = t.battlefield(P0, "Greed");
        t.lands(P0, "Swamp", 1);
        t.g.players[0].library.truncate(library);
        t.set_step(P1, Step::PrecombatMain);
        let from = t.offered().len();
        t.activate(P0, greed, 0, &[]).unwrap();
        assert_eq!((t.life(P0), t.library_size(P0)), (life, library - exiled));
        assert!(!t.offered()[from..]
            .iter()
            .any(|(_, d)| matches!(d, Decision::ChooseReplacement { .. })));
    }
    // Their last 2 life: Ashiok leaves nothing for Enduring Angel to replace.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ashiok, Wicked Manipulator");
    let angel = t.battlefield(P0, "Enduring Angel // Angelic Enforcer");
    let greed = t.battlefield(P0, "Greed");
    t.lands(P0, "Swamp", 1);
    t.g.players[0].life = 2;
    let library = t.library_size(P0);
    t.activate(P0, greed, 0, &[]).unwrap();
    assert_eq!((t.life(P0), t.library_size(P0)), (2, library - 2));
    assert_eq!(t.obj_now(angel).chars.name, "Enduring Angel");
}
