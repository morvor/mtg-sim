//! verified-gap-2 (chunk D): activated abilities that exile cards from a library (with or
//! without a permission to play them, and for how long), from a hand, or that use cards
//! "exiled with" the source (linked abilities, CR 607). Each row checks which cards went
//! to exile, that the permission works and ends when the text says, the linked card (not
//! another exiled card) is the one used, and each cost and restriction.

use super::vg2d_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether `p` may play the land `id` (from exile) now; plays it if so.
fn plays(t: &mut TestGame, p: PlayerId, id: ObjectId) -> bool {
    let id = t.g.current(id);
    let ok = t.play_land(p, id).is_ok();
    t.clear_answers();
    ok
}

#[test]
fn vg2d_exile_top_and_play() {
    cr!("602.2", "406.2", "611.2a");
    let rows: &[Row] = &[
        ("Professional Face-Breaker", || {
            // "Sacrifice a Treasure: Exile the top card of your library. You may play that
            // card this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Professional Face-Breaker");
            let food = predef(&mut t, P0, "Food");
            let theirs = predef(&mut t, P1, "Treasure");
            assert!(
                refused(&mut t, P0, s, "exile the top card", &[]),
                "no Treasure"
            );
            let tr = predef(&mut t, P0, "Treasure");
            let top = stack(&mut t, P0, &["Forest"]);
            choose(&mut t, P0, &[tr]);
            run(&mut t, P0, s, "exile the top card", &[]);
            chose_among(&t, tr, &[tr], &[food, theirs]);
            token_gone(&t, tr);
            exiled(&t, top[0]);
            assert!(plays(&mut t, P0, top[0]), "this turn");
            assert!(t.on_battlefield(top[0]));
            // Not on a later turn.
            let tr = predef(&mut t, P0, "Treasure");
            let top = stack(&mut t, P0, &["Island"]);
            choose(&mut t, P0, &[tr]);
            run(&mut t, P0, s, "exile the top card", &[]);
            p0_next_main(&mut t);
            assert!(!plays(&mut t, P0, top[0]), "only that turn");
            exiled(&t, top[0]);
        }),
        ("Diversion Specialist", || {
            // "{1}, Sacrifice another creature or enchantment: Exile the top card of your
            // library. You may play it this turn." A creature, then an enchantment.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Diversion Specialist");
            pay(&mut t, P0, "11");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let stone = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let top = stack(&mut t, P0, &["Forest", "Island"]);
            choose(&mut t, P0, &[bear]);
            run(&mut t, P0, s, "exile the top card", &[]);
            chose_among(&t, bear, &[bear, anthem], &[s, stone, theirs]);
            in_yard(&t, bear, P0);
            exiled(&t, top[0]);
            choose(&mut t, P0, &[anthem]);
            run(&mut t, P0, s, "exile the top card", &[]);
            in_yard(&t, anthem, P0);
            exiled(&t, top[1]);
            assert!(plays(&mut t, P0, top[1]));
            p0_next_main(&mut t);
            assert!(!plays(&mut t, P0, top[0]), "only that turn");
        }),
        ("Chase Stein, Runaway", || {
            // "{T}, Discard a card: Exile the top card of your library. Until the end of
            // your next turn, you may play that card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chase Stein, Runaway");
            let top = stack(&mut t, P0, &["Forest"]);
            assert!(
                refused(&mut t, P0, s, "exile the top card", &[]),
                "no card to discard"
            );
            let c = t.hand(P0, "Lightning Bolt");
            run(&mut t, P0, s, "exile the top card", &[]);
            in_yard(&t, c, P0);
            exiled(&t, top[0]);
            p0_next_main(&mut t);
            assert!(plays(&mut t, P0, top[0]), "until the end of P0's next turn");
            // Not the turn after that.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chase Stein, Runaway");
            let top = stack(&mut t, P0, &["Forest"]);
            t.hand(P0, "Lightning Bolt");
            run(&mut t, P0, s, "exile the top card", &[]);
            p0_next_main(&mut t);
            p0_next_main(&mut t);
            assert!(!plays(&mut t, P0, top[0]), "it ended");
        }),
        ("Gwen Stacy // Ghost-Spider", || {
            // "Remove two counters from Ghost-Spider: Exile the top card of your library.
            // You may play that card this turn." Any two counters.
            let mut t = TestGame::new(2);
            let s = back_face(&mut t, P0, "Gwen Stacy // Ghost-Spider");
            add_counters(&mut t, s, "+1/+1", 1);
            let other = with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 2);
            let top = stack(&mut t, P0, &["Forest"]);
            assert!(
                refused(&mut t, P0, s, "exile the top card", &[]),
                "one counter on Ghost-Spider"
            );
            add_counters(&mut t, s, "shield", 1);
            run(&mut t, P0, s, "exile the top card", &[]);
            has_counters(&t, s, &[]);
            has_counters(&t, other, &[("+1/+1", 2)]);
            exiled(&t, top[0]);
            p0_next_main(&mut t);
            assert!(!plays(&mut t, P0, top[0]), "only that turn");
            add_counters(&mut t, s, "+1/+1", 2);
            let top = stack(&mut t, P0, &["Island"]);
            run(&mut t, P0, s, "exile the top card", &[]);
            assert!(plays(&mut t, P0, top[0]), "this turn");
        }),
        ("Jessica Jones, Private Eye", || {
            // "{T}, Put a stun counter on Jessica Jones: Exile the top X cards of your
            // library, where X is Jessica Jones's power. You may play those cards this
            // turn." Power 2 plus a +1/+1 counter: three.
            let mut t = TestGame::new(2);
            let s = with_counters(&mut t, P0, "Jessica Jones, Private Eye", "+1/+1", 1);
            let top = stack(
                &mut t,
                P0,
                &["Forest", "Lightning Bolt", "Island", "Plains"],
            );
            run(&mut t, P0, s, "stun counter", &[]);
            has_counters(&t, s, &[("+1/+1", 1), ("stun", 1)]);
            assert!(is_tapped(&t, s));
            for c in &top[..3] {
                exiled(&t, *c);
            }
            assert_eq!(t.zone(top[3]), Zone::Library(P0));
            assert!(plays(&mut t, P0, top[2]), "this turn");
            p0_next_main(&mut t);
            assert!(!plays(&mut t, P0, top[0]), "only that turn");
        }),
        ("Molly Hayes, Runaway", || {
            // "Power-up — {5}{R}: Put two +1/+1 counters on Molly Hayes. Exile the top card
            // of your library. Until the end of your next turn, you may play that card."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Molly Hayes, Runaway");
            old(&mut t, s);
            pay(&mut t, P0, "5R");
            let top = stack(&mut t, P0, &["Forest"]);
            run(&mut t, P0, s, "two +1/+1 counters", &[]);
            has_counters(&t, s, &[("+1/+1", 2)]);
            exiled(&t, top[0]);
            p0_next_main(&mut t);
            assert!(plays(&mut t, P0, top[0]), "until the end of P0's next turn");
            pay(&mut t, P0, "5R");
            assert!(
                refused(&mut t, P0, s, "two +1/+1 counters", &[]),
                "only once"
            );
            // Not after the end of P0's next turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Molly Hayes, Runaway");
            old(&mut t, s);
            pay(&mut t, P0, "5R");
            let top = stack(&mut t, P0, &["Forest"]);
            run(&mut t, P0, s, "two +1/+1 counters", &[]);
            p0_next_main(&mut t);
            p0_next_main(&mut t);
            assert!(!plays(&mut t, P0, top[0]), "it ended");
        }),
        ("Chaos Harlequin", || {
            // "{R}: Exile the top card of your library. If that card is a land card, this
            // creature gets -4/-0 until end of turn. Otherwise, this creature gets +2/+0
            // until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Chaos Harlequin");
            pay(&mut t, P0, "RR");
            let top = stack(&mut t, P0, &["Forest", "Lightning Bolt"]);
            run(&mut t, P0, s, "exile the top card", &[]);
            exiled(&t, top[0]);
            assert_eq!(t.pt(s), (-2, 4), "a land: -4/-0");
            run(&mut t, P0, s, "exile the top card", &[]);
            exiled(&t, top[1]);
            assert_eq!(t.pt(s), (0, 4), "not a land: +2/+0");
            next_turn(&mut t);
            assert_eq!(t.pt(s), (2, 4), "until end of turn");
        }),
        ("Mystic Forge", || {
            // "{T}, Pay 1 life: Exile the top card of your library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mystic Forge");
            let top = stack(&mut t, P0, &["Forest", "Island"]);
            run(&mut t, P0, s, "exile the top card", &[]);
            exiled(&t, top[0]);
            assert_eq!(t.zone(top[1]), Zone::Library(P0));
            lives(&t, &[19, 20]);
            assert!(is_tapped(&t, s));
            assert!(!plays(&mut t, P0, top[0]), "no permission to play it");
        }),
        ("Yggdrasil, Rebirth Engine", || {
            // "{T}: Exile the top three cards of your library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Yggdrasil, Rebirth Engine");
            let top = stack(&mut t, P0, &["Forest", "Island", "Hill Giant", "Plains"]);
            run(&mut t, P0, s, "top three", &[]);
            for c in &top[..3] {
                exiled(&t, *c);
            }
            assert_eq!(t.zone(top[3]), Zone::Library(P0));
            libs(&t, &[31, 30]);
        }),
        ("Browse", || {
            // "{2}{U}{U}: Look at the top five cards of your library, put one of them into
            // your hand, and exile the rest."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Browse");
            pay(&mut t, P0, "2UU");
            let top = stack(
                &mut t,
                P0,
                &[
                    "Forest",
                    "Island",
                    "Hill Giant",
                    "Plains",
                    "Lightning Bolt",
                    "Swamp",
                ],
            );
            choose(&mut t, P0, &[top[2]]);
            run(&mut t, P0, s, "top five", &[]);
            last_offers(&t, &top[..5], &[top[5]]);
            in_hand_of(&t, top[2], P0);
            for i in [0, 1, 3, 4] {
                exiled(&t, top[i]);
            }
            assert_eq!(top_n(&t, P0, 1), vec![t.g.current(top[5])]);
        }),
        ("Puresight Merrow", || {
            // "{W/U}, {Q}: Look at the top card of your library. You may exile that card."
            ruling!(
                "Puresight Merrow",
                "If the permanent is already untapped, you can’t activate its {Q} ability."
            );
            ruling!(
                "Puresight Merrow",
                "you untap the creature with that ability as a cost"
            );
            for yes in [true, false] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Puresight Merrow");
                pay(&mut t, P0, "WW");
                let top = stack(&mut t, P0, &["Forest"]);
                assert!(
                    refused(&mut t, P0, s, "look at the top card", &[]),
                    "untapped: {{Q}} can't be paid"
                );
                tap1(&mut t, s);
                t.answer_yes(P0, yes);
                run(&mut t, P0, s, "look at the top card", &[]);
                assert!(!is_tapped(&t, s), "untapped as the cost");
                if yes {
                    exiled(&t, top[0]);
                } else {
                    assert_eq!(top_n(&t, P0, 1), vec![top[0]], "left on top");
                }
            }
        }),
        ("Nico Minoru, Runaway", || {
            // "{2}{R}, {T}, Discard a card: Exile cards from the top of your library until
            // you exile a nonland card. You may cast that card without paying its mana
            // cost." (Its first ability then deals 2 damage to each opponent.)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nico Minoru, Runaway");
            pay(&mut t, P0, "2R");
            let c = t.hand(P0, "Lightning Bolt");
            let top = stack(&mut t, P0, &["Forest", "Grizzly Bears", "Island"]);
            t.answer_yes(P0, true);
            run(&mut t, P0, s, "until you exile a nonland card", &[]);
            in_yard(&t, c, P0);
            exiled(&t, top[0]);
            assert!(t.on_battlefield(top[1]), "cast for free");
            assert_eq!(t.zone(top[2]), Zone::Library(P0));
            lives(&t, &[20, 18]);
            // Declined: the card stays in exile.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Nico Minoru, Runaway");
            pay(&mut t, P0, "2R");
            t.hand(P0, "Lightning Bolt");
            let top = stack(&mut t, P0, &["Grizzly Bears"]);
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "until you exile a nonland card", &[]);
            exiled(&t, top[0]);
            lives(&t, &[20, 20]);
        }),
        ("Mindmelter", || {
            // "{3}{C}: Target opponent exiles a card from their hand. Activate only as a
            // sorcery." P1 chooses which.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mindmelter");
            pay(&mut t, P0, "3C");
            let a = t.hand(P1, "Lightning Bolt");
            let b = t.hand(P1, "Forest");
            let mine = t.hand(P0, "Island");
            p1_turn(&mut t);
            assert!(
                refused(&mut t, P0, s, "exiles a card from their hand", &[pl(P1)]),
                "only as a sorcery"
            );
            p0_main(&mut t);
            choose(&mut t, P1, &[b]);
            act(&mut t, P0, s, "exiles a card from their hand", &[pl(P1)]).expect("activating");
            offers_pl(&t, P0, &[P1], &[P0]);
            t.resolve_all();
            p_offers(&t, P1, &[a, b], &[mine]);
            exiled(&t, b);
            in_hand_of(&t, a, P1);
            in_hand_of(&t, mine, P0);
        }),
        ("Dreadlight Monstrosity", || {
            // "{3}{U}{U}: This creature can't be blocked this turn. Activate only if you
            // own a card in exile."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dreadlight Monstrosity");
            pay(&mut t, P0, "3UU");
            let wall = t.battlefield(P1, "Wall of Wood");
            t.exile(P1, "Lightning Bolt");
            assert!(
                refused(&mut t, P0, s, "can't be blocked", &[]),
                "only P1 owns a card in exile"
            );
            t.exile(P0, "Lightning Bolt");
            run(&mut t, P0, s, "can't be blocked", &[]);
            attacking(&mut t, &[s]);
            assert!(!can_block(&mut t, wall, s));
            // This turn only.
            p0_next_main(&mut t);
            attacking(&mut t, &[s]);
            assert!(can_block(&mut t, wall, s), "this turn only");
        }),
        ("Jace Reawakened", || {
            // "+1: You may exile a nonland card with mana value 3 or less from your hand.
            // If you do, it becomes plotted."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Jace Reawakened");
            let ogre = t.hand(P0, "Gray Ogre");
            let giant = t.hand(P0, "Hill Giant");
            let land = t.hand(P0, "Forest");
            t.answer_yes(P0, true);
            choose(&mut t, P0, &[ogre]);
            run(&mut t, P0, s, "becomes plotted", &[]);
            p_offers(&t, P0, &[ogre], &[giant, land]);
            exiled(&t, ogre);
            assert!(
                mtg_engine::kw::plot::plotted_turn(&t.g, t.g.current(ogre)).is_some(),
                "plotted"
            );
            assert_eq!(t.counters(s, "loyalty"), 4);
            // Declined.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Jace Reawakened");
            let ogre = t.hand(P0, "Gray Ogre");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "becomes plotted", &[]);
            in_hand_of(&t, ogre, P0);
            assert_eq!(t.counters(s, "loyalty"), 4);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2d_exiled_with_linked() {
    cr!("602.2", "607.1", "607.2a");
    let rows: &[Row] = &[
        ("Shelob, Dread Weaver", || {
            // "Whenever a nontoken creature an opponent controls dies, exile it." / "{X}{1}
            // {B}: Put target creature card with mana value X exiled with Shelob onto the
            // battlefield tapped under your control." X = 2.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shelob, Dread Weaver");
            let pinger = t.battlefield(P0, "Prodigal Sorcerer");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            let other = t.exile(P1, "Grizzly Bears");
            hit(&mut t, pinger, ob(bear), 2);
            t.resolve_all();
            hit(&mut t, pinger, ob(giant), 3);
            t.resolve_all();
            exiled(&t, bear);
            exiled(&t, giant);
            pay(&mut t, P0, "3B");
            x_is(&mut t, P0, 2);
            let cb = t.g.current(bear);
            act(&mut t, P0, s, "with mana value x exiled", &[ob(cb)]).expect("activating");
            let c = offered(&t, P0);
            assert!(c.contains(&ob(t.g.current(bear))));
            assert!(!c.contains(&ob(t.g.current(giant))), "mana value 4");
            assert!(!c.contains(&ob(other)), "not exiled with Shelob");
            t.resolve_all();
            assert!(t.on_battlefield(bear));
            assert_eq!(t.obj_now(bear).controller, P0);
            assert!(is_tapped(&t, bear));
            exiled(&t, giant);
        }),
        ("The Darkness Crystal", || {
            // "If a nontoken creature an opponent controls would die, instead exile it and
            // you gain 2 life." / "{4}{B}{B}, {T}: Put target creature card exiled with The
            // Darkness Crystal onto the battlefield tapped under your control with two
            // additional +1/+1 counters on it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Darkness Crystal");
            let pinger = t.battlefield(P0, "Prodigal Sorcerer");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let other = t.exile(P1, "Hill Giant");
            hit(&mut t, pinger, ob(bear), 2);
            t.resolve_all();
            exiled(&t, bear);
            lives(&t, &[22, 20]);
            pay(&mut t, P0, "4BB");
            let cb = t.g.current(bear);
            act(&mut t, P0, s, "exiled with", &[ob(cb)]).expect("activating");
            let c = offered(&t, P0);
            assert!(c.contains(&ob(t.g.current(bear))));
            assert!(!c.contains(&ob(other)), "not exiled with the Crystal");
            t.resolve_all();
            assert!(t.on_battlefield(bear));
            assert_eq!(t.obj_now(bear).controller, P0);
            assert!(is_tapped(&t, bear));
            has_counters(&t, bear, &[("+1/+1", 2)]);
            assert_eq!(t.pt(bear), (4, 4));
        }),
        ("Shell of the Last Kappa", || {
            // "{3}, {T}: Exile target instant or sorcery spell that targets you." / "{3},
            // {T}, Sacrifice Shell of the Last Kappa: You may cast a spell from among cards
            // exiled with Shell of the Last Kappa without paying its mana cost."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shell of the Last Kappa");
            pay(&mut t, P0, "3");
            pay(&mut t, P1, "R");
            let unlinked = t.exile(P0, "Lightning Bolt");
            let bolt = t.hand(P1, "Lightning Bolt");
            t.g.turn.priority = Some(P1);
            let bolt = t.cast_with(P1, bolt, &[pl(P0)]).expect("P1's Bolt at P0");
            run(&mut t, P0, s, "spell that targets you", &[ob(bolt)]);
            exiled(&t, bolt);
            lives(&t, &[20, 20]);
            p0_next_main(&mut t);
            pay(&mut t, P0, "3");
            t.answer_yes(P0, true);
            let cb = t.g.current(bolt);
            choose(&mut t, P0, &[cb]);
            t.answer_targets(P0, &[pl(P1)]);
            run(&mut t, P0, s, "cast a spell from among", &[]);
            chose_among(&t, cb, &[cb], &[unlinked]);
            in_yard(&t, s, P0);
            lives(&t, &[20, 17]);
            in_yard(&t, bolt, P1);
            exiled(&t, unlinked);
            // Declined: nothing cast; the card stays exiled.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shell of the Last Kappa");
            pay(&mut t, P0, "3");
            pay(&mut t, P1, "R");
            let bolt = t.hand(P1, "Lightning Bolt");
            t.g.turn.priority = Some(P1);
            let bolt = t.cast_with(P1, bolt, &[pl(P0)]).expect("P1's Bolt at P0");
            run(&mut t, P0, s, "spell that targets you", &[ob(bolt)]);
            p0_next_main(&mut t);
            pay(&mut t, P0, "3");
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "cast a spell from among", &[]);
            exiled(&t, bolt);
            lives(&t, &[20, 20]);
            // Only an instant or sorcery spell that targets P0: not one that targets P0's
            // creature, nor an Aura spell that targets P0.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shell of the Last Kappa");
            pay(&mut t, P0, "3");
            let mine = t.battlefield(P0, "Grizzly Bears");
            p1_turn(&mut t);
            pay(&mut t, P1, "1R");
            let curse = t.hand(P1, "Curse of the Pierced Heart");
            let curse = t.cast_with(P1, curse, &[pl(P0)]).expect("P1's Curse on P0");
            pay(&mut t, P1, "R");
            let at_bear = t.hand(P1, "Lightning Bolt");
            let at_bear = t
                .cast_with(P1, at_bear, &[ob(mine)])
                .expect("P1's Bolt at the bear");
            pay(&mut t, P1, "R");
            let bolt = t.hand(P1, "Lightning Bolt");
            let bolt = t.cast_with(P1, bolt, &[pl(P0)]).expect("P1's Bolt at P0");
            act(&mut t, P0, s, "spell that targets you", &[ob(bolt)]).expect("activating");
            let c = offered(&t, P0);
            assert!(c.contains(&ob(bolt)), "an instant that targets P0");
            assert!(!c.contains(&ob(at_bear)), "it targets a creature, not P0");
            assert!(
                !c.contains(&ob(curse)),
                "an Aura spell isn't an instant or sorcery"
            );
            t.resolve_all();
            exiled(&t, bolt);
            assert_eq!(t.life(P0), 20);
            // A sorcery spell that targets P0.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shell of the Last Kappa");
            pay(&mut t, P0, "3");
            p1_turn(&mut t);
            pay(&mut t, P1, "4R");
            let axe = t.hand(P1, "Lava Axe");
            let axe = t
                .cast_with(P1, axe, &[pl(P0)])
                .expect("P1's Lava Axe at P0");
            run(&mut t, P0, s, "spell that targets you", &[ob(axe)]);
            exiled(&t, axe);
            lives(&t, &[20, 20]);
        }),
        ("Gustha's Scepter", || {
            // "{T}: Exile a card from your hand face down. You may look at it for as long
            // as it remains exiled." / "{T}: Return a card you own exiled with this
            // artifact to your hand."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Gustha's Scepter");
            let card = t.hand(P0, "Lightning Bolt");
            let other = t.exile(P0, "Hill Giant");
            choose(&mut t, P0, &[card]);
            run(&mut t, P0, s, "face down", &[]);
            exiled(&t, card);
            assert!(t.obj_now(card).face_down);
            p0_next_main(&mut t);
            run(&mut t, P0, s, "card you own exiled with", &[]);
            in_hand_of(&t, card, P0);
            exiled(&t, other);
        }),
    ];
    run_rows(rows);
}
