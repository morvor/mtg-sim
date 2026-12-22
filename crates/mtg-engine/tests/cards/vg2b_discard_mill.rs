//! verified-gap-2 (chunk B): activated abilities that make a player discard, mill, scry
//! or surveil: "target player/opponent discards N cards" (the player chooses), "at
//! random" (nobody chooses), "look at target player's hand and choose a card from it",
//! "reveals their hand. You choose a nonland card", "reveals X cards ... you choose one";
//! "target player mills N", "each opponent mills", "mill ..., you may put a <kind> card
//! from among them into your hand", "you gain 1 life for each land card milled"; scry and
//! surveil with sacrifice, tap and blight costs and activation conditions. Each row checks
//! whose cards moved where (with a decoy player whose cards don't), who made the choice
//! and among which cards, the cost's filter and the activation restriction.

use super::vg2b_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2b_discard() {
    cr!("602.2", "701.9a", "701.9b", "115.1", "602.5d");
    let rows: &[Row] = &[
        ("Urborg Mindsucker", || {
            // "{B}, Sacrifice ~: Target opponent discards a card at random. Activate only
            // as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Urborg Mindsucker");
            pay(&mut t, P0, "B");
            let mine = t.hand(P0, "Shock");
            let theirs = in_hand(&mut t, P1, &["Grizzly Bears", "Lightning Bolt"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "random", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "random", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1], &[P0]);
            t.resolve_all();
            assert!(entity_choices(&t, P1).is_empty(), "at random");
            hands(&t, &[1, 1]);
            yards(&t, &[1, 1]);
            assert!(now_in(&t, mine, Zone::Hand(P0)));
            let n = theirs
                .iter()
                .filter(|c| now_in(&t, **c, Zone::Graveyard(P1)))
                .count();
            assert_eq!(n, 1);
        }),
        ("Seer's Vision", || {
            // "Sacrifice ~: Look at target player's hand and choose a card from it. That
            // player discards that card. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Seer's Vision");
            let theirs = in_hand(&mut t, P1, &["Grizzly Bears", "Forest"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "look at", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[theirs[1]]);
            act(&mut t, P0, s, "look at", &[pl(P1)]).expect("activating");
            t.resolve_all();
            p_offers(&t, P0, &theirs, &[]);
            assert!(now_in(&t, theirs[1], Zone::Graveyard(P1)));
            assert!(now_in(&t, theirs[0], Zone::Hand(P1)));
        }),
        ("Thrull Surgeon", || {
            // "{1}{B}, Sacrifice ~: Look at target player's hand and choose a card from it.
            // That player discards that card. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thrull Surgeon");
            pay(&mut t, P0, "1B");
            let theirs = in_hand(&mut t, P1, &["Grizzly Bears", "Forest"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "look at", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[theirs[0]]);
            act(&mut t, P0, s, "look at", &[pl(P1)]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            t.resolve_all();
            p_offers(&t, P0, &theirs, &[]);
            assert!(now_in(&t, theirs[0], Zone::Graveyard(P1)));
            assert!(now_in(&t, theirs[1], Zone::Hand(P1)));
        }),
        ("Cinderhaze Wretch", || {
            // "{T}: Target player discards a card. Activate only during your turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cinderhaze Wretch");
            let theirs = in_hand(&mut t, P1, &["Grizzly Bears", "Forest"]);
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "discards", &[pl(P1)]), "P1's turn");
            t.set_step(P0, Step::Upkeep);
            choose(&mut t, P1, &[theirs[1]]);
            act(&mut t, P0, s, "discards", &[pl(P1)]).expect("in P0's upkeep");
            t.resolve_all();
            assert!(was_offered(&t, P1, theirs[0]), "the player chooses");
            assert!(now_in(&t, theirs[1], Zone::Graveyard(P1)));
            hands(&t, &[0, 1]);
        }),
        ("Gwendlyn Di Corci", || {
            // "{T}: Target player discards a card at random. Activate only during your
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gwendlyn Di Corci");
            in_hand(&mut t, P1, &["Grizzly Bears", "Forest"]);
            let mine = t.hand(P0, "Shock");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "random", &[pl(P1)]), "P1's turn");
            t.set_step(P0, Step::End);
            act(&mut t, P0, s, "random", &[pl(P1)]).expect("in P0's end step");
            t.resolve_all();
            assert!(entity_choices(&t, P1).is_empty(), "at random");
            hands(&t, &[1, 1]);
            yards(&t, &[0, 1]);
            assert!(now_in(&t, mine, Zone::Hand(P0)));
        }),
        ("Nezumi Bone-Reader", || {
            // "{B}, Sacrifice a creature: Target player discards a card. Activate only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nezumi Bone-Reader");
            pay(&mut t, P0, "B");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let their_c = t.battlefield(P1, "Grizzly Bears");
            let theirs = in_hand(&mut t, P1, &["Hill Giant", "Forest"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "discards", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[bears]);
            choose(&mut t, P1, &[theirs[1]]);
            act(&mut t, P0, s, "discards", &[pl(P1)]).expect("activating");
            chose_among(&t, bears, &[bears, s], &[stone, their_c]);
            assert!(now_in(&t, bears, Zone::Graveyard(P0)));
            t.resolve_all();
            p_offers(&t, P1, &theirs, &[]);
            assert!(now_in(&t, theirs[1], Zone::Graveyard(P1)), "P1's choice");
            assert!(now_in(&t, theirs[0], Zone::Hand(P1)));
            hands(&t, &[0, 1]);
        }),
        ("Sadistic Hypnotist", || {
            // "Sacrifice a creature: Target player discards two cards. Activate only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sadistic Hypnotist");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let their_c = t.battlefield(P1, "Grizzly Bears");
            let theirs = in_hand(&mut t, P1, &["Hill Giant", "Forest", "Shock"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "two", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[bears]);
            choose(&mut t, P1, &[theirs[0], theirs[2]]);
            act(&mut t, P0, s, "two", &[pl(P1)]).expect("activating");
            chose_among(&t, bears, &[bears, s], &[stone, their_c]);
            t.resolve_all();
            all_in(&t, &[theirs[0], theirs[2]], Zone::Graveyard(P1));
            assert!(now_in(&t, theirs[1], Zone::Hand(P1)));
            hands(&t, &[0, 1]);
        }),
        ("Liliana's Steward", || {
            // "{T}, Sacrifice ~: Target opponent discards a card. Activate only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Liliana's Steward");
            let theirs = in_hand(&mut t, P1, &["Hill Giant", "Forest"]);
            let mine = t.hand(P0, "Shock");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "discards", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P1, &[theirs[1]]);
            act(&mut t, P0, s, "discards", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1], &[P0]);
            t.resolve_all();
            assert!(now_in(&t, theirs[1], Zone::Graveyard(P1)));
            assert!(now_in(&t, mine, Zone::Hand(P0)));
            hands(&t, &[1, 1]);
        }),
        ("Implement of Malice", || {
            // "{B}, Sacrifice ~: Target player discards a card. Activate only as a
            // sorcery." / "When ~ is put into a graveyard from the battlefield, draw a
            // card."
            ruling!(
                "Implement of Malice",
                "you'll draw a card from its second ability before the first ability resolves"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Implement of Malice");
            pay(&mut t, P0, "B");
            let theirs = in_hand(&mut t, P1, &["Hill Giant", "Forest"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "discards", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P1, &[theirs[1]]);
            act(&mut t, P0, s, "discards", &[pl(P1)]).expect("activating");
            t.resolve();
            hands(&t, &[1, 2]);
            t.resolve_all();
            assert!(now_in(&t, theirs[1], Zone::Graveyard(P1)));
            hands(&t, &[1, 1]);
        }),
        ("He Who Hungers", || {
            // "{1}, Sacrifice a Spirit: Target opponent reveals their hand. You choose a
            // card from it. That player discards that card. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "He Who Hungers");
            pay(&mut t, P0, "1");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let their_sp = t.battlefield(P1, "Kami of Ancient Law");
            let spirit = t.battlefield(P0, "Kami of Ancient Law");
            let theirs = in_hand(&mut t, P1, &["Hill Giant", "Forest"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "reveals", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[spirit]);
            choose(&mut t, P0, &[theirs[1]]);
            act(&mut t, P0, s, "reveals", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1], &[P0]);
            chose_among(&t, spirit, &[spirit, s], &[bears, their_sp]);
            t.resolve_all();
            p_offers(&t, P0, &theirs, &[]);
            assert!(
                revealed(&t, "Hill Giant") && revealed(&t, "Forest"),
                "hand revealed"
            );
            assert!(
                now_in(&t, theirs[1], Zone::Graveyard(P1)),
                "a land may be chosen"
            );
            assert!(now_in(&t, theirs[0], Zone::Hand(P1)));
        }),
        ("Pilfering Imp", || {
            // "{1}{B}, {T}, Sacrifice ~: Target opponent reveals their hand. You choose a
            // nonland card from it. That player discards that card. Activate only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pilfering Imp");
            pay(&mut t, P0, "1B");
            let theirs = in_hand(&mut t, P1, &["Hill Giant", "Forest", "Shock"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "nonland", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[theirs[2]]);
            act(&mut t, P0, s, "nonland", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1], &[P0]);
            t.resolve_all();
            p_offers(&t, P0, &[theirs[0], theirs[2]], &[theirs[1]]);
            for n in ["Hill Giant", "Forest", "Shock"] {
                assert!(revealed(&t, n), "{n} revealed");
            }
            assert!(now_in(&t, theirs[2], Zone::Graveyard(P1)));
            hands(&t, &[0, 2]);
        }),
        ("Greel, Mind Raker", || {
            // "{X}{B}, {T}, Discard two cards: Target player discards X cards at random."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Greel, Mind Raker");
            pay(&mut t, P0, "2B");
            let a = t.hand(P0, "Shock");
            let theirs = in_hand(&mut t, P1, &["Hill Giant", "Forest", "Opt"]);
            x_is(&mut t, P0, 2);
            assert!(
                refused(&mut t, P0, s, "random", &[pl(P1)]),
                "one card to discard"
            );
            let b = t.hand(P0, "Opt");
            x_is(&mut t, P0, 2);
            choose(&mut t, P0, &[a, b]);
            act(&mut t, P0, s, "random", &[pl(P1)]).expect("activating");
            all_in(&t, &[a, b], Zone::Graveyard(P0));
            t.resolve_all();
            assert!(entity_choices(&t, P1).is_empty(), "at random");
            hands(&t, &[0, 1]);
            yards(&t, &[2, 2]);
            let _ = theirs;
        }),
        ("Cabal Interrogator", || {
            // "{X}{B}, {T}: Target player reveals X cards from their hand and you choose
            // one of them. That player discards that card. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cabal Interrogator");
            pay(&mut t, P0, "2B");
            let theirs = in_hand(&mut t, P1, &["Hill Giant", "Forest", "Opt"]);
            p1_turn(&mut t);
            x_is(&mut t, P0, 2);
            assert!(
                refused(&mut t, P0, s, "reveals", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            x_is(&mut t, P0, 2);
            choose(&mut t, P1, &[theirs[0], theirs[1]]);
            choose(&mut t, P0, &[theirs[1]]);
            act(&mut t, P0, s, "reveals", &[pl(P1)]).expect("activating");
            t.resolve_all();
            let reveal = &entity_choices(&t, P1)[0];
            assert_eq!(
                reveal.len(),
                3,
                "P1 picks the cards to reveal from their hand"
            );
            p_offers(&t, P0, &theirs[..2], &[theirs[2]]);
            assert!(revealed(&t, "Hill Giant") && revealed(&t, "Forest"));
            assert!(!revealed(&t, "Opt"), "only the X cards revealed");
            assert!(now_in(&t, theirs[1], Zone::Graveyard(P1)));
            hands(&t, &[0, 2]);
        }),
        ("Augur of Skulls", || {
            // "Sacrifice ~: Target player discards two cards. Activate only during your
            // upkeep."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Augur of Skulls");
            let theirs = in_hand(&mut t, P1, &["Hill Giant", "Forest", "Opt"]);
            assert!(refused(&mut t, P0, s, "two", &[pl(P1)]), "main phase");
            t.set_step(P1, Step::Upkeep);
            assert!(refused(&mut t, P0, s, "two", &[pl(P1)]), "P1's upkeep");
            t.set_step(P0, Step::Upkeep);
            choose(&mut t, P1, &[theirs[0], theirs[1]]);
            act(&mut t, P0, s, "two", &[pl(P1)]).expect("in P0's upkeep");
            t.resolve_all();
            all_in(&t, &theirs[..2], Zone::Graveyard(P1));
            hands(&t, &[0, 1]);
        }),
        ("Ghost-Lit Stalker", || {
            // "Channel — {5}{B}{B}, Discard ~: Target player discards four cards. Activate
            // only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Ghost-Lit Stalker");
            pay(&mut t, P0, "5BB");
            let mine = t.hand(P0, "Shock");
            let theirs = in_hand(
                &mut t,
                P1,
                &["Hill Giant", "Forest", "Opt", "Shock", "Duress"],
            );
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "four", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P1, &theirs[..4]);
            act(&mut t, P0, s, "four", &[pl(P1)]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "discarded as the cost");
            t.resolve_all();
            all_in(&t, &theirs[..4], Zone::Graveyard(P1));
            assert!(now_in(&t, mine, Zone::Hand(P0)));
            hands(&t, &[1, 1]);
        }),
        ("Davriel, Rogue Shadowmage", || {
            // "−1: Target player discards a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Davriel, Rogue Shadowmage");
            let theirs = in_hand(&mut t, P1, &["Hill Giant", "Forest"]);
            choose(&mut t, P1, &[theirs[0]]);
            act(&mut t, P0, s, "discards", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            assert!(now_in(&t, theirs[0], Zone::Graveyard(P1)));
            hands(&t, &[0, 1]);
            assert_eq!(t.counters(s, "loyalty"), 2);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_mill() {
    cr!("602.2", "701.17a", "115.1");
    let rows: &[Row] = &[
        ("Cathartic Adept", || {
            // "{T}: Target player mills a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cathartic Adept");
            let top = stack(&mut t, P1, &["Lightning Bolt", "Shock"]);
            act(&mut t, P0, s, "mills", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Graveyard(P1)));
            yards(&t, &[0, 1]);
            libs(&t, &[30, 31]);
        }),
        ("Hair-Strung Koto", || {
            // "Tap an untapped creature you control: Target player mills a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hair-Strung Koto");
            let tapped = t.battlefield(P0, "Hill Giant");
            t.g.tap(tapped);
            let stone = t.battlefield(P0, "Mind Stone");
            let their_c = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "mills", &[pl(P1)]),
                "no untapped creature"
            );
            let bears = t.battlefield(P0, "Grizzly Bears");
            let top = stack(&mut t, P1, &["Lightning Bolt"]);
            choose(&mut t, P0, &[bears]);
            act(&mut t, P0, s, "mills", &[pl(P1)]).expect("activating");
            chose_among(&t, bears, &[bears], &[tapped, stone, their_c]);
            assert!(t.obj_now(bears).tapped);
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Graveyard(P1)));
            yards(&t, &[0, 1]);
        }),
        ("Excavated Wall", || {
            // "{1}, {T}: Mill a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Excavated Wall");
            let l = pay(&mut t, P0, "1");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            act(&mut t, P0, s, "mill", &[]).expect("activating");
            assert!(all_tapped(&t, &l) && t.obj_now(s).tapped);
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)));
            assert_eq!(top_n(&t, P0, 1), vec![top[1]]);
            yards(&t, &[1, 0]);
            libs(&t, &[31, 30]);
        }),
        ("Morgue Thrull", || {
            // "Sacrifice ~: Mill three cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Morgue Thrull");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt", "Duress"]);
            act(&mut t, P0, s, "mill", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top[..3], Zone::Graveyard(P0));
            assert_eq!(top_n(&t, P0, 1), vec![top[3]]);
            yards(&t, &[4, 0]);
        }),
        ("Minister of Inquiries", || {
            // "{T}, Pay {E}: Target player mills three cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Minister of Inquiries");
            set_energy(&mut t, P1, 2);
            assert!(refused(&mut t, P0, s, "mills", &[pl(P1)]), "no energy");
            set_energy(&mut t, P0, 1);
            act(&mut t, P0, s, "mills", &[pl(P1)]).expect("activating");
            assert_eq!(energy(&t, P0), 0);
            assert_eq!(energy(&t, P1), 2);
            t.resolve_all();
            yards(&t, &[0, 3]);
            libs(&t, &[30, 27]);
        }),
        ("Seer of the Last Tomorrow", || {
            // "{U}, {T}, Discard a card: Target player mills three cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Seer of the Last Tomorrow");
            pay(&mut t, P0, "U");
            assert!(
                refused(&mut t, P0, s, "mills", &[pl(P1)]),
                "no card to discard"
            );
            let c = t.hand(P0, "Shock");
            act(&mut t, P0, s, "mills", &[pl(P1)]).expect("activating");
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            t.resolve_all();
            yards(&t, &[1, 3]);
            libs(&t, &[30, 27]);
        }),
        ("Enigma Eidolon", || {
            // "{U}, Sacrifice ~: Target player mills three cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Enigma Eidolon");
            pay(&mut t, P0, "U");
            act(&mut t, P0, s, "mills", &[pl(P1)]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            t.resolve_all();
            yards(&t, &[1, 3]);
            libs(&t, &[30, 27]);
        }),
        ("Lo and Li, Royal Advisors", || {
            // "{2}{U/B}: Target player mills four cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lo and Li, Royal Advisors");
            let l = pay(&mut t, P0, "2U");
            act(&mut t, P0, s, "mills four", &[pl(P1)]).expect("activating");
            assert!(all_tapped(&t, &l));
            t.resolve_all();
            yards(&t, &[0, 4]);
            libs(&t, &[30, 26]);
        }),
        ("Vessel of Paramnesia", || {
            // "{U}, Sacrifice ~: Target player mills three cards. Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vessel of Paramnesia");
            pay(&mut t, P0, "U");
            let top = stack(&mut t, P0, &["Lightning Bolt"]);
            act(&mut t, P0, s, "mills", &[pl(P1)]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Hand(P0));
            yards(&t, &[1, 3]);
            hands(&t, &[1, 0]);
        }),
        ("Grinding Station", || {
            // "{T}, Sacrifice an artifact: Target player mills three cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grinding Station");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Mind Stone");
            let stone = t.battlefield(P0, "Mind Stone");
            choose(&mut t, P0, &[stone]);
            act(&mut t, P0, s, "mills", &[pl(P1)]).expect("activating");
            chose_among(&t, stone, &[stone], &[bears, land, theirs]);
            t.resolve_all();
            assert!(now_in(&t, stone, Zone::Graveyard(P0)));
            yards(&t, &[1, 3]);
        }),
        ("Jace, Memory Adept", || {
            // "0: Target player mills ten cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Jace, Memory Adept");
            act(&mut t, P0, s, "mills ten", &[pl(P1)]).expect("activating");
            t.resolve_all();
            yards(&t, &[0, 10]);
            libs(&t, &[30, 20]);
            assert_eq!(t.counters(s, "loyalty"), 4);
        }),
        ("Decimator Web", || {
            // "{4}, {T}: Target opponent loses 2 life, gets a poison counter, then mills
            // six cards."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Decimator Web");
            pay(&mut t, P0, "4");
            act(&mut t, P0, s, "mills", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1], &[P0]);
            t.resolve_all();
            lives(&t, &[20, 18]);
            assert_eq!(t.g.player(P1).counter("poison"), 1);
            assert_eq!(t.g.player(P0).counter("poison"), 0);
            yards(&t, &[0, 6]);
        }),
        ("Ashiok, Sculptor of Fears", || {
            // "+2: Draw a card. Each player mills two cards."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Ashiok, Sculptor of Fears");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt", "Duress"]);
            act(&mut t, P0, s, "mills two", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Hand(P0)), "drawn first");
            all_in(&t, &top[1..3], Zone::Graveyard(P0));
            yards(&t, &[2, 2, 2]);
            hands(&t, &[1, 0, 0]);
            assert_eq!(t.counters(s, "loyalty"), 6);
        }),
        ("The Water Crystal", || {
            // "If an opponent would mill one or more cards, they mill that many cards plus
            // four instead." / "{4}{U}{U}, {T}: Each opponent mills cards equal to the
            // number of cards in your hand."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "The Water Crystal");
            pay(&mut t, P0, "4UU");
            in_hand(&mut t, P0, &["Shock", "Opt"]);
            t.hand(P1, "Shock");
            act(&mut t, P0, s, "each opponent", &[]).expect("activating");
            t.resolve_all();
            yards(&t, &[0, 6, 6]);
            libs(&t, &[30, 24, 24]);
        }),
        ("Dune Chanter", || {
            // "{T}: Mill two cards. You gain 1 life for each land card milled this way."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dune Chanter");
            let top = stack(&mut t, P0, &["Forest", "Grizzly Bears", "Island"]);
            act(&mut t, P0, s, "mill two", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top[..2], Zone::Graveyard(P0));
            lives(&t, &[21, 20]);
            yards(&t, &[2, 0]);
        }),
        ("Saprazzan Breaker", || {
            // "{U}: Mill a card. If a land card was milled this way, ~ can't be blocked
            // this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Saprazzan Breaker");
            pay(&mut t, P0, "UU");
            let blocker = t.battlefield(P1, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Forest"]);
            act(&mut t, P0, s, "mill", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)));
            attacking(&mut t, &[s]);
            assert!(can_block(&mut t, blocker, s), "a nonland card");
            act(&mut t, P0, s, "mill", &[]).expect("activating");
            t.resolve_all();
            assert!(now_in(&t, top[1], Zone::Graveyard(P0)));
            assert!(!can_block(&mut t, blocker, s), "a land card");
            t.advance_to(P0, Step::PrecombatMain);
            attacking(&mut t, &[s]);
            assert!(can_block(&mut t, blocker, s), "this turn only");
        }),
        ("Tazri, Stalwart Survivor", || {
            // "{W}{U}{B}{R}{G}, {T}: Mill five cards. Put all creature cards with activated
            // abilities that aren't mana abilities from among the milled cards into your
            // hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tazri, Stalwart Survivor");
            pay(&mut t, P0, "WUBRG");
            let top = stack(
                &mut t,
                P0,
                &[
                    "Prodigal Sorcerer",
                    "Llanowar Elves",
                    "Mind Stone",
                    "Grizzly Bears",
                    "Royal Assassin",
                    "Ghost-Lit Stalker",
                ],
            );
            act(&mut t, P0, s, "mill five", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &[top[0], top[4]], Zone::Hand(P0));
            all_in(&t, &top[1..4], Zone::Graveyard(P0));
            assert_eq!(top_n(&t, P0, 1), vec![top[5]], "only five milled");
            hands(&t, &[2, 0]);
        }),
        ("Rick Jones, Destined Sidekick", || {
            // "{3}, {T}: Mill four cards. You may put a Hero or enchantment card from among
            // those cards into your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rick Jones, Destined Sidekick");
            pay(&mut t, P0, "3");
            let top = stack(
                &mut t,
                P0,
                &[
                    "Ant-Man, Scott Lang",
                    "Glorious Anthem",
                    "Grizzly Bears",
                    "Forest",
                ],
            );
            choose_moved(&mut t, P0, &[top[1]]);
            act(&mut t, P0, s, "mill four", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &top[..2], &top[2..]);
            assert!(now_in(&t, top[1], Zone::Hand(P0)));
            all_in(&t, &[top[0], top[2], top[3]], Zone::Graveyard(P0));
            hands(&t, &[1, 0]);
            // "You may": nothing taken, all four stay in the graveyard.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rick Jones, Destined Sidekick");
            pay(&mut t, P0, "3");
            let top = stack(&mut t, P0, &["Ant-Man, Scott Lang", "Glorious Anthem"]);
            choose(&mut t, P0, &[]);
            act(&mut t, P0, s, "mill four", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Graveyard(P0));
            hands(&t, &[0, 0]);
        }),
        ("Eerie Gravestone", || {
            // "{1}{B}, Sacrifice ~: Mill four cards. You may put a creature card from among
            // them into your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Eerie Gravestone");
            pay(&mut t, P0, "1B");
            let top = stack(
                &mut t,
                P0,
                &["Grizzly Bears", "Glorious Anthem", "Hill Giant", "Forest"],
            );
            choose_moved(&mut t, P0, &[top[2]]);
            act(&mut t, P0, s, "mill four", &[]).expect("activating");
            t.resolve_all();
            last_offers(&t, &[top[0], top[2]], &[top[1], top[3]]);
            assert!(now_in(&t, top[2], Zone::Hand(P0)));
            all_in(&t, &[top[0], top[1], top[3]], Zone::Graveyard(P0));
            hands(&t, &[1, 0]);
            // "You may": nothing taken, all four stay in the graveyard.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Eerie Gravestone");
            pay(&mut t, P0, "1B");
            let top = stack(&mut t, P0, &["Grizzly Bears", "Hill Giant"]);
            choose(&mut t, P0, &[]);
            act(&mut t, P0, s, "mill four", &[]).expect("activating");
            t.resolve_all();
            all_in(&t, &top, Zone::Graveyard(P0));
            hands(&t, &[0, 0]);
        }),
        ("Jace, Vryn's Prodigy // Jace, Telepath Unbound", || {
            // "−9: You get an emblem with "Whenever you cast a spell, target opponent mills
            // five cards.""
            let mut t = TestGame::new(3);
            let s = back_face(&mut t, P0, "Jace, Vryn's Prodigy // Jace, Telepath Unbound");
            add_counters(&mut t, s, "loyalty", 9);
            act(&mut t, P0, s, "emblem", &[]).expect("activating");
            t.resolve_all();
            yards(&t, &[1, 0, 0]);
            let theirs = t.hand(P1, "Shock");
            t.lands(P1, "Mountain", 1);
            t.cast(P1, theirs).target(Entity::Player(P2)).go();
            t.resolve_all();
            yards(&t, &[1, 1, 0]);
            t.lands(P0, "Mountain", 1);
            let mine = t.hand(P0, "Shock");
            t.cast(P0, mine).target(Entity::Player(P2)).go();
            t.answer_targets(P0, &[pl(P1)]);
            t.resolve_all();
            offers_pl(&t, P0, &[P1, P2], &[P0]);
            yards(&t, &[2, 6, 0]);
            libs(&t, &[30, 25, 30]);
            lives(&t, &[20, 20, 16]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2b_scry_surveil() {
    cr!("602.2", "701.22a", "701.25a", "701.68a");
    let rows: &[Row] = &[
        ("Oggyar Battle-Seer", || {
            // "{T}: Scry 1."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Oggyar Battle-Seer");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            t.answer(P0, DecisionKind::Scry, Answer::Split(vec![], vec![top[0]]));
            act(&mut t, P0, s, "scry", &[]).expect("activating");
            assert!(t.obj_now(s).tapped);
            t.resolve_all();
            assert_eq!(top_n(&t, P0, 1), vec![top[1]]);
            assert_eq!(bottom_n(&t, P0, 1), vec![top[0]]);
            libs(&t, &[32, 30]);
        }),
        ("Aether Theorist", || {
            // "{T}, Pay {E}: Scry 1."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aether Theorist");
            set_energy(&mut t, P1, 2);
            assert!(refused(&mut t, P0, s, "scry", &[]), "no energy");
            set_energy(&mut t, P0, 2);
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            t.answer(P0, DecisionKind::Scry, Answer::Split(vec![], vec![top[0]]));
            act(&mut t, P0, s, "scry", &[]).expect("activating");
            assert_eq!(energy(&t, P0), 1);
            t.resolve_all();
            assert_eq!(top_n(&t, P0, 1), vec![top[1]]);
            assert_eq!(bottom_n(&t, P0, 1), vec![top[0]]);
        }),
        ("Rivendell", || {
            // "{1}{U}, {T}: Scry 2. Activate only if you control a legendary creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rivendell");
            pay(&mut t, P0, "1U");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Mirror of Galadriel");
            t.battlefield(P1, "Isamaru, Hound of Konda");
            assert!(
                refused(&mut t, P0, s, "scry 2", &[]),
                "a legendary land and artifact, an opponent's legendary creature"
            );
            t.battlefield(P0, "Isamaru, Hound of Konda");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            t.answer(
                P0,
                DecisionKind::Scry,
                Answer::Split(vec![top[1]], vec![top[0]]),
            );
            act(&mut t, P0, s, "scry 2", &[]).expect("activating");
            t.resolve_all();
            last_scry(&t, &top[..2]);
            assert_eq!(top_n(&t, P0, 2), vec![top[1], top[2]]);
            assert_eq!(bottom_n(&t, P0, 1), vec![top[0]]);
        }),
        ("Stormchaser Chimera", || {
            // "{2}{U}{R}: Scry 1, then reveal the top card of your library. ~ gets +X/+0
            // until end of turn, where X is that card's mana value."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stormchaser Chimera");
            pay(&mut t, P0, "2UR");
            let top = stack(&mut t, P0, &["Grizzly Bears", "Hill Giant"]);
            t.answer(P0, DecisionKind::Scry, Answer::Split(vec![], vec![top[0]]));
            act(&mut t, P0, s, "scry 1", &[]).expect("activating");
            t.resolve_all();
            assert_eq!(top_n(&t, P0, 1), vec![top[1]], "stays on top");
            assert!(revealed(&t, "Hill Giant"), "revealed");
            assert!(
                !revealed(&t, "Grizzly Bears"),
                "the scried card only looked at"
            );
            assert_eq!(t.pt(s), (2 + 4, 3), "Hill Giant's mana value 4");
            next_turn(&mut t);
            assert_eq!(t.pt(s), (2, 3));
        }),
        ("Rummaging Wizard", || {
            // "{2}{U}: Surveil 1."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rummaging Wizard");
            let l = pay(&mut t, P0, "2U");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![], vec![top[0]]),
            );
            act(&mut t, P0, s, "surveil", &[]).expect("activating");
            assert!(all_tapped(&t, &l) && !t.obj_now(s).tapped);
            t.resolve_all();
            last_surveil(&t, &top[..1]);
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)));
            assert_eq!(top_n(&t, P0, 1), vec![top[1]]);
        }),
        ("Mind Drill Assailant", || {
            // "{2}{U/B}: Surveil 1."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mind Drill Assailant");
            let l = pay(&mut t, P0, "2B");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![top[0]], vec![]),
            );
            act(&mut t, P0, s, "surveil", &[]).expect("activating");
            assert!(all_tapped(&t, &l));
            t.resolve_all();
            last_surveil(&t, &top[..1]);
            assert_eq!(top_n(&t, P0, 2), top, "kept on top");
            yards(&t, &[0, 0]);
        }),
        ("Grim Bauble", || {
            // "{2}{B}, {T}, Sacrifice ~: Surveil 2."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grim Bauble");
            pay(&mut t, P0, "2B");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock", "Opt"]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![top[1]], vec![top[0]]),
            );
            act(&mut t, P0, s, "surveil", &[]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)));
            t.resolve_all();
            last_surveil(&t, &top[..2]);
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)));
            assert_eq!(top_n(&t, P0, 2), vec![top[1], top[2]]);
        }),
        ("Umbral Collar Zealot", || {
            // "Sacrifice another creature or artifact: Surveil 1."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Umbral Collar Zealot");
            let land = t.battlefield(P0, "Forest");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Mind Stone");
            let stone = t.battlefield(P0, "Mind Stone");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            choose(&mut t, P0, &[stone]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![], vec![top[0]]),
            );
            act(&mut t, P0, s, "surveil", &[]).expect("activating");
            chose_among(&t, stone, &[stone, bears], &[s, land, anthem, theirs]);
            t.resolve_all();
            assert!(now_in(&t, stone, Zone::Graveyard(P0)));
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)));
            assert_eq!(top_n(&t, P0, 1), vec![top[1]]);
        }),
        ("Sanguine Spy", || {
            // "{1}, Sacrifice another creature: Surveil 1."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sanguine Spy");
            pay(&mut t, P0, "1");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            choose(&mut t, P0, &[bears]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![], vec![top[0]]),
            );
            act(&mut t, P0, s, "surveil", &[]).expect("activating");
            chose_among(&t, bears, &[bears], &[s, stone, theirs]);
            t.resolve_all();
            assert!(now_in(&t, bears, Zone::Graveyard(P0)));
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)));
        }),
        ("Larder Zombie", || {
            // "Tap three untapped creatures you control: Surveil 1."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Larder Zombie");
            let a = t.battlefield(P0, "Grizzly Bears");
            let tapped = t.battlefield(P0, "Hill Giant");
            t.g.tap(tapped);
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "surveil", &[]),
                "two untapped creatures"
            );
            let b = t.battlefield(P0, "Savannah Lions");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            choose(&mut t, P0, &[s, a, b]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![], vec![top[0]]),
            );
            act(&mut t, P0, s, "surveil", &[]).expect("activating");
            chose_among(&t, a, &[s, a, b], &[tapped, stone, theirs]);
            assert!(t.obj_now(s).tapped && t.obj_now(a).tapped && t.obj_now(b).tapped);
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)));
        }),
        ("Dawnhand Dissident", || {
            // "{T}, Blight 1: Surveil 1." (Blight 1: put a -1/-1 counter on a creature you
            // control.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dawnhand Dissident");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let giant = t.battlefield(P0, "Hill Giant");
            let top = stack(&mut t, P0, &["Lightning Bolt", "Shock"]);
            choose(&mut t, P0, &[giant]);
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![], vec![top[0]]),
            );
            act(&mut t, P0, s, "surveil", &[]).expect("activating");
            chose_among(&t, giant, &[giant], &[theirs, stone]);
            assert_eq!(t.counters(giant, "-1/-1"), 1);
            assert_eq!(t.counters(theirs, "-1/-1"), 0);
            t.resolve_all();
            assert!(now_in(&t, top[0], Zone::Graveyard(P0)));
            assert_eq!(t.pt(giant), (2, 2));
        }),
    ];
    run_rows(rows);
}

/// The last scry decision showed exactly `cards`.
fn last_scry(t: &TestGame, cards: &[ObjectId]) {
    let d = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            mtg_engine::decision::Decision::Scry { cards } => Some(cards),
            _ => None,
        })
        .expect("a scry");
    assert_eq!(d, cards, "scried cards");
}

/// The last surveil decision showed exactly `cards`.
fn last_surveil(t: &TestGame, cards: &[ObjectId]) {
    let d = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            mtg_engine::decision::Decision::Surveil { cards } => Some(cards),
            _ => None,
        })
        .expect("a surveil");
    assert_eq!(d, cards, "surveilled cards");
}
