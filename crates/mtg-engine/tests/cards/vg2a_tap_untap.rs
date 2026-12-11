//! verified-gap-2 (chunk A): activated abilities that tap or untap permanents, with their
//! riders: target restrictions ("another target artifact", "target legendary permanent",
//! "target Forest", "target permanent not named ~", "target creature you don't
//! control"), several or "up to N" targets, groups ("all creatures without flying", "each
//! other Myr you control", "all creatures of the creature type of your choice"), "you
//! may tap or untap", costs of tapping untapped creatures of a kind, untap-this
//! abilities with activation restrictions, "doesn't untap for as long as ~ remains
//! tapped", and becoming a creature. Each row checks what was tapped or untapped and what
//! wasn't (CR 701.26a, 701.26b), the restriction with a decoy, and the cost.

use super::vg2a_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Activates `src`'s ability containing `text` for P0 targeting `target` (untapped);
/// checks `not` wasn't offered and the target got tapped.
fn taps(t: &mut TestGame, src: ObjectId, text: &str, target: ObjectId, not: &[ObjectId]) {
    assert!(!t.obj_now(target).tapped);
    act(t, P0, src, text, &[Entity::Object(target)]).expect("activating");
    offers(t, P0, &[target], not);
    t.resolve_all();
    assert!(t.obj_now(target).tapped, "tapped");
}

/// Like `taps`, untapping a tapped `target`.
fn untaps(t: &mut TestGame, src: ObjectId, text: &str, target: ObjectId, not: &[ObjectId]) {
    t.g.tap(target);
    act(t, P0, src, text, &[Entity::Object(target)]).expect("activating");
    offers(t, P0, &[target], not);
    t.resolve_all();
    assert!(!t.obj_now(target).tapped, "untapped");
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// Taps each of `ids`.
fn tap_all(t: &mut TestGame, ids: &[ObjectId]) {
    for id in ids {
        t.g.tap(*id);
    }
}

#[test]
fn vg2a_tap_target() {
    cr!("602.2", "115.1", "701.26a", "118.3", "601.2f");
    let rows: &[Row] = &[
        ("Marshal of Zhalfir", || {
            // "{W}{U}, {T}: Tap another target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Marshal of Zhalfir");
            pay(&mut t, P0, "WU");
            let w = t.battlefield(P1, "Craw Wurm");
            let l = t.battlefield(P1, "Forest");
            taps(&mut t, s, "tap another", w, &[s, l]);
        }),
        ("Legion Guildmage", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Legion Guildmage");
            pay(&mut t, P0, "2W");
            let b = t.battlefield(P0, "Grizzly Bears");
            taps(&mut t, s, "tap another", b, &[s]);
        }),
        ("Thassa, Deep-Dwelling", || {
            // "{3}{U}: Tap another target creature." (Thassa isn't a creature here)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thassa, Deep-Dwelling");
            pay(&mut t, P0, "3U");
            let w = t.battlefield(P1, "Craw Wurm");
            let a = t.battlefield(P1, "Mind Stone");
            taps(&mut t, s, "tap another", w, &[s, a]);
        }),
        ("Goldmaw Champion", || {
            // "Boast — {1}{W}: Tap target creature. (Activate only if this creature
            // attacked this turn and only once each turn.)"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Goldmaw Champion");
            pay(&mut t, P0, "1W1W");
            let w = t.battlefield(P1, "Craw Wurm");
            let w2 = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "tap target", &[Entity::Object(w)]),
                "not attacked"
            );
            attacking(&mut t, &[s]);
            let a = t.battlefield(P1, "Mind Stone");
            taps(&mut t, s, "tap target", w, &[a]);
            assert!(
                refused(&mut t, P0, s, "tap target", &[Entity::Object(w2)]),
                "once each turn"
            );
        }),
        ("Zhalfirin Decoy", || {
            // "{T}: Tap target creature. Activate only if you had a creature enter the
            // battlefield under your control this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Zhalfirin Decoy");
            let w = t.battlefield(P1, "Craw Wurm");
            t.enter(P1, "Grizzly Bears");
            t.resolve_all();
            assert!(
                refused(&mut t, P0, s, "tap target", &[Entity::Object(w)]),
                "a creature entered under the opponent's control only"
            );
            t.lands(P0, "Forest", 2);
            let b = t.hand(P0, "Grizzly Bears");
            t.cast(P0, b).go();
            t.resolve_all();
            let a = t.battlefield(P1, "Mind Stone");
            taps(&mut t, s, "tap target", w, &[a]);
        }),
        ("Sanctum of Tranquil Light", || {
            // "{5}{W}: Tap target creature. This ability costs {1} less to activate for
            // each Shrine you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sanctum of Tranquil Light");
            t.battlefield(P0, "Honden of Cleansing Fire");
            t.battlefield(P1, "Honden of Infinite Rage");
            let l = pay(&mut t, P0, "3W");
            let w = t.battlefield(P1, "Craw Wurm");
            let a = t.battlefield(P1, "Mind Stone");
            taps(&mut t, s, "tap target", w, &[a]);
            assert!(all_tapped(&t, &l), "{{5}}{{W}} less {{2}}: four lands");
        }),
        ("Raft Security Officer", || {
            // "{2}, {T}: Tap target creature. This ability costs {1} less to activate if it
            // targets a creature with power 3 or less."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Raft Security Officer");
            let l = pay(&mut t, P0, "1");
            let w = t.battlefield(P1, "Craw Wurm");
            assert!(
                refused(&mut t, P0, s, "tap target", &[Entity::Object(w)]),
                "power 6: {{2}}"
            );
            let g = t.battlefield(P1, "Hill Giant");
            let a = t.battlefield(P1, "Mind Stone");
            taps(&mut t, s, "tap target", g, &[a]);
            assert!(all_tapped(&t, &l), "power 3: {{1}}");
        }),
        ("Spawnbinder Mage", || {
            // "Cohort — {T}, Tap an untapped Ally you control: Tap target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spawnbinder Mage");
            let w = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Expedition Envoy");
            assert!(
                refused(&mut t, P0, s, "tap target", &[Entity::Object(w)]),
                "no Ally"
            );
            let a = t.battlefield(P0, "Expedition Envoy");
            let m = t.battlefield(P1, "Mind Stone");
            taps(&mut t, s, "tap target", w, &[m]);
            assert!(tapped(&t, a) && tapped(&t, s));
        }),
        ("Shacklegeist", || {
            // "Tap two untapped Spirits you control: Tap target creature you don't
            // control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shacklegeist");
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "tap target", &[Entity::Object(w)]),
                "one Spirit"
            );
            let sp = t.battlefield(P0, "River Kaijin");
            taps(&mut t, s, "tap target", w, &[mine, s, sp]);
            assert!(tapped(&t, s) && tapped(&t, sp) && !tapped(&t, mine));
        }),
        ("Sinew Dancer", || {
            // "Corrupted — {W}, {T}: Tap target creature. Activate only if an opponent has
            // three or more poison counters."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sinew Dancer");
            pay(&mut t, P0, "W");
            let w = t.battlefield(P1, "Craw Wurm");
            set_poison(&mut t, P1, 2);
            assert!(
                refused(&mut t, P0, s, "only if", &[Entity::Object(w)]),
                "two poison counters"
            );
            set_poison(&mut t, P1, 3);
            let a = t.battlefield(P1, "Mind Stone");
            taps(&mut t, s, "only if", w, &[a]);
        }),
        ("Kelpie Guide", || {
            // "{T}: Tap target permanent. Activate only if you control eight or more lands."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kelpie Guide");
            t.lands(P0, "Island", 7);
            t.lands(P1, "Island", 1);
            let a = t.battlefield(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "eight", &[Entity::Object(a)]),
                "seven lands"
            );
            t.lands(P0, "Island", 1);
            taps(&mut t, s, "eight", a, &[]);
        }),
        ("Nomad Decoy", || {
            // "Threshold — {W}{W}, {T}: Tap two target creatures. Activate only if there
            // are seven or more cards in your graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nomad Decoy");
            pay(&mut t, P0, "WW");
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Grizzly Bears");
            let a = t.battlefield(P1, "Mind Stone");
            fill_yard(&mut t, P0, 6);
            fill_yard(&mut t, P1, 3);
            assert!(refused(&mut t, P0, s, "two target", &[]), "six cards");
            t.graveyard(P0, "Forest");
            t.answer_targets(P0, &[Entity::Object(w), Entity::Object(g)]);
            act(&mut t, P0, s, "two target", &[]).unwrap();
            offers(&t, P0, &[w, g, idle], &[a]);
            t.resolve_all();
            assert!(tapped(&t, w) && tapped(&t, g) && !tapped(&t, idle));
        }),
        ("Wintermoon Mesa", || {
            // "{2}, {T}, Sacrifice ~: Tap two target lands."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wintermoon Mesa");
            pay(&mut t, P0, "2");
            let l1 = t.battlefield(P1, "Forest");
            let l2 = t.battlefield(P1, "Island");
            let c = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[Entity::Object(l1), Entity::Object(l2)]);
            act(&mut t, P0, s, "tap two", &[]).unwrap();
            offers(&t, P0, &[l1, l2], &[c]);
            assert!(!t.on_battlefield(s), "sacrificed");
            t.resolve_all();
            assert!(tapped(&t, l1) && tapped(&t, l2) && !tapped(&t, c));
        }),
        ("Wave Elemental", || {
            // "{U}, {T}, Sacrifice ~: Tap up to three target creatures without flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wave Elemental");
            pay(&mut t, P0, "U");
            let a = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P1, "Grizzly Bears");
            let d = t.battlefield(P1, "Wind Drake");
            let e = t.battlefield(P1, "Savannah Lions");
            t.answer_targets(
                P0,
                &[Entity::Object(a), Entity::Object(b), Entity::Object(c)],
            );
            act(&mut t, P0, s, "tap up to", &[]).unwrap();
            offers(&t, P0, &[a, b, c, e], &[d]);
            t.resolve_all();
            assert!(tapped(&t, a) && tapped(&t, b) && tapped(&t, c));
            assert!(!tapped(&t, d) && !tapped(&t, e));
        }),
        ("Plumes of Peace", || {
            // "Forecast — {W}{U}, Reveal this card from your hand: Tap target creature.
            // (Activate only during your upkeep and only once each turn.)"
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Plumes of Peace");
            pay(&mut t, P0, "WUWU");
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "forecast", &[Entity::Object(w)]),
                "main phase"
            );
            t.set_step(P0, Step::Upkeep);
            let a = t.battlefield(P1, "Mind Stone");
            taps(&mut t, s, "forecast", w, &[a]);
            assert!(t.in_hand(P0, "Plumes of Peace"), "revealed, kept");
            assert!(
                refused(&mut t, P0, s, "forecast", &[Entity::Object(g)]),
                "once each turn"
            );
        }),
        ("Piercing Rays", || {
            // "Forecast — {2}{W}, Reveal this card from your hand: Tap target untapped
            // creature."
            let mut t = TestGame::new(2);
            let s = t.hand(P0, "Piercing Rays");
            pay(&mut t, P0, "2W");
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            t.g.tap(g);
            t.set_step(P0, Step::Upkeep);
            taps(&mut t, s, "forecast", w, &[g]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_untap_target() {
    cr!("602.2", "115.1", "701.26b", "118.3", "602.5d");
    let rows: &[Row] = &[
        ("Manifold Key", || {
            // "{1}, {T}: Untap another target artifact."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Manifold Key");
            pay(&mut t, P0, "1");
            let a = t.battlefield(P0, "Mind Stone");
            let c = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(c);
            untaps(&mut t, s, "untap another", a, &[s, c]);
        }),
        ("Sonic Screwdriver", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sonic Screwdriver");
            pay(&mut t, P0, "1");
            let a = t.battlefield(P1, "Ornithopter");
            untaps(&mut t, s, "untap another", a, &[s]);
        }),
        ("Hope Tender", || {
            // "{1}, {T}: Untap target land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hope Tender");
            pay(&mut t, P0, "1");
            let l = t.battlefield(P1, "Forest");
            let c = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(c);
            untaps(&mut t, s, "untap target land", l, &[c]);
        }),
        ("Deserted Temple", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Deserted Temple");
            pay(&mut t, P0, "1");
            let l = t.battlefield(P1, "Forest");
            let c = t.battlefield(P1, "Grizzly Bears");
            t.g.tap(c);
            untaps(&mut t, s, "untap target land", l, &[c]);
        }),
        ("Minamo, School at Water's Edge", || {
            // "{U}, {T}: Untap target legendary permanent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Minamo, School at Water's Edge");
            pay(&mut t, P0, "U");
            let j = t.battlefield(P0, "Jerrard of the Closed Fist");
            let c = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(c);
            untaps(&mut t, s, "legendary", j, &[c]);
        }),
        ("Arbor Elf", || {
            // "{T}: Untap target Forest."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Arbor Elf");
            let f = t.battlefield(P0, "Forest");
            let i = t.battlefield(P0, "Island");
            t.g.tap(i);
            untaps(&mut t, s, "forest", f, &[i]);
        }),
        ("Rime Tender", || {
            // "{T}: Untap another target snow permanent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rime Tender");
            let sn = t.battlefield(P0, "Snow-Covered Forest");
            let f = t.battlefield(P0, "Forest");
            t.g.tap(f);
            untaps(&mut t, s, "snow", sn, &[f, s]);
        }),
        ("Aphetto Alchemist", || {
            // "{T}: Untap target artifact or creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aphetto Alchemist");
            let a = t.battlefield(P0, "Mind Stone");
            let c = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P0, "Forest");
            t.g.tap(c);
            t.g.tap(l);
            untaps(&mut t, s, "untap target", a, &[l]);
            offers(&t, P0, &[c], &[]);
        }),
        ("Samut, Voice of Dissent", || {
            // "{W}, {T}: Untap another target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Samut, Voice of Dissent");
            pay(&mut t, P0, "W");
            let c = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P0, "Forest");
            t.g.tap(l);
            untaps(&mut t, s, "untap another", c, &[s, l]);
        }),
        ("Saryth, the Viper's Fang", || {
            // "{1}, {T}: Untap another target creature or land you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Saryth, the Viper's Fang");
            let p = pay(&mut t, P0, "1");
            let c = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let a = t.battlefield(P0, "Mind Stone");
            tap_all(&mut t, &[c, theirs, a]);
            act(&mut t, P0, s, "untap another", &[Entity::Object(p[0])]).unwrap();
            offers(&t, P0, &[c, p[0]], &[s, theirs, a]);
            t.resolve_all();
            assert!(!tapped(&t, p[0]));
        }),
        ("Companion of the Trials", || {
            // "{1}{W}: Untap target creature. Activate only if you control a Gideon
            // planeswalker."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Companion of the Trials");
            pay(&mut t, P0, "1W");
            let c = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(c);
            t.battlefield(P1, "Gideon, Martial Paragon");
            assert!(
                refused(&mut t, P0, s, "gideon", &[Entity::Object(c)]),
                "theirs"
            );
            t.battlefield(P0, "Gideon, Martial Paragon");
            let a = t.battlefield(P1, "Mind Stone");
            untaps(&mut t, s, "gideon", c, &[a]);
        }),
        ("Clever Conjurer", || {
            // "Mage Hand — {T}: Untap target permanent not named Clever Conjurer. Activate
            // only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Clever Conjurer");
            let other = t.battlefield(P0, "Clever Conjurer");
            let l = t.battlefield(P0, "Forest");
            t.g.tap(other);
            t.g.tap(l);
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(
                refused(&mut t, P0, s, "untap target", &[Entity::Object(l)]),
                "sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            untaps(&mut t, s, "untap target", l, &[other, s]);
        }),
        ("Clock of Omens", || {
            // "Tap two untapped artifacts you control: Untap target artifact."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Clock of Omens");
            let target = t.battlefield(P1, "Mind Stone");
            let c = t.battlefield(P1, "Grizzly Bears");
            t.g.tap(c);
            let theirs = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "untap target", &[Entity::Object(target)]),
                "one artifact of yours (the Clock itself)"
            );
            let a = t.battlefield(P0, "Ornithopter");
            let b = t.battlefield(P0, "Memnite");
            t.answer_choose(P0, &[Entity::Object(a), Entity::Object(b)]);
            untaps(&mut t, s, "untap target", target, &[c]);
            chose_among(&t, a, &[b, s], &[mine, theirs]);
            assert!(tapped(&t, a) && tapped(&t, b) && !tapped(&t, s));
            assert!(!tapped(&t, theirs) && !tapped(&t, mine));
        }),
        ("Tyvar, Jubilant Brawler", || {
            // "+1: Untap up to one target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tyvar, Jubilant Brawler");
            let c = t.battlefield(P0, "Grizzly Bears");
            let l = t.battlefield(P0, "Forest");
            t.g.tap(l);
            untaps(&mut t, s, "+1:", c, &[l]);
            assert_eq!(t.counters(s, "loyalty"), 4);
        }),
        ("Ioreth of the Healing House", || {
            // "{T}: Untap two other target legendary creatures."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ioreth of the Healing House");
            let j = t.battlefield(P0, "Jerrard of the Closed Fist");
            let k = t.battlefield(P1, "Isamaru, Hound of Konda");
            let c = t.battlefield(P0, "Grizzly Bears");
            let shizo = t.battlefield(P0, "Shizo, Death's Storehouse");
            tap_all(&mut t, &[j, k, c, shizo]);
            t.answer_targets(P0, &[Entity::Object(j), Entity::Object(k)]);
            act(&mut t, P0, s, "two other", &[]).unwrap();
            offers(&t, P0, &[j, k], &[s, c, shizo]);
            t.resolve_all();
            assert!(!tapped(&t, j) && !tapped(&t, k) && tapped(&t, c));
        }),
        ("Nimbleclaw Adept", || {
            // "Bigby's Hand — {T}: Untap two other target permanents. Activate only as a
            // sorcery and only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nimbleclaw Adept");
            let a = t.battlefield(P0, "Forest");
            let b = t.battlefield(P1, "Mind Stone");
            let c = t.battlefield(P0, "Island");
            tap_all(&mut t, &[a, b, c]);
            t.set_step(P0, Step::End);
            assert!(refused(&mut t, P0, s, "two other", &[]), "sorcery");
            t.set_step(P0, Step::PrecombatMain);
            t.answer_targets(P0, &[Entity::Object(a), Entity::Object(b)]);
            act(&mut t, P0, s, "two other", &[]).unwrap();
            offers(&t, P0, &[a, b, c], &[s]);
            t.resolve_all();
            assert!(!tapped(&t, a) && !tapped(&t, b) && tapped(&t, c));
            t.g.untap(s);
            assert!(refused(&mut t, P0, s, "two other", &[]), "once each turn");
        }),
        ("Krosan Restorer", || {
            // "Threshold — {T}: Untap up to three target lands. Activate only if there are
            // seven or more cards in your graveyard."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Krosan Restorer");
            let l: Vec<_> = (0..4).map(|_| t.battlefield(P0, "Forest")).collect();
            tap_all(&mut t, &l);
            fill_yard(&mut t, P0, 6);
            assert!(refused(&mut t, P0, s, "up to three", &[]), "six cards");
            t.graveyard(P0, "Forest");
            let c = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(c);
            t.answer_targets(
                P0,
                &[
                    Entity::Object(l[0]),
                    Entity::Object(l[1]),
                    Entity::Object(l[2]),
                ],
            );
            act(&mut t, P0, s, "up to three", &[]).unwrap();
            offers(&t, P0, &l, &[c]);
            t.resolve_all();
            assert!(!tapped(&t, l[0]) && !tapped(&t, l[1]) && !tapped(&t, l[2]));
            assert!(tapped(&t, l[3]));
        }),
        ("Teferi, Temporal Archmage", || {
            // "−1: Untap up to four target permanents."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Teferi, Temporal Archmage");
            let p: Vec<_> = vec![
                t.battlefield(P0, "Forest"),
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P1, "Mind Stone"),
                t.battlefield(P0, "Island"),
                t.battlefield(P0, "Swamp"),
            ];
            tap_all(&mut t, &p);
            t.answer_targets(
                P0,
                &p[..4]
                    .iter()
                    .map(|x| Entity::Object(*x))
                    .collect::<Vec<_>>(),
            );
            act(&mut t, P0, s, "untap up to four", &[]).unwrap();
            t.resolve_all();
            assert!(p[..4].iter().all(|x| !tapped(&t, *x)));
            assert!(tapped(&t, p[4]));
            assert_eq!(t.counters(s, "loyalty"), 4);
        }),
        ("Nissa, Worldwaker", || {
            // "+1: Untap up to four target Forests."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nissa, Worldwaker");
            let f: Vec<_> = (0..4).map(|_| t.battlefield(P0, "Forest")).collect();
            let i = t.battlefield(P0, "Island");
            tap_all(&mut t, &f);
            t.g.tap(i);
            t.answer_targets(
                P0,
                &f.iter().map(|x| Entity::Object(*x)).collect::<Vec<_>>(),
            );
            act(&mut t, P0, s, "untap up to four", &[]).unwrap();
            offers(&t, P0, &f, &[i]);
            t.resolve_all();
            assert!(f.iter().all(|x| !tapped(&t, *x)) && tapped(&t, i));
            assert_eq!(t.counters(s, "loyalty"), 4);
        }),
        ("Silvanus's Invoker", || {
            // "Conjure Elemental — {8}: Untap target land you control. It becomes an 8/8
            // Elemental creature with trample and haste until end of turn. It's still a
            // land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Silvanus's Invoker");
            let p = pay(&mut t, P0, "8");
            let theirs = t.battlefield(P1, "Forest");
            act(&mut t, P0, s, "untap target land", &[Entity::Object(p[0])]).unwrap();
            offers(&t, P0, &[p[0]], &[theirs]);
            t.resolve_all();
            let l = p[0];
            assert!(!tapped(&t, l));
            assert!(t.obj_now(l).is_creature() && t.obj_now(l).chars.has_subtype("Elemental"));
            assert!(
                t.obj_now(l).is(mtg_engine::types::CardType::Land),
                "still a land"
            );
            assert_eq!(t.pt(l), (8, 8));
            assert!(has_all(&t, l, &[K::Trample, K::Haste]));
            next_turn(&mut t);
            assert!(!t.obj_now(l).is_creature());
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_tap_or_untap_and_groups() {
    cr!("602.2", "115.1", "701.26a", "701.26b", "205.3m");
    let rows: &[Row] = &[
        ("Thassa's Ire", || {
            // "{3}{U}: You may tap or untap target creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Thassa's Ire");
            pay(&mut t, P0, "3U3U");
            let w = t.battlefield(P1, "Craw Wurm");
            let l = t.battlefield(P1, "Forest");
            option(&mut t, P0, 0);
            taps(&mut t, s, "tap or untap", w, &[l]);
            option(&mut t, P0, 1);
            act(&mut t, P0, s, "tap or untap", &[Entity::Object(w)]).unwrap();
            t.resolve_all();
            assert!(!tapped(&t, w), "then untapped");
        }),
        ("Janjeet Sentry", || {
            // "{T}, Pay {E}{E}: You may tap or untap target artifact or creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Janjeet Sentry");
            let a = t.battlefield(P1, "Mind Stone");
            let l = t.battlefield(P1, "Forest");
            set_energy(&mut t, P0, 1);
            assert!(
                refused(&mut t, P0, s, "tap or untap", &[Entity::Object(a)]),
                "one energy"
            );
            set_energy(&mut t, P0, 2);
            option(&mut t, P0, 0);
            taps(&mut t, s, "tap or untap", a, &[l]);
            assert_eq!(energy(&t, P0), 0);
        }),
        ("Fatestitcher", || {
            // "{T}: You may tap or untap another target permanent."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fatestitcher");
            let l = t.battlefield(P0, "Forest");
            t.g.tap(l);
            option(&mut t, P0, 1);
            untaps(&mut t, s, "tap or untap", l, &[s]);
        }),
        ("Rimewind Taskmage", || {
            // "{1}, {T}: You may tap or untap target permanent. Activate only if you control
            // four or more snow permanents."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rimewind Taskmage");
            for _ in 0..3 {
                t.battlefield(P0, "Snow-Covered Island");
            }
            t.battlefield(P1, "Snow-Covered Island");
            let w = t.battlefield(P1, "Craw Wurm");
            assert!(
                refused(&mut t, P0, s, "tap or untap", &[Entity::Object(w)]),
                "three of yours"
            );
            t.battlefield(P0, "Snow-Covered Forest");
            option(&mut t, P0, 0);
            taps(&mut t, s, "tap or untap", w, &[]);
        }),
        ("Aboshan, Cephalid Emperor", || {
            // "{U}{U}{U}: Tap all creatures without flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aboshan, Cephalid Emperor");
            pay(&mut t, P0, "UUU");
            let w = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P0, "Grizzly Bears");
            let d = t.battlefield(P1, "Wind Drake");
            let a = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "tap all", &[]).unwrap();
            t.resolve_all();
            assert!(tapped(&t, w) && tapped(&t, b) && tapped(&t, s));
            assert!(!tapped(&t, d) && !tapped(&t, a));
        }),
        ("Dawnglare Invoker", || {
            // "{8}: Tap all creatures target player controls."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dawnglare Invoker");
            pay(&mut t, P0, "8");
            let w = t.battlefield(P1, "Craw Wurm");
            let d = t.battlefield(P1, "Wind Drake");
            let a = t.battlefield(P1, "Mind Stone");
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "tap all", &[Entity::Player(P1)]).unwrap();
            t.resolve_all();
            assert!(tapped(&t, w) && tapped(&t, d));
            assert!(!tapped(&t, a) && !tapped(&t, b) && !tapped(&t, s));
        }),
        ("Myr Galvanizer", || {
            // "{1}, {T}: Untap each other Myr you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myr Galvanizer");
            pay(&mut t, P0, "1");
            let m = t.battlefield(P0, "Omega Myr");
            let theirs = t.battlefield(P1, "Omega Myr");
            let b = t.battlefield(P0, "Grizzly Bears");
            tap_all(&mut t, &[m, theirs, b]);
            act(&mut t, P0, s, "untap each", &[]).unwrap();
            t.resolve_all();
            assert!(!tapped(&t, m));
            assert!(tapped(&t, theirs) && tapped(&t, b) && tapped(&t, s));
        }),
        ("Riptide Chronologist", || {
            // "{U}, Sacrifice ~: Untap all creatures of the creature type of your choice."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Riptide Chronologist");
            pay(&mut t, P0, "U");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Kalonian Tusker");
            let g = t.battlefield(P0, "Hill Giant");
            let their_bear = t.battlefield(P1, "Grizzly Bears");
            tap_all(&mut t, &[b, theirs, g, their_bear]);
            let types = &mtg_engine::types::subtype_lists().creature;
            let bear = types.iter().position(|x| x == "Bear").unwrap();
            option(&mut t, P0, bear);
            act(&mut t, P0, s, "untap all", &[]).unwrap();
            t.resolve_all();
            assert!(
                !tapped(&t, b) && !tapped(&t, their_bear),
                "the Bears, anyone's"
            );
            assert!(tapped(&t, theirs) && tapped(&t, g));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_untap_this_and_become_creature() {
    cr!("602.2", "602.5", "701.26b", "118.3", "301.7b");
    let rows: &[Row] = &[
        ("Locust Swarm", || {
            // "{G}: Untap ~. Activate only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Locust Swarm");
            pay(&mut t, P0, "GG");
            t.g.tap(s);
            act(&mut t, P0, s, "untap", &[]).unwrap();
            t.resolve_all();
            assert!(!tapped(&t, s));
            t.g.tap(s);
            assert!(refused(&mut t, P0, s, "untap", &[]), "once each turn");
        }),
        ("Chained Brute", || {
            // "{1}, Sacrifice another creature: Untap ~. Activate only during your turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chained Brute");
            pay(&mut t, P0, "1");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(s);
            t.set_step(P1, Step::PrecombatMain);
            assert!(refused(&mut t, P0, s, "untap", &[]), "your turn");
            t.set_step(P0, Step::PrecombatMain);
            act(&mut t, P0, s, "untap", &[]).unwrap();
            assert!(!t.on_battlefield(b));
            t.resolve_all();
            assert!(!tapped(&t, s));
        }),
        ("Colossus of Sardia", || {
            // "{9}: Untap ~. Activate only during your upkeep."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Colossus of Sardia");
            pay(&mut t, P0, "9");
            t.g.tap(s);
            assert!(refused(&mut t, P0, s, "untap", &[]), "main phase");
            t.set_step(P1, Step::Upkeep);
            assert!(
                refused(&mut t, P0, s, "untap", &[]),
                "the opponent's upkeep"
            );
            t.set_step(P0, Step::Upkeep);
            act(&mut t, P0, s, "untap", &[]).unwrap();
            t.resolve_all();
            assert!(!tapped(&t, s));
        }),
        ("Honor-Worn Shaku", || {
            // "Tap an untapped legendary permanent you control: Untap ~."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Honor-Worn Shaku");
            t.g.tap(s);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Jerrard of the Closed Fist");
            assert!(refused(&mut t, P0, s, "untap", &[]), "no legend of yours");
            let j = t.battlefield(P0, "Shizo, Death's Storehouse");
            act(&mut t, P0, s, "untap", &[]).unwrap();
            assert!(tapped(&t, j), "tapped the legendary land");
            t.resolve_all();
            assert!(!tapped(&t, s));
        }),
        ("Altar Golem", || {
            // "Tap five untapped creatures you control: Untap ~."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Altar Golem");
            t.g.tap(s);
            let c: Vec<_> = (0..4).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Bitter Reunion");
            assert!(
                refused(&mut t, P0, s, "untap", &[]),
                "four creatures of yours (an enchantment won't do)"
            );
            let c5 = t.battlefield(P0, "Savannah Lions");
            act(&mut t, P0, s, "untap", &[]).unwrap();
            assert!(c.iter().all(|x| tapped(&t, *x)) && tapped(&t, c5));
            t.resolve_all();
            assert!(!tapped(&t, s));
        }),
        ("Benthicore", || {
            // "Tap two untapped Merfolk you control: Untap ~. It gains shroud until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Benthicore");
            t.g.tap(s);
            let m1 = t.battlefield(P0, "Sworn Guardian");
            t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "untap", &[]), "one Merfolk");
            let m2 = t.battlefield(P0, "Triton Shorethief");
            act(&mut t, P0, s, "untap", &[]).unwrap();
            assert!(tapped(&t, m1) && tapped(&t, m2));
            t.resolve_all();
            assert!(!tapped(&t, s) && t.obj_now(s).has_keyword(K::Shroud));
            next_turn(&mut t);
            assert!(!t.obj_now(s).has_keyword(K::Shroud));
        }),
        ("Second Wind", || {
            // "{T}: Tap enchanted creature. / {T}: Untap enchanted creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Second Wind");
            let c = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            attach(&mut t, s, c);
            tap_all(&mut t, &[c, other]);
            act(&mut t, P0, s, "untap enchanted", &[]).unwrap();
            assert!(tapped(&t, s));
            t.resolve_all();
            assert!(!tapped(&t, c) && tapped(&t, other));
        }),
        ("Aura of Dominion", || {
            // "{1}, Tap an untapped creature you control: Untap enchanted creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aura of Dominion");
            pay(&mut t, P0, "1");
            let c = t.battlefield(P1, "Craw Wurm");
            attach(&mut t, s, c);
            t.g.tap(c);
            t.battlefield(P1, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "untap", &[]), "no creature of yours");
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "untap", &[]).unwrap();
            assert!(tapped(&t, b));
            t.resolve_all();
            assert!(!tapped(&t, c));
        }),
        ("Honeymoon Hearse", || {
            // "Tap two untapped creatures you control: This Vehicle becomes an artifact
            // creature until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Honeymoon Hearse");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "artifact creature", &[]),
                "one creature"
            );
            let b2 = t.battlefield(P0, "Savannah Lions");
            assert!(!t.obj_now(s).is_creature());
            act(&mut t, P0, s, "artifact creature", &[]).unwrap();
            assert!(tapped(&t, b) && tapped(&t, b2));
            t.resolve_all();
            assert!(t.obj_now(s).is_creature());
            assert_eq!(t.pt(s), (5, 5));
            next_turn(&mut t);
            assert!(!t.obj_now(s).is_creature());
        }),
        ("Spring-Loaded Sawblades // Bladewheel Chariot", || {
            // Back face: "Tap two other untapped artifacts you control: This Vehicle
            // becomes an artifact creature until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spring-Loaded Sawblades");
            assert!(mtg_engine::dfc::transform(&mut t.g, s));
            t.g.recompute();
            assert_eq!(t.obj_now(s).chars.name, "Bladewheel Chariot");
            let a = t.battlefield(P0, "Mind Stone");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Mind Stone");
            assert!(
                refused(&mut t, P0, s, "two other", &[]),
                "one other artifact of yours"
            );
            let a2 = t.battlefield(P0, "Sol Ring");
            act(&mut t, P0, s, "two other", &[]).unwrap();
            assert!(tapped(&t, a) && tapped(&t, a2) && !tapped(&t, s));
            t.resolve_all();
            assert!(t.obj_now(s).is_creature());
            assert_eq!(t.pt(s), (5, 5));
        }),
        ("Purple Pentapus", || {
            // "{2}{B}, Tap an untapped creature you control: Return this card from your
            // graveyard to the battlefield tapped."
            let mut t = TestGame::new(2);
            let s = t.graveyard(P0, "Purple Pentapus");
            pay(&mut t, P0, "2B");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Bitter Reunion");
            assert!(
                refused(&mut t, P0, s, "return", &[]),
                "no creature of yours"
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "return", &[]).unwrap();
            assert!(tapped(&t, b));
            t.resolve_all();
            let p = t.named_on_battlefield("Purple Pentapus");
            assert_eq!(p.len(), 1);
            assert!(tapped(&t, p[0]), "tapped");
        }),
        ("Gravespawn Sovereign", || {
            // "Tap five untapped Zombies you control: Put target creature card from a
            // graveyard onto the battlefield under your control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gravespawn Sovereign");
            let b = t.battlefield(P0, "Grizzly Bears");
            let mut z: Vec<_> = (0..3)
                .map(|_| t.battlefield(P0, "Walking Corpse"))
                .collect();
            t.battlefield(P1, "Walking Corpse");
            let w = t.graveyard(P1, "Craw Wurm");
            let bolt = t.graveyard(P1, "Lightning Bolt");
            assert!(
                refused(&mut t, P0, s, "onto the battlefield", &[Entity::Object(w)]),
                "four Zombies of yours (the Sovereign is one)"
            );
            z.push(t.battlefield(P0, "Walking Corpse"));
            act(&mut t, P0, s, "onto the battlefield", &[Entity::Object(w)]).unwrap();
            offers(&t, P0, &[w], &[bolt]);
            assert!(z.iter().all(|x| tapped(&t, *x)) && tapped(&t, s) && !tapped(&t, b));
            t.resolve_all();
            let c = t.named_on_battlefield("Craw Wurm");
            assert_eq!(c.len(), 1);
            assert_eq!(t.obj_now(c[0]).controller, P0, "under your control");
        }),
        ("Halo Fountain", || {
            // "{W}{W}{W}{W}{W}, {T}, Untap fifteen tapped creatures you control: You win the
            // game."
            ruling!(
                "Halo Fountain",
                "Untapping creatures is part of the cost of all of Halo Fountain's abilities."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Halo Fountain");
            pay(&mut t, P0, "WWWWW");
            let c: Vec<_> = (0..15)
                .map(|_| t.battlefield(P0, "Grizzly Bears"))
                .collect();
            tap_all(&mut t, &c[..14]);
            assert!(
                refused(&mut t, P0, s, "win", &[]),
                "fourteen tapped creatures"
            );
            t.g.tap(c[14]);
            act(&mut t, P0, s, "win", &[]).unwrap();
            assert!(c.iter().all(|x| !tapped(&t, *x)), "untapped as the cost");
            t.resolve_all();
            assert!(t.has_lost(P1) && !t.has_lost(P0), "you win");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_tap_and_lock() {
    cr!("602.2", "701.26a", "611.2b", "502.3");
    let rows: &[Row] = &[
        ("Sand Squid", || {
            // "{T}: Tap target creature. That creature doesn't untap during its
            // controller's untap step for as long as ~ remains tapped."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sand Squid");
            let w = t.battlefield(P1, "Craw Wurm");
            let l = t.battlefield(P1, "Forest");
            taps(&mut t, s, "tap target", w, &[l]);
            t.advance_to(P1, Step::Upkeep);
            assert!(tapped(&t, w), "didn't untap: the Squid is still tapped");
            t.g.untap(s);
            t.advance_to(P1, Step::Draw);
            t.advance_to(P1, Step::Upkeep);
            assert!(!tapped(&t, w), "untaps once the Squid is untapped");
        }),
        ("Amber Prison", || {
            // "{4}, {T}: Tap target artifact, creature, or land. That permanent doesn't
            // untap during its controller's untap step for as long as ~ remains tapped."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Amber Prison");
            pay(&mut t, P0, "4");
            let l = t.battlefield(P1, "Forest");
            let e = t.battlefield(P1, "Bitter Reunion");
            act(&mut t, P0, s, "tap target", &[Entity::Object(l)]).unwrap();
            offers(&t, P0, &[l], &[e]);
            t.resolve_all();
            assert!(tapped(&t, l));
            t.advance_to(P1, Step::Upkeep);
            assert!(tapped(&t, l), "locked");
        }),
    ];
    run_rows(rows);
}

/// P0 owns Tomb of Annihilation outside the game (the dungeon to venture into).
fn with_tomb() -> TestGame {
    let mut t = TestGame::new(2);
    t.custom(
        P0,
        (*card("Tomb of Annihilation")).clone(),
        mtg_engine::object::Zone::Outside(P0),
    );
    t
}

/// P0's venture marker: the dungeon's name and the room.
fn marker(t: &TestGame) -> Option<(String, usize)> {
    mtg_engine::dungeons::marker(&t.g, P0).map(|(d, r)| (t.obj_now(d).chars.name.to_string(), r))
}

#[test]
fn vg2a_tap_a_creature_to_venture() {
    cr!("602.2", "602.5d", "701.49a", "118.3");
    let rows: &[Row] = &[
        ("Dungeon Descent", || {
            // "{4}, {T}, Tap an untapped legendary creature you control: Venture into the
            // dungeon. Activate only as a sorcery."
            let mut t = with_tomb();
            let s = t.battlefield(P0, "Dungeon Descent");
            pay(&mut t, P0, "4");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Jerrard of the Closed Fist");
            assert!(
                refused(&mut t, P0, s, "venture", &[]),
                "no legendary creature of yours"
            );
            let j = t.battlefield(P0, "Jerrard of the Closed Fist");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(refused(&mut t, P0, s, "venture", &[]), "sorcery");
            t.set_step(P0, Step::PrecombatMain);
            option(&mut t, P0, 0);
            act(&mut t, P0, s, "venture", &[]).unwrap();
            assert!(tapped(&t, j) && tapped(&t, s) && !tapped(&t, b));
            t.resolve_all();
            assert_eq!(marker(&t), Some(("Tomb of Annihilation".to_string(), 0)));
            assert_eq!((t.life(P0), t.life(P1)), (19, 19), "Trapped Entry");
        }),
        ("Ranger's Hawk", || {
            // "{3}, {T}, Tap another untapped creature you control: Venture into the
            // dungeon. Activate only as a sorcery."
            let mut t = with_tomb();
            let s = t.battlefield(P0, "Ranger's Hawk");
            pay(&mut t, P0, "3");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Bitter Reunion");
            assert!(
                refused(&mut t, P0, s, "venture", &[]),
                "no other creature of yours (an enchantment won't do)"
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(refused(&mut t, P0, s, "venture", &[]), "sorcery");
            t.set_step(P0, Step::PrecombatMain);
            option(&mut t, P0, 0);
            act(&mut t, P0, s, "venture", &[]).unwrap();
            assert!(tapped(&t, b) && tapped(&t, s));
            t.resolve_all();
            assert_eq!(marker(&t), Some(("Tomb of Annihilation".to_string(), 0)));
            assert_eq!(t.life(P1), 19);
        }),
    ];
    run_rows(rows);
}
