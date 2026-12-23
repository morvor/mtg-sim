//! Structure-coverage tests (item `verified-gap-4`): abilities that put +1/+1 counters or
//! trigger on them, and trigger on a player drawing, discarding, gaining life, sacrificing,
//! scrying, surveilling or rolling dice, on day and night, on counters being put on a
//! creature, or on damage to a player. Each alone keeps a round-trip card from being verified.

use super::vg4g_common::*;

#[test]
fn counters_when_a_player_draws_discards_or_gains_life() {
    cr!("603.2", "122.1a");
    cases(&[
        // "Menace"
        // "Whenever an opponent draws their second card each turn, put a +1/+1 counter on
        // Black Widow and you draw a card."
        ("Black Widow, Agile Avenger", |t, n| {
            cr!("121.1", "121.2");
            *t = TestGame::new(3);
            let b = t.battlefield(P0, n);
            let now = |t: &TestGame, b| (n1(t, b), t.hand_size(P0));
            draws_n(t, P1, 1, 0);
            draws_n(t, P2, 1, 0);
            draws_n(t, P1, 1, 1);
            assert_eq!(now(t, b), (1, 1), "P1's second card; you draw one");
            draws_n(t, P1, 1, 0);
            // Your own second card.
            draws_n(t, P0, 1, 0);
            draws_n(t, P2, 1, 1);
            assert_eq!(now(t, b), (2, 3), "P2's second card");
            // Each turn: P1's draw step gave them their first card.
            next_main(t, P1);
            assert_eq!(now(t, b), (2, 3));
            draws_n(t, P1, 1, 1);
            draws_n(t, P2, 3, 1);
            assert_eq!(now(t, b), (4, 5));
        }),
        // "Menace"
        // "Whenever you draw your second card each turn, put a +1/+1 counter on target
        // creature."
        ("Roxxon Brutes", |t, n| {
            cr!("115.1d", "121.1", "121.2");
            let r = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            draws_n(t, P1, 2, 0);
            draws_n(t, P0, 1, 0);
            aim(t, theirs);
            draws_n(t, P0, 1, 1);
            offers(t, &[obj(r), obj(b), obj(theirs)], &[obj(ring), pl(P1)]);
            assert_eq!(ns(t, [theirs, r, b]), [1, 0, 0]);
            draws_n(t, P0, 1, 0);
            next_main(t, P0);
            aim(t, b);
            draws_n(t, P0, 1, 1);
            assert_eq!(
                ns(t, [theirs, r, b]),
                [1, 0, 1],
                "after the draw step's card"
            );
        }),
        // "Reach"
        // "Whenever you discard a card, put a +1/+1 counter on target Spider you control."
        ("Lady Spider, Maybelle Reilly", |t, n| {
            cr!("115.1d", "603.2c", "701.9a");
            let l = t.battlefield(P0, n);
            let s = t.battlefield(P0, "Sporecap Spider");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Sporecap Spider");
            let x = t.hand(P1, "Forest");
            t.g.discard(P1, x, None);
            stacked(t, 0, "an opponent discarded");
            t.g.mill(P0, 1);
            stacked(t, 0, "a card was milled");
            let x = t.hand(P0, "Forest");
            aim(t, s);
            t.g.discard(P0, x, None);
            stacked(t, 1, "you discarded");
            t.resolve_all();
            offers(t, &[obj(l), obj(s)], &[obj(b), obj(theirs)]);
            assert_eq!(ns(t, [l, s, b, theirs]), [0, 1, 0, 0]);
            // Two cards at the same time: two triggers.
            let x = ["Forest", "Island"].map(|c| (P0, t.hand(P0, c)));
            aim(t, l);
            aim(t, l);
            t.g.discard_together(&x, None);
            stacked(t, 2, "you discarded two cards");
            t.resolve_all();
            assert_eq!(ns(t, [l, s]), [2, 1]);
        }),
        // "Flying"
        // "Whenever you gain life, put a +1/+1 counter on target creature you control. It
        // gains indestructible until end of turn."
        ("Spider-Man, Peter Parker", |t, n| {
            cr!("115.1d", "119.9", "611.2a", "702.12b");
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            t.g.gain_life(P1, 3);
            stacked(t, 0, "an opponent gained life");
            t.g.lose_life(P0, 1);
            stacked(t, 0, "you lost life");
            aim(t, b);
            t.g.gain_life(P0, 3);
            stacked(t, 1, "once for 3 life");
            t.resolve_all();
            offers(t, &[obj(s), obj(b)], &[obj(theirs), obj(ring)]);
            assert_eq!(ns(t, [b, s]), [1, 0]);
            assert!(kw(t, b, K::Indestructible) && !kw(t, s, K::Indestructible));
            casts(t, P0, "Murder", &[obj(b)], 0);
            assert!(t.on_battlefield(b));
            next_turn(t);
            assert!(!kw(t, b, K::Indestructible), "until end of turn");
            dying(t, b, 0);
        }),
    ]);
}

#[test]
fn counters_when_you_sacrifice_something() {
    cr!("603.2", "603.10a", "701.21a", "122.1a");
    cases(&[
        // "Whenever you sacrifice a Clue or Food, put a +1/+1 counter on another target
        // creature you control."
        ("Jenny Flint", |t, n| {
            cr!("111.10b", "111.10f", "115.1d");
            let j = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            let b2 = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let made = |t: &mut TestGame, p, spell: &str| {
                let before = all_tokens(t, p);
                let x = t.battlefield(P1, "Memnite");
                let tg = [obj(x)];
                let tg: &[Entity] = if spell == "Savor" { &tg } else { &[] };
                casts(t, p, spell, tg, 0);
                let v = all_tokens(t, p);
                assert_eq!(v.len(), before.len() + 1);
                *v.last().unwrap()
            };
            // Not yours; not sacrificed; neither a Clue nor a Food.
            let c = made(t, P1, "Deduce");
            sacs(t, P1, c, 0);
            let c = made(t, P0, "Deduce");
            dying(t, c, 0);
            let c = made(t, P0, "Pirate's Prize");
            sacs(t, P0, c, 0);
            // A Clue's own ability: "{2}, Sacrifice this token: Draw a card."
            let c = made(t, P0, "Deduce");
            t.lands(P0, "Wastes", 2);
            aim(t, b);
            act(t, P0, c, "draw a card", &[]).unwrap();
            stacked(t, 2, "the Clue's ability, and this one");
            offers(t, &[obj(b), obj(b2)], &[obj(j), obj(theirs), obj(ring)]);
            t.resolve_all();
            assert_eq!(ns(t, [b, b2, j]), [1, 0, 0]);
            let f = made(t, P0, "Savor");
            assert!(t.obj(f).chars.has_subtype("Food"));
            aim(t, b);
            sacs(t, P0, f, 1);
            assert_eq!(ns(t, [b, j]), [2, 0], "a Food");
        }),
        // "Whenever you sacrifice an artifact, put a +1/+1 counter on this creature and you
        // gain 1 life."
        ("Moonstone Eulogist", |t, n| {
            cr!("119.3");
            let m = t.battlefield(P0, n);
            let x = t.battlefield(P0, "Grizzly Bears");
            sacs(t, P0, x, 0);
            let x = t.battlefield(P1, "Bonesplitter");
            sacs(t, P1, x, 0);
            let x = t.battlefield(P0, "Bonesplitter");
            dying(t, x, 0);
            assert_eq!((n1(t, m), lives(t)), (0, vec![20, 20]));
            let x = t.battlefield(P0, "Bonesplitter");
            sacs(t, P0, x, 1);
            assert_eq!((n1(t, m), lives(t)), (1, vec![21, 20]));
            let x = t.battlefield(P0, "Memnite");
            sacs(t, P0, x, 1);
            assert_eq!((n1(t, m), lives(t)), (2, vec![22, 20]));
        }),
        // "When you cast this spell, create two 0/1 colorless Eldrazi Spawn creature tokens
        // with "Sacrifice this token: Add {C}.""
        // "Whenever you sacrifice another Eldrazi, put a +1/+1 counter on this creature."
        ("Writhing Chrysalis", |t, n| {
            ruling!(
                "Writhing Chrysalis",
                "Writhing Chrysalis's second ability will resolve before Writhing Chrysalis does."
            );
            let s = cast_n(t, P0, n, &[], 1);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "the tokens are created first");
            let toks = assert_tokens(t, P0, 2, "Eldrazi", Some((0, 1)), &[], CardType::Creature);
            t.resolve_all();
            let c = t.g.current(s);
            assert!(t.on_battlefield(c));
            let x = t.battlefield(P0, "Grizzly Bears");
            sacs(t, P0, x, 0);
            let x = t.battlefield(P1, "Kozilek's Channeler");
            sacs(t, P1, x, 0);
            let x = t.battlefield(P0, "Kozilek's Channeler");
            dying(t, x, 0);
            sac_for_c(t, toks[0]);
            stacked(t, 1, "a Spawn was sacrificed");
            t.resolve_all();
            assert_eq!(n1(t, c), 1);
            let x = t.battlefield(P0, "Kozilek's Channeler");
            sacs(t, P0, x, 1);
            assert_eq!(n1(t, c), 2);
            sacs(t, P0, c, 0);
        }),
    ]);
}

#[test]
fn counters_when_you_scry_surveil_or_roll_dice() {
    cr!("603.2", "122.1a");
    cases(&[
        // "Flying"
        // "Whenever you scry or surveil, put a +1/+1 counter on each creature you control."
        ("Denzilore Fatehold", |t, n| {
            cr!("701.22b", "701.22d", "701.25c", "701.25d");
            let d = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            scry(&mut t.g, P1, 1);
            stacked(t, 0, "an opponent scryed");
            surveil(&mut t.g, P1, 1);
            stacked(t, 0, "an opponent surveilled");
            scry(&mut t.g, P0, 0);
            surveil(&mut t.g, P0, 0);
            stacked(t, 0, "scry 0 and surveil 0 are no events");
            scry(&mut t.g, P0, 2);
            stacked(t, 1, "you scryed 2");
            t.resolve_all();
            assert_eq!(ns(t, [d, b, theirs]), [1, 1, 0]);
            surveil(&mut t.g, P0, 1);
            stacked(t, 1, "you surveilled");
            t.resolve_all();
            assert_eq!(ns(t, [d, b, theirs, ring]), [2, 2, 0, 0]);
        }),
        // "Whenever you scry or surveil, you may pay {2}. If you do, put a +1/+1 counter on
        // Proft and draw a card. (Draw after you scry or surveil.)"
        ("Proft, Consulting Detective", |t, n| {
            cr!("118.12", "121.1", "701.22a", "701.25a");
            let p = t.battlefield(P0, n);
            t.lands(P0, "Wastes", 4);
            scry(&mut t.g, P1, 1);
            stacked(t, 0, "an opponent scryed");
            surveil(&mut t.g, P1, 1);
            stacked(t, 0, "an opponent surveilled");
            let under = t.library_top(P0, "Forest");
            let top = t.library_top(P0, "Island");
            scry_away(t, &[top]);
            t.answer_yes(P0, true);
            scry(&mut t.g, P0, 1);
            stacked(t, 1, "you scryed");
            t.resolve_all();
            assert_eq!((n1(t, p), untapped(t, P0, "Wastes")), (1, 2));
            assert_eq!(t.zone(under), Zone::Hand(P0), "after the scry");
            assert_eq!((t.zone(top), t.hand_size(P0)), (Zone::Library(P0), 1));
            t.answer_yes(P0, false);
            surveil(&mut t.g, P0, 1);
            stacked(t, 1, "you surveilled");
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 2);
            assert_eq!((n1(t, p), untapped(t, P0, "Wastes")), (1, 2), "declined");
            assert_eq!(t.hand_size(P0), 1);
            t.answer_yes(P0, true);
            surveil(&mut t.g, P0, 1);
            t.resolve_all();
            assert_eq!((n1(t, p), t.hand_size(P0)), (2, 2));
            assert_eq!(t.hand_size(P1), 0, "you draw");
        }),
        // "If you would roll one or more dice, instead roll that many dice plus one and ignore
        // the lowest roll."
        // "Whenever you roll one or more dice, put a +1/+1 counter on Wyll."
        ("Wyll, Blade of Frontiers", |t, n| {
            cr!("706.1", "706.6", "603.2c");
            let w = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            roll(t, P1, 6, &[3]);
            assert_eq!(n1(t, w), 0, "an opponent rolled");
            roll(t, P0, 6, &[3]);
            assert_eq!(n1(t, w), 1);
            roll(t, P0, 6, &[1, 2, 5]);
            assert_eq!(ns(t, [w, b]), [2, 0], "once for several dice");
            // Recruitment Drive: "Roll a d20. 1—9 | Create two 1/1 white Soldier creature
            // tokens. 10—19 | Create two 2/2 white Knight creature tokens. ..." One more die,
            // and the lowest roll is ignored.
            next_main(t, P0);
            t.g.dice.loaded.extend([15, 4]);
            cast_resolve(t, P0, "Recruitment Drive", &[]);
            assert!(t.g.dice.loaded.is_empty(), "two dice");
            let knights: Vec<_> = all_tokens(t, P0).iter().map(|k| t.pt(*k)).collect();
            assert_eq!(knights, [(2, 2), (2, 2)], "the 15 only");
            assert_eq!(n1(t, w), 3);
        }),
    ]);
}

#[test]
fn counters_when_day_becomes_night_or_night_becomes_day() {
    cr!("603.2", "732.1a", "732.2a", "732.2b", "122.1a");
    cases(&[
        // "Trample, haste"
        // "If it's neither day nor night, it becomes day as this creature enters."
        // "Whenever day becomes night or night becomes day, put a +1/+1 counter on target
        // creature you control."
        ("Sunrise Cavalier", |t, n| {
            cr!("115.1d");
            ruling!(
                "Sunrise Cavalier",
                "It does not trigger when the game becomes day or night for the first time."
            );
            ruling!("Sunrise Cavalier", "If it is day, and the active player of the previous turn cast no spells during their turn, it becomes night.");
            ruling!("Sunrise Cavalier", "If it is night, and the active player of the previous turn cast two or more spells during their turn, it becomes day.");
            let c = enters(t, P0, n, 0);
            assert_eq!(t.g.day, Some(true));
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            aim(t, b);
            trigger_at(t, P1, Step::Upkeep, 1);
            assert_eq!(t.g.day, Some(false), "P0 cast no spells");
            offers(t, &[obj(b), obj(c)], &[obj(theirs), obj(ring)]);
            t.resolve_all();
            assert_eq!(ns(t, [b, c, theirs]), [1, 0, 0]);
            // One spell: still night.
            t.advance_to(P1, Step::PrecombatMain);
            casts(t, P1, "Memnite", &[], 0);
            trigger_at(t, P0, Step::Upkeep, 0);
            t.advance_to(P0, Step::PrecombatMain);
            casts(t, P0, "Memnite", &[], 0);
            casts(t, P0, "Memnite", &[], 0);
            aim(t, c);
            trigger_at(t, P1, Step::Upkeep, 1);
            assert_eq!(t.g.day, Some(true));
            t.resolve_all();
            assert_eq!(ns(t, [b, c, theirs]), [1, 1, 0]);
        }),
        // "If it's neither day nor night, it becomes day as Vadrik enters."
        // "Whenever day becomes night or night becomes day, put a +1/+1 counter on Vadrik."
        ("Vadrik, Astral Archmage", |t, n| {
            ruling!(
                "Vadrik, Astral Archmage",
                "it only triggers if it was already either day/night and becomes the other."
            );
            let v = enters(t, P0, n, 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(t.g.day, Some(true));
            casts(t, P0, "Memnite", &[], 0);
            trigger_at(t, P1, Step::Upkeep, 0);
            assert_eq!(t.g.day, Some(true), "P0 cast a spell");
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve_all();
            assert_eq!((n1(t, v), t.g.day), (1, Some(false)));
            t.advance_to(P0, Step::PrecombatMain);
            casts(t, P0, "Memnite", &[], 0);
            casts(t, P0, "Memnite", &[], 0);
            trigger_at(t, P1, Step::Upkeep, 1);
            t.resolve_all();
            assert_eq!((n1(t, v), t.g.day), (2, Some(true)));
            assert_eq!(n1(t, b), 0);
        }),
    ]);
}

#[test]
fn abilities_that_trigger_on_counters_and_cards() {
    cr!("603.2", "603.2c", "122.6");
    cases(&[
        // "Whenever one or more +1/+1 counters are put on a creature you control, Shalai and
        // Hallar deals that much damage to target opponent."
        ("Shalai and Hallar", |t, n| {
            cr!("115.1d", "120.3a", "614.1c");
            *t = TestGame::new(3);
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P0, "Sol Ring");
            for (x, kind) in [
                (theirs, "+1/+1"),
                (b, "-1/-1"),
                (b, "charge"),
                (ring, "+1/+1"),
            ] {
                t.g.add_counters(obj(x), kind, 1, None);
                stacked(t, 0, "another kind of counter or permanent");
            }
            t.answer_targets(P0, &[pl(P2)]);
            t.g.add_counters(obj(b), "+1/+1", 3, None);
            stacked(t, 1, "three counters, once");
            offers(t, &[pl(P1), pl(P2)], &[pl(P0), obj(theirs)]);
            t.resolve_all();
            assert_eq!(lives(t), [20, 20, 17]);
            // Counters a creature enters with (Endless One with X = 2).
            t.lands(P0, "Wastes", 2);
            let e = t.hand(P0, "Endless One");
            t.cast(P0, e).x(2).go();
            t.answer_targets(P0, &[pl(P1)]);
            t.resolve_all();
            assert_eq!(lives(t), [20, 18, 17]);
            // "Put a +1/+1 counter on each of up to two target creatures.": one trigger each.
            let c = pay(t, P0, "Gird for Battle");
            t.answer_targets(P0, &[obj(b), obj(s)]);
            t.cast(P0, c).go();
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[pl(P2)]);
            t.resolve_all();
            assert_eq!(lives(t), [20, 17, 16]);
        }),
        // "{1}{G}: Adapt 2."
        // "Whenever one or more +1/+1 counters are put on this creature, return target
        // permanent card from your graveyard to your hand."
        ("Evolution Witness", |t, n| {
            cr!("115.1d", "701.46a", "110.4a");
            ruling!("Evolution Witness", "If a creature somehow loses all of its +1/+1 counters, it can adapt again and get more +1/+1 counters.");
            ruling!("Evolution Witness", "As that ability resolves, if the creature has a +1/+1 counter on it for any reason, you simply won't put any +1/+1 counters on it.");
            let w = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.graveyard(P0, "Hill Giant");
            let f = t.graveyard(P0, "Forest");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Hill Giant");
            t.g.add_counters(obj(b), "+1/+1", 1, None);
            stacked(t, 0, "another creature");
            t.g.add_counters(obj(w), "charge", 1, None);
            stacked(t, 0, "another kind of counter");
            let adapt = |t: &mut TestGame, w, n| {
                t.lands(P0, "Forest", 2);
                act(t, P0, w, "adapt", &[]).unwrap();
                t.resolve();
                assert_eq!(t.stack_len(), n, "abilities triggered");
            };
            aim(t, f);
            adapt(t, w, 1);
            assert_eq!(n1(t, w), 2);
            offers(t, &[obj(g), obj(f)], &[obj(bolt), obj(theirs), obj(b)]);
            t.resolve_all();
            assert_eq!(t.zone(f), Zone::Hand(P0));
            assert_eq!(t.zone(g), Zone::Graveyard(P0));
            adapt(t, w, 0);
            assert_eq!(n1(t, w), 2);
            t.g.remove_counters(obj(w), "+1/+1", 2);
            stacked(t, 0, "counters were removed");
            aim(t, g);
            adapt(t, w, 1);
            t.resolve_all();
            assert_eq!((n1(t, w), t.zone(g)), (2, Zone::Hand(P0)));
        }),
        // "{2}{B}: Adapt 2."
        // "Whenever one or more +1/+1 counters are put on this creature, you may draw two
        // cards. If you do, you lose 2 life."
        ("Fetid Gargantua", |t, n| {
            cr!("119.3", "121.1", "603.5", "701.46a");
            ruling!("Fetid Gargantua", "As that ability resolves, if the creature has a +1/+1 counter on it for any reason, you simply won't put any +1/+1 counters on it.");
            let w = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            grows(t, P0, b, 0);
            t.g.add_counters(obj(w), "charge", 1, None);
            stacked(t, 0, "another kind of counter");
            let adapt = |t: &mut TestGame, w, n| {
                t.lands(P0, "Swamp", 3);
                act(t, P0, w, "adapt", &[]).unwrap();
                t.resolve();
                assert_eq!(t.stack_len(), n, "abilities triggered");
                t.resolve_all();
            };
            t.answer_yes(P0, true);
            adapt(t, w, 1);
            assert_eq!(n1(t, w), 2);
            assert_eq!((t.hand_size(P0), lives(t)), (2, vec![18, 20]));
            assert_eq!(t.hand_size(P1), 0, "you draw");
            adapt(t, w, 0);
            t.answer_yes(P0, false);
            grows(t, P0, w, 1);
            assert_eq!(asked_yes(t, P0), 2);
            assert_eq!((t.hand_size(P0), lives(t)), (2, vec![18, 20]), "declined");
        }),
        // "Trample"
        // "Whenever you put a +1/+1 counter on another creature, put a +1/+1 counter on this
        // creature. This ability triggers only once each turn."
        ("Knight of Wundagore", |t, n| {
            cr!("122.1a");
            let k = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            grows(t, P1, b, 0);
            grows(t, P0, k, 0);
            t.g.add_counters(obj(b), "charge", 1, None);
            stacked(t, 0, "another kind of counter");
            let v = t.battlefield(P0, "Smuggler's Copter");
            with_p1p1_on(t, v, 1);
            stacked(t, 0, "a Vehicle that isn't a creature");
            assert_eq!(ns(t, [k, b]), [1, 1], "an opponent put it on the Bears");
            grows(t, P0, theirs, 1);
            assert_eq!(ns(t, [k, b, theirs]), [2, 1, 1]);
            grows(t, P0, b, 0);
            assert_eq!(ns(t, [k, b]), [2, 2], "once each turn");
            next_main(t, P1);
            grows(t, P0, b, 1);
            assert_eq!(ns(t, [k, b]), [3, 3]);
        }),
        // "This creature enters with a +1/+1 counter on it for each creature card in your
        // graveyard."
        // "Whenever one or more creature cards are put into your graveyard from anywhere, put
        // that many +1/+1 counters on this creature."
        ("Voracious Brood", |t, n| {
            cr!("122.1a", "614.1c", "701.17a", "111.7");
            for c in ["Grizzly Bears", "Hill Giant", "Lightning Bolt"] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Grizzly Bears");
            let v = enters(t, P0, n, 0);
            assert_eq!(n1(t, v), 2);
            // Not creature cards of yours.
            let tok = makes_tokens(t, P0, "Raise the Alarm")[0];
            dying(t, tok, 0);
            let x = t.battlefield(P0, "Sol Ring");
            dying(t, x, 0);
            let x = t.battlefield(P1, "Grizzly Bears");
            dying(t, x, 0);
            for c in ["Grizzly Bears", "Lightning Bolt", "Hill Giant", "Craw Wurm"] {
                t.library_top(P0, c);
            }
            t.g.mill(P0, 4);
            stacked(t, 1, "three creature cards at the same time");
            t.resolve_all();
            assert_eq!(n1(t, v), 5);
            let x = t.battlefield(P0, "Grizzly Bears");
            dying(t, x, 1);
            let x = t.hand(P0, "Memnite");
            t.g.discard(P0, x, None);
            stacked(t, 1, "from a hand");
            t.resolve_all();
            assert_eq!(n1(t, v), 7);
        }),
    ]);
}

#[test]
fn counters_when_damage_is_dealt_to_a_player() {
    cr!("603.2", "510.2", "120.3a", "122.1a");
    cases(&[
        // "Flying"
        // "Whenever one or more Birds you control deal combat damage to a player, choose one
        // — • You may put a Bird creature card from your hand or graveyard onto the
        // battlefield with a finality counter on it. • Put a +1/+1 counter on each Bird you
        // control. • Draw a card."
        ("Kastral, the Windcrested", |t, n| {
            cr!("700.2b", "122.1h", "603.2c");
            ruling!(
                "Kastral, the Windcrested",
                "If a permanent with a finality counter on it would be put into a graveyard from the battlefield, exile it instead."
            );
            *t = TestGame::new(3);
            let k = t.battlefield(P0, n);
            let h = t.battlefield(P0, "Suntail Hawk");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Suntail Hawk");
            pings_n(t, h, pl(P1), 0);
            pings_n(t, theirs, pl(P0), 0);
            strikes(t, P1, &[g], 0);
            p1_strikes_quietly(t, theirs);
            // Combat damage to a creature.
            let harrier = t.battlefield(P1, "Skyswirl Harrier");
            next_main(t, P0);
            blocked_quietly(t, k, harrier);
            assert!(!t.on_battlefield(harrier), "4 damage");
            next_main(t, P0);
            // Two Birds: one trigger.
            mode(t, 1);
            strikes(t, P1, &[k, h, g], 1);
            t.resolve_all();
            assert_eq!(ns(t, [k, h, g, theirs]), [1, 1, 0, 0]);
            next_main(t, P0);
            let size = [P0, P1].map(|p| t.hand_size(p));
            mode(t, 2);
            strikes(t, P2, &[h], 1);
            t.resolve_all();
            let now = [P0, P1].map(|p| t.hand_size(p));
            assert_eq!(now, [size[0] + 1, size[1]], "you draw a card");
            assert_eq!(n1(t, h), 1);
            // The first mode, declined and then accepted with each zone's card.
            let eagle = t.hand(P0, "Sea Eagle");
            let roc = t.graveyard(P0, "Roc of Kher Ridges");
            let not = [
                t.hand(P0, "Hill Giant"),
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P1, "Suntail Hawk"),
                h,
            ];
            t.g.gain_life(P1, 20);
            next_main(t, P0);
            mode(t, 0);
            t.answer_yes(P0, false);
            strikes(t, P1, &[h], 1);
            t.resolve_all();
            assert_eq!(asked_yes(t, P0), 1, "with two Bird cards to choose from");
            assert!(!t.on_battlefield(roc) && !t.on_battlefield(eagle));
            for (pick, both) in [(roc, vec![obj(roc), obj(eagle)]), (eagle, vec![obj(eagle)])] {
                next_main(t, P0);
                mode(t, 0);
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[obj(pick)]);
                strikes(t, P1, &[h], 1);
                t.resolve_all();
                among(t, &last_offered(t), &both, &not.map(obj));
                assert_eq!(choice_bounds(t).1, 1, "a card");
                assert!(plain(t, pick));
                assert_eq!(t.counters(pick, "finality"), 1);
                assert_eq!(n1(t, h), 1, "the other modes' effects don't happen");
            }
            dying(t, roc, 0);
            assert_eq!(t.zone(roc), Zone::Exile);
        }),
        // "Trample"
        // "Whenever one or more Heroes you control deal damage to a player, put two +1/+1
        // counters on The Thing."
        ("The Thing, Ben Grimm", |t, n| {
            cr!("603.2c");
            *t = TestGame::new(3);
            let th = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Black Widow, Natasha Romanoff");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "The Whizzer, Classic Speedster");
            pings_n(t, g, pl(P1), 0);
            pings_n(t, theirs, pl(P0), 0);
            pings_n(t, w, obj(theirs), 0);
            pings_n(t, w, pl(P1), 1);
            assert_eq!(ns(t, [th, w]), [2, 0], "noncombat damage, by another Hero");
            strikes(t, P1, &[g], 0);
            next_main(t, P0);
            strikes(t, P2, &[th, w], 1);
            t.resolve_all();
            assert_eq!(ns(t, [th, w, g]), [4, 0, 0], "two Heroes, one trigger");
        }),
        // "Prowler can't be blocked by creatures with power 2 or less."
        // "Whenever Prowler deals combat damage to a player, put a +1/+1 counter on another
        // target creature you control."
        ("Prowler, Misguided Mentor", |t, n| {
            cr!("115.1d");
            *t = TestGame::new(3);
            let p = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Horned Turtle");
            let big = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P0, "Sol Ring");
            pings_n(t, p, pl(P1), 0);
            strikes(t, P1, &[b], 0);
            next_main(t, P0);
            aim(t, b);
            strikes(t, P2, &[p], 1);
            offers(t, &[obj(b), obj(g)], &[obj(p), obj(theirs), obj(ring)]);
            t.resolve_all();
            assert_eq!(ns(t, [b, g, p, theirs]), [1, 0, 0, 0]);
            next_main(t, P0);
            blocked_quietly(t, p, big);
        }),
        // "First strike"
        // "Crushing Teeth — Whenever this creature deals combat damage to a player, put a
        // +1/+1 counter on each other creature you control."
        ("Thunderwolf Cavalry", |t, n| {
            cr!("702.7b");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Horned Turtle");
            pings_n(t, c, pl(P1), 0);
            strikes(t, P1, &[g], 0);
            next_main(t, P0);
            blocked_quietly(t, c, theirs);
            assert!(!t.on_battlefield(theirs));
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            next_main(t, P0);
            // First strike: the Bears deal their damage with the counter.
            swing(t, P2, &[c, b]);
            assert_eq!(ns(t, [c, b, g, theirs, ring]), [0, 1, 1, 0, 0]);
            assert_eq!(t.life(P2), 20 - 4 - 3);
        }),
        // "Myriad, myriad"
        // "Whenever this creature deals combat damage to a player, put a +1/+1 counter on
        // target creature you control."
        ("Scurry of Squirrels", |t, n| {
            cr!("115.1d", "702.116a");
            ruling!(
                "Scurry of Squirrels",
                "If the defending player is your only opponent, no tokens are put onto the battlefield."
            );
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Horned Turtle");
            let ring = t.battlefield(P0, "Sol Ring");
            pings_n(t, s, pl(P1), 0);
            strikes(t, P1, &[b], 0);
            next_main(t, P0);
            blocked_quietly(t, s, theirs);
            next_main(t, P0);
            aim(t, b);
            attacks(t, &[s], 2);
            t.advance_to(P0, Step::CombatDamage);
            stacked(t, 1, "combat damage to P1");
            offers(t, &[obj(s), obj(b)], &[obj(theirs), obj(ring)]);
            t.resolve_all();
            assert_eq!(ns(t, [s, b, theirs]), [0, 1, 0]);
            assert!(all_tokens(t, P0).is_empty());
            // With another opponent, the two copies deal combat damage to that player.
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            attacks(&mut t, &[s], 2);
            assert_eq!(all_tokens(&t, P0).len(), 2);
            t.advance_to(P0, Step::CombatDamage);
            for _ in 0..3 {
                aim(&mut t, b);
            }
            stacked(&mut t, 3, "each of them");
            t.resolve_all();
            assert_eq!((lives(&t), n1(&t, b)), (vec![20, 18, 16], 3));
            end_combat(&mut t);
            assert!(all_tokens(&t, P0).is_empty(), "exiled at end of combat");
        }),
        // "Flying"
        // "Whenever this creature deals combat damage to a player, roll a d20. When you do,
        // put X +1/+1 counters on each of up to two target creatures, where X is the result."
        ("Ancient Bronze Dragon", |t, n| {
            cr!("115.1d", "603.12", "706.2");
            *t = TestGame::new(3);
            let d = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Skyswirl Harrier");
            let ring = t.battlefield(P0, "Sol Ring");
            pings_n(t, d, pl(P1), 0);
            strikes(t, P1, &[b], 0);
            next_main(t, P0);
            t.g.gain_life(P1, 40);
            t.g.dice.loaded.extend([13]);
            strikes(t, P1, &[d], 1);
            assert!(
                target_choices(t, P0).is_empty(),
                "the targets wait for the roll"
            );
            t.answer_targets(P0, &[obj(b), obj(theirs)]);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "when you do");
            assert!(t.g.turn_events.iter().any(|e| {
                let (player, sides) = (P0, 20);
                matches!(e, Event::DieRolled { player: p, sides: s, .. }
                    if (*p, *s) == (player, sides))
            }));
            offers_n(
                t,
                (0, 2),
                &[obj(d), obj(b), obj(theirs)],
                &[obj(ring), pl(P0), pl(P1)],
            );
            t.resolve_all();
            assert_eq!(ns(t, [b, theirs, d]), [13, 13, 0], "each of them");
            next_main(t, P0);
            t.g.dice.loaded.extend([4]);
            t.answer_targets(P0, &[obj(d)]);
            strikes(t, P2, &[d], 1);
            t.resolve_all();
            assert_eq!(ns(t, [b, theirs, d]), [13, 13, 4], "one target");
            next_main(t, P0);
            t.g.dice.loaded.extend([4]);
            t.answer_targets(P0, &[]);
            strikes(t, P1, &[d], 1);
            t.resolve_all();
            assert_eq!(ns(t, [b, theirs, d]), [13, 13, 4], "no target");
            next_main(t, P0);
            blocked_quietly(t, d, theirs);
        }),
        // "Flying"
        // "Whenever Vorosh deals combat damage to a player, you may pay {2}{G}. If you do, put
        // six +1/+1 counters on Vorosh."
        ("Vorosh, the Hunter", |t, n| {
            cr!("118.12", "603.5");
            *t = TestGame::new(3);
            let v = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Skyswirl Harrier");
            let ls = t.lands(P0, "Forest", 3);
            pings_n(t, v, pl(P1), 0);
            strikes(t, P1, &[b], 0);
            next_main(t, P0);
            t.answer_yes(P0, false);
            strikes(t, P1, &[v], 1);
            t.resolve_all();
            assert_eq!((asked_yes(t, P0), n1(t, v)), (1, 0), "declined");
            assert!(ls.iter().all(|l| !tapped(t, *l)));
            next_main(t, P0);
            t.answer_yes(P0, true);
            strikes(t, P2, &[v], 1);
            t.resolve_all();
            assert_eq!(ns(t, [v, b]), [6, 0]);
            assert!(ls.iter().all(|l| tapped(t, *l)), "paid");
            next_main(t, P0);
            blocked_quietly(t, v, theirs);
        }),
    ]);
}
