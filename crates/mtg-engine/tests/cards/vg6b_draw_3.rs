//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger as a spell is
//! cast or targets something, a creature attacks or is exerted, or a permanent enters, dies,
//! becomes tapped or is turned face up, and that draw cards; each alone keeping a round-trip
//! card from being verified.

use super::vg6b_common::*;

/// P0 casts `name` at `targets`; exactly `n` abilities trigger, and they resolve before the
/// spell does (it's still on the stack): the change they make.
fn cast_and(t: &mut TestGame, name: &str, targets: &[Entity], n: usize) -> Vec<[i32; 4]> {
    cast_n(t, P0, name, targets, n);
    let old = have_now(t);
    down_to(t, 1);
    let d = change(t, &old);
    t.resolve_all();
    d
}

#[test]
fn a_spell_is_cast_mana_is_spent_or_a_crime_is_committed() {
    cr!("601.2i", "603.2", "121.1");
    cases(&[
        // "Whenever you cast an Equipment spell or a spell that targets a creature you control, draw
        // a card. This ability triggers only once each turn."
        ("Danitha, Sword of Hope", |t, n| {
            cr!("115.1", "205.3g");
            t.battlefield(P0, n);
            let [mine, ring] = ["Hill Giant", "Sol Ring"].map(|c| t.battlefield(P0, c));
            let theirs = t.battlefield(P1, "Hill Giant");
            casts(t, P0, "Memnite", &[], 0);
            casts(t, P0, "Mind Stone", &[], 0);
            casts(t, P0, "Shock", &[obj(theirs)], 0);
            casts(t, P0, "Shock", &[pl(P0)], 0);
            casts(t, P0, "Naturalize", &[obj(ring)], 0);
            p1_casts(t, "Bonesplitter", &[], 0);
            casts(t, P1, "Shock", &[obj(mine)], 0);
            assert_eq!(cast_and(t, "Bonesplitter", &[], 1), [D1, NO]);
            casts(t, P0, "Holy Strength", &[obj(mine)], 0);
            next_main(t, P1);
            assert_eq!(cast_and(t, "Shock", &[obj(mine)], 1), [D1, NO]);
            t.battlefield(P0, "Vedalken Orrery");
            casts(t, P0, "Bonesplitter", &[], 0);
            // A red Equipment; a black and red instant.
            next_main(t, P0);
            assert_eq!(cast_and(t, "Hexplate Wallbreaker", &[], 1), [D1, NO]);
            next_main(t, P1);
            assert_eq!(cast_and(t, "Terminate", &[obj(mine)], 1), [D1, NO]);
            unasked(t);
        }),
        // "Whenever you cast an instant or sorcery spell with mana value 3 or greater, roll a d20.
        // 1-9 | Each player draws a card. 10-19 | You draw a card. 20 | Copy that spell. You may
        // choose new targets for the copy."
        ("Mathise, Surge Channeler", |t, n| {
            cr!("706.2", "706.3a", "707.10c", "202.3");
            t.battlefield(P0, n);
            casts(t, P0, "Shock", &[pl(P0)], 0);
            let ring = t.battlefield(P0, "Sol Ring");
            casts(t, P0, "Shatter", &[obj(ring)], 0);
            casts(t, P0, "Hill Giant", &[], 0);
            p1_casts(t, "Divination", &[], 0);
            for (roll, d) in [(1, [D1, D1]), (9, [D1, D1]), (10, [D1, NO]), (19, [D1, NO])] {
                t.g.dice.loaded.push_back(roll);
                assert_eq!(cast_and(t, "Divination", &[], 1), d, "{roll}");
            }
            // An instant with mana value 4, in an opponent's turn.
            jump(t, P1);
            for new in [true, false] {
                let old = have_now(t);
                cast_n(t, P0, "Inspiration", &[pl(P0)], 1);
                t.g.dice.loaded.push_back(20);
                may(t, new);
                t.answer_targets(P0, &[pl(P1)]);
                t.resolve();
                t.clear_answers();
                stacked(t, 2, "the spell and its copy");
                assert_eq!(change(t, &old), [NO, NO]);
                t.resolve();
                let two = [0, 2, -2, 0];
                assert_eq!(change(t, &old), if new { [NO, two] } else { [two, NO] });
                t.resolve_all();
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            assert_eq!(die_rolls(t), [(P0, 20); 6]);
        }),
        // "Whenever you cast your first spell during each opponent's turn, draw three cards, then put
        // two cards from your hand on top of your library in any order."
        ("Gustha Ebbasdotter", |_, n| {
            cr!("603.2", "608.2c", "401.4");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            t.hand(P1, "Forest");
            casts(t, P0, "Shock", &[pl(P1)], 0);
            for p in [P1, P2] {
                next_main(t, p);
                casts(t, p, "Shock", &[pl(P1)], 0);
                for c in hand_now(t, P0) {
                    vanish(t, c);
                }
                let kept = t.hand(P0, "Forest");
                let [c, b, a] = ["Shock", "Memnite", "Swamp"].map(|c| t.library_top(P0, c));
                t.answer_choose_moved(P0, &[obj(kept), obj(b)]);
                assert_eq!(cast_and(t, "Shock", &[pl(P1)], 1), [[0, 1, -1, 0], NO, NO]);
                assert_eq!((last_offered(t).len(), choice_bounds(t)), (4, (2, 2)));
                assert_eq!([a, c].map(|x| t.zone(x)), [HAND, HAND]);
                let lib = &t.player(P0).library;
                let top: Vec<String> = lib[lib.len() - 2..]
                    .iter()
                    .map(|x| t.obj(*x).chars.name.to_string())
                    .collect();
                let mut names = top.clone();
                names.sort();
                assert_eq!(names, ["Forest", "Memnite"]);
                assert_eq!(last_asked(t), P0);
                casts(t, P0, "Shock", &[pl(P1)], 0);
            }
            unasked(t);
        }),
        // "Whenever you commit a crime, you may draw a card. If you do, discard a card. This ability
        // triggers only once each turn."
        ("Duelist of the Mind", |_, n| {
            cr!("700.13", "608.2c");
            ruling!(
                "Duelist of the Mind",
                "that targets at least one opponent, at least one permanent, spell, or ability an opponent controls, and/or at least one card in an opponent’s graveyard."
            );
            let t = &mut TestGame::new(3);
            let d = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let [g0, g1] = [P0, P1].map(|p| t.graveyard(p, "Memnite"));
            t.hand(P1, "Forest");
            casts(t, P0, "Shock", &[obj(mine)], 0);
            casts(t, P0, "Shock", &[pl(P0)], 0);
            casts(t, P0, "Cremate", &[obj(g0)], 0);
            casts(t, P1, "Shock", &[obj(mine)], 0);
            casts(t, P1, "Shock", &[pl(P2)], 0);
            assert_eq!(asked_yes(t, P0), 0);
            // An opponent; their permanent; a card in their graveyard; their spell.
            let loot = |t: &mut TestGame, name: &str, at: Entity| {
                let c = t.hand(P0, "Shock");
                may(t, true);
                t.answer_choose(P0, &[obj(c)]);
                assert_eq!(cast_and(t, name, &[at], 1), [LOOT, NO, NO]);
                assert_eq!((t.zone(c), choice_bounds(t)), (GY, (1, 1)));
                assert!(last_offered(t).len() > 1);
            };
            loot(t, "Shock", pl(P2));
            casts(t, P0, "Shock", &[pl(P2)], 0);
            next_main(t, P1);
            loot(t, "Shock", obj(theirs));
            next_main(t, P2);
            loot(t, "Cremate", obj(g1));
            next_main(t, P0);
            let s = cast_n(t, P1, "Reach Through Mists", &[], 0);
            may(t, false);
            cast_n(t, P0, "Counterspell", &[obj(s)], 1);
            let old = have_now(t);
            t.resolve();
            assert_eq!(change(t, &old), [NO, NO, NO]);
            t.resolve_all();
            casts(t, P0, "Shock", &[pl(P2)], 0);
            assert!(t.on_battlefield(d));
            assert_eq!([P0, P1, P2].map(|p| asked_yes(t, p)), [4, 0, 0]);
        }),
        // "Whenever you expend 4, you may discard your hand. If you do, draw two cards."
        ("Byway Barterer", |t, n| {
            cr!("700.14", "608.2c");
            ruling!(
                "Byway Barterer",
                "Abilities that trigger whenever you “expend N” only trigger when you reach that specific amount of mana spent on casting spells that turn."
            );
            ruling!(
                "Byway Barterer",
                "You may choose to discard your hand even if your hand contains zero cards."
            );
            t.battlefield(P0, n);
            t.hand(P1, "Forest");
            casts(t, P0, "Divination", &[], 0);
            casts(t, P1, "Opportunity", &[pl(P1)], 0);
            // The fourth mana.
            t.hand(P0, "Memnite");
            may(t, true);
            assert_eq!(cast_and(t, "Shock", &[pl(P1)], 1), [[0, -1, -2, 3], NO]);
            casts(t, P0, "Opportunity", &[pl(P1)], 0);
            next_main(t, P1);
            may(t, false);
            assert_eq!(cast_and(t, "Opportunity", &[pl(P1)], 1), [NO, NO]);
            next_main(t, P0);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            may(t, true);
            assert_eq!(
                cast_and(t, "Inspiration", &[pl(P1)], 1),
                [[0, 2, -2, 0], NO]
            );
            next_main(t, P1);
            next_main(t, P0);
            may(t, false);
            assert_eq!(cast_and(t, "Inspiration", &[pl(P1)], 1), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [4, 0]);
        }),
        // "Whenever you play a land or cast a spell, draw a card if you have no cards in hand.
        // Otherwise, discard a card."
        ("Flubs, the Fool", |t, n| {
            cr!("116.2a", "608.2c", "701.9b");
            t.battlefield(P0, n);
            t.hand(P1, "Shock");
            p1_casts(t, "Memnite", &[], 0);
            let land = |t: &mut TestGame, p, k| {
                let c = t.hand(p, "Forest");
                t.play_land(p, c).expect("a land drop");
                stacked(t, k, "a land was played");
                outcome(t)
            };
            assert_eq!(land(t, P0, 1), [D1, NO]);
            enters(t, P0, "Forest", 0);
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            let drop = [0, -1, 0, 1];
            t.answer_choose(P0, &[obj(b)]);
            assert_eq!(land(t, P0, 1), [drop, NO]);
            assert_eq!((t.zone(b), choice_bounds(t)), (GY, (1, 1)));
            t.answer_choose(P0, &[obj(a)]);
            assert_eq!(cast_and(t, "Shock", &[pl(P1)], 1), [drop, NO]);
            assert_eq!(t.zone(a), GY);
            assert_eq!(cast_and(t, "Memnite", &[], 1), [drop, NO]);
            jump(t, P1);
            assert_eq!(cast_and(t, "Shock", &[pl(P1)], 1), [D1, NO]);
            assert_eq!(land(t, P1, 0), [NO, NO]);
            unasked(t);
        }),
    ]);
}

#[test]
fn something_becomes_a_target_or_tapped_or_gets_counters_or_is_sacrificed() {
    cr!("603.2", "121.1");
    cases(&[
        // "Whenever you or a permanent you control becomes the target of a spell or ability an
        // opponent controls, you may draw a card."
        ("Leovold, Emissary of Trest", |t, n| {
            cr!("115.1", "603.2e");
            ruling!(
                "Leovold, Emissary of Trest",
                "If you and a permanent you control each become the target of the same spell or ability an opponent controls, Leovold’s ability will trigger twice."
            );
            let l = t.battlefield(P0, n);
            let [giant, ring] = ["Hill Giant", "Sol Ring"].map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Hill Giant");
            let tim = t.battlefield(P1, "Prodigal Sorcerer");
            casts(t, P1, "Shock", &[obj(foe)], 0);
            casts(t, P1, "Shock", &[pl(P1)], 0);
            casts(t, P0, "Shock", &[pl(P0)], 0);
            casts(t, P0, "Holy Strength", &[obj(giant)], 0);
            let c = cast_n(t, P0, "Memnite", &[], 0);
            cast_n(t, P1, "Counterspell", &[obj(c)], 0);
            t.resolve_all();
            let g = t.graveyard(P0, "Memnite");
            casts(t, P1, "Cremate", &[obj(g)], 0);
            assert_eq!(asked_yes(t, P0), 0);
            // You; a permanent; for an ability.
            for (yes, at, name) in [
                (true, pl(P0), "Shock"),
                (false, obj(giant), "Shock"),
                (true, obj(ring), "Naturalize"),
            ] {
                may(t, yes);
                cast_n(t, P1, name, &[at], 1);
                let old = have_now(t);
                t.resolve();
                assert_eq!(change(t, &old), [if yes { D1 } else { NO }, NO]);
                t.resolve_all();
            }
            act(t, P1, tim, "deals 1 damage", &[obj(l)]).unwrap();
            stacked(t, 2, "an opponent's ability");
            may(t, true);
            assert_eq!(outcome(t), [D1, NO]);
            // Both at once.
            jump(t, P1);
            cast_n(t, P1, "Arc Trail", &[pl(P0), obj(giant)], 2);
            [true, true].iter().for_each(|y| may(t, *y));
            let old = have_now(t);
            down_to(t, 1);
            assert_eq!(change(t, &old), [[0, 2, -2, 0], NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [6, 0]);
        }),
        // "Whenever this creature becomes the target of a spell or ability you control for the first
        // time each turn, you may discard a card. If you do, draw a card."
        ("Whiskerquill Scribe", |t, n| {
            cr!("115.1", "603.2e", "608.2c");
            ruling!(
                "Whiskerquill Scribe",
                "Valiant abilities will resolve before the spell or ability that caused them to trigger."
            );
            let s = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let wolf = t.battlefield(P0, "Wyluli Wolf");
            let theirs = t.battlefield(P1, n);
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            casts(t, P1, "Battlegrowth", &[obj(s)], 0);
            casts(t, P0, "Holy Strength", &[obj(bears)], 0);
            casts(t, P0, "Holy Strength", &[obj(theirs)], 0);
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            assert_eq!(cast_and(t, "Holy Strength", &[obj(s)], 1), [LOOT, NO]);
            assert_eq!((t.zone(b), choice_bounds(t)), (GY, (1, 1)));
            assert!(last_offered(t).contains(&obj(a)) && last_offered(t).len() == 2);
            casts(t, P0, "Holy Strength", &[obj(s)], 0);
            next_main(t, P1);
            may(t, false);
            act(t, P0, wolf, "gets +1/+1", &[obj(s)]).unwrap();
            stacked(t, 2, "an ability");
            assert_eq!(outcome(t), [NO, NO]);
            casts(t, P0, "Battlegrowth", &[obj(s)], 0);
            assert_eq!(asked_yes(t, P0), 2);
            // The hand is empty.
            next_main(t, P0);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            may(t, true);
            assert_eq!(cast_and(t, "Battlegrowth", &[obj(s)], 1), [NO, NO]);
            assert_eq!(asked_yes(t, P1), 0);
        }),
        // "Whenever Sulu becomes tapped, if an Equipment or Spacecraft entered the battlefield under
        // your control this turn, draw a card."
        ("Sulu, Space Swashbuckler", |t, n| {
            cr!("603.2e", "603.4", "701.26a");
            ruling!(
                "Sulu, Space Swashbuckler",
                "It doesn't matter if any such Equipment or Spacecraft are still on the battlefield or under your control."
            );
            let s = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let taps = |t: &mut TestGame, x: ObjectId, k| {
                untap(t, x);
                assert!(t.g.tap(x));
                stacked(t, k, "it became tapped");
                outcome(t)
            };
            taps(t, s, 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Sky Skiff", 0);
            enters(t, P1, "Bonesplitter", 0);
            enters(t, P1, "Wurmwall Sweeper", 1);
            taps(t, s, 0);
            let e = enters(t, P0, "Bonesplitter", 0);
            taps(t, bears, 0);
            vanish(t, e);
            assert_eq!(taps(t, s, 1), [D1, NO]);
            untap(t, s);
            stacked(t, 0, "it became untapped");
            assert_eq!(taps(t, s, 1), [D1, NO]);
            next_main(t, P1);
            taps(t, s, 0);
            enters(t, P0, "Wurmwall Sweeper", 1);
            assert_eq!(taps(t, s, 1), [D1, NO]);
            enters(t, P0, "Bonesplitter", 0);
            assert_eq!(taps(t, s, 1), [D1, NO]);
            unasked(t);
        }),
        // "Whenever you put one or more +1/+1 counters on Chekov and McCoy, you may draw that many
        // cards. Do this only once each turn."
        ("Chekov and McCoy", |t, n| {
            cr!("603.2h", "122.6");
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            grows(t, P1, c, 0);
            grows(t, P0, bears, 0);
            put(t, c, "charge", 1);
            stacked(t, 0, "another kind of counter");
            let two = |t: &mut TestGame, yes| {
                cast_n(t, P0, "Soldier On", &[obj(c)], 0);
                t.resolve();
                stacked(t, 1, "you put two counters on it");
                may(t, yes);
                outcome(t)
            };
            // Declined, it can be done later in the turn.
            assert_eq!(two(t, false), [NO, NO]);
            assert_eq!(two(t, false), [NO, NO]);
            assert_eq!(two(t, true), [[0, 2, -2, 0], NO]);
            grows(t, P0, c, 0);
            next_main(t, P1);
            may(t, true);
            cast_n(t, P0, "Battlegrowth", &[obj(c)], 0);
            t.resolve();
            stacked(t, 1, "you put a counter on it");
            assert_eq!(outcome(t), [D1, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [4, 0]);
        }),
        // "Whenever you sacrifice another permanent, draw a card."
        ("Tecton, Malignant Ruin", |t, n| {
            cr!("701.21a");
            let x = t.battlefield(P0, n);
            let [a, b, c, land] =
                ["Grizzly Bears", "Sol Ring", "Hill Giant", "Forest"].map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Grizzly Bears");
            let d = [0, 1, -1, 1];
            assert_eq!(doing(t, |t| sacs(t, P0, a, 1)), [d, NO]);
            sacs(t, P1, foe, 0);
            dying(t, c, 0);
            jump(t, P1);
            assert_eq!(doing(t, |t| sacs(t, P0, b, 1)), [d, NO]);
            assert_eq!(doing(t, |t| sacs(t, P0, land, 1)), [d, NO]);
            sacs(t, P0, x, 0);
            unasked(t);
        }),
        // "Whenever you exert a creature, you may discard a card. If you do, draw a card."
        ("Battlefield Scavenger", |t, n| {
            cr!("701.43a", "701.43d", "608.2c");
            ruling!(
                "Battlefield Scavenger",
                "These abilities trigger when you exert that creature or any other creature you control."
            );
            let s = t.battlefield(P0, n);
            let [o, bears] = ["Oasis Ritualist", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Oasis Ritualist");
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            // It attacks without being exerted, then exerted.
            may(t, false);
            attack_n(t, &[s, bears], 0);
            assert!(!t.obj_now(s).exerted);
            again(t, s);
            may(t, true);
            attack_n(t, &[s], 1);
            assert!(t.obj_now(s).exerted);
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            assert_eq!(outcome(t), [LOOT, NO]);
            offered_cards(t, (1, 1), &[a, b]);
            // Another creature, in an opponent's turn.
            jump(t, P1);
            act(t, P1, foe, "exert", &[]).unwrap();
            assert!(t.obj_now(foe).exerted);
            stacked(t, 0, "an opponent exerted one");
            for (yes, d) in [(false, NO), (true, LOOT)] {
                untap(t, o);
                act(t, P0, o, "exert", &[]).unwrap();
                stacked(t, 1, "another creature was exerted");
                may(t, yes);
                assert_eq!(outcome(t), [d, NO]);
            }
            assert_eq!(asked_yes(t, P0), 5, "twice to exert it");
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            untap(t, o);
            act(t, P0, o, "exert", &[]).unwrap();
            may(t, true);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!(asked_yes(t, P1), 0);
        }),
    ]);
}

#[test]
fn it_attacks_and_cards_are_drawn() {
    cr!("508.1m", "121.1");
    cases(&[
        // "Whenever Goldbug and at least one Human attack, draw a card and convert Goldbug."
        (
            "Goldbug, Humanity's Ally // Goldbug, Scrappy Scout",
            |t, n| {
                cr!("508.3", "701.28a", "702.161a");
                ruling!(
                "Goldbug, Humanity's Ally // Goldbug, Scrappy Scout",
                "to convert a permanent on the battlefield, turn it over so that its other face is up."
            );
                let g = back_face(t, P0, n);
                let [h, h2, bears] =
                    ["Border Guard", "Border Guard", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
                let up = |t: &TestGame| t.obj_now(g).chars.name.to_string();
                attack_n(t, &[g, bears], 0);
                again(t, bears);
                attack_n(t, &[h, bears], 0);
                assert_eq!(up(t), "Goldbug, Scrappy Scout");
                again(t, h);
                untap(t, g);
                attack_n(t, &[g, h], 1);
                assert_eq!(outcome(t), [D1, NO]);
                assert_eq!(
                    (up(t).as_str(), tapped(t, g)),
                    ("Goldbug, Humanity's Ally", true)
                );
                again(t, g);
                untap(t, h);
                attack_n(t, &[g, h], 0);
                end_combat(t);
                mtg_engine::dfc::transform(&mut t.g, g);
                for x in [g, h, h2] {
                    untap(t, x);
                }
                jump(t, P0);
                attack_n(t, &[g, h, h2], 1);
                assert_eq!(outcome(t), [D1, NO]);
                assert_eq!(up(t), "Goldbug, Humanity's Ally");
                unasked(t);
            },
        ),
        // "Whenever this creature attacks, defending player may have you draw a card. If they do,
        // untap this creature and remove it from combat."
        ("Shakedown Heavy", |_, n| {
            cr!("506.4", "508.5", "608.2d");
            let t = &mut TestGame::new(3);
            let s = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            for (yes, d) in [(true, D1), (false, NO)] {
                attack_as(t, &[(s, pl(P2)), (bears, pl(P1))], 1);
                t.answer_yes(P2, yes);
                assert_eq!(outcome(t), [d, NO, NO]);
                assert_eq!([s, bears].map(|x| t.g.is_attacking(x)), [!yes, true]);
                assert_eq!([s, bears].map(|x| tapped(t, x)), [!yes, true]);
                again(t, bears);
                untap(t, s);
            }
            assert_eq!([P0, P1, P2].map(|p| asked_yes(t, p)), [0, 0, 2]);
            assert_eq!(t.life(P2), 14);
            attack_as(t, &[(bears, pl(P2))], 0);
        }),
        // "Whenever Memnarch attacks, draw a card for each artifact you control."
        ("Memnarch, the Warden", |t, n| {
            cr!("608.2h");
            let m = t.battlefield(P0, n);
            for c in ["Sol Ring", "Mind Stone", "Memnite"] {
                t.battlefield(P0, c);
            }
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            attack_n(t, &[m, bears], 1);
            assert_eq!(outcome(t), [[0, 4, -4, 0], NO]);
            again(t, bears);
            attack_n(t, &[bears], 0);
            unasked(t);
        }),
        // "Whenever Shuri attacks, draw a card if you control three or more artifacts. Then if you
        // control six or more artifacts, creatures you control get +2/+2 until end of turn."
        ("Shuri, the Black Panther", |t, n| {
            cr!("608.2c", "611.2c", "514.2");
            let s = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let foe = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            let mut have = 0;
            for (k, d, grown) in [(2, NO, 0), (3, D1, 0), (5, D1, 0), (6, D1, 2), (7, D1, 4)] {
                while have < k {
                    t.battlefield(P0, "Sol Ring");
                    have += 1;
                }
                attack_n(t, &[s], 1);
                assert_eq!(outcome(t), [d, NO], "{k} artifacts");
                let v = [s, bears, foe];
                let want = [(2 + grown, 3 + grown), (2 + grown, 2 + grown), (2, 2)];
                assert_eq!(pts(t, v), want, "{k} artifacts");
                again(t, s);
            }
            let late = t.battlefield(P0, "Grizzly Bears");
            attack_n(t, &[late], 0);
            t.advance_to(P0, Step::End);
            assert_eq!(pts(t, [s, bears, late]), [(6, 7), (6, 6), (2, 2)]);
            next_main(t, P1);
            assert_eq!(pts(t, [s, bears]), [(2, 3), (2, 2)]);
            unasked(t);
        }),
        // "Whenever Braulios attacks, draw a card, then you may put a land card from your hand onto
        // the battlefield."
        ("Braulios of Pheres Band", |t, n| {
            cr!("608.2c", "608.2d");
            let b = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Forest", 3);
            let [l, _] = ["Swamp", "Memnite"].map(|c| t.hand(P0, c));
            t.hand(P1, "Swamp");
            let top = t.library_top(P0, "Plains");
            attack_n(t, &[b, bears], 1);
            may(t, true);
            t.answer_choose_moved(P0, &[obj(top)]);
            assert_eq!(outcome(t), [[0, 0, -1, 0], NO]);
            let mut offered: Vec<String> = last_offered(t)
                .iter()
                .map(|e| t.obj(e.object().unwrap()).chars.name.to_string())
                .collect();
            offered.sort();
            assert_eq!(
                (offered.join(", ").as_str(), choice_bounds(t)),
                ("Plains, Swamp", (1, 1))
            );
            assert_eq!(t.zone(l), HAND);
            let now = t.g.current(top);
            assert_eq!(
                (t.on_battlefield(top) && !tapped(t, now), whose(t, now)),
                (true, P0)
            );
            again(t, b);
            may(t, false);
            attack_n(t, &[b], 1);
            assert_eq!(outcome(t), [D1, NO]);
            assert_eq!(t.zone(l), HAND);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            again(t, bears);
            attack_n(t, &[bears], 0);
        }),
        // "Parley — Whenever this creature attacks, each player reveals the top card of their
        // library. For each nonland card revealed this way, attacking creatures you control get
        // +1/+1 until end of turn. Then each player draws a card."
        ("Woodvine Elemental", |_, n| {
            cr!("207.2c", "701.20a", "611.2c", "514.2");
            let t = &mut TestGame::new(3);
            let w = t.battlefield(P0, n);
            let [bears, home] = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Grizzly Bears");
            tap(t, home);
            let tops =
                [(P0, "Shock"), (P1, "Memnite"), (P2, "Forest")].map(|(p, c)| t.library_top(p, c));
            attack_as(t, &[(w, pl(P1)), (bears, pl(P2))], 1);
            assert_eq!(outcome(t), [D1, D1, D1]);
            assert!(tops.iter().all(|c| revealed(t, *c)));
            assert_eq!(
                [P0, P1, P2].map(|p| t.zone(tops[p.0 as usize]) == Zone::Hand(p)),
                [true; 3]
            );
            let v = [w, bears, home, foe];
            assert_eq!(pts(t, v), [(6, 6), (4, 4), (3, 3), (2, 2)]);
            // Only lands.
            again(t, w);
            untap(t, bears);
            for p in [P0, P1, P2] {
                t.library_top(p, "Forest");
            }
            attack_as(t, &[(w, pl(P1))], 1);
            assert_eq!(outcome(t), [D1, D1, D1]);
            assert_eq!(pts(t, v), [(6, 6), (4, 4), (3, 3), (2, 2)]);
            again(t, bears);
            attack_as(t, &[(bears, pl(P1))], 0);
            t.advance_to(P0, Step::End);
            assert_eq!(pts(t, [w, bears]), [(6, 6), (4, 4)]);
            next_main(t, P1);
            assert_eq!(pts(t, [w, bears]), [(4, 4), (2, 2)]);
            unasked(t);
        }),
        // "Parley — Whenever this creature attacks, each player reveals the top card of their
        // library. For each nonland card revealed this way, you investigate. Then each player draws
        // a card."
        ("Innocuous Researcher", |_, n| {
            cr!("207.2c", "701.20a", "701.16a", "111.10f");
            let t = &mut TestGame::new(3);
            let w = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let tops =
                [(P0, "Forest"), (P1, "Memnite"), (P2, "Shock")].map(|(p, c)| t.library_top(p, c));
            attack_as(t, &[(w, pl(P1)), (bears, pl(P2))], 1);
            assert_eq!(outcome(t), [D1, D1, D1]);
            assert!(tops.iter().all(|c| revealed(t, *c)));
            assert_eq!(
                [P0, P1, P2].map(|p| t.zone(tops[p.0 as usize]) == Zone::Hand(p)),
                [true; 3]
            );
            let clues = |t: &TestGame| [P0, P1, P2].map(|p| all_tokens(t, p).len());
            assert_eq!(clues(t), [2, 0, 0]);
            only(t, P0, 2, "colorless Clue artifact +1", &[]);
            again(t, w);
            for p in [P0, P1, P2] {
                t.library_top(p, "Forest");
            }
            attack_as(t, &[(w, pl(P1))], 1);
            assert_eq!(outcome(t), [D1, D1, D1]);
            assert_eq!(clues(t), [2, 0, 0]);
            again(t, bears);
            attack_as(t, &[(bears, pl(P1))], 0);
            unasked(t);
        }),
        // "Whenever Iron Man attacks, if an artifact entered the battlefield under your control this
        // turn, draw a card."
        ("Iron Man, Master of Machines", |t, n| {
            cr!("603.4", "508.3a");
            let i = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            enters(t, P1, "Sol Ring", 0);
            enters(t, P0, "Glorious Anthem", 0);
            attack_n(t, &[i], 0);
            again(t, i);
            let r = enters(t, P0, "Sol Ring", 0);
            attack_n(t, &[bears], 0);
            again(t, i);
            vanish(t, r);
            attack_n(t, &[i], 1);
            assert_eq!(outcome(t), [D1, NO]);
            again(t, i);
            enters(t, P0, "Memnite", 0);
            attack_n(t, &[i], 1);
            assert_eq!(outcome(t), [D1, NO]);
            next_main(t, P1);
            next_main(t, P0);
            attack_n(t, &[i], 0);
            unasked(t);
        }),
        // "Whenever Adrestia attacks, if an Assassin crewed it this turn, draw a card. Adrestia
        // becomes an Assassin in addition to its other types until end of turn."
        ("Adrestia", |t, n| {
            cr!("603.4", "702.122c", "205.1b", "514.2");
            ruling!(
                "Adrestia",
                "even if that creature has left the battlefield or stopped being an Assassin since."
            );
            let a = t.battlefield(P0, n);
            let [k, bears] = ["Silent Assassin", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
            let skiff = t.battlefield(P0, "Sky Skiff");
            let is_assassin =
                |t: &TestGame, x| t.obj_now(x).chars.subtypes.iter().any(|s| *s == "Assassin");
            crew(t, a, &[bears]);
            crew(t, skiff, &[k]);
            attack_n(t, &[a, skiff], 0);
            again(t, a);
            untap(t, k);
            untap(t, skiff);
            crew(t, a, &[k]);
            attack_n(t, &[skiff], 0);
            again(t, a);
            vanish(t, k);
            attack_n(t, &[a], 1);
            assert!(!is_assassin(t, a));
            assert_eq!(outcome(t), [D1, NO]);
            assert_eq!([a, skiff].map(|x| is_assassin(t, x)), [true, false]);
            let o = t.obj_now(a);
            assert!(o.is_creature() && o.chars.subtypes.iter().any(|s| *s == "Vehicle"));
            t.advance_to(P0, Step::End);
            assert!(is_assassin(t, a));
            next_main(t, P1);
            untap(t, bears);
            crew(t, a, &[bears]);
            assert!(!is_assassin(t, a), "a creature again");
            // The next turn.
            next_main(t, P0);
            untap(t, bears);
            crew(t, a, &[bears]);
            attack_n(t, &[a], 0);
            unasked(t);
        }),
        // "Whenever this creature attacks, if you control a Teferi planeswalker, draw a card."
        ("Historian of Zhalfir", |t, n| {
            cr!("603.4", "205.3j");
            let h = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Teferi, Temporal Archmage");
            t.battlefield(P0, "Jace Beleren");
            attack_n(t, &[h], 0);
            again(t, h);
            let w = t.battlefield(P0, "Teferi, Hero of Dominaria");
            attack_n(t, &[bears], 0);
            again(t, h);
            attack_n(t, &[h], 1);
            assert_eq!(outcome(t), [D1, NO]);
            again(t, h);
            attack_n(t, &[h], 1);
            vanish(t, w);
            assert_eq!(outcome(t), [NO, NO], "no longer");
            unasked(t);
        }),
        // "Whenever Iron Man attacks, if you control another artifact creature, draw a card."
        ("Iron Man, Modern Marvel", |t, n| {
            cr!("603.4", "301.4");
            let i = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Memnite");
            attack_n(t, &[i], 0);
            again(t, i);
            let m = t.battlefield(P0, "Automated Warfare System");
            tap(t, m);
            attack_n(t, &[bears], 0);
            again(t, i);
            attack_n(t, &[i], 1);
            assert_eq!(outcome(t), [D1, NO]);
            again(t, i);
            attack_n(t, &[i], 1);
            vanish(t, m);
            assert_eq!(outcome(t), [NO, NO], "no longer");
            unasked(t);
        }),
        // "Whenever Wasp attacks, up to one other target creature gets -3/-0 until your next turn.
        // Then draw a card for each creature with power less than 0 on the battlefield."
        ("Wasp, Shrinking Savior", |t, n| {
            cr!("115.1d", "107.1b", "611.2a", "608.2c");
            let w = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let foe = t.battlefield(P1, "Memnite");
            t.battlefield(P1, "Wall of Stone");
            t.battlefield(P1, "Sol Ring");
            tap(t, theirs);
            let v = [w, mine, theirs, foe];
            for (at, d) in [
                (Some(mine), 1),
                (Some(foe), 2),
                (None, 2),
                (Some(theirs), 2),
            ] {
                let at: Vec<Entity> = at.iter().map(|x| obj(*x)).collect();
                t.answer_targets(P0, &at);
                attack_n(t, &[w], 1);
                assert_eq!(outcome(t), [[0, d, -d, 0], NO]);
                again(t, w);
            }
            for o in target_choices(t, P0) {
                assert_eq!(o.len(), 4);
                assert!(!o.contains(&obj(w)));
            }
            assert_eq!(all_bounds(t), [(0, 1); 4]);
            attack_n(t, &[mine], 0);
            let low = [(1, 3), (-1, 2), (0, 3), (-2, 1)];
            assert_eq!(pts(t, v), low);
            next_main(t, P1);
            t.advance_to(P1, Step::End);
            assert_eq!(pts(t, v), low);
            next_main(t, P0);
            assert_eq!(pts(t, v), [(1, 3), (2, 2), (3, 3), (1, 1)]);
            unasked(t);
        }),
        // "Battlefront — Whenever Kurn attacks, you draw X cards and lose X life, where X is the
        // number of opponents you attacked this turn."
        ("Kurn, Son of Mogh", |_, n| {
            cr!("207.2c", "508.6", "608.2h");
            ruling!(
                "Kurn, Son of Mogh",
                "Battlefront abilities won't count an opponent if you attacked only planeswalkers that player controlled"
            );
            let t = &mut TestGame::new(4);
            let k = t.battlefield(P0, n);
            let [a, b] = ["Grizzly Bears", "Memnite"].map(|c| t.battlefield(P0, c));
            let jace = t.battlefield(P3, "Jace Beleren");
            let x = |n: i32| [[-n, n, -n, 0], NO, NO, NO];
            attack_as(t, &[(k, pl(P1)), (a, pl(P1)), (b, obj(jace))], 1);
            assert_eq!(outcome(t), x(1));
            again(t, a);
            attack_as(t, &[(a, pl(P2))], 0);
            again(t, k);
            attack_as(t, &[(k, pl(P1))], 1);
            assert_eq!(outcome(t), x(2));
            for p in [P1, P0] {
                next_main(t, p);
            }
            attack_as(t, &[(k, pl(P1)), (a, pl(P2)), (b, pl(P3))], 1);
            assert_eq!(outcome(t), x(3));
            unasked(t);
        }),
    ]);
}

#[test]
fn it_attacks_and_something_may_be_done_to_draw() {
    cr!("508.1m", "121.1", "608.2c");
    cases(&[
        // "Whenever Astonishing Spider-Man attacks, you may discard your hand. If you do, draw a
        // card for each card you've discarded this turn."
        ("Astonishing Spider-Man", |t, n| {
            cr!("701.9a", "608.2h");
            let s = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.hand(P1, "Forest");
            let [x, _, _] = ["Forest", "Shock", "Memnite"].map(|c| t.hand(P0, c));
            let y = t.hand(P1, "Shock");
            discards_n(t, P0, &[x], 0);
            discards_n(t, P1, &[y], 0);
            may(t, false);
            attack_n(t, &[s, bears], 1);
            assert_eq!(outcome(t), [NO, NO]);
            for (hand, drawn) in [(2, 3), (3, 6)] {
                again(t, s);
                may(t, true);
                attack_n(t, &[s], 1);
                assert_eq!(outcome(t), [[0, drawn - hand, -drawn, hand], NO]);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
            again(t, bears);
            attack_n(t, &[bears], 0);
            // The next turn.
            next_main(t, P1);
            next_main(t, P0);
            let k = hand_now(t, P0).len() as i32;
            may(t, true);
            attack_n(t, &[s], 1);
            assert_eq!(outcome(t), [[0, 0, -k, k], NO]);
        }),
        // "Whenever Smellerbee attacks, you may discard your hand. If you do, draw cards equal to
        // the number of attacking creatures."
        ("Smellerbee, Rebel Fighter", |t, n| {
            cr!("701.9a", "608.2h", "508.1k");
            let s = t.battlefield(P0, n);
            let [a, b, home] =
                ["Grizzly Bears", "Memnite", "Hill Giant"].map(|c| t.battlefield(P0, c));
            tap(t, home);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Memnite");
            t.battlefield(P1, "Memnite");
            t.hand(P1, "Forest");
            for c in ["Forest", "Shock"] {
                t.hand(P0, c);
            }
            may(t, false);
            attack_n(t, &[s, a, b], 1);
            assert_eq!(outcome(t), [NO, NO]);
            again(t, s);
            [a, b].iter().for_each(|x| untap(t, *x));
            may(t, true);
            attack_n(t, &[s, a, b], 1);
            assert_eq!(outcome(t), [[0, 1, -3, 2], NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            again(t, a);
            attack_n(t, &[a], 0);
        }),
        // "Whenever this creature attacks, you may pay {E}{E}{E}. If you do, draw a card."
        ("Robobrain War Mind", |t, n| {
            cr!("107.14", "118.3");
            ruling!(
                "Robobrain War Mind",
                "You can't pay that amount multiple times to multiply the effect."
            );
            let r = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            put_on_player(t, P1, "energy", 7);
            for (have, yes, d, left) in [(2, true, NO, 2), (7, false, NO, 7), (7, true, D1, 4)] {
                let k = have - energy(t, P0);
                put_on_player(t, P0, "energy", k);
                may(t, yes);
                attack_n(t, &[r, bears], 1);
                assert_eq!(outcome(t), [d, NO]);
                assert_eq!([P0, P1].map(|p| energy(t, p)), [left, 7]);
                t.clear_answers();
                again(t, r);
                untap(t, bears);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            attack_n(t, &[bears], 0);
        }),
        // "Whenever Azor attacks, you may pay {X}{W}{U}{U}. If you do, you gain X life and draw X
        // cards."
        ("Azor, the Lawbringer", |t, n| {
            cr!("107.3f", "118.3", "119.3");
            set_life(t, P1, 90);
            let a = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Island", 2);
            t.lands(P0, "Wastes", 4);
            // There's no {W}.
            attack_n(t, &[a, bears], 1);
            may(t, true);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!(asked_yes(t, P0), 0);
            t.clear_answers();
            again(t, a);
            t.battlefield(P0, "Plains");
            for (yes, x) in [(false, 0), (true, 2)] {
                may(t, yes);
                attack_n(t, &[a], 1);
                for k in [DecisionKind::X, DecisionKind::Number] {
                    t.answer(P0, k, Answer::Number(2));
                }
                assert_eq!(outcome(t), [[x, x, -x, 0], NO]);
                t.clear_answers();
                let paid = t
                    .permanents()
                    .filter(|o| o.is(CardType::Land) && o.tapped)
                    .count();
                assert_eq!(paid, if yes { 5 } else { 0 });
                again(t, a);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            untap(t, bears);
            attack_n(t, &[bears], 0);
        }),
        // "Whenever Hakbal attacks, you may put a land card from your hand onto the battlefield. If
        // you don't, draw a card."
        ("Hakbal of the Surging Soul", |t, n| {
            cr!("608.2d");
            let h = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let [l, l2, _] = ["Swamp", "Plains", "Memnite"].map(|c| t.hand(P0, c));
            t.hand(P1, "Swamp");
            // (It explores as combat begins: a nonland card stays on top.)
            let shock = |t: &mut TestGame| t.library_top(P0, "Shock");
            let go = |t: &mut TestGame, put: Option<ObjectId>| {
                shock(t);
                attack_n(t, &[h], 1);
                t.clear_answers();
                may(t, put.is_some());
                if let Some(x) = put {
                    t.answer_choose(P0, &[obj(x)]);
                }
                let asked = asked_yes(t, P0);
                let d = outcome(t);
                let asked = asked_yes(t, P0) - asked;
                again(t, h);
                (d, asked)
            };
            assert_eq!(go(t, Some(l2)), (vec![[0, -1, 0, 0], NO], 1));
            offered_cards(t, (1, 1), &[l, l2]);
            assert_eq!(
                (t.on_battlefield(l2), tapped(t, l2), whose(t, l2)),
                (true, false, P0)
            );
            assert_eq!(go(t, None), (vec![D1, NO], 1));
            assert_eq!(t.zone(l), HAND);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            t.hand(P0, "Memnite");
            assert_eq!(go(t, Some(h)), (vec![D1, NO], 0), "no land card");
            assert_eq!(asked_yes(t, P1), 0);
            shock(t);
            attack_n(t, &[bears], 0);
        }),
        // "Whenever this creature attacks, you may sacrifice another creature or artifact. If you
        // do, draw a card."
        ("Automated Warfare System", |t, n| {
            cr!("701.21a");
            let s = t.battlefield(P0, n);
            let [a, b, c, land] =
                ["Grizzly Bears", "Sol Ring", "Memnite", "Forest"].map(|c| t.battlefield(P0, c));
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Memnite");
            attack_n(t, &[s, a], 1);
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            assert_eq!(outcome(t), [[0, 1, -1, 1], NO]);
            offered_cards(t, (1, 1), &[a, b, c]);
            assert_eq!(
                [a, b, c, land].map(|x| t.on_battlefield(x)),
                [true, false, true, true]
            );
            again(t, s);
            attack_n(t, &[s], 1);
            may(t, false);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            again(t, s);
            for x in [a, c] {
                vanish(t, x);
            }
            attack_n(t, &[s], 1);
            may(t, true);
            assert_eq!(outcome(t), [NO, NO], "nothing to sacrifice");
            t.clear_answers();
            let bears = t.battlefield(P0, "Grizzly Bears");
            again(t, s);
            attack_n(t, &[bears], 0);
        }),
        // "Whenever Venom attacks, you may sacrifice another creature. If you do, draw X cards, then
        // you may put a permanent card with mana value X or less from your hand onto the
        // battlefield, where X is the sacrificed creature's mana value."
        ("Eddie Brock // Venom, Lethal Protector", |t, n| {
            cr!("701.21a", "202.3", "608.2h", "608.2d");
            let v = back_face(t, P0, n);
            let [giant, bears, ring] =
                ["Hill Giant", "Grizzly Bears", "Sol Ring"].map(|c| t.battlefield(P0, c));
            t.battlefield(P1, "Hill Giant");
            let memnite = t.battlefield(P0, "Memnite");
            let hand = [
                "Air Elemental",
                "Inspiration",
                "Glorious Anthem",
                "Giant Spider",
            ]
            .map(|c| t.hand(P0, c));
            let tops = ["Forest", "Shock", "Craw Wurm", "Sol Ring"].map(|c| t.library_top(P0, c));
            attack_n(t, &[v, bears], 1);
            may(t, true);
            t.answer_choose(P0, &[obj(giant)]);
            may(t, true);
            t.answer_choose(P0, &[obj(hand[3])]);
            assert_eq!(outcome(t), [[0, 3, -4, 1], NO]);
            let drawn = [tops[0], tops[3]].map(|x| t.g.current(x));
            offered_cards(t, (1, 1), &[hand[3], hand[2], drawn[0], drawn[1]]);
            assert!(t.on_battlefield(hand[3]) && !t.on_battlefield(giant));
            let spider = t.g.current(hand[3]);
            assert!(!tapped(t, spider) && !t.g.is_attacking(spider));
            again(t, v);
            attack_n(t, &[v], 1);
            may(t, true);
            t.answer_choose(P0, &[obj(bears)]);
            may(t, false);
            assert_eq!(outcome(t), [[0, 2, -2, 1], NO]);
            offered_cards(t, (1, 1), &[bears, spider, memnite]);
            again(t, v);
            attack_n(t, &[v], 1);
            may(t, false);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [5, 0]);
            assert!(t.on_battlefield(ring));
            again(t, v);
            let m = t.battlefield(P0, "Memnite");
            attack_n(t, &[m], 0);
        }),
    ]);
}

#[test]
fn it_enters_or_attacks() {
    cr!("603.6a", "508.1m", "121.1");
    cases(&[
        // "Whenever V'Ger enters or attacks, choose one — • Look at target opponent's hand, then
        // draw a card. • Creatures your opponents control get -1/-0 until your next turn."
        ("V'Ger, the Intruder", |_, n| {
            cr!("700.2b", "115.1d", "611.2c", "611.2a");
            let t = &mut TestGame::new(3);
            let [a, b] = [P1, P2].map(|p| t.battlefield(p, "Grizzly Bears"));
            let mine = t.battlefield(P0, "Grizzly Bears");
            modes(t, &[0]);
            t.answer_targets(P0, &[pl(P2)]);
            let v = enters(t, P0, n, 1);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            assert!(exactly(&target_choices(t, P0)[0], &[pl(P1), pl(P2)]));
            assert_eq!([P1, P2].map(|p| looked_at_hand(t, p)), [false, true]);
            t.clear_answers();
            next_main(t, P0);
            modes(t, &[1]);
            attack_as(t, &[(v, pl(P1)), (mine, pl(P1))], 1);
            assert_eq!(outcome(t), [NO; 3]);
            let late = t.battlefield(P1, "Grizzly Bears");
            let w = [a, b, mine, late, v];
            let low = [(1, 2), (1, 2), (2, 2), (2, 2), (5, 7)];
            assert_eq!(pts(t, w), low);
            again(t, v);
            modes(t, &[0]);
            t.answer_targets(P0, &[pl(P1)]);
            attack_as(t, &[(v, pl(P2))], 1);
            assert_eq!(outcome(t), [D1, NO, NO]);
            assert!(looked_at_hand(t, P1));
            assert_eq!(all_bounds(t), [(1, 1); 2]);
            again(t, mine);
            attack_as(t, &[(mine, pl(P2))], 0);
            enters(t, P0, "Memnite", 0);
            next_main(t, P2);
            t.advance_to(P2, Step::End);
            assert_eq!(pts(t, w), low);
            next_main(t, P0);
            assert_eq!(pts(t, w), [(2, 2), (2, 2), (2, 2), (2, 2), (5, 7)]);
            unasked(t);
        }),
        // "Whenever Yuma enters or attacks, you may sacrifice a land. If you do, draw a card."
        ("Yuma, Proud Protector", |t, n| {
            cr!("701.21a", "608.2c");
            let [a, b, _] = ["Forest", "Swamp", "Sol Ring"].map(|c| t.battlefield(P0, c));
            t.battlefield(P1, "Forest");
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            let old = have_now(t);
            let y = enters(t, P0, n, 1);
            assert_eq!(change(t, &old), [[0, 1, -1, 1], NO]);
            offered_cards(t, (1, 1), &[a, b]);
            set_life(t, P1, 60);
            let bears = enters(t, P0, "Grizzly Bears", 0);
            next_main(t, P0);
            may(t, false);
            attack_n(t, &[y, bears], 1);
            assert_eq!(outcome(t), [NO, NO]);
            again(t, y);
            may(t, true);
            attack_n(t, &[y], 1);
            assert_eq!(outcome(t), [[0, 1, -1, 1], NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
            again(t, y);
            attack_n(t, &[y], 1);
            may(t, true);
            assert_eq!(outcome(t), [NO, NO], "no land");
            t.clear_answers();
            again(t, bears);
            attack_n(t, &[bears], 0);
        }),
    ]);
}

#[test]
fn it_or_another_enters_dies_or_is_turned_face_up() {
    cr!("603.6a", "603.2", "121.1");
    cases(&[
        // "Whenever this creature or another Ally you control enters, you gain 1 life. If this is
        // the second time this ability has resolved this turn, draw a card."
        ("South Pole Voyager", |t, n| {
            cr!("205.3m", "119.3", "608.2c");
            let gain = [1, 0, 0, 0];
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [gain, NO]);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Reckless Cohort", 0);
            assert_eq!(
                doing(t, |t| enters(t, P0, "Reckless Cohort", 1)),
                [[1, 1, -1, 0], NO]
            );
            assert_eq!(
                doing(t, |t| enters(t, P0, "Reckless Cohort", 1)),
                [gain, NO]
            );
            next_main(t, P1);
            assert_eq!(
                doing(t, |t| enters(t, P0, "Reckless Cohort", 1)),
                [gain, NO]
            );
            assert_eq!(
                doing(t, |t| enters(t, P0, "Reckless Cohort", 1)),
                [[1, 1, -1, 0], NO]
            );
            unasked(t);
        }),
        // "Whenever this creature or another artifact you control enters, you may draw a card. If
        // you do, discard a card."
        ("Transplant Theorist", |t, n| {
            cr!("608.2c", "701.9b");
            t.hand(P1, "Forest");
            loots_as_it_enters(t, n);
            loots_as_it_enters(t, "Sol Ring");
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Sol Ring", 0);
            jump(t, P1);
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, "Memnite", 1)), [NO, NO]);
            loots_as_it_enters(t, "Memnite");
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [4, 0]);
        }),
        // "Whenever this creature or another Detective you control enters and whenever a Detective
        // you control is turned face up, you may draw a card. If you do, discard a card."
        ("Projektor Inspector", |t, n| {
            cr!("608.2c", "708.3", "708.8", "205.3m");
            t.hand(P1, "Forest");
            loots_as_it_enters(t, n);
            loots_as_it_enters(t, "Mistway Spy");
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Exit Specialist", 0);
            // One enters face down, then is turned face up (with an ability of its own).
            let d = face_down(t, "Mistway Spy", K::Disguise, 0);
            let b = face_down(t, "Spined Basher", K::Morph, 0);
            let x = face_down(t, "Mistway Spy", K::Disguise, 0);
            give(t, x, P1);
            turn_up(t, P0, b, &["Swamp"; 3], 0);
            t.clear_answers();
            turn_up(t, P0, d, &["Island"; 2], 2);
            let c = t.library_top(P0, "Shock");
            may(t, true);
            t.answer_choose_moved(P0, &[obj(c)]);
            assert_eq!(outcome(t), [LOOT, NO]);
            assert_eq!(t.zone(c), GY);
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, "Mistway Spy", 1)), [NO, NO]);
            jump(t, P1);
            turn_up(t, P1, x, &["Island"; 2], 1);
            assert_eq!(outcome(t), [NO, NO]);
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, "Mistway Spy", 1)), [NO, NO]);
            let e = face_down_for(t, "Mistway Spy");
            turn_up(t, P0, e, &["Island"; 2], 2);
            may(t, false);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [6, 0]);
        }),
        // "Whenever Giott or another Dwarf you control enters and whenever an Equipment you control
        // enters, you may discard a card. If you do, draw a card."
        ("Giott, King of the Dwarves", |t, n| {
            cr!("608.2c", "205.3m", "205.3g");
            t.hand(P1, "Forest");
            let a = t.hand(P0, "Forest");
            for (i, name) in [n, "Dwarven Miner", "Bonesplitter"].into_iter().enumerate() {
                if i == 2 {
                    jump(t, P1);
                }
                let b = t.hand(P0, "Shock");
                may(t, true);
                t.answer_choose(P0, &[obj(b)]);
                assert_eq!(doing(t, |t| enters(t, P0, name, 1)), [LOOT, NO], "{name}");
                assert_eq!((t.zone(b), t.zone(a)), (GY, HAND));
                assert_eq!((last_offered(t).len(), choice_bounds(t)), (2 + i, (1, 1)));
            }
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Bonesplitter", 0);
            enters(t, P1, "Dwarven Miner", 0);
            for name in ["Dwarven Miner", "Bonesplitter"] {
                may(t, false);
                assert_eq!(doing(t, |t| enters(t, P0, name, 1)), [NO, NO]);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [5, 0]);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            may(t, true);
            assert_eq!(doing(t, |t| enters(t, P0, "Bonesplitter", 1)), [NO, NO]);
        }),
        // "Whenever Shadow the Hedgehog or another creature you control with flash or haste dies,
        // draw a card."
        ("Shadow the Hedgehog", |t, n| {
            cr!("603.10a", "700.4");
            let s = t.battlefield(P0, n);
            let [a, b, c, d] = [
                "Pouncing Cheetah",
                "Raging Cougar",
                "Grizzly Bears",
                "Raging Cougar",
            ]
            .map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Raging Cougar");
            let one = [0, 1, -1, 1];
            assert_eq!(doing(t, |t| dying(t, a, 1)), [one, NO]);
            jump(t, P1);
            assert_eq!(doing(t, |t| dying(t, b, 1)), [one, NO]);
            dying(t, c, 0);
            dying(t, foe, 0);
            goes(t, d, Zone::Exile, 0);
            assert_eq!(doing(t, |t| dying(t, s, 1)), [one, NO]);
            unasked(t);
        }),
        // "Whenever this creature or another Wolf or Werewolf you control dies, draw a card."
        ("Wolfkin Outcast // Wedding Crasher", |t, n| {
            cr!("603.10a", "700.4", "205.3m", "702.145f");
            let s = back_face(t, P0, n);
            let [a, b, c, d] = [
                "Wyluli Wolf",
                "Greater Werewolf",
                "Grizzly Bears",
                "Wyluli Wolf",
            ]
            .map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Greater Werewolf");
            let one = [0, 1, -1, 1];
            assert_eq!(doing(t, |t| dying(t, a, 1)), [one, NO]);
            jump(t, P1);
            assert_eq!(doing(t, |t| dying(t, b, 1)), [one, NO]);
            dying(t, c, 0);
            dying(t, foe, 0);
            goes(t, d, Zone::Exile, 0);
            assert_eq!(t.obj_now(s).chars.name, "Wedding Crasher");
            assert_eq!(doing(t, |t| dying(t, s, 1)), [one, NO]);
            unasked(t);
        }),
        // "Whenever this enchantment or another permanent you control is turned face up, scry 1,
        // then draw a card. This ability triggers only once each turn."
        ("True Identity", |t, n| {
            cr!("708.8", "116.2b", "701.22a", "702.168d");
            let me = face_down(t, n, K::Disguise, 0);
            let [a, b, c] = [0, 1, 2].map(|_| face_down(t, "Spined Basher", K::Morph, 0));
            give(t, c, P1);
            let ls = ["Swamp"; 3];
            turn_up(t, P0, a, &ls, 0);
            let go = |t: &mut TestGame| {
                let top = ["Forest", "Shock"].map(|c| t.library_top(P0, c));
                scry_away(t, &[top[1]]);
                assert_eq!(outcome(t), [D1, NO]);
                assert!(at_bottom(t, top[1]) && t.zone(top[0]) == HAND);
            };
            turn_up(t, P0, me, &["Plains"], 1);
            go(t);
            let d = face_down(t, "Spined Basher", K::Morph, 0);
            turn_up(t, P0, d, &ls, 0);
            next_main(t, P1);
            turn_up(t, P1, c, &ls, 0);
            t.g.turn.priority = Some(P0);
            turn_up(t, P0, b, &ls, 1);
            go(t);
            assert_eq!(scries(t), [1, 1]);
            assert!(only_p0_looks(t));
            unasked(t);
        }),
        // "I, II — You may discard a card. If you do, draw a card."
        ("Summon: G.F. Ifrit", |t, n| {
            cr!("714.2b", "714.2c", "608.2c");
            let s = t.battlefield(P0, n);
            t.hand(P1, "Shock");
            let [a, b, c] = ["Forest", "Shock", "Memnite"].map(|c| t.hand(P0, c));
            for (k, x) in [(1, b), (2, a)] {
                if k == 2 {
                    jump(t, P1);
                }
                chapter(t, s, k);
                may(t, true);
                t.answer_choose(P0, &[obj(x)]);
                assert_eq!(outcome(t), [LOOT, NO]);
                assert_eq!((t.zone(x), t.zone(c)), (GY, HAND));
                assert_eq!((last_offered(t).len(), choice_bounds(t)), (3, (1, 1)));
                chapter(t, s, k);
                may(t, false);
                assert_eq!(outcome(t), [NO, NO]);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [4, 0]);
            chapter(t, s, 3);
            assert_eq!(outcome(t), [NO, NO]);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            chapter(t, s, 1);
            may(t, true);
            assert_eq!(outcome(t), [NO, NO]);
            t.clear_answers();
            // I and II at once.
            t.g.objects[s.0 as usize].counters.insert("lore".into(), 0);
            put(t, s, "lore", 2);
            stacked(t, 2, "both chapter abilities");
        }),
    ]);
}

/// A new `name` of P0's enters, and one ability triggers: P0 draws the Shock on top of the
/// library and discards it.
fn loots_as_it_enters(t: &mut TestGame, name: &str) {
    t.hand(P0, "Forest");
    let c = t.library_top(P0, "Shock");
    may(t, true);
    t.answer_choose_moved(P0, &[obj(c)]);
    let hand = t.hand_size(P0);
    assert_eq!(doing(t, |t| enters(t, P0, name, 1)), [LOOT, NO], "{name}");
    assert_eq!(t.zone(c), GY);
    assert_eq!(
        (last_offered(t).len(), choice_bounds(t)),
        (hand + 1, (1, 1))
    );
}

/// A face-down `name` of P0's in P1's turn.
fn face_down_for(t: &mut TestGame, name: &str) -> ObjectId {
    let ap = t.g.turn.active;
    jump(t, P0);
    let e = face_down(t, name, K::Disguise, 0);
    jump(t, ap);
    t.g.turn.priority = Some(P0);
    e
}
