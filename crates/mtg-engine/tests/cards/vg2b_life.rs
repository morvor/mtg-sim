//! verified-gap-2 (chunk B): activated abilities that gain or lose life: "you gain N
//! life", "target player gains", "target player/opponent loses N life (and you gain N
//! life)", "each opponent loses ... you gain life equal to the life lost this way", "each
//! player loses N life for each <kind> they control / on the battlefield", life equal to
//! a sacrificed permanent's mana value, toughness or power, "three times X", your speed,
//! "for each card in your hand", coin flips; with sacrifice, tap, discard and reveal
//! costs, cost reductions and activation conditions ("only if you control a Liliana
//! planeswalker", "two or more black permanents", "only during your upkeep", boast,
//! "target opponent who has more life than you"). Each row checks every player's life
//! total (with an opponent or a third player as a decoy) and each filter with a decoy.

use super::vg2b_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2b_life_each_opponent() {
    cr!("602.2", "119.3", "119.4");
    let rows: &[Row] = &[
        ("Dimension X Pizzasaur", || {
            // "{2}, {T}, Sacrifice ~: You gain 3 life and each opponent loses 3 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Dimension X Pizzasaur");
            pay(&mut t, P0, "2");
            act(&mut t, P0, s, "gain 3", &[]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            t.resolve_all();
            lives(&t, &[23, 17, 17]);
        }),
        ("Archers' Parapet", || {
            // "{1}{B}, {T}: Each opponent loses 1 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Archers' Parapet");
            let l = pay(&mut t, P0, "1B");
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            assert!(all_tapped(&t, &l) && t.obj_now(s).tapped);
            t.resolve_all();
            lives(&t, &[20, 19, 19]);
        }),
        ("Engine Rat", || {
            // "{5}{B}: Each opponent loses 2 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Engine Rat");
            let l = pay(&mut t, P0, "5B");
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            assert!(all_tapped(&t, &l));
            t.resolve_all();
            lives(&t, &[20, 18, 18]);
        }),
        ("Underworld Coinsmith", || {
            // "{W}{B}, Pay 1 life: Each opponent loses 1 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Underworld Coinsmith");
            pay(&mut t, P0, "WB");
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            lives(&t, &[19, 20, 20]);
            t.resolve_all();
            lives(&t, &[19, 19, 19]);
        }),
        ("Spiteflame Witch", || {
            // "{B}{R}: Each player loses 1 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Spiteflame Witch");
            pay(&mut t, P0, "BR");
            act(&mut t, P0, s, "each player", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[19, 19, 19]);
        }),
        ("Stern Judge", || {
            // "{T}: Each player loses 1 life for each Swamp they control."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Stern Judge");
            t.battlefield(P0, "Swamp");
            t.battlefield(P0, "Island");
            t.lands(P1, "Swamp", 2);
            t.battlefield(P2, "Bayou");
            act(&mut t, P0, s, "each player", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[19, 18, 19]);
        }),
        ("Shepherd of Rot", || {
            // "{T}: Each player loses 1 life for each Zombie on the battlefield."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Shepherd of Rot");
            t.battlefield(P1, "Gnawing Zombie");
            t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "zombie", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[18, 18, 18]);
        }),
        ("Leechridden Swamp", || {
            // "{B}, {T}: Each opponent loses 1 life. Activate only if you control two or
            // more black permanents."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Leechridden Swamp");
            pay(&mut t, P0, "B");
            t.battlefield(P0, "Vampire Interloper");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Vampire Interloper");
            assert!(
                refused(&mut t, P0, s, "each opponent", &[]),
                "one black permanent"
            );
            t.battlefield(P0, "Vampire Interloper");
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[20, 19, 19]);
        }),
        ("Kaya, Intangible Slayer", || {
            // "+2: Each opponent loses 3 life and you gain 3 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Kaya, Intangible Slayer");
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[23, 17, 17]);
            assert_eq!(t.counters(s, "loyalty"), 8);
        }),
        ("Scholar of Athreos", || {
            // "{2}{B}: Each opponent loses 1 life. You gain life equal to the life lost
            // this way."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Scholar of Athreos");
            pay(&mut t, P0, "2B");
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[22, 19, 19]);
            assert!(!lost_life(&t, P0), "P0 itself loses no life");
        }),
        ("Urborg Syphon-Mage", || {
            // "{2}{B}, {T}, Discard a card: Each other player loses 2 life. You gain life
            // equal to the life lost this way."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Urborg Syphon-Mage");
            pay(&mut t, P0, "2B");
            assert!(
                refused(&mut t, P0, s, "each other", &[]),
                "no card to discard"
            );
            let c = t.hand(P0, "Shock");
            act(&mut t, P0, s, "each other", &[]).expect("activating");
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            t.resolve_all();
            lives(&t, &[24, 18, 18]);
            assert!(!lost_life(&t, P0), "P0 itself loses no life");
        }),
        ("Bubbling Cauldron", || {
            // "{1}, {T}, Sacrifice a creature named Festering Newt: Each opponent loses 4
            // life. You gain life equal to the life lost this way."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Bubbling Cauldron");
            pay(&mut t, P0, "1");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Festering Newt");
            assert!(refused(&mut t, P0, s, "festering newt", &[]), "no Newt");
            let newt = t.battlefield(P0, "Festering Newt");
            choose(&mut t, P0, &[newt]);
            act(&mut t, P0, s, "festering newt", &[]).expect("activating");
            chose_among(&t, newt, &[newt], &[bears, theirs]);
            t.resolve_all();
            lives(&t, &[28, 16, 16]);
            assert!(!lost_life(&t, P0), "P0 itself loses no life");
        }),
        ("Dreg Recycler", || {
            // "{T}, Sacrifice an artifact or creature: Each opponent loses 1 life and you
            // gain 1 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Dreg Recycler");
            let stone = t.battlefield(P0, "Mind Stone");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let land = t.battlefield(P0, "Forest");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[stone]);
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            chose_among(&t, stone, &[stone, bears], &[land, anthem, theirs]);
            t.resolve_all();
            lives(&t, &[21, 19, 19]);
        }),
        ("Acolyte of Aclazotz", || {
            // "{T}, Sacrifice another creature or artifact: Each opponent loses 1 life and
            // you gain 1 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Acolyte of Aclazotz");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            chose_among(&t, bears, &[bears, stone], &[s, land, theirs]);
            t.resolve_all();
            lives(&t, &[21, 19, 19]);
        }),
        ("Vermin Gorger", || {
            // "{T}, Sacrifice another creature: Each opponent loses 2 life and you gain 2
            // life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Vermin Gorger");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            chose_among(&t, bears, &[bears], &[s, stone, theirs]);
            t.resolve_all();
            lives(&t, &[22, 18, 18]);
        }),
        ("Denethor, Ruling Steward", || {
            // "{2}, Sacrifice another creature: Each opponent loses 1 life and you gain 1
            // life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Denethor, Ruling Steward");
            pay(&mut t, P0, "2");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            chose_among(&t, bears, &[bears], &[s, stone, theirs]);
            t.resolve_all();
            lives(&t, &[21, 19, 19]);
        }),
        ("Battlefield Butcher", || {
            // "{5}, {T}: Each opponent loses 2 life. This ability costs {1} less to
            // activate for each creature card in your graveyard."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Battlefield Butcher");
            let l = t.lands(P0, "Wastes", 4);
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Hill Giant");
            t.graveyard(P0, "Shock");
            t.graveyard(P1, "Craw Wurm");
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            let n = l.iter().filter(|x| t.obj_now(**x).tapped).count();
            assert_eq!(n, 3, "two creature cards: {{3}}");
            t.resolve_all();
            lives(&t, &[20, 18, 18]);
        }),
        ("Kami of Jealous Thirst", || {
            // "{4}{B}: Each opponent loses 2 life and you gain 2 life. This ability costs
            // {4}{B} less to activate if you've drawn three or more cards this turn.
            // Activate only once each turn."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Kami of Jealous Thirst");
            t.g.draw_cards(P1, 3);
            t.g.draw_cards(P0, 2);
            assert!(
                refused(&mut t, P0, s, "each opponent", &[]),
                "two cards drawn"
            );
            t.g.draw_cards(P0, 1);
            act(&mut t, P0, s, "each opponent", &[]).expect("free");
            t.resolve_all();
            lives(&t, &[22, 18, 18]);
            t.lands(P0, "Swamp", 5);
            assert!(
                refused(&mut t, P0, s, "each opponent", &[]),
                "once each turn"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_life_targeted() {
    cr!("602.2", "119.3", "115.1", "702.142a");
    let rows: &[Row] = &[
        ("Death Cultist", || {
            // "Sacrifice ~: Target player loses 1 life and you gain 1 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Death Cultist");
            act(&mut t, P0, s, "loses 1", &[pl(P2)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1, P2], &[]);
            t.resolve_all();
            lives(&t, &[21, 20, 19]);
        }),
        ("Entropic Eidolon", || {
            // "{B}, Sacrifice ~: Target player loses 1 life and you gain 1 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Entropic Eidolon");
            pay(&mut t, P0, "B");
            act(&mut t, P0, s, "loses 1", &[pl(P1)]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            t.resolve_all();
            lives(&t, &[21, 19, 20]);
        }),
        ("Gnawing Zombie", || {
            // "{1}{B}, Sacrifice a creature: Target player loses 1 life and you gain 1
            // life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Gnawing Zombie");
            pay(&mut t, P0, "1B");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "loses 1", &[pl(P1)]).expect("activating");
            chose_among(&t, bears, &[bears, s], &[stone, theirs]);
            t.resolve_all();
            lives(&t, &[21, 19, 20]);
        }),
        ("Bloodrite Invoker", || {
            // "{8}: Target player loses 3 life and you gain 3 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Bloodrite Invoker");
            let l = pay(&mut t, P0, "8");
            act(&mut t, P0, s, "loses 3", &[pl(P2)]).expect("activating");
            assert!(all_tapped(&t, &l));
            offers_pl(&t, P0, &[P0, P1, P2], &[]);
            t.resolve_all();
            lives(&t, &[23, 20, 17]);
        }),
        ("Blight Keeper", || {
            // "{7}{B}, {T}, Sacrifice ~: Target opponent loses 4 life and you gain 4 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Blight Keeper");
            pay(&mut t, P0, "7B");
            act(&mut t, P0, s, "loses 4", &[pl(P2)]).expect("activating");
            offers_pl(&t, P0, &[P1, P2], &[P0]);
            t.resolve_all();
            lives(&t, &[24, 20, 16]);
        }),
        ("Desiccated Naga", || {
            // "{3}{B}: Target opponent loses 2 life and you gain 2 life. Activate only if
            // you control a Liliana planeswalker."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Desiccated Naga");
            pay(&mut t, P0, "3B");
            t.battlefield(P1, "Liliana of the Veil");
            t.battlefield(P0, "Ob Nixilis Reignited");
            assert!(
                refused(&mut t, P0, s, "loses 2", &[pl(P1)]),
                "no Liliana of mine"
            );
            t.battlefield(P0, "Liliana of the Veil");
            act(&mut t, P0, s, "loses 2", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1, P2], &[P0]);
            t.resolve_all();
            lives(&t, &[22, 18, 20]);
        }),
        ("Bile Urchin", || {
            // "Sacrifice ~: Target player loses 1 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Bile Urchin");
            act(&mut t, P0, s, "loses 1", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1, P2], &[]);
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            t.resolve_all();
            lives(&t, &[20, 19, 20]);
        }),
        ("Golgari Rotwurm", || {
            // "{B}, Sacrifice a creature: Target player loses 1 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Golgari Rotwurm");
            pay(&mut t, P0, "B");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "loses 1", &[pl(P1)]).expect("activating");
            chose_among(&t, bears, &[bears, s], &[stone, theirs]);
            t.resolve_all();
            lives(&t, &[20, 19, 20]);
        }),
        ("Sweettooth Witch", || {
            // "{2}, Sacrifice a Food: Target player loses 2 life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Sweettooth Witch");
            pay(&mut t, P0, "2");
            let treasure = predef(&mut t, P0, "Treasure");
            let theirs = predef(&mut t, P1, "Food");
            assert!(refused(&mut t, P0, s, "loses 2", &[pl(P1)]), "no Food");
            ruling!(
                "Sweettooth Witch",
                "If an effect refers to a Food, it means any Food artifact, not just a Food artifact token."
            );
            let food = predef(&mut t, P0, "Food");
            let kitty = t.battlefield(P0, "Ice Cream Kitty");
            choose(&mut t, P0, &[food]);
            act(&mut t, P0, s, "loses 2", &[pl(P1)]).expect("activating");
            chose_among(&t, food, &[food, kitty], &[treasure, theirs]);
            t.resolve_all();
            lives(&t, &[20, 18, 20]);
        }),
        ("Zulaport Chainmage", || {
            // "Cohort — {T}, Tap an untapped Ally you control: Target opponent loses 2
            // life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Zulaport Chainmage");
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Expedition Envoy");
            assert!(
                refused(&mut t, P0, s, "loses 2", &[pl(P1)]),
                "no other Ally"
            );
            let ally = t.battlefield(P0, "Expedition Envoy");
            choose(&mut t, P0, &[ally]);
            act(&mut t, P0, s, "loses 2", &[pl(P2)]).expect("activating");
            offers_pl(&t, P0, &[P1, P2], &[P0]);
            chose_among(&t, ally, &[ally], &[bears]);
            t.resolve_all();
            lives(&t, &[20, 20, 18]);
        }),
        ("Tezzeret's Simulacrum", || {
            // "{T}: Target opponent loses 1 life. If you control a Tezzeret planeswalker,
            // that player loses 3 life instead."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Tezzeret's Simulacrum");
            t.battlefield(P1, "Tezzeret, Agent of Bolas");
            act(&mut t, P0, s, "loses 1", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1, P2], &[P0]);
            t.resolve_all();
            lives(&t, &[20, 19, 20]);
            t.battlefield(P0, "Tezzeret, Agent of Bolas");
            t.g.untap(s);
            act(&mut t, P0, s, "loses 1", &[pl(P2)]).expect("activating");
            t.resolve_all();
            lives(&t, &[20, 19, 17]);
        }),
        ("Tezzeret, Master of Metal", || {
            // "−3: Target opponent loses life equal to the number of artifacts you
            // control."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Tezzeret, Master of Metal");
            t.battlefield(P0, "Mind Stone");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "number of artifacts", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1, P2], &[P0]);
            t.resolve_all();
            lives(&t, &[20, 18, 20]);
            assert_eq!(t.counters(s, "loyalty"), 2);
        }),
        ("Necron Overlord", || {
            // "Relentless March — {X}, {T}, Tap X untapped artifacts you control: Target
            // opponent loses X life."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Necron Overlord");
            pay(&mut t, P0, "2");
            let a = t.battlefield(P0, "Mind Stone");
            let b = t.battlefield(P0, "Ornithopter");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Mind Stone");
            x_is(&mut t, P0, 2);
            choose(&mut t, P0, &[a, b]);
            act(&mut t, P0, s, "loses x", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1, P2], &[P0]);
            chose_among(&t, a, &[a, b], &[bears, theirs, s]);
            assert!(t.obj_now(a).tapped && t.obj_now(b).tapped);
            t.resolve_all();
            lives(&t, &[20, 18, 20]);
        }),
        ("Duskwielder", || {
            // "Boast — {1}: Target opponent loses 1 life and you gain 1 life. (Activate
            // only if this creature attacked this turn and only once each turn.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Duskwielder");
            pay(&mut t, P0, "1");
            assert!(refused(&mut t, P0, s, "loses 1", &[pl(P1)]), "not attacked");
            attacking(&mut t, &[s]);
            act(&mut t, P0, s, "loses 1", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1], &[P0]);
            t.resolve_all();
            lives(&t, &[21, 19]);
            t.lands(P0, "Wastes", 1);
            assert!(
                refused(&mut t, P0, s, "loses 1", &[pl(P1)]),
                "once each turn"
            );
        }),
        ("Thoughtcutter Agent", || {
            // "{U}{B}, {T}: Target player loses 1 life and reveals their hand."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Thoughtcutter Agent");
            pay(&mut t, P0, "UB");
            in_hand(&mut t, P1, &["Grizzly Bears", "Shock"]);
            act(&mut t, P0, s, "reveals", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1, P2], &[]);
            t.resolve_all();
            lives(&t, &[20, 19, 20]);
            let log = t.dump_log();
            assert!(
                log.lines()
                    .any(|l| l.contains("reveals") && l.contains("Grizzly Bears"))
                    && log
                        .lines()
                        .any(|l| l.contains("reveals") && l.contains("Shock")),
                "P1's hand revealed:\n{log}"
            );
            hands(&t, &[0, 2, 0]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_life_gain() {
    cr!("602.2", "119.3", "119.4");
    let rows: &[Row] = &[
        ("Tonic Peddler", || {
            // "{W}, {T}, Discard a card: Target player gains 3 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tonic Peddler");
            pay(&mut t, P0, "W");
            let c = t.hand(P0, "Shock");
            act(&mut t, P0, s, "gains 3", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            t.resolve_all();
            lives(&t, &[20, 23]);
        }),
        ("Mournful Zombie", || {
            // "{W}, {T}: Target player gains 1 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mournful Zombie");
            pay(&mut t, P0, "W");
            act(&mut t, P0, s, "gains 1", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            lives(&t, &[20, 21]);
        }),
        ("Kenrith, the Returned King", || {
            // "{2}{W}: Target player gains 5 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kenrith, the Returned King");
            pay(&mut t, P0, "2W");
            act(&mut t, P0, s, "gains 5", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            lives(&t, &[20, 25]);
        }),
        ("Sophic Centaur", || {
            // "{2}{G}{G}, {T}, Discard a card: You gain 2 life for each card in your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sophic Centaur");
            pay(&mut t, P0, "2GG");
            let h = in_hand(&mut t, P0, &["Shock", "Opt", "Duress"]);
            in_hand(&mut t, P1, &["Shock", "Opt", "Duress", "Forest"]);
            choose(&mut t, P0, &[h[0]]);
            act(&mut t, P0, s, "for each card", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[24, 20]);
        }),
        ("Wellwisher", || {
            // "{T}: You gain 1 life for each Elf on the battlefield."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wellwisher");
            t.battlefield(P1, "Llanowar Elves");
            t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "elf", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[22, 20]);
        }),
        ("Sacred White Deer", || {
            // "{3}{G}, {T}: You gain 4 life. Activate only if you control a Yanggu
            // planeswalker."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sacred White Deer");
            pay(&mut t, P0, "3G");
            t.battlefield(P1, "Jiang Yanggu");
            t.battlefield(P0, "Ajani Goldmane");
            assert!(refused(&mut t, P0, s, "gain 4", &[]), "no Yanggu of mine");
            t.battlefield(P0, "Jiang Yanggu");
            act(&mut t, P0, s, "gain 4", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[24, 20]);
        }),
        ("Ancestor's Prophet", || {
            // "Tap five untapped Clerics you control: You gain 10 life."
            ruling!(
                "Ancestor's Prophet",
                "You may tap any untapped permanents you control with the appropriate creature type (including this creature)"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ancestor's Prophet");
            let mut cl = vec![s];
            for n in ["Stern Judge", "Faith Healer", "Martyr of Sands"] {
                cl.push(t.battlefield(P0, n));
            }
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Scholar of Athreos");
            assert!(refused(&mut t, P0, s, "10 life", &[]), "four Clerics");
            cl.push(t.battlefield_sick(P0, "Scholar of Athreos"));
            choose(&mut t, P0, &cl);
            act(&mut t, P0, s, "10 life", &[]).expect("activating");
            chose_among(&t, s, &cl, &[bears, theirs]);
            assert!(cl.iter().all(|c| t.obj_now(*c).tapped));
            t.resolve_all();
            lives(&t, &[30, 20]);
        }),
        ("Guardian of Cloverdell", || {
            // "{G}, Sacrifice a Kithkin: You gain 1 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Guardian of Cloverdell");
            pay(&mut t, P0, "G");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Goldmeadow Harrier");
            assert!(refused(&mut t, P0, s, "gain 1", &[]), "no Kithkin");
            let k = t.battlefield(P0, "Goldmeadow Harrier");
            choose(&mut t, P0, &[k]);
            act(&mut t, P0, s, "gain 1", &[]).expect("activating");
            chose_among(&t, k, &[k], &[bears, theirs, s]);
            t.resolve_all();
            lives(&t, &[21, 20]);
        }),
        ("Faith Healer", || {
            // "Sacrifice an enchantment: You gain life equal to the sacrificed
            // enchantment's mana value."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Faith Healer");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Glorious Anthem");
            let e = t.battlefield(P0, "Glorious Anthem");
            choose(&mut t, P0, &[e]);
            act(&mut t, P0, s, "mana value", &[]).expect("activating");
            chose_among(&t, e, &[e], &[bears, theirs, s]);
            t.resolve_all();
            lives(&t, &[23, 20]);
        }),
        ("Gristleback", || {
            // "Sacrifice ~: You gain life equal to ~'s power."
            let mut t = TestGame::new(2);
            let s = with_p1p1(&mut t, P0, "Gristleback", 2);
            act(&mut t, P0, s, "power", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[24, 20]);
        }),
        ("Life Chisel", || {
            // "Sacrifice a creature: You gain life equal to the sacrificed creature's
            // toughness. Activate only during your upkeep."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Life Chisel");
            let w = t.battlefield(P0, "Spined Wurm");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Craw Wurm");
            assert!(refused(&mut t, P0, s, "toughness", &[]), "main phase");
            t.set_step(P1, Step::Upkeep);
            assert!(refused(&mut t, P0, s, "toughness", &[]), "P1's upkeep");
            t.set_step(P0, Step::Upkeep);
            choose(&mut t, P0, &[w]);
            act(&mut t, P0, s, "toughness", &[]).expect("activating");
            chose_among(&t, w, &[w], &[stone, theirs]);
            t.resolve_all();
            lives(&t, &[24, 20]);
        }),
        ("Martyr of Sands", || {
            // "{1}, Reveal X white cards from your hand, Sacrifice ~: You gain three times
            // X life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Martyr of Sands");
            pay(&mut t, P0, "1");
            let w = in_hand(&mut t, P0, &["Savannah Lions", "Glorious Anthem"]);
            let bears = t.hand(P0, "Grizzly Bears");
            let plains = t.hand(P0, "Plains");
            x_is(&mut t, P0, 2);
            choose(&mut t, P0, &w);
            act(&mut t, P0, s, "three times", &[]).expect("activating");
            chose_among(&t, w[0], &w, &[bears, plains]);
            all_in(&t, &w, Zone::Hand(P0));
            assert!(revealed(&t, "Savannah Lions") && revealed(&t, "Glorious Anthem"));
            assert!(!revealed(&t, "Grizzly Bears"));
            t.resolve_all();
            lives(&t, &[26, 20]);
        }),
        ("Momentum Breaker", || {
            // "{2}, Sacrifice ~: You gain life equal to your speed."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Momentum Breaker");
            pay(&mut t, P0, "2");
            t.g.players[0].speed = Some(3);
            t.g.players[1].speed = Some(4);
            act(&mut t, P0, s, "speed", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[23, 20]);
            ruling!(
                "Momentum Breaker",
                "that player doesn’t have a speed, their speed is considered 0"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Momentum Breaker");
            pay(&mut t, P0, "2");
            t.g.players[0].speed = None;
            act(&mut t, P0, s, "speed", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[20, 20]);
        }),
        ("Keeper of the Light", || {
            // "{W}, {T}: Choose target opponent who has more life than you do as you
            // activate this ability. You gain 3 life."
            ruling!(
                "Keeper of the Light",
                "It is only necessary that the condition be true as you activate the ability."
            );
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Keeper of the Light");
            pay(&mut t, P0, "W");
            t.g.players[1].life = 25;
            t.g.players[2].life = 20;
            act(&mut t, P0, s, "gain 3", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1], &[P0, P2]);
            t.g.players[1].life = 10;
            t.resolve_all();
            lives(&t, &[23, 10, 20]);
        }),
        ("Tavern Swindler", || {
            // "{T}, Pay 3 life: Flip a coin. If you win the flip, you gain 6 life."
            ruling!(
                "Tavern Swindler",
                "You can't activate Tavern Swindler's ability if your life total is less than 3."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tavern Swindler");
            t.g.players[0].life = 2;
            assert!(refused(&mut t, P0, s, "flip", &[]), "life 2");
            ruling!(
                "Tavern Swindler",
                "You can activate it if your life total is exactly 3"
            );
            t.g.players[0].life = 3;
            option(&mut t, P0, 0);
            t.g.dice.loaded_coins.push_back(false);
            act(&mut t, P0, s, "flip", &[]).expect("life 3");
            lives(&t, &[0, 20]);
            t.resolve_all();
            assert!(t.has_lost(P0), "0 life: P0 loses before it resolves");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tavern Swindler");
            // P0 calls heads; the coin comes up heads: won.
            option(&mut t, P0, 0);
            t.g.dice.loaded_coins.push_back(true);
            act(&mut t, P0, s, "flip", &[]).expect("activating");
            lives(&t, &[17, 20]);
            t.resolve_all();
            lives(&t, &[23, 20]);
            // Tails: lost.
            t.g.untap(s);
            option(&mut t, P0, 0);
            t.g.dice.loaded_coins.push_back(false);
            act(&mut t, P0, s, "flip", &[]).expect("activating");
            t.resolve_all();
            lives(&t, &[20, 20]);
        }),
    ];
    run_rows(rows);
}

/// Whether `p` lost life this turn.
fn lost_life(t: &TestGame, p: PlayerId) -> bool {
    t.g.turn_events
        .iter()
        .any(|e| matches!(e, mtg_engine::events::Event::LifeLost { player, .. } if *player == p))
}
