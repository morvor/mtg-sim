//! Structure-coverage tests (item `verified-gap-4`): abilities about damage that trigger
//! when a permanent enters, leaves the battlefield, dies, becomes monstrous or is unlocked,
//! and when a card is cycled; each alone keeping a round-trip card from being verified. Each
//! case checks the exact damage and every rider, what could be targeted (with a decoy for
//! each restriction), and the end of every duration.

use super::vg4d_common::*;

/// Whether `id` has an activated ability with `text`.
fn has_act(t: &TestGame, id: ObjectId, text: &str) -> bool {
    t.obj_now(id).chars.abilities.iter().any(|a| {
        matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_))
            && a.text.to_lowercase().contains(text)
    })
}

#[test]
fn damage_when_you_cycle_this_card() {
    cr!("702.29a", "702.29c", "120.3a", "603.3");
    cases(&[
        // "Cycling {5}{B}{R}{G}"
        // "When you cycle this card, it deals 6 damage to any target."
        ("Resounding Thunder", |t, n| {
            cr!("115.4", "608.2b");
            ruling!("Resounding Thunder", "The triggered ability will resolve before you draw a card from the cycling ability.");
            ruling!(
                "Resounding Thunder",
                "the cycling ability will still resolve, and you'll draw a card"
            );
            const COST: [&str; 8] = [
                "Wastes", "Wastes", "Wastes", "Wastes", "Wastes", "Swamp", "Mountain", "Forest",
            ];
            let w = t.battlefield(P1, "Ancient Brontodon");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(w)]);
            cycle(t, n, &COST);
            offers(t, &[obj(w), obj(b), pl(P0), pl(P1)], &[obj(r)]);
            assert_eq!(t.stack_len(), 2);
            t.resolve();
            assert_eq!((damage(t, w), t.hand_size(P0)), (6, 0), "damage first");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "then draw");
            // Its target is gone: the cycling ability still draws.
            t.answer_targets(P0, &[obj(b)]);
            cycle(t, n, &COST);
            t.g.move_object(b, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!((t.hand_size(P0), lives(t)), (2, vec![20, 20]));
            discards_plainly(t, n);
            // Another card is cycled.
            cycle(t, "Barren Moor", &["Swamp"]);
            assert_eq!(t.stack_len(), 1, "only the cycling ability");
        }),
        // "Cycling {2}{R}"
        // "When you cycle this card, you may have it deal 1 damage to each creature."
        ("Slice and Dice", |t, n| {
            cr!("603.5", "120.3e");
            ruling!("Slice and Dice", "The triggered ability will resolve before you draw a card from the cycling ability.");
            const COST: [&str; 3] = ["Wastes", "Wastes", "Mountain"];
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            t.answer_yes(P0, true);
            cycle(t, n, &COST);
            t.resolve();
            assert_eq!((damage(t, g), damage(t, b)), (1, 1));
            assert_eq!((t.counters(pw, "loyalty"), lives(t)), (4, vec![20, 20]));
            assert_eq!(t.hand_size(P0), 0);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            t.answer_yes(P0, false);
            cycle(t, n, &COST);
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 2);
            assert_eq!((damage(t, g), damage(t, b)), (1, 1), "declined");
            assert_eq!(t.hand_size(P0), 2);
            discards_plainly(t, n);
        }),
        // "Cycling {3}{R}"
        // "When you cycle this card, you may have it deal 2 damage to target creature."
        ("Deem Worthy", |t, n| {
            cr!("603.5", "115.1", "608.2b");
            ruling!(
                "Deem Worthy",
                "the cycling ability will still resolve, and you'll draw a card"
            );
            const COST: [&str; 4] = ["Wastes", "Wastes", "Wastes", "Mountain"];
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            t.answer_targets(P0, &[obj(g)]);
            t.answer_yes(P0, true);
            cycle(t, n, &COST);
            offers(t, &[obj(g), obj(mine)], &[obj(pw), pl(P1)]);
            t.resolve();
            assert_eq!((damage(t, g), damage(t, mine)), (2, 0));
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            t.answer_targets(P0, &[obj(mine)]);
            t.answer_yes(P0, false);
            cycle(t, n, &COST);
            t.resolve_all();
            assert_eq!((asked_yes(t, P0), damage(t, mine)), (2, 0), "declined");
            // Its target is gone.
            t.answer_targets(P0, &[obj(mine)]);
            cycle(t, n, &COST);
            t.g.move_object(mine, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 2, "it didn't resolve");
            assert_eq!(t.hand_size(P0), 3);
            discards_plainly(t, n);
        }),
        // "Cycling {1}{W}"
        // "When you cycle this card, you may prevent the next 1 damage that would be dealt to
        // any target this turn."
        ("Sunfire Balm", |t, n| {
            cr!("603.5", "615.7", "115.4");
            ruling!("Sunfire Balm", "The triggered ability will resolve before you draw a card from the cycling ability.");
            const COST: [&str; 2] = ["Wastes", "Plains"];
            let w = t.battlefield(P1, "Ancient Brontodon");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(w)]);
            t.answer_yes(P0, true);
            cycle(t, n, &COST);
            offers(t, &[obj(w), obj(b), pl(P0), pl(P1)], &[obj(r)]);
            t.resolve();
            assert_eq!(t.hand_size(P0), 0, "not yet drawn");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            bolt(t, P0, pl(P1));
            assert_eq!(t.life(P1), 17, "another recipient");
            bolt(t, P0, obj(w));
            assert_eq!(damage(t, w), 2, "1 prevented");
            bolt(t, P0, obj(w));
            assert_eq!(damage(t, w), 5, "used up");
            // Declined.
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, false);
            cycle(t, n, &COST);
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 2);
            bolt(t, P0, pl(P1));
            assert_eq!(t.life(P1), 14, "declined");
            // Only this turn.
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            cycle(t, n, &COST);
            t.resolve_all();
            next_turn(t);
            bolt(t, P0, pl(P1));
            assert_eq!(t.life(P1), 11);
            discards_plainly(t, n);
        }),
    ]);
}

#[test]
fn damage_when_it_enters_to_targets() {
    cr!("603.6a", "115.1", "603.3d", "120.3e", "608.2h");
    cases(&[
        // "When this creature enters, it deals X damage to target creature or planeswalker an
        // opponent controls, where X is the number of creature cards in your graveyard."
        ("Ossuary Rats", |t, n| {
            *t = TestGame::new(3);
            for c in ["Grizzly Bears", "Memnite", "Craw Wurm", "Lightning Bolt"] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P2, "Ajani Goldmane");
            let mine = t.battlefield(P0, "Craw Wurm");
            let my_pw = t.battlefield(P0, "Ugin, the Spirit Dragon");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, n);
            offers(
                t,
                &[obj(w), obj(pw)],
                &[obj(mine), obj(my_pw), obj(r), pl(P1)],
            );
            assert_eq!(damage(t, w), 3, "three creature cards in your graveyard");
            t.answer_targets(P0, &[obj(pw)]);
            etb(t, P0, n);
            assert_eq!(t.counters(pw, "loyalty"), 1);
            another_enters(t);
        }),
        // "When this Vehicle enters, it deals X damage to up to one target creature, where X
        // is twice the number of Vehicles you control."
        ("Sky Cycle", |t, n| {
            t.battlefield(P0, "Smuggler's Copter");
            t.battlefield(P0, "Mobile Garrison");
            let r = t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Smuggler's Copter");
            let w = t.battlefield(P1, "Ancient Brontodon");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, n);
            offers_n(t, (0, 1), &[obj(w), obj(b)], &[obj(r), pl(P1)]);
            assert_eq!(damage(t, w), 6, "twice three Vehicles");
            t.answer_targets(P0, &[]);
            etb(t, P0, n);
            assert_eq!((damage(t, w), damage(t, b)), (6, 0), "no target");
            another_enters(t);
        }),
        // "Lifelink"
        // "When this creature enters, it deals damage equal to the number of Swamps you control
        // to any target."
        ("Cat-Gator", |t, n| {
            cr!("115.4", "702.15b");
            for l in ["Swamp", "Swamp", "Bayou", "Forest"] {
                t.battlefield(P0, l);
            }
            t.battlefield(P1, "Swamp");
            let w = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(w)]);
            let c = etb(t, P0, n);
            offers(t, &[obj(w), obj(c), obj(pw), pl(P0), pl(P1)], &[obj(r)]);
            assert_eq!(damage(t, w), 3, "three Swamps you control");
            assert_eq!(lives(t), [23, 20], "lifelink");
            another_enters(t);
        }),
        // "When this Spacecraft enters, it deals damage equal to the number of artifacts you
        // control to target creature an opponent controls."
        ("Warmaker Gunship", |t, n| {
            *t = TestGame::new(3);
            t.battlefield(P0, "Sol Ring");
            let m = t.battlefield(P0, "Memnite");
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Sol Ring");
            let w = t.battlefield(P1, "Craw Wurm");
            let p2s = t.battlefield(P2, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, n);
            offers(t, &[obj(w), obj(p2s)], &[obj(m), obj(pw), pl(P1)]);
            assert_eq!(damage(t, w), 3, "it's an artifact too");
            another_enters(t);
        }),
        // "When this Vehicle enters, it deals damage equal to twice the number of Vehicles you
        // control to target creature or planeswalker an opponent controls."
        ("Surgehacker Mech", |t, n| {
            *t = TestGame::new(3);
            t.battlefield(P0, "Smuggler's Copter");
            t.battlefield(P0, "Memnite");
            t.battlefield(P1, "Smuggler's Copter");
            let u = t.battlefield(P2, "Ugin, the Spirit Dragon");
            let w = t.battlefield(P1, "Ancient Brontodon");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(u)]);
            etb(t, P0, n);
            offers(t, &[obj(u), obj(w)], &[obj(mine), obj(r), pl(P1)]);
            assert_eq!(t.counters(u, "loyalty"), 3, "twice two Vehicles");
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, n);
            assert_eq!(damage(t, w), 6);
            another_enters(t);
        }),
        // "Vibro-Shock Gauntlets — When Shocker enters, he deals 2 damage to target creature
        // and 2 damage to that creature's controller."
        ("Shocker, Unshakable", |t, n| {
            cr!("608.2b", "120.3a");
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(g)]);
            let s = etb(t, P0, n);
            offers(t, &[obj(g), obj(mine), obj(s)], &[obj(r), pl(P1), pl(P0)]);
            assert_eq!((damage(t, g), lives(t)), (2, vec![20, 18]));
            moves(t, s, Zone::Hand(P0));
            t.answer_targets(P0, &[obj(mine)]);
            let s = etb(t, P0, n);
            assert_eq!((damage(t, mine), lives(t)), (2, vec![18, 18]));
            // The target is gone: no damage to its controller either.
            moves(t, s, Zone::Hand(P0));
            t.answer_targets(P0, &[obj(g)]);
            t.enter(P0, n);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            moves(t, g, Zone::Hand(P1));
            assert_eq!(lives(t), [18, 18]);
            another_enters(t);
        }),
        // "Kicker {1}{R}"
        // "When this creature enters, if it was kicked, it deals 2 damage to target creature."
        ("Torch Slinger", |t, n| {
            cr!("603.4", "702.33d");
            ruling!("Torch Slinger", "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it.");
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            etb(t, P0, n);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Wastes");
            t.battlefield(P0, "Mountain");
            t.cast(P0, c).kicked(false).go();
            t.resolve_all();
            assert_eq!(count_named(t, P0, n), 2);
            assert_eq!(aimed(t), 0, "not cast; cast and not kicked");
            let c = t.hand(P0, n);
            t.lands(P0, "Wastes", 2);
            t.battlefield(P0, "Mountain");
            t.answer_targets(P0, &[obj(g)]);
            t.cast(P0, c).kicked(true).go();
            t.resolve_all();
            offers(t, &[obj(g), obj(mine)], &[obj(r), pl(P1)]);
            assert_eq!((damage(t, g), damage(t, mine)), (2, 0));
            another_enters(t);
        }),
        // "Multikicker {R}"
        // "When this creature enters, it deals damage to target player or planeswalker equal to
        // twice the number of times it was kicked."
        ("Deathforge Shaman", |t, n| {
            cr!("702.33c", "702.33d", "120.3c", "120.8");
            let u = t.battlefield(P1, "Ugin, the Spirit Dragon");
            let b = t.battlefield(P1, "Grizzly Bears");
            let cast = |t: &mut TestGame, times: i64, to: Entity| {
                let c = pay(t, P0, n);
                t.lands(P0, "Mountain", 3);
                t.answer(P0, DecisionKind::OptionalCost, Answer::Number(times));
                t.answer_targets(P0, &[to]);
                t.cast(P0, c).go();
                t.resolve_all();
                assert_eq!(
                    untapped(t, P0, "Mountain"),
                    3 - times as usize,
                    "kicked {times} times"
                );
                for m in t.named_on_battlefield("Mountain") {
                    moves(t, m, Zone::Exile);
                }
            };
            cast(t, 2, obj(u));
            offers(t, &[obj(u), pl(P0), pl(P1)], &[obj(b)]);
            assert_eq!(t.counters(u, "loyalty"), 3, "4 damage");
            cast(t, 3, pl(P1));
            assert_eq!(lives(t), [20, 14]);
            cast(t, 0, pl(P1));
            assert_eq!(lives(t), [20, 14], "not kicked: 0 damage");
        }),
        // "When this creature enters, it deals damage to target player equal to the number of
        // nonbasic lands that player controls."
        ("Anathemancer", |t, n| {
            cr!("205.4c", "120.3a");
            for l in ["Tropical Island", "Desert", "Forest", "Snow-Covered Forest"] {
                t.battlefield(P1, l);
            }
            t.battlefield(P0, "Mutavault");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, n);
            offers(t, &[pl(P0), pl(P1)], &[obj(pw), obj(b)]);
            assert_eq!(lives(t), [20, 18], "the target's two nonbasic lands");
            t.answer_targets(P0, &[pl(P0)]);
            etb(t, P0, n);
            assert_eq!(lives(t), [19, 18], "your one");
        }),
        // "When Tri-Sentinel enters, for each opponent, Tri-Sentinel deals 3 damage to up to
        // one target creature that player controls."
        ("Tri-Sentinel, Act of Vengeance", |t, n| {
            cr!("115.6");
            *t = TestGame::new(3);
            let w1 = t.battlefield(P1, "Craw Wurm");
            let x1 = t.battlefield(P1, "Craw Wurm");
            let w2 = t.battlefield(P2, "Craw Wurm");
            let mine = t.battlefield(P0, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(w1)]);
            t.answer_targets(P0, &[obj(w2)]);
            let c = etb(t, P0, n);
            let tc = target_choices(t, P0);
            assert_eq!(tc.len(), 2, "one choice for each opponent");
            among(
                t,
                &tc[0],
                &[obj(w1), obj(x1)],
                &[obj(w2), obj(mine), obj(c), obj(r)],
            );
            among(
                t,
                &tc[1],
                &[obj(w2)],
                &[obj(w1), obj(x1), obj(mine), obj(c)],
            );
            assert_eq!(bounds(t), [(0, 1), (0, 1)], "up to one for each");
            let d = |t: &TestGame| [w1, x1, w2, mine].map(|c| damage(t, c));
            assert_eq!(d(t), [3, 0, 3, 0]);
            // No target for one of them.
            next_main(t, P0);
            moves(t, c, Zone::Hand(P0));
            t.answer_targets(P0, &[]);
            t.answer_targets(P0, &[obj(w2)]);
            etb(t, P0, n);
            assert_eq!(d(t), [0, 0, 3, 0]);
            another_enters(t);
        }),
        // "When this Siege enters, it deals 3 damage to any other target and you gain 3
        // life."
        ("Invasion of Ulgrotha // Grandmother Ravi Sengir", |t, n| {
            cr!("115.4", "120.3h", "608.2b", "119.3");
            ruling!(
                "Invasion of Ulgrotha // Grandmother Ravi Sengir",
                "Damage dealt to a battle causes that many defense counters to be removed from it."
            );
            let w = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let tarkir = t.battlefield(P0, "Invasion of Tarkir");
            t.answer_targets(P0, &[obj(tarkir)]);
            let s = etb(t, P0, n);
            offers(
                t,
                &[obj(w), obj(b), obj(pw), obj(tarkir), pl(P0), pl(P1)],
                &[obj(s), obj(r)],
            );
            assert_eq!(t.counters(tarkir, "defense"), 2, "5 less 3");
            assert_eq!(t.counters(s, "defense"), 5);
            assert_eq!(lives(t), [23, 20]);
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, n);
            assert_eq!((damage(t, w), lives(t)), (3, vec![26, 20]));
            // The target is gone: no life either.
            t.answer_targets(P0, &[obj(b)]);
            t.enter(P0, n);
            t.settle();
            moves(t, b, Zone::Hand(P0));
            assert_eq!(lives(t), [26, 20]);
        }),
        // "When The Rollercrusher Ride enters, it deals X damage to each of up to X target
        // creatures." (its delirium ability doubles noncombat damage from your sources)
        ("The Rollercrusher Ride", |t, n| {
            cr!("107.3m", "115.6");
            let w: Vec<_> = (0..2)
                .map(|_| t.battlefield(P1, "Ancient Brontodon"))
                .collect();
            let mine = t.battlefield(P0, "Ancient Brontodon");
            let ring = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(w[0]), obj(mine)]);
            let r = cast_x(t, n, 2);
            offers_n(
                t,
                (0, 2),
                &[obj(w[0]), obj(w[1]), obj(mine)],
                &[obj(ring), pl(P1)],
            );
            let d = |t: &TestGame| [w[0], w[1], mine].map(|c| damage(t, c));
            assert_eq!(d(t), [2, 0, 2], "X to each");
            // Fewer than X.
            moves(t, r, Zone::Exile);
            t.answer_targets(P0, &[obj(w[1])]);
            let r = cast_x(t, n, 3);
            assert_eq!((bounds(t)[1], d(t)), ((0, 3), [2, 3, 2]));
            // Four card types: doubled.
            moves(t, r, Zone::Exile);
            for c in ["Lightning Bolt", "Forest", "Memnite"] {
                t.graveyard(P0, c);
            }
            t.answer_targets(P0, &[obj(w[0])]);
            let r = cast_x(t, n, 1);
            assert_eq!(d(t), [4, 3, 2], "1, doubled");
            // Not cast: X is 0.
            moves(t, r, Zone::Exile);
            etb(t, P0, n);
            assert_eq!(d(t), [4, 3, 2]);
            another_enters(t);
        }),
    ]);
}

#[test]
fn damage_when_it_enters_to_everything() {
    cr!("603.6a", "120.3a", "608.2h");
    cases(&[
        // "Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1
        // counters on it.)"
        // "When this creature enters, if tribute wasn't paid, this creature deals 5 damage to
        // each opponent."
        ("Pharagax Giant", |t, n| {
            cr!("702.104a", "702.104b", "603.4");
            ruling!("Pharagax Giant", "the creature will enter the battlefield with the specified number of +1/+1 counters on it");
            ruling!("Pharagax Giant", "The triggered ability will resolve even if the creature with tribute isn’t on the battlefield at that time.");
            *t = TestGame::new(3);
            t.answer_choose(P0, &[pl(P2)]);
            t.answer_yes(P2, true);
            let g = etb(t, P0, n);
            assert_eq!((asked_yes(t, P1), asked_yes(t, P2)), (0, 1));
            assert_eq!(t.pt(g), (5, 5), "P2 paid tribute");
            assert_eq!(lives(t), [20, 20, 20]);
            t.answer_choose(P0, &[pl(P1)]);
            t.answer_yes(P1, false);
            let g = t.enter(P0, n);
            t.settle();
            assert_eq!((t.pt(g), t.stack_len()), ((3, 3), 1));
            moves(t, g, Zone::Hand(P0));
            assert_eq!(
                lives(t),
                [20, 15, 15],
                "not only the opponent who was asked"
            );
            t.answer_choose(P0, &[pl(P1)]);
            t.answer_yes(P1, false);
            etb(t, P0, n);
            assert_eq!(lives(t), [20, 10, 10]);
            another_enters(t);
        }),
        // "Flash / Reach"
        // "When this creature enters, it deals 2 damage to each creature with flying and each
        // player."
        // "Evoke {2}{G}{G}"
        ("Cloudthresher", |t, n| {
            cr!("120.3e", "702.74a");
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Air Elemental");
            let mine = t.battlefield(P0, "Air Elemental");
            let g = t.battlefield(P1, "Hill Giant");
            let c = etb(t, P0, n);
            assert_eq!(lives(t), [18, 18, 18]);
            assert_eq!((damage(t, a), damage(t, mine)), (2, 2));
            assert_eq!((damage(t, g), damage(t, c)), (0, 0), "no flying");
            another_enters(t);
            // Evoked: it's sacrificed, and it still deals the damage.
            moves(t, c, Zone::Exile);
            next_main(t, P0);
            t.lands(P0, "Forest", 2);
            t.lands(P0, "Wastes", 2);
            let c = t.hand(P0, n);
            t.cast(P0, c).method(CastMethod::Keyword(K::Evoke)).go();
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Graveyard(P0), "sacrificed");
            assert_eq!(lives(t), [16, 16, 16]);
            assert_eq!((damage(t, a), damage(t, g)), (2, 0));
        }),
        // "When this enchantment enters, it deals 3 damage to each creature and each
        // planeswalker."
        // "Landfall — Whenever a land you control enters, create a 4/4 red Dragon creature
        // token with flying."
        ("Dragonback Assault", |t, n| {
            cr!("120.3c", "120.3e");
            ruling!("Dragonback Assault", "It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control.");
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let u = t.battlefield(P0, "Ugin, the Spirit Dragon");
            let siege = t.battlefield(P0, "Invasion of Tarkir");
            etb(t, P0, n);
            assert_eq!((damage(t, w), damage(t, mine)), (3, 3));
            assert_eq!(t.counters(siege, "defense"), 5, "not a battle");
            assert_eq!(
                (t.counters(pw, "loyalty"), t.counters(u, "loyalty")),
                (1, 4)
            );
            assert_eq!(lives(t), [20, 20]);
            etb(t, P1, "Forest");
            let l = t.hand(P0, "Forest");
            t.play_land(P0, l).expect("a land");
            t.resolve_all();
            let d = assert_tokens(
                t,
                P0,
                1,
                "Dragon",
                Some((4, 4)),
                &[Color::Red],
                CardType::Creature,
            );
            assert!(kw(t, d[0], K::Flying));
            etb(t, P0, "Forest");
            assert_eq!(all_tokens(t, P0).len(), 2, "put onto the battlefield");
        }),
        // "Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw
        // a card when it enters.)"
        // "Bio-plasmic Barrage — When this creature enters, it deals X damage to each player and
        // each other creature."
        ("Exocrine", |t, n| {
            cr!("107.3m", "702.156a", "120.3e");
            ruling!("Exocrine", "This is also true for any other ability that it has which refers to X and triggers when it enters the battlefield.");
            *t = TestGame::new(3);
            let w = t.battlefield(P1, "Ancient Brontodon");
            let mine = t.battlefield(P0, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let c = cast_x(t, n, 3);
            assert_eq!((t.pt(c), damage(t, c)), ((5, 5), 0), "each other creature");
            assert_eq!(lives(t), [17, 17, 17]);
            assert_eq!((damage(t, w), damage(t, mine)), (3, 3));
            assert_eq!(t.counters(pw, "loyalty"), 4, "not a planeswalker");
            assert_eq!(t.hand_size(P0), 0, "X is less than 5");
            // An effect that adds a counter changes its counters, not X.
            t.battlefield(P0, "Hardened Scales");
            let c = cast_x(t, n, 5);
            assert_eq!(t.pt(c), (8, 8), "five counters and one more");
            assert_eq!(lives(t), [12, 12, 12], "X is 5");
            assert_eq!(damage(t, w), 8);
            assert_eq!(t.hand_size(P0), 1);
            another_enters(t);
        }),
        // "Domain — When this creature enters, it deals damage to each opponent equal to the
        // number of basic land types among lands you control."
        ("Meria's Outrider", |t, n| {
            cr!("305.6");
            ruling!(
                "Meria's Outrider",
                "not how many lands you control or how many of any type"
            );
            ruling!("Meria's Outrider", "Land types other than basic land types (such as Desert) don’t contribute to domain abilities.");
            *t = TestGame::new(3);
            for l in ["Island", "Tropical Island", "Desert", "Bayou"] {
                t.battlefield(P0, l);
            }
            t.battlefield(P1, "Plains");
            etb(t, P0, n);
            assert_eq!(lives(t), [20, 17, 17], "Island, Forest and Swamp");
            another_enters(t);
        }),
        // "When this creature enters, it deals damage to each opponent equal to your devotion to
        // red."
        ("Fanatic of Mogis", |t, n| {
            cr!("700.5", "107.4e", "107.4f");
            ruling!(
                "Fanatic of Mogis",
                "Phyrexian mana symbols do count toward your devotion to their color(s)."
            );
            ruling!("Fanatic of Mogis", "The permanent with that ability will be counted if it's still on the battlefield at that time.");
            ruling!("Fanatic of Mogis", "Mana symbols in the text boxes of permanents you control don't count toward your devotion to any color.");
            *t = TestGame::new(3);
            t.battlefield(P0, "Shivan Dragon"); // {4}{R}{R}, "{R}: ..."
            t.battlefield(P0, "Boros Reckoner"); // three {R/W}
            t.battlefield(P0, "Moltensteel Dragon"); // {4}{R/P}{R/P}
            t.battlefield(P0, "Reaper King"); // {2/W}{2/U}{2/B}{2/R}{2/G}
            t.battlefield(P0, "Air Elemental");
            t.battlefield(P1, "Shivan Dragon");
            etb(t, P0, n);
            assert_eq!(lives(t), [20, 11, 11], "2 + 3 + 2 + 1, and its own 1");
            another_enters(t);
            moves(t, t.named_on_battlefield(n)[0], Zone::Exile);
            // It's gone as the ability resolves.
            let f = t.enter(P0, n);
            t.settle();
            moves(t, f, Zone::Exile);
            assert_eq!(lives(t), [20, 3, 3], "2 + 3 + 2 + 1");
        }),
        // "Players can't gain life." / "Damage can't be prevented."
        // "When this creature enters, it deals damage to each player equal to the number of
        // nonbasic lands that player controls."
        ("Sunspine Lynx", |t, n| {
            cr!("205.4c", "615.12");
            *t = TestGame::new(4);
            t.battlefield(P0, "Mutavault");
            for l in ["Tropical Island", "Desert", "Forest", "Snow-Covered Forest"] {
                t.battlefield(P1, l);
            }
            t.lands(P2, "Forest", 3);
            t.lands(P3, "Desert", 3);
            cast_resolve(t, P1, "Bandage", &[pl(P1)]);
            etb(t, P0, n);
            assert_eq!(lives(t), [19, 18, 20, 17], "P1's isn't prevented");
            another_enters(t);
        }),
    ]);
}

#[test]
fn until_end_of_turn_when_it_enters() {
    cr!("603.6a", "514.2");
    cases(&[
        // "When this creature enters, other creatures you control gain "{T}: This creature
        // deals 2 damage to any target" until end of turn."
        // "Persist"
        ("Furystoke Giant", |t, n| {
            cr!("611.2c", "702.15b", "120.2b", "702.79a", "115.4");
            const TEXT: &str = "deals 2 damage to any target";
            let nh = t.battlefield(P0, "Vampire Nighthawk");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            let art = t.battlefield(P0, "Bonesplitter");
            let g = etb(t, P0, n);
            let later = t.battlefield(P0, "Hill Giant");
            assert!(!has_act(t, art, TEXT), "creatures");
            assert!(has_act(t, nh, TEXT) && has_act(t, b, TEXT));
            assert!(!has_act(t, g, TEXT), "other creatures");
            assert!(!has_act(t, theirs, TEXT), "you control");
            assert!(!has_act(t, later, TEXT), "it wasn't there");
            act(t, P0, nh, TEXT, &[pl(P1)]).expect("the Nighthawk's ability");
            t.resolve_all();
            offers(t, &[pl(P0), pl(P1), obj(theirs), obj(b)], &[obj(ring)]);
            assert_eq!(lives(t), [22, 18], "it deals the damage: lifelink");
            assert!(tapped(t, nh));
            act(t, P0, b, TEXT, &[obj(theirs)]).expect("the Bears' ability");
            t.resolve_all();
            assert_eq!(damage(t, theirs), 2);
            assert!(tapped(t, b));
            another_enters(t);
            next_turn(t);
            assert!(
                !has_act(t, nh, TEXT) && !has_act(t, b, TEXT),
                "until end of turn"
            );
            // It persists: it enters again.
            kill(t, g);
            assert_eq!(t.pt(g), (2, 2));
            assert!(has_act(t, later, TEXT) && has_act(t, b, TEXT));
        }),
        // "When this creature enters, other creatures you control get +2/+2 and gain vigilance
        // and menace until end of turn. Damage can't be prevented this turn."
        ("Pyrewood Gearhulk", |t, n| {
            cr!("611.2c", "615.12", "615.7");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P1, "Bandage", &[pl(P1)]);
            let c = etb(t, P0, n);
            let later = t.battlefield(P0, "Hill Giant");
            another_enters(t);
            assert_eq!((t.pt(b), t.pt(c)), ((4, 4), (7, 7)), "other creatures");
            assert!(kw(t, b, K::Vigilance) && kw(t, b, K::Menace));
            for x in [theirs, later, art] {
                assert!(!kw(t, x, K::Vigilance) && !kw(t, x, K::Menace));
            }
            assert_eq!((t.pt(theirs), t.pt(later)), ((2, 2), (3, 3)));
            bolt(t, P0, pl(P1));
            assert_eq!(t.life(P1), 17, "not prevented");
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2));
            assert!(!kw(t, b, K::Vigilance) && !kw(t, b, K::Menace));
            cast_resolve(t, P1, "Bandage", &[pl(P1)]);
            bolt(t, P0, pl(P1));
            assert_eq!(t.life(P1), 15, "1 prevented in the next turn");
        }),
        // "Flash"
        // "When this creature enters, prevent the next 3 damage that would be dealt to any target
        // this turn."
        // "Evoke {W}"
        ("Dawnfluke", |t, n| {
            cr!("615.7", "115.4", "702.74a");
            let w = t.battlefield(P0, "Ancient Brontodon");
            let e = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(w)]);
            let c = etb(t, P0, n);
            offers(t, &[obj(w), obj(e), obj(c), pl(P0), pl(P1)], &[obj(r)]);
            another_enters(t);
            let s = t.battlefield(P1, "Prodigal Pyromancer");
            hits(t, s, pl(P0), 2);
            assert_eq!(t.life(P0), 18, "another recipient");
            hits(t, s, obj(w), 2);
            assert_eq!(damage(t, w), 0);
            hits(t, s, obj(w), 4);
            assert_eq!(damage(t, w), 3, "1 more prevented: 3 in all");
            // Evoked, for a player; the shield is gone in the next turn.
            t.battlefield(P0, "Plains");
            let c = t.hand(P0, n);
            t.answer_targets(P0, &[pl(P0)]);
            t.cast(P0, c).method(CastMethod::Keyword(K::Evoke)).go();
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Graveyard(P0), "sacrificed");
            hits(t, s, pl(P0), 1);
            assert_eq!(t.life(P0), 18, "prevented");
            next_turn(t);
            hits(t, s, pl(P0), 1);
            assert_eq!(t.life(P0), 17, "this turn only");
        }),
        // "When this creature enters, target creature gains flying and "Whenever this creature
        // deals combat damage to a player, draw that many cards" until end of turn."
        ("Subterfuge", |t, n| {
            cr!("115.1", "510.3a", "121.1");
            let g = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P0, "Ajani Goldmane");
            t.answer_targets(P0, &[obj(g)]);
            let s = etb(t, P0, n);
            offers(t, &[obj(g), obj(theirs), obj(s)], &[obj(pw), pl(P0)]);
            assert!(kw(t, g, K::Flying) && !kw(t, s, K::Flying));
            hits(t, g, pl(P1), 1);
            assert_eq!(t.hand_size(P0), 0, "not combat damage");
            combat_hits_you(t, g, 2);
            assert_eq!(t.hand_size(P0), 2, "you're a player too");
            swing(t, P1, &[g, other]);
            assert_eq!(
                (t.life(P1), t.hand_size(P0)),
                (14, 5),
                "the Giant's 3 damage"
            );
            next_main(t, P0);
            assert!(!kw(t, g, K::Flying), "until end of turn");
            let h = t.hand_size(P0);
            swing(t, P1, &[g]);
            assert_eq!((t.life(P1), t.hand_size(P0)), (11, h));
            // Combat damage to a creature.
            next_main(t, P0);
            let angel = t.battlefield(P1, "Serra Angel");
            t.answer_targets(P0, &[obj(g)]);
            etb(t, P0, n);
            let h = t.hand_size(P0);
            combat(t, &[(g, pl(P1))], &[(angel, g)]);
            assert!(t.in_graveyard(P0, "Hill Giant"), "it fought the Angel");
            assert_eq!((t.life(P1), t.hand_size(P0)), (11, h));
            // An opponent's creature: its controller draws.
            next_main(t, P1);
            t.answer_targets(P0, &[obj(theirs)]);
            etb(t, P0, n);
            let (h, h1) = (t.hand_size(P0), t.hand_size(P1));
            swing(t, P0, &[theirs]);
            assert_eq!(t.life(P0), 12);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (h, h1 + 6));
            another_enters(t);
        }),
        // "Defender, haste"
        // "When this creature enters, until end of turn, whenever another creature dies, this
        // creature deals 1 damage to each non-Wall creature."
        ("Electric Seaweed", |t, n| {
            cr!("603.7a", "603.7b", "120.3e", "608.2h");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Llanowar Elves");
            let w = t.battlefield(P1, "Ancient Brontodon");
            let mine = t.battlefield(P0, "Ancient Brontodon");
            let wall = t.battlefield(P1, "Wall of Stone");
            let x = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let ring = t.battlefield(P0, "Sol Ring");
            let s = etb(t, P0, n);
            another_enters(t);
            // The Bears die; the 1 damage kills the Elves, which triggers it again.
            kill(t, b);
            assert_eq!(count_named(t, P1, "Llanowar Elves"), 0);
            let d = |t: &TestGame| [w, mine, wall, s].map(|c| damage(t, c));
            assert_eq!(d(t), [2, 2, 0, 0], "each non-Wall creature, twice");
            assert_eq!(t.counters(pw, "loyalty"), 4, "not a planeswalker");
            kill(t, ring);
            assert_eq!(d(t), [2, 2, 0, 0], "an artifact isn't a creature dying");
            // Its own death doesn't trigger it, and the ability outlasts it.
            kill(t, s);
            assert_eq!(damage(t, w), 2, "another creature");
            let c = t.battlefield(P1, "Memnite");
            kill(t, c);
            assert_eq!((damage(t, w), damage(t, x)), (3, 3));
            next_turn(t);
            kill(t, x);
            assert_eq!(damage(t, w), 0, "until end of turn");
        }),
        // "When Éomer enters, target player becomes the monarch. Éomer deals damage equal to its
        // power to any target."
        // "Éomer enters with a +1/+1 counter on it for each other Human you control."
        ("Éomer, King of Rohan", |t, n| {
            cr!("115.4", "726.1", "726.2", "120.3e");
            ruling!("Éomer, King of Rohan", "The game starts with no monarch.");
            ruling!(
                "Éomer, King of Rohan",
                "At the beginning of the monarch's end step, that player draws a card"
            );
            t.battlefield(P0, "Glory Seeker");
            t.battlefield(P0, "Glory Seeker");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Glory Seeker");
            let w = t.battlefield(P1, "Ancient Brontodon");
            let r = t.battlefield(P1, "Sol Ring");
            assert_eq!(t.g.monarch, None);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[obj(w)]);
            let e = etb(t, P0, n);
            assert_eq!(t.pt(e), (4, 4), "two other Humans you control");
            let tc = target_choices(t, P0);
            assert_eq!(tc.len(), 2);
            assert_eq!(bounds(t), [(1, 1), (1, 1)]);
            among(t, &tc[0], &[pl(P0), pl(P1)], &[obj(w), obj(e)]);
            among(t, &tc[1], &[pl(P0), pl(P1), obj(w), obj(e)], &[obj(r)]);
            assert_eq!(t.g.monarch, Some(P1));
            assert_eq!((damage(t, w), lives(t)), (4, vec![20, 20]));
            another_enters(t);
            at(t, P0, Step::End);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0));
            t.advance_to(P1, Step::End);
            let h = t.hand_size(P1);
            t.resolve_all();
            assert_eq!(t.hand_size(P1), h + 1, "the monarch draws");
        }),
        // "When this creature enters, you may discard a card. When you do, this creature deals 2
        // damage to any target."
        ("Tether Technician", |t, n| {
            cr!("603.12", "603.5", "115.4");
            let w = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let r = t.battlefield(P1, "Sol Ring");
            etb(t, P0, n);
            assert_eq!(aimed(t), 0, "no card to discard");
            let a = t.hand(P0, "Forest");
            let b = t.hand(P0, "Island");
            t.answer_yes(P0, false);
            etb(t, P0, n);
            assert_eq!((aimed(t), t.hand_size(P0)), (0, 2), "declined");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(a)]);
            t.answer_targets(P0, &[obj(w)]);
            let c = t.enter(P0, n);
            t.settle();
            assert_eq!((aimed(t), t.stack_len()), (0, 1), "not targeted yet");
            t.resolve();
            assert_eq!((aimed(t), t.stack_len()), (1, 1), "when you do");
            t.resolve_all();
            offers(t, &[obj(w), obj(pw), obj(c), pl(P0), pl(P1)], &[obj(r)]);
            assert_eq!(t.zone(a), Zone::Graveyard(P0));
            assert_eq!(t.zone(b), Zone::Hand(P0));
            assert_eq!(damage(t, w), 2);
        }),
    ]);
}

#[test]
fn damage_when_it_leaves_or_dies() {
    cr!("603.6c", "603.10a", "120.3e");
    cases(&[
        // "When this creature enters or leaves the battlefield, it deals 1 damage to each
        // creature without flying."
        ("Subterranean Shambler", |t, n| {
            cr!("603.6a");
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Craw Wurm");
            let a = t.battlefield(P1, "Air Elemental");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let s = etb(t, P0, n);
            let d = |t: &TestGame| [w, mine, a].map(|c| damage(t, c));
            assert_eq!(d(t), [1, 1, 0]);
            assert_eq!(damage(t, s), 1, "itself too");
            assert_eq!(t.counters(pw, "loyalty"), 4, "not a planeswalker");
            another_enters(t);
            another_dies(t);
            moves(t, s, Zone::Hand(P0));
            assert_eq!(d(t), [2, 2, 0], "it left");
            let s = t.battlefield(P0, n);
            kill(t, s);
            assert_eq!(d(t), [3, 3, 0], "it died");
            assert_eq!(lives(t), [20, 20]);
        }),
        // "As long as enchanted land is a basic Mountain, Goblin creatures get +1/+0."
        // "When this Aura leaves the battlefield, it deals 1 damage to each Goblin creature."
        ("Goblin Shrine", |t, n| {
            ruling!(
                "Goblin Shrine",
                "Works even if placed on one of your opponent's Mountains."
            );
            let m = t.battlefield(P1, "Mountain");
            let g = t.battlefield(P0, "Swab Goblin");
            let theirs = t.battlefield(P1, "Swab Goblin");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(m)]);
            let s = t.named_on_battlefield(n)[0];
            assert_eq!((t.pt(g), t.pt(theirs), t.pt(b)), ((3, 2), (3, 2), (2, 2)));
            let d = |t: &TestGame| [g, theirs, b].map(|c| damage(t, c));
            assert_eq!(d(t), [0, 0, 0]);
            moves(t, s, Zone::Hand(P0));
            assert_eq!(d(t), [1, 1, 0], "each Goblin, whoever controls it");
            assert_eq!(t.pt(g), (2, 2));
            // The land leaves: the Aura is put into the graveyard.
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            cast_resolve(t, P0, n, &[obj(m)]);
            moves(t, m, Zone::Exile);
            assert!(t.in_graveyard(P0, n));
            assert_eq!(d(t), [1, 1, 0]);
        }),
        // "When this creature leaves the battlefield, sacrifice a land and this creature deals 1
        // damage to you."
        ("Phyrexian War Beast", |t, n| {
            cr!("701.21a", "120.3a");
            let f = t.battlefield(P0, "Forest");
            let i = t.battlefield(P0, "Island");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Forest");
            let c = t.battlefield(P0, n);
            t.answer_choose(P0, &[obj(i)]);
            moves(t, c, Zone::Hand(P0));
            among(
                t,
                &last_offered(t),
                &[obj(f), obj(i)],
                &[obj(b), obj(theirs)],
            );
            assert_eq!(t.zone(i), Zone::Graveyard(P0));
            assert!(t.on_battlefield(f));
            assert_eq!(lives(t), [19, 20]);
            let c = t.battlefield(P0, n);
            another_dies(t);
            kill(t, c);
            assert_eq!(t.zone(f), Zone::Graveyard(P0));
            assert_eq!(lives(t), [18, 20]);
            // No land to sacrifice: the damage is still dealt.
            let c = t.battlefield(P0, n);
            kill(t, c);
            assert_eq!(lives(t), [17, 20]);
            assert!(t.on_battlefield(theirs) && t.on_battlefield(b));
        }),
        // "When this creature dies, you may have it deal damage to any target equal to the number
        // of land cards in your graveyard."
        ("Ruination Rioter", |t, n| {
            cr!("700.4", "603.5", "115.4", "608.2h");
            for c in ["Forest", "Desert", "Dryad Arbor", "Grizzly Bears"] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Forest");
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(w)]);
            t.answer_yes(P0, true);
            dies(t, n);
            offers(t, &[obj(w), obj(mine), obj(pw), pl(P0), pl(P1)], &[obj(r)]);
            assert_eq!(damage(t, w), 3, "three land cards");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, false);
            dies(t, n);
            assert_eq!((asked_yes(t, P0), t.life(P1)), (2, 20), "declined");
            let c = t.battlefield(P0, n);
            another_dies(t);
            moves(t, c, Zone::Exile);
            assert_eq!(aimed(t), 2, "exiled: it didn't die");
        }),
        // "When a creature dealt damage by this creature this turn dies, flip this creature."
        // Kenzo the Hardhearted: 3/4, "Double strike; bushido 2"
        ("Bushi Tenderfoot // Kenzo the Hardhearted", |t, n| {
            cr!("710.2", "710.4", "702.45a");
            let c = t.battlefield(P0, n);
            let name = |t: &TestGame| t.obj_now(c).chars.name.to_string();
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            kill(t, b);
            assert_eq!(
                name(t),
                "Bushi Tenderfoot",
                "it dealt no damage to the Bears"
            );
            hits(t, c, obj(g), 1);
            next_turn(t);
            kill(t, g);
            assert_eq!(name(t), "Bushi Tenderfoot", "damage from an earlier turn");
            // Damaged this turn, but it leaves without dying.
            let x = t.battlefield(P1, "Hill Giant");
            hits(t, c, obj(x), 1);
            moves(t, x, Zone::Exile);
            assert_eq!(name(t), "Bushi Tenderfoot", "exiled");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            hits(t, c, obj(pw), 4);
            assert!(t.in_graveyard(P1, "Ajani Goldmane"));
            assert_eq!(name(t), "Bushi Tenderfoot", "a planeswalker");
            // Damaged by the Tenderfoot, then killed by something else the same turn.
            let g = t.battlefield(P1, "Hill Giant");
            hits(t, c, obj(g), 1);
            assert_eq!(name(t), "Bushi Tenderfoot");
            bolt(t, P0, obj(g));
            assert!(!t.on_battlefield(g));
            assert_eq!(name(t), "Kenzo the Hardhearted");
            assert_eq!(t.pt(c), (3, 4));
            let o = t.obj_now(c);
            assert!(o.chars.is_legendary() && o.chars.has_subtype("Samurai"));
            // Double strike, and bushido 2 as it becomes blocked.
            next_main(t, P0);
            let w = t.battlefield(P1, "Ancient Brontodon");
            t.g.add_counters(obj(c), "+1/+1", 5, None);
            combat(t, &[(c, pl(P1))], &[(w, c)]);
            assert!(!t.on_battlefield(w), "10 first-strike damage");
            assert_eq!((t.pt(c), damage(t, c)), ((10, 11), 0));
        }),
    ]);
}

#[test]
fn damage_when_a_permanent_changes() {
    cr!("603.2", "603.2e", "120.3e");
    cases(&[
        // "When you unlock this door, this Room deals damage equal to the number of cards in your
        // hand to target creature an opponent controls."
        ("Roaring Furnace // Steaming Sauna", |t, n| {
            cr!("709.5d", "709.5e", "709.5h", "608.2h");
            ruling!("Roaring Furnace // Steaming Sauna", "This can happen one of two ways: (1) the door becomes unlocked on the battlefield or (2) the door becomes unlocked as the Room enters the battlefield because you cast the corresponding half.");
            ruling!("Roaring Furnace // Steaming Sauna", "effects that cause abilities that trigger when a permanent enters to trigger an additional time (such as that of Panharmonicon) won't apply");
            *t = TestGame::new(3);
            t.battlefield(P0, "Panharmonicon");
            let w = t.battlefield(P1, "Ancient Brontodon");
            let p2s = t.battlefield(P2, "Craw Wurm");
            let mine = t.battlefield(P0, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            t.battlefield(P0, "Mountain");
            t.battlefield(P0, "Wastes");
            for _ in 0..3 {
                t.hand(P0, "Forest");
                t.hand(P1, "Forest");
            }
            t.hand(P1, "Forest");
            let c = t.hand(P0, n);
            t.answer_targets(P0, &[obj(w)]);
            t.cast(P0, c).method(CastMethod::Half(0)).go();
            t.resolve();
            assert_eq!(t.stack_len(), 1, "it triggers once");
            t.resolve_all();
            offers(t, &[obj(w), obj(p2s)], &[obj(mine), obj(pw), pl(P1)]);
            assert_eq!(damage(t, w), 3, "three cards in your hand");
            // Cast as Steaming Sauna, that door is unlocked and this one isn't; unlocking it
            // later triggers it.
            t.lands(P0, "Island", 2);
            t.lands(P0, "Wastes", 3);
            let c = t.hand(P0, n);
            t.cast(P0, c).method(CastMethod::Half(1)).go();
            t.resolve_all();
            assert_eq!(aimed(t), 1, "the other door");
            t.battlefield(P0, "Mountain");
            t.battlefield(P0, "Wastes");
            t.hand(P0, "Forest");
            t.answer_targets(P0, &[obj(w)]);
            t.g.turn.priority = Some(P0);
            let room = t.g.current(c);
            let unlock = mtg_engine::rooms::unlock_actions(&t.g, P0)
                .into_iter()
                .find(|a| matches!(a, Action::Special(s) if s.object() == Some(room)))
                .expect("its left door can be unlocked");
            t.g.perform_action(P0, unlock).expect("unlocking");
            t.resolve_all();
            assert_eq!(aimed(t), 2);
            assert_eq!(damage(t, w), 7, "3, then four cards in your hand");
        }),
        // "{5}{R}{R}: Monstrosity 1."
        // "When this creature becomes monstrous, it deals 2 damage to each opponent and each
        // creature they control."
        ("Wildfire Cerberus", |t, n| {
            cr!("701.37a", "701.37b", "120.3a");
            ruling!("Wildfire Cerberus", "won't trigger if that creature isn't on the battlefield when its monstrosity ability resolves");
            ruling!("Wildfire Cerberus", "If the creature is already monstrous when the monstrosity ability resolves, nothing happens.");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let g1 = t.battlefield(P1, "Hill Giant");
            let g2 = t.battlefield(P2, "Hill Giant");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let monstrosity = |t: &mut TestGame, c: ObjectId| {
                t.lands(P0, "Mountain", 7);
                act(t, P0, c, "monstrosity", &[]).expect("monstrosity");
            };
            monstrosity(t, c);
            t.resolve_all();
            assert_eq!(t.pt(c), (5, 4));
            assert_eq!(lives(t), [20, 18, 18]);
            let d = |t: &TestGame| [g1, g2, mine, c].map(|c| damage(t, c));
            assert_eq!(d(t), [2, 2, 0, 0]);
            assert_eq!(t.counters(pw, "loyalty"), 4);
            monstrosity(t, c);
            t.resolve_all();
            assert_eq!((t.pt(c), lives(t)), ((5, 4), vec![20, 18, 18]), "already");
            // Another creature becomes monstrous: only that one's ability triggers.
            let c3 = t.battlefield(P0, n);
            monstrosity(t, c3);
            t.resolve();
            assert_eq!((t.pt(c3), t.stack_len()), ((5, 4), 1));
            t.g.counter(t.g.stack[0], None);
            // Another one leaves with its ability on the stack.
            let c2 = t.battlefield(P0, n);
            monstrosity(t, c2);
            moves(t, c2, Zone::Hand(P0));
            assert_eq!(lives(t), [20, 18, 18]);
        }),
        // "When this creature enters and whenever one or more creature tokens you control deal
        // combat damage to a player, this creature becomes prepared. (While it's prepared, you may
        // cast a copy of its spell. Doing so unprepares it.)"
        // Maestro's Gift {3}{U}{R}: "Create a token that's a copy of target creature you control.
        // That token gains haste until end of turn."
        ("Inspired Skypainter // Maestro's Gift", |t, n| {
            cr!("603.6a", "510.3a", "603.2c", "723.3a", "723.3c");
            ruling!(
                "Inspired Skypainter // Maestro's Gift",
                "As they cast it, that creature stops being prepared."
            );
            ruling!("Inspired Skypainter // Maestro's Gift", "A creature with a prepare spell can't become prepared more than once at the same time.");
            let s = etb(t, P0, n);
            let prep = |t: &TestGame| t.obj_now(s).prepared;
            let copy = prep(t).expect("prepared as it entered");
            assert_eq!(t.obj(copy).chars.name.as_str(), "Maestro's Gift");
            assert_eq!(t.zone(copy), Zone::Exile);
            // Cast the copy: a token copy of the Hill Giant, with haste this turn.
            let g = t.battlefield(P0, "Hill Giant");
            let wurm = t.battlefield(P1, "Craw Wurm");
            let cast_gift = |t: &mut TestGame, copy: ObjectId, to: ObjectId| {
                t.lands(P0, "Wastes", 3);
                t.battlefield(P0, "Island");
                t.battlefield(P0, "Mountain");
                t.cast(P0, copy).target(to).go();
                assert!(t.obj_now(s).prepared.is_none(), "unprepared as it's cast");
                t.resolve_all();
            };
            cast_gift(t, copy, g);
            offers(t, &[obj(g), obj(s)], &[obj(wurm)]);
            let tok = all_tokens(t, P0);
            assert_eq!(tok.len(), 1);
            assert_eq!(t.obj_now(tok[0]).chars.name.as_str(), "Hill Giant");
            assert_eq!(t.pt(tok[0]), (3, 3));
            assert!(kw(t, tok[0], K::Haste));
            // Nontoken creatures, then an opponent's token: no trigger.
            swing(t, P1, &[g]);
            assert_eq!(t.life(P1), 17);
            assert!(prep(t).is_none(), "not a token");
            next_main(t, P1);
            assert!(!kw(t, tok[0], K::Haste), "until end of turn");
            let theirs = makes_tokens(t, P1, "Raise the Alarm");
            next_main(t, P1);
            swing(t, P0, &theirs);
            assert_eq!(t.life(P0), 18);
            assert!(prep(t).is_none(), "an opponent's tokens");
            // Your token's noncombat damage, and its combat damage to a creature.
            next_main(t, P0);
            hits(t, tok[0], pl(P1), 1);
            combat(t, &[(tok[0], pl(P1))], &[(wurm, tok[0])]);
            assert_eq!((t.life(P1), damage(t, wurm)), (16, 3));
            assert!(prep(t).is_none(), "not combat damage to a player");
            // Two tokens of yours at once: one trigger.
            let mine = makes_tokens(t, P0, "Raise the Alarm");
            assert_eq!(mine.len(), 2);
            next_main(t, P0);
            let v: Vec<_> = mine.iter().map(|x| (*x, pl(P1))).collect();
            declare(t, &v);
            t.advance_to(P0, Step::CombatDamage);
            t.settle();
            assert_eq!(t.stack_len(), 1, "one or more");
            t.resolve_all();
            assert!(prep(t).is_some(), "prepared again");
            // Already prepared: it doesn't become prepared a second time.
            let copy = prep(t);
            next_main(t, P0);
            swing(t, P1, &mine[..1]);
            assert_eq!(prep(t), copy);
            let gifts = t.g.find_in_zone(Zone::Exile, "Maestro's Gift").len();
            assert_eq!(gifts, 1, "one copy in exile");
            // Unprepared again; then a token's combat damage to you.
            next_main(t, P0);
            cast_gift(t, copy.expect("still prepared"), g);
            combat_hits_you(t, mine[0], 1);
            assert!(prep(t).is_some(), "a player: you too");
        }),
    ]);
}
