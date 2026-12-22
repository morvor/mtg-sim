//! verified-gap-2 (chunk D): activated abilities that exile cards from graveyards (target
//! cards, a player's graveyard, all graveyards) and abilities whose cost exiles cards from
//! your graveyard. Each row checks exactly which cards went to exile and which stayed (the
//! other graveyard, the wrong kind of card), each rider, and each cost's filter with a
//! decoy card.

use super::vg2d_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

#[test]
fn vg2d_exile_cards_from_graveyards() {
    cr!("602.2", "406.2", "115.1c");
    let rows: &[Row] = &[
        ("Scrabbling Claws", || {
            // "{1}, Sacrifice this artifact: Exile target card from a graveyard. Draw a
            // card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scrabbling Claws");
            pay(&mut t, P0, "1");
            let card = t.graveyard(P1, "Lightning Bolt");
            let mine = t.graveyard(P0, "Grizzly Bears");
            let bf = t.battlefield(P1, "Grizzly Bears");
            let hand = t.hand(P1, "Grizzly Bears");
            act(&mut t, P0, s, "{1}, sacrifice", &[ob(card)]).expect("activating");
            offers(&t, P0, &[card, mine], &[bf, hand]);
            t.resolve_all();
            exiled(&t, card);
            in_yard(&t, mine, P0);
            in_yard(&t, s, P0);
            hands(&t, &[1, 1]);
        }),
        ("Steamclaw", || {
            // "{1}, Sacrifice this artifact: Exile target card from a graveyard." (Its
            // other ability, "{3}, {T}: ...", is the same structure, also used.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Steamclaw");
            pay(&mut t, P0, "3");
            let a = t.graveyard(P1, "Lightning Bolt");
            let b = t.graveyard(P0, "Grizzly Bears");
            let bf = t.battlefield(P1, "Grizzly Bears");
            act_nth(&mut t, P0, s, "exile target card", 0, &[ob(a)]).expect("{3}, {T}");
            offers(&t, P0, &[a, b], &[bf]);
            t.resolve_all();
            exiled(&t, a);
            in_yard(&t, b, P0);
            pay(&mut t, P0, "1");
            act_nth(&mut t, P0, s, "exile target card", 1, &[ob(b)]).expect("{1}, sacrifice");
            t.resolve_all();
            exiled(&t, b);
            in_yard(&t, s, P0);
        }),
        ("Lion Sash", || {
            // "{W}: Exile target card from a graveyard. If it was a permanent card, put a
            // +1/+1 counter on this permanent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lion Sash");
            pay(&mut t, P0, "WWW");
            let bear = t.graveyard(P1, "Grizzly Bears");
            let bolt = t.graveyard(P1, "Lightning Bolt");
            let land = t.graveyard(P0, "Forest");
            act(&mut t, P0, s, "exile target card", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear, bolt, land], &[]);
            t.resolve_all();
            exiled(&t, bear);
            has_counters(&t, s, &[("+1/+1", 1)]);
            run(&mut t, P0, s, "exile target card", &[ob(bolt)]);
            exiled(&t, bolt);
            has_counters(&t, s, &[("+1/+1", 1)]);
            run(&mut t, P0, s, "exile target card", &[ob(land)]);
            has_counters(&t, s, &[("+1/+1", 2)]);
        }),
        ("Gravestone Strider", || {
            // "{2}, Exile this card from your graveyard: Exile target card from a
            // graveyard."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Gravestone Strider");
            let on_bf = t.battlefield(P0, "Gravestone Strider");
            pay(&mut t, P0, "2");
            let card = t.graveyard(P1, "Lightning Bolt");
            let other = t.graveyard(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, on_bf, "exile target card", &[ob(card)]),
                "on the battlefield"
            );
            act(&mut t, P0, s, "exile target card", &[ob(card)]).expect("activating");
            // (Targets are chosen before the cost is paid, CR 601.2c, 602.2b: the Strider
            // itself is still a card in a graveyard then.)
            offers(&t, P0, &[card, other, s], &[on_bf]);
            exiled(&t, s);
            t.resolve_all();
            exiled(&t, card);
            in_yard(&t, other, P1);
        }),
        ("Pharika, God of Affliction", || {
            // "{B}{G}: Exile target creature card from a graveyard. Its owner creates a 1/1
            // black and green Snake enchantment creature token with deathtouch." With no
            // devotion, Pharika isn't a creature; its ability works all the same.
            ruling!(
                "Pharika, God of Affliction",
                "The abilities of Gods function as long as they're on the battlefield, regardless of whether they're creatures."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pharika, God of Affliction");
            assert!(!t.obj_now(s).chars.is_creature(), "devotion below seven");
            pay(&mut t, P0, "BG");
            let card = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Hill Giant");
            let bolt = t.graveyard(P1, "Lightning Bolt");
            act(&mut t, P0, s, "creature card from a graveyard", &[ob(card)]).expect("activating");
            offers(&t, P0, &[card, mine], &[bolt]);
            t.resolve_all();
            exiled(&t, card);
            in_yard(&t, bolt, P1);
            let snake = Tok {
                name: "Snake Token",
                pt: Some((1, 1)),
                colors: &[Color::Black, Color::Green],
                types: &[CardType::Enchantment, CardType::Creature],
                subs: &["Snake"],
                kws: &[K::Deathtouch],
                tapped: false,
            };
            made1(&t, P1, &snake);
        }),
        ("Thraben Heretic", || {
            // "{T}: Exile target creature card from a graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thraben Heretic");
            let card = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Hill Giant");
            let bolt = t.graveyard(P1, "Lightning Bolt");
            act(&mut t, P0, s, "creature card", &[ob(card)]).expect("activating");
            offers(&t, P0, &[card, mine], &[bolt]);
            t.resolve_all();
            exiled(&t, card);
            in_yard(&t, mine, P0);
            in_yard(&t, bolt, P1);
        }),
        ("Tymaret, Chosen from Death", || {
            // "{1}{B}: Exile up to two target cards from graveyards. You gain 1 life for
            // each creature card exiled this way."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tymaret, Chosen from Death");
            pay(&mut t, P0, "1B1B");
            let bear = t.graveyard(P1, "Grizzly Bears");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let giant = t.graveyard(P1, "Hill Giant");
            t.answer_targets(P0, &[ob(bear), ob(bolt)]);
            act(&mut t, P0, s, "up to two target cards", &[]).expect("activating");
            offers(&t, P0, &[bear, bolt, giant], &[]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 2), "up to two");
            t.resolve_all();
            exiled(&t, bear);
            exiled(&t, bolt);
            in_yard(&t, giant, P1);
            lives(&t, &[21, 20]);
            t.answer_targets(P0, &[ob(giant)]);
            act(&mut t, P0, s, "up to two target cards", &[]).expect("one target");
            t.resolve_all();
            exiled(&t, giant);
            lives(&t, &[22, 20]);
        }),
        ("Famished Ghoul", || {
            // "{1}{B}, Sacrifice this creature: Exile up to two target cards from a single
            // graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Famished Ghoul");
            pay(&mut t, P0, "1B");
            let a = t.graveyard(P1, "Grizzly Bears");
            let b = t.graveyard(P1, "Lightning Bolt");
            let c = t.graveyard(P1, "Hill Giant");
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "up to two target cards", &[]).expect("activating");
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 2), "up to two");
            t.resolve_all();
            exiled(&t, a);
            exiled(&t, b);
            in_yard(&t, c, P1);
            in_yard(&t, s, P0);
            // Cards from two graveyards can't be chosen together.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Famished Ghoul");
            pay(&mut t, P0, "1B");
            let a = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Lightning Bolt");
            t.answer_targets(P0, &[ob(a), ob(mine)]);
            let r = act(&mut t, P0, s, "up to two target cards", &[]);
            t.clear_answers();
            if r.is_ok() {
                t.resolve_all();
            }
            assert!(
                !(now_in(&t, a, Zone::Exile) && now_in(&t, mine, Zone::Exile)),
                "a single graveyard"
            );
        }),
        ("Digsite Conservator", || {
            // "Sacrifice this creature: Exile up to four target cards from a single
            // graveyard. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Digsite Conservator");
            let cards: Vec<ObjectId> = [
                "Grizzly Bears",
                "Lightning Bolt",
                "Hill Giant",
                "Forest",
                "Mind Stone",
            ]
            .iter()
            .map(|n| t.graveyard(P1, n))
            .collect();
            p1_turn(&mut t);
            t.answer_targets(P0, &[ob(cards[0])]);
            assert!(
                refused(&mut t, P0, s, "up to four target cards", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            let four: Vec<Entity> = cards[..4].iter().map(|i| ob(*i)).collect();
            t.answer_targets(P0, &four);
            act(&mut t, P0, s, "up to four target cards", &[]).expect("activating");
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 4), "up to four");
            t.resolve_all();
            for c in &cards[..4] {
                exiled(&t, *c);
            }
            in_yard(&t, cards[4], P1);
            // Cards from two graveyards can't be chosen together.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Digsite Conservator");
            let a = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Lightning Bolt");
            t.answer_targets(P0, &[ob(a), ob(mine)]);
            let r = act(&mut t, P0, s, "up to four target cards", &[]);
            t.clear_answers();
            if r.is_ok() {
                t.resolve_all();
            }
            assert!(
                !(now_in(&t, a, Zone::Exile) && now_in(&t, mine, Zone::Exile)),
                "a single graveyard"
            );
        }),
        ("Remorseful Cleric", || {
            // "Sacrifice this creature: Exile target player's graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Remorseful Cleric");
            let a = t.graveyard(P1, "Grizzly Bears");
            let b = t.graveyard(P1, "Lightning Bolt");
            let mine = t.graveyard(P0, "Hill Giant");
            act(&mut t, P0, s, "target player's graveyard", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            exiled(&t, a);
            exiled(&t, b);
            in_yard(&t, mine, P0);
            in_yard(&t, s, P0);
        }),
        ("Soul-Guide Lantern", || {
            // "{T}, Sacrifice this artifact: Exile each opponent's graveyard." Three
            // players.
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Soul-Guide Lantern");
            let a = t.graveyard(P1, "Grizzly Bears");
            let b = t.graveyard(P2, "Lightning Bolt");
            let mine = t.graveyard(P0, "Hill Giant");
            run(&mut t, P0, s, "each opponent's graveyard", &[]);
            exiled(&t, a);
            exiled(&t, b);
            in_yard(&t, mine, P0);
            in_yard(&t, s, P0);
        }),
        ("Sentinel Totem", || {
            // "{T}, Exile this artifact: Exile all graveyards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sentinel Totem");
            let a = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Hill Giant");
            let bear = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "exile all graveyards", &[]);
            exiled(&t, s);
            exiled(&t, a);
            exiled(&t, mine);
            yards(&t, &[0, 0]);
            kept(&t, &[bear]);
        }),
        ("Crook of Condemnation", || {
            // "{1}, Exile this artifact: Exile all graveyards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Crook of Condemnation");
            pay(&mut t, P0, "1");
            let a = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Hill Giant");
            let hand = t.hand(P1, "Grizzly Bears");
            run(&mut t, P0, s, "exile all graveyards", &[]);
            exiled(&t, s);
            exiled(&t, a);
            exiled(&t, mine);
            in_hand_of(&t, hand, P1);
        }),
        ("Lantern of the Lost", || {
            // "{1}, {T}, Exile this artifact: Exile all cards from all graveyards, then
            // draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lantern of the Lost");
            pay(&mut t, P0, "1");
            let a = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Hill Giant");
            run(&mut t, P0, s, "all cards from all graveyards", &[]);
            exiled(&t, s);
            exiled(&t, a);
            exiled(&t, mine);
            hands(&t, &[1, 0]);
        }),
        ("Wand of Vertebrae", || {
            // "{2}, {T}, Exile this artifact: Shuffle up to five target cards from your
            // graveyard into your library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wand of Vertebrae");
            pay(&mut t, P0, "2");
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Lightning Bolt");
            let c = t.graveyard(P0, "Hill Giant");
            fill_yard(&mut t, P0, 3);
            let theirs = t.graveyard(P1, "Grizzly Bears");
            t.answer_targets(P0, &[ob(a), ob(b)]);
            act(&mut t, P0, s, "up to five target cards", &[]).expect("activating");
            offers(&t, P0, &[a, b, c], &[theirs]);
            let (_, min, max) = target_asks(&t, P0).pop().unwrap();
            assert_eq!((min, max), (0, 5), "up to five (of six)");
            t.resolve_all();
            exiled(&t, s);
            assert_eq!(t.zone(a), Zone::Library(P0));
            assert_eq!(t.zone(b), Zone::Library(P0));
            in_yard(&t, c, P0);
            in_yard(&t, theirs, P1);
            assert!(shuffled(&t, P0));
            libs(&t, &[32, 30]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_exile_from_graveyard_costs() {
    cr!("602.2", "118.3", "406.2");
    let rows: &[Row] = &[
        ("Despoiler of Souls", || {
            // "{B}{B}, Exile two other creature cards from your graveyard: Return this
            // card from your graveyard to the battlefield."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Despoiler of Souls");
            pay(&mut t, P0, "BB");
            let a = t.graveyard(P0, "Grizzly Bears");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "return ~", &[]),
                "one other creature card"
            );
            let b = t.graveyard(P0, "Hill Giant");
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "return ~", &[]);
            chose_among(&t, a, &[a, b], &[s, bolt, theirs]);
            exiled(&t, a);
            exiled(&t, b);
            assert!(t.on_battlefield(s));
            assert_eq!(t.obj_now(s).controller, P0);
            in_yard(&t, bolt, P0);
        }),
        ("Bone Dragon", || {
            // "{3}{B}{B}, Exile seven other cards from your graveyard: Return this card
            // from your graveyard to the battlefield tapped."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Bone Dragon");
            pay(&mut t, P0, "3BB");
            fill_yard(&mut t, P0, 6);
            fill_yard(&mut t, P1, 3);
            assert!(refused(&mut t, P0, s, "return ~", &[]), "six other cards");
            t.graveyard(P0, "Forest");
            let others: Vec<ObjectId> = yard_of(&t, P0).into_iter().filter(|c| *c != s).collect();
            choose(&mut t, P0, &others);
            run(&mut t, P0, s, "return ~", &[]);
            assert!(t.on_battlefield(s));
            assert!(is_tapped(&t, s), "tapped");
            yards(&t, &[0, 3]);
        }),
        ("Earthrumbler", || {
            // "Exile an artifact or creature card from your graveyard: This Vehicle becomes
            // an artifact creature until end of turn." Each kind of card, in turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Earthrumbler");
            let land = t.graveyard(P0, "Forest");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "becomes an artifact creature", &[]),
                "no such card"
            );
            let art = t.graveyard(P0, "Mind Stone");
            let bear = t.graveyard(P0, "Grizzly Bears");
            assert!(!t.obj_now(s).chars.is_creature());
            choose(&mut t, P0, &[art]);
            run(&mut t, P0, s, "becomes an artifact creature", &[]);
            chose_among(&t, art, &[art, bear], &[land, theirs]);
            exiled(&t, art);
            assert!(t.obj_now(s).chars.is_creature());
            assert_eq!(t.pt(s), (7, 6));
            choose(&mut t, P0, &[bear]);
            run(&mut t, P0, s, "becomes an artifact creature", &[]);
            exiled(&t, bear);
            next_turn(&mut t);
            assert!(!t.obj_now(s).chars.is_creature(), "until end of turn");
        }),
        ("Nature's Kiss", || {
            // "{1}, Exile the top card of your graveyard: Enchanted creature gets +1/+1
            // until end of turn."
            ruling!(
                "Nature's Kiss",
                "The “top” card of your graveyard is the card that was put there most recently."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nature's Kiss");
            pay(&mut t, P0, "1");
            let bear = t.battlefield(P0, "Grizzly Bears");
            attach(&mut t, s, bear);
            let other = t.battlefield(P0, "Grizzly Bears");
            let bottom = t.graveyard(P0, "Lightning Bolt");
            let top = t.graveyard(P0, "Hill Giant");
            t.graveyard(P1, "Forest");
            run(&mut t, P0, s, "+1/+1", &[]);
            exiled(&t, top);
            in_yard(&t, bottom, P0);
            assert_eq!(t.pt(bear), (3, 3));
            assert_eq!(t.pt(other), (2, 2));
            next_turn(&mut t);
            assert_eq!(t.pt(bear), (2, 2), "until end of turn");
        }),
        ("Cabal Inquisitor", || {
            // "Threshold — {1}{B}, {T}, Exile two cards from your graveyard: Target player
            // discards a card. Activate only as a sorcery and only if there are seven or
            // more cards in your graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cabal Inquisitor");
            pay(&mut t, P0, "1B");
            fill_yard(&mut t, P0, 6);
            fill_yard(&mut t, P1, 4);
            let card = t.hand(P1, "Lightning Bolt");
            assert!(
                refused(&mut t, P0, s, "discards a card", &[pl(P1)]),
                "six cards in P0's graveyard"
            );
            let g = t.graveyard(P0, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "discards a card", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            let y = yard_of(&t, P0);
            choose(&mut t, P0, &[y[0], g]);
            run(&mut t, P0, s, "discards a card", &[pl(P1)]);
            exiled(&t, g);
            yards(&t, &[5, 5]);
            in_yard(&t, card, P1);
        }),
        ("Organ Grinder", || {
            // "{T}, Exile three cards from your graveyard: Target player loses 3 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Organ Grinder");
            fill_yard(&mut t, P0, 2);
            fill_yard(&mut t, P1, 3);
            assert!(
                refused(&mut t, P0, s, "loses 3 life", &[pl(P1)]),
                "two cards in P0's graveyard"
            );
            fill_yard(&mut t, P0, 1);
            let y = yard_of(&t, P0);
            choose(&mut t, P0, &y);
            run(&mut t, P0, s, "loses 3 life", &[pl(P1)]);
            yards(&t, &[0, 3]);
            lives(&t, &[20, 17]);
        }),
        ("Tome Shredder", || {
            // "{T}, Exile an instant or sorcery card from your graveyard: Put a +1/+1
            // counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tome Shredder");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Lightning Bolt");
            assert!(
                refused(&mut t, P0, s, "+1/+1 counter", &[]),
                "no instant or sorcery"
            );
            let div = t.graveyard(P0, "Divination");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            choose(&mut t, P0, &[div]);
            run(&mut t, P0, s, "+1/+1 counter", &[]);
            chose_among(&t, div, &[div, bolt], &[bear, theirs]);
            exiled(&t, div);
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Drivnod, Carnage Dominus", || {
            // "{B/P}{B/P}, Exile three creature cards from your graveyard: Put an
            // indestructible counter on Drivnod." Paid with 4 life.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Drivnod, Carnage Dominus");
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Hill Giant");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "indestructible counter", &[]),
                "two creature cards"
            );
            let c = t.graveyard(P0, "Gray Ogre");
            choose(&mut t, P0, &[a, b, c]);
            run(&mut t, P0, s, "indestructible counter", &[]);
            chose_among(&t, a, &[a, b, c], &[bolt, theirs]);
            has_counters(&t, s, &[("indestructible", 1)]);
            assert!(t.obj_now(s).has_keyword(K::Indestructible));
            lives(&t, &[16, 20]);
        }),
        ("Necropolis", || {
            // "Exile a creature card from your graveyard: Put X +0/+1 counters on this
            // creature, where X is the exiled card's mana value."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Necropolis");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "+0/+1 counters", &[]),
                "no creature card"
            );
            let giant = t.graveyard(P0, "Hill Giant");
            choose(&mut t, P0, &[giant]);
            run(&mut t, P0, s, "+0/+1 counters", &[]);
            chose_among(&t, giant, &[giant], &[bolt, theirs]);
            exiled(&t, giant);
            has_counters(&t, s, &[("+0/+1", 4)]);
            assert_eq!(t.pt(s), (0, 5));
        }),
        ("Cabal Surgeon", || {
            // "{2}{B}{B}, {T}, Exile two cards from your graveyard: Return target creature
            // card from your graveyard to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cabal Surgeon");
            pay(&mut t, P0, "2BB");
            let card = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Hill Giant");
            fill_yard(&mut t, P1, 2);
            assert!(
                refused(&mut t, P0, s, "creature card", &[ob(card)]),
                "one card in P0's graveyard"
            );
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let land = t.graveyard(P0, "Forest");
            choose(&mut t, P0, &[bolt, land]);
            act(&mut t, P0, s, "creature card", &[ob(card)]).expect("activating");
            offers(&t, P0, &[card], &[bolt, theirs]);
            t.resolve_all();
            in_hand_of(&t, card, P0);
            exiled(&t, bolt);
            exiled(&t, land);
        }),
        ("Cryptwailing", || {
            // "{1}, Exile two creature cards from your graveyard: Target player discards a
            // card. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cryptwailing");
            pay(&mut t, P0, "1");
            let a = t.graveyard(P0, "Grizzly Bears");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Hill Giant");
            let card = t.hand(P1, "Divination");
            assert!(
                refused(&mut t, P0, s, "discards a card", &[pl(P1)]),
                "one creature card"
            );
            let b = t.graveyard(P0, "Hill Giant");
            p1_turn(&mut t);
            choose(&mut t, P0, &[a, b]);
            assert!(
                refused(&mut t, P0, s, "discards a card", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "discards a card", &[pl(P1)]);
            chose_among(&t, a, &[a, b], &[bolt, theirs]);
            exiled(&t, a);
            exiled(&t, b);
            in_yard(&t, card, P1);
        }),
        ("Winter, Cursed Rider", || {
            // "Exhaust — {2}{U}{B}, {T}, Exile X artifact cards from your graveyard: Each
            // other nonartifact creature gets -X/-X until end of turn. (Activate each
            // exhaust ability only once.)" X = 2.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Winter, Cursed Rider");
            pay(&mut t, P0, "2UB2UB");
            let a = t.graveyard(P0, "Mind Stone");
            let b = t.graveyard(P0, "Sol Ring");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Mind Stone");
            let giant = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Siege Mastodon");
            let memnite = t.battlefield(P1, "Phyrexian Walker");
            x_is(&mut t, P0, 2);
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "-x/-x", &[]);
            chose_among(&t, a, &[a, b], &[bear, theirs]);
            exiled(&t, a);
            exiled(&t, b);
            assert_eq!(t.pt(giant), (1, 1));
            assert_eq!(t.pt(mine), (1, 3));
            assert_eq!(t.pt(memnite), (0, 3), "an artifact creature");
            assert_eq!(t.pt(s), (3, 2), "other");
            // Untapped again (so {T} could be paid), with artifact cards to exile: still
            // refused.
            let cs = t.g.current(s);
            t.g.objects[cs.0 as usize].tapped = false;
            fill_artifacts(&mut t);
            t.answer(P0, DecisionKind::X, mtg_engine::decision::Answer::Number(1));
            assert!(refused(&mut t, P0, s, "-x/-x", &[]), "exhaust: only once");
            next_turn(&mut t);
            assert_eq!(t.pt(giant), (3, 3), "until end of turn");
        }),
        ("Cryptic Cruiser", || {
            // "{2}{U}, Put a card an opponent owns from exile into that player's
            // graveyard: Tap target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cryptic Cruiser");
            pay(&mut t, P0, "2U");
            let mine = t.exile(P0, "Lightning Bolt");
            let bear = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "tap target creature", &[ob(bear)]),
                "no card an opponent owns in exile"
            );
            let theirs = t.exile(P1, "Lightning Bolt");
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[theirs]);
            act(&mut t, P0, s, "tap target creature", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            t.resolve_all();
            chose_among(&t, theirs, &[theirs], &[mine]);
            in_yard(&t, theirs, P1);
            exiled(&t, mine);
            assert!(is_tapped(&t, bear));
        }),
        ("The Grim Captain's Locker", || {
            // "{T}: Until end of turn, each creature card in your graveyard gains
            // 'Escape—{3}{B}, Exile four other cards from your graveyard.'"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Grim Captain's Locker");
            pay(&mut t, P0, "3B");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            fill_yard(&mut t, P0, 4);
            let giant = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            run(&mut t, P0, s, "escape", &[]);
            assert!(t.obj_now(bear).has_keyword(KeywordKind::Escape));
            assert!(
                !t.obj_now(bolt).has_keyword(KeywordKind::Escape),
                "not a creature card"
            );
            assert!(!t.obj_now(theirs).has_keyword(KeywordKind::Escape), "P1's");
            let others: Vec<ObjectId> = yard_of(&t, P0)
                .into_iter()
                .filter(|c| *c != bear)
                .take(4)
                .collect();
            choose(&mut t, P0, &others);
            t.cast(P0, bear)
                .method(CastMethod::Keyword(KeywordKind::Escape))
                .go();
            t.resolve_all();
            assert!(t.on_battlefield(bear), "cast with escape");
            yards(&t, &[2, 1]);
            // Until end of turn: the next turn, the other creature card has no escape.
            assert!(t.obj_now(giant).has_keyword(KeywordKind::Escape));
            next_turn(&mut t);
            t.g.recompute();
            assert!(
                !t.obj_now(giant).has_keyword(KeywordKind::Escape),
                "until end of turn"
            );
        }),
    ];
    run_rows(rows);
}

/// Puts a Mind Stone card into P0's graveyard.
fn fill_artifacts(t: &mut TestGame) {
    t.graveyard(P0, "Mind Stone");
}
