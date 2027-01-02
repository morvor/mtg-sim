//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that return cards or
//! permanents, fifth part: creatures that attack, connect or mutate.

use super::vg6a_common::*;

#[test]
fn it_attacks() {
    cr!("508.1", "508.3a", "603.3d");
    cases(&[
        // "Whenever equipped creature attacks, you may return a land you control to its owner's
        // hand. If you do, the creature gets +2/+2 until end of turn."
        ("Slab Hammer", |t, n| {
            cr!("603.5", "608.2d", "611.2a", "111.7");
            let h = on_loan(t, n);
            let c = t.battlefield(P0, "Savannah Lions");
            attach(t, h, c);
            let a = t.battlefield(P0, "Forest");
            let b = t.battlefield(P1, "Island");
            give(t, b, P0);
            tap(t, b);
            t.battlefield(P1, "Forest");
            t.battlefield(P0, "Sol Ring");
            attacks_1(t, c);
            t.answer_yes(P0, false);
            does(t, &[Asks(P0)]);
            attacks_1(t, c);
            t.answer_yes(P0, true);
            take(t, P0, &[b]);
            does(t, &[Asks(P0), To(b, Zone::Hand(P1)), Pt(c, 4, 3)]);
            picked_from(t, P0, (1, 1), &[a, b]);
            attacks_again(t, c);
            assert_eq!(t.pt(c), (4, 3));
            next_main(t, P1);
            assert_eq!(t.pt(c), (2, 1));
            // The equipped creature is an opponent's: P0 still chooses, and may return a token.
            give(t, c, P1);
            next_main(t, P0);
            t.enter(P0, "Overlord of the Hauntwoods");
            t.resolve_all();
            let everywhere = all_tokens(t, P0)[0];
            next_main(t, P1);
            attack_n(t, &[c], 1);
            // And the creature that attacked gets +2/+2, whatever is equipped by then.
            let other = t.battlefield(P0, "Hill Giant");
            attach(t, h, other);
            t.answer_yes(P0, true);
            take(t, P0, &[everywhere]);
            does(t, &[Asks(P0), To(everywhere, Zone::Nowhere), Pt(c, 4, 3)]);
            picked_from(t, P0, (1, 1), &[a, everywhere]);
        }),
        // "Whenever you attack, up to one target attacking creature can't be blocked this turn.
        // Return that creature to its owner's hand at the beginning of the next end step."
        ("Alora, Merry Thief", |t, n| {
            cr!("508.3d", "115.6", "509.1b", "603.7a", "603.7c");
            let alora = on_loan(t, n);
            let a = t.battlefield(P0, "Watchwolf");
            let b = t.battlefield(P1, "Hill Giant");
            give(t, b, P0);
            let m = t.battlefield(P0, "Memnite");
            let v = t.battlefield(P0, "Serra Angel");
            let token = one_token(t, P0);
            t.g.players[1].life = 99;
            let x = t.battlefield(P1, "Watchwolf");
            next_main(t, P1);
            attack_n(t, &[x], 0);
            end_combat(t);
            next_main(t, P0);
            aims(t, &[]);
            tap(t, m);
            let all = [a, b, v, token, alora];
            attack_n(t, &all, 1);
            tgt_n(t, (0, 1), &all);
            does(t, &[]);
            attacks_again(t, a);
            t.advance_to(P0, Step::End);
            all_do(t, &[]);
            next_main(t, P1);
            next_main(t, P0);
            aim(t, b);
            attack_n(t, &[a, b], 1);
            does(t, &[]);
            t.advance_to(P0, Step::DeclareBlockers);
            let can = |t: &TestGame, a| super::vg4f_common::could_block(t, x, a);
            assert_eq!((can(t, a), can(t, b)), (true, false));
            // All turn, but not in the next one if it's still there.
            for (step, blockable) in [(0, false), (1, true)] {
                if step == 0 {
                    again(t, b);
                } else {
                    t.advance_to(P0, Step::End);
                    t.settle();
                    clear_stack(t);
                    // (P1 controls it in P1's next turn, and attacks.)
                    next_main(t, P1);
                    give(t, b, P1);
                    untap(t, b);
                    t.g.objects[b.0 as usize].summoning_sick = false;
                    attack_n(t, &[b], 0);
                    block_n(t, &[(m, b)], 0);
                    end_combat(t);
                    give(t, b, P0);
                    next_main(t, P0);
                }
                aims(t, &[]);
                attack_n(t, &[b], 1);
                does(t, &[]);
                t.advance_to(P0, Step::DeclareBlockers);
                assert_eq!(can(t, b), blockable);
            }
            next_main(t, P1);
            next_main(t, P0);
            aim(t, b);
            attack_n(t, &[a, b], 1);
            does(t, &[]);
            end_combat(t);
            assert!(t.on_battlefield(b));
            trigger_at(t, P0, Step::End, 1);
            does(t, &[To(b, Zone::Hand(P1))]);
            trigger_at(t, P1, Step::End, 0);
        }),
        // "Whenever this creature attacks, return target creature card with mana value 2 or less
        // from your graveyard to the battlefield tapped and attacking."
        ("Bereaved Survivor // Dauntless Avenger", |t, n| {
            cr!("508.4", "202.3");
            let [a, b, c, _, _] = bury(
                t,
                [
                    "Watchwolf",
                    "Memnite",
                    "Savannah Lions",
                    "Centaur Courser",
                    "Sol Ring",
                ],
            );
            t.graveyard(P1, "Memnite");
            let d = back_face(t, P1, n);
            give(t, d, P0);
            aim(t, a);
            attacks_1(t, d);
            tgt(t, &[a, b, c]);
            does_lent(t, d, &[To(a, FIELD), Taps(a), Attacks(a)]);
            attacks_again(t, d);
        }),
        // "Whenever Julian Bashir attacks, return target creature card with mana value X or less
        // from your graveyard to the battlefield, where X is Julian Bashir's power."
        ("Julian Bashir, Frontier Doctor", |t, n| {
            cr!("608.2b", "608.2h", "107.3", "202.3e");
            let [a, b, c, d, _] = bury(
                t,
                [
                    "Watchwolf",
                    "Memnite",
                    "Savannah Lions",
                    "Endless One",
                    "Hill Giant",
                ],
            );
            bury(t, ["Sol Ring", "Shock"]);
            t.graveyard(P1, "Memnite");
            let j = on_loan(t, n);
            ruling!(
                "Julian Bashir, Frontier Doctor",
                "X is 0 for the purpose of determining its mana value."
            );
            // With power 0 (as a 0/1).
            put(t, j, "+0/+1", 1);
            put(t, j, "-1/-1", 1);
            attacks_1(t, j);
            tgt(t, &[b, d]);
            clear_stack(t);
            with_p1p1_on(t, j, 1);
            aim(t, c);
            attacks_1(t, j);
            tgt(t, &[b, c, d]);
            does_lent(t, j, &[To(c, FIELD)]);
            attacks_again(t, j);
            // Power 2; 1 as it resolves; then 2 as it last existed on the battlefield.
            with_p1p1_on(t, j, 1);
            for k in 0..2 {
                aim(t, a);
                attacks_1(t, j);
                tgt(t, &[a, b, d]);
                if k == 0 {
                    ruling!(
                        "Julian Bashir, Frontier Doctor",
                        "the ability won't resolve and none of its effects will happen."
                    );
                    put(t, j, "-1/-1", 1);
                    t.settle();
                    does(t, &[]);
                    with_p1p1_on(t, j, 1);
                } else {
                    vanish(t, j);
                    does(t, &[To(a, FIELD)]);
                }
            }
        }),
        // "Whenever this Vehicle attacks, return target creature or Vehicle card with mana value
        // 2 or less from your graveyard to your hand."
        ("Imperial Recovery Unit", |t, n| {
            cr!("301.7", "702.122a", "202.3");
            let [a, b, c, _, _, _] = bury(
                t,
                [
                    "Watchwolf",
                    "Memnite",
                    "Smuggler's Copter",
                    "Centaur Courser",
                    "Carrion Cruiser",
                    "Sol Ring",
                ],
            );
            t.graveyard(P1, "Memnite");
            let v = on_loan(t, n);
            aim(t, c);
            let g = t.battlefield(P0, "Hill Giant");
            next_main(t, P0);
            aside(t, |t| crew(t, v, &[g]));
            let w = t.battlefield(P0, "Watchwolf");
            attack_n(t, &[v, w], 1);
            tgt(t, &[a, b, c]);
            does_lent(t, v, &[To(c, HAND)]);
            attacks_again(t, v);
            next_main(t, P0);
            let [x, y] = ["Hill Giant", "Shimmer Myr"].map(|c| t.battlefield(P0, c));
            attack_n(t, &[w, x, y], 0);
        }),
        // "Whenever Erinis attacks, return target land card from your graveyard to the
        // battlefield."
        ("Erinis, Gloom Stalker", |t, n| {
            let [a, b, c, _] = bury(t, ["Barren Moor", "Island", "Dryad Arbor", "Memnite"]);
            t.graveyard(P1, "Island");
            let e = on_loan(t, n);
            aim(t, b);
            attacks_1(t, e);
            tgt(t, &[a, b, c]);
            does_lent(t, e, &[To(b, FIELD)]);
            attacks_again(t, e);
        }),
        // "Whenever this Vehicle attacks, return up to one target artifact card from your
        // graveyard to the battlefield."
        ("Salvation Engine", |t, n| {
            cr!("115.6", "702.122a");
            let [a, b, c, _] = bury(t, ["Sol Ring", "Etherium Sculptor", "Memnite", "Watchwolf"]);
            t.graveyard(P1, "Sol Ring");
            let v = on_loan(t, n);
            let g = t.battlefield(P0, "Craw Wurm");
            t.g.players[1].life = 99;
            for (pick, went) in [(vec![], vec![]), (vec![a], vec![To(a, FIELD)])] {
                next_main(t, P1);
                next_main(t, P0);
                crew(t, v, &[g]);
                aims(t, &pick);
                attack_n(t, &[v], 1);
                tgt_n(t, (0, 1), &[a, b, c]);
                does_lent(t, v, &went);
                attacks_again(t, v);
            }
            next_main(t, P0);
            let v = ["Watchwolf", "Hill Giant", "Shimmer Myr"].map(|c| t.battlefield(P0, c));
            attack_n(t, &v, 0);
        }),
        // "Whenever this creature attacks, up to one target attacking creature gets +2/+0 and
        // gains trample until end of turn. Return that creature to its owner's hand at end of
        // combat."
        ("Scrappy Bruiser", |t, n| {
            cr!("115.6", "511.2", "603.7a", "603.7c", "611.2a");
            let s = t.battlefield(P0, n);
            let idle = t.battlefield(P0, "Watchwolf");
            let v = t.battlefield(P0, "Serra Angel");
            let token = one_token(t, P0);
            next_main(t, P0);
            aims(t, &[]);
            tap(t, idle);
            attack_n(t, &[s, v, token], 1);
            tgt_n(t, (0, 1), &[s, v, token]);
            does(t, &[]);
            attacks_again(t, s);
            aims(t, &[]);
            let [g, m] = attacks_1(t, s);
            tgt_n(t, (0, 1), &[s, g, m]);
            does(t, &[]);
            t.advance_to(P0, Step::EndOfCombat);
            all_do(t, &[]);
            for back in [false, true] {
                next_main(t, P1);
                next_main(t, P0);
                let bears = t.battlefield(P1, "Grizzly Bears");
                give(t, bears, P0);
                aim(t, bears);
                attack_n(t, &[s, bears], 1);
                does(t, &[Pt(bears, 4, 2), Gains(bears, K::Trample)]);
                if back {
                    vanish(t, bears);
                    moves(t, bears, FIELD);
                } else {
                    assert_eq!(t.pt(idle), (3, 3));
                }
                t.advance_to(P0, Step::EndOfCombat);
                stacked(t, 1, "end of combat");
                if back {
                    does(t, &[]);
                } else {
                    does(t, &[To(bears, Zone::Hand(P1))]);
                }
                t.advance_to(P0, Step::PostcombatMain);
                attack_n(t, &[idle], 0);
                t.advance_to(P0, Step::EndOfCombat);
                stacked(t, 0, "another end of combat");
            }
            // The Bruiser itself: it keeps the effect until end of turn if it isn't returned.
            next_main(t, P1);
            next_main(t, P0);
            aim(t, s);
            attack_n(t, &[s], 1);
            does(t, &[Pt(s, 5, 4), Gains(s, K::Trample)]);
            t.advance_to(P0, Step::EndOfCombat);
            stacked(t, 1, "end of combat");
            clear_stack(t);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!((t.pt(s), kw(t, s, K::Trample)), ((5, 4), true));
            next_main(t, P1);
            assert_eq!((t.pt(s), kw(t, s, K::Trample)), ((3, 4), false));
        }),
        // "Whenever this creature attacks, you may return target artifact, creature, or
        // enchantment card from your graveyard to your hand."
        ("Treasury Thrull", |t, n| {
            cr!("603.5");
            let [a, b, c, _, _] = bury(
                t,
                ["Sol Ring", "Watchwolf", "Pacifism", "Forest", "Terminate"],
            );
            t.graveyard(P1, "Sol Ring");
            let e = on_loan(t, n);
            for yes in [false, true] {
                aim(t, c);
                attacks_1(t, e);
                tgt(t, &[a, b, c]);
                t.answer_yes(P0, yes);
                if yes {
                    does_lent(t, e, &[Asks(P0), To(c, HAND)]);
                    attacks_again(t, e);
                } else {
                    does(t, &[Asks(P0)]);
                }
            }
        }),
        // "Whenever this creature becomes blocked, you may return target card named Groffskithur
        // from your graveyard to your hand."
        ("Groffskithur", |t, n| {
            cr!("509.3c", "603.5");
            let [a, b, _, _] = bury(t, [n, n, "Watchwolf", "Memnite"]);
            t.graveyard(P1, n);
            let e = on_loan(t, n);
            let w = t.battlefield(P0, "Watchwolf");
            let h = t.battlefield(P0, "Hill Giant");
            let [x, y] = ["Steel Wall", "Wall of Wood"].map(|c| t.battlefield(P1, c));
            for o in [x, y] {
                put(t, o, "+0/+1", 20);
            }
            // Unblocked, others blocked; and it blocks.
            next_main(t, P0);
            attack_n(t, &[e, w, h], 0);
            block_n(t, &[(x, w), (y, h)], 0);
            end_combat(t);
            next_main(t, P1);
            let g = t.battlefield(P1, "Memnite");
            untap(t, e);
            attack_n(t, &[g], 0);
            block_n(t, &[(e, g)], 0);
            end_combat(t);
            for yes in [false, true] {
                next_main(t, P1);
                next_main(t, P0);
                attack_n(t, &[e, w], 0);
                aim(t, b);
                block_n(t, &[(x, e), (y, e)], 1);
                tgt(t, &[a, b]);
                t.answer_yes(P0, yes);
                if yes {
                    does(t, &[Asks(P0), To(b, HAND)]);
                } else {
                    does(t, &[Asks(P0)]);
                }
                again(t, e);
                attack_n(t, &[e], 0);
                block_n(t, &[(x, e)], 1);
                clear_stack(t);
                end_combat(t);
            }
        }),
    ]);
}

#[test]
fn it_enters_or_attacks() {
    cr!("603.2", "603.6a", "508.3a", "603.3d");
    cases(&[
        // "Whenever this Vehicle enters or attacks, choose one — • You may put a Hero creature
        // card from your hand onto the battlefield. • Return target Hero creature card from your
        // graveyard to your hand."
        ("Avengers Quinjet", |t, n| {
            cr!("700.2b", "608.2d", "702.122a");
            let widow = "Black Widow, Natasha Romanoff";
            let cap = "Captain America, First Avenger";
            let [a, b, c, _, _] =
                bury(t, [widow, cap, "Hero in Training", "Watchwolf", "Sol Ring"]);
            t.graveyard(P1, widow);
            t.hand(P1, widow);
            let [x, y, z, _, _] =
                [widow, cap, "Hero in Training", "Watchwolf", "Sol Ring"].map(|c| t.hand(P0, c));
            modes(t, &[1]);
            aim(t, b);
            let q = arrives_on_loan(t, n);
            could_choose(t, (1, 1), &[0, 1]);
            tgt(t, &[a, b, c]);
            does(t, &[To(b, HAND)]);
            vanish(t, b);
            // From P0's hand in P1's turn.
            modes(t, &[0]);
            comes(t, n);
            t.answer_yes(P0, true);
            take(t, P0, &[y]);
            does(t, &[Asks(P0), To(y, FIELD)]);
            picked_from(t, P0, (1, 1), &[x, y, z]);
            // Attacking: from the hand, or not.
            for pick in [vec![], vec![x]] {
                next_main(t, P1);
                next_main(t, P0);
                let g = t.battlefield(P0, "Hill Giant");
                crew(t, q, &[g]);
                modes(t, &[0]);
                attack_n(t, &[q], 1);
                t.answer_yes(P0, !pick.is_empty());
                if pick.is_empty() {
                    does(t, &[Asks(P0)]);
                } else {
                    take(t, P0, &pick);
                    does(t, &[Asks(P0), To(x, FIELD)]);
                    picked_from(t, P0, (1, 1), &[x, z]);
                }
                attacks_again(t, q);
            }
            next_main(t, P0);
            let v = ["Watchwolf", "Hill Giant", "Shimmer Myr"].map(|c| t.battlefield(P0, c));
            attack_n(t, &v, 0);
        }),
        // "Whenever Ruxa enters or attacks, return target creature card with no abilities from
        // your graveyard to your hand."
        ("Ruxa, Patient Professor", |t, n| {
            let [a, b, c, _, _, _] = bury(
                t,
                [
                    "Watchwolf",
                    "Memnite",
                    "Black Widow, Natasha Romanoff",
                    "Yoked Plowbeast",
                    "Core Prowler",
                    "Sol Ring",
                ],
            );
            t.graveyard(P1, "Watchwolf");
            // A card that isn't a creature card, without abilities.
            t.custom(P0, (*filler_card()).clone(), GRAVE);
            ruling!(
                "Ruxa, Patient Professor",
                "A creature or creature card with no abilities is one with no rules text at all."
            );
            aim(t, a);
            let r = arrives_on_loan(t, n);
            tgt(t, &[a, b, c]);
            does(t, &[To(a, HAND)]);
            aim(t, c);
            attacks_1(t, r);
            tgt(t, &[b, c]);
            does_lent(t, r, &[To(c, HAND)]);
            attacks_again(t, r);
        }),
        // "Whenever Loran or another legendary creature you control enters, return target
        // artifact card from your graveyard to your hand."
        ("Loran, Disciple of History", |t, n| {
            let [a, b, c, _] = bury(t, ["Sol Ring", "Etherium Sculptor", "Memnite", "Watchwolf"]);
            t.graveyard(P1, "Sol Ring");
            jump(t, P1);
            // (No other Loran is anywhere, not even in exile: this one's own ability triggers.)
            aim(t, b);
            comes_on_loan(t, n);
            tgt(t, &[a, b, c]);
            does(t, &[To(b, HAND)]);
            enters(t, P1, "Yargle, Goliath of Otaria", 0);
            enters(t, P0, "Boseiju, Who Endures", 0);
            enters(t, P0, "Watchwolf", 0);
            aim(t, c);
            enters_1(t, P0, "Isamaru, Hound of Konda");
            does(t, &[To(c, HAND)]);
            aim(t, a);
            enters_on_loan(t, "Sivitri Scarzam");
            stacked(t, 1, "P1's card entered under P0's control");
            does(t, &[To(a, HAND)]);
            // Voja, a legendary creature token.
            moves(t, a, GRAVE);
            let elf = t.battlefield(P0, "Tolsimir Wolfblood");
            aim(t, a);
            act(t, P0, elf, "Create", &[]).expect("a token");
            t.resolve();
            stacked(t, 1, "a legendary creature token was created");
            does(t, &[To(a, HAND)]);
        }),
    ]);
}

/// `n` enters for `p` and exactly one ability triggers. It stays on the stack.
#[track_caller]
fn enters_1(t: &mut TestGame, p: PlayerId, n: &str) {
    t.enter(p, n);
    stacked(t, 1, "it entered");
}

#[test]
fn it_deals_combat_damage_to_a_player() {
    cr!("510.2", "603.2", "603.3d");
    cases(&[
        // "Whenever this creature deals combat damage to a player or battle, return target
        // creature card from your graveyard to the battlefield."
        ("Archpriest of Shadows", |t, n| {
            cr!("310.6", "508.1b");
            let [a, b, _] = bury(t, ["Watchwolf", "Memnite", "Sol Ring"]);
            t.graveyard(P1, "Memnite");
            let c = on_loan(t, n);
            aim(t, a);
            connects(t, c, pl(P1));
            tgt(t, &[a, b]);
            does(t, &[To(a, FIELD)]);
            give(t, c, P0);
            next_main(t, P1);
            next_main(t, P0);
            let siege = t.enter(P0, "Invasion of Zendikar");
            t.clear_answers();
            stacked(t, 1, "the Siege's own ability");
            clear_stack(t);
            put(t, siege, "defense", 19);
            let v = ["Watchwolf", "Hill Giant", "Shimmer Myr"].map(|c| t.battlefield(P0, c));
            for o in v {
                t.g.deal_damage(o, obj(siege), 1, true);
                stacked(t, 0, "another creature's damage");
            }
            t.g.deal_damage(c, obj(siege), 1, false);
            stacked(t, 0, "damage outside combat");
            strikes_quietly(t, &v.map(|o| (o, obj(siege))), &[]);
            next_main(t, P0);
            aim(t, b);
            let defense = t.counters(siege, "defense");
            strikes_n(t, &[(c, obj(siege))], 1);
            assert_eq!(t.counters(siege, "defense"), defense - 4);
            does(t, &[To(b, FIELD)]);
            // A Siege that P1 controls (damage that is redirected, say).
            let theirs = t.battlefield(P1, "Invasion of Zendikar");
            put(t, theirs, "defense", 19);
            let c2 = t.graveyard(P0, "Watchwolf");
            t.g.deal_damage(c, obj(theirs), 1, true);
            stacked(t, 1, "it dealt combat damage to a battle");
            does(t, &[To(c2, FIELD)]);
            // (As it enters, its backup ability triggers.)
            strikes_and_takes_itself(t, n, false, FIELD, 1);
        }),
        // "Whenever Hakka deals combat damage to a player, return it to its owner's hand, then
        // scry 2."
        (
            "Alrund, God of the Cosmos // Hakka, Whispering Raven",
            |t, n| {
                cr!("701.22a", "608.2c");
                for stolen in [false, true] {
                    let owner = if stolen { P1 } else { P0 };
                    let h = back_face(t, owner, n);
                    give(t, h, P0);
                    connects(t, h, pl(P1));
                    let [a, b] = stack_lib(t, ["Opt", "Memnite"]);
                    keep(t, true, &[b], &[a]);
                    does(t, &[To(h, Zone::Hand(owner)), Scries(P0, 2), Reorders(P0)]);
                    assert_eq!(top(t, P0), b);
                    assert_eq!(t.g.players[0].library.first().copied(), Some(a));
                    vanish(t, b);
                }
            },
        ),
        // "Whenever this creature deals combat damage to a player, return target artifact or
        // enchantment card from your graveyard to the battlefield."
        ("Harnessed Snubhorn", |t, n| {
            let [a, b, c, _] = bury(
                t,
                [
                    "Sol Ring",
                    "Glorious Anthem",
                    "Etherium Sculptor",
                    "Watchwolf",
                ],
            );
            t.graveyard(P1, "Sol Ring");
            let e = on_loan(t, n);
            aim(t, c);
            connects(t, e, pl(P1));
            tgt(t, &[a, b, c]);
            does(t, &[To(c, FIELD)]);
            connects_again(t, e);
        }),
        // "Whenever this creature deals combat damage to a player, return target permanent card
        // from your graveyard to your hand."
        ("Spring-Leaf Avenger", |t, n| {
            cr!("110.4a");
            let [a, b, c, d, _, _] = bury(
                t,
                [
                    "Sol Ring",
                    "Pacifism",
                    "Forest",
                    "Watchwolf",
                    "Shock",
                    "Divination",
                ],
            );
            t.graveyard(P1, "Sol Ring");
            let e = on_loan(t, n);
            aim(t, c);
            connects(t, e, pl(P1));
            tgt(t, &[a, b, c, d]);
            does(t, &[To(c, HAND)]);
            connects_again(t, e);
            strikes_and_takes_itself(t, n, false, HAND, 0);
        }),
        // "Whenever this creature deals combat damage to a player, return up to that many target
        // permanents that player controls to their owner's hand."
        ("Cephalid Constable", |_, n| {
            cr!("115.6", "603.2");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            with_p1p1_on(t, c, 1);
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P2);
            let land = t.battlefield(P2, "Forest");
            tap(t, land);
            put(t, land, "stun", 9);
            let token = one_token(t, P2);
            let ring = t.battlefield(P2, "Sol Ring");
            t.battlefield(P1, "Sol Ring");
            let mut all = vec![bears, land, token, ring];
            for l in ["Wastes", "Plains"] {
                all.extend(t.named_on_battlefield(l));
            }
            aims(t, &[]);
            connects(t, c, pl(P2));
            tgt_n(t, (0, 2), &all);
            does(t, &[]);
            aims(t, &[bears, land]);
            connects(t, c, pl(P2));
            // It isn't 2/2 any more: the damage it dealt counts.
            with_p1p1_on(t, c, 1);
            tgt_n(t, (0, 2), &all);
            does(t, &[To(bears, HAND), To(land, Zone::Hand(P2))]);
            // "That player" isn't always the defending player.
            give(t, c, P0);
            t.g.deal_damage(c, pl(P0), 1, true);
            stacked(t, 1, "it dealt combat damage to its controller");
            let v: Vec<ObjectId> = t.g.battlefield.iter().copied().collect();
            let mine = v.into_iter().filter(|x| t.obj_now(*x).controller == P0);
            tgt_n(t, (0, 1), &mine.collect::<Vec<_>>());
        }),
        // "Whenever The Unspeakable deals combat damage to a player, you may return target Arcane
        // card from your graveyard to your hand."
        ("The Unspeakable", |t, n| {
            let all = bury(
                t,
                [
                    "Reach Through Mists",
                    "Peer Through Depths",
                    "Imaginary Friends",
                ],
            );
            bury(t, ["Shock", "Memnite"]);
            t.graveyard(P1, "Reach Through Mists");
            may_return_connecting(t, n, &all);
        }),
        // "Whenever this creature deals combat damage to a player, you may return target creature
        // card from your graveyard to your hand."
        ("Woebearer", |t, n| {
            let all = bury(t, ["Watchwolf", "Memnite"]);
            bury(t, ["Shock", "Sol Ring"]);
            t.graveyard(P1, "Memnite");
            may_return_connecting(t, n, &all);
            strikes_and_takes_itself(t, n, true, HAND, 0);
        }),
    ]);
}

/// `n` deals combat damage to P1, and P0 may return one of `all`, the only legal targets, to
/// their hand: they decline, and then do.
#[track_caller]
fn may_return_connecting(t: &mut TestGame, n: &str, all: &[ObjectId]) {
    cr!("603.5");
    let c = on_loan(t, n);
    let last = *all.last().unwrap();
    for yes in [false, true] {
        aim(t, last);
        connects(t, c, pl(P1));
        tgt(t, all);
        t.answer_yes(P0, yes);
        if yes {
            does(t, &[Asks(P0), To(last, HAND)]);
            connects_again(t, c);
        } else {
            does(t, &[Asks(P0)]);
            next_main(t, P1);
        }
    }
}

#[test]
fn it_mutates() {
    cr!("702.140a", "702.140c", "702.140d", "603.3d");
    cases(&[
        // "Whenever this creature mutates, return target creature card with mana value 3 or less
        // from your graveyard to the battlefield."
        ("Necropanther", |t, n| {
            cr!("202.3e", "731.3");
            let [a, b, c, d, _, _] = bury(
                t,
                [
                    "Watchwolf",
                    "Memnite",
                    "Centaur Courser",
                    "Voracious Hydra",
                    "Hill Giant",
                    "Sol Ring",
                ],
            );
            t.graveyard(P1, "Memnite");
            ruling!("Necropanther", "X is considered to be 0.");
            let cost = ["Wastes", "Wastes", "Swamp", "Plains"];
            mutates_thrice(t, n, &cost, |t, k| {
                let pick = [c, a, b][k];
                aim(t, pick);
                let all = [vec![a, b, c, d], vec![a, b, d], vec![b, d]];
                (pick, FIELD, all[k].clone())
            });
            // It has died by the time the ability is put on the stack: its own card is the target.
            vanish(t, d);
            let host = t.battlefield(P0, "Craw Wurm");
            t.g.deal_damage(host, obj(host), 3, false);
            for l in cost {
                t.battlefield(P0, l);
            }
            let own = t.hand(P0, n);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            jump(t, P0);
            t.cast(P0, own)
                .method(CastMethod::Keyword(K::Mutate))
                .target(host)
                .go();
            t.resolve();
            stacked(t, 1, "it mutated, and died");
            let own = t.g.current(own);
            assert!([own, t.g.current(host)].map(|c| t.zone(c)) == [GRAVE; 2]);
            tgt(t, &[own]);
            does(t, &[To(own, FIELD)]);
        }),
        // "Whenever this creature mutates, return target instant or sorcery card from your
        // graveyard to your hand."
        ("Lore Drakkis", |t, n| {
            let [a, b, c, _] = bury(t, ["Terminate", "Divination", "Opt", "Sol Ring"]);
            t.graveyard(P1, "Shock");
            mutates_thrice(t, n, &["Island", "Mountain"], |t, k| {
                let pick = [b, a, c][k];
                aim(t, pick);
                (pick, HAND, [vec![a, b, c], vec![a, c], vec![c]][k].clone())
            });
        }),
        // "Whenever this creature mutates, return target permanent card from your graveyard to
        // your hand."
        ("Boneyard Lurker", |t, n| {
            cr!("110.4a");
            let [a, b, c, _, _] = bury(
                t,
                ["Watchwolf", "Forest", "Sol Ring", "Shock", "Divination"],
            );
            t.graveyard(P1, "Memnite");
            let cost = ["Wastes", "Wastes", "Swamp", "Forest"];
            mutates_thrice(t, n, &cost, |t, k| {
                let pick = [b, a, c][k];
                aim(t, pick);
                (pick, HAND, [vec![a, b, c], vec![a, c], vec![c]][k].clone())
            });
        }),
        // "Whenever this creature mutates, you may return target creature an opponent controls to
        // its owner's hand."
        ("Pouncing Shoreshark", |_, n| {
            let t = &mut TestGame::new(3);
            cr!("603.5");
            enters(t, P0, n, 0);
            let first = t.named_on_battlefield(n)[0];
            vanish(t, first);
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            let wolf = t.battlefield(P2, "Watchwolf");
            tap(t, wolf);
            let token = one_token(t, P2);
            t.battlefield(P1, "Sol Ring");
            let cost = ["Island", "Wastes", "Wastes", "Wastes"];
            for yes in [false, true] {
                let host = t.battlefield(P0, "Hill Giant");
                aim(t, bears);
                mutates(t, n, &cost, host, true, 1);
                tgt(t, &[bears, wolf, token]);
                // (P1 gains control of the creature: "you" is P0 all the same.)
                give(t, host, P1);
                t.answer_yes(P0, yes);
                if yes {
                    does(t, &[Asks(P0), To(bears, HAND)]);
                } else {
                    does(t, &[Asks(P0)]);
                }
                give(t, host, P0);
                let heron = ["Island", "Wastes", "Wastes", "Wastes"];
                mutates(t, "Dreamtail Heron", &heron, host, true, 2);
                clear_stack(t);
            }
            // P1's creature, which P0 controls, and P1 casts the Heron: "you" is P0.
            let host = on_loan(t, n);
            aim(t, wolf);
            owner_mutates(t, host, 2);
            t.answer_yes(P0, true);
            all_do(t, &[Asks(P0), To(wolf, Zone::Hand(P2)), Draws(P0, 1)]);
        }),
    ]);
}

/// `n` enters: nothing triggers. Another creature mutates while it's there: only that one's own
/// ability. Then `n` mutates onto a creature, and Dreamtail Heron onto the result, and each time
/// its ability returns the card `aim` names (and aims at) to the zone, of the legal targets it
/// names. The third time it's P1's `n`, and P1 who casts the Heron.
#[track_caller]
fn mutates_thrice(
    t: &mut TestGame,
    n: &str,
    cost: &[&str],
    mut aims_at: impl FnMut(&mut TestGame, usize) -> (ObjectId, Zone, Vec<ObjectId>),
) {
    let heron = ["Island", "Wastes", "Wastes", "Wastes"];
    let first = enters(t, P0, n, 0);
    let host = t.battlefield(P0, "Hill Giant");
    mutates(t, "Dreamtail Heron", &heron, host, true, 1);
    does(t, &[Draws(P0, 1)]);
    vanish(t, first);
    vanish(t, host);
    let host = t.battlefield(P0, "Hill Giant");
    let (c, z, all) = aims_at(t, 0);
    mutates(t, n, cost, host, false, 1);
    tgt(t, &all);
    // (P1 gains control of the creature: "you" is P0 all the same.)
    give(t, host, P1);
    does(t, &[To(c, z)]);
    give(t, host, P0);
    let (c, z, all) = aims_at(t, 1);
    mutates(t, "Dreamtail Heron", &heron, host, true, 2);
    tgt(t, &all);
    give(t, host, P1);
    all_do(t, &[To(c, z), Draws(P0, 1)]);
    // P1's creature, which P0 controls, and P1 casts the Heron: "you" is P0.
    let host = on_loan(t, n);
    let (c, z, all) = aims_at(t, 2);
    owner_mutates(t, host, 2);
    tgt(t, &all);
    all_do(t, &[To(c, z), Draws(P0, 1)]);
}
