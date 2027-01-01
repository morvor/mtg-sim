//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that put, remove or
//! count counters other than +1/+1 counters, first part: modal abilities and the beginning of a
//! step.

use super::vg6a_common::*;

#[test]
fn it_enters_and_a_mode_is_chosen() {
    cr!("603.6a", "700.2b", "603.3c");
    cases(&[
        // "When Subcommander T'Pol enters, choose one — • Counter target activated or triggered
        // ability. • Tap up to one target artifact or creature. Put a stun counter on it."
        ("Subcommander T'Pol", |t, n| {
            cr!("701.6a", "113.7a", "115.6", "122.1d");
            // On the stack: a spell, an activated ability and a triggered one.
            let pinger = t.battlefield(P1, "Prodigal Pyromancer");
            jump(t, P1);
            let shock = pay(t, P1, "Shock");
            let shock = t.cast(P1, shock).target(P0).go();
            act(t, P1, pinger, "1 damage", &[pl(P0)]).expect("a ping");
            let sky = t.enter(P0, "Skyscanner");
            stacked(t, 3, "a spell and two abilities");
            // (Its ability is there without Skyscanner, too.)
            vanish(t, sky);
            let (ping, draw) = (t.g.stack[1], t.g.stack[2]);
            modes(t, &[0]);
            aim(t, ping);
            let v = t.enter(P0, n);
            stacked(t, 4, "it entered");
            could_choose(t, (1, 1), &[0, 1]);
            tgt(t, &[ping, draw]);
            ruling!(
                "Subcommander T'Pol",
                "Activated abilities contain a colon. They're generally written \"[Cost]: [Effect].\""
            );
            top_does(t, &[]);
            assert_eq!(t.g.stack, [shock, draw]);
            vanish(t, v);
            modes(t, &[0]);
            aim(t, draw);
            let v = t.enter(P0, n);
            stacked(t, 3, "it entered");
            top_does(t, &[]);
            assert_eq!(t.g.stack, [shock]);
            clear_stack(t);
            for x in [v, pinger] {
                vanish(t, x);
            }
            // Without abilities to counter, only the second mode.
            let c = table(t);
            t.battlefield(P1, "Glorious Anthem");
            let gold = predef(t, P1, "Treasure");
            let rings = t.named_on_battlefield("Sol Ring");
            modes(t, &[1]);
            aims(t, &[]);
            let v = arrives(t, n);
            could_choose(t, (1, 1), &[1]);
            let mut all = [&c.mine[..], &c.theirs[..], &rings[..]].concat();
            all.extend([v, gold]);
            tgt_n(t, (0, 1), &all);
            does(t, &[]);
            vanish(t, v);
            for (x, want) in [
                (rings[1], vec![Taps(rings[1]), Ctr(rings[1], "stun", 1)]),
                (c.mine[1], vec![Ctr(c.mine[1], "stun", 1)]),
            ] {
                modes(t, &[1]);
                aim(t, x);
                let v = comes(t, n);
                does(t, &want);
                vanish(t, v);
            }
            // It stays tapped once.
            next_main(t, P1);
            assert!(tapped(t, rings[1]) && t.counters(rings[1], "stun") == 0);
            // When her ability triggers twice, the second can counter the first.
            t.battlefield(P0, "Panharmonicon");
            modes(t, &[1]);
            aim(t, rings[0]);
            modes(t, &[0]);
            t.enter(P0, n);
            stacked(t, 2, "she entered");
            could_choose(t, (1, 1), &[0, 1]);
            tgt(t, &[t.g.stack[0]]);
            top_does(t, &[]);
            assert!(t.g.stack.is_empty());
        }),
        // "When Constable Odo enters, choose one — • Tap target creature an opponent controls. Put
        // two stun counters on it. • Investigate twice."
        ("Constable Odo", |t, n| {
            cr!("122.1d", "701.16a", "701.26a");
            let c = table(t);
            modes(t, &[1]);
            let was = all_tokens(t, P0);
            let v = arrives(t, n);
            could_choose(t, (1, 1), &[0, 1]);
            does(t, &[Tokens(P0, 2)]);
            let clues: Vec<_> = all_tokens(t, P0)
                .into_iter()
                .filter(|x| !was.contains(x))
                .collect();
            assert!(clues
                .iter()
                .all(|c| t.obj_now(*c).chars.name.starts_with("Clue")));
            vanish(t, v);
            // In P0's own turn.
            jump(t, P0);
            modes(t, &[0]);
            aim(t, c.theirs[0]);
            comes(t, n);
            tgt(t, &c.theirs);
            does(t, &[Taps(c.theirs[0]), Ctr(c.theirs[0], "stun", 2)]);
            // The Hill Giant stays tapped twice.
            for (k, taps) in [(1, true), (0, true), (0, false)] {
                next_main(t, P1);
                let x = c.theirs[0];
                assert_eq!((tapped(t, x), t.counters(x, "stun")), (taps, k));
            }
        }),
        // "When this creature enters, choose one — • Target opponent loses 2 life and you gain 2
        // life. • Choose target battle. If an opponent protects it, remove three defense counters
        // from it. Otherwise, put three defense counters on it."
        ("Etched Host Doombringer", |_, n| {
            cr!("310.9a", "310.9e", "310.4c", "806.1", "119.3");
            let t = &mut TestGame::new(3);
            let siege = |t: &mut TestGame, p: PlayerId, by: PlayerId| {
                t.answer_choose(p, &[pl(by)]);
                let s = t.enter(p, "Invasion of Zendikar");
                stacked(t, 1, "its own ability");
                clear_stack(t);
                t.clear_answers();
                assert_eq!(mtg_engine::battle::protector(&t.g, s), Some(by));
                put(t, s, "defense", 4);
                put(t, s, "charge", 5);
                s
            };
            jump(t, P1);
            let (a, b) = (siege(t, P0, P2), siege(t, P1, P0));
            let c = siege(t, P1, P2);
            t.battlefield(P1, "Watchwolf");
            modes(t, &[0]);
            t.answer_targets(P0, &[pl(P2)]);
            let v = arrives(t, n);
            could_choose(t, (1, 1), &[0, 1]);
            could_target(t, P0, (1, 1), &[pl(P1), pl(P2)]);
            does(t, &[Life(P2, -2), Life(P0, 2)]);
            vanish(t, v);
            for (s, k) in [(a, -3), (b, 3), (c, -3)] {
                modes(t, &[1]);
                aim(t, s);
                let v = comes(t, n);
                tgt(t, &[a, b, c]);
                does(t, &[Ctr(s, "defense", k)]);
                vanish(t, v);
            }
        }),
    ]);
}

#[test]
fn combat_begins() {
    cr!("507.2", "603.2b", "603.3a");
    cases(&[
        // "At the beginning of combat on your turn, each creature you control with a counter on it
        // gains firebending 2 until end of turn."
        ("Iroh, Dragon of the West", |t, n| {
            cr!("122.1", "702.189a", "611.2c", "514.2");
            let i = on_loan(t, n);
            let c = table(t);
            let [ring, _] = t.named_on_battlefield("Sol Ring")[..] else {
                panic!()
            };
            let bolt = t.battlefield(P0, "Savannah Lions");
            for (x, k) in [
                (c.mine[0], "+1/+1"),
                (c.mine[1], "charge"),
                (c.mine[2], "charge"),
                (i, "charge"),
                (c.theirs[0], "+1/+1"),
                (ring, "charge"),
            ] {
                put(t, x, k, 2);
            }
            trigger_at(t, P0, Step::BeginningOfCombat, 1);
            let all = [c.mine[0], c.mine[1], c.mine[2], i];
            does(t, &all.map(|x| Gains(x, K::Firebending)));
            put(t, bolt, "charge", 1);
            assert!(!kw(t, bolt, K::Firebending));
            t.advance_to(P0, Step::PostcombatMain);
            assert!(kw(t, c.mine[0], K::Firebending));
            trigger_at(t, P1, Step::BeginningOfCombat, 0);
            assert!(!kw(t, c.mine[0], K::Firebending) && !kw(t, i, K::Firebending));
            // Attacking with it adds two mana.
            next_main(t, P0);
            trigger_at(t, P0, Step::BeginningOfCombat, 1);
            t.resolve();
            attack_n(t, &[bolt], 1);
            t.resolve();
            assert_eq!(t.g.player(P0).mana_pool.total(), 2);
            ruling!(
                "Iroh, Dragon of the West",
                "Mana from firebending abilities isn't lost until you leave combat and go to your second main phase."
            );
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(t.g.player(P0).mana_pool.total(), 2);
        }),
        // "At the beginning of combat on your turn, put your choice of a +1/+1, first strike,
        // vigilance, or menace counter on Me."
        ("Me, the Immortal", |t, n| {
            cr!("122.1a", "122.1b", "608.2d");
            next_main(t, P1);
            let m = on_loan(t, n);
            t.battlefield(P0, "Watchwolf");
            let all = [
                ("+1/+1", None),
                ("first strike", Some(K::FirstStrike)),
                ("vigilance", Some(K::Vigilance)),
                ("menace", Some(K::Menace)),
            ];
            for (i, (k, word)) in all.into_iter().enumerate() {
                if i > 0 {
                    next_main(t, P1);
                }
                trigger_at(t, P1, Step::BeginningOfCombat, 0);
                trigger_at(t, P0, Step::BeginningOfCombat, 1);
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                let mut want = vec![Ctr(m, k, 1)];
                want.push(word.map_or(Pt(m, 4, 4), |w| Gains(m, w)));
                does(t, &want);
            }
        }),
    ]);
}

#[test]
fn an_end_step_begins() {
    cr!("513.1", "603.2b");
    cases(&[
        // "At the beginning of each end step, put a slime counter on each creature you don't
        // control." ("Creatures you don't control get -1/-1 for each slime counter on them.")
        ("Toxrill, the Corrosive", |t, n| {
            cr!("122.1");
            let c = table(t);
            // (The token is a 3/3, too.)
            with_p1p1_on(t, c.theirs[2], 2);
            let own = on_loan(t, n);
            for (p, k) in [(P0, 1), (P1, 2)] {
                trigger_at(t, p, Step::End, 1);
                let mut want = c.theirs.map(|x| Ctr(x, "slime", 1)).to_vec();
                let was = [(3, 3), (3, 3), (3, 3), (6, 4)];
                for (x, (a, b)) in c.theirs.into_iter().zip(was) {
                    want.push(Pt(x, a - k, b - k));
                }
                does(t, &want);
            }
            // Toxrill too, when P0 no longer controls it.
            trigger_at(t, P0, Step::End, 1);
            give(t, own, P1);
            let mut want = c.theirs.map(|x| Ctr(x, "slime", 1)).to_vec();
            want.push(Ctr(own, "slime", 1));
            does(t, &want);
        }),
        // "At the beginning of each end step, remove all depletion counters from this
        // enchantment."
        ("Force Bubble", |t, n| {
            cr!("122.1", "614.1a");
            let f = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Sol Ring");
            put(t, other, "depletion", 2);
            put(t, f, "charge", 1);
            for (p, k) in [(P0, 3), (P1, 2)] {
                let src = t.battlefield(P1, "Sol Ring");
                t.g.deal_damage(src, pl(P0), k, false);
                ruling!(
                    "Force Bubble",
                    "The effect does not prevent damage, it replaces it so the damage is neither dealt or prevented."
                );
                assert_eq!((t.counters(f, "depletion"), t.life(P0)), (k, 20));
                trigger_at(t, p, Step::End, 1);
                does(t, &[Ctr(f, "depletion", -(k as i32))]);
            }
        }),
        // "At the beginning of each player's end step, put a charge counter on this enchantment
        // for each untapped land that player controls."
        ("Mana Cache", |t, n| {
            cr!("603.2b");
            let m = t.battlefield(P0, n);
            t.battlefield(P0, n);
            let other = t.named_on_battlefield(n)[1];
            vanish(t, other);
            for (p, k) in [(P0, 5), (P1, 2)] {
                t.lands(p, "Forest", k);
                let l = t.battlefield(p, "Island");
                t.g.objects[l.0 as usize].tapped = true;
                t.battlefield(p, "Sol Ring");
            }
            next_main(t, P1);
            let l = t.battlefield(P1, "Barren Moor");
            tap(t, l);
            land_token(t, P1);
            // (P1's Island is untapped again, and there's a land token: four.)
            trigger_at(t, P1, Step::End, 1);
            does(t, &[Ctr(m, "charge", 4)]);
            let l = t.battlefield(P0, "Barren Moor");
            next_main(t, P0);
            tap(t, l);
            trigger_at(t, P0, Step::End, 1);
            does(t, &[Ctr(m, "charge", 6)]);
        }),
        // "Revolt — At the beginning of your end step, if a permanent left the battlefield under
        // your control this turn, put a unity counter on this enchantment."
        ("Call for Unity", |t, n| {
            cr!("603.4", "207.2c");
            let c = revolts(t, n);
            t.battlefield(P0, "Watchwolf");
            let wolf = t.named_on_battlefield("Watchwolf")[0];
            ruling!(
                "Call for Unity",
                "They don't apply multiple times if more than one permanent you controlled left the battlefield."
            );
            ruling!(
                "Call for Unity",
                "Tokens that leave the battlefield will satisfy a revolt ability."
            );
            does(t, &[Ctr(c, "unity", 1), Pt(wolf, 4, 4)]);
            revolts_again(t);
            does(t, &[Ctr(c, "unity", 1), Pt(wolf, 5, 5)]);
        }),
        // "At the beginning of your end step, if a permanent you controlled left the battlefield
        // this turn, you get an experience counter."
        ("Minthara, Merciless Soul", |t, n| {
            cr!("603.4", "122.1");
            let m = revolts(t, n);
            does(t, &[Has(P0, "experience", 1), Pt(m, 3, 2)]);
            revolts_again(t);
            does(t, &[Has(P0, "experience", 1), Pt(m, 4, 2)]);
        }),
        // "At the beginning of your end step, if there is an Elf card in your graveyard and this
        // creature has a -1/-1 counter on it, remove a -1/-1 counter from this creature."
        ("Creakwood Safewright", |t, n| {
            cr!("603.4", "122.1a");
            t.graveyard(P0, "Watchwolf");
            t.graveyard(P1, "Elvish Mystic");
            t.battlefield(P0, "Elvish Mystic");
            let c = on_loan(t, n);
            put(t, c, "-1/-1", 2);
            put(t, c, "charge", 1);
            trigger_at(t, P0, Step::End, 0);
            // An instant is an Elf card too.
            let e = t.graveyard(P0, "Eyeblight's Ending");
            ends(t, 0, 1);
            vanish(t, e);
            does(t, &[]);
            t.graveyard(P0, "Harrier Naga");
            ends(t, 0, 0);
            t.graveyard(P0, "Afterburner Expert");
            let e = t.graveyard(P0, "Coiling Oracle");
            for k in 0..2 {
                ends(t, 0, 1);
                let asked = t.asked().len();
                does(t, &[Ctr(c, "-1/-1", -1), Pt(c, 4 + k, 4 + k)]);
                let what = &t.asked()[asked..];
                let chose = |d: &Decision| matches!(d, Decision::ChooseOption { .. });
                assert!(
                    !what.iter().any(|(_, d)| chose(d)),
                    "no other kind would do"
                );
            }
            let other = t.battlefield(P0, "Craw Wurm");
            put(t, other, "-1/-1", 1);
            ends(t, 0, 0);
            assert_eq!(t.zone(e), GRAVE);
        }),
        // "At the beginning of your end step, put a time counter on Kes, then draw X cards, where
        // X is the number of time counters on her. Then if she has nine or more time counters on
        // her, sacrifice her."
        ("Kes, Evolving Telepath", |t, n| {
            cr!("608.2h", "608.2c", "121.2", "701.21a");
            restock(t);
            let k = on_loan(t, n);
            let other = t.battlefield(P0, "Sol Ring");
            put(t, other, "time", 5);
            put(t, k, "charge", 5);
            trigger_at(t, P0, Step::End, 1);
            does(t, &[Ctr(k, "time", 1), Draws(P0, 1)]);
            put(t, k, "time", 6);
            ends(t, 0, 1);
            does(t, &[Ctr(k, "time", 1), Draws(P0, 8)]);
            ends(t, 0, 1);
            does(t, &[Draws(P0, 9), To(k, Zone::Graveyard(P1))]);
            // Ten; and she leaves first.
            let k = on_loan(t, n);
            put(t, k, "time", 9);
            ends(t, 0, 1);
            does(t, &[Draws(P0, 10), To(k, Zone::Graveyard(P1))]);
            let k = on_loan(t, n);
            put(t, k, "time", 3);
            ends(t, 0, 1);
            vanish(t, k);
            ruling!(
                "Kes, Evolving Telepath",
                "use the number of time counters that were on her as she last existed on the battlefield"
            );
            does(t, &[Draws(P0, 3)]);
            // None were on her.
            let k = on_loan(t, n);
            ends(t, 0, 1);
            vanish(t, k);
            does(t, &[]);
        }),
        // "At the beginning of your end step, return target creature card of the chosen type from
        // your graveyard to the battlefield with a finality counter on it."
        ("From the Rubble", |t, n| {
            cr!("614.12a", "603.3d", "122.1h", "702.73a");
            let [a, b, c, _, _] = bury(
                t,
                [
                    "Watchwolf",
                    "Primal Witchstalker",
                    "Woodland Changeling",
                    "Hill Giant",
                    "Crib Swap",
                ],
            );
            t.graveyard(P1, "Watchwolf");
            t.answer(
                P0,
                DecisionKind::Option,
                Answer::Index(super::vg4b_common::creature_type("Wolf")),
            );
            enters_on_loan(t, n);
            stacked(t, 0, "it entered");
            aim(t, a);
            trigger_at(t, P0, Step::End, 1);
            tgt(t, &[a, b, c]);
            does(t, &[To(a, FIELD), Ctr(a, "finality", 1)]);
            aim(t, c);
            ends(t, 0, 1);
            tgt(t, &[b, c]);
            does(t, &[To(c, FIELD), Ctr(c, "finality", 1)]);
            ruling!(
                "From the Rubble",
                "if a permanent with a finality counter on it would be put into its owner's hand from the battlefield, it does so normally."
            );
            goes(t, c, HAND, 0);
            t.g.destroy(t.g.current(a), None);
            assert_eq!(t.zone(a), Zone::Exile);
        }),
        // "At the beginning of your end step, this creature deals damage equal to the number of
        // charge counters on it to each opponent."
        ("Lightning Reaver", |_, n| {
            cr!("806.1", "120.3a", "608.2h");
            let t = &mut TestGame::new(3);
            let c = on_loan(t, n);
            let other = t.battlefield(P0, "Sol Ring");
            put(t, other, "charge", 5);
            put(t, c, "time", 1);
            put(t, c, "charge", 2);
            trigger_at(t, P0, Step::End, 1);
            put(t, c, "charge", 1);
            does(t, &[Life(P1, -3), Life(P2, -3)]);
            for p in [P1, P2] {
                trigger_at(t, p, Step::End, 0);
            }
            // It leaves first: as many as were on it.
            trigger_at(t, P0, Step::End, 1);
            put(t, c, "charge", 1);
            vanish(t, c);
            does(t, &[Life(P1, -4), Life(P2, -4)]);
        }),
        // "At the beginning of your end step, this artifact deals damage to you equal to the
        // number of pain counters on it."
        ("Torture Chamber", |t, n| {
            cr!("120.3a", "608.2h");
            let c = on_loan(t, n);
            let other = t.battlefield(P0, "Sol Ring");
            put(t, other, "pain", 5);
            put(t, c, "charge", 1);
            put(t, c, "pain", 2);
            trigger_at(t, P0, Step::End, 1);
            put(t, c, "pain", 1);
            does(t, &[Life(P0, -3)]);
            trigger_at(t, P1, Step::End, 0);
            // (Another one is put on it in P0's upkeep.) It leaves first.
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve();
            trigger_at(t, P0, Step::End, 1);
            vanish(t, c);
            does(t, &[Life(P0, -4)]);
        }),
    ]);
}

/// "At the beginning of your end step, if a permanent you controlled left the battlefield this
/// turn, ...", of a new `n`: only in P0's end step, and only for that; the last time, it's
/// waiting to resolve, for two permanents.
#[track_caller]
fn revolts(t: &mut TestGame, n: &str) -> ObjectId {
    let c = on_loan(t, n);
    // Nothing left; an opponent's permanent left, and P0's card from elsewhere.
    trigger_at(t, P0, Step::End, 0);
    let stolen = t.battlefield(P0, "Sol Ring");
    give(t, stolen, P1);
    // P0's permanent left in P1's turn: not in its end step, nor in the next turn's.
    next_main(t, P1);
    let gone = t.battlefield(P0, "Sol Ring");
    goes(t, gone, HAND, 0);
    trigger_at(t, P1, Step::End, 0);
    next_main(t, P0);
    goes(t, stolen, HAND, 0);
    let h = t.hand(P0, "Shock");
    goes(t, h, GRAVE, 0);
    trigger_at(t, P0, Step::End, 0);
    // Two, one of them owned by P1, or a token; exile will do.
    next_main(t, P1);
    next_main(t, P0);
    let ring = t.battlefield(P1, "Sol Ring");
    give(t, ring, P0);
    goes(t, ring, Zone::Exile, 0);
    let token = predef(t, P0, "Treasure");
    goes(t, token, GRAVE, 0);
    trigger_at(t, P0, Step::End, 1);
    c
}

/// In P0's next turn, too, a permanent of P0's leaves; the ability is waiting to resolve.
#[track_caller]
fn revolts_again(t: &mut TestGame) {
    next_main(t, P1);
    next_main(t, P0);
    let ring = t.battlefield(P0, "Sol Ring");
    goes(t, ring, HAND, 0);
    trigger_at(t, P0, Step::End, 1);
}

#[test]
fn an_upkeep_or_draw_step_begins() {
    cr!("503.1a", "603.2b");
    cases(&[
        // "At the beginning of your draw step, this artifact deals damage equal to the number of
        // doom counters on it to each player."
        ("Armageddon Clock", |_, n| {
            cr!("504.2", "120.3a", "608.2h");
            let t = &mut TestGame::new(3);
            let c = on_loan(t, n);
            let other = t.battlefield(P0, "Sol Ring");
            put(t, other, "doom", 5);
            put(t, c, "charge", 1);
            put(t, c, "doom", 1);
            for p in [P1, P2] {
                trigger_at(t, p, Step::Draw, 0);
            }
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve();
            trigger_at(t, P0, Step::Draw, 1);
            put(t, c, "doom", 1);
            does(t, &[Life(P0, -3), Life(P1, -3), Life(P2, -3)]);
            // It leaves first: as many as were on it.
            trigger_at(t, P0, Step::Upkeep, 1);
            t.resolve();
            trigger_at(t, P0, Step::Draw, 1);
            vanish(t, c);
            does(t, &[Life(P0, -4), Life(P1, -4), Life(P2, -4)]);
        }),
        // "At the beginning of your upkeep, put a -1/-1 counter on each creature."
        ("Harbinger of Night", |t, n| {
            cr!("122.1a", "704.5q");
            let h = on_loan(t, n);
            let c = table(t);
            for x in [c.mine[1], c.mine[2], c.theirs[2]] {
                put(t, x, "+1/+1", 2);
            }
            upkeeps(t, 0, 1);
            let mut want = vec![Pt(h, 1, 2)];
            for (x, a, b) in [
                (c.mine[0], 2, 2),
                (c.theirs[0], 2, 2),
                (c.theirs[1], 2, 2),
                (c.theirs[3], 5, 3),
            ] {
                want.push(Pt(x, a, b));
                want.push(Ctr(x, "-1/-1", 1));
            }
            want.push(Ctr(h, "-1/-1", 1));
            // A +1/+1 and a -1/-1 counter annihilate each other (CR 704.5q).
            for x in [c.mine[1], c.mine[2], c.theirs[2]] {
                want.extend([Pt(x, 2, 2), Ctr(x, "+1/+1", -1)]);
            }
            does(t, &want);
            // And in P0's next upkeep.
            upkeeps(t, 0, 1);
        }),
        // "At the beginning of your upkeep, put a -1/-1 counter on each nonblack creature."
        ("Midnight Banshee", |t, n| {
            cr!("122.1a", "105.2", "704.5f");
            let banshee = on_loan(t, n);
            let c = table(t);
            let x = t.battlefield(P1, "Highborn Vampire");
            let gold = t.battlefield(P1, "Diregraf Captain");
            // (A black token, too.)
            let y = t.battlefield(P0, "Highborn Vampire");
            let z = copy_token(t, y, 0);
            for x in [c.mine[1], c.mine[2], c.theirs[2]] {
                put(t, x, "charge", 1);
            }
            upkeeps(t, 0, 1);
            let mut want = vec![];
            for (x, a, b) in [
                (c.mine[0], 2, 2),
                (c.theirs[0], 2, 2),
                (c.theirs[1], 2, 2),
                (c.theirs[3], 5, 3),
            ] {
                want.push(Pt(x, a, b));
                want.push(Ctr(x, "-1/-1", 1));
            }
            want.push(To(c.mine[1], GRAVE));
            want.extend([c.mine[2], c.theirs[2]].map(|x| To(x, Zone::Nowhere)));
            does(t, &want);
            // And in P0's next upkeep. When nothing is black, the Banshee gets one too.
            upkeeps(t, 0, 1);
            t.battlefield(P0, "Thran Lens");
            let mut want = vec![];
            for (x, a, b) in [
                (c.mine[0], 1, 1),
                (c.theirs[0], 1, 1),
                (c.theirs[1], 1, 1),
                (c.theirs[3], 4, 2),
                (x, 3, 2),
                (y, 3, 2),
                (z, 3, 2),
                (gold, 1, 1),
                (banshee, 4, 4),
            ] {
                want.extend([Pt(x, a, b), Ctr(x, "-1/-1", 1)]);
            }
            does(t, &want);
        }),
        // "At the beginning of your upkeep, put a shred counter on this creature. Then mill a card
        // for each shred counter on this creature."
        ("Cephalid Vandal", |t, n| {
            cr!("608.2c", "701.17a", "608.2h");
            let c = on_loan(t, n);
            let other = t.battlefield(P0, "Sol Ring");
            put(t, other, "shred", 5);
            put(t, c, "charge", 5);
            for k in 1..4 {
                upkeeps(t, 0, 1);
                does(t, &[Ctr(c, "shred", 1), Mills(P0, k)]);
            }
            // It leaves first: it gets no counter, and it last had three.
            upkeeps(t, 0, 1);
            vanish(t, c);
            does(t, &[Mills(P0, 3)]);
        }),
        // "At the beginning of your upkeep, sacrifice Chisei unless you remove a counter from a
        // permanent you control."
        ("Chisei, Heart of Oceans", |t, n| {
            cr!("118.12a", "701.21a", "608.2d");
            let theirs = t.battlefield(P1, "Sol Ring");
            put(t, theirs, "charge", 1);
            let c = on_loan(t, n);
            // No counter: P0 can't.
            upkeeps(t, 0, 1);
            does(t, &[To(c, Zone::Graveyard(P1))]);
            let c = on_loan(t, n);
            let [a, _] = ["Sol Ring", "Memnite"].map(|x| t.battlefield(P0, x));
            let (b, token) = (on_loan(t, "Watchwolf"), one_token(t, P0));
            put(t, a, "charge", 2);
            put(t, b, "+1/+1", 1);
            for x in [c, token] {
                put(t, x, "charge", 1);
            }
            upkeeps(t, 0, 1);
            tap(t, a);
            t.answer_yes(P0, true);
            take(t, P0, &[a]);
            does(t, &[Asks(P0), Ctr(a, "charge", -1)]);
            picked_from(t, P0, (1, 1), &[a, b, c, token]);
            // One counter is left of each: any kind, any permanent.
            upkeeps(t, 0, 1);
            t.answer_yes(P0, true);
            take(t, P0, &[b]);
            does(t, &[Asks(P0), Ctr(b, "+1/+1", -1), Pt(b, 3, 3)]);
            // Of two kinds, P0 chooses which.
            for (i, k) in ["charge", "time"].into_iter().enumerate() {
                put(t, a, k, 1);
                put(t, a, "time", 1);
                upkeeps(t, 0, 1);
                t.answer_yes(P0, true);
                take(t, P0, &[a]);
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                does(t, &[Asks(P0), Ctr(a, k, -1)]);
            }
            upkeeps(t, 0, 1);
            t.answer_yes(P0, false);
            does(t, &[Asks(P0), To(c, Zone::Graveyard(P1))]);
        }),
        // "At the beginning of your upkeep, you lose 1 life for each burden counter on The One
        // Ring."
        ("The One Ring", |t, n| {
            cr!("119.3", "608.2h");
            let c = on_loan(t, n);
            let other = t.battlefield(P0, "Sol Ring");
            put(t, other, "burden", 5);
            put(t, c, "charge", 1);
            upkeeps(t, 0, 1);
            does(t, &[]);
            put(t, c, "burden", 2);
            upkeeps(t, 0, 1);
            put(t, c, "burden", 1);
            does(t, &[Life(P0, -3)]);
        }),
        // "At the beginning of your upkeep, you may gain life equal to the number of charge
        // counters on this artifact."
        ("Clearwater Goblet", |t, n| {
            cr!("603.5", "119.3", "608.2h");
            let c = on_loan(t, n);
            let other = t.battlefield(P0, "Sol Ring");
            put(t, other, "charge", 5);
            put(t, c, "time", 1);
            put(t, c, "charge", 2);
            for yes in [false, true] {
                upkeeps(t, 0, 1);
                put(t, c, "charge", 1);
                t.answer_yes(P0, yes);
                if yes {
                    does(t, &[Asks(P0), Life(P0, 4)]);
                } else {
                    does(t, &[Asks(P0)]);
                }
            }
        }),
        // "At the beginning of your upkeep, you may sacrifice a token. If you do, put an acorn
        // counter on this artifact."
        ("Chitterspitter", |t, n| {
            cr!("603.5", "118.12", "701.21a", "111.1");
            let c = on_loan(t, n);
            t.battlefield(P0, "Memnite");
            one_token(t, P1);
            // Without a token, nothing (whether or not P0 is asked).
            upkeeps(t, 0, 1);
            t.resolve_all();
            assert_eq!(t.counters(c, "acorn"), 0);
            // (P1 owns one of them.)
            let (gold, soldier) = (predef(t, P0, "Treasure"), one_token(t, P1));
            give(t, soldier, P0);
            for yes in [false, true] {
                upkeeps(t, 0, 1);
                t.answer_yes(P0, yes);
                if yes {
                    take(t, P0, &[gold]);
                    does(t, &[Asks(P0), To(gold, Zone::Nowhere), Ctr(c, "acorn", 1)]);
                    picked_from(t, P0, (1, 1), &[gold, soldier]);
                } else {
                    does(t, &[Asks(P0)]);
                }
            }
            // If it's a token, it may be the one (and gets no counter then).
            t.battlefield(P0, "March of the Machines");
            let token = copy_token(t, c, 0);
            vanish(t, c);
            upkeeps(t, 0, 1);
            t.answer_yes(P0, true);
            take(t, P0, &[token]);
            does(t, &[Asks(P0), To(token, Zone::Nowhere)]);
            picked_from(t, P0, (1, 1), &[soldier, token]);
        }),
    ]);
}
