//! Structure-coverage tests (item `verified-gap-6`), continued from `vg6d_exile_1`: abilities
//! that trigger when a permanent enters, attacks or deals damage, or when a spell is cast or a
//! card is drawn, and exile something (for a while, for its owner to play, or for good), each
//! alone keeping a round-trip card from being verified.

use super::vg6d_common::*;
use mtg_engine::game::{GameConfig, Variant};

/// A creature, an artifact, an instant and a land card in `p`'s graveyard.
fn yard(t: &mut TestGame, p: PlayerId) -> [ObjectId; 4] {
    ["Hill Giant", "Sol Ring", "Shock", "Forest"].map(|c| t.graveyard(p, c))
}

#[test]
fn it_enters_and_you_may_exile_cards() {
    cr!("603.6a", "603.3d");
    cases(&[
        // "When this creature enters, target opponent reveals their hand. You choose a green or
        // white creature card from it and exile that card."
        ("Lifebane Zombie", |_, n| {
            cr!("701.20a", "105.2");
            let t = &mut TestGame::new(3);
            for p in [P0, P1] {
                t.hand(p, "Grizzly Bears");
            }
            let v = ["Grizzly Bears", "Savannah Lions", "Watchwolf"].map(|c| t.hand(P2, c));
            for c in ["Hill Giant", "Giant Growth", "Memnite", "Holy Strength"] {
                t.hand(P2, c);
            }
            came_at(t, n, &[pl(P2)]);
            offered(t, &[pl(P1), pl(P2)]);
            t.answer_choose(P0, &[obj(v[1])]);
            res(t, &["Savannah Lions@H2 -> X"]);
            chose(t, P0, (1, 1), &objs(&v));
            assert_eq!(revealed_by(t), [P2]);
            only_asked_p0(t);
            // No such card.
            empty_hand(t, P1);
            t.hand(P1, "Hill Giant");
            came_at(t, n, &[pl(P1)]);
            res(t, &[]);
        }),
        // "When Victor Timely enters, you may cast target artifact, instant, or sorcery card
        // with mana value 4 or less from your graveyard without paying its mana cost. If that
        // spell would be put into your graveyard, exile it instead."
        ("Victor Timely, Wily Tycoon", |t, n| {
            cr!("608.2g", "118.9", "614.1a");
            let a = yard(t, P0);
            yard(t, P1);
            let c = t.graveyard(P0, "Concentrate");
            for x in ["Tidings", "Honor of the Pure"] {
                t.graveyard(P0, x);
            }
            came_at(t, n, &[obj(c)]);
            offered(t, &objs(&[a[1], a[2], c]));
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            res1_may(t, true, &["Concentrate@G0 -> S"]);
            // Victor leaves in response: the spell is exiled all the same.
            {
                let f = &mut fork(t);
                let v = f.named_on_battlefield(n)[0];
                vanish(f, v);
                res(f, &["Concentrate@S -> X", "3x Filler@L0 -> H0"]);
            }
            let mut f = fork(t);
            res(t, &["Concentrate@S -> X", "3x Filler@L0 -> H0"]);
            // It's countered.
            let spell = f.g.current(c);
            let no = pay(&mut f, P1, "Counterspell");
            f.cast(P1, no).target(spell).go();
            f.resolve();
            assert_eq!(f.zone(c), Zone::Exile);
            // A permanent spell: the artifact isn't put into the graveyard as a spell.
            let v = t.named_on_battlefield(n)[0];
            vanish(t, v);
            came_at(t, n, &[obj(a[1])]);
            res1_may(t, true, &["Sol Ring@G0 -> S"]);
            res(t, &["Sol Ring@S -> B0"]);
            moves(t, a[1], Zone::Graveyard(P0));
            assert_eq!(t.zone(a[1]), Zone::Graveyard(P0));
        }),
        // "When this creature enters, you may exile target creature card from a graveyard. If
        // you do, you gain 2 life."
        ("Carrion Imp", |t, n| {
            cr!("608.2b");
            let (a, b) = (yard(t, P0), yard(t, P1));
            came_at(t, n, &[obj(b[0])]);
            offered(t, &objs(&[a[0], b[0]]));
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            let mut f = fork(t);
            moves_only(&mut f, b[0], Zone::Hand(P1));
            res(&mut f, &[]);
            res_may(t, true, &["Hill Giant@G1 -> X", "P0 life +2"]);
        }),
        // "When this creature enters, you may exile two creature cards from your graveyard. If
        // you do, draw a card."
        ("Skywarp Skaab", |t, n| {
            cr!("608.2c", "118.3", "118.12");
            yard(t, P1);
            let a = yard(t, P0);
            t.graveyard(P1, "Craw Wurm");
            // One creature card isn't enough.
            came(t, n);
            res(t, &[]);
            let v = ["Memnite", "Craw Wurm"].map(|c| t.graveyard(P0, c));
            came(t, n);
            assert_eq!(aimed(t), 0, "no target");
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            t.answer_choose(P0, &objs(&[a[0], v[1]]));
            res_may(
                t,
                true,
                &["Hill Giant@G0 -> X", "Craw Wurm@G0 -> X", "Filler@L0 -> H0"],
            );
            chose(t, P0, (2, 2), &objs(&[a[0], v[0], v[1]]));
        }),
        // "When this creature enters, you may put a card an opponent owns from exile into that
        // player's graveyard. If you do, return target instant or sorcery card from your
        // graveyard to your hand."
        ("Ulamog's Reclaimer", |_, n| {
            cr!("118.3", "118.11", "118.12");
            ruling!("Ulamog's Reclaimer", "you can still put an exiled card into its opponent's graveyard. The card becomes a new object and remains in exile.");
            let t = &mut TestGame::new(3);
            let a = yard(t, P0);
            yard(t, P1);
            let d = t.graveyard(P0, "Divination");
            t.exile(P0, "Shock");
            let (b, c) = (t.exile(P1, "Shock"), t.exile(P2, "Forest"));
            came_at(t, n, &[obj(d)]);
            offered(t, &objs(&[a[2], d]));
            let f = &mut fork(t);
            res_may(f, false, &[]);
            let f = &mut fork(t);
            f.answer_choose(P0, &[obj(c)]);
            res_may(f, true, &["Forest@X -> G2", "Divination@G0 -> H0"]);
            chose(f, P0, (1, 1), &objs(&[b, c]));
            // "If a card would be put into an opponent's graveyard from anywhere, exile it
            // instead."
            let f = &mut fork(t);
            f.battlefield(P0, "Leyline of the Void");
            f.answer_choose(P0, &[obj(c)]);
            res_may(f, true, &["Forest@X -> X", "Divination@G0 -> H0"]);
            // There's no such card in exile.
            for x in [b, c] {
                moves_only(t, x, Zone::Hand(P1));
            }
            res(t, &[]);
        }),
        // "Exploit. When this creature exploits a creature, each opponent exiles a card from
        // their hand."
        ("Mindleech Ghoul", |_, n| {
            cr!("702.110a", "702.110b", "101.4");
            let t = &mut TestGame::new(3);
            let m = t.battlefield(P0, "Memnite");
            for p in [P0, P1, P2] {
                t.hand(p, "Shock");
                t.hand(p, "Forest");
            }
            let hands: Vec<_> = [P1, P2]
                .iter()
                .map(|p| t.g.player(*p).hand.clone())
                .collect();
            enters_n(t, n, 1);
            let mut f = fork(t);
            may_sac(&mut f, None);
            f.resolve();
            stacked(&mut f, 0, "it exploited nothing");
            may_sac(t, Some(m));
            t.resolve();
            stacked(t, 1, "it exploited the Memnite");
            {
                let f = &mut fork(t);
                empty_hand(f, P2);
                f.answer_choose(P1, &[obj(hands[0][1])]);
                res(f, &["Forest@H1 -> X"]);
                chose(f, P1, (1, 1), &objs(&hands[0]));
            }
            t.answer_choose(P1, &[obj(hands[0][0])]);
            t.answer_choose(P2, &[obj(hands[1][1])]);
            res(t, &["Shock@H1 -> X", "Forest@H2 -> X"]);
            chose(t, P2, (1, 1), &objs(&hands[1]));
            let who: Vec<PlayerId> = t
                .asked()
                .into_iter()
                .filter(|(_, d)| matches!(d, Decision::ChooseEntities { .. }))
                .map(|(p, _)| p)
                .collect();
            assert!(who.ends_with(&[P1, P2]), "in turn order: {who:?}");
        }),
    ]);
}

#[test]
fn something_enters_or_leaves_and_something_is_exiled() {
    cr!("603.2", "603.3d");
    cases(&[
        // "When Oathkeeper is put into a graveyard from the battlefield, exile equipped
        // creature."
        ("Oathkeeper, Takeno's Daisho", |t, n| {
            cr!("603.10a", "700.4");
            let g = t.battlefield(P1, "Hill Giant");
            let e = t.battlefield(P0, n);
            let o = t.battlefield(P0, "Leonin Scimitar");
            attach(t, o, g);
            dying(&mut fork(t), e, 1);
            attach(t, e, g);
            dying(t, o, 0);
            goes(&mut fork(t), e, Zone::Exile, 0);
            die_n(t, e, 1);
            res(t, &["Hill Giant@1 -> X"]);
            // Attached to nothing.
            let e = t.battlefield(P0, n);
            t.battlefield(P1, "Hill Giant");
            die_n(t, e, 1);
            res(t, &[]);
        }),
        // "When Creeping Chill is put into your graveyard from your library, you may exile it.
        // If you do, Creeping Chill deals 3 damage to each opponent and you gain 3 life."
        ("Creeping Chill", |_, n| {
            cr!("603.6", "119.3", "118.3", "118.12");
            ruling!("Creeping Chill", "In a Two-Headed Giant game, Creeping Chill causes the opposing team to lose 6 life and you gain 3 life.");
            {
                let config = GameConfig {
                    variant: Variant::TwoHeadedGiant,
                    teams: Some(vec![0, 0, 1, 1]),
                    ..Default::default()
                };
                let t = &mut TestGame::with_config(4, config);
                let was = lives(t);
                t.library_top(P0, n);
                t.g.mill(P0, 1);
                stacked(t, 1, "it was milled");
                t.answer_yes(P0, true);
                t.resolve_all();
                let now = lives(t);
                assert_eq!(now[2] - was[2], -6, "the opposing team");
                assert_eq!(now[0] - was[0], 3, "P0's team");
            }
            let t = &mut TestGame::new(3);
            discards_plainly(t, n);
            for z in [Zone::Hand(P0), Zone::Exile] {
                let c = t.library_top(P0, n);
                goes(t, c, z, 0);
            }
            {
                let f = &mut fork(t);
                f.library_top(P1, n);
                f.g.mill(P1, 1);
                stacked(f, 1, "P1 milled one: it's P1's ability");
                let want = [
                    "Creeping Chill@G1 -> X",
                    "P0 life -3",
                    "P1 life +3",
                    "P2 life -3",
                ];
                res_who(f, &[(P1, true)], &want);
            }
            let b = t.battlefield(P0, "Sol Ring");
            goes(t, b, Zone::Graveyard(P0), 0);
            cast_n(t, P0, n, &[], 0);
            t.resolve();
            stacked(t, 0, "it was put there from the stack");
            assert_eq!(lives(t), [23, 17, 17]);
            let e = t.exile(P0, n);
            goes(t, e, Zone::Graveyard(P0), 0);
            let c = t.library_top(P0, n);
            t.g.mill(P0, 2);
            stacked(t, 1, "it was milled");
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            let mut f = fork(t);
            res_may(
                &mut f,
                true,
                &[
                    "Creeping Chill@G0 -> X",
                    "P0 life +3",
                    "P1 life -3",
                    "P2 life -3",
                ],
            );
            let by = [t.g.current(c), f.g.current(c)].map(|s| dealt(&f, s, pl(P2)));
            assert_eq!(by.iter().sum::<u32>(), 3, "its damage");
            moves_only(t, c, Zone::Hand(P0));
            res(t, &[]);
        }),
        // "Landfall — Whenever a land you control enters, exile up to one other target creature
        // you control. Return that card to the battlefield under its owner's control at the
        // beginning of the next end step."
        ("Chief Kyle, Transporter Tech", |t, n| {
            cr!("603.7b", "400.7", "111.7");
            ruling!("Chief Kyle, Transporter Tech", "If a token is exiled this way, it will cease to exist and won't return to the battlefield.");
            ruling!("Chief Kyle, Transporter Tech", "A landfall ability triggers whenever a land you control enters for any reason. It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control.");
            ruling!("Chief Kyle, Transporter Tech", "A landfall ability doesn't trigger if a permanent already on the battlefield becomes a land.");
            ruling!("Chief Kyle, Transporter Tech", "Auras attached to the exiled creature will be put into their owners' graveyards. Equipment attached to the exiled creature will become unattached and remain on the battlefield. Any counters on the exiled creature will cease to exist.");
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            let k = token(t, P0);
            let w = t.battlefield(P0, "Watchwolf");
            t.battlefield(P0, n);
            enters(t, P1, "Forest", 0);
            enters(t, P0, "Sol Ring", 0);
            {
                // "Enchanted permanent is a colorless Forest land."
                let f = &mut fork(t);
                let s = f.battlefield(P0, "Song of the Dryads");
                attach(f, s, a.ring);
                assert!(f.obj_now(a.ring).is(CardType::Land));
                stacked(f, 0, "a permanent became a land");
            }
            {
                let f = &mut fork(t);
                f.answer_targets(P0, &[]);
                enters_n(f, "Forest", 1);
                offered_n(f, (0, 1), &objs(&[a.bear, g, k, w]));
                res(f, &[]);
            }
            // P0 plays one.
            let l = t.hand(P0, "Island");
            aim(t, g);
            t.play_land(P0, l).expect("a land is played");
            stacked(t, 1, "a land was played");
            let off = dressed(t, g);
            res(t, &["Hill Giant@0 -> X", off[0], off[1]]);
            until_end_of(t, P0, &["Hill Giant@X -> B1"]);
            jump(t, P1);
            aim(t, k);
            enters_n(t, "Forest", 1);
            res(t, &["Soldier Token@0 -> gone"]);
        }),
        // "Whenever a nontoken creature leaves the battlefield, exile all tokens with the same
        // name as that creature."
        ("Dual Nature", |t, n| {
            cr!("201.2a", "603.10a");
            t.battlefield(P0, n);
            let g = enters(t, P0, "Hill Giant", 1);
            enters(t, P1, "Hill Giant", 1);
            enters(t, P1, "Grizzly Bears", 1);
            assert_eq!(t.named_on_battlefield("Hill Giant").len(), 4);
            let ring = t.battlefield(P0, "Sol Ring");
            goes(t, ring, Zone::Graveyard(P0), 0);
            // Not a token.
            let bears = t.named_on_battlefield("Grizzly Bears");
            let tok = *bears
                .iter()
                .find(|b| t.obj(**b).is_token())
                .expect("a token");
            goes(&mut fork(t), tok, Zone::Exile, 0);
            let bear = *bears
                .iter()
                .find(|b| !t.obj(**b).is_token())
                .expect("the card");
            {
                let f = &mut fork(t);
                f.g.move_object(bear, Zone::Exile, MoveCause::Effect, None);
                stacked(f, 1, "a creature of P1's left");
                res(f, &["Grizzly Bears@1 -> gone"]);
            }
            // The name it had on the battlefield: a Clone that was a Hill Giant.
            {
                let f = &mut fork(t);
                f.answer_yes(P0, true);
                f.answer_choose(P0, &[obj(g)]);
                let c = enters(f, P0, "Clone", 1);
                assert_eq!(f.named_on_battlefield("Hill Giant").len(), 6);
                f.g.move_object(c, Zone::Graveyard(P0), MoveCause::Effect, None);
                stacked(f, 1, "it left");
                res(f, &["2x Hill Giant@0 -> gone", "Hill Giant@1 -> gone"]);
            }
            for z in [Zone::Hand(P0), Zone::Graveyard(P0), Zone::Exile] {
                let f = &mut fork(t);
                f.g.move_object(g, z, MoveCause::Effect, None);
                stacked(f, 1, "a Giant left");
                res(f, &["Hill Giant@0 -> gone", "Hill Giant@1 -> gone"]);
                assert_eq!(f.named_on_battlefield("Hill Giant").len(), 1);
            }
        }),
        // "Constellation — Whenever this enchantment or another enchantment you control enters,
        // exile target nonenchantment permanent. Return that card to the battlefield under its
        // owner's control at the beginning of the next end step."
        ("Skybind", |t, n| {
            cr!("603.7b", "400.7", "608.3b", "702.103e");
            ruling!("Skybind", "Enchantments with other card types, such as enchantment creatures, will also cause constellation abilities to trigger.");
            ruling!(
                "Skybind",
                "each constellation ability of permanents you control will trigger."
            );
            ruling!("Skybind", "An Aura spell without bestow that has an illegal target when it tries to resolve won't resolve and will be put into its owner's graveyard. It won't enter the battlefield and constellation abilities won't trigger. An Aura spell with bestow won't be countered this way. It will revert to being an enchantment creature and resolve, entering the battlefield and triggering constellation abilities.");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P0, "Hill Giant");
            give(t, g, P1);
            aim(t, g);
            enters_n(t, n, 1);
            let of = |z: &Zoo| vec![z.bear, z.ring, z.land, z.jace];
            offered(t, &objs(&[of(&a), of(&b), vec![g]].concat()));
            res(t, &["Hill Giant@1 -> X"]);
            until_end_of(t, P0, &["Hill Giant@X -> B0"]);
            enters(t, P1, "Honor of the Pure", 0);
            enters(t, P0, "Hill Giant", 0);
            enters_n(&mut fork(t), "Glare of Subdual", 1);
            {
                let f = &mut fork(t);
                f.battlefield(P0, n);
                enters_n(f, "Nyxborn Triton", 2);
            }
            // Auras whose target left: one without bestow, one with.
            fresh(t);
            {
                let f = &mut fork(t);
                let s = cast_n(f, P0, "Holy Strength", &[obj(a.bear)], 0);
                vanish(f, a.bear);
                f.resolve();
                stacked(f, 0, "it didn't resolve");
                assert_eq!(f.zone(s), Zone::Graveyard(P0));
            }
            {
                let f = &mut fork(t);
                f.lands(P0, "Island", 5);
                let c = f.hand(P0, "Nyxborn Triton");
                let how = CastMethod::Keyword(K::Bestow);
                let s = cast_card_as(f, P0, c, how, &[obj(a.bear)], 0);
                vanish(f, a.bear);
                f.resolve();
                assert!(f.on_battlefield(s) && f.obj_now(s).is_creature());
                stacked(f, 1, "it entered");
            }
            jump(t, P1);
            aim(t, b.land);
            enters_n(t, "Nyxborn Triton", 1);
            res(t, &["Forest@1 -> X"]);
            until_end_of(t, P1, &["Forest@X -> B1"]);
        }),
        // "Whenever Umbris or another Nightmare or Horror you control enters, target opponent
        // exiles cards from the top of their library until they exile a land card."
        ("Umbris, Fear Manifest", |_, n| {
            let t = &mut TestGame::new(3);
            stack_library(t, P1, &["Forest", "Shock"]);
            stack_library(
                t,
                P2,
                &["Shock", "Hill Giant", "Sol Ring", "Taiga", "Shock"],
            );
            t.answer_targets(P0, &[pl(P2)]);
            let u = enters_n(t, n, 1);
            offered(t, &[pl(P1), pl(P2)]);
            let ex = [
                "Shock@L2 -> X",
                "Hill Giant@L2 -> X",
                "Sol Ring@L2 -> X",
                "Taiga@L2 -> X",
            ];
            res(t, &[&ex[..], &["Umbris, Fear Manifest@0 5/5"]].concat());
            assert_eq!(t.pt(u), (5, 5));
            enters(t, P0, "Tawnos, Urza's Apprentice", 0);
            jump(t, P1);
            enters(t, P1, "Nightmare", 0);
            // A Horror, then a Nightmare.
            t.answer_targets(P0, &[pl(P1)]);
            enters_n(t, "Nether Horror", 1);
            res(t, &["Forest@L1 -> X", "Umbris, Fear Manifest@0 6/6"]);
            t.answer_targets(P0, &[pl(P1)]);
            let nm = t.hand(P0, "Fear of Missing Out");
            put_in(t, nm, 2);
            t.answer_targets(P0, &[pl(P1)]);
            enters_n(t, "Gloom Pangolin", 1);
        }),
        // "Whenever this creature or another Warrior you control enters, you may exile target
        // creature card from a graveyard. If you do, you gain 1 life."
        ("Mardu Woe-Reaper", |t, n| {
            cr!("608.2b", "608.2c");
            let (a, b) = (yard(t, P0), yard(t, P1));
            aim(t, b[0]);
            enters_n(t, n, 1);
            offered(t, &objs(&[a[0], b[0]]));
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            let f = &mut fork(t);
            moves_only(f, b[0], Zone::Hand(P1));
            res(f, &[]);
            res_may(t, true, &["Hill Giant@G1 -> X", "P0 life +1"]);
            enters(t, P0, "Hill Giant", 0);
            jump(t, P1);
            enters(t, P1, "Goblin Piker", 0);
            aim(t, a[0]);
            enters_n(t, "Goblin Piker", 1);
            res_may(t, true, &["Hill Giant@G0 -> X", "P0 life +1"]);
        }),
        // "IV — You may exile a nontoken creature you control. When you do, exile all Warriors."
        ("The War Games", |t, n| {
            cr!("715.2b", "603.12");
            let s = t.battlefield(P0, n);
            zoo(t, P1);
            let a = zoo(t, P0);
            token(t, P0);
            t.battlefield(P1, "Goblin Piker");
            copy_token(t, P1, "Goblin Piker");
            let w = t.battlefield(P0, "Goblin Piker");
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            // (A Firdoch Core is a Warrior too, not a creature.)
            t.battlefield(P1, "Firdoch Core");
            lore(t, s, 3);
            jump(t, P1);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            // (The Saga is sacrificed once its last chapter has resolved.)
            let done = "The War Games@0 -> G0";
            let mut f = fork(t);
            res1_may(&mut f, false, &[done]);
            stacked(&mut f, 0, "P0 didn't");
            t.answer_choose(P0, &[obj(a.bear)]);
            res1_may(t, true, &["Grizzly Bears@0 -> X", done]);
            stacked(t, 1, "P0 did");
            chose(t, P0, (1, 1), &objs(&[a.bear, w, g]));
            res(
                t,
                &[
                    "Goblin Piker@0 -> X",
                    "Goblin Piker@1 -> X",
                    "Goblin Piker@1 -> gone",
                    "Firdoch Core@1 -> X",
                ],
            );
            only_asked_p0(t);
        }),
    ]);
}

/// `id` is destroyed or returned to its owner's hand (or would be).
fn dying_or_bounced(t: &mut TestGame, id: ObjectId, dies: bool) {
    if dies {
        t.g.destroy(id, None);
    } else {
        t.g.move_object(id, Zone::Hand(P0), MoveCause::Effect, None);
    }
    t.resolve_all();
}

/// "Whenever a source you control deals noncombat damage to an opponent, you may exile that
/// many cards from the top of your library. You may play those cards this turn."
fn courage(n: &str) {
    cr!("120.1", "601.3", "611.2a");
    let t = &mut TestGame::new(3);
    let c = t.battlefield(P0, n);
    let (g, h) = (
        t.battlefield(P0, "Hill Giant"),
        t.battlefield(P1, "Hill Giant"),
    );
    pings_n(t, g, pl(P0), 0);
    pings_n(t, g, obj(h), 0);
    pings_n(t, h, pl(P2), 0);
    pings_n(&mut fork(t), c, pl(P2), 1);
    // An attacking creature's damage that isn't combat damage; then its combat damage.
    attack_n(t, &[g], 0);
    pings_n(&mut fork(t), g, pl(P1), 1);
    end_combat(t);
    fresh(t);
    strikes(t, P1, &[g], 0);
    fresh(t);
    let v = stack_library(t, P0, &["Divination", "Forest", "Shock", "Memnite"]);
    t.g.deal_damage(g, pl(P2), 3, false);
    stacked(t, 1, "a source dealt 3 damage");
    let mut f = fork(t);
    res_may(&mut f, false, &[]);
    {
        // P1 owns and controls the permanent by the time P0's ability resolves.
        let f = &mut fork(t);
        f.g.obj_mut(c).owner = P1;
        give(f, c, P1);
        f.answer_yes(P0, true);
        f.resolve_all();
        plays_normally(f, v[0], v[2], v[1]);
    }
    res_may(
        t,
        true,
        &["Divination@L0 -> X", "Forest@L0 -> X", "Shock@L0 -> X"],
    );
    plays_normally(t, v[0], v[2], v[1]);
    costs(t, P0, v[0], &[ManaType::C, ManaType::C, ManaType::U]);
    assert!(!playable(t, P0, v[3]));
    t.advance_to(P0, Step::PostcombatMain);
    assert!(playable(t, P0, v[0]));
    // (Not a permission that lasts until P0's next turn, or for P1's.)
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!playable(t, P0, v[2]), "an instant");
    fresh(t);
    assert!(!playable(t, P0, v[0]) && !playable(t, P0, v[1]));
    // A source that isn't a permanent, in P1's turn (and one of P1's).
    jump(t, P1);
    cast_n(t, P1, "Shock", &[pl(P2)], 0);
    t.resolve();
    stacked(t, 0, "a spell of P1's dealt damage");
    let v = stack_library(t, P0, &["Shock", "Sol Ring", "Memnite"]);
    cast_n(t, P0, "Shock", &[pl(P1)], 0);
    t.resolve();
    stacked(t, 1, "a spell dealt 2 damage");
    res_may(t, true, &["Shock@L0 -> X", "Sol Ring@L0 -> X"]);
    assert!(playable(t, P0, v[0]) && !playable(t, P1, v[0]));
    assert!(!playable(t, P0, v[1]), "an artifact in P1's turn");
}

#[test]
fn damage_or_a_spell_cast_exiles_cards_to_play_or_a_permanent_for_a_while() {
    cr!("603.2");
    cases(&[
        ("Thor, Guardian of Midgard", |_, n| courage(n)),
        ("Virtue of Courage // Embereth Blaze", |_, n| {
            ruling!("Virtue of Courage // Embereth Blaze", "Any other damage is noncombat damage, even if it's dealt during a combat phase by an attacking or blocking creature.");
            ruling!(
                "Virtue of Courage // Embereth Blaze",
                "You pay all costs and follow all normal timing rules for a card played this way."
            );
            courage(n)
        }),
        // "Whenever you cast a creature spell, exile up to one other target creature you
        // control, then return that card to the battlefield under its owner's control."
        ("Flickering Hound", |t, n| {
            cr!("601.2i", "111.7");
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            t.battlefield(P0, n);
            casts(t, P0, "Divination", &[], 0);
            p1_casts(t, "Memnite", &[], 0);
            enters(t, P0, "Forest", 0);
            aim(t, g);
            cast_n(t, P0, "Memnite", &[], 1);
            offered_n(t, (0, 1), &objs(&[a.bear, g]));
            tokens_alike(t, &["Hill Giant@0 -> B1", "Memnite@S -> B0"]);
            res1(t, &["Hill Giant@0 -> B1"]);
            stacked(t, 1, "the spell");
            t.resolve_all();
            casts(t, P0, "Sol Ring", &[], 0);
            t.answer_targets(P0, &[]);
            cast_n(t, P0, "Savannah Lions", &[], 1);
            res1(t, &[]);
        }),
        // "Whenever you cast a historic spell, return target nonland permanent card from your
        // graveyard to the battlefield. It gains haste. Exile it at the beginning of the next
        // end step. If it would leave the battlefield, exile it instead of putting it anywhere
        // else."
        ("Moira and Teshar", |t, n| {
            cr!("700.6", "603.7b", "702.10b", "614.1a");
            let a = yard(t, P0);
            yard(t, P1);
            t.battlefield(P0, n);
            casts(t, P0, "Savannah Lions", &[], 0);
            casts(t, P0, "Raise the Alarm", &[], 0);
            p1_casts(t, "Memnite", &[], 0);
            enters(t, P0, "Memnite", 0);
            for s in ["Memnite", "Isamaru, Hound of Konda", "History of Benalia"] {
                let f = &mut fork(t);
                aim(f, a[0]);
                cast_n(f, P0, s, &[], 1);
                offered(f, &objs(&[a[0], a[1]]));
                res1(f, &["Hill Giant@G0 -> B0"]);
                assert!(kw(f, a[0], K::Haste));
                f.clear_answers();
                f.resolve_all();
                attack_n(&mut fork(f), &[f.g.current(a[0])], 0);
                if s == "Memnite" {
                    // All of it lasts, should the exiling at the end step be countered, and
                    // whether or not Moira and Teshar are there.
                    let f2 = &mut fork(f);
                    trigger_at(f2, P0, Step::End, 1);
                    counter_top(f2);
                    let m = f2.named_on_battlefield(n)[0];
                    vanish(f2, m);
                    fresh(f2);
                    fresh(f2);
                    assert!(kw(f2, a[0], K::Haste));
                    let asked = yn(f2);
                    goes(f2, a[0], Zone::Library(P0), 0);
                    assert_eq!(f2.zone(a[0]), Zone::Exile);
                    assert_eq!(yn(f2), asked, "nobody may choose");
                    until_end_of(f, P0, &["Hill Giant@0 -> X"]);
                } else {
                    let g = f.g.current(a[0]);
                    dying_or_bounced(f, g, s == "History of Benalia");
                    assert_eq!(f.zone(g), Zone::Exile);
                }
            }
            aim(t, a[1]);
            cast_n(t, P0, "Memnite", &[], 1);
            res1(t, &["Sol Ring@G0 -> B0"]);
            t.resolve_all();
            // Again in the same turn, and in P1's: until the end step of that turn.
            cast_n(&mut fork(t), P0, "Memnite", &[], 1);
            jump(t, P1);
            aim(t, a[0]);
            cast_n(t, P0, "Shimmer Myr", &[], 1);
            res1(t, &["Hill Giant@G0 -> B0"]);
            t.resolve_all();
            trigger_at(t, P1, Step::End, 2);
            res(t, &["Hill Giant@0 -> X", "Sol Ring@0 -> X"]);
        }),
        // "Whenever you cast a noncreature spell, exile another target nonland, nontoken
        // permanent. Return that card to the battlefield under its owner's control at the
        // beginning of the next end step."
        ("Wiccan, Rising Magician", |t, n| {
            cr!("603.7b", "400.7");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            token(t, P1);
            t.battlefield(P0, n);
            casts(t, P0, "Memnite", &[], 0);
            casts(&mut fork(t), P0, "Savannah Lions", &[], 0);
            p1_casts(t, "Divination", &[], 0);
            let m = t.named_on_battlefield("Memnite")[0];
            aim(t, g);
            cast_n(t, P0, "Divination", &[], 1);
            let of = |z: &Zoo| vec![z.bear, z.ring, z.seal, z.jace];
            offered_nontoken_n(t, (1, 1), &objs(&[of(&a), of(&b), vec![g, m]].concat()));
            res1(t, &["Hill Giant@0 -> X"]);
            stacked(t, 1, "the spell");
            t.resolve_all();
            cast_n(&mut fork(t), P0, "Divination", &[], 1);
            until_end_of(t, P0, &["Hill Giant@X -> B1"]);
            // In P1's turn: until the end step of that turn.
            jump(t, P1);
            aim(t, a.ring);
            cast_n(t, P0, "Shock", &[pl(P1)], 1);
            res1(t, &["Sol Ring@0 -> X"]);
            t.resolve_all();
            until_end_of(t, P1, &["Sol Ring@X -> B0"]);
        }),
        // "Whenever you cast your second spell each turn, exile cards from the top of your
        // library until you exile a nonland card. You may cast that card without paying its mana
        // cost."
        ("Wanda's Vision", |t, n| {
            cr!("608.2g", "118.9");
            t.battlefield(P0, n);
            t.library_top(P0, "Shock");
            stack_library(t, P0, &["Forest", "Taiga", "Divination"]);
            stack_library(t, P1, &["Forest"]);
            jump(t, P1);
            casts(t, P1, "Memnite", &[], 0);
            casts(t, P1, "Memnite", &[], 0);
            jump(t, P0);
            casts(t, P0, "Memnite", &[], 0);
            cast_n(t, P0, "Memnite", &[], 1);
            let ex = ["Forest@L0 -> X", "Taiga@L0 -> X"];
            let mut f = fork(t);
            res1_may(&mut f, false, &[&ex[..], &["Divination@L0 -> X"]].concat());
            f.resolve_all();
            assert!(!f.g.exile.iter().any(|c| playable(&f, P0, *c)));
            res1_may(t, true, &[&ex[..], &["Divination@L0 -> S"]].concat());
            stacked(t, 2, "Divination above the Memnite");
            t.resolve_all();
            // It was the third spell; then a fourth.
            casts(t, P0, "Memnite", &[], 0);
            // In each turn, an opponent's too.
            next_main(t, P1);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            cast_n(t, P0, "Shock", &[pl(P1)], 1);
        }),
        // "Whenever you cast your second spell each turn, exile up to one target creature you
        // control, then return it to the battlefield under its owner's control."
        ("Oji, the Exquisite Blade", |t, n| {
            cr!("400.7", "111.7");
            ruling!("Oji, the Exquisite Blade", "If a token is exiled this way, it will cease to exist and won't return to the battlefield.");
            ruling!("Oji, the Exquisite Blade", "Auras attached to the exiled creature will be put into their owners' graveyards. Any Equipment will become unattached and remain on the battlefield. Any counters on the exiled creature will cease to exist.");
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            let ks = soldiers(t, P0);
            fresh(t);
            let o = t.battlefield(P0, n);
            jump(t, P1);
            casts(t, P1, "Divination", &[], 0);
            casts(t, P1, "Divination", &[], 0);
            jump(t, P0);
            casts(t, P0, "Divination", &[], 0);
            for (at, mut want) in [
                (vec![g], vec!["Hill Giant@0 -> B1"]),
                (vec![ks[0]], vec!["Soldier Token@0 -> gone"]),
                (vec![], vec![]),
            ] {
                let f = &mut fork(t);
                f.answer_targets(P0, &objs(&at));
                cast_n(f, P0, "Divination", &[], 1);
                offered_n(f, (0, 1), &objs(&[a.bear, g, ks[0], ks[1], o]));
                if at == [g] {
                    want.extend(dressed(f, g));
                }
                res1(f, &want);
                f.resolve_all();
                casts(f, P0, "Divination", &[], 0);
                // In each turn.
                fresh(f);
                casts(f, P0, "Divination", &[], 0);
                f.answer_targets(P0, &[]);
                cast_n(f, P0, "Divination", &[], 1);
            }
        }),
        // "Whenever you discard a card, you may exile that card from your graveyard. If you do,
        // you may play that card this turn."
        ("Containment Construct", |t, n| {
            cr!("701.9a", "601.3", "611.2a", "118.3", "118.12");
            t.battlefield(P0, n);
            jump(t, P1);
            let c = t.hand(P1, "Shock");
            t.g.discard(P1, c, None);
            stacked(t, 0, "P1 discarded a card");
            jump(t, P0);
            t.g.mill(P0, 1);
            stacked(t, 0, "a card was milled");
            let c = t.hand(P0, "Divination");
            t.g.discard(P0, c, None);
            stacked(t, 1, "P0 discarded a card");
            {
                // P1 owns and controls the Construct by then.
                let f = &mut fork(t);
                let k = f.named_on_battlefield(n)[0];
                f.g.obj_mut(k).owner = P1;
                give(f, k, P1);
                res_may(f, true, &["Divination@G0 -> X"]);
                assert!(playable(f, P0, c) && !playable(f, P1, c));
            }
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            assert!(!playable(&f, P0, c));
            let mut f = fork(t);
            moves_only(&mut f, c, Zone::Hand(P0));
            res(&mut f, &[]);
            res_may(t, true, &["Divination@G0 -> X"]);
            costs(t, P0, c, &[ManaType::C, ManaType::C, ManaType::U]);
            // Two more in the same turn.
            let i = t.hand(P0, "Shock");
            t.g.discard(P0, i, None);
            stacked(t, 1, "P0 discarded a card");
            res_may(t, true, &["Shock@G0 -> X"]);
            let l = t.hand(P0, "Forest");
            t.g.discard(P0, l, None);
            stacked(t, 1, "P0 discarded a card");
            res_may(t, true, &["Forest@G0 -> X"]);
            plays_normally(t, c, i, l);
            t.advance_to(P0, Step::PostcombatMain);
            assert!(playable(t, P0, c));
            t.advance_to(P1, Step::PrecombatMain);
            assert!(!playable(t, P0, i));
            // P0 discards an instant in P1's turn.
            let i = t.hand(P0, "Shock");
            t.g.discard(P0, i, None);
            stacked(t, 1, "P0 discarded a card");
            res_may(t, true, &["Shock@G0 -> X"]);
            assert!(playable(t, P0, i) && !playable(t, P1, i));
            fresh(t);
            assert!([c, i, l].iter().all(|x| !playable(t, P0, *x)));
        }),
        // "Hideaway 5. Whenever you draw your first card during each of your draw steps, draw a
        // card. Then if you have nine or more cards in hand, you may play the exiled card
        // without paying its mana cost."
        ("Wiretapping", |t, n| {
            cr!("702.75a", "504.1", "121.1", "118.9", "305.2b");
            // A land is played: it's the turn's.
            {
                let f = &mut fork(t);
                let land = f.library_top(P0, "Taiga");
                enters_n(f, n, 1);
                f.answer_choose(P0, &[obj(land)]);
                f.resolve_all();
                for _ in 0..9 {
                    f.hand(P0, "Forest");
                }
                quiet(f, P1, Step::Draw);
                trigger_at(f, P0, Step::Draw, 1);
                res_may_here(f, true, &["Filler@L0 -> H0", "?@X -> B0"]);
                assert!(f.on_battlefield(land));
                f.advance_to(P0, Step::PrecombatMain);
                let more = f.g.player(P0).hand[0];
                assert!(!playable(f, P0, more), "a second land");
            }
            let bears = t.library_top(P0, "Grizzly Bears");
            enters_n(t, n, 1);
            t.answer_choose(P0, &[obj(bears)]);
            t.resolve_all();
            assert_eq!(t.zone(bears), Zone::Exile);
            t.exile(P0, "Hill Giant");
            draws_n(t, P0, 1, 0);
            quiet(t, P1, Step::Draw);
            // P0's first card in P1's draw step.
            draws_n(t, P0, 1, 0);
            empty_hand(t, P0);
            for _ in 0..6 {
                t.hand(P0, "Forest");
            }
            for _ in 0..12 {
                t.hand(P1, "Forest");
            }
            trigger_at(t, P0, Step::Draw, 1);
            // With 8 cards, then with 9.
            let mut f = fork(t);
            res(&mut f, &["Filler@L0 -> H0"]);
            draws_n(&mut f, P0, 1, 0);
            t.hand(P0, "Forest");
            let mut f = fork(t);
            res_may(&mut f, false, &["Filler@L0 -> H0"]);
            t.hand(P0, "Forest");
            res_may(t, true, &["Filler@L0 -> H0", "?@X -> B0"]);
            assert_eq!(t.obj_now(bears).chars.name, "Grizzly Bears");
            // In each of P0's turns; no card is exiled with it anymore.
            quiet(t, P1, Step::Draw);
            for _ in 0..9 {
                t.hand(P0, "Forest");
            }
            trigger_at(t, P0, Step::Draw, 1);
            res(t, &["Filler@L0 -> H0"]);
        }),
        // "Whenever you scry, if you control an Island, you may exile this card from your
        // graveyard. If you do, draw a card."
        ("Council's Deliberation", |t, n| {
            cr!("603.4", "113.6m", "701.22d", "118.3", "118.12");
            let scry = |t: &mut TestGame, p: PlayerId, n: usize| {
                mtg_engine::library::scry(&mut t.g, p, 1);
                stacked(t, n, "a player scryed");
            };
            let c = t.graveyard(P0, n);
            t.battlefield(P1, "Island");
            t.battlefield(P0, "Forest");
            scry(t, P0, 0);
            // The Island may be a token, or a card of P1's.
            {
                let f = &mut fork(t);
                copy_token(f, P0, "Island");
                scry(f, P0, 1);
            }
            let l = t.battlefield(P1, "Hallowed Fountain");
            give(t, l, P0);
            jump(t, P1);
            scry(t, P1, 0);
            scry(&mut fork(t), P0, 1);
            jump(t, P0);
            scry(t, P1, 0);
            draws_n(t, P0, 1, 0);
            {
                // No card is there to look at.
                let f = &mut fork(t);
                f.g.player_mut(P0).library.clear();
                scry(f, P0, 1);
            }
            scry(t, P0, 1);
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            scry(&mut f, P0, 1);
            let mut f = fork(t);
            vanish(&mut f, l);
            res(&mut f, &[]);
            let mut f = fork(t);
            moves_only(&mut f, c, Zone::Library(P0));
            res(&mut f, &[]);
            res_may(
                t,
                true,
                &["Council's Deliberation@G0 -> X", "Filler@L0 -> H0"],
            );
            t.hand(P0, n);
            t.exile(P0, n);
            scry(t, P0, 0);
        }),
    ]);
}

/// `a`, attacking `dp` alone in a new combat phase, isn't blocked; exactly one ability
/// triggers, with `at` as its targets.
fn unblocked(t: &mut TestGame, a: ObjectId, dp: PlayerId, at: &[Entity]) {
    attack_as(t, &[(a, pl(dp))], 0);
    t.answer_targets(P0, at);
    t.advance_to(P0, Step::DeclareBlockers);
    stacked(t, 1, "it isn't blocked");
}

#[test]
fn attacking_exiles() {
    cr!("508.1m", "603.2");
    cases(&[
        // "Whenever this creature attacks and isn't blocked, you may exile up to two target
        // creature cards from defending player's graveyard. If you do, you gain 1 life for each
        // card exiled this way and this creature assigns no combat damage this turn."
        ("Rysorian Badger", |_, n| {
            cr!("509.3g", "510.1a");
            ruling!("Rysorian Badger", "It will trigger even if that creature was put onto the battlefield attacking rather than having been declared as an attacker in the declare attackers step.");
            let t = &mut TestGame::new(3);
            yard(t, P0);
            yard(t, P1);
            let v = yard(t, P2);
            let w = ["Craw Wurm", "Memnite"].map(|c| t.graveyard(P2, c));
            let g = t.battlefield(P0, "Hill Giant");
            unblocked_though_not_declared(t, n, g, P2);
            let b = t.battlefield(P0, n);
            let m = t.battlefield(P2, "Memnite");
            attack_as(t, &[(g, pl(P2))], 0);
            t.advance_to(P0, Step::DeclareBlockers);
            stacked(t, 0, "another creature isn't blocked");
            end_combat(t);
            {
                let f = &mut fork(t);
                attack_as(f, &[(b, pl(P2))], 0);
                block_n(f, &[(m, b)], 0);
            }
            fresh(t);
            unblocked(t, b, P2, &objs(&[v[0], w[0]]));
            offered_n(t, (0, 2), &objs(&[v[0], w[0], w[1]]));
            let was = lives(t);
            let f = &mut fork(t);
            res_may(f, false, &[]);
            end_combat(f);
            assert_eq!(lives(f), [was[0], was[1], was[2] - 2]);
            let f = &mut fork(t);
            moves_only(f, v[0], Zone::Hand(P2));
            res_may(f, true, &["Craw Wurm@G2 -> X", "P0 life +1"]);
            let ex = ["Hill Giant@G2 -> X", "Craw Wurm@G2 -> X", "P0 life +2"];
            res_may(t, true, &ex);
            {
                // In a second combat phase of the turn too.
                let f = &mut fork(t);
                once_more(f, &[b]);
                unblocked(f, b, P2, &[obj(w[1])]);
                res_may(f, true, &["Memnite@G2 -> X", "P0 life +1"]);
            }
            end_combat(t);
            assert_eq!(lives(t), [was[0] + 2, was[1], was[2]]);
            idle_this_turn(t, b);
        }),
        // "Whenever Gorex attacks or dies, choose a card at random exiled with Gorex and put
        // that card into its owner's hand."
        ("Gorex, the Tombshell", |t, n| {
            cr!("607.2q", "603.10a");
            t.exile(P0, "Hill Giant");
            t.lands(P0, "Swamp", 8);
            let v = ["Grizzly Bears", "Savannah Lions", "Memnite"].map(|c| t.graveyard(P0, c));
            let c = t.hand(P0, n);
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(3));
            t.answer_choose(P0, &objs(&v));
            t.cast(P0, c).go();
            assert!(v.iter().all(|x| t.zone(*x) == Zone::Exile));
            t.resolve_all();
            fresh(t);
            let other = twin(t, c);
            attack_n(t, &[other], 0);
            end_combat(t);
            dying(t, other, 0);
            goes(&mut fork(t), c, Zone::Exile, 0);
            let asked = entity_choices(t, P0).len();
            let one_back = |t: &mut TestGame, left: usize| {
                let s = snap(t);
                t.resolve_all();
                let new = s.changes(t);
                assert_eq!(new.len(), 1, "one card: {new:?}");
                assert!(
                    ["Grizzly Bears", "Savannah Lions", "Memnite"]
                        .iter()
                        .any(|c| new == [format!("{c}@X -> H0")]),
                    "{new:?}"
                );
                let out = v.iter().filter(|x| t.zone(**x) == Zone::Exile).count();
                assert_eq!(out, left);
            };
            fresh(t);
            attack_n(t, &[t.g.current(c)], 1);
            one_back(t, 2);
            end_combat(t);
            die_n(t, c, 1);
            one_back(t, 1);
            assert_eq!(entity_choices(t, P0).len(), asked, "at random");
            // Another Gorex has exiled nothing.
            let g = t.battlefield(P0, n);
            die_n(t, g, 1);
            res(t, &[]);
        }),
        // "Whenever Photon attacks, exile up to one other target creature you control, then
        // return that card to the battlefield under its owner's control."
        ("Photon, Lady of Light", |t, n| {
            cr!("111.7", "608.2b");
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            let p = t.battlefield(P0, n);
            {
                let f = &mut fork(t);
                let w = twin(f, p);
                attack_n(f, &[a.bear, w], 0);
            }
            fresh(t);
            aim(t, g);
            tap(t, a.bear);
            attack_n(t, &[p], 1);
            offered_n(t, (0, 1), &objs(&[a.bear, g]));
            tokens_alike(t, &["Hill Giant@0 -> B1"]);
            let f = &mut fork(t);
            moves_only(f, g, Zone::Hand(P1));
            res(f, &[]);
            res(t, &["Hill Giant@0 -> B1"]);
            end_combat(t);
            fresh(t);
            t.answer_targets(P0, &[]);
            attack_n(t, &[p], 1);
            res(t, &[]);
        }),
        // "Whenever this Vehicle attacks, put a card exiled with it into its owner's graveyard.
        // If you do, investigate."
        ("Foreboding Steamboat", |t, n| {
            cr!("607.2a", "701.16a", "118.12", "400.7");
            let a = ["Grizzly Bears", "Savannah Lions"].map(|c| t.battlefield(P0, c));
            let b = ["Hill Giant", "Craw Wurm"].map(|c| t.battlefield(P1, c));
            t.exile(P1, "Shock");
            let s = enters(t, P0, n, 1);
            assert!(a.iter().chain(&b).all(|c| t.zone(*c) == Zone::Exile));
            let out = [a[0], a[1], b[0], b[1]].map(|c| t.g.current(c));
            let (m, r) = (
                t.battlefield(P0, "Stone Golem"),
                t.battlefield(P0, "Hill Giant"),
            );
            attack_n(t, &[m, r], 0);
            end_combat(t);
            let go = |t: &mut TestGame| {
                fresh(t);
                crew(t, s, &[m]);
                attack_n(t, &[s], 1);
            };
            go(t);
            // "If a card or token would be put into a graveyard from anywhere, exile it
            // instead."
            {
                let f = &mut fork(t);
                f.battlefield(P1, "Rest in Peace");
                f.answer_choose_moved(P0, &[obj(b[0])]);
                res(f, &["Hill Giant@X -> X", "new Clue Token@0"]);
                end_combat(f);
                go(f);
                f.resolve_all();
                chose(f, P0, (1, 1), &objs(&[out[0], out[1], out[3]]));
            }
            t.answer_choose_moved(P0, &[obj(b[0])]);
            res(t, &["Hill Giant@X -> G1", "new Clue Token@0"]);
            chose(t, P0, (1, 1), &objs(&out));
            only_asked_p0_but(t, 2);
            end_combat(t);
            go(t);
            t.answer_choose_moved(P0, &[obj(a[0])]);
            res(t, &["Grizzly Bears@X -> G0", "new Clue Token@0"]);
            end_combat(t);
            // Nothing is exiled with it anymore.
            for c in [a[1], b[1]] {
                moves(t, c, Zone::Hand(P0));
            }
            go(t);
            res(t, &[]);
        }),
        // "Whenever Olivia attacks, return target creature card from your graveyard to the
        // battlefield tapped and attacking. It gains "When you don't control a legendary
        // Vampire, exile this creature.""
        ("Olivia, Crimson Bride", |t, n| {
            cr!("508.4", "603.8", "611.2a");
            let a = yard(t, P0);
            yard(t, P1);
            let w = t.graveyard(P0, "Craw Wurm");
            let o = t.battlefield(P0, n);
            // Not a legendary Vampire of P0's.
            let other = t.battlefield(P1, "Drana, Kalastria Bloodchief");
            t.battlefield(P0, "Vampire Nighthawk");
            let i = t.battlefield(P0, "Isamaru, Hound of Konda");
            {
                let f = &mut fork(t);
                let w = twin(f, o);
                attack_n(f, &[i, w], 0);
            }
            fresh(t);
            aim(t, a[0]);
            attack_n(t, &[o], 1);
            offered(t, &objs(&[a[0], w]));
            // P0 doesn't control Olivia any more as it returns, and never owned her.
            {
                let mut f = fork(t);
                f.g.obj_mut(o).owner = P1;
                give(&mut f, o, P1);
                f.resolve();
                stacked(&mut f, 1, "no legendary Vampire");
                f.resolve_all();
                assert_eq!(f.zone(a[0]), Zone::Exile);
            }
            res_here(t, &["Hill Giant@G0 -> B0 tapped attacking"]);
            t.advance_to(P0, Step::CombatDamage);
            assert_eq!(lives(t), [20, 20 - 3 - 3], "it deals combat damage");
            // It lasts.
            fresh(t);
            fresh(t);
            let mut f = fork(t);
            let d = f.battlefield(P0, "Drana, Kalastria Bloodchief");
            goes(&mut f, o, Zone::Hand(P0), 0);
            goes(&mut f, d, Zone::Hand(P0), 1);
            assert_eq!(f.zone(a[0]), Zone::Exile);
            // One that P1 owns, or a token.
            {
                let mut f = fork(t);
                give(&mut f, other, P0);
                goes(&mut f, o, Zone::Hand(P0), 0);
                goes(&mut f, other, Zone::Hand(P1), 1);
                let mut f = fork(t);
                let d = copy_token(&mut f, P0, "Drana, Kalastria Bloodchief");
                goes(&mut f, o, Zone::Hand(P0), 0);
                goes(&mut f, d, Zone::Exile, 1);
            }
            // "You" is the player who controls the Giant: P1 controls Drana.
            {
                let mut f = fork(t);
                let g = f.g.current(a[0]);
                give(&mut f, g, P1);
                goes(&mut f, o, Zone::Hand(P0), 0);
                let d = f.named_on_battlefield("Drana, Kalastria Bloodchief")[0];
                goes(&mut f, d, Zone::Hand(P1), 1);
                assert_eq!(f.zone(a[0]), Zone::Exile);
            }
            t.g.move_object(o, Zone::Hand(P0), MoveCause::Effect, None);
            stacked(t, 1, "no legendary Vampire");
            res(t, &["Hill Giant@0 -> X"]);
        }),
        // "Whenever this creature attacks, you may cast an Ally spell from among cards you own
        // exiled with this creature."
        ("Boiling Rock Rioter", |t, n| {
            cr!("601.3", "608.2g", "607.2a");
            let r = t.battlefield(P0, n);
            // (A Stonework Puma is an artifact creature and an Ally.)
            let own = [
                "Kazandu Blademaster",
                "Oran-Rief Survivalist",
                "Stonework Puma",
                "Savannah Lions",
            ]
            .map(|c| t.graveyard(P0, c));
            let theirs = t.graveyard(P1, "Kazandu Blademaster");
            let e = t.exile(P0, "Kazandu Blademaster");
            for c in own.iter().chain([&theirs]) {
                untap(t, r);
                act(t, P0, r, "tap an untapped ally", &[obj(*c)]).expect("its ability");
                t.resolve_all();
                assert_eq!(t.zone(*c), Zone::Exile);
            }
            t.lands(P0, "Plains", 2);
            t.lands(P0, "Forest", 2);
            let g = t.battlefield(P0, "Hill Giant");
            attack_n(t, &[g], 0);
            end_combat(t);
            fresh(t);
            // Firebending triggers too.
            attack_n(t, &[r], 2);
            let of = {
                let f = &mut fork(t);
                f.answer_choose_moved(P0, &[obj(own[0])]);
                f.resolve_all();
                assert!(f.on_battlefield(own[0]), "it was cast and resolved");
                assert_eq!(f.zone(own[1]), Zone::Exile, "one spell");
                assert_eq!(f.zone(e), Zone::Exile);
                let paid = |l: &str| {
                    let v = f.named_on_battlefield(l);
                    v.iter().filter(|x| tapped(f, **x)).count()
                };
                assert_eq!(paid("Plains"), 2, "for its mana cost");
                assert_eq!(choice_bounds(f), (0, 1), "one spell");
                entity_choices(f, P0).pop().expect("P0 chooses a card")
            };
            let allies = [own[0], own[1], own[2]].map(|c| t.g.current(c));
            assert!(exactly(&of, &objs(&allies)), "{of:?}");
            {
                // The Rioter is P1's by then: P0 casts one of P0's cards all the same.
                let f = &mut fork(t);
                f.g.obj_mut(r).owner = P1;
                give(f, r, P1);
                f.answer_choose_moved(P0, &[obj(own[0])]);
                f.resolve_all();
                assert!(f.on_battlefield(own[0]));
                assert_eq!(f.obj_now(own[0]).controller, P0);
                let of = entity_choices(f, P0).pop().expect("P0 chooses a card");
                assert!(exactly(&of, &objs(&allies)), "{of:?}");
            }
            {
                // The Puma has no abilities: P0 is only asked whether to tap lands for it.
                let f = &mut fork(t);
                f.answer_choose_moved(P0, &[obj(own[2])]);
                f.resolve_all();
                assert!(f.on_battlefield(own[2]));
                assert_eq!(yn(f), 1);
            }
            t.answer_choose(P0, &[]);
            t.resolve_all();
            assert!(own.iter().all(|c| t.zone(*c) == Zone::Exile));
        }),
        // "Whenever this creature attacks, you may exile eight cards from your graveyard. If you
        // do, this creature becomes prepared."
        ("Emeritus of Ideation // Ancestral Recall", |t, n| {
            cr!("723.3a", "608.2c");
            ruling!("Emeritus of Ideation // Ancestral Recall", "its controller may still exile eight cards from their graveyard, but doing so won't cause Emeritus of Ideation to become prepared a second time");
            let e = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let mut v = vec![t.graveyard(P0, "Forest")];
            v.extend((0..6).map(|_| t.graveyard(P0, "Shock")));
            for _ in 0..8 {
                t.graveyard(P1, "Shock");
            }
            attack_n(t, &[g], 0);
            end_combat(t);
            fresh(t);
            let ready = |t: &TestGame| t.obj_now(e).prepared.is_some();
            attack_n(t, &[e], 1);
            // Seven cards aren't enough.
            res(t, &[]);
            assert!(!ready(t));
            v.extend(["Taiga", "Shock", "Hill Giant"].map(|c| t.graveyard(P0, c)));
            let mut f = fork(t);
            end_combat(&mut f);
            fresh(&mut f);
            attack_n(&mut f, &[e], 1);
            {
                let f = &mut fork(&f);
                res_may(f, false, &[]);
                assert!(!ready(f));
            }
            // Eight of the ten (not the first eight).
            f.answer_choose(P0, &objs(&v[2..]));
            res_may(
                &mut f,
                true,
                &[
                    "6x Shock@G0 -> X",
                    "Taiga@G0 -> X",
                    "Hill Giant@G0 -> X",
                    "new Ancestral Recall@X",
                ],
            );
            chose(&f, P0, (8, 8), &objs(&v));
            assert!(ready(&f));
            let copy = f.obj_now(e).prepared.expect("prepared");
            for _ in 0..6 {
                f.graveyard(P0, "Forest");
            }
            end_combat(&mut f);
            fresh(&mut f);
            attack_n(&mut f, &[e], 1);
            res_may(&mut f, true, &["7x Forest@G0 -> X", "Shock@G0 -> X"]);
            assert_eq!(f.obj_now(e).prepared, Some(copy));
        }),
        // "Whenever this creature becomes tapped, exile up to one target nonland, nontoken
        // permanent. Return that card to the battlefield under its owner's control at the
        // beginning of the next end step."
        ("Mistmeadow Vanisher", |t, n| {
            cr!("701.26a", "603.7b", "400.7");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            token(t, P1);
            let v = t.battlefield(P0, n);
            let w = twin(t, v);
            t.g.tap(w);
            t.g.tap(a.bear);
            stacked(t, 0, "another creature became tapped");
            vanish(t, w);
            aim(t, g);
            t.g.tap(v);
            stacked(t, 1, "it became tapped");
            let of = |z: &Zoo| vec![z.bear, z.ring, z.seal, z.jace];
            offered_nontoken_n(t, (0, 1), &objs(&[of(&a), of(&b), vec![g, v]].concat()));
            res(t, &["Hill Giant@0 -> X"]);
            t.g.tap(v);
            stacked(t, 0, "it was tapped already");
            t.g.untap(v);
            stacked(t, 0, "it became untapped");
            until_end_of(t, P0, &["Hill Giant@X -> B1"]);
            // Twice in P1's turn: until the end step of that turn.
            jump(t, P1);
            for (at, what) in [
                (a.ring, "Sol Ring@0 -> X"),
                (a.seal, "Seal of Cleansing@0 -> X"),
            ] {
                untap(t, v);
                aim(t, at);
                t.g.tap(v);
                stacked(t, 1, "it became tapped");
                res(t, &[what]);
            }
            trigger_at(t, P1, Step::End, 2);
            res(t, &["Seal of Cleansing@X -> B0", "Sol Ring@X -> B0"]);
            fresh(t);
            t.answer_targets(P0, &[]);
            attack_n(t, &[v], 1);
            res(t, &[]);
        }),
    ]);
}

/// Asserts that only P0 has made choices, but for `k` of P1's.
fn only_asked_p0_but(t: &TestGame, k: usize) {
    let v = entity_choices(t, P1);
    assert!(v.len() <= k, "{v:?}");
}

#[test]
fn combat_damage_or_entering_and_attacking_exiles() {
    cr!("603.2");
    cases(&[
        // "Whenever this creature deals combat damage to a player, that player reveals their
        // hand. You choose a card from it. That player exiles that card."
        ("Ghastlord of Fugue", |_, n| {
            cr!("510.3a", "701.20a");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let g = twin(t, c);
            for p in [P0, P1] {
                t.hand(p, "Shock");
            }
            strikes(t, P1, &[g], 0);
            pings_n(t, c, pl(P2), 0);
            fresh(t);
            empty_hand(t, P2);
            let v = ["Forest", "Hill Giant", "Shock"].map(|x| t.hand(P2, x));
            strikes(t, P2, &[c], 1);
            t.answer_choose(P0, &[obj(v[1])]);
            res(t, &["Hill Giant@H2 -> X"]);
            chose(t, P0, (1, 1), &objs(&v));
            assert_eq!(revealed_by(t), [P2]);
            only_asked_p0(t);
            strikes_me(t, c, 1);
            empty_hand(t, P0);
            t.hand(P0, "Memnite");
            res(t, &["Memnite@H0 -> X"]);
        }),
        // "Whenever this creature deals combat damage to a player, you may exile target card
        // from that player's graveyard."
        ("Zombie Cannibal", |_, n| {
            cr!("510.3a", "603.3d");
            let t = &mut TestGame::new(3);
            let (c, g) = (t.battlefield(P0, n), t.battlefield(P0, "Hill Giant"));
            let mine = yard(t, P0);
            yard(t, P1);
            let v = yard(t, P2);
            strikes(t, P1, &[g], 0);
            pings_n(t, c, pl(P2), 0);
            fresh(t);
            aim(t, v[3]);
            strikes(t, P2, &[c], 1);
            offered(t, &objs(&v));
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            res_may(t, true, &["Forest@G2 -> X"]);
            strikes_me(t, c, 1);
            offered(t, &objs(&mine));
        }),
        // "Whenever this creature enters or attacks, exile up to one target card from a
        // graveyard. You gain 1 life."
        ("Wreck Remover", |t, n| {
            cr!("608.2b", "603.6a", "508.3a");
            let (a, b) = (yard(t, P0), yard(t, P1));
            aim(t, b[3]);
            let w = enters_n(t, n, 1);
            offered_n(t, (0, 1), &objs(&[a, b].concat()));
            let mut f = fork(t);
            moves_only(&mut f, b[3], Zone::Hand(P1));
            res(&mut f, &[]);
            res(t, &["Forest@G1 -> X", "P0 life +1"]);
            let m = enters(t, P0, "Memnite", 0);
            let g = t.battlefield(P0, "Hill Giant");
            fresh(t);
            attack_n(t, &[g, m], 0);
            end_combat(t);
            fresh(t);
            t.answer_targets(P0, &[]);
            attack_n(t, &[w], 1);
            res(t, &["P0 life +1"]);
            end_combat(t);
            fresh(t);
            aim(t, a[0]);
            attack_n(t, &[w], 1);
            res(t, &["Hill Giant@G0 -> X", "P0 life +1"]);
        }),
    ]);
}
