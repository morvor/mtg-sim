//! verified-gap-2 (chunk D): activated abilities that return target permanents to their
//! owners' hands. Each row checks the permanent is in its OWNER's hand (one controlled
//! but not owned by the activating player where the text says "owner"), a decoy for each
//! target restriction ("you control", "another", "an opponent controls", types, colors,
//! mana value), each cost's filter and each activation restriction.

use super::vg2d_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2d_bounce_target() {
    cr!("602.2", "115.1c", "400.7");
    let rows: &[Row] = &[
        ("Erratic Portal", || {
            // "{1}, {T}: Return target creature to its owner's hand unless its controller
            // pays {1}." P1 controls P0's creature: P1 decides; declining, the creature
            // goes to P0's hand; paying, it stays.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Erratic Portal");
            pay(&mut t, P0, "1");
            let bear = owned_by(&mut t, P0, P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            pay(&mut t, P1, "1");
            t.answer_yes(P1, false);
            bounces(
                &mut t,
                P0,
                s,
                "unless its controller pays",
                bear,
                &[],
                &[stone],
            );
            hands(&t, &[1, 0]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Erratic Portal");
            pay(&mut t, P0, "1");
            let bear = owned_by(&mut t, P0, P1, "Grizzly Bears");
            pay(&mut t, P1, "1");
            t.answer_yes(P1, true);
            run(&mut t, P0, s, "unless its controller pays", &[ob(bear)]);
            kept(&t, &[bear]);
            assert_eq!(untapped_lands(&t, P1), 0, "P1 paid {{1}}");
        }),
        ("Escape Routes", || {
            // "{2}{U}: Return target white or black creature you control to its owner's
            // hand." Each color in turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Escape Routes");
            pay(&mut t, P0, "2U2U");
            let white = owned_by(&mut t, P1, P0, "Savannah Lions");
            let black = t.battlefield(P0, "Walking Corpse");
            let green = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Savannah Lions");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            bounces(
                &mut t,
                P0,
                s,
                "white or black",
                white,
                &[black],
                &[green, theirs, anthem],
            );
            bounces(
                &mut t,
                P0,
                s,
                "white or black",
                black,
                &[],
                &[green, theirs, anthem],
            );
        }),
        ("Quillmane Baku", || {
            // "{1}, {T}, Remove X ki counters from this creature: Return target creature
            // with mana value X or less to its owner's hand." X = 2.
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Quillmane Baku", "ki", 1);
            pay(&mut t, P0, "1");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let memnite = t.battlefield(P1, "Memnite");
            let ogre = t.battlefield(P1, "Gray Ogre");
            let stone = t.battlefield(P1, "Mind Stone");
            // Another Baku of P0's with three: not "from this creature".
            let other = with_counters(&mut t, P0, "Quillmane Baku", "ki", 3);
            x_is(&mut t, P0, 2);
            assert!(
                refused(&mut t, P0, s, "mana value x or less", &[ob(bear)]),
                "one ki counter on this Baku"
            );
            add_counters(&mut t, s, "ki", 2);
            x_is(&mut t, P0, 2);
            bounces(
                &mut t,
                P0,
                s,
                "mana value x or less",
                bear,
                &[memnite],
                &[ogre, stone],
            );
            has_counters(&t, s, &[("ki", 1)]);
            has_counters(&t, other, &[("ki", 3)]);
        }),
        ("Kami of Twisted Reflection", || {
            // "Sacrifice this creature: Return target creature you control to its owner's
            // hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kami of Twisted Reflection");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            bounces(
                &mut t,
                P0,
                s,
                "creature you control",
                bear,
                &[],
                &[theirs, stone],
            );
            in_yard(&t, s, P0);
        }),
        ("Alexi, Zephyr Mage", || {
            // "{X}{U}, {T}, Discard two cards: Return X target creatures to their owners'
            // hands." X = 2.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Alexi, Zephyr Mage");
            pay(&mut t, P0, "2U");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = owned_by(&mut t, P0, P1, "Hill Giant");
            let c = t.battlefield(P1, "Gray Ogre");
            let stone = t.battlefield(P1, "Mind Stone");
            let one = t.hand(P0, "Lightning Bolt");
            x_is(&mut t, P0, 2);
            t.answer_targets(P0, &[ob(a), ob(b)]);
            assert!(
                refused(&mut t, P0, s, "x target creatures", &[]),
                "one card to discard"
            );
            let two = t.hand(P0, "Forest");
            x_is(&mut t, P0, 2);
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "x target creatures", &[]).expect("activating");
            offers(&t, P0, &[a, b, c], &[stone]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (2, 2), "X = 2 targets");
            t.resolve_all();
            in_hand_of(&t, a, P1);
            in_hand_of(&t, b, P0);
            kept(&t, &[c, stone]);
            in_yard(&t, one, P0);
            in_yard(&t, two, P0);
        }),
        ("Hallowed Ground", || {
            // "{W}{W}: Return target nonsnow land you control to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hallowed Ground");
            pay(&mut t, P0, "WW");
            let land = owned_by(&mut t, P1, P0, "Island");
            let snow = t.battlefield(P0, "Snow-Covered Island");
            let theirs = t.battlefield(P1, "Island");
            let bear = t.battlefield(P0, "Grizzly Bears");
            bounces(
                &mut t,
                P0,
                s,
                "nonsnow land",
                land,
                &[],
                &[snow, theirs, bear],
            );
        }),
        ("Aegis Automaton", || {
            // "{4}{W}: Return another target creature you control to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aegis Automaton");
            pay(&mut t, P0, "4W");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            bounces(
                &mut t,
                P0,
                s,
                "another target creature",
                bear,
                &[],
                &[s, theirs, stone],
            );
        }),
        ("Barrin, Master Wizard", || {
            // "{2}, Sacrifice a permanent: Return target creature to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Barrin, Master Wizard");
            pay(&mut t, P0, "2");
            let fodder = t.battlefield(P0, "Glorious Anthem");
            let stone = t.battlefield(P0, "Mind Stone");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let their_stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[fodder]);
            bounces(&mut t, P0, s, "target creature", bear, &[s], &[their_stone]);
            chose_among(&t, fodder, &[fodder, stone, s], &[their_stone]);
            in_yard(&t, fodder, P0);
        }),
        ("Witch Hunter", || {
            // "{1}{W}{W}, {T}: Return target creature an opponent controls to its owner's
            // hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Witch Hunter");
            pay(&mut t, P0, "1WW");
            let bear = owned_by(&mut t, P0, P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            bounces(
                &mut t,
                P0,
                s,
                "an opponent controls",
                bear,
                &[],
                &[mine, stone],
            );
            in_hand_of(&t, bear, P0);
        }),
        ("Temporal Adept", || {
            // "{U}{U}{U}, {T}: Return target permanent to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Temporal Adept");
            pay(&mut t, P0, "UUU");
            let land = owned_by(&mut t, P1, P0, "Forest");
            let bear = t.battlefield(P1, "Grizzly Bears");
            bounces(&mut t, P0, s, "target permanent", land, &[bear, s], &[]);
            assert!(!targetable_player(&t));
        }),
        ("Riptide Laboratory", || {
            // "{1}{U}, {T}: Return target Wizard you control to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Riptide Laboratory");
            pay(&mut t, P0, "1U");
            let wiz = t.battlefield(P0, "Fugitive Wizard");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Fugitive Wizard");
            bounces(
                &mut t,
                P0,
                s,
                "wizard you control",
                wiz,
                &[],
                &[bear, theirs],
            );
        }),
        ("Coastal Drake", || {
            // "{1}{U}, {T}: Return target Kavu to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Coastal Drake");
            pay(&mut t, P0, "1U");
            let kavu = t.battlefield(P1, "Kavu Climber");
            let bear = t.battlefield(P1, "Grizzly Bears");
            bounces(&mut t, P0, s, "target kavu", kavu, &[], &[bear]);
        }),
        ("Spectral Shepherd", || {
            // "{1}{U}: Return target Spirit you control to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spectral Shepherd");
            pay(&mut t, P0, "1U");
            let spirit = t.battlefield(P0, "Hana Kami");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hana Kami");
            bounces(
                &mut t,
                P0,
                s,
                "spirit you control",
                spirit,
                &[s],
                &[bear, theirs],
            );
        }),
        ("Waterfront Bouncer", || {
            // "{U}, {T}, Discard a card: Return target creature to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Waterfront Bouncer");
            pay(&mut t, P0, "U");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "target creature", &[ob(bear)]),
                "no card to discard"
            );
            let c = t.hand(P0, "Lightning Bolt");
            bounces(&mut t, P0, s, "target creature", bear, &[], &[stone]);
            in_yard(&t, c, P0);
        }),
        ("Karakas", || {
            // "{T}: Return target legendary creature to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Karakas");
            let legend = t.battlefield(P1, "Starke of Rath");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let pandora = t.battlefield(P1, "Lunatic Pandora");
            bounces(
                &mut t,
                P0,
                s,
                "legendary creature",
                legend,
                &[],
                &[bear, pandora],
            );
        }),
        ("Tolarian Sentinel", || {
            // "{U}, {T}, Discard a card: Return target permanent you control to its
            // owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tolarian Sentinel");
            pay(&mut t, P0, "U");
            let stone = owned_by(&mut t, P1, P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Mind Stone");
            let c = t.hand(P0, "Lightning Bolt");
            bounces(
                &mut t,
                P0,
                s,
                "permanent you control",
                stone,
                &[s],
                &[theirs],
            );
            in_yard(&t, c, P0);
        }),
        ("Vedalken Mastermind", || {
            // "{U}, {T}: Return target permanent you control to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vedalken Mastermind");
            pay(&mut t, P0, "U");
            let anthem = owned_by(&mut t, P1, P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Glorious Anthem");
            bounces(
                &mut t,
                P0,
                s,
                "permanent you control",
                anthem,
                &[s],
                &[theirs],
            );
        }),
        ("Drafna, Founder of Lat-Nam", || {
            // "{1}{U}: Return target artifact you control to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Drafna, Founder of Lat-Nam");
            pay(&mut t, P0, "1U");
            let stone = owned_by(&mut t, P1, P0, "Mind Stone");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Mind Stone");
            bounces(
                &mut t,
                P0,
                s,
                "artifact you control",
                stone,
                &[],
                &[bear, theirs],
            );
        }),
        ("Mu Yanling, Celestial Wind", || {
            // "−3: Return up to two target creatures to their owners' hands."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mu Yanling, Celestial Wind");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = owned_by(&mut t, P0, P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "up to two target creatures", &[]).expect("activating");
            offers(&t, P0, &[a, b], &[stone]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 2), "up to two");
            t.resolve_all();
            in_hand_of(&t, a, P1);
            in_hand_of(&t, b, P0);
            kept(&t, &[stone]);
            assert_eq!(t.counters(s, "loyalty"), 2, "5 - 3");
        }),
        ("Heidar, Rimewind Master", || {
            // "{2}, {T}: Return target permanent to its owner's hand. Activate only if you
            // control four or more snow permanents."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Heidar, Rimewind Master");
            pay(&mut t, P0, "2");
            t.lands(P0, "Snow-Covered Island", 2);
            t.battlefield(P0, "Boreal Druid");
            t.lands(P1, "Snow-Covered Island", 2);
            let bear = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "target permanent", &[ob(bear)]),
                "three snow permanents of P0's"
            );
            t.battlefield(P0, "Phyrexian Ironfoot");
            bounces(&mut t, P0, s, "target permanent", bear, &[], &[]);
        }),
        ("Dispersing Orb", || {
            // "{3}{U}, Sacrifice a permanent: Return target permanent to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dispersing Orb");
            pay(&mut t, P0, "3U");
            let fodder = t.battlefield(P0, "Mind Stone");
            let target = owned_by(&mut t, P0, P1, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[fodder]);
            bounces(&mut t, P0, s, "target permanent", target, &[theirs], &[]);
            chose_among(&t, fodder, &[fodder, s], &[theirs]);
            in_yard(&t, fodder, P0);
        }),
        ("Surgical Skullbomb", || {
            // "{2}{U}, Sacrifice this artifact: Return target creature to its owner's
            // hand. Draw a card. Activate only as a sorcery."
            ruling!("Surgical Skullbomb", "you won't draw a card");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Surgical Skullbomb");
            pay(&mut t, P0, "2U");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "return target creature", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            bounces(&mut t, P0, s, "return target creature", bear, &[], &[stone]);
            hands(&t, &[1, 1]);
            // The target gone before it resolves: no card drawn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Surgical Skullbomb");
            pay(&mut t, P0, "2U");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let pinger = t.battlefield(P1, "Prodigal Sorcerer");
            act(&mut t, P0, s, "return target creature", &[ob(bear)]).expect("activating");
            hit(&mut t, pinger, ob(bear), 2);
            t.resolve_all();
            in_yard(&t, bear, P1);
            hands(&t, &[0, 0]);
        }),
        ("Ingenuity Engine", || {
            // "{1}, {T}, Sacrifice an artifact: Return target artifact you control to its
            // owner's hand."
            ruling!(
                "Ingenuity Engine",
                "It can even be both, although that will result only in you sacrificing Ingenuity Engine"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ingenuity Engine");
            pay(&mut t, P0, "1");
            let fodder = t.battlefield(P0, "Sol Ring");
            let stone = owned_by(&mut t, P1, P0, "Mind Stone");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[fodder]);
            bounces(
                &mut t,
                P0,
                s,
                "artifact you control",
                stone,
                &[s],
                &[bear, theirs],
            );
            chose_among(&t, fodder, &[fodder, s], &[bear, theirs]);
            in_yard(&t, fodder, P0);
            // Itself, both target and sacrificed: just sacrificed.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ingenuity Engine");
            pay(&mut t, P0, "1");
            choose(&mut t, P0, &[s]);
            run(&mut t, P0, s, "artifact you control", &[ob(s)]);
            in_yard(&t, s, P0);
            hands(&t, &[0, 0]);
        }),
        ("Recantation", || {
            // "{U}, Sacrifice this enchantment: Return up to X target permanents to their
            // owners' hands, where X is the number of verse counters on this
            // enchantment." Three counters, two chosen.
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Recantation", "verse", 3);
            pay(&mut t, P0, "U");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = owned_by(&mut t, P0, P1, "Forest");
            let c = t.battlefield(P1, "Mind Stone");
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "up to x target permanents", &[]).expect("activating");
            offers(&t, P0, &[a, b, c], &[]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 3), "up to X = 3");
            t.resolve_all();
            in_hand_of(&t, a, P1);
            in_hand_of(&t, b, P0);
            kept(&t, &[c]);
            in_yard(&t, s, P0);
        }),
        ("Keeper of the Nine Gales", || {
            // "{T}, Tap two untapped Birds you control: Return target permanent to its
            // owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Keeper of the Nine Gales");
            let b1 = t.battlefield(P0, "Birds of Paradise");
            let tapped = t.battlefield(P0, "Birds of Paradise");
            tap1(&mut t, tapped);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Birds of Paradise");
            let target = t.battlefield(P1, "Glorious Anthem");
            assert!(
                refused(&mut t, P0, s, "target permanent", &[ob(target)]),
                "one untapped Bird besides the Keeper"
            );
            let b2 = t.battlefield(P0, "Birds of Paradise");
            choose(&mut t, P0, &[b1, b2]);
            bounces(&mut t, P0, s, "target permanent", target, &[], &[]);
            chose_among(&t, b1, &[b1, b2], &[tapped, bear, theirs]);
            assert!(all_tapped(&t, &[s, b1, b2]));
            assert!(!is_tapped(&t, theirs));
        }),
        ("Tradewind Rider", || {
            // "{T}, Tap two untapped creatures you control: Return target permanent to its
            // owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tradewind Rider");
            let a = t.battlefield(P0, "Grizzly Bears");
            let tapped = t.battlefield(P0, "Grizzly Bears");
            tap1(&mut t, tapped);
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let target = t.battlefield(P1, "Glorious Anthem");
            assert!(
                refused(&mut t, P0, s, "target permanent", &[ob(target)]),
                "one untapped creature besides the Rider"
            );
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            choose(&mut t, P0, &[a, b]);
            bounces(&mut t, P0, s, "target permanent", target, &[theirs], &[]);
            chose_among(&t, a, &[a, b], &[tapped, stone, theirs]);
            assert!(all_tapped(&t, &[s, a, b]));
        }),
        ("Soratami Mirror-Mage", || {
            // "{3}, Return three lands you control to their owner's hand: Return target
            // creature to its owner's hand." One of the lands is P1's.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soratami Mirror-Mage");
            colorless(&mut t, 3);
            let l1 = t.battlefield(P0, "Island");
            let l2 = owned_by(&mut t, P1, P0, "Forest");
            t.battlefield(P1, "Island");
            let target = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "target creature", &[ob(target)]),
                "two lands to return"
            );
            kept(&t, &[l1, l2]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soratami Mirror-Mage");
            t.g.player_mut(P0)
                .mana_pool
                .add(mtg_engine::mana::Mana::new(mtg_engine::mana::ManaType::C));
            t.g.player_mut(P0)
                .mana_pool
                .add(mtg_engine::mana::Mana::new(mtg_engine::mana::ManaType::C));
            t.g.player_mut(P0)
                .mana_pool
                .add(mtg_engine::mana::Mana::new(mtg_engine::mana::ManaType::C));
            let l1 = t.battlefield(P0, "Island");
            let l2 = owned_by(&mut t, P1, P0, "Forest");
            let l3 = t.battlefield(P0, "Plains");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let their_land = t.battlefield(P1, "Island");
            let target = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[l1, l2, l3]);
            bounces(&mut t, P0, s, "target creature", target, &[], &[stone]);
            chose_among(&t, l1, &[l1, l2, l3], &[bear, their_land]);
            in_hand_of(&t, l1, P0);
            in_hand_of(&t, l2, P1);
            in_hand_of(&t, l3, P0);
            kept(&t, &[bear, their_land]);
        }),
        ("Flooded Shoreline", || {
            // "{U}{U}, Return two Islands you control to their owner's hand: Return target
            // creature to its owner's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Flooded Shoreline");
            t.g.player_mut(P0)
                .mana_pool
                .add(mtg_engine::mana::Mana::new(mtg_engine::mana::ManaType::U));
            t.g.player_mut(P0)
                .mana_pool
                .add(mtg_engine::mana::Mana::new(mtg_engine::mana::ManaType::U));
            let i1 = t.battlefield(P0, "Island");
            let forest = t.battlefield(P0, "Forest");
            let their_island = t.battlefield(P1, "Island");
            let target = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "target creature", &[ob(target)]),
                "one Island"
            );
            let i2 = t.battlefield(P0, "Snow-Covered Island");
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[i1, i2]);
            bounces(&mut t, P0, s, "target creature", target, &[], &[stone]);
            chose_among(&t, i1, &[i1, i2], &[forest, their_island]);
            in_hand_of(&t, i1, P0);
            in_hand_of(&t, i2, P0);
            kept(&t, &[forest, their_island]);
        }),
    ];
    run_rows(rows);
}

/// Whether the last target choice asked of P0 offered a player.
fn targetable_player(t: &TestGame) -> bool {
    offered(t, P0)
        .iter()
        .any(|e| matches!(e, Entity::Player(_)))
}

#[test]
fn vg2d_bounce_timing_restrictions() {
    cr!("602.2", "602.5", "400.7", "704.5m");
    let rows: &[Row] = &[
        ("Coastal Wizard", || {
            // "{T}: Return this creature and another target creature to their owners'
            // hands. Activate only during your turn, before attackers are declared." Not
            // in an additional combat phase either.
            ruling!(
                "Coastal Wizard",
                "the ability can only be activated before the beginning of the declare attackers step of the first combat phase"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Coastal Wizard");
            let s2 = t.battlefield(P0, "Coastal Wizard");
            let att = t.battlefield(P0, "Grizzly Bears");
            let bear = owned_by(&mut t, P0, P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "another target creature", &[ob(bear)]),
                "not P0's turn"
            );
            t.set_step(P0, Step::BeginningOfCombat);
            act(&mut t, P0, s, "another target creature", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear, other, s2, att], &[s, stone]);
            t.resolve_all();
            in_hand_of(&t, s, P0);
            in_hand_of(&t, bear, P0);
            kept(&t, &[other]);
            t.lands(P0, "Mountain", 4);
            declare(&mut t, &[(att, pl(P1))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.resolve_all();
            assert!(
                refused(&mut t, P0, s2, "another target creature", &[ob(other)]),
                "attackers declared"
            );
            t.advance_to(P0, Step::PostcombatMain);
            let ra = t.hand(P0, "Relentless Assault");
            t.cast(P0, ra).go();
            t.resolve_all();
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(
                refused(&mut t, P0, s2, "another target creature", &[ob(other)]),
                "the additional combat phase isn't the first"
            );
            kept(&t, &[other, s2]);
        }),
        ("Prehistoric Pet", || {
            // "{1}{W}, {T}: Return another target creature you control to its owner's
            // hand. Activate only during your turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Prehistoric Pet");
            pay(&mut t, P0, "1W");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "another target creature", &[ob(bear)]),
                "not P0's turn"
            );
            p0_main(&mut t);
            bounces(
                &mut t,
                P0,
                s,
                "another target creature",
                bear,
                &[],
                &[s, theirs, stone],
            );
        }),
        ("Shi'ar Soldier", || {
            // "{U}, {T}: Return another target permanent you control to its owner's hand.
            // Activate only during your turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shi'ar Soldier");
            pay(&mut t, P0, "U");
            let stone = owned_by(&mut t, P1, P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "another target permanent", &[ob(stone)]),
                "not P0's turn"
            );
            p0_main(&mut t);
            bounces(
                &mut t,
                P0,
                s,
                "another target permanent",
                stone,
                &[],
                &[s, theirs],
            );
        }),
        ("Rescue Girl, First Responder", || {
            // "{T}: Return another target permanent you control to its owner's hand.
            // Activate only during your turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rescue Girl, First Responder");
            let land = owned_by(&mut t, P1, P0, "Forest");
            let theirs = t.battlefield(P1, "Forest");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "another target permanent", &[ob(land)]),
                "not P0's turn"
            );
            p0_main(&mut t);
            bounces(
                &mut t,
                P0,
                s,
                "another target permanent",
                land,
                &[],
                &[s, theirs],
            );
        }),
        ("Aven Augur", || {
            // "Sacrifice this creature: Return up to two target creatures to their
            // owners' hands. Activate only during your upkeep."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aven Augur");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = owned_by(&mut t, P0, P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            t.answer_targets(P0, &[ob(a)]);
            assert!(
                refused(&mut t, P0, s, "up to two target creatures", &[]),
                "P0's main phase"
            );
            t.set_step(P1, Step::Upkeep);
            t.answer_targets(P0, &[ob(a)]);
            assert!(
                refused(&mut t, P0, s, "up to two target creatures", &[]),
                "P1's upkeep"
            );
            t.set_step(P0, Step::Upkeep);
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "up to two target creatures", &[]).expect("activating");
            offers(&t, P0, &[a, b], &[stone]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 2), "up to two");
            t.resolve_all();
            in_hand_of(&t, a, P1);
            in_hand_of(&t, b, P0);
            in_yard(&t, s, P0);
        }),
        ("Ghost Town", || {
            // "{0}: Return this land to its owner's hand. Activate only if it's not your
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ghost Town");
            assert!(
                refused(&mut t, P0, s, "return ~ to its owner", &[]),
                "P0's turn"
            );
            p1_turn(&mut t);
            run(&mut t, P0, s, "return ~ to its owner", &[]);
            in_hand_of(&t, s, P0);
        }),
        ("Essence Reliquary", || {
            // "{T}: Return another target permanent you control and all Auras you control
            // attached to it to their owner's hand. Activate only during your turn." P0's
            // Rancor goes with the creature; P1's Pacifism on it stays and is put into
            // P1's graveyard (CR 704.5m).
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Essence Reliquary");
            let bear = owned_by(&mut t, P1, P0, "Grizzly Bears");
            let rancor = t.battlefield(P0, "Rancor");
            attach(&mut t, rancor, bear);
            let pac = t.battlefield(P1, "Pacifism");
            attach(&mut t, pac, bear);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "another target permanent", &[ob(bear)]),
                "not P0's turn"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "another target permanent", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear, rancor], &[s, theirs, pac]);
            t.resolve_all();
            in_hand_of(&t, bear, P1);
            in_hand_of(&t, rancor, P0);
            kept(&t, &[theirs]);
            in_yard(&t, pac, P1);
        }),
    ];
    run_rows(rows);
}
