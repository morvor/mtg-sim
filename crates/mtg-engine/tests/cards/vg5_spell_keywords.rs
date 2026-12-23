//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that give
//! keywords to one or more targets or to everything ("each", "creatures you control"), or
//! say what can or can't block them — each alone keeping a round-trip card from being
//! verified. Each case casts its card and checks what gained the keyword (and that the
//! keyword does what it says), a decoy for every target restriction and filter, every
//! rider, and that the effect ends.

use super::vg5_keywords_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

#[test]
fn keywords_for_one_target() {
    cr!(
        "105.2b", "109.5", "113.3b", "115.1a", "205.1b", "400.3", "509.1b", "509.1c", "514.2",
        "603.7a", "608.2c", "611.2a", "701.19a", "702.2b", "702.4b", "702.7b", "702.10b",
        "702.11b", "702.12b", "702.14c", "702.15b", "702.19b", "702.20b", "702.22c", "702.22h",
        "702.23a", "702.116a", "702.194a", "702.194b", "704.5f", "716.3d"
    );
    cases(&[
        // "Target creature gains shadow until end of turn. Draw a card."
        ("Shadow Rift", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let s = t.battlefield(P1, "Dauthi Marauder");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(b), obj(other)], &[obj(r)]);
            assert_eq!(t.hand_size(P0), 1, "draws a card");
            assert!(kw(t, c, K::Shadow) && !kw(t, other, K::Shadow));
            declared(t, &[c, other]);
            assert!(!t.g.can_block(b, c) && t.g.can_block(b, other));
            assert!(t.g.can_block(s, c) && !t.g.can_block(s, other));
            after_turn(t);
            assert!(!kw(t, c, K::Shadow));
        }),
        // "Target creature gains swampwalk until end of turn. Draw a card."
        ("Nighthaze", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Forest");
            let r = t.battlefield(P1, "Sol Ring");
            // Paid with P0's own Swamp, which doesn't count.
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(b), obj(other)], &[obj(r)]);
            assert_eq!(t.hand_size(P0), 1, "draws a card");
            declared(t, &[c, other]);
            assert!(t.g.can_block(b, c), "defending player controls no Swamp");
            t.battlefield(P1, "Swamp");
            assert!(!t.g.can_block(b, c), "swampwalk");
            assert!(t.g.can_block(b, other), "not a target");
            blocked(t, P1, &[(b, c)]);
            assert!(blockers_of(t, c).is_empty());
            assert!(kw(t, c, K::Landwalk));
            after_turn(t);
            assert!(!kw(t, c, K::Landwalk));
            ruling!("Nighthaze", "You won’t draw a card.");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, "Hill Giant");
            cast_losing_target(&mut t2, n, c);
            assert_eq!(t2.hand_size(P0), 0, "the spell doesn't resolve");
        }),
        // "Target creature gains vigilance until end of turn and can't be blocked this
        // turn. Draw a card."
        ("Pym Particles", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(b), obj(other)], &[obj(r)]);
            assert_eq!(t.hand_size(P0), 1, "draws a card");
            declared(t, &[c, other]);
            assert!(!tapped(t, c) && tapped(t, other), "vigilance");
            assert!(!t.g.can_block(b, c) && t.g.can_block(b, other));
            blocked(t, P1, &[(b, c)]);
            assert!(blockers_of(t, c).is_empty(), "can't be blocked");
            p0_next_main(t);
            declared(t, &[c]);
            assert!(tapped(t, c), "until end of turn");
            assert!(t.g.can_block(b, c), "this turn");
        }),
        // "Target creature you control gains deathtouch and indestructible until end of
        // turn."
        ("Alesha's Legacy", |t, n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(other)], &[obj(w), obj(r)]);
            t.attack(&[(c, pl(P1))], &[(w, c)]);
            t.resolve_all();
            assert!(!t.on_battlefield(w), "2 deathtouch damage to a 6/4");
            assert!(t.on_battlefield(c), "6 damage to an indestructible 2/2");
            assert!(destroyed(t, other), "not a target");
            after_turn(t);
            assert!(!kw(t, c, K::Deathtouch));
            assert!(destroyed(t, c), "until end of turn");
        }),
        // Sweeping Cleave: "Target creature you control gains double strike until end of
        // turn."
        ("Two-Handed Axe // Sweeping Cleave", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            cast_adventure(t, n, &["Mountain", "Wastes"], &[obj(c)]);
            offers(t, &[obj(other)], &[obj(b), obj(r)]);
            attack_p1(t, &[c, other]);
            assert_eq!(t.life(P1), 20 - 2 * 3 - 2, "only the target strikes twice");
            after_turn(t);
            assert!(!kw(t, c, K::DoubleStrike));
        }),
        // "Target creature you control gains indestructible until end of turn."
        ("Without Weakness", |t, n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(other)], &[obj(b), obj(r)]);
            assert!(!destroyed(t, c) && destroyed(t, other));
            cast_resolve(t, P1, "Lightning Bolt", &[obj(c)]);
            assert_eq!(damage(t, c), 3, "lethal damage doesn't destroy it");
            assert!(t.on_battlefield(c));
            after_turn(t);
            assert!(destroyed(t, c), "until end of turn");
            // Toughness 0 or less still kills it.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(c)]);
            cast_resolve(t, P1, "Last Gasp", &[obj(c)]);
            assert!(!t.on_battlefield(c), "-3/-3");
        }),
        // "Target multicolored creature gains double strike until end of turn. Draw a
        // card."
        ("Psychotic Fury", |t, n| {
            let c = t.battlefield(P0, "Watchwolf");
            let theirs = t.battlefield(P1, "Scarwood Goblins");
            let mono = t.battlefield(P0, "Hill Giant");
            let none = t.battlefield(P0, "Stone Golem");
            let r = t.battlefield(P0, "Firemind's Research");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(theirs)], &[obj(mono), obj(none), obj(r)]);
            assert_eq!(t.hand_size(P0), 1, "draws a card");
            for x in [theirs, mono] {
                assert!(!kw(t, x, K::DoubleStrike), "not the target");
            }
            attack_p1(t, &[c]);
            assert_eq!(t.life(P1), 20 - 2 * 3);
            after_turn(t);
            assert!(!kw(t, c, K::DoubleStrike));
        }),
        // "Target creature gains deathtouch until end of turn. Regenerate it."
        ("Necrobite", |t, n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            let other = t.battlefield(P0, "Grizzly Bears");
            p1_declared(t, &[w]);
            blocked(t, P0, &[(c, w)]);
            assert!(!tapped(t, c));
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(w)], &[obj(r)]);
            assert!(!tapped(t, c), "only a shield yet");
            assert!(!kw(t, other, K::Deathtouch) && destroyed(t, other));
            t.advance_to(P1, Step::CombatDamage);
            t.settle();
            assert!(!t.on_battlefield(w), "2 deathtouch damage to a 6/4");
            assert!(t.on_battlefield(c), "regenerated");
            assert!(tapped(t, c) && damage(t, c) == 0);
            assert!(!t.g.is_blocking(c), "removed from combat");
            assert!(kw(t, c, K::Deathtouch));
            assert!(destroyed(t, c), "the next time only");
            // "The next time it would be destroyed this turn"; deathtouch ends too.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(c)]);
            assert!(kw(t, c, K::Deathtouch));
            after_turn(t);
            assert!(!kw(t, c, K::Deathtouch));
            assert!(destroyed(t, c), "the shield is gone");
        }),
        // "Target creature gains double strike until end of turn. If this spell was cast
        // using teamwork, that creature also gains trample until end of turn."
        ("Team Tactics", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let mate = t.battlefield(P0, "Llanowar Elves");
            let b = t.battlefield(P1, "Ornithopter");
            let r = t.battlefield(P1, "Sol Ring");
            let s = pay(t, P0, n);
            t.cast(P0, s).kicked(true).target(c).go();
            assert!(tapped(t, mate) || tapped(t, c), "teamwork 1");
            t.resolve_all();
            offers(t, &[obj(mate), obj(b)], &[obj(r)]);
            works(t, c, &[K::DoubleStrike]);
            trial(t, |t| {
                // Blocked by the 0/2: 1 of its first 3 damage tramples over, then all 3.
                t.g.untap(c);
                t.attack(&[(c, pl(P1))], &[(b, c)]);
                assert!(!t.on_battlefield(b));
                assert_eq!(t.life(P1), 20 - 1 - 3, "double strike and trample");
            });
            assert!(!kw(t, mate, K::DoubleStrike) && !kw(t, mate, K::Trample));
            after_turn(t);
            assert!(!kw(t, c, K::DoubleStrike) && !kw(t, c, K::Trample));
            // Teamwork declined, though it could be paid.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            let mate = t.battlefield(P0, "Llanowar Elves");
            let s = pay(t, P0, n);
            t.cast(P0, s).kicked(false).target(c).go();
            t.resolve_all();
            assert!(!tapped(t, mate) && !tapped(t, c));
            assert!(kw(t, c, K::DoubleStrike) && !kw(t, c, K::Trample));
            attack_p1(t, &[c]);
            assert_eq!(t.life(P1), 20 - 2 * 3);
        }),
        // "Target creature gains first strike until end of turn. If it doesn't have
        // rampage, that creature gains rampage 2 until end of turn."
        ("Rapid Fire", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let b: Vec<_> = (0..3).map(|_| t.battlefield(P1, "Ornithopter")).collect();
            let r = t.battlefield(P1, "Sol Ring");
            // (Another creature's rampage doesn't matter.)
            let other = t.battlefield(P0, "Balduvian War-Makers");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(b[0]), obj(other)], &[obj(r)]);
            works(t, c, &[K::FirstStrike]);
            alone(t, c);
            declared(t, &[c]);
            blocked(t, P1, &[(b[0], c), (b[1], c), (b[2], c)]);
            t.resolve_all();
            assert_eq!(blockers_of(t, c).len(), 3);
            assert_eq!(pt(t, c), (3 + 4, 3 + 4), "+2/+2 twice");
            after_turn(t);
            assert!(!kw(t, c, K::FirstStrike) && !kw(t, c, K::Rampage));
            assert_eq!(pt(t, c), (3, 3));
            // With rampage 1 of its own it gains no rampage 2.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Balduvian War-Makers");
            t.battlefield(P0, "Hill Giant");
            let b: Vec<_> = (0..3).map(|_| t.battlefield(P1, "Ornithopter")).collect();
            cast_resolve(t, P0, n, &[obj(c)]);
            assert!(kw(t, c, K::FirstStrike));
            declared(t, &[c]);
            blocked(t, P1, &[(b[0], c), (b[1], c), (b[2], c)]);
            t.resolve_all();
            assert_eq!(pt(t, c), (3 + 2, 3 + 2), "+1/+1 twice");
            // "Cast this spell only before blockers are declared."
            let s = pay(t, P0, n);
            assert!(t.cast(P0, s).target(c).try_go().is_err());
        }),
        // "Target creature gains banding until end of turn. Draw a card at the beginning
        // of the next turn's upkeep."
        ("Formation", |t, n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            let mate = t.battlefield(P0, "Hill Giant");
            let alone = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(w), obj(mate)], &[obj(r)]);
            assert!(kw(t, c, K::Banding) && !kw(t, mate, K::Banding));
            t.answer_choose(P0, &[obj(mate)]);
            declared(t, &[c, mate, alone]);
            blocked(t, P1, &[(w, mate)]);
            assert_eq!(blockers_of(t, c), vec![w], "the band is blocked as a group");
            assert_eq!(blockers_of(t, mate), vec![w]);
            assert!(blockers_of(t, alone).is_empty());
            kill(t, w);
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 0, "not this turn");
            after_turn(t);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "the next turn's upkeep");
            assert!(t.on_battlefield(c) && !kw(t, c, K::Banding));
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "once");
        }),
        // "Target creature you control gains myriad until end of turn."
        ("Corporeal Projection", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(other)], &[obj(b), obj(r)]);
            assert!(!kw(t, other, K::Myriad));
            t.answer_yes(P0, true);
            declared(t, &[c, other]);
            let k = all_tokens(t, P0);
            assert_eq!(k.len(), 1, "one for the opponent not attacked");
            assert_eq!(t.obj_now(k[0]).chars.name, "Hill Giant");
            assert!(tapped(t, k[0]) && t.g.is_attacking(k[0]));
            ruling!("Corporeal Projection", "Each token copies exactly what was printed on the original creature and nothing else");
            assert!(!kw(t, k[0], K::Myriad), "myriad isn't copied");
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!((t.life(P1), t.life(P2)), (20 - 3 - 2, 20 - 3));
            t.resolve_all();
            assert!(all_tokens(t, P0).is_empty(), "exiled at end of combat");
            after_turn(t);
            assert!(!kw(t, c, K::Myriad));
            // "You may": declined.
            *t = TestGame::new(3);
            let c = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(c)]);
            t.answer_yes(P0, false);
            declared(t, &[c]);
            assert!(all_tokens(t, P0).is_empty());
        }),
        // "Until end of turn, target creature gains haste and "{0}: Untap this creature.
        // Activate only once."" "Draw a card at the beginning of the next turn's upkeep."
        ("Touch of Vitae", |t, n| {
            let c = t.battlefield_sick(P0, "Hill Giant");
            let other = t.battlefield_sick(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(b), obj(other)], &[obj(r)]);
            assert!(!may_attack(t, other, pl(P1)));
            declared(t, &[c]);
            assert!(t.g.is_attacking(c) && tapped(t, c), "haste");
            t.g.tap(r);
            t.g.tap(other);
            assert!(act(t, P1, c, "untap", &[]).is_err(), "P0's creature");
            act(t, P0, c, "untap", &[]).expect("{0}");
            t.resolve_all();
            assert!(!tapped(t, c) && tapped(t, r) && tapped(t, other));
            t.g.tap(c);
            assert!(act(t, P0, c, "untap", &[]).is_err(), "only once");
            assert_eq!(t.hand_size(P0), 0);
            after_turn(t);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "the next turn's upkeep");
            assert!(!kw(t, c, K::Haste));
            assert!(activated(t, c).is_empty(), "until end of turn");
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "once");
        }),
        // "Until end of turn, target creature gains trample and "{G}: Regenerate this
        // creature.""
        ("Run Wild", |t, n| {
            let c = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let other = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(b), obj(other)], &[obj(r)]);
            alone(t, c);
            assert!(act(t, P0, c, "regenerate", &[]).is_err(), "{{G}}");
            t.lands(P0, "Forest", 1);
            t.lands(P1, "Forest", 1);
            t.set_step(P0, Step::BeginningOfCombat);
            assert!(act(t, P1, c, "regenerate", &[]).is_err(), "P0's creature");
            act(t, P0, c, "regenerate", &[]).expect("{G}");
            t.resolve_all();
            assert_eq!(untapped_lands(t), 0);
            assert!(!destroyed(t, c) && tapped(t, c), "regenerated");
            assert!(destroyed(t, other), "\"this creature\"");
            t.g.untap(c);
            t.attack(&[(c, pl(P1))], &[(b, c)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 20 - (6 - 2), "trample");
            after_turn(t);
            assert!(!kw(t, c, K::Trample) && activated(t, c).is_empty());
        }),
        // "Until end of turn, target creature you control becomes an Avatar in addition to
        // its other types and gains flying, first strike, lifelink, and hexproof."
        ("Enter the Avatar State", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(other)], &[obj(b), obj(r)]);
            let sub = |t: &TestGame, id, s| t.obj_now(id).chars.has_subtype(s);
            assert!(sub(t, c, "Avatar") && sub(t, c, "Giant"), "in addition");
            assert!(!sub(t, other, "Avatar"));
            works(t, c, &[K::Flying, K::FirstStrike, K::Lifelink, K::Hexproof]);
            alone(t, c);
            assert!(!can_target(t, P1, "Giant Growth", obj(c), obj(b)));
            assert!(can_target(t, P0, "Giant Growth", obj(c), obj(other)));
            attack_p1(t, &[c]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 17), "lifelink");
            after_turn(t);
            assert!(!sub(t, c, "Avatar") && sub(t, c, "Giant"));
            for k in [K::Flying, K::FirstStrike, K::Lifelink, K::Hexproof] {
                assert!(!kw(t, c, k), "{k:?} until end of turn");
            }
        }),
        // Concerted Care: "Target artifact or creature you control gains hexproof and
        // indestructible until end of turn."
        ("Bofur, Reliable Guardian // Concerted Care", |t, n| {
            let r = t.battlefield(P0, "Voltaic Key");
            let c = t.battlefield(P0, "Grizzly Bears");
            let e = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Voltaic Key");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_adventure(t, n, &["Plains", "Wastes"], &[obj(r)]);
            offers(t, &[obj(c)], &[obj(e), obj(theirs), obj(b)]);
            assert!(!can_target(
                t,
                P1,
                "Smash to Smithereens",
                obj(r),
                obj(theirs)
            ));
            let dummy = t.battlefield(P1, "Voltaic Key");
            let own = can_target(t, P0, "Smash to Smithereens", obj(r), obj(dummy));
            assert!(own, "hexproof: P0's own spells can");
            assert!(!destroyed(t, r));
            after_turn(t);
            let theirs = t.battlefield(P1, "Voltaic Key");
            t.set_step(P1, Step::PrecombatMain);
            assert!(can_target(
                t,
                P1,
                "Smash to Smithereens",
                obj(r),
                obj(theirs)
            ));
            assert!(destroyed(t, r), "until end of turn");
            assert!(destroyed(t, c), "not a target");
        }),
        // "Put target creature with flying on the bottom of its owner's library."
        ("Forced Landing", |t, n| {
            let c = owned_by(t, P0, P1, "Roc of Kher Ridges");
            let mine = t.battlefield(P0, "Dusk Imp");
            let reach = t.battlefield(P1, "Roc Hunter");
            let b = t.battlefield(P1, "Grizzly Bears");
            let copter = t.battlefield(P1, "Smuggler's Copter");
            let (l0, l1) = (t.library_size(P0), t.library_size(P1));
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(mine)], &[obj(reach), obj(b), obj(copter)]);
            assert_eq!(t.zone(c), Zone::Library(P0), "its owner's library");
            assert_eq!(t.g.player(P0).library[0], t.g.current(c), "the bottom");
            assert_eq!((t.library_size(P0), t.library_size(P1)), (l0 + 1, l1));
        }),
        // "Until end of turn, target land you control becomes a 4/4 Dinosaur creature with
        // reach and haste. It's still a land. It must be blocked this turn if able."
        ("Disturbed Slumber", |t, n| {
            let l = t.battlefield_sick(P0, "Forest");
            let other = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Forest");
            let c = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Canopy Gorger");
            t.lands(P0, "Wastes", 1);
            let s = t.hand(P0, n);
            t.cast(P0, s).target(l).go();
            t.resolve_all();
            offers(t, &[obj(other)], &[obj(theirs), obj(c)]);
            assert_eq!(pt(t, l), (4, 4));
            let o = t.obj_now(l);
            assert!(o.is_creature() && o.chars.is_land(), "still a land");
            assert!(o.chars.has_subtype("Dinosaur") && o.chars.has_subtype("Forest"));
            assert!(kw(t, l, K::Haste));
            works(t, l, &[K::Reach]);
            assert!(!t.obj_now(other).is_creature());
            // It attacks with haste, untapped lands permitting; the only able blocker may
            // not block the Bears instead, nor nothing.
            t.g.untap(l);
            declared(t, &[l, c]);
            assert!(t.g.is_attacking(l) && t.g.is_attacking(c));
            blocked(t, P1, &[(b, c)]);
            assert_eq!(blockers_of(t, l), vec![b], "must be blocked if able");
            assert!(blockers_of(t, c).is_empty());
            after_turn(t);
            assert!(!t.on_battlefield(l), "4 toughness, 6 damage");
            // If it survives, it's just a land again.
            *t = TestGame::new(2);
            let l = t.battlefield(P0, "Wastes");
            cast_resolve(t, P0, n, &[obj(l)]);
            assert!(t.obj_now(l).is_creature());
            after_turn(t);
            assert!(!t.obj_now(l).is_creature() && t.obj_now(l).chars.is_land());
        }),
    ]);
}
