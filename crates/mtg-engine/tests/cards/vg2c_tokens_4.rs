//! verified-gap-2 (chunk C): activated abilities that create tokens, continued:
//! sacrifice-cost tokens, tokens with abilities, X tokens, emblems that create tokens, and
//! tokens that come with other effects. Each row checks every token's full
//! characteristics the text gives, that its abilities work, and a decoy for each target
//! restriction, cost filter and activation restriction.

use super::structure_seed_common::go_to;
use super::vg2c_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use Color::{Black, Blue, Green, Red, White};

#[test]
fn vg2c_tokens_5() {
    cr!("602.2", "111.1", "111.4", "111.10a", "115.6", "726.2");
    let rows: &[Row] = &[
        ("Homarid Spawning Bed", || {
            // "{1}{U}{U}, Sacrifice a blue creature: Create X 1/1 blue Camarid creature
            // tokens, where X is the sacrificed creature's mana value."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Homarid Spawning Bed");
            pay(&mut t, P0, "1UU");
            let green = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Coral Commando");
            assert!(refused(&mut t, P0, s, "camarid", &[]), "no blue creature");
            // Horned Turtle: mana value 3, power 1, toughness 4.
            let blue = t.battlefield(P0, "Horned Turtle");
            choose(&mut t, P0, &[blue]);
            run(&mut t, P0, s, "camarid", &[]);
            chose_among(&t, blue, &[blue], &[green, theirs]);
            made(
                &t,
                P0,
                3,
                &creature("Camarid Token", (1, 1), &[Blue], &["Camarid"], &[]),
            );
        }),
        ("Warren Soultrader", || {
            // "Pay 1 life, Sacrifice another creature: Create a Treasure token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Warren Soultrader");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "treasure", &[]), "no other creature");
            let c = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "treasure", &[]);
            chose_among(&t, c, &[c], &[s, art, theirs]);
            lives(&t, &[19, 20]);
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
        ("Stark Industries Executive", || {
            // "{2}, {T}: Create a Treasure token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stark Industries Executive");
            pay(&mut t, P0, "2");
            run(&mut t, P0, s, "treasure", &[]);
            assert!(is_tapped(&t, s));
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
        ("Tooth and Claw", || {
            // "Sacrifice two creatures: Create a 3/1 red Beast creature token named
            // Carnivore."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tooth and Claw");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let a = t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "carnivore", &[]), "one creature");
            let b = t.battlefield(P0, "Hill Giant");
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "carnivore", &[]);
            chose_among(&t, a, &[a, b], &[art, theirs]);
            made1(
                &t,
                P0,
                &creature("Carnivore", (3, 1), &[Red], &["Beast"], &[]),
            );
        }),
        ("Dragon-Cursed Halls", || {
            // "{1}, {T}: Until end of turn, target creature gains "Whenever this creature
            // deals combat damage to a player, create a Treasure token.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dragon-Cursed Halls");
            pay(&mut t, P0, "1");
            let c = t.battlefield(P0, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            run(&mut t, P0, s, "until end of turn", &[ob(c)]);
            offers(&t, P0, &[c], &[art]);
            attacking(&mut t, &[c]);
            go_to(&mut t, Step::EndOfCombat);
            t.resolve_all();
            lives(&t, &[20, 18]);
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
            p0_next_main(&mut t);
            attacking(&mut t, &[c]);
            go_to(&mut t, Step::EndOfCombat);
            t.resolve_all();
            assert!(toks(&t, P0).is_empty(), "until end of turn");
        }),
        ("Speaker of the Heavens", || {
            // "{T}: Create a 4/4 white Angel creature token with flying. Activate only if
            // you have at least 7 life more than your starting life total and only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Speaker of the Heavens");
            t.g.players[0].life = 26;
            t.g.players[1].life = 40;
            assert!(refused(&mut t, P0, s, "angel", &[]), "26 life");
            t.g.players[0].life = 27;
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "angel", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "angel", &[]);
            made1(
                &t,
                P0,
                &creature("Angel Token", (4, 4), &[White], &["Angel"], &[K::Flying]),
            );
        }),
        ("Dovin, Grand Arbiter", || {
            // "−1: Create a 1/1 colorless Thopter artifact creature token with flying. You
            // gain 1 life."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dovin, Grand Arbiter");
            run(&mut t, P0, s, "thopter", &[]);
            made1(
                &t,
                P0,
                &art_creature("Thopter Token", (1, 1), &["Thopter"], &[K::Flying]),
            );
            lives(&t, &[21, 20]);
            assert_eq!(t.counters(s, "loyalty"), 2);
        }),
        ("Meloku the Clouded Mirror", || {
            // "{1}, Return a land you control to its owner's hand: Create a 1/1 blue
            // Illusion creature token with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Meloku the Clouded Mirror");
            t.g.player_mut(P0)
                .mana_pool
                .add(mtg_engine::mana::Mana::new(mtg_engine::mana::ManaType::C));
            let theirs = t.battlefield(P1, "Island");
            let c = t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "illusion", &[]), "no land of yours");
            let land = t.battlefield(P0, "Island");
            choose(&mut t, P0, &[land]);
            run(&mut t, P0, s, "illusion", &[]);
            chose_among(&t, land, &[land], &[theirs, c]);
            assert!(now_in(&t, land, Zone::Hand(P0)));
            made1(
                &t,
                P0,
                &creature(
                    "Illusion Token",
                    (1, 1),
                    &[Blue],
                    &["Illusion"],
                    &[K::Flying],
                ),
            );
        }),
        ("Ib Halfheart, Goblin Tactician", || {
            // "Sacrifice two Mountains: Create two 1/1 red Goblin creature tokens."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ib Halfheart, Goblin Tactician");
            let f = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Mountain");
            let m1 = t.battlefield(P0, "Mountain");
            assert!(refused(&mut t, P0, s, "two 1/1", &[]), "one Mountain");
            let m2 = t.battlefield(P0, "Mountain");
            choose(&mut t, P0, &[m1, m2]);
            run(&mut t, P0, s, "two 1/1", &[]);
            chose_among(&t, m1, &[m1, m2], &[f, theirs]);
            assert!(!t.on_battlefield(m1) && !t.on_battlefield(m2));
            made(
                &t,
                P0,
                2,
                &creature("Goblin Token", (1, 1), &[Red], &["Goblin"], &[]),
            );
        }),
        ("Dungeoneer's Pack", || {
            // "{2}, {T}, Sacrifice this artifact: You take the initiative, gain 3 life, draw
            // a card, and create a Treasure token. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dungeoneer's Pack");
            pay(&mut t, P0, "2");
            let top = stack(&mut t, P0, &["Shock", "Plains"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "initiative", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[top[1]]);
            run(&mut t, P0, s, "initiative", &[]);
            assert_eq!(t.g.initiative, Some(P0));
            // Taking the initiative ventures into Undercity (CR 726.2): its first room,
            // Secret Entrance, puts a basic land card from the library into the hand.
            let at = mtg_engine::dungeons::marker(&t.g, P0)
                .map(|(d, r)| (t.obj_now(d).chars.name.to_string(), r));
            assert_eq!(at, Some(("Undercity".to_string(), 0)));
            assert!(now_in(&t, top[0], Zone::Hand(P0)), "the card drawn");
            assert!(now_in(&t, top[1], Zone::Hand(P0)), "Secret Entrance's land");
            lives(&t, &[23, 20]);
            hands(&t, &[2, 0]);
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
        ("Path to the World Tree", || {
            // "{2}{W}{U}{B}{R}{G}, Sacrifice this enchantment: You gain 2 life and draw two
            // cards. Target opponent loses 2 life. This enchantment deals 2 damage to up to
            // one target creature. You create a 2/2 green Bear creature token."
            ruling!(
                "Path to the World Tree",
                "always targets an opponent and may target a creature"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Path to the World Tree");
            pay(&mut t, P0, "2WUBRG");
            let g = t.battlefield(P1, "Hill Giant");
            let art = t.battlefield(P1, "Bonesplitter");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[ob(g)]);
            run(&mut t, P0, s, "bear", &[]);
            let first = target_choices(&t, P0)[0].clone();
            assert!(
                first.contains(&pl(P1)) && !first.contains(&pl(P0)),
                "target opponent"
            );
            let asks = target_asks(&t, P0);
            assert!(
                asks[1].0.contains(&ob(g)) && !asks[1].0.contains(&ob(art)),
                "up to one target creature"
            );
            assert_eq!((asks[1].1, asks[1].2), (0, 1), "up to one");
            lives(&t, &[22, 18]);
            hands(&t, &[2, 0]);
            assert_eq!(marked(&t, g), 2);
            made1(
                &t,
                P0,
                &creature("Bear Token", (2, 2), &[Green], &["Bear"], &[]),
            );
            // No creature target.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Path to the World Tree");
            pay(&mut t, P0, "2WUBRG");
            let g = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[]);
            run(&mut t, P0, s, "bear", &[]);
            assert_eq!(marked(&t, g), 0);
            lives(&t, &[22, 18]);
            assert_eq!(toks(&t, P0).len(), 1);
        }),
        ("Domri, Chaos Bringer", || {
            // "−8: You get an emblem with "At the beginning of each end step, create a 4/4
            // red and green Beast creature token with trample.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Domri, Chaos Bringer");
            assert!(refused(&mut t, P0, s, "emblem", &[]), "five loyalty");
            add_counters(&mut t, s, "loyalty", 3);
            run(&mut t, P0, s, "emblem", &[]);
            assert!(!t.on_battlefield(s), "no loyalty left");
            assert!(toks(&t, P0).is_empty());
            let beast = creature(
                "Beast Token",
                (4, 4),
                &[Red, Green],
                &["Beast"],
                &[K::Trample],
            );
            go_to(&mut t, Step::End);
            t.resolve_all();
            made(&t, P0, 1, &beast);
            t.advance_to(P1, Step::End);
            t.resolve_all();
            made(&t, P0, 2, &beast);
        }),
        ("Draconic Disciple", || {
            // "{7}, {T}, Sacrifice this creature: Create a 5/5 red Dragon creature token
            // with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Draconic Disciple");
            pay(&mut t, P0, "7");
            run(&mut t, P0, s, "dragon", &[]);
            assert!(!t.on_battlefield(s));
            made1(
                &t,
                P0,
                &creature("Dragon Token", (5, 5), &[Red], &["Dragon"], &[K::Flying]),
            );
        }),
        ("Sequence Engine", || {
            // "{X}, {T}: Exile target creature card with mana value X from a graveyard.
            // Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on
            // it. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sequence Engine");
            pay(&mut t, P0, "2");
            let c = t.graveyard(P1, "Grizzly Bears");
            let big = t.graveyard(P0, "Hill Giant");
            let shock = t.graveyard(P0, "Mind Rot");
            let cs = t.graveyard(P1, "Counterspell");
            p1_turn(&mut t);
            x_is(&mut t, P0, 2);
            assert!(
                refused(&mut t, P0, s, "fractal", &[ob(c)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            x_is(&mut t, P0, 2);
            run(&mut t, P0, s, "fractal", &[ob(c)]);
            offers(&t, P0, &[c], &[big, shock, cs]);
            assert!(now_in(&t, c, Zone::Exile));
            let tok = made1(
                &t,
                P0,
                &creature("Fractal Token", (2, 2), &[Green, Blue], &["Fractal"], &[]),
            );
            has_counters(&t, tok, &[("+1/+1", 2)]);
        }),
        ("Myr Turbine", || {
            // "{T}: Create a 1/1 colorless Myr artifact creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myr Turbine");
            run(&mut t, P0, s, "create a 1/1", &[]);
            made1(&t, P0, &art_creature("Myr Token", (1, 1), &["Myr"], &[]));
            assert!(is_tapped(&t, s));
        }),
        ("Reckless Lackey", || {
            // "{2}{R}, Sacrifice this creature: Draw a card and create a Treasure token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Reckless Lackey");
            pay(&mut t, P0, "2R");
            run(&mut t, P0, s, "treasure", &[]);
            assert!(!t.on_battlefield(s));
            hands(&t, &[1, 0]);
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
        ("Berta, Wise Extrapolator", || {
            // "{X}, {T}: Create a 0/0 green and blue Fractal creature token and put X +1/+1
            // counters on it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Berta, Wise Extrapolator");
            pay(&mut t, P0, "3");
            x_is(&mut t, P0, 3);
            run(&mut t, P0, s, "fractal", &[]);
            let tok = made1(
                &t,
                P0,
                &creature("Fractal Token", (3, 3), &[Green, Blue], &["Fractal"], &[]),
            );
            has_counters(&t, tok, &[("+1/+1", 3)]);
        }),
        ("Kiora, the Crashing Wave", || {
            // "−5: You get an emblem with "At the beginning of your end step, create a 9/9
            // blue Kraken creature token.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kiora, the Crashing Wave");
            assert!(refused(&mut t, P0, s, "emblem", &[]), "two loyalty");
            add_counters(&mut t, s, "loyalty", 3);
            run(&mut t, P0, s, "emblem", &[]);
            let kraken = creature("Kraken Token", (9, 9), &[Blue], &["Kraken"], &[]);
            go_to(&mut t, Step::End);
            t.resolve_all();
            made(&t, P0, 1, &kraken);
            t.advance_to(P1, Step::End);
            t.resolve_all();
            made(&t, P0, 1, &kraken);
        }),
        ("Faerie Formation", || {
            // "{3}{U}: Create a 1/1 blue Faerie creature token with flying. Draw a card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Faerie Formation");
            pay(&mut t, P0, "3U");
            run(&mut t, P0, s, "faerie", &[]);
            made1(
                &t,
                P0,
                &creature("Faerie Token", (1, 1), &[Blue], &["Faerie"], &[K::Flying]),
            );
            hands(&t, &[1, 0]);
        }),
        ("The Eternal Wanderer", || {
            // "0: Create a 2/2 white Samurai creature token with double strike."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Eternal Wanderer");
            run(&mut t, P0, s, "samurai", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Samurai Token",
                    (2, 2),
                    &[White],
                    &["Samurai"],
                    &[K::DoubleStrike],
                ),
            );
            assert_eq!(t.counters(s, "loyalty"), 5);
        }),
        ("Trigon of Infestation", || {
            // "{2}, {T}, Remove a charge counter from this artifact: Create a 1/1 green
            // Phyrexian Insect creature token with infect."
            ruling!(
                "Trigon of Infestation",
                "Infect’s effect applies to any damage, not just combat damage."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Trigon of Infestation");
            pay(&mut t, P0, "2");
            assert!(refused(&mut t, P0, s, "insect", &[]), "no charge counter");
            add_counters(&mut t, s, "charge", 3);
            run(&mut t, P0, s, "insect", &[]);
            has_counters(&t, s, &[("charge", 2)]);
            let tok = made1(
                &t,
                P0,
                &creature(
                    "Phyrexian Insect Token",
                    (1, 1),
                    &[Green],
                    &["Phyrexian", "Insect"],
                    &[K::Infect],
                ),
            );
            let g = t.battlefield(P1, "Hill Giant");
            t.g.deal_damage(tok, ob(g), 1, false);
            t.resolve_all();
            has_counters(&t, g, &[("-1/-1", 1)]);
            t.g.deal_damage(tok, pl(P1), 1, false);
            t.resolve_all();
            assert_eq!(t.g.player(P1).counters.get("poison").copied(), Some(1));
            lives(&t, &[20, 20]);
        }),
        ("Daretti, Ingenious Iconoclast", || {
            // "+1: Create a 1/1 colorless Construct artifact creature token with defender."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Daretti, Ingenious Iconoclast");
            run(&mut t, P0, s, "construct", &[]);
            made1(
                &t,
                P0,
                &art_creature("Construct Token", (1, 1), &["Construct"], &[K::Defender]),
            );
            assert_eq!(t.counters(s, "loyalty"), 4);
        }),
        ("Sorin the Mirthless", || {
            // "−2: Create a 2/3 black Vampire creature token with flying and lifelink."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sorin the Mirthless");
            run(&mut t, P0, s, "vampire", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Vampire Token",
                    (2, 3),
                    &[Black],
                    &["Vampire"],
                    &[K::Flying, K::Lifelink],
                ),
            );
            assert_eq!(t.counters(s, "loyalty"), 2);
        }),
        ("Cirith Ungol Patrol", || {
            // "{1}, {T}, Sacrifice another creature: Draw a card, then create a Food token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cirith Ungol Patrol");
            pay(&mut t, P0, "1");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "food", &[]);
            chose_among(&t, c, &[c], &[s, art, theirs]);
            hands(&t, &[1, 0]);
            let tok = made1(&t, P0, &FOOD);
            pay(&mut t, P0, "2");
            run(&mut t, P0, tok, "gain 3 life", &[]);
            lives(&t, &[23, 20]);
        }),
        ("Origin Spellbomb", || {
            // "{1}, {T}, Sacrifice this artifact: Create a 1/1 colorless Myr artifact
            // creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Origin Spellbomb");
            pay(&mut t, P0, "1");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "myr", &[]);
            assert!(!t.on_battlefield(s));
            made1(&t, P0, &art_creature("Myr Token", (1, 1), &["Myr"], &[]));
        }),
        ("Biomechan Engineer", || {
            // "{8}: Draw two cards and create a 2/2 colorless Robot artifact creature
            // token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Biomechan Engineer");
            pay(&mut t, P0, "7");
            assert!(refused(&mut t, P0, s, "robot", &[]), "{{8}}");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "robot", &[]);
            hands(&t, &[2, 0]);
            made1(
                &t,
                P0,
                &art_creature("Robot Token", (2, 2), &["Robot"], &[]),
            );
        }),
        ("Knight of the Last Breath", || {
            // "{3}, Sacrifice another nontoken creature: Create a 1/1 white and black Spirit
            // creature token with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Knight of the Last Breath");
            pay(&mut t, P0, "3");
            let tok = super::vg2a_common::token(&mut t, P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            assert!(
                refused(&mut t, P0, s, "spirit", &[]),
                "only a token creature"
            );
            let c = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "spirit", &[]);
            chose_among(&t, c, &[c], &[s, tok, theirs, art]);
            let spirits: Vec<ObjectId> = toks(&t, P0).into_iter().filter(|x| *x != tok).collect();
            assert_eq!(spirits.len(), 1);
            is_tok(
                &t,
                P0,
                spirits[0],
                &creature(
                    "Spirit Token",
                    (1, 1),
                    &[White, Black],
                    &["Spirit"],
                    &[K::Flying],
                ),
            );
        }),
        ("Stimulus Package", || {
            // "Sacrifice a Treasure: Create a 1/1 green and white Citizen creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stimulus Package");
            let food = predef(&mut t, P0, "Food");
            let theirs = predef(&mut t, P1, "Treasure");
            assert!(refused(&mut t, P0, s, "citizen", &[]), "no Treasure");
            let tr = predef(&mut t, P0, "Treasure");
            choose(&mut t, P0, &[tr]);
            run(&mut t, P0, s, "citizen", &[]);
            chose_among(&t, tr, &[tr], &[food, theirs]);
            assert!(!t.on_battlefield(tr) && t.on_battlefield(food));
            let cit: Vec<ObjectId> = toks(&t, P0).into_iter().filter(|x| *x != food).collect();
            assert_eq!(cit.len(), 1);
            is_tok(
                &t,
                P0,
                cit[0],
                &creature("Citizen Token", (1, 1), &[White, Green], &["Citizen"], &[]),
            );
        }),
        ("Oketra the True", || {
            // "{3}{W}: Create a 1/1 white Warrior creature token with vigilance."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Oketra the True");
            pay(&mut t, P0, "3W");
            run(&mut t, P0, s, "warrior", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Warrior Token",
                    (1, 1),
                    &[White],
                    &["Warrior"],
                    &[K::Vigilance],
                ),
            );
        }),
    ];
    run_rows(rows);
}
