//! verified-gap-2 (chunk A): activated abilities that deal damage to attacking or
//! blocking creatures ("target attacking creature with flying", "target attacking or
//! blocking Spirit", "target creature blocking it", "target creature it's blocking",
//! "target blocking creature", "each attacking creature without flying", "each attacking
//! or blocking creature target player controls"), with their activation restrictions.
//! Each row sets up a combat with decoys (a creature not in combat, one in combat that
//! the restriction excludes) and checks the damage (CR 120.3, 506.4, 508.1, 509.1).

use super::vg2a_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Activates `src`'s ability containing `text` for P0 targeting `target`; checks the
/// choice offered `target` and none of `not`, and resolves it.
fn hit(t: &mut TestGame, src: ObjectId, text: &str, target: ObjectId, not: &[ObjectId]) {
    act(t, P0, src, text, &[o(target)]).expect("activating");
    offers(t, P0, &[target], not);
    t.resolve_all();
}

#[test]
fn vg2a_damage_to_attackers() {
    cr!("602.2", "120.3", "115.1", "508.1", "508.1k");
    let rows: &[Row] = &[
        ("Femeref Archers", || {
            // "{T}: ~ deals 4 damage to target attacking creature with flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Femeref Archers");
            let a = t.battlefield(P1, "Air Elemental");
            let g = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Wind Drake");
            p0_blocks(&mut t, &[a, g], &[]);
            hit(&mut t, s, "4 damage", a, &[g, idle]);
            assert!(!t.on_battlefield(a), "4 damage kills the 4/4");
        }),
        ("Ben-Ben, Akki Hermit", || {
            // "{T}: Ben-Ben deals damage to target attacking creature equal to the number
            // of untapped Mountains you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ben-Ben, Akki Hermit");
            t.lands(P0, "Mountain", 2);
            let tapped = t.battlefield(P0, "Mountain");
            t.g.tap(tapped);
            t.battlefield(P1, "Mountain");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            p0_blocks(&mut t, &[w], &[]);
            hit(&mut t, s, "damage", w, &[idle]);
            assert_eq!(marked(&t, w), 2, "two untapped Mountains of yours");
        }),
        ("Balduvian Trading Post", || {
            // "{1}, {T}: ~ deals 1 damage to target attacking creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Balduvian Trading Post");
            pay(&mut t, P0, "1");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            p0_blocks(&mut t, &[w], &[]);
            hit(&mut t, s, "damage", w, &[idle]);
            assert_eq!(marked(&t, w), 1);
        }),
        ("Leonin Bladetrap", || {
            // "{2}, Sacrifice ~: It deals 2 damage to each attacking creature without
            // flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Leonin Bladetrap");
            pay(&mut t, P0, "2");
            let w = t.battlefield(P1, "Craw Wurm");
            let d = t.battlefield(P1, "Air Elemental");
            let idle = t.battlefield(P1, "Hill Giant");
            p0_blocks(&mut t, &[w, d], &[]);
            act(&mut t, P0, s, "each attacking", &[]).unwrap();
            assert!(t.in_graveyard(P0, "Leonin Bladetrap"));
            t.resolve_all();
            assert_eq!((marked(&t, w), marked(&t, d), marked(&t, idle)), (2, 0, 0));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_damage_to_attackers_or_blockers() {
    cr!("602.2", "120.3", "115.1", "508.1", "509.1", "602.5");
    let rows: &[Row] = &[
        ("Soldier Replica", || {
            // "{1}{W}, Sacrifice ~: It deals 3 damage to target attacking or blocking
            // creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Soldier Replica");
            pay(&mut t, P0, "1W");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            p0_blocks(&mut t, &[w], &[]);
            hit(&mut t, s, "3 damage", w, &[idle]);
            assert_eq!(marked(&t, w), 3);
            assert!(t.in_graveyard(P0, "Soldier Replica"));
        }),
        ("Duergar Assailant", || {
            // "Sacrifice ~: It deals 1 damage to target attacking or blocking creature."
            // (a blocker this time)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Duergar Assailant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[b], &[(w, b)]);
            hit(&mut t, s, "1 damage", w, &[idle]);
            offers(&t, P0, &[b], &[]);
            assert_eq!(marked(&t, w), 1);
        }),
        ("Ballista Squad", || {
            // "{X}{W}, {T}: ~ deals X damage to target attacking or blocking creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ballista Squad");
            pay(&mut t, P0, "3W");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            p0_blocks(&mut t, &[w], &[]);
            x_is(&mut t, P0, 3);
            hit(&mut t, s, "x damage", w, &[idle]);
            assert_eq!(marked(&t, w), 3);
        }),
        ("Harpoon Sniper", || {
            // "{W}, {T}: ~ deals X damage to target attacking or blocking creature, where X
            // is the number of Merfolk you control."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Harpoon Sniper");
            pay(&mut t, P0, "W");
            t.battlefield(P0, "Sworn Guardian");
            t.battlefield(P1, "Sworn Guardian");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            p0_blocks(&mut t, &[w], &[]);
            hit(&mut t, s, "damage", w, &[idle]);
            assert_eq!(marked(&t, w), 2, "two Merfolk of yours");
        }),
        ("Venomspout Brackus", || {
            // "{1}{G}, {T}: ~ deals 5 damage to target attacking or blocking creature with
            // flying."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Venomspout Brackus");
            pay(&mut t, P0, "1G");
            let a = t.battlefield(P1, "Air Elemental");
            let g = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Wind Drake");
            p0_blocks(&mut t, &[a, g], &[]);
            hit(&mut t, s, "5 damage", a, &[g, idle]);
            assert!(!t.on_battlefield(a));
        }),
        ("Takeno's Cavalry", || {
            // "{T}: ~ deals 1 damage to target attacking or blocking Spirit."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Takeno's Cavalry");
            let k = t.battlefield(P1, "River Kaijin");
            let g = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "River Kaijin");
            p0_blocks(&mut t, &[k, g], &[]);
            hit(&mut t, s, "spirit", k, &[g, idle]);
            assert_eq!(marked(&t, k), 1);
        }),
        ("Catapult Squad", || {
            // "Tap two untapped Soldiers you control: ~ deals 2 damage to target attacking
            // or blocking creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Catapult Squad");
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            p0_blocks(&mut t, &[w], &[]);
            assert!(refused(&mut t, P0, s, "2 damage", &[o(w)]), "one Soldier");
            let sol = t.battlefield(P0, "Independent Troops");
            // Not a creature that isn't attacking or blocking (the Bears).
            hit(&mut t, s, "2 damage", w, &[b]);
            assert!(t.obj_now(s).tapped && t.obj_now(sol).tapped && !t.obj_now(b).tapped);
            assert_eq!(marked(&t, w), 2);
        }),
        ("Sawback Manticore", || {
            // "{1}: ~ deals 2 damage to target attacking or blocking creature. Activate only
            // if ~ is attacking or blocking and only once each turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sawback Manticore");
            pay(&mut t, P0, "11");
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[b], &[(w, b)]);
            assert!(
                refused(&mut t, P0, s, "2 damage", &[o(w)]),
                "the Manticore isn't attacking or blocking"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sawback Manticore");
            pay(&mut t, P0, "11");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle2 = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[s], &[(w, s)]);
            hit(&mut t, s, "2 damage", w, &[idle2]);
            assert_eq!(marked(&t, w), 2);
            assert!(
                refused(&mut t, P0, s, "2 damage", &[o(w)]),
                "once each turn"
            );
            let _ = idle;
        }),
        ("Brigid, Hero of Kinsbaile", || {
            // "{T}: Brigid deals 2 damage to each attacking or blocking creature target
            // player controls."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Brigid, Hero of Kinsbaile");
            let g = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Rotted Hystrix");
            let mine = t.battlefield(P0, "Kalonian Tusker");
            p0_blocks(&mut t, &[g, w], &[(mine, w)]);
            act(&mut t, P0, s, "each attacking", &[Entity::Player(P1)]).unwrap();
            let c = offered(&t, P0);
            assert!(c.iter().all(|e| matches!(e, Entity::Player(_))), "a player");
            t.resolve_all();
            assert_eq!((marked(&t, g), marked(&t, idle)), (2, 0));
            assert_eq!(marked(&t, mine), 0, "your blocker: not the target player's");
            assert!(t.on_battlefield(w));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_damage_to_blockers() {
    cr!("602.2", "120.3", "115.1", "509.1", "509.1g");
    let rows: &[Row] = &[
        ("Flowstone Salamander", || {
            // "{R}: ~ deals 1 damage to target creature blocking it."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Flowstone Salamander");
            pay(&mut t, P0, "R");
            let other = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Rotted Hystrix");
            blocked(&mut t, &[s, other], &[(w, s), (g, other)]);
            hit(&mut t, s, "blocking it", w, &[g, idle, other]);
            assert_eq!(marked(&t, w), 1);
        }),
        ("Godo's Irregulars", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Godo's Irregulars");
            pay(&mut t, P0, "R");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[s], &[(w, s)]);
            hit(&mut t, s, "blocking it", w, &[idle]);
            assert_eq!(marked(&t, w), 1);
        }),
        ("War-Torch Goblin", || {
            // "{R}, Sacrifice ~: It deals 2 damage to target blocking creature."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "War-Torch Goblin");
            pay(&mut t, P0, "R");
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[b], &[(w, b)]);
            hit(&mut t, s, "blocking", w, &[b, idle]);
            assert_eq!(marked(&t, w), 2);
        }),
        ("Tinder Wall", || {
            // "{R}, Sacrifice ~: It deals 2 damage to target creature it's blocking."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tinder Wall");
            let other = t.battlefield(P0, "Grizzly Bears");
            pay(&mut t, P0, "R");
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Rotted Hystrix");
            p0_blocks(&mut t, &[w, g], &[(s, w), (other, g)]);
            hit(&mut t, s, "blocking", w, &[g, idle]);
            assert_eq!(marked(&t, w), 2);
            assert!(t.in_graveyard(P0, "Tinder Wall"));
        }),
    ];
    run_rows(rows);
}
