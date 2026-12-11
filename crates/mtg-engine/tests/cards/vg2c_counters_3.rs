//! verified-gap-2 (chunk C): activated abilities that put, remove or use counters: damage
//! by counters, sacrifice and tap costs, "until end of turn" grants that come with a
//! counter, and remove-counter costs. Each row checks the exact counters on the exact
//! object (and none on the decoys) and a decoy for each target restriction, cost filter
//! and activation restriction.

use super::vg2c_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2c_counters_3() {
    cr!("602.2", "122.1", "118.3");
    let rows: &[Row] = &[
        ("Daru Stinger", || {
            // "{T}: This creature deals damage equal to the number of +1/+1 counters on it
            // to target attacking or blocking creature."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Daru Stinger", "+1/+1", 2);
            add_counters(&mut t, s, "charge", 3);
            let a = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            let blk = t.battlefield(P0, "Hill Giant");
            p0_blocks(&mut t, &[a], &[(blk, a)]);
            run(&mut t, P0, s, "attacking or blocking", &[ob(a)]);
            offers(&t, P0, &[a, blk], &[idle, s]);
            assert_eq!(marked(&t, a), 2, "two +1/+1 counters");
        }),
        ("Mindwarper", || {
            // "{2}{B}, Remove a +1/+1 counter from this creature: Target player discards a
            // card. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Mindwarper", "+1/+1", 3);
            pay(&mut t, P0, "2B");
            in_hand(&mut t, P1, &["Shock", "Opt"]);
            in_hand(&mut t, P0, &["Shock"]);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "discards a card", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "discards a card", &[pl(P1)]);
            hands(&t, &[1, 1]);
            yards(&t, &[0, 1]);
            has_counters(&t, s, &[("+1/+1", 2)]);
        }),
        ("Relentless X-ATM092", || {
            // "{8}: Return this card from your graveyard to the battlefield tapped with a
            // finality counter on it."
            ruling!("Relentless X-ATM092", "If a permanent with a finality counter on it would be put into a graveyard from the battlefield, exile it instead.");
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Relentless X-ATM092");
            pay(&mut t, P0, "7");
            assert!(refused(&mut t, P0, s, "finality", &[]), "{{8}}");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "finality", &[]);
            let r = t.g.current(s);
            assert!(t.on_battlefield(r));
            assert!(is_tapped(&t, r), "tapped");
            has_counters(&t, r, &[("finality", 1)]);
            t.g.destroy(r, None);
            t.resolve_all();
            assert!(now_in(&t, r, Zone::Exile), "exiled instead");
        }),
        ("Guy in the Chair", || {
            // "Web Support — {2}{G}, {T}: Put a +1/+1 counter on target Spider. Activate
            // only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Guy in the Chair");
            pay(&mut t, P0, "2G");
            let sp = t.battlefield(P1, "Hitchclaw Recluse");
            let bear = t.battlefield(P0, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "target spider", &[ob(sp)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "target spider", &[ob(sp)]);
            offers(&t, P0, &[sp], &[bear, s]);
            has_counters(&t, sp, &[("+1/+1", 1)]);
            no_counters(&t, &[bear]);
        }),
        ("Brawn, Amadeus Cho", || {
            // "Power-up — {4}{G/U}: Put a +1/+1 counter on Brawn for each card in your
            // hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Brawn, Amadeus Cho");
            old(&mut t, s);
            pay(&mut t, P0, "4G");
            in_hand(&mut t, P0, &["Shock", "Opt", "Shock"]);
            in_hand(&mut t, P1, &["Shock"]);
            run(&mut t, P0, s, "power-up", &[]);
            has_counters(&t, s, &[("+1/+1", 3)]);
            assert_eq!(t.pt(s), (4, 4));
            pay(&mut t, P0, "4G");
            assert!(refused(&mut t, P0, s, "power-up", &[]), "only once");
        }),
        ("Autonomous Assembler", || {
            // "{1}, {T}: Put a +1/+1 counter on target Assembly-Worker you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Autonomous Assembler");
            pay(&mut t, P0, "1");
            let w = t.battlefield(P0, "Mine Worker");
            let theirs = t.battlefield(P1, "Mine Worker");
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "assembly-worker", &[ob(w)]);
            offers(&t, P0, &[w, s], &[theirs, bear]);
            has_counters(&t, w, &[("+1/+1", 1)]);
            no_counters(&t, &[s, theirs, bear]);
        }),
        ("Mercadian Lift", || {
            // "{T}, Remove X winch counters from this artifact: You may put a creature card
            // with mana value X from your hand onto the battlefield."
            ruling!(
                "Mercadian Lift",
                "Putting the card onto the battlefield is optional."
            );
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Mercadian Lift", "winch", 3);
            let hand = in_hand(
                &mut t,
                P0,
                &[
                    "Grizzly Bears",
                    "Hill Giant",
                    "Shock",
                    "Raging Goblin",
                    "Counterspell",
                ],
            );
            x_is(&mut t, P0, 2);
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[hand[0]]);
            run(&mut t, P0, s, "winch counters", &[]);
            last_offers(&t, &[hand[0]], &hand[1..]);
            assert!(t.on_battlefield(t.g.current(hand[0])));
            has_counters(&t, s, &[("winch", 1)]);
            // Declined.
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Mercadian Lift", "winch", 3);
            let b = t.hand(P0, "Grizzly Bears");
            x_is(&mut t, P0, 2);
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "winch counters", &[]);
            assert!(now_in(&t, b, Zone::Hand(P0)));
            has_counters(&t, s, &[("winch", 1)]);
        }),
        ("Living Armor", || {
            // "{T}, Sacrifice this artifact: Put X +0/+1 counters on target creature,
            // where X is that creature's mana value."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Living Armor");
            let g = t.battlefield(P0, "Craw Wurm");
            let art = t.battlefield(P0, "Bonesplitter");
            run(&mut t, P0, s, "+0/+1", &[ob(g)]);
            offers(&t, P0, &[g], &[art]);
            assert!(!t.on_battlefield(s));
            // Craw Wurm's mana value is 6 (Living Armor's is 4).
            has_counters(&t, g, &[("+0/+1", 6)]);
            assert_eq!(t.pt(g), (6, 10));
        }),
        ("Bloated Processor", || {
            // "Sacrifice another Phyrexian: Put a +1/+1 counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bloated Processor");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Phyrexian Monitor");
            assert!(
                refused(&mut t, P0, s, "phyrexian", &[]),
                "no other Phyrexian"
            );
            let ph = t.battlefield(P0, "Swooping Lookout");
            choose(&mut t, P0, &[ph]);
            run(&mut t, P0, s, "phyrexian", &[]);
            chose_among(&t, ph, &[ph], &[s, bear, theirs]);
            assert!(!t.on_battlefield(ph));
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Vito's Inquisitor", || {
            // "{B}, Sacrifice another creature or artifact: Put a +1/+1 counter on this
            // creature. It gains menace until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vito's Inquisitor");
            pay(&mut t, P0, "BB");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[bear]);
            run(&mut t, P0, s, "menace", &[]);
            chose_among(&t, bear, &[bear, art], &[s, land, theirs]);
            assert!(t.obj_now(s).has_keyword(K::Menace));
            choose(&mut t, P0, &[art]);
            run(&mut t, P0, s, "menace", &[]);
            assert!(!t.on_battlefield(bear) && !t.on_battlefield(art));
            has_counters(&t, s, &[("+1/+1", 2)]);
            next_turn(&mut t);
            assert!(!t.obj_now(s).has_keyword(K::Menace), "until end of turn");
        }),
        ("Mountain Titan", || {
            // "{1}{R}{R}: Until end of turn, whenever you cast a black spell, put a +1/+1
            // counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mountain Titan");
            pay(&mut t, P0, "1RR");
            run(&mut t, P0, s, "black spell", &[]);
            no_counters(&t, &[s]);
            // A black spell an opponent casts doesn't count.
            t.lands(P1, "Swamp", 1);
            let wurm = t.battlefield(P0, "Craw Wurm");
            let theirs = t.hand(P1, "Disfigure");
            t.cast(P1, theirs).target(wurm).go();
            t.resolve_all();
            no_counters(&t, &[s]);
            t.lands(P0, "Swamp", 1);
            let c = t.hand(P0, "Disfigure");
            let target = t.battlefield(P1, "Hill Giant");
            t.cast(P0, c).target(target).go();
            t.resolve_all();
            has_counters(&t, s, &[("+1/+1", 1)]);
            t.lands(P0, "Mountain", 1);
            let c = t.hand(P0, "Shock");
            t.cast(P0, c).target(pl(P1)).go();
            t.resolve_all();
            has_counters(&t, s, &[("+1/+1", 1)]);
            p0_next_main(&mut t);
            let c = t.hand(P0, "Disfigure");
            t.cast(P0, c).target(target).go();
            t.resolve_all();
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Possessed Goat", || {
            // "{3}, Discard a card: Put three +1/+1 counters on this creature and it becomes
            // a black Demon in addition to its other colors and types. Activate only
            // once."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Possessed Goat");
            pay(&mut t, P0, "33");
            in_hand(&mut t, P0, &["Shock", "Opt"]);
            run(&mut t, P0, s, "black demon", &[]);
            has_counters(&t, s, &[("+1/+1", 3)]);
            let o = t.obj_now(s);
            assert_eq!(
                o.chars.colors.iter().collect::<Vec<_>>(),
                vec![Color::White, Color::Black]
            );
            assert!(o.chars.has_subtype("Goat") && o.chars.has_subtype("Demon"));
            assert!(refused(&mut t, P0, s, "black demon", &[]), "only once");
            next_turn(&mut t);
            assert!(t.obj_now(s).chars.has_subtype("Demon"), "no duration");
        }),
        ("The Duke, Rebel Sentry", || {
            // "{T}, Remove a counter from The Duke: Put a +1/+1 counter on another target
            // creature you control. It gains hexproof until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Duke, Rebel Sentry");
            let c = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "another target", &[ob(c)]),
                "no counter"
            );
            add_counters(&mut t, s, "charge", 1);
            run(&mut t, P0, s, "another target", &[ob(c)]);
            offers(&t, P0, &[c], &[s, theirs]);
            no_counters(&t, &[s]);
            has_counters(&t, c, &[("+1/+1", 1)]);
            assert!(t.obj_now(c).has_keyword(K::Hexproof));
            next_turn(&mut t);
            assert!(!t.obj_now(c).has_keyword(K::Hexproof), "until end of turn");
        }),
        ("Brass-Talon Chimera", || {
            // "Sacrifice this creature: Put a +2/+2 counter on target Chimera creature. It
            // gains first strike. (This effect lasts indefinitely.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Brass-Talon Chimera");
            let c = t.battlefield(P0, "Tin-Wing Chimera");
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "chimera creature", &[ob(c)]);
            offers(&t, P0, &[c], &[bear]);
            has_counters(&t, c, &[("+2/+2", 1)]);
            assert!(t.obj_now(c).has_keyword(K::FirstStrike));
            next_turn(&mut t);
            assert!(t.obj_now(c).has_keyword(K::FirstStrike), "indefinitely");
        }),
        ("Festercreep", || {
            // "{1}{B}, Remove a +1/+1 counter from this creature: All other creatures get
            // -1/-1 until end of turn."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Festercreep", "+1/+1", 2);
            pay(&mut t, P0, "1B");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            group_effect(
                &mut t,
                P0,
                s,
                "all other",
                &[],
                &[],
                &[(mine, (-1, -1)), (theirs, (-1, -1))],
                &[],
            );
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (1, 1), "not itself");
        }),
        ("Savageborn Hydra", || {
            // "{1}{R/G}: Put a +1/+1 counter on this creature. Activate only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Savageborn Hydra", "+1/+1", 1);
            pay(&mut t, P0, "1R");
            p1_turn(&mut t);
            assert!(refused(&mut t, P0, s, "+1/+1", &[]), "only as a sorcery");
            p0_main(&mut t);
            run(&mut t, P0, s, "+1/+1", &[]);
            has_counters(&t, s, &[("+1/+1", 2)]);
        }),
        ("Souldrinker", || {
            // "Pay 3 life: Put a +1/+1 counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Souldrinker");
            run(&mut t, P0, s, "+1/+1", &[]);
            run(&mut t, P0, s, "+1/+1", &[]);
            lives(&t, &[14, 20]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            assert_eq!(t.pt(s), (4, 4));
        }),
        ("Licia, Sanguine Tribune", || {
            // "Pay 5 life: Put three +1/+1 counters on Licia. Activate only during your
            // turn and only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Licia, Sanguine Tribune");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "three +1/+1", &[]),
                "only during your turn"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "three +1/+1", &[]);
            lives(&t, &[15, 20]);
            has_counters(&t, s, &[("+1/+1", 3)]);
            assert!(refused(&mut t, P0, s, "three +1/+1", &[]), "once each turn");
            p0_next_main(&mut t);
            run(&mut t, P0, s, "three +1/+1", &[]);
            has_counters(&t, s, &[("+1/+1", 6)]);
        }),
        ("Haldir, Lórien Lieutenant", || {
            // "{5}{G}: Until end of turn, other Elves you control gain vigilance and get
            // +1/+1 for each +1/+1 counter on Haldir."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Haldir, Lórien Lieutenant", "+1/+1", 2);
            add_counters(&mut t, s, "charge", 1);
            pay(&mut t, P0, "5G");
            let elf = t.battlefield(P0, "Elvish Ranger");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Elvish Ranger");
            group_effect(
                &mut t,
                P0,
                s,
                "other elves",
                &[],
                &[K::Vigilance],
                &[(elf, (2, 2))],
                &[bear, theirs],
            );
            assert_eq!(t.pt(s), (2, 2), "not Haldir");
        }),
        ("Voyager Glidecar", || {
            // "Tap three other untapped creatures you control: Until end of turn, this
            // Vehicle becomes an artifact creature and gains flying. Put a +1/+1 counter on
            // it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Voyager Glidecar");
            let cs: Vec<ObjectId> = ["Grizzly Bears", "Hill Giant", "Raging Goblin"]
                .iter()
                .map(|n| t.battlefield(P0, n))
                .collect();
            let tapped = t.battlefield(P0, "Craw Wurm");
            t.g.tap(tapped);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            choose(&mut t, P0, &cs);
            run(&mut t, P0, s, "three other", &[]);
            chose_among(&t, cs[0], &cs, &[tapped, theirs, s]);
            assert!(all_tapped(&t, &cs));
            let o = t.obj_now(s);
            assert!(o.chars.is_creature() && o.chars.is(CardType::Artifact));
            assert!(o.has_keyword(K::Flying));
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert_eq!(t.pt(s), (3, 4));
            next_turn(&mut t);
            assert!(!t.obj_now(s).chars.is_creature(), "until end of turn");
            assert!(!t.obj_now(s).has_keyword(K::Flying));
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Culling Dais", || {
            // "{T}, Sacrifice a creature: Put a charge counter on this artifact."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Culling Dais");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "charge counter", &[]);
            chose_among(&t, c, &[c], &[art, theirs]);
            assert!(!t.on_battlefield(c));
            has_counters(&t, s, &[("charge", 1)]);
        }),
        ("Cruel Sadist", || {
            // "{B}, {T}, Pay 1 life: Put a +1/+1 counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cruel Sadist");
            pay(&mut t, P0, "B");
            run(&mut t, P0, s, "pay 1 life", &[]);
            lives(&t, &[19, 20]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert!(is_tapped(&t, s));
        }),
        ("Hall of Oracles", || {
            // "{T}: Put a +1/+1 counter on target creature. Activate only as a sorcery and
            // only if you've cast an instant or sorcery spell this turn."
            let mut t = TestGame::new(2);
            let c = t.battlefield(P1, "Hill Giant");
            let art = t.battlefield(P1, "Bonesplitter");
            let lands = pay(&mut t, P0, "1GR");
            let b = t.hand(P0, "Grizzly Bears");
            t.cast(P0, b).go();
            t.resolve_all();
            // (Put onto the battlefield now, so it didn't help pay.)
            let s = t.battlefield(P0, "Hall of Oracles");
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[ob(c)]),
                "a creature spell"
            );
            assert!(!all_tapped(&t, &lands));
            let shock = t.hand(P0, "Shock");
            t.cast(P0, shock).target(pl(P1)).go();
            t.resolve_all();
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[ob(c)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "+1/+1", &[ob(c)]);
            offers(&t, P0, &[c], &[art]);
            has_counters(&t, c, &[("+1/+1", 1)]);
            // A sorcery spell counts too.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P1, "Hill Giant");
            pay(&mut t, P0, "2B");
            let rot = t.hand(P0, "Mind Rot");
            t.cast(P0, rot).target(pl(P1)).go();
            t.resolve_all();
            let s = t.battlefield(P0, "Hall of Oracles");
            run(&mut t, P0, s, "+1/+1", &[ob(c)]);
            has_counters(&t, c, &[("+1/+1", 1)]);
        }),
        ("Benevolent Hydra", || {
            // "{T}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on
            // another target creature you control." (Its replacement makes it two.)
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Benevolent Hydra", "+1/+1", 2);
            let c = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "another target", &[ob(c)]);
            offers(&t, P0, &[c], &[s, theirs]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            has_counters(&t, c, &[("+1/+1", 2)]);
            no_counters(&t, &[theirs]);
        }),
        ("Munda's Vanguard", || {
            // "Cohort — {T}, Tap an untapped Ally you control: Put a +1/+1 counter on each
            // creature you control."
            ruling!(
                "Munda's Vanguard",
                "the other Ally you tap can be one that just came under your control"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Munda's Vanguard");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Kyoshi Warrior Guard");
            assert!(
                refused(&mut t, P0, s, "ally you control", &[]),
                "no other Ally"
            );
            let ally = t.battlefield_sick(P0, "Kyoshi Warrior Guard");
            choose(&mut t, P0, &[ally]);
            run(&mut t, P0, s, "ally you control", &[]);
            chose_among(&t, ally, &[ally], &[s, bear, theirs]);
            assert!(is_tapped(&t, ally) && is_tapped(&t, s));
            for c in [s, bear, ally] {
                has_counters(&t, c, &[("+1/+1", 1)]);
            }
            no_counters(&t, &[theirs]);
        }),
        ("Jolene, the Plunder Queen", || {
            // "Sacrifice five Treasures: Put five +1/+1 counters on Jolene."
            let mut t = TestGame::new(2);
            let trs: Vec<ObjectId> = (0..4).map(|_| predef(&mut t, P0, "Treasure")).collect();
            let food = predef(&mut t, P0, "Food");
            let theirs = predef(&mut t, P1, "Treasure");
            let s = t.battlefield(P0, "Jolene, the Plunder Queen");
            assert!(
                refused(&mut t, P0, s, "five treasures", &[]),
                "four Treasures"
            );
            let fifth = predef(&mut t, P0, "Treasure");
            let mut all = trs.clone();
            all.push(fifth);
            let n = toks(&t, P0).len();
            choose(&mut t, P0, &all[..5]);
            run(&mut t, P0, s, "five treasures", &[]);
            chose_among(&t, all[0], &all[..5], &[food, theirs]);
            assert_eq!(toks(&t, P0).len(), n - 5);
            assert!(t.on_battlefield(food));
            has_counters(&t, s, &[("+1/+1", 5)]);
        }),
        ("Brambleback Brute", || {
            // "{1}{R}, Remove a counter from this creature: Target creature can't block
            // this turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Brambleback Brute", "-1/-1", 2);
            pay(&mut t, P0, "1R");
            let c = t.battlefield(P1, "Grizzly Bears");
            let art = t.battlefield(P1, "Bonesplitter");
            let att = t.battlefield(P0, "Hill Giant");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "can't block", &[ob(c)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "can't block", &[ob(c)]);
            offers(&t, P0, &[c], &[art]);
            has_counters(&t, s, &[("-1/-1", 1)]);
            attacking(&mut t, &[att]);
            assert!(!can_block(&mut t, c, att), "can't block");
            p0_next_main(&mut t);
            attacking(&mut t, &[att]);
            assert!(can_block(&mut t, c, att), "this turn only");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2c_counters_3b() {
    cr!("602.2", "122.1", "118.3", "115.6");
    let rows: &[Row] = &[
        ("Boom Scholar", || {
            // "Exhaust — {4}{R}{G}: Creatures and Vehicles you control gain trample until
            // end of turn. Put two +1/+1 counters on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Boom Scholar");
            pay(&mut t, P0, "4RG");
            let c = t.battlefield(P0, "Grizzly Bears");
            let v = t.battlefield(P0, "Smuggler's Copter");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "exhaust", &[]);
            for x in [s, c, v] {
                assert!(
                    t.obj_now(x).has_keyword(K::Trample),
                    "{}",
                    t.obj_now(x).chars.name
                );
            }
            assert!(
                !t.obj_now(art).has_keyword(K::Trample)
                    && !t.obj_now(theirs).has_keyword(K::Trample)
            );
            has_counters(&t, s, &[("+1/+1", 2)]);
            no_counters(&t, &[c, v]);
            next_turn(&mut t);
            assert!(!t.obj_now(c).has_keyword(K::Trample), "until end of turn");
            t.advance_to(P0, Step::PrecombatMain);
            pay(&mut t, P0, "4RG");
            assert!(refused(&mut t, P0, s, "exhaust", &[]), "only once");
        }),
        ("Kjeldoran Javelineer", || {
            // "{T}: This creature deals damage equal to the number of age counters on it to
            // target attacking or blocking creature."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Kjeldoran Javelineer", "age", 2);
            add_counters(&mut t, s, "+1/+1", 1);
            let a = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            let blk = t.battlefield(P0, "Hill Giant");
            p0_blocks(&mut t, &[a], &[(blk, a)]);
            run(&mut t, P0, s, "attacking or blocking", &[ob(a)]);
            offers(&t, P0, &[a, blk], &[idle, s]);
            assert_eq!(marked(&t, a), 2, "two age counters");
        }),
        ("Daring Mechanic", || {
            // "{3}{W}: Put a +1/+1 counter on target Mount or Vehicle."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Daring Mechanic");
            pay(&mut t, P0, "3W3W");
            let m = t.battlefield(P1, "Rambling Possum");
            let v = t.battlefield(P0, "Smuggler's Copter");
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "mount or vehicle", &[ob(m)]);
            offers(&t, P0, &[m, v], &[bear, s]);
            has_counters(&t, m, &[("+1/+1", 1)]);
            run(&mut t, P0, s, "mount or vehicle", &[ob(v)]);
            has_counters(&t, v, &[("+1/+1", 1)]);
            no_counters(&t, &[bear]);
        }),
        ("Waxmane Baku", || {
            // "{1}, Remove X ki counters from this creature: Tap X target creatures."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Waxmane Baku", "ki", 3);
            pay(&mut t, P0, "1");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P1, "Craw Wurm");
            let art = t.battlefield(P1, "Bonesplitter");
            x_is(&mut t, P0, 2);
            t.answer_targets(P0, &[ob(a), ob(b)]);
            run(&mut t, P0, s, "tap x target", &[]);
            offers(&t, P0, &[a, b, c], &[art]);
            assert!(is_tapped(&t, a) && is_tapped(&t, b) && !is_tapped(&t, c));
            has_counters(&t, s, &[("ki", 1)]);
        }),
        ("Lotleth Troll", || {
            // "Discard a creature card: Put a +1/+1 counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lotleth Troll");
            let shock = t.hand(P0, "Shock");
            assert!(
                refused(&mut t, P0, s, "creature card", &[]),
                "no creature card"
            );
            let c = t.hand(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "creature card", &[]);
            chose_among(&t, c, &[c], &[shock]);
            assert!(now_in(&t, c, Zone::Graveyard(P0)) && now_in(&t, shock, Zone::Hand(P0)));
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Ingenious Leonin", || {
            // "{3}{W}: Put a +1/+1 counter on another target attacking creature you
            // control. If that creature is a Cat, it gains first strike until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ingenious Leonin");
            pay(&mut t, P0, "3W3W");
            let cat = t.battlefield(P0, "Oreskos Swiftclaw");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Hill Giant");
            attacking(&mut t, &[s, cat, bear]);
            run(&mut t, P0, s, "attacking creature", &[ob(cat)]);
            offers(&t, P0, &[cat, bear], &[s, idle]);
            has_counters(&t, cat, &[("+1/+1", 1)]);
            assert!(t.obj_now(cat).has_keyword(K::FirstStrike), "a Cat");
            run(&mut t, P0, s, "attacking creature", &[ob(bear)]);
            has_counters(&t, bear, &[("+1/+1", 1)]);
            assert!(!t.obj_now(bear).has_keyword(K::FirstStrike), "not a Cat");
            next_turn(&mut t);
            assert!(
                !t.obj_now(cat).has_keyword(K::FirstStrike),
                "until end of turn"
            );
            has_counters(&t, cat, &[("+1/+1", 1)]);
            // An opponent's attacking creature isn't one you control.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ingenious Leonin");
            pay(&mut t, P0, "3W");
            let theirs = t.battlefield(P1, "Oreskos Swiftclaw");
            p0_blocks(&mut t, &[theirs], &[]);
            assert!(
                refused(&mut t, P0, s, "attacking creature", &[ob(theirs)]),
                "an opponent's attacking creature"
            );
            no_counters(&t, &[theirs]);
        }),
        ("Grasping Shadows // Shadows' Lair", || {
            // Shadows' Lair: "{B}, {T}, Remove a dread counter from this land: You draw a
            // card and you lose 1 life."
            let mut t = TestGame::new(2);
            let s = back_face(&mut t, P0, "Grasping Shadows");
            pay(&mut t, P0, "B");
            assert!(
                refused(&mut t, P0, s, "lose 1 life", &[]),
                "no dread counter"
            );
            add_counters(&mut t, s, "dread", 3);
            run(&mut t, P0, s, "lose 1 life", &[]);
            hands(&t, &[1, 0]);
            lives(&t, &[19, 20]);
            has_counters(&t, s, &[("dread", 2)]);
        }),
        ("Lead-Belly Chimera", || {
            // "Sacrifice this creature: Put a +2/+2 counter on target Chimera creature. It
            // gains trample. (This effect lasts indefinitely.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lead-Belly Chimera");
            let c = t.battlefield(P1, "Tin-Wing Chimera");
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "chimera creature", &[ob(c)]);
            offers(&t, P0, &[c], &[bear]);
            has_counters(&t, c, &[("+2/+2", 1)]);
            assert!(t.obj_now(c).has_keyword(K::Trample));
            next_turn(&mut t);
            assert!(t.obj_now(c).has_keyword(K::Trample), "indefinitely");
        }),
        ("Voracious Null", || {
            // "{1}{B}, Sacrifice another creature: Put two +1/+1 counters on this creature.
            // Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Voracious Null");
            pay(&mut t, P0, "1B");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused_paying(&mut t, P0, s, "two +1/+1", &[], &[c]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "two +1/+1", &[]);
            chose_among(&t, c, &[c], &[s, art, theirs]);
            has_counters(&t, s, &[("+1/+1", 2)]);
        }),
        ("Mikaeus, the Lunarch", || {
            // "{T}, Remove a +1/+1 counter from Mikaeus: Put a +1/+1 counter on each other
            // creature you control."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Mikaeus, the Lunarch", "+1/+1", 2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "each other creature", &[]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            has_counters(&t, a, &[("+1/+1", 1)]);
            has_counters(&t, b, &[("+1/+1", 1)]);
            no_counters(&t, &[theirs]);
        }),
        ("Dreadmalkin", || {
            // "{2}{B}, Sacrifice another creature or planeswalker: Put two +1/+1 counters
            // on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dreadmalkin");
            pay(&mut t, P0, "2B2B");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            let pw = t.battlefield(P0, "Oko, the Trickster");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "planeswalker", &[]);
            chose_among(&t, c, &[c, pw], &[s, art, theirs]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            choose(&mut t, P0, &[pw]);
            run(&mut t, P0, s, "planeswalker", &[]);
            assert!(!t.on_battlefield(pw), "or a planeswalker");
            has_counters(&t, s, &[("+1/+1", 4)]);
        }),
        ("Everything Pizza", || {
            // "{2}{W}{U}{B}{R}{G}, {T}, Sacrifice this artifact: Target player gains 3 life
            // and draws a card. Each of your opponents discards a card. This artifact deals
            // 3 damage to any target. Put three +1/+1 counters on up to one target
            // creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Everything Pizza");
            pay(&mut t, P0, "2WUBRG");
            let c = t.battlefield(P0, "Grizzly Bears");
            let art = t.battlefield(P1, "Bonesplitter");
            in_hand(&mut t, P1, &["Shock", "Opt"]);
            in_hand(&mut t, P0, &["Shock"]);
            t.answer_targets(P0, &[pl(P0)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[ob(c)]);
            run(&mut t, P0, s, "gains 3 life and draws", &[]);
            lives(&t, &[23, 17]);
            hands(&t, &[2, 1]);
            has_counters(&t, c, &[("+1/+1", 3)]);
            assert!(!t.on_battlefield(s));
            let asks = target_asks(&t, P0);
            assert_eq!(asks.len(), 3);
            assert!(
                asks[2].0.contains(&ob(c)) && !asks[2].0.contains(&ob(art)),
                "up to one target creature"
            );
            assert_eq!((asks[2].1, asks[2].2), (0, 1), "up to one");
            // Up to one: none.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Everything Pizza");
            pay(&mut t, P0, "2WUBRG");
            let c = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P0)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[]);
            run(&mut t, P0, s, "gains 3 life and draws", &[]);
            lives(&t, &[23, 17]);
            no_counters(&t, &[c]);
        }),
        ("Bloodtracker", || {
            // "{B}, Pay 2 life: Put a +1/+1 counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bloodtracker");
            pay(&mut t, P0, "B");
            run(&mut t, P0, s, "pay 2 life", &[]);
            lives(&t, &[18, 20]);
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Peema Trailblazer", || {
            // "Exhaust — Pay six {E}: Put two +1/+1 counters on this creature. Then draw
            // cards equal to the greatest power among creatures you control."
            ruling!(
                "Peema Trailblazer",
                "You can’t pay more energy counters than you have."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Peema Trailblazer");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Craw Wurm");
            set_energy(&mut t, P0, 5);
            assert!(refused(&mut t, P0, s, "exhaust", &[]), "five energy");
            set_energy(&mut t, P0, 7);
            run(&mut t, P0, s, "exhaust", &[]);
            assert_eq!(energy(&t, P0), 1);
            has_counters(&t, s, &[("+1/+1", 2)]);
            hands(&t, &[5, 0]);
            set_energy(&mut t, P0, 6);
            assert!(refused(&mut t, P0, s, "exhaust", &[]), "only once");
        }),
        ("Etched Oracle", || {
            // "{1}, Remove four +1/+1 counters from this creature: Target player draws
            // three cards."
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Etched Oracle", "+1/+1", 3);
            pay(&mut t, P0, "1");
            assert!(
                refused(&mut t, P0, s, "draws three", &[pl(P1)]),
                "three counters"
            );
            add_counters(&mut t, s, "+1/+1", 2);
            run(&mut t, P0, s, "draws three", &[pl(P1)]);
            hands(&t, &[0, 3]);
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Malevolent Noble", || {
            // "{2}, Sacrifice an artifact or another creature: Put a +1/+1 counter on this
            // creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Malevolent Noble");
            pay(&mut t, P0, "22");
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            let art = t.battlefield(P0, "Bonesplitter");
            choose(&mut t, P0, &[art]);
            run(&mut t, P0, s, "+1/+1", &[]);
            chose_among(&t, art, &[c, art], &[s, land, theirs]);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "+1/+1", &[]);
            assert!(!t.on_battlefield(c) && !t.on_battlefield(art));
            has_counters(&t, s, &[("+1/+1", 2)]);
        }),
        ("Meldweb Strider", || {
            // "Remove an oil counter from this Vehicle: It becomes an artifact creature
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Meldweb Strider");
            assert!(
                refused(&mut t, P0, s, "remove an oil", &[]),
                "no oil counter"
            );
            add_counters(&mut t, s, "oil", 1);
            run(&mut t, P0, s, "remove an oil", &[]);
            no_counters(&t, &[s]);
            assert!(t.obj_now(s).chars.is_creature());
            assert_eq!(t.pt(s), (5, 5));
            next_turn(&mut t);
            assert!(!t.obj_now(s).chars.is_creature(), "until end of turn");
        }),
        ("Fungal Bloom", || {
            // "{G}{G}: Put a spore counter on target Fungus."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fungal Bloom");
            pay(&mut t, P0, "GG");
            let f = t.battlefield(P1, "Spore Crawler");
            let bear = t.battlefield(P0, "Grizzly Bears");
            run(&mut t, P0, s, "spore counter", &[ob(f)]);
            offers(&t, P0, &[f], &[bear]);
            has_counters(&t, f, &[("spore", 1)]);
        }),
        ("Phyrexian Broodlings", || {
            // "{1}, Sacrifice a creature: Put a +1/+1 counter on this creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Phyrexian Broodlings");
            pay(&mut t, P0, "1");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "+1/+1", &[]);
            chose_among(&t, c, &[c, s], &[art, theirs]);
            has_counters(&t, s, &[("+1/+1", 1)]);
        }),
        ("Action News Crew", || {
            // "Channel — {6}, Discard this card: Put a +1/+1 counter on each creature you
            // control. Draw a card."
            ruling!(
                "Action News Crew",
                "Discarding the card is part of the cost to activate a channel ability."
            );
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Action News Crew");
            pay(&mut t, P0, "6");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            act(&mut t, P0, s, "discard ~", &[]).expect("activating");
            assert!(now_in(&t, s, Zone::Graveyard(P0)), "discarded as a cost");
            t.resolve_all();
            has_counters(&t, a, &[("+1/+1", 1)]);
            has_counters(&t, b, &[("+1/+1", 1)]);
            no_counters(&t, &[art, theirs]);
            hands(&t, &[1, 0]);
        }),
        ("Undercity Necrolisk", || {
            // "{1}, Sacrifice another creature: Put a +1/+1 counter on this creature. It
            // gains menace until end of turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Undercity Necrolisk");
            pay(&mut t, P0, "1");
            let art = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused_paying(&mut t, P0, s, "menace", &[], &[c]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P0, &[c]);
            run(&mut t, P0, s, "menace", &[]);
            chose_among(&t, c, &[c], &[s, art, theirs]);
            has_counters(&t, s, &[("+1/+1", 1)]);
            assert!(t.obj_now(s).has_keyword(K::Menace));
            next_turn(&mut t);
            assert!(!t.obj_now(s).has_keyword(K::Menace), "until end of turn");
        }),
    ];
    run_rows(rows);
}
