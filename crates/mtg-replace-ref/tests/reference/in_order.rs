//! Instructions are followed in the order written (CR 608.2c): what one of them does is
//! worked out when it is carried out, after what the ones before it did (README reading 25).

use crate::cards_zones::lich_s_mirror;
use crate::common::*;
use crate::cr614::words_of_worship;

/// "If you would lose the game, instead [events].", for P0, an effect without a source.
fn instead_of_losing(s: &mut S, eff: EffectId, events: Vec<Template>) {
    s.eff(Effect::resolved(
        eff,
        None,
        P0,
        Pattern::LoseGame {
            player: PlayerRel::You,
        },
        Action::ReplaceWith { events },
    ));
    s.step(vec![Event::LoseGame { player: P0 }]);
}

fn gain(n: u32) -> Template {
    Template::GainLife {
        player: PlayerExpr::You,
        amount: AmountExpr::Fixed(n),
    }
}

fn becomes(n: u32) -> Template {
    Template::SetLife {
        player: PlayerExpr::You,
        amount: AmountExpr::Fixed(n),
    }
}

/// P0's gains (positive) and losses of life, in order.
fn changes(out: &Outcome) -> Vec<i64> {
    out.events()
        .into_iter()
        .filter_map(|e| match e {
            Event::GainLife {
                player: P0, amount, ..
            } => Some(i64::from(*amount)),
            Event::LoseLife {
                player: P0, amount, ..
            } => Some(-i64::from(*amount)),
            _ => None,
        })
        .collect()
}

#[test]
fn lich_s_mirror_with_a_draw_replaced_by_life() {
    cr!("119.5", "608.2c", "121.7");
    ruling!(
        "Lich's Mirror",
        "For your life total to become 20, you actually gain or lose the necessary amount of life."
    );
    // P0 has 0 or -4 life; Words of Worship replaces one or two of the seven draws.
    for (life_before, words, expected) in [
        (0, 1, vec![5, 15]),
        (0, 2, vec![5, 5, 10]),
        (-4, 1, vec![5, 19]),
        (18, 1, vec![5, -3]),
    ] {
        let mut s = S::new(2);
        s.player(P0).life = life_before;
        lich_s_mirror(&mut s, 1, 20, P0);
        s.library(P0, 100, 10);
        for eff in 0..words {
            s.eff(words_of_worship(2 + eff, 30));
        }
        s.step(vec![Event::LoseGame { player: P0 }]);
        let out = s.run();
        assert_eq!(changes(&out), expected);
        assert_eq!(life(&out, P0), 20);
        let draws = out
            .events()
            .into_iter()
            .filter(|e| matches!(e, Event::Draw { .. }))
            .count();
        assert_eq!(draws as u32, 7 - words);
    }
}

#[test]
fn a_life_total_set_after_other_instructions_of_the_step() {
    cr!("119.5", "608.2c", "614.6");
    // Without draws the sequence is one group (its events in any order), and its instructions
    // still count in order.
    for (events, mut expected, total) in [
        (vec![gain(5), becomes(20)], vec![5, 15], 20),
        (vec![gain(5), becomes(20), gain(3)], vec![5, 15, 3], 23),
        (vec![becomes(20), gain(3)], vec![20, 3], 23),
        (
            vec![gain(5), becomes(20), gain(3), becomes(10)],
            vec![5, 15, 3, -13],
            10,
        ),
    ] {
        let mut s = S::new(2);
        s.player(P0).life = 0;
        instead_of_losing(&mut s, 1, events);
        let out = s.run();
        let mut changed = changes(&out);
        changed.sort();
        expected.sort();
        assert_eq!(changed, expected);
        assert_eq!(life(&out, P0), total);
        assert_eq!(out.groups.len(), 1);
    }
}

#[test]
fn a_life_total_set_after_what_replaced_an_earlier_instruction() {
    cr!("119.5", "608.2c", "614.4", "614.6");
    // "Destroy this creature and your life total becomes 20", with "If a creature would die,
    // instead exile it and you gain 2 life": the 2 life are part of the first instruction.
    // Boon Reflection, destroyed in the same step, doubles both gains, as the effects that
    // existed as the step was proposed apply to all of it (README reading 3): the amount
    // gained is what's necessary before that effect.
    for doubled in [false, true] {
        let mut s = S::new(2);
        s.player(P0).life = 0;
        s.creature(20, P0, "Archangel", 5, 5);
        s.eff(Effect::static_ability(
            2,
            20,
            P0,
            Pattern::LoseGame {
                player: PlayerRel::You,
            },
            Action::ReplaceWith {
                events: vec![
                    Template::Destroy {
                        object: ObjExpr::Source,
                    },
                    becomes(20),
                ],
            },
        ));
        s.eff(Effect::resolved(
            3,
            None,
            P0,
            Pattern::dies(ObjFilter::typed(Creature)),
            Action::ReplaceWith {
                events: vec![Template::MoveEventObject { to: Zone::Exile }, gain(2)],
            },
        ));
        let mut step = vec![Event::LoseGame { player: P0 }];
        if doubled {
            s.bf(21, P0, chars("Boon Reflection", &[Enchantment]));
            s.eff(Effect::static_ability(
                4,
                21,
                P0,
                Pattern::GainLife {
                    player: PlayerRel::You,
                },
                Action::ModifyCount {
                    multiply: 2,
                    divide: 1,
                    add: 0,
                },
            ));
            step.push(Event::destroy(21));
        }
        s.step(step);
        let out = s.run();
        assert_eq!(zone_of(&out, 20), Zone::Exile);
        assert_eq!(out.groups.len(), 1);
        // 4 of the 20 are there already: 16 are necessary, and twice that is gained.
        let expected = if doubled { vec![4, 32] } else { vec![2, 18] };
        assert_eq!(changes(&out), expected);
    }
}

#[test]
fn a_life_total_set_after_damage() {
    cr!("119.5", "608.2c", "120.3a");
    // "... deals 3 damage to you and your life total becomes 20."
    let mut s = S::new(2);
    s.player(P0).life = 10;
    s.bf(30, P1, chars("Source", &[Artifact]));
    instead_of_losing(
        &mut s,
        1,
        vec![
            Template::Damage {
                source: ObjExpr::Is(30),
                to: RecipientExpr::Player(PlayerExpr::You),
                amount: AmountExpr::Fixed(3),
            },
            becomes(20),
        ],
    );
    let out = s.run();
    assert_eq!(changes(&out), vec![-3, 13]);
    assert_eq!(life(&out, P0), 20);
}

#[test]
fn a_life_total_set_instead_of_one_of_several_players_draws() {
    cr!("119.5", "608.2c", "121.2c");
    let mut s = S::new(2);
    s.player(P0).life = 1;
    s.library(P0, 100, 3);
    s.library(P1, 200, 3);
    s.eff(Effect::resolved(
        1,
        None,
        P0,
        Pattern::Draw {
            player: PlayerRel::You,
            except_first_in_own_draw_step: false,
        },
        Action::ReplaceWith {
            events: vec![gain(5), becomes(20)],
        },
    ));
    s.step(vec![Event::draw(P0, 1), Event::draw(P1, 1)]);
    let out = s.run();
    assert_eq!(changes(&out), vec![5, 14]);
}

#[test]
fn cards_moved_after_other_instructions_are_the_ones_there_then() {
    cr!("608.2c", "121.7");
    let shuffle = |zone| Template::MoveAll {
        player: PlayerExpr::You,
        zones: vec![zone],
        to: Zone::Library,
    };
    // "Draw a card, then shuffle your hand into your library": the drawn card too.
    let mut s = S::new(2);
    s.add(10, P0, Zone::Hand, chars("Card", &[Sorcery]));
    s.library(P0, 100, 2);
    instead_of_losing(
        &mut s,
        1,
        vec![
            Template::Draw {
                player: PlayerExpr::You,
                count: AmountExpr::Fixed(1),
            },
            shuffle(Zone::Hand),
        ],
    );
    let out = s.run();
    let last: Vec<ObjectId> = zone_changes(&out).iter().map(|z| z.object).collect();
    assert_eq!(last, vec![10, 100]);
    assert_eq!(out.state.player(P0).unwrap().library.len(), 3);

    // "Discard a card, then shuffle your graveyard into your library": the discarded card
    // too.
    let mut s = S::new(2);
    s.add(10, P0, Zone::Hand, chars("Card", &[Sorcery]));
    s.add(11, P0, Zone::Graveyard, chars("Card", &[Sorcery]));
    instead_of_losing(
        &mut s,
        1,
        vec![
            Template::Discard {
                player: PlayerExpr::You,
                filter: ObjFilter::any(),
                count: 1,
            },
            shuffle(Zone::Graveyard),
        ],
    );
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Library);
    assert_eq!(zone_of(&out, 11), Zone::Library);
}
