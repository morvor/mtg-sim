//! verified-gap-5: spells of mixed kinds, part 1: counterspells ("unless its controller pays"
//! an amount counted on the battlefield, in a hand or in mana costs; "if it was a legendary
//! spell"; gift), detain, goad, earthbend, exchanges of control and Clues. The helpers the
//! other `vg5_other_*` files use are here.

#![allow(dead_code)]

use super::vg5_common::*;
use super::vg5_exile::target_bounds;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color, Supertype};
use mtg_engine::*;

/// Puts the lands that make the mana `m` spells ("UCC": one blue, two colorless) onto `p`'s
/// battlefield.
pub fn mana(t: &mut TestGame, p: PlayerId, m: &str) -> Vec<ObjectId> {
    m.chars()
        .map(|c| {
            let l = match c {
                'W' => "Plains",
                'U' => "Island",
                'B' => "Swamp",
                'R' => "Mountain",
                'G' => "Forest",
                'C' => "Wastes",
                _ => panic!("no mana {c:?}"),
            };
            t.battlefield(p, l)
        })
        .collect()
}

/// The ways `p` could cast `card` now, with the mana available.
pub fn ways(t: &mut TestGame, p: PlayerId, card: ObjectId) -> Vec<CastMethod> {
    t.g.recompute();
    t.g.turn.priority = Some(p);
    t.g.legal_actions(p)
        .into_iter()
        .filter_map(|a| match a {
            Action::Cast { card: c, method } if c == card => Some(method),
            _ => None,
        })
        .collect()
}

/// `p` casts `name` from hand (paid with the lands `pay` adds), one target per slot; the
/// spell stays on the stack.
pub fn on_stack(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) -> ObjectId {
    let c = pay(t, p, name);
    for e in targets {
        t.answer_targets(p, &[*e]);
    }
    t.cast(p, c).go()
}

/// Whether the spell `id` was countered (it didn't resolve).
pub fn countered(t: &TestGame, id: ObjectId) -> bool {
    let ev = &t.g.turn_events;
    let c = ev
        .iter()
        .any(|e| matches!(e, Event::Countered { what, .. } if *what == id));
    let r = ev
        .iter()
        .any(|e| matches!(e, Event::SpellResolved { spell } if *spell == id));
    assert!(c != r, "the spell was countered or it resolved");
    c
}

/// How many decisions of `p` match `f`.
pub fn asked_of(t: &TestGame, p: PlayerId, f: impl Fn(&Decision) -> bool) -> usize {
    t.asked().iter().filter(|(q, d)| *q == p && f(d)).count()
}

/// Queues the color `c` as `p`'s answer to "choose a color".
pub fn pick_color(t: &mut TestGame, p: PlayerId, c: Color) {
    let i = Color::ALL.iter().position(|x| *x == c).expect("a color");
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// The colors of `id` now.
pub fn colors(t: &mut TestGame, id: ObjectId) -> Vec<Color> {
    t.g.recompute();
    t.obj_now(id).chars.colors.iter().collect()
}

/// The creatures that could be declared as attackers at the last declaration, each with what
/// it could attack.
pub fn attack_options(t: &TestGame) -> Vec<(ObjectId, Vec<Entity>)> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::DeclareAttackers { options } => Some(options),
            _ => None,
        })
        .expect("no attack declaration")
}

/// The creatures that could be declared as blockers at the last declaration, each with the
/// attackers it could block.
pub fn block_options(t: &TestGame) -> Vec<(ObjectId, Vec<ObjectId>)> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::DeclareBlockers { options } => Some(options),
            _ => None,
        })
        .expect("no block declaration")
}

/// Who controls `id`.
pub fn ctrl(t: &mut TestGame, id: ObjectId) -> PlayerId {
    t.g.recompute();
    t.obj_now(id).controller
}

/// Makes `p` the owner of the permanent `id`, whoever controls it.
pub fn owned_by(t: &mut TestGame, id: ObjectId, p: PlayerId) {
    t.g.objects[id.0 as usize].owner = p;
}

/// The mana of type `m` in `p`'s pool.
pub fn pool(t: &TestGame, p: PlayerId, m: ManaType) -> usize {
    t.g.player(p).mana_pool.count(m) as usize
}

/// P1's Grizzly Bears spell meets P0's counterspell `n` ("counter target spell unless its
/// controller pays ...") on the board `board` while P1 has `spare` more mana (Wastes) and is
/// willing to pay or not. Returns whether the Bears were countered, how much of the spare
/// mana was spent, and whether P1 was asked to pay.
fn tax(n: &str, board: fn(&mut TestGame), spare: usize, pays: bool) -> (bool, usize, bool) {
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let s = on_stack(&mut t, P1, "Grizzly Bears", &[]);
    let wastes = t.lands(P1, "Wastes", spare);
    let perm = t.battlefield(P1, "Hill Giant");
    board(&mut t);
    let c = pay(&mut t, P0, n);
    t.cast(P0, c).target(s).go();
    offers(&t, &[obj(s)], &[obj(perm), pl(P1)]);
    let yes_no = |d: &Decision| matches!(d, Decision::YesNo { .. });
    let before = [P0, P1].map(|p| asked_of(&t, p, yes_no));
    t.answer_yes(P1, pays);
    t.resolve_all();
    assert_eq!(asked_of(&t, P0, yes_no), before[0], "not {n}'s controller");
    assert!(t.in_graveyard(P0, n), "{n} resolved");
    let c = countered(&t, s);
    assert_eq!(t.in_graveyard(P1, "Grizzly Bears"), c);
    assert_eq!(t.on_battlefield(s), !c);
    let spent = wastes.iter().filter(|w| t.obj_now(**w).tapped).count();
    (c, spent, asked_of(&t, P1, yes_no) > before[1])
}

/// On the board `board`, the counterspell `n` asks P1 for exactly `due` mana: paid, declined,
/// with just enough mana and with one too little.
fn taxes(n: &str, board: fn(&mut TestGame), due: usize) {
    assert_eq!(tax(n, board, due + 2, true), (false, due, true), "paid");
    assert_eq!(tax(n, board, due + 2, false), (true, 0, true), "declined");
    assert_eq!(tax(n, board, due, true), (false, due, true), "just enough");
    if due > 0 {
        let (c, spent, _) = tax(n, board, due - 1, true);
        assert_eq!((c, spent), (true, 0), "{} mana isn't enough", due - 1);
    }
}

#[test]
fn vg5_counter_unless_pays_a_count() {
    cr!("701.6a", "118.12a", "608.2h");
    cases(&[
        // "Counter target spell unless its controller pays {1} for each artifact you
        // control."
        ("Override", |t, n| {
            taxes(
                n,
                |t| {
                    // Three artifacts of P0's, one a creature and one a land.
                    for a in ["Bonesplitter", "Ornithopter", "Darksteel Citadel"] {
                        t.battlefield(P0, a);
                    }
                    t.battlefield(P0, "Glorious Anthem");
                    t.battlefield(P0, "Grizzly Bears");
                    t.battlefield(P1, "Bonesplitter");
                    t.hand(P0, "Bonesplitter");
                },
                3,
            );
            // Counted as it resolves: one of the two artifacts is gone by then.
            t.set_step(P1, Step::PrecombatMain);
            let s = on_stack(t, P1, "Grizzly Bears", &[]);
            t.lands(P1, "Wastes", 2);
            t.battlefield(P0, "Bonesplitter");
            let gone = t.battlefield(P0, "Ornithopter");
            on_stack(t, P0, n, &[obj(s)]);
            t.g.destroy(gone, None);
            t.answer_yes(P1, true);
            t.resolve_all();
            assert!(!countered(t, s));
            assert_eq!(untapped(t, P1, "Wastes"), 1, "{{1}} for the one left");
        }),
        // "Domain — Counter target spell unless its controller pays {1} for each basic land
        // type among lands you control."
        ("Evasive Action", |_, n| {
            cr!("305.6");
            ruling!(
                "Evasive Action",
                "not how many lands you control or how many of any type"
            );
            ruling!(
                "Evasive Action",
                "Land types other than basic land types (such as Desert) don't contribute"
            );
            taxes(
                n,
                |t| {
                    // With the Island that pays for it: Island, Plains and Forest.
                    t.battlefield(P0, "Tundra");
                    t.lands(P0, "Forest", 3);
                    // A land type that isn't basic, and a basic land without a type (Wastes
                    // pays for it too).
                    t.battlefield(P0, "Desert");
                    t.hand(P0, "Swamp");
                    let theirs = t.battlefield(P1, "Mountain");
                    t.g.tap(theirs);
                },
                3,
            );
        }),
        // "Counter target spell unless its controller pays {1} for each blue permanent you
        // control."
        ("Spell Syphon", |_, n| {
            cr!("105.2");
            taxes(
                n,
                |t| {
                    // Blue: a creature, an enchantment, a blue and black artifact creature.
                    // The Island that pays for it isn't blue.
                    for b in ["Air Elemental", "Propaganda", "Baleful Strix"] {
                        t.battlefield(P0, b);
                    }
                    t.battlefield(P0, "Grizzly Bears");
                    t.battlefield(P0, "Bonesplitter");
                    t.battlefield(P1, "Air Elemental");
                    t.graveyard(P0, "Air Elemental");
                },
                3,
            );
        }),
        // "Counter target spell unless its controller pays {1} for each card in your hand."
        ("Oppressive Will", |_, n| {
            taxes(
                n,
                |t| {
                    // Three cards of P0's; the Will itself left the hand. P1 has one.
                    for c in ["Forest", "Shock", "Grizzly Bears"] {
                        t.hand(P0, c);
                    }
                    t.hand(P1, "Shock");
                    t.graveyard(P0, "Shock");
                },
                3,
            );
        }),
        // "Counter target spell unless its controller pays {2} for each Wizard on the
        // battlefield."
        ("Ixidor's Will", |_, n| {
            taxes(
                n,
                |t| {
                    // One Wizard of each player's.
                    t.battlefield(P0, "Prodigal Sorcerer");
                    t.battlefield(P1, "Fugitive Wizard");
                    t.battlefield(P0, "Grizzly Bears");
                    t.hand(P0, "Fugitive Wizard");
                    t.graveyard(P1, "Fugitive Wizard");
                },
                4,
            );
        }),
        // "Counter target spell unless its controller pays {X}, where X is your devotion to
        // blue."
        ("Thassa's Rebuff", |_, n| {
            cr!("700.5");
            ruling!(
                "Thassa's Rebuff",
                "Hybrid mana symbols, monocolored hybrid mana symbols, and Phyrexian mana symbols do count"
            );
            ruling!(
                "Thassa's Rebuff",
                "Mana symbols in the text boxes of permanents you control don't count"
            );
            ruling!(
                "Thassa's Rebuff",
                "Numeric mana symbols ({0}, {1}, and so on) in mana costs of permanents you control don't count"
            );
            taxes(
                n,
                |t| {
                    // {3}{U}{U}, {3}{U/R}, {2}{U/P}, {2/W}{2/U}{2/B}{2/R}{2/G}: 2 + 1 + 1 + 1.
                    for b in [
                        "Air Elemental",
                        "Shrewd Hatchling",
                        "Spined Thopter",
                        "Reaper King",
                    ] {
                        t.battlefield(P0, b);
                    }
                    // {2}, with {U} in its text; {1}{G}; an opponent's; a card in hand.
                    t.battlefield(P0, "Azorius Signet");
                    t.battlefield(P0, "Grizzly Bears");
                    t.battlefield(P1, "Air Elemental");
                    t.hand(P0, "Air Elemental");
                },
                5,
            );
        }),
    ]);
}

#[test]
fn vg5_counter_unless_pays_zero() {
    cr!("118.5", "118.12a");
    // With nothing to count, the cost is {0}: P1 may pay it, but it isn't paid automatically.
    cases(&[
        ("Override", |_, n| taxes(n, |_| {}, 0)),
        ("Spell Syphon", |_, n| taxes(n, |_| {}, 0)),
        ("Oppressive Will", |_, n| taxes(n, |_| {}, 0)),
        ("Ixidor's Will", |_, n| taxes(n, |_| {}, 0)),
        ("Thassa's Rebuff", |_, n| taxes(n, |_| {}, 0)),
    ]);
}

#[test]
fn vg5_counter_with_a_condition() {
    cr!("701.6a", "608.2c", "115.1");
    cases(&[
        // "Counter target creature spell. If it was a legendary spell, the Ring tempts you."
        ("Glorious Gale", |_, n| {
            cr!("701.54a", "701.54c", "101.2");
            ruling!(
                "Glorious Gale",
                "Each time the Ring tempts you, you must choose a creature if you control one."
            );
            ruling!(
                "Glorious Gale",
                "The Ring can tempt you even if you don't control a creature."
            );
            use mtg_engine::kwa::ring::ring_bearer;
            // `spell` of P1's is countered or not; P0's creatures, if any; the Ring's level.
            let go = |spell: &str, mine: bool| {
                let mut t = TestGame::new(2);
                t.set_step(P1, Step::PrecombatMain);
                let theirs = t.battlefield(P1, "Hill Giant");
                let s = on_stack(&mut t, P1, spell, &[]);
                let other = on_stack(&mut t, P1, "Raise the Alarm", &[]);
                let cs = if mine {
                    ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P0, c))
                } else {
                    [theirs; 2]
                };
                t.answer_choose(P0, &[obj(cs[1])]);
                on_stack(&mut t, P0, n, &[obj(s)]);
                offers(&t, &[obj(s)], &[obj(other), obj(theirs)]);
                t.resolve_all();
                assert!(!countered(&t, other));
                let level = t.g.player(P0).ring_level;
                let bearer = ring_bearer(&t.g, P0);
                if mine && level > 0 {
                    let mut o = last_offered(&t);
                    o.sort();
                    assert_eq!(o, cs.map(obj), "P0's creatures");
                    assert_eq!(bearer, Some(cs[1]));
                    t.g.recompute();
                    let legendary = |id| {
                        t.obj_now(id)
                            .chars
                            .supertypes
                            .contains(Supertype::Legendary)
                    };
                    assert!(legendary(cs[1]) && !legendary(cs[0]));
                } else {
                    assert_eq!(bearer, None);
                }
                assert_eq!(t.g.player(P1).ring_level, 0, "the Ring tempts P0");
                (countered(&t, s), level)
            };
            assert_eq!(go("Isamaru, Hound of Konda", true), (true, 1));
            assert_eq!(go("Isamaru, Hound of Konda", false), (true, 1));
            assert_eq!(go("Savannah Lions", true), (true, 0), "not legendary");
            // "This spell can't be countered.": it was a legendary spell all the same.
            assert_eq!(go("Surrak Dragonclaw", true), (false, 1));
        }),
        // "Gift a card / Counter target creature spell. If the gift was promised, instead
        // counter target spell."
        ("Long River's Pull", |_, n| {
            cr!("702.174a", "702.174e", "702.174j");
            ruling!(
                "Long River's Pull",
                "This happens before any of the spell's other effects would take place."
            );
            ruling!(
                "Long River's Pull",
                "is countered, doesn't resolve (perhaps because all of its targets are illegal), or is otherwise removed from the stack, the gift won't be given"
            );
            let start = |promise: bool, creature: bool| {
                let mut t = TestGame::new(3);
                t.set_step(P1, Step::PrecombatMain);
                let c = on_stack(&mut t, P1, "Grizzly Bears", &[]);
                let i = on_stack(&mut t, P1, "Raise the Alarm", &[]);
                t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(promise));
                if promise {
                    t.answer_choose(P0, &[pl(P2)]);
                }
                let choices = target_choices(&t, P0).len();
                let s = if creature { c } else { i };
                let pull = on_stack(&mut t, P0, n, &[obj(s)]);
                assert_eq!(target_choices(&t, P0).len(), choices + 1, "one target");
                if promise {
                    assert_eq!(last_offered(&t), [pl(P1), pl(P2)], "an opponent");
                    offers(&t, &[obj(c), obj(i)], &[]);
                } else {
                    offers(&t, &[obj(c)], &[obj(i)]);
                }
                assert_eq!(t.hand_size(P2), 0, "nothing is given yet");
                (t, c, i, pull)
            };
            let hands = |t: &TestGame| [P0, P1, P2].map(|p| t.hand_size(p));
            let (mut t, c, i, _) = start(false, true);
            t.resolve_all();
            assert!(countered(&t, c) && !countered(&t, i));
            assert_eq!(hands(&t), [0, 0, 0], "no gift");
            for creature in [true, false] {
                let (mut t, c, i, _) = start(true, creature);
                t.resolve_all();
                assert_eq!((countered(&t, c), countered(&t, i)), (creature, !creature));
                assert_eq!(hands(&t), [0, 0, 1], "P2 draws a card");
                let at = |f: &dyn Fn(&Event) -> bool| {
                    t.g.turn_events.iter().position(f).expect("the event")
                };
                let drew = at(&|e| matches!(e, Event::Drew { player, .. } if *player == P2));
                let cd = at(&|e| matches!(e, Event::Countered { .. }));
                assert!(drew < cd, "the gift comes first");
            }
            // Countered: nothing is given.
            let (mut t, c, i, pull) = start(true, false);
            on_stack(&mut t, P1, "Counterspell", &[obj(pull)]);
            t.resolve_all();
            assert!(countered(&t, pull) && !countered(&t, c) && !countered(&t, i));
            assert_eq!(hands(&t), [0, 0, 0]);
        }),
    ]);
}

#[test]
fn vg5_detain_goad_earthbend() {
    cr!("608.2c");
    cases(&[
        // "Detain target creature an opponent controls. / Draw a card."
        ("Inaction Injunction", |t, n| {
            cr!("701.35a", "508.1c", "509.1b", "115.1");
            ruling!(
                "Inaction Injunction",
                "No one can activate any activated abilities, including mana abilities, of a detained permanent."
            );
            *t = TestGame::new(3);
            let elves = t.battlefield(P1, "Llanowar Elves");
            let other = t.battlefield(P1, "Llanowar Elves");
            let third = t.battlefield(P2, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            let hand = t.hand_size(P0);
            cast_resolve(t, P0, n, &[obj(elves)]);
            offers(
                t,
                &[obj(elves), obj(other), obj(third)],
                &[obj(mine), obj(axe)],
            );
            assert_eq!(t.hand_size(P0), hand + 1, "drew a card");
            assert!(t.activate(P1, elves, 0, &[]).is_err(), "no mana ability");
            // It can't block.
            t.attack(&[(mine, pl(P1))], &[(other, mine)]);
            assert_eq!(
                block_options(t).iter().map(|o| o.0).collect::<Vec<_>>(),
                [other]
            );
            t.resolve_all();
            assert!(!t.on_battlefield(other), "the other one could");
            // It can't attack in P1's turn, nor be used; another creature can.
            t.advance_to(P1, Step::PrecombatMain);
            let bears = t.battlefield(P1, "Grizzly Bears");
            assert!(t.activate(P1, elves, 0, &[]).is_err());
            t.attack(&[(bears, pl(P0))], &[]);
            assert_eq!(
                attack_options(t).iter().map(|o| o.0).collect::<Vec<_>>(),
                [bears]
            );
            assert_eq!(t.life(P0), 18);
            // It lasts through P2's turn, until P0's next turn.
            t.advance_to(P2, Step::End);
            assert!(t.activate(P1, elves, 0, &[]).is_err());
            t.advance_to(P0, Step::Upkeep);
            assert!(
                t.activate(P1, elves, 0, &[]).is_ok(),
                "until P0's next turn"
            );
            assert_eq!(pool(t, P1, ManaType::G), 1);
        }),
        // "This spell costs {1} less to cast for each opponent you attacked this turn. / Goad
        // all creatures your opponents control."
        ("Fast Forward", |t, n| {
            cr!("701.15a", "701.15b", "508.1d", "611.2c");
            ruling!(
                "Fast Forward",
                "it must attack a player other than the controller of the spell or ability that goaded it if able"
            );
            *t = TestGame::new(3);
            let mine = t.battlefield(P0, "Hill Giant");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P2, "Craw Wurm");
            let train = t.battlefield(P1, "Aradara Express");
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P1, "Grizzly Bears");
            let goaded = |t: &TestGame, id| t.obj_now(id).goaded_by.clone();
            assert_eq!((goaded(t, a), goaded(t, b)), (vec![P0], vec![P0]));
            assert_eq!((goaded(t, mine), goaded(t, late)), (vec![], vec![]));
            assert_eq!(goaded(t, train), vec![], "not a creature");
            // P1 declares no attack, then one at P0: the Giant attacks P2, the late Bears
            // needn't attack.
            t.advance_to(P1, Step::PrecombatMain);
            t.attack(&[], &[]);
            assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 20, 17]);
            // P2's Wurm attacks P1, whatever P2 declares.
            t.advance_to(P2, Step::PrecombatMain);
            t.attack(&[(b, pl(P0))], &[]);
            assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 14, 17]);
            // Until P0's next turn.
            t.advance_to(P0, Step::Upkeep);
            assert_eq!((goaded(t, a), goaded(t, b)), (vec![], vec![]));
            t.advance_to(P1, Step::PrecombatMain);
            t.attack(&[], &[]);
            assert_eq!(
                [P0, P1, P2].map(|p| t.life(p)),
                [20, 14, 17],
                "nobody attacks"
            );
            // {4}{R}, {1} less for each opponent attacked this turn, however many creatures
            // attacked them; attacking a planeswalker isn't attacking its controller.
            for (at, mana) in [([0, 0], 4), ([0, 1], 3), ([2, 2], 5)] {
                let mut t = TestGame::new(3);
                let jace = t.battlefield(P2, "Jace Beleren");
                let to = [pl(P1), pl(P2), obj(jace)];
                let attacks = at.map(|d| (t.battlefield(P0, "Hill Giant"), to[d]));
                t.attack(&attacks, &[]);
                t.advance_to(P0, Step::PostcombatMain);
                let c = t.hand(P0, n);
                t.lands(P0, "Mountain", mana - 1);
                assert_eq!(
                    ways(&mut t, P0, c),
                    vec![],
                    "{at:?}: {} is too little",
                    mana - 1
                );
                t.lands(P0, "Mountain", 1);
                assert_eq!(ways(&mut t, P0, c), [CastMethod::Normal]);
            }
        }),
        // "Earthbend X, where X is the number of Forests you control. / Flashback {5}{G}"
        ("Rockalanche", |t, n| {
            cr!("701.66a", "702.34a", "613.4b");
            ruling!(
                "Rockalanche",
                "It will also retain any mana abilities it had as a result of those subtypes."
            );
            ruling!(
                "Rockalanche",
                "Earthbend doesn't give the land you control a color."
            );
            ruling!(
                "Rockalanche",
                "You may target a land that is already a creature, perhaps because of a previous earthbend ability."
            );
            // Three Forests of P0's with the one that pays for it; one is a Swamp Forest.
            let island = t.battlefield(P0, "Island");
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Bayou");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Forest");
            t.g.objects[island.0 as usize].summoning_sick = true;
            t.g.tap(island);
            cast_resolve(t, P0, n, &[obj(island)]);
            offers(t, &[obj(island)], &[obj(theirs), obj(bears)]);
            t.g.untap(island);
            assert_eq!(t.counters(island, "+1/+1"), 3);
            assert_eq!(pt(t, island), (3, 3), "a 0/0 with three counters");
            assert!(is_a(t, island, CardType::Creature) && is_a(t, island, CardType::Land));
            assert!(kw(t, island, KeywordKind::Haste));
            assert!(t.obj_now(island).chars.has_subtype("Island"));
            assert_eq!(colors(t, island), vec![]);
            t.activate(P0, island, 0, &[])
                .expect("an Island with haste");
            assert_eq!(pool(t, P0, ManaType::U), 1);
            // With flashback, targeting it again: three more counters.
            let card = t.g.find_in_zone(Zone::Graveyard(P0), n)[0];
            mana(t, P0, "CCCCC");
            let fb = CastMethod::Keyword(KeywordKind::Flashback);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(ways(t, P0, card), [fb.clone()]);
            t.cast(P0, card).method(fb).target(island).go();
            t.resolve_all();
            assert_eq!(pt(t, island), (6, 6));
            assert_eq!(t.zone(card), Zone::Exile, "flashback");
            after_turn(t);
            assert_eq!(pt(t, island), (6, 6), "not only this turn");
            assert!(is_a(t, island, CardType::Creature) && kw(t, island, KeywordKind::Haste));
            // It dies: it comes back tapped, a plain Island.
            kill(t, island);
            let back = t.named_on_battlefield("Island");
            assert_eq!(back.len(), 1);
            assert!(tapped(t, back[0]) && ctrl(t, back[0]) == P0);
            assert!(!is_a(t, back[0], CardType::Creature));
            assert_eq!(t.counters(back[0], "+1/+1"), 0);
            // One that's a 3/3 until end of turn is a 0/0 now, and after it. X is 2.
            let mut t = TestGame::new(2);
            let ape = t.battlefield(P0, "Treetop Village");
            mana(&mut t, P0, "GC");
            t.activate(P0, ape, 1, &[]).expect("animated");
            t.resolve_all();
            assert_eq!(pt(&mut t, ape), (3, 3));
            cast_resolve(&mut t, P0, n, &[obj(ape)]);
            assert_eq!(pt(&mut t, ape), (2, 2));
            assert!(kw(&mut t, ape, KeywordKind::Trample));
            after_turn(&mut t);
            assert_eq!(pt(&mut t, ape), (2, 2));
            assert!(!kw(&mut t, ape, KeywordKind::Trample));
            // Exiled: so too. With one Forest, X is 1.
            let mut t = TestGame::new(2);
            let island = t.battlefield(P0, "Island");
            cast_resolve(&mut t, P0, n, &[obj(island)]);
            assert_eq!(pt(&mut t, island), (1, 1));
            t.g.move_object(island, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            let back = t.named_on_battlefield("Island");
            assert_eq!(back.len(), 1);
            assert!(tapped(&t, back[0]) && !is_a(&mut t, back[0], CardType::Creature));
            // Returned to hand: it stays there.
            let mut t = TestGame::new(2);
            let island = t.battlefield(P0, "Island");
            cast_resolve(&mut t, P0, n, &[obj(island)]);
            t.g.move_object(island, Zone::Hand(P0), MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(t.zone(island), Zone::Hand(P0));
        }),
    ]);
}

#[test]
fn vg5_exchanges_of_control() {
    cr!("701.12a", "701.12b", "115.1", "611.2a");
    cases(&[
        // "Exchange control of target land you control and target land an opponent controls.
        // (This effect lasts indefinitely.)"
        ("Political Trickery", |t, n| {
            *t = TestGame::new(3);
            let mine = t.battlefield(P0, "Swamp");
            let [a, b] = [P1, P2].map(|p| t.battlefield(p, "Mountain"));
            let bears = t.battlefield(P1, "Grizzly Bears");
            let own = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(mine), obj(b)]);
            let ch = target_choices(t, P0);
            assert!(ch[0].contains(&obj(mine)));
            assert!(![a, b, bears, own].iter().any(|x| ch[0].contains(&obj(*x))));
            assert!(ch[1].contains(&obj(a)) && ch[1].contains(&obj(b)));
            assert!(![mine, bears, own].iter().any(|x| ch[1].contains(&obj(*x))));
            assert_eq!([mine, a, b].map(|x| ctrl(t, x)), [P2, P1, P0]);
            assert_eq!(t.obj_now(mine).owner, P0);
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(
                [mine, a, b].map(|x| ctrl(t, x)),
                [P2, P1, P0],
                "indefinitely"
            );
            // One target gone: no part of the exchange happens.
            let mut t = TestGame::new(2);
            let mine = t.battlefield(P0, "Swamp");
            let theirs = t.battlefield(P1, "Mountain");
            on_stack(&mut t, P0, n, &[obj(mine), obj(theirs)]);
            t.g.move_object(theirs, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(ctrl(&mut t, mine), P0);
        }),
        // "Exchange control of two target creatures you don't control."
        ("Visions of Duplicity", |t, n| {
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Hill Giant");
            let same = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let axe = t.battlefield(P2, "Bonesplitter");
            let b = t.battlefield(P2, "Air Elemental");
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(a), obj(b)]);
            t.cast(P0, c).go();
            offers(t, &[obj(a), obj(b), obj(same)], &[obj(mine), obj(axe)]);
            assert_eq!(target_bounds(t), (2, 2), "of three");
            t.resolve_all();
            assert_eq!([a, b, same, mine].map(|x| ctrl(t, x)), [P2, P1, P1, P0]);
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            assert_eq!([a, b].map(|x| ctrl(t, x)), [P2, P1], "no duration");
            // Both controlled by the same player: nothing happens.
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(b), obj(same)]);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!([b, same].map(|x| ctrl(t, x)), [P1, P1]);
            // Two targets are needed.
            let mut t = TestGame::new(3);
            t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Hill Giant");
            let c = pay(&mut t, P0, n);
            assert_eq!(ways(&mut t, P0, c), vec![]);
            t.battlefield(P2, "Hill Giant");
            assert_eq!(ways(&mut t, P0, c), [CastMethod::Normal]);
        }),
        // Burglar's Plot {4}{U}: "Exchange control of two target nonland permanents that
        // share a card type. (Then exile this card. You may cast the creature later from
        // exile.)"
        ("Bilbo, Luckwearer // Burglar's Plot", |t, n| {
            cr!("716.3d", "205.2a");
            ruling!(
                "Bilbo, Luckwearer // Burglar's Plot",
                "If a spell is cast as an Adventure, its controller exiles it instead of putting it into its owner's graveyard as it resolves."
            );
            let plot = CastMethod::Half(1);
            // P0's Ornithopter shares artifact with the Axe and creature with the Bears.
            let thopter = t.battlefield(P0, "Ornithopter");
            let axe = t.battlefield(P1, "Bonesplitter");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            let lands = [P0, P1].map(|p| t.battlefield(p, "Forest"));
            // No other permanent is an enchantment: it can never be a target.
            let anthem = t.battlefield(P1, "Glorious Anthem");
            mana(t, P0, "UCCCC");
            let c = t.hand(P0, n);
            t.answer_targets(P0, &[obj(thopter), obj(axe)]);
            t.cast(P0, c).method(plot.clone()).go();
            offers(
                t,
                &[obj(thopter), obj(axe), obj(bears), obj(giant)],
                &[obj(lands[0]), obj(lands[1]), obj(anthem)],
            );
            // (Three of them are creatures.)
            assert_eq!(target_bounds(t), (2, 2));
            t.resolve_all();
            assert_eq!(
                [thopter, axe, bears, anthem].map(|x| ctrl(t, x)),
                [P1, P0, P1, P1]
            );
            // Then exiled; Bilbo may be cast from there, not Burglar's Plot.
            assert_eq!(t.zone(c), Zone::Exile);
            mana(t, P0, "UCCCC");
            let card = t.g.current(c);
            assert_eq!(ways(t, P0, card), [CastMethod::Normal]);
            t.cast(P0, card).go();
            t.resolve_all();
            assert!(t.on_battlefield(card));
            t.advance_to(P1, Step::Upkeep);
            assert_eq!([thopter, axe].map(|x| ctrl(t, x)), [P1, P0], "no duration");
            // Permanents that share no card type can't both be targets.
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Bonesplitter");
            t.battlefield(P1, "Glorious Anthem");
            mana(&mut t, P0, "UCCCC");
            let c = t.hand(P0, n);
            assert_eq!(ways(&mut t, P0, c), [CastMethod::Normal]);
            t.battlefield(P1, "Memnite");
            assert_eq!(ways(&mut t, P0, c), [CastMethod::Normal, plot]);
        }),
    ]);
}

/// An option that can never be a legal target isn't offered (CR 115.1, 601.2c).
#[test]
fn a_permanent_sharing_no_type_with_another_isnt_offered() {
    cr!("115.1", "601.2c");
    cases(&[("Bilbo, Luckwearer // Burglar's Plot", |t, n| {
        let a = t.battlefield(P0, "Grizzly Bears");
        let b = t.battlefield(P1, "Hill Giant");
        let anthem = t.battlefield(P1, "Glorious Anthem");
        mana(t, P0, "UCCCC");
        let c = t.hand(P0, n);
        t.answer_targets(P0, &[obj(a), obj(b)]);
        t.cast(P0, c).method(CastMethod::Half(1)).go();
        offers(t, &[obj(a), obj(b)], &[obj(anthem)]);
        t.resolve_all();
        assert_eq!([a, b, anthem].map(|x| ctrl(t, x)), [P1, P0, P1]);
        // With another enchantment it's offered, but it isn't exchanged for a creature.
        t.battlefield(P0, "Propaganda");
        mana(t, P0, "UCCCC");
        let c = t.hand(P0, n);
        t.answer_targets(P0, &[obj(b), obj(anthem)]);
        t.cast(P0, c).method(CastMethod::Half(1)).go();
        offers(t, &[obj(a), obj(b), obj(anthem)], &[]);
        t.resolve_all();
        assert_eq!(ctrl(t, anthem), P1);
    })]);
}

/// Uses a Clue of P0's (its only ability): {2}, sacrificed, a card.
fn crack(t: &mut TestGame, clue: ObjectId) {
    let hand = t.hand_size(P0);
    assert!(t.activate(P0, clue, 0, &[]).is_err(), "{{2}}");
    let l = mana(t, P0, "CC");
    t.activate(P0, clue, 0, &[]).expect("{2}, sacrifice it");
    assert!(!t.on_battlefield(clue) && tapped(t, l[0]) && tapped(t, l[1]));
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1, "a Clue draws a card");
}

#[test]
fn vg5_investigate() {
    cr!("701.16a", "111.10f");
    cases(&[
        // "Investigate. If this spell was cast from a graveyard, investigate twice instead. /
        // Flashback {3}{U}"
        ("Secrets of the Key", |t, n| {
            cr!("702.34a", "608.2c");
            ruling!(
                "Secrets of the Key",
                "A spell cast using flashback will always be exiled afterward"
            );
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve_all();
            let one = assert_tokens(t, P0, 1, "Clue", None, &[], CardType::Artifact);
            crack(t, one[0]);
            let card = t.g.current(c);
            assert_eq!(t.zone(card), Zone::Graveyard(P0));
            let fb = CastMethod::Keyword(KeywordKind::Flashback);
            mana(t, P0, "UCC");
            assert_eq!(ways(t, P0, card), vec![], "{{3}}{{U}}");
            mana(t, P0, "C");
            assert_eq!(ways(t, P0, card), [fb.clone()]);
            t.cast(P0, card).method(fb).go();
            assert_eq!(t.g.max_mana_available(P0), 0);
            t.resolve_all();
            assert_tokens(t, P0, 2, "Clue", None, &[], CardType::Artifact);
            assert_eq!(all_tokens(t, P1), vec![]);
            assert_eq!(t.zone(card), Zone::Exile);
        }),
        // Follow Him {X}{U}{U}: "Investigate X times. (Then exile this card. You may cast the
        // creature later from exile.)"
        ("James, Wandering Dad // Follow Him", |_, n| {
            cr!("107.3a", "716.3d");
            for x in [3, 0] {
                let mut t = TestGame::new(2);
                mana(&mut t, P0, &format!("UU{}", "C".repeat(x)));
                let c = t.hand(P0, n);
                t.cast(P0, c).method(CastMethod::Half(1)).x(x as i64).go();
                assert_eq!(t.g.max_mana_available(P0), 0, "{{X}}{{U}}{{U}}");
                t.resolve_all();
                let clues = assert_tokens(&t, P0, x, "Clue", None, &[], CardType::Artifact);
                if x > 0 {
                    crack(&mut t, clues[1]);
                    assert_eq!(all_tokens(&t, P0).len(), x - 1);
                }
                assert_eq!(t.zone(c), Zone::Exile);
                mana(&mut t, P0, "UCC");
                let card = t.g.current(c);
                assert_eq!(ways(&mut t, P0, card), [CastMethod::Normal]);
                t.cast(P0, card).go();
                t.resolve_all();
                assert!(t.on_battlefield(card));
                assert_eq!(pt(&mut t, card), (2, 4));
            }
        }),
    ]);
}
