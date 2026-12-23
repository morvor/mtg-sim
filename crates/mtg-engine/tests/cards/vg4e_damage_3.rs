//! Structure-coverage tests (item `verified-gap-4`): "Whenever this creature deals combat
//! damage to a player [or battle], ..." abilities whose effect isn't optional. Each case
//! checks what sets the ability off (`only_combat_damage`), runs a combat and checks the
//! result exactly, with a near miss for every condition.

use super::vg4e_common::*;
use mtg_engine::events::Event;
use mtg_engine::*;

fn hands(t: &TestGame) -> Vec<usize> {
    t.g.players.iter().map(|p| p.hand.len()).collect()
}

fn gys(t: &TestGame) -> Vec<usize> {
    t.g.players.iter().map(|p| p.graveyard.len()).collect()
}

/// Rooftop Saboteurs on P0's battlefield: its Siege's last defense counter was removed and
/// it was cast transformed.
fn saboteurs(t: &mut TestGame, n: &str) -> ObjectId {
    t.answer_choose(P0, &[pl(P1)]);
    let s = etb(t, P0, n);
    let d = t.obj(s).defense() as u32;
    let src = t.battlefield(P0, "Llanowar Elves");
    t.answer_yes(P0, true);
    t.g.deal_damage(src, obj(s), d, false);
    t.resolve_all();
    t.clear_answers();
    let c = t.g.current(s);
    assert_eq!(t.g.obj(c).chars.name.as_str(), "Rooftop Saboteurs");
    t.g.objects[c.0 as usize].summoning_sick = false;
    c
}

/// Gitaxian Mindstinger on P0's battlefield: Aetherblade Agent transformed itself.
fn mindstinger(t: &mut TestGame, n: &str) -> ObjectId {
    let c = t.battlefield(P0, n);
    t.lands(P0, "Wastes", 4);
    t.lands(P0, "Island", 1);
    act(t, P0, c, "transform", &[]).expect("{4}{U/P}");
    t.resolve_all();
    assert_eq!(t.obj_now(c).chars.name.as_str(), "Gitaxian Mindstinger");
    c
}

/// `make` puts the creature `n` ("whenever ~ deals combat damage to a player or battle,
/// draw a card") onto P0's battlefield with power `power`.
fn draws_for_player_or_battle(n: &str, power: i32, make: fn(&mut TestGame, &str) -> ObjectId) {
    only_combat_damage(PLAYER_OR_BATTLE, &|| {
        let mut t = TestGame::new(2);
        let c = make(&mut t, n);
        (t, c)
    });
    let mut t = TestGame::new(2);
    let c = make(&mut t, n);
    let h = t.hand_size(P0);
    swing(&mut t, &[c]);
    assert_eq!(t.life(P1), 20 - power);
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (h + 1, 0), "one card");
    // It attacks a battle P1 protects.
    my_next_main(&mut t);
    t.answer_choose(P0, &[pl(P1)]);
    let b = etb(&mut t, P0, "Invasion of Segovia");
    let (h, d) = (t.hand_size(P0), t.obj(b).defense());
    let k = connect_with(&mut t, &[(c, obj(b))], &[]);
    assert_eq!(t.obj_now(b).defense(), d - power, "damage to the battle");
    assert_eq!(k, 1);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), h + 1);
    assert_eq!(t.life(P1), 20 - power);
}

#[test]
fn combat_damage_to_a_player_or_battle() {
    cr!("510.2", "510.3a", "603.2", "120.3a", "120.3h", "506.2");
    cases(&[
        // "Whenever this creature deals combat damage to a player or battle, draw a card."
        ("Invasion of Kamigawa // Rooftop Saboteurs", |_, n| {
            cr!("310.12b");
            ruling!(
                "Invasion of Kamigawa // Rooftop Saboteurs",
                "Damage dealt to a battle causes that many defense counters to be removed from it."
            );
            draws_for_player_or_battle(n, 2, saboteurs);
        }),
        // "Deathtouch. Whenever this creature deals combat damage to a player or battle, draw
        // a card."
        ("Aetherblade Agent // Gitaxian Mindstinger", |t, n| {
            draws_for_player_or_battle(n, 3, mindstinger);
            // The front face doesn't have the ability.
            let c = t.battlefield(P0, n);
            assert_eq!(connect(t, &[c]), 0);
        }),
        // "Bilbo can't be blocked by creatures with power 3 or greater. Whenever Bilbo deals
        // combat damage to a player or battle, put up to one target nonland permanent card
        // with mana value 3 or less from a graveyard onto the battlefield under its owner's
        // control."
        ("Bilbo, Unexpected Adventurer", |t, n| {
            cr!("115.1d", "202.3e", "110.2a");
            only_combat_damage(PLAYER_OR_BATTLE, &|| {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                (t, c)
            });
            let c = t.battlefield(P0, n);
            let yes = [
                t.graveyard(P0, "Grizzly Bears"),
                t.graveyard(P1, "Trained Armodon"),
                t.graveyard(P0, "Glorious Anthem"),
                t.graveyard(P1, "Feral Hydra"),
            ];
            let no = [
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P0, "Forest"),
                t.graveyard(P1, "Lightning Bolt"),
                t.battlefield(P1, "Memnite"),
                t.hand(P0, "Memnite"),
            ];
            ruling!(
                "Bilbo, Unexpected Adventurer",
                "If a card in a graveyard has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
            );
            t.answer_targets(P0, &[obj(yes[1])]);
            assert_eq!(connect(t, &[c]), 1);
            offers_n(t, (0, 1), &yes.map(obj), &no.map(obj));
            t.resolve_all();
            assert!(t.on_battlefield(yes[1]));
            assert_eq!(
                t.obj_now(yes[1]).controller,
                P1,
                "under its owner's control"
            );
            assert!(!tapped(t, yes[1]) && !t.obj_now(yes[1]).face_down);
            assert_eq!(gys(t), [4, 2]);
            // None.
            my_next_main(t);
            t.answer_targets(P0, &[]);
            swing(t, &[c]);
            assert_eq!(aims(t, P0), 2);
            assert_eq!(gys(t), [4, 2]);
            assert_eq!(t.life(P1), 16);
            // A card of yours.
            my_next_main(t);
            t.answer_targets(P0, &[obj(yes[0])]);
            swing(t, &[c]);
            assert_eq!(t.obj_now(yes[0]).controller, P0, "its owner");
            assert!(t.on_battlefield(yes[0]));
            // Blocking him: power 2, but not 3.
            let bear = t.battlefield(P1, "Grizzly Bears");
            my_next_main(t);
            assert!(!blocks(t, c, yes[1]), "power 3");
            my_next_main(t);
            assert!(blocks(t, c, bear), "power 2");
        }),
        // "Flying. Whenever this creature deals combat damage to a player or battle,
        // transform up to one target Incubator token you control."
        ("Attentive Skywarden", |t, n| {
            cr!("701.27a", "701.53b", "115.1d");
            only_combat_damage(PLAYER_OR_BATTLE, &|| {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                (t, c)
            });
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            jump(t, P1);
            cast_resolve(t, P1, "Eyes of Gitaxias", &[]);
            jump(t, P0);
            let theirs = all_tokens(t, P1)[0];
            cast_resolve(t, P0, "Eyes of Gitaxias", &[]);
            cast_resolve(t, P0, "Eyes of Gitaxias", &[]);
            let inc = all_tokens(t, P0);
            assert_eq!(inc.len(), 2);
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            let soldier = all_tokens(t, P0)[2];
            assert!(!t.obj_now(inc[0]).chars.is_creature());
            // A card that's a copy of an Incubator isn't a token.
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(inc[1])]);
            let copy = cast_resolve(t, P0, "Copy Artifact", &[]);
            assert!(t.obj_now(copy).chars.has_subtype("Incubator"));
            t.answer_targets(P0, &[obj(inc[0])]);
            assert_eq!(connect(t, &[c]), 1);
            let no = [theirs, soldier, bears, c, t.g.current(copy)].map(obj);
            offers_n(t, (0, 1), &[obj(inc[0]), obj(inc[1])], &no);
            t.resolve_all();
            is_tok(t, P0, inc[0], "3/3 Phyrexian artifact creature");
            assert!(t.obj_now(inc[1]).chars.has_subtype("Incubator"), "one");
            // The transformed token isn't an Incubator anymore. None is chosen.
            my_next_main(t);
            t.answer_targets(P0, &[]);
            assert_eq!(connect(t, &[c]), 1);
            offers_n(t, (0, 1), &[obj(inc[1])], &[obj(inc[0])]);
            t.resolve_all();
            assert!(!t.obj_now(inc[1]).chars.is_creature(), "up to one");
        }),
    ]);
}

#[test]
fn combat_damage_draws_cards() {
    cr!("510.2", "510.3a", "603.2", "121.1", "608.2c");
    cases(&[
        // "Flying, trample. Whenever this creature deals combat damage to a player, draw a
        // card if you had two or more creatures enter the battlefield under your control this
        // turn."
        ("Park Heights Pegasus", |t, n| {
            cr!("608.2i");
            plain_trigger(n);
            // Only what `enters` puts there enters this turn; the ability triggers anyway.
            let run = |enters: &dyn Fn(&mut TestGame)| {
                let mut t = TestGame::new(2);
                let c = old_perm(&mut t, n);
                enters(&mut t);
                let (h, h1) = (t.hand_size(P0), t.hand_size(P1));
                assert_eq!(connect(&mut t, &[c]), 1);
                t.resolve_all();
                assert_eq!(t.hand_size(P1), h1, "you draw");
                t.hand_size(P0) - h
            };
            assert_eq!(run(&|_| ()), 0);
            assert_eq!(
                run(&|t| {
                    etb(t, P0, "Grizzly Bears");
                    etb(t, P0, "Sol Ring");
                    etb(t, P1, "Grizzly Bears");
                }),
                0,
                "one creature under your control"
            );
            assert_eq!(
                run(&|t| {
                    for _ in 0..2 {
                        let b = etb(t, P0, "Grizzly Bears");
                        kill(t, b);
                    }
                }),
                1,
                "two entered, though they are gone"
            );
            let three = |t: &mut TestGame| {
                for _ in 0..3 {
                    etb(t, P0, "Grizzly Bears");
                }
            };
            assert_eq!(run(&three), 1, "or more");
            // Two that entered in the turn before.
            etb(t, P0, "Grizzly Bears");
            etb(t, P0, "Grizzly Bears");
            let c = old_perm(t, n);
            let h = t.hand_size(P0);
            swing(t, &[c]);
            assert_eq!(t.hand_size(P0), h, "this turn");
        }),
        // "This creature can't be blocked. Threshold — Whenever this creature deals combat
        // damage to a player, draw a card. Then discard a card unless there are seven or more
        // cards in your graveyard."
        ("Shoreline Looter", |_, n| {
            cr!("701.9b");
            plain_trigger(n);
            for (k, left) in [(6, 1), (7, 2), (8, 2)] {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                for _ in 0..k {
                    t.graveyard(P0, "Forest");
                }
                for _ in 0..9 {
                    t.graveyard(P1, "Forest");
                }
                let old = t.hand(P0, "Memnite");
                t.hand(P1, "Memnite");
                t.library_top(P0, "Island");
                t.answer_choose(P0, &[obj(old)]);
                swing(&mut t, &[c]);
                assert_eq!(t.hand_size(P0), left, "{k} cards in the graveyard");
                assert_eq!(t.graveyard_size(P0), k.max(7));
                assert_eq!((t.hand_size(P1), t.graveyard_size(P1)), (1, 9));
                if k == 6 {
                    assert_eq!(offered_names(&t, P0), ["Island", "Memnite"]);
                    assert_eq!(hand_names(&t, P0), ["Island"], "draw, then discard");
                }
            }
        }),
        // "Whenever Iymrith deals combat damage to a player, draw a card. Then if you have
        // fewer than three cards in hand, draw cards equal to the difference."
        ("Iymrith, Desert Doom", |_, n| {
            plain_trigger(n);
            for (before, after) in [(0, 3), (1, 3), (2, 3), (3, 4), (5, 6)] {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                for _ in 0..before {
                    t.hand(P0, "Forest");
                }
                swing(&mut t, &[c]);
                assert_eq!(hands(&t), [after, 0], "{before} cards in hand");
            }
        }),
        // "Skulk. Whenever Gregor, Shrewd Magistrate deals combat damage to a player, draw
        // cards equal to its power."
        ("Gregor, Shrewd Magistrate", |t, n| {
            cr!("608.2h");
            plain_trigger(n);
            let c = with_p1p1(t, P0, n, 1);
            assert_eq!(connect(t, &[c]), 1);
            assert_eq!(t.life(P1), 18);
            t.g.add_counters(obj(c), "+1/+1", 2, None);
            t.resolve_all();
            assert_eq!(hands(t), [4, 0], "its power now, not the damage");
            // It's gone: its power as it last existed on the battlefield.
            my_next_main(t);
            let h = t.hand_size(P0);
            assert_eq!(connect(t, &[c]), 1);
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            kill(t, c);
            assert_eq!(t.hand_size(P0), h + 5);
        }),
        // "Whenever April deals combat damage to a player, draw that many cards, then discard
        // a card."
        ("April, Reporter of the Weird", |t, n| {
            cr!("701.9b");
            plain_trigger(n);
            let c = with_p1p1(t, P0, n, 1);
            let old = t.hand(P0, "Memnite");
            t.hand(P1, "Memnite");
            stack_library(t, P0, &["Forest", "Island", "Swamp", "Plains"]);
            assert_eq!(connect(t, &[c]), 1);
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            t.answer_choose(P0, &[obj(old)]);
            t.resolve_all();
            assert_eq!(
                offered_names(t, P0),
                ["Forest", "Island", "Memnite", "Swamp"],
                "drew as many as the damage (3)"
            );
            assert_eq!(hand_names(t, P0), ["Forest", "Island", "Swamp"]);
            assert_eq!(t.zone(old), Zone::Graveyard(P0));
            only_you(t, 1);
        }),
        // "Deathtouch, ascend. Whenever this creature deals combat damage to a player, if you
        // have the city's blessing, draw a card."
        ("Deadeye Brawler", |t, n| {
            cr!("603.4", "702.131b");
            only_combat_damage(PLAYER, &|| {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                t.lands(P0, "Forest", 9);
                t.settle();
                (t, c)
            });
            let c = t.battlefield(P0, n);
            t.lands(P1, "Forest", 12);
            let ls = t.lands(P0, "Forest", 8);
            t.settle();
            assert_eq!(
                connect(t, &[c]),
                0,
                "nine permanents, an opponent's don't count"
            );
            ruling!(
                "Deadeye Brawler",
                "You must already have the city’s blessing in order for these abilities to trigger"
            );
            my_next_main(t);
            t.lands(P0, "Forest", 1);
            t.settle();
            ruling!(
                "Deadeye Brawler",
                "Once you have the city’s blessing, you have it for the rest of the game, even if you lose control of some or all of your permanents."
            );
            for l in ls {
                exile_it(t, l);
            }
            t.settle();
            let (h, h1) = (t.hand_size(P0), t.hand_size(P1));
            assert_eq!(connect(t, &[c]), 1);
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (h + 1, h1));
        }),
        // "Flying. Whenever this creature deals combat damage to a player, roll a d20. Draw
        // cards equal to the result. You have no maximum hand size for the rest of the game."
        ("Ancient Silver Dragon", |t, n| {
            cr!("706.2", "706.4", "402.2", "611.2a");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            t.g.dice.loaded.push_back(13);
            swing(t, &[c]);
            let rolls = t.g.turn_events.iter().filter_map(|e| match e {
                Event::DieRolled {
                    player,
                    sides,
                    result,
                    ..
                } => Some((*player, *sides, *result)),
                _ => None,
            });
            assert_eq!(rolls.collect::<Vec<_>>(), [(P0, 20, 13)]);
            assert_eq!(hands(t), [13, 0]);
            // The rest of the game, though the Dragon is gone; only you.
            kill(t, c);
            for _ in 0..9 {
                t.hand(P1, "Forest");
            }
            at(t, P1, Step::Upkeep);
            assert_eq!(hands(t), [13, 9], "no discard in your cleanup step");
            at(t, P0, Step::Upkeep);
            assert_eq!(hands(t), [13, 7], "an opponent discards down to seven");
            at(t, P1, Step::Upkeep);
            assert_eq!(hands(t), [14, 7]);
        }),
    ]);
}

#[test]
fn combat_damage_makes_players_lose_life_or_discard() {
    cr!("510.2", "510.3a", "603.2", "119.3", "701.9b");
    cases(&[
        // "Menace. When Black Widow enters, mill three cards. Whenever Black Widow deals
        // combat damage to a player, each opponent loses life equal to the number of creature
        // cards in your graveyard."
        ("Black Widow, Daring Operative", |t, n| {
            plain_trigger(n);
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            for x in ["Memnite", "Grizzly Bears", "Forest", "Lightning Bolt"] {
                t.graveyard(P0, x);
            }
            t.graveyard(P1, "Grizzly Bears");
            assert_eq!(connect(t, &[c]), 1);
            t.graveyard(P0, "Hill Giant");
            t.resolve_all();
            assert_eq!(lives(t), [20, 20 - 3 - 3, 17], "three creature cards");
        }),
        // "Flying. Whenever this creature deals combat damage to a player, that player loses 1
        // life for each artifact they control."
        ("Emissary of Despair", |t, n| {
            plain_trigger(n);
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            for a in ["Sol Ring", "Memnite", "Darksteel Citadel"] {
                t.battlefield(P2, a);
            }
            t.battlefield(P2, "Grizzly Bears");
            t.lands(P0, "Sol Ring", 4);
            t.lands(P1, "Sol Ring", 5);
            combat(t, &[(c, pl(P2))], &[]);
            assert_eq!(lives(t), [20, 20, 20 - 2 - 3]);
        }),
        // "Flying. Whenever this creature deals combat damage to a player, that player loses
        // life equal to the number of creatures they control unless they sacrifice a creature
        // of their choice. Unearth {6}{B}{B}."
        ("Tomb Blade", |_, n| {
            cr!("118.12a", "701.21a");
            plain_trigger(n);
            let game = || {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                let a = t.battlefield(P1, "Grizzly Bears");
                let b = t.battlefield(P1, "Memnite");
                t.battlefield(P1, "Craw Wurm");
                t.battlefield(P1, "Sol Ring");
                (t, c, a, b)
            };
            let (mut t, c, a, b) = game();
            t.answer_yes(P1, true);
            t.answer_choose(P1, &[obj(b)]);
            swing(&mut t, &[c]);
            assert_eq!(
                offered_names(&t, P1),
                ["Craw Wurm", "Grizzly Bears", "Memnite"]
            );
            assert_eq!(t.zone(b), Zone::Graveyard(P1));
            assert!(t.on_battlefield(a));
            assert_eq!(lives(&t), [20, 15], "only the combat damage");
            let (mut t, c, a, b) = game();
            t.answer_yes(P1, false);
            swing(&mut t, &[c]);
            assert_eq!(yes_asked(&t, P1), 1);
            assert!(t.on_battlefield(a) && t.on_battlefield(b));
            assert_eq!(lives(&t), [20, 15 - 3], "three creatures");
            let (mut t, c) = two_opponents(n);
            t.answer_yes(P2, true);
            only_p2(&mut t, c);
        }),
        // "Flying. When this creature enters, return a blue or black creature you control to
        // its owner's hand. Whenever this creature deals combat damage to a player, look at
        // that player's hand and choose a card from it. The player discards that card."
        ("Doomsday Specter", |t, n| {
            plain_trigger(n);
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            t.hand(P0, "Island");
            t.hand(P2, "Plains");
            t.hand(P1, "Memnite");
            let x = t.hand(P1, "Forest");
            t.answer_choose(P0, &[obj(x)]);
            swing(t, &[c]);
            assert_eq!(offered_names(t, P0), ["Forest", "Memnite"], "you choose");
            let p1s = entity_choices(t, P1);
            assert!(p1s.iter().all(|c| *c == [obj(x)]), "not P1");
            assert_eq!(t.zone(x), Zone::Graveyard(P1));
            assert_eq!(hands(t), [1, 1, 1]);
            let discarded =
                t.g.turn_events
                    .iter()
                    .any(|e| matches!(e, Event::Discarded { player, .. } if *player == P1));
            assert!(discarded, "P1 discards it");
            let (mut t, c) = two_opponents(n);
            only_p2(&mut t, c);
        }),
        // "Whenever this creature deals combat damage to a player, that player discards a card
        // and you draw a card."
        ("Dimir Cutpurse", |t, n| {
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            t.hand(P1, "Memnite");
            let x = t.hand(P1, "Forest");
            t.answer_choose(P1, &[obj(x)]);
            swing(t, &[c]);
            assert_eq!(offered_names(t, P1), ["Forest", "Memnite"], "they choose");
            assert_eq!(t.zone(x), Zone::Graveyard(P1));
            assert_eq!(hands(t), [1, 1]);
            // With no card to discard, you draw all the same.
            let x = hand_ids(t, P1)[0];
            exile_it(t, x);
            my_next_main(t);
            for x in hand_ids(t, P1) {
                exile_it(t, x);
            }
            let h = t.hand_size(P0);
            swing(t, &[c]);
            assert_eq!(hands(t), [h + 1, 0]);
            let (mut t, c) = two_opponents(n);
            only_p2(&mut t, c);
        }),
        // "First strike. Whenever this creature deals combat damage to a player, that player
        // discards a card at random. {B}: Regenerate this creature."
        ("Rakdos Ringleader", |_, n| {
            plain_trigger(n);
            // At random: P1 isn't asked, and it isn't always the same card.
            let mut seen = std::collections::BTreeSet::new();
            for seed in 0..40 {
                let cfg = GameConfig {
                    seed,
                    ..Default::default()
                };
                let mut t = TestGame::with_config(2, cfg);
                let c = t.battlefield(P0, n);
                t.hand(P1, "Memnite");
                t.hand(P1, "Forest");
                t.hand(P0, "Island");
                swing(&mut t, &[c]);
                assert_eq!(hands(&t), [1, 1]);
                assert!(entity_choices(&t, P1).is_empty() && entity_choices(&t, P0).is_empty());
                seen.extend(hand_names(&t, P1));
                if seen.len() == 2 {
                    break;
                }
            }
            assert_eq!(seen.len(), 2, "either card");
            let (mut t, c) = two_opponents(n);
            only_p2(&mut t, c);
        }),
        // "Flying. Hellbent — Whenever this creature deals combat damage to a player, if you
        // have no cards in hand, that player discards a card at random."
        ("Headless Specter", |t, n| {
            cr!("603.4");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            t.hand(P1, "Memnite");
            t.hand(P1, "Forest");
            swing(t, &[c]);
            assert_eq!(hands(t), [0, 1]);
            assert!(entity_choices(t, P1).is_empty(), "at random");
            // A card in your hand as damage is dealt.
            my_next_main(t);
            let h = t.hand_size(P1);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(connect(t, &[c]), 0);
            // A card in your hand as it resolves.
            my_next_main(t);
            for x in hand_ids(t, P0) {
                exile_it(t, x);
            }
            assert_eq!(connect(t, &[c]), 1);
            t.hand(P0, "Island");
            t.resolve_all();
            assert_eq!(t.hand_size(P1), h + 1, "it drew for its turn, no discard");
            let (mut t, c) = two_opponents(n);
            only_p2(&mut t, c);
        }),
    ]);
}

#[test]
fn combat_damage_moves_library_cards() {
    cr!("510.2", "510.3a", "603.2");
    cases(&[
        // "Flying. Whenever this creature deals combat damage to a player, each player mills a
        // card."
        ("Eye Collector", |t, n| {
            cr!("701.17a");
            plain_trigger(n);
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let tops = [P0, P1, P2].map(|p| t.library_top(p, "Forest"));
            swing(t, &[c]);
            assert_eq!(gys(t), [1, 1, 1]);
            for (x, p) in tops.iter().zip([P0, P1, P2]) {
                assert_eq!(t.zone(*x), Zone::Graveyard(p), "the top card");
            }
        }),
        // "Flying. Metalcraft — Whenever this creature deals combat damage to a player, if you
        // control three or more artifacts, that player mills four cards."
        ("Screeching Silcaw", |t, n| {
            cr!("603.4", "701.17a");
            only_combat_damage(PLAYER, &|| {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                t.lands(P0, "Sol Ring", 3);
                (t, c)
            });
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            t.lands(P1, "Sol Ring", 3);
            t.lands(P0, "Sol Ring", 2);
            assert_eq!(connect(t, &[c]), 0, "two artifacts of yours");
            my_next_main(t);
            let m = t.battlefield(P0, "Memnite");
            swing(t, &[c]);
            assert_eq!(gys(t), [0, 4, 0]);
            my_next_main(t);
            assert_eq!(connect(t, &[c]), 1);
            exile_it(t, m);
            t.resolve_all();
            assert_eq!(gys(t), [0, 4, 0], "two as it resolves");
            my_next_main(t);
            t.lands(P0, "Sol Ring", 2);
            swing(t, &[c]);
            assert_eq!(gys(t), [0, 8, 0], "four artifacts: three or more");
            my_next_main(t);
            combat(t, &[(c, pl(P2))], &[]);
            assert_eq!(gys(t), [0, 8, 4], "that player");
        }),
        // "Menace. Whenever this Vehicle deals combat damage to a player, mill four cards. You
        // may put a permanent card from among them onto the battlefield. Crew 2."
        ("Mole Module", |_, n| {
            cr!("701.17a", "603.5", "702.122a");
            plain_trigger(n);
            for take in [true, false] {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                let b = t.battlefield(P0, "Grizzly Bears");
                t.graveyard(P0, "Craw Wurm");
                let lib = stack_library(
                    &mut t,
                    P0,
                    &[
                        "Hill Giant",
                        "Forest",
                        "Lightning Bolt",
                        "Sol Ring",
                        "Memnite",
                    ],
                );
                crew(&mut t, c, &[b]);
                let pick: Vec<Entity> = take.then_some(obj(lib[1])).into_iter().collect();
                t.answer_yes(P0, take);
                t.answer_choose_moved(P0, &pick);
                swing(&mut t, &[c]);
                t.clear_answers();
                assert_eq!(t.life(P1), 14);
                assert_eq!(t.zone(lib[4]), Zone::Library(P0), "four cards");
                assert_eq!(t.on_battlefield(lib[1]), take);
                assert_eq!(t.graveyard_size(P0), 5 - take as usize, "taken: {take}");
                only_you(&t, 0);
                if take {
                    // One permanent card of those milled this way.
                    assert_eq!(offered_names(&t, P0), ["Forest", "Hill Giant", "Sol Ring"]);
                    assert_eq!(choice_max(&t, P0), 1);
                    assert_eq!(t.obj_now(lib[1]).controller, P0);
                    assert!(!tapped(&t, lib[1]));
                }
            }
        }),
        // "Trample. Whenever Borborygmos Enraged deals combat damage to a player, reveal the
        // top three cards of your library. Put all land cards revealed this way into your hand
        // and the rest into your graveyard. Discard a land card: 3 damage to any target."
        ("Borborygmos Enraged", |t, n| {
            cr!("701.20a");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            let l = stack_library(t, P0, &["Forest", "Memnite", "Darksteel Citadel", "Island"]);
            swing(t, &[c]);
            assert_eq!(t.life(P1), 13);
            assert!(l[..3].iter().all(|x| was_revealed(t, *x)));
            assert_eq!(hand_names(t, P0), ["Darksteel Citadel", "Forest"]);
            assert_eq!(t.zone(l[1]), Zone::Graveyard(P0));
            assert_eq!((t.zone(l[3]), gys(t)), (Zone::Library(P0), vec![1, 0]));
        }),
        // "Trample. Whenever this creature deals combat damage to a player, surveil 3.
        // Delirium — This creature gets +2/+2 as long as there are four or more card types
        // among cards in your graveyard."
        ("Grim Flayer", |t, n| {
            cr!("701.25a");
            plain_trigger(n);
            ruling!(
                "Grim Flayer",
                "or you may put some of those cards on top and the rest of them into your graveyard"
            );
            let c = t.battlefield(P0, n);
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P0, "Glorious Anthem");
            let l = stack_library(t, P0, &["Forest", "Island", "Grizzly Bears", "Swamp"]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![l[1]], vec![l[0], l[2]]),
            );
            assert_eq!(t.pt(c), (2, 2));
            swing(t, &[c]);
            assert_eq!(surveils(t), [3]);
            only_you(t, 0);
            assert_eq!(
                (t.zone(l[0]), t.zone(l[2])),
                (Zone::Graveyard(P0), Zone::Graveyard(P0))
            );
            assert_eq!(top(t, P0), l[1], "kept on top");
            assert_eq!(t.pt(c), (4, 4), "instant, enchantment, land and creature");
            exile_it(t, l[0]);
            t.g.recompute();
            assert_eq!(t.pt(c), (2, 2), "three card types");
        }),
        // "Whenever this creature deals combat damage to a player, that player reveals the top
        // two cards of their library. You choose one of those cards and put it into their
        // graveyard."
        ("Balshan Beguiler", |t, n| {
            cr!("701.20a");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            let l = stack_library(t, P1, &["Forest", "Memnite", "Island"]);
            t.answer_choose(P0, &[obj(l[1])]);
            swing(t, &[c]);
            assert!(was_revealed(t, l[0]) && was_revealed(t, l[1]));
            assert!(!was_revealed(t, l[2]), "the top two");
            assert_eq!(offered_names(t, P0), ["Forest", "Memnite"]);
            assert!(entity_choices(t, P1).is_empty(), "you choose");
            assert_eq!(t.zone(l[1]), Zone::Graveyard(P1));
            assert_eq!(t.g.current(l[0]), top(t, P1), "the other stays on top");
            assert_eq!(gys(t), [0, 1]);
            let (mut t, c) = two_opponents(n);
            only_p2(&mut t, c);
        }),
        // "Flying. Whenever this creature deals combat damage to a player, you gain 1 life and
        // surveil 1. Disguise {4}{B}."
        ("Basilica Stalker", |t, n| {
            cr!("701.25a", "119.3");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            let l = stack_library(t, P0, &["Forest", "Island"]);
            t.answer(P0, DecisionKind::Surveil, Answer::Split(vec![], vec![l[0]]));
            swing(t, &[c]);
            assert_eq!(lives(t), [21, 17]);
            assert_eq!(surveils(t), [1]);
            only_you(t, 0);
            assert_eq!(t.zone(l[0]), Zone::Graveyard(P0));
            assert_eq!(top(t, P0), l[1]);
        }),
    ]);
}

#[test]
fn combat_damage_takes_or_creates_permanents() {
    cr!("510.2", "510.3a", "603.2");
    cases(&[
        // "Flying, trample. Whenever this creature deals combat damage to a player, gain
        // control of all artifacts that player controls. At the beginning of your upkeep, if
        // you control twenty or more artifacts, you win the game."
        ("Hellkite Tyrant", |t, n| {
            cr!("611.2a", "611.2c");
            plain_trigger(n);
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let theirs = ["Sol Ring", "Memnite", "Darksteel Citadel"].map(|x| t.battlefield(P1, x));
            let no = ["Grizzly Bears", "Forest"].map(|x| t.battlefield(P1, x));
            let p2s = t.battlefield(P2, "Sol Ring");
            swing(t, &[c]);
            assert!(theirs.iter().all(|x| t.obj_now(*x).controller == P0));
            assert!(no.iter().all(|x| t.obj_now(*x).controller == P1));
            assert_eq!(t.obj_now(p2s).controller, P2);
            // An artifact that enters later isn't affected; the control doesn't end.
            let late = t.battlefield(P1, "Sol Ring");
            kill(t, c);
            my_next_main(t);
            assert!(theirs.iter().all(|x| t.obj_now(*x).controller == P0));
            assert_eq!(t.obj_now(late).controller, P1);
            let (mut t, c) = two_opponents(n);
            only_p2(&mut t, c);
        }),
        // "Whenever this creature deals combat damage to a player, that player sacrifices a
        // permanent of their choice."
        ("Akki Underminer", |t, n| {
            cr!("701.21a");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Darksteel Ingot");
            t.battlefield(P1, "Grizzly Bears");
            let f = t.battlefield(P1, "Forest");
            t.answer_choose(P1, &[obj(f)]);
            swing(t, &[c]);
            assert_eq!(
                offered_names(t, P1),
                ["Darksteel Ingot", "Forest", "Grizzly Bears"],
                "any permanent they control"
            );
            assert_eq!(t.zone(f), Zone::Graveyard(P1));
            assert_eq!(gys(t), [0, 1], "one permanent");
            let (mut t, c) = two_opponents(n);
            only_p2(&mut t, c);
        }),
        // "Menace. Whenever this creature deals combat damage to a player, open an
        // Attraction."
        ("Quick Fixer", |t, n| {
            cr!("701.51b");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            let deck = |t: &mut TestGame, p, names: &[&str]| -> Vec<ObjectId> {
                let v: Vec<ObjectId> = names.iter().map(|a| t.command(p, a)).collect();
                for x in &v {
                    t.g.objects[x.0 as usize].face_down = true;
                }
                t.g.recompute();
                v
            };
            let mine = deck(t, P0, &["Information Booth", "Kiddie Coaster"]);
            let theirs = deck(t, P1, &["Information Booth"]);
            swing(t, &[c]);
            assert!(
                t.on_battlefield(mine[0]),
                "the top card of your Attraction deck"
            );
            let o = t.obj_now(mine[0]);
            assert!(!o.face_down && o.controller == P0);
            assert!(o.chars.has_subtype("Attraction"));
            assert_eq!(
                (t.zone(mine[1]), t.zone(theirs[0])),
                (Zone::Command, Zone::Command)
            );
        }),
        // "Wayfaring Temple's power and toughness are each equal to the number of creatures
        // you control. Whenever this creature deals combat damage to a player, populate."
        ("Wayfaring Temple", |t, n| {
            cr!("701.36a", "707.2", "604.3");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            ruling!(
                "Wayfaring Temple",
                "its first ability will count itself, so it'll be at least 1/1"
            );
            assert_eq!(t.pt(c), (1, 1));
            ruling!(
                "Wayfaring Temple",
                "If you control no creature tokens when you populate, nothing will happen."
            );
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            swing(t, &[c]);
            assert_eq!((t.life(P1), ntok(t, P0), ntok(t, P1)), (19, 0, 2));
            my_next_main(t);
            cast_resolve(t, P0, "Dragon Fodder", &[]);
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            let toks = all_tokens(t, P0);
            assert_eq!(t.pt(c), (6, 6), "creatures you control");
            ruling!(
                "Wayfaring Temple",
                "The new token doesn't copy whether the original token is tapped or untapped, whether it has any counters on it"
            );
            t.g.tap(toks[1]);
            t.g.add_counters(obj(toks[1]), "+1/+1", 1, None);
            t.answer_choose(P0, &[obj(toks[1])]);
            swing(t, &[c]);
            assert_eq!(t.life(P1), 13);
            let yes: Vec<Entity> = toks.iter().map(|x| obj(*x)).collect();
            let theirs = all_tokens(t, P1)[0];
            offered_choice(t, &yes, &[obj(bears), obj(c), obj(theirs)]);
            let after = all_tokens(t, P0);
            assert_eq!(after.len(), 5, "one more");
            is_tok(t, P0, after[4], "1/1 red Goblin creature");
            assert_eq!(t.pt(c), (7, 7));
        }),
        // "Flying. Whenever this Vehicle deals combat damage to a player, put the top two
        // cards of that player's library onto the battlefield face down under your control.
        // They're 2/2 Cyberman artifact creatures. Crew 4."
        ("Cybership", |t, n| {
            cr!("708.2", "110.2a", "702.37e", "702.122a");
            plain_trigger(n);
            let v = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Craw Wurm");
            let l = stack_library(t, P1, &["Forest", "Battering Craghorn", "Island"]);
            crew(t, v, &[w]);
            swing(t, &[v]);
            assert_eq!(t.life(P1), 12);
            assert_eq!(t.zone(l[2]), Zone::Library(P1), "the top two");
            ruling!(
                "Cybership",
                "is a 2/2 Cyberman artifact creature with no name and no color"
            );
            for x in &l[..2] {
                let o = t.obj_now(*x);
                assert!(t.on_battlefield(*x) && o.face_down && !o.tapped);
                assert_eq!((o.controller, o.owner), (P0, P1), "under your control");
                assert_eq!(t.pt(*x), (2, 2));
                assert_eq!(o.chars.subtypes.iter().collect::<Vec<_>>(), ["Cyberman"]);
                assert!(o.chars.is(CardType::Artifact) && o.chars.is_creature());
                assert!(!o.chars.is_land());
                assert_eq!(
                    (o.chars.name.as_str(), o.chars.colors.iter().count()),
                    ("", 0)
                );
            }
            ruling!(
                "Cybership",
                "If the face-down card has a morph ability, its controller may turn it face up by paying the associated morph cost."
            );
            ruling!(
                "Cybership",
                "the effect making it a Cyberman ends. It will be whatever is printed on the card."
            );
            t.lands(P0, "Mountain", 3);
            let g = t.g.current(l[1]);
            special(t, SpecialAction::TurnFaceUp { obj: g });
            let o = t.obj_now(g);
            assert_eq!(o.chars.name.as_str(), "Battering Craghorn");
            assert_eq!(t.pt(g), (3, 1));
            assert!(!o.chars.is(CardType::Artifact) && !o.chars.has_subtype("Cyberman"));
            assert_eq!(o.controller, P0);
            kill(t, l[0]);
            assert_eq!(t.zone(l[0]), Zone::Graveyard(P1), "its owner's graveyard");
            let (mut t, v) = two_opponents(n);
            let w = t.battlefield(P0, "Craw Wurm");
            crew(&mut t, v, &[w]);
            only_p2(&mut t, v);
        }),
    ]);
}

#[test]
fn combat_damage_with_other_effects() {
    cr!("510.2", "510.3a", "603.2");
    cases(&[
        // "Flying. Whenever Photon deals combat damage to a player, add that much mana of any
        // one color. Until end of turn, you don't lose this mana as steps and phases end."
        ("Photon, Mighty Marvel", |t, n| {
            cr!("106.4", "500.5", "611.2a");
            plain_trigger(n);
            let c = with_p1p1(t, P0, n, 1);
            assert_eq!(connect(t, &[c]), 1);
            t.g.player_mut(P0).mana_pool.add_type(ManaType::G, 1);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            t.resolve_all();
            assert_eq!(last_options(t).len(), 5, "one color of the five");
            let pool = |t: &TestGame| {
                let m = &t.g.player(P0).mana_pool;
                (m.count(ManaType::U), m.count(ManaType::G), m.total())
            };
            assert_eq!(pool(t), (3, 1, 4), "that much blue mana");
            assert_eq!(t.g.player(P1).mana_pool.total(), 0);
            at(t, P0, Step::EndOfCombat);
            assert_eq!(pool(t), (3, 0, 3), "other mana is lost");
            at(t, P0, Step::End);
            assert_eq!(pool(t), (3, 0, 3));
            // It can be spent.
            t.g.turn.priority = Some(P0);
            let r = t.hand(P0, "Reach Through Mists");
            t.cast(P0, r).go();
            t.resolve_all();
            assert_eq!(pool(t), (2, 0, 2));
            at(t, P1, Step::Upkeep);
            assert_eq!(pool(t), (0, 0, 0), "until end of turn");
        }),
        // "At the beginning of your upkeep, sacrifice a Snake. Whenever Shisato deals combat
        // damage to a player, that player skips their next untap step."
        ("Shisato, Whispering Hunter", |t, n| {
            cr!("614.10", "614.10a", "502.3");
            plain_trigger(n);
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P2, "Grizzly Bears");
            let p1s = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            combat(t, &[(c, pl(P2))], &[]);
            for x in [theirs, p1s, mine] {
                t.g.tap(x);
            }
            at(t, P1, Step::Upkeep);
            assert!(!tapped(t, p1s), "that player only");
            at(t, P2, Step::Upkeep);
            assert!(tapped(t, theirs), "skipped");
            at(t, P0, Step::Upkeep);
            assert!(!tapped(t, mine));
            assert!(!t.on_battlefield(c), "the only Snake");
            at(t, P2, Step::Upkeep);
            assert!(!tapped(t, theirs), "only the next one");
        }),
        // "Flying, vigilance. Ceaseless Tempest — Whenever Storm deals combat damage to a
        // player, the next instant or sorcery spell you cast this turn has storm."
        ("Storm, Force of Nature", |t, n| {
            cr!("702.40a", "707.10");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            assert_eq!(casts(t, P0, "Grizzly Bears", &[]), 0);
            t.resolve_all();
            assert_eq!(connect(t, &[c]), 1);
            t.resolve_all();
            assert_eq!(t.life(P1), 17);
            // Not an opponent's spell, not a creature spell: they count as spells cast
            // before the next one.
            assert_eq!(casts(t, P1, "Lightning Bolt", &[pl(P0)]), 0);
            t.resolve_all();
            assert_eq!(t.life(P0), 17);
            at(t, P0, Step::PostcombatMain);
            assert_eq!(casts(t, P0, "Memnite", &[]), 0);
            t.resolve_all();
            assert_eq!(casts(t, P0, "Lightning Bolt", &[pl(P1)]), 1, "it has storm");
            t.resolve();
            assert_eq!(t.stack_len(), 1 + 3, "three spells were cast before it");
            t.resolve_all();
            assert_eq!(lives(t), [17, 17 - 4 * 3]);
            assert_eq!(
                casts(t, P0, "Lightning Bolt", &[pl(P0)]),
                0,
                "only the next one"
            );
            // A sorcery; and only this turn.
            for later in [false, true] {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                swing(&mut t, &[c]);
                if later {
                    my_next_main(&mut t);
                } else {
                    at(&mut t, P0, Step::PostcombatMain);
                }
                let k = casts(&mut t, P0, "Divination", &[]);
                assert_eq!(k, !later as usize, "a later turn: {later}");
            }
        }),
        // "Skulk. Parallel Universe — Whenever this creature deals combat damage to a player,
        // time travel."
        ("Time Beetle", |t, n| {
            cr!("701.56a");
            ruling!(
                "Time Beetle",
                "For each of them, you choose whether you want to put a time counter on that card or permanent, remove a time counter from it, or do neither."
            );
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            let put = |t: &mut TestGame, x: ObjectId, k: u32| {
                t.g.add_counters(obj(x), "time", k, None);
            };
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let s = t.exile(P0, "Rift Bolt");
            let s2 = t.exile(P0, "Rift Bolt");
            let not_suspended = t.exile(P0, "Lightning Bolt");
            for (x, k) in [
                (a, 2),
                (b, 2),
                (theirs, 2),
                (s, 3),
                (s2, 3),
                (not_suspended, 2),
            ] {
                put(t, x, k);
            }
            // Add, remove, remove, neither.
            for i in [0, 1, 1, 2] {
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
            }
            swing(t, &[c]);
            let time = |t: &TestGame, x| t.counters(x, "time");
            assert_eq!([a, b, s, s2].map(|x| time(t, x)), [3, 1, 2, 3]);
            assert_eq!(
                (time(t, theirs), time(t, not_suspended), time(t, c)),
                (2, 2, 0)
            );
        }),
        // "Whenever Bioluminary deals combat damage to a player, you get {TK}{TK}, then you may
        // put a sticker on a nonland permanent you own."
        ("Bioluminary", |_, n| {
            cr!("107.17", "123.3", "123.3c");
            use mtg_engine::stickers::{self, *};
            plain_trigger(n);
            for accept in [true, false] {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                let kind = StickerKind::PowerToughness(6, 5);
                // The sticker costs both tickets this ability gives.
                let sheet = StickerSheet {
                    name: "Test Sheet".into(),
                    stickers: vec![StickerDef {
                        kind,
                        ticket_cost: 2,
                    }],
                };
                stickers::choose_sheets(&mut t.g, P0, vec![sheet], SheetFormat::Limited).unwrap();
                let bears = t.battlefield(P0, "Grizzly Bears");
                let land = t.battlefield(P0, "Forest");
                let theirs = t.battlefield(P1, "Grizzly Bears");
                t.answer_yes(P0, accept);
                t.answer_choose(P0, &[obj(bears)]);
                swing(&mut t, &[c]);
                t.clear_answers();
                let tickets = |p| t.g.player(p).counter(mtg_engine::types::counters::TICKET);
                let tk = tickets(P0);
                assert_eq!((yes_asked(&t, P0), tickets(P1)), (1, 0));
                if accept {
                    offered_choice(&t, &[obj(bears), obj(c)], &[obj(land), obj(theirs)]);
                    assert_eq!((t.pt(bears), tk), ((6, 5), 0));
                } else {
                    assert_eq!((t.pt(bears), tk), ((2, 2), 2), "you keep {{TK}}{{TK}}");
                }
                assert_eq!(stickers::is_stickered(&t.g, bears), accept);
                assert!(!stickers::is_stickered(&t.g, theirs));
            }
        }),
        // "Whenever this creature deals combat damage to a player, if you control a Swamp, you
        // may have that player discard a card."
        ("Slavering Nulls", |t, n| {
            cr!("603.4", "603.5", "701.9b");
            only_combat_damage(PLAYER, &|| {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                t.battlefield(P0, "Swamp");
                (t, c)
            });
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Island");
            t.battlefield(P1, "Swamp");
            for x in ["Memnite", "Forest"] {
                t.hand(P1, x);
            }
            assert_eq!(connect(t, &[c]), 0, "an opponent's Swamp, not yours");
            my_next_main(t);
            let s = t.battlefield(P0, "Swamp");
            t.answer_yes(P0, true);
            let x = hand_ids(t, P1)[1];
            t.answer_choose(P1, &[obj(x)]);
            let h = t.hand_size(P1);
            swing(t, &[c]);
            assert_eq!(entity_choices(t, P1).pop().unwrap().len(), h, "they choose");
            assert_eq!((t.zone(x), t.hand_size(P1)), (Zone::Graveyard(P1), h - 1));
            my_next_main(t);
            t.answer_yes(P0, false);
            swing(t, &[c]);
            assert_eq!((yes_asked(t, P0), t.graveyard_size(P1)), (2, 1), "declined");
            my_next_main(t);
            assert_eq!(connect(t, &[c]), 1);
            exile_it(t, s);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!((yes_asked(t, P0), t.graveyard_size(P1)), (2, 1), "no Swamp");
            let (mut t, c) = two_opponents(n);
            t.battlefield(P0, "Swamp");
            t.answer_yes(P0, true);
            only_p2(&mut t, c);
        }),
        // "Whenever this creature deals combat damage to a player, if you control an Island,
        // you may draw a card."
        ("Shoreline Salvager", |t, n| {
            cr!("603.4", "603.5", "121.1");
            only_combat_damage(PLAYER, &|| {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                t.battlefield(P0, "Island");
                (t, c)
            });
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Swamp");
            t.battlefield(P1, "Island");
            assert_eq!(connect(t, &[c]), 0, "an opponent's Island, not yours");
            my_next_main(t);
            let i = t.battlefield(P0, "Island");
            let (h, h1) = (t.hand_size(P0), t.hand_size(P1));
            t.answer_yes(P0, true);
            swing(t, &[c]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (h + 1, h1));
            my_next_main(t);
            t.answer_yes(P0, false);
            swing(t, &[c]);
            assert_eq!((yes_asked(t, P0), t.hand_size(P0)), (2, h + 2), "declined");
            my_next_main(t);
            assert_eq!(connect(t, &[c]), 1);
            exile_it(t, i);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!((yes_asked(t, P0), t.hand_size(P0)), (2, h + 3), "no Island");
        }),
    ]);
}
