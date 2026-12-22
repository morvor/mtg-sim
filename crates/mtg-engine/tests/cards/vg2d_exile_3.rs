//! verified-gap-2 (chunk D): activated abilities whose cost exiles the card itself from
//! your graveyard (renew and the like) or from the battlefield. Each row checks the card
//! is exiled as the cost (and can't be activated from the battlefield or another
//! player's graveyard where that matters), the effect's exact result on the target and
//! the decoys, and each restriction.

use super::vg2d_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vg2d_exile_self_from_graveyard_counters() {
    cr!("602.2", "113.6m", "122.1");
    let rows: &[Row] = &[
        ("Qarsi Revenant", || {
            // "Renew — {2}{B}, Exile this card from your graveyard: Put a flying counter, a
            // deathtouch counter, and a lifelink counter on target creature. Activate only
            // as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Qarsi Revenant");
            let on_bf = t.battlefield(P0, "Qarsi Revenant");
            pay(&mut t, P0, "2B");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            assert!(
                refused(&mut t, P0, on_bf, "flying counter", &[ob(bear)]),
                "it functions only in the graveyard (CR 113.6m)"
            );
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "flying counter", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "flying counter", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            exiled(&t, s);
            t.resolve_all();
            has_counters(
                &t,
                bear,
                &[("deathtouch", 1), ("flying", 1), ("lifelink", 1)],
            );
            assert!(has_all(&t, bear, &[K::Flying, K::Deathtouch, K::Lifelink]));
        }),
        ("Sagu Pummeler", || {
            // "Renew — {4}{G}, Exile this card from your graveyard: Put two +1/+1 counters
            // and a reach counter on target creature. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Sagu Pummeler");
            pay(&mut t, P0, "4G");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "reach counter", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "reach counter", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            exiled(&t, s);
            t.resolve_all();
            has_counters(&t, bear, &[("+1/+1", 2), ("reach", 1)]);
            assert_eq!(t.pt(bear), (4, 4));
            assert!(t.obj_now(bear).has_keyword(K::Reach));
        }),
        ("Alchemist's Assistant", || {
            // "Renew — {1}{B}, Exile this card from your graveyard: Put a lifelink counter
            // on target creature. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Alchemist's Assistant");
            pay(&mut t, P0, "1B");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "lifelink counter", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "lifelink counter", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            t.resolve_all();
            exiled(&t, s);
            has_counters(&t, bear, &[("lifelink", 1)]);
            assert!(t.obj_now(bear).has_keyword(K::Lifelink));
        }),
        ("Daring Fiendbonder", || {
            // "{1}{B}, Exile this card from your graveyard: Put an indestructible counter
            // on target creature. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Daring Fiendbonder");
            pay(&mut t, P0, "1B");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "indestructible counter", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "indestructible counter", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            t.resolve_all();
            exiled(&t, s);
            has_counters(&t, bear, &[("indestructible", 1)]);
            assert!(t.obj_now(bear).has_keyword(K::Indestructible));
        }),
        ("Wither and Bloom", || {
            // "{1}{B}, Exile this card from your graveyard: Put a +1/+1 counter on target
            // creature you control. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Wither and Bloom");
            pay(&mut t, P0, "1B");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "+1/+1 counter", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "+1/+1 counter", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[theirs, stone]);
            t.resolve_all();
            exiled(&t, s);
            has_counters(&t, bear, &[("+1/+1", 1)]);
            no_counters(&t, &[theirs]);
        }),
        ("Sage of the Fang", || {
            // "Renew — {3}{G}, Exile this card from your graveyard: Put a +1/+1 counter on
            // target creature, then double the number of +1/+1 counters on that creature.
            // Activate only as a sorcery." One counter, plus one, doubled: four.
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Sage of the Fang");
            pay(&mut t, P0, "3G");
            let bear = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            let other = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 1);
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "double the number", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "double the number", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear, other], &[stone]);
            t.resolve_all();
            exiled(&t, s);
            has_counters(&t, bear, &[("+1/+1", 4)]);
            has_counters(&t, other, &[("+1/+1", 1)]);
        }),
        ("Venom, Evil Unleashed", || {
            // "{2}{B}, Exile this card from your graveyard: Put two +1/+1 counters on
            // target creature. It gains deathtouch until end of turn. Activate only as a
            // sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Venom, Evil Unleashed");
            pay(&mut t, P0, "2B");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "gains deathtouch", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "gains deathtouch", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            t.resolve_all();
            exiled(&t, s);
            has_counters(&t, bear, &[("+1/+1", 2)]);
            assert!(t.obj_now(bear).has_keyword(K::Deathtouch));
            next_turn(&mut t);
            assert!(
                !t.obj_now(bear).has_keyword(K::Deathtouch),
                "until end of turn"
            );
            has_counters(&t, bear, &[("+1/+1", 2)]);
        }),
        ("Beetle, Legacy Criminal", || {
            // "{1}{U}, Exile this card from your graveyard: Put a +1/+1 counter on target
            // creature. It gains flying until end of turn. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Beetle, Legacy Criminal");
            pay(&mut t, P0, "1U");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "gains flying", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "gains flying", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            t.resolve_all();
            exiled(&t, s);
            has_counters(&t, bear, &[("+1/+1", 1)]);
            assert!(t.obj_now(bear).has_keyword(K::Flying));
            next_turn(&mut t);
            assert!(!t.obj_now(bear).has_keyword(K::Flying), "until end of turn");
        }),
        ("Scavenged Brawler", || {
            // "{5}, Exile this card from your graveyard: Choose target creature. Put four
            // +1/+1 counters, a flying counter, a vigilance counter, a trample counter, and
            // a lifelink counter on that creature. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Scavenged Brawler");
            pay(&mut t, P0, "5");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "choose target creature", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "choose target creature", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            t.resolve_all();
            exiled(&t, s);
            has_counters(
                &t,
                bear,
                &[
                    ("+1/+1", 4),
                    ("flying", 1),
                    ("lifelink", 1),
                    ("trample", 1),
                    ("vigilance", 1),
                ],
            );
            assert_eq!(t.pt(bear), (6, 6));
        }),
        ("Cryotheory Adept", || {
            // "{3}{U}, Exile this card from your graveyard: Tap target creature and put a
            // stun counter on it. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Cryotheory Adept");
            pay(&mut t, P0, "3U");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "stun counter", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "stun counter", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[stone]);
            t.resolve_all();
            exiled(&t, s);
            assert!(is_tapped(&t, bear));
            has_counters(&t, bear, &[("stun", 1)]);
        }),
        ("Constrictor Sage", || {
            // "Renew — {2}{U}, Exile this card from your graveyard: Tap target creature an
            // opponent controls and put a stun counter on it. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Constrictor Sage");
            pay(&mut t, P0, "2U");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "stun counter", &[ob(bear)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            act(&mut t, P0, s, "stun counter", &[ob(bear)]).expect("activating");
            offers(&t, P0, &[bear], &[mine, stone]);
            t.resolve_all();
            exiled(&t, s);
            assert!(is_tapped(&t, bear));
            has_counters(&t, bear, &[("stun", 1)]);
            no_counters(&t, &[mine]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_exile_self_from_graveyard_other() {
    cr!("602.2", "113.6m");
    let rows: &[Row] = &[
        ("Merfolk Pupil", || {
            // "{1}{U}, Exile this card from your graveyard: Draw a card, then discard a
            // card."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Merfolk Pupil");
            let on_bf = t.battlefield(P0, "Merfolk Pupil");
            pay(&mut t, P0, "1U");
            let bolt = t.hand(P0, "Lightning Bolt");
            assert!(
                refused(&mut t, P0, on_bf, "draw a card, then discard", &[]),
                "on the battlefield"
            );
            choose(&mut t, P0, &[bolt]);
            run(&mut t, P0, s, "draw a card, then discard", &[]);
            exiled(&t, s);
            in_yard(&t, bolt, P0);
            hands(&t, &[1, 0]);
            libs(&t, &[29, 30]);
        }),
        ("Survivor of Korlis", || {
            // "{1}{W}, Exile this card from your graveyard: Scry 2."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Survivor of Korlis");
            pay(&mut t, P0, "1W");
            run(&mut t, P0, s, "scry 2", &[]);
            exiled(&t, s);
            assert_eq!(super::structure_seed_common::scries(&t), vec![2]);
        }),
        ("Nephalia Moondrakes", || {
            // "{4}{U}{U}, Exile this card from your graveyard: Creatures you control gain
            // flying until end of turn."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Nephalia Moondrakes");
            pay(&mut t, P0, "4UU");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            run(&mut t, P0, s, "gain flying", &[]);
            exiled(&t, s);
            assert!(t.obj_now(bear).has_keyword(K::Flying));
            assert!(!t.obj_now(theirs).has_keyword(K::Flying));
            next_turn(&mut t);
            assert!(!t.obj_now(bear).has_keyword(K::Flying), "until end of turn");
        }),
        ("Spectral Steel", || {
            // "{1}{W}, Exile this card from your graveyard: Return another target Aura or
            // Equipment card from your graveyard to your hand."
            for equip in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.graveyard(P0, "Spectral Steel");
                pay(&mut t, P0, "1W");
                let aura = t.graveyard(P0, "Pacifism");
                let eq = t.graveyard(P0, "Bonesplitter");
                let anthem = t.graveyard(P0, "Glorious Anthem");
                let theirs = t.graveyard(P1, "Pacifism");
                let (target, also) = if equip { (eq, aura) } else { (aura, eq) };
                act(&mut t, P0, s, "aura or equipment", &[ob(target)]).expect("activating");
                offers(&t, P0, &[target, also], &[s, anthem, theirs]);
                exiled(&t, s);
                t.resolve_all();
                in_hand_of(&t, target, P0);
                in_yard(&t, also, P0);
            }
        }),
        ("Onakke Oathkeeper", || {
            // "{4}{W}{W}, Exile this card from your graveyard: Return target planeswalker
            // card from your graveyard to the battlefield."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Onakke Oathkeeper");
            pay(&mut t, P0, "4WW");
            let walker = t.graveyard(P0, "Vraska the Unseen");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Gideon Jura");
            act(&mut t, P0, s, "planeswalker card", &[ob(walker)]).expect("activating");
            offers(&t, P0, &[walker], &[bear, theirs]);
            exiled(&t, s);
            t.resolve_all();
            assert!(t.on_battlefield(walker));
            assert_eq!(t.obj_now(walker).controller, P0);
            assert_eq!(t.counters(walker, "loyalty"), 5, "enters with its loyalty");
        }),
        ("White Tiger, Amulet Keeper", || {
            // "{3}{G}, Exile this card from your graveyard: Draw a card. You may put a land
            // card from your hand onto the battlefield." Yes, then (in another game) no.
            for yes in [true, false] {
                let mut t = TestGame::new(2);
                let s = t.graveyard(P0, "White Tiger, Amulet Keeper");
                pay(&mut t, P0, "3G");
                let land = t.hand(P0, "Forest");
                let bolt = t.hand(P0, "Lightning Bolt");
                t.answer_yes(P0, yes);
                if yes {
                    choose(&mut t, P0, &[land]);
                }
                run(&mut t, P0, s, "draw a card", &[]);
                exiled(&t, s);
                libs(&t, &[29, 30]);
                if yes {
                    p_offers(&t, P0, &[land], &[bolt]);
                    assert!(t.on_battlefield(land));
                    hands(&t, &[2, 0]);
                } else {
                    in_hand_of(&t, land, P0);
                    hands(&t, &[3, 0]);
                }
            }
        }),
        ("Morbius the Living Vampire", || {
            // "{U}{B}, Exile this card from your graveyard: Look at the top three cards of
            // your library. Put one of them into your hand and the rest on the bottom of
            // your library in any order."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Morbius the Living Vampire");
            pay(&mut t, P0, "UB");
            let top = stack(
                &mut t,
                P0,
                &["Lightning Bolt", "Forest", "Grizzly Bears", "Island"],
            );
            choose(&mut t, P0, &[top[1]]);
            run(&mut t, P0, s, "top three", &[]);
            exiled(&t, s);
            last_offers(&t, &[top[0], top[1], top[2]], &[top[3]]);
            in_hand_of(&t, top[1], P0);
            let bottom = bottom_n(&t, P0, 2);
            assert!(bottom.contains(&t.g.current(top[0])));
            assert!(bottom.contains(&t.g.current(top[2])));
            assert_eq!(top_n(&t, P0, 1), vec![t.g.current(top[3])]);
            assert!(order_asked(&t, P0), "in any order");
        }),
        ("Ichor Drinker", || {
            // "{B}, Exile this card from your graveyard: Incubate 2. Activate only as a
            // sorcery." (An Incubator token with two +1/+1 counters.)
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Ichor Drinker");
            pay(&mut t, P0, "B");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "incubate 2", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "incubate 2", &[]);
            exiled(&t, s);
            let ts = toks(&t, P0);
            assert_eq!(ts.len(), 1);
            let o = t.obj_now(ts[0]);
            assert!(o.chars.has_subtype("Incubator"));
            assert!(o.is(mtg_engine::types::CardType::Artifact));
            assert!(!o.chars.is_creature());
            has_counters(&t, ts[0], &[("+1/+1", 2)]);
        }),
        ("Gollum's Bite", || {
            // "{3}{B}, Exile this card from your graveyard: The Ring tempts you. Activate
            // only as a sorcery."
            ruling!(
                "Gollum's Bite",
                "Each time the Ring tempts you, you must choose a creature if you control one."
            );
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Gollum's Bite");
            pay(&mut t, P0, "3B");
            let bear = t.battlefield(P0, "Grizzly Bears");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "the ring tempts you", &[]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            run(&mut t, P0, s, "the ring tempts you", &[]);
            exiled(&t, s);
            assert_eq!(t.g.player(P0).ring_level, 1);
            assert_eq!(t.g.player(P0).ring_bearer, Some(t.g.current(bear)));
        }),
        ("Campus Crier", || {
            // "{1}, Exile this card from your graveyard: Empower Jace 2. (Put two loyalty
            // counters on a Jace token you control. If you don't control one, first create
            // a blue Jace planeswalker token ...)"
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Campus Crier");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "empower", &[]);
            exiled(&t, s);
            let ts = toks(&t, P0);
            assert_eq!(ts.len(), 1, "a Jace token");
            assert!(t.obj_now(ts[0]).chars.has_subtype("Jace"));
            assert_eq!(t.counters(ts[0], "loyalty"), 2);
            let s2 = t.graveyard(P0, "Campus Crier");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s2, "empower", &[]);
            assert_eq!(toks(&t, P0).len(), 1, "the same Jace");
            assert_eq!(t.counters(ts[0], "loyalty"), 4);
        }),
        ("Nyx Weaver", || {
            // "{1}{B}{G}, Exile this creature: Return target card from your graveyard to
            // your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nyx Weaver");
            pay(&mut t, P0, "1BG");
            let card = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Lightning Bolt");
            act(&mut t, P0, s, "return target card", &[ob(card)]).expect("activating");
            offers(&t, P0, &[card], &[theirs]);
            exiled(&t, s);
            t.resolve_all();
            in_hand_of(&t, card, P0);
            in_yard(&t, theirs, P1);
        }),
    ];
    run_rows(rows);
}
