//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that return cards or
//! permanents, third part: when a permanent enters, exploits, is turned face up or leaves.

use super::vg6a_common::*;

#[test]
fn it_enters_and_cards_are_milled_first() {
    cr!("603.6a", "701.17a", "608.2c");
    cases(&[
        // "When Lumra enters, mill four cards. Then return all land cards from your graveyard to
        // the battlefield tapped."
        ("Lumra, Bellow of the Woods", |t, n| {
            t.lands(P0, "Wastes", 2);
            let old = t.graveyard(P0, "Island");
            let arbor = t.graveyard(P0, "Dryad Arbor");
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Forest");
            t.library_top(P0, "Forest");
            let [a, b, c, d] = stack_lib(t, ["Forest", "Shock", "Barren Moor", "Grizzly Bears"]);
            let l = arrives(t, n);
            let mut want = vec![To(b, GRAVE), To(d, GRAVE), Pt(l, 6, 6)];
            for x in [old, arbor, a, c] {
                want.extend([To(x, FIELD), Taps(x)]);
            }
            does(t, &want);
        }),
        // "When this creature enters, mill four cards. When you do, return target land card from
        // your graveyard to the battlefield tapped."
        ("Primal Witchstalker", |t, n| {
            cr!("603.12", "603.3d");
            let old = t.graveyard(P0, "Island");
            let arbor = t.graveyard(P0, "Dryad Arbor");
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Forest");
            t.library_top(P0, "Forest");
            let [a, b, c, d] = stack_lib(t, ["Forest", "Shock", "Barren Moor", "Grizzly Bears"]);
            arrives(t, n);
            jump(t, P0);
            aim(t, old);
            let s = Snap::of(t);
            t.resolve();
            stacked(t, 1, "the reflexive ability triggered");
            s.now(t, &[a, b, c, d].map(|x| To(x, GRAVE)));
            tgt(t, &[old, arbor, a, c]);
            does(t, &[To(old, FIELD), Taps(old)]);
        }),
        // "When this Spacecraft enters, mill three cards, then return a creature or Spacecraft
        // card from your graveyard to your hand."
        ("Fell Gravship", |t, n| {
            let old = t.graveyard(P0, "Watchwolf");
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Grizzly Bears");
            t.library_top(P0, "Grizzly Bears");
            let [a, b, c] = stack_lib(t, ["Shock", n, "Memnite"]);
            let g = arrives(t, n);
            take(t, P0, &[b]);
            does(t, &[To(a, GRAVE), To(b, HAND), To(c, GRAVE)]);
            picked_from(t, P0, (1, 1), &[old, b, c]);
            vanish(t, g);
            for x in [old, c] {
                vanish(t, x);
            }
            stack_lib(t, ["Shock", "Forest", "Smuggler's Copter"]);
            comes(t, n);
            let top = tops(t, P0, 3);
            does(
                t,
                &[To(top[0], GRAVE), To(top[1], GRAVE), To(top[2], GRAVE)],
            );
        }),
        // "When this Vehicle enters, mill two cards. Then return a creature or Vehicle card from
        // your graveyard to your hand."
        ("Carrion Cruiser", |t, n| {
            let old = t.graveyard(P0, "Watchwolf");
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Grizzly Bears");
            t.library_top(P0, "Grizzly Bears");
            let [a, b] = stack_lib(t, ["Shock", "Smuggler's Copter"]);
            let m = t.graveyard(P0, "Memnite");
            let g = arrives(t, n);
            take(t, P0, &[b]);
            does(t, &[To(a, GRAVE), To(b, HAND)]);
            picked_from(t, P0, (1, 1), &[old, b, m]);
            vanish(t, g);
            for x in [old, m] {
                vanish(t, x);
            }
            let [a, b] = stack_lib(t, ["Shock", "Fell Gravship"]);
            comes(t, n);
            does(t, &[To(a, GRAVE), To(b, GRAVE)]);
        }),
    ]);
}

#[test]
fn it_enters_and_a_target_card_in_a_graveyard_is_returned() {
    cr!("603.6a", "603.3d", "115.1d");
    cases(&[
        // "When this creature enters, return target artifact card with mana value 3 or less from
        // your graveyard to the battlefield. It gains haste. Sacrifice it at the beginning of the
        // next end step."
        ("Kami of Industry", |t, n| {
            cr!("603.7a", "603.7b", "603.7c", "701.21a", "202.3");
            let [ring, myr, wolf, blue, _, _] = bury(
                t,
                [
                    "Sol Ring",
                    "Shimmer Myr",
                    "Memnite",
                    "Etherium Sculptor",
                    "Core Prowler",
                    "Grizzly Bears",
                ],
            );
            t.graveyard(P1, "Sol Ring");
            aim(t, myr);
            let k = arrives(t, n);
            tgt(t, &[ring, myr, wolf, blue]);
            does(t, &[To(myr, FIELD)]);
            assert!(kw(t, myr, K::Haste));
            vanish(t, k);
            aim(t, wolf);
            comes(t, n);
            does(t, &[To(wolf, FIELD)]);
            aim(t, ring);
            comes(t, n);
            does(t, &[To(ring, FIELD)]);
            assert!(kw(t, ring, K::Haste) && !kw(t, k, K::Haste));
            // It's P1's turn. One changed controllers; one left and came back.
            let wolf = t.g.current(wolf);
            give(t, wolf, P1);
            moves(t, ring, HAND);
            moves(t, ring, FIELD);
            trigger_at(t, P1, Step::End, 3);
            let s = Snap::of(t);
            t.resolve_all();
            s.now(t, &[To(myr, GRAVE)]);
            for k in t.named_on_battlefield(n) {
                vanish(t, k);
            }
            trigger_at(t, P0, Step::End, 0);
            next_main(t, P1);
            assert!(kw(t, wolf, K::Haste) && t.on_battlefield(ring));
        }),
        // "When Red XIII enters, return target Aura or Equipment card from your graveyard to your
        // hand."
        ("Red XIII, Proud Warrior", |t, n| {
            let [a, b, _, _] = bury(
                t,
                ["Pacifism", "Bonesplitter", "Sol Ring", "Glorious Anthem"],
            );
            t.graveyard(P1, "Pacifism");
            aim(t, a);
            let r = arrives(t, n);
            tgt(t, &[a, b]);
            does(t, &[To(a, HAND)]);
            vanish(t, r);
            aim(t, b);
            comes(t, n);
            does(t, &[To(b, HAND)]);
        }),
        // "When this creature enters, return target creature card from your graveyard to the
        // battlefield."
        ("Karmic Guide", |t, n| {
            let [a, b, _, _] = bury(t, ["Watchwolf", "Memnite", "Sol Ring", "Forest"]);
            t.graveyard(P1, "Watchwolf");
            aim(t, a);
            arrives(t, n);
            tgt(t, &[a, b]);
            does(t, &[To(a, FIELD)]);
            // With none, the ability isn't put on the stack.
            vanish(t, b);
            enters(t, P0, n, 0);
        }),
        // "When Doctor Jane Foster enters, return target creature card with mana value 3 or less
        // from your graveyard to your hand. If you gained life this turn, return that card to the
        // battlefield instead."
        ("Doctor Jane Foster", |t, n| {
            cr!("608.2c", "608.2h", "119.9");
            let [a, b, _, _] = bury(t, ["Centaur Courser", "Memnite", "Hill Giant", "Sol Ring"]);
            t.graveyard(P1, "Memnite");
            t.g.gain_life(P0, 1);
            next_main(t, P1);
            t.g.gain_life(P1, 3);
            aim(t, b);
            let j = arrives(t, n);
            tgt(t, &[a, b]);
            does(t, &[To(b, HAND)]);
            vanish(t, j);
            aim(t, a);
            comes(t, n);
            t.g.gain_life(P0, 1);
            does(t, &[To(a, FIELD)]);
        }),
        // "When this creature enters, return target creature or battle card from your graveyard
        // to your hand."
        ("Wildwood Escort", |t, n| {
            let [a, b, c, _] = bury(
                t,
                ["Watchwolf", "Memnite", "Invasion of Zendikar", "Sol Ring"],
            );
            t.graveyard(P1, "Memnite");
            aim(t, c);
            arrives(t, n);
            tgt(t, &[a, b, c]);
            does(t, &[To(c, HAND)]);
        }),
        // "When Neva enters, return target creature or enchantment card from your graveyard to
        // your hand."
        ("Neva, Stalked by Nightmares", |t, n| {
            let [a, b, c, _] = bury(t, ["Watchwolf", "Memnite", "Pacifism", "Sol Ring"]);
            t.graveyard(P1, "Memnite");
            aim(t, c);
            arrives(t, n);
            tgt(t, &[a, b, c]);
            does(t, &[To(c, HAND)]);
        }),
        // "When this enchantment enters, return target Equipment card from your graveyard to the
        // battlefield."
        ("Forge Anew", |t, n| {
            let [a, b, c, _, _] = bury(
                t,
                [
                    "Bonesplitter",
                    "Slab Hammer",
                    "Embercleave",
                    "Sol Ring",
                    "Pacifism",
                ],
            );
            t.graveyard(P1, "Bonesplitter");
            aim(t, b);
            arrives(t, n);
            tgt(t, &[a, b, c]);
            does(t, &[To(b, FIELD)]);
        }),
        // "When this creature enters, return target instant, sorcery, or creature card from a
        // graveyard to its owner's hand."
        ("Vampire Charmseeker", |t, n| {
            let [a, b, c, _] = bury(t, ["Terminate", "Memnite", "Divination", "Sol Ring"]);
            let [x, y] = ["Shock", "Watchwolf"].map(|c| t.graveyard(P1, c));
            t.graveyard(P1, "Pacifism");
            let v = {
                aim(t, x);
                arrives(t, n)
            };
            tgt(t, &[a, b, c, x, y]);
            does(t, &[To(x, Zone::Hand(P1))]);
            vanish(t, v);
            aim(t, c);
            comes(t, n);
            does(t, &[To(c, HAND)]);
        }),
        // "When this creature enters, return target instant, sorcery, or creature card from your
        // graveyard to your hand."
        ("Possessed Skaab", |t, n| {
            let [a, b, c, _, _] = bury(
                t,
                ["Terminate", "Memnite", "Divination", "Sol Ring", "Forest"],
            );
            t.graveyard(P1, "Shock");
            aim(t, c);
            arrives(t, n);
            tgt(t, &[a, b, c]);
            does(t, &[To(c, HAND)]);
        }),
        // "When Elena enters, return target non-Assassin historic card from your graveyard to
        // your hand."
        ("Elena, Turk Recruit", |t, n| {
            cr!("700.6");
            let [ring, kira, saga, _, _, _] = bury(
                t,
                [
                    "Sol Ring",
                    "Kira, Great Glass-Spinner",
                    "Niko Defies Destiny",
                    "Black Widow, Natasha Romanoff",
                    "Royal Assassin",
                    "Watchwolf",
                ],
            );
            t.graveyard(P1, "Sol Ring");
            aim(t, saga);
            arrives(t, n);
            tgt(t, &[ring, kira, saga]);
            does(t, &[To(saga, HAND)]);
        }),
        // "When this enchantment enters, return target nonland permanent card with mana value 3
        // or less from your graveyard to the battlefield."
        ("Primary Research", |t, n| {
            cr!("110.4a", "202.3e");
            let [a, b, c, d, _, _, _] = bury(
                t,
                [
                    "Watchwolf",
                    "Sol Ring",
                    "Centaur Courser",
                    "Voracious Hydra",
                    "Forest",
                    "Shock",
                    "Hill Giant",
                ],
            );
            t.graveyard(P1, "Sol Ring");
            ruling!(
                "Primary Research",
                "X is 0 for the purpose of determining its mana value."
            );
            aim(t, c);
            arrives(t, n);
            tgt(t, &[a, b, c, d]);
            does(t, &[To(c, FIELD)]);
        }),
        // "Multikicker {1}{W}. When this enchantment enters, return up to X target creature cards
        // from your graveyard to the battlefield, where X is the number of times this enchantment
        // was kicked."
        ("Marshal's Anthem", |t, n| {
            cr!("702.33c", "107.3i", "115.6", "400.7d");
            let [a, b, c, _] = bury(t, ["Watchwolf", "Memnite", "Hill Giant", "Sol Ring"]);
            t.graveyard(P1, "Memnite");
            let cost = ["Wastes", "Plains"];
            aims(t, &[a, b]);
            multikicked(t, n, &cost, 2);
            tgt_n(t, (0, 2), &[a, b, c]);
            does(t, &[To(a, FIELD), To(b, FIELD)]);
            for o in ["Savannah Lions", "Memnite", "Watchwolf"] {
                enters(t, P0, o, 0);
            }
            // Once, and no target; and not at all (whether or not it's then on the stack).
            aims(t, &[]);
            multikicked(t, n, &cost, 1);
            tgt_n(t, (0, 1), &[c]);
            does(t, &[]);
            ruling!(
                "Marshal's Anthem",
                "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it."
            );
            multikicked(t, n, &cost, 0);
            t.answer_targets(P0, &[obj(c)]);
            let s = Snap::of(t);
            t.resolve_all();
            t.clear_answers();
            s.now(t, &[]);
        }),
        // "When this creature enters, return up to X target Zombie cards from your graveyard to
        // the battlefield, where X is the number of opponents you have."
        ("Rot Hulk", |_, n| {
            cr!("102.3", "115.6");
            for players in [2, 3] {
                let t = &mut TestGame::new(players);
                let [a, b, c, _] = bury(
                    t,
                    [
                        "Warpath Ghoul",
                        "Those Who Serve",
                        "Diregraf Captain",
                        "Watchwolf",
                    ],
                );
                t.graveyard(P1, "Warpath Ghoul");
                let k = players as u32 - 1;
                let pick = &[a, b][..k as usize];
                aims(t, pick);
                let h = arrives(t, n);
                tgt_n(t, (0, k), &[a, b, c]);
                does(t, &pick.iter().map(|x| To(*x, FIELD)).collect::<Vec<_>>());
                vanish(t, h);
                aims(t, &[]);
                comes(t, n);
                does(t, &[]);
            }
        }),
        // "When this creature enters, you may return target card with awaken from your graveyard
        // to your hand."
        ("Halimar Tidecaller", |t, n| {
            cr!("603.5", "702.113a");
            let [a, b, _, _] = bury(t, ["Ondu Rising", "Roil Spout", "Shock", "Sol Ring"]);
            t.graveyard(P1, "Ondu Rising");
            may_return(t, n, &[a, b], HAND);
        }),
        // "When this creature enters, you may return target creature card with infect from your
        // graveyard to your hand."
        ("Corpse Cur", |t, n| {
            cr!("603.5", "702.90a");
            let [a, b, _, _] = bury(
                t,
                [
                    "Plague Stinger",
                    "Core Prowler",
                    "Tainted Strike",
                    "Watchwolf",
                ],
            );
            t.graveyard(P1, "Plague Stinger");
            may_return(t, n, &[a, b], HAND);
        }),
        // "When this creature enters, you may return target creature card with mana value 3 or
        // less from your graveyard to your hand."
        ("Midnight Scavengers", |t, n| {
            cr!("603.5", "202.3e");
            let [a, b, c, d, _, _] = bury(
                t,
                [
                    "Watchwolf",
                    "Memnite",
                    "Voracious Hydra",
                    "Centaur Courser",
                    "Hill Giant",
                    "Sol Ring",
                ],
            );
            t.graveyard(P1, "Memnite");
            ruling!("Midnight Scavengers", "X is considered to be 0.");
            may_return(t, n, &[a, b, c, d], HAND);
        }),
        // "When this creature enters, you may return target instant or sorcery card with a
        // cycling ability from your graveyard to your hand."
        ("Spellpyre Phoenix", |t, n| {
            cr!("603.5", "702.29e");
            let [a, b, c, _, _] = bury(
                t,
                [
                    "Renewed Faith",
                    "Pest Control",
                    "Migratory Route",
                    "Shock",
                    "Wasteland Scorpion",
                ],
            );
            t.graveyard(P1, "Renewed Faith");
            may_return(t, n, &[a, b, c], HAND);
        }),
        // "When this creature enters, you may return target Vampire or Wizard creature card from
        // your graveyard to the battlefield."
        ("Bloodline Necromancer", |t, n| {
            cr!("603.5");
            let [a, b, c, _, _] = bury(
                t,
                [
                    "Highborn Vampire",
                    "Fugitive Wizard",
                    "Reflector Mage",
                    "Crib Swap",
                    "Grizzly Bears",
                ],
            );
            t.graveyard(P1, "Highborn Vampire");
            may_return(t, n, &[a, b, c], FIELD);
        }),
    ]);
}

/// `n` enters and P0 may return one of `all`, the only legal targets, to `to`: they decline to
/// return the last, then return the last and the first.
#[track_caller]
fn may_return(t: &mut TestGame, n: &str, all: &[ObjectId], to: Zone) {
    let last = *all.last().unwrap();
    for (i, (c, yes)) in [(last, false), (last, true), (all[0], true)]
        .into_iter()
        .enumerate()
    {
        aim(t, c);
        let s = arrives(t, n);
        if i < 2 {
            tgt(t, all);
        }
        t.answer_yes(P0, yes);
        if yes {
            does(t, &[Asks(P0), To(c, to)]);
        } else {
            does(t, &[Asks(P0)]);
        }
        vanish(t, s);
    }
}

#[test]
fn it_enters_and_permanents_are_returned() {
    cr!("603.6a", "603.3d", "115.1d", "110.4a");
    cases(&[
        // "When this creature enters, return all other nonland permanents to their owners'
        // hands."
        ("Kederekt Leviathan", |t, n| {
            cr!("111.7");
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            let ring = t.battlefield(P0, "Sol Ring");
            tap(t, ring);
            let wolf = t.battlefield(P1, "Watchwolf");
            let token = one_token(t, P1);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Barren Moor");
            t.graveyard(P1, "Memnite");
            arrives(t, n);
            does(
                t,
                &[
                    To(bears, HAND),
                    To(ring, HAND),
                    To(wolf, Zone::Hand(P1)),
                    To(token, Zone::Nowhere),
                ],
            );
            assert!(!t.g.is_live(token));
        }),
        // "When this creature enters, return up to one other target creature you control to its
        // owner's hand."
        ("Flock Impostor", |t, n| {
            cr!("115.6");
            let bears = t.battlefield(P1, "Grizzly Bears");
            give(t, bears, P0);
            let wolf = t.battlefield(P0, "Watchwolf");
            tap(t, wolf);
            let token = one_token(t, P0);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Memnite");
            up_to(
                t,
                n,
                1,
                &[bears, wolf, token],
                &[bears],
                &[To(bears, Zone::Hand(P1))],
            );
        }),
        // "When this creature enters, return up to one other target nonland permanent you control
        // to its owner's hand. If it was a token, draw a card."
        ("Sunpearl Kirin", |t, n| {
            cr!("115.6", "608.2h", "111.7");
            let bears = t.battlefield(P1, "Grizzly Bears");
            give(t, bears, P0);
            let ring = t.battlefield(P0, "Sol Ring");
            tap(t, ring);
            let token = one_token(t, P0);
            let land = t.battlefield(P0, "Forest");
            tap(t, land);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Memnite");
            up_to(
                t,
                n,
                1,
                &[bears, ring, token],
                &[bears],
                &[To(bears, Zone::Hand(P1))],
            );
            up_to(
                t,
                n,
                1,
                &[ring, token],
                &[token],
                &[To(token, Zone::Nowhere), Draws(P0, 1)],
            );
        }),
        // "When this creature enters, return up to two other target artifacts and/or creatures to
        // their owners' hands."
        ("Repulsor Bots", |t, n| {
            cr!("115.6");
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P1);
            let ring = t.battlefield(P1, "Sol Ring");
            tap(t, ring);
            let wolf = t.battlefield(P0, "Watchwolf");
            let token = one_token(t, P1);
            t.battlefield(P1, "Glorious Anthem");
            t.battlefield(P0, "Forest");
            let split = t.battlefield(P0, "Bonesplitter");
            let want = [To(bears, HAND), To(ring, Zone::Hand(P1))];
            up_to(
                t,
                n,
                2,
                &[bears, ring, wolf, token, split],
                &[bears, ring],
                &want,
            );
        }),
        // "When this creature enters, you may return another target historic permanent you control
        // to its owner's hand."
        ("Guardians of Koilos", |t, n| {
            cr!("700.6", "603.5");
            let ring = t.battlefield(P1, "Sol Ring");
            give(t, ring, P0);
            let myr = t.battlefield(P0, "Shimmer Myr");
            tap(t, myr);
            let kira = t.battlefield(P0, "Isamaru, Hound of Konda");
            let saga = t.battlefield(P0, "Niko Defies Destiny");
            let gold = predef(t, P0, "Treasure");
            t.battlefield(P0, "Watchwolf");
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Sol Ring");
            ruling!(
                "Guardians of Koilos",
                "if it has the legendary supertype, the artifact card type, or the Saga subtype."
            );
            may_bounce(t, n, &[myr, kira, saga, gold, ring], Zone::Hand(P1));
        }),
        // "When this creature enters, you may return target creature an opponent controls to its
        // owner's hand."
        ("Riddlemaster Sphinx", |_, n| {
            cr!("603.5", "102.3");
            let t = &mut TestGame::new(3);
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P2);
            let wolf = t.battlefield(P1, "Watchwolf");
            tap(t, wolf);
            let token = one_token(t, P1);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Sol Ring");
            may_bounce(t, n, &[wolf, token, bears], HAND);
        }),
        // "When this creature enters, you may return target tapped creature an opponent controls
        // to its owner's hand."
        ("Harbinger of the Tides", |_, n| {
            cr!("603.5", "102.3");
            let t = &mut TestGame::new(3);
            let bears = t.battlefield(P0, "Grizzly Bears");
            give(t, bears, P2);
            let wolf = t.battlefield(P1, "Watchwolf");
            let token = one_token(t, P1);
            let mine = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            t.battlefield(P1, "Memnite");
            jump(t, P1);
            for x in [bears, wolf, token, mine, ring] {
                tap(t, x);
            }
            may_bounce(t, n, &[wolf, token, bears], HAND);
        }),
    ]);
}

/// `n` enters, with up to `max` targets among `all`: none is chosen, and then `pick`, and
/// `want` happens.
#[track_caller]
fn up_to(t: &mut TestGame, n: &str, max: u32, all: &[ObjectId], pick: &[ObjectId], want: &[Ch]) {
    for (pick, want) in [(&[][..], &[][..]), (pick, want)] {
        aims(t, pick);
        let s = arrives(t, n);
        tgt_n(t, (0, max), all);
        does(t, want);
        vanish(t, s);
    }
}

/// `n` enters and P0 may return one of `all`, the only legal targets: they decline to return
/// the last, and then return it to `to`.
#[track_caller]
fn may_bounce(t: &mut TestGame, n: &str, all: &[ObjectId], to: Zone) {
    let last = *all.last().unwrap();
    for yes in [false, true] {
        aim(t, last);
        let s = arrives(t, n);
        tgt(t, all);
        t.answer_yes(P0, yes);
        if yes {
            does(t, &[Asks(P0), To(last, to)]);
        } else {
            does(t, &[Asks(P0)]);
        }
        vanish(t, s);
    }
}

#[test]
fn it_exploits_is_turned_face_up_or_leaves() {
    cr!("603.2");
    cases(&[
        // "When this creature exploits a creature, return target instant or sorcery card from
        // your graveyard to your hand."
        ("Repository Skaab", |t, n| {
            cr!("702.110a", "702.110b", "603.3d");
            let [_, a, b] = bury(t, ["Sol Ring", "Terminate", "Divination"]);
            t.graveyard(P1, "Shock");
            let bears = t.battlefield(P0, "Grizzly Bears");
            // Exploit: declined.
            let s = arrives(t, n);
            take(t, P0, &[]);
            does(t, &[]);
            picked_from(t, P0, (0, 1), &[bears, s]);
            // Another creature exploits a creature; this one is sacrificed otherwise.
            let other = t.enter(P0, "Fell Stinger");
            stacked(t, 1, "exploit");
            let m = t.battlefield(P0, "Memnite");
            take(t, P0, &[m]);
            t.answer_targets(P0, &[pl(P0)]);
            t.resolve();
            stacked(t, 1, "the Stinger's own ability");
            clear_stack(t);
            t.clear_answers();
            t.g.sacrifice(s, P0);
            stacked(t, 0, "it was sacrificed");
            vanish(t, other);
            let s = comes(t, n);
            take(t, P0, &[bears]);
            aim(t, b);
            top_with(t, &[To(bears, GRAVE)], 1);
            tgt(t, &[a, b]);
            does(t, &[To(b, HAND)]);
            assert!(t.on_battlefield(s));
        }),
        // "When this Aura is put into your graveyard from the battlefield, return it to your
        // hand."
        ("Unquenchable Fury", |t, n| {
            cr!("303.4c", "603.6c");
            let giant = t.battlefield(P1, "Hill Giant");
            let on = |t: &mut TestGame, p: PlayerId, n: &str| {
                let f = t.battlefield(p, n);
                t.g.attach(f, obj(giant));
                f
            };
            next_main(t, P1);
            // Another Aura of P0's, and this one from the hand; one an opponent controls.
            let f = on(t, P0, n);
            let other = on(t, P0, "Pacifism");
            dying(t, other, 0);
            let c = t.hand(P0, n);
            goes(t, c, GRAVE, 0);
            let stolen = on(t, P1, n);
            give(t, stolen, P0);
            dying(t, stolen, 0);
            t.g.destroy(giant, None);
            stacked(t, 1, "it was put into the graveyard");
            does(t, &[To(f, HAND)]);
        }),
        // "When this creature is turned face up, return all Zombie cards from all graveyards to
        // their owners' hands."
        ("Infernal Caretaker", |t, n| {
            cr!("702.37e", "708.8", "708.7");
            let [a, b, _] = bury(t, ["Diregraf Captain", "Rot Hulk", "Watchwolf"]);
            let x = t.graveyard(P1, "Warpath Ghoul");
            t.graveyard(P1, "Memnite");
            t.battlefield(P1, "Warpath Ghoul");
            let c = face_down(t, n, K::Morph);
            ruling!(
                "Infernal Caretaker",
                "It will not trigger on being revealed or on leaving the battlefield."
            );
            let d = face_down(t, n, K::Morph);
            t.g.destroy(d, None);
            stacked(t, 0, "it left the battlefield");
            enters(t, P0, n, 0);
            turn_up(t, c, &["Swamp", "Wastes", "Wastes", "Wastes"], 1);
            does(t, &[To(a, HAND), To(b, HAND), To(x, Zone::Hand(P1))]);
        }),
        // "When this creature is turned face up, return target noncreature, nonland card from
        // your graveyard to your hand."
        ("Monastery Loremaster", |t, n| {
            cr!("702.37e", "708.8", "603.3d");
            let [a, b, c, _, _] = bury(
                t,
                ["Terminate", "Sol Ring", "Pacifism", "Memnite", "Forest"],
            );
            t.graveyard(P1, "Shock");
            let m = face_down(t, n, K::Morph);
            enters(t, P0, n, 0);
            aim(t, c);
            turn_up(
                t,
                m,
                &["Island", "Wastes", "Wastes", "Wastes", "Wastes", "Wastes"],
                1,
            );
            tgt(t, &[a, b, c]);
            does(t, &[To(c, HAND)]);
        }),
        // "When this creature leaves the battlefield, return target creature card with power 1 or
        // less from your graveyard to the battlefield."
        ("Vesperlark", |t, n| {
            cr!("603.6c", "603.10a", "603.3d");
            let [a, b, c, _, _] = bury(
                t,
                [
                    "Memnite",
                    "Baleful Strix",
                    "Wall of Wood",
                    "Watchwolf",
                    "Sol Ring",
                ],
            );
            t.graveyard(P1, "Memnite");
            next_main(t, P1);
            let v = t.battlefield(P0, n);
            for o in ["Watchwolf", "Savannah Lions", "Memnite"] {
                let o = t.battlefield(P0, o);
                goes(t, o, HAND, 0);
            }
            aim(t, c);
            departs(t, v, HAND);
            tgt(t, &[a, b, c]);
            does(t, &[To(c, FIELD)]);
            // It dies; its own power is 2.
            let v = t.battlefield(P0, n);
            aim(t, a);
            falls(t, v);
            tgt(t, &[a, b]);
            does(t, &[To(a, FIELD)]);
        }),
    ]);
}
