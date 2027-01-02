//! CR 608.2d, 608.2f, 101.4b: an instruction the resolving player performs for each of
//! several players ("for each opponent, sacrifice a creature"): that player makes every
//! choice first, then the actions happen at once (`simultaneous.rs`, module doc). An object
//! picked for one opponent isn't chosen again for the next if it can be acted on only once,
//! the choices are recorded as the resolving player's, not the opponents', and "the damage
//! dealt this way" counts each opponent's damage once.

use crate::r608_each_player_common::*;
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// "a creature card in your graveyard" / "a creature you control", chosen by you.
fn yours(zone: ZoneKind) -> Sel {
    let whose = if zone == ZoneKind::Battlefield {
        Filter::ControlledBy(PlayerRel::You)
    } else {
        Filter::OwnedBy(PlayerRel::You)
    };
    you_choose(Filter::and(vec![
        Filter::creature(),
        Filter::InZone(zone),
        whose,
    ]))
}

/// How many of the two test cards haven't moved yet: they're still the objects they started
/// as (CR 400.7).
fn unmoved(g: &mtg_engine::game::Game, _: PlayerId) -> usize {
    ["Grizzly Bears", "Hill Giant", "Forest", "Island"]
        .iter()
        .filter(|n| {
            g.objects
                .iter()
                .any(|x| x.base.name == **n && g.is_live(x.id) && x.prev.is_none())
        })
        .count()
}

#[test]
fn what_you_act_on_for_one_opponent_isnt_chosen_again_for_the_next() {
    interp!("choices-for-each-player-made-in-turn");
    cr!("608.2d", "608.2f", "701.21a", "701.9a", "701.23h");
    let basic_land = Filter::and(vec![
        Filter::Supertype(Supertype::Basic),
        Filter::Type(CardType::Land),
    ]);
    // (row, what you do for each opponent, where the two objects start, where both end)
    let rows: Vec<(&str, Effect, Zone, Zone)> = vec![
        (
            "return",
            Effect::Move {
                what: yours(ZoneKind::Graveyard),
                to: Destination::zone(ZoneKind::Hand),
            },
            Zone::Graveyard(P0),
            Zone::Hand(P0),
        ),
        (
            "exile",
            Effect::Exile {
                what: yours(ZoneKind::Graveyard),
                face_down: false,
                link: false,
            },
            Zone::Graveyard(P0),
            Zone::Exile,
        ),
        (
            "sacrifice it",
            Effect::SacrificeObjects {
                what: yours(ZoneKind::Battlefield),
            },
            Zone::Battlefield,
            Zone::Graveyard(P0),
        ),
        (
            "destroy",
            Effect::Destroy {
                what: yours(ZoneKind::Battlefield),
                no_regen: false,
            },
            Zone::Battlefield,
            Zone::Graveyard(P0),
        ),
        (
            "sacrifice",
            Effect::Sacrifice {
                who: PlayerRef::You,
                filter: Filter::creature(),
                count: Value::c(1),
            },
            Zone::Battlefield,
            Zone::Graveyard(P0),
        ),
        (
            "discard",
            Effect::Discard {
                who: PlayerRef::You,
                n: Value::c(1),
                random: false,
                filter: Filter::Any,
            },
            Zone::Hand(P0),
            Zone::Graveyard(P0),
        ),
        (
            "search",
            Effect::Search {
                who: PlayerRef::You,
                whose: PlayerRef::You,
                filter: basic_land,
                count: Value::c(1),
                to: Destination::zone(ZoneKind::Hand),
                reveal: false,
                shuffle: false,
            },
            Zone::Library(P0),
            Zone::Hand(P0),
        ),
    ];
    for (row, e, from, to) in rows {
        // Two opponents: P0 performs the instruction twice, once for each.
        let mut t = TestGame::new(3);
        let names = match from {
            Zone::Hand(_) | Zone::Library(_) => ["Forest", "Island"],
            _ => ["Grizzly Bears", "Hill Giant"],
        };
        let objs: Vec<ObjectId> = names
            .iter()
            .map(|n| match from {
                Zone::Graveyard(_) => t.graveyard(P0, n),
                Zone::Battlefield => t.battlefield(P0, n),
                Zone::Hand(_) => t.hand(P0, n),
                _ => t.library_top(P0, n),
            })
            .collect();
        // P0 names the same object both times: the second answer is invalid (that object
        // is already picked) and the other object is taken.
        t.answer_choose(P0, &[Entity::Object(objs[0])]);
        t.answer_choose(P0, &[Entity::Object(objs[0])]);
        // Neither has moved as either choice is made.
        let seen = watch(&mut t, P0, is_choose, unmoved);
        cast_body(&mut t, for_each_opponent(e));
        t.resolve_all();
        for (n, o) in names.iter().zip(&objs) {
            assert_eq!(t.zone(t.g.current(*o)), to, "{row}: {n}");
        }
        assert!(
            seen.lock().unwrap().iter().all(|n| *n == 2),
            "{row}: {:?}",
            seen.lock().unwrap()
        );
    }
}

#[test]
fn what_you_destroy_for_an_opponent_is_something_that_can_be_destroyed() {
    cr!("608.2d", "608.2f", "702.12b");
    interp!("chosen-permanents-to-destroy-can-be-destroyed");
    // P0 has two creatures to destroy, one with indestructible: only the other is offered, for
    // the first opponent; for the second there's none left.
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let colossus = t.battlefield(P0, "Darksteel Colossus");
    let from = t.asked().len();
    cast_body(
        &mut t,
        for_each_opponent(Effect::Destroy {
            what: yours(ZoneKind::Battlefield),
            no_regen: false,
        }),
    );
    t.answer_choose(P0, &[Entity::Object(colossus)]);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(bears)), Zone::Graveyard(P0));
    assert!(t.on_battlefield(colossus));
    let offered = t.asked()[from..]
        .iter()
        .filter(|(_, d)| is_choose(d))
        .filter(|(_, d)| format!("{d:?}").contains(&format!("{colossus:?}")))
        .count();
    assert_eq!(offered, 0);
}

#[test]
fn what_you_may_choose_for_an_opponent_is_something_the_rest_can_be_done_with() {
    cr!("608.2d", "701.3a");
    // "For each opponent, you may choose an Equipment you control and attach it to a creature
    // that player controls." Konda's Banner "can be attached only to a legendary creature":
    // to P2's, not to P1's, so it isn't offered for P1.
    let there = |f: Filter, whose: PlayerRel| {
        let zone = Filter::InZone(ZoneKind::Battlefield);
        you_choose(Filter::and(vec![f, zone, Filter::ControlledBy(whose)]))
    };
    let can_have_it = Filter::and(vec![
        Filter::creature(),
        Filter::CanBeAttachedBy(Box::new(Sel::Var(vars::USER))),
    ]);
    let mut t = TestGame::new(3);
    let banner = t.battlefield(P0, "Konda's Banner");
    let sword = t.battlefield(P0, "Short Sword");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let dog = t.battlefield(P2, "Isamaru, Hound of Konda");
    cast_body(
        &mut t,
        for_each_opponent(Effect::May {
            who: PlayerRef::You,
            effect: Box::new(Effect::Seq(vec![
                Effect::Store {
                    var: vars::USER,
                    sel: there(Filter::Subtype("Equipment".into()), PlayerRel::You),
                },
                Effect::Attach {
                    what: Sel::Var(vars::USER),
                    to: there(can_have_it, PlayerRel::Iterated),
                },
            ])),
        }),
    );
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    let from = t.asked().len();
    t.resolve_all();
    let offered: Vec<Vec<Entity>> = t
        .offered_since(from)
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .collect();
    let [banner, sword, bears, dog] = [banner, sword, bears, dog].map(Entity::Object);
    let expected = [vec![sword], vec![bears], vec![banner, sword], vec![dog]];
    assert_eq!(offered, expected, "{}", t.dump_log());
}

#[test]
fn what_stays_where_it_is_is_chosen_first_too() {
    cr!("608.2f");
    interp!("choices-for-each-player-made-in-turn");
    /// Whether each creature is tapped, its +1/+1 counters and the damage marked on it.
    type Status = (bool, u32, u32);
    fn status(g: &mtg_engine::game::Game, _: PlayerId) -> Vec<Status> {
        let creatures = g.permanents().filter(|x| x.is(CardType::Creature));
        creatures
            .map(|x| {
                let counters = x.counters.get(counters::PLUS1).copied();
                (x.tapped, counters.unwrap_or(0), x.damage)
            })
            .collect()
    }
    // (row, what you do for each opponent, the status of both creatures before and after)
    let mine = || yours(ZoneKind::Battlefield);
    let (as_it_was, tapped) = ((false, 0, 0), (true, 0, 0));
    let rows: Vec<(&str, Effect, Status, Status)> = vec![
        ("tap", Effect::Tap { what: mine() }, as_it_was, tapped),
        ("untap", Effect::Untap { what: mine() }, tapped, as_it_was),
        (
            "counter",
            Effect::AddCounters {
                what: mine(),
                kind: counters::PLUS1.into(),
                n: Value::c(1),
            },
            as_it_was,
            (false, 1, 0),
        ),
        (
            "damage",
            Effect::DealDamage {
                source: Sel::This,
                amount: Value::c(1),
                to: mine(),
            },
            as_it_was,
            (false, 0, 1),
        ),
    ];
    for (row, e, before, after) in rows {
        let mut t = TestGame::new(3);
        for name in ["Grizzly Bears", "Hill Giant"] {
            let creature = t.battlefield(P0, name);
            t.g.obj_mut(creature).tapped = before.0;
            t.answer_choose(P0, &[Entity::Object(creature)]);
        }
        let seen = watch(&mut t, P0, is_choose, status);
        cast_body(&mut t, for_each_opponent(e));
        t.resolve_all();
        assert_eq!(status(&t.g, P0), [after; 2], "{row}");
        // Nothing had happened as either choice was made.
        let seen = seen.lock().unwrap();
        assert!(!seen.is_empty(), "{row}");
        assert!(seen.iter().all(|s| *s == [before; 2]), "{row}: {seen:?}");
    }
}

#[test]
fn a_choice_you_make_for_an_opponent_isnt_recorded_as_that_opponents() {
    cr!("101.4", "101.4b");
    interp!("choices-for-each-player-made-in-turn");
    // (row, what you do for each opponent, objects in the graveyard rather than on the
    // battlefield)
    let rows: Vec<(&str, Effect, bool)> = vec![
        (
            "choose, then return",
            Effect::Seq(vec![
                Effect::Store {
                    var: vars::USER,
                    sel: yours(ZoneKind::Graveyard),
                },
                Effect::Move {
                    what: Sel::Var(vars::USER),
                    to: Destination::zone(ZoneKind::Hand),
                },
            ]),
            true,
        ),
        (
            "return",
            Effect::Move {
                what: yours(ZoneKind::Graveyard),
                to: Destination::zone(ZoneKind::Hand),
            },
            true,
        ),
        (
            "exile",
            Effect::Exile {
                what: yours(ZoneKind::Graveyard),
                face_down: false,
                link: false,
            },
            true,
        ),
        (
            "counter",
            Effect::AddCounters {
                what: yours(ZoneKind::Battlefield),
                kind: counters::PLUS1.into(),
                n: Value::c(1),
            },
            false,
        ),
        (
            "copy",
            Effect::CreateTokenCopy {
                of: yours(ZoneKind::Battlefield),
                count: Value::c(1),
                controller: PlayerRef::You,
                tapped: false,
                attacking: false,
                mods: vec![],
            },
            false,
        ),
    ];
    for (row, e, graveyard) in rows {
        let mut t = TestGame::new(3);
        let objs: Vec<ObjectId> = ["Grizzly Bears", "Hill Giant"]
            .iter()
            .map(|n| {
                if graveyard {
                    t.graveyard(P0, n)
                } else {
                    t.battlefield(P0, n)
                }
            })
            .collect();
        // A different object for each opponent.
        for o in &objs {
            t.answer_choose(P0, &[Entity::Object(*o)]);
        }
        let seen = watch(&mut t, P0, is_choose, known);
        cast_body(&mut t, for_each_opponent(e));
        t.resolve_all();
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 2, "{row}");
        // P0 made both choices: neither opponent is recorded as having chosen anything.
        assert!(
            seen.iter().flatten().all(|(who, _)| *who == P0),
            "{row}: {seen:?}"
        );
    }
}

#[test]
fn another_player_may_choose_what_one_has_already_chosen() {
    cr!("101.4", "101.4b", "608.2f", "701.8a");
    interp!("choices-for-each-player-made-in-turn");
    // "Each player destroys a creature of their choice.": only a player who chooses more than
    // once can't pick the same creature again. (Druid of Purification's ruling says so of
    // permanents its players choose before they're destroyed.)
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let bears = t.battlefield(P0, "Grizzly Bears");
    for p in [P0, P1] {
        t.answer_choose(p, &[Entity::Object(wurm)]);
    }
    let creature = Filter::and(vec![
        Filter::creature(),
        Filter::InZone(ZoneKind::Battlefield),
    ]);
    let destroy = Effect::Destroy {
        what: you_choose(creature),
        no_regen: false,
    };
    cast_body(&mut t, each_player(destroy));
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(wurm)), Zone::Graveyard(P1));
    assert!(t.on_battlefield(bears), "{}", t.dump_log());
}

#[test]
fn what_was_destroyed_this_way_is_counted_for_each_opponent() {
    cr!("608.2c", "608.2f", "701.8a");
    interp!("choices-for-each-player-made-in-turn");
    // "For each opponent, destroy a creature that player controls. That player loses life equal
    // to the number of creatures destroyed this way."
    let theirs = Filter::and(vec![
        Filter::creature(),
        Filter::InZone(ZoneKind::Battlefield),
        Filter::ControlledByPlayer(Box::new(PlayerRef::Iterated)),
    ]);
    let destroyed = Sel::Var(mtg_engine::kw::value_results::DESTROYED);
    let body = for_each_opponent(Effect::Seq(vec![
        Effect::Destroy {
            what: you_choose(theirs),
            no_regen: false,
        },
        Effect::LoseLife {
            who: PlayerRef::Iterated,
            n: Value::CountSel(Box::new(destroyed)),
        },
    ]));
    let mut t = TestGame::new(4);
    for (p, name) in [(P1, "Grizzly Bears"), (P2, "Hill Giant")] {
        t.battlefield(p, name);
    }
    cast_body(&mut t, body);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears") && t.in_graveyard(P2, "Hill Giant"));
    // The fourth player had no creature.
    let life = [P1, P2, PlayerId(3)].map(|p| t.life(p));
    assert_eq!(life, [19, 19, 20], "{}", t.dump_log());
}

#[test]
fn if_you_do_is_about_what_was_attached_for_that_opponent() {
    cr!("608.2c", "608.2f", "701.3b");
    interp!("choices-for-each-player-made-in-turn");
    // "For each opponent, attach an Equipment you control to a creature that player controls.
    // If you do, that player loses 1 life."
    let theirs = Filter::and(vec![
        Filter::creature(),
        Filter::InZone(ZoneKind::Battlefield),
        Filter::ControlledByPlayer(Box::new(PlayerRef::Iterated)),
    ]);
    let equipment = Filter::and(vec![
        Filter::Subtype("Equipment".into()),
        Filter::InZone(ZoneKind::Battlefield),
        Filter::ControlledBy(PlayerRel::You),
    ]);
    let body = for_each_opponent(Effect::Seq(vec![
        Effect::Attach {
            what: you_choose(equipment),
            to: you_choose(theirs),
        },
        Effect::If {
            cond: Condition::PrevHappened,
            then: Box::new(Effect::LoseLife {
                who: PlayerRef::Iterated,
                n: Value::c(1),
            }),
            otherwise: Box::new(Effect::Noop),
        },
    ]));
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P2, "Hill Giant");
    let axe = t.battlefield(P0, "Bonesplitter");
    let scimitar = t.battlefield(P0, "Leonin Scimitar");
    assert!(t.g.attach(axe, Entity::Object(giant)));
    // The Scimitar for P1. That leaves the Axe for P2: it's attached to the Giant already, so
    // nothing happens (CR 701.3b).
    t.answer_choose(P0, &[Entity::Object(scimitar)]);
    cast_body(&mut t, body);
    t.resolve_all();
    let on = |t: &TestGame, e: ObjectId| t.g.obj(e).attached_to;
    assert_eq!(on(&t, scimitar), Some(Entity::Object(bears)));
    assert_eq!(on(&t, axe), Some(Entity::Object(giant)));
    assert_eq!((t.life(P1), t.life(P2)), (19, 20), "{}", t.dump_log());
}

#[test]
fn the_damage_dealt_this_way_counts_each_opponents_damage_once() {
    cr!("608.2c", "608.2f", "119.3");
    interp!("choices-for-each-player-made-in-turn");
    // "For each opponent, this spell deals 2 damage to a creature of your choice. You gain
    // life equal to the damage dealt this way." P0 picks the same Craw Wurm both times.
    let body = Effect::Seq(vec![
        for_each_opponent(Effect::DealDamage {
            source: Sel::This,
            amount: Value::c(2),
            to: you_choose(Filter::and(vec![
                Filter::creature(),
                Filter::InZone(ZoneKind::Battlefield),
            ])),
        }),
        Effect::GainLife {
            who: PlayerRef::You,
            n: Value::Prev,
        },
    ]);
    let mut t = TestGame::new(3);
    // 6/4: the 4 damage is lethal once the spell has resolved.
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.answer_choose(P0, &[Entity::Object(wurm)]);
    t.answer_choose(P0, &[Entity::Object(wurm)]);
    cast_body(&mut t, body);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Craw Wurm"));
    assert_eq!(t.life(P0), 24);
}

#[test]
fn each_player_searches_once_for_each_opponent() {
    cr!("701.23i", "608.2f");
    // "For each opponent, each player searches their library for a basic land card, puts
    // it into their hand, then shuffles." The search isn't one the instruction's player
    // makes alone: it's performed as written for each opponent in turn, every player
    // searching each time.
    let body = for_each_opponent(Effect::Search {
        who: PlayerRef::EachPlayer,
        whose: PlayerRef::Iterated,
        filter: Filter::and(vec![
            Filter::Supertype(Supertype::Basic),
            Filter::Type(CardType::Land),
            Filter::InZone(ZoneKind::Library),
        ]),
        count: Value::c(1),
        to: Destination::zone(ZoneKind::Hand),
        reveal: false,
        shuffle: true,
    });
    let mut t = TestGame::new(3);
    for p in [P0, P1, P2] {
        t.library_top(p, "Forest");
        t.library_top(p, "Island");
    }
    cast_body(&mut t, body);
    let hands = (t.hand_size(P0), t.hand_size(P1), t.hand_size(P2));
    t.resolve_all();
    assert_eq!(
        (t.hand_size(P0), t.hand_size(P1), t.hand_size(P2)),
        (hands.0 + 2, hands.1 + 2, hands.2 + 2)
    );
    for p in [P0, P1, P2] {
        assert!(t.in_hand(p, "Forest") && t.in_hand(p, "Island"), "{p}");
    }
}
