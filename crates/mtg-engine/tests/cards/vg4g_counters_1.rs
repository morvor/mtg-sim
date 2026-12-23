//! Structure-coverage tests (item `verified-gap-4`): abilities that put +1/+1 counters and
//! trigger when a permanent enters or is put into a graveyard, each alone keeping a
//! round-trip card from being verified. Each case counts what triggers for the event and
//! for near misses differing in one quality, checks the counters on every candidate, the
//! riders and their durations, and what each target choice offered.

use super::vg4g_common::*;

#[test]
fn counters_when_another_creature_of_a_kind_enters() {
    cr!("603.2", "603.6a", "122.1a", "608.2c");
    cases(&[
        // "Haste"
        // "Whenever another Ally you control enters, put a +1/+1 counter on that creature
        // and it gains haste until end of turn."
        ("Wartime Protestors", |t, n| {
            cr!("702.10b", "611.2a");
            let w = enters(t, P0, n, 0);
            let b = enters(t, P0, "Grizzly Bears", 0);
            let theirs = enters(t, P1, "Kyoshi Warrior Guard", 0);
            let a = enters(t, P0, "Kyoshi Warrior Guard", 1);
            assert_eq!(ns(t, [a, w, b, theirs]), [1, 0, 0, 0], "that creature");
            assert!(kw(t, a, K::Haste) && !kw(t, b, K::Haste));
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(legal_attack(t, &[(a, pl(P1))]));
            assert!(!legal_attack(t, &[(b, pl(P1))]), "no haste");
            swing(t, P1, &[a]);
            assert_eq!(lives(t), [20, 17], "a 3/4 with haste attacked");
            next_turn(t);
            assert!(!kw(t, a, K::Haste), "until end of turn");
            assert_eq!(t.pt(a), (3, 4));
        }),
        // "Whenever another Mutant you control enters, put a +1/+1 counter on that creature
        // and a +1/+1 counter on X-23."
        ("X-23, Deadly Weapon", |t, n| {
            let x = enters(t, P0, n, 0);
            let b = enters(t, P0, "Grizzly Bears", 0);
            let theirs = enters(t, P1, "Incurable Ogre", 0);
            assert_eq!(ns(t, [x, b, theirs]), [0, 0, 0]);
            let m = enters(t, P0, "Incurable Ogre", 1);
            assert_eq!(ns(t, [m, x, b, theirs]), [1, 1, 0, 0]);
            let m2 = enters(t, P0, "Squirrelanoids", 1);
            assert_eq!(ns(t, [m2, m, x]), [1, 1, 2]);
        }),
        // "Whenever another Villain you control enters, put a +1/+1 counter on Crossbones. He
        // deals 2 damage to each opponent. This ability triggers only once each turn."
        ("Crossbones, Malicious Mercenary", |t, n| {
            cr!("120.3a");
            *t = TestGame::new(3);
            let c = enters(t, P0, n, 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Kingpin's Enforcers", 0);
            assert_eq!((n1(t, c), lives(t)), (0, vec![20, 20, 20]));
            let v = enters(t, P0, "Kingpin's Enforcers", 1);
            assert_eq!((n1(t, c), n1(t, v)), (1, 0));
            assert_eq!(lives(t), [20, 18, 18], "each opponent");
            enters(t, P0, "Merciless Enforcers", 0);
            assert_eq!((n1(t, c), lives(t)), (1, vec![20, 18, 18]));
            // Each turn: an opponent's turn too.
            next_main(t, P1);
            enters(t, P0, "Kingpin's Enforcers", 1);
            enters(t, P0, "Kingpin's Enforcers", 0);
            assert_eq!((n1(t, c), lives(t)), (2, vec![20, 16, 16]));
        }),
        // "Flying"
        // "Whenever another Villain you control enters, put a +1/+1 counter on this creature.
        // This ability triggers only once each turn."
        ("Flying Octobot", |t, n| {
            // A Villain itself: its own entering doesn't trigger it, nor use up the turn.
            let c = enters(t, P0, n, 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Kingpin's Enforcers", 0);
            let v = enters(t, P0, "Kingpin's Enforcers", 1);
            assert_eq!(ns(t, [c, v]), [1, 0]);
            enters(t, P0, "Merciless Enforcers", 0);
            next_main(t, P1);
            enters(t, P0, "Kingpin's Enforcers", 1);
            enters(t, P0, "Merciless Enforcers", 0);
            assert_eq!(n1(t, c), 2, "once each turn");
        }),
        // "Whenever another creature you control enters, you gain 1 life. If it's a Spider,
        // put a +1/+1 counter on it."
        ("Aunt May", |t, n| {
            cr!("119.3");
            let m = enters(t, P0, n, 0);
            enters(t, P1, "Sporecap Spider", 0);
            enters(t, P0, "Sol Ring", 0);
            assert_eq!(lives(t), [20, 20]);
            let b = enters(t, P0, "Grizzly Bears", 1);
            assert_eq!((lives(t), n1(t, b)), (vec![21, 20], 0), "not a Spider");
            let s = enters(t, P0, "Sporecap Spider", 1);
            assert_eq!(lives(t), [22, 20]);
            assert_eq!(ns(t, [s, m, b]), [1, 0, 0]);
        }),
        // "Whenever another creature you control enters, put a +1/+1 counter on that
        // creature."
        ("Good-Fortune Unicorn", |t, n| {
            let u = enters(t, P0, n, 0);
            enters(t, P0, "Sol Ring", 0);
            let theirs = enters(t, P1, "Grizzly Bears", 0);
            let b = enters(t, P0, "Grizzly Bears", 1);
            let g = enters(t, P0, "Hill Giant", 1);
            assert_eq!(ns(t, [b, g, u, theirs]), [1, 1, 0, 0]);
        }),
        // "Lifelink"
        // "Whenever another creature you control enters, put a +1/+1 counter on that creature
        // if its power is less than Shelinda's power. Otherwise, put a +1/+1 counter on
        // Shelinda."
        ("Shelinda, Yevon Acolyte", |t, n| {
            let s = enters(t, P0, n, 0);
            enters(t, P0, "Sol Ring", 0);
            let theirs = enters(t, P1, "Memnite", 0);
            let m = enters(t, P0, "Memnite", 1);
            assert_eq!(ns(t, [m, s, theirs]), [1, 0, 0], "power 1 is less than 2");
            let b = enters(t, P0, "Grizzly Bears", 1);
            assert_eq!(ns(t, [b, s]), [0, 1], "power 2 isn't less than 2");
            let b2 = enters(t, P0, "Grizzly Bears", 1);
            assert_eq!(ns(t, [b2, s]), [1, 1], "power 2 is less than 3");
            let w = enters(t, P0, "Craw Wurm", 1);
            assert_eq!(ns(t, [w, s]), [0, 2]);
            // The powers are compared as the ability resolves: Hill Giant (3 < 4) is a 6/6
            // by then.
            let g = t.enter(P0, "Hill Giant");
            stacked(t, 1, "a creature entered");
            cast_resolve_top(t, P0, "Giant Growth", obj(g));
            t.resolve_all();
            assert_eq!(ns(t, [g, s]), [0, 3], "power 6 isn't less than 4");
        }),
        // "Trample. Other creatures you control have trample."
        // "Whenever another nontoken creature you control enters, put a +1/+1 counter on it.
        // It gains haste until end of turn."
        ("Surrak and Goreclaw", |t, n| {
            cr!("702.10b", "611.2a", "111.1");
            let s = enters(t, P0, n, 0);
            enters(t, P0, "Sol Ring", 0);
            let theirs = enters(t, P1, "Grizzly Bears", 0);
            cast_n(t, P0, "Raise the Alarm", &[], 0);
            t.resolve();
            assert_eq!(t.stack_len(), 0, "tokens don't trigger it");
            let toks = all_tokens(t, P0);
            assert_eq!(toks.len(), 2);
            let b = enters(t, P0, "Grizzly Bears", 1);
            assert_eq!(ns(t, [b, s, toks[0], theirs]), [1, 0, 0, 0]);
            assert!(kw(t, b, K::Haste) && !kw(t, s, K::Haste) && !kw(t, toks[0], K::Haste));
            swing(t, P1, &[b]);
            assert_eq!(lives(t), [20, 17]);
            next_turn(t);
            assert!(!kw(t, b, K::Haste), "until end of turn");
            assert_eq!(t.pt(b), (3, 3));
        }),
    ]);
}

#[test]
fn counters_when_another_permanent_enters() {
    cr!("603.2", "603.6a", "122.1a");
    cases(&[
        // "Whenever another artifact you control enters, you may pay {1}. If you do, put a
        // +1/+1 counter on this creature."
        ("Oreplate Pangolin", |t, n| {
            cr!("603.5", "118.12");
            t.lands(P0, "Wastes", 2);
            let p = enters(t, P0, n, 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Bonesplitter", 0);
            t.answer_yes(P0, true);
            enters(t, P0, "Bonesplitter", 1);
            assert_eq!((n1(t, p), untapped(t, P0, "Wastes")), (1, 1));
            t.answer_yes(P0, false);
            enters(t, P0, "Ornithopter", 1);
            assert_eq!(asked_yes(t, P0), 2);
            assert_eq!(
                (n1(t, p), untapped(t, P0, "Wastes")),
                (1, 1),
                "declined, able to pay"
            );
        }),
        // "Whenever another legendary permanent you control enters, put a +1/+1 counter on
        // Yoshimaru."
        ("Yoshimaru, Ever Faithful", |t, n| {
            let y = enters(t, P0, n, 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P0, "Forest", 0);
            enters(t, P1, "Isamaru, Hound of Konda", 0);
            assert_eq!(n1(t, y), 0);
            let i = enters(t, P0, "Isamaru, Hound of Konda", 1);
            assert_eq!(ns(t, [y, i]), [1, 0]);
            enters(t, P0, "Karakas", 1);
            assert_eq!(n1(t, y), 2, "a legendary land");
        }),
        // "Whenever this creature or another artifact you control enters, put a +1/+1 counter
        // on this creature. It can't be blocked this turn."
        ("Kappa Cannoneer", |t, n| {
            cr!("509.1b", "611.2a");
            let k = enters(t, P0, n, 1);
            assert_eq!(n1(t, k), 1, "this creature");
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Craw Wurm");
            enters(&mut t, P0, "Grizzly Bears", 0);
            enters(&mut t, P1, "Bonesplitter", 0);
            enters(&mut t, P0, "Bonesplitter", 1);
            assert_eq!(ns(&t, [k, g]), [1, 0]);
            assert_eq!(blockable(&mut t, [k, g], b), [false, true], "it can't be");
            assert_eq!(lives(&t), [20, 12]);
            next_main(&mut t, P0);
            assert!(could_block(&mut t, k, b), "this turn only");
            assert_eq!(lives(&t), [20, 12]);
        }),
        // "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a
        // Room, put a +1/+1 counter on target creature."
        ("Optimistic Scavenger", |t, n| {
            cr!("115.1d", "709.5i");
            ruling!("Optimistic Scavenger", "triggers when a door becomes unlocked and the other door of that Room is already unlocked");
            let s = enters(t, P0, n, 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Glorious Anthem", 0);
            aim(t, theirs);
            let e = enters(t, P0, "Intangible Virtue", 1);
            offers(t, &[obj(s), obj(b), obj(theirs)], &[obj(e), pl(P0), pl(P1)]);
            assert_eq!(ns(t, [theirs, s, b]), [1, 0, 0]);
            // A Room put onto the battlefield is an enchantment with both doors locked.
            aim(t, b);
            let r = enters(t, P0, "Dazzling Theater // Prop Room", 1);
            unlock(t, P0, r, 0);
            assert_eq!(aimed(t), 2, "not fully unlocked");
            aim(t, b);
            unlock(t, P0, r, 1);
            assert_eq!(aimed(t), 3, "fully unlocked");
            assert_eq!(ns(t, [theirs, s, b]), [1, 0, 2]);
            jump(t, P1);
            let r = enters(t, P1, "Dazzling Theater // Prop Room", 0);
            unlock(t, P1, r, 0);
            unlock(t, P1, r, 1);
            assert_eq!(aimed(t), 3, "you fully unlock");
        }),
        ("Optimistic Scavenger", |t, n| {
            ruling!(
                "Optimistic Scavenger",
                "If a permanent with an eerie ability enters at the same time as one or more enchantments, its ability will trigger for each of those enchantments."
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            aim(t, b);
            aim(t, b);
            enter_together(t, &["Glorious Anthem", n, "Intangible Virtue"]);
            assert_eq!((aimed(t), n1(t, b)), (2, 2));
        }),
        // "Whenever another creature or Vehicle you control enters, put a +1/+1 counter on
        // Prowl. If this is the second time this ability has resolved this turn, convert
        // Prowl."
        (
            "Prowl, Stoic Strategist // Prowl, Pursuit Vehicle",
            |t, n| {
                cr!("701.28a", "701.28c", "702.162a");
                ruling!(
                    "Prowl, Stoic Strategist // Prowl, Pursuit Vehicle",
                    "A spell cast this way enters the battlefield with its back face up."
                );
                ruling!("Prowl, Stoic Strategist // Prowl, Pursuit Vehicle", "Similarly, any counters on the permanent will remain on that permanent after it converts.");
                let prowl = |t: &mut TestGame, n: &str| {
                    let c = ready(t, P0, n, "Plains", 3);
                    let m = CastMethod::Keyword(K::MoreThanMeetsTheEye);
                    let p = cast_card_as(t, P0, c, m, &[], 0);
                    t.resolve();
                    assert_eq!(t.stack_len(), 0, "another creature or Vehicle");
                    let p = t.g.current(p);
                    assert_eq!(t.obj(p).chars.name, "Prowl, Pursuit Vehicle");
                    p
                };
                let back = |t: &TestGame, p| t.obj(p).chars.name == "Prowl, Pursuit Vehicle";
                let p = prowl(t, n);
                enters(t, P0, "Bonesplitter", 0);
                enters(t, P1, "Grizzly Bears", 0);
                enters(t, P0, "Grizzly Bears", 1);
                assert!(n1(t, p) == 1 && back(t, p), "the first time");
                // A Vehicle that isn't a creature.
                enters(t, P0, "Sleek Schooner", 1);
                assert_eq!(t.obj(p).chars.name, "Prowl, Stoic Strategist");
                assert_eq!(t.pt(p), (5, 5), "a 3/3 with the two counters");
                // Once in this turn and once in the next: not the second time in a turn.
                let mut t = TestGame::new(2);
                let p = prowl(&mut t, n);
                enters(&mut t, P0, "Grizzly Bears", 1);
                next_main(&mut t, P1);
                enters(&mut t, P0, "Grizzly Bears", 1);
                assert!(n1(&t, p) == 2 && back(&t, p), "this turn");
                enters(&mut t, P0, "Grizzly Bears", 1);
                assert!(n1(&t, p) == 3 && !back(&t, p), "twice in P1's turn");
                // Three times in one turn: it converts once.
                let mut t = TestGame::new(2);
                let p = prowl(&mut t, n);
                enter_together(&mut t, &["Grizzly Bears", "Hill Giant", "Craw Wurm"]);
                assert!(n1(&t, p) == 3 && !back(&t, p), "the third isn't the second");
            },
        ),
        // "Whenever another creature you control enters and whenever you activate a power-up
        // ability, put a +1/+1 counter on Marvel Boy."
        ("Marvel Boy, Noh-Varr", |t, n| {
            cr!("602.2b", "702.193a");
            let m = enters(t, P0, n, 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Grizzly Bears", 0);
            let b = enters(t, P0, "Brave Brawler", 1);
            assert_eq!(ns(t, [m, b]), [1, 0]);
            // Another activated ability, and an opponent's power-up ability.
            let cats = t.battlefield(P0, "Kraven's Cats");
            t.lands(P0, "Forest", 3);
            act(t, P0, cats, "+2/+2", &[]).unwrap();
            stacked(t, 1, "not a power-up ability");
            t.resolve_all();
            let theirs = t.battlefield(P1, "Brave Brawler");
            t.lands(P1, "Plains", 5);
            act(t, P1, theirs, "power-up", &[]).unwrap();
            stacked(t, 1, "an opponent's power-up ability");
            t.resolve_all();
            assert_eq!(ns(t, [m, theirs]), [1, 2]);
            // {4}{W} less the Brawler's mana cost, {1}{W}, as it entered this turn.
            let lands = t.lands(P0, "Wastes", 3);
            act(t, P0, b, "power-up", &[]).unwrap();
            assert!(lands.iter().all(|l| tapped(t, *l)));
            stacked(t, 2, "you activated a power-up ability");
            t.resolve();
            assert_eq!(ns(t, [m, b]), [2, 0], "above the power-up ability");
            t.resolve_all();
            assert_eq!(ns(t, [m, b]), [2, 2]);
        }),
    ]);
}

#[test]
fn counters_on_a_target_when_a_creature_enters() {
    cr!("603.2", "603.3d", "603.6a", "115.1d", "122.1a");
    cases(&[
        // "When this creature enters, create a 2/2 red Mutant creature token."
        // "Alliance — Whenever another creature you control enters, put a +1/+1 counter on
        // target creature you control."
        ("Mighty Mutanimals", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            aim(t, b);
            let m = enters(t, P0, n, 1);
            let tok = assert_tokens(
                t,
                P0,
                1,
                "Mutant",
                Some((2, 2)),
                &[Color::Red],
                CardType::Creature,
            )[0];
            assert_eq!(aimed(t), 1, "for the token, not for itself");
            offers(t, &[obj(b), obj(m), obj(tok)], &[obj(theirs)]);
            assert_eq!(ns(t, [b, m, tok]), [1, 0, 0]);
            let r = enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Grizzly Bears", 0);
            aim(t, m);
            enters(t, P0, "Grizzly Bears", 1);
            offers(t, &[obj(m)], &[obj(r)]);
            assert_eq!(ns(t, [b, m, tok]), [1, 1, 0]);
        }),
        // "Whenever another nontoken creature you control enters, put a +1/+1 counter on
        // target creature."
        ("Rocksteady, Mutant Marauder", |t, n| {
            // Only its "partner with" ability triggers when it enters itself.
            let r = enters(t, P0, n, 1);
            assert_eq!(n1(t, r), 0);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let q = aimed(t);
            enters(t, P1, "Grizzly Bears", 0);
            let ring = enters(t, P0, "Sol Ring", 0);
            cast_n(t, P0, "Raise the Alarm", &[], 0);
            t.resolve();
            assert_eq!(t.stack_len(), 0, "tokens");
            let tok = all_tokens(t, P0)[0];
            aim(t, theirs);
            let b = enters(t, P0, "Grizzly Bears", 1);
            assert_eq!(aimed(t), q + 1);
            offers(
                t,
                &[obj(r), obj(b), obj(tok), obj(theirs)],
                &[obj(ring), pl(P1)],
            );
            assert_eq!(ns(t, [theirs, r, b, tok]), [1, 0, 0, 0]);
        }),
        // "Whenever Mabel or another creature you control enters, put a +1/+1 counter on
        // target creature that entered this turn."
        ("Mabel, Valley Hero", |t, n| {
            let old = t.battlefield(P0, "Grizzly Bears");
            next_main(t, P0);
            let m = t.enter(P0, n);
            aim(t, m);
            stacked(t, 1, "Mabel entered");
            assert_eq!(target_choices(t, P0), [vec![obj(m)]], "entered this turn");
            t.resolve_all();
            assert_eq!(ns(t, [m, old]), [1, 0]);
            let theirs = enters(t, P1, "Grizzly Bears", 0);
            let ring = enters(t, P0, "Sol Ring", 0);
            aim(t, theirs);
            let b = enters(t, P0, "Memnite", 1);
            offers(
                t,
                &[obj(m), obj(b), obj(theirs)],
                &[obj(old), obj(ring), pl(P1)],
            );
            assert_eq!(ns(t, [m, old, b, theirs]), [1, 0, 0, 1]);
            // The next turn they are creatures that entered in an earlier turn.
            next_main(t, P1);
            let o = t.enter(P0, "Ornithopter");
            aim(t, o);
            stacked(t, 1, "another creature you control");
            assert_eq!(last_targets(t), [obj(o)]);
            t.resolve_all();
            assert_eq!(n1(t, o), 1);
        }),
    ]);
}

#[test]
fn counters_when_creatures_enter_from_a_graveyard() {
    cr!("603.2", "603.4", "603.6a", "122.1a");
    cases(&[
        // "Whenever one or more other creatures you control enter, if one or more of them
        // entered from a graveyard or was cast from a graveyard, put a +1/+1 counter on each
        // creature you control."
        ("Celes, Rune Knight", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P0, "Wastes");
            // From a hand or by a spell cast from one; a noncreature or an opponent's.
            enters(t, P0, "Grizzly Bears", 0);
            casts(t, P0, "Memnite", &[], 0);
            let ring = t.graveyard(P0, "Sol Ring");
            goes(t, ring, Zone::Battlefield, 0);
            let x = t.graveyard(P1, "Hill Giant");
            goes(t, x, Zone::Battlefield, 0);
            assert_eq!(n1(t, c), 0);
            let g = t.graveyard(P0, "Hill Giant");
            let g = goes(t, g, Zone::Battlefield, 1);
            assert_eq!(ns(t, [c, g, theirs, x, land]), [1, 1, 0, 0, 0]);
            // Cast from a graveyard: it enters from the stack.
            t.battlefield(P0, "Diregraf Ghoul");
            t.battlefield(P0, "Swamp");
            let z = t.graveyard(P0, "Gravecrawler");
            let z = cast_card_as(t, P0, z, CastMethod::Normal, &[], 0);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "it was cast from a graveyard");
            t.resolve_all();
            let z = t.g.current(z);
            assert_eq!(ns(t, [c, g, z, theirs]), [2, 2, 1, 0]);
        }),
        ("Celes, Rune Knight", |t, n| {
            cr!("603.2c");
            // Two at the same time: one trigger. Celes herself isn't another creature.
            let c = t.battlefield(P0, n);
            enter_together(t, &["Grizzly Bears", "Hill Giant"]);
            let b = t.named_on_battlefield("Grizzly Bears")[0];
            let g = t.named_on_battlefield("Hill Giant")[0];
            assert_eq!(ns(t, [c, b, g]), [1, 1, 1]);
            let mut t = TestGame::new(2);
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.graveyard(P0, n);
            let c = goes(&mut t, c, Zone::Battlefield, 1);
            assert_eq!(ns(&t, [c, b]), [0, 0], "only her first ability");
            assert_eq!(t.hand_size(P0), 1, "no card discarded, one drawn");
        }),
        // "Whenever this creature or another creature you control enters, if that creature
        // entered from a graveyard or you cast it from a graveyard, put a +1/+1 counter on
        // this creature."
        ("Breathless Knight", |t, n| {
            enters(t, P0, n, 0);
            let k = t.graveyard(P0, n);
            // Two Knights are on the battlefield: each triggers.
            let k = goes(t, k, Zone::Battlefield, 2);
            assert_eq!(n1(t, k), 1, "this creature");
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, n);
            casts(&mut t, P0, "Memnite", &[], 0);
            let ring = t.graveyard(P0, "Sol Ring");
            goes(&mut t, ring, Zone::Battlefield, 0);
            let x = t.graveyard(P1, "Grizzly Bears");
            goes(&mut t, x, Zone::Battlefield, 0);
            assert_eq!(n1(&t, k), 0);
            let b = t.graveyard(P0, "Grizzly Bears");
            let b = goes(&mut t, b, Zone::Battlefield, 1);
            assert_eq!(ns(&t, [k, b]), [1, 0], "another creature");
            t.battlefield(P0, "Diregraf Ghoul");
            t.battlefield(P0, "Swamp");
            let z = t.graveyard(P0, "Gravecrawler");
            cast_card_as(&mut t, P0, z, CastMethod::Normal, &[], 0);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "you cast it from a graveyard");
            t.resolve_all();
            assert_eq!(n1(&t, k), 2);
        }),
    ]);
}

#[test]
fn counters_when_something_is_put_into_a_graveyard() {
    cr!("603.2", "603.6c", "603.10a", "122.1a");
    cases(&[
        // "Equipped creature has vigilance."
        // "Whenever another artifact or creature is put into a graveyard from the
        // battlefield, put a +1/+1 counter on equipped creature."
        // "Equip {2}"
        ("Tarrian's Soulcleaver", |t, n| {
            cr!("603.2c");
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            t.lands(P0, "Wastes", 2);
            act(t, P0, e, "equip", &[obj(b)]).unwrap();
            t.resolve_all();
            assert!(kw(t, b, K::Vigilance) && !kw(t, g, K::Vigilance));
            let an = t.battlefield(P0, "Glorious Anthem");
            dying(t, an, 0);
            discards_plainly(t, "Memnite");
            let x = t.battlefield(P1, "Grizzly Bears");
            goes(t, x, Zone::Exile, 0);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            dying(t, theirs, 1);
            assert_eq!(ns(t, [b, g]), [1, 0], "any player's creature");
            let r = t.battlefield(P0, "Sol Ring");
            dying(t, r, 1);
            assert_eq!(n1(t, b), 2, "an artifact");
            let m = t.battlefield(P0, "Memnite");
            dying(t, m, 1);
            assert_eq!(n1(t, b), 3, "an artifact creature, once");
            // Two at the same time: one trigger each.
            let v: Vec<_> = ["Memnite", "Ornithopter"]
                .map(|c| t.battlefield(P1, c))
                .to_vec();
            wrath(t, &v);
            assert_eq!(n1(t, b), 5);
            dying(t, e, 0);
            assert_eq!(n1(t, b), 5, "another");
        }),
        // "Whenever another creature dies, put a +1/+1 counter on Venom. If that creature was
        // a Villain, draw a card."
        ("Venom, Eddie Brock", |t, n| {
            cr!("121.1", "608.2h");
            let v = t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            dying(t, r, 0);
            let x = t.battlefield(P0, "Kingpin's Enforcers");
            goes(t, x, Zone::Exile, 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            dying(t, b, 1);
            assert_eq!((n1(t, v), t.hand_size(P0)), (1, 0), "not a Villain");
            let x = t.battlefield(P1, "Kingpin's Enforcers");
            dying(t, x, 1);
            assert_eq!((n1(t, v), t.hand_size(P0)), (2, 1), "an opponent's too");
            assert_eq!(t.hand_size(P1), 0);
            dying(t, v, 0);
        }),
        // "Whenever another creature you control dies, put a +1/+1 counter on Uglúk. If that
        // creature was a Goblin or Orc, put two +1/+1 counters on Uglúk instead."
        ("Uglúk of the White Hand", |t, n| {
            cr!("608.2h", "614.15");
            let u = t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            dying(t, r, 0);
            let x = t.battlefield(P1, "Goblin Piker");
            dying(t, x, 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            dying(t, b, 1);
            assert_eq!(n1(t, u), 1, "neither");
            let g = t.battlefield(P0, "Goblin Piker");
            dying(t, g, 1);
            assert_eq!(n1(t, u), 3, "a Goblin: two instead of one");
            let o = t.battlefield(P0, "Ironclaw Orcs");
            dying(t, o, 1);
            assert_eq!(n1(t, u), 5, "an Orc");
            // An Orc himself: not another creature.
            dying(t, u, 0);
        }),
        // "Flying"
        // "Whenever another creature you control with flying dies, put a +1/+1 counter on
        // target creature you control."
        ("Shadewing Laureate", |t, n| {
            cr!("115.1d");
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let x = t.battlefield(P0, "Grizzly Bears");
            dying(t, x, 0);
            let x = t.battlefield(P1, "Suntail Hawk");
            dying(t, x, 0);
            // A Vehicle with flying that isn't a creature.
            let x = t.battlefield(P0, "Smuggler's Copter");
            dying(t, x, 0);
            let x = t.battlefield(P0, "Suntail Hawk");
            aim(t, b);
            dying(t, x, 1);
            offers(t, &[obj(s), obj(b)], &[obj(theirs), obj(ring)]);
            assert_eq!(ns(t, [b, s, theirs]), [1, 0, 0]);
            // Itself has flying: not another creature.
            dying(t, s, 0);
        }),
        // "Whenever another nontoken creature you control dies, put a +1/+1 counter on target
        // creature and goad it."
        ("Bhaal, Lord of Murder", |t, n| {
            cr!("115.1d", "701.15a", "701.15b");
            *t = TestGame::new(3);
            let b = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let tok = makes_tokens(t, P0, "Raise the Alarm")[0];
            dying(t, tok, 0);
            let x = t.battlefield(P0, "Bonesplitter");
            dying(t, x, 0);
            let x = t.battlefield(P1, "Grizzly Bears");
            dying(t, x, 0);
            let x = t.battlefield(P0, "Grizzly Bears");
            aim(t, w);
            dying(t, x, 1);
            offers(t, &[obj(b), obj(w), obj(g)], &[obj(ring), pl(P1)]);
            assert_eq!(ns(t, [w, g, b]), [1, 0, 0]);
            t.advance_to(P1, Step::BeginningOfCombat);
            assert!(!legal_attack(t, &[]), "the Wurm attacks if able");
            assert!(!legal_attack(t, &[(w, pl(P0))]), "another player than you");
            assert!(legal_attack(t, &[(w, pl(P2))]));
            at(t, P0, Step::Upkeep);
            t.advance_to(P1, Step::BeginningOfCombat);
            assert!(legal_attack(t, &[]), "until your next turn");
            assert!(legal_attack(t, &[(w, pl(P0))]));
            dying(t, b, 0);
        }),
        // "Whenever this creature or another creature you control dies, put a +1/+1 counter
        // on target creature you control."
        ("Odric's Outrider", |t, n| {
            cr!("115.1d");
            let o = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let x = t.battlefield(P1, "Grizzly Bears");
            dying(t, x, 0);
            let x = t.battlefield(P0, "Bonesplitter");
            dying(t, x, 0);
            let x = t.battlefield(P0, "Grizzly Bears");
            aim(t, o);
            dying(t, x, 1);
            offers(t, &[obj(o), obj(b)], &[obj(theirs), obj(ring)]);
            assert_eq!(ns(t, [o, b]), [1, 0], "another creature");
            aim(t, b);
            dying(t, o, 1);
            offers(t, &[obj(b)], &[obj(theirs), obj(o)]);
            assert_eq!(n1(t, b), 1, "this creature");
        }),
        // "Whenever an instant or sorcery card leaves your graveyard, put a +1/+1 counter on
        // this creature."
        ("Murktide Regent", |t, n| {
            cr!("603.2c");
            let m = t.battlefield(P0, n);
            let x = t.graveyard(P0, "Grizzly Bears");
            goes(t, x, Zone::Exile, 0);
            let x = t.graveyard(P1, "Lightning Bolt");
            goes(t, x, Zone::Exile, 0);
            let x = t.battlefield(P0, "Sol Ring");
            goes(t, x, Zone::Exile, 0);
            let x = t.hand(P0, "Lightning Bolt");
            goes(t, x, Zone::Exile, 0);
            let x = t.graveyard(P0, "Lightning Bolt");
            goes(t, x, Zone::Exile, 1);
            assert_eq!(n1(t, m), 1, "an instant card");
            let x = t.graveyard(P0, "Divination");
            goes(t, x, Zone::Hand(P0), 1);
            assert_eq!(n1(t, m), 2, "a sorcery card, to any zone");
            // Three cards at once, two of them instants or sorceries.
            for c in ["Lightning Bolt", "Divination", "Grizzly Bears"] {
                t.graveyard(P0, c);
            }
            let crypt = t.battlefield(P0, "Tormod's Crypt");
            act(t, P0, crypt, "exile target player's graveyard", &[pl(P0)]).unwrap();
            t.resolve_all();
            assert_eq!(t.graveyard_size(P0), 0, "the Crypt too");
            assert_eq!(n1(t, m), 4, "one for each card");
        }),
        ("Murktide Regent", |t, n| {
            cr!("702.66a", "614.1c");
            ruling!(
                "Murktide Regent",
                "Murktide Regent's mana value is 7 even if you exiled three cards to cast it."
            );
            // "This creature enters with a +1/+1 counter on it for each instant and sorcery
            // card exiled with it": those cards left the graveyard before it entered.
            let ids = ["Lightning Bolt", "Divination", "Grizzly Bears"].map(|c| t.graveyard(P0, c));
            t.lands(P0, "Island", 4);
            let c = t.hand(P0, n);
            t.answer_choose(P0, &ids.map(obj));
            let s = cast_card_as(t, P0, c, CastMethod::Normal, &[], 0);
            assert_eq!(t.obj_now(s).chars.mana_value(), 7);
            t.resolve_all();
            assert_eq!(t.graveyard_size(P0), 0);
            assert_eq!((n1(t, s), t.pt(s)), (2, (5, 5)));
        }),
    ]);
}
