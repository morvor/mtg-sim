//! verified-gap-2 (chunk B): activated abilities that search a library for a kind of
//! card (continued from `vg2b_search.rs`, whose `search` helper the rows use): legendary,
//! creature, artifact, Equipment, God, Plan, Desert, Mercenary and Spider Hero cards,
//! "a card named ~", mana-value limits, any card, other players' libraries, graveyards
//! and hands searched too; with sacrifice, discard, exile, tap and counter-removal costs
//! and activation conditions.

use super::vg2b_common::*;
use super::vg2b_search::{search, search_choice, To};
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vg2b_search_to_battlefield() {
    cr!("602.2", "701.23a", "701.24a", "602.5d");
    let rows: &[Row] = &[
        ("The World Tree", || {
            // "{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}, {T}, Sacrifice ~: Search your library for any
            // number of God cards, put them onto the battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The World Tree");
            pay(&mut t, P0, "WWUUBBRRGG");
            search(
                &mut t,
                s,
                "god cards",
                &[],
                &[
                    "Hazoret the Fervent",
                    "Isamaru, Hound of Konda",
                    "Kid Loki",
                    "Grizzly Bears",
                    "Thor, Asgard's Avenger",
                ],
                &[0, 2, 4],
                &[0, 2, 4],
                To::Bf { tapped: false },
                false,
            );
        }),
        ("Knight of the Reliquary", || {
            // "{T}, Sacrifice a Forest or Plains: Search your library for a land card, put
            // it onto the battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Knight of the Reliquary");
            let island = t.battlefield(P0, "Island");
            let theirs = t.battlefield(P1, "Forest");
            let sav = t.battlefield(P0, "Savannah");
            let forest = t.battlefield(P0, "Forest");
            let plains = t.battlefield(P0, "Plains");
            choose(&mut t, P0, &[sav]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Tropical Island", "Grizzly Bears", "Wastes"],
                &[0, 2],
                &[0],
                To::Bf { tapped: false },
                false,
            );
            chose_among(&t, sav, &[sav, forest, plains], &[island, theirs]);
        }),
        ("Krosan Verge", || {
            // "{2}, {T}, Sacrifice ~: Search your library for a Forest card and a Plains
            // card, put them onto the battlefield tapped, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Krosan Verge");
            pay(&mut t, P0, "2");
            let ids = stack(&mut t, P0, &["Forest", "Plains", "Island", "Grizzly Bears"]);
            choose(&mut t, P0, &[ids[0]]);
            choose(&mut t, P0, &[ids[1]]);
            act(&mut t, P0, s, "search", &[]).expect("activating");
            t.resolve_all();
            let firsts: Vec<_> = entity_choices(&t, P0);
            assert!(firsts.iter().all(|c| !c
                .iter()
                .any(|e| same_card(&t, e, ids[2]) || same_card(&t, e, ids[3]))));
            // A Forest card, then a Plains card: each search finds only its own kind.
            let offered = |c: &Vec<Entity>, i: usize| c.iter().any(|e| same_card(&t, e, ids[i]));
            assert_eq!(firsts.len(), 2, "two searches");
            assert!(
                offered(&firsts[0], 0) && !offered(&firsts[0], 1),
                "a Forest card"
            );
            assert!(
                offered(&firsts[1], 1) && !offered(&firsts[1], 0),
                "a Plains card"
            );
            for l in &ids[..2] {
                assert!(t.on_battlefield(*l) && t.obj_now(*l).tapped);
            }
            assert!(now_in(&t, ids[2], Zone::Library(P0)));
            assert!(shuffled(&t, P0));
        }),
        ("Planar Bridge", || {
            // "{8}, {T}: Search your library for a permanent card, put it onto the
            // battlefield, then shuffle."
            ruling!(
                "Planar Bridge",
                "A permanent card is an artifact, creature, enchantment, land, or planeswalker card."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Planar Bridge");
            pay(&mut t, P0, "8");
            search(
                &mut t,
                s,
                "search",
                &[],
                &[
                    "Shock",
                    "Mind Stone",
                    "Grizzly Bears",
                    "Glorious Anthem",
                    "Forest",
                    "Ajani Goldmane",
                    "Opt",
                ],
                &[1, 2, 3, 4, 5],
                &[3],
                To::Bf { tapped: false },
                false,
            );
        }),
        ("Urza's Cave", || {
            // "{3}, {T}, Sacrifice ~: Search your library for a land card, put it onto the
            // battlefield tapped, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Urza's Cave");
            pay(&mut t, P0, "3");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Tropical Island", "Forest"],
                &[1, 2],
                &[1],
                To::Bf { tapped: true },
                false,
            );
        }),
        ("Wight of the Reliquary", || {
            // "{T}, Sacrifice another creature: Search your library for a land card, put it
            // onto the battlefield tapped, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wight of the Reliquary");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[bears]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Tropical Island"],
                &[1],
                &[1],
                To::Bf { tapped: true },
                false,
            );
            chose_among(&t, bears, &[bears], &[s, stone, theirs]);
        }),
        ("Colossal Rattlewurm", || {
            // "{1}{G}, Exile ~ from your graveyard: Search your library for a Desert card,
            // put it onto the battlefield tapped, then shuffle."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "1G");
            let s = t.graveyard(P0, "Colossal Rattlewurm");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Forest", "Painted Bluffs", "Grizzly Bears"],
                &[1],
                &[1],
                To::Bf { tapped: true },
                false,
            );
            assert!(now_in(&t, s, Zone::Exile));
        }),
        ("Elvish Clancaller", || {
            // "{4}{G}{G}, {T}: Search your library for a card named ~, put it onto the
            // battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elvish Clancaller");
            pay(&mut t, P0, "4GG");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Llanowar Elves", "Elvish Clancaller"],
                &[1],
                &[1],
                To::Bf { tapped: false },
                false,
            );
        }),
        ("Whisper Squad", || {
            // "{1}{B}: Search your library for a card named ~, put it onto the battlefield
            // tapped, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Whisper Squad");
            pay(&mut t, P0, "1B");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Whisper Squad"],
                &[1],
                &[1],
                To::Bf { tapped: true },
                false,
            );
        }),
        ("Templar Knight", || {
            // "{W}, Tap five untapped attacking creatures you control named Templar Knight:
            // Search your library for a legendary artifact card, put it onto the
            // battlefield, then shuffle."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "W");
            let ks: Vec<ObjectId> = (0..5)
                .map(|_| t.battlefield(P0, "Templar Knight"))
                .collect();
            let idle = t.battlefield(P0, "Templar Knight");
            let other = t.battlefield(P0, "Grizzly Bears");
            let mut att = ks[..4].to_vec();
            att.push(other);
            attacking(&mut t, &att);
            assert!(
                refused(&mut t, P0, ks[0], "search", &[]),
                "four attacking Templar Knights"
            );
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "W");
            let ks: Vec<ObjectId> = (0..5)
                .map(|_| t.battlefield(P0, "Templar Knight"))
                .collect();
            let idle2 = t.battlefield(P0, "Templar Knight");
            let other = t.battlefield(P0, "Grizzly Bears");
            let mut att = ks.clone();
            att.push(other);
            attacking(&mut t, &att);
            choose(&mut t, P0, &ks);
            search(
                &mut t,
                ks[0],
                "search",
                &[],
                &[
                    "Sword of the Chosen",
                    "Mind Stone",
                    "Isamaru, Hound of Konda",
                ],
                &[0],
                &[0],
                To::Bf { tapped: false },
                false,
            );
            chose_among(&t, ks[0], &ks, &[idle2, other]);
            let _ = idle;
        }),
        ("Bilbo, Birthday Celebrant", || {
            // "{2}{W}{B}{G}, {T}, Exile Bilbo: Search your library for any number of
            // creature cards, put them onto the battlefield, then shuffle. Activate only if
            // you have 111 or more life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bilbo, Birthday Celebrant");
            pay(&mut t, P0, "2WBG");
            t.g.players[0].life = 110;
            t.g.players[1].life = 200;
            assert!(refused(&mut t, P0, s, "search", &[]), "110 life");
            t.g.players[0].life = 111;
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Shock", "Hill Giant", "Mind Stone"],
                &[0, 2],
                &[0, 2],
                To::Bf { tapped: false },
                false,
            );
            assert!(now_in(&t, s, Zone::Exile));
        }),
        ("Magda, Brazen Outlaw", || {
            // "Sacrifice five Treasures: Search your library for an artifact or Dragon card,
            // put that card onto the battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Magda, Brazen Outlaw");
            let tr: Vec<ObjectId> = (0..4).map(|_| predef(&mut t, P0, "Treasure")).collect();
            let food = predef(&mut t, P0, "Food");
            let theirs = predef(&mut t, P1, "Treasure");
            assert!(refused(&mut t, P0, s, "search", &[]), "four Treasures");
            let mut tr = tr;
            tr.push(predef(&mut t, P0, "Treasure"));
            choose(&mut t, P0, &tr);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Mind Stone", "Rorix Bladewing", "Grizzly Bears", "Forest"],
                &[0, 1],
                &[1],
                To::Bf { tapped: false },
                false,
            );
            chose_among(&t, tr[0], &tr, &[food, theirs]);
        }),
        ("Bog Glider", || {
            // "{T}, Sacrifice a land: Search your library for a Mercenary permanent card
            // with mana value 2 or less, put it onto the battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bog Glider");
            let stone = t.battlefield(P0, "Mind Stone");
            let land = t.battlefield(P0, "Swamp");
            choose(&mut t, P0, &[land]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Goblin Turncoat", "Bog Glider", "Grizzly Bears"],
                &[0],
                &[0],
                To::Bf { tapped: false },
                false,
            );
            chose_among(&t, land, &[land], &[stone]);
        }),
        ("Fiend Artisan", || {
            // "{X}{B/G}, {T}, Sacrifice another creature: Search your library for a
            // creature card with mana value X or less, put it onto the battlefield, then
            // shuffle. Activate only as a sorcery."
            ruling!(
                "Fiend Artisan",
                "If a card in a player's library has {X} in its mana cost, X is considered to be 0."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fiend Artisan");
            pay(&mut t, P0, "1B");
            let stone = t.battlefield(P0, "Mind Stone");
            let bears = t.battlefield(P0, "Grizzly Bears");
            p1_turn(&mut t);
            x_is(&mut t, P0, 1);
            assert!(refused(&mut t, P0, s, "search", &[]), "only as a sorcery");
            p0_main(&mut t);
            x_is(&mut t, P0, 1);
            choose(&mut t, P0, &[bears]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &[
                    "Hangarback Walker",
                    "Llanowar Elves",
                    "Grizzly Bears",
                    "Shock",
                ],
                &[0, 1],
                &[1],
                To::Bf { tapped: false },
                false,
            );
            chose_among(&t, bears, &[bears], &[s, stone]);
        }),
        ("Vexing Puzzlebox", || {
            // "{T}, Remove 100 charge counters from ~: Search your library for an artifact
            // card, put that card onto the battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vexing Puzzlebox");
            add_counters(&mut t, s, "charge", 99);
            assert!(refused(&mut t, P0, s, "search", &[]), "99 counters");
            add_counters(&mut t, s, "charge", 3);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Mind Stone", "Ornithopter"],
                &[1, 2],
                &[1],
                To::Bf { tapped: false },
                false,
            );
            assert_eq!(t.counters(s, "charge"), 2);
        }),
        ("Shadow-Rite Priest", || {
            // "{3}{B}{B}, {T}, Sacrifice another Cleric: Search your library for a black
            // creature card, put it onto the battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shadow-Rite Priest");
            pay(&mut t, P0, "3BB");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Stern Judge");
            assert!(refused(&mut t, P0, s, "search", &[]), "no other Cleric");
            let cleric = t.battlefield(P0, "Stern Judge");
            choose(&mut t, P0, &[cleric]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Vampire Interloper", "Doom Blade"],
                &[1],
                &[1],
                To::Bf { tapped: false },
                false,
            );
            chose_among(&t, cleric, &[cleric], &[s, bears, theirs]);
        }),
        ("Lifespinner", || {
            // "{T}, Sacrifice three Spirits: Search your library for a legendary Spirit
            // permanent card, put it onto the battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lifespinner");
            let a = t.battlefield(P0, "Kami of Ancient Law");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Kami of Ancient Law");
            assert!(
                refused(&mut t, P0, s, "search", &[]),
                "two Spirits (Lifespinner is one)"
            );
            let b = t.battlefield(P0, "Kami of Ancient Law");
            let c = t.battlefield(P0, "Kami of Ancient Law");
            choose(&mut t, P0, &[a, b, c]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &[
                    "Kami of Ancient Law",
                    "Mannichi, the Fevered Dream",
                    "Isamaru, Hound of Konda",
                ],
                &[1],
                &[1],
                To::Bf { tapped: false },
                false,
            );
            chose_among(&t, a, &[a, b, c, s], &[bears, theirs]);
        }),
        ("Honored Knight-Captain", || {
            // "{4}{W}{W}, Sacrifice ~: Search your library for an Equipment card, put it
            // onto the battlefield, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Honored Knight-Captain");
            pay(&mut t, P0, "4WW");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Mind Stone", "Short Sword", "Holy Strength"],
                &[1],
                &[1],
                To::Bf { tapped: false },
                false,
            );
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
        }),
        ("Elspeth, Undaunted Hero", || {
            // "−2: Search your library and/or graveyard for a card named Sunlit Hoplite and
            // put it onto the battlefield. If you search your library this way, shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elspeth, Undaunted Hero");
            let gy = t.graveyard(P0, "Sunlit Hoplite");
            let ids = search(
                &mut t,
                s,
                "sunlit hoplite",
                &[],
                &["Grizzly Bears", "Sunlit Hoplite"],
                &[1],
                &[1],
                To::Bf { tapped: false },
                false,
            );
            assert!(
                search_choice(&t, &ids).iter().any(|e| same_card(&t, e, gy)),
                "the graveyard's Hoplite found too"
            );
            assert!(now_in(&t, gy, Zone::Graveyard(P0)), "not the one chosen");
            assert_eq!(t.counters(s, "loyalty"), 3);
            // The graveyard alone: the library isn't searched, so it isn't shuffled.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elspeth, Undaunted Hero");
            let lib = stack(&mut t, P0, &["Sunlit Hoplite"]);
            let gy = t.graveyard(P0, "Sunlit Hoplite");
            t.answer_yes(P0, false);
            choose(&mut t, P0, &[gy]);
            act(&mut t, P0, s, "sunlit hoplite", &[]).expect("activating");
            t.resolve_all();
            assert!(t.on_battlefield(gy), "from the graveyard");
            assert_eq!(top_n(&t, P0, 1), vec![lib[0]], "the library unsearched");
            assert!(!shuffled(&t, P0), "and unshuffled");
        }),
        ("Gate to the Afterlife", || {
            // "{2}, {T}, Sacrifice ~: Search your graveyard, hand, and/or library for a card
            // named God-Pharaoh's Gift and put it onto the battlefield. If you search your
            // library this way, shuffle. Activate only if there are six or more creature
            // cards in your graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gate to the Afterlife");
            pay(&mut t, P0, "2");
            for _ in 0..5 {
                t.graveyard(P0, "Grizzly Bears");
            }
            t.graveyard(P0, "Shock");
            for _ in 0..6 {
                t.graveyard(P1, "Grizzly Bears");
            }
            assert!(
                refused(&mut t, P0, s, "god-pharaoh", &[]),
                "five creature cards"
            );
            t.graveyard(P0, "Hill Giant");
            let in_hand = t.hand(P0, "God-Pharaoh's Gift");
            let in_yard = t.graveyard(P0, "God-Pharaoh's Gift");
            let ids = search(
                &mut t,
                s,
                "god-pharaoh",
                &[],
                &["Grizzly Bears", "God-Pharaoh's Gift"],
                &[1],
                &[1],
                To::Bf { tapped: false },
                false,
            );
            let c = search_choice(&t, &ids);
            assert!(
                c.iter().any(|e| same_card(&t, e, in_hand))
                    && c.iter().any(|e| same_card(&t, e, in_yard)),
                "the hand's and the graveyard's Gift found too"
            );
            // The hand alone: the library isn't searched, so it isn't shuffled.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gate to the Afterlife");
            pay(&mut t, P0, "2");
            for _ in 0..6 {
                t.graveyard(P0, "Grizzly Bears");
            }
            let lib = stack(&mut t, P0, &["God-Pharaoh's Gift"]);
            let in_hand = t.hand(P0, "God-Pharaoh's Gift");
            t.answer_yes(P0, false);
            choose(&mut t, P0, &[in_hand]);
            act(&mut t, P0, s, "god-pharaoh", &[]).expect("activating");
            t.resolve_all();
            assert!(t.on_battlefield(in_hand), "from the hand");
            assert_eq!(top_n(&t, P0, 1), vec![lib[0]], "the library unsearched");
            assert!(!shuffled(&t, P0), "and unshuffled");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_search_to_hand() {
    cr!("602.2", "701.23a", "701.20a", "602.5d", "702.178a");
    let rows: &[Row] = &[
        ("Dragonstorm Forecaster", || {
            // "{2}, {T}: Search your library for a card named Dragonstorm Globe or
            // Boulderborn Dragon, reveal it, put it into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dragonstorm Forecaster");
            pay(&mut t, P0, "2");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Dragonstorm Globe", "Rorix Bladewing", "Boulderborn Dragon"],
                &[0, 2],
                &[2],
                To::Hand,
                true,
            );
        }),
        ("Axgard Armory", || {
            // "{1}{R}{R}{W}, {T}, Sacrifice ~: Search your library for an Aura card and/or an
            // Equipment card, reveal them, put them into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Axgard Armory");
            pay(&mut t, P0, "1RRW");
            let ids = stack(
                &mut t,
                P0,
                &[
                    "Holy Strength",
                    "Short Sword",
                    "Glorious Anthem",
                    "Mind Stone",
                ],
            );
            choose(&mut t, P0, &[ids[0]]);
            choose(&mut t, P0, &[ids[1]]);
            act(&mut t, P0, s, "search", &[]).expect("activating");
            t.resolve_all();
            let cs = entity_choices(&t, P0);
            for c in &cs {
                assert!(!c
                    .iter()
                    .any(|e| same_card(&t, e, ids[2]) || same_card(&t, e, ids[3])));
            }
            // An Aura card, then an Equipment card: each search finds only its own kind.
            let offered = |c: &Vec<Entity>, i: usize| c.iter().any(|e| same_card(&t, e, ids[i]));
            assert_eq!(cs.len(), 2, "two searches");
            assert!(offered(&cs[0], 0) && !offered(&cs[0], 1), "an Aura card");
            assert!(
                offered(&cs[1], 1) && !offered(&cs[1], 0),
                "an Equipment card"
            );
            all_in(&t, &ids[..2], Zone::Hand(P0));
            assert!(shuffled(&t, P0));
            let log = t.dump_log();
            assert!(log.contains("reveals Holy Strength") && log.contains("reveals Short Sword"));
        }),
        ("Captain Sisay", || {
            // "{T}: Search your library for a legendary card, reveal that card, put it into
            // your hand, then shuffle."
            ruling!(
                "Captain Sisay",
                "you don't have to find the card if you don't want to"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Captain Sisay");
            search(
                &mut t,
                s,
                "search",
                &[],
                &[
                    "Grizzly Bears",
                    "Mirror of Galadriel",
                    "Isamaru, Hound of Konda",
                ],
                &[1, 2],
                &[1],
                To::Hand,
                true,
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Captain Sisay");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Mirror of Galadriel"],
                &[1],
                &[],
                To::Hand,
                false,
            );
        }),
        ("Survival of the Fittest", || {
            // "{G}, Discard a creature card: Search your library for a creature card, reveal
            // that card, put it into your hand, then shuffle."
            ruling!(
                "Survival of the Fittest",
                "you don’t have to find the card if you don’t want to"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Survival of the Fittest");
            pay(&mut t, P0, "GG");
            let shock = t.hand(P0, "Shock");
            assert!(refused(&mut t, P0, s, "search", &[]), "no creature card");
            let c = t.hand(P0, "Hill Giant");
            choose(&mut t, P0, &[c]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Mind Stone", "Grizzly Bears", "Forest"],
                &[1],
                &[1],
                To::Hand,
                true,
            );
            chose_among(&t, c, &[c], &[shock]);
            let c2 = t.hand(P0, "Hill Giant");
            choose(&mut t, P0, &[c2]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Mind Stone", "Savannah Lions"],
                &[1],
                &[],
                To::Hand,
                false,
            );
        }),
        ("Fauna Shaman", || {
            // "{G}, {T}, Discard a creature card: Search your library for a creature card,
            // reveal it, put it into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fauna Shaman");
            pay(&mut t, P0, "G");
            let shock = t.hand(P0, "Shock");
            let c = t.hand(P0, "Hill Giant");
            choose(&mut t, P0, &[c]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Mind Stone", "Grizzly Bears"],
                &[1],
                &[1],
                To::Hand,
                true,
            );
            chose_among(&t, c, &[c], &[shock]);
        }),
        ("Weathered Wayfarer", || {
            // "{W}, {T}: Search your library for a land card, reveal it, put it into your
            // hand, then shuffle. Activate only if an opponent controls more lands than
            // you."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Weathered Wayfarer");
            pay(&mut t, P0, "W");
            t.lands(P1, "Forest", 1);
            assert!(
                refused(&mut t, P0, s, "search", &[]),
                "the same number of lands"
            );
            t.lands(P1, "Forest", 1);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Tropical Island", "Forest"],
                &[1, 2],
                &[1],
                To::Hand,
                true,
            );
        }),
        ("Night Dealings", || {
            // "{2}{B}{B}, Remove X theft counters from ~: Search your library for a nonland
            // card with mana value X, reveal it, put it into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Night Dealings");
            pay(&mut t, P0, "2BB");
            add_counters(&mut t, s, "theft", 5);
            x_is(&mut t, P0, 3);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Gray Ogre", "Hill Giant", "Forest"],
                &[1],
                &[1],
                To::Hand,
                true,
            );
            assert_eq!(t.counters(s, "theft"), 2);
        }),
        ("Radioactive Spider", || {
            // "{2}, Sacrifice ~: Search your library for a Spider Hero card, reveal it, put
            // it into your hand, then shuffle. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Radioactive Spider");
            pay(&mut t, P0, "2");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "search", &[]), "only as a sorcery");
            p0_main(&mut t);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Ant-Man, Scott Lang", "Spider-Punk", "Radioactive Spider"],
                &[1],
                &[1],
                To::Hand,
                true,
            );
        }),
        ("Ring of Three Wishes", || {
            // "{5}, {T}, Remove a wish counter from ~: Search your library for a card, put
            // that card into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ring of Three Wishes");
            pay(&mut t, P0, "5");
            assert!(refused(&mut t, P0, s, "search", &[]), "no wish counter");
            add_counters(&mut t, s, "wish", 2);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Shock", "Forest"],
                &[0, 1],
                &[1],
                To::Hand,
                false,
            );
            assert_eq!(t.counters(s, "wish"), 1);
        }),
        ("Planar Portal", || {
            // "{6}, {T}: Search your library for a card, put that card into your hand, then
            // shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Planar Portal");
            pay(&mut t, P0, "6");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Shock", "Forest"],
                &[0, 1],
                &[0],
                To::Hand,
                false,
            );
        }),
        ("Razaketh, the Foulblooded", || {
            // "Pay 2 life, Sacrifice another creature: Search your library for a card, put
            // that card into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Razaketh, the Foulblooded");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[bears]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Shock", "Forest"],
                &[0, 1],
                &[0],
                To::Hand,
                false,
            );
            chose_among(&t, bears, &[bears], &[s, stone, theirs]);
            lives(&t, &[18, 20]);
        }),
        ("Hour of Victory", || {
            // "Max speed — {1}{B}, Sacrifice ~: Search your library for a card, put it into
            // your hand, then shuffle. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hour of Victory");
            pay(&mut t, P0, "1B");
            t.g.players[0].speed = Some(3);
            t.g.players[1].speed = Some(4);
            assert!(
                super::structure_activated_2::lacks(&mut t, s, "search"),
                "speed 3"
            );
            t.g.players[0].speed = Some(4);
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "search", &[]), "only as a sorcery");
            p0_main(&mut t);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Shock", "Forest"],
                &[0, 1],
                &[0],
                To::Hand,
                false,
            );
        }),
        ("Steelshaper Apprentice", || {
            // "{W}, {T}, Return ~ to its owner's hand: Search your library for an Equipment
            // card, reveal that card, put it into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Steelshaper Apprentice");
            pay(&mut t, P0, "W");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Mind Stone", "Short Sword", "Holy Strength"],
                &[1],
                &[1],
                To::Hand,
                true,
            );
            assert!(now_in(&t, s, Zone::Hand(P0)), "returned as the cost");
        }),
        ("Artificer's Intuition", || {
            // "{U}, Discard an artifact card: Search your library for an artifact card with
            // mana value 1 or less, reveal it, put it into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Artificer's Intuition");
            pay(&mut t, P0, "U");
            let bears = t.hand(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "search", &[]), "no artifact card");
            let a = t.hand(P0, "Mind Stone");
            choose(&mut t, P0, &[a]);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Ornithopter", "Mind Stone", "Sol Ring", "Grizzly Bears"],
                &[0, 2],
                &[2],
                To::Hand,
                true,
            );
            chose_among(&t, a, &[a], &[bears]);
        }),
        ("The Masters of Evil", || {
            // "{1}{B}, Discard ~: Search your library for a Plan card, reveal it, put it
            // into your hand, then shuffle."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "1B");
            let s = t.hand(P0, "The Masters of Evil");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Glorious Anthem", "Political Triumph"],
                &[1],
                &[1],
                To::Hand,
                true,
            );
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
        }),
        ("Trustworthy Scout", || {
            // "{1}{W}, Exile ~ from your graveyard: Search your library for a card named ~,
            // reveal it, put it into your hand, then shuffle."
            let mut t = TestGame::new(2);
            pay(&mut t, P0, "1W");
            let s = t.graveyard(P0, "Trustworthy Scout");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Savannah Lions", "Trustworthy Scout"],
                &[1],
                &[1],
                To::Hand,
                true,
            );
            assert!(now_in(&t, s, Zone::Exile));
        }),
        ("Realm Seekers", || {
            // "{2}{G}, Remove a +1/+1 counter from ~: Search your library for a land card,
            // reveal it, put it into your hand, then shuffle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Realm Seekers");
            pay(&mut t, P0, "2G2G");
            assert!(refused(&mut t, P0, s, "search", &[]), "no +1/+1 counter");
            add_counters(&mut t, s, "+1/+1", 2);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Tropical Island"],
                &[1],
                &[1],
                To::Hand,
                true,
            );
            assert_eq!(t.counters(s, "+1/+1"), 1);
        }),
        ("Wild Research", || {
            // "{1}{U}: Search your library for an instant card and reveal that card. Put it
            // into your hand, then discard a card at random. Then shuffle."
            ruling!(
                "Wild Research",
                "You do not have to find an enchantment or instant card if you do not want to."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wild Research");
            pay(&mut t, P0, "1U1U");
            let ids = stack(&mut t, P0, &["Glorious Anthem", "Shock", "Divination"]);
            choose(&mut t, P0, &[ids[1]]);
            act(&mut t, P0, s, "instant card", &[]).expect("activating");
            t.resolve_all();
            let c = search_choice(&t, &ids);
            assert!(c.iter().any(|e| same_card(&t, e, ids[1])));
            assert!(!c
                .iter()
                .any(|e| same_card(&t, e, ids[0]) || same_card(&t, e, ids[2])));
            assert!(t.dump_log().contains("reveals Shock"));
            // The only card in hand is the one found: it's the one discarded at random.
            assert!(now_in(&t, ids[1], Zone::Graveyard(P0)));
            all_in(&t, &[ids[0], ids[2]], Zone::Library(P0));
            assert!(shuffled(&t, P0));
            hands(&t, &[0, 0]);
            // Finding nothing: the card in hand is still discarded at random.
            let old = t.hand(P0, "Grizzly Bears");
            stack(&mut t, P0, &["Shock"]);
            choose(&mut t, P0, &[]);
            act(&mut t, P0, s, "instant card", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, old, Zone::Graveyard(P0)));
            hands(&t, &[0, 0]);
            assert!(
                entity_choices(&t, P0)
                    .iter()
                    .all(|c| !c.iter().any(|e| same_card(&t, e, old))),
                "at random"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_search_elsewhere() {
    cr!("602.2", "701.23a", "701.24a");
    let rows: &[Row] = &[
        ("Oriq Loremage", || {
            // "{T}: Search your library for a card, put it into your graveyard, then
            // shuffle. If it's an instant or sorcery card, put a +1/+1 counter on ~."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Oriq Loremage");
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Shock"],
                &[0, 1],
                &[0],
                To::Yard,
                false,
            );
            assert_eq!(t.counters(s, "+1/+1"), 0, "a creature card");
            t.g.untap(s);
            search(
                &mut t,
                s,
                "search",
                &[],
                &["Grizzly Bears", "Shock"],
                &[0, 1],
                &[1],
                To::Yard,
                false,
            );
            assert_eq!(t.counters(s, "+1/+1"), 1, "an instant card");
        }),
        ("Supreme Inquisitor", || {
            // "Tap five untapped Wizards you control: Search target player's library for up
            // to five cards and exile them. Then that player shuffles."
            ruling!(
                "Supreme Inquisitor",
                "You may tap any untapped permanents you control with the appropriate creature type (including this creature)"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Supreme Inquisitor");
            let mut wz = vec![s];
            for _ in 0..3 {
                wz.push(t.battlefield(P0, "Prodigal Sorcerer"));
            }
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Prodigal Sorcerer");
            assert!(refused(&mut t, P0, s, "exile", &[pl(P1)]), "four Wizards");
            wz.push(t.battlefield_sick(P0, "Prodigal Sorcerer"));
            let lib = stack(&mut t, P1, &["Shock", "Forest", "Grizzly Bears"]);
            choose(&mut t, P0, &wz);
            choose(&mut t, P0, &[lib[0], lib[2]]);
            act(&mut t, P0, s, "exile", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            chose_among(&t, s, &wz, &[bears, theirs]);
            t.resolve_all();
            assert!(now_in(&t, lib[0], Zone::Exile) && now_in(&t, lib[2], Zone::Exile));
            assert!(now_in(&t, lib[1], Zone::Library(P1)));
            assert!(shuffled(&t, P1) && !shuffled(&t, P0));
            let c = search_choice(&t, &lib);
            assert!(c.iter().any(|e| same_card(&t, e, lib[1])), "any card");
        }),
    ];
    run_rows(rows);
}
