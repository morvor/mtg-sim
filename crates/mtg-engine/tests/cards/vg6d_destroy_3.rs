//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger when a permanent is
//! turned face up, leaves, is dealt damage, attacks, blocks or deals combat damage, or when a
//! spell is cast, and destroy something, each alone keeping a round-trip card from being
//! verified. Each case counts what triggers for the event and its near misses, checks exactly
//! which targets were offered, and lists everything that changes in the game as the ability
//! resolves (`vg6d_common::res`).

use super::vg6d_common::*;

#[test]
fn turned_face_up_or_leaves_or_is_dealt_damage_and_destroys() {
    cr!("603.2", "603.3d", "701.8a");
    cases(&[
        // "Morph {1}{G}. When this creature is turned face up, destroy target artifact or
        // enchantment."
        ("Nantuko Vigilante", |t, n| {
            cr!("702.37e");
            ruling!("Nantuko Vigilante", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            only_when_turned_up(n);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let f = face_down(t, n, K::Morph, 0);
            aim(t, b.seal);
            turn_up(t, P0, f, &["Wastes", "Forest"], 1);
            offered(t, &objs(&[a.ring, a.seal, b.ring, b.seal]));
            may_regenerate(t, b.seal);
            res(t, &["Seal of Cleansing@1 -> G1"]);
        }),
        // "Morph {1}{W}. When this creature is turned face up, destroy target enchantment."
        ("Daru Sanctifier", |t, n| {
            cr!("702.37e");
            ruling!("Daru Sanctifier", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            only_when_turned_up(n);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let f = face_down(t, n, K::Morph, 0);
            aim(t, b.seal);
            turn_up(t, P0, f, &["Wastes", "Plains"], 1);
            offered(t, &objs(&[a.seal, b.seal]));
            may_regenerate(t, b.seal);
            res(t, &["Seal of Cleansing@1 -> G1"]);
        }),
        // "Morph {4}{R}. When this creature is turned face up, destroy target land."
        ("Shaleskin Plower", |t, n| {
            cr!("702.37e");
            ruling!("Shaleskin Plower", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            only_when_turned_up(n);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            tap(t, a.land);
            tap(t, a.ring);
            let mine = t.lands(P0, "Wastes", 3);
            let f = t.hand(P0, n);
            cast_card_as(t, P0, f, CastMethod::FaceDown(K::Morph), &[], 0);
            t.resolve();
            let f = t.g.current(f);
            let mount = t.lands(P0, "Mountain", 5);
            aim(t, b.land);
            special_n(t, P0, SpecialAction::TurnFaceUp { obj: f }, 1);
            assert!(mount.iter().all(|m| tapped(t, *m)), "{{4}}{{R}}");
            let of = [vec![a.land, b.land], mine, mount].concat();
            offered(t, &objs(&of));
            may_regenerate(t, b.land);
            res(t, &["Forest@1 -> G1"]);
        }),
        // "Morph {3}{B}{B}. When this creature is turned face up, destroy target nonblack
        // creature. It can't be regenerated."
        ("Skinthinner", |t, n| {
            cr!("702.37e", "701.19c");
            ruling!("Skinthinner", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            only_when_turned_up(n);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            t.battlefield(P1, "Bog Imp");
            shield(t, b.bear);
            let f = face_down(t, n, K::Morph, 0);
            aim(t, b.bear);
            turn_up(
                t,
                P0,
                f,
                &["Wastes", "Wastes", "Wastes", "Swamp", "Swamp"],
                1,
            );
            offered(t, &objs(&[a.bear, b.bear]));
            res(t, &["Grizzly Bears@1 -> G1"]);
        }),
        // "Enchant creature. When this Aura leaves the battlefield, destroy enchanted creature.
        // That creature can't be regenerated."
        ("Parallax Dementia", |t, n| {
            cr!("603.10a", "701.19c", "702.32a");
            let (g, w) = (
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P1, "Craw Wurm"),
            );
            shield(t, g);
            let (e, x) = (t.battlefield(P0, n), t.battlefield(P0, n));
            let holy = t.battlefield(P0, "Holy Strength");
            attach(t, e, g);
            attach(t, holy, g);
            attach(t, x, w);
            dying(t, holy, 0);
            for z in [Zone::Exile, Zone::Hand(P0), Zone::Graveyard(P0)] {
                let f = &mut fork(t);
                f.g.move_object(e, z, MoveCause::Effect, None);
                stacked(f, 1, "it left the battlefield");
                res(f, &["Hill Giant@1 -> G1"]);
            }
            // The Wurm dies first: its Aura leaves too, and there's nothing to destroy.
            t.g.destroy(w, None);
            stacked(t, 1, "it left with the Wurm");
            res(t, &[]);
            // Fading: with no counter to remove it's sacrificed, and the Giant is destroyed.
            enters(t, P1, "Memnite", 0);
            one_at(t, P0, Step::Upkeep);
            assert_eq!(t.zone(e), Zone::Graveyard(P0));
            assert_eq!(t.zone(g), Zone::Graveyard(P1));
        }),
        // "When this creature leaves the battlefield, destroy target white creature. It can't be
        // regenerated."
        ("Phyrexian Bloodstock", |t, n| {
            cr!("603.10a", "701.19c");
            zoo(t, P0);
            let b = zoo(t, P1);
            let (o, l) = (
                t.battlefield(P0, "Watchwolf"),
                t.battlefield(P1, "Savannah Lions"),
            );
            shield(t, l);
            let c = enters(t, P0, n, 0);
            // (Of an earlier turn and of this one.)
            for x in [b.bear, t.battlefield(P0, "Memnite")] {
                vanish(t, x);
                stacked(t, 0, "another creature left");
            }
            for z in [Zone::Exile, Zone::Hand(P0), Zone::Graveyard(P0)] {
                let f = &mut fork(t);
                aim(f, l);
                f.g.move_object(c, z, MoveCause::Effect, None);
                stacked(f, 1, "it left the battlefield");
                offered(f, &objs(&[o, l]));
                res(f, &["Savannah Lions@1 -> G1"]);
            }
        }),
        // "Whenever a creature is dealt damage, destroy it. It can't be regenerated."
        ("Death Pits of Rath", |t, n| {
            cr!("120.3e", "701.19c");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let (d, w) = (
                t.battlefield(P0, "Mahamoti Djinn"),
                t.battlefield(P1, "Craw Wurm"),
            );
            t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, n);
            pings_n(t, a.ring, pl(P1), 0);
            pings_n(t, a.ring, obj(b.jace), 0);
            for x in [d, w] {
                shield(t, x);
                t.g.deal_damage(a.ring, obj(x), 1, false);
                stacked(t, 1, "a creature was dealt damage");
                let who = whose(t, x).0;
                res(t, &[&format!("{}@{who} -> G{who}", t.obj(x).chars.name)]);
            }
            // A token, which 1 damage destroys before the ability resolves.
            let k = token(t, P1);
            t.g.deal_damage(a.ring, obj(k), 1, false);
            stacked(t, 1, "a token was dealt damage");
            assert!(!t.on_battlefield(k));
            res(t, &[]);
            // Combat damage: both creatures.
            let g = t.battlefield(P1, "Hill Giant");
            let k = t.battlefield(P0, "Kami of Old Stone");
            attack_n(t, &[k], 0);
            block_n(t, &[(g, k)], 0);
            t.advance_to(P0, Step::CombatDamage);
            stacked(t, 2, "two creatures were dealt damage");
            res(t, &["Hill Giant@1 -> G1", "Kami of Old Stone@0 -> G0"]);
        }),
    ]);
}

#[test]
fn a_permanent_enters_or_a_land_is_tapped_and_something_is_destroyed() {
    cr!("603.2", "701.8a");
    cases(&[
        // "Whenever a creature you control enters, you may destroy target artifact or
        // enchantment."
        ("Aura Shards", |t, n| {
            cr!("603.3d", "603.5");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let e = t.battlefield(P0, n);
            enters(t, P1, "Hill Giant", 0);
            enters(t, P0, "Sol Ring", 0);
            jump(t, P1);
            aim(t, b.ring);
            enters_n(t, "Hill Giant", 1);
            let of = [a.ring, a.seal, b.ring, b.seal, e];
            let mut of = objs(&of);
            of.push(obj(t.named_on_battlefield("Sol Ring")[2]));
            offered(t, &of);
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            if_so_may_regenerate(t, b.ring);
            res_may(t, true, &["Sol Ring@1 -> G1"]);
            aim(t, b.seal);
            enters_n(t, "Memnite", 1);
            res_may(t, true, &["Seal of Cleansing@1 -> G1"]);
            // Tokens, one ability for each.
            cast_resolve_n(t, "Raise the Alarm", 2);
        }),
        // "Whenever a Djinn or Efreet enters, destroy it. It can't be regenerated."
        ("Suleiman's Legacy", |t, n| {
            cr!("701.19c");
            ruling!(
                "Suleiman's Legacy",
                "Does nothing to Djinns or Efreets that phase in while it is on the battlefield."
            );
            t.battlefield(P0, n);
            let old = t.battlefield(P1, "Mahamoti Djinn");
            enters(t, P1, "Hill Giant", 0);
            enters(t, P0, "Sol Ring", 0);
            // (A Firdoch Core has every creature type, and isn't a creature.)
            for (p, c) in [
                (P1, "Mahamoti Djinn"),
                (P0, "Mahamoti Djinn"),
                (P0, "Serendib Efreet"),
                (P1, "Serendib Efreet"),
                (P1, "Firdoch Core"),
            ] {
                let x = t.enter(p, c);
                stacked(t, 1, "a Djinn or Efreet entered");
                if t.obj(x).is_creature() {
                    shield_now(t, x);
                }
                res(t, &[&format!("{c}@{0} -> G{0}", p.0)]);
            }
            // A token, and a Djinn of P1's under P0's control.
            for c in ["Mahamoti Djinn", "Serendib Efreet"] {
                copy_token(t, P0, c);
                stacked(t, 1, "a token entered");
                res(t, &[&format!("{c}@0 -> gone")]);
            }
            enters_from(t, P1, "Serendib Efreet");
            stacked(t, 1, "P1's Efreet entered under P0's control");
            res(t, &["Serendib Efreet@0 -> G1"]);
            mtg_engine::keyword_impls::phase_out(&mut t.g, vec![old]);
            mtg_engine::keyword_impls::phase_in(&mut t.g, old);
            t.g.flush_events();
            stacked(t, 0, "one phased in");
            assert!(t.on_battlefield(old));
        }),
        // "Whenever a player taps a land for mana, if it's not that player's turn, destroy that
        // land."
        ("Price of Glory", |t, n| {
            cr!("603.4", "106.12a");
            t.battlefield(P0, n);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let m = t.battlefield(P1, "Mishra's Factory");
            let (l, k) = (t.battlefield(P1, "Island"), t.battlefield(P0, "Island"));
            // P0 controls P1's Island.
            let stolen = t.battlefield(P1, "Swamp");
            give(t, stolen, P0);
            let taps = |t: &mut TestGame, p: PlayerId, l: ObjectId, n: usize| {
                t.g.turn.priority = Some(p);
                t.activate(p, l, 0, &[]).expect("it's tapped for mana");
                assert!(tapped(t, l));
                stacked(t, n, "it was tapped for mana");
            };
            // In P0's turn: not P0's land, not an artifact, not a land tapped otherwise.
            taps(t, P0, k, 0);
            untap(t, b.ring);
            taps(t, P1, b.ring, 0);
            tap(t, l);
            stacked(t, 0, "it wasn't for mana");
            untap(t, l);
            taps(t, P1, m, 1);
            may_regenerate(t, m);
            let mut f = fork(t);
            res_here(t, &["Mishra's Factory@1 -> G1"]);
            // It's P1's turn as it resolves.
            f.g.turn.active = P1;
            res(&mut f, &[]);
            // A token.
            let k = copy_token(t, P1, "Mishra's Factory");
            taps(t, P1, k, 1);
            res_here(t, &["Mishra's Factory@1 -> gone"]);
            // In P1's turn.
            jump(t, P1);
            taps(t, P1, l, 0);
            taps(t, P0, stolen, 1);
            res(t, &["Swamp@0 -> G1"]);
            taps(t, P0, a.land, 1);
            res(t, &["Forest@0 -> G0"]);
        }),
        // "Whenever another Scarecrow you control enters, destroy target permanent."
        ("Reaper King", |t, n| {
            cr!("603.3d", "115.1d");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let k = enters(t, P0, n, 0);
            enters(t, P1, "Scuttlemutt", 0);
            enters(t, P0, "Hill Giant", 0);
            let others = [
                t.named_on_battlefield("Scuttlemutt")[0],
                t.named_on_battlefield("Hill Giant")[0],
            ];
            aim(t, b.land);
            let s = enters_n(t, "Scuttlemutt", 1);
            let of = |z: &Zoo| vec![z.bear, z.ring, z.seal, z.land, z.jace];
            offered(
                t,
                &objs(&[of(&a), of(&b), vec![k, s], others.to_vec()].concat()),
            );
            res(t, &["Forest@1 -> G1"]);
            jump(t, P1);
            aim(t, b.bear);
            enters_n(t, "Scarecrone", 1);
            may_regenerate(t, b.bear);
            res(t, &["Grizzly Bears@1 -> G1"]);
            // A blue one, which isn't an artifact.
            aim(t, a.seal);
            enters_n(t, "Straw Soldiers", 1);
            res(t, &["Seal of Cleansing@0 -> G0"]);
        }),
        // "Whenever this creature or another Cat you control enters, you may destroy target
        // artifact or enchantment."
        ("Qasali Slingers", |t, n| {
            cr!("603.3d", "603.6a");
            ruling!("Qasali Slingers", "If Qasali Slingers enters the battlefield at the same time as other Cats you control, its ability will trigger for each of those Cats.");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            aim(t, b.ring);
            enters_n(t, n, 1);
            offered(t, &objs(&[a.ring, a.seal, b.ring, b.seal]));
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            if_so_may_regenerate(t, b.ring);
            res_may(t, true, &["Sol Ring@1 -> G1"]);
            enters(t, P1, "Savannah Lions", 0);
            enters(t, P0, "Hill Giant", 0);
            jump(t, P1);
            aim(t, b.seal);
            enters_n(t, "Savannah Lions", 1);
            res_may(t, true, &["Seal of Cleansing@1 -> G1"]);
            let t = &mut TestGame::new(2);
            zoo(t, P1);
            together(t, &[n, "Savannah Lions", "Leonin Skyhunter", "Memnite"], 3);
        }),
        // "Whenever this creature mutates, destroy target creature or planeswalker an opponent
        // controls."
        ("Dirge Bat", |_, n| {
            cr!("702.140c", "702.140d");
            for top in [true, false] {
                let t = &mut TestGame::new(2);
                let c = enters(t, P0, n, 0);
                vanish(t, c);
                let (a, b) = (zoo(t, P0), zoo(t, P1));
                aim(t, b.jace);
                mutates_n(t, n, "Swamp", 6, a.bear, top, 1);
                offered(t, &objs(&[b.bear, b.jace]));
                res(t, &["Jace Beleren@1 -> G1"]);
                // The merged creature mutates again: with the Heron's own ability.
                aim(t, b.bear);
                mutates_n(t, "Dreamtail Heron", "Island", 4, a.bear, false, 2);
                may_regenerate(t, b.bear);
                res(t, &["Grizzly Bears@1 -> G1", "Filler@L0 -> H0"]);
                // Another creature mutates.
                let l = t.battlefield(P0, "Savannah Lions");
                mutates_n(t, "Dreamtail Heron", "Island", 4, l, true, 1);
                res(t, &["Filler@L0 -> H0"]);
            }
        }),
    ]);
}

#[test]
fn attacking_or_blocking_destroys() {
    cr!("603.2", "701.8a");
    cases(&[
        // "Whenever equipped creature attacks the monarch, destroy target tapped nonland
        // permanent that player controls."
        ("The Spear of Bashenga", |_, n| {
            cr!("508.3a", "726.1", "726.2");
            let t = &mut TestGame::new(3);
            let e = t.battlefield(P0, n);
            let (g, o) = (
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P0, "Hill Giant"),
            );
            attach(t, e, g);
            let z = [zoo(t, P0), zoo(t, P1), zoo(t, P2)];
            // Nobody is the monarch.
            attack_as(t, &[(g, pl(P1))], 0);
            fresh(t);
            for x in &z {
                for i in [x.bear, x.ring, x.land, x.jace] {
                    tap(t, i);
                }
            }
            mtg_engine::designations::become_monarch(&mut t.g, P1);
            attack_as(t, &[(o, pl(P1)), (g, pl(P2))], 0);
            fresh(t);
            for x in &z {
                for i in [x.bear, x.ring, x.land, x.jace] {
                    tap(t, i);
                }
            }
            // (The other Giant's damage made P0 the monarch.)
            mtg_engine::designations::become_monarch(&mut t.g, P1);
            attack_as(t, &[(g, obj(z[1].jace))], 0);
            end_combat(t);
            jump(t, P0);
            for x in &z {
                for i in [x.bear, x.ring, x.land] {
                    tap(t, i);
                }
            }
            aim(t, z[1].ring);
            attack_as(t, &[(g, pl(P1))], 1);
            offered(t, &objs(&[z[1].bear, z[1].ring]));
            res(t, &["Sol Ring@1 -> G1"]);
            end_combat(t);
            jump(t, P0);
            mtg_engine::designations::become_monarch(&mut t.g, P1);
            aim(t, z[1].bear);
            attack_as(t, &[(g, pl(P1))], 1);
            may_regenerate(t, z[1].bear);
            res(t, &["Grizzly Bears@1 -> G1"]);
            end_combat(t);
            // P1 attacks P0, the monarch, with the equipped creature: P0's ability, and one of
            // P0's own tapped permanents.
            give(t, g, P1);
            mtg_engine::designations::become_monarch(&mut t.g, P0);
            for i in [e, z[0].ring, z[0].land] {
                tap(t, i);
            }
            for i in [z[0].bear, z[0].jace] {
                untap(t, i);
            }
            next_main(t, P1);
            aim(t, e);
            attack_as(t, &[(g, pl(P0))], 1);
            offered(t, &objs(&[e, z[0].ring]));
            // (The Spear gives +2/+2 and vigilance.)
            let giant = ["Hill Giant@1 3/3", "Hill Giant@1 -vigilance"];
            res_here(
                t,
                &[&giant[..], &["The Spear of Bashenga@0 -> G0"]].concat(),
            );
        }),
        // "Whenever equipped creature attacks, destroy target creature an opponent controls."
        ("Ultima Weapon", |_, n| {
            cr!("508.3a");
            let t = &mut TestGame::new(3);
            let e = t.battlefield(P0, n);
            let (g, o) = (
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P0, "Hill Giant"),
            );
            attach(t, e, g);
            zoo(t, P0);
            let (b, c) = (zoo(t, P1), zoo(t, P2));
            attack_n(t, &[o], 0);
            fresh(t);
            aim(t, c.bear);
            attack_n(t, &[g], 1);
            offered(t, &objs(&[b.bear, c.bear]));
            may_regenerate(t, c.bear);
            res(t, &["Grizzly Bears@2 -> G2"]);
            // P1 attacks with the equipped creature: P0's ability all the same.
            give(t, g, P1);
            next_main(t, P1);
            aim(t, b.bear);
            attack_as(t, &[(g, pl(P2))], 1);
            offered(t, &objs(&[b.bear, g]));
            res(t, &["Grizzly Bears@1 -> G1"]);
        }),
        // "Whenever this creature attacks and isn't blocked, you may destroy target artifact
        // defending player controls. If you do, this creature assigns no combat damage this
        // turn."
        ("Floral Spuzzem", |_, n| {
            cr!("508.5", "509.3g", "510.1a");
            ruling!("Floral Spuzzem", "It will trigger even if that creature was put onto the battlefield attacking rather than having been declared as an attacker in the declare attackers step.");
            let t = &mut TestGame::new(3);
            zoo(t, P0);
            let (b, c) = (zoo(t, P1), zoo(t, P2));
            let ring = t.battlefield(P2, "Leonin Scimitar");
            let s = t.battlefield(P0, n);
            let o = t.battlefield(P0, "Hill Giant");
            // It's blocked, and another creature isn't.
            attack_as(t, &[(s, pl(P1)), (o, pl(P1))], 0);
            block_n(t, &[(b.bear, s)], 0);
            vanish(t, b.bear);
            fresh(t);
            set_life(t, P1, 20);
            unblocked_though_not_declared(t, n, o, P2);
            for yes in [false, true] {
                let t = &mut fork(t);
                attack_as(t, &[(s, pl(P2)), (o, pl(P2))], 0);
                aim(t, ring);
                t.advance_to(P0, Step::DeclareBlockers);
                stacked(t, 1, "it wasn't blocked");
                offered(t, &objs(&[c.ring, ring]));
                if_so_may_regenerate(t, ring);
                if !yes {
                    res_may(t, false, &[]);
                    end_combat(t);
                    assert_eq!(lives(t), [20, 20, 15], "2 and 3");
                    continue;
                }
                let mut f = fork(t);
                res_may(t, true, &["Leonin Scimitar@2 -> G2"]);
                end_combat(t);
                assert_eq!(lives(t), [20, 20, 17], "only the Giant's");
                idle_this_turn(t, s);
                // Another combat of this turn.
                untap(t, s);
                jump(t, P0);
                attack_as(t, &[(s, pl(P1))], 0);
                aim(t, b.ring);
                t.advance_to(P0, Step::DeclareBlockers);
                stacked(t, 1, "it wasn't blocked");
                res_may(t, false, &[]);
                end_combat(t);
                assert_eq!(lives(t), [20, 20, 17], "none this turn");
                // The next turn.
                fresh(t);
                attack_as(t, &[(s, pl(P1))], 0);
                t.advance_to(P0, Step::DeclareBlockers);
                stacked(t, 1, "it wasn't blocked");
                res_may(t, false, &[]);
                end_combat(t);
                assert_eq!(lives(t), [20, 18, 17]);
                // The target is gone: it assigns its damage.
                vanish(&mut f, ring);
                res(&mut f, &[]);
                end_combat(&mut f);
                assert_eq!(lives(&f), [20, 20, 15]);
            }
        }),
        // "Whenever this creature attacks and isn't blocked, you may pay {R}. If you do, destroy
        // target artifact defending player controls and this creature assigns no combat damage
        // this turn."
        ("Goblin Vandal", |_, n| {
            cr!("508.5", "509.3g", "510.1a", "603.3c");
            ruling!("Goblin Vandal", "If the defending player controls no artifacts that you can target, the ability doesn’t go on the stack and you can’t pay {R}.");
            ruling!("Goblin Vandal", "It will trigger even if that creature was put onto the battlefield attacking rather than having been declared as an attacker in the declare attackers step.");
            let t = &mut TestGame::new(3);
            zoo(t, P0);
            let (b, c) = (zoo(t, P1), zoo(t, P2));
            let s = t.battlefield(P0, n);
            let o = t.battlefield(P0, "Hill Giant");
            let m2 = t.battlefield(P2, "Leonin Scimitar");
            let m = t.battlefield(P0, "Mountain");
            t.battlefield(P0, "Mountain");
            attack_as(t, &[(s, pl(P1)), (o, pl(P1))], 0);
            block_n(t, &[(b.bear, s)], 0);
            vanish(t, b.bear);
            fresh(t);
            set_life(t, P1, 20);
            unblocked_though_not_declared(t, n, o, P2);
            attack_as(t, &[(s, pl(P2)), (o, pl(P2))], 0);
            {
                let f = &mut fork(t);
                vanish(f, c.ring);
                vanish(f, m2);
                f.advance_to(P0, Step::DeclareBlockers);
                stacked(f, 0, "P2 controls no artifact");
                f.advance_to(P0, Step::EndOfCombat);
                assert_eq!(
                    (lives(f), untapped(f, P0, "Mountain")),
                    (vec![20, 20, 16], 2)
                );
            }
            aim(t, c.ring);
            t.advance_to(P0, Step::DeclareBlockers);
            stacked(t, 1, "it wasn't blocked");
            offered(t, &objs(&[c.ring, m2]));
            if_so_may_regenerate(t, c.ring);
            let f = &mut fork(t);
            res_may(f, false, &[]);
            end_combat(f);
            assert_eq!(
                (lives(f), untapped(f, P0, "Mountain")),
                (vec![20, 20, 16], 2)
            );
            let f = &mut fork(t);
            res_may(f, true, &["Sol Ring@2 -> G2", "Mountain@0 tapped"]);
            end_combat(f);
            assert_eq!(lives(f), [20, 20, 17], "only the Giant's");
            idle_this_turn(f, s);
            untap(f, s);
            jump(f, P0);
            attack_as(f, &[(s, pl(P1))], 0);
            f.advance_to(P0, Step::DeclareBlockers);
            stacked(f, 1, "it wasn't blocked");
            res_may(f, false, &[]);
            end_combat(f);
            assert_eq!(lives(f), [20, 20, 17], "none this turn");
            fresh(f);
            attack_as(f, &[(s, pl(P1))], 0);
            f.advance_to(P0, Step::DeclareBlockers);
            stacked(f, 1, "it wasn't blocked");
            res_may(f, false, &[]);
            end_combat(f);
            assert_eq!(lives(f), [20, 19, 17]);
            // P0 can't pay {R}.
            for x in t.named_on_battlefield("Mountain") {
                tap(t, x);
            }
            assert!(tapped(t, m));
            t.answer_yes(P0, true);
            t.resolve();
            assert!(t.on_battlefield(c.ring));
            t.clear_answers();
            end_combat(t);
            assert_eq!(lives(t), [20, 20, 16]);
        }),
        // "Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do,
        // destroy target creature defending player controls. It can't be regenerated."
        ("Necrite", |_, n| {
            cr!("508.5", "509.3g", "701.19c", "701.21a");
            ruling!("Necrite", "It will trigger even if that creature was put onto the battlefield attacking rather than having been declared as an attacker in the declare attackers step.");
            let t = &mut TestGame::new(3);
            zoo(t, P0);
            let (b, c) = (zoo(t, P1), zoo(t, P2));
            let g = t.battlefield(P2, "Hill Giant");
            let s = t.battlefield(P0, n);
            let o = t.battlefield(P0, "Hill Giant");
            attack_as(t, &[(s, pl(P1)), (o, pl(P1))], 0);
            block_n(t, &[(b.bear, s)], 0);
            vanish(t, b.bear);
            t.battlefield(P1, "Memnite");
            fresh(t);
            set_life(t, P1, 20);
            unblocked_though_not_declared(t, n, o, P2);
            attack_as(t, &[(s, pl(P2)), (o, pl(P2))], 0);
            shield(t, g);
            aim(t, g);
            t.advance_to(P0, Step::DeclareBlockers);
            stacked(t, 1, "it wasn't blocked");
            offered(t, &objs(&[c.bear, g]));
            let mut f = fork(t);
            res_may_here(&mut f, false, &[]);
            end_combat(&mut f);
            assert_eq!(lives(&f), [20, 20, 15], "2 and 3");
            // A second combat in the turn.
            once_more(&mut f, &[s]);
            attack_as(&mut f, &[(s, pl(P2))], 0);
            f.advance_to(P0, Step::DeclareBlockers);
            stacked(&mut f, 1, "it wasn't blocked again");
            // It's gone already, or another player's: P0 can't sacrifice it.
            let mut f = fork(t);
            vanish(&mut f, s);
            res(&mut f, &[]);
            let mut f = fork(t);
            give(&mut f, s, P1);
            res(&mut f, &[]);
            // P1's card, which P0 controls.
            let mut f = fork(t);
            f.g.obj_mut(s).owner = P1;
            let giant = "Hill Giant@2 -> G2";
            res_may_here(&mut f, true, &["Necrite@0 -> G1", giant]);
            res_may_here(t, true, &["Necrite@0 -> G0", giant]);
        }),
        // "Whenever this creature becomes blocked by an artifact creature, destroy that
        // creature."
        ("Ogre Leadfoot", |t, n| {
            cr!("509.3d");
            let s = t.battlefield(P0, n);
            let o = t.battlefield(P0, "Hill Giant");
            let o2 = t.battlefield(P0, n);
            let a = t.battlefield(P1, "Phyrexian Walker");
            let b = t.battlefield(P1, "Phyrexian Walker");
            let c = t.battlefield(P1, "Phyrexian Walker");
            let bear = t.battlefield(P1, "Grizzly Bears");
            attack_n(t, &[s, o], 0);
            let f = &mut fork(t);
            block_n(f, &[(bear, s), (c, o)], 0);
            block_n(t, &[(a, s), (b, s), (bear, s), (c, o)], 2);
            may_regenerate(t, a);
            res1(t, &["Phyrexian Walker@1 -> G1"]);
            res1(t, &["Phyrexian Walker@1 -> G1"]);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
            // It blocks an artifact creature.
            next_main(t, P1);
            let m = t.battlefield(P1, "Adarkar Sentinel");
            attack_n(t, &[m], 0);
            block_n(t, &[(o2, m)], 0);
        }),
        // "Whenever this creature blocks a creature, destroy that creature at end of combat."
        ("Infernal Medusa", |t, n| {
            cr!("509.3b", "511.2", "603.7a");
            let s = t.battlefield(P0, n);
            let o = t.battlefield(P0, "Kami of Old Stone");
            let wall = t.battlefield(P1, "Wall of Stone");
            attack_n(t, &[s], 0);
            block_n(t, &[(wall, s)], 0);
            end_combat(t);
            untap(t, s);
            let (g, d) = (
                t.battlefield(P1, "Grizzly Bears"),
                t.battlefield(P1, "Trained Armodon"),
            );
            // An artifact, and one that attacks untapped (vigilance).
            let (m, l) = (
                t.battlefield(P1, "Adarkar Sentinel"),
                t.battlefield(P1, "Guardian Lions"),
            );
            let (s2, s3) = (t.battlefield(P0, n), t.battlefield(P0, n));
            next_main(t, P1);
            attack_as(t, &[g, d, m, l].map(|x| (x, pl(P0))), 0);
            block_n(t, &[(s, g), (o, d), (s2, m), (s3, l)], 3);
            res(t, &[]);
            vanish(t, s);
            // (No regeneration shield: combat damage would use it.)
            t.advance_to(P1, Step::EndOfCombat);
            stacked(t, 3, "end of combat");
            may_regenerate(t, g);
            let gone = [
                "Grizzly Bears@1 -> G1",
                "Adarkar Sentinel@1 -> G1",
                "Guardian Lions@1 -> G1",
            ];
            res(t, &gone);
            // It blocks again in the turn (one without the Kami's damage).
            let mut f = fork(t);
            once_more(&mut f, &[]);
            let d2 = f.battlefield(P1, "Trained Armodon");
            attack_as(&mut f, &[(d2, pl(P0))], 0);
            block_n(&mut f, &[(s2, d2)], 1);
            res(&mut f, &[]);
            f.advance_to(P1, Step::EndOfCombat);
            stacked(&mut f, 1, "end of that combat");
            res(&mut f, &["Trained Armodon@1 -> G1"]);
            // Only at the end of that combat.
            let mut f = fork(t);
            jump(&mut f, P1);
            untap(&mut f, d);
            for turn in [P1, P0] {
                let a = if turn == P1 { d } else { o };
                attack_as(&mut f, &[(a, pl(if turn == P1 { P0 } else { P1 }))], 0);
                f.advance_to(turn, Step::EndOfCombat);
                stacked(&mut f, 0, "the end of another combat");
                next_main(&mut f, P0);
            }
        }),
    ]);
}

#[test]
fn combat_damage_destroys() {
    cr!("510.2", "603.2", "701.8a");
    cases(&[
        // "Whenever a Warrior you control deals combat damage to a creature, destroy that
        // creature at end of combat."
        ("Sosuke, Son of Seshiro", |t, n| {
            cr!("511.2", "603.7a");
            let s = t.battlefield(P0, n);
            let w = stolen_token(t, "Goblin Piker");
            let g = t.battlefield(P0, "Hill Giant");
            let mut walls: Vec<_> = (0..3).map(|_| t.battlefield(P1, "Wall of Stone")).collect();
            walls[1] = copy_token(t, P1, "Wall of Stone");
            pings_n(t, s, obj(walls[0]), 0);
            attack_n(t, &[s, w, g], 0);
            block_n(t, &[(walls[0], s), (walls[1], w), (walls[2], g)], 0);
            t.advance_to(P0, Step::CombatDamage);
            stacked(t, 2, "Sosuke and the Piker dealt damage");
            res(t, &[]);
            t.advance_to(P0, Step::EndOfCombat);
            stacked(t, 2, "end of combat");
            may_regenerate(t, walls[0]);
            let gone = ["Wall of Stone@1 -> G1", "Wall of Stone@1 -> gone"];
            res(t, &gone);
            assert!(t.on_battlefield(walls[2]));
            // Unblocked it deals damage to a player; and an opponent's Warrior.
            fresh(t);
            strikes(t, P1, &[s], 0);
            let k = t.battlefield(P0, "Kami of Old Stone");
            let p = t.battlefield(P1, "Goblin Piker");
            let l = t.battlefield(P1, "Guardian Lions");
            next_main(t, P1);
            attack_as(t, &[(p, pl(P0)), (l, pl(P0))], 0);
            let mut f = fork(t);
            block_n(t, &[(k, p)], 0);
            t.advance_to(P1, Step::CombatDamage);
            stacked(t, 0, "P1's Warrior dealt damage");
            end_combat(t);
            assert!(t.on_battlefield(k));
            // Sosuke (untapped) blocks.
            untap(&mut f, s);
            block_n(&mut f, &[(s, l)], 0);
            f.advance_to(P1, Step::CombatDamage);
            stacked(&mut f, 1, "it dealt damage as a blocker");
            res(&mut f, &[]);
            f.advance_to(P1, Step::EndOfCombat);
            res(&mut f, &["Guardian Lions@1 -> G1"]);
        }),
        // "Whenever equipped creature deals combat damage to a player, you may destroy target
        // Equipment that player controls."
        ("Hammer of Ruin", |_, n| {
            cr!("603.3d", "603.5");
            let t = &mut TestGame::new(3);
            let e = t.battlefield(P0, n);
            let (g, o) = (
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P0, "Hill Giant"),
            );
            attach(t, e, g);
            zoo(t, P0);
            let (b, _) = (zoo(t, P1), zoo(t, P2));
            t.battlefield(P1, "Bonesplitter");
            let eq = [
                t.battlefield(P2, "Bonesplitter"),
                t.battlefield(P2, "Leonin Scimitar"),
            ];
            pings_n(t, g, pl(P2), 0);
            strikes(t, P2, &[o], 0);
            fresh(t);
            blocked_quietly(t, g, b.bear);
            fresh(t);
            aim(t, eq[1]);
            strikes(t, P2, &[g], 1);
            offered(t, &objs(&eq));
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            if_so_may_regenerate(t, eq[1]);
            res_may(t, true, &["Leonin Scimitar@2 -> G2"]);
            strikes_me(t, g, 1);
            offered(t, &[obj(e)]);
            res_may_here(t, false, &[]);
            end_combat(t);
            // P1 attacks with the equipped creature: P0's ability all the same.
            give(t, g, P1);
            next_main(t, P1);
            attack_as(t, &[(g, pl(P2))], 0);
            t.advance_to(P1, Step::CombatDamage);
            stacked(t, 1, "it dealt combat damage");
            offered(t, &[obj(eq[0])]);
            res_may(t, true, &["Bonesplitter@2 -> G2"]);
        }),
        // "Whenever one or more Cats you control deal combat damage to a player, destroy up to
        // one target artifact or enchantment that player controls."
        ("Feline Sovereign", |_, n| {
            cr!("603.2c", "603.3d");
            let t = &mut TestGame::new(3);
            let s = t.battlefield(P0, n);
            let (a, b) = (
                t.battlefield(P0, "Savannah Lions"),
                t.battlefield(P0, "Leonin Skyhunter"),
            );
            let g = t.battlefield(P0, "Hill Giant");
            zoo(t, P0);
            let (y, z) = (zoo(t, P1), zoo(t, P2));
            pings_n(t, a, pl(P1), 0);
            strikes(t, P1, &[g], 0);
            fresh(t);
            blocked_quietly(t, a, y.bear);
            fresh(t);
            let a = if t.on_battlefield(a) {
                a
            } else {
                t.battlefield(P0, "Savannah Lions")
            };
            // Two Cats hit P1 and one hits P2.
            attack_as(t, &[(a, pl(P1)), (b, pl(P1)), (s, pl(P2)), (g, pl(P2))], 0);
            t.answer_targets(P0, &[]);
            aim(t, z.seal);
            let mut f = fork(t);
            t.advance_to(P0, Step::CombatDamage);
            stacked(t, 2, "one for each player");
            nth_offer(t, 1, (0, 1), &objs(&[y.ring, y.seal]));
            nth_offer(t, 0, (0, 1), &objs(&[z.ring, z.seal]));
            may_regenerate(t, z.seal);
            res(t, &["Seal of Cleansing@2 -> G2"]);
            f.clear_answers();
            aim(&mut f, y.ring);
            f.answer_targets(P0, &[]);
            f.advance_to(P0, Step::CombatDamage);
            res(&mut f, &["Sol Ring@1 -> G1"]);
            t.clear_answers();
            strikes_me(t, a, 1);
            let mine = all(t, |o| {
                o.controller == P0 && (o.is(CardType::Artifact) || o.is(CardType::Enchantment))
            });
            offered_n(t, (0, 1), &mine);
            t.resolve_all();
            // A token P1 owns, which attacked without tapping (vigilance).
            let k = stolen_token(t, "Guardian Lions");
            fresh(t);
            t.answer_targets(P0, &[]);
            attack_as(t, &[(k, pl(P1))], 0);
            t.advance_to(P0, Step::CombatDamage);
            assert!(!tapped(t, k));
            stacked(t, 1, "it dealt combat damage");
            res(t, &[]);
            // An opponent's Cat.
            next_main(t, P1);
            let l = t.battlefield(P1, "Savannah Lions");
            attack_as(t, &[(l, pl(P2))], 0);
            t.advance_to(P1, Step::CombatDamage);
            stacked(t, 0, "P1's Cat dealt damage");
        }),
        // "Whenever this creature deals combat damage to a player, destroy target nonblack
        // creature that player controls."
        ("Throat Slitter", |_, n| {
            cr!("603.3d");
            let t = &mut TestGame::new(3);
            let s = t.battlefield(P0, n);
            let o = t.battlefield(P0, "Hill Giant");
            let a = zoo(t, P0);
            let (b, c) = (zoo(t, P1), zoo(t, P2));
            t.battlefield(P2, "Bog Imp");
            let g = t.battlefield(P2, "Hill Giant");
            pings_n(t, s, pl(P2), 0);
            strikes(t, P2, &[o], 0);
            fresh(t);
            let w = t.battlefield(P1, "Phyrexian Walker");
            blocked_quietly(t, s, w);
            fresh(t);
            aim(t, g);
            strikes(t, P2, &[s], 1);
            offered(t, &objs(&[c.bear, g]));
            may_regenerate(t, g);
            res(t, &["Hill Giant@2 -> G2"]);
            assert!(t.on_battlefield(b.bear));
            strikes_me(t, s, 1);
            offered(t, &objs(&[a.bear, o]));
        }),
        // "Whenever this creature deals combat damage to a player, you may destroy target
        // enchantment that player controls."
        ("Dawning Purist", |_, n| {
            cr!("603.3d", "603.5");
            let t = &mut TestGame::new(3);
            let s = t.battlefield(P0, n);
            let o = t.battlefield(P0, "Hill Giant");
            let a = zoo(t, P0);
            let (_, c) = (zoo(t, P1), zoo(t, P2));
            let h = t.battlefield(P2, "Honor of the Pure");
            pings_n(t, s, pl(P2), 0);
            strikes(t, P2, &[o], 0);
            fresh(t);
            let w = t.battlefield(P1, "Phyrexian Walker");
            blocked_quietly(t, s, w);
            fresh(t);
            aim(t, h);
            strikes(t, P2, &[s], 1);
            offered(t, &objs(&[c.seal, h]));
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            if_so_may_regenerate(t, h);
            res_may(t, true, &["Honor of the Pure@2 -> G2"]);
            strikes_me(t, s, 1);
            offered(t, &[obj(a.seal)]);
        }),
    ]);
}

#[test]
fn casting_a_spell_destroys() {
    cr!("603.2", "603.3d", "701.8a");
    cases(&[
        // "Heroic — Whenever you cast a spell that targets this creature, destroy target
        // enchantment creature an opponent controls."
        ("Leonin Iconoclast", |t, n| {
            ruling!("Leonin Iconoclast", "Heroic abilities will trigger only once per spell, even if that spell targets the creature with the heroic ability multiple times.");
            ruling!(
                "Leonin Iconoclast",
                "Heroic abilities will resolve before the spell that caused them to trigger."
            );
            ruling!("Leonin Iconoclast", "Heroic abilities won't trigger when a copy of a spell is created on the stack or when a spell's targets are changed to include a creature with a heroic ability.");
            let c = enters(t, P0, n, 0);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            t.battlefield(P0, "Nyxborn Triton");
            let x = [
                t.battlefield(P1, "Nyxborn Triton"),
                t.battlefield(P1, "Nyxborn Wolf"),
            ];
            casts(t, P0, "Giant Growth", &[obj(a.bear)], 0);
            casts(t, P0, "Divination", &[], 0);
            p1_casts(t, "Giant Growth", &[obj(c)], 0);
            // A copy of a spell that targets it, and one whose target is changed to it.
            for name in ["Twincast", "Swerve"] {
                let g = cast_n(t, P0, "Giant Growth", &[obj(a.bear)], 0);
                cast_n(t, P0, name, &[obj(g)], 0);
                // ("You may choose new targets for the copy.")
                t.answer_yes(P0, true);
                aim(t, c);
                t.resolve();
                t.clear_answers();
                let growths = 1 + usize::from(name == "Twincast");
                stacked(t, growths, "Giant Growth, and its copy");
                let pt = t.pt(c);
                t.resolve_all();
                assert_eq!(t.pt(c), (pt.0 + 3, pt.1 + 3), "{name}");
            }
            fresh(t);
            aim(t, x[0]);
            let f = &mut fork_answered(t);
            cast_n(f, P0, "Giant Growth", &[obj(c)], 1);
            res1(f, &["Nyxborn Triton@1 -> G1"]);
            t.clear_answers();
            // An ability that targets it.
            let e = t.battlefield(P0, "Leonin Scimitar");
            t.lands(P0, "Wastes", 1);
            act(t, P0, e, "equip", &[obj(c)]).expect("equip");
            stacked(t, 1, "only the equip ability");
            t.resolve_all();
            {
                // Another creature is equipped.
                let f = &mut fork(t);
                attach(f, e, a.bear);
                casts(f, P0, "Giant Growth", &[obj(a.bear)], 0);
            }
            fresh(t);
            let s = pay(t, P0, "Seeds of Strength");
            t.answer_targets(P0, &[obj(c)]);
            t.answer_targets(P0, &[obj(c)]);
            t.answer_targets(P0, &[obj(c)]);
            aim(t, x[1]);
            t.cast(P0, s).go();
            stacked(t, 2, "the spell, and one ability");
            offered(t, &objs(&x));
            may_regenerate(t, x[1]);
            res1(t, &["Nyxborn Wolf@1 -> G1"]);
            stacked(t, 1, "the spell");
            assert_eq!(t.pt(c), (4, 3), "with the Scimitar");
            t.resolve();
            assert_eq!(t.pt(c), (7, 6));
            assert!(t.on_battlefield(b.bear));
            // A second spell in the turn.
            cast_n(t, P0, "Giant Growth", &[obj(c)], 1);
        }),
        // "Whenever you cast a Spirit or Arcane spell, destroy all permanents with that spell's
        // mana value."
        ("Celestial Kirin", |t, n| {
            cr!("202.3e");
            ruling!(
                "Celestial Kirin",
                "If you choose X = 2, then Shining Shoal’s mana value is 4."
            );
            let k = t.battlefield(P0, n);
            no_spiritcraft(t);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let lions = t.battlefield(P0, "Savannah Lions");
            for p in [P0, P1] {
                t.battlefield(p, "Hill Giant");
                t.battlefield(p, "Air Elemental");
            }
            t.lands(P1, "Taiga", 1);
            shield(t, b.bear);
            // Mana value 1: the Rings and the Lions.
            cast_n(t, P0, "Lava Spike", &[pl(P1)], 1);
            may_regenerate(t, lions);
            for w in t.named_on_battlefield("Wandering Ones") {
                vanish(t, w);
            }
            let gone = [
                "Sol Ring@0 -> G0",
                "Sol Ring@1 -> G1",
                "Savannah Lions@0 -> G0",
            ];
            let spike = ["Lava Spike@S -> G0", "P1 life -3"];
            tokens_alike(t, &[&gone[..], &spike].concat());
            res1(t, &gone);
            stacked(t, 1, "the spell");
            t.resolve_all();
            // A Spirit: mana value 4, and an Arcane spell with X.
            let mut f = fork(t);
            let s = pay(&mut f, P0, "Shining Shoal");
            f.lands(P0, "Plains", 2);
            f.cast(P0, s).x(2).go();
            stacked(&mut f, 2, "the spell, and one ability");
            let want = [
                "Celestial Kirin@0 -> G0",
                "Hill Giant@0 -> G0",
                "Hill Giant@1 -> G1",
            ];
            res1(&mut f, &want);
            cast_n(t, P0, "Kami of Old Stone", &[], 1);
            res1(t, &want);
            assert!(t.on_battlefield(a.bear) && !t.on_battlefield(k));
        }),
        // "Whenever you cast a Spirit or Arcane spell, you may destroy target nonbasic land."
        ("Ore Gorger", |t, n| {
            cr!("603.5", "205.4b");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let own = t.battlefield(P0, "Taiga");
            let l = [
                t.battlefield(P1, "Taiga"),
                t.battlefield(P1, "Mishra's Factory"),
            ];
            t.battlefield(P1, "Snow-Covered Forest");
            t.battlefield(P0, n);
            no_spiritcraft(t);
            aim(t, l[0]);
            cast_n(t, P0, "Reach Through Mists", &[], 1);
            offered(t, &objs(&[own, l[0], l[1]]));
            if_so_may_regenerate(t, l[0]);
            res1_may(t, false, &[]);
            t.resolve_all();
            aim(t, l[0]);
            cast_n(t, P0, "Lantern Kami", &[], 1);
            res1_may(t, true, &["Taiga@1 -> G1"]);
            assert!(t.on_battlefield(a.land) && t.on_battlefield(b.land));
        }),
    ]);
}
