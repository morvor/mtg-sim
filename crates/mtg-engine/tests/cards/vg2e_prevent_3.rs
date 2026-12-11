//! verified-gap-2 (chunk E): activated abilities that prevent combat damage — all combat
//! damage this turn, the combat damage dealt to and by a creature, or by a target (attacking)
//! creature — and all damage a target creature would deal. Each row runs a combat and checks
//! the exact damage marked and life lost: none from or to the creature the ability names,
//! the other combatants' damage dealt, noncombat damage still dealt where the text says
//! combat damage (CR 510.2, 615.1a), the effect over on a later turn, the decoys of each
//! target restriction not offered, and each cost and activation restriction.

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vg2e_prevent_all_combat_damage() {
    cr!("602.2", "615.1a", "510.2", "514.2", "506.8d", "506.8g");
    let rows: &[Row] = &[
        ("Kami of False Hope", || {
            // "Sacrifice this creature: Prevent all combat damage that would be dealt this
            // turn." (Spore Frog: the same structure.)
            let t = prevents_all_combat(|t| t.battlefield(P0, "Kami of False Hope"), "prevent");
            assert!(t.in_graveyard(P0, "Kami of False Hope"), "sacrificed");
        }),
        ("Spore Flower", || {
            // "Remove three spore counters from this creature: Prevent all combat damage
            // that would be dealt this turn." Two counters, or three on another permanent of
            // P0's: refused.
            let t = prevents_all_combat(
                |t| with_counters(t, P0, "Spore Flower", "spore", 3),
                "remove three spore counters",
            );
            let f = t.named_on_battlefield("Spore Flower")[0];
            has_counters(&t, f, &[]);
            let mut t = TestGame::new(2);
            let f = with_counters(&mut t, P0, "Spore Flower", "spore", 2);
            let other = with_counters(&mut t, P0, "Feral Thallid", "spore", 3);
            assert!(
                refused(&mut t, P0, f, "remove three spore", &[]),
                "two, three elsewhere"
            );
            add_counters(&mut t, f, "spore", 1);
            run(&mut t, P0, f, "remove three spore", &[]);
            has_counters(&t, f, &[]);
            has_counters(&t, other, &[("spore", 3)]);
        }),
        ("Glacial Crevasses", || {
            // "Sacrifice a snow Mountain: Prevent all combat damage that would be dealt this
            // turn." A Mountain that isn't snow, a snow Forest and P1's snow Mountain can't
            // be sacrificed.
            let t = prevents_all_combat(
                |t| {
                    let src = t.battlefield(P0, "Glacial Crevasses");
                    let m = t.battlefield(P0, "Snow-Covered Mountain");
                    t.battlefield(P0, "Mountain");
                    t.battlefield(P0, "Snow-Covered Forest");
                    t.battlefield(P1, "Snow-Covered Mountain");
                    choose(t, P0, &[m]);
                    src
                },
                "sacrifice a snow mountain",
            );
            let sm = t.g.player(P0).graveyard[0];
            assert_eq!(
                t.obj_now(sm).chars.name,
                "Snow-Covered Mountain",
                "sacrificed"
            );
            let m = t.named_on_battlefield("Mountain")[0];
            let sf = t.named_on_battlefield("Snow-Covered Forest")[0];
            let theirs = t.named_on_battlefield("Snow-Covered Mountain")[0];
            chose_among_moved(&t, sm, &[], &[m, sf, theirs]);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Glacial Crevasses");
            t.battlefield(P0, "Mountain");
            t.battlefield(P0, "Snow-Covered Forest");
            t.battlefield(P1, "Snow-Covered Mountain");
            assert!(
                refused(&mut t, P0, src, "snow mountain", &[]),
                "no snow Mountain"
            );
        }),
        ("Sunstone", || {
            // "{2}, Sacrifice a snow land: Prevent all combat damage that would be dealt this
            // turn." A land that isn't snow, a snow creature and P1's snow land can't be
            // sacrificed.
            let t = prevents_all_combat(
                |t| {
                    let src = t.battlefield(P0, "Sunstone");
                    pay(t, P0, "2");
                    let sf = t.battlefield(P0, "Snow-Covered Forest");
                    t.battlefield(P0, "Rimebound Dead");
                    t.battlefield(P1, "Snow-Covered Island");
                    choose(t, P0, &[sf]);
                    src
                },
                "sacrifice a snow land",
            );
            let sf = t.g.player(P0).graveyard[0];
            assert_eq!(
                t.obj_now(sf).chars.name,
                "Snow-Covered Forest",
                "sacrificed"
            );
            let dead = t.named_on_battlefield("Rimebound Dead")[0];
            let theirs = t.named_on_battlefield("Snow-Covered Island")[0];
            let wastes = t.named_on_battlefield("Wastes");
            let mut no = vec![dead, theirs];
            no.extend(wastes);
            chose_among_moved(&t, sf, &[], &no);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Sunstone");
            pay(&mut t, P0, "2");
            t.battlefield(P0, "Rimebound Dead");
            t.battlefield(P1, "Snow-Covered Island");
            assert!(refused(&mut t, P0, src, "snow land", &[]), "no snow land");
        }),
        ("Dawnstrider", || {
            // "{G}, {T}, Discard a card: Prevent all combat damage that would be dealt this
            // turn." Refused with an empty hand.
            let t = prevents_all_combat(
                |t| {
                    let src = t.battlefield(P0, "Dawnstrider");
                    pay(t, P0, "G");
                    t.hand(P0, "Shock");
                    src
                },
                "discard a card",
            );
            assert!(t.in_graveyard(P0, "Shock"), "discarded");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Dawnstrider");
            pay(&mut t, P0, "G");
            t.hand(P1, "Shock");
            assert!(refused(&mut t, P0, src, "discard a card", &[]), "no card");
        }),
        ("Angus Mackenzie", || {
            // "{G}{W}{U}, {T}: Prevent all combat damage that would be dealt this turn.
            // Activate only before the combat damage step." Refused in the combat damage
            // step, the end of combat step and the second main phase, with mana for it.
            prevents_all_combat(
                |t| {
                    let src = t.battlefield(P0, "Angus Mackenzie");
                    pay(t, P0, "GWU");
                    src
                },
                "prevent all combat damage",
            );
            for step in [Step::CombatDamage, Step::EndOfCombat, Step::PostcombatMain] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Angus Mackenzie");
                pay(&mut t, P0, "GWU");
                let g = t.battlefield(P0, "Hill Giant");
                attacking(&mut t, &[g]);
                t.advance_to(P0, step);
                t.settle();
                assert!(refused(&mut t, P0, src, "prevent all", &[]), "{step:?}");
            }
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Angus Mackenzie");
            pay(&mut t, P0, "GWU");
            let g = t.battlefield(P0, "Hill Giant");
            declare(&mut t, &[(g, pl(P1))]);
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(
                !refused(&mut t, P0, src, "prevent all", &[]),
                "beginning of combat"
            );
            // With an additional combat phase (Relentless Assault), "before the combat
            // damage step" refers to the first combat phase (CR 506.8d, 506.8g): refused in
            // the additional main phase and in the second combat's beginning of combat
            // step, though a combat damage step is still to come.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Angus Mackenzie");
            let g = t.battlefield(P0, "Hill Giant");
            super::vg1b_common::cast_resolve(&mut t, P0, "Relentless Assault", &[]);
            pay(&mut t, P0, "GWU");
            attacking(&mut t, &[g]);
            let turn = t.g.turn.number;
            t.advance_to(P0, Step::PostcombatMain);
            assert!(
                t.g.turn.schedule.contains(&Step::BeginningOfCombat),
                "a combat to come"
            );
            assert!(
                refused(&mut t, P0, src, "prevent all", &[]),
                "the additional main phase"
            );
            t.advance_to(P0, Step::BeginningOfCombat);
            assert_eq!((t.g.turn.number, t.g.turn.combat_phases), (turn, 2));
            assert!(
                refused(&mut t, P0, src, "prevent all", &[]),
                "the second combat"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_prevent_combat_damage_to_and_by() {
    cr!("602.2", "615.1a", "510.2", "514.2", "115.1c");
    let rows: &[Row] = &[
        ("Moonlight Geist", || {
            // "{3}{W}: Prevent all combat damage that would be dealt to and dealt by this
            // creature this turn." (Deftblade Elite, Urborg Phantom: the same structure.) The
            // Geist and the Drake blocking it deal each other none; the unblocked Bears' is
            // dealt; noncombat damage to and by the Geist is.
            let mut t = TestGame::new(2);
            let geist = t.battlefield(P0, "Moonlight Geist");
            let bears = t.battlefield(P0, "Grizzly Bears");
            pay(&mut t, P0, "3W");
            let drake = t.battlefield(P1, "Wind Drake");
            blocked(&mut t, &[geist, bears], &[(drake, geist)]);
            run(&mut t, P0, geist, "prevent all combat damage", &[]);
            fight_out(&mut t);
            assert_eq!(marked(&t, geist), 0, "none to it");
            assert_eq!(marked(&t, drake), 0, "none by it");
            assert_eq!(t.life(P1), 18, "the Bears' is dealt");
            assert_eq!(deal(&mut t, geist, ob(drake), 1), 1, "noncombat by it");
            assert_eq!(deal(&mut t, drake, ob(geist), 1), 1, "noncombat to it");
            // On P1's turn the Geist blocks the Drake: each is dealt 2.
            let mut t = TestGame::new(2);
            let geist = t.battlefield(P0, "Moonlight Geist");
            pay(&mut t, P0, "3W");
            let drake = t.battlefield(P1, "Wind Drake");
            run(&mut t, P0, geist, "prevent all combat damage", &[]);
            next_turn(&mut t);
            p0_blocks(&mut t, &[drake], &[(geist, drake)]);
            fight_out(&mut t);
            assert!(
                !t.on_battlefield(geist) && !t.on_battlefield(drake),
                "this turn only"
            );
        }),
        ("Ebony Horse", || {
            // "{2}, {T}: Untap target attacking creature you control. Prevent all combat
            // damage that would be dealt to and dealt by that creature this turn." (Elvish
            // Scout: the same structure.) A creature not attacking and P1's blocker aren't
            // offered; noncombat damage to and by it is dealt; before combat (the Horse
            // untapped, the mana there) it can't be activated; on P1's turn, P1's attacker
            // isn't P0's to target.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ebony Horse");
            pay(&mut t, P0, "2");
            let g = t.battlefield(P0, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[g, bears], &[(b, g)]);
            assert!(is_tapped(&t, g), "attacking taps it");
            act(&mut t, P0, src, "untap target attacking", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, bears], &[home, b]);
            t.resolve_all();
            assert!(!is_tapped(&t, g), "untapped");
            fight_out(&mut t);
            assert_eq!(marked(&t, g), 0, "none to it");
            assert_eq!(marked(&t, b), 0, "none by it");
            assert_eq!(t.life(P1), 18, "the Bears' is dealt");
            assert_eq!(deal(&mut t, b, ob(g), 1), 1, "noncombat damage to it");
            assert_eq!(deal(&mut t, g, ob(b), 1), 1, "noncombat damage by it");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ebony Horse");
            pay(&mut t, P0, "2");
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Hill Giant");
            attacking(&mut t, &[g]);
            run(&mut t, P0, src, "untap target attacking", &[ob(g)]);
            next_turn(&mut t);
            p0_blocks(&mut t, &[b], &[(g, b)]);
            fight_out(&mut t);
            assert!(
                !t.on_battlefield(g) && !t.on_battlefield(b),
                "this turn only"
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ebony Horse");
            pay(&mut t, P0, "2");
            let g = t.battlefield(P0, "Hill Giant");
            assert!(
                refused(&mut t, P0, src, "untap target attacking", &[ob(g)]),
                "no attacking creature of P0's"
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ebony Horse");
            pay(&mut t, P0, "2");
            let b = t.battlefield(P1, "Hill Giant");
            attacking_p1(&mut t, &[b]);
            assert!(
                refused(&mut t, P0, src, "untap target attacking", &[ob(b)]),
                "P1's attacker isn't P0's"
            );
        }),
        ("Cephalid Illusionist", || {
            // "{2}{U}, {T}: Prevent all combat damage that would be dealt to and dealt by
            // target creature you control this turn." P1's creature and P0's noncreature
            // aren't offered; noncombat damage to and by it is dealt.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Cephalid Illusionist");
            pay(&mut t, P0, "2U");
            let g = t.battlefield(P0, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let b = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[g, bears], &[(b, g)]);
            act(&mut t, P0, src, "prevent all combat", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, bears, src], &[b, stone]);
            t.resolve_all();
            fight_out(&mut t);
            assert_eq!(marked(&t, g), 0, "none to it");
            assert_eq!(marked(&t, b), 0, "none by it");
            assert_eq!(t.life(P1), 18, "the Bears' is dealt");
            assert_eq!(deal(&mut t, b, ob(g), 1), 1, "noncombat damage to it");
            assert_eq!(deal(&mut t, g, ob(b), 1), 1, "noncombat damage by it");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Cephalid Illusionist");
            pay(&mut t, P0, "2U");
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Hill Giant");
            run(&mut t, P0, src, "prevent all combat", &[ob(g)]);
            next_turn(&mut t);
            p0_blocks(&mut t, &[b], &[(g, b)]);
            fight_out(&mut t);
            assert!(
                !t.on_battlefield(g) && !t.on_battlefield(b),
                "this turn only"
            );
        }),
        ("Maze of Shadows", || {
            // "{T}: Untap target attacking creature with shadow. Prevent all combat damage
            // that would be dealt to and dealt by that creature this turn." An attacking
            // creature without shadow and a shadow creature not attacking aren't offered;
            // noncombat damage by it and to it is dealt.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Maze of Shadows");
            let s = t.battlefield(P0, "Soltari Foot Soldier");
            let home = t.battlefield(P0, "Soltari Foot Soldier");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let d = t.battlefield(P1, "Soltari Foot Soldier");
            blocked(&mut t, &[s, bears], &[(d, s)]);
            act(&mut t, P0, src, "with shadow", &[ob(s)]).unwrap();
            offers(&t, P0, &[s], &[bears, home, d]);
            t.resolve_all();
            assert!(!is_tapped(&t, s), "untapped");
            fight_out(&mut t);
            assert!(t.on_battlefield(s), "none to it");
            assert_eq!(marked(&t, d), 0, "none by it");
            assert_eq!(t.life(P1), 18, "the Bears' is dealt");
            assert_eq!(deal(&mut t, s, pl(P1), 1), 1, "noncombat damage by it");
            // The next turn its combat damage is dealt.
            p0_next_main(&mut t);
            blocked(&mut t, &[s], &[(d, s)]);
            fight_out(&mut t);
            assert!(
                !t.on_battlefield(s) && !t.on_battlefield(d),
                "this turn only"
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Maze of Shadows");
            let s = t.battlefield(P0, "Soltari Foot Soldier");
            attacking(&mut t, &[s]);
            run(&mut t, P0, src, "with shadow", &[ob(s)]);
            let g = p1_source(&mut t);
            assert_eq!(deal(&mut t, g, ob(s), 1), 1, "noncombat damage to it");
            assert!(!t.on_battlefield(s), "dealt: the 1/1 is destroyed");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_prevent_combat_damage_by_target() {
    cr!("602.2", "615.1a", "510.2", "514.2", "115.1c");
    let rows: &[Row] = &[
        ("Horn of Deafening", || {
            // "{2}, {T}: Prevent all combat damage that would be dealt by target creature
            // this turn." (Lady Evangela: the same structure.) The blocking Giant deals the
            // Wurm none; the Wurm's damage to the Giant and the unblocked Bears' are dealt;
            // the Giant's noncombat damage is.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Horn of Deafening");
            pay(&mut t, P0, "2");
            let w = t.battlefield(P0, "Craw Wurm");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            blocked(&mut t, &[w, bears], &[(g, w)]);
            act(&mut t, P0, src, "dealt by target creature", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, w, bears], &[stone, src]);
            t.resolve_all();
            assert_eq!(deal(&mut t, g, pl(P0), 1), 1, "noncombat damage by it");
            fight_out(&mut t);
            assert_eq!(marked(&t, w), 0, "none by the Giant");
            assert!(t.in_graveyard(P1, "Hill Giant"), "the Wurm's 6 dealt to it");
            assert_eq!(t.life(P1), 18, "the Bears' is dealt");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Horn of Deafening");
            pay(&mut t, P0, "2");
            let g = t.battlefield(P1, "Hill Giant");
            run(&mut t, P0, src, "dealt by target creature", &[ob(g)]);
            next_turn(&mut t);
            attacking_p1(&mut t, &[g]);
            fight_out(&mut t);
            assert_eq!(t.life(P0), 17, "this turn only");
        }),
        ("Safeguard", || {
            // "{2}{W}: Prevent all combat damage that would be dealt by target creature this
            // turn." Its noncombat damage is dealt.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Safeguard");
            pay(&mut t, P0, "2W");
            let w = t.battlefield(P0, "Craw Wurm");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            blocked(&mut t, &[w, bears], &[(g, w)]);
            act(&mut t, P0, src, "dealt by target creature", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, w, bears], &[stone]);
            t.resolve_all();
            assert_eq!(deal(&mut t, g, pl(P0), 1), 1, "noncombat damage by it");
            fight_out(&mut t);
            assert_eq!(marked(&t, w), 0, "none by the Giant");
            assert!(t.in_graveyard(P1, "Hill Giant"), "the Wurm's dealt to it");
            assert_eq!(t.life(P1), 18, "the Bears' is dealt");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Safeguard");
            pay(&mut t, P0, "2W");
            let g = t.battlefield(P1, "Hill Giant");
            run(&mut t, P0, src, "dealt by target creature", &[ob(g)]);
            next_turn(&mut t);
            attacking_p1(&mut t, &[g]);
            fight_out(&mut t);
            assert_eq!(t.life(P0), 17, "this turn only");
        }),
        ("Resistance Fighter", || {
            // "Sacrifice this creature: Prevent all combat damage target creature would deal
            // this turn." Its noncombat damage is dealt.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Resistance Fighter");
            let w = t.battlefield(P0, "Craw Wurm");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            blocked(&mut t, &[w, bears], &[(g, w)]);
            act(&mut t, P0, src, "would deal", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, w, bears], &[stone]);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Resistance Fighter"), "sacrificed");
            assert_eq!(deal(&mut t, g, pl(P0), 1), 1, "noncombat damage by it");
            fight_out(&mut t);
            assert_eq!(marked(&t, w), 0, "none by the Giant");
            assert!(t.in_graveyard(P1, "Hill Giant"), "the Wurm's dealt to it");
            assert_eq!(t.life(P1), 18, "the Bears' is dealt");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Resistance Fighter");
            let g = t.battlefield(P1, "Hill Giant");
            run(&mut t, P0, src, "would deal", &[ob(g)]);
            next_turn(&mut t);
            attacking_p1(&mut t, &[g]);
            fight_out(&mut t);
            assert_eq!(t.life(P0), 17, "this turn only");
        }),
        ("Kor Haven", || {
            // "{1}{W}, {T}: Prevent all combat damage that would be dealt by target
            // attacking creature this turn." On P1's turn: the Giant's combat damage is
            // prevented (its noncombat damage isn't), the Bears' isn't; a creature not
            // attacking isn't offered. On P1's next turn the Giant's damage is dealt.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Kor Haven");
            pay(&mut t, P0, "1W");
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let home = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Hill Giant");
            attacking_p1(&mut t, &[g, b]);
            act(&mut t, P0, src, "target attacking creature", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, b], &[home, mine]);
            t.resolve_all();
            assert_eq!(deal(&mut t, g, ob(mine), 1), 1, "noncombat damage by it");
            fight_out(&mut t);
            assert_eq!(t.life(P0), 18, "only the Bears' 2");
            t.advance_to(P1, Step::PrecombatMain);
            attacking_p1(&mut t, &[g]);
            fight_out(&mut t);
            assert_eq!(t.life(P0), 15, "this turn only");
        }),
        ("Songstitcher", || {
            // "{1}{W}: Prevent all combat damage that would be dealt this turn by target
            // attacking creature with flying." An attacker without flying and a flier not
            // attacking aren't offered; the Drake's noncombat damage is dealt.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Songstitcher");
            pay(&mut t, P0, "1W");
            let d = t.battlefield(P1, "Wind Drake");
            let g = t.battlefield(P1, "Hill Giant");
            let home = t.battlefield(P1, "Serra Angel");
            attacking_p1(&mut t, &[d, g]);
            act(&mut t, P0, src, "with flying", &[ob(d)]).unwrap();
            offers(&t, P0, &[d], &[g, home]);
            t.resolve_all();
            assert_eq!(deal(&mut t, d, ob(home), 1), 1, "noncombat damage by it");
            fight_out(&mut t);
            assert_eq!(t.life(P0), 17, "only the Giant's 3");
            t.advance_to(P1, Step::PrecombatMain);
            attacking_p1(&mut t, &[d]);
            fight_out(&mut t);
            assert_eq!(t.life(P0), 15, "this turn only");
        }),
        ("Al-abara's Carpet", || {
            // "{5}, {T}: Prevent all damage that would be dealt to you this turn by attacking
            // creatures without flying." The attacking Giant's damage to P0 (combat or not)
            // is prevented; the attacking Drake's (flying) and a Giant at home's aren't, nor
            // the attacking Giant's to P0's creature.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Al-abara's Carpet");
            pay(&mut t, P0, "5");
            let g = t.battlefield(P1, "Hill Giant");
            let d = t.battlefield(P1, "Wind Drake");
            let home = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P0, "Ancient Brontodon");
            attacking_p1(&mut t, &[g, d]);
            run(&mut t, P0, src, "attacking creatures without flying", &[]);
            assert_eq!(deal(&mut t, g, pl(P0), 1), 0, "noncombat too");
            assert_eq!(deal(&mut t, g, ob(w), 1), 1, "only to P0");
            assert_eq!(deal(&mut t, home, pl(P0), 1), 1, "not attacking");
            fight_out(&mut t);
            assert_eq!(t.life(P0), 17, "the Drake's 2 (and the 1 from home)");
            t.advance_to(P1, Step::PrecombatMain);
            attacking_p1(&mut t, &[g]);
            fight_out(&mut t);
            assert_eq!(t.life(P0), 14, "this turn only");
        }),
        ("Shieldmage Elder", || {
            // "Tap two untapped Clerics you control: Prevent all damage target creature would
            // deal this turn." The Elder itself and a Cleric that came under P0's control
            // this turn can pay; a tapped Cleric, a non-Cleric and P1's Cleric can't. One
            // untapped Cleric isn't enough.
            ruling!(
                "Shieldmage Elder",
                "You may tap any untapped permanents you control with the appropriate creature type (including this creature)"
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Shieldmage Elder");
            let new = t.battlefield_sick(P0, "Kitsune Healer");
            let tapped = t.battlefield(P0, "Field Surgeon");
            tap1(&mut t, tapped);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Samite Pilgrim");
            let g = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[src, new]);
            act(&mut t, P0, src, "two untapped clerics", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, bears, src], &[stone]);
            t.resolve_all();
            chose_among(&t, new, &[src, new], &[tapped, bears, theirs]);
            assert!(is_tapped(&t, src) && is_tapped(&t, new), "both tapped");
            assert_eq!(deal(&mut t, g, pl(P0), 3), 0, "prevented");
            assert_eq!(deal(&mut t, g, ob(bears), 1), 0, "all of it");
            assert_eq!(deal(&mut t, theirs, pl(P0), 1), 1, "only the target's");
            next_turn(&mut t);
            assert_eq!(deal(&mut t, g, pl(P0), 3), 3, "this turn only");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Shieldmage Elder");
            let tapped = t.battlefield(P0, "Field Surgeon");
            tap1(&mut t, tapped);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Samite Pilgrim");
            let g = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, src, "two untapped", &[ob(g)]),
                "one Cleric"
            );
        }),
    ];
    run_rows(rows);
}
