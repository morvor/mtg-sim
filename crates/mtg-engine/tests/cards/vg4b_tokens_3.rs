//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that create
//! tokens when players draw, discard, cycle, gain life, sacrifice, scry, roll dice,
//! proliferate or activate abilities, when permanents become tapped or untapped, mutate
//! or get counters, and when noncombat damage is dealt, each alone keeping a round-trip
//! card from being verified. Each case provokes its trigger, checks exactly what is
//! created, and provokes a near miss for every qualifier of the trigger.

use super::vg4b_common::*;

/// "Whenever you draw your second card each turn, create a [desc] token": the first and
/// third cards, an opponent's draws and a later turn.
fn second_draw(t: &mut TestGame, n: &str, desc: &str, kws: &[K]) {
    t.battlefield(P0, n);
    draws(t, P0, 1);
    draws(t, P1, 2);
    assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "the first; an opponent's");
    draws(t, P0, 1);
    only(t, P0, 1, desc, kws);
    draws(t, P0, 2);
    assert_eq!(ntok(t, P0), 1, "the third and fourth");
    next_turn(t);
    draws(t, P0, 1);
    assert_eq!(ntok(t, P0), 1, "the next turn's first");
    draws(t, P0, 1);
    only(t, P0, 2, desc, kws);
}

#[test]
fn tokens_on_drawing_discarding_and_cycling() {
    cr!("111.1", "111.10h", "111.10t", "121.2", "603.2", "603.4", "702.29a");
    cases(&[
        // "Whenever you draw your second card each turn, create a 2/1 black Villain
        // creature token with menace."
        ("Madame Masque", |t, n| {
            second_draw(t, n, "2/1 black Villain creature", &[K::Menace]);
        }),
        // "Whenever you draw your second card each turn, create a 3/3 red Ape Villain
        // creature token with haste."
        ("Red Ghost, Intangible Genius", |t, n| {
            second_draw(t, n, "3/3 red Ape Villain creature", &[K::Haste]);
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            draws(&mut t2, P0, 2);
            let a = all_tokens(&t2, P0)[0];
            swing(&mut t2, &[(a, pl(P1))]);
            assert_eq!(t2.life(P1), 17, "haste");
        }),
        // "Scions' Secretary — Whenever an opponent draws a card, if it isn't that player's
        // turn, create a tapped Treasure token. This ability triggers only once each turn."
        ("Tataru Taru", |t, n| {
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            draws(t, P0, 1);
            assert_eq!(ntok(t, P0), 0, "your own card");
            draws(t, P1, 1);
            let treasure = "tapped colorless Treasure artifact +1";
            only(t, P0, 1, treasure, &[]);
            draws(t, P1, 1);
            draws(t, P2, 1);
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_main(t, P1);
            assert!(t.hand_size(P1) >= 3, "drew for the turn");
            draws(t, P1, 1);
            draws(t, P0, 1);
            assert_eq!(ntok(t, P0), 1, "that player's turn; your own card");
            draws(t, P2, 1);
            only(t, P0, 2, treasure, &[]);
        }),
        // "Whenever you discard one or more artifact cards, create a tapped Powerstone
        // token. This ability triggers only once each turn."
        ("Urza, Powerstone Prodigy", |t, n| {
            t.battlefield(P0, n);
            discards(t, P0, &["Grizzly Bears"]);
            discards(t, P1, &["Sol Ring"]);
            assert_eq!(ntok(t, P0), 0, "not an artifact; an opponent's");
            discards(t, P0, &["Sol Ring", "Memnite", "Grizzly Bears"]);
            let p = only(t, P0, 1, "tapped colorless Powerstone artifact +1", &[])[0];
            discards(t, P0, &["Sol Ring"]);
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_main(t, P0);
            ruling!("Urza, Powerstone Prodigy", "Each one has the artifact subtype \"Powerstone\" and the ability \"{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.\"");
            act(t, P0, p, "add {c}", &[]).expect("the Powerstone's ability");
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::C), 1);
            t.battlefield(P0, "Forest");
            let bears = t.hand(P0, "Grizzly Bears");
            assert!(
                t.cast(P0, bears).try_go().is_err(),
                "not a nonartifact spell"
            );
            let ring = t.hand(P0, "Sol Ring");
            t.cast(P0, ring).go();
            assert_eq!(t.g.player(P0).mana_pool.total(), 0);
            assert_eq!(untapped(t, P0, "Forest"), 1);
            t.resolve_all();
            discards(t, P0, &["Sol Ring"]);
            assert_eq!(ntok(t, P0), 2, "a new turn");
        }),
        // "Whenever you discard one or more nonland cards for the first time each turn,
        // create a Junk token."
        ("Veronica, Dissident Scribe", |t, n| {
            t.battlefield(P0, n);
            discards(t, P1, &["Shock"]);
            discards(t, P0, &["Forest"]);
            assert_eq!(ntok(t, P0), 0, "an opponent's; a land card");
            discards(t, P0, &["Shock", "Forest", "Sol Ring"]);
            let j = only(t, P0, 1, JUNK, &[])[0];
            discards(t, P0, &["Shock"]);
            assert_eq!(ntok(t, P0), 1, "the second time this turn");
            use_junk(t, j);
            next_turn(t);
            discards(t, P0, &["Shock"]);
            assert_eq!(ntok(t, P0), 1, "a new turn");
        }),
        // "Whenever you cycle another card for the first time each turn, create a 1/1 white
        // Human Soldier creature token."
        ("Valiant Rescuer", |t, n| {
            t.battlefield(P0, n);
            discards(t, P0, &["Tranquil Thicket"]);
            cycle(t, P1, "Tranquil Thicket", "Forest", 1);
            assert_eq!(ntok(t, P0), 0, "not cycled; an opponent's");
            // Another card (with the same name).
            t.lands(P0, "Wastes", 2);
            let c = t.hand(P0, n);
            act(t, P0, c, "cycling", &[]).expect("cycling");
            ruling!(
                "Valiant Rescuer",
                "These triggered abilities resolve before you draw from the cycling ability."
            );
            t.resolve();
            only(t, P0, 1, "1/1 white Human Soldier creature", &[]);
            assert_eq!(t.hand_size(P0), 0, "not drawn yet");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            cycle(t, P0, "Tranquil Thicket", "Forest", 1);
            assert_eq!(ntok(t, P0), 1, "the second time this turn");
            next_turn(t);
            cycle(t, P0, "Tranquil Thicket", "Forest", 1);
            only(t, P0, 2, "1/1 white Human Soldier creature", &[]);
        }),
        // "Whenever one or more cards leave your graveyard, choose one that hasn't been
        // chosen this turn — • Draw a card. • Create a Treasure token. • Create a 2/2 black
        // Zombie Druid creature token."
        ("Teval's Judgment", |t, n| {
            cr!("700.2", "700.2b");
            t.battlefield(P0, n);
            let leave = |t: &mut TestGame, p: PlayerId| {
                let c = t.graveyard(p, "Shock");
                t.g.exile_object(c, None);
                t.resolve_all();
            };
            leave(t, P1);
            assert!(mode_choices(t).is_empty(), "an opponent's graveyard");
            mode(t, 1);
            leave(t, P0);
            treasures(t, P0, 1);
            assert_eq!(t.hand_size(P0), 0);
            mode(t, 2);
            leave(t, P0);
            let z = tokens(t, P0, "Zombie");
            assert_eq!((z.len(), ntok(t, P0)), (1, 2));
            check_token(t, z[0], "2/2 black Zombie Druid creature", &[]);
            assert_eq!(ntok(t, P1), 0);
            let theirs = t.hand_size(P1);
            mode(t, 0);
            leave(t, P0);
            assert_eq!((t.hand_size(P0), ntok(t, P0)), (1, 2));
            assert_eq!(t.hand_size(P1), theirs, "only you draw");
            leave(t, P0);
            assert_eq!((t.hand_size(P0), ntok(t, P0)), (1, 2), "no mode is left");
            let asked: Vec<_> = mode_choices(t).into_iter().take(3).collect();
            assert_eq!(asked, vec![vec![0, 1, 2], vec![0, 2], vec![0]]);
            // A later turn: every mode again, and one trigger for two cards.
            next_main(t, P0);
            let before = mode_choices(t).len();
            mode(t, 1);
            enter_together(t, &["Memnite", "Sol Ring"]);
            assert_eq!(tokens(t, P0, "Treasure").len(), 2);
            assert_eq!(mode_choices(t)[before..], [vec![0, 1, 2]]);
        }),
    ]);
}

#[test]
fn tokens_on_your_other_actions() {
    cr!("111.1", "111.4", "603.2", "603.2c", "701.21a", "701.22d", "701.25d", "701.34a");
    cases(&[
        // "Whenever you gain life, create a colorless artifact token named Lotus with '{T},
        // Sacrifice this token: Add three mana of any one color.' This ability triggers
        // only once each turn."
        ("Kwia Vigorbloom", |t, n| {
            t.battlefield(P0, n);
            t.g.gain_life(P1, 3);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 0, "an opponent");
            let gain = |t: &mut TestGame| {
                t.g.gain_life(P0, 3);
                t.resolve_all();
            };
            gain(t);
            let l = only(t, P0, 1, "colorless artifact +1 named Lotus", &[])[0];
            gain(t);
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            t.g.tap(l);
            assert!(act(t, P0, l, "add three mana", &[]).is_err(), "{{T}}");
            t.clear_answers();
            t.g.untap(l);
            t.answer(P0, DecisionKind::Option, Answer::Index(3));
            act(t, P0, l, "add three mana", &[]).expect("the Lotus's ability");
            assert_eq!(last_options(t).len(), 5, "any color");
            assert!(!t.on_battlefield(l), "sacrificed");
            let red = t.g.player(P0).mana_pool.count(ManaType::R);
            assert_eq!((red, t.g.player(P0).mana_pool.total()), (3, 3), "three red");
            next_turn(t);
            gain(t);
            assert_eq!(ntok(t, P0), 1, "a new turn");
        }),
        // "Whenever you proliferate, choose one — • If you don't control a creature named
        // The Hollow Sentinel, create The Hollow Sentinel, a legendary 3/3 colorless
        // Phyrexian Golem artifact creature token. • Target artifact creature you control
        // gains flying and lifelink until end of turn."
        ("Venser, Corpse Puppet", |t, n| {
            let v = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Memnite");
            p1_casts(t, "Steady Progress", &[]);
            assert!(mode_choices(t).is_empty(), "an opponent proliferated");
            ruling!("Venser, Corpse Puppet", "An ability that triggers \"Whenever you proliferate\" triggers even if you chose no permanents or players while doing so.");
            mode(t, 0);
            p0_casts(t, "Steady Progress", &[]);
            assert_eq!(
                mode_choices(t),
                vec![vec![0]],
                "no target for the other mode"
            );
            let s = only(
                t,
                P0,
                1,
                "legendary 3/3 colorless Phyrexian Golem artifact creature named The Hollow Sentinel",
                &[],
            )[0];
            mode(t, 0);
            p0_casts(t, "Steady Progress", &[]);
            assert_eq!((ntok(t, P0), departures(t)), (1, 0), "you control it");
            let mem = t.battlefield(P0, "Memnite");
            t.battlefield(P0, "Sol Ring");
            mode(t, 1);
            p0_casts(t, "Steady Progress", &[obj(s)]);
            assert!(exactly(&last_targets(t), &[obj(s), obj(mem)]));
            assert!(kw(t, s, K::Flying) && kw(t, s, K::Lifelink));
            assert!(!kw(t, mem, K::Flying) && !kw(t, bear, K::Flying) && !kw(t, theirs, K::Flying));
            assert_eq!(ntok(t, P0), 1);
            next_turn(t);
            assert!(
                !kw(t, s, K::Flying) && !kw(t, s, K::Lifelink),
                "until end of turn"
            );
            // An opponent controls The Hollow Sentinel; then yours isn't a creature.
            let magic = t.battlefield(P1, "Control Magic");
            attach(t, magic, s);
            assert_eq!(t.obj_now(s).controller, P1);
            mode(t, 0);
            p0_casts(t, "Steady Progress", &[]);
            assert_eq!((ntok(t, P0), ntok(t, P1), created(t)), (1, 1, 1));
            let s2 = all_tokens(t, P0)[0];
            let stars = t.battlefield(P0, "One with the Stars");
            attach(t, stars, s2);
            assert!(!t.obj_now(s2).is_creature());
            assert_eq!(t.obj_now(s2).chars.name, "The Hollow Sentinel");
            mode(t, 0);
            p0_casts(t, "Steady Progress", &[]);
            assert_eq!(created(t), 2);
            ruling!("Venser, Corpse Puppet", "Damage dealt by a creature with toxic grants the same number of counters regardless of how much damage is dealt.");
            my_turn(t);
            t.g.add_counters(obj(v), "+1/+1", 2, None);
            swing(t, &[(v, pl(P1))]);
            assert_eq!((poison(t, P1), t.life(P1), t.life(P0)), (1, 17, 23));
        }),
        // "Whenever you roll a 1, create a 1/1 white Clown Robot artifact creature token."
        ("Complaints Clerk", |t, n| {
            cr!("706.2");
            t.battlefield(P0, n);
            roll(t, P0, 6, &[2]);
            roll(t, P0, 20, &[10]);
            roll(t, P1, 6, &[1]);
            assert_eq!(ntok(t, P0), 0, "a 2; a 10; an opponent's 1");
            roll(t, P0, 6, &[1]);
            only(t, P0, 1, "1/1 white Clown Robot artifact creature", &[]);
            roll(t, P0, 20, &[1]);
            only(t, P0, 2, "1/1 white Clown Robot artifact creature", &[]);
        }),
        // "Whenever you roll one or more dice, create a 1/1 blue Faerie Dragon creature
        // token with flying."
        ("Feywild Trickster", |t, n| {
            t.battlefield(P0, n);
            roll(t, P1, 6, &[4]);
            assert_eq!(ntok(t, P0), 0, "an opponent");
            roll(t, P0, 6, &[4]);
            only(t, P0, 1, "1/1 blue Faerie Dragon creature", &[K::Flying]);
            roll(t, P0, 6, &[4, 2, 6]);
            only(t, P0, 2, "1/1 blue Faerie Dragon creature", &[K::Flying]);
        }),
        // "Whenever you sacrifice a Food, create a 1/1 black Rat creature token with 'This
        // token can't block.'"
        ("Experimental Confectioner", |t, n| {
            t.battlefield(P0, n);
            let sac = |t: &mut TestGame, p: PlayerId, n: &str| {
                let c = t.battlefield(p, n);
                t.g.sacrifice(c, p).expect("sacrificed");
                t.resolve_all();
            };
            sac(t, P0, "Sol Ring");
            sac(t, P1, "Tough Cookie");
            let c = t.battlefield(P0, "Tough Cookie");
            kill(t, c);
            assert_eq!(ntok(t, P0), 0, "not a Food; an opponent's; destroyed");
            ruling!("Experimental Confectioner", "If an effect refers to a Food, it means any Food artifact, not just a Food artifact token.");
            sac(t, P0, "Tough Cookie");
            let r = only(t, P0, 1, "1/1 black Rat creature +1", &[])[0];
            assert!(!t.g.can_block_at_all(r), "this token can't block");
            assert!(t.g.can_block_at_all(t.named_on_battlefield(n)[0]));
        }),
        // "Whenever you sacrifice a nontoken permanent, create a 0/1 colorless Eldrazi
        // Spawn creature token with 'Sacrifice this token: Add {C}.'"
        ("Skittering Precursor", |t, n| {
            t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Sol Ring");
            t.g.sacrifice(theirs, P1);
            let c = t.battlefield(P0, "Grizzly Bears");
            kill(t, c);
            assert_eq!(ntok(t, P0), 0, "an opponent's; destroyed");
            let c = t.battlefield(P0, "Forest");
            t.g.sacrifice(c, P0);
            t.resolve_all();
            let s = only(t, P0, 1, "0/1 colorless Eldrazi Spawn creature +1", &[])[0];
            sac_for_c(t, s);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 0, "a token");
        }),
        // "Whenever you scry or surveil, create a 1/1 colorless Thopter artifact creature
        // token with flying. This ability triggers only once each turn."
        ("Saheeli, Consul of Oversight", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Divination", &[]);
            p1_casts(t, "Opt", &[]);
            p1_casts(t, "Consider", &[]);
            let looked = |(p, d): &(PlayerId, Decision)| {
                *p == P1 && matches!(d, Decision::Scry { .. } | Decision::Surveil { .. })
            };
            assert_eq!(t.asked().iter().filter(|x| looked(x)).count(), 2);
            assert_eq!(ntok(t, P0), 0, "neither; an opponent scried and surveilled");
            p0_casts(t, "Opt", &[]);
            assert_eq!(scries(t), vec![1]);
            only(
                t,
                P0,
                1,
                "1/1 colorless Thopter artifact creature",
                &[K::Flying],
            );
            p0_casts(t, "Consider", &[]);
            assert_eq!(surveils(t), vec![1]);
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_turn(t);
            p0_casts(t, "Consider", &[]);
            only(
                t,
                P0,
                2,
                "1/1 colorless Thopter artifact creature",
                &[K::Flying],
            );
        }),
    ]);
}

#[test]
fn tokens_when_abilities_are_activated() {
    cr!("111.1", "602.2a", "603.2", "605.1a", "702.177a");
    cases(&[
        // "Whenever an opponent activates an ability of a permanent that isn't a mana
        // ability, you create a 1/1 white Zombie creature token. This ability triggers only
        // once each turn."
        ("Wizened Mentor", |t, n| {
            t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Prodigal Pyromancer");
            act(t, P0, mine, "1 damage", &[pl(P1)]).unwrap();
            t.resolve_all();
            let elf = t.battlefield(P1, "Llanowar Elves");
            t.activate(P1, elf, 0, &[]).unwrap();
            t.resolve_all();
            cycle(t, P1, "Tranquil Thicket", "Forest", 1);
            assert_eq!(
                ntok(t, P0),
                0,
                "your own; a mana ability; an ability of a card in hand"
            );
            let py = t.battlefield(P1, "Prodigal Pyromancer");
            let py2 = t.battlefield(P1, "Prodigal Pyromancer");
            act(t, P1, py, "1 damage", &[pl(P0)]).unwrap();
            t.resolve();
            assert_eq!(t.stack_len(), 1, "the trigger resolves first");
            only(t, P0, 1, "1/1 white Zombie creature", &[]);
            assert_eq!(ntok(t, P1), 0);
            t.resolve_all();
            act(t, P1, py2, "1 damage", &[pl(P0)]).unwrap();
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_main(t, P1);
            act(t, P1, py, "1 damage", &[pl(P0)]).unwrap();
            t.resolve_all();
            only(t, P0, 2, "1/1 white Zombie creature", &[]);
        }),
        // "Whenever you activate an exhaust ability, create a 1/1 colorless Thopter artifact
        // creature token with flying."
        ("Rangers' Aetherhive", |t, n| {
            t.battlefield(P0, n);
            let g = t.battlefield(P0, "Greenbelt Guardian");
            let theirs = t.battlefield(P1, "Greenbelt Guardian");
            t.lands(P0, "Forest", 5);
            t.lands(P1, "Forest", 4);
            act(t, P0, g, "gains trample", &[obj(g)]).unwrap();
            t.resolve_all();
            act(t, P1, theirs, "three +1/+1", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(theirs), (5, 5));
            assert_eq!(ntok(t, P0), 0, "another ability; an opponent's");
            act(t, P0, g, "three +1/+1", &[]).unwrap();
            t.resolve();
            only(
                t,
                P0,
                1,
                "1/1 colorless Thopter artifact creature",
                &[K::Flying],
            );
            assert_eq!(t.pt(g), (2, 2), "the trigger resolves first");
            t.resolve_all();
            assert_eq!(t.pt(g), (5, 5));
        }),
    ]);
}

#[test]
fn tokens_when_a_creature_becomes_tapped_or_untapped() {
    cr!("111.1", "118.12", "603.2", "603.2e", "603.5", "701.26a", "701.26b");
    cases(&[
        // "Whenever this creature becomes tapped, create a 1/1 blue and black Faerie
        // creature token with flying."
        ("Pestered Wellguard", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(b);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 0, "another creature");
            t.g.tap(c);
            t.resolve_all();
            only(t, P0, 1, "1/1 blue and black Faerie creature", &[K::Flying]);
            t.g.tap(c);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1, "it was tapped already");
            t.g.untap(c);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1, "untapped");
            swing(t, &[(c, pl(P1))]);
            assert!(tapped(t, c));
            only(t, P0, 2, "1/1 blue and black Faerie creature", &[K::Flying]);
        }),
        // "Whenever this creature becomes tapped, you may create a 1/1 blue Merfolk Wizard
        // creature token."
        ("Stonybrook Schoolmaster", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(b);
            t.resolve_all();
            assert_eq!(yn(t), 0, "another creature");
            t.answer_yes(P0, true);
            t.g.tap(c);
            t.resolve_all();
            only(t, P0, 1, "1/1 blue Merfolk Wizard creature", &[]);
            t.g.untap(c);
            t.resolve_all();
            assert_eq!(yn(t), 1, "untapped");
            t.answer_yes(P0, false);
            t.g.tap(c);
            t.resolve_all();
            assert_eq!((yn(t), ntok(t, P0)), (2, 1), "declined");
        }),
        // "Haste. Inspired — Whenever this creature becomes untapped, you may pay {2}{R}. If
        // you do, create a 3/1 red Elemental enchantment creature token with haste."
        ("Satyr Nyx-Smith", |t, n| {
            ruling!("Satyr Nyx-Smith", "Inspired abilities trigger no matter how the creature becomes untapped: by the turn-based action at the beginning of the untap step or by a spell or ability.");
            inspired(
                t,
                n,
                "Mountain",
                "3/1 red Elemental enchantment creature",
                K::Haste,
            );
            let e = all_tokens(t, P0)[0];
            swing(t, &[(e, pl(P1))]);
            assert_eq!(t.life(P1), 17, "haste");
        }),
        // "Inspired — Whenever this creature becomes untapped, you may pay {2}{U}. If you
        // do, create a 2/2 blue Bird enchantment creature token with flying."
        ("Aerie Worshippers", |t, n| {
            inspired(
                t,
                n,
                "Island",
                "2/2 blue Bird enchantment creature",
                K::Flying,
            );
        }),
        // "Equipped creature has '{1}, {T}, Tap Fishing Pole: Put a bait counter on Fishing
        // Pole.' Whenever equipped creature becomes untapped, remove a bait counter from this
        // Equipment. If you do, create a 1/1 blue Fish creature token."
        ("Fishing Pole", |t, n| {
            let pole = t.battlefield(P0, n);
            let other = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P0, "Hill Giant");
            attach(t, pole, b);
            t.lands(P0, "Wastes", 2);
            let flip = |t: &mut TestGame, x: ObjectId| {
                t.g.tap(x);
                t.resolve_all();
                t.g.untap(x);
                t.resolve_all();
            };
            t.g.add_counters(obj(pole), "charge", 1, None);
            flip(t, b);
            assert_eq!(ntok(t, P0), 0, "no bait counter to remove");
            ruling!("Fishing Pole", "The ability granted by Fishing Pole's first ability refers only to the Fishing Pole granting that ability, not any other permanent on the battlefield named Fishing Pole.");
            act(t, P0, b, "bait counter", &[]).expect("the granted ability");
            t.resolve_all();
            assert!(tapped(t, b) && tapped(t, pole) && !tapped(t, other));
            assert_eq!(
                (t.counters(pole, "bait"), t.counters(other, "bait")),
                (1, 0)
            );
            flip(t, c);
            assert_eq!(
                (ntok(t, P0), t.counters(pole, "bait")),
                (0, 1),
                "not equipped"
            );
            t.g.add_counters(obj(pole), "bait", 1, None);
            t.g.untap(b);
            t.resolve_all();
            only(t, P0, 1, "1/1 blue Fish creature", &[]);
            assert_eq!(t.counters(pole, "bait"), 1, "one removed");
            flip(t, b);
            only(t, P0, 2, "1/1 blue Fish creature", &[]);
            flip(t, b);
            assert_eq!(ntok(t, P0), 2, "no bait counter is left");
            assert_eq!(t.counters(pole, "charge"), 1);
        }),
    ]);
}

/// "Inspired — Whenever this creature becomes untapped, you may pay {2}{C}. If you do,
/// create a [desc] token with [k]": untapped by an effect (declined), by the untap step
/// (paid), and already untapped.
fn inspired(t: &mut TestGame, n: &str, land: &str, desc: &str, k: K) {
    let c = t.battlefield(P0, n);
    let b = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, land, 3);
    t.lands(P1, land, 3);
    t.g.tap(b);
    t.g.untap(b);
    t.g.untap(c);
    t.g.tap(c);
    t.resolve_all();
    assert_eq!(yn(t), 0, "another creature; already untapped; tapped");
    t.answer_yes(P0, false);
    t.g.untap(c);
    t.resolve_all();
    assert_eq!((yn(t), ntok(t, P0)), (1, 0), "declined");
    assert_eq!(untapped(t, P0, land), 3);
    t.g.tap(c);
    t.resolve_all();
    t.answer_yes(P0, true);
    next_turn_of(t, P0);
    assert_eq!(yn(t), 2, "the untap step untapped it");
    only(t, P0, 1, desc, &[k]);
    assert_eq!(untapped(t, P0, land), 0, "paid");
    only_asked(t, P0);
    ruling!(
        "Satyr Nyx-Smith",
        "You can do this even if the creature leaves the battlefield in response to the ability."
    );
    let mut f = fork(t);
    f.lands(P0, land, 3);
    f.g.tap(c);
    f.g.untap(c);
    f.settle();
    assert_eq!(f.stack_len(), 1);
    f.g.exile_object(c, None);
    f.answer_yes(P0, true);
    f.resolve_all();
    assert_eq!(ntok(&f, P0), 2);
    t.advance_to(P0, Step::PrecombatMain);
}

#[test]
fn tokens_when_a_creature_mutates_or_gets_counters() {
    cr!("111.1", "111.4", "603.2", "603.2c", "603.5", "702.140d");
    cases(&[
        // "Whenever this creature mutates, create a 3/3 green Beast creature token."
        ("Trumpeting Gnarr", |t, n| {
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 0, "it entered without mutating");
            let b = t.battlefield(P0, "Grizzly Bears");
            mutate(t, n, "Forest", 5, b, true);
            assert_eq!(t.obj_now(b).chars.name, n);
            only(t, P0, 1, "3/3 green Beast creature", &[]);
        }),
        // "Whenever this creature mutates, create a red artifact token named Feather with
        // '{1}, Sacrifice this token: Return target Phoenix card from your graveyard to the
        // battlefield tapped.'"
        ("Everquill Phoenix", |t, n| {
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 0, "it entered without mutating");
            let b = t.battlefield(P0, "Grizzly Bears");
            mutate(t, n, "Mountain", 4, b, true);
            assert_eq!(t.pt(b), (4, 4));
            let f = only(t, P0, 1, "red artifact +1 named Feather", &[])[0];
            let phoenix = t.graveyard(P0, "Shivan Phoenix");
            let second = t.graveyard(P0, "Skarrgan Firebird");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Shivan Phoenix");
            assert!(
                act(t, P0, f, "return target", &[obj(phoenix)]).is_err(),
                "{{1}}"
            );
            t.clear_answers();
            t.lands(P0, "Wastes", 1);
            act(t, P0, f, "return target", &[obj(phoenix)]).expect("Feather's ability");
            assert!(exactly(&last_targets(t), &[obj(phoenix), obj(second)]));
            assert!(!t.on_battlefield(f), "sacrificed");
            t.resolve_all();
            assert!(t.on_battlefield(phoenix) && tapped(t, phoenix));
            assert_eq!(t.obj_now(phoenix).controller, P0);
            assert!(t.in_graveyard(P0, "Skarrgan Firebird"));
        }),
        // "Lifelink. Whenever this creature mutates, create two 1/1 white Cat creature
        // tokens with lifelink."
        ("Cubwarden", |t, n| {
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 0, "it entered without mutating");
            // Under the Wurm: the merged creature has the Cubwarden's abilities.
            let w = t.battlefield(P0, "Craw Wurm");
            mutate(t, n, "Plains", 4, w, false);
            assert_eq!(t.obj_now(w).chars.name, "Craw Wurm");
            only(t, P0, 2, "1/1 white Cat creature", &[K::Lifelink]);
        }),
        // "{1}{G}: Adapt 1. Whenever one or more +1/+1 counters are put on this creature,
        // you may create a 0/1 colorless Eldrazi Spawn creature token with 'Sacrifice this
        // token: Add {C}.'"
        ("Basking Broodscale", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let put = |t: &mut TestGame, x: ObjectId, k: &str, n: u32| {
                t.g.add_counters(obj(x), k, n, None);
                t.resolve_all();
            };
            put(t, b, "+1/+1", 1);
            put(t, c, "charge", 1);
            assert_eq!(yn(t), 0, "another creature; another kind of counter");
            t.lands(P0, "Forest", 4);
            t.answer_yes(P0, true);
            act(t, P0, c, "adapt", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.counters(c, "+1/+1"), 1);
            let s = only(t, P0, 1, "0/1 colorless Eldrazi Spawn creature +1", &[])[0];
            sac_for_c(t, s);
            ruling!("Basking Broodscale", "As that ability resolves, if the creature has a +1/+1 counter on it for any reason, you simply won't put any +1/+1 counters on it.");
            act(t, P0, c, "adapt", &[]).unwrap();
            t.resolve_all();
            assert_eq!((yn(t), t.counters(c, "+1/+1")), (1, 1));
            t.answer_yes(P0, true);
            put(t, c, "+1/+1", 2);
            assert_eq!((yn(t), ntok(t, P0)), (2, 1), "one trigger for two counters");
            t.answer_yes(P0, false);
            put(t, c, "+1/+1", 1);
            assert_eq!((yn(t), ntok(t, P0)), (3, 1), "declined");
        }),
    ]);
}

#[test]
fn tokens_when_damage_is_dealt() {
    cr!("111.1", "120.10", "603.2", "603.2c");
    cases(&[
        // "Whenever a source you control deals noncombat damage to one or more of your
        // opponents during your turn, you create a 1/1 red Elemental creature token. This
        // ability triggers only once each turn."
        ("Molten Lavamancer", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            ping(t, P0, obj(w), 1);
            ping(t, P0, pl(P0), 1);
            ping(t, P1, pl(P2), 1);
            swing(t, &[(c, pl(P1))]);
            assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (19, 18, 19));
            assert_eq!(
                ntok(t, P0),
                0,
                "a creature; yourself; an opponent's source; combat damage"
            );
            damage_together(t, &[(pl(P1), 1), (pl(P2), 1)]);
            only(t, P0, 1, "1/1 red Elemental creature", &[]);
            ping(t, P0, pl(P1), 1);
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_main(t, P1);
            ping(t, P0, pl(P1), 1);
            assert_eq!(ntok(t, P0), 1, "not your turn");
            next_main(t, P0);
            ping(t, P0, pl(P2), 1);
            only(t, P0, 2, "1/1 red Elemental creature", &[]);
        }),
        // "Whenever enchanted creature is dealt damage, its controller creates that many 1/1
        // green Squirrel creature tokens."
        ("Druid's Call", |t, n| {
            let w = t.battlefield(P1, "Hexplate Golem");
            let other = t.battlefield(P1, "Hexplate Golem");
            let a = t.battlefield(P0, n);
            attach(t, a, w);
            ping(t, P0, obj(other), 2);
            assert_eq!(ntok(t, P1), 0, "another creature");
            ping(t, P0, obj(w), 3);
            only(t, P1, 3, "1/1 green Squirrel creature", &[]);
            assert_eq!(ntok(t, P0), 0, "its controller creates them");
            // Two sources at the same time: once, as a ruling on the same words says (Zalto,
            // Fire Giant Duke, 2021-07-23).
            let w = t.battlefield(P1, "Hexplate Golem");
            attach(t, a, w);
            let (r, s) = (t.battlefield(P0, "Sol Ring"), t.battlefield(P0, "Sol Ring"));
            t.g.deal_damage_batch(vec![(r, obj(w), 1), (s, obj(w), 3)], false);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            only(t, P1, 7, "1/1 green Squirrel creature", &[]);
        }),
        // "Enrage — Whenever this creature is dealt damage, create a 1/1 green Saproling
        // creature token."
        ("Overgrown Armasaur", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Craw Wurm");
            ping(t, P0, obj(b), 1);
            assert_eq!(ntok(t, P0), 0, "another creature");
            ruling!("Overgrown Armasaur", "If multiple sources deal damage to a creature with an enrage ability at the same time, most likely because multiple creatures blocked that creature, the enrage ability triggers only once.");
            let x = t.battlefield(P1, "Memnite");
            let y = t.battlefield(P1, "Memnite");
            t.attack(&[(c, pl(P1))], &[(x, c), (y, c)]);
            t.resolve_all();
            assert_eq!(damage(t, c), 2);
            only(t, P0, 1, "1/1 green Saproling creature", &[]);
            ruling!("Overgrown Armasaur", "If lethal damage is dealt to a creature with an enrage ability, that ability triggers.");
            ping(t, P1, obj(c), 5);
            assert!(!t.on_battlefield(c));
            only(t, P0, 2, "1/1 green Saproling creature", &[]);
        }),
        // "Whenever one or more creatures your opponents control are dealt excess noncombat
        // damage, create a Treasure token."
        ("Magmatic Galleon", |t, n| {
            t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let pw = t.battlefield(P1, "Chandra Nalaar");
            ping(t, P0, obj(theirs), 2);
            ping(t, P0, obj(mine), 3);
            ping(t, P0, obj(pw), 7);
            assert!(!t.on_battlefield(theirs) && !t.on_battlefield(mine));
            assert!(!t.on_battlefield(pw));
            // Excess combat damage.
            let w = t.battlefield(P0, "Craw Wurm");
            let bl = t.battlefield(P1, "Grizzly Bears");
            blocked_attack(t, w, bl);
            assert!(!t.on_battlefield(bl));
            assert_eq!(
                ntok(t, P0),
                0,
                "lethal, no excess; your creature; a planeswalker; combat damage"
            );
            ruling!(
                "Magmatic Galleon",
                "damage already marked on the creature is taken into account"
            );
            let g = t.battlefield(P1, "Hill Giant");
            ping(t, P0, obj(g), 1);
            ping(t, P0, obj(g), 3);
            treasures(t, P0, 1);
            let a = t.battlefield(P1, "Memnite");
            let b = t.battlefield(P1, "Memnite");
            damage_together(t, &[(obj(a), 2), (obj(b), 2)]);
            let ts = treasures(t, P0, 2);
            spend_treasure(t, ts[0]);
            // Its own 5 damage as it enters.
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(b)]);
            etb(&mut t2, P0, n);
            assert!(!t2.on_battlefield(b));
            treasures(&t2, P0, 1);
        }),
    ]);
}
