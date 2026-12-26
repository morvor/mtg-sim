//! One simultaneous step: what replaces one of its events is part of it (CR 614.6), and the
//! effects that existed as it was proposed apply to all of it, whatever leaves in it
//! (CR 614.4); what the rules put after it comes after it.

use crate::cards_destroy_exile::umbra;
use crate::cards_draw::notion_thief;
use crate::cards_enter::{forest, heart_of_yavimaya, land_equilibrium};
use crate::cards_enter_reveal::{grumgully, plus_one};
use crate::cards_zones::kalitas;
use crate::common::*;
use crate::cr614::{breeding_pool, devour};

/// The objects that changed zones in each group, sorted.
pub fn moved(out: &Outcome) -> Vec<Vec<ObjectId>> {
    out.groups
        .iter()
        .map(|g| {
            let mut v: Vec<ObjectId> = g
                .iter()
                .filter_map(|e| match e {
                    Event::ZoneChange(z) => Some(z.object),
                    _ => None,
                })
                .collect();
            v.sort();
            v
        })
        .collect()
}

/// The first token a run creates here.
fn zombie(out: &Outcome) -> &Object {
    out.state.objects.iter().find(|o| o.token).unwrap()
}

#[test]
fn kalitass_zombie_gets_the_counter_of_a_grumgully_dying_at_the_same_time() {
    cr!("614.4", "614.6", "614.12", "704.3");
    ruling!(
        "Kalitas, Traitor of Ghet",
        "If Kalitas dies at the same time as creatures your opponents control, those creature cards will be exiled and you'll get that many Zombies."
    );
    // Grumgully and an opponent's creature die at the same time, in either order in the
    // input, and with Kalitas dying too or not.
    for dying in [vec![21, 10], vec![10, 21], vec![20, 21, 10]] {
        let mut s = S::new(2);
        kalitas(&mut s, 1, 20, P0);
        grumgully(&mut s, 2, 21, P0, Zone::Battlefield);
        s.creature(10, P1, "Their Bear", 2, 2);
        s.step(dying.iter().map(|o| Event::destroy_sba(*o)).collect());
        let out = s.run();
        assert_eq!(zone_of(&out, 10), Zone::Exile);
        assert_eq!(zone_of(&out, 21), Zone::Graveyard);
        // "Each other non-Human creature you control enters with an additional +1/+1
        // counter": the Zombie enters in the event Grumgully leaves in.
        assert_eq!(plus_one(&out, zombie(&out).id), 1, "{dying:?}");
        // All of it is one event: the creatures dying, the exile and the Zombie.
        let mut all: Vec<ObjectId> = dying.clone();
        all.push(zombie(&out).id);
        all.sort();
        assert_eq!(moved(&out), vec![all]);
    }
    // Grumgully having died before, there's no effect any more.
    let mut s = S::new(2);
    kalitas(&mut s, 1, 20, P0);
    grumgully(&mut s, 2, 21, P0, Zone::Battlefield);
    s.creature(10, P1, "Their Bear", 2, 2);
    s.step(vec![Event::destroy_sba(21)]);
    s.step(vec![Event::destroy_sba(10)]);
    let out = s.run();
    assert_eq!(plus_one(&out, zombie(&out).id), 0);
}

/// Rescuer Sphinx: "As this creature enters, you may return a nonland permanent you control
/// to its owner's hand. If you do, this creature enters with a +1/+1 counter on it."
pub fn rescuer_sphinx(s: &mut S, eff: EffectId, id: ObjectId) {
    s.add(id, P0, Zone::Stack, creature_chars("Rescuer Sphinx", 3, 2));
    s.eff(Effect::self_ability(
        eff,
        id,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterMoveChosen {
            filter: ObjFilter {
                not_types: vec![Land],
                ..ObjFilter::any().controlled_by(PlayerRel::You)
            },
            from: Zone::Battlefield,
            to: Zone::Hand,
            cause: Cause::Effect,
            min: 0,
            max: Some(1),
            counters_each: Some(("+1/+1".into(), 1)),
        },
    ));
}

/// Rhythm of the Wild's "Nontoken creatures you control have riot", with the +1/+1 counter
/// always chosen.
fn rhythm(s: &mut S, eff: EffectId, id: ObjectId) {
    s.bf(id, P0, chars("Rhythm of the Wild", &[Enchantment]));
    s.eff(Effect::static_ability(
        eff,
        id,
        P0,
        Pattern::enters(you_creature().token(false)),
        Action::EnterWithCounters {
            counter: "+1/+1".into(),
            amount: 1,
        },
    ));
}

#[test]
fn rhythm_of_the_wild_returned_by_the_entering_rescuer_sphinx() {
    cr!("614.4", "614.12", "616.1e", "616.1f");
    ruling!(
        "Rhythm of the Wild",
        "If Rhythm of the Wild leaves the battlefield at the same time that a nontoken creature enters the battlefield (most likely because that creature has a replacement effect, such as that of Rescuer Sphinx), that creature still gets a +1/+1 counter or haste."
    );
    // In either order of the Sphinx's effect (1) and riot (2).
    for first in [1, 2] {
        let mut s = S::new(2);
        rescuer_sphinx(&mut s, 1, 10);
        rhythm(&mut s, 2, 20);
        s.step(vec![Event::resolve_permanent(10, P0)]);
        s.script(vec![pick_effect(first), Answer::Indices(vec![0])]);
        let out = s.run();
        assert_eq!(out.decisions[1].options, vec![OptionValue::Object(20)]);
        assert_eq!(zone_of(&out, 20), Zone::Hand);
        // Its own counter and riot's.
        assert_eq!(plus_one(&out, 10), 2, "first {first}");
        assert_eq!(out.applied(), vec![first, 3 - first]);
    }
}

#[test]
fn a_creature_devoured_as_another_enters_still_modifies_how_it_enters() {
    cr!("614.4", "614.12", "614.13", "616.1f");
    // Thunder-Thrash Elder devours Grumgully: three counters and Grumgully's.
    for first in [1, 2] {
        let mut s = S::new(2);
        s.add(
            10,
            P0,
            Zone::Stack,
            creature_chars("Thunder-Thrash Elder", 1, 1),
        );
        s.eff(devour(1, 10, 3));
        grumgully(&mut s, 2, 21, P0, Zone::Battlefield);
        s.step(vec![Event::resolve_permanent(10, P0)]);
        s.script(vec![pick_effect(first), Answer::Indices(vec![0])]);
        let out = s.run();
        assert_eq!(zone_of(&out, 21), Zone::Graveyard);
        assert_eq!(plus_one(&out, 10), 4, "first {first}");
    }
}

/// "If [died] would die, instead exile it and put [arrives] from your hand onto the
/// battlefield."
fn replaced_by_an_arrival(
    eff: EffectId,
    controller: PlayerId,
    died: ObjectId,
    name: &str,
) -> Effect {
    Effect::resolved(
        eff,
        None,
        controller,
        Pattern::dies(ObjFilter::is(died)),
        Action::ReplaceWith {
            events: vec![
                Template::MoveEventObject { to: Zone::Exile },
                Template::MoveChosen {
                    player: PlayerExpr::You,
                    zone: Zone::Hand,
                    filter: ObjFilter::any().named(name),
                    count: 1,
                    to: Zone::Battlefield,
                },
            ],
        },
    )
}

#[test]
fn an_effect_whose_source_arrives_in_the_step_applies_to_none_of_it() {
    cr!("614.4", "614.12");
    ruling!(
        "Grumgully, the Generous",
        "Any other non-Human creatures that enter the battlefield at the same time as Grumgully won't get a +1/+1 counter."
    );
    // Creature 10 dies and creature 11 enters at the same time; instead of 10 dying it's
    // exiled and Grumgully is put onto the battlefield, in the same event. 12 enters later.
    let mut s = S::new(2);
    grumgully(&mut s, 1, 21, P0, Zone::Hand);
    s.creature(10, P0, "Bear", 2, 2);
    s.add(11, P0, Zone::Graveyard, creature_chars("Elf", 1, 1));
    s.add(12, P0, Zone::Graveyard, creature_chars("Elf", 1, 1));
    s.eff(replaced_by_an_arrival(2, P0, 10, "Grumgully, the Generous"));
    s.step(vec![
        Event::destroy(10),
        Event::enter(11, Zone::Graveyard, P0),
    ]);
    s.step(vec![Event::enter(12, Zone::Graveyard, P0)]);
    let out = s.run();
    assert_eq!(moved(&out), vec![vec![10, 11, 21], vec![12]]);
    assert_eq!(plus_one(&out, 11), 0);
    assert_eq!(plus_one(&out, 12), 1);

    // The same where Grumgully arrives as the cost of the entering creature is paid,
    // before it enters: it wasn't there as the event was proposed.
    let mut s = S::new(2);
    grumgully(&mut s, 1, 21, P0, Zone::Hand);
    s.creature(10, P0, "Bear", 2, 2);
    s.eff(replaced_by_an_arrival(2, P0, 10, "Grumgully, the Generous"));
    s.add(
        11,
        P0,
        Zone::Stack,
        creature_chars("Thunder-Thrash Elder", 1, 1),
    );
    s.eff(devour(3, 11, 3));
    s.step(vec![Event::resolve_permanent(11, P0)]);
    s.script(vec![Answer::Indices(vec![0])]);
    let out = s.run();
    assert_eq!(moved(&out), vec![vec![10, 21], vec![11]]);
    assert_eq!(plus_one(&out, 11), 3);
}

#[test]
fn a_restriction_applies_to_the_whole_step_too() {
    cr!("614.17", "614.4", "614.12");
    // Solemnity's "Counters can't be put on artifacts, creatures, enchantments, or lands",
    // leaving with Grumgully and the opponent's creature: Kalitas's Zombie gets no counter.
    for solemnity_there in [true, false] {
        let mut s = S::new(2);
        kalitas(&mut s, 1, 20, P0);
        grumgully(&mut s, 2, 21, P0, Zone::Battlefield);
        s.creature(10, P1, "Their Bear", 2, 2);
        let mut dying = vec![Event::destroy(10), Event::destroy(21)];
        if solemnity_there {
            s.bf(22, P1, chars("Solemnity", &[Enchantment]));
            dying.push(Event::destroy(22));
        }
        s.restrict(Restriction {
            id: 9,
            name: "Solemnity".into(),
            source: Some(22),
            controller: P1,
            origin: Origin::Static {
                self_only: false,
                zones: vec![Zone::Battlefield],
            },
            pattern: Pattern::counters(
                RecipientFilter::object(ObjFilter::any().types(&[
                    Artifact,
                    Creature,
                    Enchantment,
                    Land,
                ])),
                None,
            ),
        });
        s.step(dying);
        let out = s.run();
        assert_eq!(plus_one(&out, zombie(&out).id), u32::from(!solemnity_there));
    }
}

#[test]
fn permanents_entering_together_whether_or_not_one_pays() {
    cr!("614.12a", "614.13", "614.6");
    // Breeding Pool's life, Heart of Yavimaya's Forest and a devoured creature: what is
    // paid comes first, then all the permanents enter together.
    let mut s = S::new(2);
    breeding_pool(&mut s, 1, 10, P0, Zone::Graveyard);
    heart_of_yavimaya(&mut s, 2, 11, P0, Zone::Graveyard);
    s.add(
        12,
        P0,
        Zone::Graveyard,
        creature_chars("Thunder-Thrash Elder", 1, 1),
    );
    s.eff(devour(3, 12, 3));
    s.add(13, P0, Zone::Graveyard, creature_chars("Elf", 1, 1));
    s.add(14, P1, Zone::Graveyard, creature_chars("Their Elf", 1, 1));
    forest(&mut s, 20, P0);
    s.creature(21, P0, "Bear", 2, 2);
    s.step(
        [(14, P1), (10, P0), (11, P0), (12, P0), (13, P0)]
            .map(|(o, p)| Event::enter(o, Zone::Graveyard, p))
            .to_vec(),
    );
    s.script(vec![yes(), Answer::Indices(vec![0])]);
    let out = s.run();
    assert_eq!(moved(&out), vec![vec![20, 21], vec![10, 11, 12, 13, 14]]);
    assert_eq!(life(&out, P0), 18);
    assert!(out.groups[0].contains(&Event::PayLife {
        player: P0,
        amount: 2
    }));
    assert!(!out.state.obj(10).unwrap().tapped);
    assert_eq!(plus_one(&out, 12), 3);
}

/// "If you would gain life, draw that many cards instead" (616.2's example).
fn gain_is_draw(s: &mut S, eff: EffectId, id: ObjectId) {
    s.bf(id, P0, chars("Life to Cards", &[Enchantment]));
    s.eff(Effect::static_ability(
        eff,
        id,
        P0,
        Pattern::GainLife {
            player: PlayerRel::You,
        },
        Action::ReplaceWith {
            events: vec![
                Template::PutCounters {
                    on: RecipientExpr::Player(PlayerExpr::You),
                    counter: "energy".into(),
                    amount: AmountExpr::Fixed(1),
                },
                Template::Draw {
                    player: PlayerExpr::You,
                    count: AmountExpr::EventAmount,
                },
                Template::PutCounters {
                    on: RecipientExpr::Player(PlayerExpr::You),
                    counter: "experience".into(),
                    amount: AmountExpr::Fixed(1),
                },
            ],
        },
    ));
}

/// "If you would draw a card, gain 5 life instead", as a static ability of `id`.
fn draw_is_gain(s: &mut S, eff: EffectId, id: ObjectId, zone: Zone) {
    s.add(id, P0, zone, chars("Cards to Life", &[Enchantment]));
    s.eff(Effect::static_ability(
        eff,
        id,
        P0,
        Pattern::Draw {
            player: PlayerRel::You,
            except_first_in_own_draw_step: false,
        },
        Action::ReplaceWith {
            events: vec![Template::GainLife {
                player: PlayerExpr::You,
                amount: AmountExpr::Fixed(5),
            }],
        },
    ));
}

#[test]
fn draws_that_replace_an_event_come_after_the_step() {
    cr!("121.7", "121.2", "614.6");
    // P0 would gain 2 life as creature 10 dies: the parts not replaced (10 dying) and what
    // else replaces the gain first, then the draws one at a time, then what the effect has
    // follow them.
    let mut s = S::new(2);
    gain_is_draw(&mut s, 1, 20);
    s.library(P0, 100, 3);
    s.creature(10, P0, "Bear", 2, 2);
    s.step(vec![
        Event::GainLife {
            player: P0,
            amount: 2,
            source: None,
        },
        Event::destroy(10),
    ]);
    let out = s.run();
    let energy = |k: &str| Event::PutCounters {
        target: Target::Player(P0),
        counter: k.into(),
        amount: 1,
        by_effect: true,
        by: Some(P0),
        parts: vec![],
    };
    assert_eq!(out.groups.len(), 4);
    assert_eq!(out.groups[0], vec![energy("energy"), Event::destroy(10)]);
    assert_eq!(out.groups[1], vec![Event::draw(P0, 1)]);
    assert_eq!(out.groups[2], vec![Event::draw(P0, 1)]);
    assert_eq!(out.groups[3], vec![energy("experience")]);
    assert_eq!(life(&out, P0), 20);
}

#[test]
fn the_effects_that_exist_after_the_step_apply_to_the_draws_that_follow_it() {
    cr!("121.7", "614.4", "616.2");
    // The effect that replaces draws leaves in the step: it's gone as the draw happens.
    let gain = Event::GainLife {
        player: P0,
        amount: 1,
        source: None,
    };
    let mut s = S::new(2);
    gain_is_draw(&mut s, 1, 20);
    draw_is_gain(&mut s, 2, 21, Zone::Battlefield);
    s.library(P0, 100, 3);
    s.step(vec![gain.clone(), Event::destroy(21)]);
    let out = s.run();
    assert_eq!(out.applied(), vec![1]);
    assert_eq!(zone_of(&out, 100), Zone::Hand);
    // It arrives in the step: it applies to the draw. (The 5 life is the draw replaced: the
    // first effect had its opportunity on it, 614.5.)
    let mut s = S::new(2);
    gain_is_draw(&mut s, 1, 20);
    draw_is_gain(&mut s, 2, 21, Zone::Hand);
    s.library(P0, 100, 3);
    s.step(vec![gain, Event::enter(21, Zone::Hand, P0)]);
    let out = s.run();
    assert_eq!(out.applied(), vec![1, 2]);
    assert_eq!(life(&out, P0), 25);
}

#[test]
fn then_comes_after_everything_that_enters_in_the_step() {
    cr!("614.6", "614.1a");
    ruling!("Land Equilibrium", "they may sacrifice that same land");
    // Land Equilibrium: "that player instead puts that land onto the battlefield then
    // sacrifices a land of their choice". Two lands P1 puts onto the battlefield at once
    // enter together, then a land is sacrificed for each, one of them possibly.
    let mut s = S::new(2);
    land_equilibrium(&mut s, 1, 20, P0);
    for id in [10, 11] {
        s.add(id, P1, Zone::Graveyard, chars("Land", &[Land]));
    }
    s.step(vec![
        Event::enter(10, Zone::Graveyard, P1),
        Event::enter(11, Zone::Graveyard, P1),
    ]);
    let out = s.run();
    assert_eq!(moved(&out), vec![vec![10, 11], vec![10], vec![11]]);
}

/// "If you would gain life, [source] deals that much damage to you instead."
fn gain_is_damage(eff: EffectId, source: ObjectId) -> Effect {
    Effect::resolved(
        eff,
        Some(source),
        P0,
        Pattern::GainLife {
            player: PlayerRel::You,
        },
        Action::ReplaceWith {
            events: vec![Template::Damage {
                source: ObjExpr::Source,
                to: RecipientExpr::Player(PlayerExpr::You),
                amount: AmountExpr::EventAmount,
            }],
        },
    )
}

#[test]
fn damage_that_replaces_an_event_is_dealt_in_the_step() {
    cr!("614.6", "120.4c", "120.3a", "615.7", "615.8");
    // P0 would gain 3 life as a creature deals them 2 damage; the gain is 3 damage instead,
    // so 5 damage is dealt at once: one loss of 5 life, in one group.
    let scenario = |extra: Option<Effect>| {
        let mut s = S::new(2);
        s.creature(20, P1, "Source", 2, 2);
        s.creature(21, P1, "Attacker", 2, 2);
        s.eff(gain_is_damage(1, 20));
        s.input.effects.extend(extra);
        s.step(vec![
            Event::GainLife {
                player: P0,
                amount: 3,
                source: None,
            },
            Event::damage(21, Target::Player(P0), 2),
        ]);
        s.run()
    };
    let out = scenario(None);
    assert_eq!(out.groups.len(), 1);
    assert_eq!(life(&out, P0), 15);
    assert!(out.groups[0].contains(&Event::LoseLife {
        player: P0,
        amount: 5,
        from_damage: true
    }));
    // A shield is shared by the damage dealt at the same time (615.7) ...
    let out = scenario(Some(prevent_next(2, P0, Target::Player(P0), 4)));
    assert_eq!(life(&out, P0), 19);
    assert_eq!(out.effects[1].shield, Some(0));
    assert_eq!(out.prevented.len(), 1);
    assert_eq!(out.prevented[0].amount, 4);
    // ... and "the next time" is all of it (615.8), then used up.
    let next = Effect::resolved(
        2,
        None,
        P0,
        Pattern::damage(ObjFilter::any(), RecipientFilter::player(PlayerRel::You)),
        Action::Prevent {
            amount: PreventAmount::All,
            then: vec![],
        },
    )
    .once();
    let out = scenario(Some(next));
    assert_eq!(life(&out, P0), 20);
    assert_eq!(out.effects[1].uses, Some(0));
    assert_eq!(out.prevented.len(), 1);
}

#[test]
fn damage_to_a_creature_sacrificed_as_another_enters_is_dealt() {
    cr!("614.13", "120.3e", "400.7");
    // Creature 11 is dealt 3 damage as the Elder enters and devours it: it was there as
    // the event was proposed, so the damage is dealt to it, and the card in the graveyard
    // is a new object without it.
    let mut s = S::new(2);
    s.creature(11, P0, "Bear", 2, 2);
    s.creature(12, P1, "Shooter", 2, 2);
    s.obj(12).chars.keywords.push("lifelink".into());
    s.add(
        10,
        P0,
        Zone::Stack,
        creature_chars("Thunder-Thrash Elder", 1, 1),
    );
    s.eff(devour(1, 10, 3));
    s.step(vec![
        Event::damage(12, Target::Object(11), 3),
        Event::resolve_permanent(10, P0),
    ]);
    s.script(vec![Answer::Indices(vec![0])]);
    let out = s.run();
    assert_eq!(damage_dealt(&out), vec![(12, Target::Object(11), 3)]);
    assert_eq!(life(&out, P1), 23);
    let bear = out.state.obj(11).unwrap();
    assert_eq!((bear.zone, bear.damage), (Zone::Graveyard, 0));
}

#[test]
fn what_replaces_draws_of_several_players_isnt_simultaneous() {
    cr!("121.2", "121.2c", "104.1");
    // Each player draws a card, both with an empty library and "If you would draw a card
    // while your library has no cards in it, you win the game instead": the active player's
    // draw comes first, and that ends the game.
    let mut s = S::new(2);
    s.input.state.active_player = P1;
    for (eff, id, p) in [(1, 20, P0), (2, 21, P1)] {
        s.creature(id, p, "Laboratory Maniac", 2, 2);
        s.eff(
            Effect::static_ability(
                eff,
                id,
                p,
                Pattern::Draw {
                    player: PlayerRel::You,
                    except_first_in_own_draw_step: false,
                },
                Action::ReplaceWith {
                    events: vec![Template::WinGame {
                        player: PlayerExpr::You,
                    }],
                },
            )
            .when(Condition::YourLibraryEmpty),
        );
    }
    s.step(vec![Event::draw(P0, 1), Event::draw(P1, 1)]);
    let out = s.run();
    assert!(out.state.player(P1).unwrap().won);
    assert!(!out.state.player(P0).unwrap().won);
}

/// Ashiok, Wicked Manipulator: "If you would pay life while your library has at least that
/// many cards in it, exile that many cards from the top of your library instead."
#[test]
fn payments_made_together_exile_different_cards() {
    cr!("614.13", "614.12a", "614.6");
    // Neither Breeding Pool enters from the library, so 614.13b has no part in this: each
    // payment, chosen before the lands enter, is replaced by exiling two cards, and no card
    // is exiled for both.
    for (cards, life_left) in [(4, 20), (3, 18)] {
        let mut s = S::new(2);
        breeding_pool(&mut s, 1, 10, P0, Zone::Hand);
        breeding_pool(&mut s, 2, 11, P0, Zone::Hand);
        let library = s.library(P0, 100, cards);
        s.bf(20, P0, chars("Ashiok, Wicked Manipulator", &[Planeswalker]));
        s.eff(
            Effect::static_ability(
                3,
                20,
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
        s.step(vec![
            Event::enter(10, Zone::Hand, P0),
            Event::enter(11, Zone::Hand, P0),
        ]);
        s.script(vec![yes(), yes()]);
        let out = s.run();
        // With three cards, only one payment finds two of them.
        let exiled = library
            .iter()
            .filter(|c| zone_of(&out, **c) == Zone::Exile)
            .count();
        assert_eq!(exiled as u32, cards / 2 * 2);
        assert_eq!(life(&out, P0), life_left);
        for id in [10, 11] {
            assert!(!out.state.obj(id).unwrap().tapped);
        }
    }
}

#[test]
fn an_object_moved_twice_in_the_step_moves_once_and_is_replaced_once() {
    cr!("400.6", "614.7", "702.89a");
    ruling!(
        "Hyena Umbra",
        "will destroy the Aura in two different ways at the same time, but the result is the same as destroying it once"
    );
    // The enchanted creature and the Umbra are destroyed together, with an effect "If an
    // enchantment would be put into a graveyard, exile it and create a token instead": one
    // token.
    let mut s = S::new(2);
    s.creature(10, P0, "Bear", 2, 2);
    umbra(&mut s, 1, 30, P0, 10);
    s.eff(Effect::resolved(
        2,
        None,
        P0,
        Pattern::to_graveyard(ObjFilter::typed(Enchantment)),
        Action::ReplaceWith {
            events: vec![
                Template::MoveEventObject { to: Zone::Exile },
                Template::CreateTokens {
                    controller: PlayerExpr::You,
                    count: AmountExpr::Fixed(1),
                    token: TokenSpec {
                        chars: creature_chars("Token", 1, 1),
                        ..Default::default()
                    },
                },
            ],
        },
    ));
    s.step(vec![Event::destroy(10), Event::destroy(30)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(zone_of(&out, 30), Zone::Exile);
    assert_eq!(out.state.objects.iter().filter(|o| o.token).count(), 1);
    assert_eq!(out.applied(), vec![1, 2]);
}

#[test]
fn a_cost_replaced_by_draws_is_finished_before_the_permanent_enters() {
    cr!("614.12a", "121.7", "616.1f");
    // "If you would pay life, draw that many cards instead": Breeding Pool's payment is two
    // draws, which come before it enters (with the permanent entering with it): this
    // reference's own reading of 121.7, README reading 3.
    let mut s = S::new(2);
    breeding_pool(&mut s, 1, 10, P0, Zone::Hand);
    s.add(11, P0, Zone::Hand, creature_chars("Elf", 1, 1));
    s.library(P0, 100, 3);
    s.eff(Effect::resolved(
        2,
        None,
        P0,
        Pattern::PayLife {
            player: PlayerRel::You,
        },
        Action::ReplaceWith {
            events: vec![Template::Draw {
                player: PlayerExpr::You,
                count: AmountExpr::EventAmount,
            }],
        },
    ));
    s.step(vec![
        Event::enter(11, Zone::Hand, P0),
        Event::enter(10, Zone::Hand, P0),
    ]);
    s.script(vec![yes()]);
    let out = s.run();
    assert_eq!(out.groups.len(), 3);
    assert_eq!(
        out.groups[..2],
        [[Event::draw(P0, 1)], [Event::draw(P0, 1)]]
    );
    assert_eq!(moved(&out)[2], vec![10, 11]);
    assert!(!out.state.obj(10).unwrap().tapped);
    assert_eq!(life(&out, P0), 20);
}

/// The Darkness Crystal: "If a nontoken creature an opponent controls would die, instead
/// exile it and you gain 2 life." Nefarious Lich: "If you would gain life, draw that many
/// cards instead."
pub fn darkness_crystal_and_nefarious_lich(
    s: &mut S,
    effs: [EffectId; 2],
    ids: [ObjectId; 2],
    you: PlayerId,
) {
    s.bf(ids[0], you, chars("The Darkness Crystal", &[Artifact]));
    s.eff(Effect::static_ability(
        effs[0],
        ids[0],
        you,
        Pattern::dies(
            ObjFilter::typed(Creature)
                .token(false)
                .controlled_by(PlayerRel::Opponent),
        ),
        Action::ReplaceWith {
            events: vec![
                Template::MoveEventObject { to: Zone::Exile },
                Template::GainLife {
                    player: PlayerExpr::You,
                    amount: AmountExpr::Fixed(2),
                },
            ],
        },
    ));
    s.bf(ids[1], you, chars("Nefarious Lich", &[Enchantment]));
    s.eff(Effect::static_ability(
        effs[1],
        ids[1],
        you,
        Pattern::GainLife {
            player: PlayerRel::You,
        },
        Action::ReplaceWith {
            events: vec![Template::Draw {
                player: PlayerExpr::You,
                count: AmountExpr::EventAmount,
            }],
        },
    ));
}

#[test]
fn draws_that_follow_a_cost_see_the_effects_the_cost_left() {
    cr!("614.4", "121.7", "614.13", "616.2");
    ruling!(
        "Nefarious Lich",
        "using the Lich to turn the original life gain into card drawing"
    );
    // P0's Thunder-Thrash Elder devours creatures. P1's Darkness Crystal exiles each and has
    // P1 gain 2 life, which P1's Nefarious Lich makes two draws. The parts not replaced (the
    // exile) occur first, then the draws one at a time (121.7). If P0's Notion Thief is
    // devoured, it isn't there any more as P1 would draw, so its effect doesn't exist before
    // that event (614.4), though it did as the Elder would enter. If it stays, it applies.
    let (thief, bear) = (21, 22);
    for (devoured, drawer, n) in [(vec![0], P1, 2), (vec![0, 1], P1, 4), (vec![1], P0, 2)] {
        let mut s = S::new(2);
        s.add(
            10,
            P0,
            Zone::Stack,
            creature_chars("Thunder-Thrash Elder", 1, 1),
        );
        s.eff(devour(1, 10, 3));
        notion_thief(&mut s, 2, thief, P0);
        s.creature(bear, P0, "Bear", 2, 2);
        darkness_crystal_and_nefarious_lich(&mut s, [3, 4], [30, 31], P1);
        s.library(P0, 100, 5);
        s.library(P1, 200, 5);
        s.step(vec![Event::resolve_permanent(10, P0)]);
        s.script(vec![Answer::Indices(devoured.clone())]);
        let out = s.run();
        let gone: Vec<ObjectId> = devoured.iter().map(|i| [thief, bear][*i]).collect();
        // Exiled together, then the draws.
        assert_eq!(moved(&out)[0], gone);
        for id in &gone {
            assert_eq!(zone_of(&out, *id), Zone::Exile);
        }
        let draws: Vec<&Event> = out
            .events()
            .into_iter()
            .filter(|e| matches!(e, Event::Draw { .. }))
            .collect();
        assert_eq!(draws, vec![&Event::draw(drawer, 1); n], "{devoured:?}");
        assert_eq!(out.applied().contains(&2), drawer == P0, "{devoured:?}");
        assert_eq!(life(&out, P1), 20);
        assert_eq!(plus_one(&out, 10), 3 * gone.len() as u32);
    }
}

#[test]
fn creatures_sacrificed_for_two_devour_abilities_leave_in_the_same_step() {
    cr!("614.4", "614.13", "616.1f");
    ruling!(
        "Rhythm of the Wild",
        "If Rhythm of the Wild leaves the battlefield at the same time that a nontoken creature enters the battlefield (most likely because that creature has a replacement effect, such as that of Rescuer Sphinx)"
    );
    // README reading 12: nothing is done until how the Elder enters has been worked out, so
    // what Thunder-Thrash Elder devours with devour 3 and with devour 5 (Jund) leaves in one
    // step, and Samurai of the Pale Curtain ("If a permanent would be put into a graveyard,
    // exile it instead."), devoured first, still applies to the Bear.
    let mut s = S::new(2);
    s.add(
        10,
        P0,
        Zone::Stack,
        creature_chars("Thunder-Thrash Elder", 1, 1),
    );
    s.eff(devour(1, 10, 3));
    s.eff(devour(2, 10, 5));
    s.creature(21, P0, "Samurai of the Pale Curtain", 2, 2);
    s.eff(Effect::static_ability(
        3,
        21,
        P0,
        Pattern::ZoneChange {
            object: ObjFilter::any(),
            from: vec![Zone::Battlefield],
            to: vec![Zone::Graveyard],
            causes: vec![],
            by: None,
            object_in_from_zone: false,
        },
        Action::ChangeDestination {
            to: Zone::Exile,
            counters: Default::default(),
        },
    ));
    s.creature(22, P0, "Bear", 2, 2);
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![
        pick_effect(1),
        Answer::Indices(vec![0]),
        Answer::Indices(vec![0]),
    ]);
    let out = s.run();
    assert_eq!(plus_one(&out, 10), 8);
    assert_eq!(zone_of(&out, 21), Zone::Exile);
    assert_eq!(zone_of(&out, 22), Zone::Exile);
}

#[test]
fn damage_that_replaces_a_result_of_damage_doesnt_restart_the_effect() {
    cr!("614.5", "120.3a");
    // "If you would lose life, [20] deals that much damage to you instead": it applies to
    // the loss of life the damage results in, and gets no second opportunity on the loss
    // the damage it causes results in.
    let mut s = S::new(2);
    s.creature(20, P1, "Source", 2, 2);
    s.eff(Effect::resolved(
        1,
        Some(20),
        P0,
        Pattern::LoseLife {
            player: PlayerRel::You,
            from_damage: None,
        },
        Action::ReplaceWith {
            events: vec![Template::Damage {
                source: ObjExpr::Source,
                to: RecipientExpr::Player(PlayerExpr::You),
                amount: AmountExpr::EventAmount,
            }],
        },
    ));
    s.step(vec![Event::damage(20, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(out.applied(), vec![1]);
    assert_eq!(life(&out, P0), 17);
    assert_eq!(out.groups.len(), 1);
}

/// Dralnu, Lich Lord: "If damage would be dealt to Dralnu, sacrifice that many permanents
/// instead.", for damage of 1, but applied to each source's damage as "If a source would deal
/// damage to Dralnu" would be (her own wording is applied once to all of it: README reading 32,
/// `that_many::dralnu_dealt_damage_by_two_sources_at_once`), to have two instructions to
/// sacrifice in one step.
fn dralnu(s: &mut S, eff: EffectId, id: ObjectId) {
    s.creature(id, P0, "Dralnu, Lich Lord", 3, 3);
    s.eff(
        Effect::self_ability(
            eff,
            id,
            P0,
            Pattern::damage(ObjFilter::any(), RecipientFilter::object(ObjFilter::this())),
            Action::ReplaceWith {
                events: vec![Template::Sacrifice {
                    player: PlayerExpr::You,
                    filter: ObjFilter::any(),
                    count: Some(1),
                }],
            },
        )
        .once_for(true, false),
    );
}

#[test]
fn two_sacrifices_in_a_step_take_two_permanents() {
    cr!("701.21a", "400.6", "609.3");
    ruling!(
        "Dralnu, Lich Lord",
        "Dralnu may be one of the permanents you sacrifice while applying its replacement effect."
    );
    ruling!(
        "Dralnu, Lich Lord",
        "If Dralnu would be dealt more damage than the number of permanents you control, instead you sacrifice all permanents you control."
    );
    // Two sources deal 1 damage each: P0 sacrifices a permanent for each, and the
    // one chosen for the first can't be sacrificed again for the second.
    for others in [vec![21, 22], vec![21], vec![]] {
        let mut s = S::new(2);
        dralnu(&mut s, 1, 20);
        for id in &others {
            s.bf(*id, P0, chars("Relic", &[Artifact]));
        }
        for id in [30, 31] {
            s.creature(id, P1, "Pinger", 1, 1);
        }
        s.step(vec![
            Event::damage(30, Target::Object(20), 1),
            Event::damage(31, Target::Object(20), 1),
        ]);
        s.script(vec![pick(0), pick(0)]);
        let out = s.run();
        let gone = moved(&out).concat();
        match others.len() {
            0 => assert_eq!(gone, vec![20]),
            _ => assert_eq!(gone, vec![20, 21]),
        }
        if others.len() == 2 {
            let left: Vec<OptionValue> = [21, 22].map(OptionValue::Object).to_vec();
            assert_eq!(out.decisions[1].options, left);
        }
        assert!(damage_dealt(&out).is_empty());
        assert_eq!(out.groups.len(), 1);
    }
}

#[test]
fn two_discards_in_a_step_take_two_cards() {
    cr!("400.6", "701.9a", "609.3");
    let discard = || Event::Discard {
        player: P0,
        filter: ObjFilter::any(),
        count: 1,
    };
    let mut s = S::new(2);
    for id in [10, 11, 12] {
        s.add(id, P0, Zone::Hand, chars("Card", &[Sorcery]));
    }
    s.step(vec![discard(), discard()]);
    s.script(vec![pick(0), pick(0)]);
    let out = s.run();
    assert_eq!(moved(&out), vec![vec![10, 11]]);
}

#[test]
fn thalia_dying_taps_the_zombie_kalitas_creates_for_her() {
    cr!("614.4", "614.6", "614.12");
    // One event: Kalitas replaces Thalia's death with her exile and a Zombie, and "Creatures
    // and nonbasic lands your opponents control enter tapped" applies to the Zombie (README
    // reading 3: the Rules NetRep's answer).
    let mut s = S::new(2);
    kalitas(&mut s, 1, 20, P0);
    s.creature(10, P1, "Thalia, Heretic Cathar", 3, 2);
    s.eff(Effect::static_ability(
        2,
        10,
        P1,
        Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
        Action::EnterTapped { tapped: true },
    ));
    s.step(vec![Event::destroy(10)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    assert!(zombie(&out).tapped);
}

#[test]
fn a_choice_for_one_entering_permanent_doesnt_see_what_another_will_cost() {
    cr!("614.12a", "614.12");
    // README reading 15: Clone, entering with Thunder-Thrash Elder, can copy the creature the
    // Elder devours, whichever effect is applied first.
    for elder_first in [true, false] {
        let mut s = S::new(2);
        s.add(
            10,
            P0,
            Zone::Hand,
            creature_chars("Thunder-Thrash Elder", 1, 1),
        );
        s.eff(devour(1, 10, 3));
        s.add(11, P0, Zone::Hand, creature_chars("Clone", 0, 0));
        s.eff(Effect::self_ability(
            2,
            11,
            P0,
            Pattern::enters(ObjFilter::this()),
            Action::EnterAsCopy {
                of: ObjFilter::typed(Creature),
                optional: true,
                add_types: vec![],
                tapped: false,
            },
        ));
        s.creature(20, P0, "Bear", 2, 2);
        let mut step = vec![
            Event::enter(10, Zone::Hand, P0),
            Event::enter(11, Zone::Hand, P0),
        ];
        let mut answers = vec![pick_object(20), pick_object(20)];
        if !elder_first {
            step.reverse();
            answers.reverse();
        }
        s.step(step);
        s.script(answers);
        let out = s.run();
        assert_eq!(zone_of(&out, 20), Zone::Graveyard);
        assert_eq!(plus_one(&out, 10), 3);
        assert_eq!(out.state.obj(11).unwrap().chars.name, "Bear");
    }
}

#[test]
fn lakeside_shack_doesnt_see_the_life_paid_for_a_breeding_pool_entering_with_it() {
    cr!("614.12a", "614.12");
    ruling!(
        "Lakeside Shack",
        "the Lakeside Shack will enter tapped whether or not you choose to pay life as Breeding Pool enters."
    );
    // "This land enters tapped unless a player has 13 or less life.", at 14 life.
    for pay in [true, false] {
        for pool_first in [true, false] {
            let mut s = S::new(2);
            s.player(P0).life = 14;
            breeding_pool(&mut s, 1, 10, P0, Zone::Library);
            s.add(11, P0, Zone::Library, chars("Lakeside Shack", &[Land]));
            s.eff(
                Effect::self_ability(
                    2,
                    11,
                    P0,
                    Pattern::enters(ObjFilter::this()),
                    Action::EnterTapped { tapped: true },
                )
                .when(Condition::Not {
                    condition: Box::new(Condition::APlayerHasLifeAtMost { life: 13 }),
                }),
            );
            let mut step = vec![
                Event::enter(10, Zone::Library, P0),
                Event::enter(11, Zone::Library, P0),
            ];
            if !pool_first {
                step.reverse();
            }
            s.step(step);
            // Played after them, a second Shack sees the life paid.
            s.add(12, P0, Zone::Hand, chars("Lakeside Shack", &[Land]));
            s.eff(
                Effect::self_ability(
                    3,
                    12,
                    P0,
                    Pattern::enters(ObjFilter::this()),
                    Action::EnterTapped { tapped: true },
                )
                .when(Condition::Not {
                    condition: Box::new(Condition::APlayerHasLifeAtMost { life: 13 }),
                }),
            );
            s.step(vec![Event::enter(12, Zone::Hand, P0)]);
            s.script(vec![if pay { yes() } else { no() }]);
            let out = s.run();
            assert_eq!(life(&out, P0), if pay { 12 } else { 14 });
            assert!(out.state.obj(11).unwrap().tapped);
            assert_eq!(out.state.obj(12).unwrap().tapped, !pay);
        }
    }
}
