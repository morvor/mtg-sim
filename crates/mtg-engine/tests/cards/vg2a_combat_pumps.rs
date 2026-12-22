//! verified-gap-2 (chunk A): activated abilities that pump or grant something to a
//! target creature in or around combat ("target attacking creature", "target blocking
//! creature", "target green creature blocking ~", "Activate only during combat and only
//! if defending player controls ..."), and grants with riders that play out later (can't
//! be blocked, "sacrifice it at the beginning of the next end step", firebending,
//! flashback, a granted triggered ability). Each row checks the attacking/blocking
//! restriction with decoys (CR 506.4, 508.1, 509.1), the activation condition, and the
//! result.

use super::vg2a_common::*;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg2a_attacking_and_blocking_targets() {
    cr!("602.2", "115.1", "611.2a", "514.2", "508.1", "509.1");
    let rows: &[Row] = &[
        ("Infantry Veteran", || {
            // "{T}: Target attacking creature gets +1/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Infantry Veteran");
            let b = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Savannah Lions");
            let o = t.battlefield(P1, "Hill Giant");
            attacking(&mut t, &[b]);
            pump_target(&mut t, P0, s, "+1/+1", b, &[idle, o, s], (1, 1), &[]);
            assert_eq!(t.life(P1), 17, "the 3/3 dealt 3");
        }),
        ("Anointer of Champions", || {
            // The same ability: the opponent's creatures aren't attacking.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Anointer of Champions");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Grizzly Bears");
            attacking(&mut t, &[b]);
            pump_target(&mut t, P0, s, "+1/+1", b, &[o], (1, 1), &[]);
        }),
        ("Kithkin Daggerdare", || {
            // "{G}, {T}: Target attacking creature gets +2/+2 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kithkin Daggerdare");
            let l = pay(&mut t, P0, "G");
            let b = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Hill Giant");
            attacking(&mut t, &[b]);
            pump_target(&mut t, P0, s, "+2/+2", b, &[idle], (2, 2), &[]);
            assert!(all_tapped(&t, &l) && t.obj_now(s).tapped);
            assert_eq!(t.life(P1), 16);
        }),
        ("Sword Dancer", || {
            // "{W}{W}: Target attacking creature gets -1/-0 until end of turn." (the
            // opponent's attacker)
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sword Dancer");
            pay(&mut t, P0, "WW");
            let g = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Craw Wurm");
            p0_blocks(&mut t, &[g], &[]);
            pump_target(&mut t, P0, s, "-1/-0", g, &[idle, s], (-1, 0), &[]);
            assert_eq!(t.life(P0), 18, "the Giant dealt 2");
        }),
        ("Quicksand", || {
            // "{T}, Sacrifice ~: Target attacking creature without flying gets -1/-2 until
            // end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Quicksand");
            let g = t.battlefield(P1, "Hill Giant");
            let d = t.battlefield(P1, "Wind Drake");
            let idle = t.battlefield(P1, "Craw Wurm");
            p0_blocks(&mut t, &[g, d], &[]);
            act(&mut t, P0, s, "-1/-2", &[Entity::Object(g)]).unwrap();
            offers(&t, P0, &[g], &[d, idle]);
            assert!(t.in_graveyard(P0, "Quicksand"), "sacrificed");
            t.resolve_all();
            assert_eq!(t.pt(g), (2, 1));
        }),
        ("Elven Palisade", || {
            // "Sacrifice a Forest: Target attacking creature gets -3/-0 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elven Palisade");
            let m = t.battlefield(P0, "Mountain");
            t.battlefield(P1, "Forest");
            let g = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Craw Wurm");
            p0_blocks(&mut t, &[g], &[]);
            assert!(
                refused(&mut t, P0, s, "-3/-0", &[Entity::Object(g)]),
                "no Forest of yours"
            );
            let f = t.battlefield(P0, "Forest");
            pump_target(&mut t, P0, s, "-3/-0", g, &[idle], (-3, 0), &[]);
            assert!(
                !t.on_battlefield(f) && t.on_battlefield(m),
                "sacrificed the Forest"
            );
            assert_eq!(t.life(P0), 20, "a 0/3 deals no damage");
        }),
        ("Elven Fortress", || {
            // "{1}{G}: Target blocking creature gets +0/+1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Elven Fortress");
            pay(&mut t, P0, "1G");
            let g = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P0, "Craw Wurm");
            let idle = t.battlefield(P0, "Grizzly Bears");
            p0_blocks(&mut t, &[g], &[(w, g)]);
            pump_target(&mut t, P0, s, "+0/+1", w, &[g, idle], (0, 1), &[]);
        }),
        ("Kithkin Shielddare", || {
            // "{W}, {T}: Target blocking creature gets +2/+2 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kithkin Shielddare");
            pay(&mut t, P0, "W");
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Savannah Lions");
            p0_blocks(&mut t, &[g], &[(b, g)]);
            act(&mut t, P0, s, "+2/+2", &[Entity::Object(b)]).unwrap();
            offers(&t, P0, &[b], &[g, idle, s]);
            t.resolve_all();
            assert_eq!(t.pt(b), (4, 4));
            t.advance_to(P1, Step::EndOfCombat);
            assert!(t.on_battlefield(b), "the 4/4 survives the Giant");
            assert!(!t.on_battlefield(g), "and kills it");
        }),
        ("Rabid Rats", || {
            // "{T}: Target blocking creature gets -1/-1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rabid Rats");
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let idle = t.battlefield(P1, "Hill Giant");
            blocked(&mut t, &[b], &[(w, b)]);
            pump_target(&mut t, P0, s, "-1/-1", w, &[b, idle], (-1, -1), &[]);
        }),
        ("Earthlore", || {
            // "Enchant land you control / Tap enchanted land: Target blocking creature gets
            // +1/+2 until end of turn. Activate only if enchanted land is untapped."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Earthlore");
            let f = t.battlefield(P0, "Forest");
            attach(&mut t, s, f);
            let g = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Savannah Lions");
            p0_blocks(&mut t, &[g], &[(b, g)]);
            act(&mut t, P0, s, "+1/+2", &[Entity::Object(b)]).unwrap();
            offers(&t, P0, &[b], &[g, idle]);
            assert!(t.obj_now(f).tapped, "tapped the enchanted land");
            t.resolve_all();
            assert_eq!(t.pt(b), (3, 4));
            assert!(
                refused(&mut t, P0, s, "+1/+2", &[Entity::Object(b)]),
                "the enchanted land is tapped"
            );
            t.advance_to(P1, Step::EndOfCombat);
            assert!(t.on_battlefield(b), "the 3/4 survives the Giant's 3 damage");
            assert_eq!(t.obj_now(b).damage, 3);
            assert!(!t.on_battlefield(g), "and deals it 3");
        }),
        ("Barbed-Back Wurm", || {
            // "{B}: Target green creature blocking ~ gets -1/-1 until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Barbed-Back Wurm");
            pay(&mut t, P0, "B");
            let other = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let tusker = t.battlefield(P1, "Kalonian Tusker");
            blocked(&mut t, &[s, other], &[(b, s), (g, s), (tusker, other)]);
            act(&mut t, P0, s, "-1/-1", &[Entity::Object(b)]).unwrap();
            offers(&t, P0, &[b], &[g, tusker, other]);
            t.resolve_all();
            assert_eq!(t.pt(b), (1, 1));
            assert_eq!(t.pt(tusker), (3, 3));
        }),
        ("Totentanz, Swarm Piper", || {
            // "{1}{B}: Target attacking Rat you control gains deathtouch until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Totentanz, Swarm Piper");
            pay(&mut t, P0, "1B");
            let r = t.battlefield(P0, "Muck Rats");
            let b = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Gutter Skulk");
            attacking(&mut t, &[r, b]);
            pump_target(
                &mut t,
                P0,
                s,
                "deathtouch",
                r,
                &[b, idle],
                (0, 0),
                &[K::Deathtouch],
            );
        }),
        ("Ulrich's Kindred", || {
            // "{3}{G}: Target attacking Wolf or Werewolf gains indestructible until end of
            // turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ulrich's Kindred");
            pay(&mut t, P0, "3G");
            let w = t.battlefield(P0, "Russet Wolves");
            let ww = t.battlefield(P0, "Werewolf Pack Leader");
            let b = t.battlefield(P0, "Grizzly Bears");
            let idle = t.battlefield(P0, "Thornhide Wolves");
            attacking(&mut t, &[w, ww, b]);
            act(&mut t, P0, s, "indestructible", &[Entity::Object(ww)]).unwrap();
            offers(&t, P0, &[w, ww], &[b, idle, s]);
            t.resolve_all();
            assert!(t.obj_now(ww).has_keyword(K::Indestructible));
            assert!(!t.obj_now(w).has_keyword(K::Indestructible));
            t.g.destroy(ww, None);
            t.settle();
            assert!(t.on_battlefield(ww));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_combat_only_activations() {
    cr!("602.2", "602.5", "115.1", "506.2", "611.2a", "603.7a");
    let rows: &[Row] = &[
        ("Heart Wolf", || {
            // "{T}: Target Dwarf creature gets +2/+0 and gains first strike until end of
            // turn. When that creature leaves the battlefield this turn, sacrifice ~.
            // Activate only during combat."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Heart Wolf");
            let d = t.battlefield(P0, "Dwarven Trader");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                refused(&mut t, P0, s, "dwarf", &[Entity::Object(d)]),
                "main phase"
            );
            t.set_step(P0, Step::BeginningOfCombat);
            act(&mut t, P0, s, "dwarf", &[Entity::Object(d)]).unwrap();
            offers(&t, P0, &[d], &[b]);
            t.resolve_all();
            assert_eq!(t.pt(d), (3, 1));
            assert!(t.obj_now(d).has_keyword(K::FirstStrike));
            t.g.destroy(d, None);
            t.resolve_all();
            assert!(
                t.in_graveyard(P0, "Heart Wolf"),
                "sacrificed when the Dwarf left"
            );
        }),
        ("Kjeldoran Guard", || {
            // "{T}: Target creature gets +1/+1 until end of turn. When that creature leaves
            // the battlefield this turn, sacrifice ~. Activate only during combat and only
            // if defending player controls no snow lands."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Kjeldoran Guard");
            let b = t.battlefield(P0, "Grizzly Bears");
            let snow = t.battlefield(P1, "Snow-Covered Forest");
            t.battlefield(P0, "Snow-Covered Island");
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[Entity::Object(b)]),
                "main phase"
            );
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(
                refused(&mut t, P0, s, "+1/+1", &[Entity::Object(b)]),
                "the defending player controls a snow land"
            );
            t.g.destroy(snow, None);
            t.settle();
            let a = t.battlefield(P1, "Mind Stone");
            let o = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "+1/+1", &[Entity::Object(b)]).unwrap();
            offers(&t, P0, &[b, o], &[a]);
            t.resolve_all();
            assert_eq!(t.pt(b), (3, 3));
            assert!(t.on_battlefield(s));
            t.g.destroy(b, None);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Kjeldoran Guard"), "sacrificed");
        }),
        ("Arcum's Sleigh", || {
            // "{2}, {T}: Target creature gains vigilance until end of turn. Activate only
            // during combat and only if defending player controls a snow land."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Arcum's Sleigh");
            pay(&mut t, P0, "2");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Snow-Covered Island");
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(
                refused(&mut t, P0, s, "vigilance", &[Entity::Object(b)]),
                "the defending player controls no snow land (yours doesn't count)"
            );
            t.battlefield(P1, "Snow-Covered Forest");
            t.set_step(P0, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "vigilance", &[Entity::Object(b)]),
                "main phase"
            );
            t.set_step(P0, Step::BeginningOfCombat);
            let a = t.battlefield(P1, "Mind Stone");
            pump_target(&mut t, P0, s, "vigilance", b, &[a], (0, 0), &[K::Vigilance]);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2a_grants_with_riders() {
    cr!("602.2", "115.1", "611.2a", "509.1b", "603.7a", "702.34a", "702.189a");
    let rows: &[Row] = &[
        ("Marchesa's Smuggler", || {
            // "{1}{U}{R}: Target creature you control gains haste until end of turn and
            // can't be blocked this turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Marchesa's Smuggler");
            pay(&mut t, P0, "1UR");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "haste", &[Entity::Object(b)]).unwrap();
            offers(&t, P0, &[b, s], &[g]);
            t.resolve_all();
            assert!(t.obj_now(b).has_keyword(K::Haste) && t.g.can_attack(b));
            t.attack(&[(b, Entity::Player(P1))], &[(g, b)]);
            assert_eq!(t.life(P1), 18, "it couldn't be blocked");
            assert!(t.on_battlefield(b));
        }),
        ("Lowland Oaf", || {
            // "{T}: Target Goblin creature you control gets +1/+0 and gains flying until
            // end of turn. Sacrifice that creature at the beginning of the next end step."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lowland Oaf");
            let g = t.battlefield(P0, "Goblin Hero");
            let theirs = t.battlefield(P1, "Goblin Hero");
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "flying", &[Entity::Object(g)]).unwrap();
            offers(&t, P0, &[g], &[theirs, b]);
            t.resolve_all();
            assert_eq!(t.pt(g), (3, 2));
            assert!(t.obj_now(g).has_keyword(K::Flying));
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert!(!t.on_battlefield(g), "sacrificed");
            assert!(t.on_battlefield(theirs) && t.on_battlefield(s));
        }),
        ("Dropkick Bomber", || {
            // "{R}: Until end of turn, another target Goblin you control gains flying and
            // 'When this creature deals combat damage, sacrifice it.'"
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dropkick Bomber");
            pay(&mut t, P0, "R");
            let g = t.battlefield(P0, "Goblin Hero");
            let theirs = t.battlefield(P1, "Goblin Hero");
            let b = t.battlefield(P0, "Grizzly Bears");
            act(&mut t, P0, s, "flying", &[Entity::Object(g)]).unwrap();
            offers(&t, P0, &[g], &[s, theirs, b]);
            t.resolve_all();
            assert!(t.obj_now(g).has_keyword(K::Flying));
            t.attack(&[(g, Entity::Player(P1))], &[]);
            t.resolve_all();
            assert_eq!(t.life(P1), 17, "the 3/3 dealt 3");
            assert!(!t.on_battlefield(g), "then sacrificed itself");
        }),
        ("Fire Nation Palace", || {
            // "{1}{R}, {T}: Target creature you control gains firebending 4 until end of
            // turn." Firebending N: whenever it attacks, add N {R} until end of combat.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Fire Nation Palace");
            pay(&mut t, P0, "1R");
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, s, "firebending", &[Entity::Object(b)]).unwrap();
            offers(&t, P0, &[b], &[o]);
            t.resolve_all();
            assert!(t.obj_now(b).has_keyword(K::Firebending));
            attacking(&mut t, &[b]);
            assert_eq!(pool(&t, P0, ManaType::R), 4, "firebending 4");
            next_turn(&mut t);
            assert!(!t.obj_now(b).has_keyword(K::Firebending));
        }),
        ("Dralnu, Lich Lord", || {
            // "{T}: Target instant or sorcery card in your graveyard gains flashback until
            // end of turn. The flashback cost is equal to its mana cost."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Dralnu, Lich Lord");
            let bolt = t.graveyard(P0, "Lightning Bolt");
            let bears = t.graveyard(P0, "Grizzly Bears");
            let shock = t.graveyard(P1, "Shock");
            act(&mut t, P0, s, "flashback", &[Entity::Object(bolt)]).unwrap();
            offers(&t, P0, &[bolt], &[bears, shock]);
            t.resolve_all();
            let m = t.lands(P0, "Mountain", 1);
            t.cast(P0, bolt)
                .method(CastMethod::Keyword(K::Flashback))
                .target(P1)
                .go();
            assert!(all_tapped(&t, &m), "paid {{R}}");
            t.resolve_all();
            assert_eq!(t.life(P1), 17);
            assert!(t.in_exile("Lightning Bolt"), "exiled after flashback");
        }),
        ("Vitaspore Thallid", || {
            // "Sacrifice a Saproling: Target creature gains haste until end of turn."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vitaspore Thallid");
            let g = t.battlefield_sick(P0, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "haste", &[Entity::Object(g)]),
                "no Saproling"
            );
            let sap = t.battlefield(P0, "Shroofus Sproutsire");
            let b = t.battlefield(P0, "Grizzly Bears");
            let a = t.battlefield(P1, "Mind Stone");
            pump_target(&mut t, P0, s, "haste", g, &[a], (0, 0), &[K::Haste]);
            assert!(
                !t.on_battlefield(sap) && t.on_battlefield(b),
                "sacrificed the Saproling"
            );
        }),
    ];
    run_rows(rows);
}
