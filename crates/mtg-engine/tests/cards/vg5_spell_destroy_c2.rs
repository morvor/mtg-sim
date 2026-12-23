//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that destroy
//! every permanent of a kind (CR 701.8), and modal ones that let both modes be chosen under a
//! condition ("choose both instead"), each alone keeping a round-trip card from being
//! verified. Each case checks what was destroyed and what was spared by every word of the
//! filter, indestructible and regeneration where the text or the count depends on them, and
//! each condition true and false.

use super::vg5_common::*;
use super::vg5_search_c::revealed;
use super::vg5_spell_destroy_c::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Queues P0's choice of the creature type `ty`.
fn pick_type(t: &mut TestGame, ty: &str) {
    let i = mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|x| x == ty)
        .expect("a creature type");
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
}

/// P1 gives `id` a regeneration shield (casting Regenerate).
fn shield(t: &mut TestGame, id: ObjectId) {
    cast_resolve(t, P1, "Regenerate", &[obj(id)]);
}

/// Moves to P0's next precombat main phase.
fn p0_next_main(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
}

#[test]
fn vg5_destroy_all_creatures_of_a_kind() {
    cr!("701.8a", "608.2c", "702.12b");
    cases(&[
        // "Swift Demise deals 1 damage to target creature. Then destroy each creature you
        // don't control that was dealt damage this turn."
        ("Swift Demise", |t, n| {
            cr!("115.1a", "120.3e");
            let target = t.battlefield(P1, "Craw Wurm");
            let hurt = t.battlefield(P1, "Hill Giant");
            let unhurt = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let myr = t.battlefield(P1, "Darksteel Myr");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            for c in [hurt, mine, myr, pw] {
                cast_resolve(t, P0, "Shock", &[obj(c)]);
            }
            assert!(t.on_battlefield(hurt) && t.on_battlefield(mine));
            cast_resolve(t, P0, n, &[obj(target)]);
            aims(t, &[target, hurt, unhurt, mine, myr], &[pw]);
            assert!(dead(t, target), "dealt damage by Swift Demise");
            assert!(dead(t, hurt), "dealt damage earlier this turn");
            assert!(t.on_battlefield(unhurt), "dealt no damage");
            assert!(t.on_battlefield(mine), "you control it");
            assert!(t.on_battlefield(myr), "indestructible");
            assert!(t.on_battlefield(pw), "not a creature");
            assert_eq!(damage(t, mine), 2);
            // Your own creature as the target takes 1 damage and stays; any opponent's
            // damaged creature is destroyed.
            let mut t = TestGame::new(3);
            let mine = t.battlefield(P0, "Hill Giant");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P2, "Hill Giant");
            let c = t.battlefield(P2, "Hill Giant");
            cast_resolve(&mut t, P0, "Shock", &[obj(a)]);
            cast_resolve(&mut t, P0, "Shock", &[obj(b)]);
            cast_resolve(&mut t, P0, n, &[obj(mine)]);
            assert_eq!(damage(&t, mine), 1);
            assert!(t.on_battlefield(mine));
            assert!(dead(&t, a) && dead(&t, b) && t.on_battlefield(c));
            // Damage dealt last turn doesn't count.
            let mut t = TestGame::new(2);
            let hurt = t.battlefield(P1, "Hill Giant");
            let target = t.battlefield(P1, "Craw Wurm");
            cast_resolve(&mut t, P0, "Shock", &[obj(hurt)]);
            after_turn(&mut t);
            cast_resolve(&mut t, P0, n, &[obj(target)]);
            assert!(dead(&t, target) && t.on_battlefield(hurt), "this turn");
        }),
        // "All creatures and Vehicles lose indestructible until end of turn, then destroy all
        // creatures and Vehicles."
        ("Spectacular Pileup", |t, n| {
            cr!("701.19a", "514.2");
            let k = kinds(t, P1);
            let mine = kinds(t, P0);
            let myr = t.battlefield(P1, "Darksteel Myr");
            let saved = t.battlefield(P0, "Darksteel Myr");
            let monolith = t.battlefield(P1, "Necron Monolith"); // an indestructible Vehicle
            let copter = t.battlefield(P0, "Smuggler's Copter");
            let citadel = t.battlefield(P1, "Darksteel Citadel");
            // An indestructible creature needs no regeneration, but one that lost it does.
            shield(t, saved);
            cast_resolve(t, P0, n, &[]);
            for x in [&k, &mine] {
                x.lost(t, &[x.creature, x.artifact_creature]);
            }
            assert!(dead(t, myr) && dead(t, monolith) && dead(t, copter));
            assert!(t.on_battlefield(citadel) && kw(t, citadel, K::Indestructible));
            assert!(t.on_battlefield(saved) && tapped(t, saved), "regenerated");
            assert!(!kw(t, saved, K::Indestructible), "loses indestructible");
            // A creature that enters later has it.
            let late = t.battlefield(P0, "Darksteel Myr");
            assert!(kw(t, late, K::Indestructible));
            after_turn(t);
            assert!(kw(t, saved, K::Indestructible), "until end of turn");
        }),
        // "All creatures get -2/-2 until end of turn. / Infusion — If you gained life this
        // turn, destroy all creatures instead."
        ("Withering Curse", |t, n| {
            cr!("514.2", "704.5f");
            /// P1's Hill Giant and Darksteel Myr (0/1, indestructible), P0's Hill Giant and
            /// P1's planeswalker.
            fn board(t: &mut TestGame) -> [ObjectId; 4] {
                [
                    t.battlefield(P1, "Hill Giant"),
                    t.battlefield(P1, "Darksteel Myr"),
                    t.battlefield(P0, "Hill Giant"),
                    t.battlefield(P1, "Ajani Goldmane"),
                ]
            }
            // Only the opponent gained life.
            let [g, m, mine, pw] = board(t);
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P1, "Chaplain's Blessing", &[]);
            t.set_step(P0, Step::PrecombatMain);
            assert_eq!(t.life(P1), 25);
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            // The creatures there were then, not one that comes later (CR 611.2c).
            cr!("611.2c");
            crewed_later(t, copter);
            let late = t.battlefield(P1, "Hill Giant");
            assert_eq!((pt(t, g), pt(t, mine)), ((1, 1), (1, 1)));
            assert_eq!(pt(t, late), (3, 3), "a creature that came later");
            assert!(dead(t, m), "toughness -1");
            assert!(t.on_battlefield(pw));
            after_turn(t);
            assert_eq!(pt(t, g), (3, 3), "until end of turn");
            // P0 gained life: every creature is destroyed, and none gets -2/-2.
            let mut t = TestGame::new(2);
            let [g, m, mine, pw] = board(&mut t);
            cast_resolve(&mut t, P0, "Chaplain's Blessing", &[]);
            cast_resolve(&mut t, P0, n, &[]);
            assert!(dead(&t, g) && dead(&t, mine) && t.on_battlefield(pw));
            assert!(t.on_battlefield(m), "indestructible");
            assert_eq!(pt(&mut t, m), (0, 1), "instead");
            // Life gained on an earlier turn.
            let mut t = TestGame::new(2);
            let [g, _, mine, _] = board(&mut t);
            cast_resolve(&mut t, P0, "Chaplain's Blessing", &[]);
            p0_next_main(&mut t);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(
                (pt(&mut t, g), pt(&mut t, mine)),
                ((1, 1), (1, 1)),
                "this turn"
            );
        }),
        // "Choose a creature type. Target player reveals their hand and discards all creature
        // cards of that type. Then destroy all creatures of that type that player controls.
        // They can't be regenerated."
        ("Tsabo's Decree", |t, n| {
            cr!("115.1a", "701.9a", "701.19c", "701.20a", "205.3m");
            let goblin = t.battlefield(P1, "Goblin Piker");
            let shielded = t.battlefield(P1, "Goblin Chieftain");
            let changeling = t.battlefield(P1, "Woodland Changeling");
            let giant = t.battlefield(P1, "Hill Giant");
            let ench = t.battlefield(P1, "Boggart Shenanigans"); // a Goblin, not a creature
            let mine = t.battlefield(P0, "Goblin Piker");
            let hand = [
                "Goblin Piker",
                "Tarfire",
                "Hill Giant",
                "Woodland Changeling",
            ]
            .map(|c| t.hand(P1, c));
            let own = t.hand(P0, "Goblin Piker");
            shield(t, shielded);
            pick_type(t, "Goblin");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[obj(goblin)]);
            assert_eq!(
                revealed(t),
                [
                    "Goblin Piker",
                    "Hill Giant",
                    "Tarfire",
                    "Woodland Changeling"
                ],
                "the whole hand"
            );
            assert_eq!(t.zone(hand[0]), Zone::Graveyard(P1));
            assert_eq!(
                t.zone(hand[1]),
                Zone::Hand(P1),
                "a Goblin card, not a creature"
            );
            assert_eq!(t.zone(hand[2]), Zone::Hand(P1));
            assert_eq!(t.zone(hand[3]), Zone::Graveyard(P1), "every creature type");
            assert_eq!(t.zone(own), Zone::Hand(P0));
            assert!(dead(t, goblin) && dead(t, changeling));
            assert!(dead(t, shielded), "can't be regenerated");
            assert!(t.on_battlefield(giant) && t.on_battlefield(ench));
            assert!(t.on_battlefield(mine), "that player controls");
            // Another type; P0 can be the target.
            let mut t = TestGame::new(2);
            let goblin = t.battlefield(P0, "Goblin Piker");
            let giant = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            pick_type(&mut t, "Giant");
            cast_resolve(&mut t, P0, n, &[pl(P0)]);
            assert!(t.on_battlefield(goblin) && t.on_battlefield(theirs) && dead(&t, giant));
        }),
        // "Destroy all creatures of the creature type of your choice."
        ("Extinction", |t, n| {
            cr!("608.2d", "205.3m");
            let goblin = t.battlefield(P1, "Goblin Piker");
            let shielded = t.battlefield(P1, "Goblin Chieftain");
            let mine = t.battlefield(P0, "Goblin Piker");
            let changeling = t.battlefield(P1, "Woodland Changeling");
            let giant = t.battlefield(P1, "Hill Giant");
            let ench = t.battlefield(P1, "Boggart Shenanigans");
            let core = t.battlefield(P0, "Firdoch Core");
            shield(t, shielded);
            pick_type(t, "Goblin");
            cast_resolve(t, P0, n, &[]);
            let o = last_options(t);
            assert!(o.contains(&"Goblin".into()) && o.contains(&"Time Lord".into()));
            assert!(!o.contains(&"Forest".into()) && !o.contains(&"Equipment".into()));
            assert!(dead(t, goblin) && dead(t, mine) && dead(t, changeling));
            assert!(t.on_battlefield(shielded), "it can be regenerated");
            assert!(t.on_battlefield(giant));
            assert!(
                t.on_battlefield(ench) && t.on_battlefield(core),
                "creatures"
            );
            pick_type(t, "Giant");
            cast_resolve(t, P0, n, &[]);
            assert!(dead(t, giant) && t.on_battlefield(shielded));
        }),
        // "Destroy all creatures and planeswalkers. If it's your turn, scry 2."
        ("Fated Retribution", |t, n| {
            cr!("701.22a");
            let k = kinds(t, P1);
            let mine = kinds(t, P0);
            let myr = t.battlefield(P1, "Darksteel Myr");
            let l = ["Shock", "Forest"].map(|c| t.library_top(P0, c));
            // The Shock to the bottom, the Forest on top.
            t.answer(
                P0,
                DecisionKind::Scry,
                Answer::Split(vec![l[1]], vec![l[0]]),
            );
            cast_resolve(t, P0, n, &[]);
            for x in [&k, &mine] {
                x.lost(t, &[x.creature, x.artifact_creature, x.planeswalker]);
            }
            assert!(t.on_battlefield(myr), "indestructible");
            assert_eq!(scries(t), vec![2]);
            assert_eq!(top(t, P0), l[1]);
            assert_eq!(t.g.player(P0).library[0], l[0]);
            // On the opponent's turn: no scry.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t, P0, n, &[]);
            k.lost(&t, &[k.creature, k.artifact_creature, k.planeswalker]);
            assert!(scries(&t).is_empty());
        }),
        // "Destroy all creatures target opponent controls. You lose 2 life for each creature
        // destroyed this way."
        ("Rain of Daggers", |t, n| {
            cr!("115.1a", "701.8c");
            *t = TestGame::new(3);
            let k = kinds(t, P1); // Hill Giant and Ornithopter are creatures
            t.enter(P1, "Attended Knight");
            t.resolve_all();
            let soldier = tokens(t, P1, "Soldier")[0];
            let knight = t.named_on_battlefield("Attended Knight")[0];
            let myr = t.battlefield(P1, "Darksteel Myr");
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let others = [
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P2, "Hill Giant"),
            ];
            shield(t, ox);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            k.lost(t, &[k.creature, k.artifact_creature]);
            assert!(dead(t, knight) && !t.on_battlefield(soldier));
            assert!(
                t.on_battlefield(myr) && t.on_battlefield(ox),
                "not destroyed"
            );
            assert!(others.iter().all(|i| t.on_battlefield(*i)));
            // Four creatures destroyed.
            assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (12, 20, 20));
            // None: no life lost.
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Darksteel Myr");
            cast_resolve(&mut t, P0, n, &[pl(P1)]);
            assert_eq!(t.life(P0), 20);
        }),
        // "Destroy all creatures you don't control. They can't be regenerated."
        ("Plague Wind", |t, n| {
            cr!("701.19c");
            *t = TestGame::new(3);
            let k = kinds(t, P1);
            let k2 = kinds(t, P2);
            let mine = kinds(t, P0);
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let myr = t.battlefield(P2, "Darksteel Myr");
            // One P0 owns but doesn't control.
            let lent = t.battlefield(P0, "Craw Wurm");
            give(t, lent, P1);
            shield(t, ox);
            cast_resolve(t, P0, n, &[]);
            for x in [&k, &k2] {
                x.lost(t, &[x.creature, x.artifact_creature]);
            }
            mine.lost(t, &[]);
            assert!(dead(t, ox), "can't be regenerated");
            assert!(t.on_battlefield(myr), "indestructible");
            assert_eq!(t.zone(lent), Zone::Graveyard(P0), "you don't control it");
        }),
        // "Choose one — / • Destroy all tokens. / • Destroy all nonland, nontoken permanents."
        ("Crisis of Conscience", |t, n| {
            cr!("700.2a", "111.7");
            /// Each player's nontoken permanents of each kind, and the four tokens: each
            /// player's Soldier and Clue.
            fn board(t: &mut TestGame) -> ([Kinds; 2], Vec<ObjectId>) {
                let k = [kinds(t, P0), kinds(t, P1)];
                for p in [P0, P1] {
                    t.enter(p, "Attended Knight");
                    t.enter(p, "Thraben Inspector");
                }
                t.resolve_all();
                let mut v = all_tokens(t, P0);
                v.extend(all_tokens(t, P1));
                assert_eq!(v.len(), 4);
                (k, v)
            }
            let (k, tok) = board(t);
            cast_modes(t, n, &[0], &[]);
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert!(tok.iter().all(|i| !t.on_battlefield(*i)));
            for x in &k {
                x.lost(t, &[]);
            }
            assert_eq!(t.named_on_battlefield("Attended Knight").len(), 2);
            let mut t = TestGame::new(2);
            let (k, tok) = board(&mut t);
            cast_modes(&mut t, n, &[1], &[]);
            assert!(tok.iter().all(|i| t.on_battlefield(*i)), "nontoken");
            for x in &k {
                let gone: Vec<ObjectId> = x.all().into_iter().filter(|i| *i != x.land).collect();
                x.lost(&t, &gone);
            }
            assert!(t.named_on_battlefield("Attended Knight").is_empty());
        }),
    ]);
}

#[test]
fn vg5_destroy_choose_both_instead() {
    cr!("700.2a", "701.8a", "115.1a", "601.2b");
    cases(&[
        // "Teamwork 4 / Choose one. If this spell was cast using teamwork, choose both
        // instead. / • Destroy target noncreature artifact. / • Target creature you control
        // deals damage equal to its power to target creature an opponent controls."
        ("HULK SMASH!", |t, n| {
            cr!("702.194a", "702.194b", "120.3e");
            /// Casts it with or without teamwork.
            fn smash(t: &mut TestGame, n: &str, team: bool, m: &[usize], to: &[ObjectId]) {
                t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(team));
                cast_modes(t, n, m, &es(to));
            }
            // Without teamwork: one mode, no creature tapped.
            let k = kinds(t, P1);
            let hulk = t.battlefield(P0, "Zombie Goliath"); // 4/3
            smash(t, n, false, &[0], &[k.artifact]);
            aims(
                t,
                &[k.artifact],
                &[k.artifact_creature, k.creature, k.enchantment, k.land],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            k.lost(t, &[k.artifact]);
            assert!(!tapped(t, hulk));
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let hulk = t.battlefield(P0, "Rhox War Monk"); // 3/4, lifelink
            let wall = t.battlefield(P1, "Wall of Stone"); // 0/8
            smash(&mut t, n, false, &[1], &[hulk, wall]);
            aims_at(&t, 0, &[hulk], &[wall, k.creature, k.artifact]);
            aims_at(
                &t,
                1,
                &[wall, k.creature, k.artifact_creature],
                &[hulk, k.artifact],
            );
            assert_eq!((damage(&t, wall), damage(&t, hulk)), (3, 0));
            assert_eq!(t.life(P0), 23, "the creature deals the damage");
            k.lost(&t, &[]);
            // With it: both modes, creatures with total power 4 tapped.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let hulk = t.battlefield(P0, "Zombie Goliath");
            let wall = t.battlefield(P1, "Wall of Stone");
            smash(&mut t, n, true, &[0, 1], &[k.artifact, hulk, wall]);
            assert!(tapped(&t, hulk), "the teamwork cost");
            assert_eq!(target_choices(&t, P0).len(), 3, "both modes' targets");
            assert_eq!((damage(&t, wall), damage(&t, hulk)), (4, 0));
            k.lost(&t, &[k.artifact]);
            // Total power 3 can't pay teamwork 4: one mode.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let giant = t.battlefield(P0, "Hill Giant");
            smash(&mut t, n, true, &[0], &[k.artifact]);
            assert!(!tapped(&t, giant));
            assert_eq!(modes_asked(&t).1, 1);
            k.lost(&t, &[k.artifact]);
        }),
        // "Choose one. If you descended this turn, you may choose both instead. / • Destroy
        // target creature or planeswalker. / • Destroy target noncreature, nonland permanent
        // with mana value 1 or less."
        ("Molten Collapse", |t, n| {
            cr!("700.11", "202.3a");
            // P0 hasn't descended: an opponent's creature card, an instant card and a token
            // put into graveyards don't count.
            ruling!(
                "Molten Collapse",
                "Tokens are not cards, and while tokens are put into the graveyard before ceasing to exist, that action doesn't count as a player having descended."
            );
            let k = kinds(t, P1);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            kill(t, theirs);
            t.enter(P0, "Attended Knight");
            t.resolve_all();
            let knight = t.named_on_battlefield("Attended Knight")[0];
            let soldier = tokens(t, P0, "Soldier")[0];
            kill(t, soldier); // into P0's graveyard, briefly
            cast_resolve(t, P0, "Shock", &[pl(P1)]);
            cast_modes(t, n, &[0], &[obj(k.planeswalker)]);
            aims(
                t,
                &[knight, k.creature, k.artifact_creature, k.planeswalker],
                &[k.artifact, k.enchantment, k.land],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            k.lost(t, &[k.planeswalker]);
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1); // Mind Stone and Intangible Virtue have mana value 2
            let ring = t.battlefield(P1, "Sol Ring"); // 1
            let lotus = t.battlefield(P0, "Black Lotus"); // 0
            let seat = t.battlefield(P1, "Seat of the Synod"); // 0, a land
            let stone = t.battlefield(P1, "Oblivion Stone"); // 3
            cast_modes(&mut t, n, &[1], &[obj(ring)]);
            aims(
                &t,
                &[ring, lotus],
                &[
                    stone,
                    seat,
                    k.artifact,
                    k.enchantment,
                    k.artifact_creature,
                    k.creature,
                ],
            );
            assert_eq!(modes_asked(&t).1, 1, "choose one");
            assert!(dead(&t, ring) && t.on_battlefield(lotus));
            k.lost(&t, &[]);
            // Descended: both, or still one.
            fn descend(t: &mut TestGame) {
                let c = t.battlefield(P0, "Grizzly Bears");
                kill(t, c);
            }
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let ring = t.battlefield(P1, "Sol Ring");
            descend(&mut t);
            cast_modes(&mut t, n, &[0, 1], &[obj(k.creature), obj(ring)]);
            let (lo, hi, _) = modes_asked(&t);
            assert_eq!((lo, hi), (1, 2), "may choose both");
            assert!(dead(&t, ring));
            k.lost(&t, &[k.creature]);
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let ring = t.battlefield(P1, "Sol Ring");
            descend(&mut t);
            cast_modes(&mut t, n, &[1], &[obj(ring)]);
            assert!(dead(&t, ring));
            k.lost(&t, &[]);
            // Descended on an earlier turn.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let ring = t.battlefield(P1, "Sol Ring");
            descend(&mut t);
            p0_next_main(&mut t);
            cast_modes(&mut t, n, &[1], &[obj(ring)]);
            assert_eq!(modes_asked(&t).1, 1, "this turn");
            assert!(dead(&t, ring));
            k.lost(&t, &[]);
        }),
    ]);
}

#[test]
fn vg5_destroy_modes_with_counterspells_and_bounce() {
    cr!("700.2a", "700.2c", "701.8a", "115.1a", "608.2c");
    cases(&[
        // "Choose one — / • Counter target multicolored spell. / • Destroy target
        // multicolored permanent."
        ("Null Elemental Blast", |t, n| {
            cr!("701.6a", "105.2b");
            let bolt = p1_casts(t, "Lightning Bolt", &[pl(P0)]);
            let helix = p1_casts(t, "Lightning Helix", &[pl(P0)]);
            let wolf = t.battlefield(P1, "Watchwolf");
            respond(t, n, 0, helix);
            aims(t, &[helix], &[bolt, wolf]);
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert_eq!(t.zone(helix), Zone::Graveyard(P1), "countered");
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            t.resolve_all();
            assert_eq!(t.life(P0), 17, "the Bolt still resolves");
            assert!(t.on_battlefield(wolf));
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let wolf = t.battlefield(P1, "Watchwolf");
            let hybrid = t.battlefield(P0, "Kitchen Finks");
            let oath = t.battlefield(P1, "Oath of Ajani");
            let taiga = t.battlefield(P1, "Taiga");
            let helix = p1_casts(&mut t, "Lightning Helix", &[pl(P0)]);
            respond(&mut t, n, 1, oath);
            aims(
                &t,
                &[wolf, hybrid, oath],
                &[k.creature, k.artifact, taiga, helix],
            );
            assert!(dead(&t, oath) && t.on_battlefield(wolf));
            t.resolve_all();
            assert_eq!(t.life(P0), 17, "nothing was countered");
        }),
        // "Choose one — / • Return target multicolored permanent card with mana value 3 or
        // less from your graveyard to the battlefield tapped. / • Counter target instant or
        // sorcery spell. / • Destroy target creature or planeswalker with mana value 3 or
        // less."
        ("Obscura Charm", |t, n| {
            cr!("701.6a", "105.2b", "110.4a");
            let monk = t.graveyard(P0, "Rhox War Monk"); // mana value 3
            let wolf = t.graveyard(P0, "Watchwolf");
            let rhino = t.graveyard(P0, "Siege Rhino"); // mana value 4
            let bears = t.graveyard(P0, "Grizzly Bears");
            let helix = t.graveyard(P0, "Lightning Helix");
            let theirs = t.graveyard(P1, "Watchwolf");
            cast_modes(t, n, &[0], &[obj(monk)]);
            aims(t, &[monk, wolf], &[rhino, bears, helix, theirs]);
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert!(t.on_battlefield(monk) && tapped(t, monk));
            assert_eq!(t.obj_now(monk).controller, P0);
            assert_eq!(t.zone(wolf), Zone::Graveyard(P0));
            // Counter an instant; a creature spell can't be the target.
            let mut t = TestGame::new(2);
            let viper = p1_casts(&mut t, "Ambush Viper", &[]);
            let bolt = p1_casts(&mut t, "Lightning Bolt", &[pl(P0)]);
            respond(&mut t, n, 1, bolt);
            aims(&t, &[bolt], &[viper]);
            assert_eq!(t.zone(bolt), Zone::Graveyard(P1));
            t.resolve_all();
            assert_eq!(t.life(P0), 20, "countered");
            assert!(t.on_battlefield(viper));
            // A sorcery spell too.
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            let sign = p1_casts(&mut t, "Divination", &[]);
            respond(&mut t, n, 1, sign);
            t.resolve_all();
            assert_eq!(t.hand_size(P1), 0, "countered");
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1); // creature and planeswalker of mana value 4
            let monk = t.battlefield(P1, "Rhox War Monk");
            let jace = t.battlefield(P1, "Jace Beleren"); // mana value 3
            cast_modes(&mut t, n, &[2], &[obj(jace)]);
            aims(
                &t,
                &[monk, jace, k.artifact_creature],
                &[
                    k.creature,
                    k.planeswalker,
                    k.artifact,
                    k.enchantment,
                    k.land,
                ],
            );
            assert!(dead(&t, jace));
            cast_modes(&mut t, n, &[2], &[obj(monk)]);
            assert!(dead(&t, monk));
            k.lost(&t, &[]);
        }),
        // "Choose one — / • Destroy target creature with mana value 3 or less. / • Return
        // target creature to its owner's hand."
        ("Tyrant's Scorn", |t, n| {
            cr!("202.3e");
            let k = kinds(t, P1);
            let monk = t.battlefield(P1, "Rhox War Monk"); // mana value 3
                                                           // Hangarback Walker ({X}{X}) cast with X = 2: its mana value is 0 now.
            ruling!(
                "Tyrant's Scorn",
                "If a creature on the battlefield has {X} in its mana cost, X is considered to be 0."
            );
            t.lands(P0, "Wastes", 2);
            cast_x(t, "Hangarback Walker", 2, &[]);
            let walker = t.named_on_battlefield("Hangarback Walker")[0];
            assert_eq!(pt(t, walker), (2, 2));
            cast_modes(t, n, &[0], &[obj(monk)]);
            aims(
                t,
                &[monk, walker, k.artifact_creature],
                &[
                    k.creature,
                    k.artifact,
                    k.enchantment,
                    k.planeswalker,
                    k.land,
                ],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert!(dead(t, monk));
            // To its owner's hand, whoever controls it, whatever its mana value.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            give(&mut t, k.creature, P0);
            cast_modes(&mut t, n, &[1], &[obj(k.creature)]);
            aims(
                &t,
                &[k.creature, k.artifact_creature],
                &[k.artifact, k.enchantment, k.planeswalker, k.land],
            );
            assert_eq!(t.zone(k.creature), Zone::Hand(P1));
            k.lost(&t, &[k.creature]);
        }),
        // "Choose one — / • Destroy target red permanent. / • Return target Mountain to its
        // owner's hand."
        ("Flash Flood", |t, n| {
            cr!("105.2", "305.6");
            let k = kinds(t, P1); // Hill Giant is red
            let moon = t.battlefield(P0, "Goblin War Drums");
            let mountain = t.battlefield(P1, "Mountain");
            cast_modes(t, n, &[0], &[obj(moon)]);
            aims(
                t,
                &[k.creature, moon],
                &[k.artifact, k.enchantment, k.planeswalker, k.land, mountain],
            );
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert!(dead(t, moon));
            cast_modes(t, n, &[0], &[obj(k.creature)]);
            k.lost(t, &[k.creature]);
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let mountain = t.battlefield(P1, "Mountain");
            let taiga = t.battlefield(P1, "Taiga");
            give(&mut t, taiga, P0);
            cast_modes(&mut t, n, &[1], &[obj(taiga)]);
            aims(&t, &[mountain, taiga], &[k.land, k.creature]);
            assert_eq!(t.zone(taiga), Zone::Hand(P1), "its owner's hand");
            assert!(t.on_battlefield(mountain));
            k.lost(&t, &[]);
        }),
        // "Choose one — / • Return target permanent to its owner's hand. / • Destroy target
        // nonblack creature. It can't be regenerated. / • Destroy target artifact."
        ("Crosis's Charm", |t, n| {
            cr!("701.19c");
            let k = kinds(t, P1);
            give(t, k.land, P0);
            cast_modes(t, n, &[0], &[obj(k.land)]);
            offers(t, &es(&k.all()), &[pl(P0), pl(P1)]);
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert_eq!(t.zone(k.land), Zone::Hand(P1), "its owner's hand");
            k.lost(t, &[k.land]);
            // A regeneration shield doesn't save the creature.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            let black = t.battlefield(P1, "Zombie Goliath");
            cast_resolve(&mut t, P1, "Regenerate", &[obj(k.creature)]);
            cast_modes(&mut t, n, &[1], &[obj(k.creature)]);
            aims(
                &t,
                &[k.creature, k.artifact_creature],
                &[black, k.artifact, k.enchantment, k.planeswalker, k.land],
            );
            assert!(dead(&t, k.creature), "can't be regenerated");
            // The last mode doesn't say so: a regenerated artifact stays, tapped.
            let mut t = TestGame::new(2);
            let k = kinds(&mut t, P1);
            cast_modes(&mut t, n, &[2], &[obj(k.artifact)]);
            aims(
                &t,
                &[k.artifact, k.artifact_creature],
                &[k.creature, k.enchantment, k.planeswalker, k.land],
            );
            k.lost(&t, &[k.artifact]);
            cast_resolve(&mut t, P1, "Regenerate", &[obj(k.artifact_creature)]);
            cast_modes(&mut t, n, &[2], &[obj(k.artifact_creature)]);
            assert!(t.on_battlefield(k.artifact_creature), "regenerated");
            assert!(tapped(&t, k.artifact_creature));
        }),
        // "Choose one — / • Destroy target attacking creature. / • Airbend target creature
        // you control."
        ("Airbender's Reversal", |t, n| {
            cr!("508.1k", "701.65a");
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Hill Giant");
            let home = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            declare(t, &[(a, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            cast_modes(t, n, &[0], &[obj(a)]);
            aims(t, &[a], &[home, mine]);
            assert_eq!(modes_asked(t).1, 1, "choose one");
            assert!(dead(t, a) && t.on_battlefield(home));
            // Exiled; its owner may cast it for {2}.
            let mut t = TestGame::new(2);
            let mine = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let virtue = t.battlefield(P0, "Intangible Virtue");
            cast_modes(&mut t, n, &[1], &[obj(mine)]);
            aims(&t, &[mine], &[theirs, virtue]);
            assert_eq!(
                modes_asked(&t).2,
                vec![1],
                "no attacking creature to destroy"
            );
            assert_eq!(t.zone(mine), Zone::Exile);
            let card = t.g.current(mine);
            let air = CastMethod::Alternative(mtg_engine::kwa::bending::AIRBEND_METHOD);
            t.lands(P0, "Wastes", 1);
            assert!(
                t.cast(P0, card).method(air.clone()).try_go().is_err(),
                "{{2}}"
            );
            t.lands(P0, "Wastes", 1);
            t.cast(P0, card).method(air).go();
            t.resolve_all();
            assert!(t.on_battlefield(card));
            assert_eq!(untapped(&t, P0, "Wastes"), 0);
        }),
    ]);
}
