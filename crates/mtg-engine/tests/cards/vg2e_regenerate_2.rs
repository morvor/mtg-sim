//! verified-gap-2 (chunk E): activated abilities that destroy a target with "It can't be
//! regenerated", or make a target creature unable to be regenerated this turn. Each row gives
//! the target a regeneration shield first (Regenerate, cast by P1) and checks it's destroyed
//! all the same (CR 701.19c), the decoys of each target restriction not offered, each cost
//! and activation restriction, and the riders.

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// With `target` given a regeneration shield, `p` activates `src`'s ability containing
/// `text` targeting it; the choice offered it and `also`, none of `decoys`; it's destroyed
/// though it has a shield.
fn kills_through_shield(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    also: &[ObjectId],
    decoys: &[ObjectId],
) {
    let o = owner(t, target);
    p1_regenerates(t, target);
    act(t, p, src, text, &[ob(target)]).expect("activating");
    let mut yes = vec![target];
    yes.extend_from_slice(also);
    offers(t, p, &yes, decoys);
    t.resolve_all();
    in_yard(t, target, o);
}

#[test]
fn vg2e_destroy_it_cant_be_regenerated() {
    cr!("602.2", "701.8a", "701.19c", "115.1c");
    let rows: &[Row] = &[
        ("Deathmark Prelate", || {
            // "{2}{B}, {T}, Sacrifice a Zombie: Destroy target non-Zombie creature. It can't
            // be regenerated. Activate only as a sorcery." A Zombie creature and a
            // noncreature aren't offered; a non-Zombie can't be sacrificed; refused on P1's
            // turn with all of it available.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Deathmark Prelate");
            pay(&mut t, P0, "2B");
            let z = t.battlefield(P0, "Walking Corpse");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let theirs = t.battlefield(P1, "Walking Corpse");
            let stone = t.battlefield(P1, "Mind Stone");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, src, "non-zombie", &[ob(g)]),
                "only as a sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            choose(&mut t, P0, &[z]);
            kills_through_shield(&mut t, P0, src, "non-zombie", g, &[bears], &[theirs, stone]);
            chose_among_moved(&t, z, &[z], &[bears, theirs]);
            assert!(t.in_graveyard(P0, "Walking Corpse"), "sacrificed");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Deathmark Prelate");
            pay(&mut t, P0, "2B");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Walking Corpse");
            let g = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, src, "non-zombie", &[ob(g)]),
                "no Zombie of P0's"
            );
        }),
        ("Notorious Assassin", || {
            // "{2}{B}, {T}, Discard a card: Destroy target nonblack creature. It can't be
            // regenerated." A black creature and a nonblack noncreature aren't offered;
            // refused with an empty hand.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Notorious Assassin");
            pay(&mut t, P0, "2B");
            t.hand(P0, "Shock");
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let black = t.battlefield(P1, "Walking Corpse");
            let stone = t.battlefield(P1, "Mind Stone");
            kills_through_shield(
                &mut t,
                P0,
                src,
                "nonblack",
                g,
                &[mine],
                &[black, src, stone],
            );
            assert!(t.in_graveyard(P0, "Shock"), "discarded");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Notorious Assassin");
            pay(&mut t, P0, "2B");
            t.hand(P1, "Shock");
            let g = t.battlefield(P1, "Hill Giant");
            assert!(refused(&mut t, P0, src, "nonblack", &[ob(g)]), "no card");
        }),
        ("Seal of Doom", || {
            // "Sacrifice this enchantment: Destroy target nonblack creature. It can't be
            // regenerated."
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Seal of Doom");
            let g = t.battlefield(P1, "Hill Giant");
            let black = t.battlefield(P1, "Walking Corpse");
            let stone = t.battlefield(P1, "Mind Stone");
            kills_through_shield(&mut t, P0, src, "nonblack", g, &[], &[black, stone]);
            assert!(t.in_graveyard(P0, "Seal of Doom"), "sacrificed");
        }),
        ("Pit Trap", || {
            // "{2}, {T}, Sacrifice this artifact: Destroy target attacking creature without
            // flying. It can't be regenerated." An attacking flier and a creature not
            // attacking aren't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Pit Trap");
            pay(&mut t, P0, "2");
            let g = t.battlefield(P1, "Hill Giant");
            let d = t.battlefield(P1, "Wind Drake");
            let b = t.battlefield(P1, "Grizzly Bears");
            let home = t.battlefield(P1, "Craw Wurm");
            attacking_p1(&mut t, &[g, d, b]);
            kills_through_shield(&mut t, P0, src, "attacking creature", g, &[b], &[d, home]);
            assert!(t.in_graveyard(P0, "Pit Trap"), "sacrificed");
        }),
        ("Rashida Scalebane", || {
            // "{T}: Destroy target attacking or blocking Dragon. It can't be regenerated. You
            // gain life equal to its power." Each half; the 2/3 Dragon Whelp: P0 gains 2. A
            // Dragon neither attacking nor blocking and an attacking non-Dragon aren't
            // offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Rashida Scalebane");
            let w = t.battlefield(P1, "Dragon Whelp");
            let home = t.battlefield(P1, "Dragon Whelp");
            let g = t.battlefield(P1, "Hill Giant");
            attacking_p1(&mut t, &[w, g]);
            kills_through_shield(
                &mut t,
                P0,
                src,
                "attacking or blocking dragon",
                w,
                &[],
                &[home, g],
            );
            assert_eq!(t.life(P0), 22, "its power, 2");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Rashida Scalebane");
            let a = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P1, "Dragon Whelp");
            let home = t.battlefield(P1, "Shivan Dragon");
            blocked(&mut t, &[a], &[(w, a)]);
            kills_through_shield(
                &mut t,
                P0,
                src,
                "attacking or blocking dragon",
                w,
                &[],
                &[home, a],
            );
            assert_eq!(t.life(P0), 22, "its power, 2");
        }),
        ("Aether Storm", || {
            // "Pay 4 life: Destroy this enchantment. It can't be regenerated. Any player may
            // activate this ability." P1 activates P0's Aether Storm (with a regeneration
            // shield) and pays the life.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aether Storm");
            let mut ctx = mtg_engine::eval::Ctx::new(Some(s), P0);
            t.g.exec(
                &mtg_engine::ability::Effect::Regenerate {
                    what: mtg_engine::ability::Sel::This,
                },
                &mut ctx,
            );
            run(&mut t, P1, s, "pay 4 life", &[]);
            in_yard(&t, s, P0);
            lives(&t, &[20, 16]);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aether Storm");
            t.g.players[1].life = 3;
            assert!(refused(&mut t, P1, s, "pay 4 life", &[]), "3 life");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_cant_be_regenerated_this_turn() {
    cr!("602.2", "701.19c", "115.1c", "514.2");
    let rows: &[Row] = &[
        ("Hurr Jackal", || {
            // "{T}: Target creature can't be regenerated this turn." The target's shield
            // doesn't save it; another creature's does; the next turn, it's regenerated.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Hurr Jackal");
            let g = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P1, "Craw Wurm");
            let stone = t.battlefield(P1, "Mind Stone");
            p1_regenerates(&mut t, g);
            p1_regenerates(&mut t, other);
            t.set_step(P0, Step::PrecombatMain);
            act(&mut t, P0, src, "can't be regenerated", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, other, src], &[stone]);
            t.resolve_all();
            assert!(destroy(&mut t, g, false), "not regenerated");
            assert!(!destroy(&mut t, other, false), "another is");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Hurr Jackal");
            let g = t.battlefield(P1, "Hill Giant");
            run(&mut t, P0, src, "can't be regenerated", &[ob(g)]);
            next_turn(&mut t);
            p1_regenerates(&mut t, g);
            assert!(!destroy(&mut t, g, false), "this turn only");
        }),
        ("Furnace Brood", || {
            // "{R}: Target creature can't be regenerated this turn."
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Furnace Brood");
            pay(&mut t, P0, "R");
            let g = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P1, "Craw Wurm");
            let stone = t.battlefield(P1, "Mind Stone");
            p1_regenerates(&mut t, g);
            p1_regenerates(&mut t, other);
            t.set_step(P0, Step::PrecombatMain);
            act(&mut t, P0, src, "can't be regenerated", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, other, src], &[stone]);
            t.resolve_all();
            assert!(destroy(&mut t, g, false), "not regenerated");
            assert!(!destroy(&mut t, other, false), "another is");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Furnace Brood");
            pay(&mut t, P0, "R");
            let g = t.battlefield(P1, "Hill Giant");
            run(&mut t, P0, src, "can't be regenerated", &[ob(g)]);
            next_turn(&mut t);
            p1_regenerates(&mut t, g);
            assert!(!destroy(&mut t, g, false), "this turn only");
        }),
    ];
    run_rows(rows);
}
