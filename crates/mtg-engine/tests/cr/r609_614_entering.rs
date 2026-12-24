//! CR 614.12–614.14: replacement effects that modify how permanents enter the
//! battlefield, objects that change zones while applying them, and linked exile.

use crate::r506_common::custom_card;
use crate::r609_common::*;
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::events::MoveCause;
use mtg_engine::object::*;
use mtg_engine::replacement::{EtbInfo, MoveEv};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn to_battlefield(obj: ObjectId, p: PlayerId) -> MoveEv {
    MoveEv {
        obj,
        to: Zone::Battlefield,
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(p),
        etb: EtbInfo {
            controller: Some(p),
            ..Default::default()
        },
        source: None,
    }
}

fn voice_of_all() -> CardDef {
    let mut prot =
        mtg_engine::keywords::Keyword::new(mtg_engine::keywords::KeywordKind::Protection);
    prot.filter = Some(Filter::Color(Color::Red));
    creature_with(
        "Voice of All",
        2,
        2,
        &[Color::White],
        vec![replacement(
            ReplacementEvent::EntersBattlefield(Filter::Source),
            ReplacementAction::AsEnters(Box::new(Effect::Choose {
                who: PlayerRef::You,
                kind: ChoiceKind::Color,
            })),
        )],
    )
}

#[test]
fn a_token_copy_makes_its_own_as_enters_choice() {
    // CR 614.12 example: a token that's a copy of Voice of All ("As this creature enters,
    // choose a color") has that ability as it would exist on the battlefield, so its
    // controller chooses a color for it as it's created.
    cr!("614.12", "614.12a");
    let mut t = TestGame::new(2);
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    let voice = t.custom(P0, voice_of_all(), Zone::Hand(P0));
    t.cast_with(P0, voice, &[]).unwrap();
    t.resolve();
    let voice = t.named_on_battlefield("Voice of All")[0];
    assert_eq!(t.obj_now(voice).choices.color, Some(Color::White));
    t.answer(P0, DecisionKind::Option, Answer::Index(4));
    resolve_effect(
        &mut t,
        P0,
        vec![target_creature()],
        &[Entity::Object(voice)],
        Effect::CreateTokenCopy {
            of: Sel::Target(0),
            count: Value::c(1),
            controller: PlayerRef::You,
            tapped: false,
            attacking: false,
            mods: vec![],
        },
    );
    let voices = t.named_on_battlefield("Voice of All");
    assert_eq!(voices.len(), 2);
    let token = voices
        .into_iter()
        .find(|v| t.obj_now(*v).is_token())
        .unwrap();
    assert_eq!(t.obj_now(token).choices.color, Some(Color::Green));
}

#[test]
fn abilities_are_checked_as_the_permanent_would_exist_on_the_battlefield() {
    // CR 614.12 example: Yixlid Jailer ("Cards in graveyards lose all abilities") doesn't
    // stop a Scarwood Treefolk put onto the battlefield from a graveyard from entering
    // tapped.
    cr!("614.12");
    let mut t = TestGame::new(2);
    t.custom(
        P1,
        permanent(
            "Yixlid Jailer",
            &[CardType::Creature],
            vec![continuous(
                Filter::and(vec![Filter::InZone(ZoneKind::Graveyard), Filter::Card]),
                vec![Modification::RemoveAllAbilities],
            )],
        ),
        Zone::Battlefield,
    );
    let tf = t.graveyard(P0, "Scarwood Treefolk");
    assert!(t.obj_now(tf).chars.abilities.is_empty());
    let new = t.g.move_object_ev(to_battlefield(tf, P0)).unwrap();
    assert!(t.obj_now(new).tapped);
}

#[test]
fn a_permanent_doesnt_apply_its_general_etb_effect_to_itself() {
    // CR 614.12 example: Orb of Dreams ("Permanents enter tapped") won't affect itself.
    cr!("614.12", "614.1d");
    let mut t = TestGame::new(2);
    let orb = || {
        permanent(
            "Orb of Dreams",
            &[CardType::Artifact],
            vec![replacement(
                ReplacementEvent::EntersBattlefield(Filter::Permanent),
                ReplacementAction::EnterTapped,
            )],
        )
    };
    let o = t.custom(P0, orb(), Zone::Hand(P0));
    let o = t.g.move_object_ev(to_battlefield(o, P0)).unwrap();
    assert!(!t.obj_now(o).tapped);
    let bears = t.enter(P1, "Grizzly Bears");
    assert!(t.obj_now(bears).tapped);
}

#[test]
fn clone_chooses_before_entering_and_enters_as_the_copy() {
    // CR 614.12a: a choice required by an effect that modifies how a permanent enters is
    // made before it enters: Clone chooses what to copy (it can't choose itself) and
    // enters as the copy, so the copied creature's "When this creature enters" ability
    // triggers.
    cr!("614.12a", "614.1c");
    let mut t = TestGame::new(2);
    let drawer = t.custom(
        P1,
        creature_with(
            "Seer",
            1,
            1,
            &[Color::Blue],
            vec![triggered(
                TriggerCond::EntersBattlefield(Filter::Source),
                Effect::Draw {
                    who: PlayerRef::You,
                    n: Value::c(1),
                },
            )],
        ),
        Zone::Battlefield,
    );
    let clone = creature_with(
        "Clone",
        0,
        0,
        &[Color::Blue],
        vec![replacement(
            ReplacementEvent::EntersBattlefield(Filter::Source),
            ReplacementAction::EnterAsCopy {
                filter: Filter::creature(),
                optional: true,
                tapped: false,
            },
        )],
    );
    t.answer_choose(P0, &[Entity::Object(drawer)]);
    let c = t.custom(P0, clone, Zone::Hand(P0));
    let h = t.hand_size(P0);
    t.cast_with(P0, c, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Seer").len(), 2);
    assert_eq!(t.hand_size(P0), h);
    // The choice was offered before it entered: it wasn't among the candidates.
    let asked = t.asked();
    let (_, d) = asked
        .iter()
        .find(|(_, d)| matches!(d, Decision::ChooseEntities { .. }))
        .unwrap();
    if let Decision::ChooseEntities { candidates, .. } = d {
        assert_eq!(candidates, &vec![Entity::Object(drawer)]);
    }
}

fn shock_land() -> CardDef {
    let mut c = chars("Breeding Pool");
    c.card_types = CardTypeSet::single(CardType::Land);
    c.abilities = vec![replacement(
        ReplacementEvent::EntersBattlefield(Filter::Source),
        ReplacementAction::AsEnters(Box::new(Effect::PayOptional {
            who: PlayerRef::You,
            cost: Cost::free().with(CostPart::PayLife(Value::c(2))),
            then: Box::new(Effect::Noop),
            otherwise: Box::new(Effect::Tap { what: Sel::This }),
        })),
    )];
    CardDef::custom(c)
}

#[test]
fn combined_costs_of_simultaneous_entries_must_be_payable() {
    // CR 614.12b: two lands that "may pay 2 life" as they enter simultaneously, with only
    // 3 life: the player can't choose to pay for both.
    cr!("614.12b");
    let mut t = TestGame::new(2);
    t.g.players[0].life = 3;
    let a = t.custom(P0, shock_land(), Zone::Hand(P0));
    let b = t.custom(P0, shock_land(), Zone::Hand(P0));
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    let res =
        t.g.move_objects(vec![to_battlefield(a, P0), to_battlefield(b, P0)]);
    let tapped: Vec<bool> = res.iter().map(|o| t.obj_now(o.unwrap()).tapped).collect();
    assert_eq!(t.life(P0), 1);
    assert_eq!(tapped.iter().filter(|x| **x).count(), 1);
}

#[test]
fn anchor_word_abilities_depend_on_the_choice() {
    // CR 614.12c: "[Anchor word] — [ability]" means "As long as [anchor word] was chosen as
    // this permanent entered, it has [ability]." (Choices "Khans" = 0, "Dragons" = 1.)
    cr!("614.12c");
    for choice in [0i64, 1] {
        let mut t = TestGame::new(2);
        let chose = |n: i32| Condition::Compare(Value::Chosen, Cmp::Eq, Value::c(n));
        let siege = permanent(
            "Citadel Siege",
            &[CardType::Enchantment],
            vec![
                replacement(
                    ReplacementEvent::EntersBattlefield(Filter::Source),
                    ReplacementAction::AsEnters(Box::new(Effect::Choose {
                        who: PlayerRef::You,
                        kind: ChoiceKind::Number { min: 0, max: 1 },
                    })),
                ),
                continuous_if(chose(0), Filter::creature().you_control(), vec![pt(1, 1)]),
                continuous_if(chose(1), Filter::creature().opp_controls(), vec![pt(-1, 0)]),
            ],
        );
        let mine = t.battlefield(P0, "Grizzly Bears");
        let theirs = t.battlefield(P1, "Grizzly Bears");
        t.answer(P0, DecisionKind::Number, Answer::Number(choice));
        let s = t.custom(P0, siege, Zone::Hand(P0));
        t.g.move_object_ev(to_battlefield(s, P0)).unwrap();
        t.recompute();
        if choice == 0 {
            assert_eq!(t.pt(mine), (3, 3));
            assert_eq!(t.pt(theirs), (2, 2));
        } else {
            assert_eq!(t.pt(mine), (2, 2));
            assert_eq!(t.pt(theirs), (1, 2));
        }
    }
}

fn sutured_ghoul() -> CardDef {
    creature_with(
        "Sutured Ghoul",
        0,
        0,
        &[Color::Black],
        vec![replacement(
            ReplacementEvent::EntersBattlefield(Filter::Source),
            ReplacementAction::AsEnters(Box::new(Effect::Exile {
                what: Sel::Choose {
                    chooser: PlayerRef::You,
                    filter: Filter::and(vec![
                        Filter::creature(),
                        Filter::InZone(ZoneKind::Graveyard),
                        Filter::OwnedBy(PlayerRel::You),
                    ]),
                    count: Value::c(99),
                    up_to: true,
                    store: None,
                },
                face_down: false,
                link: true,
            })),
        )],
    )
}

#[test]
fn objects_entering_at_the_same_time_cant_be_chosen() {
    // CR 614.13, 614.13a example: Sutured Ghoul and Runeclaw Bear enter from the graveyard
    // at the same time; the Ghoul's "exile any number of creature cards from your
    // graveyard" can't choose either of them.
    cr!("614.13", "614.13a");
    let mut t = TestGame::new(2);
    let bear = t.graveyard(P0, "Runeclaw Bear");
    let ghoul = t.custom(P0, sutured_ghoul(), Zone::Graveyard(P0));
    let other = t.graveyard(P0, "Grizzly Bears");
    t.answer_choose(P0, &[Entity::Object(other)]);
    t.g.move_objects(vec![to_battlefield(ghoul, P0), to_battlefield(bear, P0)]);
    let asked = t.asked();
    let cands = asked
        .iter()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(cands, vec![Entity::Object(other)]);
    assert_eq!(t.named_on_battlefield("Runeclaw Bear").len(), 1);
    assert!(t.in_exile("Grizzly Bears"));
}

#[test]
fn objects_leaving_a_zone_at_the_same_time_cant_be_chosen() {
    // CR 614.13a (since the CR of 2026-11-06): nor can an object leaving any zone at the
    // same time. Sutured Ghoul ("As this creature enters, exile any number of creature
    // cards from your graveyard.") enters from the graveyard as Runeclaw Bear leaves it for
    // its owner's hand, or for exile: the Ghoul can't choose the Bear.
    cr!("614.13a");
    for bear_to in [Zone::Hand(P0), Zone::Exile] {
        let mut t = TestGame::new(2);
        let ghoul = t.graveyard(P0, "Sutured Ghoul");
        let bear = t.graveyard(P0, "Runeclaw Bear");
        let other = t.graveyard(P0, "Grizzly Bears");
        t.answer_choose(P0, &[Entity::Object(other)]);
        let leave = MoveEv {
            to: bear_to,
            etb: EtbInfo::default(),
            ..to_battlefield(bear, P0)
        };
        t.g.move_objects(vec![to_battlefield(ghoul, P0), leave]);
        let asked = t.asked();
        let cands = asked
            .iter()
            .find_map(|(_, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
                _ => None,
            })
            .unwrap();
        assert_eq!(cands, vec![Entity::Object(other)], "{bear_to:?}");
        let ghoul = t.named_on_battlefield("Sutured Ghoul")[0];
        assert!(t.in_exile("Grizzly Bears"));
        // Only the Grizzly Bears' power counts.
        assert_eq!(t.pt(ghoul), (2, 2));
        let moved = t.g.current(bear);
        assert_eq!(t.zone(moved), bear_to, "{bear_to:?}");
    }
}

/// The candidates of the first choice of objects `t`'s players were asked to make.
fn first_choice_candidates(t: &TestGame) -> Vec<Entity> {
    t.asked()
        .iter()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .unwrap()
}

#[test]
fn an_as_enters_choice_that_moves_nothing_may_choose_a_leaving_object() {
    // CR 614.13a restricts the choice of "objects that will also change zones": Phylactery
    // Lich ("As this creature enters, put a phylactery counter on an artifact you control.")
    // moves nothing it chooses, so an artifact leaving the battlefield as it enters can get
    // the counter. An artifact entering with it can't (its ruling).
    cr!("614.13a");
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    ruling!(
        "Phylactery Lich",
        "If Phylactery Lich and an artifact are entering the battlefield under your control at the same time, you can’t put a phylactery counter on that artifact."
    );
    let mut t = TestGame::new(2);
    let lich = t.hand(P0, "Phylactery Lich");
    let staying = t.battlefield(P0, "Ornithopter");
    let leaving = t.battlefield(P0, "Memnite");
    let entering = t.hand(P0, "Bottle Gnomes");
    t.answer_choose(P0, &[Entity::Object(staying)]);
    let leave = MoveEv {
        to: Zone::Hand(P0),
        etb: EtbInfo::default(),
        ..to_battlefield(leaving, P0)
    };
    t.g.move_objects(vec![
        to_battlefield(lich, P0),
        leave,
        to_battlefield(entering, P0),
    ]);
    let cands = first_choice_candidates(&t);
    assert_eq!(cands.len(), 2, "{cands:?}");
    assert!(cands.contains(&Entity::Object(staying)));
    assert!(cands.contains(&Entity::Object(leaving)));
    assert_eq!(t.counters(staying, "phylactery"), 1);
}

#[test]
fn a_creature_another_entering_permanent_devours_cant_be_chosen_to_change_zones() {
    // CR 614.13a: a creature Thunder-Thrash Elder (devour 3) devours as it enters is leaving
    // the battlefield at the same time as the permanents entering with it: another one's
    // "as this enters, sacrifice any number of creatures" can't choose it.
    cr!("614.13a");
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    let mut t = TestGame::new(2);
    let devoured = t.battlefield(P0, "Runeclaw Bear");
    let other = t.battlefield(P0, "Grizzly Bears");
    let elder = t.hand(P0, "Thunder-Thrash Elder");
    let sacrificer = creature_with(
        "Sacrificer",
        1,
        1,
        &[Color::Red],
        vec![replacement(
            ReplacementEvent::EntersBattlefield(Filter::Source),
            ReplacementAction::AsEnters(Box::new(Effect::seq(vec![
                Effect::Store {
                    var: 20,
                    sel: Sel::Choose {
                        chooser: PlayerRef::You,
                        filter: Filter::creature().you_control().other(),
                        count: Value::c(99),
                        up_to: true,
                        store: None,
                    },
                },
                Effect::SacrificeObjects { what: Sel::Var(20) },
            ]))),
        )],
    );
    let sac = t.custom(P0, sacrificer, Zone::Hand(P0));
    t.answer_choose(P0, &[Entity::Object(devoured)]);
    t.answer_choose(P0, &[Entity::Object(other)]);
    t.g.move_objects(vec![to_battlefield(elder, P0), to_battlefield(sac, P0)]);
    let asked: Vec<Vec<Entity>> = t
        .asked()
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(asked[0].contains(&Entity::Object(devoured)));
    assert_eq!(asked[1], vec![Entity::Object(other)]);
    assert!(!t.on_battlefield(devoured));
    assert!(!t.on_battlefield(other));
    let elder = t.named_on_battlefield("Thunder-Thrash Elder")[0];
    assert_eq!(t.counters(elder, counters::PLUS1), 3);
}

#[test]
fn the_same_object_cant_be_chosen_twice() {
    // CR 614.13a: when applying two effects that each have a player sacrifice creatures as
    // a permanent enters (devour-like), the same creature can't be chosen for both.
    cr!("614.13a");
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Runeclaw Bear");
    let devour = |n: i32| {
        replacement(
            ReplacementEvent::EntersBattlefield(Filter::Source),
            ReplacementAction::AsEnters(Box::new(Effect::seq(vec![
                Effect::Store {
                    var: 20,
                    sel: Sel::Choose {
                        chooser: PlayerRef::You,
                        filter: Filter::creature().you_control().other(),
                        count: Value::c(99),
                        up_to: true,
                        store: None,
                    },
                },
                Effect::SacrificeObjects { what: Sel::Var(20) },
                Effect::AddCounters {
                    what: Sel::This,
                    kind: counters::PLUS1.into(),
                    n: Value::Mul(
                        Box::new(Value::CountSel(Box::new(Sel::Var(20)))),
                        Box::new(Value::c(n)),
                    ),
                },
            ]))),
        )
    };
    let elder = creature_with("Elder", 1, 1, &[Color::Red], vec![devour(3), devour(5)]);
    t.answer_choose(P0, &[Entity::Object(bear)]);
    t.answer_choose(P0, &[Entity::Object(bear)]);
    let e = t.custom(P0, elder, Zone::Hand(P0));
    let e = t.g.move_object_ev(to_battlefield(e, P0)).unwrap();
    let n = t.counters(e, counters::PLUS1);
    assert!(n == 3 || n == 5, "got {n} counters");
    assert!(!t.on_battlefield(bear));
}

/// What replaces a land's entering, or is done as an enchantment enters, can't use an object
/// that is leaving or entering at the same time either.
#[test]
fn lands_leaving_as_lotus_vale_or_overlaid_terrain_enters_arent_sacrificed_for_it() {
    // Lotus Vale: "If this land would enter, sacrifice two untapped lands instead. If you
    // do, put this land onto the battlefield. If you don't, put it into its owner's
    // graveyard." Overlaid Terrain: "As this enchantment enters, sacrifice all lands you
    // control." Either enters as a Forest returns to its owner's hand: the Forest is still
    // on the battlefield, but it can't be sacrificed.
    cr!("614.13a", "614.6", "614.1c", "118.3");
    interp!(
        "what-moves-with-an-entering-permanent-isnt-used-for-its-entering",
        "enter-sacrifice-instead-partial"
    );
    for name in ["Lotus Vale", "Overlaid Terrain"] {
        for leaving_first in [true, false] {
            // (With one other land, Lotus Vale can't be put onto the battlefield.)
            for others in [2, 1] {
                let mut t = TestGame::new(2);
                let forest = t.battlefield(P0, "Forest");
                let lands: Vec<ObjectId> =
                    (0..others).map(|_| t.battlefield(P0, "Swamp")).collect();
                let card = t.hand(P0, name);
                let leave = MoveEv {
                    to: Zone::Hand(P0),
                    etb: EtbInfo::default(),
                    ..to_battlefield(forest, P0)
                };
                let mut moves = vec![leave, to_battlefield(card, P0)];
                if !leaving_first {
                    moves.reverse();
                }
                t.answer_choose(P0, &[Entity::Object(forest), Entity::Object(lands[0])]);
                t.g.move_objects(moves);
                t.settle();
                let case = format!("{name}, {leaving_first}, {others} other lands");
                assert_eq!(t.zone(t.g.current(forest)), Zone::Hand(P0), "{case}");
                let enters = name == "Overlaid Terrain" || others == 2;
                for l in &lands {
                    // (One land isn't sacrificed for Lotus Vale, which needs two.)
                    let zone = if enters {
                        Zone::Graveyard(P0)
                    } else {
                        Zone::Battlefield
                    };
                    assert_eq!(t.zone(t.g.current(*l)), zone, "{case}");
                }
                assert_eq!(
                    t.named_on_battlefield(name).len(),
                    enters as usize,
                    "{case}"
                );
                assert_eq!(t.in_graveyard(P0, name), !enters, "{case}");
            }
        }
    }
}

#[test]
fn lotus_vale_takes_the_lands_of_the_player_it_enters_under() {
    // P1's Lotus Vale is put onto the battlefield under P0's control: P0 sacrifices two
    // lands, or, with only one, sacrifices nothing and the Vale goes to P1's graveyard.
    cr!("614.12", "701.21a", "118.3");
    interp!("enter-sacrifice-instead-partial");
    for (lands, entered) in [(1, 0), (2, 1)] {
        let mut t = TestGame::new(2);
        let vale = t.hand(P1, "Lotus Vale");
        t.lands(P0, "Forest", lands);
        t.lands(P1, "Swamp", 3);
        t.g.move_object_ev(to_battlefield(vale, P0));
        t.settle();
        let vales = t.named_on_battlefield("Lotus Vale");
        assert_eq!(vales.len(), entered, "{}", t.dump_log());
        assert!(vales.iter().all(|v| t.obj_now(*v).controller == P0));
        assert_eq!(t.in_graveyard(P1, "Lotus Vale"), entered == 0);
        assert_eq!(t.named_on_battlefield("Forest").len(), lands - 2 * entered);
        assert_eq!(t.named_on_battlefield("Swamp").len(), 3);
    }
}

#[test]
fn a_land_card_entering_with_mox_diamond_cant_be_discarded_for_it() {
    // Mox Diamond: "If this artifact would enter, you may discard a land card instead. If
    // you do, put this artifact onto the battlefield. If you don't, put it into its owner's
    // graveyard." It enters from the hand with a Forest: only another land card can be
    // discarded, and with none its controller isn't offered to.
    cr!("614.13a", "614.6", "608.2d");
    interp!("what-moves-with-an-entering-permanent-isnt-used-for-its-entering");
    for with_swamp in [true, false] {
        for mox_first in [true, false] {
            let mut t = TestGame::new(2);
            let mox = t.hand(P0, "Mox Diamond");
            let forest = t.hand(P0, "Forest");
            if with_swamp {
                t.hand(P0, "Swamp");
            }
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(forest)]);
            let mut moves = vec![to_battlefield(mox, P0), to_battlefield(forest, P0)];
            if !mox_first {
                moves.reverse();
            }
            t.g.move_objects(moves);
            t.settle();
            let case = format!("with a Swamp: {with_swamp}, {mox_first}");
            let offered = |(_, d): &(PlayerId, Decision)| matches!(d, Decision::YesNo { .. });
            assert_eq!(t.asked().iter().any(offered), with_swamp, "{case}");
            assert_eq!(t.named_on_battlefield("Forest").len(), 1, "{case}");
            assert_eq!(t.in_graveyard(P0, "Swamp"), with_swamp, "{case}");
            assert_eq!(
                t.named_on_battlefield("Mox Diamond").len(),
                with_swamp as usize,
                "{case}"
            );
            assert_eq!(t.in_graveyard(P0, "Mox Diamond"), !with_swamp, "{case}");
        }
    }
}

/// CR 614.13a: a cost paid as a permanent enters, or cards discarded, can't use an object
/// entering or leaving at the same time.
#[test]
fn what_moves_with_an_entering_creature_cant_pay_for_its_entering() {
    cr!("614.13a", "614.1c", "118.3");
    // A custom creature: "As this creature enters, you may [cost]. If you do, it enters with
    // two +1/+1 counters on it." The Bears go to their owner's hand (from the hand: to the
    // graveyard) as it enters; only a Hill Giant can be used.
    for (cost, from) in [
        ("sacrifice a creature", Zone::Battlefield),
        (
            "exile a creature card from your graveyard",
            Zone::Graveyard(P0),
        ),
        ("discard a creature card", Zone::Hand(P0)),
    ] {
        let text = format!(
            "As this creature enters, you may {cost}. If you do, it enters with two +1/+1 \
             counters on it."
        );
        let put = |t: &mut TestGame, name: &str| match from {
            Zone::Battlefield => t.battlefield(P0, name),
            Zone::Hand(_) => t.hand(P0, name),
            _ => t.graveyard(P0, name),
        };
        for with_giant in [true, false] {
            let mut t = TestGame::new(2);
            let bears = put(&mut t, "Grizzly Bears");
            let giant = with_giant.then(|| put(&mut t, "Hill Giant"));
            let def = custom_card("Test Ooze", "Creature — Ooze", Some((2, 2)), &text);
            let ooze = t.custom(P0, def, Zone::Hand(P0));
            let to = match from {
                Zone::Hand(_) => Zone::Graveyard(P0),
                _ => Zone::Hand(P0),
            };
            let leave = MoveEv {
                to,
                etb: EtbInfo::default(),
                ..to_battlefield(bears, P0)
            };
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(bears)]);
            t.g.move_objects(vec![leave, to_battlefield(ooze, P0)]);
            t.settle();
            let case = format!("{cost}, with a Hill Giant: {with_giant}");
            assert_eq!(t.zone(bears), to, "{case}");
            let ooze = t.named_on_battlefield("Test Ooze")[0];
            assert_eq!(t.counters(ooze, "+1/+1"), 2 * with_giant as u32, "{case}");
            match giant {
                Some(giant) => assert_ne!(t.zone(giant), from, "{case}"),
                // The player isn't asked whether to pay what can't be paid.
                None => assert!(t.asked().is_empty(), "{case}"),
            }
        }
    }
}

#[test]
fn cards_entering_with_a_permanent_arent_discarded_as_it_enters() {
    // Indominus Rex, Alpha: "As Indominus Rex enters, discard any number of creature cards.
    // It enters with a flying counter on it if a card discarded this way has flying. ..."
    // Heightened Awareness: "As this enchantment enters, discard your hand." A custom
    // creature: "As this creature enters, discard a card." A Serra Angel enters from the
    // hand with it (Ugin, the Spirit Dragon: "put up to seven permanent cards from your hand
    // onto the battlefield").
    cr!("614.13a", "614.1c");
    interp!("entering-cards-arent-discarded-with-the-hand");
    for name in ["Indominus Rex, Alpha", "Heightened Awareness", "Test Ooze"] {
        for angel_first in [true, false] {
            let mut t = TestGame::new(2);
            let card = if name == "Test Ooze" {
                let text = "As this creature enters, discard a card.";
                let def = custom_card(name, "Creature — Ooze", Some((2, 2)), text);
                t.custom(P0, def, Zone::Hand(P0))
            } else {
                t.hand(P0, name)
            };
            let angel = t.hand(P0, "Serra Angel");
            let hawk = t.hand(P0, "Vampire Nighthawk");
            if name == "Indominus Rex, Alpha" {
                t.answer_choose(P0, &[Entity::Object(hawk)]);
            }
            let mut moves = vec![to_battlefield(card, P0), to_battlefield(angel, P0)];
            if angel_first {
                moves.reverse();
            }
            t.g.move_objects(moves);
            assert_eq!(t.zone(angel), Zone::Battlefield, "{name}, {angel_first}");
            assert!(t.in_graveyard(P0, "Vampire Nighthawk"));
            if name == "Indominus Rex, Alpha" {
                // Only the Nighthawk ("Flying, deathtouch, lifelink") is offered.
                let offered = t.asked().into_iter().find_map(|(_, d)| match d {
                    Decision::ChooseEntities { candidates, .. } => Some(candidates),
                    _ => None,
                });
                assert_eq!(offered, Some(vec![Entity::Object(hawk)]), "{angel_first}");
                let rex = t.named_on_battlefield(name)[0];
                assert_eq!(t.counters(rex, "deathtouch"), 1);
                assert_eq!(t.counters(rex, "vigilance"), 0);
            }
        }
    }
}

#[test]
fn cards_entering_from_a_library_arent_milled_by_their_own_entry() {
    // CR 614.13b: while applying an effect that modifies how a permanent enters, another
    // effect mills cards; cards entering the battlefield from that library at the same
    // time aren't milled.
    cr!("614.13b");
    let mut t = TestGame::new(2);
    let miller = creature_with(
        "Mill Beast",
        2,
        2,
        &[],
        vec![replacement(
            ReplacementEvent::EntersBattlefield(Filter::Source),
            ReplacementAction::AsEnters(Box::new(Effect::Mill {
                who: PlayerRef::You,
                n: Value::c(1),
            })),
        )],
    );
    let under = t.custom(P0, creature("Under", 1, 1, &[]), Zone::Library(P0));
    let second = t.custom(P0, creature("Second", 1, 1, &[]), Zone::Library(P0));
    let top = t.custom(P0, miller, Zone::Library(P0));
    // Put the top two cards onto the battlefield simultaneously.
    t.g.move_objects(vec![to_battlefield(top, P0), to_battlefield(second, P0)]);
    assert_eq!(t.named_on_battlefield("Second").len(), 1);
    assert!(t.in_graveyard(P0, "Under"));
    let _ = under;
}

#[test]
fn replacement_exile_is_linked_to_its_source() {
    // CR 614.14: Void Maw's "If another creature would die, exile it instead" and "Put a
    // card exiled with Void Maw into its owner's graveyard: ..." are linked; the second
    // refers only to cards exiled by the first.
    cr!("614.14");
    let mut t = TestGame::new(2);
    let exile_instead = AbilityDef::with_link(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(
            ReplacementDef {
                event: ReplacementEvent::Dies(Filter::creature().other()),
                action: ReplacementAction::MoveInstead(Destination::zone(ZoneKind::Exile)),
                self_replacement: false,
                optional: false,
            },
        ))),
        "If another creature would die, exile it instead.",
        1,
    );
    let pump = AbilityDef::with_link(
        AbilityKind::Activated(ActivatedAbility::new(
            Cost::free(),
            Body::effect(Effect::seq(vec![
                Effect::Store {
                    var: 20,
                    sel: Sel::Choose {
                        chooser: PlayerRef::You,
                        filter: Filter::and(vec![
                            Filter::In(Box::new(Sel::Linked)),
                            Filter::InZone(ZoneKind::Exile),
                        ]),
                        count: Value::c(1),
                        up_to: false,
                        store: None,
                    },
                },
                Effect::Move {
                    what: Sel::Var(20),
                    to: Destination::zone(ZoneKind::Graveyard),
                },
                Effect::If {
                    cond: Condition::PrevAffectedAny,
                    then: Box::new(Effect::Modify {
                        what: Sel::This,
                        mods: vec![pt(2, 2)],
                        duration: Duration::EndOfTurn,
                    }),
                    otherwise: Box::new(Effect::Noop),
                },
            ])),
        )),
        "Put a card exiled with Void Maw into its owner's graveyard: +2/+2.",
        1,
    );
    let maw = t.custom(
        P0,
        creature_with("Void Maw", 4, 5, &[Color::Black], vec![exile_instead, pump]),
        Zone::Battlefield,
    );
    // A card exiled some other way isn't linked.
    let other = t.graveyard(P1, "Hill Giant");
    t.g.exile_object(other, None);
    let bear = t.battlefield(P1, "Grizzly Bears");
    resolve_effect(
        &mut t,
        P0,
        vec![target_creature()],
        &[Entity::Object(bear)],
        Effect::Destroy {
            what: Sel::Target(0),
            no_regen: false,
        },
    );
    assert!(t.in_exile("Grizzly Bears"));
    let linked = t.obj_now(maw).linked.get(&1).cloned().unwrap_or_default();
    assert_eq!(linked.len(), 1);
    assert_eq!(t.obj_now(linked[0]).chars.name, "Grizzly Bears");
    t.activate(P0, maw, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(t.pt(maw), (6, 7));
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert!(t.in_exile("Hill Giant"));
}
