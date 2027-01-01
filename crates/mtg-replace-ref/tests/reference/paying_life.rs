//! Effects that replace losing life, and "can't lose life", for life a player pays (CR 119.4;
//! README reading 33).

use crate::cards_damage::worship;
use crate::common::*;
use crate::cr614::breeding_pool;

const TWICE: Action = Action::ModifyCount {
    multiply: 2,
    divide: 1,
    add: 0,
};

fn lose(player: PlayerRel) -> Pattern {
    Pattern::LoseLife {
        player,
        from_damage: None,
    }
}

fn pay(amount: u32) -> Event {
    Event::PayLife { player: P0, amount }
}

fn lost(amount: u32) -> Event {
    Event::LoseLife {
        player: P0,
        amount,
        from_damage: false,
    }
}

/// Bloodletter of Aclazotz, controlled by P1 during P1's turn: "If an opponent would lose life
/// during your turn, they lose twice that much life instead."
fn bloodletter(s: &mut S, eff: EffectId, id: ObjectId) {
    s.input.state.active_player = P1;
    s.creature(id, P1, "Bloodletter of Aclazotz", 2, 4);
    s.eff(Effect::static_ability(
        eff,
        id,
        P1,
        lose(PlayerRel::Opponent),
        TWICE,
    ));
}

/// P0's Ashiok, Wicked Manipulator: "If you would pay life while your library has at least that
/// many cards in it, exile that many cards from the top of your library instead."
pub fn ashiok(s: &mut S, eff: EffectId, id: ObjectId) {
    s.bf(id, P0, chars("Ashiok, Wicked Manipulator", &[Planeswalker]));
    s.eff(
        Effect::static_ability(
            eff,
            id,
            P0,
            Pattern::PayLife {
                player: PlayerRel::You,
            },
            Action::ReplaceWith {
                events: vec![Template::ExileTop {
                    player: PlayerExpr::You,
                    count: AmountExpr::EventAmount,
                }],
            },
        )
        .when(Condition::YourLibraryAtLeastEventAmount),
    );
}

/// "[P0] can't ...", an effect that exists for the turn.
fn cant(s: &mut S, pattern: Pattern) {
    s.restrict(Restriction {
        id: 90,
        name: "can't".into(),
        source: None,
        controller: P0,
        origin: Origin::Resolved,
        pattern,
    });
}

fn at(life: i64) -> S {
    let mut s = S::new(2);
    s.player(P0).life = life;
    s
}

#[test]
fn r119_4_life_paid_is_life_lost() {
    cr!("118.3b", "119.4", "614.1a", "614.6");
    ruling!(
        "Exquisite Blood",
        "An opponent paying life also causes loss of life."
    );
    ruling!("Savage Gorger", "A player loses life if they pay life.");
    let mut s = at(20);
    bloodletter(&mut s, 1, 20);
    s.step(vec![pay(3)]);
    let out = s.run();
    assert_eq!(life(&out, P0), 14);
    // One event, a loss of 6: not a payment of 6, nor a payment and a loss.
    assert_eq!(out.groups, [[lost(6)]]);
    assert_eq!(out.applied(), vec![1]);
    // Its controller isn't an opponent.
    let mut s = at(20);
    bloodletter(&mut s, 1, 20);
    let own = Event::PayLife {
        player: P1,
        amount: 3,
    };
    s.step(vec![own.clone()]);
    let out = s.run();
    assert_eq!(life(&out, P1), 17);
    assert_eq!(out.groups, [[own]]);
    // Two such effects: four times the life, each applied once (CR 614.5).
    let mut s = at(20);
    bloodletter(&mut s, 1, 20);
    bloodletter(&mut s, 2, 21);
    s.step(vec![pay(3)]);
    assert_eq!(life(&s.run(), P0), 8);
}

#[test]
fn r118_11_a_cost_whose_life_loss_is_changed_has_been_paid() {
    cr!("118.11", "119.4", "118.3");
    // Breeding Pool: "As this land enters, you may pay 2 life. If you don't, it enters tapped."
    // What P0 can pay depends on the payment of 2, not on the 4 life they will lose.
    for (start, left) in [(20, 16), (3, -1), (2, -2)] {
        let mut s = at(start);
        breeding_pool(&mut s, 1, 10, P0, Zone::Hand);
        bloodletter(&mut s, 2, 20);
        s.step(vec![Event::enter(10, Zone::Hand, P0)]);
        s.script(vec![yes()]);
        let out = s.run();
        assert_eq!(life(&out, P0), left);
        assert_eq!(out.groups[0], [lost(4)]);
        assert!(!entered(&out, 10).enter.tapped);
    }
    // With 1 life the payment isn't offered.
    let mut s = at(1);
    breeding_pool(&mut s, 1, 10, P0, Zone::Hand);
    bloodletter(&mut s, 2, 20);
    s.step(vec![Event::enter(10, Zone::Hand, P0)]);
    let out = s.run();
    assert!(out.decisions.is_empty());
    assert_eq!(life(&out, P0), 1);
    assert!(entered(&out, 10).enter.tapped);
}

#[test]
fn r614_12b_two_payments_at_once_need_their_sum_not_what_is_lost() {
    cr!("614.12b", "119.4", "118.11");
    for (start, left, tapped) in [(4, -4, false), (3, -1, true)] {
        let mut s = at(start);
        breeding_pool(&mut s, 1, 10, P0, Zone::Hand);
        breeding_pool(&mut s, 2, 11, P0, Zone::Hand);
        bloodletter(&mut s, 3, 20);
        s.step(vec![
            Event::enter(10, Zone::Hand, P0),
            Event::enter(11, Zone::Hand, P0),
        ]);
        s.script(vec![yes(), yes()]);
        let out = s.run();
        assert_eq!(life(&out, P0), left);
        assert!(!entered(&out, 10).enter.tapped);
        assert_eq!(entered(&out, 11).enter.tapped, tapped);
    }
}

#[test]
fn a_cost_whose_life_loss_is_replaced_by_something_else_has_been_paid() {
    cr!("118.11", "119.4", "614.6");
    ruling!(
        "Invigorate",
        "you may choose to pay the cost even though the cost's action is replaced with nothing"
    );
    // "If you would lose life, exile that many cards from the top of your library instead", and
    // "If you would lose life, you lose no life instead".
    let exile = Action::ReplaceWith {
        events: vec![Template::ExileTop {
            player: PlayerExpr::You,
            count: AmountExpr::EventAmount,
        }],
    };
    let none = Action::ModifyCount {
        multiply: 0,
        divide: 1,
        add: 0,
    };
    for (action, exiled) in [(exile, 2), (none, 0), (Action::Skip, 0)] {
        let mut s = at(20);
        breeding_pool(&mut s, 1, 10, P0, Zone::Hand);
        let library = s.library(P0, 100, 3);
        s.eff(Effect::resolved(2, None, P0, lose(PlayerRel::You), action));
        s.step(vec![Event::enter(10, Zone::Hand, P0)]);
        s.script(vec![yes()]);
        let out = s.run();
        assert_eq!(life(&out, P0), 20);
        assert!(!entered(&out, 10).enter.tapped);
        let gone = library
            .iter()
            .filter(|c| zone_of(&out, **c) == Zone::Exile)
            .count();
        assert_eq!(gone, exiled);
    }
}

#[test]
fn effects_on_paying_life_dont_apply_to_other_losses() {
    cr!("119.4", "614.1a", "119.2");
    ruling!(
        "Font of Agonies",
        "If an effect allows you to choose to lose life or to be dealt damage without using the word"
    );
    let mut s = at(20);
    ashiok(&mut s, 1, 20);
    s.library(P0, 100, 9);
    s.creature(30, P1, "Hitter", 3, 3);
    s.step(vec![lost(2)]);
    s.step(vec![Event::damage(30, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(life(&out, P0), 15);
    assert!(out.applications.is_empty());
    // "If you would pay life, you pay 1 more instead": the payment stays one.
    let mut s = at(20);
    s.eff(Effect::resolved(
        1,
        None,
        P0,
        Pattern::PayLife {
            player: PlayerRel::You,
        },
        Action::ModifyCount {
            multiply: 1,
            divide: 1,
            add: 1,
        },
    ));
    s.step(vec![pay(2), lost(2)]);
    let out = s.run();
    assert_eq!(out.groups, [[pay(3), lost(2)]]);
    assert_eq!(life(&out, P0), 15);
}

#[test]
fn r616_1g_effects_on_the_payment_come_before_those_on_the_loss() {
    cr!("616.1g", "118.3b", "119.4", "616.2");
    ruling!(
        "Ashiok, Wicked Manipulator",
        "You can't choose to pay life instead of exiling cards from the top of your library while you control Ashiok"
    );
    ruling!(
        "Ashiok, Wicked Manipulator",
        "does not have at least that many cards in it, you'll just pay life as normal"
    );
    // Bloodletter has the earlier timestamp. README reading 33: no choice; Ashiok's effect
    // first, and then no life is lost. With one card in the library it doesn't apply.
    for (cards, left, applied) in [(5, 20, 2), (1, 16, 1)] {
        let mut s = at(20);
        bloodletter(&mut s, 1, 20);
        ashiok(&mut s, 2, 21);
        let library = s.library(P0, 100, cards);
        s.step(vec![pay(2)]);
        let out = s.run();
        assert!(out.decisions.is_empty());
        assert_eq!(out.applied(), vec![applied]);
        assert_eq!(life(&out, P0), left);
        let exiled = library
            .iter()
            .filter(|c| zone_of(&out, **c) == Zone::Exile)
            .count();
        assert_eq!(exiled, if applied == 2 { 2 } else { 0 });
    }
}

#[test]
fn r119_4b_paying_0_life() {
    cr!("119.4b", "118.3b", "119.8");
    ruling!(
        "Karn's Sylex",
        "Players may always pay 0 life, even if an effect says they can’t pay life."
    );
    ruling!(
        "Platinum Emperion",
        "You can’t pay a cost that includes the payment of any amount of life other than 0 life."
    );
    // No life is lost, so an effect on losing life has nothing to apply to.
    let mut s = at(0);
    bloodletter(&mut s, 1, 20);
    s.eff(Effect::resolved(
        2,
        None,
        P0,
        lose(PlayerRel::You),
        Action::ModifyCount {
            multiply: 1,
            divide: 1,
            add: 1,
        },
    ));
    s.step(vec![pay(0)]);
    let out = s.run();
    assert_eq!(life(&out, P0), 0);
    assert!(out.applications.is_empty());
    assert_eq!(out.groups, [[pay(0)]]);
    // A player who can't pay life, or can't lose it, can pay 0 but not 2.
    let cant_pay = Pattern::PayLife {
        player: PlayerRel::You,
    };
    for pattern in [cant_pay, lose(PlayerRel::You)] {
        for (n, paid) in [(0, true), (2, false)] {
            let mut s = at(20);
            cant(&mut s, pattern.clone());
            s.add(10, P0, Zone::Hand, chars("Land", &[Land]));
            s.eff(Effect::self_ability(
                1,
                10,
                P0,
                Pattern::enters(ObjFilter::this()),
                Action::EnterOptionalCost {
                    cost: vec![Template::PayLife {
                        player: PlayerExpr::You,
                        amount: AmountExpr::Fixed(n),
                    }],
                },
            ));
            s.step(vec![Event::enter(10, Zone::Hand, P0)]);
            s.script(vec![yes()]);
            let out = s.run();
            assert_eq!(out.decisions.len(), usize::from(paid));
            assert_eq!(entered(&out, 10).enter.tapped, !paid);
            assert_eq!(life(&out, P0), 20);
        }
    }
}

#[test]
fn r119_8_a_player_who_cant_lose_life_doesnt_pay_it() {
    cr!("119.8", "614.17b", "614.17c");
    ruling!(
        "Teferi's Protection",
        "The same is true for effects that would replace having you lose life with some other event."
    );
    let mut s = at(20);
    cant(&mut s, lose(PlayerRel::You));
    bloodletter(&mut s, 1, 20);
    s.step(vec![pay(2)]);
    let out = s.run();
    assert_eq!(life(&out, P0), 20);
    assert!(out.applications.is_empty());
    assert_eq!(out.ignored.len(), 1);
}

#[test]
fn effects_on_losing_life_to_damage_dont_apply_to_payments() {
    cr!("119.4", "119.2", "120.3a");
    ruling!(
        "Fortune Thief",
        "Other effects or costs (such as losing or paying life) can reduce your life total below 1 as normal."
    );
    let mut s = at(2);
    worship(&mut s, 1, 20, P0);
    s.creature(21, P0, "Any Creature", 1, 1);
    s.step(vec![pay(2)]);
    let out = s.run();
    assert_eq!(life(&out, P0), 0);
    assert!(out.applications.is_empty());
    assert_eq!(out.groups, [[pay(2)]]);
}
