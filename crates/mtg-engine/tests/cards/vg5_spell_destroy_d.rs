//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that destroy
//! (targeted with restrictions, "destroy all", modal and X spells, and spells with riders:
//! life, damage, the Ring, a clash, a coin flip, a copy, delayed destruction), and static
//! abilities granting an ability that destroys. Each alone kept a round-trip card from being
//! verified. Each case checks what is destroyed, a decoy for every filter and restriction,
//! every rider, and both outcomes of every condition and choice.

use super::structure_activated_2::{act, with_p1p1};
use super::vg5_common::*;
use super::vg5_return::modes_were;
use super::vg5_return_b2::was_revealed;
use super::vg5_spell_destroy_c::p1_casts;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::ring::ring_bearer;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn on_bf(t: &TestGame, id: ObjectId) -> bool {
    t.on_battlefield(id)
}

/// Asserts each of `gone` has left the battlefield for a graveyard and each of `stay` is
/// still on it.
fn destroyed(t: &TestGame, gone: &[ObjectId], stay: &[ObjectId]) {
    for id in gone {
        let z = t.zone(*id);
        let n = &t.obj_now(*id).chars.name;
        assert!(matches!(z, Zone::Graveyard(_)), "{n} is destroyed: {z:?}");
    }
    for id in stay {
        assert!(on_bf(t, *id), "{} stays", t.obj_now(*id).chars.name);
    }
}

/// P1 gives `id` a regeneration shield (casting Regenerate).
fn shield(t: &mut TestGame, id: ObjectId) {
    cast_resolve(t, P1, "Regenerate", &[obj(id)]);
}

fn tap(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].tapped = true;
}

/// Puts `name` onto `p`'s battlefield tapped.
fn tapped_one(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    tap(t, id);
    id
}

/// How many of `p`'s lands are untapped.
fn free_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| {
            let o = t.obj_now(**id);
            o.controller == p && o.chars.is_land() && !o.tapped
        })
        .count()
}

/// The permanents `p`'s yes/no questions are about, in order ("Pay 1 life? If you don't,
/// destroy Forest #12"). One named without its number was the only one left of that name.
fn asked_about(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    let mut about: Vec<ObjectId> = vec![];
    for (q, d) in t.asked() {
        let Decision::YesNo { prompt, .. } = d else {
            continue;
        };
        if q != p {
            continue;
        }
        let (_, what) = prompt.rsplit_once("destroy ").expect(&prompt);
        about.push(match what.split_once(" #") {
            Some((_, id)) => ObjectId(id.parse().expect("an object's number")),
            None => {
                let was_there = (t.g.objects.iter())
                    .filter(|o| o.zone == Zone::Battlefield && o.chars.name == what)
                    .map(|o| o.id);
                let left: Vec<_> = was_there.filter(|id| !about.contains(id)).collect();
                assert_eq!(left.len(), 1, "which {what}?");
                left[0]
            }
        });
    }
    about
}

/// How many cards named `name` are in `p`'s graveyard.
fn dead(t: &TestGame, p: PlayerId, name: &str) -> usize {
    gy(t, p)
        .iter()
        .filter(|id| t.obj_now(**id).chars.name == name)
        .count()
}

/// The fewest and most targets of P0's last target choice.
fn target_bounds(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseTargets { min, max, .. } if p == P0 => Some((min, max)),
            _ => None,
        })
        .expect("a target choice")
}

/// The number of yes/no questions asked of `p`.
fn yes_nos(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// Casts `name` from P0's hand (paid with the lands `pay` adds and `extra`), kicked.
fn cast_kicked(t: &mut TestGame, name: &str, extra: &[&str], targets: &[Entity]) {
    let c = pay(t, P0, name);
    for l in extra {
        t.battlefield(P0, l);
    }
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).kicked(true).go();
    assert_eq!(free_lands(t, P0), 0, "the kicker cost is paid");
    t.resolve_all();
}

#[test]
fn vg5_destroy_all() {
    cr!("608.2c", "701.8a");
    cases(&[
        // "Destroy all enchantments. You gain 1 life for each enchantment destroyed this
        // way."
        ("Paraselene", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let b = t.battlefield(P0, "Propaganda");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let aura = t.battlefield(P1, "Holy Strength");
            assert!(t.g.attach(aura, obj(bears)));
            let ring = t.battlefield(P1, "Sol Ring");
            // Indestructible, and an enchantment: not destroyed this way.
            let god = t.battlefield(P1, "Heliod, God of the Sun");
            cast_resolve(t, P0, n, &[]);
            destroyed(t, &[a, b, aura], &[bears, ring, god]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 20));
        }),
        // Cast Off: "Destroy all non-Giant creatures. (Then exile this card. You may cast
        // the creature later from exile.)"
        ("Realm-Cloaked Giant // Cast Off", |t, n| {
            ruling!(
                "Realm-Cloaked Giant // Cast Off",
                "For as long as it remains exiled, that player may cast it as a permanent spell."
            );
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let every = t.battlefield(P1, "Woodland Changeling");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            let c = t.hand(P0, n);
            t.lands(P0, "Plains", 5);
            t.cast(P0, c).method(CastMethod::Half(1)).go();
            assert_eq!(free_lands(t, P0), 0, "{{3}}{{W}}{{W}}");
            t.resolve_all();
            destroyed(t, &[a, b], &[g, mine, every, ring]);
            assert_eq!(t.zone(c), Zone::Exile);
            t.lands(P0, "Plains", 7);
            let ex = t.g.current(c);
            t.cast(P0, ex).go();
            t.resolve_all();
            assert!(on_bf(t, c), "cast from exile as the creature");
        }),
        // "Destroy all tapped creatures. You gain 2 life for each creature destroyed this
        // way."
        ("Righteous Fury", |t, n| {
            let a = tapped_one(t, P1, "Grizzly Bears");
            let b = tapped_one(t, P1, "Craw Wurm");
            let c = tapped_one(t, P0, "Hill Giant");
            let up = t.battlefield(P1, "Grizzly Bears");
            let ring = tapped_one(t, P1, "Sol Ring");
            // Indestructible: not destroyed this way.
            let myr = tapped_one(t, P1, "Darksteel Myr");
            cast_resolve(t, P0, n, &[]);
            destroyed(t, &[a, b, c], &[up, ring, myr]);
            assert_eq!((t.life(P0), t.life(P1)), (26, 20));
        }),
        // "Destroy each creature with mana value 3 or less. They can't be regenerated."
        ("Consume the Meek", |t, n| {
            let three = t.battlefield(P1, "Centaur Courser");
            let mine = t.battlefield(P0, "Llanowar Elves");
            let four = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            shield(t, three);
            cast_resolve(t, P0, n, &[]);
            destroyed(t, &[three, mine], &[four, ring]);
            // The same shield saves it from being destroyed otherwise.
            let other = t.battlefield(P1, "Centaur Courser");
            shield(t, other);
            kill(t, other);
            assert!(on_bf(t, other), "regenerated");
        }),
        // "Target opponent loses life equal to the number of creatures they control. Then
        // destroy all creatures."
        ("Villainous Wrath", |t, n| {
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let c = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P2, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0), obj(a)]);
            destroyed(t, &[a, b, c, mine, theirs], &[ring]);
            assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 17, 20));
        }),
        // "Each player who controls the most creatures investigates. Then destroy all
        // creatures."
        ("No Witnesses", |t, n| {
            *t = TestGame::new(3);
            let mut all = vec![];
            for (p, k) in [(P0, 2), (P1, 2), (P2, 1)] {
                for _ in 0..k {
                    all.push(t.battlefield(p, "Grizzly Bears"));
                }
            }
            let ring = t.battlefield(P2, "Sol Ring");
            cast_resolve(t, P0, n, &[]);
            destroyed(t, &all, &[ring]);
            let clues = |t: &TestGame| [P0, P1, P2].map(|p| tokens(t, p, "Clue").len());
            assert_eq!(clues(t), [1, 1, 0], "tied for the most");
            // The Clue: "{2}, Sacrifice this token: Draw a card."
            t.lands(P1, "Wastes", 1);
            let clue = tokens(t, P1, "Clue")[0];
            assert!(t.activate(P1, clue, 0, &[]).is_err(), "{{2}} can't be paid");
            t.lands(P1, "Wastes", 1);
            t.activate(P1, clue, 0, &[]).unwrap();
            assert_eq!(free_lands(t, P1), 0, "{{2}}");
            t.resolve_all();
            assert_eq!(t.hand_size(P1), 1);
            assert_eq!(clues(t), [1, 0, 0], "sacrificed");
            let mut t2 = TestGame::new(3);
            t2.battlefield(P0, "Craw Wurm");
            t2.lands(P1, "Forest", 3);
            t2.battlefield(P2, "Grizzly Bears");
            t2.battlefield(P2, "Llanowar Elves");
            cast_resolve(&mut t2, P0, n, &[]);
            assert_eq!(clues(&t2), [0, 0, 1], "only P2 controls the most creatures");
        }),
        // "Return all Nightstalker permanent cards from your graveyard to the battlefield.
        // Then destroy all Swamps you control."
        ("Return of the Nightstalkers", |t, n| {
            let a = t.graveyard(P0, "Feral Shadow");
            let b = t.graveyard(P0, "Breathstealer");
            // Changeling: a Nightstalker artifact card, and a Nightstalker instant card.
            let core = t.graveyard(P0, "Firdoch Core");
            let swap = t.graveyard(P0, "Crib Swap");
            let bears = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Feral Shadow");
            let dual = t.battlefield(P0, "Badlands");
            let mtn = t.battlefield(P0, "Mountain");
            let swamp = t.battlefield(P1, "Swamp");
            cast_resolve(t, P0, n, &[]);
            for id in [a, b, core] {
                assert!(on_bf(t, id), "{}", t.obj_now(id).chars.name);
                assert_eq!((t.obj_now(id).controller, tapped(t, id)), (P0, false));
            }
            for (id, p) in [(swap, P0), (bears, P0), (theirs, P1)] {
                assert_eq!(t.zone(id), Zone::Graveyard(p));
            }
            destroyed(t, &[dual], &[mtn, swamp]);
            assert_eq!(count_named(t, P0, "Swamp"), 0, "every Swamp P0 controls");
            assert_eq!(dead(t, P0, "Swamp"), 2, "the {{B}}{{B}} lands");
        }),
        // "Flip a coin. If you win the flip, destroy all creatures with power 2 or less. If
        // you lose the flip, destroy all creatures with power 3 or greater."
        ("Puppet's Verdict", |t, n| {
            cr!("705.2");
            for (heads, win) in [(true, true), (false, false)] {
                *t = TestGame::new(2);
                let two = t.battlefield(P1, "Grizzly Bears");
                let mine_two = t.battlefield(P0, "Grizzly Bears");
                let three = t.battlefield(P1, "Hill Giant");
                let mine_three = t.battlefield(P0, "Hill Giant");
                let ring = t.battlefield(P1, "Sol Ring");
                t.answer(P0, DecisionKind::Option, Answer::Index(0));
                t.g.dice.loaded_coins.push_back(heads);
                cast_resolve(t, P0, n, &[]);
                assert_eq!(last_options(t), ["Heads", "Tails"], "P0 calls heads");
                assert!(t.g.dice.loaded_coins.is_empty(), "one flip");
                let (small, big) = ([two, mine_two], [three, mine_three]);
                let (gone, stay) = if win { (small, big) } else { (big, small) };
                destroyed(t, &gone, &stay);
                assert!(on_bf(t, ring));
            }
        }),
    ]);
}

#[test]
fn vg5_destroy_for_each_land_unless_a_player_pays() {
    cr!("118.12a", "608.2c");
    cases(&[
        // "For each land, destroy that land unless any player pays 1 life."
        ("Cleansing", |t, n| {
            // Nobody pays: every land is destroyed, and nothing else.
            let f = t.battlefield(P1, "Forest");
            let dual = t.battlefield(P1, "Badlands");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            for _ in 0..5 {
                t.answer_yes(P0, false);
                t.answer_yes(P1, false);
            }
            cast_resolve(t, P0, n, &[]);
            destroyed(t, &[f, dual], &[bears, ring]);
            assert_eq!(count_named(t, P0, "Plains"), 0);
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            // Each player is asked about each land, and told which.
            for p in [P0, P1] {
                let about = asked_about(t, p);
                assert_eq!(about.len(), 5, "each land");
                assert!(about.contains(&f) && about.contains(&dual));
                assert!((0..5).all(|i| !about[..i].contains(&about[i])), "once");
            }
            // P0 pays for one of the lands and P1 for another: those two stay.
            *t = TestGame::new(2);
            t.lands(P1, "Forest", 2);
            for yes in [true, false, false, false, false] {
                t.answer_yes(P0, yes);
            }
            for yes in [false, true, false, false, false] {
                t.answer_yes(P1, yes);
            }
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
            let about = asked_about(t, P0);
            let paid = [about[0], asked_about(t, P1)[1]];
            let not: Vec<_> = about.into_iter().filter(|l| !paid.contains(l)).collect();
            assert_eq!(not.len(), 3, "the lands nobody paid for");
            destroyed(t, &not, &paid);
            assert_eq!(
                dead(t, P0, "Plains") + dead(t, P1, "Forest"),
                3,
                "into their owners' graveyards"
            );
        }),
    ]);
}

#[test]
fn vg5_destroy_target() {
    cr!("115.1a", "608.2c", "701.8a");
    cases(&[
        // "Destroy target artifact and all other artifacts with the same name as that
        // artifact."
        ("Echoing Ruin", |t, n| {
            let a = t.battlefield(P1, "Sol Ring");
            let b = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Sol Ring");
            let other = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bears = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(
                t,
                &[obj(a), obj(b), obj(mine), obj(other)],
                &[obj(anthem), obj(bears), pl(P1)],
            );
            destroyed(t, &[a, b, mine], &[other, anthem, bears]);
        }),
        // "Destroy target artifact, enchantment, or creature with flying. Scry 1."
        ("Shower of Arrows", |t, n| {
            for i in 0..3 {
                *t = TestGame::new(2);
                let good = [
                    t.battlefield(P1, "Sol Ring"),
                    t.battlefield(P1, "Glorious Anthem"),
                    t.battlefield(P1, "Serra Angel"),
                ];
                let bears = t.battlefield(P1, "Grizzly Bears");
                let land = t.battlefield(P1, "Forest");
                let walker = t.battlefield(P1, "Ajani Goldmane");
                let top = t.library_top(P0, "Shock");
                t.answer(P0, DecisionKind::Scry, Answer::Split(vec![], vec![top]));
                cast_resolve(t, P0, n, &[obj(good[i])]);
                offers(t, &good.map(obj), &[obj(bears), obj(land), obj(walker)]);
                for (j, id) in good.iter().enumerate() {
                    assert_eq!(on_bf(t, *id), i != j);
                }
                assert_eq!(scries(t), vec![1]);
                assert_eq!(t.g.player(P0).library[0], t.g.current(top), "to the bottom");
            }
        }),
        // "Kicker {2} / Destroy target artifact if its mana value is 2 or less. If ~ was
        // kicked, destroy that artifact if its mana value is 5 or less instead."
        ("Overload", |t, n| {
            cr!("702.33d");
            for (name, kicked, dies) in [
                ("Mind Stone", false, true),
                ("Manalith", false, false),
                ("Mind Stone", true, true),
                ("Gilded Lotus", true, true),
                ("Wurmcoil Engine", true, false),
            ] {
                *t = TestGame::new(2);
                let a = t.battlefield(P1, name);
                let other = t.battlefield(P1, "Sol Ring");
                let bears = t.battlefield(P1, "Grizzly Bears");
                if kicked {
                    cast_kicked(t, n, &["Wastes", "Wastes"], &[obj(a)]);
                } else {
                    cast_resolve(t, P0, n, &[obj(a)]);
                }
                // Any artifact is a legal target, whatever its mana value.
                offers(t, &[obj(a), obj(other)], &[obj(bears)]);
                assert_eq!(on_bf(t, a), !dies, "{name}, kicked: {kicked}");
                assert!(on_bf(t, other));
            }
        }),
        // "Destroy target artifact or enchantment. If that permanent was blue or black,
        // draw a card."
        ("Filigree Fracture", |t, n| {
            for (name, draws) in [
                ("Propaganda", 1),
                ("Phyrexian Arena", 1),
                ("Exploration", 0),
                ("Sol Ring", 0),
            ] {
                *t = TestGame::new(2);
                let a = t.battlefield(P1, name);
                let ring = t.battlefield(P1, "Mind Stone");
                let anthem = t.battlefield(P1, "Glorious Anthem");
                let merfolk = t.battlefield(P1, "Coral Merfolk");
                cast_resolve(t, P0, n, &[obj(a)]);
                offers(t, &[obj(a), obj(ring), obj(anthem)], &[obj(merfolk)]);
                destroyed(t, &[a], &[ring, anthem, merfolk]);
                assert_eq!((t.hand_size(P0), t.hand_size(P1)), (draws, 0), "{name}");
            }
        }),
        // "Destroy target artifact or land. Creatures without flying can't block this turn."
        ("Fire of Orthanc", |t, n| {
            cr!("509.1b");
            let ring = t.battlefield(P1, "Sol Ring");
            let land = t.battlefield(P1, "Forest");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let giant = t.battlefield(P1, "Hill Giant");
            let angel = t.battlefield(P1, "Serra Angel");
            let a = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P0, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(land)]);
            offers(t, &[obj(ring), obj(land)], &[obj(anthem), obj(giant)]);
            destroyed(t, &[land], &[ring, anthem]);
            let late = t.battlefield(P1, "Hill Giant");
            assert!(!t.g.can_block_at_all(late), "a rule of the game this turn");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(giant, a), (angel, b)]);
            // The whole declaration is illegal: nobody blocks.
            assert_eq!(t.life(P1), 8, "the Giant can't block");
            assert!(!t.g.can_block_at_all(giant) && t.g.can_block_at_all(angel));
            after_turn(t);
            assert!(t.g.can_block_at_all(giant), "this turn");
            // The Angel alone may block.
            *t = TestGame::new(2);
            let ring = t.battlefield(P1, "Sol Ring");
            let angel = t.battlefield(P1, "Serra Angel");
            let b = t.battlefield(P0, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(ring)]);
            t.attack(&[(b, pl(P1))], &[(angel, b)]);
            destroyed(t, &[ring, angel], &[]);
            assert_eq!(t.life(P1), 20, "blocked");
        }),
        // "Destroy target attacking creature. You gain life equal to its power."
        ("Chastise", |t, n| {
            cr!("608.2h");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            let a = with_p1p1(t, P1, "Hill Giant", 2);
            let b = t.battlefield(P1, "Craw Wurm");
            let home = t.battlefield(P1, "Hill Giant");
            declare(t, &[(a, pl(P0)), (b, pl(P0))]);
            block(t, P0, &[(mine, b)]);
            t.advance_to(P1, Step::DeclareBlockers);
            assert!(t.g.is_blocking(mine));
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a), obj(b)], &[obj(home), obj(mine)]);
            destroyed(t, &[a], &[b, home, mine]);
            assert_eq!((t.life(P0), t.life(P1)), (25, 20), "its power was 5");
        }),
        // "Destroy target creature. Clash with an opponent. If you win, you gain life equal
        // to that creature's toughness."
        ("Weed Strangle", |t, n| {
            cr!("701.30d", "608.2h");
            for (theirs, life) in [("Grizzly Bears", 25), ("Hill Giant", 20), ("Craw Wurm", 20)] {
                *t = TestGame::new(2);
                // 7/5 as it last existed on the battlefield, 6/4 as a card.
                let w = with_p1p1(t, P1, "Craw Wurm", 1);
                let other = t.battlefield(P1, "Grizzly Bears");
                let ring = t.battlefield(P1, "Sol Ring");
                let top = t.library_top(P0, "Hill Giant");
                let top1 = t.library_top(P1, theirs);
                // P0 puts its card on the bottom, P1 keeps its card on top.
                t.answer_yes(P0, true);
                t.answer_yes(P1, false);
                cast_resolve(t, P0, n, &[obj(w)]);
                offers(t, &[obj(w), obj(other)], &[obj(ring)]);
                destroyed(t, &[w], &[other, ring]);
                assert_eq!((t.life(P0), t.life(P1)), (life, 20), "against {theirs}");
                assert_eq!(t.g.player(P0).library[0], t.g.current(top));
                assert_eq!(super::vg3_common::top(t, P1), t.g.current(top1));
            }
        }),
        // "Destroy target creature or enchantment. If an enchantment was destroyed this way,
        // you lose 2 life."
        ("Shredder's Technique", |t, n| {
            for (name, dies, life) in [
                ("Grizzly Bears", true, 20),
                ("Glorious Anthem", true, 18),
                // An enchantment creature.
                ("Nyxborn Courser", true, 18),
                // Indestructible: no enchantment was destroyed.
                ("Heliod, God of the Sun", false, 20),
            ] {
                *t = TestGame::new(2);
                let a = t.battlefield(P1, name);
                let bears = t.battlefield(P0, "Grizzly Bears");
                let anthem = t.battlefield(P1, "Glorious Anthem");
                let ring = t.battlefield(P1, "Sol Ring");
                cast_resolve(t, P0, n, &[obj(a)]);
                offers(t, &[obj(a), obj(bears), obj(anthem)], &[obj(ring), pl(P1)]);
                assert_eq!(on_bf(t, a), !dies, "{name}");
                assert!(on_bf(t, bears) && on_bf(t, anthem));
                assert_eq!((t.life(P0), t.life(P1)), (life, 20), "{name}");
            }
        }),
        // "Kicker {2}{B} / Destroy target creature or planeswalker with mana value 2 or
        // less. If ~ was kicked, instead destroy target creature or planeswalker."
        ("Bloodchief's Thirst", |t, n| {
            cr!("702.33d", "202.3e");
            ruling!(
                "Bloodchief's Thirst",
                "has {X} in its mana cost, X is considered to be 0"
            );
            for kicked in [false, true] {
                *t = TestGame::new(2);
                let two = t.battlefield(P1, "Grizzly Bears");
                let three = t.battlefield(P1, "Centaur Courser");
                let x = with_p1p1(t, P1, "Hangarback Walker", 3);
                let pw2 = t.battlefield(P1, "Wrenn and Six");
                let pw4 = t.battlefield(P1, "Ajani Goldmane");
                let ring = t.battlefield(P1, "Sol Ring");
                let small = [obj(two), obj(x), obj(pw2)];
                let big = [obj(three), obj(pw4)];
                if kicked {
                    cast_kicked(t, n, &["Wastes", "Wastes", "Swamp"], &[obj(pw4)]);
                    offers(t, &small, &[obj(ring)]);
                    offers(t, &big, &[]);
                    destroyed(t, &[pw4], &[two, three, x, pw2, ring]);
                } else {
                    cast_resolve(t, P0, n, &[obj(pw2)]);
                    offers(t, &small, &big);
                    offers(t, &[], &[obj(ring)]);
                    destroyed(t, &[pw2], &[two, three, x, pw4, ring]);
                }
            }
        }),
        // "As an additional cost to cast ~, sacrifice an artifact or creature. / Destroy
        // target creature or Vehicle. If the sacrificed permanent was a Vehicle, draw a
        // card."
        ("Hellish Sideswipe", |t, n| {
            cr!("608.2h");
            for (sac, draws) in [("Smuggler's Copter", 1), ("Sol Ring", 0), ("Hill Giant", 0)] {
                *t = TestGame::new(2);
                let s = t.battlefield(P0, sac);
                let own = [
                    t.battlefield(P0, "Smuggler's Copter"),
                    t.battlefield(P0, "Mind Stone"),
                    t.battlefield(P0, "Grizzly Bears"),
                ];
                let anthem = t.battlefield(P0, "Glorious Anthem");
                let bears = t.battlefield(P1, "Grizzly Bears");
                let copter = t.battlefield(P1, "Smuggler's Copter");
                let ring = t.battlefield(P1, "Sol Ring");
                t.answer_choose(P0, &[obj(s)]);
                cast_resolve(t, P0, n, &[obj(copter)]);
                offers(t, &[obj(bears), obj(copter)], &[obj(ring), obj(anthem)]);
                let c = last_offered(t);
                for id in own {
                    assert!(c.contains(&obj(id)), "an artifact or creature");
                }
                assert_eq!(c.len(), 4, "P0's artifacts and creatures: {c:?}");
                destroyed(t, &[s, copter], &[own[0], own[1], own[2], anthem, bears]);
                assert_eq!(t.hand_size(P0), draws, "{sac}");
            }
            // Nothing to sacrifice: it can't be cast.
            *t = TestGame::new(2);
            t.battlefield(P0, "Glorious Anthem");
            let b = t.battlefield(P1, "Grizzly Bears");
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).target(obj(b)).try_go().is_err());
        }),
        // "Destroy target creature that isn't enchanted. It can't be regenerated."
        ("Brainspoil", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let e = t.battlefield(P1, "Craw Wurm");
            on(t, "Pacifism", e);
            let q = t.battlefield(P1, "Grizzly Bears");
            on(t, "Bonesplitter", q);
            let ring = t.battlefield(P1, "Sol Ring");
            shield(t, w);
            cast_resolve(t, P0, n, &[obj(w)]);
            offers(t, &[obj(w), obj(q)], &[obj(e), obj(ring)]);
            destroyed(t, &[w], &[e, q, ring]);
        }),
        // "Destroy target creature. The Ring tempts you."
        ("Claim the Precious", |t, n| {
            cr!("701.54a", "701.54c", "608.2b");
            ruling!(
                "Claim the Precious",
                "it won't resolve. The Ring won't tempt you."
            );
            let w = t.battlefield(P1, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            t.answer_choose(P0, &[obj(b)]);
            cast_resolve(t, P0, n, &[obj(w)]);
            offers(t, &[obj(w), obj(theirs), obj(a)], &[obj(ring)]);
            destroyed(t, &[w], &[theirs, a, b]);
            assert_eq!(
                last_offered(t),
                vec![obj(a), obj(b)],
                "a creature you control"
            );
            assert_eq!(ring_bearer(&t.g, P0), Some(b));
            assert_eq!(ring_bearer(&t.g, P1), None);
            t.g.recompute();
            let legendary = |t: &TestGame, id: ObjectId| {
                t.obj_now(id)
                    .chars
                    .supertypes
                    .contains(mtg_engine::types::Supertype::Legendary)
            };
            assert!(legendary(t, b) && !legendary(t, a), "the Ring-bearer");
            *t = TestGame::new(2);
            let w = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, "Hill Giant");
            cast_losing_target(t, n, w);
            assert_eq!(ring_bearer(&t.g, P0), None, "the Ring doesn't tempt P0");
        }),
        // "Destroy target land. If that land was a snow land, you gain 1 life."
        ("Thermokarst", |t, n| {
            cr!("205.4g");
            for (name, life) in [("Snow-Covered Forest", 21), ("Forest", 20)] {
                *t = TestGame::new(2);
                let f = t.battlefield(P1, name);
                let snow = t.battlefield(P1, "Boreal Druid");
                cast_resolve(t, P0, n, &[obj(f)]);
                offers(t, &[obj(f)], &[obj(snow)]);
                destroyed(t, &[f], &[snow]);
                assert_eq!((t.life(P0), t.life(P1)), (life, 20), "{name}");
            }
        }),
        // Rocket Volley: "Destroy target nonbasic land."
        ("Maelstrom Artisan // Rocket Volley", |t, n| {
            cr!("723.3a");
            ruling!(
                "Maelstrom Artisan // Rocket Volley",
                "As they cast it, that creature stops being prepared."
            );
            let gate = t.battlefield(P1, "Azorius Guildgate");
            let gate2 = t.battlefield(P0, "Azorius Guildgate");
            let snow = t.battlefield(P1, "Snow-Covered Forest");
            let f = t.battlefield(P1, "Forest");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let m = etb(t, P0, n);
            let copy = t.obj_now(m).prepared.expect("enters prepared");
            t.battlefield(P0, "Wastes");
            assert!(
                t.cast(P0, copy).target(obj(gate)).try_go().is_err(),
                "{{1}}{{R}}"
            );
            t.clear_answers();
            t.battlefield(P0, "Mountain");
            t.cast(P0, copy).target(obj(gate)).go();
            assert_eq!(t.obj_now(m).prepared, None, "no longer prepared");
            t.resolve_all();
            offers(
                t,
                &[obj(gate), obj(gate2)],
                &[obj(snow), obj(f), obj(bears)],
            );
            destroyed(t, &[gate], &[gate2, snow, f, bears, m]);
        }),
        // "Kicker {1}{R} / Destroy target nonblack creature. It can't be regenerated. If ~
        // was kicked, ~ deals damage equal to that creature's power to the creature's
        // controller."
        ("Agonizing Demise", |t, n| {
            cr!("702.33d", "608.2h");
            for (who, kicked, lives) in [
                (P1, false, (20, 20)),
                (P1, true, (20, 14)),
                (P0, true, (14, 20)),
            ] {
                *t = TestGame::new(2);
                let w = t.battlefield(who, "Craw Wurm");
                let black = t.battlefield(P1, "Dross Crocodile");
                let ring = t.battlefield(P1, "Sol Ring");
                shield(t, w);
                if kicked {
                    cast_kicked(t, n, &["Wastes", "Mountain"], &[obj(w)]);
                } else {
                    cast_resolve(t, P0, n, &[obj(w)]);
                }
                offers(t, &[obj(w)], &[obj(black), obj(ring)]);
                destroyed(t, &[w], &[black, ring]);
                assert_eq!((t.life(P0), t.life(P1)), lives);
            }
        }),
        // "Destroy target noncreature permanent. Then that permanent's controller may copy
        // ~ and may choose a new target for that copy."
        ("Chain of Acid", |t, n| {
            cr!("707.10", "707.10c");
            let ring = t.battlefield(P1, "Sol Ring");
            let land = t.battlefield(P1, "Forest");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let thopter = t.battlefield(P1, "Ornithopter");
            let mine = t.battlefield(P0, "Mind Stone");
            let elves = t.battlefield(P0, "Llanowar Elves");
            // P1 copies it, choosing a new target; P0 doesn't copy the copy.
            t.answer_yes(P1, true);
            t.answer_yes(P1, true);
            t.answer_targets(P1, &[obj(mine)]);
            t.answer_yes(P0, false);
            cast_resolve(t, P0, n, &[obj(ring)]);
            offers(
                t,
                &[obj(ring), obj(land), obj(mine)],
                &[obj(bears), obj(thopter)],
            );
            destroyed(t, &[ring, mine], &[land, bears, thopter, elves]);
            let o = target_choices(t, P1)
                .pop()
                .expect("P1 chooses the copy's target");
            assert!(o.contains(&obj(mine)) && o.contains(&obj(land)));
            assert!(!o.contains(&obj(elves)) && !o.contains(&obj(bears)));
            assert_eq!(yes_nos(t, P0), 1, "P0 may copy the copy");
            assert_eq!(t.g.stack.len(), 0);
            // Declined: nothing more is destroyed.
            *t = TestGame::new(2);
            let ring = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Mind Stone");
            t.answer_yes(P1, false);
            cast_resolve(t, P0, n, &[obj(ring)]);
            assert_eq!(
                (yes_nos(t, P0), yes_nos(t, P1)),
                (0, 1),
                "its controller may"
            );
            destroyed(t, &[ring], &[mine]);
        }),
        // "~ can't be countered. / Destroy target permanent. Target player draws four cards.
        // Take an extra turn after this one. / Exile ~."
        ("Rise of the Eldrazi", |t, n| {
            cr!("500.7");
            let f = t.battlefield(P1, "Forest");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let dead = t.graveyard(P1, "Sol Ring");
            let c = pay(t, P0, n);
            let s = t.cast(P0, c).target(obj(f)).target(P1).go();
            p1_casts(t, "Counterspell", &[obj(s)]);
            t.resolve_all();
            let ch = target_choices(t, P0);
            for id in [f, bears, anthem] {
                assert!(ch[0].contains(&obj(id)), "a permanent");
            }
            assert!(!ch[0].contains(&obj(dead)) && !ch[0].contains(&pl(P1)));
            assert_eq!(ch[1], vec![pl(P0), pl(P1)], "a player");
            destroyed(t, &[f], &[bears, anthem]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 4));
            assert_eq!(t.zone(c), Zone::Exile);
            let turn = t.g.turn.number;
            t.advance_to_step(Step::Upkeep);
            assert_eq!((t.g.turn.number, t.g.turn.active), (turn + 1, P0));
            t.advance_to_step(Step::Draw);
            t.advance_to_step(Step::Upkeep);
            assert_eq!(
                (t.g.turn.number, t.g.turn.active),
                (turn + 2, P1),
                "one extra"
            );
        }),
        // "As an additional cost to cast ~, you may behold a Hero. / Destroy target tapped
        // creature. If a Hero was beheld, scry 2."
        ("Hyperion's Atomic Vision", |t, n| {
            cr!("701.4a", "601.2b");
            for (hero, behold, scried) in [
                (Some(Zone::Battlefield), true, vec![2]),
                (Some(Zone::Hand(P0)), true, vec![2]),
                (Some(Zone::Battlefield), false, vec![]),
                (None, true, vec![]),
            ] {
                *t = TestGame::new(2);
                let a = tapped_one(t, P1, "Hill Giant");
                let up = t.battlefield(P1, "Hill Giant");
                let ring = tapped_one(t, P1, "Sol Ring");
                // Neither is a Hero P0 could behold.
                t.battlefield(P1, "Wasp, Shrinking Savior");
                t.battlefield(P0, "Grizzly Bears");
                let hero_at = match hero {
                    Some(Zone::Battlefield) => Some(t.battlefield(P0, "Invisible Woman")),
                    Some(_) => Some(t.hand(P0, "Invisible Woman")),
                    None => None,
                };
                let c = pay(t, P0, n);
                t.cast(P0, c).kicked(behold).target(obj(a)).go();
                // A Hero card in the hand is revealed and stays there.
                if let Some(h) = hero_at {
                    let in_hand = matches!(hero, Some(Zone::Hand(_)));
                    assert_eq!(was_revealed(t, h), in_hand && behold);
                    assert_eq!(Some(t.zone(h)), hero);
                }
                t.clear_answers();
                t.resolve_all();
                offers(t, &[obj(a)], &[obj(up), obj(ring)]);
                destroyed(t, &[a], &[up, ring]);
                assert_eq!(scries(t), scried, "{hero:?} {behold}");
            }
        }),
    ]);
}

#[test]
fn vg5_destroy_x_targets() {
    cr!("107.3a", "601.2c", "701.8a");
    cases(&[
        // "As an additional cost to cast ~, sacrifice X creatures. / Destroy X target
        // nonland permanents."
        ("Immoral Bargain", |t, n| {
            let s: Vec<_> = (0..3)
                .map(|_| t.battlefield(P0, "Llanowar Elves"))
                .collect();
            let a = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P1, "Glorious Anthem");
            let c = t.battlefield(P1, "Sol Ring");
            let land = t.battlefield(P1, "Forest");
            let card = pay(t, P0, n);
            t.answer_choose(P0, &[obj(s[0]), obj(s[1])]);
            t.cast(P0, card).x(2).targets(&[obj(a), obj(b)]).go();
            assert_eq!(dead(t, P0, "Llanowar Elves"), 2, "X creatures sacrificed");
            t.resolve_all();
            offers(t, &[obj(a), obj(b), obj(c), obj(s[2])], &[obj(land)]);
            assert_eq!(target_bounds(t), (2, 2), "X targets");
            destroyed(t, &[a, b, s[0], s[1]], &[c, land, s[2]]);
            let max = t.asked().iter().find_map(|(_, d)| match d {
                Decision::ChooseX { max, .. } => Some(*max),
                _ => None,
            });
            assert_eq!(max, Some(3), "at most as many as P0 has creatures");
        }),
        // "Destroy X target snow lands."
        ("Avalanche", |t, n| {
            let a = t.battlefield(P1, "Snow-Covered Forest");
            let b = t.battlefield(P1, "Boreal Shelf");
            let c = t.battlefield(P1, "Snow-Covered Forest");
            let f = t.battlefield(P1, "Forest");
            let druid = t.battlefield(P1, "Boreal Druid");
            let card = pay(t, P0, n);
            t.battlefield(P0, "Wastes");
            let two = [obj(a), obj(b)];
            assert!(
                t.cast(P0, card).x(2).targets(&two).try_go().is_err(),
                "{{2}}{{2}}{{R}}{{R}}, five lands"
            );
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            t.cast(P0, card).x(2).targets(&two).go();
            assert_eq!(free_lands(t, P0), 0);
            t.resolve_all();
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(f), obj(druid)]);
            assert_eq!(target_bounds(t), (2, 2), "X targets");
            destroyed(t, &[a, b], &[c, f, druid]);
        }),
    ]);
}

#[test]
fn vg5_destroy_and_this_turn() {
    cr!("611.2a", "514.2", "608.2c");
    cases(&[
        // "Gain control of target creature until end of turn. Untap that creature. It gains
        // haste until end of turn. If it's equipped, you may destroy all Equipment attached
        // to that creature."
        ("Awaken the Sleeper", |t, n| {
            for destroy in [true, false] {
                *t = TestGame::new(2);
                let g = t.battlefield_sick(P1, "Hill Giant");
                tap(t, g);
                let bears = t.battlefield(P1, "Grizzly Bears");
                let ring = t.battlefield(P1, "Sol Ring");
                let e1 = t.battlefield(P1, "Bonesplitter");
                let e2 = t.battlefield(P1, "Bone Saw");
                let e3 = t.battlefield(P1, "Bonesplitter");
                let aura = t.battlefield(P1, "Holy Strength");
                for (e, to) in [(e1, g), (e2, g), (aura, g), (e3, bears)] {
                    assert!(t.g.attach(e, obj(to)));
                }
                t.answer_yes(P0, destroy);
                cast_resolve(t, P0, n, &[obj(g)]);
                offers(t, &[obj(g), obj(bears)], &[obj(ring), obj(e1)]);
                assert_eq!(yes_nos(t, P0), 1, "you may");
                assert_eq!(t.obj_now(g).controller, P0);
                assert!(!tapped(t, g) && kw(t, g, KeywordKind::Haste));
                assert!(!kw(t, bears, KeywordKind::Haste));
                assert_eq!((on_bf(t, e1), on_bf(t, e2)), (!destroy, !destroy));
                assert!(
                    on_bf(t, e3) && on_bf(t, aura),
                    "only Equipment attached to it"
                );
                attack_p1(t, &[g]);
                // 3, +1 Holy Strength, +2 Bonesplitter, +1 Bone Saw.
                assert_eq!(t.life(P1), if destroy { 16 } else { 13 });
                after_turn(t);
                assert_eq!(t.obj_now(g).controller, P1, "until end of turn");
                assert!(!kw(t, g, KeywordKind::Haste));
            }
            // Not equipped (an Aura isn't an Equipment): no choice.
            *t = TestGame::new(2);
            let g = t.battlefield(P1, "Hill Giant");
            let aura = t.battlefield(P1, "Holy Strength");
            assert!(t.g.attach(aura, obj(g)));
            cast_resolve(t, P0, n, &[obj(g)]);
            assert_eq!(t.obj_now(g).controller, P0);
            assert_eq!(yes_nos(t, P0), 0);
            assert!(on_bf(t, aura));
        }),
        // "Cast ~ only before the combat damage step. / Target attacking or blocking
        // creature gets +4/+0 until end of turn. Destroy that creature at the beginning of
        // the next end step."
        ("Blood Frenzy", |t, n| {
            cr!("603.7a");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Grizzly Bears");
            let wall = t.battlefield(P1, "Wall of Stone");
            let away = t.battlefield(P1, "Grizzly Bears");
            declare(t, &[(a, pl(P1)), (b, pl(P1))]);
            block(t, P1, &[(wall, b)]);
            t.advance_to(P0, Step::DeclareBlockers);
            assert!(t.g.is_blocking(wall));
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a), obj(b), obj(wall)], &[obj(home), obj(away)]);
            assert_eq!((pt(t, a), pt(t, b)), ((6, 2), (3, 3)));
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 14);
            // The attackers are still attacking, but combat damage has been dealt.
            assert!(t.g.is_attacking(b));
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).target(obj(b)).try_go().is_err());
            t.clear_answers();
            t.advance_to(P0, Step::PostcombatMain);
            assert!(on_bf(t, a), "not before the end step");
            p0_end(t);
            destroyed(t, &[a], &[b, home, wall, away]);
            // An indestructible attacker survives and gets smaller.
            *t = TestGame::new(2);
            let m = t.battlefield(P0, "Darksteel Myr");
            declared(t, &[m]);
            cast_resolve(t, P0, n, &[obj(m)]);
            assert_eq!(pt(t, m), (4, 1));
            p0_end(t);
            assert!(on_bf(t, m));
            after_turn(t);
            assert_eq!(pt(t, m), (0, 1), "until end of turn");
        }),
        // "Target blocking Wall you control gets +10/+0 until end of combat. Prevent all
        // damage that would be dealt to it this turn. Destroy it at the beginning of the
        // next end step."
        ("Glyph of Destruction", |t, n| {
            cr!("615.1", "603.7a", "511.3");
            for plate in [false, true] {
                *t = TestGame::new(2);
                let wall = t.battlefield(P0, "Wall of Wood");
                let home = t.battlefield(P0, "Wall of Wood");
                let bears = t.battlefield(P0, "Grizzly Bears");
                if plate {
                    // "Equipped creature has indestructible."
                    on(t, "Darksteel Plate", wall);
                }
                t.set_step(P1, Step::PrecombatMain);
                let w = t.battlefield(P1, "Craw Wurm");
                let g = t.battlefield(P1, "Elvish Visionary");
                declare(t, &[(w, pl(P0)), (g, pl(P0))]);
                block(t, P0, &[(wall, w), (bears, g)]);
                t.advance_to(P1, Step::DeclareBlockers);
                assert!(t.g.is_blocking(wall) && t.g.is_blocking(bears));
                cast_resolve(t, P0, n, &[obj(wall)]);
                assert_eq!(offered(t), vec![obj(wall)], "a blocking Wall you control");
                assert_eq!((pt(t, wall), pt(t, home)), ((10, 3), (0, 3)));
                t.advance_to(P1, Step::EndOfCombat);
                t.resolve_all();
                assert!(!on_bf(t, w), "dealt 10 damage");
                assert_eq!((damage(t, wall), damage(t, bears)), (0, 1));
                assert_eq!(pt(t, wall), (10, 3), "combat hasn't ended");
                t.advance_to(P1, Step::PostcombatMain);
                assert_eq!(pt(t, wall), (0, 3), "until end of combat");
                cast_resolve(t, P1, "Shock", &[obj(wall)]);
                cast_resolve(t, P1, "Shock", &[obj(home)]);
                assert_eq!((damage(t, wall), damage(t, home)), (0, 2));
                t.advance_to(P1, Step::End);
                t.resolve_all();
                assert_eq!(on_bf(t, wall), plate, "destroyed at the next end step");
                assert!(on_bf(t, home) && on_bf(t, bears));
                if plate {
                    t.advance_to(P0, Step::PrecombatMain);
                    cast_resolve(t, P1, "Shock", &[obj(wall)]);
                    assert_eq!(damage(t, wall), 2, "prevented only that turn");
                }
            }
        }),
        // "Until end of turn, target attacking creature gets +2/+2 and gains trample and
        // 'Whenever this creature deals combat damage to a player, destroy target artifact
        // that player controls.'"
        ("Dreadmaw's Ire", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            let mine = t.battlefield(P0, "Sol Ring");
            let r1 = t.battlefield(P1, "Sol Ring");
            let r2 = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Exploration");
            let elves = t.battlefield(P1, "Llanowar Elves");
            declared(t, &[a, b]);
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a), obj(b)], &[obj(home), obj(elves)]);
            assert_eq!((pt(t, a), pt(t, b)), ((4, 4), (2, 2)));
            assert!(kw(t, a, KeywordKind::Trample) && !kw(t, b, KeywordKind::Trample));
            block(t, P1, &[(elves, a)]);
            t.answer_targets(P0, &[obj(r2)]);
            t.advance_to(P0, Step::EndOfCombat);
            t.resolve_all();
            // 3 trample damage past the Elves, and 2 from the other Bears.
            assert_eq!(t.life(P1), 15);
            offers(t, &[obj(r1), obj(r2)], &[obj(mine), obj(anthem)]);
            destroyed(t, &[r2, elves], &[r1, mine, anthem]);
            assert_eq!(target_choices(t, P0).len(), 2, "one trigger");
            after_turn(t);
            assert_eq!(pt(t, a), (2, 2));
            assert!(!kw(t, a, KeywordKind::Trample));
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[a]);
            assert_eq!(t.life(P1), 13);
            assert!(on_bf(t, r1), "until end of turn");
        }),
    ]);
}

#[test]
fn vg5_destroy_tiered() {
    cr!("702.183a", "701.8a", "601.2c");
    cases(&[
        // "Tiered (Choose one additional cost.) / • Cross-Slash — {0} — Destroy target
        // tapped creature. / • Blade Beam — {1} — Destroy any number of target tapped
        // creatures with different controllers. / • Omnislash — {3}{W} — Destroy all tapped
        // creatures."
        ("Cloud's Limit Break", |t, n| {
            ruling!(
                "Cloud's Limit Break",
                "You must choose exactly one of the listed modes and pay its associated additional cost"
            );
            let board = |t: &mut TestGame| {
                *t = TestGame::new(3);
                [
                    tapped_one(t, P1, "Hill Giant"),
                    tapped_one(t, P1, "Grizzly Bears"),
                    tapped_one(t, P2, "Grizzly Bears"),
                    tapped_one(t, P0, "Craw Wurm"),
                    t.battlefield(P1, "Craw Wurm"),
                    tapped_one(t, P1, "Sol Ring"),
                ]
            };
            let no = |b: &[ObjectId; 6]| [obj(b[4]), obj(b[5])];
            let yes = |b: &[ObjectId; 6]| [obj(b[0]), obj(b[1]), obj(b[2]), obj(b[3])];
            // Cross-Slash, for {1}{W}.
            let b = board(t);
            let c = pay(t, P0, n);
            t.cast(P0, c).modes(&[0]).target(obj(b[0])).go();
            modes_were(t, (1, 1), &[0], false);
            t.resolve_all();
            offers(t, &yes(&b), &no(&b));
            assert_eq!(target_bounds(t), (1, 1));
            destroyed(t, &[b[0]], &b[1..]);
            // Blade Beam, for {1}{W} and {1}: one creature each of three players.
            let b = board(t);
            let c = pay(t, P0, n);
            let three = [obj(b[0]), obj(b[2]), obj(b[3])];
            assert!(
                t.cast(P0, c).modes(&[1]).targets(&three).try_go().is_err(),
                "{{1}} more"
            );
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).modes(&[1]).targets(&three).go();
            modes_were(t, (1, 1), &[0, 1], false);
            assert_eq!(free_lands(t, P0), 0);
            t.resolve_all();
            offers(t, &yes(&b), &no(&b));
            assert_eq!(target_bounds(t), (0, 3), "one creature of each player's");
            destroyed(t, &[b[0], b[2], b[3]], &[b[1], b[4], b[5]]);
            // Two creatures P1 controls can't both be chosen.
            let b = board(t);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Wastes");
            let _ = t
                .cast(P0, c)
                .modes(&[1])
                .targets(&[obj(b[0]), obj(b[1])])
                .try_go();
            t.clear_answers();
            t.resolve_all();
            assert!(on_bf(t, b[0]) || on_bf(t, b[1]), "different controllers");
            // Omnislash, for {1}{W} and {3}{W}.
            let b = board(t);
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 3);
            assert!(
                t.cast(P0, c).modes(&[2]).try_go().is_err(),
                "{{3}}{{W}} more"
            );
            t.clear_answers();
            t.battlefield(P0, "Plains");
            t.cast(P0, c).modes(&[2]).go();
            modes_were(t, (1, 1), &[0, 1, 2], false);
            assert_eq!(free_lands(t, P0), 0);
            t.resolve_all();
            destroyed(t, &b[..4], &b[4..]);
        }),
    ]);
}

#[test]
fn vg5_destroy_granted_abilities() {
    cr!("611.3a", "604.1", "602.2");
    cases(&[
        // "All creatures have 'At the beginning of your upkeep, destroy this creature unless
        // you pay {1}.'"
        ("The Tabernacle at Pendrell Vale", |t, n| {
            cr!("118.12a");
            let tab = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            t.lands(P1, "Wastes", 2);
            t.advance_to(P1, Step::Upkeep);
            t.settle();
            assert_eq!(t.stack_len(), 2, "P1's creatures, not P0's nor an artifact");
            // P1 pays for one and not for the other.
            t.answer_yes(P1, true);
            t.answer_yes(P1, false);
            t.resolve_all();
            assert_eq!(yes_nos(t, P1), 2);
            let (saved, lost) = if on_bf(t, g) { (g, w) } else { (w, g) };
            assert_eq!(free_lands(t, P1), 1, "{{1}}");
            destroyed(t, &[lost], &[saved, a, ring, tab]);
            // P0's upkeep: P0's Bears, which P0 could pay for.
            t.battlefield(P0, "Wastes");
            t.answer_yes(P0, false);
            p0_upkeep(t);
            assert_eq!((yes_nos(t, P0), yes_nos(t, P1)), (1, 2));
            destroyed(t, &[a], &[saved, ring]);
            // Without the Tabernacle, nothing happens in P1's next upkeep.
            t.g.move_object(
                tab,
                Zone::Exile,
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            t.advance_to(P1, Step::Upkeep);
            t.settle();
            assert_eq!(t.stack_len(), 0);
            assert!(on_bf(t, saved));
        }),
        // "All Slivers have '{3}, Sacrifice this permanent: Destroy target permanent.'"
        ("Necrotic Sliver", |t, n| {
            ruling!(
                "Necrotic Sliver",
                "Its ability will continue to affect other Sliver creatures."
            );
            let s = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Metallic Sliver");
            // Changeling: a Sliver that isn't a creature.
            let core = tapped_one(t, P1, "Firdoch Core");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let f = t.battlefield(P0, "Forest");
            let swap = t.battlefield(P0, "Amoeboid Changeling");
            t.lands(P1, "Wastes", 2);
            let has = |t: &mut TestGame, id: ObjectId| {
                t.g.recompute();
                t.obj_now(id)
                    .chars
                    .abilities
                    .iter()
                    .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
                    .any(|a| a.text.to_lowercase().contains("destroy target permanent"))
            };
            assert!(has(t, s) && has(t, theirs) && has(t, core) && !has(t, bears));
            assert!(act(t, P1, theirs, "destroy", &[obj(f)]).is_err(), "{{3}}");
            t.clear_answers();
            t.battlefield(P1, "Wastes");
            act(t, P1, theirs, "destroy", &[obj(f)]).unwrap();
            assert!(!on_bf(t, theirs), "sacrificed");
            assert_eq!(free_lands(t, P1), 0);
            let o = target_choices(t, P1).pop().unwrap();
            assert!([s, core, bears, f].iter().all(|id| o.contains(&obj(*id))));
            assert!(!o.contains(&pl(P0)));
            t.resolve_all();
            destroyed(t, &[f, theirs], &[s, core, bears]);
            // "{T}: Target creature loses all creature types until end of turn."
            act(t, P0, swap, "loses all creature types", &[obj(s)]).unwrap();
            t.resolve_all();
            assert!(!has(t, s) && has(t, core), "no longer a Sliver");
            kill(t, s);
            assert!(!has(t, core), "the Necrotic Sliver left");
        }),
        // "Equipped creature gets +1/+2 and has '{T}: Destroy target Equipment.'"
        ("Manriki-Gusari", |t, n| {
            cr!("301.5");
            let a = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, a);
            let theirs = t.battlefield(P1, "Bonesplitter");
            let ring = t.battlefield(P1, "Sol Ring");
            assert_eq!((pt(t, a), pt(t, other)), ((3, 4), (2, 2)));
            let acts = |t: &mut TestGame, id: ObjectId| {
                t.g.recompute();
                t.obj_now(id).chars.abilities.len()
            };
            assert_eq!((acts(t, a), acts(t, other)), (1, 0));
            t.activate(P0, a, 0, &[obj(theirs)]).unwrap();
            assert!(tapped(t, a), "{{T}}");
            t.resolve_all();
            offers(t, &[obj(e), obj(theirs)], &[obj(ring), obj(a)]);
            destroyed(t, &[theirs], &[e, ring]);
            // "Equip {1}": it moves, and so does what it gives.
            t.battlefield(P0, "Wastes");
            act(t, P0, e, "equip", &[obj(other)]).unwrap();
            assert_eq!(free_lands(t, P0), 0, "{{1}}");
            t.resolve_all();
            assert_eq!((pt(t, a), pt(t, other)), ((2, 2), (3, 4)));
            assert_eq!((acts(t, a), acts(t, other)), (0, 1));
            kill(t, e);
            assert_eq!((pt(t, other), acts(t, other)), ((2, 2), 0));
        }),
    ]);
}

/// None of these cards says that what it destroys can't be regenerated: a permanent with a
/// regeneration shield survives each of them, and one without is destroyed (CR 701.8c).
#[test]
fn vg5_destroyed_permanents_can_be_regenerated() {
    cr!("701.8c", "701.19a");
    let (giant, bears, wurm, ring) = ("Hill Giant", "Grizzly Bears", "Craw Wurm", "Sol Ring");
    // The card, its modes, and a permanent it destroys.
    let table: &[(&str, &[usize], &str)] = &[
        ("Avengers Disassembled", &[1], "Forest"),
        ("Betrayal of Flesh", &[0], giant),
        ("Bloodchief's Thirst", &[], bears),
        ("Brotherhood's End", &[1], ring),
        ("Chain of Acid", &[], ring),
        ("Claim the Precious", &[], giant),
        ("Cloud's Limit Break", &[0], giant),
        ("Crisis of Conscience", &[1], giant),
        ("Deadly Plot", &[0], giant),
        ("Echoing Ruin", &[], ring),
        ("Explosive Derailment", &[1], ring),
        ("Fated Retribution", &[], giant),
        ("Filigree Fracture", &[], ring),
        ("Fire of Orthanc", &[], ring),
        ("Flash Flood", &[0], giant),
        ("Frenzied Tilling", &[], "Forest"),
        ("HULK SMASH!", &[0], ring),
        ("Hearth Charm", &[0], "Ornithopter"),
        ("Hellish Sideswipe", &[], giant),
        ("Hull Breach", &[0], ring),
        ("Hyperion's Atomic Vision", &[], giant),
        ("It's Clobberin' Time!", &[1], ring),
        ("Kill! Maim! Burn!", &[1], giant),
        ("Molten Collapse", &[0], giant),
        ("Mwonvuli Acid-Moss", &[], "Forest"),
        ("No Witnesses", &[], giant),
        ("Null Elemental Blast", &[1], "Watchwolf"),
        ("Obscura Charm", &[2], bears),
        ("Over the Edge", &[0], ring),
        ("Overload", &[], ring),
        ("Paraselene", &[], "Glorious Anthem"),
        ("Plow Through", &[1], "Smuggler's Copter"),
        ("Righteous Fury", &[], giant),
        ("Rip Apart", &[1], ring),
        ("Rise of the Eldrazi", &[], giant),
        ("Scout the City", &[1], "Wind Drake"),
        ("Shatter the Source", &[1], ring),
        ("Shower of Arrows", &[], ring),
        ("Shredder's Technique", &[], giant),
        ("Swift Demise", &[], giant),
        ("Thermokarst", &[], "Forest"),
        ("Thraben Charm", &[1], "Glorious Anthem"),
        ("Tyrant's Scorn", &[0], bears),
        ("Valorous Stance", &[1], wurm),
        ("Villainous Wrath", &[], giant),
        ("Vraska's Final Mercy", &[0], giant),
        ("Weed Strangle", &[], giant),
    ];
    rows(
        table,
        |r| r.0,
        |(n, modes, what)| {
            for regenerates in [true, false] {
                let mut t = TestGame::new(2);
                let id = tapped_one(&mut t, P1, what);
                if regenerates {
                    cast_resolve(&mut t, P1, "Reknit", &[obj(id)]);
                }
                // For Hellish Sideswipe's cost and Explosive Derailment's mode.
                t.battlefield(P0, "Ornithopter");
                t.lands(P0, "Wastes", 2);
                t.answer_yes(P1, false);
                let c = pay(&mut t, P0, n);
                t.answer_targets(P0, &[obj(id)]);
                t.cast(P0, c).kicked(false).modes(modes).go();
                t.resolve_all();
                assert_eq!(on_bf(&t, id), regenerates, "{what}");
            }
        },
    );
}
