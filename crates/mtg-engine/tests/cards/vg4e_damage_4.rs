//! Structure-coverage tests (item `verified-gap-4`): "Whenever this creature deals combat
//! damage to a player, you may ..." abilities. Each case checks what sets the ability off
//! (`plain_trigger`), accepts and declines the choice, and checks the result exactly, with
//! the cards or creatures that don't qualify beside those that do.

use super::vg4e_common::*;
use mtg_engine::*;

/// [`plain_trigger`] for an ability that targets a creature the damaged player controls.
fn targets_their_creature(n: &str) {
    only_combat_damage(PLAYER, &|| {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, n);
        t.battlefield(P1, "Ancient Brontodon");
        (t, c)
    });
}

/// Whose turn follows this one.
fn next_active(t: &mut TestGame) -> PlayerId {
    let now = t.g.turn.number;
    at(t, P0, Step::Upkeep);
    match t.g.turn.number - now {
        1 => P0,
        2 => P1,
        k => panic!("P0's next turn is {k} turns later"),
    }
}

/// Empties `p`'s hand (into exile).
fn empty_hand(t: &mut TestGame, p: PlayerId) {
    for x in hand_ids(t, p) {
        exile_it(t, x);
    }
}

/// `c` (P0's, unblocked) connects in P0's next turn and the "may" is declined; returns the
/// game's state as it was before the ability resolved and after: (hands, graveyards, lives).
fn declined(t: &mut TestGame, c: ObjectId) {
    let state = |t: &TestGame| {
        let z = |f: &dyn Fn(&mtg_engine::game::Player) -> usize| {
            t.g.players.iter().map(f).collect::<Vec<_>>()
        };
        let sizes = (z(&|p| p.hand.len()), z(&|p| p.graveyard.len()), lives(t));
        let mut perms: Vec<(String, PlayerId, bool, i32)> =
            t.g.battlefield
                .iter()
                .map(|x| {
                    let o = t.obj_now(*x);
                    let name = o.chars.name.to_string();
                    (name, o.controller, o.tapped, damage(t, *x))
                })
                .collect();
        perms.sort();
        (sizes, perms)
    };
    my_next_main(t);
    t.clear_answers();
    let asked = yes_asked(t, P0);
    assert_eq!(connect(t, &[c]), 1);
    let before = state(t);
    t.answer_yes(P0, false);
    t.resolve_all();
    t.clear_answers();
    assert_eq!(yes_asked(t, P0), asked + 1, "you may");
    assert_eq!(state(t), before, "declined");
}

#[test]
fn may_draw_or_discard() {
    cr!("510.2", "510.3a", "603.2", "603.5", "118.12", "121.1");
    cases(&[
        // "Intimidate. Whenever this creature deals combat damage to a player, you may discard
        // a card. If you do, draw a card."
        ("Academy Raider", |t, n| {
            cr!("701.9b");
            ruling!(
                "Academy Raider",
                "triggers just once each time Academy Raider deals combat damage to a player, regardless of how much damage it deals"
            );
            plain_trigger(n);
            let c = with_p1p1(t, P0, n, 2);
            let x = t.hand(P0, "Memnite");
            t.hand(P0, "Forest");
            t.hand(P1, "Forest");
            t.library_top(P0, "Island");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(x)]);
            swing(t, &[c]);
            assert_eq!(t.life(P1), 17);
            assert_eq!(
                offered_names(t, P0),
                ["Forest", "Memnite"],
                "before drawing"
            );
            assert_eq!(hand_names(t, P0), ["Forest", "Island"]);
            assert_eq!(t.zone(x), Zone::Graveyard(P0));
            only_you(t, 1);
            declined(t, c);
            // With no card to discard, no card is drawn.
            my_next_main(t);
            empty_hand(t, P0);
            t.answer_yes(P0, true);
            swing(t, &[c]);
            assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (0, 1));
        }),
        // "Trample. Whenever this creature deals combat damage to a player, you may discard all
        // the cards in your hand. If you do, draw that many cards."
        ("Book Devourer", |t, n| {
            cr!("701.9a");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            for x in ["Memnite", "Forest", "Sol Ring"] {
                t.hand(P0, x);
            }
            let theirs = t.hand(P1, "Forest");
            stack_library(t, P0, &["Island", "Swamp", "Plains", "Mountain"]);
            t.answer_yes(P0, true);
            swing(t, &[c]);
            only_you(t, 1);
            assert_eq!(t.zone(theirs), Zone::Hand(P1));
            assert_eq!(
                hand_names(t, P0),
                ["Island", "Plains", "Swamp"],
                "three, not 4"
            );
            assert_eq!(names_in(t, &gy(t, P0)), ["Forest", "Memnite", "Sol Ring"]);
            declined(t, c);
        }),
        // "Islandwalk. Whenever this creature deals combat damage to a player, you may draw
        // that many cards."
        ("Cold-Eyed Selkie", |t, n| {
            cr!("702.14c");
            plain_trigger(n);
            let c = with_p1p1(t, P0, n, 2);
            assert_eq!(connect(t, &[c]), 1);
            // The damage dealt, not its power now.
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.hand_size(P1), t.life(P1)), (3, 0, 17));
            declined(t, c);
            // Islandwalk.
            let w = t.battlefield(P1, "Wall of Stone");
            t.battlefield(P1, "Island");
            my_next_main(t);
            assert!(!blocks(t, c, w));
        }),
        // "Flying. Whenever Crosis deals combat damage to a player, you may pay {2}{B}. If you
        // do, choose a color, then that player reveals their hand and discards all cards of
        // that color."
        ("Crosis, the Purger", |t, n| {
            cr!("105.4", "701.20a", "701.9a", "608.2d");
            ruling!(
                "Crosis, the Purger",
                "You choose the color during resolution. This means your opponent does not get to react after knowing the color you chose."
            );
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            t.hand(P0, "Hill Giant");
            let h = [
                "Hill Giant",
                "Lightning Bolt",
                "Shivan Dragon",
                "Grizzly Bears",
                "Memnite",
                "Mountain",
            ]
            .map(|x| t.hand(P1, x));
            t.lands(P0, "Swamp", 3);
            assert_eq!(connect(t, &[c]), 1);
            assert!(!t
                .asked()
                .iter()
                .any(|(_, d)| matches!(d, Decision::ChooseOption { .. })));
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(3));
            t.resolve_all();
            assert_eq!(untapped(t, P0, "Swamp"), 0, "{{2}}{{B}} was paid");
            assert_eq!(last_options(t).len(), 5);
            assert!(h.iter().all(|x| was_revealed(t, *x)), "their whole hand");
            assert_eq!(hand_names(t, P1), ["Grizzly Bears", "Memnite", "Mountain"]);
            assert_eq!(
                names_in(t, &gy(t, P1)),
                ["Hill Giant", "Lightning Bolt", "Shivan Dragon"]
            );
            assert_eq!(t.hand_size(P0), 1, "that player's hand");
            declined(t, c);
            // {2}{B} can't be paid without black mana.
            my_next_main(t);
            for l in t.named_on_battlefield("Swamp") {
                exile_it(t, l);
            }
            t.lands(P0, "Forest", 3);
            t.answer_yes(P0, true);
            let asked = yes_asked(t, P0);
            swing(t, &[c]);
            assert_eq!((yes_asked(t, P0), untapped(t, P0, "Forest")), (asked, 3));
            assert_eq!(t.graveyard_size(P1), 3);
            let (mut t, c) = two_opponents(n);
            t.lands(P0, "Swamp", 3);
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(4));
            only_p2(&mut t, c);
            assert_eq!(revealed_by(&t), [P2]);
        }),
        // "Whenever this creature deals combat damage to a player, you may sacrifice it. If you
        // do, that player discards three cards. Morph {1}{B}."
        ("Haunted Cadaver", |t, n| {
            cr!("701.21a", "701.9b", "702.37e");
            plain_trigger(n);
            let c = face_down_then_up(t, n, K::Morph, &["Swamp", "Swamp"]);
            t.g.objects[c.0 as usize].summoning_sick = false;
            for x in ["Memnite", "Forest", "Sol Ring", "Island"] {
                t.hand(P1, x);
            }
            let keep = t.hand(P1, "Swamp");
            let lose = hand_ids(t, P1);
            let lose: Vec<Entity> = lose[..3].iter().map(|x| obj(*x)).collect();
            declined_now(t, c);
            my_next_main(t);
            let h = t.hand_size(P1);
            t.answer_yes(P0, true);
            t.answer_choose(P1, &lose);
            swing(t, &[c]);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert_eq!(entity_choices(t, P1).pop().unwrap().len(), h, "they choose");
            assert_eq!((t.hand_size(P1), t.graveyard_size(P1)), (h - 3, 3));
            assert_eq!(t.zone(keep), Zone::Hand(P1));
            // It's gone as the ability resolves: it can't be sacrificed.
            let c = t.battlefield(P0, n);
            my_next_main(t);
            let h = t.hand_size(P1);
            assert_eq!(connect(t, &[c]), 1);
            bounce(t, c);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(t.hand_size(P1), h);
            let (mut t, c) = two_opponents(n);
            t.answer_yes(P0, true);
            only_p2(&mut t, c);
        }),
    ]);
}

/// Like [`declined`] in the current turn.
fn declined_now(t: &mut TestGame, c: ObjectId) {
    let asked = yes_asked(t, P0);
    let (h, g) = (t.hand_size(P1), t.graveyard_size(P1));
    t.answer_yes(P0, false);
    swing(t, &[c]);
    assert_eq!(yes_asked(t, P0), asked + 1);
    assert!(t.on_battlefield(c));
    assert_eq!((t.hand_size(P1), t.graveyard_size(P1)), (h, g), "declined");
}

fn names_in(t: &TestGame, ids: &[ObjectId]) -> Vec<String> {
    let v: Vec<Entity> = ids.iter().map(|x| obj(*x)).collect();
    names(t, &v)
}

#[test]
fn may_deal_damage_gain_life_or_untap() {
    cr!("510.2", "510.3a", "603.2", "603.5", "120.3");
    cases(&[
        // "Flying. {1}{R}: +1/+0 until end of turn. Whenever this creature deals combat damage
        // to a player, you may have it deal that much damage to target creature that player
        // controls."
        ("Mordant Dragon", |t, n| {
            cr!("115.1", "608.2h");
            targets_their_creature(n);
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let p2s = t.battlefield(P2, "Ancient Brontodon");
            t.lands(P0, "Mountain", 4);
            act(t, P0, c, "+1/+0", &[]).expect("{1}{R}");
            t.resolve_all();
            t.answer_targets(P0, &[obj(b.theirs)]);
            assert_eq!(connect(t, &[c]), 1);
            offers(
                t,
                &[obj(b.theirs)],
                &[obj(b.mine), obj(c), obj(p2s), obj(b.walker), pl(P1)],
            );
            // Pumped again: "that much" is the damage it dealt.
            act(t, P0, c, "+1/+0", &[]).expect("{1}{R}");
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(t.pt(c), (7, 5));
            assert_eq!(lives(t), [20, 14, 20]);
            assert_eq!(damage(t, b.theirs), 6);
            assert_eq!(noncombat_by(t, c, obj(b.theirs)), 6, "dealt by the Dragon");
            declined(t, c);
            let (mut t, c) = two_opponents(n);
            t.answer_yes(P0, true);
            only_p2(&mut t, c);
        }),
        // "Flying. Whenever Darigaaz deals combat damage to a player, you may pay {2}{R}. If you
        // do, choose a color, then that player reveals their hand and Darigaaz deals damage to
        // the player equal to the number of cards of that color revealed this way."
        ("Darigaaz, the Igniter", |t, n| {
            cr!("105.4", "701.20a", "608.2d");
            ruling!(
                "Darigaaz, the Igniter",
                "You choose the color during resolution. This means your opponent does not get to react after knowing the color you chose."
            );
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            t.hand(P0, "Grizzly Bears");
            let h = [
                "Hill Giant",
                "Llanowar Elves",
                "Savannah Lions",
                "Titanic Growth",
                "Memnite",
                "Forest",
            ]
            .map(|x| t.hand(P1, x));
            t.lands(P0, "Mountain", 3);
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(4));
            swing(t, &[c]);
            assert_eq!(untapped(t, P0, "Mountain"), 0, "{{2}}{{R}} was paid");
            assert!(h.iter().all(|x| was_revealed(t, *x)));
            assert_eq!(t.life(P1), 20 - 6 - 2, "two green cards");
            assert_eq!(noncombat_by(t, c, pl(P1)), 2);
            assert_eq!(
                (t.life(P0), t.hand_size(P1)),
                (20, 6),
                "nothing is discarded"
            );
            declined(t, c);
            let (mut t, c) = two_opponents(n);
            t.lands(P0, "Mountain", 3);
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(4));
            combat(&mut t, &[(c, pl(P2))], &[]);
            assert_eq!(lives(&t), [20, 20, 20 - 6 - 1], "that player");
            assert_eq!(revealed_by(&t), [P2]);
        }),
        // "Flying. Whenever Treva deals combat damage to a player, you may pay {2}{W}. If you
        // do, choose a color, then you gain 1 life for each permanent of that color."
        ("Treva, the Renewer", |t, n| {
            cr!("105.4", "119.3", "608.2d");
            ruling!(
                "Treva, the Renewer",
                "You choose the color during resolution. This means your opponent does not get to react after knowing the color you chose."
            );
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Llanowar Elves");
            t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Forest");
            t.battlefield(P0, "Memnite");
            t.graveyard(P0, "Grizzly Bears");
            t.lands(P0, "Plains", 3);
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(4));
            swing(t, &[c]);
            assert_eq!(untapped(t, P0, "Plains"), 0, "{{2}}{{W}} was paid");
            assert_eq!(lives(t), [23, 14], "Treva, Bears and Elves are green");
            declined(t, c);
            // Another color.
            my_next_main(t);
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(3));
            swing(t, &[c]);
            assert_eq!(lives(t), [24, 2], "one red permanent");
        }),
        // "Flying. Whenever Oros deals combat damage to a player, you may pay {2}{W}. If you do,
        // Oros deals 3 damage to each nonwhite creature."
        ("Oros, the Avenger", |t, n| {
            cr!("105.2");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let colorless = t.battlefield(P1, "Phyrexian Walker");
            let white = t.battlefield(P1, "Serra Angel");
            let my_white = t.battlefield(P0, "Serra Angel");
            let pw = t.battlefield(P1, "Sarkhan Vol");
            t.lands(P0, "Plains", 3);
            t.answer_yes(P0, true);
            swing(t, &[c]);
            assert_eq!(untapped(t, P0, "Plains"), 0, "{{2}}{{W}} was paid");
            assert!(!t.on_battlefield(colorless), "colorless is nonwhite");
            let all = [b.mine, b.theirs, white, my_white, c].map(|x| damage(t, x));
            assert_eq!(all, [3, 3, 0, 0, 0], "Oros is white too");
            assert_eq!(noncombat_by(t, c, obj(b.theirs)), 3);
            assert_eq!(lives(t), [20, 14]);
            assert_eq!(t.counters(pw, "loyalty"), 4, "not a planeswalker");
            declined(t, c);
        }),
        // "Flying. Whenever this creature deals combat damage to a player, you may untap target
        // creature. {W}: +0/+1 until end of turn."
        ("Beacon Hawk", |t, n| {
            cr!("115.1", "701.26b");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            let b = board(t);
            for x in [b.theirs, b.mine, b.ring] {
                t.g.tap(x);
            }
            t.answer_targets(P0, &[obj(b.theirs)]);
            assert_eq!(connect(t, &[c]), 1);
            offers(
                t,
                &[obj(b.theirs), obj(b.mine), obj(c)],
                &[obj(b.ring), obj(b.walker), pl(P1)],
            );
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(
                [b.theirs, b.mine, b.ring].map(|x| tapped(t, x)),
                [false, true, true]
            );
            my_next_main(t);
            t.g.tap(b.theirs);
            t.answer_targets(P0, &[obj(b.theirs)]);
            t.answer_yes(P0, false);
            swing(t, &[c]);
            assert_eq!(yes_asked(t, P0), 2);
            assert!(tapped(t, b.theirs), "declined");
        }),
    ]);
}

#[test]
fn may_take_cards_permanents_or_a_turn() {
    cr!("510.2", "510.3a", "603.2", "603.5", "118.12");
    cases(&[
        // "Deathtouch, lifelink. Barrowgoyf's power is equal to the number of card types among
        // cards in all graveyards and its toughness is equal to that number plus 1. Whenever
        // this creature deals combat damage to a player, you may mill that many cards. If you
        // do, you may put a creature card from among them into your hand."
        ("Barrowgoyf", |t, n| {
            cr!("701.17a", "604.3", "702.15b");
            ruling!(
                "Barrowgoyf",
                "If the only card in all graveyards is a single artifact creature card, Barrowgoyf will be a 2/3."
            );
            // It deals damage only with cards in graveyards.
            only_combat_damage(PLAYER, &|| {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                t.graveyard(P1, "Memnite");
                (t, c)
            });
            let c = t.battlefield(P0, n);
            t.graveyard(P1, "Memnite");
            t.g.recompute();
            assert_eq!(t.pt(c), (2, 3));
            t.graveyard(P0, "Forest");
            let old = t.graveyard(P0, "Craw Wurm");
            t.g.recompute();
            assert_eq!(t.pt(c), (3, 4));
            let l = stack_library(
                t,
                P0,
                &[
                    "Hill Giant",
                    "Lightning Bolt",
                    "Grizzly Bears",
                    "Air Elemental",
                ],
            );
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            t.answer_choose_moved(P0, &[obj(l[2])]);
            swing(t, &[c]);
            t.clear_answers();
            assert_eq!(lives(t), [23, 17]);
            assert_eq!(offered_names(t, P0), ["Grizzly Bears", "Hill Giant"]);
            assert_eq!(hand_names(t, P0), ["Grizzly Bears"]);
            assert_eq!(t.zone(l[0]), Zone::Graveyard(P0));
            assert_eq!(t.zone(l[1]), Zone::Graveyard(P0));
            assert_eq!(t.zone(l[3]), Zone::Library(P0), "three cards, the damage");
            assert_eq!(t.zone(old), Zone::Graveyard(P0));
            assert_eq!(t.graveyard_size(P1), 1, "you mill");
            declined(t, c);
            // Milled, but no card taken.
            my_next_main(t);
            let (h, g) = (t.hand_size(P0), t.graveyard_size(P0));
            let k = t.pt(c).0 as usize;
            t.library_top(P0, "Hill Giant");
            t.answer_yes(P0, true);
            t.answer_yes(P0, false);
            t.answer_choose(P0, &[]);
            swing(t, &[c]);
            assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (h, g + k));
        }),
        // "Ninjutsu {1}{U}. Whenever this creature deals combat damage to a player, you may put
        // an artifact card with mana value less than or equal to that damage from your hand
        // onto the battlefield."
        ("Covert Technician", |t, n| {
            cr!("202.3", "110.2a");
            plain_trigger(n);
            let c = with_p1p1(t, P0, n, 1);
            let ingot = t.hand(P0, "Darksteel Ingot");
            for x in ["Memnite", "Icy Manipulator", "Grizzly Bears", "Forest"] {
                t.hand(P0, x);
            }
            t.graveyard(P0, "Sol Ring");
            t.hand(P1, "Sol Ring");
            t.answer_yes(P0, true);
            t.answer_choose_moved(P0, &[obj(ingot)]);
            swing(t, &[c]);
            t.clear_answers();
            assert_eq!(t.life(P1), 17);
            assert_eq!(
                offered_names(t, P0),
                ["Darksteel Ingot", "Memnite"],
                "3 or less"
            );
            assert!(t.on_battlefield(ingot) && !tapped(t, ingot));
            assert_eq!(t.obj_now(ingot).controller, P0);
            assert_eq!(
                hand_names(t, P0),
                ["Forest", "Grizzly Bears", "Icy Manipulator", "Memnite"]
            );
            my_next_main(t);
            let h = t.hand_size(P0);
            t.answer_yes(P0, false);
            t.answer_choose(P0, &[]);
            swing(t, &[c]);
            assert_eq!(t.hand_size(P0), h, "declined");
        }),
        // "Flying. This creature gets +X/+0, where X is the greatest mana value among artifacts
        // you control. Whenever this creature deals combat damage to a player, you may reveal
        // that many cards from the top of your library. Put an artifact card revealed this way
        // into your hand and the rest into your graveyard."
        ("Glint Raker", |t, n| {
            cr!("701.20a", "202.3", "604.3a");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P0, "Darksteel Ingot");
            t.battlefield(P1, "Myr Enforcer");
            t.g.recompute();
            assert_eq!(t.pt(c), (4, 3), "the greatest, yours: 3");
            let l = stack_library(
                t,
                P0,
                &[
                    "Forest",
                    "Memnite",
                    "Grizzly Bears",
                    "Icy Manipulator",
                    "Sol Ring",
                ],
            );
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(l[3])]);
            swing(t, &[c]);
            assert!(l[..4].iter().all(|x| was_revealed(t, *x)) && !was_revealed(t, l[4]));
            assert_eq!(offered_names(t, P0), ["Icy Manipulator", "Memnite"]);
            assert_eq!(hand_names(t, P0), ["Icy Manipulator"], "one artifact card");
            assert_eq!(
                names_in(t, &gy(t, P0)),
                ["Forest", "Grizzly Bears", "Memnite"]
            );
            assert_eq!(t.zone(l[4]), Zone::Library(P0));
            declined(t, c);
            // No artifact card among them: all go to the graveyard.
            my_next_main(t);
            let (h, g) = (t.hand_size(P0), t.graveyard_size(P0));
            stack_library(t, P0, &["Forest", "Island", "Swamp", "Plains"]);
            t.answer_yes(P0, true);
            swing(t, &[c]);
            assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (h, g + 4));
        }),
        // "Champion a Merfolk. Whenever this creature deals combat damage to a player, you may
        // sacrifice a Merfolk. If you do, take an extra turn after this one."
        ("Wanderwine Prophets", |t, n| {
            cr!("500.7", "701.21a");
            plain_trigger(n);
            let c = t.battlefield(P0, n);
            let m = t.battlefield(P0, "Coral Merfolk");
            t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Coral Merfolk");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(m)]);
            swing(t, &[c]);
            assert!(t.on_battlefield(theirs), "you sacrifice one");
            assert_eq!(
                offered_names(t, P0),
                ["Coral Merfolk", "Wanderwine Prophets"]
            );
            assert_eq!(t.zone(m), Zone::Graveyard(P0));
            assert!(t.on_battlefield(c));
            assert_eq!(next_active(t), P0, "an extra turn");
            // Declined: no turn after that one.
            t.answer_yes(P0, false);
            t.advance_to(P0, Step::PrecombatMain);
            swing(t, &[c]);
            assert_eq!(yes_asked(t, P0), 2);
            assert!(t.on_battlefield(c));
            assert_eq!(next_active(t), P1);
            // The only Merfolk is the Prophets themselves.
            t.advance_to(P0, Step::PrecombatMain);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(c)]);
            swing(t, &[c]);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert_eq!(next_active(t), P0);
        }),
        // "Whenever this creature deals combat damage to a player, you may sacrifice it. If you
        // do, gain control of target creature that player controls. Morph {U}{U}."
        ("Riptide Entrancer", |t, n| {
            cr!("115.1", "611.2a", "701.21a");
            targets_their_creature(n);
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = board(t);
            let p2s = t.battlefield(P2, "Hill Giant");
            t.answer_targets(P0, &[obj(b.theirs)]);
            assert_eq!(connect(t, &[c]), 1);
            offers(
                t,
                &[obj(b.theirs)],
                &[obj(b.mine), obj(c), obj(p2s), obj(b.walker), pl(P1)],
            );
            t.answer_yes(P0, false);
            t.resolve_all();
            assert!(t.on_battlefield(c));
            assert_eq!(t.obj_now(b.theirs).controller, P1, "declined");
            my_next_main(t);
            t.answer_targets(P0, &[obj(b.theirs)]);
            t.answer_yes(P0, true);
            swing(t, &[c]);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert_eq!(t.obj_now(b.theirs).controller, P0);
            my_next_main(t);
            assert_eq!(t.obj_now(b.theirs).controller, P0, "indefinitely");
            // It's gone as the ability resolves: it can't be sacrificed.
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(g)]);
            assert_eq!(connect(t, &[c]), 1);
            bounce(t, c);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(t.obj_now(g).controller, P1);
            let (mut t, c) = two_opponents(n);
            t.answer_yes(P0, true);
            only_p2(&mut t, c);
        }),
        // "Trample, haste. Whenever Eivor deals combat damage to a player, you mill that many
        // cards. You may put a Saga card and/or a land card from among them onto the
        // battlefield."
        ("Eivor, Wolf-Kissed", |_, n| {
            cr!("701.17a", "110.2a");
            plain_trigger(n);
            const LIB: [&str; 8] = [
                "History of Benalia",
                "Forest",
                "Island",
                "Grizzly Bears",
                "Glorious Anthem",
                "The Eldest Reborn",
                "Sol Ring",
                "Swamp",
            ];
            // Which of the cards 0-6 to put onto the battlefield.
            for pick in [vec![0, 2], vec![0], vec![2], vec![]] {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                let old = t.graveyard(P0, "Forest");
                let l = stack_library(&mut t, P0, &LIB);
                assert_eq!(connect(&mut t, &[c]), 1);
                assert_eq!(t.life(P1), 13);
                eivor_picks(&mut t, &l, &pick);
                t.resolve();
                t.clear_answers();
                for (i, x) in l.iter().enumerate() {
                    let on = t.on_battlefield(*x);
                    assert_eq!(on, pick.contains(&i), "{pick:?}: {}", LIB[i]);
                    let z = if i == 7 {
                        Zone::Library(P0)
                    } else {
                        Zone::Graveyard(P0)
                    };
                    assert!(on || t.zone(*x) == z, "{pick:?}: {}", LIB[i]);
                    let o = t.obj_now(*x);
                    assert!(!on || o.controller == P0 && !o.tapped);
                }
                only_you(&t, 0);
                assert_eq!(t.zone(old), Zone::Graveyard(P0));
                let offered: std::collections::BTreeSet<String> = entity_choices(&t, P0)
                    .iter()
                    .flat_map(|c| names(&t, c))
                    .collect();
                let want = [
                    "Forest",
                    "History of Benalia",
                    "Island",
                    "The Eldest Reborn",
                ];
                assert!(
                    offered.iter().all(|x| want.contains(&x.as_str())),
                    "{offered:?}"
                );
                if pick.len() == 2 {
                    assert_eq!(offered.len(), 4, "{offered:?}");
                }
            }
        }),
    ]);
}

/// Answers Eivor's choices: a Saga card and/or a land card among `l`.
fn eivor_picks(t: &mut TestGame, l: &[ObjectId], pick: &[usize]) {
    t.answer_yes(P0, !pick.is_empty());
    let v: Vec<Entity> = pick.iter().map(|i| obj(l[*i])).collect();
    t.answer_choose_moved(P0, &v);
}
