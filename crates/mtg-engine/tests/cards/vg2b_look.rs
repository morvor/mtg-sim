//! verified-gap-2 (chunk B): activated abilities that look at or reveal cards: "look at
//! the top N cards of your library. You may reveal a <kind> card from among them and put
//! it into your hand. Put the rest on the bottom of your library in a random/any order",
//! "put one of them into your hand and the other into your graveyard", "put them back in
//! any order", "look at the top card of target player's library" (and "you may put that
//! card into that player's graveyard"), "look at target player's hand", "reveal cards
//! until", "if it's a <kind> card, ...", and "onto the battlefield". Each row checks the
//! filter with matching and non-matching cards among those looked at (and a card just
//! past the N looked at), where each card ended up, who chose, and the cost.
//!
//! A look that moves nothing changes nothing in the game state; those rows check that
//! the library is left exactly as it was (CR 401.2: its order may not be changed) and
//! that nobody was asked to reorder it.

use super::vg2b_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::*;

/// Asserts the bottom `ids.len()` cards of `p`'s library are `ids`, in any order.
fn bottom_set(t: &TestGame, p: PlayerId, ids: &[ObjectId]) {
    let mut b = bottom_n(t, p, ids.len());
    let mut want: Vec<ObjectId> = ids.iter().map(|i| t.g.current(*i)).collect();
    b.sort();
    want.sort();
    assert_eq!(b, want, "on the bottom of the library");
}

/// The text of `src`'s activated ability containing `text` (as `act` finds it).
fn ability_text(t: &TestGame, src: ObjectId, text: &str) -> String {
    t.obj_now(src)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
        .map(|a| a.text.to_lowercase())
        .find(|a| a.contains(&text.to_lowercase()))
        .expect("the ability")
}

/// Runs a "look at the top `n`, you may reveal a <filter> card and put it into your hand,
/// the rest on the bottom" check: `cards` (top first; at least `n + 1` so the card past
/// those looked at is a decoy) go on top of P0's library; the choice must offer exactly
/// the cards at `yes` (indices into `cards`) and P0 takes `take`; the other looked-at
/// cards go to the bottom, and `cards[n]` is the new top.
#[allow(clippy::too_many_arguments)]
fn dig_to_hand(
    t: &mut TestGame,
    src: ObjectId,
    text: &str,
    cards: &[&str],
    n: usize,
    yes: &[usize],
    take: usize,
) {
    let ids = stack(t, P0, cards);
    choose(t, P0, &[ids[take]]);
    act(t, P0, src, text, &[]).expect("activating");
    t.resolve_all();
    let offered: Vec<ObjectId> = yes.iter().map(|i| ids[*i]).collect();
    let not: Vec<ObjectId> = (0..cards.len())
        .filter(|i| !yes.contains(i))
        .map(|i| ids[i])
        .collect();
    last_offers(t, &offered, &not);
    // "You may reveal ...": the choice lets P0 take nothing.
    assert_eq!(choice_bounds(t, ids[take]), (0, 1), "may take one");
    assert!(now_in(t, ids[take], Zone::Hand(P0)), "taken");
    let log = t.dump_log();
    assert!(
        log.lines()
            .any(|l| l.contains("reveals") && l.contains(cards[take])),
        "{} revealed",
        cards[take]
    );
    let rest: Vec<ObjectId> = (0..n).filter(|i| *i != take).map(|i| ids[i]).collect();
    bottom_set(t, P0, &rest);
    // "... in any order": P0 orders the rest; "... in a random order": nobody does.
    let any = ability_text(t, src, text).contains("any order");
    assert_eq!(order_asked(t, P0), any, "the rest ordered by P0: {any}");
    assert_eq!(
        top_n(t, P0, 1),
        vec![ids[n]],
        "the card past those looked at"
    );
    hands(t, &[1, 0]);
}

#[test]
fn vg2b_look_take_one() {
    cr!("602.2", "701.20a", "401.4");
    let rows: &[Row] = &[
        ("Narset, Parter of Veils", || {
            // "−2: Look at the top four cards of your library. You may reveal a
            // noncreature, nonland card from among them and put it into your hand. Put the
            // rest on the bottom of your library in a random order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Narset, Parter of Veils");
            dig_to_hand(
                &mut t,
                s,
                "noncreature",
                &["Shock", "Grizzly Bears", "Forest", "Glorious Anthem", "Opt"],
                4,
                &[0, 3],
                3,
            );
            assert_eq!(t.counters(s, "loyalty"), 3);
        }),
        ("Monumental Henge", || {
            // "{2}{W}{W}, {T}: Look at the top five cards of your library. You may reveal a
            // historic card from among them and put it into your hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Monumental Henge");
            pay(&mut t, P0, "2WW");
            dig_to_hand(
                &mut t,
                s,
                "historic",
                &[
                    "Mind Stone",
                    "Grizzly Bears",
                    "Isamaru, Hound of Konda",
                    "Shock",
                    "Forest",
                    "Ornithopter",
                ],
                5,
                &[0, 2],
                2,
            );
        }),
        ("Kolvori, God of Kinship // The Ringhart Crest", || {
            // "{1}{G}, {T}: Look at the top six cards of your library. You may reveal a
            // legendary creature card from among them and put it into your hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kolvori, God of Kinship // The Ringhart Crest");
            pay(&mut t, P0, "1G");
            dig_to_hand(
                &mut t,
                s,
                "legendary creature",
                &[
                    "Mirror of Galadriel",
                    "Isamaru, Hound of Konda",
                    "Grizzly Bears",
                    "Forest",
                    "Shock",
                    "Jugan, the Rising Star",
                    "Tarox Bladewing",
                ],
                6,
                &[1, 5],
                5,
            );
        }),
        ("Heroes' Podium", || {
            // "{X}, {T}: Look at the top X cards of your library. You may reveal a
            // legendary creature card from among them and put it into your hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Heroes' Podium");
            pay(&mut t, P0, "3");
            x_is(&mut t, P0, 3);
            dig_to_hand(
                &mut t,
                s,
                "top x",
                &[
                    "Mirror of Galadriel",
                    "Isamaru, Hound of Konda",
                    "Grizzly Bears",
                    "Jugan, the Rising Star",
                ],
                3,
                &[1],
                1,
            );
        }),
        ("Beastrider Vanguard", || {
            // "{4}{G}: Look at the top three cards of your library. You may reveal a
            // permanent card from among them and put it into your hand. Put the rest on
            // the bottom of your library in any order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Beastrider Vanguard");
            pay(&mut t, P0, "4G");
            dig_to_hand(
                &mut t,
                s,
                "permanent",
                &["Shock", "Grizzly Bears", "Forest", "Mind Stone"],
                3,
                &[1, 2],
                2,
            );
            assert!(order_asked(&t, P0), "any order: P0 orders them");
        }),
        ("Ajani, Mentor of Heroes", || {
            // "+1: Look at the top four cards of your library. You may reveal an Aura,
            // creature, or planeswalker card from among them and put it into your hand.
            // Put the rest on the bottom of your library in any order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ajani, Mentor of Heroes");
            dig_to_hand(
                &mut t,
                s,
                "aura",
                &[
                    "Glorious Anthem",
                    "Holy Strength",
                    "Grizzly Bears",
                    "Ajani Goldmane",
                    "Forest",
                ],
                4,
                &[1, 2, 3],
                1,
            );
            assert_eq!(t.counters(s, "loyalty"), 5);
        }),
        ("Memorial to Unity", || {
            // "{2}{G}, {T}, Sacrifice ~: Look at the top five cards of your library. You
            // may reveal a creature card from among them and put it into your hand. Then
            // put the rest on the bottom of your library in a random order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Memorial to Unity");
            pay(&mut t, P0, "2G");
            dig_to_hand(
                &mut t,
                s,
                "creature card",
                &[
                    "Shock",
                    "Mind Stone",
                    "Grizzly Bears",
                    "Forest",
                    "Glorious Anthem",
                    "Hill Giant",
                ],
                5,
                &[2],
                2,
            );
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
        }),
        ("Brightwood Tracker", || {
            // "{5}{G}, {T}: Look at the top four cards of your library. You may reveal a
            // creature card from among them and put it into your hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Brightwood Tracker");
            pay(&mut t, P0, "5G");
            dig_to_hand(
                &mut t,
                s,
                "creature card",
                &[
                    "Shock",
                    "Grizzly Bears",
                    "Mind Stone",
                    "Hill Giant",
                    "Craw Wurm",
                ],
                4,
                &[1, 3],
                3,
            );
        }),
        ("Recruitment Officer", || {
            // "{3}{W}: Look at the top four cards of your library. You may reveal a
            // creature card with mana value 3 or less from among them and put it into your
            // hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Recruitment Officer");
            pay(&mut t, P0, "3W");
            dig_to_hand(
                &mut t,
                s,
                "mana value 3",
                &[
                    "Hill Giant",
                    "Gray Ogre",
                    "Shock",
                    "Grizzly Bears",
                    "Savannah Lions",
                ],
                4,
                &[1, 3],
                1,
            );
        }),
        ("Squad Rallier", || {
            // "{2}{W}: Look at the top four cards of your library. You may reveal a
            // creature card with power 2 or less from among them and put it into your
            // hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Squad Rallier");
            pay(&mut t, P0, "2W");
            dig_to_hand(
                &mut t,
                s,
                "power 2",
                &[
                    "Hill Giant",
                    "Grizzly Bears",
                    "Glorious Anthem",
                    "Savannah Lions",
                    "Gray Ogre",
                ],
                4,
                &[1, 3],
                3,
            );
        }),
        ("Water Tribe Rallier", || {
            // "Waterbend {5}: Look at the top four cards of your library. You may reveal a
            // creature card with power 3 or less from among them and put it into your
            // hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Water Tribe Rallier");
            let l = pay(&mut t, P0, "4");
            // Waterbend {5}: four Wastes and an Ornithopter (which came under P0's control
            // this turn) tapped for the fifth {1}.
            let thopter = t.battlefield_sick(P0, "Ornithopter");
            let theirs = t.battlefield(P1, "Ornithopter");
            choose(&mut t, P0, &[thopter]);
            dig_to_hand(
                &mut t,
                s,
                "power 3",
                &[
                    "Rumbling Baloth",
                    "Hill Giant",
                    "Mind Stone",
                    "Grizzly Bears",
                    "Savannah Lions",
                ],
                4,
                &[1, 3],
                1,
            );
            chose_among(&t, thopter, &[thopter, s], &[theirs, l[0]]);
            assert!(t.obj_now(thopter).tapped && all_tapped(&t, &l));
            assert!(!t.obj_now(theirs).tapped);
        }),
        ("Lupinflower Village", || {
            // "{1}{W}, {T}, Sacrifice ~: Look at the top six cards of your library. You may
            // reveal a Bat, Bird, Mouse, or Rabbit card from among them and put it into
            // your hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lupinflower Village");
            pay(&mut t, P0, "1W");
            dig_to_hand(
                &mut t,
                s,
                "rabbit",
                &[
                    "Kelinore Bat",
                    "Grizzly Bears",
                    "Birds of Paradise",
                    "Vizzerdrix",
                    "Heartfire Hero",
                    "Forest",
                    "Gloomhunter",
                ],
                6,
                &[0, 2, 3, 4],
                3,
            );
        }),
        ("Search for Azcanta // Azcanta, the Sunken Ruin", || {
            // Azcanta: "{2}{U}, {T}: Look at the top four cards of your library. You may
            // reveal a noncreature, nonland card from among them and put it into your hand.
            // Put the rest on the bottom of your library in any order."
            let mut t = TestGame::new(2);
            let s = back_face(&mut t, P0, "Search for Azcanta // Azcanta, the Sunken Ruin");
            pay(&mut t, P0, "2U");
            dig_to_hand(
                &mut t,
                s,
                "noncreature",
                &["Grizzly Bears", "Forest", "Mind Stone", "Shock", "Opt"],
                4,
                &[2, 3],
                2,
            );
        }),
        ("Stoneforge Acolyte", || {
            // "Cohort — {T}, Tap an untapped Ally you control: Look at the top four cards
            // of your library. You may reveal an Equipment card from among them and put it
            // into your hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stoneforge Acolyte");
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Expedition Envoy");
            assert!(refused(&mut t, P0, s, "equipment", &[]), "no other Ally");
            let ally = t.battlefield(P0, "Expedition Envoy");
            let ids = stack(
                &mut t,
                P0,
                &[
                    "Mind Stone",
                    "Short Sword",
                    "Grizzly Bears",
                    "Viridian Claw",
                    "Opt",
                ],
            );
            choose(&mut t, P0, &[ally]);
            choose(&mut t, P0, &[ids[3]]);
            act(&mut t, P0, s, "equipment", &[]).expect("activating");
            chose_among(&t, ally, &[ally], &[bears]);
            t.resolve_all();
            last_offers(&t, &[ids[1], ids[3]], &[ids[0], ids[2], ids[4]]);
            assert_eq!(choice_bounds(&t, ids[3]), (0, 1), "may take one");
            assert!(now_in(&t, ids[3], Zone::Hand(P0)));
            assert!(revealed(&t, "Viridian Claw"), "revealed");
            bottom_set(&t, P0, &ids[..3]);
            assert!(order_asked(&t, P0), "the rest in any order: P0 orders them");
            assert!(t.obj_now(ally).tapped && t.obj_now(s).tapped);
        }),
        ("Avengers Tower", || {
            // "{4}, {T}: Look at the top three cards of your library. You may reveal a Hero
            // card from among them and put it into your hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Avengers Tower");
            pay(&mut t, P0, "4");
            dig_to_hand(
                &mut t,
                s,
                "top three",
                &[
                    "Grizzly Bears",
                    "Ant-Man, Scott Lang",
                    "Mind Stone",
                    "The Whizzer, Classic Speedster",
                ],
                3,
                &[1],
                1,
            );
        }),
        ("Calix, Destiny's Hand", || {
            // "+1: Look at the top four cards of your library. You may reveal an enchantment
            // card from among them and put that card into your hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Calix, Destiny's Hand");
            dig_to_hand(
                &mut t,
                s,
                "enchantment card",
                &[
                    "Grizzly Bears",
                    "Glorious Anthem",
                    "Mind Stone",
                    "Holy Strength",
                    "Glorious Anthem",
                ],
                4,
                &[1, 3],
                3,
            );
        }),
        ("Tezzeret, Agent of Bolas", || {
            // "+1: Look at the top five cards of your library. You may reveal an artifact
            // card from among them and put it into your hand. ..."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tezzeret, Agent of Bolas");
            dig_to_hand(
                &mut t,
                s,
                "artifact card",
                &[
                    "Grizzly Bears",
                    "Ornithopter",
                    "Shock",
                    "Forest",
                    "Mind Stone",
                    "Mind Stone",
                ],
                5,
                &[1, 4],
                4,
            );
        }),
        ("Icon of Ancestry", || {
            // "As ~ enters, choose a creature type." / "{3}, {T}: Look at the top three
            // cards of your library. You may reveal a creature card of the chosen type
            // from among them and put it into your hand. ..."
            let mut t = TestGame::new(2);
            let types = &mtg_engine::types::subtype_lists().creature;
            let bear = types.iter().position(|x| x == "Bear").unwrap();
            option(&mut t, P0, bear);
            let s = t.enter(P0, "Icon of Ancestry");
            t.resolve_all();
            pay(&mut t, P0, "3");
            dig_to_hand(
                &mut t,
                s,
                "chosen type",
                &["Savannah Lions", "Grizzly Bears", "Forest", "Grizzly Bears"],
                3,
                &[1],
                1,
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_look_split() {
    cr!("602.2");
    let rows: &[Row] = &[
        ("Waker of Waves", || {
            // "{1}{U}, Discard ~: Look at the top two cards of your library. Put one of them
            // into your hand and the other into your graveyard."
            ruling!(
                "Waker of Waves",
                "You can activate the last ability of Waker of Waves only if it's in your hand."
            );
            let mut t = TestGame::new(2);
            let w = t.battlefield(P0, "Waker of Waves");
            pay(&mut t, P0, "1U");
            assert!(refused(&mut t, P0, w, "top two", &[]), "on the battlefield");
            let s = t.hand(P0, "Waker of Waves");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            choose(&mut t, P0, &[top[1]]);
            act(&mut t, P0, s, "top two", &[]).expect("activating from hand");
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "discarded");
            t.resolve_all();
            last_offers(&t, &top[..2], &top[2..]);
            assert!(now_in(&t, top[1], Zone::Hand(P0)));
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)));
            assert_eq!(top_n(&t, P0, 1), vec![top[2]]);
            hands(&t, &[1, 0]);
        }),
        ("Orazca Puzzle-Door", || {
            // "{1}, {T}, Sacrifice ~: Look at the top two cards of your library. Put one of
            // those cards into your hand and the other into your graveyard."
            ruling!(
                "Orazca Puzzle-Door",
                "If there is only one card in your library, you put it into your hand."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Orazca Puzzle-Door");
            pay(&mut t, P0, "1");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            choose(&mut t, P0, &[top[0]]);
            act(&mut t, P0, s, "top two", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &top[..2], &top[2..]);
            assert!(now_in(&t, top[0], Zone::Hand(P0)));
            assert!(now_in(&t, top[1], Zone::Graveyard(P0)));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Orazca Puzzle-Door");
            pay(&mut t, P0, "1");
            t.g.players[0].library.clear();
            let only = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "top two", &[]).expect("activating");
            t.resolve_all();
            assert!(
                now_in(&t, only[0], Zone::Hand(P0)),
                "the only card: to hand"
            );
            yards(&t, &[1, 0]);
        }),
        ("Keskit, the Flesh Sculptor", || {
            // "{T}, Sacrifice three other artifacts and/or creatures: Look at the top three
            // cards of your library. Put two of them into your hand and the other into
            // your graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Keskit, the Flesh Sculptor");
            let a = t.battlefield(P0, "Mind Stone");
            let b = t.battlefield(P0, "Grizzly Bears");
            let land = t.battlefield(P0, "Forest");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Mind Stone");
            assert!(refused(&mut t, P0, s, "top three", &[]), "two others");
            let c = t.battlefield(P0, "Ornithopter");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt", "Duress"]);
            choose(&mut t, P0, &[a, b, c]);
            choose(&mut t, P0, &[top[0], top[2]]);
            act(&mut t, P0, s, "top three", &[]).expect("activating");
            chose_among(&t, a, &[a, b, c], &[s, land, anthem, theirs]);
            all_in(&t, &[a, b, c], Zone::Graveyard(P0));
            t.resolve_all();
            all_in(&t, &[top[0], top[2]], Zone::Hand(P0));
            assert!(now_in(&t, top[1], Zone::Graveyard(P0)));
            assert_eq!(top_n(&t, P0, 1), vec![top[3]]);
            hands(&t, &[2, 0]);
        }),
        ("Soulcipher Board // Cipherbound Spirit", || {
            // "{1}{U}, {T}: Look at the top two cards of your library. Put one of them into
            // your graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soulcipher Board // Cipherbound Spirit");
            pay(&mut t, P0, "1U");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            choose(&mut t, P0, &[top[1]]);
            act(&mut t, P0, s, "top two", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &top[..2], &top[2..]);
            assert!(now_in(&t, top[1], Zone::Graveyard(P0)));
            assert_eq!(top_n(&t, P0, 2), vec![top[0], top[2]], "the other stays");
            hands(&t, &[0, 0]);
        }),
        ("The Mana Rig", || {
            // "{X}{X}{X}, {T}: Look at the top X cards of your library. Put up to two of
            // them into your hand and the rest on the bottom of your library in a random
            // order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Mana Rig");
            let l = pay(&mut t, P0, "9");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt", "Duress"]);
            x_is(&mut t, P0, 3);
            choose(&mut t, P0, &[top[0], top[2]]);
            act(&mut t, P0, s, "up to two", &[]).expect("activating");
            assert!(all_tapped(&t, &l), "{{X}}{{X}}{{X}} with X 3: nine");
            t.resolve_all();
            last_offers(&t, &top[..3], &top[3..]);
            assert_eq!(choice_bounds(&t, top[0]), (0, 2), "up to two");
            all_in(&t, &[top[0], top[2]], Zone::Hand(P0));
            bottom_set(&t, P0, &[top[1]]);
            assert_eq!(top_n(&t, P0, 1), vec![top[3]]);
        }),
        ("Arcane Investigator", || {
            // "{5}{U}: Roll a d20. 1—9 | Draw a card. 10—20 | Look at the top three cards
            // of your library. Put one of them into your hand and the rest on the bottom
            // of your library in any order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Arcane Investigator");
            pay(&mut t, P0, "5U5U");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt", "Duress"]);
            t.g.dice.loaded.push_back(9);
            act(&mut t, P0, s, "d20", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Hand(P0)), "9: draw a card");
            hands(&t, &[1, 0]);
            t.g.dice.loaded.push_back(10);
            choose(&mut t, P0, &[top[2]]);
            act(&mut t, P0, s, "d20", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &top[1..], &[]);
            assert!(
                now_in(&t, top[2], Zone::Hand(P0)),
                "10: look at three, take one"
            );
            bottom_set(&t, P0, &[top[1], top[3]]);
            assert!(order_asked(&t, P0), "the rest in any order: P0 orders them");
            hands(&t, &[2, 0]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_look_onto_battlefield() {
    cr!("602.2", "401.4");
    let rows: &[Row] = &[
        ("Kinnan, Bonder Prodigy", || {
            // "{5}{G}{U}: Look at the top five cards of your library. You may put a
            // non-Human creature card from among them onto the battlefield. Put the rest on
            // the bottom of your library in a random order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kinnan, Bonder Prodigy");
            pay(&mut t, P0, "5GU");
            let top = stack(
                &mut t,
                P0,
                &[
                    "Valeron Outlander",
                    "Grizzly Bears",
                    "Mind Stone",
                    "Savannah Lions",
                    "Forest",
                    "Hill Giant",
                ],
            );
            choose(&mut t, P0, &[top[1]]);
            act(&mut t, P0, s, "non-human", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &[top[1], top[3]], &[top[0], top[2], top[4], top[5]]);
            assert_eq!(choice_bounds(&t, top[1]), (0, 1), "may put one");
            assert!(t.on_battlefield(top[1]));
            assert_eq!(t.obj_now(top[1]).controller, P0);
            bottom_set(&t, P0, &[top[0], top[2], top[3], top[4]]);
            assert!(!order_asked(&t, P0), "a random order: nobody orders them");
            assert_eq!(top_n(&t, P0, 1), vec![top[5]]);
        }),
        ("Mayael the Anima", || {
            // "{3}{R}{G}{W}, {T}: Look at the top five cards of your library. You may put a
            // creature card with power 5 or greater from among them onto the battlefield.
            // Put the rest on the bottom of your library in any order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mayael the Anima");
            pay(&mut t, P0, "3RGW");
            let top = stack(
                &mut t,
                P0,
                &[
                    "Rumbling Baloth",
                    "Spined Wurm",
                    "Mind Stone",
                    "Craw Wurm",
                    "Forest",
                    "Craw Wurm",
                ],
            );
            choose(&mut t, P0, &[top[1]]);
            act(&mut t, P0, s, "power 5", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &[top[1], top[3]], &[top[0], top[2], top[4], top[5]]);
            assert_eq!(choice_bounds(&t, top[1]), (0, 1), "may put one");
            assert!(t.on_battlefield(top[1]));
            bottom_set(&t, P0, &[top[0], top[2], top[3], top[4]]);
            assert!(order_asked(&t, P0), "any order");
        }),
        ("Vivien's Arkbow", || {
            // "{X}, {T}, Discard a card: Look at the top X cards of your library. You may
            // put a creature card with mana value X or less from among them onto the
            // battlefield. Put the rest on the bottom of your library in a random order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vivien's Arkbow");
            pay(&mut t, P0, "3");
            let d = t.hand(P0, "Shock");
            let top = stack(
                &mut t,
                P0,
                &["Hill Giant", "Gray Ogre", "Mind Stone", "Grizzly Bears"],
            );
            x_is(&mut t, P0, 3);
            choose(&mut t, P0, &[d]);
            choose(&mut t, P0, &[top[1]]);
            act(&mut t, P0, s, "top x", &[]).expect("activating");
            assert!(now_in(&t, d, Zone::Graveyard(P0)));
            t.resolve_all();
            last_offers(&t, &[top[1]], &[top[0], top[2], top[3]]);
            assert_eq!(choice_bounds(&t, top[1]), (0, 1), "may put one");
            assert!(t.on_battlefield(top[1]));
            bottom_set(&t, P0, &[top[0], top[2]]);
            assert!(!order_asked(&t, P0), "a random order: nobody orders them");
            assert_eq!(top_n(&t, P0, 1), vec![top[3]]);
        }),
        ("Lantern of Revealing", || {
            // "{4}, {T}: Look at the top card of your library. If it's a land card, you may
            // put it onto the battlefield tapped. If you don't put the card onto the
            // battlefield, you may put it on the bottom of your library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lantern of Revealing");
            pay(&mut t, P0, "4");
            let top = stack(&mut t, P0, &["Forest"]);
            t.answer_yes(P0, true);
            act(&mut t, P0, s, "land card", &[]).expect("activating");
            t.resolve_all();
            assert!(t.on_battlefield(top[0]) && t.obj_now(top[0]).tapped);
            assert_eq!(t.obj_now(top[0]).controller, P0);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lantern of Revealing");
            pay(&mut t, P0, "4");
            let top = stack(&mut t, P0, &["Grizzly Bears"]);
            t.answer_yes(P0, true);
            act(&mut t, P0, s, "land card", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(
                bottom_n(&t, P0, 1),
                vec![t.g.current(top[0])],
                "not a land: to the bottom"
            );
            assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
            // A land, declined both times: it stays on top.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lantern of Revealing");
            pay(&mut t, P0, "4");
            let top = stack(&mut t, P0, &["Forest"]);
            t.answer_yes(P0, false);
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "land card", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(top_n(&t, P0, 1), vec![top[0]], "declined: stays on top");
            assert!(t.named_on_battlefield("Forest").is_empty());
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_look_only() {
    cr!("602.2", "401.2", "115.1");
    let rows: &[Row] = &[
        ("Rootwater Mystic", || {
            // "{1}{U}: Look at the top card of target player's library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rootwater Mystic");
            let l = pay(&mut t, P0, "1U");
            let before = top_n(&t, P1, 5);
            act(&mut t, P0, s, "look", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            assert!(all_tapped(&t, &l));
            t.resolve_all();
            assert_eq!(top_n(&t, P1, 5), before, "left as it was");
            assert!(!order_asked(&t, P0) && !order_asked(&t, P1));
            hands(&t, &[0, 0]);
            yards(&t, &[0, 0]);
        }),
        ("Orcish Spy", || {
            // "{T}: Look at the top three cards of target player's library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Orcish Spy");
            stack(&mut t, P1, &["Lightning Bolt", "Shock", "Opt"]);
            let before = top_n(&t, P1, 5);
            act(&mut t, P0, s, "look", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            assert_eq!(top_n(&t, P1, 5), before, "left in the same order");
            assert!(!order_asked(&t, P0) && !order_asked(&t, P1));
            hands(&t, &[0, 0]);
        }),
        ("Moonring Island", || {
            // "{U}, {T}: Look at the top card of target player's library. Activate only if
            // you control two or more blue permanents."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Moonring Island");
            pay(&mut t, P0, "U");
            t.battlefield(P0, "Wind Drake");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Wind Drake");
            assert!(
                refused(&mut t, P0, s, "look", &[pl(P1)]),
                "one blue permanent"
            );
            t.battlefield(P0, "Wind Drake");
            let before = top_n(&t, P1, 3);
            act(&mut t, P0, s, "look", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            assert_eq!(top_n(&t, P1, 3), before);
            assert!(t.obj_now(s).tapped);
        }),
        ("Glasses of Urza", || {
            // "{T}: Look at target player's hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Glasses of Urza");
            in_hand(&mut t, P1, &["Grizzly Bears", "Lightning Bolt"]);
            act(&mut t, P0, s, "hand", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            let log = t.dump_log();
            let line = log
                .lines()
                .find(|l| l.contains("looks at"))
                .expect("a look at the hand");
            assert!(
                line.contains("P1")
                    && line.contains("Grizzly Bears")
                    && line.contains("Lightning Bolt"),
                "P0 sees P1's hand: {line}"
            );
            hands(&t, &[0, 2]);
            assert!(t.obj_now(s).tapped);
        }),
        ("Gilt-Leaf Seer", || {
            // "{G}, {T}: Look at the top two cards of your library, then put them back in
            // any order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gilt-Leaf Seer");
            pay(&mut t, P0, "G");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
            act(&mut t, P0, s, "any order", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(top_n(&t, P0, 3), vec![top[1], top[0], top[2]]);
        }),
        ("Information Dealer", || {
            // "{T}: Look at the top X cards of your library, where X is the number of
            // Wizards on the battlefield, then put them back in any order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Information Dealer");
            t.battlefield(P1, "Prodigal Sorcerer");
            t.battlefield(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
            act(&mut t, P0, s, "any order", &[]).expect("activating");
            t.resolve_all();
            let items = t
                .asked()
                .into_iter()
                .find_map(|(_, d)| match d {
                    Decision::Order { items, .. } => Some(items),
                    _ => None,
                })
                .expect("an order");
            assert_eq!(items.len(), 2, "two Wizards (both players')");
            assert_eq!(top_n(&t, P0, 3), vec![top[1], top[0], top[2]]);
        }),
        ("Descendant of Soramaro", || {
            // "{1}{U}: Look at the top X cards of your library, where X is the number of
            // cards in your hand, then put them back in any order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Descendant of Soramaro");
            pay(&mut t, P0, "1U");
            in_hand(&mut t, P0, &["Forest", "Forest"]);
            in_hand(&mut t, P1, &["Forest", "Forest", "Forest"]);
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
            act(&mut t, P0, s, "any order", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(top_n(&t, P0, 3), vec![top[1], top[0], top[2]]);
        }),
        ("Elemental Augury", || {
            // "{3}: Look at the top three cards of target player's library, then put them
            // back in any order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elemental Augury");
            pay(&mut t, P0, "3");
            let top = stack(&mut t, P1, &["Lightning Bolt", "Shock", "Opt", "Duress"]);
            t.answer(P0, DecisionKind::Order, Answer::Indices(vec![2, 1, 0]));
            act(&mut t, P0, s, "any order", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            assert!(
                order_asked(&t, P0) && !order_asked(&t, P1),
                "P0 orders them"
            );
            assert_eq!(top_n(&t, P1, 4), vec![top[2], top[1], top[0], top[3]]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_look_then_maybe() {
    cr!("602.2", "701.20a");
    let rows: &[Row] = &[
        ("Lurking Informant", || {
            // "{2}, {T}: Look at the top card of target player's library. You may put that
            // card into that player's graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lurking Informant");
            pay(&mut t, P0, "2");
            let top = stack(&mut t, P1, &["Lightning Bolt", "Shock"]);
            t.answer_yes(P0, true);
            act(&mut t, P0, s, "graveyard", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Graveyard(P1)));
            yards(&t, &[0, 1]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lurking Informant");
            pay(&mut t, P0, "2");
            let top = stack(&mut t, P1, &["Lightning Bolt"]);
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "graveyard", &[pl(P1)]).expect("activating");
            t.resolve_all();
            assert_eq!(top_n(&t, P1, 1), vec![top[0]], "declined: stays on top");
        }),
        ("Wand of Denial", || {
            // "{T}: Look at the top card of target player's library. If it's a nonland
            // card, you may pay 2 life. If you do, put it into that player's graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wand of Denial");
            let top = stack(&mut t, P1, &["Lightning Bolt", "Forest"]);
            t.answer_yes(P0, true);
            act(&mut t, P0, s, "2 life", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Graveyard(P1)));
            lives(&t, &[18, 20]);
            t.g.untap(s);
            t.answer_yes(P0, true);
            act(&mut t, P0, s, "2 life", &[pl(P1)]).expect("activating");
            t.resolve_all();
            assert_eq!(top_n(&t, P1, 1), vec![top[1]], "a land: stays");
            lives(&t, &[18, 20]);
            // A nonland card, declined: no life paid, it stays.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wand of Denial");
            let top = stack(&mut t, P1, &["Lightning Bolt"]);
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "2 life", &[pl(P1)]).expect("activating");
            t.resolve_all();
            assert_eq!(top_n(&t, P1, 1), vec![top[0]], "declined: stays");
            lives(&t, &[20, 20]);
        }),
        ("Bucolic Ranch", || {
            // "{3}, {T}: Look at the top card of your library. If it's a Mount card, you may
            // reveal it and put it into your hand. If you don't put it into your hand, you
            // may put it on the bottom of your library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bucolic Ranch");
            pay(&mut t, P0, "3");
            let top = stack(&mut t, P0, &["Brightfield Mustang"]);
            t.answer_yes(P0, true);
            act(&mut t, P0, s, "mount card", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Hand(P0)));
            assert!(t.dump_log().contains("reveals Brightfield Mustang"));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bucolic Ranch");
            pay(&mut t, P0, "3");
            let top = stack(&mut t, P0, &["Grizzly Bears"]);
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            act(&mut t, P0, s, "mount card", &[]).expect("activating");
            t.resolve_all();
            hands(&t, &[0, 0]);
            assert_eq!(
                bottom_n(&t, P0, 1),
                vec![t.g.current(top[0])],
                "not a Mount: to the bottom"
            );
            // A Mount, declined both times: it stays on top, unrevealed.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bucolic Ranch");
            pay(&mut t, P0, "3");
            let top = stack(&mut t, P0, &["Brightfield Mustang"]);
            t.answer_yes(P0, false);
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "mount card", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(top_n(&t, P0, 1), vec![top[0]], "declined: stays on top");
            assert!(!revealed(&t, "Brightfield Mustang"));
            hands(&t, &[0, 0]);
        }),
        ("Iron Lad, Diverging Destiny", || {
            // "{T}: Reveal the top card of your library. If it's an artifact card, draw a
            // card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Iron Lad, Diverging Destiny");
            let top = stack(&mut t, P0, &["Mind Stone", "Grizzly Bears"]);
            act(&mut t, P0, s, "reveal", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Hand(P0)), "an artifact: drawn");
            assert!(t.dump_log().contains("reveals Mind Stone"));
            t.g.untap(s);
            act(&mut t, P0, s, "reveal", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(top_n(&t, P0, 1), vec![top[1]], "a creature: not drawn");
            hands(&t, &[1, 0]);
        }),
        ("Page, Loose Leaf", || {
            // "Grandeur — Discard another card named Page, Loose Leaf: Reveal cards from the
            // top of your library until you reveal an instant or sorcery card. Put that
            // card into your hand and the rest on the bottom of your library in a random
            // order."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Page, Loose Leaf");
            let other = t.hand(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "reveal cards", &[]), "no other Page");
            let page = t.hand(P0, "Page, Loose Leaf");
            let top = stack(&mut t, P0, &["Grizzly Bears", "Forest", "Shock", "Opt"]);
            choose(&mut t, P0, &[page]);
            act(&mut t, P0, s, "reveal cards", &[]).expect("activating");
            chose_among(&t, page, &[page], &[other]);
            assert!(now_in(&t, page, Zone::Graveyard(P0)));
            t.resolve_all();
            assert!(now_in(&t, top[2], Zone::Hand(P0)), "the first instant");
            let log = t.dump_log();
            for n in ["Grizzly Bears", "Forest", "Shock"] {
                assert!(
                    log.lines().any(|l| l.contains("reveals") && l.contains(n)),
                    "{n} revealed"
                );
            }
            bottom_set(&t, P0, &top[..2]);
            assert_eq!(top_n(&t, P0, 1), vec![top[3]]);
        }),
    ];
    run_rows(rows);
}
