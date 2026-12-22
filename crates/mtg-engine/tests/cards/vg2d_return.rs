//! verified-gap-2 (chunk D): activated abilities that return target cards from a
//! graveyard to their owner's hand. Each row checks the card is in its owner's hand (a new
//! object, CR 400.7), a decoy card of each kind the target restriction excludes (and the
//! same kind in an opponent's graveyard where it says "your graveyard") not offered and
//! left where it was, each cost's filter and each activation restriction.

use super::vg2d_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vg2d_return_target_card_to_hand() {
    cr!("602.2", "115.1c", "400.7");
    let rows: &[Row] = &[
        ("Myr Reservoir", || {
            // "{3}, {T}: Return target Myr card from your graveyard to your hand."
            ruling!(
                "Myr Reservoir",
                "For example, Myr Reservoir itself is not a Myr."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myr Reservoir");
            pay(&mut t, P0, "3");
            let myr = t.graveyard(P0, "Silver Myr");
            let other = t.graveyard(P0, "Myr Reservoir");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Silver Myr");
            returns(
                &mut t,
                P0,
                s,
                "target myr card",
                myr,
                &[],
                &[other, bear, theirs],
            );
        }),
        ("Malevolent Awakening", || {
            // "{1}{B}{B}, Sacrifice a creature: Return target creature card from your
            // graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Malevolent Awakening");
            pay(&mut t, P0, "1BB");
            let stone = t.battlefield(P0, "Mind Stone");
            let card = t.graveyard(P0, "Hill Giant");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "creature card", &[ob(card)]),
                "no creature to sacrifice"
            );
            let fodder = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[fodder]);
            returns(&mut t, P0, s, "creature card", card, &[], &[bolt, theirs]);
            chose_among(&t, fodder, &[fodder], &[stone]);
            in_yard(&t, fodder, P0);
        }),
        ("Scribe of the Mindful", || {
            // "{1}, {T}, Sacrifice this creature: Return target instant or sorcery card
            // from your graveyard to your hand." Each, in its own game.
            for sorcery in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Scribe of the Mindful");
                pay(&mut t, P0, "1");
                let bolt = t.graveyard(P0, "Lightning Bolt");
                let div = t.graveyard(P0, "Divination");
                let bear = t.graveyard(P0, "Grizzly Bears");
                let theirs = t.graveyard(P1, "Lightning Bolt");
                let (target, also) = if sorcery { (div, bolt) } else { (bolt, div) };
                returns(
                    &mut t,
                    P0,
                    s,
                    "instant or sorcery",
                    target,
                    &[also],
                    &[bear, theirs],
                );
                in_yard(&t, s, P0);
            }
        }),
        ("Marwyn, the Preserver", || {
            // "{2}: Return target land card from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Marwyn, the Preserver");
            pay(&mut t, P0, "2");
            let land = t.graveyard(P0, "Forest");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Forest");
            returns(
                &mut t,
                P0,
                s,
                "target land card",
                land,
                &[],
                &[bear, theirs],
            );
        }),
        ("Professor Zei, Anthropologist", || {
            // "{1}, {T}, Sacrifice Professor Zei: Return target instant or sorcery card
            // from your graveyard to your hand. Activate only during your turn."
            for sorcery in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Professor Zei, Anthropologist");
                pay(&mut t, P0, "1");
                let bolt = t.graveyard(P0, "Lightning Bolt");
                let div = t.graveyard(P0, "Divination");
                let bear = t.graveyard(P0, "Grizzly Bears");
                let theirs = t.graveyard(P1, "Divination");
                let (target, also) = if sorcery { (div, bolt) } else { (bolt, div) };
                p1_turn(&mut t);
                assert!(
                    refused(&mut t, P0, s, "instant or sorcery", &[ob(target)]),
                    "only during P0's turn"
                );
                p0_main(&mut t);
                returns(
                    &mut t,
                    P0,
                    s,
                    "instant or sorcery",
                    target,
                    &[also],
                    &[bear, theirs],
                );
            }
        }),
        ("Argivian Archaeologist", || {
            // "{W}{W}, {T}: Return target artifact card from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Argivian Archaeologist");
            pay(&mut t, P0, "WW");
            let stone = t.graveyard(P0, "Mind Stone");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Mind Stone");
            returns(
                &mut t,
                P0,
                s,
                "target artifact card",
                stone,
                &[],
                &[bear, theirs],
            );
        }),
        ("Buried Ruin", || {
            // "{2}, {T}, Sacrifice this land: Return target artifact card from your
            // graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Buried Ruin");
            pay(&mut t, P0, "2");
            let memnite = t.graveyard(P0, "Memnite");
            let anthem = t.graveyard(P0, "Glorious Anthem");
            let theirs = t.graveyard(P1, "Memnite");
            returns(
                &mut t,
                P0,
                s,
                "target artifact card",
                memnite,
                &[],
                &[anthem, theirs],
            );
            in_yard(&t, s, P0);
        }),
        ("Salvage Scout", || {
            // "{W}, Sacrifice this creature: Return target artifact card from your
            // graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Salvage Scout");
            pay(&mut t, P0, "W");
            let stone = t.graveyard(P0, "Mind Stone");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Mind Stone");
            returns(
                &mut t,
                P0,
                s,
                "target artifact card",
                stone,
                &[],
                &[bear, theirs],
            );
            in_yard(&t, s, P0);
        }),
        ("Rootwater Diver", || {
            // "{T}, Sacrifice this creature: Return target artifact card from your
            // graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rootwater Diver");
            let stone = t.graveyard(P0, "Sol Ring");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Sol Ring");
            returns(
                &mut t,
                P0,
                s,
                "target artifact card",
                stone,
                &[],
                &[bear, theirs],
            );
            in_yard(&t, s, P0);
        }),
        ("Tragic Poet", || {
            // "{T}, Sacrifice this creature: Return target enchantment card from your
            // graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tragic Poet");
            let anthem = t.graveyard(P0, "Glorious Anthem");
            let stone = t.graveyard(P0, "Mind Stone");
            let theirs = t.graveyard(P1, "Glorious Anthem");
            returns(
                &mut t,
                P0,
                s,
                "target enchantment card",
                anthem,
                &[],
                &[stone, theirs],
            );
            in_yard(&t, s, P0);
        }),
        ("Adun Oakenshield", || {
            // "{B}{R}{G}, {T}: Return target creature card from your graveyard to your
            // hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Adun Oakenshield");
            pay(&mut t, P0, "BRG");
            let card = t.graveyard(P0, "Hill Giant");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Hill Giant");
            returns(&mut t, P0, s, "creature card", card, &[], &[bolt, theirs]);
            assert!(is_tapped(&t, s));
        }),
        ("Corpse Hauler", || {
            // "{2}{B}, Sacrifice this creature: Return target creature card from your
            // graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Corpse Hauler");
            pay(&mut t, P0, "2B");
            let card = t.graveyard(P0, "Hill Giant");
            let stone = t.graveyard(P0, "Mind Stone");
            let theirs = t.graveyard(P1, "Hill Giant");
            returns(&mut t, P0, s, "creature card", card, &[], &[stone, theirs]);
            in_yard(&t, s, P0);
        }),
        ("Undertaker", || {
            // "{B}, {T}, Discard a card: Return target creature card from your graveyard
            // to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Undertaker");
            pay(&mut t, P0, "B");
            let card = t.graveyard(P0, "Hill Giant");
            let stone = t.graveyard(P0, "Mind Stone");
            let theirs = t.graveyard(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "creature card", &[ob(card)]),
                "no card to discard"
            );
            let c = t.hand(P0, "Lightning Bolt");
            returns(&mut t, P0, s, "creature card", card, &[], &[stone, theirs]);
            in_yard(&t, c, P0);
            hands(&t, &[1, 0]);
        }),
        ("Phyrexian Reclamation", || {
            // "{1}{B}, Pay 2 life: Return target creature card from your graveyard to your
            // hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Phyrexian Reclamation");
            pay(&mut t, P0, "1B");
            let card = t.graveyard(P0, "Hill Giant");
            let stone = t.graveyard(P0, "Mind Stone");
            let theirs = t.graveyard(P1, "Hill Giant");
            returns(&mut t, P0, s, "creature card", card, &[], &[stone, theirs]);
            lives(&t, &[18, 20]);
        }),
        ("Groundskeeper", || {
            // "{1}{G}: Return target basic land card from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Groundskeeper");
            pay(&mut t, P0, "1G");
            let basic = t.graveyard(P0, "Island");
            let ruin = t.graveyard(P0, "Strip Mine");
            let theirs = t.graveyard(P1, "Island");
            returns(
                &mut t,
                P0,
                s,
                "basic land card",
                basic,
                &[],
                &[ruin, theirs],
            );
        }),
        ("Hana Kami", || {
            // "{1}{G}, Sacrifice this creature: Return target Arcane card from your
            // graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hana Kami");
            pay(&mut t, P0, "1G");
            let arcane = t.graveyard(P0, "Glacial Ray");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Glacial Ray");
            returns(&mut t, P0, s, "arcane card", arcane, &[], &[bolt, theirs]);
        }),
        ("Petrified Field", || {
            // "{T}, Sacrifice this land: Return target land card from your graveyard to
            // your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Petrified Field");
            let land = t.graveyard(P0, "Strip Mine");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Forest");
            returns(
                &mut t,
                P0,
                s,
                "target land card",
                land,
                &[],
                &[bear, theirs],
            );
            in_yard(&t, s, P0);
        }),
        ("Pillardrop Warden", || {
            // "{2}, {T}, Sacrifice this creature: Return target instant or sorcery card
            // from your graveyard to your hand. Activate only as a sorcery."
            for sorcery in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Pillardrop Warden");
                pay(&mut t, P0, "2");
                let bolt = t.graveyard(P0, "Lightning Bolt");
                let div = t.graveyard(P0, "Divination");
                let bear = t.graveyard(P0, "Grizzly Bears");
                let theirs = t.graveyard(P1, "Lightning Bolt");
                let (target, also) = if sorcery { (div, bolt) } else { (bolt, div) };
                p1_turn(&mut t);
                assert!(
                    refused(&mut t, P0, s, "instant or sorcery", &[ob(target)]),
                    "only as a sorcery"
                );
                p0_main(&mut t);
                returns(
                    &mut t,
                    P0,
                    s,
                    "instant or sorcery",
                    target,
                    &[also],
                    &[bear, theirs],
                );
            }
        }),
        ("Hanna, Ship's Navigator", || {
            // "{1}{W}{U}, {T}: Return target artifact or enchantment card from your
            // graveyard to your hand."
            for ench in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Hanna, Ship's Navigator");
                pay(&mut t, P0, "1WU");
                let stone = t.graveyard(P0, "Mind Stone");
                let anthem = t.graveyard(P0, "Glorious Anthem");
                let bear = t.graveyard(P0, "Grizzly Bears");
                let theirs = t.graveyard(P1, "Mind Stone");
                let (target, also) = if ench {
                    (anthem, stone)
                } else {
                    (stone, anthem)
                };
                returns(
                    &mut t,
                    P0,
                    s,
                    "artifact or enchantment card",
                    target,
                    &[also],
                    &[bear, theirs],
                );
            }
        }),
        ("Haven of the Spirit Dragon", || {
            // "{2}, {T}, Sacrifice this land: Return target Dragon creature card or Ugin
            // planeswalker card from your graveyard to your hand."
            for ugin in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Haven of the Spirit Dragon");
                pay(&mut t, P0, "2");
                let dragon = t.graveyard(P0, "Shivan Dragon");
                let u = t.graveyard(P0, "Ugin, the Spirit Dragon");
                let bear = t.graveyard(P0, "Grizzly Bears");
                let walker = t.graveyard(P0, "Vraska the Unseen");
                let storm = t.graveyard(P0, "Dragonstorm");
                let theirs = t.graveyard(P1, "Shivan Dragon");
                let (target, also) = if ugin { (u, dragon) } else { (dragon, u) };
                returns(
                    &mut t,
                    P0,
                    s,
                    "dragon creature card",
                    target,
                    &[also],
                    &[bear, walker, storm, theirs],
                );
            }
        }),
        ("Dawn-Blessed Pennant", || {
            // "As this artifact enters, choose Elemental, Elf, Faerie, Giant, Goblin,
            // Kithkin, Merfolk, or Treefolk." / "{2}, {T}, Sacrifice this artifact: Return
            // target card of the chosen type from your graveyard to your hand." Goblin.
            let mut t = TestGame::new(2);
            option(&mut t, P0, 4);
            let s = t.enter(P0, "Dawn-Blessed Pennant");
            pay(&mut t, P0, "2");
            let gob = t.graveyard(P0, "Mons's Goblin Raiders");
            let elf = t.graveyard(P0, "Llanowar Elves");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Mons's Goblin Raiders");
            returns(&mut t, P0, s, "chosen type", gob, &[], &[elf, bear, theirs]);
        }),
        ("Mudflat Village", || {
            // "{1}{B}, {T}, Sacrifice this land: Return target Bat, Lizard, Rat, or
            // Squirrel card from your graveyard to your hand." Each, in its own game.
            let kinds = [
                "Vampire Bats",
                "Viashino Pyromancer",
                "Ravenous Rats",
                "Frog-Squirrels",
            ];
            for want in kinds {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Mudflat Village");
                pay(&mut t, P0, "1B");
                let target = t.graveyard(P0, want);
                let bear = t.graveyard(P0, "Grizzly Bears");
                let theirs = t.graveyard(P1, want);
                returns(
                    &mut t,
                    P0,
                    s,
                    "bat, lizard, rat, or squirrel",
                    target,
                    &[],
                    &[bear, theirs],
                );
            }
        }),
        ("Cid, Freeflier Pilot", || {
            // "{2}, {T}: Return target Equipment or Vehicle card from your graveyard to
            // your hand."
            for vehicle in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Cid, Freeflier Pilot");
                pay(&mut t, P0, "2");
                let eq = t.graveyard(P0, "Bonesplitter");
                let v = t.graveyard(P0, "Smuggler's Copter");
                let stone = t.graveyard(P0, "Mind Stone");
                let theirs = t.graveyard(P1, "Bonesplitter");
                let (target, also) = if vehicle { (v, eq) } else { (eq, v) };
                returns(
                    &mut t,
                    P0,
                    s,
                    "equipment or vehicle",
                    target,
                    &[also],
                    &[stone, theirs],
                );
            }
        }),
        ("Skeleton Shard", || {
            // "{3}, {T} or {B}, {T}: Return target artifact creature card from your
            // graveyard to your hand." (Two abilities.) Paid with {B}, then (next turn)
            // with {3}.
            ruling!(
                "Skeleton Shard",
                "You can pay either of the two costs (but not both at the same time)"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skeleton Shard");
            pay(&mut t, P0, "B");
            let memnite = t.graveyard(P0, "Memnite");
            let other = t.graveyard(P0, "Phyrexian Walker");
            let stone = t.graveyard(P0, "Mind Stone");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Memnite");
            assert!(
                act_nth(&mut t, P0, s, "artifact creature card", 0, &[ob(memnite)]).is_err(),
                "{{3}} with one Swamp"
            );
            t.clear_answers();
            act_nth(&mut t, P0, s, "artifact creature card", 1, &[ob(memnite)]).expect("{B}, {T}");
            offers(&t, P0, &[memnite, other], &[stone, bear, theirs]);
            t.resolve_all();
            in_hand_of(&t, memnite, P0);
            assert_eq!(untapped_lands(&t, P0), 0);
            p0_next_main(&mut t);
            pay(&mut t, P0, "3");
            act_nth(&mut t, P0, s, "artifact creature card", 0, &[ob(other)]).expect("{3}, {T}");
            t.resolve_all();
            in_hand_of(&t, other, P0);
            in_yard(&t, stone, P0);
            in_yard(&t, bear, P0);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_return_target_cards_with_riders() {
    cr!("602.2", "115.1c", "400.7");
    let rows: &[Row] = &[
        ("Font of Return", || {
            // "{3}{B}, Sacrifice this enchantment: Return up to three target creature cards
            // from your graveyard to your hand." Two chosen.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Font of Return");
            pay(&mut t, P0, "3B");
            let a = t.graveyard(P0, "Hill Giant");
            let b = t.graveyard(P0, "Grizzly Bears");
            let c = t.graveyard(P0, "Gray Ogre");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Hill Giant");
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "up to three", &[]).expect("activating");
            offers(&t, P0, &[a, b, c], &[bolt, theirs]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 3), "up to three");
            t.resolve_all();
            in_hand_of(&t, a, P0);
            in_hand_of(&t, b, P0);
            in_yard(&t, c, P0);
            in_yard(&t, s, P0);
        }),
        ("Blood Fountain", || {
            // "{3}{B}, {T}, Sacrifice this artifact: Return up to two target creature
            // cards from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Blood Fountain");
            pay(&mut t, P0, "3B");
            let a = t.graveyard(P0, "Hill Giant");
            let b = t.graveyard(P0, "Grizzly Bears");
            let stone = t.graveyard(P0, "Mind Stone");
            let theirs = t.graveyard(P1, "Hill Giant");
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "up to two", &[]).expect("activating");
            offers(&t, P0, &[a, b], &[stone, theirs]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 2), "up to two");
            t.resolve_all();
            in_hand_of(&t, a, P0);
            in_hand_of(&t, b, P0);
            in_yard(&t, s, P0);
        }),
        ("Soul Stair Expedition", || {
            // "Remove three quest counters from this enchantment and sacrifice it: Return
            // up to two target creature cards from your graveyard to your hand." One chosen.
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Soul Stair Expedition", "quest", 2);
            let a = t.graveyard(P0, "Hill Giant");
            let b = t.graveyard(P0, "Grizzly Bears");
            let stone = t.graveyard(P0, "Mind Stone");
            let theirs = t.graveyard(P1, "Hill Giant");
            // Another Expedition of P0's with three: not "from this enchantment".
            let other = with_counters(&mut t, P0, "Soul Stair Expedition", "quest", 3);
            assert!(
                refused(&mut t, P0, s, "up to two", &[ob(a)]),
                "two quest counters on this Expedition"
            );
            add_counters(&mut t, s, "quest", 1);
            t.answer_targets(P0, &[ob(a)]);
            act(&mut t, P0, s, "up to two", &[]).expect("activating");
            offers(&t, P0, &[a, b], &[stone, theirs]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 2), "up to two");
            t.resolve_all();
            in_hand_of(&t, a, P0);
            in_yard(&t, b, P0);
            in_yard(&t, s, P0);
            has_counters(&t, other, &[("quest", 3)]);
        }),
        ("Restoration Specialist", || {
            // "{W}, Sacrifice this creature: Return up to one target artifact card and up
            // to one target enchantment card from your graveyard to your hand."
            ruling!(
                "Restoration Specialist",
                "You can activate Restoration Specialist’s ability choosing no targets at all"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Restoration Specialist");
            pay(&mut t, P0, "W");
            let stone = t.graveyard(P0, "Mind Stone");
            let anthem = t.graveyard(P0, "Glorious Anthem");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Mind Stone");
            let their_anthem = t.graveyard(P1, "Glorious Anthem");
            act(
                &mut t,
                P0,
                s,
                "up to one target artifact",
                &[ob(stone), ob(anthem)],
            )
            .expect("activating");
            let asks = target_asks(&t, P0);
            let (art, amin, amax) = asks[asks.len() - 2].clone();
            let (ench, emin, emax) = asks[asks.len() - 1].clone();
            assert_eq!((amin, amax, emin, emax), (0, 1, 0, 1), "up to one each");
            assert!(art.contains(&ob(stone)) && !art.contains(&ob(anthem)));
            assert!(!art.contains(&ob(bear)) && !art.contains(&ob(theirs)));
            assert!(ench.contains(&ob(anthem)) && !ench.contains(&ob(bear)));
            assert!(!ench.contains(&ob(their_anthem)) && !ench.contains(&ob(stone)));
            t.resolve_all();
            in_hand_of(&t, stone, P0);
            in_hand_of(&t, anthem, P0);
            in_yard(&t, bear, P0);
            in_yard(&t, their_anthem, P1);
            // No targets at all.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Restoration Specialist");
            pay(&mut t, P0, "W");
            let stone = t.graveyard(P0, "Mind Stone");
            t.answer_targets(P0, &[]);
            t.answer_targets(P0, &[]);
            act(&mut t, P0, s, "up to one target artifact", &[]).expect("no targets");
            t.resolve_all();
            in_yard(&t, s, P0);
            in_yard(&t, stone, P0);
        }),
        ("Crop Sigil", || {
            // "Delirium — {2}{G}, Sacrifice this enchantment: Return up to one target
            // creature card and up to one target land card from your graveyard to your
            // hand. Activate only if there are four or more card types among cards in
            // your graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crop Sigil");
            pay(&mut t, P0, "2G");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let land = t.graveyard(P0, "Forest");
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P1, "Mind Stone");
            let their_bear = t.graveyard(P1, "Grizzly Bears");
            let their_land = t.graveyard(P1, "Forest");
            assert!(
                refused(
                    &mut t,
                    P0,
                    s,
                    "up to one target creature",
                    &[ob(bear), ob(land)]
                ),
                "three card types in P0's graveyard"
            );
            let stone = t.graveyard(P0, "Mind Stone");
            act(
                &mut t,
                P0,
                s,
                "up to one target creature",
                &[ob(bear), ob(land)],
            )
            .expect("four card types");
            let asks = target_asks(&t, P0);
            let (c, cmin, cmax) = asks[asks.len() - 2].clone();
            let (l, lmin, lmax) = asks[asks.len() - 1].clone();
            assert_eq!((cmin, cmax, lmin, lmax), (0, 1, 0, 1), "up to one each");
            assert!(c.contains(&ob(bear)) && !c.contains(&ob(land)) && !c.contains(&ob(stone)));
            assert!(l.contains(&ob(land)) && !l.contains(&ob(bear)));
            assert!(!c.contains(&ob(their_bear)), "P1's creature card");
            assert!(!l.contains(&ob(their_land)), "P1's land card");
            t.resolve_all();
            in_hand_of(&t, bear, P0);
            in_hand_of(&t, land, P0);
            in_yard(&t, stone, P0);
            in_yard(&t, their_bear, P1);
            in_yard(&t, their_land, P1);
        }),
        ("Forcemage Advocate", || {
            // "{T}: Return target card from an opponent's graveyard to their hand. Put a
            // +1/+1 counter on target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Forcemage Advocate");
            let card = t.graveyard(P1, "Lightning Bolt");
            let mine = t.graveyard(P0, "Lightning Bolt");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "opponent's graveyard", &[ob(card), ob(bear)]).expect("activating");
            let asks = target_asks(&t, P0);
            let (cards, ..) = asks[asks.len() - 2].clone();
            let (creatures, ..) = asks[asks.len() - 1].clone();
            assert!(cards.contains(&ob(card)) && !cards.contains(&ob(mine)));
            assert!(creatures.contains(&ob(bear)) && creatures.contains(&ob(s)));
            assert!(!creatures.contains(&ob(stone)));
            t.resolve_all();
            in_hand_of(&t, card, P1);
            in_yard(&t, mine, P0);
            has_counters(&t, bear, &[("+1/+1", 1)]);
            no_counters(&t, &[s]);
        }),
        ("Endbringer's Revel", || {
            // "{4}: Return target creature card from a graveyard to its owner's hand. Any
            // player may activate this ability but only as a sorcery." P1 activates it on
            // its own turn, returning P0's card to P0's hand.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Endbringer's Revel");
            pay(&mut t, P1, "4");
            let card = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            assert!(
                refused(&mut t, P1, s, "creature card from a graveyard", &[ob(card)]),
                "P0's turn: not as a sorcery for P1"
            );
            p1_turn(&mut t);
            returns(
                &mut t,
                P1,
                s,
                "creature card from a graveyard",
                card,
                &[theirs],
                &[bolt],
            );
            hands(&t, &[1, 0]);
        }),
        ("Turntimber Sower", || {
            // "{G}, Sacrifice three creatures: Return target land card from your graveyard
            // to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Turntimber Sower");
            pay(&mut t, P0, "G");
            let a = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let land = t.graveyard(P0, "Forest");
            let bear_card = t.graveyard(P0, "Grizzly Bears");
            let their_land = t.graveyard(P1, "Forest");
            assert!(
                refused(&mut t, P0, s, "target land card", &[ob(land)]),
                "two creatures"
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[s, a, b]);
            returns(
                &mut t,
                P0,
                s,
                "target land card",
                land,
                &[],
                &[bear_card, their_land],
            );
            chose_among(&t, a, &[s, a, b], &[stone, theirs]);
            in_yard(&t, a, P0);
            in_yard(&t, b, P0);
        }),
        ("Lychguard", || {
            // "Guardian Protocols — {3}{B}, Sacrifice this creature: Return all legendary
            // creature cards from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lychguard");
            pay(&mut t, P0, "3B");
            let a = t.graveyard(P0, "Starke of Rath");
            let b = t.graveyard(P0, "Joven");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let pandora = t.graveyard(P0, "Lunatic Pandora");
            let theirs = t.graveyard(P1, "Starke of Rath");
            run(&mut t, P0, s, "legendary creature cards", &[]);
            in_hand_of(&t, a, P0);
            in_hand_of(&t, b, P0);
            in_yard(&t, bear, P0);
            in_yard(&t, pandora, P0);
            in_yard(&t, theirs, P1);
            in_yard(&t, s, P0);
        }),
        ("Crystal Chimes", || {
            // "{3}, {T}, Sacrifice this artifact: Return all enchantment cards from your
            // graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crystal Chimes");
            pay(&mut t, P0, "3");
            let a = t.graveyard(P0, "Glorious Anthem");
            let b = t.graveyard(P0, "Pacifism");
            let stone = t.graveyard(P0, "Mind Stone");
            let theirs = t.graveyard(P1, "Glorious Anthem");
            run(&mut t, P0, s, "all enchantment cards", &[]);
            in_hand_of(&t, a, P0);
            in_hand_of(&t, b, P0);
            in_yard(&t, stone, P0);
            in_yard(&t, theirs, P1);
            in_yard(&t, s, P0);
        }),
        ("Wrenn and Six", || {
            // "+1: Return up to one target land card from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wrenn and Six");
            let land = t.graveyard(P0, "Forest");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Forest");
            returns(
                &mut t,
                P0,
                s,
                "up to one target land",
                land,
                &[],
                &[bear, theirs],
            );
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 1), "up to one");
            assert_eq!(t.counters(s, "loyalty"), 4, "3 + 1");
            // Next turn, with no target: just the loyalty.
            p0_next_main(&mut t);
            t.answer_targets(P0, &[]);
            act(&mut t, P0, s, "up to one target land", &[]).expect("no target");
            t.resolve_all();
            assert_eq!(t.counters(s, "loyalty"), 5);
        }),
        ("Unliving Legionnaire", || {
            // "Power-up — {5}{B}{B}: Return up to one target creature card from your
            // graveyard to your hand. Put two +1/+1 counters on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Unliving Legionnaire");
            old(&mut t, s);
            pay(&mut t, P0, "5BB");
            let card = t.graveyard(P0, "Hill Giant");
            let stone = t.graveyard(P0, "Mind Stone");
            let theirs = t.graveyard(P1, "Hill Giant");
            returns(
                &mut t,
                P0,
                s,
                "up to one target creature",
                card,
                &[],
                &[stone, theirs],
            );
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 1), "up to one");
            has_counters(&t, s, &[("+1/+1", 2)]);
            assert_eq!(t.pt(s), (5, 4));
            pay(&mut t, P0, "5BB");
            let other = t.graveyard(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "up to one target creature", &[ob(other)]),
                "only once"
            );
        }),
        ("Draugr Recruiter", || {
            // "Boast — {3}{B}: Return target creature card from your graveyard to your
            // hand. (Activate only if this creature attacked this turn and only once each
            // turn.)"
            ruling!(
                "Draugr Recruiter",
                "A boast ability can be activated at any point after the creature with that ability has been declared as an attacker."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Draugr Recruiter");
            pay(&mut t, P0, "3B3B");
            let card = t.graveyard(P0, "Hill Giant");
            let other = t.graveyard(P0, "Gray Ogre");
            let stone = t.graveyard(P0, "Mind Stone");
            let theirs = t.graveyard(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "creature card", &[ob(card)]),
                "it hasn't attacked"
            );
            attacking(&mut t, &[s]);
            returns(
                &mut t,
                P0,
                s,
                "creature card",
                card,
                &[other],
                &[stone, theirs],
            );
            assert!(
                refused(&mut t, P0, s, "creature card", &[ob(other)]),
                "only once each turn"
            );
            // The next turn: not before it attacks that turn; then once again.
            p0_next_main(&mut t);
            assert!(
                refused(&mut t, P0, s, "creature card", &[ob(other)]),
                "it attacked last turn, not this turn"
            );
            attacking(&mut t, &[s]);
            returns(&mut t, P0, s, "creature card", other, &[], &[stone, theirs]);
        }),
    ];
    run_rows(rows);
}
