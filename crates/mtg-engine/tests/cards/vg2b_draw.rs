//! verified-gap-2 (chunk B): activated abilities that draw cards, with their riders:
//! discard, sacrifice and tap costs with filters ("a legendary card", "a Bird", "another
//! untapped artifact", "two lands"), "you draw ... and you lose N life", "target player
//! draws", "each player draws", "you and target opponent each draw", "draw a card for
//! each ...", cost reductions, activation conditions ("only if you've discarded a card
//! this turn", "only if an artifact entered ...", the city's blessing, delirium, max
//! speed), and "then discard". Each row checks who drew which cards (with an opponent
//! decoy), what was discarded or sacrificed, every changed life total, and the filter or
//! restriction with a decoy.

use super::vg2b_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Untaps `id` (for a second activation in the same turn).
fn untap(t: &mut TestGame, id: ObjectId) {
    t.g.untap(id);
    t.g.recompute();
}

#[test]
fn vg2b_draw_with_costs() {
    cr!("602.2", "118.3", "121.1", "601.2h");
    let rows: &[Row] = &[
        ("Solitary Cell", || {
            // "{1}, {T}, Discard a legendary card: Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Solitary Cell");
            pay(&mut t, P0, "1");
            let bears = t.hand(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "draw", &[]), "no legendary card");
            let leg = t.hand(P0, "Isamaru, Hound of Konda");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[leg]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, leg, &[leg], &[bears]);
            t.resolve_all();
            assert!(now_in(&t, leg, Zone::Graveyard(P0)), "discarded");
            all_in(&t, &[bears, top[0]], Zone::Hand(P0));
            hands(&t, &[2, 0]);
            assert!(t.obj_now(s).tapped);
        }),
        ("Moriok Replica", || {
            // "{1}{B}, Sacrifice ~: You draw two cards and you lose 2 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Moriok Replica");
            pay(&mut t, P0, "1B");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "sacrificed");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[2, 0]);
            lives(&t, &[18, 20]);
        }),
        ("Infernal Idol", || {
            // "{1}{B}{B}, {T}, Sacrifice ~: You draw two cards and lose 2 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Infernal Idol");
            let l = pay(&mut t, P0, "1BB");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            assert!(all_tapped(&t, &l), "{{1}}{{B}}{{B}} paid");
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "sacrificed");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[2, 0]);
            lives(&t, &[18, 20]);
        }),
        ("Soldevi Sage", || {
            // "{T}, Sacrifice two lands: Draw three cards, then discard one of them."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soldevi Sage");
            let l1 = t.battlefield(P0, "Forest");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Island");
            assert!(refused(&mut t, P0, s, "draw", &[]), "one land");
            let l2 = t.battlefield(P0, "Island");
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            choose(&mut t, P0, &[l1, l2]);
            choose_moved(&mut t, P0, &[top[1]]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, l1, &[l1, l2], &[stone, theirs]);
            all_in(&t, &[l1, l2], Zone::Graveyard(P0));
            t.resolve_all();
            last_offers(&t, &top, &[old]);
            all_in(&t, &[top[0], top[2], old], Zone::Hand(P0));
            assert!(now_in(&t, top[1], Zone::Graveyard(P0)), "the discarded one");
            hands(&t, &[3, 0]);
            yards(&t, &[3, 0]);
        }),
        ("Grabby Giant // That's Mine", || {
            // "{2}{R}, Sacrifice an artifact or land: Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grabby Giant // That's Mine");
            pay(&mut t, P0, "2R");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let stone = t.battlefield(P0, "Mind Stone");
            let forest = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Mind Stone");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[stone]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, stone, &[stone, forest], &[bears, anthem, theirs, s]);
            assert!(now_in(&t, stone, Zone::Graveyard(P0)), "sacrificed");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Seaside Haven", || {
            // "{W}{U}, {T}, Sacrifice a Bird: Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Seaside Haven");
            pay(&mut t, P0, "WU");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Birds of Paradise");
            assert!(refused(&mut t, P0, s, "draw", &[]), "no Bird");
            let bird = t.battlefield(P0, "Birds of Paradise");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[bird]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, bird, &[bird], &[bears, theirs]);
            t.resolve_all();
            assert!(now_in(&t, bird, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Lochmere Serpent", || {
            // "{B}, Sacrifice a Swamp: You gain 1 life and draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lochmere Serpent");
            let island = t.battlefield(P0, "Island");
            let theirs = t.battlefield(P1, "Swamp");
            let swamp = t.battlefield(P0, "Swamp");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[swamp]);
            act(&mut t, P0, s, "gain 1 life", &[]).expect("activating");
            chose_among(&t, swamp, &[swamp], &[island, theirs]);
            t.resolve_all();
            assert!(now_in(&t, swamp, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[21, 20]);
        }),
        ("Intruding Soulrager", || {
            // "{T}, Sacrifice a Room: This creature deals 2 damage to each opponent. Draw
            // a card."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Intruding Soulrager");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Glassworks // Shattered Yard");
            assert!(refused(&mut t, P0, s, "draw", &[]), "no Room");
            let room = t.battlefield(P0, "Glassworks // Shattered Yard");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[room]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, room, &[room], &[anthem, theirs]);
            t.resolve_all();
            assert!(now_in(&t, room, Zone::Graveyard(P0)));
            lives(&t, &[20, 18, 18]);
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0, 0]);
        }),
        ("Network Terminal", || {
            // "{1}, {T}, Tap another untapped artifact you control: Draw a card, then
            // discard a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Network Terminal");
            pay(&mut t, P0, "1");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let tapped = t.battlefield(P0, "Mind Stone");
            t.g.tap(tapped);
            let theirs = t.battlefield(P1, "Mind Stone");
            assert!(refused(&mut t, P0, s, "draw", &[]), "no untapped artifact");
            let stone = t.battlefield(P0, "Mind Stone");
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[stone]);
            choose(&mut t, P0, &[old]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, stone, &[stone], &[bears, tapped, theirs, s]);
            assert!(t.obj_now(stone).tapped);
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            assert!(now_in(&t, old, Zone::Graveyard(P0)), "discarded");
            hands(&t, &[1, 0]);
        }),
        ("Malakir Soothsayer", || {
            // "Cohort — {T}, Tap an untapped Ally you control: You draw a card and you
            // lose 1 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Malakir Soothsayer");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Expedition Envoy");
            assert!(refused(&mut t, P0, s, "draw", &[]), "no other Ally");
            let ally = t.battlefield(P0, "Expedition Envoy");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[ally]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, ally, &[ally], &[bears, theirs]);
            assert!(t.obj_now(ally).tapped && t.obj_now(s).tapped);
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[19, 20]);
        }),
        ("Agency Coroner", || {
            // "{2}{B}, Sacrifice another creature: Draw a card. If the sacrificed creature
            // was suspected, draw two cards instead."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Agency Coroner");
            pay(&mut t, P0, "2B2B");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let plain = t.battlefield(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            choose(&mut t, P0, &[plain]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, plain, &[plain], &[s, stone, theirs]);
            t.resolve_all();
            all_in(&t, &top[..1], Zone::Hand(P0));
            hands(&t, &[1, 0]);
            let sus = t.battlefield(P0, "Hill Giant");
            assert!(mtg_engine::kwa::suspect_detain::suspect(&mut t.g, sus));
            t.g.recompute();
            choose(&mut t, P0, &[sus]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top[1..], Zone::Hand(P0));
            hands(&t, &[3, 0]);
        }),
        ("Ice Cream Kitty", || {
            // "{2}, Sacrifice another creature or token: Draw a card. Activate only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ice Cream Kitty");
            pay(&mut t, P0, "2");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let tok = token(&mut t, P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "draw", &[]),
                "only as a sorcery: not on the opponent's turn"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[tok]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, tok, &[tok, bears], &[s, stone, theirs]);
            t.resolve_all();
            assert!(!t.on_battlefield(tok), "sacrificed");
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Ayara, First of Locthwain", || {
            // "{T}, Sacrifice another black creature: Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ayara, First of Locthwain");
            let green = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Vampire Interloper");
            assert!(
                refused(&mut t, P0, s, "draw", &[]),
                "no other black creature"
            );
            let black = t.battlefield(P0, "Vampire Interloper");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[black]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, black, &[black], &[s, green, theirs]);
            t.resolve_all();
            assert!(now_in(&t, black, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Key to the Side-Door", || {
            // "{1}, {T}, Discard a legendary card with the same name as a legendary
            // permanent you control: Draw two cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Key to the Side-Door");
            pay(&mut t, P0, "1");
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P1, "Tarox Bladewing");
            let other_leg = t.hand(P0, "Tarox Bladewing");
            let bears = t.hand(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            let unmatched = t.hand(P0, "Jugan, the Rising Star");
            assert!(
                refused(&mut t, P0, s, "draw two", &[]),
                "no legendary card named like a legendary permanent of mine"
            );
            let same = t.hand(P0, "Isamaru, Hound of Konda");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            choose(&mut t, P0, &[same]);
            act(&mut t, P0, s, "draw two", &[]).expect("activating");
            chose_among(&t, same, &[same], &[other_leg, bears, unmatched]);
            t.resolve_all();
            assert!(now_in(&t, same, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[5, 0]);
        }),
        ("Ecstatic Awakener // Awoken Demon", || {
            // "{2}{B}, Sacrifice another creature: Draw a card, then transform this
            // creature. Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ecstatic Awakener // Awoken Demon");
            pay(&mut t, P0, "2B");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, bears, &[bears], &[s, stone, theirs]);
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            assert_eq!(
                t.obj_now(s).chars.name.as_str(),
                "Awoken Demon",
                "transformed"
            );
            assert_eq!(t.pt(s), (4, 4));
        }),
        ("Gas Guzzler", || {
            // "Max speed — {B}, Sacrifice another creature or Vehicle: Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gas Guzzler");
            pay(&mut t, P0, "B");
            t.g.players[0].speed = Some(3);
            t.g.recompute();
            assert!(refused(&mut t, P0, s, "draw", &[]), "speed 3");
            t.g.players[0].speed = Some(4);
            t.g.recompute();
            let vehicle = t.battlefield(P0, "Smuggler's Copter");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[vehicle]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, vehicle, &[vehicle, bears], &[s, stone, theirs]);
            t.resolve_all();
            assert!(now_in(&t, vehicle, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Chittering Skitterling", || {
            // "Corrupted — Sacrifice an artifact or creature: Draw a card. Activate only if
            // an opponent has three or more poison counters and only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chittering Skitterling");
            let stone = t.battlefield(P0, "Mind Stone");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Mind Stone");
            set_poison(&mut t, P1, 2);
            assert!(refused(&mut t, P0, s, "draw", &[]), "two poison counters");
            set_poison(&mut t, P1, 3);
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[stone]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, stone, &[stone, bears], &[anthem, land, theirs]);
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            assert!(refused(&mut t, P0, s, "draw", &[]), "once each turn");
        }),
        ("Skullport Merchant", || {
            // "{1}{B}, Sacrifice another creature or a Treasure: Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skullport Merchant");
            pay(&mut t, P0, "1B");
            let treasure = predef(&mut t, P0, "Treasure");
            let food = predef(&mut t, P0, "Food");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = predef(&mut t, P1, "Treasure");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[treasure]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, treasure, &[treasure, bears], &[s, food, theirs]);
            t.resolve_all();
            assert!(!t.on_battlefield(treasure));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Witch's Cauldron", || {
            // "{1}{B}, {T}, Sacrifice a creature: You gain 1 life and draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Witch's Cauldron");
            pay(&mut t, P0, "1B");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, bears, &[bears], &[s, stone, theirs]);
            t.resolve_all();
            assert!(now_in(&t, bears, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[21, 20]);
        }),
        ("Spark Reaper", || {
            // "{3}, Sacrifice a creature or planeswalker: You gain 1 life and draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spark Reaper");
            pay(&mut t, P0, "3");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let pw = t.battlefield(P0, "Ajani Goldmane");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[pw]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, pw, &[pw, s], &[stone, theirs]);
            t.resolve_all();
            assert!(now_in(&t, pw, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[21, 20]);
        }),
        ("Symbiotic Deployment", || {
            // "{1}, Tap two untapped creatures you control: Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Symbiotic Deployment");
            pay(&mut t, P0, "1");
            let a = t.battlefield(P0, "Grizzly Bears");
            let tapped = t.battlefield(P0, "Hill Giant");
            t.g.tap(tapped);
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "draw", &[]), "one untapped creature");
            let b = t.battlefield(P0, "Savannah Lions");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[a, b]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, a, &[a, b], &[tapped, stone, theirs]);
            assert!(t.obj_now(a).tapped && t.obj_now(b).tapped);
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Peregrin Took", || {
            // "Sacrifice three Foods: Draw a card."
            let mut t = TestGame::new(2);
            // (The Foods are made first: Took adds a Food to each token creation.)
            let f1 = predef(&mut t, P0, "Food");
            let f2 = predef(&mut t, P0, "Food");
            let treasure = predef(&mut t, P0, "Treasure");
            let theirs = predef(&mut t, P1, "Food");
            let s = t.battlefield(P0, "Peregrin Took");
            assert!(refused(&mut t, P0, s, "draw", &[]), "two Foods");
            // (With Took out, a token creation adds a Food: two more Foods.)
            let f3 = predef(&mut t, P0, "Food");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[f1, f2, f3]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, f1, &[f1, f2, f3], &[treasure, theirs, s]);
            t.resolve_all();
            assert!(!t.on_battlefield(f1) && !t.on_battlefield(f2) && !t.on_battlefield(f3));
            assert!(t.on_battlefield(treasure) && t.on_battlefield(theirs));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
    ];
    run_rows(rows);
}

/// Whether `id` has an activated ability whose text contains `text`.
fn has_ability(t: &TestGame, id: ObjectId, text: &str) -> bool {
    t.obj_now(id).chars.abilities.iter().any(|a| {
        matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_))
            && a.text.to_lowercase().contains(text)
    })
}
