//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that return cards or
//! permanents, each alone keeping a round-trip card from being verified. First part: modal
//! enters and dies triggers, and abilities that trigger at the beginning of a step or phase.
//! Each case compares the whole game before and after the ability resolves (see
//! `vg6a_common`).

use super::vg6a_common::*;

#[test]
fn it_enters_or_dies_and_modes_are_chosen() {
    cr!("603.3c", "700.2b", "603.3d", "115.1d");
    cases(&[
        // "When Wesley Crusher enters, choose two — • Counter target noncreature spell unless
        // its controller pays {2}. • Return target creature with mana value 2 or less to its
        // owner's hand. • Target creature can't be blocked this turn. • Target player draws two
        // cards, then discards two cards."
        ("Wesley Crusher, Starfleet Cadet", |t, n| {
            cr!("202.3e", "118.12a", "509.1b", "700.2d");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let bear = t.battlefield(P1, "Runeclaw Bear");
            let lion = t.battlefield(P0, "Savannah Lions");
            give(t, lion, P1);
            let courser = t.battlefield(P1, "Centaur Courser");
            ruling!(
                "Wesley Crusher, Starfleet Cadet",
                "If a creature on the battlefield has {X} in its mana cost, X is 0"
            );
            let hydra = t.battlefield(P1, "Voracious Hydra");
            let token = one_token(t, P1);
            t.battlefield(P1, "Sol Ring");
            // No spell to counter: the first mode can't be chosen.
            modes(t, &[2, 3]);
            aim(t, bears);
            t.answer_targets(P0, &[pl(P1)]);
            let w = arrives(t, n);
            could_choose(t, (2, 2), &[1, 2, 3]);
            could_target(t, P0, (1, 1), &[pl(P0), pl(P1)]);
            tgt_back(t, 1, &[bears, bear, lion, courser, hydra, token, w]);
            let kept = t.hand(P1, "Forest");
            let a = t.library_top(P1, "Shock");
            let b = t.library_top(P1, "Divination");
            take(t, P1, &[a, kept]);
            let g = Zone::Graveyard(P1);
            does(
                t,
                &[To(b, Zone::Hand(P1)), To(a, g), To(kept, g), Picks(P1)],
            );
            jump(t, P0);
            picked_from(t, P1, (2, 2), &[a, b, kept]);
            for _ in 0..2 {
                assert!(!could_block(t, bears, courser), "it can't be blocked");
                untap(t, bears);
                at(t, P0, Step::PostcombatMain);
                jump(t, P0);
            }
            // The next turn, P1's, it can be. (P1 controls it then.)
            next_main(t, P1);
            give(t, bears, P1);
            let wall = t.battlefield(P0, "Steel Wall");
            attack_as(t, &[(bears, pl(P0))], 0);
            block_n(t, &[(wall, bears)], 0);
            end_combat(t);
            for x in [bears, wall, w] {
                vanish(t, x);
            }
            // P1's Divination and Ambush Viper, P0's Shock and an ability of P1's Prodigal
            // Sorcerer are on the stack.
            for pays in [false, true] {
                jump(t, P1);
                let tim = t.battlefield(P1, "Prodigal Sorcerer");
                let d = cast_n(t, P1, "Divination", &[], 0);
                cast_n(t, P1, "Ambush Viper", &[], 0);
                let s = cast_n(t, P0, "Shock", &[pl(P1)], 0);
                act(t, P1, tim, "1 damage", &[pl(P0)]).expect("its ability");
                t.lands(P1, "Wastes", 3);
                modes(t, &[0, 1]);
                aim(t, d);
                let back = if pays { lion } else { bear };
                aim(t, back);
                let w = t.enter(P0, n);
                stacked(t, 5, "it entered");
                could_choose(t, (2, 2), &[0, 1, 2, 3]);
                tgt_back(t, 1, &[d, s]);
                if pays {
                    tgt(t, &[lion, hydra, token]);
                } else {
                    tgt(t, &[bear, lion, hydra, token]);
                }
                t.answer_yes(P1, pays);
                if pays {
                    top_does(t, &[Asks(P1), Paid(P1, 2), To(lion, HAND)]);
                } else {
                    let h = Zone::Hand(P1);
                    top_does(t, &[Asks(P1), To(d, Zone::Graveyard(P1)), To(bear, h)]);
                }
                clear_stack(t);
                vanish(t, w);
            }
            // P1 casts P0's card: its controller, P1, may pay.
            jump(t, P1);
            let ring = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P1, &[obj(ring)]);
            enters(t, P1, "Hostage Taker", 1);
            t.lands(P1, "Wastes", 3);
            let ring = t.g.current(ring);
            let ring = cast_card_as(t, P1, ring, CastMethod::Normal, &[], 0);
            assert_eq!((t.obj(ring).owner, t.obj(ring).controller), (P0, P1));
            modes(t, &[0, 1]);
            aim(t, ring);
            aim(t, hydra);
            t.enter(P0, n);
            stacked(t, 2, "it entered");
            t.answer_yes(P1, true);
            let h = Zone::Hand(P1);
            top_does(t, &[Asks(P1), Paid(P1, 2), To(hydra, h)]);
            // Only one mode has a legal target.
            ruling!(
                "Wesley Crusher, Starfleet Cadet",
                "In those cases, the ability will be removed from the stack with no effect. You can't choose only one mode."
            );
            let mut t = TestGame::new(2);
            let w = t.enter(P0, n);
            vanish(&mut t, w);
            stacked(&mut t, 0, "two modes can't be chosen");
        }),
        // "When Kairi dies, choose one — • Return any number of target nonland permanents with
        // total mana value 6 or less to their owners' hands. • Mill six cards, then return up to
        // two instant and/or sorcery cards from your graveyard to your hand."
        ("Kairi, the Swirling Sky", |t, n| {
            cr!("603.6c", "601.2c", "701.17a", "202.3");
            let ring = t.battlefield(P0, "Sol Ring");
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            let giant = t.battlefield(P1, "Hill Giant");
            let courser = t.battlefield(P1, "Centaur Courser");
            t.lands(P1, "Forest", 1);
            tap(t, ring);
            let token = soldiers(t, P1)[0];
            // (Each Kairi here is P1's card under P0's control.)
            let k = on_loan(t, n);
            let other = all_tokens(t, P1)[1];
            vanish(t, other);
            land_token(t, P1);
            // Mana value 4 + 2 = 6.
            mode(t, 0);
            aims(t, &[giant, bears]);
            falls(t, k);
            could_choose(t, (1, 1), &[0, 1]);
            // (Four at most: 0 + 1 + 2 + 3.)
            tgt_n(t, (0, 4), &[ring, bears, giant, courser, token]);
            does(t, &[To(giant, Zone::Hand(P1)), To(bears, HAND)]);
            // None at all; and 4 + 3 = 7 is too much.
            let k = on_loan(t, n);
            mode(t, 0);
            aims(t, &[]);
            falls(t, k);
            does(t, &[]);
            let k = on_loan(t, n);
            let giant = t.battlefield(P1, "Hill Giant");
            mode(t, 0);
            aims(t, &[giant, courser]);
            t.g.destroy(k, None);
            t.resolve_all();
            assert!(t.on_battlefield(giant) || t.on_battlefield(courser));
            // Six cards are milled; the older card can be returned too, Opt stays below.
            let k = on_loan(t, n);
            let old = t.graveyard(P0, "Terminate");
            t.graveyard(P1, "Shock");
            t.library_top(P0, "Opt");
            let [a, b, c, d, e, f] = stack_lib(
                t,
                [
                    "Divination",
                    "Forest",
                    "Craw Wurm",
                    "Lightning Bolt",
                    "Sol Ring",
                    "Pacifism",
                ],
            );
            mode(t, 1);
            falls(t, k);
            take(t, P0, &[old, d]);
            does(
                t,
                &[
                    To(a, GRAVE),
                    To(b, GRAVE),
                    To(c, GRAVE),
                    To(d, HAND),
                    To(e, GRAVE),
                    To(f, GRAVE),
                    To(old, HAND),
                ],
            );
            picked_from(t, P0, (0, 2), &[old, a, d]);
            // "Up to two": none.
            let k = on_loan(t, n);
            mode(t, 1);
            falls(t, k);
            let opt = top(t, P0);
            take(t, P0, &[]);
            does(t, &[To(opt, GRAVE), Mills(P0, 5)]);
        }),
        // "When this creature enters, choose one — • Return target artifact card from your
        // graveyard to your hand. • Scry 3."
        ("Oltec Archaeologists", |t, n| {
            cr!("701.22a");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Sol Ring");
            // No artifact card in P0's graveyard: only the scry.
            let [a, b, c, d] = stack_lib(t, ["Shock", "Forest", "Opt", "Craw Wurm"]);
            mode(t, 1);
            arrives(t, n);
            could_choose(t, (1, 1), &[1]);
            keep(t, true, &[c, a], &[b]);
            does(t, &[Scries(P0, 3), Reorders(P0)]);
            assert_eq!(tops(t, P0, 3), [c, a, d]);
            assert!(at_bottom(t, b));
            let [ring, m, strix] = bury(t, ["Sol Ring", "Memnite", "Baleful Strix"]);
            mode(t, 0);
            aim(t, m);
            comes(t, n);
            could_choose(t, (1, 1), &[0, 1]);
            tgt(t, &[ring, m, strix]);
            does(t, &[To(m, HAND)]);
        }),
        // "When this creature enters, choose one — • Return target creature card from your
        // graveyard to your hand. • Target opponent reveals their hand. You choose a noncreature
        // card from it. That player discards that card."
        ("Entomber Exarch", |_, n| {
            cr!("701.20a", "701.9a", "806.1");
            let t = &mut TestGame::new(3);
            let [bears, m, _] = bury(t, ["Grizzly Bears", "Memnite", "Sol Ring"]);
            t.graveyard(P1, "Hill Giant");
            mode(t, 0);
            aim(t, m);
            arrives(t, n);
            could_choose(t, (1, 1), &[0, 1]);
            tgt(t, &[bears, m]);
            does(t, &[To(m, HAND)]);
            t.hand(P1, "Opt");
            let [w, f, s] = ["Craw Wurm", "Forest", "Shock"].map(|c| t.hand(P2, c));
            mode(t, 1);
            t.answer_targets(P0, &[pl(P2)]);
            comes(t, n);
            could_target(t, P0, (1, 1), &[pl(P1), pl(P2)]);
            take(t, P0, &[f]);
            does(
                t,
                &[Shows(w), Shows(f), Shows(s), To(f, Zone::Graveyard(P2))],
            );
            picked_from(t, P0, (1, 1), &[f, s]);
            mode(t, 0);
            takes_itself(t, n, false, HAND, &[], 0);
        }),
        // "When this creature enters, choose one — • Return target Spacecraft card from your
        // graveyard to your hand. • Surveil 2."
        ("Emergency Holographic Crew", |t, n| {
            cr!("701.25a", "205.3g");
            let [_, _, a, b] = bury(
                t,
                [
                    "Smuggler's Copter",
                    "Memnite",
                    "Wurmwall Sweeper",
                    "Uthros Research Craft",
                ],
            );
            t.graveyard(P1, "Wurmwall Sweeper");
            mode(t, 0);
            aim(t, b);
            arrives(t, n);
            could_choose(t, (1, 1), &[0, 1]);
            tgt(t, &[a, b]);
            does(t, &[To(b, HAND)]);
            let [x, y, z] = stack_lib(t, ["Shock", "Forest", "Opt"]);
            mode(t, 1);
            comes(t, n);
            keep(t, false, &[y], &[x]);
            does(t, &[Surveils(P0, 2), To(x, GRAVE)]);
            assert_eq!(tops(t, P0, 2), [y, z]);
        }),
        // "When this creature enters, choose one — • Return up to one target Ninja or Rogue
        // creature card from your graveyard to your hand. • Put target creature card from your
        // graveyard on top of your library."
        ("Kami of Restless Shadows", |t, n| {
            cr!("115.6");
            // Morsel Theft is a Rogue card, but no creature card.
            let [bears, _, ninja, rogue, _] = bury(
                t,
                [
                    "Memnite",
                    "Morsel Theft",
                    "Ninja of the Deep Hours",
                    "Cormela, Glamour Thief",
                    "Sol Ring",
                ],
            );
            t.graveyard(P1, "Ninja of the Deep Hours");
            for (pick, went) in [(vec![], vec![]), (vec![rogue], vec![To(rogue, HAND)])] {
                mode(t, 0);
                aims(t, &pick);
                arrives(t, n);
                could_choose(t, (1, 1), &[0, 1]);
                tgt_n(t, (0, 1), &[ninja, rogue]);
                does(t, &went);
            }
            mode(t, 1);
            aim(t, bears);
            comes(t, n);
            tgt(t, &[ninja, bears]);
            does(t, &[To(bears, LIB)]);
            assert_eq!(top(t, P0), t.g.current(bears));
            mode(t, 1);
            takes_itself(t, n, false, LIB, &[], 0);
        }),
    ]);
}

#[test]
fn a_combat_or_main_phase_or_an_end_step_begins() {
    cr!("603.2b", "113.6m", "603.4");
    cases(&[
        // "At the beginning of combat on your turn, if two or more creatures died this turn,
        // return this card from your graveyard to the battlefield."
        ("Darklight Phoenix", |t, n| {
            cr!("700.4");
            let p = t.graveyard(P0, n);
            t.battlefield(P0, n);
            let die = |t: &mut TestGame, v: &[(PlayerId, &str)]| {
                for (p, c) in v {
                    let c = t.battlefield(*p, c);
                    dying(t, c, 0);
                }
            };
            die(t, &[(P0, "Grizzly Bears"), (P0, "Sol Ring")]);
            trigger_at(t, P0, COMBAT, 0);
            next_main(t, P1);
            die(t, &[(P0, "Grizzly Bears"), (P1, "Hill Giant")]);
            trigger_at(t, P1, COMBAT, 0);
            // Those of the last turn don't count.
            next_main(t, P0);
            die(t, &[(P1, "Hill Giant")]);
            trigger_at(t, P0, COMBAT, 0);
            next_main(t, P0);
            die(t, &[(P0, "Grizzly Bears"), (P1, "Hill Giant")]);
            trigger_at(t, P0, COMBAT, 1);
            does(t, &[To(p, FIELD)]);
            // It has left the graveyard before the ability resolves.
            cr!("400.7");
            next_main(t, P0);
            let p = t.graveyard(P0, n);
            die(
                t,
                &[
                    (P0, "Grizzly Bears"),
                    (P1, "Hill Giant"),
                    (P1, "Hill Giant"),
                ],
            );
            trigger_at(t, P0, COMBAT, 1);
            vanish(t, p);
            does(t, &[]);
        }),
        // "Ferocious — At the beginning of combat on your turn, if you control a creature with
        // power 4 or greater, you may pay {R}. If you do, return this card from your graveyard
        // to the battlefield."
        ("Flamewake Phoenix", |t, n| {
            cr!("603.5", "207.2c");
            let p = t.graveyard(P0, n);
            t.graveyard(P0, "Wall of Wood");
            t.lands(P0, "Mountain", 2);
            t.lands(P1, "Mountain", 2);
            t.battlefield(P0, "Centaur Courser");
            t.battlefield(P1, "Craw Wurm");
            trigger_at(t, P0, COMBAT, 0);
            next_main(t, P1);
            let hulk = t.battlefield(P0, "Phyrexian Hulk");
            trigger_at(t, P1, COMBAT, 0);
            next_main(t, P0);
            vanish(t, hulk);
            let four = one_token(t, P0);
            with_p1p1_on(t, four, 3);
            t.answer_yes(P0, false);
            trigger_at(t, P0, COMBAT, 1);
            does(t, &[Asks(P0)]);
            next_main(t, P0);
            trigger_at(t, P0, COMBAT, 1);
            vanish(t, four);
            t.settle();
            ruling!(
                "Flamewake Phoenix",
                "You won't get a chance to pay {R}, and Flamewake Phoenix won't return to the battlefield."
            );
            does(t, &[]);
            next_main(t, P0);
            on_loan(t, "Craw Wurm");
            t.answer_yes(P0, true);
            trigger_at(t, P0, COMBAT, 1);
            does(t, &[Asks(P0), Paid(P0, 1), To(p, FIELD)]);
            next_main(t, P0);
            trigger_at(t, P0, COMBAT, 0);
        }),
        // "At the beginning of each of your postcombat main phases, return target Plant,
        // Treefolk, or land card from your graveyard to your hand."
        ("Kirri, Talented Sprout", |t, n| {
            cr!("505.1a", "603.3d", "500.8");
            let post = Step::PostcombatMain;
            on_loan(t, n);
            let gy = bury(
                t,
                [
                    "Carnivorous Plant",
                    "Indomitable Ancients",
                    "Forest",
                    "Crib Swap",
                    "Grizzly Bears",
                    "Pacifism",
                ],
            );
            t.graveyard(P1, "Forest");
            aim(t, gy[2]);
            trigger_at(t, P0, post, 1);
            tgt(t, &gy[..4]);
            does(t, &[To(gy[2], HAND)]);
            // "Each": an additional main phase is one of them.
            let a = t.battlefield(P0, "Hill Giant");
            aim(t, gy[1]);
            cast_resolve(t, P0, "Relentless Assault", &[]);
            attack_n(t, &[a], 0);
            t.advance_to(P0, Step::EndOfCombat);
            trigger_at(t, P0, post, 1);
            tgt(t, &[gy[0], gy[1], gy[3]]);
            does(t, &[To(gy[1], HAND)]);
            trigger_at(t, P1, post, 0);
            trigger_at(t, P0, Step::PrecombatMain, 0);
            aim(t, gy[0]);
            trigger_at(t, P0, post, 1);
            does(t, &[To(gy[0], HAND)]);
        }),
        // "At the beginning of your end step, if you're the monarch, return up to one target
        // creature card from your graveyard to your hand."
        ("Grave Venerations", |t, n| {
            cr!("726.2", "115.6", "513.1");
            on_loan(t, n);
            let [bears, m, _] = bury(t, ["Grizzly Bears", "Memnite", "Sol Ring"]);
            t.graveyard(P1, "Hill Giant");
            ends(t, 0, 0);
            t.g.monarch = Some(P1);
            // The monarch draws a card at their own end step.
            ends(t, 1, 0);
            t.g.monarch = Some(P0);
            aims(t, &[m]);
            ends(t, 0, 2);
            tgt_n(t, (0, 1), &[bears, m]);
            all_do(t, &[To(m, HAND), Draws(P0, 1)]);
            aims(t, &[]);
            ends(t, 0, 2);
            all_do(t, &[Draws(P0, 1)]);
            // P1 becomes the monarch before the abilities resolve.
            ruling!(
                "Grave Venerations",
                "a different player becomes the monarch before that ability resolves, the first player will still draw the card."
            );
            aims(t, &[bears]);
            ends(t, 0, 2);
            t.g.monarch = Some(P1);
            all_do(t, &[Draws(P0, 1)]);
        }),
        // "At the beginning of your end step, return a land you control to its owner's hand."
        // ("Zell Dincht gets +1/+0 for each land you control.")
        ("Zell Dincht", |t, n| {
            cr!("608.2d", "513.1", "400.3");
            let z = on_loan(t, n);
            let mine = t.battlefield(P0, "Forest");
            let lent = t.battlefield(P1, "Island");
            give(t, lent, P0);
            let token = land_token(t, P0);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Mountain");
            take(t, P0, &[lent]);
            trigger_at(t, P0, Step::End, 1);
            does(t, &[To(lent, Zone::Hand(P1)), Pt(z, 2, 3)]);
            picked_from(t, P0, (1, 1), &[mine, lent, token]);
            take(t, P0, &[token]);
            ends(t, 0, 1);
            does(t, &[To(token, Zone::Nowhere), Pt(z, 1, 3)]);
            ends(t, 0, 1);
            does(t, &[To(mine, HAND), Pt(z, 0, 3)]);
            ends(t, 0, 1);
            does(t, &[]);
        }),
        // "At the beginning of your second main phase, if a player was dealt combat damage by a
        // Zombie this turn, mill three cards, then you may return a creature card from your
        // graveyard to your hand."
        ("Lost Monarch of Ifnir", |t, n| {
            cr!("505.1a", "505.1b", "701.17a", "603.5");
            let post = Step::PostcombatMain;
            let l = on_loan(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let wall = t.battlefield(P1, "Wall of Wood");
            // The Bears' combat damage, and a Zombie's noncombat damage.
            swing(t, P1, &[bears]);
            pings_n(t, l, pl(P1), 0);
            trigger_at(t, P0, post, 0);
            // A Zombie dealt it to a creature (and afflict isn't damage).
            next_main(t, P0);
            combat(t, &[(l, pl(P1))], &[(wall, l)]);
            assert_eq!(t.life(P1), 14);
            trigger_at(t, P0, post, 0);
            // P1's turn: its Zombie deals combat damage to P0.
            let z = t.battlefield(P1, "Warpath Ghoul");
            next_main(t, P1);
            swing(t, P0, &[z]);
            trigger_at(t, P1, post, 0);
            trigger_at(t, P0, Step::PrecombatMain, 0);
            swing(t, P1, &[l]);
            let old = t.graveyard(P0, "Hill Giant");
            t.graveyard(P1, "Hill Giant");
            t.library_top(P0, "Memnite");
            let [a, b, c] = stack_lib(t, ["Craw Wurm", "Forest", "Ornithopter"]);
            trigger_at(t, P0, post, 1);
            t.answer_yes(P0, true);
            take(t, P0, &[a]);
            does(t, &[Asks(P0), To(a, HAND), To(b, GRAVE), To(c, GRAVE)]);
            picked_from(t, P0, (1, 1), &[old, a, c]);
            // Combat damage to P0, twice, by P1's Zombie.
            next_main(t, P0);
            combat_hits_you(t, z, 1);
            combat_hits_you(t, z, 1);
            trigger_at(t, P0, post, 1);
            t.answer_yes(P0, false);
            does(t, &[Asks(P0), Mills(P0, 3)]);
            // The turn's third main phase isn't the second one.
            cast_resolve(t, P0, "Relentless Assault", &[]);
            t.advance_to(P0, Step::EndOfCombat);
            trigger_at(t, P0, post, 0);
            // A Zombie token.
            next_main(t, P0);
            let token = makes_tokens(t, P0, "Moan of the Unhallowed")[0];
            combat_hits_you(t, token, 1);
            trigger_at(t, P0, post, 1);
            t.answer_yes(P0, false);
            does(t, &[Asks(P0), Mills(P0, 3)]);
            // The Monarch's own card, too, when it has died by then.
            vanish(t, l);
            let own = t.battlefield(P0, n);
            next_main(t, P0);
            combat_hits_you(t, token, 1);
            trigger_at(t, P0, post, 1);
            t.g.destroy(own, None);
            let own = t.g.current(own);
            t.answer_yes(P0, true);
            take(t, P0, &[own]);
            does(t, &[Asks(P0), To(own, HAND), Mills(P0, 3)]);
        }),
    ]);
}

#[test]
fn an_upkeep_begins() {
    cr!("603.2b", "503.1a");
    cases(&[
        // "At the beginning of each upkeep, if an opponent was dealt noncombat damage last turn,
        // return this card from your graveyard to your hand."
        ("Command the Stage", |t, n| {
            cr!("603.4", "113.6m", "120.2b");
            let c = t.graveyard(P0, n);
            t.hand(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            // Combat damage to P1, and noncombat damage to P0 and to a creature.
            let shock = |t: &mut TestGame, to: Entity| {
                cast_resolve(t, P0, "Shock", &[to]);
            };
            shock(t, obj(giant));
            shock(t, pl(P0));
            swing(t, P1, &[bears]);
            trigger_at(t, P1, Step::Upkeep, 0);
            shock(t, pl(P1));
            shock(t, pl(P1));
            trigger_at(t, P0, Step::Upkeep, 1);
            does(t, &[To(c, HAND)]);
            // At the next upkeep that's two turns ago.
            let c = t.graveyard(P0, n);
            trigger_at(t, P1, Step::Upkeep, 0);
            next_main(t, P0);
            // P1's colorless token deals it (whoever's source, whatever it is).
            let token = predef(t, P1, "Treasure");
            pings_n(t, token, pl(P1), 0);
            trigger_at(t, P1, Step::Upkeep, 1);
            does(t, &[To(c, HAND)]);
        }),
        // "At the beginning of your upkeep, flip a coin. If you lose the flip, return this
        // creature to its owner's hand."
        ("Scoria Wurm", |t, n| {
            cr!("705.2", "400.3");
            let w = t.battlefield(P1, n);
            give(t, w, P0);
            // P0 calls heads each time.
            for won in [true, false] {
                t.answer(P0, DecisionKind::Option, Answer::Index(0));
                t.g.dice.loaded_coins.push_back(won);
                upkeeps(t, 0, 1);
                if won {
                    does(t, &[]);
                } else {
                    does(t, &[To(w, Zone::Hand(P1))]);
                }
                assert_eq!(coin_flippers(t), [P0]);
            }
        }),
        // "At the beginning of your upkeep, if there are four or more creature cards in your
        // graveyard, return a creature card at random from your graveyard to your hand."
        ("Viconia, Drow Apostate", |t, n| {
            cr!("603.4", "701.9b");
            let lent = on_loan(t, n);
            let mut all = bury(t, ["Grizzly Bears", "Memnite", "Hill Giant"]).to_vec();
            let others = bury(t, ["Sol Ring", "Forest"]);
            t.graveyard(P1, "Craw Wurm");
            upkeeps(t, 0, 0);
            let last = t.graveyard(P0, "Craw Wurm");
            all.push(last);
            upkeeps(t, 0, 1);
            vanish(t, last);
            does(t, &[]);
            all[3] = t.graveyard(P0, "Craw Wurm");
            all.push(t.graveyard(P0, "Baleful Strix"));
            // Each of the five comes back some time.
            let mut seen = vec![];
            for _ in 0..60 {
                if seen.len() == 5 {
                    break;
                }
                upkeeps(t, 0, 1);
                let (s, asked) = (Snap::of(t), picks(t));
                t.resolve_all();
                assert_eq!(picks(t), asked, "nobody chooses");
                let back: Vec<_> = all.iter().copied().filter(|c| t.zone(*c) == HAND).collect();
                assert_eq!(back.len(), 1);
                s.now(t, &[To(back[0], HAND)]);
                seen.push(t.obj_now(back[0]).chars.name.clone());
                seen.sort();
                seen.dedup();
                all = all.iter().map(|c| t.g.current(*c)).collect();
                let i = all.iter().position(|c| t.zone(*c) == HAND).unwrap();
                moves(t, all[i], GRAVE);
                all[i] = t.g.current(all[i]);
            }
            assert_eq!(seen.len(), 5, "at random");
            assert!(others.iter().all(|c| t.zone(*c) == GRAVE));
            // Viconia's own card is one of the four, and comes back some time, when she has died.
            vanish(t, lent);
            vanish(t, all[0]);
            let mut herself = false;
            for _ in 0..60 {
                let v = t.battlefield(P0, n);
                let one = t.graveyard(P0, "Ornithopter");
                upkeeps(t, 0, 1);
                vanish(t, one);
                vanish(t, all[1]);
                t.g.destroy(v, None);
                t.resolve_all();
                let v = t.g.current(v);
                let now = [v, all[2], all[3], all[4]].map(|c| t.g.current(c));
                assert_eq!(now.iter().filter(|c| t.zone(**c) == HAND).count(), 1);
                herself = t.zone(v) == HAND;
                if herself {
                    break;
                }
                vanish(t, v);
                for i in 2..5 {
                    all[i] = goes(t, all[i], GRAVE, 0);
                }
            }
            assert!(herself, "at random");
        }),
        // "At the beginning of your upkeep, if this card is in your graveyard, you may discard a
        // card. If you do, return this card to your hand."
        ("Gigapede", |t, n| {
            cr!("603.4", "113.6m", "603.5", "701.9b");
            t.battlefield(P0, n);
            upkeeps(t, 0, 0);
            let g = t.graveyard(P0, n);
            t.hand(P1, "Shock");
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            t.answer_yes(P0, false);
            upkeeps(t, 0, 1);
            does(t, &[Asks(P0)]);
            t.answer_yes(P0, true);
            take(t, P0, &[b]);
            upkeeps(t, 0, 1);
            let hand = t.g.player(P0).hand.clone();
            does(t, &[Asks(P0), To(b, GRAVE), To(g, HAND)]);
            picked_from(t, P0, (1, 1), &hand);
            // It leaves the graveyard before the ability resolves.
            moves(t, g, GRAVE);
            upkeeps(t, 0, 1);
            vanish(t, g);
            does(t, &[]);
            assert!(t.zone(a) == HAND);
            // Without a card to discard it stays (whether or not P0 is asked).
            moves(t, g, GRAVE);
            upkeeps(t, 0, 1);
            for c in t.g.player(P0).hand.clone() {
                vanish(t, c);
            }
            t.answer_yes(P0, true);
            t.resolve_all();
            t.clear_answers();
            assert_eq!(t.zone(g), GRAVE);
        }),
        // "At the beginning of your upkeep, if this card is in your graveyard, you may pay 1
        // life. If you do, return it to your hand."
        ("Master of Death", |t, n| {
            cr!("603.4", "113.6m", "603.5", "119.4");
            t.battlefield(P0, n);
            upkeeps(t, 0, 0);
            let g = t.graveyard(P0, n);
            t.answer_yes(P0, false);
            upkeeps(t, 0, 1);
            does(t, &[Asks(P0)]);
            t.answer_yes(P0, true);
            upkeeps(t, 0, 1);
            does(t, &[Asks(P0), Life(P0, -1), To(g, HAND)]);
            moves(t, g, GRAVE);
            upkeeps(t, 0, 1);
            vanish(t, g);
            does(t, &[]);
        }),
        // "At the beginning of your upkeep, if this creature is in your graveyard, you may pay
        // {2}{G}. If you do, return target creature card from your graveyard to your hand."
        ("Genesis", |t, n| {
            cr!("603.4", "113.6m", "603.5", "603.3d");
            t.battlefield(P0, n);
            t.lands(P0, "Forest", 4);
            t.lands(P1, "Forest", 4);
            let [bears, _] = bury(t, ["Memnite", "Sol Ring"]);
            upkeeps(t, 0, 0);
            let g = t.graveyard(P0, n);
            t.graveyard(P1, "Hill Giant");
            aim(t, bears);
            t.answer_yes(P0, false);
            upkeeps(t, 0, 1);
            tgt(t, &[g, bears]);
            does(t, &[Asks(P0)]);
            aim(t, bears);
            t.answer_yes(P0, true);
            upkeeps(t, 0, 1);
            does(t, &[Asks(P0), Paid(P0, 3), To(bears, HAND)]);
            // Genesis itself; and gone from the graveyard, it does nothing.
            t.answer_yes(P0, true);
            upkeeps(t, 0, 1);
            tgt(t, &[g]);
            does(t, &[Asks(P0), Paid(P0, 3), To(g, HAND)]);
            moves(t, g, GRAVE);
            moves(t, bears, GRAVE);
            aim(t, bears);
            upkeeps(t, 0, 1);
            vanish(t, g);
            does(t, &[]);
        }),
        // "At the beginning of your upkeep, you may return target artifact card from your
        // graveyard to the battlefield."
        ("Bringer of the White Dawn", |t, n| {
            cr!("603.5", "603.3d");
            on_loan(t, n);
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Sol Ring");
            upkeeps(t, 0, 0);
            let [ring, m] = bury(t, ["Sol Ring", "Sphinx of the Steel Wind"]);
            aim(t, m);
            t.answer_yes(P0, false);
            upkeeps(t, 0, 1);
            tgt(t, &[ring, m]);
            does(t, &[Asks(P0)]);
            aim(t, m);
            t.answer_yes(P0, true);
            upkeeps(t, 0, 1);
            does(t, &[Asks(P0), To(m, FIELD)]);
        }),
        // "At the beginning of your upkeep, you may return target creature card from your
        // graveyard to your hand."
        ("Ravos, Soultender", |t, n| {
            cr!("603.5", "603.3d");
            on_loan(t, n);
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Hill Giant");
            upkeeps(t, 0, 0);
            let [bears, m] = bury(t, ["Grizzly Bears", "Memnite"]);
            aim(t, m);
            t.answer_yes(P0, false);
            upkeeps(t, 0, 1);
            tgt(t, &[bears, m]);
            does(t, &[Asks(P0)]);
            aim(t, m);
            t.answer_yes(P0, true);
            upkeeps(t, 0, 1);
            does(t, &[Asks(P0), To(m, HAND)]);
        }),
        // "At the beginning of your upkeep, you may return target Goblin card from your
        // graveyard to your hand."
        ("Wort, Boggart Auntie", |t, n| {
            cr!("603.5", "603.3d");
            on_loan(t, n);
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Goblin Piker");
            upkeeps(t, 0, 0);
            let [fire, piker] = bury(t, ["Tarfire", "Goblin Electromancer"]);
            aim(t, fire);
            t.answer_yes(P0, false);
            upkeeps(t, 0, 1);
            tgt(t, &[fire, piker]);
            does(t, &[Asks(P0)]);
            aim(t, fire);
            t.answer_yes(P0, true);
            upkeeps(t, 0, 1);
            does(t, &[Asks(P0), To(fire, HAND)]);
        }),
    ]);
}

#[test]
fn something_happens_while_it_is_in_the_graveyard() {
    cr!("603.2", "113.6m");
    cases(&[
        // "When a Ninja you control enters, you may return this card from your graveyard to the
        // battlefield attached to that creature."
        ("Smoke Shroud", |t, n| {
            cr!("603.6a", "603.5", "303.4i");
            let s = t.graveyard(P0, n);
            t.graveyard(P0, "Wall of Wood");
            let lion = enters(t, P0, "Savannah Lions", 0);
            t.enter(P1, "Ninja of the Deep Hours");
            stacked(t, 0, "an opponent's Ninja");
            let on = t.battlefield(P0, n);
            attach(t, on, lion);
            jump(t, P1);
            let ninja = |t: &mut TestGame, yes: bool| {
                t.answer_yes(P0, yes);
                let c = if yes {
                    enters_on_loan(t, "Ninja of the Deep Hours")
                } else {
                    t.enter(P0, "Ninja of the Deep Hours")
                };
                stacked(t, 1, "a Ninja entered");
                c
            };
            ninja(t, false);
            does(t, &[Asks(P0)]);
            let c = ninja(t, true);
            does(
                t,
                &[
                    Asks(P0),
                    To(s, FIELD),
                    On(s, Some(c)),
                    Pt(c, 3, 3),
                    Gains(c, K::Flying),
                ],
            );
            // The Ninja, a token, has left: there is nothing to attach it to.
            let s = goes(t, s, GRAVE, 0);
            t.answer_yes(P0, true);
            let c = copy_token(t, c, 1);
            vanish(t, c);
            t.resolve_all();
            assert_eq!(t.zone(s), GRAVE);
        }),
        // "When you draw your third card in a turn, return this card from your graveyard to the
        // battlefield tapped."
        ("Sneaky Snacker", |t, n| {
            cr!("121.1", "121.2");
            let s = t.graveyard(P0, n);
            t.graveyard(P0, "Wall of Wood");
            t.battlefield(P0, n);
            draws_n(t, P0, 2, 0);
            draws_n(t, P1, 3, 0);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the third card");
            does(t, &[To(s, FIELD), Taps(s)]);
            moves(t, s, GRAVE);
            draws_n(t, P0, 3, 0);
            // Another turn, and the third of four cards drawn at once.
            next_main(t, P1);
            t.g.draw_cards(P0, 4);
            stacked(t, 1, "the third card that turn");
            does(t, &[To(s, FIELD), Taps(s)]);
        }),
        // "When you proliferate, return this card from your graveyard to your hand."
        ("Voidwing Hybrid", |t, n| {
            cr!("701.34a");
            ruling!(
                "Voidwing Hybrid",
                "triggers even if you chose no permanents or players while doing so."
            );
            let v = t.graveyard(P0, n);
            t.battlefield(P0, n);
            p1_casts(t, "Steady Progress", &[], 0);
            assert_eq!(t.zone(v), GRAVE);
            cast_n(t, P0, "Steady Progress", &[], 0);
            t.resolve();
            stacked(t, 1, "P0 proliferated");
            does(t, &[To(v, HAND)]);
        }),
        // "When you sacrifice a Clue, return this card from your graveyard to your hand."
        ("Curious Cadaver", |t, n| {
            cr!("701.21a", "603.10a");
            ruling!(
                "Curious Cadaver",
                "it means any Clue artifact, not just a Clue artifact token."
            );
            let c = t.graveyard(P0, n);
            t.battlefield(P0, n);
            let [a, ring] = ["Wrench", "Sol Ring"].map(|x| t.battlefield(P0, x));
            let theirs = t.battlefield(P1, "Wrench");
            dying(t, a, 0);
            sacs(t, P0, ring, 0);
            sacs(t, P1, theirs, 0);
            assert_eq!(t.zone(c), GRAVE);
            // P1's card, and a token.
            for b in [on_loan(t, "Wrench"), predef(t, P0, "Clue")] {
                t.g.sacrifice(b, P0).expect("it was sacrificed");
                stacked(t, 1, "P0 sacrificed a Clue");
                does(t, &[To(c, HAND)]);
                moves(t, c, GRAVE);
            }
        }),
    ]);
}

#[test]
fn the_enchanted_creature_dies() {
    cr!("603.6e", "603.10a", "700.4");
    cases(&[
        // "When enchanted creature dies, if that creature was a Horror, return this card to its
        // owner's hand."
        ("Endless Evil", |t, n| {
            cr!("603.4", "704.5m");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let horrors = [(); 2].map(|_| t.battlefield(P0, "Nether Horror"));
            let on = |t: &mut TestGame, c: ObjectId| {
                let e = t.battlefield(P0, n);
                attach(t, e, c);
                e
            };
            let e = on(t, bears);
            dying(t, bears, 0);
            assert_eq!(t.zone(e), GRAVE);
            let e = on(t, horrors[0]);
            dying(t, horrors[1], 0);
            goes(t, horrors[0], Zone::Exile, 0);
            assert_eq!(t.zone(e), GRAVE);
            // Owned by P1, who gets it back.
            let (e, lent) = (on_loan(t, n), on_loan(t, "Nether Horror"));
            attach(t, e, lent);
            t.g.destroy(lent, None);
            stacked(t, 1, "the enchanted Horror died");
            does(t, &[To(e, Zone::Hand(P1))]);
            // It was one on the battlefield (Xenograft); the card in the graveyard isn't.
            cr!("608.2h");
            t.answer(
                P0,
                DecisionKind::Option,
                Answer::Index(super::vg4b_common::creature_type("Horror")),
            );
            enters(t, P0, "Xenograft", 0);
            let bears = t.battlefield(P0, "Grizzly Bears");
            for c in [bears, one_token(t, P0)] {
                let e = on(t, c);
                t.g.destroy(c, None);
                stacked(t, 1, "the enchanted creature, a Horror, died");
                does(t, &[To(e, HAND)]);
            }
        }),
        // "When enchanted creature dies, return it to the battlefield tapped under its owner's
        // control."
        ("Fungal Fortitude", |t, n| {
            cr!("400.7", "110.2a");
            let giant = t.battlefield(P1, "Hill Giant");
            give(t, giant, P0);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let e = t.battlefield(P0, n);
            attach(t, e, giant);
            dying(t, bears, 0);
            t.g.destroy(giant, None);
            stacked(t, 1, "the enchanted creature died");
            does(t, &[To(giant, FIELD), Taps(giant)]);
            assert_eq!((whose(t, giant), t.zone(e)), (P1, GRAVE));
            let lion = t.battlefield(P0, "Savannah Lions");
            let e = t.battlefield(P0, n);
            attach(t, e, lion);
            goes(t, lion, Zone::Exile, 0);
        }),
        // "When enchanted creature dies, return that card to the battlefield under its owner's
        // control." ("You control enchanted creature.")
        ("Abduction", |t, n| {
            cr!("400.7", "110.2a");
            let giant = t.battlefield(P1, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let e = t.battlefield(P0, n);
            attach(t, e, giant);
            assert_eq!(whose(t, giant), P0);
            dying(t, bears, 0);
            t.g.destroy(giant, None);
            stacked(t, 1, "the enchanted creature died");
            does(t, &[To(giant, FIELD)]);
            assert_eq!((whose(t, giant), t.zone(e)), (P1, GRAVE));
            let lion = t.battlefield(P1, "Savannah Lions");
            let e = t.battlefield(P0, n);
            attach(t, e, lion);
            goes(t, lion, Zone::Exile, 0);
        }),
        // "When enchanted creature dies, return this card to the battlefield at the beginning of
        // the next end step."
        ("Ghoulish Impetus", |t, n| {
            cr!("603.7a", "603.7b", "303.4f", "303.4g");
            next_main(t, P1);
            let [bears, lion] = ["Grizzly Bears", "Savannah Lions"].map(|c| t.battlefield(P0, c));
            let giant = t.battlefield(P1, "Hill Giant");
            // P1's card: it returns under P0's control.
            cr!("110.2a");
            let e = on_loan(t, n);
            attach(t, e, bears);
            dying(t, lion, 0);
            let on = |t: &mut TestGame, c: ObjectId| {
                t.g.destroy(c, None);
                stacked(t, 1, "the enchanted creature died");
                does(t, &[]);
                assert_eq!(t.zone(e), Zone::Graveyard(P1));
            };
            on(t, bears);
            // P0 chooses what it enchants; it isn't targeted.
            let hulk = t.battlefield(P1, "Phyrexian Hulk");
            trigger_at(t, P1, Step::End, 1);
            take(t, P0, &[giant]);
            does(
                t,
                &[
                    To(e, FIELD),
                    Under(e, P0),
                    On(e, Some(giant)),
                    Pt(giant, 4, 4),
                    Gains(giant, K::Deathtouch),
                ],
            );
            picked_from(t, P0, (1, 1), &[giant, hulk]);
            // Once; and with nothing to enchant, it stays in the graveyard.
            trigger_at(t, P0, Step::End, 0);
            next_main(t, P0);
            on(t, giant);
            vanish(t, hulk);
            trigger_at(t, P0, Step::End, 1);
            does(t, &[]);
            // The card has left the graveyard by then.
            cr!("603.7c");
            let [_, wolf] = ["Hill Giant", "Watchwolf"].map(|c| t.battlefield(P1, c));
            let e = t.battlefield(P0, n);
            attach(t, e, wolf);
            t.g.destroy(wolf, None);
            stacked(t, 1, "the enchanted creature died");
            does(t, &[]);
            moves(t, e, HAND);
            moves(t, e, GRAVE);
            trigger_at(t, P1, Step::End, 1);
            does(t, &[]);
        }),
    ]);
}

#[test]
fn it_is_cast_or_cycled() {
    cr!("603.2", "603.3d", "115.1d");
    cases(&[
        // "When you cast this spell, you may return target Angel or Human creature card from
        // your graveyard to the battlefield."
        ("Bruna, the Fading Light", |t, n| {
            cr!("603.5", "601.2i", "113.6k");
            let [_, _, angel, human] = bury(
                t,
                ["Crib Swap", "Hill Giant", "Serra Angel", "Reflector Mage"],
            );
            t.graveyard(P1, "Serra Angel");
            let b = enters(t, P0, n, 0);
            vanish(t, b);
            for yes in [false, true] {
                aim(t, angel);
                t.answer_yes(P0, yes);
                let b = when_cast(t, n);
                tgt(t, &[angel, human]);
                if yes {
                    top_does(t, &[Asks(P0), To(angel, FIELD)]);
                } else {
                    top_does(t, &[Asks(P0)]);
                }
                assert_eq!(t.g.stack, [b], "the spell is still on the stack");
                vanish(t, b);
            }
            // P1's card, which P0 casts.
            jump(t, P0);
            let b = theirs_to_cast(t, P0, n, 7);
            moves(t, angel, GRAVE);
            aim(t, angel);
            t.answer_yes(P0, true);
            cast_card_as(t, P0, b, CastMethod::Normal, &[], 1);
            top_does(t, &[Asks(P0), To(angel, FIELD)]);
        }),
        // "When you cast this spell, you may return target instant or sorcery card from your
        // graveyard to your hand."
        ("Vexing Scuttler", |t, n| {
            cr!("603.5", "601.2i", "113.6k");
            let [_, a, b] = bury(t, ["Memnite", "Terminate", "Divination"]);
            t.graveyard(P1, "Shock");
            let s = enters(t, P0, n, 0);
            vanish(t, s);
            for yes in [false, true] {
                aim(t, b);
                t.answer_yes(P0, yes);
                let s = when_cast(t, n);
                tgt(t, &[a, b]);
                ruling!(
                    "Vexing Scuttler",
                    "It resolves even if that spell is countered or otherwise leaves the stack without resolving."
                );
                counter_it(t, s);
                if yes {
                    does(t, &[Asks(P0), To(b, HAND)]);
                } else {
                    does(t, &[Asks(P0)]);
                }
            }
            // P1's card, which P0 casts.
            jump(t, P0);
            let s = theirs_to_cast(t, P0, n, 8);
            aim(t, a);
            t.answer_yes(P0, true);
            cast_card_as(t, P0, s, CastMethod::Normal, &[], 1);
            top_does(t, &[Asks(P0), To(a, HAND)]);
        }),
        // "When you cycle this card, return two target permanents to their owners' hands."
        ("Resounding Wave", |t, n| {
            cr!("702.29c", "115.1d", "608.2b");
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            let ring = t.battlefield(P1, "Sol Ring");
            t.graveyard(P1, "Memnite");
            tap(t, ring);
            soldiers(t, P1);
            discards_plainly(t, n);
            t.hand(P0, n);
            for p in [P0, P1] {
                t.lands(p, "Plains", 2);
                let c = t.hand(p, "Wasteland Scorpion");
                aside(t, |t| act(t, p, c, "cycling", &[])).expect("cycling");
                stacked(t, 1, "another card was cycled");
                t.resolve_all();
            }
            jump(t, P1);
            age(t);
            aims(t, &[bears, ring]);
            let lands = [
                "Wastes", "Wastes", "Wastes", "Wastes", "Wastes", "Plains", "Island", "Swamp",
            ];
            cycle(t, n, &lands);
            stacked(t, 2, "it was cycled");
            let all = t.g.battlefield.clone();
            tgt_n(t, (2, 2), &all);
            ruling!(
                "Resounding Wave",
                "The triggered ability will resolve before you draw a card from the cycling ability."
            );
            top_does(t, &[To(bears, HAND), To(ring, Zone::Hand(P1))]);
            does(t, &[Draws(P0, 1)]);
            // One of the two leaves first: the other is returned all the same. Both do: P0
            // draws all the same.
            ruling!(
                "Resounding Wave",
                "the cycling ability will still resolve, and you'll draw a card."
            );
            for left in [1, 2] {
                let v = ["Memnite", "Sol Ring"].map(|c| t.battlefield(P1, c));
                aims(t, &v);
                cycle(t, n, &lands);
                stacked(t, 2, "it was cycled");
                for x in &v[..left] {
                    vanish(t, *x);
                }
                let back = v[left..].iter().map(|x| To(*x, Zone::Hand(P1)));
                top_does(t, &back.collect::<Vec<_>>());
                does(t, &[Draws(P0, 1)]);
            }
            // With one permanent on the battlefield there aren't two targets.
            ruling!(
                "Resounding Wave",
                "You can cycle this card even if there are no legal targets for the triggered ability."
            );
            for x in &t.g.battlefield.clone()[1..] {
                vanish(t, *x);
            }
            for (ty, k) in [
                (ManaType::C, 5),
                (ManaType::W, 1),
                (ManaType::U, 1),
                (ManaType::B, 1),
            ] {
                t.g.player_mut(P0).mana_pool.add_type(ty, k);
            }
            let c = t.hand(P0, n);
            act(t, P0, c, "cycling", &[]).expect("cycling");
            stacked(t, 1, "it was cycled");
            does(t, &[Draws(P0, 1)]);
        }),
    ]);
}

#[test]
fn a_chapter_a_visit_or_a_door() {
    cr!("603.2");
    cases(&[
        // "Visit — Mill two cards, then return a card at random from your graveyard to your
        // hand." (2 and 6 lit up)
        ("Trash Bin", |t, n| {
            cr!("701.52a", "701.17a");
            on_loan(t, n);
            rolls_to_visit(t, P0, 5, 0);
            rolls_to_visit(t, P1, 6, 0);
            t.graveyard(P1, "Shock");
            let old = t.graveyard(P0, "Forest");
            let mut seen = [0; 3];
            jump(t, P1);
            for _ in 0..20 {
                let [a, b] = stack_lib(t, ["Opt", "Memnite"]);
                rolls_to_visit(t, P0, 2, 1);
                let (s, asked) = (Snap::of(t), picks(t));
                t.resolve_all();
                assert_eq!(picks(t), asked, "nobody chooses");
                let all = [old, a, b];
                let i = all
                    .iter()
                    .position(|c| t.zone(*c) == HAND)
                    .expect("one returned");
                let to = |j: usize| To(all[j], if i == j { HAND } else { GRAVE });
                let want: Vec<Ch> = if i == 0 {
                    vec![to(0), to(1), to(2)]
                } else {
                    vec![to(1), to(2)]
                };
                s.now(t, &want);
                seen[i] += 1;
                for c in [a, b] {
                    vanish(t, c);
                }
                moves(t, old, GRAVE);
            }
            assert!(seen.iter().all(|n| *n > 0), "at random: {seen:?}");
        }),
        // "III — Return target card with foretell from your graveyard to your hand."
        ("Niko Defies Destiny", |t, n| {
            cr!("715.2b", "603.3d", "715.4");
            let s = on_loan(t, n);
            let [_, a, b, c] = bury(
                t,
                [
                    "Opt",
                    "Behold the Multiverse",
                    "Augury Raven",
                    "Frost Fair Lure Fish",
                ],
            );
            t.graveyard(P1, "Augury Raven");
            lore(t, s, 2);
            aim(t, b);
            jump(t, P1);
            next_chapter(t, s, 1);
            tgt(t, &[a, b, c]);
            does(t, &[To(b, HAND), To(s, Zone::Graveyard(P1))]);
        }),
        // "When you unlock this door, mill four cards, then return up to two permanent cards
        // from among them to your hand."
        ("Greenhouse // Rickety Gazebo", |t, n| {
            cr!("709.5h", "709.5e", "701.17a", "701.17c");
            let r = on_loan(t, n);
            t.graveyard(P0, "Hill Giant");
            t.library_top(P0, "Savannah Lions");
            let [a, b, c, d] = stack_lib(t, ["Forest", "Shock", "Grizzly Bears", "Sol Ring"]);
            open_door(t, r, 0, &["Forest", "Wastes", "Wastes"], 0);
            let cost = ["Forest", "Wastes", "Wastes", "Wastes"];
            open_door(t, r, 1, &cost, 1);
            take(t, P0, &[a, d]);
            does(t, &[To(a, HAND), To(b, GRAVE), To(c, GRAVE), To(d, HAND)]);
            picked_from(t, P0, (0, 2), &[a, c, d]);
            let r = on_loan(t, n);
            t.library_top(P0, "Forest");
            open_door(t, r, 1, &cost, 1);
            let f = top(t, P0);
            take(t, P0, &[]);
            let lion = tops(t, P0, 2)[1];
            does(t, &[To(f, GRAVE), To(lion, GRAVE), Mills(P0, 2)]);
            // Put onto the battlefield it has both doors locked; cast, that one unlocked.
            ruling!(
                "Greenhouse // Rickety Gazebo",
                "If a Room enters from any zone other than the stack, it will enter with both halves locked."
            );
            ruling!(
                "Greenhouse // Rickety Gazebo",
                "When the Room spell resolves, the corresponding door becomes unlocked as the Room enters."
            );
            enters(t, P0, n, 0);
            for half in [0, 1] {
                for l in &cost {
                    t.battlefield(P0, l);
                }
                let c = t.hand(P0, n);
                jump(t, P0);
                cast_card_as(t, P0, c, CastMethod::Half(half), &[], 0);
                jump(t, P1);
                t.resolve();
                stacked(t, usize::from(half == 1), "it was cast and entered");
            }
            let [a, b, c, d] = stack_lib(t, ["Forest", "Shock", "Memnite", "Divination"]);
            take(t, P0, &[c]);
            does(t, &[To(a, GRAVE), To(b, GRAVE), To(c, HAND), To(d, GRAVE)]);
            // The milled cards are found in exile too.
            t.battlefield(P1, "Leyline of the Void");
            let r = on_loan(t, n);
            let [a, b, c, d] = stack_lib(t, ["Forest", "Shock", "Memnite", "Divination"]);
            open_door(t, r, 1, &cost, 1);
            take(t, P0, &[a, c]);
            let exiled = |c| To(c, Zone::Exile);
            does(t, &[To(a, HAND), exiled(b), To(c, HAND), exiled(d)]);
        }),
        // "When you unlock this door, return all creature cards from your graveyard to the
        // battlefield."
        ("Funeral Room // Awakening Hall", |t, n| {
            cr!("709.5h", "709.5e");
            let r = on_loan(t, n);
            let [a, _, b, _, c] = bury(
                t,
                [
                    "Grizzly Bears",
                    "Sol Ring",
                    "Memnite",
                    "Forest",
                    "Hill Giant",
                ],
            );
            t.graveyard(P1, "Hill Giant");
            open_door(t, r, 0, &["Swamp", "Wastes", "Wastes"], 0);
            let mut cost = vec!["Swamp"; 2];
            cost.extend(["Wastes"; 6]);
            open_door(t, r, 1, &cost, 1);
            does(t, &[To(a, FIELD), To(b, FIELD), To(c, FIELD)]);
        }),
        // "When you unlock this door, return target creature card with mana value 3 or less from
        // your graveyard to the battlefield."
        ("Surgical Suite // Hospital Room", |t, n| {
            cr!("709.5h", "709.5e", "202.3e");
            let r = on_loan(t, n);
            let [m, courser, hydra, _, _] = bury(
                t,
                [
                    "Memnite",
                    "Centaur Courser",
                    "Voracious Hydra",
                    "Hill Giant",
                    "Sol Ring",
                ],
            );
            t.graveyard(P1, "Memnite");
            ruling!(
                "Surgical Suite // Hospital Room",
                "X is 0 for the purpose of determining its mana value."
            );
            open_door(t, r, 1, &["Plains", "Wastes", "Wastes", "Wastes"], 0);
            aim(t, courser);
            open_door(t, r, 0, &["Plains", "Wastes"], 1);
            tgt(t, &[m, courser, hydra]);
            does(t, &[To(courser, FIELD)]);
            // Without a target.
            ruling!(
                "Surgical Suite // Hospital Room",
                "You can unlock that door even if there would be insufficient legal targets for that triggered ability. The triggered ability won't go on the stack."
            );
            for x in [m, hydra] {
                vanish(t, x);
            }
            let r = on_loan(t, n);
            open_door(t, r, 0, &["Plains", "Wastes"], 0);
        }),
    ]);
}

#[test]
fn it_dies() {
    cr!("603.6c", "603.10a", "700.4", "603.3d");
    cases(&[
        // "When this creature dies, return another target creature card with mana value less
        // than or equal to this creature's power from your graveyard to the battlefield."
        ("Gurgling Anointer", |t, n| {
            cr!("608.2h", "202.3");
            // Its power is 3 as it dies, and its own mana value is 3.
            let [m, courser, _, _] =
                bury(t, ["Memnite", "Centaur Courser", "Hill Giant", "Sol Ring"]);
            t.graveyard(P1, "Memnite");
            let g = t.battlefield(P0, n);
            with_p1p1_on(t, g, 2);
            aim(t, courser);
            falls(t, g);
            tgt(t, &[m, courser]);
            does(t, &[To(courser, FIELD)]);
            // P1's card, which P0 controlled as it died, with power 1.
            let g = on_loan(t, n);
            falls(t, g);
            tgt(t, &[m]);
            does(t, &[To(m, FIELD)]);
        }),
        // "When Cormela dies, return up to one target instant or sorcery card from your
        // graveyard to your hand."
        ("Cormela, Glamour Thief", |t, n| {
            cr!("115.6");
            let [_, a, b] = bury(t, ["Sol Ring", "Terminate", "Divination"]);
            t.graveyard(P1, "Shock");
            for (pick, went) in [(vec![], vec![]), (vec![b], vec![To(b, HAND)])] {
                let c = on_loan(t, n);
                aims(t, &pick);
                falls(t, c);
                tgt_n(t, (0, 1), &[a, b]);
                does(t, &went);
            }
        }),
    ]);
}
