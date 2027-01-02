//! "If your life total would be reduced to 0 or less" (Enduring Angel) and "your life total
//! becomes N" with several losses, players, effects and sequences in one step (README readings 25
//! and 33): what is worked out first, and which losses count.

use crate::cards_damage::{life_doubler, worship};
use crate::common::*;
use crate::cr614::breeding_pool;
use crate::life_reduced::*;
use crate::paying_life::ashiok;

const ANGEL: EffectId = 1;
const OTHER: EffectId = 2;
const SECOND: EffectId = 3;
const THIRD: EffectId = 4;
const ME: Target = Target::Player(P0);
const YOU: PlayerExpr = PlayerExpr::You;

/// `at`, with a third player.
fn three_at(life: i64) -> S {
    let mut s = at(life);
    let mut p = s.player(P1).clone();
    p.id = P2;
    s.input.state.players.push(p);
    s
}

fn loses(player: PlayerId, amount: u32) -> Event {
    Event::LoseLife {
        player,
        amount,
        from_damage: false,
    }
}

fn gains(player: PlayerId, amount: u32) -> Event {
    Event::GainLife {
        player,
        amount,
        source: None,
    }
}

fn pays(amount: u32) -> Event {
    Event::PayLife { player: P0, amount }
}

fn sets(player: PlayerId, amount: u32) -> Event {
    Event::SetLife {
        player,
        amount,
        source: None,
    }
}

fn set_to(player: PlayerExpr, n: u32) -> Template {
    Template::SetLife {
        player,
        amount: AmountExpr::Fixed(n),
    }
}

/// An effect of a resolved spell that replaces what `pattern` says.
fn instead(eff: EffectId, controller: PlayerId, pattern: Pattern, events: Vec<Template>) -> Effect {
    let action = Action::ReplaceWith { events };
    Effect::resolved(eff, None, controller, pattern, action)
}

fn modify(eff: EffectId, pattern: Pattern, multiply: u32, add: i64) -> Effect {
    let action = Action::ModifyCount {
        multiply,
        divide: 1,
        add,
    };
    Effect::resolved(eff, None, P1, pattern, action)
}

fn losing(player: PlayerRel, from_damage: Option<bool>) -> Pattern {
    Pattern::LoseLife {
        player,
        from_damage,
    }
}

fn reduced(player: PlayerRel) -> Pattern {
    Pattern::LifeReduced { player, to: 0 }
}

fn cant(id: EffectId, pattern: Pattern) -> Restriction {
    Restriction {
        id,
        name: String::new(),
        source: None,
        controller: P1,
        origin: Origin::Resolved,
        pattern,
    }
}

/// The effects applied, each with the event it was applied to.
fn applied(out: &Outcome) -> Vec<(EffectId, Event)> {
    let each = out.applications.iter();
    each.map(|a| (a.effect, a.event.clone())).collect()
}

fn choosers(out: &Outcome) -> Vec<PlayerId> {
    let mut c: Vec<PlayerId> = out.decisions.iter().map(|d| d.chooser).collect();
    c.dedup();
    c
}

fn a_token() -> Template {
    Template::CreateTokens {
        controller: YOU,
        count: AmountExpr::Fixed(1),
        token: Default::default(),
    }
}

fn tokens(out: &Outcome) -> usize {
    out.state.objects.iter().filter(|o| o.token).count()
}

#[test]
fn a_loss_waits_for_the_damage_dealt_with_it() {
    cr!("616.1", "616.1f", "120.3a", "119.5");
    // "If you would lose life other than from damage, instead you're dealt 4 damage and you lose 1
    // life" (no such card), and Bloodletter. At 5 life, 2 lost: after the first, the 1 and the 4
    // take the total to 0. So the Angel can be chosen before Bloodletter doubles the 1: 5 are
    // replaced, and the 2 life lost to get to 3 are doubled.
    let mut s = at(5);
    bloodletter(&mut s);
    let dealt = Template::Damage {
        source: ObjExpr::Is(30),
        to: RecipientExpr::Player(YOU),
        amount: AmountExpr::Fixed(4),
    };
    let one = Template::LoseLife {
        player: YOU,
        amount: AmountExpr::Fixed(1),
    };
    let pattern = losing(PlayerRel::You, Some(false));
    s.eff(instead(SECOND, P0, pattern, vec![dealt, one]));
    s.step(vec![lose(2)]);
    s.script(vec![pick_effect(SECOND), pick_effect(ANGEL)]);
    let out = s.run();
    assert_eq!(
        asked(&out),
        vec![between(&[OTHER, SECOND]), between(&[ANGEL, OTHER])]
    );
    assert_eq!(
        applied(&out),
        vec![(SECOND, lose(2)), (ANGEL, lose(5)), (OTHER, lose(2))]
    );
    assert_eq!(life(&out, P0), 1);
}

#[test]
fn what_replaces_one_of_several_draws_is_one_event() {
    cr!("121.2", "614.6", "119.5", "608.2c");
    // "If a player would draw a card, instead their life total becomes 10, then it becomes 4" (no
    // such card): the same for one draw as for one of two at the same time.
    let draws = |step: Vec<Event>| {
        let mut s = S::new(2);
        let their = PlayerExpr::EventPlayer;
        let pattern = Pattern::Draw {
            player: PlayerRel::Any,
            except_first_in_own_draw_step: false,
        };
        let events = vec![set_to(their, 10), set_to(their, 4)];
        s.eff(instead(OTHER, P0, pattern, events));
        s.step(step);
        s.run()
    };
    let one = draws(vec![Event::draw(P0, 1)]);
    assert_eq!(one.groups, vec![vec![loses(P0, 10), loses(P0, 6)]]);
    let two = draws(vec![Event::draw(P0, 1), Event::draw(P1, 1)]);
    let theirs = vec![loses(P1, 10), loses(P1, 6)];
    assert_eq!(two.groups, vec![one.groups[0].clone(), theirs]);
    assert_eq!((life(&two, P0), life(&two, P1)), (4, 4));
}

#[test]
fn effects_on_paying_life_come_before_the_angels() {
    cr!("616.1g", "119.4", "616.1f");
    ruling!(
        "Ashiok, Wicked Manipulator",
        "You can't choose to pay life instead of exiling cards from the top of your library while you control Ashiok"
    );
    // 5 life lost and 2 paid at 6 life take the total to -1, but Ashiok's effect on paying comes
    // first, whichever of the two is first: 2 cards are exiled, and the total is 1. With
    // Bloodletter 10 are lost, and the Angel replaces those.
    for (doubled, replaced, total) in [(false, None, 1), (true, Some(10), 3)] {
        for payment_first in [false, true] {
            let mut s = at(6);
            let library = s.library(P0, 100, 5);
            ashiok(&mut s, SECOND, 22);
            if doubled {
                bloodletter(&mut s);
            }
            let mut step = vec![lose(5), pays(2)];
            if payment_first {
                step.reverse();
            }
            s.step(step);
            let out = s.run();
            let exiled = library.iter().filter(|c| zone_of(&out, **c) == Zone::Exile);
            assert_eq!(exiled.count(), 2);
            assert_eq!(life(&out, P0), total);
            assert_eq!(out.decisions, vec![]);
            let angels = applied(&out).into_iter().filter(|(e, _)| *e == ANGEL);
            let expected: Vec<_> = replaced.map(|n| (ANGEL, lose(n))).into_iter().collect();
            assert_eq!(angels.collect::<Vec<_>>(), expected);
        }
    }
    // Two payments that take the total to 0: Ashiok's effect applies to each before the Angel's
    // could, as long as there are cards enough.
    for (cards, exiled, total) in [(5, 4, 4), (3, 2, 2)] {
        let mut s = at(4);
        let library = s.library(P0, 100, cards);
        ashiok(&mut s, SECOND, 22);
        s.step(vec![pays(2), pays(2)]);
        let out = s.run();
        let gone = library.iter().filter(|c| zone_of(&out, **c) == Zone::Exile);
        assert_eq!((gone.count(), life(&out, P0)), (exiled, total));
        assert!(!out.applied().contains(&ANGEL));
    }
}

#[test]
fn each_loss_can_have_another_effect_first() {
    cr!("616.1", "616.1f", "614.5");
    // 3 and 3 lost at 5 life, with Bloodletter: the Angel first, and the 2 life lost to get to 3
    // are doubled; Bloodletter on one of them or both, and it has had its opportunity.
    for (script, replaced, total) in [
        (vec![ANGEL], 6, 1),
        (vec![OTHER, ANGEL], 9, 3),
        (vec![OTHER, OTHER], 12, 3),
    ] {
        let mut s = at(5);
        bloodletter(&mut s);
        s.step(vec![lose(3), lose(3)]);
        s.script(script.iter().map(|e| pick_effect(*e)).collect());
        let out = s.run();
        assert_eq!(asked(&out), vec![between(&[ANGEL, OTHER]); script.len()]);
        let angels = applied(&out).into_iter().find(|(e, _)| *e == ANGEL);
        assert_eq!(angels, Some((ANGEL, lose(replaced))));
        assert_eq!(life(&out, P0), total, "{script:?}");
    }
}

#[test]
fn each_players_losses_are_their_own() {
    cr!("616.1", "119.5", "614.1a");
    let angels = |mine: i64, theirs: i64| {
        let mut s = three_at(mine);
        s.player(P1).life = theirs;
        s.creature(11, P1, "Enduring Angel", 3, 3);
        let events = vec![becomes(3)];
        let action = Action::ReplaceWith { events };
        let pattern = reduced(PlayerRel::You);
        s.eff(Effect::static_ability(OTHER, 11, P1, pattern, action));
        s
    };
    // Each Angel replaces all that its controller loses, and nothing else.
    let mut s = angels(5, 4);
    s.step(vec![
        loses(P1, 4),
        loses(P0, 9),
        loses(P1, 2),
        loses(P2, 19),
    ]);
    let out = s.run();
    assert_eq!(
        applied(&out),
        vec![(ANGEL, loses(P0, 9)), (OTHER, loses(P1, 6))]
    );
    assert_eq!([P0, P1, P2].map(|p| life(&out, p)), [3, 3, 1]);
    // What P1 loses doesn't count for P0's life total.
    let mut s = angels(5, 4);
    s.step(vec![loses(P0, 3), loses(P1, 4)]);
    let out = s.run();
    assert_eq!(applied(&out), vec![(OTHER, loses(P1, 4))]);
    assert_eq!([P0, P1].map(|p| life(&out, p)), [2, 3]);
    // Nor does P0, with a second Angel, wait for the choice P1 has: "If [P1] would lose life, they
    // lose twice that much life instead", or their Angel's effect.
    let mut s = angels(5, 4);
    let becomes_1 = vec![becomes(1)];
    s.eff(instead(SECOND, P0, reduced(PlayerRel::You), becomes_1));
    s.eff(modify(THIRD, losing(PlayerRel::Is(P1), None), 2, 0));
    s.step(vec![loses(P0, 9), loses(P1, 4)]);
    assert_eq!(choosers(&s.run()), vec![P0, P1]);
    // P1's life total also becomes 10, which settles it: what P1 loses isn't asked about, though
    // what P0 loses just before it is.
    let mut s = angels(5, 4);
    s.step(vec![loses(P0, 9), loses(P1, 2), sets(P1, 10)]);
    let out = s.run();
    assert_eq!(applied(&out), vec![(ANGEL, loses(P0, 9))]);
    assert_eq!([P0, P1].map(|p| life(&out, p)), [3, 10]);

    // "If a player's life total would be reduced to 0 or less, instead it becomes 1" (no such
    // card): once for each player.
    let mut s = three_at(5);
    s.input.effects.clear();
    s.player(P1).life = 4;
    let set = set_to(PlayerExpr::EventPlayer, 1);
    s.eff(instead(OTHER, P2, reduced(PlayerRel::Any), vec![set]));
    s.step(vec![
        loses(P1, 3),
        loses(P0, 9),
        loses(P1, 2),
        loses(P2, 18),
    ]);
    let out = s.run();
    assert_eq!(
        applied(&out),
        vec![(OTHER, loses(P0, 9)), (OTHER, loses(P1, 5))]
    );
    assert_eq!([P0, P1, P2].map(|p| life(&out, p)), [1, 1, 2]);
}

#[test]
fn choices_about_the_losses_come_after_the_steps_other_choices() {
    cr!("101.4", "616.1", "616.1e");
    // Two effects on every gain and two on every loss of life, so that each needs a choice. What
    // the Angel's effect asks is known only when all else is, so P0's choice waits for P1's.
    let game = || {
        let mut s = three_at(5);
        let any = PlayerRel::Any;
        for (id, multiply, add) in [(OTHER, 2, 0), (SECOND, 1, 1)] {
            s.eff(modify(id, losing(any, None), multiply, add));
            let gain = Pattern::GainLife { player: any };
            s.eff(modify(id + 10, gain, multiply, add));
        }
        s
    };
    let mut s = game();
    s.step(vec![loses(P0, 6), gains(P1, 1)]);
    assert_eq!(choosers(&s.run()), vec![P1, P0]);
    // Without the Angel, and for the losses of players without one: in turn order.
    let mut s = game();
    s.input.effects.retain(|e| e.id != ANGEL);
    s.step(vec![gains(P1, 1), loses(P0, 6)]);
    assert_eq!(choosers(&s.run()), vec![P0, P1]);
    let mut s = game();
    s.step(vec![gains(P2, 1), loses(P1, 6)]);
    assert_eq!(choosers(&s.run()), vec![P1, P2]);
    // The life lost to get to 3 isn't asked about again: P0's choice for it comes before P1's,
    // with an Angel that also says "and [P1] gains 1 life".
    let mut s = game();
    s.input.effects.retain(|e| e.id != ANGEL);
    let theirs = Template::GainLife {
        player: PlayerExpr::Is(P1),
        amount: AmountExpr::Fixed(1),
    };
    enduring_angel(&mut s, ANGEL, 11, vec![becomes(3), theirs]);
    s.step(vec![loses(P0, 6)]);
    s.script(vec![pick_effect(ANGEL)]);
    assert_eq!(choosers(&s.run()), vec![P0, P1]);
}

#[test]
fn a_loss_moved_to_a_player_whose_losses_were_worked_out() {
    cr!("616.1f", "616.2", "614.5", "119.5");
    // P1, the active player, loses 2 at 5 life. Then the 4 life P2 would lose are lost by P1
    // instead (no such card). It's 6 in all, and P1's Angel replaces both.
    let mut s = three_at(20);
    s.input.effects.clear();
    s.input.state.active_player = P1;
    s.player(P1).life = 5;
    s.eff(instead(
        ANGEL,
        P1,
        reduced(PlayerRel::You),
        vec![becomes(3)],
    ));
    s.eff(instead(
        THIRD,
        P2,
        reduced(PlayerRel::You),
        vec![becomes(3)],
    ));
    let moved = Template::LoseLife {
        player: PlayerExpr::Is(P1),
        amount: AmountExpr::EventAmount,
    };
    s.eff(instead(
        OTHER,
        P2,
        losing(PlayerRel::You, None),
        vec![moved],
    ));
    s.step(vec![loses(P1, 2), loses(P2, 4)]);
    let out = s.run();
    assert_eq!(
        applied(&out),
        vec![(OTHER, loses(P2, 4)), (ANGEL, loses(P1, 6))]
    );
    assert_eq!(out.groups, vec![vec![loses(P1, 2)]]);
    assert_eq!([P1, P2].map(|p| life(&out, p)), [3, 20]);
}

#[test]
fn losses_an_effect_has_replaced_arent_replaced_by_it_again() {
    cr!("614.5", "616.1f", "119.5");
    // P0 has two Angels, P1 "If your life total would be reduced to 0 or less, instead it becomes
    // 10 and [P0] loses 4 life" (no such card). The first Angel has P0 lose 2 of 5 life; the 4
    // are another event, which either Angel can replace: the first one only that.
    for (second, replaced, applications) in [(ANGEL, 4, 3), (SECOND, 6, 3)] {
        let mut s = three_at(5);
        enduring_angel(&mut s, SECOND, 11, vec![becomes(3)]);
        let hers = Template::LoseLife {
            player: PlayerExpr::Is(P0),
            amount: AmountExpr::Fixed(4),
        };
        let events = vec![set_to(YOU, 10), hers];
        s.eff(instead(OTHER, P1, reduced(PlayerRel::You), events));
        s.step(vec![loses(P0, 7), loses(P1, 20)]);
        s.script(vec![pick_effect(ANGEL), pick_effect(second)]);
        let out = s.run();
        assert_eq!(asked(&out), vec![between(&[ANGEL, SECOND]); 2]);
        assert_eq!(out.applications.len(), applications);
        assert_eq!(applied(&out)[0], (ANGEL, loses(P0, 7)));
        assert_eq!(applied(&out)[2], (second, loses(P0, replaced)));
        assert_eq!([P0, P1].map(|p| life(&out, p)), [3, 10]);
    }
}

#[test]
fn another_players_life_total_set_in_the_step() {
    cr!("119.5", "614.1a");
    // P1's life total becoming 10 doesn't settle what becomes of P0's.
    for theirs_first in [true, false] {
        let mut s = at(5);
        let mut step = vec![lose(5), sets(P1, 10)];
        if theirs_first {
            step.reverse();
        }
        s.step(step);
        let out = s.run();
        assert_eq!(out.applied(), vec![ANGEL]);
        assert_eq!([P0, P1].map(|p| life(&out, p)), [3, 10]);
    }
}

#[test]
fn a_life_total_set_to_0_or_more_than_once() {
    cr!("119.5", "616.1f", "608.2c");
    // The life lost to get to 0 is replaced too, with what else is lost.
    for (step, applies, total) in [
        (vec![sets(P0, 0)], true, 3),
        (vec![sets(P0, 0), lose(2)], true, 3),
        (vec![lose(2), sets(P0, 0)], true, 3),
        // The last one decides.
        (vec![sets(P0, 0), sets(P0, 10)], false, 10),
        (vec![sets(P0, 10), sets(P0, 0)], true, 3),
    ] {
        let mut s = at(5);
        s.step(step.clone());
        let out = s.run();
        assert_eq!(life(&out, P0), total, "{step:?}");
        assert_eq!(out.applied().contains(&ANGEL), applies, "{step:?}");
    }
    // 1 isn't 0 or less, but with Bloodletter 8 life is lost instead of 4.
    let mut s = at(5);
    bloodletter(&mut s);
    s.step(vec![sets(P0, 1)]);
    let out = s.run();
    assert_eq!(applied(&out), vec![(OTHER, lose(4)), (ANGEL, lose(8))]);
    assert_eq!(changes(&out), vec![-2]);
    assert_eq!(life(&out, P0), 3);
    // "Instead your life total becomes 5, you lose 7 life and your life total becomes 10" (no such
    // card): the last settles it, so the 7 are only lost.
    let mut s = at(8);
    let seven = Template::LoseLife {
        player: YOU,
        amount: AmountExpr::Fixed(7),
    };
    let pattern = Pattern::GainLife {
        player: PlayerRel::You,
    };
    let events = vec![becomes(5), seven, becomes(10)];
    s.eff(instead(OTHER, P0, pattern, events));
    s.step(vec![gain(1)]);
    let out = s.run();
    assert_eq!(out.applied(), vec![OTHER]);
    let mut changed = changes(&out);
    changed.sort();
    assert_eq!(changed, vec![-7, -3, 12]);
    assert_eq!(life(&out, P0), 10);
}

#[test]
fn of_two_sequences_the_one_begun_last_decides() {
    cr!("119.5", "608.2c");
    // "If you would mill, instead your life total becomes 10, then 4", and "If you would draw a
    // card, instead your life total becomes 7" (no such cards), in the order of the step.
    let mill = Event::Mill {
        player: P0,
        count: 1,
    };
    let draw = Event::draw(P0, 1);
    for (step, totals) in [
        (vec![mill.clone(), draw.clone()], vec![5, -6, 3]),
        (vec![draw, mill], vec![2, 3, -6]),
    ] {
        let mut s = at(5);
        s.input.effects.clear();
        s.library(P0, 100, 5);
        let you = PlayerRel::You;
        let events = vec![becomes(10), becomes(4)];
        s.eff(instead(OTHER, P0, Pattern::Mill { player: you }, events));
        let pattern = Pattern::Draw {
            player: you,
            except_first_in_own_draw_step: false,
        };
        s.eff(instead(SECOND, P0, pattern, vec![becomes(7)]));
        s.step(step);
        let out = s.run();
        assert_eq!(changes(&out), totals);
        assert_eq!(out.groups.len(), 1);
    }
}

#[test]
fn life_that_cant_be_paid_lost_or_gained() {
    cr!("614.17", "119.4", "119.5");
    ruling!(
        "Platinum Emperion",
        "If an effect says to set your life total to a certain number, that part of the effect"
    );
    // "Players can't pay life": the payment isn't one of the losses, for the total or for what is
    // replaced.
    let pay = Pattern::PayLife {
        player: PlayerRel::Any,
    };
    for (lost, replaced, total) in [(5, vec![(ANGEL, lose(5))], 3), (4, vec![], 1)] {
        let mut s = at(5);
        s.restrict(cant(90, pay.clone()));
        s.step(vec![lose(lost), pays(2)]);
        let out = s.run();
        assert_eq!(applied(&out), replaced);
        assert_eq!(life(&out, P0), total);
        let ignored: Vec<&Event> = out.ignored.iter().map(|i| &i.event).collect();
        assert_eq!(ignored, vec![&pays(2)]);
    }
    // "You can't lose life", with and without "You can't gain life" ("Your life total can't
    // change"): nothing reduces the total, whatever would be lost.
    let gain = Pattern::GainLife {
        player: PlayerRel::Any,
    };
    for (no_gain, total) in [(false, 7), (true, 5)] {
        let mut s = at(5);
        s.restrict(cant(90, losing(PlayerRel::Any, None)));
        if no_gain {
            s.restrict(cant(91, gain.clone()));
        }
        let mut step = vec![lose(3)];
        step.extend(combat(9, 2));
        s.step(step);
        let out = s.run();
        assert!(out.applied().is_empty());
        assert_eq!(life(&out, P0), total);
        s.input.steps = vec![vec![sets(P0, 2)]];
        assert_eq!(life(&s.run(), P0), 5);
    }
    // 5 life paid and 3 gained; if players can't gain life, the total would be 0.
    for (no_gain, changed) in [(false, vec![3, -5]), (true, vec![-2])] {
        let mut s = at(5);
        if no_gain {
            s.restrict(cant(90, gain.clone()));
        }
        s.step(vec![pays(5), gains(P0, 3)]);
        let out = s.run();
        let mut all = changes(&out);
        all.sort_by_key(|n| -n);
        assert_eq!(all, changed);
        assert_eq!(life(&out, P0), 3);
    }
}

#[test]
fn a_cant_effect_doesnt_ask_what_becomes_of_the_life_total() {
    cr!("614.17");
    // No card has a "can't" effect about a life total that would be reduced; its pattern matches
    // nothing, as a part of another too, whether or not a replacement effect asks the same.
    let either = Pattern::AnyOf {
        patterns: vec![reduced(PlayerRel::Any), losing(PlayerRel::Any, Some(true))],
    };
    for (pattern, total, replaced) in [(reduced(PlayerRel::Any), -7, 12), (either, -3, 8)] {
        let mut s = at(5);
        s.restrict(cant(90, pattern));
        let mut step = vec![lose(8)];
        step.extend(combat(4, 0));
        s.step(step);
        let out = s.run();
        assert_eq!(applied(&out), vec![(ANGEL, lose(replaced))]);
        assert_eq!(life(&out, P0), 3);
        s.input.effects.clear();
        assert_eq!(life(&s.run(), P0), total);
    }
}

#[test]
fn what_follows_a_loss_happens_though_the_loss_is_replaced() {
    cr!("614.6", "616.1f", "614.5");
    // "If you would lose life, you lose it and then create a token" (no such card).
    let run = |lost: Vec<Event>, first: Vec<EffectId>| {
        let mut s = at(5);
        let action = Action::After {
            events: vec![a_token()],
        };
        let pattern = losing(PlayerRel::You, None);
        s.eff(Effect::resolved(OTHER, None, P0, pattern, action));
        s.step(lost);
        s.script(first.into_iter().map(pick_effect).collect());
        let out = s.run();
        assert!(out.decisions.iter().all(|d| !d.defaulted));
        (tokens(&out), life(&out, P0))
    };
    assert_eq!(run(vec![lose(2)], vec![]), (1, 3));
    // On one of two losses first, and then the Angel on the other, which replaces both; on both.
    assert_eq!(run(vec![lose(3), lose(3)], vec![OTHER, ANGEL]), (1, 3));
    assert_eq!(run(vec![lose(3), lose(3)], vec![OTHER, OTHER]), (2, 3));
    // The Angel first: then it's about the 2 life lost to get to 3.
    assert_eq!(run(vec![lose(3), lose(3)], vec![ANGEL]), (1, 3));
}

#[test]
fn what_replaces_the_losses_counts_for_worship_as_what_it_replaces() {
    cr!("120.4d", "614.6", "616.1f");
    // At 2 life, 2 lost and 1 damage: the Angel's gain of 1 replaces a result of damage too, so
    // it's part of the damage event. P1's effect then has P0 dealt 5 damage at the same time (no
    // such card), and Worship leaves the total at 1.
    let mut s = at(2);
    worship(&mut s, OTHER, 21, P0);
    let dealt = Template::Damage {
        source: ObjExpr::Is(30),
        to: RecipientExpr::Player(PlayerExpr::Is(P0)),
        amount: AmountExpr::Fixed(5),
    };
    let events = vec![set_to(YOU, 10), dealt];
    s.eff(instead(SECOND, P1, reduced(PlayerRel::You), events));
    let mut step = vec![lose(2), loses(P1, 20)];
    step.extend(combat(1, 0));
    s.step(step);
    s.script(vec![pick_effect(OTHER)]);
    let out = s.run();
    assert_eq!(asked(&out), vec![between(&[ANGEL, OTHER])]);
    assert_eq!(out.applied(), vec![ANGEL, SECOND, OTHER]);
    assert_eq!(changes(&out), vec![1, -2]);
    assert_eq!(life(&out, P0), 1);
}

#[test]
fn a_pattern_that_says_more_than_the_life_total() {
    cr!("614.1a", "119.5");
    // "If you would gain life or your life total would be reduced to 0 or less, instead it becomes
    // 3" (no such card).
    for (ev, applies, total) in [(gain(2), true, 3), (lose(6), true, 3), (lose(4), false, 1)] {
        let mut s = at(5);
        s.input.effects.clear();
        let patterns = vec![
            Pattern::GainLife {
                player: PlayerRel::You,
            },
            reduced(PlayerRel::You),
        ];
        let pattern = Pattern::AnyOf { patterns };
        s.eff(instead(OTHER, P0, pattern, vec![becomes(3)]));
        s.step(vec![ev.clone()]);
        let out = s.run();
        assert_eq!(out.applied().len(), usize::from(applies), "{ev:?}");
        assert_eq!(life(&out, P0), total);
    }
}

#[test]
fn other_things_an_effect_can_do_with_the_whole_loss() {
    cr!("614.6", "614.10", "614.1a");
    // Skipped, halved, or replaced by nothing; the next time only.
    let halved = Action::ModifyCount {
        multiply: 1,
        divide: 2,
        add: 0,
    };
    let nothing = Action::ReplaceWith { events: vec![] };
    for (action, left) in [(Action::Skip, 5), (halved, 1), (nothing, 5)] {
        let mut s = at(5);
        s.input.effects.clear();
        let pattern = reduced(PlayerRel::You);
        s.eff(Effect {
            uses: Some(1),
            ..Effect::resolved(OTHER, None, P0, pattern, action.clone())
        });
        let mut step = vec![lose(3)];
        step.extend(combat(5, 0));
        s.step(step);
        s.step(vec![lose(9)]);
        let out = s.run();
        assert_eq!(applied(&out), vec![(OTHER, lose(8))], "{action:?}");
        assert_eq!(life(&out, P0), left - 9);
    }
}

#[test]
fn tainted_remedy_and_several_gains() {
    cr!("614.5", "119.5", "616.1f");
    ruling!(
        "Tainted Remedy",
        "that player may choose to have the 3 life become doubled to 6 life and then lose 6 life."
    );
    // 2 and 3 life gained, each lost instead, and 7 damage. The Remedy has applied to a part of
    // what is replaced, so at 2 life the 1 life to get to 3 is gained.
    for before in [5, 2] {
        let mut s = at(before);
        tainted_remedy(&mut s);
        let mut step = vec![gain(2), gain(3)];
        step.extend(combat(7, 0));
        s.step(step);
        let out = s.run();
        assert_eq!(out.applied(), vec![OTHER, OTHER, ANGEL]);
        assert_eq!(applied(&out)[2], (ANGEL, lose(12)));
        assert_eq!(life(&out, P0), 3);
        assert_eq!(out.decisions, vec![]);
    }
    // Only damage at 2 life, with Boon Reflection too: P0 orders the two effects on the gain to
    // 3, and the Angel's has had its opportunity.
    for (first, total) in [(SECOND, 0), (OTHER, 1)] {
        let mut s = at(2);
        tainted_remedy(&mut s);
        life_doubler(&mut s, SECOND, 21, P0, "Boon Reflection");
        s.step(combat(7, 0));
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(asked(&out), vec![between(&[OTHER, SECOND])]);
        assert_eq!(life(&out, P0), total);
        assert_eq!(out.applied().iter().filter(|e| **e == ANGEL).count(), 1);
    }
}

#[test]
fn life_gained_for_prevented_damage_and_loss_that_isnt_damage() {
    cr!("120.4d", "119.5", "616.1");
    ruling!(
        "Worship",
        "Worship does not prevent loss of life, so loss of life bypasses Worship."
    );
    // 120.4d's example with the Angel for Worship: at 2 life, 5 damage and 5 prevented by Awe
    // Strike, which has P0 gain 5. The total isn't reduced.
    let mut s = at(2);
    s.creature(32, P1, "Another Attacker", 5, 5);
    let gain = Template::GainLife {
        player: YOU,
        amount: AmountExpr::EventAmount,
    };
    let awe_strike = Action::Prevent {
        amount: PreventAmount::All,
        then: vec![gain],
    };
    let pattern = Pattern::damage(ObjFilter::is(32), RecipientFilter::any());
    s.eff(Effect {
        uses: Some(1),
        ..Effect::resolved(OTHER, None, P0, pattern, awe_strike)
    });
    let mut step = combat(5, 0);
    step.push(Event::combat_damage(32, ME, 5));
    s.step(step);
    let out = s.run();
    assert_eq!(out.applied(), vec![OTHER]);
    assert_eq!(life(&out, P0), 2);
    // Worship has nothing to do with life lost otherwise, so there is nothing to choose.
    let mut s = at(5);
    worship(&mut s, OTHER, 21, P0);
    s.step(vec![lose(7)]);
    let out = s.run();
    assert_eq!(out.applied(), vec![ANGEL]);
    assert_eq!(out.decisions, vec![]);
    assert_eq!(life(&out, P0), 3);
}

#[test]
fn life_paid_as_permanents_enter_is_looked_at_by_itself() {
    cr!("614.12b", "119.4", "118.11", "119.5");
    // Two Breeding Pools at 4 life: both payments are made at the same time and take it to 0, so
    // the Angel replaces them together. Both have been paid.
    let mut s = at(4);
    breeding_pool(&mut s, OTHER, 11, P0, Zone::Hand);
    breeding_pool(&mut s, SECOND, 12, P0, Zone::Graveyard);
    s.step(vec![
        Event::enter(11, Zone::Hand, P0),
        Event::enter(12, Zone::Graveyard, P0),
    ]);
    s.script(vec![yes(), yes()]);
    let out = s.run();
    assert_eq!(changes(&out), vec![-1]);
    assert_eq!(applied(&out).last(), Some(&(ANGEL, lose(4))));
    assert!([11, 12].iter().all(|o| !out.state.obj(*o).unwrap().tapped));
    // 2 paid and 4 damage at 5 life: the payment leaves 3, and the damage takes it from there.
    // Worship leaves 1.
    for (angel, total) in [(true, 3), (false, 1)] {
        let mut s = at(5);
        if !angel {
            s.input.effects.clear();
            worship(&mut s, SECOND, 21, P0);
        }
        breeding_pool(&mut s, OTHER, 11, P0, Zone::Hand);
        let mut step = combat(4, 0);
        step.push(Event::enter(11, Zone::Hand, P0));
        s.step(step);
        s.script(vec![yes()]);
        let out = s.run();
        assert_eq!(life(&out, P0), total);
        assert_eq!(out.groups[0], vec![pays(2)]);
        assert_eq!(out.groups.len(), 2);
    }
}

#[test]
fn nothing_of_the_step_happens_once_the_game_is_over() {
    cr!("104.1", "104.2a", "119.5");
    // P0 loses 2 life, and instead of gaining 1 their life total becomes 4 and they put a land
    // onto the battlefield. "Instead of putting this onto the battlefield, first [P1] loses the
    // game" (no such cards): then P0 has won, and none of the rest happens.
    let mut s = at(5);
    s.add(60, P0, Zone::Hand, chars("A Land", &[Land]));
    let put = Template::MoveChosen {
        player: YOU,
        zone: Zone::Hand,
        filter: ObjFilter::any(),
        count: 1,
        to: Zone::Battlefield,
    };
    let pattern = Pattern::GainLife {
        player: PlayerRel::You,
    };
    s.eff(instead(OTHER, P0, pattern, vec![becomes(4), put]));
    let events = vec![Template::LoseGame {
        player: PlayerExpr::Is(P1),
    }];
    let first = Action::Before { events };
    let enters = Pattern::enters(ObjFilter::this());
    s.eff(Effect::self_ability(SECOND, 60, P0, enters, first));
    s.step(vec![lose(2), gain(1)]);
    let out = s.run();
    assert!(out.state.player(P0).unwrap().won);
    assert_eq!(out.groups.len(), 1);
    assert_eq!(life(&out, P0), 5);
    // Without that, all of it does.
    s.input.effects.retain(|e| e.id != SECOND);
    let out = s.run();
    assert_eq!(zone_of(&out, 60), Zone::Battlefield);
    assert_eq!(changes(&out), vec![1, -2]);
    assert_eq!(life(&out, P0), 4);
}
