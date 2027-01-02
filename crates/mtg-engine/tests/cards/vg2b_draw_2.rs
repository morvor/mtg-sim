//! verified-gap-2 (chunk B): activated abilities that draw cards, with their riders
//! (continued from `vg2b_draw.rs`): energy and life costs, "then discard", snow mana, max
//! speed, amass, cost reductions counting legendary creatures, basic land types, modified
//! creatures and Towns, "look at ... draw at the next upkeep", scry or surveil then draw,
//! and "attacked with two or more creatures". Each row checks who drew which cards, what
//! was discarded, the cost, and the restriction with a decoy.

use super::vg2b_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vg2b_draw_riders() {
    cr!("602.2", "121.1", "701.9a", "601.2f", "107.4h", "701.47a", "702.178a");
    let rows: &[Row] = &[
        ("Sphinx of the Revelation", || {
            // "{W}{U}{U}, {T}, Pay X {E}: Draw X cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sphinx of the Revelation");
            pay(&mut t, P0, "WUU");
            set_energy(&mut t, P0, 5);
            set_energy(&mut t, P1, 9);
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt", "Duress"]);
            x_is(&mut t, P0, 3);
            act(&mut t, P0, s, "draw x", &[]).expect("activating");
            assert_eq!(energy(&t, P0), 2, "paid three energy");
            assert_eq!(energy(&t, P1), 9);
            t.resolve_all();
            all_in(&t, &top[..3], Zone::Hand(P0));
            hands(&t, &[3, 0]);
        }),
        ("Era of Innovation", || {
            // "Pay six {E}, Sacrifice ~: Draw three cards."
            ruling!(
                "Era of Innovation",
                "To pay one or more {E}, you lose that many energy counters. You can't pay more energy counters than you have."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Era of Innovation");
            set_energy(&mut t, P0, 5);
            set_energy(&mut t, P1, 9);
            assert!(refused(&mut t, P0, s, "draw three", &[]), "five energy");
            set_energy(&mut t, P0, 7);
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt", "Duress"]);
            act(&mut t, P0, s, "draw three", &[]).expect("activating");
            assert_eq!(energy(&t, P0), 1);
            assert_eq!(energy(&t, P1), 9);
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            t.resolve_all();
            all_in(&t, &top[..3], Zone::Hand(P0));
            hands(&t, &[3, 0]);
        }),
        ("Tempest Harvester", || {
            // "{T}, Pay {E}: Draw a card, then discard a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tempest Harvester");
            set_energy(&mut t, P1, 3);
            assert!(refused(&mut t, P0, s, "draw", &[]), "no energy");
            set_energy(&mut t, P0, 1);
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[old]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            assert_eq!(energy(&t, P0), 0);
            t.resolve_all();
            last_offers(&t, &[old, top[0]], &[]);
            assert!(now_in(&t, old, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Flying Drone", || {
            // "{1}{U}, {T}: Draw a card, then discard a card. This ability costs {1}{U} less
            // to activate if another creature with flying entered the battlefield under
            // your control this turn."
            let mut t = TestGame::new(2);
            // The Drone, a creature with flying, entered this turn itself (and may tap, as
            // though it had haste): not "another creature with flying".
            let s = t.enter(P0, "Flying Drone");
            t.resolve_all();
            t.g.objects[s.0 as usize].summoning_sick = false;
            pay(&mut t, P0, "U");
            assert!(refused(&mut t, P0, s, "draw", &[]), "{{1}}{{U}} with {{U}}");
            t.enter(P1, "Wind Drake");
            t.enter(P0, "Grizzly Bears");
            t.resolve_all();
            assert!(
                refused(&mut t, P0, s, "draw", &[]),
                "an opponent's flier and my nonflier"
            );
            t.enter(P0, "Wind Drake");
            t.resolve_all();
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[old]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            assert_eq!(untapped(&t, P0, "Island"), 1, "free");
            t.resolve_all();
            assert!(now_in(&t, old, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Unfulfilled Desires", || {
            // "{1}, Pay 1 life: Draw a card, then discard a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Unfulfilled Desires");
            pay(&mut t, P0, "1");
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose_moved(&mut t, P0, &[top[0]]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &[old, top[0]], &[]);
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)), "the drawn card");
            assert!(now_in(&t, old, Zone::Hand(P0)));
            hands(&t, &[1, 0]);
            lives(&t, &[19, 20]);
        }),
        ("Hapless Researcher", || {
            // "Sacrifice ~: Draw a card, then discard a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hapless Researcher");
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[old]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "sacrificed");
            t.resolve_all();
            assert!(now_in(&t, old, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Pilfering Hawk", || {
            // "{S}, {T}: Draw a card, then discard a card."
            ruling!(
                "Pilfering Hawk",
                "It represents a cost that can be paid by one mana that was produced by a snow source."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pilfering Hawk");
            let island = t.battlefield(P0, "Island");
            assert!(refused(&mut t, P0, s, "draw", &[]), "no snow mana");
            let snow = t.battlefield(P0, "Snow-Covered Island");
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[old]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            assert!(t.obj_now(snow).tapped && !t.obj_now(island).tapped);
            t.resolve_all();
            assert!(now_in(&t, old, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Starting Column", || {
            // "Max speed — {T}, Sacrifice ~: Draw two cards, then discard a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Starting Column");
            t.g.players[0].speed = Some(3);
            t.g.players[1].speed = Some(4);
            assert!(
                super::structure_activated_2::lacks(&mut t, s, "draw two"),
                "speed 3"
            );
            t.g.players[0].speed = Some(4);
            let old = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            choose(&mut t, P0, &[old]);
            act(&mut t, P0, s, "draw two", &[]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            t.resolve_all();
            assert!(now_in(&t, old, Zone::Graveyard(P0)));
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[2, 0]);
        }),
        ("Avishkar Raceway", || {
            // "Max speed — {3}, {T}, Discard a card: Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Avishkar Raceway");
            pay(&mut t, P0, "3");
            let old = t.hand(P0, "Grizzly Bears");
            t.g.players[0].speed = Some(3);
            t.g.players[1].speed = Some(4);
            assert!(
                super::structure_activated_2::lacks(&mut t, s, "discard a card"),
                "speed 3"
            );
            t.g.players[0].speed = Some(4);
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            choose(&mut t, P0, &[old]);
            act(&mut t, P0, s, "discard a card", &[]).expect("activating");
            assert!(now_in(&t, old, Zone::Graveyard(P0)));
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Moria Scavenger", || {
            // "{T}, Discard a card: Draw a card. If the discarded card was a creature card,
            // amass Orcs 1."
            ruling!(
                "Moria Scavenger",
                "To amass Orcs N, if you don't control an Army creature, create a 0/0 black Orc Army creature token."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Moria Scavenger");
            let bolt = t.hand(P0, "Shock");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Opt"]);
            choose(&mut t, P0, &[bolt]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, bolt, Zone::Graveyard(P0)));
            all_in(&t, &top[..1], Zone::Hand(P0));
            assert!(
                t.named_on_battlefield("Orc Army").is_empty(),
                "not a creature card"
            );
            t.g.untap(s);
            let bears = t.hand(P0, "Grizzly Bears");
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top[1..], Zone::Hand(P0));
            let army: Vec<_> =
                t.g.battlefield
                    .iter()
                    .copied()
                    .filter(|o| t.g.obj(*o).chars.has_subtype("Army"))
                    .collect();
            assert_eq!(army.len(), 1, "an Orc Army");
            assert!(t.obj_now(army[0]).chars.has_subtype("Orc"));
            assert_eq!(t.obj_now(army[0]).controller, P0);
            assert_eq!(t.pt(army[0]), (1, 1));
            hands(&t, &[2, 0]);
        }),
        ("Vohar, Vodalian Desecrator", || {
            // "{T}: Draw a card, then discard a card. If you discarded an instant or
            // sorcery card this way, each opponent loses 1 life and you gain 1 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Vohar, Vodalian Desecrator");
            let bears = t.hand(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Forest", "Lightning Bolt"]);
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "draw a card", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, bears, Zone::Graveyard(P0)));
            lives(&t, &[20, 20, 20]);
            t.g.untap(s);
            choose_moved(&mut t, P0, &[top[1]]);
            act(&mut t, P0, s, "draw a card", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, top[1], Zone::Graveyard(P0)));
            assert!(now_in(&t, top[0], Zone::Hand(P0)));
            lives(&t, &[21, 19, 19]);
            hands(&t, &[1, 0, 0]);
        }),
        ("Lumengrid Augur", || {
            // "{1}, {T}: Target player draws a card, then discards a card. If that player
            // discards an artifact card this way, untap ~."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lumengrid Augur");
            pay(&mut t, P0, "1");
            t.lands(P0, "Wastes", 1);
            let theirs = t.hand(P1, "Grizzly Bears");
            let top = stack(&mut t, P1, &["Mind Stone", "Shock"]);
            let mine = t.hand(P0, "Ornithopter");
            choose_moved(&mut t, P1, &[top[0]]);
            act(&mut t, P0, s, "untap", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            assert!(
                now_in(&t, top[0], Zone::Graveyard(P1)),
                "P1 discards the artifact"
            );
            assert!(!t.obj_now(s).tapped, "untapped");
            assert!(now_in(&t, mine, Zone::Hand(P0)));
            choose(&mut t, P1, &[theirs]);
            act(&mut t, P0, s, "untap", &[pl(P1)]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, theirs, Zone::Graveyard(P1)));
            assert!(t.obj_now(s).tapped, "a creature card: stays tapped");
            hands(&t, &[1, 1]);
            yards(&t, &[0, 2]);
        }),
        ("Conjurer's Bauble", || {
            // "{T}, Sacrifice ~: Put up to one target card from your graveyard on the
            // bottom of your library. Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Conjurer's Bauble");
            let g = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Shock");
            let top = stack(&mut t, P0, &["Opt"]);
            act(&mut t, P0, s, "bottom", &[ob(g)]).expect("activating");
            offers(&t, P0, &[g], &[theirs]);
            t.resolve_all();
            assert_eq!(bottom_n(&t, P0, 1), vec![t.g.current(g)], "on the bottom");
            all_in(&t, &top, Zone::Hand(P0));
            assert!(now_in(&t, theirs, Zone::Graveyard(P1)));
            hands(&t, &[1, 0]);
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
        }),
        ("Mishra's Bauble", || {
            // "{T}, Sacrifice ~: Look at the top card of target player's library. Draw a
            // card at the beginning of the next turn's upkeep."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mishra's Bauble");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "look", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            hands(&t, &[0, 0]);
            libs(&t, &[31, 30]);
            next_turn(&mut t);
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Found Footage", || {
            // "{2}, Sacrifice ~: Surveil 2, then draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Found Footage");
            pay(&mut t, P0, "2");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                mtg_engine::decision::Answer::Split(vec![top[1]], vec![top[0]]),
            );
            act(&mut t, P0, s, "surveil", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)), "surveilled away");
            assert!(now_in(&t, top[1], Zone::Hand(P0)), "then drawn");
            assert_eq!(top_n(&t, P0, 1), vec![top[2]]);
            hands(&t, &[1, 0]);
        }),
        ("Mirror of Galadriel", || {
            // "{5}, {T}: Scry 1, then draw a card. This ability costs {1} less to activate
            // for each legendary creature you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mirror of Galadriel");
            let l = t.lands(P0, "Wastes", 4);
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P0, "Tarox Bladewing");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Jugan, the Rising Star");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            t.answer(
                P0,
                DecisionKind::Scry,
                mtg_engine::decision::Answer::Split(vec![], vec![top[0]]),
            );
            act(&mut t, P0, s, "scry", &[]).expect("activating");
            let n = l.iter().filter(|x| t.obj_now(**x).tapped).count();
            assert_eq!(n, 3, "{{5}} less {{2}}");
            t.resolve_all();
            assert_eq!(bottom_n(&t, P0, 1), vec![top[0]], "scried to the bottom");
            assert!(now_in(&t, top[1], Zone::Hand(P0)), "then drawn");
            hands(&t, &[1, 0]);
        }),
        ("Jodah's Codex", || {
            // "Domain — {5}, {T}: Draw a card. This ability costs {1} less to activate for
            // each basic land type among lands you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Jodah's Codex");
            let mut l = t.lands(P0, "Wastes", 2);
            l.push(t.battlefield(P0, "Plains"));
            l.push(t.battlefield(P0, "Island"));
            l.push(t.battlefield(P0, "Island"));
            t.battlefield(P1, "Swamp");
            t.battlefield(P1, "Mountain");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            let n = l.iter().filter(|x| t.obj_now(**x).tapped).count();
            assert_eq!(n, 3, "two basic land types: {{3}}");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Towashi Guide-Bot", || {
            // "{4}, {T}: Draw a card. This ability costs {1} less to activate for each
            // modified creature you control."
            ruling!(
                "Towashi Guide-Bot",
                "A creature that is equipped is considered modified no matter who controls the Equipment"
            );
            ruling!(
                "Towashi Guide-Bot",
                "An Aura controlled by an opponent does not cause a creature you control to be modified."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Towashi Guide-Bot");
            let l = t.lands(P0, "Wastes", 4);
            with_p1p1(&mut t, P0, "Grizzly Bears", 1);
            let lions = t.battlefield(P0, "Savannah Lions");
            let sword = t.battlefield(P1, "Short Sword");
            attach(&mut t, sword, lions);
            let giant = t.battlefield(P0, "Hill Giant");
            let aura = t.battlefield(P1, "Holy Strength");
            attach(&mut t, aura, giant);
            with_p1p1(&mut t, P1, "Grizzly Bears", 1);
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            let n = l.iter().filter(|x| t.obj_now(**x).tapped).count();
            assert_eq!(n, 2, "two modified creatures: {{2}}");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Qiqirn Merchant", || {
            // "{7}, {T}, Sacrifice ~: Draw three cards. This ability costs {1} less to
            // activate for each Town you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Qiqirn Merchant");
            let mut l = t.lands(P0, "Adventurer's Inn", 2);
            l.extend(t.lands(P0, "Wastes", 4));
            t.battlefield(P1, "Adventurer's Inn");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt", "Duress"]);
            act(&mut t, P0, s, "three", &[]).expect("activating");
            let n = l.iter().filter(|x| t.obj_now(**x).tapped).count();
            assert_eq!(n, 5, "two Towns: {{5}}");
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            t.resolve_all();
            all_in(&t, &top[..3], Zone::Hand(P0));
            hands(&t, &[3, 0]);
        }),
        ("Minas Tirith", || {
            // "{1}{W}, {T}: Draw a card. Activate only if you attacked with two or more
            // creatures this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Minas Tirith");
            pay(&mut t, P0, "1W");
            let a = t.battlefield(P0, "Grizzly Bears");
            attacking(&mut t, &[a]);
            assert!(refused(&mut t, P0, s, "draw", &[]), "one attacker");
            // An opponent attacking with two creatures isn't "you attacked".
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Minas Tirith");
            pay(&mut t, P0, "1W");
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Savannah Lions");
            p0_blocks(&mut t, &[x, y], &[]);
            assert!(
                t.obj_now(x).tapped && t.obj_now(y).tapped,
                "P1 attacked with both"
            );
            assert!(
                refused(&mut t, P0, s, "draw", &[]),
                "only an opponent attacked with two creatures"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Minas Tirith");
            pay(&mut t, P0, "1W");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Savannah Lions");
            assert!(refused(&mut t, P0, s, "draw", &[]), "no attack yet");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            attacking(&mut t, &[a, b]);
            act(&mut t, P0, s, "draw", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
        ("Stiltzkin, Moogle Merchant", || {
            // "{2}, {T}: Target opponent gains control of another target permanent you
            // control. If they do, you draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stiltzkin, Moogle Merchant");
            pay(&mut t, P0, "2");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "gains control", &[pl(P1), ob(bears)]).expect("activating");
            let ch = target_choices(&t, P0);
            assert!(
                ch.iter()
                    .any(|c| c.contains(&pl(P1)) && !c.contains(&pl(P0))),
                "target opponent"
            );
            offers(&t, P0, &[bears], &[s, theirs]);
            t.resolve_all();
            assert_eq!(t.obj_now(bears).controller, P1);
            assert_eq!(t.obj_now(theirs).controller, P1);
            all_in(&t, &top, Zone::Hand(P0));
            hands(&t, &[1, 0]);
        }),
    ];
    run_rows(rows);
}
