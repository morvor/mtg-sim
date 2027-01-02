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

#[test]
fn vg2b_draw_with_costs() {
    cr!("602.2", "118.3", "121.1", "601.2h", "602.5d", "702.178a", "702.179e");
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
            ruling!(
                "Lochmere Serpent",
                "a Swamp is a land with the subtype Swamp, not any land that could produce black mana"
            );
            let s = t.battlefield(P0, "Lochmere Serpent");
            let island = t.battlefield(P0, "Island");
            let black = t.battlefield(P0, "Llanowar Wastes");
            let theirs = t.battlefield(P1, "Swamp");
            let bayou = t.battlefield(P0, "Bayou");
            let swamp = t.battlefield(P0, "Swamp");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[swamp]);
            act(&mut t, P0, s, "gain 1 life", &[]).expect("activating");
            chose_among(&t, swamp, &[swamp, bayou], &[island, black, theirs]);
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
            ruling!(
                "Malakir Soothsayer",
                "the other Ally you tap can be one that just came under your control"
            );
            let ally = t.battlefield_sick(P0, "Expedition Envoy");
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
            pay(&mut t, P0, "2B2B");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            chose_among(&t, bears, &[bears, giant], &[s, stone, theirs]);
            // While the first activation waits on the stack, the mana and Hill Giant are
            // there to pay for a second one: "Activate only once each turn".
            choose(&mut t, P0, &[giant]);
            assert!(refused(&mut t, P0, s, "draw", &[]), "once each turn");
            // (They do pay for another Awakener's: the limit is this object's.)
            let s2 = t.battlefield(P0, "Ecstatic Awakener // Awoken Demon");
            choose(&mut t, P0, &[giant]);
            act(&mut t, P0, s2, "draw", &[]).expect("another Awakener");
            assert!(now_in(&t, giant, Zone::Graveyard(P0)));
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[2, 0]);
            for a in [s, s2] {
                assert_eq!(
                    t.obj_now(a).chars.name.as_str(),
                    "Awoken Demon",
                    "transformed"
                );
                assert_eq!(t.pt(a), (4, 4));
            }
        }),
        ("Gas Guzzler", || {
            // "Max speed — {B}, Sacrifice another creature or Vehicle: Draw a card."
            ruling!(
                "Gas Guzzler",
                "A player “has max speed” if their speed is 4."
            );
            ruling!(
                "Gas Guzzler",
                "Each player tracks their speed (or lack thereof) separately."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gas Guzzler");
            pay(&mut t, P0, "B");
            let vehicle = t.battlefield(P0, "Smuggler's Copter");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.g.players[0].speed = Some(3);
            t.g.players[1].speed = Some(4);
            t.g.recompute();
            assert!(
                super::structure_activated_2::lacks(&mut t, s, "draw"),
                "speed 3"
            );
            t.g.players[0].speed = Some(4);
            t.g.recompute();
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
            // (P0's own poison counters don't count: "an opponent has".)
            set_poison(&mut t, P0, 5);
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

#[test]
fn vg2b_draw_targets_and_conditions() {
    cr!("602.2", "121.1", "115.1", "702.57b");
    let rows: &[Row] = &[
        ("Xira Arien", || {
            // "{B}{R}{G}, {T}: Target player draws a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Xira Arien");
            pay(&mut t, P0, "BRG");
            let top = stack(&mut t, P1, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draws a card", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P1));
            hands(&t, &[0, 1]);
        }),
        ("Limestone Golem", || {
            // "{2}, Sacrifice ~: Target player draws a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Limestone Golem");
            pay(&mut t, P0, "2");
            let top = stack(&mut t, P1, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draws a card", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "sacrificed");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P1));
            hands(&t, &[0, 1]);
        }),
        ("Gleaming Splendor", || {
            // "{2}{W}: Two target players each draw a card."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Gleaming Splendor");
            pay(&mut t, P0, "2W");
            let a = stack(&mut t, P1, &["Lightning Bolt"]);
            let b = stack(&mut t, P2, &["Shock"]);
            act(&mut t, P0, s, "two target", &[pl(P1), pl(P2)]).expect("activating");
            t.resolve_all();
            all_in(&t, &a, Zone::Hand(P1));
            all_in(&t, &b, Zone::Hand(P2));
            hands(&t, &[0, 1, 1]);
        }),
        ("Armistice", || {
            // "{3}{W}{W}: You draw a card and target opponent gains 3 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Armistice");
            pay(&mut t, P0, "3WW");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draw", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1], &[P0]);
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[20, 23]);
        }),
        ("Sky Crier", || {
            // "{3}{W}: You and target opponent each draw a card."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Sky Crier");
            pay(&mut t, P0, "3W");
            let mine = stack(&mut t, P0, &["Lightning Bolt"]);
            let theirs = stack(&mut t, P1, &["Shock"]);
            act(&mut t, P0, s, "each draw", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1, P2], &[P0]);
            t.resolve_all();
            all_in(&t, &mine, Zone::Hand(P0));
            all_in(&t, &theirs, Zone::Hand(P1));
            hands(&t, &[1, 1, 0]);
        }),
        ("Loran of the Third Path", || {
            // "{T}: You and target opponent each draw a card."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Loran of the Third Path");
            let mine = stack(&mut t, P0, &["Lightning Bolt"]);
            let theirs = stack(&mut t, P2, &["Shock"]);
            act(&mut t, P0, s, "each draw", &[pl(P2)]).expect("activating");
            offers_pl(&t, P0, &[P1, P2], &[P0]);
            assert!(t.obj_now(s).tapped);
            t.resolve_all();
            all_in(&t, &mine, Zone::Hand(P0));
            all_in(&t, &theirs, Zone::Hand(P2));
            hands(&t, &[1, 0, 1]);
        }),
        ("Temple Bell", || {
            // "{T}: Each player draws a card."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Temple Bell");
            act(&mut t, P0, s, "each player", &[]).expect("activating");
            t.resolve_all();
            hands(&t, &[1, 1, 1]);
            libs(&t, &[29, 29, 29]);
            assert!(t.obj_now(s).tapped);
        }),
        ("Mikokoro, Center of the Sea", || {
            // "{2}, {T}: Each player draws a card."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Mikokoro, Center of the Sea");
            let l = pay(&mut t, P0, "2");
            act(&mut t, P0, s, "each player", &[]).expect("activating");
            assert!(all_tapped(&t, &l) && t.obj_now(s).tapped);
            t.resolve_all();
            hands(&t, &[1, 1, 1]);
            libs(&t, &[29, 29, 29]);
        }),
        ("Faerie Mastermind", || {
            // "{3}{U}: Each player draws a card."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Faerie Mastermind");
            let l = pay(&mut t, P0, "3U");
            act(&mut t, P0, s, "each player", &[]).expect("activating");
            assert!(all_tapped(&t, &l));
            t.resolve_all();
            hands(&t, &[1, 1, 1]);
            libs(&t, &[29, 29, 29]);
        }),
        ("Skyscribing", || {
            // "Forecast — {2}{U}, Reveal ~ from your hand: Each player draws a card.
            // (Activate only during your upkeep and only once each turn.)"
            let mut t = TestGame::new(3);
            let s = t.hand(P0, "Skyscribing");
            pay(&mut t, P0, "2U2U");
            assert!(refused(&mut t, P0, s, "each player", &[]), "main phase");
            t.set_step(P1, Step::Upkeep);
            assert!(
                refused(&mut t, P0, s, "each player", &[]),
                "an opponent's upkeep, not its owner's"
            );
            t.set_step(P0, Step::Upkeep);
            act(&mut t, P0, s, "each player", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, s, Zone::Hand(P0)), "still in hand");
            assert!(revealed(&t, "Skyscribing"), "revealed as it's activated");
            assert!(
                mtg_engine::reveal::is_revealed(&t.g, s),
                "played revealed during the upkeep"
            );
            hands(&t, &[2, 1, 1]);
            assert!(refused(&mut t, P0, s, "each player", &[]), "once each turn");
            t.advance_to_step(Step::Draw);
            assert!(
                !mtg_engine::reveal::is_revealed(&t.g, s),
                "no longer revealed once a step that isn't an upkeep begins"
            );
        }),
        ("Cephalid Coliseum", || {
            // "Threshold — {U}, {T}, Sacrifice ~: Target player draws three cards, then
            // discards three cards. Activate only if there are seven or more cards in your
            // graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cephalid Coliseum");
            pay(&mut t, P0, "U");
            fill_yard(&mut t, P0, 6);
            fill_yard(&mut t, P1, 7);
            assert!(refused(&mut t, P0, s, "three", &[pl(P1)]), "six cards");
            t.graveyard(P0, "Forest");
            let old = t.hand(P1, "Grizzly Bears");
            act(&mut t, P0, s, "three", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            hands(&t, &[0, 1]);
            yards(&t, &[8, 10]);
            libs(&t, &[30, 27]);
            let _ = old;
        }),
        ("Ob Nixilis Reignited", || {
            // "+1: You draw a card and you lose 1 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ob Nixilis Reignited");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draw a card", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[19, 20]);
            assert_eq!(t.counters(s, "loyalty"), 6);
        }),
        ("Vraska, Betrayal's Sting", || {
            // "0: You draw a card and lose 1 life. Proliferate."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vraska, Betrayal's Sting");
            let mine = with_p1p1(&mut t, P0, "Grizzly Bears", 1);
            let skipped = with_p1p1(&mut t, P1, "Grizzly Bears", 1);
            let bare = t.battlefield(P0, "Hill Giant");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[mine, s]);
            act(&mut t, P0, s, "proliferate", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &[mine, s, skipped], &[bare]);
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[19, 20]);
            assert_eq!(t.counters(mine, "+1/+1"), 2);
            assert_eq!(t.counters(skipped, "+1/+1"), 1, "not chosen");
            assert_eq!(t.counters(s, "loyalty"), 7, "0 cost, then proliferated");
        }),
        ("Mordenkainen", || {
            // "+2: Draw two cards, then put a card from your hand on the bottom of your
            // library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mordenkainen");
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            choose(&mut t, P0, &[old]);
            act(&mut t, P0, s, "bottom", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &[old, top[0], top[1]], &[]);
            all_in(&t, &top, Zone::Hand(P0));
            assert_eq!(bottom_n(&t, P0, 1), vec![t.g.current(old)], "on the bottom");
            hands(&t, &[2, 0]);
            assert_eq!(t.counters(s, "loyalty"), 7);
        }),
        ("Dovin, Architect of Law", || {
            // "+1: You gain 2 life and draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dovin, Architect of Law");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "gain 2 life", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[22, 20]);
            assert_eq!(t.counters(s, "loyalty"), 6);
        }),
        ("Sarkhan Unbroken", || {
            // "+1: Draw a card, then add one mana of any color."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sarkhan Unbroken");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            color(&mut t, P0, mtg_engine::mana::ManaType::R);
            act(&mut t, P0, s, "draw a card", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            assert_eq!(pool_str(&t, P0), "R");
            assert_eq!(pool_total(&t, P1), 0);
            assert_eq!(t.counters(s, "loyalty"), 5);
        }),
        ("Tibalt, the Fiend-Blooded", || {
            // "+1: Draw a card, then discard a card at random."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tibalt, the Fiend-Blooded");
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "random", &[]).expect("activating");
            t.resolve_all();
            assert!(entity_choices(&t, P0).is_empty(), "at random: no choice");
            hands(&t, &[1, 0]);
            yards(&t, &[1, 0]);
            let moved = [old, top[0]]
                .iter()
                .filter(|c| now_in(&t, **c, Zone::Graveyard(P0)))
                .count();
            assert_eq!(moved, 1, "one of the two discarded");
            assert_eq!(t.counters(s, "loyalty"), 3);
        }),
        ("Huatli, Radiant Champion", || {
            // "−8: You get an emblem with "Whenever a creature you control enters, you may
            // draw a card.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Huatli, Radiant Champion");
            add_counters(&mut t, s, "loyalty", 5);
            act(&mut t, P0, s, "emblem", &[]).expect("activating");
            t.resolve_all();
            assert!(!t.on_battlefield(s), "no loyalty left");
            hands(&t, &[0, 0]);
            t.enter(P1, "Grizzly Bears");
            t.resolve_all();
            hands(&t, &[0, 0]);
            t.enter(P0, "Mind Stone");
            t.resolve_all();
            hands(&t, &[0, 0]);
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            t.answer_yes(P0, true);
            t.enter(P0, "Grizzly Bears");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            t.answer_yes(P0, false);
            t.enter(P0, "Hill Giant");
            t.resolve_all();
            hands(&t, &[1, 0]);
        }),
        ("River Hoopoe", || {
            // "{3}{G}{U}: You gain 2 life and draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "River Hoopoe");
            let l = pay(&mut t, P0, "3GU");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            assert!(all_tapped(&t, &l));
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[22, 20]);
        }),
        ("Orazca Relic", || {
            // "{T}, Sacrifice ~: You gain 3 life and draw a card. Activate only if you have
            // the city's blessing."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Orazca Relic");
            t.g.players[1].has_citys_blessing = true;
            assert!(refused(&mut t, P0, s, "draw", &[]), "no city's blessing");
            t.g.players[0].has_citys_blessing = true;
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[23, 20]);
        }),
        ("Arch of Orazca", || {
            // "{5}, {T}: Draw a card. Activate only if you have the city's blessing."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Arch of Orazca");
            pay(&mut t, P0, "5");
            t.g.players[1].has_citys_blessing = true;
            assert!(refused(&mut t, P0, s, "draw", &[]), "no city's blessing");
            t.g.players[0].has_citys_blessing = true;
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Gilt-Blade Prowler", || {
            // "{1}, {T}, Pay 1 life: Draw a card. Activate only if you've discarded a card
            // this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gilt-Blade Prowler");
            pay(&mut t, P0, "1");
            assert!(refused(&mut t, P0, s, "draw", &[]), "nothing discarded");
            let theirs = t.hand(P1, "Shock");
            t.g.discard(P1, theirs, None);
            assert!(
                refused(&mut t, P0, s, "draw", &[]),
                "only an opponent discarded"
            );
            let mine = t.hand(P0, "Shock");
            t.g.discard(P0, mine, None);
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[19, 20]);
        }),
        ("Misty Knight, Hero for Hire", || {
            // "{2}, {T}, Discard a card: Draw a card for each card you've discarded this
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Misty Knight, Hero for Hire");
            pay(&mut t, P0, "2");
            let theirs = t.hand(P1, "Shock");
            t.g.discard(P1, theirs, None);
            let earlier = t.hand(P0, "Shock");
            t.g.discard(P0, earlier, None);
            let c = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Opt", "Duress"]);
            choose(&mut t, P0, &[c]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            all_in(&t, &top[..2], Zone::Hand(P0));
            hands(&t, &[2, 0]);
        }),
        ("Fixer, Techno Terror", || {
            // "{T}, Pay 2 life: Draw a card. Activate only if an artifact entered the
            // battlefield under your control this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fixer, Techno Terror");
            assert!(refused(&mut t, P0, s, "draw", &[]), "nothing entered");
            t.enter(P1, "Mind Stone");
            t.enter(P0, "Grizzly Bears");
            t.resolve_all();
            assert!(
                refused(&mut t, P0, s, "draw", &[]),
                "an opponent's artifact and my creature"
            );
            t.enter(P0, "Mind Stone");
            t.resolve_all();
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
            lives(&t, &[18, 20]);
        }),
        ("Raving Visionary", || {
            // "Delirium — {2}{U}, {T}: Draw a card. Activate only if there are four or
            // more card types among cards in your graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Raving Visionary");
            pay(&mut t, P0, "2U");
            for c in ["Lightning Bolt", "Grizzly Bears", "Forest", "Grizzly Bears"] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "four or more", &[]),
                "three card types"
            );
            t.graveyard(P0, "Mind Stone");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "four or more", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Tapestry of the Ages", || {
            // "{2}, {T}: Draw a card. Activate only if you've cast a noncreature spell this
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tapestry of the Ages");
            t.lands(P0, "Forest", 5);
            assert!(refused(&mut t, P0, s, "draw", &[]), "no spell cast");
            let bears = t.hand(P0, "Grizzly Bears");
            t.cast(P0, bears).go();
            t.resolve_all();
            assert!(refused(&mut t, P0, s, "draw", &[]), "a creature spell");
            // An opponent's noncreature spell isn't one "you've cast".
            t.lands(P1, "Mountain", 1);
            let theirs = t.hand(P1, "Shock");
            t.cast(P1, theirs).target(Entity::Player(P0)).go();
            t.resolve_all();
            lives(&t, &[18, 20]);
            assert!(
                refused(&mut t, P0, s, "draw", &[]),
                "only an opponent cast a noncreature spell"
            );
            let gg = t.hand(P0, "Giant Growth");
            t.cast(P0, gg).target(bears).go();
            t.resolve_all();
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Doctor Doom, Unrivaled", || {
            // "{T}: You draw a card and lose 1 life. Then if your library has no cards in
            // it, you win the game."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Doctor Doom, Unrivaled");
            t.g.players[0].library.truncate(2);
            act(&mut t, P0, s, "win", &[]).expect("activating");
            t.resolve_all();
            hands(&t, &[1, 0]);
            lives(&t, &[19, 20]);
            assert!(!t.has_lost(P1), "one card left");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Doctor Doom, Unrivaled");
            t.g.players[0].library.truncate(1);
            act(&mut t, P0, s, "win", &[]).expect("activating");
            t.resolve_all();
            assert!(t.has_lost(P1) && !t.has_lost(P0), "library empty: P0 wins");
        }),
        ("Sea Gate Loremaster", || {
            // "{T}: Draw a card for each Ally you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sea Gate Loremaster");
            t.battlefield(P0, "Expedition Envoy");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Expedition Envoy");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            act(&mut t, P0, s, "ally", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top[..2], Zone::Hand(P0));
            hands(&t, &[2, 0]);
        }),
        ("Riptide Director", || {
            // "{2}{U}{U}, {T}: Draw a card for each Wizard you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Riptide Director");
            pay(&mut t, P0, "2UU");
            t.battlefield(P0, "Prodigal Sorcerer");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Prodigal Sorcerer");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            act(&mut t, P0, s, "wizard", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top[..2], Zone::Hand(P0));
            hands(&t, &[2, 0]);
        }),
        ("Shaman of the Great Hunt", || {
            // "Ferocious — {2}{G/U}{G/U}: Draw a card for each creature you control with
            // power 4 or greater." (Shaman is a 4/2.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shaman of the Great Hunt");
            pay(&mut t, P0, "2GU");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Craw Wurm");
            t.battlefield(P1, "Craw Wurm");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            act(&mut t, P0, s, "power 4", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top[..2], Zone::Hand(P0));
            hands(&t, &[2, 0]);
        }),
        ("Slate of Ancestry", || {
            // "{4}, {T}, Discard your hand: Draw a card for each creature you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Slate of Ancestry");
            pay(&mut t, P0, "4");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Mind Stone");
            t.battlefield(P1, "Craw Wurm");
            let old = in_hand(&mut t, P0, &["Shock", "Duress", "Opt"]);
            let theirs = t.hand(P1, "Shock");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Giant Growth", "Forest"]);
            act(&mut t, P0, s, "discard your hand", &[]).expect("activating");
            all_in(&t, &old, Zone::Graveyard(P0));
            t.resolve_all();
            all_in(&t, &top[..2], Zone::Hand(P0));
            hands(&t, &[2, 1]);
            assert!(now_in(&t, theirs, Zone::Hand(P1)));
        }),
        ("Ring of Renewal", || {
            // "{5}, {T}: Discard a card at random, then draw two cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ring of Renewal");
            pay(&mut t, P0, "5");
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            act(&mut t, P0, s, "random", &[]).expect("activating");
            t.resolve_all();
            assert!(entity_choices(&t, P0).is_empty(), "at random: no choice");
            assert!(now_in(&t, old, Zone::Graveyard(P0)), "discarded first");
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[2, 0]);
        }),
        ("Credit Voucher", || {
            // "{2}, {T}, Sacrifice ~: Shuffle any number of cards from your hand into your
            // library, then draw that many cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Credit Voucher");
            pay(&mut t, P0, "2");
            let h = in_hand(&mut t, P0, &["Grizzly Bears", "Hill Giant", "Shock"]);
            choose(&mut t, P0, &[h[0], h[1]]);
            act(&mut t, P0, s, "shuffle", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &h, &[]);
            assert!(shuffled(&t, P0) && !shuffled(&t, P1));
            assert!(now_in(&t, h[2], Zone::Hand(P0)), "kept");
            hands(&t, &[3, 0]);
            libs(&t, &[30, 30]);
        }),
        ("Doom Whisperer", || {
            // "Pay 2 life: Surveil 2."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Doom Whisperer");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                mtg_engine::decision::Answer::Split(vec![top[1]], vec![top[0]]),
            );
            act(&mut t, P0, s, "surveil", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)));
            assert_eq!(top_n(&t, P0, 1), vec![top[1]]);
            lives(&t, &[18, 20]);
            hands(&t, &[0, 0]);
        }),
    ];
    run_rows(rows);
}
