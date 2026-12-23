//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries whose damage is
//! part of a sequence — a creature that deals damage equal to its power after a pump, a
//! sacrifice or a reveal that sets the amount, a counterspell that takes damage as its
//! price, a coin flip, a delayed or granted trigger. Each case checks every instruction,
//! the source and amount of the damage, and the false case of every condition.

use super::vg5_common::*;
use super::vg5_spell_damage::*;
use super::vg5_spell_tokens::flash_back;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::object::Zone;
use mtg_engine::reveal::{is_revealed, REVEALED};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The cards `p` revealed this turn, in order.
fn revealed_by(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.turn_events
        .iter()
        .filter_map(|e| match e {
            Event::Custom {
                name,
                player: Some(q),
                obj: Some(c),
                ..
            } if name == REVEALED && *q == p => Some(*c),
            _ => None,
        })
        .collect()
}

#[test]
fn your_creature_deals_the_damage() {
    cr!("608.2c", "608.2h", "115.1a", "120.3e");
    cases(&[
        // "As an additional cost to cast this spell, you may behold a Dragon. Target creature
        // you control deals damage equal to its power to target creature or planeswalker. If
        // a Dragon was beheld, surveil 2."
        ("Piercing Exhale", |t, n| {
            cr!("701.4a", "701.4b", "118.8", "701.25a");
            ruling!(
                "Piercing Exhale",
                "No matter what happens to that card or permanent after that, it was still beheld"
            );
            ruling!(
                "Piercing Exhale",
                "that card remains revealed from the time the spell is announced until the time it leaves the stack"
            );
            let setup = |t: &mut TestGame| {
                let d = dummies(t);
                let leech = t.battlefield(P0, "Gargantuan Leech");
                let drake = t.battlefield(P0, "Shivan Dragon");
                let hatch = t.hand(P0, "Utvara Hellkite");
                let shock = t.hand(P0, "Shock");
                let theirs = t.battlefield(P1, "Shivan Dragon");
                (d, leech, drake, hatch, shock, theirs)
            };
            let cast = |t: &mut TestGame, n: &str, behold: Option<ObjectId>, a, b| {
                let c = pay(t, P0, n);
                if let Some(x) = behold {
                    t.answer_choose(P0, &[obj(x)]);
                }
                t.cast(P0, c)
                    .kicked(behold.is_some())
                    .target(obj(a))
                    .target(obj(b))
                    .go()
            };
            // Beholding the Dragon permanent, which leaves before the spell resolves.
            let (d, leech, drake, hatch, shock, theirs) = setup(t);
            cast(t, n, Some(drake), leech, d.0);
            has(
                &last_offered(t),
                &[obj(drake), obj(hatch)],
                &[obj(shock), obj(leech), obj(theirs)],
            );
            has(
                &slot_from_end(t, 1),
                &[obj(leech), obj(drake)],
                &[obj(d.0), obj(theirs), obj(d.1)],
            );
            has(
                &slot_from_end(t, 0),
                &[obj(d.0), obj(d.1), obj(theirs), obj(drake)],
                &[obj(d.2), pl(P1)],
            );
            t.g.destroy(drake, None);
            t.resolve_all();
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), obj(leech)]), vec![5, 0, 0]);
            assert_eq!(t.life(P0), 25, "the creature (lifelink) dealt it");
            assert_eq!(surveils(t), vec![2], "a Dragon was beheld");
            // Beholding a Dragon card in hand: it's revealed until the spell leaves the
            // stack.
            *t = TestGame::new(2);
            let (d, leech, _, hatch, _, _) = setup(t);
            cast(t, n, Some(hatch), leech, d.1);
            assert!(is_revealed(&t.g, hatch));
            t.resolve_all();
            assert!(!is_revealed(&t.g, hatch) && is_in(t, hatch, Zone::Hand(P0)));
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1)]), vec![0, 5]);
            assert_eq!(surveils(t), vec![2]);
            // Not beholding.
            *t = TestGame::new(2);
            let (d, leech, ..) = setup(t);
            cast(t, n, None, leech, d.0);
            t.resolve_all();
            assert_eq!(damage(t, d.0), 5);
            assert_eq!(surveils(t), Vec::<usize>::new(), "no Dragon was beheld");
        }),
        // "Target creature you control gets +1/+0 until end of turn if you've cast another
        // instant or sorcery spell this turn. Then it deals damage equal to its power to up
        // to one target creature an opponent controls."
        ("Burrog Barrage", |t, n| {
            cr!("115.6", "514.2");
            let setup = |t: &mut TestGame| {
                (
                    dummies(t),
                    t.battlefield(P0, "Gargantuan Leech"),
                    t.battlefield(P0, "Craw Wurm"),
                )
            };
            let (d, leech, w) = setup(t);
            // An opponent's instant and your creature spell don't count.
            cast_resolve(t, P1, "Shock", &[pl(P0)]);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.life(P0), 18);
            let other = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(leech), obj(d.0)]);
            has(
                &slot_from_end(t, 1),
                &[obj(leech), obj(w)],
                &[obj(d.0), obj(d.1)],
            );
            has(
                &slot_from_end(t, 0),
                &[obj(d.0), obj(other)],
                &[obj(leech), obj(w), obj(d.1), pl(P1)],
            );
            assert_eq!(target_range(t), (0, 1), "up to one");
            assert_eq!(pt(t, leech), (5, 5), "no other instant or sorcery");
            assert_eq!(damage(t, d.0), 5);
            assert_eq!(t.life(P0), 23, "the creature (lifelink) dealt it");
            // Now this one counts; no second target.
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(w)]);
            t.answer_targets(P0, &[]);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!((pt(t, w), damage(t, d.0)), ((7, 4), 5), "up to one: none");
            // A sorcery counts too.
            *t = TestGame::new(2);
            let (d, leech, _) = setup(t);
            cast_resolve(t, P0, "Divination", &[]);
            cast_resolve(t, P0, n, &[obj(leech), obj(d.0)]);
            assert_eq!(pt(t, leech), (6, 5));
            assert_eq!((damage(t, d.0), t.life(P0)), (6, 26), "pumped first");
            after_turn(t);
            assert_eq!(pt(t, leech), (5, 5), "until end of turn");
            cast_resolve(t, P0, n, &[obj(leech), obj(d.0)]);
            assert_eq!(damage(t, d.0), 5, "cast in an earlier turn");
        }),
        // "Target creature you control gets +X/+0 until end of turn. Then it deals damage
        // equal to its power to up to one other target creature."
        ("Bionic Blow", |t, n| {
            cr!("107.3a", "115.6", "514.2");
            let d = dummies(t);
            let leech = t.battlefield(P0, "Gargantuan Leech");
            let w = t.battlefield(P0, "Craw Wurm");
            cast_x(t, n, 2, &[obj(leech), obj(d.0)]);
            assert_eq!(open_lands(t, P0), 0);
            has(
                &slot_from_end(t, 1),
                &[obj(leech), obj(w)],
                &[obj(d.0), obj(d.1)],
            );
            has(
                &slot_from_end(t, 0),
                &[obj(d.0), obj(w)],
                &[obj(leech), obj(d.1), pl(P1)],
            );
            assert_eq!(target_range(t), (0, 1), "up to one");
            assert_eq!(pt(t, leech), (7, 5));
            assert_eq!((damage(t, d.0), t.life(P0)), (7, 27), "7 by the creature");
            after_turn(t);
            assert_eq!(pt(t, leech), (5, 5), "until end of turn");
            // No second target.
            *t = TestGame::new(2);
            let d = dummies(t);
            let w = t.battlefield(P0, "Craw Wurm");
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 3);
            t.answer_targets(P0, &[obj(w)]);
            t.answer_targets(P0, &[]);
            t.cast(P0, c).x(3).go();
            t.resolve_all();
            assert_eq!((pt(t, w), damage(t, d.0)), ((9, 4), 0));
        }),
    ]);
}

#[test]
fn damage_set_by_a_sacrifice_or_a_discard() {
    cr!("608.2c", "120.3a");
    cases(&[
        // "Sacrifice a creature. Rupture deals damage equal to that creature's power to each
        // creature without flying and each player."
        ("Rupture", |t, n| {
            cr!("701.21a", "608.2h", "120.3e");
            t.battlefield(P0, "Glorious Anthem");
            let g = t.battlefield(P0, "Hill Giant");
            let f = t.battlefield(P0, "Sky Ruin Drake");
            let mine = t.battlefield(P0, "Looming Altisaur");
            let w = t.battlefield(P1, "Ancient Brontodon");
            let theirs = t.battlefield(P1, "Goliath Sphinx");
            let pw = t.battlefield(P1, "Karn Liberated");
            t.answer_choose(P0, &[obj(g)]);
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            assert!(t.on_battlefield(g), "sacrificed on resolution");
            t.resolve_all();
            has(
                &last_offered(t),
                &[obj(g), obj(f), obj(mine)],
                &[obj(w), obj(theirs)],
            );
            assert!(is_in(t, g, Zone::Graveyard(P0)));
            assert_eq!(
                hurts(
                    t,
                    &[
                        obj(mine),
                        obj(w),
                        obj(f),
                        obj(theirs),
                        obj(pw),
                        pl(P0),
                        pl(P1)
                    ]
                ),
                vec![4, 4, 0, 0, 0, 4, 4],
                "its power on the battlefield was 4"
            );
            // No creature to sacrifice: no damage.
            *t = TestGame::new(2);
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(hurts(t, &[obj(w), pl(P0), pl(P1)]), vec![0, 0, 0]);
        }),
        // "As an additional cost to cast this spell, sacrifice a Goblin. Target creature gets
        // -5/-5 until end of turn. Fodder Launch deals 5 damage to that creature's
        // controller."
        ("Fodder Launch", |t, n| {
            cr!("118.8", "601.2h", "115.1a", "514.2");
            let d = dummies(t);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Goblin Piker");
            let c = pay(t, P0, n);
            assert!(
                t.cast(P0, c).target(obj(d.0)).try_go().is_err(),
                "no Goblin"
            );
            t.clear_answers();
            let a = t.battlefield(P0, "Goblin Piker");
            let b = t.battlefield(P0, "Swab Goblin");
            t.answer_choose(P0, &[obj(a)]);
            t.cast(P0, c).target(obj(d.0)).go();
            offers(t, &[obj(d.0), obj(bears)], &[obj(d.1), obj(d.2), pl(P1)]);
            has(
                &last_offered(t),
                &[obj(a), obj(b)],
                &[obj(bears), obj(theirs)],
            );
            assert!(!t.on_battlefield(a) && t.on_battlefield(b));
            t.resolve_all();
            assert_eq!((pt(t, d.0), damage(t, d.0)), ((4, 4), 0));
            assert_eq!(hurts(t, &[pl(P0), pl(P1)]), vec![0, 5]);
            // Your own creature, which dies: 5 to you.
            t.answer_choose(P0, &[obj(b)]);
            cast_resolve(t, P0, n, &[obj(bears)]);
            assert!(!t.on_battlefield(bears));
            assert_eq!(hurts(t, &[pl(P0), pl(P1)]), vec![5, 5]);
            after_turn(t);
            assert_eq!(pt(t, d.0), (9, 9), "until end of turn");
        }),
        // "As an additional cost to cast this spell, discard a card. Draw two cards. If the
        // discarded card wasn't a land card, Grab the Prize deals 2 damage to each opponent."
        ("Grab the Prize", |t, n| {
            cr!("118.8", "601.2h", "701.9a");
            *t = TestGame::new(3);
            let d = dummies(t);
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).try_go().is_err(), "no card to discard");
            t.clear_answers();
            let shock = t.hand(P0, "Shock");
            let forest = t.hand(P0, "Forest");
            let den = t.hand(P0, "Ancient Den");
            t.answer_choose(P0, &[obj(shock)]);
            t.cast(P0, c).go();
            has(
                &last_offered(t),
                &[obj(shock), obj(forest), obj(den)],
                &[obj(c)],
            );
            assert!(is_in(t, shock, Zone::Graveyard(P0)), "a cost");
            assert_eq!(t.hand_size(P0), 2);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 4, "drew two");
            let all = [pl(P0), pl(P1), pl(P2), obj(d.0), obj(d.1)];
            assert_eq!(hurts(t, &all), vec![0, 2, 2, 0, 0]);
            // Land cards (an artifact land too): two cards, no damage.
            for l in [forest, den] {
                let hand = t.hand_size(P0);
                t.answer_choose(P0, &[obj(l)]);
                cast_resolve(t, P0, n, &[]);
                assert!(is_in(t, l, Zone::Graveyard(P0)));
                assert_eq!(t.hand_size(P0), hand - 1 + 2);
                assert_eq!(hurts(t, &all), vec![0, 2, 2, 0, 0], "a land card");
            }
        }),
    ]);
}

#[test]
fn damage_set_by_a_reveal_or_mana_spent() {
    cr!("608.2h", "115.1a", "120.3a");
    cases(&[
        // "Target player reveals a card at random from their hand. Ignite Memories deals
        // damage to that player equal to that card's mana value. Storm"
        ("Ignite Memories", |t, n| {
            cr!("701.20a", "702.40a");
            ruling!(
                "Ignite Memories",
                "You may choose new targets for any of the copies."
            );
            let d = dummies(t);
            for c in ["Shock", "Grizzly Bears", "Divination", "Craw Wurm"] {
                t.hand(P1, c);
            }
            t.hand(P0, "Ancient Brontodon");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[obj(d.0), obj(d.1)]);
            let seen = revealed_by(t, P1);
            assert_eq!(seen.len(), 1, "one card at random");
            let mv = match t.obj(seen[0]).chars.name.as_str() {
                "Shock" => 1,
                "Grizzly Bears" => 2,
                "Divination" => 3,
                "Craw Wurm" => 6,
                x => panic!("revealed {x}"),
            };
            assert_eq!(hurts(t, &[pl(P0), pl(P1), obj(d.0)]), vec![0, mv, 0]);
            assert!(
                !t.asked()
                    .iter()
                    .any(|(_, d)| matches!(d, Decision::ChooseEntities { .. })),
                "nobody chooses the card"
            );
            assert_eq!(t.hand_size(P1), 4, "it stays in hand");
            assert!(revealed_by(t, P0).is_empty());
            // An empty hand: no damage.
            *t = TestGame::new(2);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hurt(t, pl(P1)), 0);
            // Storm: one spell was cast before it; the copy gets a new target.
            *t = TestGame::new(2);
            t.hand(P0, "Grizzly Bears");
            t.hand(P1, "Craw Wurm");
            cast_resolve(t, P0, "Divination", &[]);
            for c in hand_ids(t, P0) {
                if t.obj(c).chars.name != "Grizzly Bears" {
                    t.g.move_object(c, Zone::Exile, events::MoveCause::Effect, None);
                }
            }
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[pl(P1)]);
            t.cast(P0, c).go();
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[pl(P0)]);
            t.resolve_all();
            assert_eq!(hurts(t, &[pl(P0), pl(P1)]), vec![2, 6]);
        }),
        // "Target player reveals their hand. Inquisition deals damage to that player equal
        // to the number of white cards in their hand."
        ("Inquisition", |t, n| {
            cr!("701.20a");
            ruling!(
                "Inquisition",
                "you must reveal your entire hand to the other players"
            );
            let d = dummies(t);
            for (p, cards) in [
                (
                    P1,
                    &["Border Guard", "Woolly Thoctar", "Shock", "Plains"][..],
                ),
                (P0, &["Border Guard", "Shock", "Craw Wurm"][..]),
            ] {
                for c in cards {
                    t.hand(p, c);
                }
                t.battlefield(p, "Border Guard");
                t.graveyard(p, "Border Guard");
            }
            let mut hand = hand_ids(t, P1);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[obj(d.0), obj(d.1)]);
            let mut seen = revealed_by(t, P1);
            seen.sort();
            hand.sort();
            assert_eq!(seen, hand, "the whole hand");
            assert!(revealed_by(t, P0).is_empty());
            assert_eq!(hurts(t, &[pl(P0), pl(P1)]), vec![0, 2], "two white cards");
            cast_resolve(t, P0, n, &[pl(P0)]);
            assert_eq!(revealed_by(t, P0).len(), 3);
            assert_eq!(hurts(t, &[pl(P0), pl(P1)]), vec![1, 2]);
        }),
        // "Converge — Target player draws X cards, Together as One deals X damage to any
        // target, and you gain X life, where X is the number of colors of mana spent to cast
        // this spell."
        ("Together as One", |t, n| {
            cr!("107.3c", "115.4");
            ruling!("Together as One", "Colorless is not a color.");
            let d = dummies(t);
            let cast = |t: &mut TestGame, n: &str, lands: &[&str], a: Entity, b: Entity| {
                for l in lands {
                    t.battlefield(P0, l);
                }
                let c = t.hand(P0, n);
                t.cast(P0, c).target(a).target(b).go();
                assert_eq!(open_lands(t, P0), 0);
                t.resolve_all();
            };
            let three = ["Island", "Island", "Swamp", "Forest", "Wastes", "Wastes"];
            cast(t, n, &three, pl(P1), obj(d.0));
            has(
                &slot_from_end(t, 1),
                &[pl(P0), pl(P1)],
                &[obj(d.0), obj(d.1)],
            );
            offers_any(t, d);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 3));
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![3, 0, 0]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 20), "you gain");
            let all = ["Plains", "Island", "Swamp", "Mountain", "Forest", "Forest"];
            cast(t, n, &all, pl(P0), pl(P1));
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (5, 3));
            assert_eq!((t.life(P0), t.life(P1)), (28, 15));
            cast(t, n, &["Wastes"; 6], pl(P0), pl(P1));
            assert_eq!((t.hand_size(P0), t.life(P0), t.life(P1)), (5, 28, 15));
            // A copy of one cast with a single color: no mana was spent to cast the copy.
            ruling!(
                "Together as One",
                "no mana was spent to cast the copy, so the number of colors of mana spent to cast the spell will be zero"
            );
            *t = TestGame::new(2);
            t.lands(P0, "Island", 6);
            let c = t.hand(P0, n);
            t.cast(P0, c).target(pl(P0)).target(pl(P1)).go();
            let spell = t.g.current(c);
            let copier = pay(t, P0, "Twincast");
            t.cast(P0, copier).target(spell).go();
            t.resolve();
            let state = |t: &TestGame| (t.stack_len(), t.hand_size(P0), t.life(P0), t.life(P1));
            assert_eq!(state(t), (2, 0, 20, 20), "a copy");
            t.resolve();
            assert_eq!(state(t), (1, 0, 20, 20), "the copy's X is 0");
            t.resolve();
            assert_eq!(state(t), (0, 1, 21, 19), "the original's is 1");
        }),
    ]);
}

#[test]
fn damage_by_choice_chance_or_trigger() {
    cr!("608.2c");
    cases(&[
        // "Counter target instant or sorcery spell unless its controller has Molten Influence
        // deal 4 damage to them."
        ("Molten Influence", |t, n| {
            cr!("118.12a", "701.6a", "115.1a", "120.3a");
            for (spell, target, accept) in [
                ("Shock", Some(pl(P0)), false),
                ("Shock", Some(pl(P0)), true),
                ("Divination", None, false),
                ("Divination", None, true),
            ] {
                *t = TestGame::new(2);
                t.set_step(P1, Step::PrecombatMain);
                let bears = pay(t, P1, "Grizzly Bears");
                let s = pay(t, P1, spell);
                let s = if let Some(e) = target {
                    // A creature spell under the Shock.
                    let cr = t.cast(P1, bears).go();
                    let s = t.cast(P1, s).target(e).go();
                    let c = pay(t, P0, n);
                    t.cast(P0, c).target(obj(s)).go();
                    offers(t, &[obj(s)], &[obj(cr), pl(P1)]);
                    s
                } else {
                    let s = t.cast(P1, s).go();
                    let c = pay(t, P0, n);
                    t.cast(P0, c).target(obj(s)).go();
                    s
                };
                t.answer_yes(P1, accept);
                t.resolve();
                assert!(
                    t.asked()
                        .iter()
                        .any(|(p, d)| *p == P1 && matches!(d, Decision::YesNo { .. })),
                    "its controller chooses"
                );
                assert_eq!(t.life(P1), if accept { 16 } else { 20 });
                assert_eq!(t.g.stack.contains(&s), accept, "countered unless");
                t.resolve_all();
                assert!(t.in_graveyard(P1, spell));
                let shocked = accept && target.is_some();
                assert_eq!(t.life(P0), if shocked { 18 } else { 20 });
                let drew = accept && target.is_none();
                let bears_left = usize::from(target.is_none());
                assert_eq!(t.hand_size(P1), bears_left + if drew { 2 } else { 0 });
            }
        }),
        // "Flip a coin. If you win the flip, Winter Sky deals 1 damage to each creature and
        // each player. If you lose the flip, each player draws a card."
        ("Winter Sky", |t, n| {
            cr!("705.2", "120.3a", "120.3e");
            // The coin comes up heads or tails; P0 calls heads (0) or tails (1).
            for (heads, call) in [(true, 0), (false, 0), (false, 1), (true, 1)] {
                let won = heads == (call == 0);
                let (d, drawn) = if won { (1, 0) } else { (0, 1) };
                *t = TestGame::new(2);
                let all = [
                    obj(t.battlefield(P0, "Craw Wurm")),
                    obj(t.battlefield(P1, "Sky Ruin Drake")),
                    pl(P0),
                    pl(P1),
                ];
                let pw = t.battlefield(P1, "Karn Liberated");
                t.g.dice.loaded_coins.extend([heads]);
                t.answer(P0, DecisionKind::Option, Answer::Index(call));
                cast_resolve(t, P0, n, &[]);
                assert!(t.g.dice.loaded_coins.is_empty(), "a coin was flipped");
                assert_eq!(hurts(t, &all), vec![d; 4], "won: {won}");
                assert_eq!(hurt(t, obj(pw)), 0);
                assert_eq!((t.hand_size(P0), t.hand_size(P1)), (drawn, drawn));
            }
        }),
        // "It becomes night. Until end of turn, target creature gets +1/+0 and gains trample
        // and \"Whenever this creature deals combat damage to a player, draw a card.\""
        ("Unnatural Moonrise", |t, n| {
            cr!("732.1", "702.19b", "514.2");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            let elf = t.battlefield(P1, "Llanowar Elves");
            let rock = t.battlefield(P1, "Sol Ring");
            assert_eq!(t.g.day, None);
            cast_resolve(t, P0, n, &[obj(bears)]);
            offers(t, &[obj(bears), obj(elf)], &[obj(rock), pl(P1)]);
            assert_eq!(t.g.day, Some(false), "it's night");
            assert_eq!((pt(t, bears), pt(t, giant)), ((3, 2), (3, 3)));
            assert!(kw(t, bears, K::Trample) && !kw(t, giant, K::Trample));
            let hand = t.hand_size(P0);
            t.attack(&[(bears, pl(P1)), (giant, pl(P1))], &[(elf, bears)]);
            t.resolve_all();
            assert!(!t.on_battlefield(elf), "it blocked");
            assert_eq!(t.life(P1), 20 - 2 - 3, "2 trampled over");
            assert_eq!(t.hand_size(P0), hand + 1, "one card: only the target");
            // The next turn it's all gone.
            p0_next_main(t);
            assert_eq!(pt(t, bears), (2, 2));
            assert!(!kw(t, bears, K::Trample));
            let hand = t.hand_size(P0);
            attack_p1(t, &[bears]);
            assert_eq!(t.life(P1), 13);
            assert_eq!(t.hand_size(P0), hand, "until end of turn");
            // Day becomes night.
            *t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.g.set_day(true);
            cast_resolve(t, P0, n, &[obj(bears)]);
            assert_eq!(t.g.day, Some(false));
            // "Flashback {2}{R}{G}"
            cr!("702.34a");
            *t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            flash_back(t, n, "2RG", &[obj(bears)]);
            assert_eq!((t.g.day, pt(t, bears)), (Some(false), (3, 2)));
        }),
        // "Split second. Untap target creature. Until end of turn, it gains reach, hexproof,
        // and \"Whenever this creature becomes tapped, it deals damage equal to its power to
        // up to one target creature.\""
        ("Legolas's Quick Reflexes", |t, n| {
            cr!("702.61a", "701.26a", "702.11b", "115.6", "514.2");
            ruling!(
                "Legolas's Quick Reflexes",
                "After a spell with split second resolves (or otherwise leaves the stack), players may again cast spells"
            );
            let d = dummies(t);
            let w = t.battlefield(P0, "Craw Wurm");
            let other = t.battlefield(P0, "Hill Giant");
            t.g.tap(w);
            t.g.tap(other);
            let shock = pay(t, P1, "Shock");
            let c = pay(t, P0, n);
            t.cast(P0, c).target(obj(w)).go();
            offers(
                t,
                &[obj(w), obj(other), obj(d.0)],
                &[obj(d.1), obj(d.2), pl(P1)],
            );
            assert!(
                t.cast(P1, shock).target(pl(P0)).try_go().is_err(),
                "split second"
            );
            t.clear_answers();
            t.resolve_all();
            assert!(!tapped(t, w) && tapped(t, other), "untapped");
            works(t, w, &[K::Reach, K::Hexproof]);
            assert!(!kw(t, other, K::Reach) && !kw(t, other, K::Hexproof));
            t.cast(P1, shock).target(pl(P0)).go();
            let ch = target_choices(t, P1).pop().expect("Shock's target");
            has(&ch, &[obj(other), pl(P0)], &[obj(w)]);
            t.resolve_all();
            // It becomes tapped: its power in damage to a creature.
            t.g.tap(w);
            t.answer_targets(P0, &[obj(d.0)]);
            t.resolve_all();
            offers(t, &[obj(d.0), obj(w), obj(other)], &[obj(d.1), pl(P1)]);
            assert_eq!(target_range(t), (0, 1), "up to one");
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![6, 0, 0]);
            // Another creature becoming tapped does nothing; up to one: none.
            t.g.untap(other);
            t.g.tap(other);
            t.answer_targets(P0, &[obj(d.0)]);
            t.resolve_all();
            assert_eq!(hurt(t, obj(d.0)), 6, "not this creature");
            t.clear_answers();
            t.g.untap(w);
            t.g.tap(w);
            t.answer_targets(P0, &[]);
            t.resolve_all();
            assert_eq!(hurts(t, &[obj(d.0), obj(w), obj(other)]), vec![6, 0, 0]);
            // Until end of turn.
            next_turn(t);
            assert!(!kw(t, w, K::Reach) && !kw(t, w, K::Hexproof));
            t.g.untap(w);
            t.g.tap(w);
            t.answer_targets(P0, &[obj(d.0)]);
            t.resolve_all();
            assert_eq!(damage(t, d.0), 0, "the ability is gone");
        }),
    ]);
}
