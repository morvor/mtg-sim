//! verified-gap-2 (chunk E): the remaining activated structures — reveal the top cards and
//! sort them, a named card, cards from outside the game, sacrifice by an opponent, spells
//! with flash, can't be countered, cost reduction for face-down spells, emblems, attaching
//! Equipment, moving counters, and venturing into the dungeon. Each row checks every card's
//! destination, the decoys of each filter and target restriction, durations ("this turn",
//! "the next spell") ending, and each cost and activation restriction.

use super::structure_seed_common::scries;
use super::vg2e_common::*;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vg2e_reveal_and_sort() {
    cr!("602.2", "701.20a", "606.4");
    let rows: &[Row] = &[
        ("Tamiyo, Collector of Tales", || {
            // "+1: Choose a nonland card name, then reveal the top four cards of your library.
            // Put all cards with the chosen name from among them into your hand and the rest
            // into your graveyard." Shock named: both Shocks to hand, the rest of the four
            // to the graveyard, the fifth card stays. Forest can't be named.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tamiyo, Collector of Tales");
            let top = stack(
                &mut t,
                P0,
                &["Shock", "Hill Giant", "Shock", "Forest", "Divination"],
            );
            t.answer(P0, DecisionKind::Name, Answer::Text("Shock".into()));
            run(&mut t, P0, s, "choose a nonland card name", &[]);
            all_in(&t, &[top[0], top[2]], Zone::Hand(P0));
            all_in(&t, &[top[1], top[3]], Zone::Graveyard(P0));
            assert_eq!(t.zone(top[4]), Zone::Library(P0), "only four");
            assert!(revealed(&t, "Hill Giant"), "revealed");
            assert_eq!(t.counters(s, "loyalty"), 6, "+1");
            // A land's name isn't a nonland card name: nothing is named, the Forest too goes
            // to the graveyard.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tamiyo, Collector of Tales");
            let top = stack(&mut t, P0, &["Shock", "Hill Giant", "Forest", "Divination"]);
            t.answer(P0, DecisionKind::Name, Answer::Text("Forest".into()));
            run(&mut t, P0, s, "choose a nonland card name", &[]);
            all_in(&t, &top, Zone::Graveyard(P0));
        }),
        ("Bloodline Shaman", || {
            // "{T}: Choose a creature type. Reveal the top card of your library. If that card
            // is a creature card of the chosen type, put it into your hand. Otherwise, put it
            // into your graveyard." Goblin chosen: a Goblin to hand; a Bear or an instant to
            // the graveyard, and so is a Goblin that isn't a creature card (a Kindred Goblin
            // enchantment).
            for (top, to_hand) in [
                ("Goblin Piker", true),
                ("Grizzly Bears", false),
                ("Shock", false),
                ("Boggart Shenanigans", false),
            ] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Bloodline Shaman");
                let c = stack(&mut t, P0, &[top])[0];
                pick_ctype(&mut t, P0, "Goblin");
                run(&mut t, P0, s, "choose a creature type", &[]);
                assert!(revealed(&t, top), "revealed");
                let want = if to_hand {
                    Zone::Hand(P0)
                } else {
                    Zone::Graveyard(P0)
                };
                assert_eq!(t.zone(c), want, "{top}");
            }
        }),
        ("Call of the Wild", || {
            // "{2}{G}{G}: Reveal the top card of your library. If it's a creature card, put it
            // onto the battlefield. Otherwise, put it into your graveyard."
            for (top, creature) in [("Hill Giant", true), ("Forest", false)] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Call of the Wild");
                pay(&mut t, P0, "2GG");
                let c = stack(&mut t, P0, &[top])[0];
                run(&mut t, P0, s, "reveal the top card", &[]);
                assert!(revealed(&t, top), "revealed");
                let want = if creature {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard(P0)
                };
                assert_eq!(t.zone(c), want, "{top}");
                if creature {
                    assert_eq!(t.obj_now(c).controller, P0);
                }
            }
        }),
        ("Vessel of Nascency", || {
            // "{1}{G}, Sacrifice this enchantment: Reveal the top four cards of your library.
            // You may put an artifact, creature, enchantment, land, or planeswalker card from
            // among them into your hand. Put the rest into your graveyard." All four
            // revealed; a creature and a land are offered, the instant and sorcery aren't;
            // declinable. Another game: an artifact, an enchantment and a planeswalker are
            // offered.
            for take in [true, false] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Vessel of Nascency");
                pay(&mut t, P0, "1G");
                let top = stack(&mut t, P0, &["Shock", "Divination", "Hill Giant", "Forest"]);
                if take {
                    t.answer_yes(P0, true);
                    choose(&mut t, P0, &[top[2]]);
                } else {
                    t.answer_yes(P0, false);
                    choose(&mut t, P0, &[]);
                }
                run(&mut t, P0, s, "reveal the top four", &[]);
                for n in ["Shock", "Divination", "Hill Giant", "Forest"] {
                    assert!(revealed(&t, n), "{n} revealed");
                }
                if take {
                    assert_eq!(t.zone(top[2]), Zone::Hand(P0), "taken");
                    last_offers(&t, &[top[2], top[3]], &[top[0], top[1]]);
                    all_in(&t, &[top[0], top[1], top[3]], Zone::Graveyard(P0));
                } else {
                    all_in(&t, &top, Zone::Graveyard(P0));
                }
                assert!(t.in_graveyard(P0, "Vessel of Nascency"), "sacrificed");
            }
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vessel of Nascency");
            pay(&mut t, P0, "1G");
            let top = stack(
                &mut t,
                P0,
                &["Mind Stone", "Glorious Anthem", "Karn Liberated", "Shock"],
            );
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[top[2]]);
            run(&mut t, P0, s, "reveal the top four", &[]);
            last_offers(&t, &top[..3], &[top[3]]);
            assert_eq!(t.zone(top[2]), Zone::Hand(P0), "taken");
            all_in(&t, &[top[0], top[1], top[3]], Zone::Graveyard(P0));
        }),
        ("Nissa, Nature's Artisan", || {
            // "−4: Reveal the top two cards of your library. Put all land cards from among them
            // onto the battlefield and the rest into your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nissa, Nature's Artisan");
            let top = stack(&mut t, P0, &["Forest", "Shock", "Island"]);
            run(&mut t, P0, s, "reveal the top two", &[]);
            assert!(revealed(&t, "Forest") && revealed(&t, "Shock"), "revealed");
            assert!(!revealed(&t, "Island"), "only two");
            assert_eq!(t.zone(top[0]), Zone::Battlefield, "the land");
            assert_eq!(t.obj_now(top[0]).controller, P0);
            assert_eq!(t.zone(top[1]), Zone::Hand(P0), "the rest");
            assert_eq!(t.zone(top[2]), Zone::Library(P0), "only two");
            assert_eq!(t.counters(s, "loyalty"), 1, "5 − 4");
        }),
        ("Vivien, Arkbow Ranger", || {
            // "−5: You may reveal a creature card you own from outside the game and put it
            // into your hand." A noncreature card outside the game isn't offered; declinable.
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Vivien, Arkbow Ranger", "loyalty", 2);
            let c = t.place_def(P0, card("Hill Giant"), Zone::Outside(P0));
            let other = t.place_def(P0, card("Shock"), Zone::Outside(P0));
            let theirs = t.place_def(P1, card("Grizzly Bears"), Zone::Outside(P1));
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "outside the game", &[]);
            assert!(revealed(&t, "Hill Giant"), "revealed");
            assert_eq!(t.zone(c), Zone::Hand(P0), "into P0's hand");
            chose_among_moved(&t, c, &[c], &[other, theirs]);
            assert_eq!(t.counters(s, "loyalty"), 1, "6 − 5");
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Vivien, Arkbow Ranger", "loyalty", 2);
            let c = t.place_def(P0, card("Hill Giant"), Zone::Outside(P0));
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "outside the game", &[]);
            assert_eq!(t.zone(c), Zone::Outside(P0), "declined");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_sacrifice_flash_and_spells() {
    cr!("602.2", "701.21a", "702.8a", "101.2");
    let rows: &[Row] = &[
        ("Blighted Fen", || {
            // "{4}{B}, {T}, Sacrifice this land: Target opponent sacrifices a creature of
            // their choice." P1 chooses its Bears; P0 isn't an opponent; noncreatures aren't
            // offered to P1.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Blighted Fen");
            pay(&mut t, P0, "4B");
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            t.answer_choose(P1, &[ob(b)]);
            act(&mut t, P0, s, "target opponent sacrifices", &[pl(P1)]).unwrap();
            offers_pl(&t, P0, &[P1], &[P0]);
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Grizzly Bears"), "P1's choice");
            kept(&t, &[g, stone]);
            p_offers(&t, P1, &[b, g], &[stone]);
            assert!(t.in_graveyard(P0, "Blighted Fen"), "sacrificed");
        }),
        ("Emergence Zone", || {
            // "{1}, {T}, Sacrifice this land: You may cast spells this turn as though they
            // had flash." On P1's turn, P0 casts a sorcery; on P1's next turn, it can't.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Emergence Zone");
            pay(&mut t, P0, "1");
            t.set_step(P1, Step::PrecombatMain);
            t.lands(P0, "Island", 3);
            assert!(
                !try_cast(&mut t, P0, "Divination", &[]),
                "a sorcery on P1's turn"
            );
            run(&mut t, P0, s, "as though they had flash", &[]);
            assert!(try_cast(&mut t, P0, "Divination", &[]), "flash");
            t.resolve_all();
            next_turn(&mut t);
            t.set_step(P1, Step::PrecombatMain);
            t.lands(P0, "Island", 3);
            assert!(!try_cast(&mut t, P0, "Divination", &[]), "this turn only");
        }),
        ("Theorist's Proxy", || {
            // "{U}, Sacrifice this creature: The next spell you cast this turn can't be
            // countered." P1's Cancel doesn't counter P0's next spell; it counters the one
            // after, and a spell P0 casts the next turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Theorist's Proxy");
            pay(&mut t, P0, "U");
            run(&mut t, P0, s, "can't be countered", &[]);
            let c = super::vg1b_common::pay(&mut t, P0, "Shock");
            let sp = t.cast(P0, c).target(P1).go();
            let x = super::vg1b_common::pay(&mut t, P1, "Cancel");
            t.cast(P1, x).target(sp).go();
            t.resolve_all();
            assert_eq!(t.life(P1), 18, "the first spell resolved");
            let c = super::vg1b_common::pay(&mut t, P0, "Shock");
            let sp = t.cast(P0, c).target(P1).go();
            let x = super::vg1b_common::pay(&mut t, P1, "Cancel");
            t.cast(P1, x).target(sp).go();
            t.resolve_all();
            assert_eq!(t.life(P1), 18, "the next one is countered");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Theorist's Proxy");
            pay(&mut t, P0, "U");
            run(&mut t, P0, s, "can't be countered", &[]);
            p0_next_main(&mut t);
            let c = super::vg1b_common::pay(&mut t, P0, "Shock");
            let sp = t.cast(P0, c).target(P1).go();
            let x = super::vg1b_common::pay(&mut t, P1, "Cancel");
            t.cast(P1, x).target(sp).go();
            t.resolve_all();
            assert_eq!(t.life(P1), 20, "this turn only");
        }),
        ("Panoptic Projektor", || {
            // "{T}: The next face-down creature spell you cast this turn costs {3} less to
            // cast." A morph cast face down for nothing; a face-up creature spell (Bottle
            // Gnomes, {3}) isn't cheaper; the next face-down spell costs {3} again.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Panoptic Projektor");
            run(&mut t, P0, s, "face-down creature spell", &[]);
            let b = t.hand(P0, "Bottle Gnomes");
            assert!(
                t.cast(P0, b).try_go().is_err(),
                "a face-up spell costs {{3}}"
            );
            t.clear_answers();
            let m = t.hand(P0, "Hystrodon");
            let morph = CastMethod::FaceDown(mtg_engine::keywords::KeywordKind::Morph);
            t.cast(P0, m).method(morph.clone()).go();
            t.resolve_all();
            assert!(t.obj_now(m).face_down, "cast face down for {{0}}");
            let m2 = t.hand(P0, "Hystrodon");
            assert!(
                t.cast(P0, m2).method(morph.clone()).try_go().is_err(),
                "only the next one"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Panoptic Projektor");
            run(&mut t, P0, s, "face-down creature spell", &[]);
            p0_next_main(&mut t);
            let m = t.hand(P0, "Hystrodon");
            assert!(
                t.cast(P0, m).method(morph).try_go().is_err(),
                "this turn only"
            );
        }),
        ("Narset Transcendent", || {
            // "−9: You get an emblem with "Your opponents can't cast noncreature spells.""
            // P1 can't cast Shock but can cast a creature spell; P0 can cast Shock.
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Narset Transcendent", "loyalty", 3);
            run(&mut t, P0, s, "you get an emblem", &[]);
            assert!(!t.on_battlefield(s), "0 loyalty");
            t.set_step(P1, Step::PrecombatMain);
            t.lands(P1, "Mountain", 1);
            assert!(!try_cast(&mut t, P1, "Shock", &[pl(P0)]), "noncreature");
            t.lands(P1, "Forest", 2);
            assert!(
                try_cast(&mut t, P1, "Grizzly Bears", &[]),
                "a creature spell"
            );
            t.resolve_all();
            t.lands(P0, "Mountain", 1);
            assert!(
                try_cast(&mut t, P0, "Shock", &[pl(P1)]),
                "P0 isn't an opponent"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_attach_move_and_venture() {
    cr!("602.2", "701.3a", "122.5", "701.49a", "309.4");
    let rows: &[Row] = &[
        ("Kazuul's Toll Collector", || {
            // "{0}: Attach target Equipment you control to this creature. Activate only as a
            // sorcery." Moved from the Bears; P1's Equipment and P0's other artifact aren't
            // offered; refused on P1's turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kazuul's Toll Collector");
            let e = t.battlefield(P0, "Bonesplitter");
            let b = t.battlefield(P0, "Grizzly Bears");
            attach(&mut t, e, b);
            let theirs = t.battlefield(P1, "Short Sword");
            let stone = t.battlefield(P0, "Mind Stone");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "attach target equipment", &[ob(e)]),
                "sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            act(&mut t, P0, s, "attach target equipment", &[ob(e)]).unwrap();
            offers(&t, P0, &[e], &[theirs, stone]);
            t.resolve_all();
            assert_eq!(t.obj_now(e).attached_to, Some(ob(s)), "attached");
            assert_eq!(t.pt(s), (5, 2), "+2/+0");
            assert_eq!(t.pt(b), (2, 2), "no longer on the Bears");
        }),
        ("Rikku, Resourceful Guardian", || {
            // "Steal — {1}, {T}: Move a counter from target creature an opponent controls onto
            // target creature you control. Activate only as a sorcery." One +1/+1 counter
            // moves; the first target can't be P0's, the second can't be P1's; neither can
            // be a noncreature.
            ruling!(
                "Rikku, Resourceful Guardian",
                "To move a counter from one permanent to another, the counter is removed from the first permanent and put on the second."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rikku, Resourceful Guardian");
            pay(&mut t, P0, "1");
            let from = with_counters(&mut t, P1, "Hill Giant", "+1/+1", 2);
            let other = t.battlefield(P1, "Grizzly Bears");
            let to = t.battlefield(P0, "Grizzly Bears");
            let their_stone = with_counters(&mut t, P1, "Mind Stone", "+1/+1", 1);
            let my_stone = t.battlefield(P0, "Mind Stone");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "move a counter", &[ob(from), ob(to)]),
                "sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            act(&mut t, P0, s, "move a counter", &[ob(from), ob(to)]).unwrap();
            let asks = target_choices(&t, P0);
            assert!(asks[0].contains(&ob(from)) && asks[0].contains(&ob(other)));
            assert!(
                !asks[0].contains(&ob(to)) && !asks[0].contains(&ob(s)),
                "opponent's"
            );
            assert!(asks[1].contains(&ob(to)) && asks[1].contains(&ob(s)));
            assert!(!asks[1].contains(&ob(other)), "you control");
            assert!(!asks[0].contains(&ob(their_stone)), "a creature");
            assert!(!asks[1].contains(&ob(my_stone)), "a creature");
            t.resolve_all();
            assert_eq!((p1(&t, from), p1(&t, to)), (1, 1), "one counter moved");
        }),
        ("Dungeon Map", || {
            // "{3}, {T}: Venture into the dungeon. Activate only as a sorcery." (Fifty Feet of
            // Rope's last ability: the same structure.) Lost Mine of Phandelver comes from
            // outside the game into the command zone, the marker in its first room, whose
            // ability (scry 1) triggers.
            ruling!(
                "Dungeon Map",
                "Moving into a dungeon room will cause its room ability to trigger."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dungeon Map");
            pay(&mut t, P0, "3");
            let d = t.custom(
                P0,
                (*card("Lost Mine of Phandelver")).clone(),
                Zone::Outside(P0),
            );
            t.set_step(P1, Step::PrecombatMain);
            assert!(refused(&mut t, P0, s, "venture", &[]), "only as a sorcery");
            t.set_step(P0, Step::PrecombatMain);
            run(&mut t, P0, s, "venture", &[]);
            assert_eq!(t.zone(d), Zone::Command, "the dungeon");
            assert_eq!(
                t.g.player(P0).venture.map(|v| v.1),
                Some(0),
                "the first room"
            );
            assert_eq!(scries(&t), vec![1], "Cave Entrance: scry 1");
        }),
        ("Secret Door", || {
            // "{4}{U}: Venture into the dungeon. Activate only as a sorcery." Twice: the first
            // room, then the room P0 chooses next (Mine Tunnels: a Treasure).
            ruling!(
                "Secret Door",
                "To venture into the dungeon, a player moves their venture marker into the next room of the dungeon they are currently in."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Secret Door");
            pay(&mut t, P0, "4U4U");
            t.custom(
                P0,
                (*card("Lost Mine of Phandelver")).clone(),
                Zone::Outside(P0),
            );
            run(&mut t, P0, s, "venture", &[]);
            assert_eq!(t.g.player(P0).venture.map(|v| v.1), Some(0));
            option(&mut t, P0, 1);
            run(&mut t, P0, s, "venture", &[]);
            assert_eq!(t.g.player(P0).venture.map(|v| v.1), Some(2), "Mine Tunnels");
            let tr = toks(&t, P0);
            assert_eq!(tr.len(), 1, "one token");
            is_tok(&t, P0, tr[0], &TREASURE);
            pay(&mut t, P0, "4U");
            t.set_step(P1, Step::PrecombatMain);
            assert!(refused(&mut t, P0, s, "venture", &[]), "only as a sorcery");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_prepared_and_face_up() {
    cr!("602.2", "722.3a", "708.8");
    let rows: &[Row] = &[
        ("Hexhaven Dueling Arena", || {
            // "{2}, {T}: Target creature that attacked this turn becomes prepared. Activate
            // only as a sorcery." The Emeritus attacked: prepared. A creature that didn't
            // attack isn't offered; refused in combat; the next turn, refused for it.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hexhaven Dueling Arena");
            pay(&mut t, P0, "2");
            let e = t.battlefield(P0, "Emeritus of Woe // Demonic Tutor");
            let home = t.battlefield(P0, "Emeritus of Woe // Demonic Tutor");
            attacking(&mut t, &[e]);
            assert!(
                refused(&mut t, P0, s, "attacked this turn", &[ob(e)]),
                "only as a sorcery"
            );
            fight_out(&mut t);
            t.advance_to(P0, Step::PostcombatMain);
            act(&mut t, P0, s, "attacked this turn", &[ob(e)]).unwrap();
            offers(&t, P0, &[e], &[home]);
            t.resolve_all();
            assert!(t.obj_now(e).prepared.is_some(), "prepared");
            assert!(t.obj_now(home).prepared.is_none());
            p0_next_main(&mut t);
            pay(&mut t, P0, "2");
            assert!(
                refused(&mut t, P0, s, "attacked this turn", &[ob(e)]),
                "not this turn"
            );
        }),
        ("Codie, Ravenous Codex", || {
            // "{W}{U}{B}{R}{G}, {T}: Each creature you control becomes prepared." P0's two
            // Emeriti; not P1's.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Codie, Ravenous Codex");
            pay(&mut t, P0, "WUBRG");
            let e1 = t.battlefield(P0, "Emeritus of Woe // Demonic Tutor");
            let e2 = t.battlefield(P0, "Emeritus of Woe // Demonic Tutor");
            let theirs = t.battlefield(P1, "Emeritus of Woe // Demonic Tutor");
            run(&mut t, P0, s, "becomes prepared", &[]);
            assert!(t.obj_now(e1).prepared.is_some() && t.obj_now(e2).prepared.is_some());
            assert!(t.obj_now(theirs).prepared.is_none(), "only P0's");
        }),
        ("Kaust, Eyes of the Glade", || {
            // "{T}: Turn target face-down attacking creature you control face up." A manifested
            // Hill Giant attacking turns face up; a face-down creature not attacking and a
            // face-up attacker aren't offered.
            use mtg_engine::kwa::manifest::{put_face_down, MANIFESTED};
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kaust, Eyes of the Glade");
            let c = t.hand(P0, "Hill Giant");
            let fd = put_face_down(&mut t.g, c, P0, MANIFESTED, None).unwrap();
            let c2 = t.hand(P0, "Craw Wurm");
            let home = put_face_down(&mut t.g, c2, P0, MANIFESTED, None).unwrap();
            for id in [fd, home] {
                t.g.objects[id.0 as usize].summoning_sick = false;
            }
            t.g.recompute();
            let b = t.battlefield(P0, "Grizzly Bears");
            attacking(&mut t, &[fd, b]);
            act(&mut t, P0, s, "face up", &[ob(fd)]).unwrap();
            offers(&t, P0, &[fd], &[home, b]);
            t.resolve_all();
            assert!(!t.obj_now(fd).face_down, "face up");
            assert_eq!(t.obj_now(fd).chars.name, "Hill Giant");
            assert_eq!(t.pt(fd), (3, 3));
            assert!(t.obj_now(home).face_down);
            // On P1's turn, P1's face-down attacker isn't P0's to target.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kaust, Eyes of the Glade");
            let c = t.hand(P1, "Hill Giant");
            let fd = put_face_down(&mut t.g, c, P1, MANIFESTED, None).unwrap();
            t.g.objects[fd.0 as usize].summoning_sick = false;
            t.g.recompute();
            attacking_p1(&mut t, &[fd]);
            assert!(t.g.is_attacking(fd));
            assert!(refused(&mut t, P0, s, "face up", &[ob(fd)]), "not P0's");
        }),
    ];
    run_rows(rows);
}
