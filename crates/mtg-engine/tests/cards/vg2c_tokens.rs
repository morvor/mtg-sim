//! verified-gap-2 (chunk C): activated abilities that create tokens. Each row checks every
//! token's full characteristics the text gives (name, power and toughness, colors, card
//! types and subtypes, keywords and abilities, tapped status, controller and number), that
//! it is a token, for predefined tokens that their ability works, and a decoy for each
//! target restriction, cost filter and activation restriction.

use super::structure_seed_common::go_to;
use super::vg2c_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use Color::{Black, Blue, Green, Red, White};

#[test]
fn vg2c_tokens_creatures() {
    cr!("602.2", "111.1", "111.4", "111.2");
    let rows: &[Row] = &[
        ("Usher of the Fallen", || {
            // "Boast — {1}{W}: Create a 1/1 white Human Warrior creature token. (Activate
            // only if this creature attacked this turn and only once each turn.)"
            ruling!("Usher of the Fallen", "A boast ability can be activated at any point after the creature with that ability has been declared as an attacker.");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Usher of the Fallen");
            pay(&mut t, P0, "1W1W");
            assert!(refused(&mut t, P0, s, "boast", &[]), "it hasn't attacked");
            attacking(&mut t, &[s]);
            run(&mut t, P0, s, "boast", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Human Warrior Token",
                    (1, 1),
                    &[White],
                    &["Human", "Warrior"],
                    &[],
                ),
            );
            assert!(refused(&mut t, P0, s, "boast", &[]), "once each turn");
            // Any time after it attacked: here in the postcombat main phase.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Usher of the Fallen");
            pay(&mut t, P0, "1W");
            attacking(&mut t, &[s]);
            go_to(&mut t, Step::PostcombatMain);
            run(&mut t, P0, s, "boast", &[]);
            assert_eq!(toks(&t, P0).len(), 1);
        }),
        ("Ledev Champion", || {
            // "{3}{G}{W}: Create a 1/1 white Soldier creature token with lifelink."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ledev Champion");
            pay(&mut t, P0, "3GW");
            run(&mut t, P0, s, "create", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Soldier Token",
                    (1, 1),
                    &[White],
                    &["Soldier"],
                    &[K::Lifelink],
                ),
            );
        }),
        ("Foundry of the Consuls", || {
            // "{5}, {T}, Sacrifice this land: Create two 1/1 colorless Thopter artifact
            // creature tokens with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Foundry of the Consuls");
            pay(&mut t, P0, "5");
            run(&mut t, P0, s, "create", &[]);
            made(
                &t,
                P0,
                2,
                &art_creature("Thopter Token", (1, 1), &["Thopter"], &[K::Flying]),
            );
            assert!(!t.on_battlefield(s));
        }),
        ("Nearheath Chaplain", || {
            // "{2}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit
            // creature tokens with flying. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Nearheath Chaplain");
            pay(&mut t, P0, "2W");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "create two", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "create two", &[]);
            assert!(now_in(&t, s, Zone::Exile), "exiled as a cost");
            made(
                &t,
                P0,
                2,
                &creature("Spirit Token", (1, 1), &[White], &["Spirit"], &[K::Flying]),
            );
        }),
        ("Cryptbreaker", || {
            // "{1}{B}, {T}, Discard a card: Create a 2/2 black Zombie creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cryptbreaker");
            pay(&mut t, P0, "1B");
            assert!(
                refused(&mut t, P0, s, "2/2 black zombie", &[]),
                "no card to discard"
            );
            let c = t.hand(P0, "Shock");
            run(&mut t, P0, s, "2/2 black zombie", &[]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)));
            made1(
                &t,
                P0,
                &creature("Zombie Token", (2, 2), &[Black], &["Zombie"], &[]),
            );
            assert!(is_tapped(&t, s));
        }),
        ("Imperious Perfect", || {
            // "{G}, {T}: Create a 1/1 green Elf Warrior creature token." (Its first ability
            // gives other Elves you control +1/+1: the token is 2/2 while it's there.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Imperious Perfect");
            pay(&mut t, P0, "G");
            run(&mut t, P0, s, "create", &[]);
            let tok = made1(
                &t,
                P0,
                &creature(
                    "Elf Warrior Token",
                    (2, 2),
                    &[Green],
                    &["Elf", "Warrior"],
                    &[],
                ),
            );
            let base = &t.obj_now(tok).base;
            assert_eq!(
                (base.power, base.toughness),
                (Some(1), Some(1)),
                "a 1/1 token"
            );
        }),
        ("Camera Launcher", || {
            // "Exhaust — {3}: Put a +1/+1 counter on this creature. Create a 1/1 colorless
            // Thopter artifact creature token with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Camera Launcher");
            pay(&mut t, P0, "33");
            run(&mut t, P0, s, "exhaust", &[]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            made1(
                &t,
                P0,
                &art_creature("Thopter Token", (1, 1), &["Thopter"], &[K::Flying]),
            );
            assert!(refused(&mut t, P0, s, "exhaust", &[]), "only once");
        }),
        ("Path to Redemption", || {
            // "{5}, Sacrifice this Aura: Exile enchanted creature. Create a 1/1 white Ally
            // creature token. Activate only during your turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Path to Redemption");
            pay(&mut t, P0, "5");
            let c = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P1, "Grizzly Bears");
            attach(&mut t, s, c);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "exile enchanted", &[]),
                "only during your turn"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "exile enchanted", &[]);
            assert!(now_in(&t, c, Zone::Exile) && t.on_battlefield(other));
            assert!(!t.on_battlefield(s));
            made1(
                &t,
                P0,
                &creature("Ally Token", (1, 1), &[White], &["Ally"], &[]),
            );
        }),
        ("Atla Palani, Nest Tender", || {
            // "{2}, {T}: Create a 0/1 green Egg creature token with defender."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Atla Palani, Nest Tender");
            pay(&mut t, P0, "2");
            run(&mut t, P0, s, "egg", &[]);
            made1(
                &t,
                P0,
                &creature("Egg Token", (0, 1), &[Green], &["Egg"], &[K::Defender]),
            );
        }),
        ("Skirk Ridge Exhumer", || {
            // "{B}, {T}, Discard a card: Create a 1/1 black Zombie Goblin creature token
            // named Festering Goblin. It has "When this token dies, target creature gets
            // -1/-1 until end of turn.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skirk Ridge Exhumer");
            pay(&mut t, P0, "B");
            let card = t.hand(P0, "Shock");
            run(&mut t, P0, s, "festering goblin", &[]);
            assert!(now_in(&t, card, Zone::Graveyard(P0)), "discarded");
            let tok = made1(
                &t,
                P0,
                &creature(
                    "Festering Goblin",
                    (1, 1),
                    &[Black],
                    &["Zombie", "Goblin"],
                    &[],
                ),
            );
            let g = t.battlefield(P1, "Hill Giant");
            let art = t.battlefield(P1, "Bonesplitter");
            t.answer_targets(P0, &[ob(g)]);
            t.g.destroy(tok, None);
            t.resolve_all();
            offers(&t, P0, &[g], &[art]);
            assert_eq!(t.pt(g), (2, 2), "its dies trigger");
            next_turn(&mut t);
            assert_eq!(t.pt(g), (3, 3), "until end of turn");
        }),
        ("Twitching Doll", || {
            // "{T}, Sacrifice this creature: Create a 2/2 green Spider creature token with
            // reach for each counter on this creature. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Twitching Doll", "nest", 2);
            add_counters(&mut t, s, "charge", 1);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "for each counter", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "for each counter", &[]);
            assert!(!t.on_battlefield(s));
            made(
                &t,
                P0,
                3,
                &creature("Spider Token", (2, 2), &[Green], &["Spider"], &[K::Reach]),
            );
        }),
        ("Vivien, Monsters' Advocate", || {
            // "+1: Create a 3/3 green Beast creature token. Put your choice of a reach
            // counter, a vigilance counter, or a trample counter on it."
            for (i, kind) in ["reach", "vigilance", "trample"].into_iter().enumerate() {
                let kws: &'static [K] = match i {
                    0 => &[K::Reach],
                    1 => &[K::Vigilance],
                    _ => &[K::Trample],
                };
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Vivien, Monsters' Advocate");
                option(&mut t, P0, i);
                run(&mut t, P0, s, "+1:", &[]);
                let opts = last_options(&t);
                assert!(opts[i].to_lowercase().contains(kind), "{opts:?}");
                let tok = made1(
                    &t,
                    P0,
                    &creature("Beast Token", (3, 3), &[Green], &["Beast"], kws),
                );
                has_counters(&t, tok, &[(kind, 1)]);
                assert_eq!(t.counters(s, "loyalty"), 4);
            }
        }),
        ("Steward of Solidarity", || {
            // "{T}, Exert this creature: Create a 1/1 white Warrior creature token with
            // vigilance. (An exerted creature won't untap during your next untap step.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Steward of Solidarity");
            run(&mut t, P0, s, "exert", &[]);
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
            assert!(is_tapped(&t, s));
            p0_next_main(&mut t);
            assert!(is_tapped(&t, s), "exerted: it doesn't untap");
        }),
        ("Tezzeret the Schemer", || {
            // "+1: Create a colorless artifact token named Etherium Cell with "{T},
            // Sacrifice this token: Add one mana of any color.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tezzeret the Schemer");
            run(&mut t, P0, s, "etherium cell", &[]);
            let cell = Tok {
                name: "Etherium Cell",
                pt: None,
                colors: &[],
                types: &[CardType::Artifact],
                subs: &[],
                kws: &[],
                tapped: false,
            };
            let tok = made1(&t, P0, &cell);
            assert_eq!(t.counters(s, "loyalty"), 6);
            treasure_works(&mut t, P0, tok);
        }),
        ("Thraben Standard Bearer", || {
            // "{1}{W}, {T}, Discard a card: Create a 1/1 white Human Soldier creature
            // token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thraben Standard Bearer");
            pay(&mut t, P0, "1W");
            assert!(
                refused(&mut t, P0, s, "human soldier", &[]),
                "no card to discard"
            );
            t.hand(P0, "Shock");
            run(&mut t, P0, s, "human soldier", &[]);
            hands(&t, &[0, 0]);
            made1(
                &t,
                P0,
                &creature(
                    "Human Soldier Token",
                    (1, 1),
                    &[White],
                    &["Human", "Soldier"],
                    &[],
                ),
            );
        }),
        ("Moorland Haunt", || {
            // "{W}{U}, {T}, Exile a creature card from your graveyard: Create a 1/1 white
            // Spirit creature token with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Moorland Haunt");
            pay(&mut t, P0, "WU");
            let shock = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "spirit", &[]),
                "no creature card in your graveyard"
            );
            let c = t.graveyard(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "spirit", &[]);
            chose_among(&t, c, &[c], &[shock, theirs]);
            assert!(now_in(&t, c, Zone::Exile));
            made1(
                &t,
                P0,
                &creature("Spirit Token", (1, 1), &[White], &["Spirit"], &[K::Flying]),
            );
        }),
        ("Zektar Shrine Expedition", || {
            // "Remove three quest counters from this enchantment and sacrifice it: Create a
            // 7/1 red Elemental creature token with trample and haste. Exile it at the
            // beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Zektar Shrine Expedition", "quest", 2);
            assert!(refused(&mut t, P0, s, "7/1", &[]), "two quest counters");
            add_counters(&mut t, s, "quest", 1);
            run(&mut t, P0, s, "7/1", &[]);
            assert!(!t.on_battlefield(s));
            let tok = made1(
                &t,
                P0,
                &creature(
                    "Elemental Token",
                    (7, 1),
                    &[Red],
                    &["Elemental"],
                    &[K::Trample, K::Haste],
                ),
            );
            go_to(&mut t, Step::End);
            t.resolve_all();
            assert!(!t.on_battlefield(tok), "exiled at the next end step");
        }),
        ("Propagator Drone", || {
            // "{3}{G}: Create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice
            // this token: Add {C}.""
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Propagator Drone");
            pay(&mut t, P0, "3G");
            run(&mut t, P0, s, "eldrazi spawn", &[]);
            let tok = made1(
                &t,
                P0,
                &creature(
                    "Eldrazi Spawn Token",
                    (0, 1),
                    &[],
                    &["Eldrazi", "Spawn"],
                    &[],
                ),
            );
            act(&mut t, P0, tok, "add {c}", &[]).expect("its mana ability");
            assert_eq!(pool_str(&t, P0), "C");
            assert!(!t.on_battlefield(tok));
        }),
        ("Bearscape", || {
            // "{1}{G}, Exile two cards from your graveyard: Create a 2/2 green Bear creature
            // token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bearscape");
            pay(&mut t, P0, "1G");
            let a = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Opt");
            t.graveyard(P1, "Opt");
            assert!(
                refused(&mut t, P0, s, "bear", &[]),
                "one card in your graveyard"
            );
            let b = t.graveyard(P0, "Grizzly Bears");
            choose(&mut t, P0, &[a, b]);
            run(&mut t, P0, s, "bear", &[]);
            chose_among(&t, a, &[a, b], &[theirs]);
            all_in(&t, &[a, b], Zone::Exile);
            made1(
                &t,
                P0,
                &creature("Bear Token", (2, 2), &[Green], &["Bear"], &[]),
            );
        }),
        ("Sunhome Guildmage", || {
            // "{2}{R}{W}: Create a 1/1 red and white Soldier creature token with haste."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sunhome Guildmage");
            pay(&mut t, P0, "2RW");
            run(&mut t, P0, s, "create", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Soldier Token",
                    (1, 1),
                    &[White, Red],
                    &["Soldier"],
                    &[K::Haste],
                ),
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2c_tokens_2() {
    cr!("602.2", "111.1", "111.4", "111.10a", "111.10b");
    let rows: &[Row] = &[
        ("Noble's Purse", || {
            // "{T}, Remove a coin counter from this artifact: Create a Treasure token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Noble's Purse");
            assert!(refused(&mut t, P0, s, "treasure", &[]), "no coin counter");
            add_counters(&mut t, s, "coin", 3);
            run(&mut t, P0, s, "treasure", &[]);
            has_counters(&t, s, &[("coin", 2)]);
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
        ("Mite Overseer", || {
            // "{3}{W/P}: Create a 1/1 colorless Phyrexian Mite artifact creature token with
            // toxic 1 and "This token can't block."" (Its static gives creature tokens you
            // control +1/+0 and first strike during your turn.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mite Overseer");
            pay(&mut t, P0, "3W");
            run(&mut t, P0, s, "phyrexian mite", &[]);
            let ts = toks(&t, P0);
            assert_eq!(ts.len(), 1);
            let tok = ts[0];
            p1_turn(&mut t);
            is_tok(
                &t,
                P0,
                tok,
                &art_creature(
                    "Phyrexian Mite Token",
                    (1, 1),
                    &["Phyrexian", "Mite"],
                    &[K::Toxic],
                ),
            );
            assert_eq!(
                t.obj_now(tok).chars.keyword(K::Toxic).and_then(|k| k.n),
                Some(1),
                "toxic 1"
            );
            assert!(!t.g.can_block_at_all(tok), "can't block");
            lives(&t, &[20, 20]);
            p0_main(&mut t);
            assert_eq!(t.pt(tok), (2, 1), "+1/+0 during your turn");
            assert!(t.obj_now(tok).has_keyword(K::FirstStrike));
        }),
        ("Deadeye Plunderers", || {
            // "{2}{U}{B}: Create a Treasure token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Deadeye Plunderers");
            pay(&mut t, P0, "2UB");
            run(&mut t, P0, s, "treasure", &[]);
            let tok = made1(&t, P0, &TREASURE);
            assert_eq!(t.pt(s), (4, 4), "+1/+1 for the artifact");
            treasure_works(&mut t, P0, tok);
        }),
        ("Rotwidow Pack", || {
            // "{3}{B}{G}, Exile a creature card from your graveyard: Create a 1/2 green
            // Spider creature token with reach, then each opponent loses 1 life for each
            // Spider you control."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Rotwidow Pack");
            pay(&mut t, P0, "3BG");
            let shock = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            t.battlefield(P1, "Hitchclaw Recluse");
            let c = t.graveyard(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "spider", &[]);
            chose_among(&t, c, &[c], &[shock, theirs]);
            assert!(now_in(&t, c, Zone::Exile));
            made1(
                &t,
                P0,
                &creature("Spider Token", (1, 2), &[Green], &["Spider"], &[K::Reach]),
            );
            lives(&t, &[20, 18, 18]);
        }),
        ("Uneasy Alliance", || {
            // "{5}, Sacrifice this Aura: Exile enchanted creature. You create a 1/1 black
            // Ninja creature token. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Uneasy Alliance");
            pay(&mut t, P0, "5");
            let c = t.battlefield(P1, "Hill Giant");
            attach(&mut t, s, c);
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "ninja", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "ninja", &[]);
            assert!(now_in(&t, c, Zone::Exile));
            made1(
                &t,
                P0,
                &creature("Ninja Token", (1, 1), &[Black], &["Ninja"], &[]),
            );
        }),
        ("Heap Gate", || {
            // "{1}, {T}, Tap an untapped Gate you control: Create a Treasure token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Heap Gate");
            t.g.player_mut(P0)
                .mana_pool
                .add(mtg_engine::mana::Mana::new(mtg_engine::mana::ManaType::C));
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Rakdos Guildgate");
            let tapped = t.battlefield(P0, "Dimir Guildgate");
            t.g.tap(tapped);
            assert!(
                refused(&mut t, P0, s, "treasure", &[]),
                "no other untapped Gate"
            );
            let g = t.battlefield(P0, "Rakdos Guildgate");
            choose(&mut t, P0, &[g]);
            run(&mut t, P0, s, "treasure", &[]);
            chose_among(&t, g, &[g], &[s, land, theirs, tapped]);
            assert!(is_tapped(&t, g) && is_tapped(&t, s) && !is_tapped(&t, land));
            let tok = made1(&t, P0, &TREASURE);
            treasure_works(&mut t, P0, tok);
        }),
        ("Skycat Sovereign", || {
            // "{2}{W}{U}: Create a 1/1 white Cat Bird creature token with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Skycat Sovereign");
            pay(&mut t, P0, "2WU");
            run(&mut t, P0, s, "cat bird", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Cat Bird Token",
                    (1, 1),
                    &[White],
                    &["Cat", "Bird"],
                    &[K::Flying],
                ),
            );
        }),
        ("Bloodsoaked Altar", || {
            // "{T}, Pay 2 life, Discard a card, Sacrifice a creature: Create a 5/5 black
            // Demon creature token with flying. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bloodsoaked Altar");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "demon", &[]), "no card to discard");
            let card = t.hand(P0, "Shock");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "demon", &[]), "only as a sorcery");
            p0_main(&mut t);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "demon", &[]);
            chose_among(&t, c, &[c], &[art, theirs]);
            assert!(now_in(&t, card, Zone::Graveyard(P0)) && !t.on_battlefield(c));
            lives(&t, &[18, 20]);
            made1(
                &t,
                P0,
                &creature("Demon Token", (5, 5), &[Black], &["Demon"], &[K::Flying]),
            );
        }),
        ("Garruk, Apex Predator", || {
            // "+1: Create a 3/3 black Beast creature token with deathtouch."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Garruk, Apex Predator");
            run(&mut t, P0, s, "3/3 black beast", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Beast Token",
                    (3, 3),
                    &[Black],
                    &["Beast"],
                    &[K::Deathtouch],
                ),
            );
            assert_eq!(t.counters(s, "loyalty"), 6);
        }),
        ("Xenagos, the Reveler", || {
            // "0: Create a 2/2 red and green Satyr creature token with haste."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Xenagos, the Reveler");
            run(&mut t, P0, s, "satyr", &[]);
            made1(
                &t,
                P0,
                &creature(
                    "Satyr Token",
                    (2, 2),
                    &[Red, Green],
                    &["Satyr"],
                    &[K::Haste],
                ),
            );
            assert_eq!(t.counters(s, "loyalty"), 3);
        }),
        ("Orochi Hatchery", || {
            // "{5}, {T}: Create a 1/1 green Snake creature token for each charge counter on
            // this artifact."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Orochi Hatchery", "charge", 3);
            add_counters(&mut t, s, "+1/+1", 2);
            pay(&mut t, P0, "5");
            run(&mut t, P0, s, "snake", &[]);
            made(
                &t,
                P0,
                3,
                &creature("Snake Token", (1, 1), &[Green], &["Snake"], &[]),
            );
        }),
        ("Illustrious Historian", || {
            // "{5}, Exile this card from your graveyard: Create a tapped 3/2 red and white
            // Spirit creature token."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Illustrious Historian");
            pay(&mut t, P0, "5");
            run(&mut t, P0, s, "tapped 3/2", &[]);
            assert!(now_in(&t, s, Zone::Exile));
            made1(
                &t,
                P0,
                &creature("Spirit Token", (3, 2), &[White, Red], &["Spirit"], &[]).tapped(),
            );
        }),
        ("The Shire", || {
            // "{1}{G}, {T}, Tap an untapped creature you control: Create a Food token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Shire");
            pay(&mut t, P0, "1G");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let tapped = t.battlefield(P0, "Hill Giant");
            t.g.tap(tapped);
            let art = t.battlefield(P0, "Bonesplitter");
            assert!(refused(&mut t, P0, s, "food", &[]), "no untapped creature");
            let c = t.battlefield_sick(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "food", &[]);
            chose_among(&t, c, &[c], &[theirs, tapped, art]);
            assert!(is_tapped(&t, c));
            let tok = made1(&t, P0, &FOOD);
            pay(&mut t, P0, "2");
            run(&mut t, P0, tok, "gain 3 life", &[]);
            lives(&t, &[23, 20]);
            assert!(!t.on_battlefield(tok));
        }),
        ("Incubation Sac", || {
            // "{4}, {T}, Remove an oil counter from this artifact: Create a 3/3 colorless
            // Phyrexian Golem artifact creature token. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Incubation Sac");
            pay(&mut t, P0, "4");
            assert!(refused(&mut t, P0, s, "golem", &[]), "no oil counter");
            add_counters(&mut t, s, "oil", 3);
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "golem", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "golem", &[]);
            has_counters(&t, s, &[("oil", 2)]);
            made1(
                &t,
                P0,
                &art_creature(
                    "Phyrexian Golem Token",
                    (3, 3),
                    &["Phyrexian", "Golem"],
                    &[],
                ),
            );
        }),
        ("General's Enforcer", || {
            // "{2}{W}{B}: Exile target card from a graveyard. If it was a creature card,
            // create a 1/1 white Human Soldier creature token."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "General's Enforcer");
            pay(&mut t, P0, "2WB2WB");
            let c = t.graveyard(P1, "Grizzly Bears");
            let shock = t.graveyard(P0, "Shock");
            let hand = t.hand(P1, "Grizzly Bears");
            run(&mut t, P0, s, "exile target card", &[ob(shock)]);
            offers(&t, P0, &[c, shock], &[hand]);
            assert!(now_in(&t, shock, Zone::Exile));
            assert!(toks(&t, P0).is_empty(), "not a creature card: no token");
            run(&mut t, P0, s, "exile target card", &[ob(c)]);
            assert!(now_in(&t, c, Zone::Exile));
            made1(
                &t,
                P0,
                &creature(
                    "Human Soldier Token",
                    (1, 1),
                    &[White],
                    &["Human", "Soldier"],
                    &[],
                ),
            );
        }),
        ("Invasion of Innistrad // Deluge of the Dead", || {
            // Deluge of the Dead: "{2}{B}: Exile target card from a graveyard. If it was a
            // creature card, create a 2/2 black Zombie creature token."
            let mut t = TestGame::new(2);
            let s = back_face(&mut t, P0, "Invasion of Innistrad");
            pay(&mut t, P0, "2B2B");
            let c = t.graveyard(P1, "Grizzly Bears");
            let shock = t.graveyard(P0, "Shock");
            let hand = t.hand(P1, "Grizzly Bears");
            run(&mut t, P0, s, "exile target card", &[ob(shock)]);
            offers(&t, P0, &[c, shock], &[hand]);
            assert!(toks(&t, P0).is_empty(), "not a creature card: no token");
            run(&mut t, P0, s, "exile target card", &[ob(c)]);
            assert!(now_in(&t, c, Zone::Exile));
            made1(
                &t,
                P0,
                &creature("Zombie Token", (2, 2), &[Black], &["Zombie"], &[]),
            );
        }),
        ("Golem Foundry", || {
            // "Remove three charge counters from this artifact: Create a 3/3 colorless
            // Golem artifact creature token."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Golem Foundry", "charge", 2);
            assert!(refused(&mut t, P0, s, "golem", &[]), "two charge counters");
            add_counters(&mut t, s, "charge", 2);
            run(&mut t, P0, s, "golem", &[]);
            has_counters(&t, s, &[("charge", 1)]);
            made1(
                &t,
                P0,
                &art_creature("Golem Token", (3, 3), &["Golem"], &[]),
            );
        }),
        ("Mu Yanling, Sky Dancer", || {
            // "−3: Create a 4/4 blue Elemental Bird creature token with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mu Yanling, Sky Dancer");
            assert!(refused(&mut t, P0, s, "elemental bird", &[]), "two loyalty");
            add_counters(&mut t, s, "loyalty", 2);
            run(&mut t, P0, s, "elemental bird", &[]);
            assert_eq!(t.counters(s, "loyalty"), 1);
            made1(
                &t,
                P0,
                &creature(
                    "Elemental Bird Token",
                    (4, 4),
                    &[Blue],
                    &["Elemental", "Bird"],
                    &[K::Flying],
                ),
            );
        }),
        ("Wolfwillow Haven", || {
            // "{4}{G}, Sacrifice this Aura: Create a 2/2 green Wolf creature token. Activate
            // only during your turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wolfwillow Haven");
            let l = t.battlefield(P0, "Plains");
            attach(&mut t, s, l);
            pay(&mut t, P0, "4G");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "wolf", &[]), "only during your turn");
            p0_main(&mut t);
            run(&mut t, P0, s, "wolf", &[]);
            assert!(!t.on_battlefield(s));
            made1(
                &t,
                P0,
                &creature("Wolf Token", (2, 2), &[Green], &["Wolf"], &[]),
            );
        }),
    ];
    run_rows(rows);
}
