//! Who controls an object as a control effect ends because its player leaves the game (CR
//! 800.4a, 800.4c), and who makes the choices of a player who left (800.4f-h). README reading
//! 31.

use crate::common::*;

const P3: PlayerId = 3;

fn lose(player: PlayerId) -> Event {
    Event::LoseGame { player }
}

/// An effect of a resolved spell or ability ("Gain control of target creature").
fn gives(player: PlayerId) -> ControlEffect {
    ControlEffect {
        player: Some(player),
        source: None,
    }
}

/// "You control enchanted creature" (Mind Control): a static ability of `source`.
fn aura(source: ObjectId) -> ControlEffect {
    ControlEffect {
        player: None,
        source: Some(source),
    }
}

/// Creature `id` of `owner`, with these effects giving control of it, oldest first.
fn controlled(s: &mut S, id: ObjectId, owner: PlayerId, effects: Vec<ControlEffect>, by: PlayerId) {
    s.creature(id, by, "Griffin", 3, 3);
    let o = s.obj(id);
    o.owner = owner;
    o.control_effect = !effects.is_empty();
    o.control_effects = effects;
}

fn state(out: &Outcome, id: ObjectId) -> (Zone, Option<PlayerId>, usize) {
    let o = out.state.obj(id).unwrap();
    assert_eq!(o.control_effect, !o.control_effects.is_empty());
    (o.zone, o.controller, o.control_effects.len())
}

const BF: Zone = Zone::Battlefield;

#[test]
fn an_earlier_or_later_control_effect_still_applies() {
    cr!("800.4a", "800.4c", "110.2");
    // P3's creature; effects of these players give control of it, the last one's player
    // controls it. P0 leaves.
    for (effects, after, left) in [
        (vec![P0], P3, 0),
        (vec![P1, P0], P1, 1),
        (vec![P0, P1], P1, 1),
        (vec![P1, P2, P0], P2, 2),
        (vec![P2, P0, P1, P0], P1, 2),
        (vec![P0, P0], P3, 0),
        (vec![P1, P3, P0], P3, 2),
    ] {
        let mut s = S::new(4);
        let by = *effects.last().unwrap();
        let list = effects.iter().map(|p| gives(*p)).collect();
        controlled(&mut s, 10, P3, list, by);
        s.step(vec![lose(P0)]);
        let out = s.run();
        assert_eq!(state(&out, 10), (BF, Some(after), left), "{effects:?}");
        assert_eq!(out.groups.len(), 1);
    }
}

#[test]
fn players_leaving_one_after_another() {
    cr!("800.4a", "800.4c", "104.5");
    // P3's creature entered under P2's control (Bribery); effects of P1 and then P0. As P0
    // leaves it's P1's. Then P1 leaves: P2's by default. If P2 left before, it is exiled as
    // the last effect ends (800.4c), and not before that.
    for order in [[P0, P1, P2], [P2, P0, P1], [P2, P1, P0], [P1, P2, P0]] {
        let mut s = S::new(5);
        controlled(&mut s, 10, P3, vec![gives(P1), gives(P0)], P0);
        s.obj(10).default_controller = Some(P2);
        for n in 1..=3 {
            s.input.steps = order[..n].iter().map(|p| vec![lose(*p)]).collect();
            let out = s.run();
            let gone = &order[..n];
            let (zone, controller, _) = state(&out, 10);
            let expected = [P0, P1, P2].into_iter().find(|p| !gone.contains(p));
            match expected {
                Some(p) => assert_eq!((zone, controller), (BF, Some(p)), "{gone:?}"),
                None => assert_eq!(zone, Zone::Exile, "{gone:?}"),
            }
        }
    }
    // Leaving all at once is the same.
    let mut s = S::new(5);
    controlled(&mut s, 10, P3, vec![gives(P1), gives(P0)], P0);
    s.obj(10).default_controller = Some(P2);
    s.step(vec![lose(P0), lose(P1), lose(P2)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    // Its owner leaving takes it along, whoever controls it (Mind Control's example).
    let mut s = S::new(5);
    controlled(&mut s, 10, P3, vec![gives(P1)], P1);
    s.step(vec![lose(P3)]);
    assert_eq!(state(&s.run(), 10), (Zone::Outside, None, 0));
}

#[test]
fn control_effect_without_the_list_is_the_default_controllers() {
    cr!("800.4a", "800.4c", "110.2");
    // Only "an effect gives control" is said, and who controls the permanent by default.
    for (default, p2_left, zone, controller) in [
        (None, false, BF, Some(P3)),
        (Some(P2), false, BF, Some(P2)),
        (Some(P2), true, Zone::Exile, None),
    ] {
        let mut s = S::new(4);
        s.creature(10, P0, "Griffin", 3, 3);
        let o = s.obj(10);
        o.owner = P3;
        o.control_effect = true;
        o.default_controller = default;
        s.player(P2).left_game = p2_left;
        s.step(vec![lose(P0)]);
        assert_eq!(state(&s.run(), 10), (zone, controller, 0));
    }
}

#[test]
fn a_control_effect_ends_with_its_source() {
    cr!("800.4a", "800.4c", "611.3a");
    // P0's Mind Control (20) on P1's Assault Griffin (10). It leaves with P0, or is destroyed.
    for destroyed in [false, true] {
        let mut s = S::new(3);
        s.bf(20, P0, chars("Mind Control", &[Enchantment]));
        controlled(&mut s, 10, P1, vec![aura(20)], P0);
        s.step(vec![if destroyed {
            Event::destroy(20)
        } else {
            lose(P0)
        }]);
        let out = s.run();
        assert_eq!(state(&out, 10), (BF, Some(P1), 0));
    }
    // The Griffin entered under P2's control, who has left: as the Mind Control is
    // destroyed, it is exiled, after the step.
    let mut s = S::new(4);
    s.bf(20, P0, chars("Mind Control", &[Enchantment]));
    controlled(&mut s, 10, P1, vec![aura(20)], P0);
    s.obj(10).default_controller = Some(P2);
    s.player(P2).left_game = true;
    s.step(vec![Event::destroy(20)]);
    let out = s.run();
    assert_eq!(state(&out, 10), (Zone::Exile, None, 0));
    assert_eq!(out.groups.len(), 2);
}

#[test]
fn a_static_abilitys_effect_follows_its_controller() {
    cr!("109.5", "611.3a", "800.4a");
    // P0 controls P1's Mind Control (20), which is on P2's Griffin (10), and leaves. If an
    // effect gave P0 control of the Aura, it's P1's again, and so is the Griffin; if the Aura
    // was P0's by default, it is exiled and the Griffin is P2's.
    for by_effect in [true, false] {
        for aura_first in [true, false] {
            let mut s = S::new(4);
            let mind_control = |s: &mut S| {
                s.bf(20, P0, chars("Mind Control", &[Enchantment]));
                s.obj(20).owner = P1;
                if by_effect {
                    s.obj(20).control_effects = vec![gives(P0)];
                    s.obj(20).control_effect = true;
                }
            };
            if aura_first {
                mind_control(&mut s);
            }
            controlled(&mut s, 10, P2, vec![aura(20)], P0);
            if !aura_first {
                mind_control(&mut s);
            }
            s.step(vec![lose(P0)]);
            let out = s.run();
            if by_effect {
                assert_eq!(state(&out, 20), (BF, Some(P1), 0));
                assert_eq!(state(&out, 10), (BF, Some(P1), 1));
            } else {
                assert_eq!(zone_of(&out, 20), Zone::Exile);
                assert_eq!(state(&out, 10), (BF, Some(P2), 0));
            }
        }
    }
}

#[test]
fn exiling_a_source_ends_its_effects() {
    cr!("800.4a", "800.4c");
    // P0 leaves; P1's creature 20, P0's by default, is exiled. It gave P2 control of P1's
    // creature 10 for as long as it remained on the battlefield.
    let mut s = S::new(4);
    controlled(&mut s, 20, P1, vec![], P0);
    let while_20_remains = ControlEffect {
        player: Some(P2),
        source: Some(20),
    };
    controlled(&mut s, 10, P1, vec![while_20_remains], P2);
    s.step(vec![lose(P0)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 20), Zone::Exile);
    assert_eq!(state(&out, 10), (BF, Some(P1), 0));
}

#[test]
fn moving_ends_control_effects_but_a_spell_keeps_them_as_it_resolves() {
    cr!("110.2b", "400.7", "400.7a", "800.4a");
    // P1 controls P2's permanent spell because of an effect: P1's permanent, which P2
    // controls by default. P1 leaves.
    let mut s = S::new(3);
    controlled(&mut s, 10, P2, vec![gives(P1)], P1);
    s.obj(10).zone = Zone::Stack;
    s.step(vec![Event::resolve_permanent(10, P1)]);
    assert_eq!(state(&s.run(), 10), (BF, Some(P1), 1));
    s.step(vec![lose(P1)]);
    assert_eq!(state(&s.run(), 10), (BF, Some(P2), 0));
    // A permanent put onto the battlefield under P1's control is P1's by default, whatever
    // applied to it before it was exiled.
    let mut s = S::new(3);
    controlled(&mut s, 10, P2, vec![gives(P1)], P1);
    s.step(vec![Event::zone_change(10, BF, Zone::Exile, Cause::Effect)]);
    s.step(vec![Event::enter(10, Zone::Exile, P1)]);
    let out = s.run();
    assert_eq!(state(&out, 10), (BF, Some(P1), 0));
    assert_eq!(out.state.obj(10).unwrap().default_controller, Some(P1));
    s.step(vec![lose(P1)]);
    assert_eq!(state(&s.run(), 10), (Zone::Exile, None, 0));
}

#[test]
fn effects_are_the_new_controllers_after_the_step() {
    cr!("109.5", "614.4", "800.4a");
    // P3's Erebos ("Your opponents can't gain life"), which P0 controls by an effect later than
    // P1's. P0 leaves as P1 would gain life: P1 doesn't, being P0's opponent then. Afterwards
    // Erebos is P1's: P1 gains life and P3 doesn't.
    let gain = |player| Event::GainLife {
        player,
        amount: 2,
        source: None,
    };
    let mut s = S::new(4);
    controlled(&mut s, 20, P3, vec![gives(P1), gives(P0)], P0);
    s.restrict(Restriction {
        id: 9,
        name: String::new(),
        source: Some(20),
        controller: P0,
        origin: Origin::Static {
            self_only: false,
            zones: vec![BF],
        },
        pattern: Pattern::GainLife {
            player: PlayerRel::Opponent,
        },
    });
    s.step(vec![lose(P0), gain(P1)]);
    s.step(vec![gain(P1), gain(P3)]);
    let out = s.run();
    assert_eq!((life(&out, P1), life(&out, P3)), (22, 20));
}

/// A made-up ability of P0's, who has left: "The next time a source would deal damage to
/// target player this turn, it deals that damage to any target instead." Its source is object
/// 20, and the damage would be dealt to P1.
fn any_target_instead(players: u32) -> S {
    let mut s = S::new(players);
    s.player(P0).left_game = true;
    s.creature(10, P2, "Bear", 2, 2);
    s.bf(20, P2, chars("Made up", &[Artifact]));
    s.eff(
        Effect::resolved(
            1,
            Some(20),
            P0,
            Pattern::damage(ObjFilter::any(), RecipientFilter::player(PlayerRel::Is(P1))),
            Action::ReplaceWith {
                events: vec![Template::Damage {
                    source: ObjExpr::Source,
                    to: RecipientExpr::ChooseAny,
                    amount: AmountExpr::EventAmount,
                }],
            },
        )
        .once(),
    );
    s.step(vec![Event::damage(10, Target::Player(P1), 2)]);
    s
}

#[test]
fn r800_4g_the_objects_controller_chooses_who_chooses() {
    cr!("800.4g");
    // P2 controls the object now; of P2's opponents, P1 or P3 makes the choice.
    for picked in [P1, P3] {
        let mut s = any_target_instead(4);
        s.script(vec![Answer::Value(OptionValue::Player(picked))]);
        let out = s.run();
        let d = &out.decisions;
        assert_eq!((d[0].chooser, d[0].kind), (P2, DecisionKind::ChoosePlayer));
        assert_eq!(d[0].rule, "800.4g");
        assert_eq!(d[0].options, [P1, P3].map(OptionValue::Player).to_vec());
        assert_eq!(
            (d[1].chooser, d[1].kind),
            (picked, DecisionKind::ChooseTarget)
        );
        assert_eq!(d.len(), 2);
    }
    // With one opponent left there's nothing to choose.
    let out = any_target_instead(3).run();
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(out.decisions[0].chooser, P1);
    // Without a controller (the object left the battlefield) the next player in turn order
    // chooses: README reading 31.
    let mut s = any_target_instead(4);
    s.obj(20).zone = Zone::Graveyard;
    s.obj(20).controller = None;
    let out = s.run();
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(out.decisions[0].chooser, P1);
}

#[test]
fn r800_4f_a_player_who_left_pays_no_cost() {
    cr!("800.4f");
    // A made-up effect of P0's: "The next time a creature would enter this turn, you may pay 2
    // life. If you don't, put it into its owner's graveyard instead."
    for left in [false, true] {
        let mut s = S::new(3);
        s.player(P0).left_game = left;
        s.add(10, P1, Zone::Stack, creature_chars("Bear", 2, 2));
        s.eff(
            Effect::resolved(
                1,
                None,
                P0,
                Pattern::enters(ObjFilter::typed(Creature)),
                Action::IfYouDo {
                    optional: true,
                    cost: vec![Template::PayLife {
                        player: PlayerExpr::You,
                        amount: AmountExpr::Fixed(2),
                    }],
                    otherwise_to: Zone::Graveyard,
                },
            )
            .once(),
        );
        s.step(vec![Event::resolve_permanent(10, P1)]);
        let out = s.run();
        assert_eq!(out.decisions.is_empty(), left);
        assert_eq!(life(&out, P0), if left { 20 } else { 18 });
        assert_eq!(zone_of(&out, 10) == BF, !left);
    }
}

#[test]
fn json_form_of_control_effects() {
    let o: Object = serde_json::from_str(
        r#"{"id": 10, "owner": 1, "controller": 0, "control_effect": true,
            "control_effects": [{"player": 2}, {"player": 3, "source": 21}, {"source": 20}],
            "default_controller": 4}"#,
    )
    .unwrap();
    let last = ControlEffect {
        player: Some(3),
        source: Some(21),
    };
    assert_eq!(o.control_effects, vec![gives(2), last, aura(20)]);
    assert_eq!(o.default_controller, Some(4));
    let o: Object = serde_json::from_str(r#"{"id": 10, "owner": 1}"#).unwrap();
    assert!(o.control_effects.is_empty() && o.default_controller.is_none());
    assert_eq!(
        serde_json::to_value(DecisionKind::ChoosePlayer).unwrap(),
        "choose_player"
    );
}
