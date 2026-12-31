//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that return cards or
//! permanents, fourth part: whenever something enters, dies, is cast or happens to a player.

use super::vg6a_common::*;

/// Another copy of `n` is in P0's hand and one is on the battlefield: their abilities that
/// return the card from the graveyard don't trigger.
fn elsewhere(t: &mut TestGame, n: &str) {
    let c = t.hand(P0, n);
    if !t.obj_now(c).is(CardType::Sorcery) {
        t.battlefield(P0, n);
    }
}

#[test]
fn something_enters_while_it_is_in_the_graveyard() {
    cr!("603.6a", "603.5", "113.6m");
    cases(&[
        // "Whenever a nontoken Snake you control enters, you may return this card from your
        // graveyard to your hand."
        ("Sosuke's Summons", |t, n| {
            let s = t.graveyard(P0, n);
            elsewhere(t, n);
            next_main(t, P1);
            enters(t, P1, "Harrier Naga", 0);
            enters(t, P0, "Watchwolf", 0);
            enters(t, P0, "Memnite", 0);
            // Two Snake tokens.
            next_main(t, P0);
            casts(t, P0, n, &[], 0);
            assert_eq!(all_tokens(t, P0).len(), 2);
            let other = t.g.players[0].graveyard.last().copied().unwrap();
            vanish(t, other);
            jump(t, P1);
            may_return_itself(t, s, &[To(s, HAND)], &[], |t| {
                let e = t.enter(P0, "Harrier Naga");
                stacked(t, 1, "a Snake entered");
                vanish(t, e);
            });
        }),
        // "Whenever a Spirit you control enters, you may pay {2}{W}. If you do, return this card
        // from your graveyard to the battlefield."
        ("Vanguard of the Restless", |t, n| {
            cr!("118.12");
            let s = t.graveyard(P0, n);
            t.hand(P0, n);
            next_main(t, P1);
            enters(t, P1, "Gnarled Mass", 0);
            enters(t, P0, "Watchwolf", 0);
            enters(t, P0, "Memnite", 0);
            may_return_itself(
                t,
                s,
                &[To(s, FIELD)],
                &["Wastes", "Wastes", "Plains"],
                |t| {
                    let e = t.enter(P0, "Gnarled Mass");
                    stacked(t, 1, "a Spirit entered");
                    vanish(t, e);
                },
            );
            // On the battlefield it doesn't trigger.
            enters(t, P0, "Gnarled Mass", 0);
        }),
        // "Whenever an enchantment you control enters and whenever you fully unlock a Room, you
        // may return this card from your graveyard to your hand."
        ("Fear of Infinity", |t, n| {
            cr!("709.5h", "709.5i", "207.2c");
            let s = t.graveyard(P0, n);
            t.hand(P0, n);
            next_main(t, P1);
            enters(t, P1, "Glorious Anthem", 0);
            enters(t, P0, "Watchwolf", 0);
            enters(t, P0, "Memnite", 0);
            let fork_from = "Greenhouse // Rickety Gazebo";
            let r = t.battlefield(P0, fork_from);
            let theirs = t.battlefield(P1, fork_from);
            give(t, theirs, P0);
            // Opening the first door, whichever: only the Gazebo's own ability.
            open_door(t, r, 1, &["Forest", "Wastes", "Wastes", "Wastes"], 1);
            clear_stack(t);
            ruling!(
                "Fear of Infinity",
                "triggers when a door becomes unlocked and the other door of that Room is already unlocked"
            );
            open_door(t, r, 0, &["Forest", "Wastes", "Wastes"], 1);
            t.answer_yes(P0, false);
            does(t, &[Asks(P0)]);
            // An opponent's Room.
            give(t, theirs, P1);
            jump(t, P1);
            t.lands(P1, "Forest", 7);
            for (half, own) in [(1, 1), (0, 0)] {
                let a = SpecialAction::Other {
                    name: format!("{}{half}", mtg_engine::rooms::UNLOCK_ACTION),
                    obj: Some(theirs),
                };
                special_n(t, P1, a, own);
                clear_stack(t);
            }
            may_return_itself(t, s, &[To(s, HAND)], &[], |t| {
                let e = t.enter(P0, "Glorious Anthem");
                stacked(t, 1, "an enchantment entered");
                vanish(t, e);
            });
        }),
        // "Whenever an enchantment you control enters, you may pay {2}. If you do, return this
        // card from your graveyard to your hand."
        ("Redtooth Vanguard", |t, n| {
            cr!("118.12");
            let s = t.graveyard(P0, n);
            elsewhere(t, n);
            next_main(t, P1);
            enters(t, P1, "Glorious Anthem", 0);
            enters(t, P0, "Watchwolf", 0);
            enters(t, P0, "Memnite", 0);
            may_return_itself(t, s, &[To(s, HAND)], &["Wastes", "Wastes"], |t| {
                let e = t.enter(P0, "Glorious Anthem");
                stacked(t, 1, "an enchantment entered");
                vanish(t, e);
            });
        }),
        // "Whenever your commander enters or attacks, you may pay {1}{B}. If you do, return this
        // card from your graveyard to your hand."
        ("Endless Ranks of HYDRA", |t, n| {
            commander_returns(t, n, &["Wastes", "Swamp"])
        }),
        // "Whenever your commander enters or attacks, you may pay {2}. If you do, return this
        // card from your graveyard to your hand."
        ("Vivi's Persistence", |t, n| {
            commander_returns(t, n, &["Wastes", "Wastes"])
        }),
    ]);
}

/// "Whenever your commander enters or attacks, you may pay [`cost`]. If you do, return this card
/// from your graveyard to your hand."
#[track_caller]
fn commander_returns(t: &mut TestGame, n: &str, cost: &[&str]) {
    cr!("118.12", "903.3", "508.3a");
    let s = t.graveyard(P0, n);
    t.hand(P0, n);
    let yargle = (P0, "Yargle, Goliath of Otaria");
    let [mine, theirs] = [yargle, (P1, "Barktooth Warbeard")].map(|(p, c)| {
        let c = t.hand(p, c);
        crown(t, c);
        c
    });
    next_main(t, P0);
    enters(t, P0, "Sivitri Scarzam", 0);
    goes(t, theirs, FIELD, 0);
    let theirs = t.g.current(theirs);
    give(t, theirs, P0);
    t.g.objects[theirs.0 as usize].summoning_sick = false;
    let [other, kira] = ["Naga Eternal", "Yargle, Goliath of Otaria"].map(|c| t.battlefield(P0, c));
    attack_n(t, &[other, kira, theirs], 0);
    end_combat(t);
    vanish(t, kira);
    enters(t, P0, "Naga Eternal", 0);
    jump(t, P1);
    for l in cost {
        t.battlefield(P0, l);
    }
    departs(t, mine, FIELD);
    t.answer_yes(P0, false);
    does(t, &[Asks(P0)]);
    for l in cost {
        let l = t.named_on_battlefield(l)[0];
        vanish(t, l);
    }
    next_main(t, P0);
    let lands = cost.to_vec();
    may_return_itself(t, s, &[To(s, HAND)], &lands, |t| {
        let m = t.g.current(mine);
        jump(t, P0);
        untaps(t);
        attack_n(t, &[m, other], 1);
    });
}

/// Untaps every creature (setup).
fn untaps(t: &mut TestGame) {
    let ids = t.g.battlefield.clone();
    for i in ids {
        if t.obj_now(i).is_creature() {
            t.g.objects[i.0 as usize].tapped = false;
        }
    }
}

#[test]
fn something_happens_while_it_is_in_the_graveyard_2() {
    cr!("603.2", "113.6m");
    cases(&[
        // "Whenever a source you control deals noncombat damage to an opponent, you may pay {2}.
        // If you do, return this card from your graveyard to your hand."
        ("Asgardian Inspiration", |_, n| {
            cr!("118.12", "102.3");
            let t = &mut TestGame::new(3);
            let s = t.graveyard(P0, n);
            t.hand(P0, n);
            let [a, b] = ["Watchwolf", "Memnite"].map(|c| t.battlefield(P0, c));
            let x = t.battlefield(P1, "Watchwolf");
            next_main(t, P0);
            strikes_quietly(t, &[(a, pl(P1)), (b, pl(P2))], &[]);
            pings_n(t, a, pl(P0), 0);
            pings_n(t, a, obj(x), 0);
            pings_n(t, x, pl(P2), 0);
            jump(t, P1);
            let mut to = [pl(P2), pl(P1)].into_iter();
            may_return_itself(t, s, &[To(s, HAND)], &["Wastes", "Wastes"], |t| {
                t.g.deal_damage(b, to.next().unwrap(), 1, false);
                stacked(t, 1, "it dealt noncombat damage to an opponent");
            });
        }),
        // "Whenever day becomes night or night becomes day, you may pay {1}{R}. If you do, return
        // this card from your graveyard to the battlefield tapped."
        ("Sunstreak Phoenix", |t, n| {
            cr!("118.12", "732.1a");
            let s = t.graveyard(P0, n);
            t.hand(P0, n);
            ruling!(
                "Sunstreak Phoenix",
                "It does not trigger when the game becomes day or night for the first time."
            );
            t.g.set_day(true);
            stacked(t, 0, "it became day");
            t.g.set_day(true);
            stacked(t, 0, "it's still day");
            jump(t, P1);
            let mut day = true;
            let cost = ["Wastes", "Mountain"];
            may_return_itself(t, s, &[To(s, FIELD), Taps(s)], &cost, |t| {
                day = !day;
                t.g.set_day(day);
                stacked(t, 1, "day became night or night day");
            });
        }),
        // "Whenever you activate an exhaust ability, return this card from your graveyard to the
        // battlefield."
        ("Afterburner Expert", |t, n| {
            cr!("702.177a", "602.2");
            let s = t.graveyard(P0, n);
            elsewhere(t, n);
            let [mine, theirs] = [P0, P1].map(|p| {
                t.lands(p, "Wastes", 3);
                t.battlefield(p, "Jeong Jeong, the Deserter")
            });
            let pinger = t.battlefield(P0, "Prodigal Pyromancer");
            jump(t, P1);
            act(t, P1, theirs, "+1/+1 counter", &[]).expect("exhaust");
            stacked(t, 1, "an opponent activated an exhaust ability");
            t.resolve_all();
            jump(t, P0);
            act(t, P0, pinger, "1 damage", &[pl(P1)]).expect("a ping");
            stacked(t, 1, "an ability that isn't exhaust was activated");
            t.resolve_all();
            let buggy = t.battlefield(P0, "Rocketeer Boostbuggy");
            t.lands(P0, "Wastes", 3);
            act(t, P0, buggy, "+1/+1 counter", &[]).expect("exhaust");
            stacked(t, 2, "an exhaust ability was activated");
            clear_stack(t);
            act(t, P0, mine, "+1/+1 counter", &[]).expect("exhaust");
            stacked(t, 2, "an exhaust ability was activated");
            ruling!(
                "Afterburner Expert",
                "that ability resolves before the exhaust ability resolves."
            );
            jump(t, P1);
            top_does(t, &[To(s, FIELD)]);
            t.resolve_all();
        }),
        // "Whenever you cast a spell from anywhere other than your hand, return this card from
        // your graveyard to the battlefield tapped."
        ("Poxwalkers", |t, n| {
            cr!("601.2a", "601.2i", "207.2c");
            let s = t.graveyard(P0, n);
            elsewhere(t, n);
            let cost = ["Island", "Wastes", "Wastes"];
            casts(t, P0, "Think Twice", &[], 0);
            jump(t, P1);
            flashback_n(t, P1, "Think Twice", &cost, &[], 0);
            clear_stack(t);
            jump(t, P0);
            for _ in 0..2 {
                clear_stack(t);
                flashback_n(t, P0, "Think Twice", &cost, &[], 1);
            }
            jump(t, P1);
            top_does(t, &[To(s, FIELD), Taps(s)]);
            clear_stack(t);
            // From exile, too.
            let s = t.g.current(s);
            vanish(t, s);
            let s = t.graveyard(P0, n);
            jump(t, P0);
            let c = impulse(t, "Memnite");
            cast_card_as(t, P0, c, CastMethod::Normal, &[], 1);
            top_does(t, &[To(s, FIELD), Taps(s)]);
        }),
        // "Whenever you complete a dungeon, you may return this card from your graveyard to your
        // hand."
        ("Dungeon Crawler", |t, n| {
            cr!("309.7", "309.6", "603.5");
            let s = t.graveyard(P0, n);
            elsewhere(t, n);
            jump(t, P1);
            ruling!(
                "Dungeon Crawler",
                "They may choose a dungeon that they have already completed this game."
            );
            for p in [P1, P0, P0] {
                let done = t.g.player(p).dungeons_completed;
                loop {
                    // (The second time it's the last one offered.)
                    let new = t.g.player(p).venture.is_none() && done == 1;
                    venture(t, p, if new { 2 } else { 0 });
                    stacked(t, 1, "a room's ability");
                    // Once the last room's ability has left the stack, the dungeon is
                    // completed.
                    t.resolve();
                    if t.g.player(p).dungeons_completed > done {
                        break;
                    }
                    stacked(t, 0, "a room's ability resolved");
                }
                stacked(t, usize::from(p == P0), "a dungeon was completed");
                let mine = "Lost Mine of Phandelver";
                assert!(t.g.player(p).completed_dungeons.iter().all(|d| d == mine));
                if p == P1 {
                    continue;
                }
                let first = t.g.player(P0).dungeons_completed == 1;
                t.answer_yes(P0, !first);
                if first {
                    does(t, &[Asks(P0)]);
                } else {
                    does(t, &[Asks(P0), To(s, HAND)]);
                }
            }
        }),
        // "Whenever you face a dilemma, you may pay {B}. If you do, return this card from your
        // graveyard to your hand. (You face a dilemma as you choose one or more modes for a spell
        // or ability.)"
        ("Gabriel Lorca, Mirror Menace", |t, n| {
            cr!("118.12", "700.17", "603.3c");
            let s = t.graveyard(P0, n);
            t.hand(P0, n);
            let charm = |t: &mut TestGame, p: PlayerId, k: usize| {
                jump(t, p);
                let c = pay(t, p, "Boros Charm");
                t.cast(p, c).modes(&[1]).go();
                stacked(t, 1 + k, "a modal spell was cast");
            };
            charm(t, P1, 0);
            clear_stack(t);
            jump(t, P0);
            casts(t, P0, "Opt", &[], 0);
            ruling!(
                "Gabriel Lorca, Mirror Menace",
                "If a player chooses no modes for a spell or ability, the player did not face a dilemma."
            );
            let horror = t.battlefield(P0, "Hullbreaker Horror");
            modes(t, &[]);
            cast_n(t, P0, "Opt", &[], 0);
            could_choose(t, (0, 1), &[1]);
            clear_stack(t);
            vanish(t, horror);
            // A modal triggered ability; a modal spell.
            modes(t, &[1]);
            t.answer_targets(P0, &[pl(P1)]);
            t.enter(P0, "Entomber Exarch");
            stacked(t, 2, "a mode was chosen for the Exarch's ability");
            clear_stack(t);
            jump(t, P1);
            may_return_itself(t, s, &[To(s, HAND)], &["Swamp"], |t| {
                charm(t, P0, 1);
                jump(t, P1);
            });
        }),
    ]);
}

/// `p` ventures into the dungeon: the `i`-th dungeon, or the `i`-th way on, if they choose.
fn venture(t: &mut TestGame, p: PlayerId, i: usize) {
    use mtg_engine::ability::{Effect, PlayerRef, Sel, Value};
    t.answer(p, DecisionKind::Option, Answer::Index(i));
    let e = Effect::KeywordAction {
        action: mtg_engine::ability::KeywordAction::Venture,
        what: Sel::None,
        n: Value::c(1),
        who: PlayerRef::You,
    };
    let mut ctx = mtg_engine::eval::Ctx::new(None, p);
    t.g.exec(&e, &mut ctx);
    t.clear_answers();
}

#[test]
fn a_creature_dies_and_is_returned() {
    cr!("603.6c", "603.10a", "700.4");
    cases(&[
        // "Whenever an attacking creature you control dies, return that card to its owner's
        // hand."
        ("Ares, God of War", |t, n| {
            cr!("508.1", "506.4");
            let ares = t.battlefield(P0, n);
            let [a, b, c] =
                ["Watchwolf", "Memnite", "Savannah Lions"].map(|c| t.battlefield(P0, c));
            let stolen = t.battlefield(P1, "Watchwolf");
            give(t, stolen, P0);
            let x = t.battlefield(P1, "Watchwolf");
            next_main(t, P1);
            attack_n(t, &[x], 0);
            dying(t, x, 0);
            end_combat(t);
            next_main(t, P0);
            attack_n(t, &[ares, a, stolen, b], 0);
            tap(t, c);
            dying(t, c, 0);
            let (gold, wolf) = (predef(t, P0, "Treasure"), t.battlefield(P0, "Watchwolf"));
            tap(t, gold);
            dying(t, gold, 0);
            dying(t, wolf, 0);
            untap(t, a);
            for (d, z) in [(stolen, Zone::Hand(P1)), (a, HAND), (ares, HAND)] {
                departs(
                    t,
                    d,
                    if d == stolen {
                        Zone::Graveyard(P1)
                    } else {
                        GRAVE
                    },
                );
                does(t, &[To(d, z)]);
            }
            // Ares isn't there any more.
            dying(t, b, 0);
        }),
        // "Whenever another nontoken creature you control dies, return that card to its owner's
        // hand at the beginning of the next end step."
        ("Liesa, Forgotten Archangel", |t, n| {
            cr!("603.7a", "603.7b", "603.7c", "400.7");
            let l = t.battlefield(P0, n);
            let [a, b, c] =
                ["Watchwolf", "Memnite", "Savannah Lions"].map(|c| t.battlefield(P0, c));
            let stolen = t.battlefield(P1, "Watchwolf");
            give(t, stolen, P0);
            let ring = t.battlefield(P0, "Sol Ring");
            let token = one_token(t, P0);
            // (An opponent's creature is exiled instead; one that left still triggers nothing.)
            let x = t.battlefield(P1, "Watchwolf");
            next_main(t, P1);
            dying(t, x, 0);
            dying(t, token, 0);
            dying(t, ring, 0);
            for d in [a, b, c, stolen] {
                t.g.destroy(d, None);
                stacked(t, 1, "it died");
                does(t, &[]);
            }
            dying(t, l, 0);
            // One of them leaves the graveyard and comes back.
            moves(t, b, HAND);
            moves(t, b, GRAVE);
            trigger_at(t, P1, Step::End, 4);
            all_do(t, &[To(a, HAND), To(c, HAND), To(stolen, Zone::Hand(P1))]);
            trigger_at(t, P0, Step::End, 0);
            // The next end step may be P0's own.
            next_main(t, P1);
            next_main(t, P0);
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Watchwolf");
            dying(t, a, 1);
            trigger_at(t, P0, Step::End, 1);
            does(t, &[To(a, HAND)]);
            trigger_at(t, P1, Step::End, 0);
        }),
    ]);
}

#[test]
fn a_spell_is_cast_and_something_is_returned() {
    cr!("601.2i", "603.2", "603.3d");
    cases(&[
        // "Whenever you cast a spell that targets this creature, return target creature card with
        // mana value 2 or less from your graveyard to the battlefield."
        ("Tethmos High Priest", |t, n| {
            cr!("115.1", "202.3e", "207.2c");
            let [a, b, c, d, _, _] = bury(
                t,
                [
                    "Watchwolf",
                    "Memnite",
                    "Savannah Lions",
                    "Voracious Hydra",
                    "Centaur Courser",
                    "Sol Ring",
                ],
            );
            t.graveyard(P1, "Memnite");
            let h = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            casts(t, P1, "Giant Growth", &[obj(h)], 0);
            casts(t, P0, "Giant Growth", &[obj(other)], 0);
            casts(t, P0, "Divination", &[], 0);
            ruling!("Tethmos High Priest", "X is considered to be 0.");
            ruling!(
                "Tethmos High Priest",
                "Heroic abilities will trigger only once per spell, even if that spell targets the creature with the heroic ability multiple times."
            );
            aim(t, b);
            cast_n(t, P0, "Seeds of Strength", &[obj(h), obj(h), obj(h)], 1);
            jump(t, P1);
            tgt(t, &[a, b, c, d]);
            top_does(t, &[To(b, FIELD)]);
            clear_stack(t);
            jump(t, P0);
            // An Aura spell.
            aim(t, a);
            cast_n(t, P0, "Pacifism", &[obj(h)], 1);
            top_does(t, &[To(a, FIELD)]);
        }),
        // "Whenever you cast an instant or sorcery spell that targets a creature, return target
        // creature card from your graveyard to the battlefield."
        ("Forum Necroscribe", |t, n| {
            cr!("115.1", "207.2c");
            let [a, b, _] = bury(t, ["Watchwolf", "Memnite", "Sol Ring"]);
            t.graveyard(P1, "Memnite");
            t.battlefield(P0, n);
            let x = t.battlefield(P1, "Hill Giant");
            casts(t, P1, "Giant Growth", &[obj(x)], 0);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            casts(t, P0, "Pacifism", &[obj(x)], 0);
            casts(t, P0, "Divination", &[], 0);
            for (spell, c) in [("Shock", a), ("Sheer Drop", b)] {
                tap(t, x);
                aim(t, c);
                cast_n(t, P0, spell, &[obj(x)], 1);
                jump(t, P1);
                if c == a {
                    tgt(t, &[a, b]);
                }
                ruling!(
                    "Forum Necroscribe",
                    "It resolves even if that spell is countered or otherwise leaves the stack."
                );
                let s = t.g.stack[0];
                counter_it(t, s);
                does(t, &[To(c, FIELD)]);
                jump(t, P0);
            }
        }),
        // "Whenever you cast a spell, choose up to one — • Return target spell you don't control
        // to its owner's hand. • Return target nonland permanent to its owner's hand."
        ("Hullbreaker Horror", |t, n| {
            cr!("700.2b", "603.3c", "115.1d");
            let h = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            let ring = t.battlefield(P1, "Sol Ring");
            tap(t, ring);
            let land = t.battlefield(P1, "Forest");
            tap(t, land);
            t.battlefield(P0, "Forest");
            let token = one_token(t, P1);
            casts(t, P1, "Opt", &[], 0);
            // None.
            jump(t, P0);
            modes(t, &[]);
            cast_n(t, P0, "Memnite", &[], 0);
            could_choose(t, (0, 1), &[1]);
            clear_stack(t);
            // A spell.
            let first = cast_n(t, P1, "Shock", &[pl(P0)], 0);
            let theirs = cast_n(t, P1, "Shock", &[pl(P0)], 0);
            let mine = cast_n_with(t, "Opt", |t| {
                modes(t, &[0]);
                t.answer_targets(P0, &[obj(theirs)]);
            });
            could_choose(t, (0, 1), &[0, 1]);
            could_target(t, P0, (1, 1), &[obj(first), obj(theirs)]);
            top_does(t, &[To(theirs, Zone::Hand(P1))]);
            assert_eq!(t.g.stack, [first, mine]);
            clear_stack(t);
            // A permanent.
            cast_n_with(t, "Opt", |t| {
                modes(t, &[1]);
                t.answer_targets(P0, &[obj(bears)]);
            });
            tgt(t, &[h, bears, ring, token]);
            top_does(t, &[To(bears, HAND)]);
        }),
        // "Whenever you expend 8, return up to one target permanent card from your graveyard to
        // your hand."
        ("Trailtracker Scout", |t, n| {
            cr!("700.14", "110.4a", "115.6");
            let [a, b, c, _, _] =
                bury(t, ["Watchwolf", "Memnite", "Forest", "Shock", "Divination"]);
            t.graveyard(P1, "Memnite");
            t.battlefield(P0, n);
            next_main(t, P1);
            casts(t, P1, "Colossal Dreadmaw", &[], 0);
            casts(t, P1, "Craw Wurm", &[], 0);
            next_main(t, P0);
            casts(t, P0, "Craw Wurm", &[], 0);
            casts(t, P0, "Opt", &[], 0);
            let opt = t.g.players[0].graveyard.last().copied().unwrap();
            vanish(t, opt);
            ruling!(
                "Trailtracker Scout",
                "Abilities that trigger whenever you \"expend N\" only trigger when you reach that specific amount of mana spent"
            );
            aim(t, c);
            cast_n(t, P0, "Savannah Lions", &[], 1);
            jump(t, P1);
            tgt_n(t, (0, 1), &[a, b, c]);
            top_does(t, &[To(c, HAND)]);
            t.resolve_all();
            jump(t, P0);
            casts(t, P0, "Craw Wurm", &[], 0);
            casts(t, P0, "Craw Wurm", &[], 0);
            // Another turn: at once, and no target.
            next_main(t, P1);
            next_main(t, P0);
            casts(t, P0, "Craw Wurm", &[], 0);
            aims(t, &[]);
            cast_n(t, P0, "Craw Wurm", &[], 1);
            top_does(t, &[]);
        }),
    ]);
}

/// P0 casts `n` once `setup` has queued what its trigger needs (the spell itself has no
/// choices); exactly one ability triggers.
#[track_caller]
fn cast_n_with(t: &mut TestGame, n: &str, setup: impl FnOnce(&mut TestGame)) -> ObjectId {
    jump(t, P0);
    setup(t);
    cast_n(t, P0, n, &[], 1)
}
