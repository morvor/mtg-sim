//! "Damage that would reduce your life total to less than 1 reduces it to 1 instead"
//! (Worship, Ali from Cairo, Fortune Thief) and the life gained in the same damage event
//! (CR 120.4d; README reading 23).

use crate::cards_damage::{life_doubler, worship};
use crate::common::*;

/// P0 at `life`, with Worship (effect 1) and a creature.
fn at(life: i64) -> S {
    let mut s = S::new(2);
    s.player(P0).life = life;
    worship(&mut s, 1, 20, P0);
    s.creature(21, P0, "Any Creature", 1, 1);
    s
}

fn lifelinker(s: &mut S, id: ObjectId, controller: PlayerId) {
    s.creature(id, controller, "Lifelinker", 1, 1);
    s.obj(id).chars.keywords = vec!["lifelink".into()];
}

/// Awe Strike: "The next time target creature would deal damage this turn, prevent that
/// damage. You gain life equal to the damage prevented this way."
pub fn awe_strike(s: &mut S, eff: EffectId, target: ObjectId, you: PlayerId) {
    s.eff(
        Effect::resolved(
            eff,
            None,
            you,
            Pattern::damage(ObjFilter::is(target), RecipientFilter::any()),
            Action::Prevent {
                amount: PreventAmount::All,
                then: vec![Template::GainLife {
                    player: PlayerExpr::You,
                    amount: AmountExpr::EventAmount,
                }],
            },
        )
        .once(),
    );
}

/// The amounts of life P0 lost, and the applications of Worship.
fn lost(out: &Outcome) -> (Vec<u32>, usize) {
    let n = out
        .events()
        .into_iter()
        .filter_map(|e| match e {
            Event::LoseLife {
                player: P0, amount, ..
            } => Some(*amount),
            _ => None,
        })
        .collect();
    (n, out.applied().iter().filter(|e| **e == 1).count())
}

#[test]
fn r120_4d_worship_and_awe_strike() {
    cr!("120.4d", "120.4b", "120.4c", "615.5");
    cr_example!(
        "120.4d",
        "The defending player controls a creature and Worship"
    );
    let mut s = at(2);
    s.creature(10, P1, "Attacker", 5, 5);
    s.creature(11, P1, "Attacker", 5, 5);
    awe_strike(&mut s, 2, 10, P0);
    s.step(vec![
        Event::combat_damage(10, Target::Player(P0), 5),
        Event::combat_damage(11, Target::Player(P0), 5),
    ]);
    let out = s.run();
    // "[the defending player loses 5 life, the defending player gains 5 life]. ... so
    // Worship's effect is not applied. Then the damage event occurs."
    assert_eq!(lost(&out), (vec![5], 0));
    assert_eq!(life(&out, P0), 2);
    assert_eq!(out.groups.len(), 1);
    assert!(out.groups[0].iter().any(|e| matches!(
        e,
        Event::GainLife {
            player: P0,
            amount: 5,
            ..
        }
    )));
}

#[test]
fn r120_4d_boon_reflection_wither_and_lifelink() {
    cr!("120.4d", "120.3d", "120.3e", "120.3f");
    cr_example!("120.4d", "A player who controls Boon Reflection");
    let mut s = S::new(2);
    life_doubler(&mut s, 1, 20, P0, "Boon Reflection");
    s.creature(10, P0, "Attacker", 3, 3);
    s.obj(10).chars.keywords = vec!["wither".into(), "lifelink".into()];
    s.creature(11, P1, "Blocker", 2, 2);
    s.eff(prevent_next(2, P1, Target::Object(11), 2));
    s.step(vec![
        Event::combat_damage(10, Target::Object(11), 3),
        Event::combat_damage(11, Target::Object(10), 2),
    ]);
    let out = s.run();
    assert_eq!(out.groups.len(), 1);
    assert_eq!(out.state.obj(11).unwrap().counters["-1/-1"], 1);
    assert_eq!(out.state.obj(10).unwrap().damage, 2);
    assert_eq!(life(&out, P0), 22);
}

#[test]
fn the_life_gained_from_lifelink_counts() {
    cr!("120.4d", "120.3a", "120.3f", "510.2");
    ruling!(
        "Worship",
        "It reduces your life total to 1, not the damage to 1."
    );
    ruling!(
        "Spawn of Mayhem",
        "the damage it deals will cause you to simultaneously lose and gain life. If your life total is 1, you won't lose the game."
    );
    ruling!(
        "Firesong and Sunspeaker",
        "you gain and lose that much life simultaneously. Your life total doesn't change."
    );
    // (life, damage taken, life gained at the same time) -> (life lost, applied, life left)
    for (before, taken, gained, loss, applied, left) in [
        (3, 6, 2, 4, 1, 1),
        (2, 5, 5, 5, 0, 2),
        (1, 1, 1, 1, 0, 1),
        // At the edge: exactly 1 left, and one less.
        (3, 6, 4, 6, 0, 1),
        (3, 6, 3, 5, 1, 1),
        // A life total less than 1 isn't kept from going down.
        (0, 5, 3, 5, 0, -2),
    ] {
        // In either order of the damage.
        for first in [true, false] {
            let mut s = at(before);
            s.creature(10, P1, "Attacker", 6, 6);
            s.creature(12, P1, "Blocker", 9, 9);
            lifelinker(&mut s, 11, P0);
            let mut step = vec![
                Event::combat_damage(11, Target::Object(12), gained),
                Event::combat_damage(10, Target::Player(P0), taken),
            ];
            if first {
                step.reverse();
            }
            s.step(step);
            let out = s.run();
            assert_eq!(
                lost(&out),
                (vec![loss], applied),
                "{before} {taken} {gained}"
            );
            assert_eq!(life(&out, P0), left, "{before} {taken} {gained}");
            assert_eq!(out.groups.len(), 1);
        }
    }
}

#[test]
fn life_gained_is_counted_as_it_is_modified() {
    cr!("120.4c", "120.4d", "614.17");
    // 2 life, 5 damage taken, 2 life gained from lifelink: doubled, the total would be 1,
    // so Worship doesn't apply; if P0 can't gain life, it does.
    for (doubled, cant_gain, loss) in [
        (true, false, (vec![5], 0)),
        (false, false, (vec![3], 1)),
        (true, true, (vec![1], 1)),
    ] {
        let mut s = at(2);
        s.creature(10, P1, "Attacker", 6, 6);
        s.creature(12, P1, "Blocker", 9, 9);
        lifelinker(&mut s, 11, P0);
        if doubled {
            life_doubler(&mut s, 2, 22, P0, "Boon Reflection");
        }
        if cant_gain {
            s.restrict(Restriction {
                id: 9,
                name: String::new(),
                source: None,
                controller: P1,
                origin: Origin::Resolved,
                pattern: Pattern::GainLife {
                    player: PlayerRel::Opponent,
                },
            });
        }
        s.step(vec![
            Event::combat_damage(10, Target::Player(P0), 5),
            Event::combat_damage(11, Target::Object(12), 2),
        ]);
        let out = s.run();
        assert_eq!(lost(&out), loss, "{doubled} {cant_gain}");
        assert_eq!(life(&out, P0), 1);
    }
}

#[test]
fn life_gained_by_another_player_or_later_doesnt_count() {
    cr!("120.4d", "120.3f");
    ruling!(
        "Serra the Benevolent",
        "a creature with lifelink that deals damage to you will still cause its controller to gain life, even if that damage would reduce your life total to less than 1"
    );
    // The attacker's lifelink: P1 gains 6, P0 is left at 1.
    let mut s = at(3);
    lifelinker(&mut s, 10, P1);
    s.step(vec![Event::combat_damage(10, Target::Player(P0), 6)]);
    let out = s.run();
    assert_eq!(lost(&out), (vec![2], 1));
    assert_eq!((life(&out, P0), life(&out, P1)), (1, 26));
    // P0 gains 5 life after the damage: 1, then 6.
    let mut s = at(3);
    s.creature(10, P1, "Attacker", 6, 6);
    let gain = Event::GainLife {
        player: P0,
        amount: 5,
        source: None,
    };
    s.step(vec![Event::combat_damage(10, Target::Player(P0), 6)]);
    s.step(vec![gain.clone()]);
    let out = s.run();
    assert_eq!(lost(&out), (vec![2], 1));
    assert_eq!(life(&out, P0), 6);
    // So does an event that isn't part of the damage event, though simultaneous.
    let mut s = at(3);
    s.creature(10, P1, "Attacker", 6, 6);
    s.step(vec![gain, Event::combat_damage(10, Target::Player(P0), 6)]);
    let out = s.run();
    assert_eq!(lost(&out), (vec![2], 1));
    assert_eq!(life(&out, P0), 6);
}

#[test]
fn a_loss_of_life_that_isnt_damage_isnt_looked_at() {
    cr!("120.3a", "120.4d");
    ruling!(
        "Fortune Thief",
        "Fortune Thief's effect applies only if your life total is being reduced by damage."
    );
    let lose = |n| Event::LoseLife {
        player: P0,
        amount: n,
        from_damage: false,
    };
    // At 3 life, 2 damage and a loss of 1 at once: the damage alone leaves 1, so the effect
    // doesn't apply; 5 damage is reduced to a loss of 2. Either way the other loss takes
    // the total to 0.
    for (dealt, applied) in [(2, 0), (5, 1)] {
        for damage_first in [true, false] {
            let mut s = at(3);
            s.creature(10, P1, "Attacker", 6, 6);
            let mut step = vec![Event::damage(10, Target::Player(P0), dealt), lose(1)];
            if !damage_first {
                step.reverse();
            }
            s.step(step);
            let out = s.run();
            let (mut amounts, n) = lost(&out);
            amounts.sort_unstable();
            assert_eq!((amounts, n), (vec![1, 2], applied));
            assert_eq!(life(&out, P0), 0);
        }
    }
}
