//! verified-gap-2 (chunk D): activated abilities that destroy groups of permanents ("all",
//! "each", "up to X"), destroy later (at end of combat, at the beginning of the next end
//! step), destroy with a rider (untap, a draw, a control change, damage) or after a coin
//! flip, power-up abilities and granted destroy triggers. Each row checks exactly which
//! permanents went to their owners' graveyards (CR 701.8a) and which stayed, and each
//! rider and restriction.

use super::vg2d_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2d_destroy_groups() {
    cr!("602.2", "701.8a");
    let rows: &[Row] = &[
        ("Myojin of Cleansing Fire", || {
            // "Remove a divinity counter from Myojin of Cleansing Fire: Destroy all other
            // creatures."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myojin of Cleansing Fire");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = owned_by(&mut t, P0, P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            // A divinity counter on another permanent of P0's doesn't pay it.
            let other = with_counters(&mut t, P0, "Mind Stone", "divinity", 1);
            assert!(
                refused(&mut t, P0, s, "destroy all other", &[]),
                "no divinity counter on the Myojin"
            );
            add_counters(&mut t, s, "divinity", 1);
            run(&mut t, P0, s, "destroy all other", &[]);
            in_yard(&t, mine, P0);
            in_yard(&t, theirs, P0);
            kept(&t, &[s, stone]);
            has_counters(&t, s, &[]);
            has_counters(&t, other, &[("divinity", 1)]);
        }),
        ("Myojin of Infinite Rage", || {
            // "Remove a divinity counter from Myojin of Infinite Rage: Destroy all lands."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myojin of Infinite Rage");
            let mine = t.battlefield(P0, "Mountain");
            let theirs = t.battlefield(P1, "Forest");
            let ruin = t.battlefield(P1, "Strip Mine");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            let other = with_counters(&mut t, P0, "Mind Stone", "divinity", 1);
            assert!(
                refused(&mut t, P0, s, "destroy all lands", &[]),
                "no divinity counter on the Myojin"
            );
            add_counters(&mut t, s, "divinity", 1);
            run(&mut t, P0, s, "destroy all lands", &[]);
            in_yard(&t, mine, P0);
            in_yard(&t, theirs, P1);
            in_yard(&t, ruin, P1);
            kept(&t, &[s, bear, stone, other]);
            has_counters(&t, other, &[("divinity", 1)]);
        }),
        ("Engineered Explosives", || {
            // "{2}, Sacrifice this artifact: Destroy each nonland permanent with mana value
            // equal to the number of charge counters on this artifact." With none: the
            // permanents of mana value 0 (a token, another Engineered Explosives) but not
            // the lands; with two: those of mana value 2.
            // (The ruling about the token, 2020-08-07, was withdrawn from this card; Ratchet
            // Bomb still has it. The rule is CR 202.3a.)
            cr!("202.3a", "202.3e");
            ruling!(
                "Engineered Explosives",
                "If a permanent has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Engineered Explosives");
            pay(&mut t, P0, "2");
            let memnite = t.battlefield(P1, "Memnite");
            let tok = predef(&mut t, P1, "Treasure");
            let other = t.battlefield(P1, "Engineered Explosives");
            add_counters(&mut t, other, "charge", 2);
            let land = t.battlefield(P1, "Forest");
            let bear = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "destroy each nonland", &[]);
            in_yard(&t, s, P0);
            in_yard(&t, memnite, P1);
            in_yard(&t, other, P1);
            token_gone(&t, tok);
            kept(&t, &[land, bear]);
            // Two charge counters.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Engineered Explosives");
            add_counters(&mut t, s, "charge", 2);
            pay(&mut t, P0, "2");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            let memnite = t.battlefield(P1, "Memnite");
            let ogre = t.battlefield(P1, "Gray Ogre");
            let goblin = t.battlefield(P1, "Raging Goblin");
            run(&mut t, P0, s, "destroy each nonland", &[]);
            in_yard(&t, mine, P0);
            in_yard(&t, bear, P1);
            in_yard(&t, stone, P1);
            kept(&t, &[memnite, ogre, goblin]);
        }),
        ("Karn's Sylex", || {
            // "{X}, {T}, Exile Karn's Sylex: Destroy each nonland permanent with mana value
            // X or less. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Karn's Sylex");
            pay(&mut t, P0, "2");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let memnite = t.battlefield(P1, "Memnite");
            let stone = t.battlefield(P1, "Mind Stone");
            let ogre = t.battlefield(P1, "Gray Ogre");
            let land = t.battlefield(P1, "Forest");
            p1_turn(&mut t);
            x_is(&mut t, P0, 2);
            assert!(
                refused(&mut t, P0, s, "mana value x or less", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            x_is(&mut t, P0, 2);
            run(&mut t, P0, s, "mana value x or less", &[]);
            exiled(&t, s);
            in_yard(&t, mine, P0);
            in_yard(&t, bear, P1);
            in_yard(&t, memnite, P1);
            in_yard(&t, stone, P1);
            kept(&t, &[ogre, land]);
        }),
        ("Hammer Mage", || {
            // "{X}{R}, {T}, Discard a card: Destroy all artifacts with mana value X or less."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hammer Mage");
            pay(&mut t, P0, "2R");
            let stone = t.battlefield(P1, "Mind Stone");
            let ring = owned_by(&mut t, P0, P1, "Sol Ring");
            let memnite = t.battlefield(P1, "Memnite");
            let jacket = t.battlefield(P1, "Aetherjacket");
            let bear = t.battlefield(P1, "Grizzly Bears");
            x_is(&mut t, P0, 2);
            assert!(
                refused(&mut t, P0, s, "destroy all artifacts", &[]),
                "no card to discard"
            );
            let c = t.hand(P0, "Lightning Bolt");
            x_is(&mut t, P0, 2);
            run(&mut t, P0, s, "destroy all artifacts", &[]);
            in_yard(&t, c, P0);
            in_yard(&t, stone, P1);
            in_yard(&t, ring, P0);
            in_yard(&t, memnite, P1);
            kept(&t, &[jacket, bear]);
        }),
        ("Root Greevil", || {
            // "{2}{G}, {T}, Sacrifice this creature: Destroy all enchantments of the color
            // of your choice." White chosen.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Root Greevil");
            pay(&mut t, P0, "2G");
            let mine = t.battlefield(P0, "Glorious Anthem");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let aura = t.battlefield(P1, "Pacifism");
            attach(&mut t, aura, bear);
            let land = t.battlefield(P1, "Forest");
            let growth = t.battlefield(P1, "Wild Growth");
            attach(&mut t, growth, land);
            let angel = t.battlefield(P1, "Serra Angel");
            option(&mut t, P0, 0);
            run(&mut t, P0, s, "color of your choice", &[]);
            in_yard(&t, s, P0);
            in_yard(&t, mine, P0);
            in_yard(&t, aura, P1);
            kept(&t, &[growth, angel, bear, land]);
        }),
        ("Tranquil Grove", || {
            // "{1}{G}{G}: Destroy all other enchantments."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tranquil Grove");
            pay(&mut t, P0, "1GG");
            let mine = t.battlefield(P0, "Glorious Anthem");
            let theirs = owned_by(&mut t, P0, P1, "Pacifism");
            let satyr = t.battlefield(P1, "Boon Satyr");
            let bear = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "all other enchantments", &[]);
            in_yard(&t, mine, P0);
            in_yard(&t, theirs, P0);
            in_yard(&t, satyr, P1);
            kept(&t, &[s, bear]);
        }),
        ("The Echoverse Fulcrum", || {
            // "{5}, {T}, Exile The Echoverse Fulcrum: Destroy all creatures. Activate only
            // as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Echoverse Fulcrum");
            pay(&mut t, P0, "5");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Memnite");
            let stone = t.battlefield(P1, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "destroy all creatures", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "destroy all creatures", &[]);
            exiled(&t, s);
            in_yard(&t, mine, P0);
            in_yard(&t, theirs, P1);
            kept(&t, &[stone]);
        }),
        ("Ajani Vengeant", || {
            // "−7: Destroy all lands target player controls."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ajani Vengeant");
            add_counters(&mut t, s, "loyalty", 4);
            let mine = t.battlefield(P0, "Plains");
            let theirs = t.battlefield(P1, "Forest");
            let stolen = owned_by(&mut t, P0, P1, "Mountain");
            let bear = t.battlefield(P1, "Grizzly Bears");
            act(&mut t, P0, s, "destroy all lands", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            in_yard(&t, theirs, P1);
            in_yard(&t, stolen, P0);
            kept(&t, &[mine, bear]);
            in_yard(&t, s, P0);
        }),
        ("Rumbling Crescendo", || {
            // "{R}, Sacrifice this enchantment: Destroy up to X target lands, where X is
            // the number of verse counters on this enchantment." Two counters: two lands,
            // then (in another game) just one.
            for n in [2usize, 1] {
                let mut t = TestGame::new(2);
                let s = with_counters(&mut t, P0, "Rumbling Crescendo", "verse", 2);
                pay(&mut t, P0, "R");
                let a = t.battlefield(P1, "Forest");
                let b = t.battlefield(P1, "Island");
                let bear = t.battlefield(P1, "Grizzly Bears");
                let chosen: Vec<Entity> = [a, b][..n].iter().map(|i| ob(*i)).collect();
                t.answer_targets(P0, &chosen);
                act(&mut t, P0, s, "up to x target lands", &[]).expect("activating");
                offers(&t, P0, &[a, b], &[bear]);
                let (_, min, max) = target_asks(&t, P0).pop().unwrap();
                assert_eq!((min, max), (0, 2), "up to X = 2");
                t.resolve_all();
                in_yard(&t, s, P0);
                in_yard(&t, a, P1);
                if n == 2 {
                    in_yard(&t, b, P1);
                } else {
                    kept(&t, &[b]);
                }
                kept(&t, &[bear]);
            }
        }),
        ("Serra's Liturgy", || {
            // "{W}, Sacrifice this enchantment: Destroy up to X target artifacts and/or
            // enchantments, where X is the number of verse counters on this enchantment."
            for n in [2usize, 1] {
                let mut t = TestGame::new(2);
                let s = with_counters(&mut t, P0, "Serra's Liturgy", "verse", 2);
                pay(&mut t, P0, "W");
                let stone = t.battlefield(P1, "Mind Stone");
                let anthem = t.battlefield(P1, "Glorious Anthem");
                let bear = t.battlefield(P1, "Grizzly Bears");
                let chosen: Vec<Entity> = [stone, anthem][..n].iter().map(|i| ob(*i)).collect();
                t.answer_targets(P0, &chosen);
                act(&mut t, P0, s, "up to x target", &[]).expect("activating");
                offers(&t, P0, &[stone, anthem], &[bear]);
                let (_, min, max) = target_asks(&t, P0).pop().unwrap();
                assert_eq!((min, max), (0, 2), "up to X = 2");
                t.resolve_all();
                in_yard(&t, s, P0);
                in_yard(&t, stone, P1);
                if n == 2 {
                    in_yard(&t, anthem, P1);
                } else {
                    kept(&t, &[anthem]);
                }
                kept(&t, &[bear]);
            }
        }),
        ("Hakim, Loreweaver", || {
            // "{U}{U}, {T}: Destroy all Auras attached to Hakim."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hakim, Loreweaver");
            pay(&mut t, P0, "UU");
            let a1 = t.battlefield(P1, "Pacifism");
            attach(&mut t, a1, s);
            let a2 = t.battlefield(P0, "Rancor");
            attach(&mut t, a2, s);
            let bear = t.battlefield(P1, "Grizzly Bears");
            let a3 = t.battlefield(P1, "Pacifism");
            attach(&mut t, a3, bear);
            let anthem = t.battlefield(P0, "Glorious Anthem");
            run(&mut t, P0, s, "destroy all auras", &[]);
            in_yard(&t, a1, P1);
            assert!(
                !t.on_battlefield(a2),
                "Rancor destroyed (its trigger returns it to P0's hand)"
            );
            kept(&t, &[a3, anthem, s]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_destroy_with_riders() {
    cr!("602.2", "701.8a", "701.26b");
    let rows: &[Row] = &[
        ("Helldozer", || {
            // "{B}{B}{B}, {T}: Destroy target land. If that land was nonbasic, untap this
            // creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Helldozer");
            pay(&mut t, P0, "BBBBBB");
            let ruin = t.battlefield(P1, "Strip Mine");
            let basic = t.battlefield(P1, "Forest");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(
                &mut t,
                P0,
                s,
                "destroy target land",
                ruin,
                &[basic],
                &[bear],
            );
            assert!(!is_tapped(&t, s), "nonbasic: untapped");
            destroys(&mut t, P0, s, "destroy target land", basic, &[], &[bear]);
            assert!(is_tapped(&t, s), "basic: stays tapped");
        }),
        ("Starke of Rath", || {
            // "{T}: Destroy target artifact or creature. That permanent's controller gains
            // control of Starke." An artifact P0 owns but P1 controls: P1 gets Starke, P0
            // the card; then a creature.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Starke of Rath");
            let stone = owned_by(&mut t, P0, P1, "Mind Stone");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            destroys(
                &mut t,
                P0,
                s,
                "artifact or creature",
                stone,
                &[bear],
                &[anthem],
            );
            in_yard(&t, stone, P0);
            assert_eq!(t.obj_now(s).controller, P1, "the artifact's controller");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Starke of Rath");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Hill Giant");
            destroys(&mut t, P0, s, "artifact or creature", bear, &[mine], &[]);
            assert_eq!(t.obj_now(s).controller, P1);
            // "(This effect lasts indefinitely.)"
            p0_next_main(&mut t);
            p0_next_main(&mut t);
            assert_eq!(t.obj_now(s).controller, P1, "indefinitely");
        }),
        ("Goblin Tinkerer", || {
            // "{R}, {T}: Destroy target artifact. That artifact deals damage equal to its
            // mana value to this creature." Sol Ring (1): 1 damage; Mind Stone (2) kills it.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Tinkerer");
            pay(&mut t, P0, "R");
            let ring = owned_by(&mut t, P1, P0, "Sol Ring");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(&mut t, P0, s, "destroy target artifact", ring, &[], &[bear]);
            assert_eq!(marked(&t, s), 1, "Sol Ring's mana value");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Tinkerer");
            pay(&mut t, P0, "R");
            let stone = t.battlefield(P1, "Mind Stone");
            destroys(&mut t, P0, s, "destroy target artifact", stone, &[], &[]);
            in_yard(&t, s, P0);
        }),
        ("Goblin Archaeologist", || {
            // "{R}, {T}: Flip a coin. If you win the flip, destroy target artifact and
            // untap this creature. If you lose the flip, sacrifice this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Archaeologist");
            pay(&mut t, P0, "R");
            let stone = t.battlefield(P1, "Mind Stone");
            let bear = t.battlefield(P1, "Grizzly Bears");
            coin(&mut t, true);
            destroys(&mut t, P0, s, "flip a coin", stone, &[], &[bear]);
            assert!(!is_tapped(&t, s), "won: untapped");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goblin Archaeologist");
            pay(&mut t, P0, "R");
            let stone = t.battlefield(P1, "Mind Stone");
            coin(&mut t, false);
            run(&mut t, P0, s, "flip a coin", &[ob(stone)]);
            kept(&t, &[stone]);
            in_yard(&t, s, P0);
        }),
        ("Budding Insurgent", || {
            // "Sacrifice this creature: Destroy target artifact or enchantment. If that
            // permanent was a legendary enchantment, draw a card. Activate only as a
            // sorcery."
            for (name, draws) in [
                ("Honden of Cleansing Fire", 1),
                ("Glorious Anthem", 0),
                ("Lunatic Pandora", 0),
            ] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Budding Insurgent");
                let target = t.battlefield(P1, name);
                let bear = t.battlefield(P1, "Grizzly Bears");
                p1_turn(&mut t);
                assert!(
                    refused(&mut t, P0, s, "destroy target", &[ob(target)]),
                    "only as a sorcery"
                );
                p0_main(&mut t);
                destroys(&mut t, P0, s, "destroy target", target, &[], &[bear]);
                hands(&t, &[draws, 0]);
            }
        }),
        ("Thaumaton Torpedo", || {
            // "{6}, {T}, Sacrifice this artifact: Destroy target nonland permanent. This
            // ability costs {3} less to activate if you attacked with a Spacecraft this
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thaumaton Torpedo");
            pay(&mut t, P0, "5");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P1, "Forest");
            assert!(
                refused(&mut t, P0, s, "nonland permanent", &[ob(bear)]),
                "{{6}} with five lands"
            );
            pay(&mut t, P0, "1");
            destroys(&mut t, P0, s, "nonland permanent", bear, &[], &[land]);
            // Attacked with a Spacecraft (stationed to a creature): {3}.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thaumaton Torpedo");
            let ship = t.battlefield(P0, "Exploration Broodship");
            add_counters(&mut t, ship, "charge", 8);
            pay(&mut t, P0, "3");
            let bear = t.battlefield(P1, "Grizzly Bears");
            attacking(&mut t, &[ship]);
            destroys(&mut t, P0, s, "nonland permanent", bear, &[], &[]);
            // The next turn, the Spacecraft attacked last turn: {6} again.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thaumaton Torpedo");
            let ship = t.battlefield(P0, "Exploration Broodship");
            add_counters(&mut t, ship, "charge", 8);
            pay(&mut t, P0, "3");
            let bear = t.battlefield(P1, "Grizzly Bears");
            attacking(&mut t, &[ship]);
            p0_next_main(&mut t);
            assert!(
                refused(&mut t, P0, s, "nonland permanent", &[ob(bear)]),
                "it attacked last turn"
            );
            // Attacked with a creature that isn't a Spacecraft: still {6}.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thaumaton Torpedo");
            let att = t.battlefield(P0, "Grizzly Bears");
            pay(&mut t, P0, "3");
            let bear = t.battlefield(P1, "Grizzly Bears");
            attacking(&mut t, &[att]);
            assert!(
                refused(&mut t, P0, s, "nonland permanent", &[ob(bear)]),
                "no Spacecraft attacked"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_destroy_later() {
    cr!("602.2", "603.7a", "701.8a", "611.2a");
    let rows: &[Row] = &[
        ("Mogg Cannon", || {
            // "{T}: Target creature you control gets +1/+0 and gains flying until end of
            // turn. Destroy that creature at the beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mogg Cannon");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "gains flying", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[theirs, stone, s]);
            t.resolve_all();
            assert_eq!(t.pt(bear), (3, 2));
            assert!(t.obj_now(bear).has_keyword(K::Flying));
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            kept(&t, &[bear]);
            to_end_step(&mut t);
            in_yard(&t, bear, P1);
            kept(&t, &[theirs]);
        }),
        ("Puffer Extract", || {
            // "{X}, {T}: Target creature you control gets +X/+X until end of turn. Destroy
            // it at the beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Puffer Extract");
            pay(&mut t, P0, "2");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            x_is(&mut t, P0, 2);
            act(&mut t, P0, s, "+x/+x", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[theirs, stone, s]);
            t.resolve_all();
            assert_eq!(t.pt(bear), (4, 4));
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            kept(&t, &[bear]);
            to_end_step(&mut t);
            in_yard(&t, bear, P0);
            kept(&t, &[theirs]);
        }),
        ("Crazed Armodon", || {
            // "{G}: This creature gets +3/+0 and gains trample until end of turn. Destroy
            // this creature at the beginning of the next end step. Activate only once each
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crazed Armodon");
            pay(&mut t, P0, "GG");
            run(&mut t, P0, s, "+3/+0", &[]);
            assert_eq!(t.pt(s), (6, 3));
            assert!(t.obj_now(s).has_keyword(K::Trample));
            assert!(refused(&mut t, P0, s, "+3/+0", &[]), "only once each turn");
            assert_eq!(untapped_lands(&t, P0), 1, "the second Forest unspent");
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            kept(&t, &[s]);
            to_end_step(&mut t);
            in_yard(&t, s, P0);
            // Once each turn, not once: with an indestructible counter it survives, and
            // it can be activated again the next turn.
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Crazed Armodon", "indestructible", 1);
            pay(&mut t, P0, "GG");
            run(&mut t, P0, s, "+3/+0", &[]);
            p0_next_main(&mut t);
            kept(&t, &[s]);
            run(&mut t, P0, s, "+3/+0", &[]);
            assert_eq!(t.pt(s), (6, 3), "once again the next turn");
        }),
        ("Simic Basilisk", || {
            // "{1}{G}: Until end of turn, target creature with a +1/+1 counter on it gains
            // 'Whenever this creature deals combat damage to a creature, destroy that
            // creature at end of combat.'"
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Simic Basilisk", "+1/+1", 3);
            pay(&mut t, P0, "1G");
            let bear = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            let plain = t.battlefield(P0, "Hill Giant");
            let stone = with_counters(&mut t, P0, "Mind Stone", "+1/+1", 1);
            let wall = t.battlefield(P1, "Wall of Stone");
            act(&mut t, P0, s, "end of combat", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear, s], &[plain, stone]);
            t.resolve_all();
            declare(&mut t, &[(bear, pl(P1))]);
            block(&mut t, P1, &[(wall, bear)]);
            t.advance_to(P0, Step::CombatDamage);
            t.resolve_all();
            assert_eq!(marked(&t, wall), 3, "dealt combat damage");
            t.advance_to(P0, Step::EndOfCombat);
            t.resolve_all();
            in_yard(&t, wall, P1);
            p0_next_main(&mut t);
            let granted = t
                .obj_now(bear)
                .chars
                .abilities
                .iter()
                .any(|a| a.text.to_lowercase().contains("end of combat"));
            assert!(!granted, "until end of turn");
        }),
        ("Zombie Boa", || {
            // "{1}{B}: Choose a color. Whenever this creature becomes blocked by a creature
            // of that color this turn, destroy that creature. Activate only as a sorcery."
            // Red chosen.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zombie Boa");
            pay(&mut t, P0, "1B");
            let giant = t.battlefield(P1, "Hill Giant");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let ogre = t.battlefield(P1, "Gray Ogre");
            p1_turn(&mut t);
            option(&mut t, P0, 3);
            assert!(
                refused(&mut t, P0, s, "choose a color", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            option(&mut t, P0, 3);
            run(&mut t, P0, s, "choose a color", &[]);
            blocked(&mut t, &[s], &[(giant, s), (bear, s)]);
            in_yard(&t, giant, P1);
            kept(&t, &[bear, ogre]);
            // Next turn: no longer.
            p0_next_main(&mut t);
            blocked(&mut t, &[s], &[(ogre, s)]);
            kept(&t, &[ogre]);
        }),
        ("Cruel Deceiver", || {
            // "{2}: Reveal the top card of your library. If it's a land card, this
            // creature gains 'Whenever this creature deals damage to a creature, destroy
            // that creature' until end of turn. Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cruel Deceiver");
            pay(&mut t, P0, "2");
            t.library_top(P0, "Forest");
            let wall = t.battlefield(P1, "Wall of Stone");
            let wall2 = t.battlefield(P1, "Wall of Stone");
            run(&mut t, P0, s, "reveal the top card", &[]);
            assert!(revealed(&t, "Forest"));
            pay(&mut t, P0, "2");
            assert!(
                refused(&mut t, P0, s, "reveal the top card", &[]),
                "only once each turn"
            );
            hit(&mut t, s, ob(wall), 1);
            t.resolve_all();
            in_yard(&t, wall, P1);
            p0_next_main(&mut t);
            hit(&mut t, s, ob(wall2), 1);
            t.resolve_all();
            kept(&t, &[wall2]);
            // Once each turn, not once: again this turn.
            pay(&mut t, P0, "2");
            t.library_top(P0, "Island");
            run(&mut t, P0, s, "reveal the top card", &[]);
            assert!(revealed(&t, "Island"));
            // Not a land: nothing gained.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cruel Deceiver");
            pay(&mut t, P0, "2");
            t.library_top(P0, "Lightning Bolt");
            let wall = t.battlefield(P1, "Wall of Stone");
            run(&mut t, P0, s, "reveal the top card", &[]);
            assert!(revealed(&t, "Lightning Bolt"));
            hit(&mut t, s, ob(wall), 1);
            t.resolve_all();
            kept(&t, &[wall]);
        }),
        ("Wall of Vipers", || {
            // "{3}: Destroy this creature and target creature it's blocking. Any player
            // may activate this ability." P1, the attacker, activates it.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wall of Vipers");
            let a1 = t.battlefield(P1, "Hill Giant");
            let a2 = t.battlefield(P1, "Gray Ogre");
            pay(&mut t, P1, "3");
            p0_blocks(&mut t, &[a1, a2], &[(s, a1)]);
            act(&mut t, P1, s, "it's blocking", &[ob(a1)]).expect("P1 activates");
            offers(&t, P1, &[a1], &[a2]);
            t.resolve_all();
            in_yard(&t, s, P0);
            in_yard(&t, a1, P1);
            kept(&t, &[a2]);
        }),
        ("Spirit Mirror", || {
            // "{0}: Destroy target Reflection." (Its upkeep trigger made the Reflection.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spirit Mirror");
            let other = token(&mut t, P1, "Savannah Lions");
            upkeep_of(&mut t, P0);
            t.resolve_all();
            let refl = toks(&t, P0)
                .into_iter()
                .find(|id| t.obj_now(*id).chars.has_subtype("Reflection"))
                .expect("a Reflection");
            act(&mut t, P0, s, "target reflection", &[ob(refl)]).expect("activating");
            offers(&t, P0, &[refl], &[other]);
            t.resolve_all();
            token_gone(&t, refl);
            kept(&t, &[other]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_destroy_power_up() {
    cr!("602.2", "701.8a", "702.193a", "702.193b");
    let rows: &[Row] = &[
        ("Thanos, the Mad Titan", || {
            // "Power-up — {C}{W}{U}{B}{R}{G}: Put two +1/+1 counters on Thanos. Choose odd
            // or even. Destroy each other creature with mana value of the chosen quality."
            // Odd chosen.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thanos, the Mad Titan");
            old(&mut t, s);
            pay(&mut t, P0, "CWUBRG");
            let goblin = t.battlefield(P1, "Raging Goblin");
            let ogre = owned_by(&mut t, P0, P1, "Gray Ogre");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            let memnite = t.battlefield(P1, "Memnite");
            let ring = t.battlefield(P1, "Sol Ring");
            let i = 0;
            option(&mut t, P0, i);
            run(&mut t, P0, s, "odd or even", &[]);
            assert!(
                last_options(&t)[i].to_lowercase().contains("odd"),
                "{:?}",
                last_options(&t)
            );
            has_counters(&t, s, &[("+1/+1", 2)]);
            in_yard(&t, goblin, P1);
            in_yard(&t, ogre, P0);
            kept(&t, &[s, bear, giant, memnite, ring]);
            pay(&mut t, P0, "CWUBRG");
            assert!(refused(&mut t, P0, s, "odd or even", &[]), "only once");
            // Even chosen: mana value 0, 2 and 4 ("Zero is even").
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thanos, the Mad Titan");
            old(&mut t, s);
            pay(&mut t, P0, "CWUBRG");
            let goblin = t.battlefield(P1, "Raging Goblin");
            let ogre = t.battlefield(P1, "Gray Ogre");
            let bear = owned_by(&mut t, P0, P1, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            let memnite = t.battlefield(P1, "Memnite");
            let stone = t.battlefield(P1, "Mind Stone");
            option(&mut t, P0, 1);
            run(&mut t, P0, s, "odd or even", &[]);
            assert!(
                last_options(&t)[1].to_lowercase().contains("even"),
                "{:?}",
                last_options(&t)
            );
            has_counters(&t, s, &[("+1/+1", 2)]);
            in_yard(&t, bear, P0);
            in_yard(&t, giant, P0);
            in_yard(&t, memnite, P1);
            kept(&t, &[s, goblin, ogre, stone]);
        }),
        ("She-Hulk, Jade Defender", || {
            // "Power-up — {4}{G}{G}: Destroy up to one target artifact or enchantment. Put
            // a +1/+1 counter on She-Hulk." Entered this turn: {1}{G} (her mana cost
            // {3}{G} off).
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "She-Hulk, Jade Defender");
            pay(&mut t, P0, "1G");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bear = t.battlefield(P1, "Grizzly Bears");
            destroys(&mut t, P0, s, "up to one target", stone, &[anthem], &[bear]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(untapped_lands(&t, P0), 0);
            pay(&mut t, P0, "4GG");
            assert!(
                refused(&mut t, P0, s, "up to one target", &[ob(anthem)]),
                "only once"
            );
            // An earlier turn: {4}{G}{G}; no target: just the counter.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "She-Hulk, Jade Defender");
            old(&mut t, s);
            pay(&mut t, P0, "4G");
            let stone = t.battlefield(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "up to one target", &[ob(stone)]),
                "five mana"
            );
            pay(&mut t, P0, "G");
            t.answer_targets(P0, &[]);
            act(&mut t, P0, s, "up to one target", &[]).expect("no target");
            t.resolve_all();
            kept(&t, &[stone]);
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_destroy_modal() {
    cr!("602.2", "700.2", "701.8a", "701.34a");
    let rows: &[Row] = &[("Cankerbloom", || {
        // "{1}, Sacrifice this creature: Choose one — • Destroy target artifact. •
        // Destroy target enchantment. • Proliferate."
        use mtg_engine::decision::Answer;
        for m in 0..2 {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cankerbloom");
            pay(&mut t, P0, "1");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bear = t.battlefield(P1, "Grizzly Bears");
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![m]));
            let (target, decoy) = if m == 0 {
                (stone, anthem)
            } else {
                (anthem, stone)
            };
            destroys(&mut t, P0, s, "choose one", target, &[], &[decoy, bear]);
            in_yard(&t, s, P0);
        }
        let mut t = TestGame::new(2);
        let s = t.battlefield(P0, "Cankerbloom");
        pay(&mut t, P0, "1");
        let bear = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
        let stone = t.battlefield(P1, "Mind Stone");
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![2]));
        choose(&mut t, P0, &[bear]);
        run(&mut t, P0, s, "choose one", &[]);
        has_counters(&t, bear, &[("+1/+1", 2)]);
        kept(&t, &[stone]);
    })];
    run_rows(rows);
}
