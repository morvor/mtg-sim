//! Rules that take stock of the cards of a game find each card of a merged or melded permanent
//! (CR 713.8, 731.3): restarting the game (CR 728), subgames (CR 730) and a commander's color
//! identity (CR 903.4).

use crate::merged_permanents_second_look::{main_phase, melded, merged, RATS};
use crate::r614_audit_common::{cast_resolve, obj};
use crate::r730_merging::{mutate_with, soldier_token};
use mtg_engine::card::card;
use mtg_engine::decision::Answer;
use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
use mtg_engine::subgame::{self, Subgame};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The cards of the game named `name`, each as (its owner, its zone, whether it's a commander).
fn cards_named(g: &Game, name: &str) -> Vec<(PlayerId, Zone, bool)> {
    let there = |o: &&object::GameObject| {
        let card = o.card.as_ref().is_some_and(|c| c.name == name);
        card && o.kind == ObjKind::Card && o.next.is_none() && o.zone != Zone::Nowhere
    };
    let cards = g.objects.iter().filter(there);
    cards.map(|o| (o.owner, o.zone, o.is_commander)).collect()
}

/// How many cards each player has in the new game after Karn Liberated's "−14: Restart the game,
/// leaving in exile all non-Aura permanent cards exiled with Karn. Then put those cards onto the
/// battlefield under your control."
fn restart(t: &mut TestGame, karn: ObjectId) -> [usize; 2] {
    t.g.obj_mut(karn).counters.insert("loyalty".into(), 30);
    t.activate(P0, karn, 2, &[]).expect("restart the game");
    t.g.resolve_top();
    assert_eq!(t.g.turn.number, 1);
    [P0, P1].map(|p| t.library_size(p) + t.hand_size(p))
}

fn without_mulligans(variant: Variant) -> TestGame {
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            variant,
            skip_mulligans: true,
            ..Default::default()
        },
    );
    t.set_step(P0, Step::PrecombatMain);
    t
}

// --- Restarting the game -----------------------------------------------------------------------

#[test]
fn each_card_of_a_merged_permanent_is_in_the_restarted_game() {
    cr!("728.2", "713.8", "731.3");
    // (Who owns the permanent, the permanent, the cards that represent it.)
    type Board = fn(&mut TestGame) -> (PlayerId, &'static [&'static str]);
    let boards: [Board; 6] = [
        |t| {
            merged(t, P0, "Grizzly Bears", true);
            (P0, &["Grizzly Bears", "Gemrazer"])
        },
        |t| {
            merged(t, P1, "Grizzly Bears", false);
            (P1, &["Grizzly Bears", "Gemrazer"])
        },
        |t| {
            melded(t, P1, RATS, "Chittering Host");
            (P1, &["Graf Rats", "Midnight Scavengers"])
        },
        |t| {
            let host = melded(t, P0, RATS, "Chittering Host");
            mutate_with(t, P0, "Gemrazer", host, true);
            (P0, &["Graf Rats", "Midnight Scavengers", "Gemrazer"])
        },
        // The permanent is a token as long as the token is its topmost component (CR 731.2d), but
        // the card under it is a card of the game all the same.
        |t| {
            let token = soldier_token(t, P0);
            mutate_with(t, P0, "Gemrazer", token, false);
            (P0, &["Gemrazer"])
        },
        |t| {
            let token = soldier_token(t, P0);
            mutate_with(t, P0, "Gemrazer", token, true);
            (P0, &["Gemrazer"])
        },
    ];
    for (i, board) in boards.into_iter().enumerate() {
        let mut t = without_mulligans(Variant::Standard);
        let karn = t.battlefield(P0, "Karn Liberated");
        let mut expected = [P0, P1].map(|p| t.library_size(p) + t.hand_size(p));
        expected[0] += 1;
        let (owner, cards) = board(&mut t);
        expected[owner.idx()] += cards.len();
        assert_eq!(restart(&mut t, karn), expected, "board {i}");
        for c in cards {
            let there = cards_named(&t.g, c);
            assert_eq!(there.len(), 1, "board {i}: {c}: {there:?}");
            assert_eq!(there[0].0, owner, "board {i}: {c}");
        }
        assert!(cards_named(&t.g, "Chittering Host").is_empty());
    }
}

#[test]
fn a_commander_among_others_begins_the_restarted_game_in_the_command_zone() {
    cr!("728.1", "728.2", "903.3", "903.3c", "903.6");
    ruling!(
        "Karn Liberated",
        "each player puts their commander into the command zone before shuffling their deck"
    );
    // P0's commander is under the Gemrazer, or on top of the creature it mutated onto; exiled with
    // Karn with the other card, it remains in exile and enters the battlefield.
    for (on_top, exiled) in [(true, false), (false, false), (true, true), (false, true)] {
        let mut t = without_mulligans(Variant::Commander);
        let name = "Isamaru, Hound of Konda";
        let karn = t.battlefield(P0, "Karn Liberated");
        let isamaru = t.battlefield(P0, name);
        t.g.obj_mut(isamaru).is_commander = true;
        t.g.players[0].commander_names.push(name.into());
        mutate_with(&mut t, P0, "Gemrazer", isamaru, on_top);
        if exiled {
            // −3: Exile target permanent. (P0 leaves their commander in exile.)
            t.g.obj_mut(karn).counters.insert("loyalty".into(), 30);
            t.answer_yes(P0, false);
            t.activate(P0, karn, 1, &[obj(isamaru)])
                .expect("exile the creature");
            t.resolve_all();
            assert!(t.in_exile(name) && t.in_exile("Gemrazer"));
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
        }
        restart(&mut t, karn);
        let case = format!("on top: {on_top}, exiled: {exiled}: {}", t.dump_log());
        let zone = if exiled {
            Zone::Battlefield
        } else {
            Zone::Command
        };
        assert_eq!(cards_named(&t.g, name), [(P0, zone, true)], "{case}");
        let gemrazer = cards_named(&t.g, "Gemrazer");
        assert_eq!(gemrazer.len(), 1, "{case}");
        assert!(!gemrazer[0].2, "{case}");
        assert_eq!(gemrazer[0].1 == Zone::Battlefield, exiled, "{case}");
    }
}

// --- A commander's color identity --------------------------------------------------------------

/// The life P0 pays for War Room's "{3}, {T}, Pay life equal to the number of colors in your
/// commanders' color identity: Draw a card."
fn war_room(t: &mut TestGame) -> i32 {
    let room = t.battlefield(P0, "War Room");
    t.lands(P0, "Wastes", 3);
    let life = t.life(P0);
    let hand = t.hand_size(P0);
    t.activate(P0, room, 1, &[]).expect("War Room's ability");
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1, "{}", t.dump_log());
    life - t.life(P0)
}

#[test]
fn a_commanders_color_identity_is_that_of_its_card_whatever_represents_the_permanent_with_it() {
    cr!("903.3b", "903.3c", "903.4", "903.4a");
    ruling!("War Room", "Color identity is set before the game begins");
    ruling!(
        "Fang, Fearless l'Cie",
        "a meld card's color identity is determined only by the mana costs and mana symbols in the rules text of its front face"
    );
    // Vadrok, Apex of Thunder is white, blue and red; the Dreamtail Heron is blue.
    for on_top in [true, false] {
        let mut t = main_phase();
        t.g.config.variant = Variant::Commander;
        let vadrok = t.battlefield(P0, "Vadrok, Apex of Thunder");
        t.g.obj_mut(vadrok).is_commander = true;
        assert_eq!(war_room(&mut t), 3);
        mutate_with(&mut t, P0, "Dreamtail Heron", vadrok, on_top);
        assert_eq!(war_room(&mut t), 3, "the Heron on top: {on_top}");
    }
    // Fang, Fearless l'Cie is black, and Vanille, Cheerful l'Cie black and green, as is the
    // Ragnarok they meld into.
    let pair = ["Fang, Fearless l'Cie", "Vanille, Cheerful l'Cie"];
    for (commander, colors) in pair.into_iter().zip([1, 2]) {
        for merges in [None, Some(true), Some(false)] {
            let mut t = main_phase();
            t.g.config.variant = Variant::Commander;
            let cards = pair.map(|c| t.exile(P0, c));
            for c in cards {
                t.g.obj_mut(c).is_commander = t.obj(c).chars.name == commander;
            }
            let [a, b] = cards;
            let back = card("Ragnarok, Divine Deliverance");
            let one = merge::meld(&mut t.g, a, b, back, P0).expect("meld");
            t.settle();
            if let Some(on_top) = merges {
                mutate_with(&mut t, P0, "Dreamtail Heron", one, on_top);
            }
            assert!(t.obj(one).is_commander);
            assert_eq!(war_room(&mut t), colors, "{commander}, {merges:?}");
        }
    }
}

// --- Subgames ----------------------------------------------------------------------------------

/// Plays a subgame of `t` with `play`, given the subgame and its cards outside it that are cards
/// of the main game (each with its main-game object), then goes on with `t`.
fn subgame_with(t: &mut TestGame, play: impl Fn(&mut TestGame, &[(ObjectId, ObjectId)])) {
    let Subgame { mut game, outside } = subgame::begin(&mut t.g);
    game.logging = true;
    game.start();
    let mut s = TestGame {
        g: game,
        script: t.script.clone(),
    };
    s.set_step(P0, Step::PrecombatMain);
    play(&mut s, &outside);
    let game = s.g.clone();
    subgame::finish(&mut t.g, Subgame { game, outside });
}

/// P0 casts Living Wish ("You may reveal a creature or land card you own from outside the game and
/// put it into your hand. Exile Living Wish.") in the subgame `s` for the card `name` of the main
/// game. Returns it in P0's hand.
fn wish(s: &mut TestGame, outside: &[(ObjectId, ObjectId)], name: &str) -> ObjectId {
    let named = |(o, _): &&(ObjectId, ObjectId)| s.g.obj(*o).chars.name == name;
    let card = outside.iter().find(named).expect("a card outside").0;
    let wish = s.hand(P0, "Living Wish");
    s.lands(P0, "Forest", 2);
    s.answer_choose(P0, &[obj(card)]);
    s.cast(P0, wish).go();
    s.resolve_all();
    let there = s.g.current(card);
    assert_eq!(s.zone(there), Zone::Hand(P0), "{}", s.dump_log());
    there
}

/// P0 has each of `names` once, all in their library.
fn once_each_in_the_library(t: &TestGame, names: &[&str], case: &str) {
    for name in names {
        let there = cards_named(&t.g, name);
        assert_eq!(there, [(P0, Zone::Library(P0), false)], "{name}: {case}");
    }
}

#[test]
fn a_card_brought_into_a_subgame_is_found_again_in_a_merged_permanent() {
    cr!("730.4a", "730.5", "713.8", "731.3");
    ruling!(
        "Shahrazad",
        "each player puts all cards they own that are in the subgame into their library in the main game"
    );
    // One of the two cards of a merged permanent is a card of the main game, brought into the
    // subgame from its graveyard; the other isn't. The permanent is still there as the subgame
    // ends, or has died.
    let cards = ["Grizzly Bears", "Gemrazer"];
    for brought in cards {
        for (on_top, died) in [(true, false), (false, false), (true, true), (false, true)] {
            let mut t = without_mulligans(Variant::Standard);
            t.graveyard(P0, brought);
            subgame_with(&mut t, |s, outside| {
                let it = wish(s, outside, brought);
                let bears = if brought == "Gemrazer" {
                    s.battlefield(P0, "Grizzly Bears")
                } else {
                    let cause = events::MoveCause::Effect;
                    s.g.move_object(it, Zone::Battlefield, cause, Some(P0));
                    s.settle();
                    s.g.current(it)
                };
                if brought == "Gemrazer" {
                    let on_top = Answer::Index(usize::from(!on_top));
                    s.g.players[0].mana_pool.add_type(ManaType::G, 3);
                    s.answer(P0, DecisionKind::Option, on_top);
                    let mutate = CastMethod::Keyword(KeywordKind::Mutate);
                    s.cast(P0, it).method(mutate).target(bears).go();
                    s.resolve_all();
                } else {
                    mutate_with(s, P0, "Gemrazer", bears, on_top);
                }
                assert_eq!(merge::physical_components(&s.g, bears).len(), 2);
                if died {
                    s.g.destroy(bears, None);
                    s.settle();
                    s.resolve_all();
                    assert!(cards.iter().all(|c| s.in_graveyard(P0, c)));
                }
            });
            let case = format!("{brought} brought in, Gemrazer on top: {on_top}, died: {died}");
            once_each_in_the_library(&t, &cards, &case);
        }
    }
    // The same of a card that melds with a card of the subgame.
    for brought in RATS {
        let mut t = without_mulligans(Variant::Standard);
        t.graveyard(P0, brought);
        subgame_with(&mut t, |s, outside| {
            let it = wish(s, outside, brought);
            let it = s.g.exile_object(it, None).expect("exiled");
            let other = s.exile(P0, RATS[usize::from(brought == RATS[0])]);
            let back = card("Chittering Host");
            merge::meld(&mut s.g, it, other, back, P0).expect("meld");
        });
        once_each_in_the_library(&t, &RATS, brought);
        assert!(cards_named(&t.g, "Chittering Host").is_empty());
    }
}

#[test]
fn a_card_brought_in_before_the_subgame_restarted_is_found_again_in_a_merged_permanent() {
    cr!("728.2", "728.6", "730.4a", "730.5", "731.3");
    let mut t = without_mulligans(Variant::Standard);
    t.graveyard(P0, "Grizzly Bears");
    subgame_with(&mut t, |s, outside| {
        let bears = wish(s, outside, "Grizzly Bears");
        let cause = events::MoveCause::Effect;
        s.g.move_object(bears, Zone::Battlefield, cause, Some(P0));
        s.settle();
        mutate_with(s, P0, "Gemrazer", s.g.current(bears), true);
        // The subgame restarts: both are cards of the new one, where they merge again.
        let karn = s.battlefield(P0, "Karn Liberated");
        restart(s, karn);
        for (name, zone) in [
            ("Gemrazer", Zone::Hand(P0)),
            ("Grizzly Bears", Zone::Battlefield),
        ] {
            let [(_, from, _)] = cards_named(&s.g, name)[..] else {
                panic!("one {name}: {}", s.dump_log())
            };
            let it = s.g.find_in_zone(from, name)[0];
            s.g.move_object(it, zone, cause, Some(P0));
        }
        s.settle();
        s.set_step(P0, Step::PrecombatMain);
        let bears = s.named_on_battlefield("Grizzly Bears")[0];
        let gemrazer = s.g.find_in_zone(Zone::Hand(P0), "Gemrazer")[0];
        s.g.players[0].mana_pool.add_type(ManaType::G, 3);
        s.answer(P0, DecisionKind::Option, Answer::Index(0));
        let mutate = CastMethod::Keyword(KeywordKind::Mutate);
        s.cast(P0, gemrazer).method(mutate).target(bears).go();
        s.resolve_all();
        assert_eq!(merge::physical_components(&s.g, bears).len(), 2);
    });
    once_each_in_the_library(&t, &["Grizzly Bears", "Gemrazer"], "restarted");
}

#[test]
fn each_card_of_a_permanent_of_the_main_game_is_outside_the_subgame() {
    cr!("730.4", "730.4a", "713.8", "731.3");
    // A card that represents a permanent of the main game with others can be brought into the
    // subgame: there is no card "Chittering Host". The permanent leaves the main game's battlefield.
    type Board = fn(&mut TestGame) -> ObjectId;
    let boards: [(&[&str], Board); 3] = [
        (&RATS, |t| melded(t, P0, RATS, "Chittering Host")),
        (&["Grizzly Bears", "Gemrazer"], |t| {
            merged(t, P0, "Grizzly Bears", true)
        }),
        (&["Grizzly Bears", "Gemrazer"], |t| {
            merged(t, P0, "Grizzly Bears", false)
        }),
    ];
    for (cards, board) in boards {
        for brought in cards {
            let mut t = without_mulligans(Variant::Standard);
            let one = board(&mut t);
            subgame_with(&mut t, |s, outside| {
                let names: Vec<_> = outside
                    .iter()
                    .map(|(o, _)| s.g.obj(*o).chars.name.to_string())
                    .collect();
                for c in cards {
                    assert_eq!(
                        names.iter().filter(|n| *n == c).count(),
                        1,
                        "{c}: {names:?}"
                    );
                }
                assert!(!names.iter().any(|n| n == "Chittering Host"));
                wish(s, outside, brought);
            });
            assert!(!t.g.is_live(one), "{brought}");
            once_each_in_the_library(&t, cards, brought);
        }
    }
}

#[test]
fn only_the_commander_of_a_merged_permanent_returns_from_a_subgame_as_one() {
    cr!("730.5", "903.3", "903.3c", "903.9");
    // P0's commander, on the battlefield of the subgame with a Gemrazer on top of it or under it as
    // the subgame ends. P0 is asked about that card alone, and puts it into the command zone or not.
    let name = "Isamaru, Hound of Konda";
    for (on_top, command) in [(true, true), (false, true), (true, false), (false, false)] {
        let mut t = without_mulligans(Variant::Commander);
        let isamaru = t.command(P0, name);
        t.g.obj_mut(isamaru).is_commander = true;
        t.g.players[0].commander_names.push(name.into());
        subgame_with(&mut t, |s, _| {
            let isamaru = s.g.find_in_zone(Zone::Command, name)[0];
            let cause = events::MoveCause::Effect;
            s.g.move_object(isamaru, Zone::Battlefield, cause, Some(P0));
            s.settle();
            mutate_with(s, P0, "Gemrazer", s.g.current(isamaru), on_top);
            assert!(s.obj(isamaru).is_commander);
            s.answer_yes(P0, command);
            // (Another answer, had P0 been asked about the Gemrazer as well.)
            s.answer_yes(P0, true);
        });
        let case = format!("Gemrazer on top: {on_top}, to the command zone: {command}");
        let zone = if command {
            Zone::Command
        } else {
            Zone::Library(P0)
        };
        assert_eq!(cards_named(&t.g, name), [(P0, zone, true)], "{case}");
        once_each_in_the_library(&t, &["Gemrazer"], &case);
    }
}

#[test]
fn no_token_of_a_subgame_is_a_card_of_the_main_game() {
    cr!("111.7", "730.5", "731.2d");
    // In the subgame P0 has a token that's a copy of their Grizzly Bears, by itself or merged with
    // a Gemrazer.
    for merged_with in [None, Some(true), Some(false)] {
        let mut t = without_mulligans(Variant::Standard);
        subgame_with(&mut t, |s, _| {
            let bears = s.battlefield(P0, "Grizzly Bears");
            cast_resolve(s, P0, "Cackling Counterpart", &[obj(bears)]);
            let token = *s.g.battlefield.last().expect("the token");
            assert!(s.obj(token).is_token());
            match merged_with {
                Some(on_top) => mutate_with(s, P0, "Gemrazer", token, on_top),
                None => {
                    s.battlefield(P0, "Gemrazer");
                }
            }
        });
        let cards = ["Grizzly Bears", "Gemrazer", "Cackling Counterpart"];
        once_each_in_the_library(&t, &cards, &format!("{merged_with:?}"));
    }
}

#[test]
fn two_cards_alike_brought_into_a_subgame_are_two_cards_of_a_merged_permanent() {
    cr!("728.2", "728.6", "730.4a", "730.5", "731.3");
    // P0 brings both of their Gemrazers into the subgame, and they mutate onto the same creature.
    // The subgame may restart after that.
    for restarted in [false, true] {
        let mut t = without_mulligans(Variant::Standard);
        t.graveyard(P0, "Gemrazer");
        t.graveyard(P0, "Gemrazer");
        subgame_with(&mut t, |s, outside| {
            let bears = s.battlefield(P0, "Grizzly Bears");
            let gemrazer = |(o, _): &&(ObjectId, ObjectId)| s.g.obj(*o).chars.name == "Gemrazer";
            let two: Vec<_> = outside.iter().filter(gemrazer).copied().collect();
            assert_eq!(two.len(), 2);
            for one in two {
                let it = wish(s, &[one], "Gemrazer");
                s.g.players[0].mana_pool.add_type(ManaType::G, 3);
                let mutate = CastMethod::Keyword(KeywordKind::Mutate);
                s.cast(P0, it).method(mutate).target(bears).go();
                s.resolve_all();
            }
            assert_eq!(merge::physical_components(&s.g, bears).len(), 3);
            if restarted {
                let karn = s.battlefield(P0, "Karn Liberated");
                restart(s, karn);
            }
        });
        let there = cards_named(&t.g, "Gemrazer");
        let one = (P0, Zone::Library(P0), false);
        assert_eq!(there, [one, one], "restarted: {restarted}");
        once_each_in_the_library(&t, &["Grizzly Bears"], "restarted: {restarted}");
    }
}
