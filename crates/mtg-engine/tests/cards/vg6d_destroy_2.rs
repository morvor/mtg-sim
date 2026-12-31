//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger when a permanent
//! enters and destroy others, each alone keeping a round-trip card from being verified. Each
//! case counts what triggers for the event and its near misses, checks exactly which targets
//! were offered, and lists everything that changes in the game as the ability resolves
//! (`vg6d_common::res`).

use super::vg6d_common::*;

#[test]
fn it_enters_and_destroys_a_target_creature_with_a_quality() {
    cr!("603.6a", "603.3d", "115.1d", "701.8a");
    cases(&[
        // "Flash. Rites of Banishment — When this creature enters, destroy target attacking
        // creature. If that creature is a Demon, exile it instead."
        ("Grey Knight Paragon", |t, n| {
            cr!("508.1k", "614.1a");
            enters(t, P0, n, 0);
            next_main(t, P1);
            let z = zoo(t, P1);
            let (g, d) = (
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P1, "Grinning Demon"),
            );
            // One attacks without tapping, and one is tapped without attacking.
            let v = t.battlefield(P1, "Serra Angel");
            tap(t, z.bear);
            // (A token too, with an indestructible counter.)
            let k = copy_token(t, P1, "Grinning Demon");
            add(t, k, "indestructible", 1);
            attack_n(t, &[g, d, v, k], 0);
            {
                let f = &mut fork(t);
                came_at(f, n, &[obj(k)]);
                res(f, &["Grinning Demon@1 -> gone"]);
            }
            came_at(t, n, &[obj(g)]);
            offered(t, &objs(&[g, d, v, k]));
            may_regenerate(t, g);
            res(t, &["Hill Giant@1 -> G1"]);
            // A Demon, attacking and untapped.
            untap(t, d);
            came_at(t, n, &[obj(d)]);
            res(t, &["Grinning Demon@1 -> X"]);
            assert!(t.on_battlefield(z.bear));
        }),
        // "Flash. When Red Guardian enters, destroy target creature an opponent controls that
        // dealt damage this turn."
        ("Red Guardian, Super-Soldier", |t, n| {
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            hits(t, b.ring, obj(b.bear), 1);
            hits(t, a.bear, pl(P1), 1);
            hits(t, b.jace, pl(P1), 1);
            let r = enters(t, P0, n, 0);
            vanish(t, r);
            hits(t, g, pl(P0), 1);
            let w = t.battlefield(P1, "Craw Wurm");
            hits(t, w, pl(P0), 1);
            let r = came_at(t, n, &[obj(g)]);
            offered(t, &objs(&[g, w]));
            may_regenerate(t, g);
            let mut f = fork(t);
            res(t, &["Hill Giant@1 -> G1"]);
            // The next turn it hasn't dealt damage.
            vanish(&mut f, r);
            f.resolve_all();
            let g = f.battlefield(P1, "Hill Giant");
            hits(&mut f, g, pl(P0), 1);
            fresh(&mut f);
            enters(&mut f, P0, n, 0);
        }),
        // "When Elektra enters, destroy target creature an opponent controls with power 3 or
        // less."
        ("Elektra, Daughter of the Hand", |t, n| {
            cr!("608.2b");
            zoo(t, P0);
            let b = zoo(t, P1);
            let g = t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Air Elemental");
            // (Not a creature: a 3/3 Vehicle.)
            t.battlefield(P1, "Smuggler's Copter");
            came_at(t, n, &[obj(g)]);
            offered(t, &objs(&[b.bear, g]));
            may_regenerate(t, g);
            let mut f = fork(t);
            res(t, &["Hill Giant@1 -> G1"]);
            // Its power is 6 as the ability resolves.
            f.g.recompute();
            cast_resolve_top(&mut f, P1, "Giant Growth", obj(g));
            res(&mut f, &[]);
        }),
        // "Exterminate! — When this creature enters, destroy target creature an opponent
        // controls. That player loses 3 life."
        ("Dalek Drone", |_, n| {
            let t = &mut TestGame::new(3);
            zoo(t, P0);
            let (b, g) = (zoo(t, P1), t.battlefield(P1, "Hill Giant"));
            let c = t.battlefield(P2, "Hill Giant");
            // P2 controls P1's Giant.
            give(t, g, P2);
            came_at(t, n, &[obj(g)]);
            offered(t, &objs(&[b.bear, g, c]));
            may_regenerate(t, g);
            res(t, &["Hill Giant@2 -> G1", "P2 life -3"]);
        }),
        // "When this creature enters, destroy target creature an opponent controls. You gain 3
        // life."
        ("Lamentation", |t, n| {
            cr!("608.2b");
            ruling!("Lamentation", "If the target creature is an illegal target as Lamentation's first ability tries to resolve, it won't resolve and none of its effects will happen. You won't gain life.");
            zoo(t, P0);
            let (b, g) = (zoo(t, P1), t.battlefield(P1, "Hill Giant"));
            came_at(t, n, &[obj(g)]);
            offered(t, &objs(&[b.bear, g]));
            may_regenerate(t, g);
            let mut f = fork(t);
            res(t, &["Hill Giant@1 -> G1", "P0 life +3"]);
            vanish(&mut f, g);
            res(&mut f, &[]);
        }),
        // "When this creature enters, destroy target creature with power 4 or greater. It can't
        // be regenerated."
        ("Big Game Hunter", |t, n| {
            cr!("701.19c");
            zoo(t, P0);
            let own = t.battlefield(P0, "Air Elemental");
            t.battlefield(P1, "Hill Giant");
            let (a, w) = (
                t.battlefield(P1, "Air Elemental"),
                t.battlefield(P1, "Craw Wurm"),
            );
            shield(t, a);
            // (Not a creature: a 6/4 Vehicle.)
            t.battlefield(P1, "Demolition Stomper");
            came_at(t, n, &[obj(a)]);
            offered(t, &objs(&[own, a, w]));
            res(t, &["Air Elemental@1 -> G1"]);
        }),
        // "When this creature enters, destroy target creature you don't control that was dealt
        // damage this turn."
        ("Covert Cutpurse // Covetous Geist", |t, n| {
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            hits(t, a.ring, obj(a.bear), 1);
            hits(t, a.ring, obj(b.jace), 1);
            enters(t, P0, n, 0);
            hits(t, a.ring, obj(g), 1);
            let w = t.battlefield(P1, "Craw Wurm");
            hits(t, a.ring, obj(w), 1);
            came_at(t, n, &[obj(g)]);
            offered(t, &objs(&[g, w]));
            may_regenerate(t, g);
            res(t, &["Hill Giant@1 -> G1"]);
            hits(t, a.ring, obj(b.bear), 1);
            fresh(t);
            enters(t, P0, n, 0);
        }),
        // "When this Siege enters, destroy target non-Elf creature an opponent controls with
        // power X or less, where X is the number of lands you control."
        ("Invasion of Lorwyn // Winnowing Forces", |t, n| {
            cr!("608.2b");
            let a = zoo(t, P0);
            let ls = t.lands(P0, "Plains", 2);
            let (b, g) = (zoo(t, P1), t.battlefield(P1, "Hill Giant"));
            t.lands(P1, "Forest", 4);
            t.battlefield(P1, "Air Elemental");
            t.battlefield(P1, "Llanowar Elves");
            // (Not a creature: a 3/3 Vehicle.)
            t.battlefield(P1, "Smuggler's Copter");
            came_at(t, n, &[obj(g)]);
            offered(t, &objs(&[b.bear, g]));
            may_regenerate(t, g);
            let mut f = fork(t);
            res(t, &["Hill Giant@1 -> G1"]);
            // Only two lands as it resolves.
            vanish(&mut f, ls[0]);
            res(&mut f, &[]);
            // No land: X is 0.
            let m = t.battlefield(P1, "Ornithopter");
            t.battlefield(P1, "Memnite");
            for l in [ls[0], ls[1], a.land] {
                vanish(t, l);
            }
            came_at(t, n, &[obj(m)]);
            offered(t, &objs(&[m]));
            res(t, &["Ornithopter@1 -> G1"]);
        }),
        // "When this creature enters, destroy target nonblack creature."
        ("Dakmor Lancer", |t, n| {
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            t.battlefield(P1, "Bog Imp");
            came_at(t, n, &[obj(b.bear)]);
            offered(t, &objs(&[a.bear, b.bear]));
            may_regenerate(t, b.bear);
            res(t, &["Grizzly Bears@1 -> G1"]);
        }),
        // "When this creature enters, destroy target nonblack creature. It can't be
        // regenerated."
        ("Dark Hatchling", |t, n| {
            cr!("701.19c");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            t.battlefield(P1, "Bog Imp");
            shield(t, b.bear);
            came_at(t, n, &[obj(b.bear)]);
            offered(t, &objs(&[a.bear, b.bear]));
            res(t, &["Grizzly Bears@1 -> G1"]);
        }),
        // "When U.S.S. Excelsior enters, destroy target tapped creature an opponent controls."
        ("U.S.S. Excelsior, Cutting Edge", |t, n| {
            cr!("608.2b");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let (g, w) = (
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P1, "Craw Wurm"),
            );
            for x in [a.bear, b.ring, b.jace, g, w] {
                tap(t, x);
            }
            came_at(t, n, &[obj(g)]);
            offered(t, &objs(&[g, w]));
            may_regenerate(t, g);
            let mut f = fork(t);
            res(t, &["Hill Giant@1 -> G1"]);
            untap(&mut f, g);
            res(&mut f, &[]);
        }),
        // "When this Case enters, destroy up to one target creature that was dealt damage this
        // turn."
        ("Case of the Gorgon's Kiss", |t, n| {
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            for x in [a.bear, g, b.jace] {
                hits(t, a.ring, obj(x), 1);
            }
            came_at(t, n, &[obj(g)]);
            offered_n(t, (0, 1), &objs(&[a.bear, g]));
            may_regenerate(t, g);
            res(t, &["Hill Giant@1 -> G1"]);
            t.answer_targets(P0, &[]);
            came(t, n);
            res(t, &[]);
            // Damage of an earlier turn: no target.
            fresh(t);
            let aims = target_choices(t, P0).len();
            t.enter(P0, n);
            t.settle();
            res(t, &[]);
            let since = target_choices(t, P0);
            assert!(since[aims..].iter().all(|c| c.is_empty()));
        }),
        // "Revolt — When this creature enters, if a permanent left the battlefield under your
        // control this turn, destroy target tapped creature an opponent controls."
        ("Deadeye Harpooner", |t, n| {
            cr!("603.4");
            ruling!(
                "Deadeye Harpooner",
                "Tokens that leave the battlefield will satisfy a revolt ability."
            );
            ruling!(
                "Deadeye Harpooner",
                "A permanent you controlled must have left the battlefield earlier in the turn"
            );
            ruling!("Deadeye Harpooner", "They don't apply multiple times if more than one permanent you controlled left the battlefield. They don't check whether the permanent that left the battlefield is still in the zone it moved to.");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            for x in [a.bear, b.ring, g] {
                tap(t, x);
            }
            // (Untapped, and it entered this turn.)
            t.battlefield(P1, "Runeclaw Bear");
            let m = t.battlefield(P0, "Memnite");
            let k = soldiers(t, P0)[0];
            enters(t, P0, n, 0);
            // A permanent of P0's that P1 controls.
            give(t, m, P1);
            moves(t, m, Zone::Graveyard(P0));
            enters(t, P0, n, 0);
            moves(t, k, Zone::Hand(P0));
            let w = t.battlefield(P1, "Craw Wurm");
            tap(t, w);
            aim(t, g);
            enters_n(t, n, 1);
            offered(t, &objs(&[g, w]));
            may_regenerate(t, g);
            // Two permanents have left, and one of them its graveyard too.
            {
                let mut f = fork(t);
                f.resolve();
                let o = f.battlefield(P0, "Memnite");
                moves(&mut f, o, Zone::Graveyard(P0));
                let o = f.g.current(o);
                moves(&mut f, o, Zone::Exile);
                enters_n(&mut f, n, 1);
            }
            res(t, &["Hill Giant@1 -> G1"]);
            // In the next turn nothing has left yet.
            fresh(t);
            tap(t, b.bear);
            enters(t, P0, n, 0);
        }),
    ]);
}

#[test]
fn it_enters_and_destroys_a_target_permanent_of_several_kinds() {
    cr!("603.6a", "115.1d", "701.8a");
    cases(&[
        // "Enchant artifact or creature you control. When this Aura enters, destroy target
        // creature or planeswalker an opponent controls."
        ("Twisted Embrace", |t, n| {
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(a.ring)]);
            t.answer_targets(P0, &[obj(b.jace)]);
            t.cast(P0, c).go();
            t.resolve();
            stacked(t, 1, "it entered");
            offered(t, &objs(&[b.bear, b.jace]));
            may_regenerate(t, b.jace);
            res(t, &["Jace Beleren@1 -> G1"]);
            aim(t, b.bear);
            let c = pay(t, P0, n);
            t.script.lock().unwrap().queues[0]
                .push_front((DecisionKind::Targets, Answer::Entities(vec![obj(a.ring)])));
            t.cast(P0, c).go();
            t.resolve();
            may_regenerate(t, b.bear);
            res(t, &["Grizzly Bears@1 -> G1"]);
            // Another Aura.
            t.battlefield(P1, "Hill Giant");
            cast_n(t, P0, "Holy Strength", &[obj(a.bear)], 0);
            t.resolve();
            stacked(t, 0, "another Aura entered");
        }),
        // "When this Spacecraft enters, destroy target noncreature permanent. Then this
        // Spacecraft deals 4 damage to each creature."
        ("Extinguisher Battleship", |t, n| {
            cr!("120.3e", "608.2b", "113.7a");
            ruling!("Extinguisher Battleship", "it won’t resolve and none of its effects will happen. No creatures will be dealt damage.");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            t.battlefield(P0, "Mahamoti Djinn");
            let d = t.battlefield(P1, "Mahamoti Djinn");
            t.battlefield(P1, "Craw Wurm");
            let c = came_at(t, n, &[obj(b.land)]);
            let of = |z: &Zoo| vec![z.ring, z.seal, z.land, z.jace];
            offered(t, &objs(&[of(&a), of(&b), vec![c]].concat()));
            may_regenerate(t, b.land);
            let mut f = fork(t);
            let creatures = [
                "Grizzly Bears@0 -> G0",
                "Grizzly Bears@1 -> G1",
                "Mahamoti Djinn@0 dmg 4",
                "Mahamoti Djinn@1 dmg 4",
                "Craw Wurm@1 -> G1",
            ];
            let want = [&["Forest@1 -> G1"], &creatures[..]].concat();
            tokens_alike(t, &want);
            res(t, &want);
            assert_eq!(dealt(t, c, obj(d)), 4);
            vanish(&mut f, b.land);
            res(&mut f, &[]);
            // It's the target itself: it deals the damage all the same.
            let c = f.enter(P0, n);
            aim(&mut f, c);
            stacked(&mut f, 1, "another one entered");
            let itself = ["Extinguisher Battleship@0 -> G0"];
            res(&mut f, &[&itself, &creatures[..]].concat());
        }),
        // "When this Vehicle enters, destroy target nonland permanent an opponent controls with
        // mana value 4 or less."
        ("Thundering Broodwagon", |t, n| {
            cr!("202.3");
            zoo(t, P0);
            let (b, g) = (zoo(t, P1), t.battlefield(P1, "Hill Giant"));
            t.battlefield(P1, "Air Elemental");
            came_at(t, n, &[obj(g)]);
            offered(t, &objs(&[b.bear, b.ring, b.seal, b.jace, g]));
            may_regenerate(t, g);
            res(t, &["Hill Giant@1 -> G1"]);
            came_at(t, n, &[obj(b.seal)]);
            res(t, &["Seal of Cleansing@1 -> G1"]);
        }),
        // "When this creature enters, destroy target nonland permanent an opponent controls."
        ("Meteor Golem", |t, n| {
            zoo(t, P0);
            let (b, g) = (zoo(t, P1), t.battlefield(P1, "Air Elemental"));
            came_at(t, n, &[obj(b.jace)]);
            offered(t, &objs(&[b.bear, b.ring, b.seal, b.jace, g]));
            res(t, &["Jace Beleren@1 -> G1"]);
            came_at(t, n, &[obj(g)]);
            may_regenerate(t, g);
            res(t, &["Air Elemental@1 -> G1"]);
        }),
        // "Flying. When Storm enters, destroy up to one target artifact, enchantment, or
        // creature with flying."
        ("Storm, Shaker of Skies", |t, n| {
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let e = t.battlefield(P1, "Air Elemental");
            let c = came_at(t, n, &[obj(e)]);
            offered_n(t, (0, 1), &objs(&[a.ring, a.seal, b.ring, b.seal, e, c]));
            may_regenerate(t, e);
            res(t, &["Air Elemental@1 -> G1"]);
            vanish(t, c);
            t.answer_targets(P0, &[]);
            came(t, n);
            res(t, &[]);
        }),
        // "Flash. Synaptic Disintegrator — When this creature enters, destroy up to one target
        // creature and target player mills three cards."
        ("Necron Deathmark", |t, n| {
            cr!("701.17a", "601.2c");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let c = came_at(t, n, &[obj(b.bear), pl(P1)]);
            nth_offer(t, 1, (0, 1), &objs(&[a.bear, b.bear, c]));
            nth_offer(t, 0, (1, 1), &[pl(P0), pl(P1)]);
            may_regenerate(t, b.bear);
            res(t, &["Grizzly Bears@1 -> G1", "3x Filler@L1 -> G1"]);
            t.answer_targets(P0, &[]);
            came_at(t, n, &[pl(P0)]);
            res(t, &["3x Filler@L0 -> G0"]);
        }),
        // "Flash. When The Black Arrow enters, it deals 1 damage to any target. If a Dragon is
        // dealt damage this way, destroy it."
        ("The Black Arrow", |t, n| {
            cr!("115.4", "120.3e", "615.1");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let (d, g) = (
                t.battlefield(P1, "Shivan Dragon"),
                t.battlefield(P1, "Hill Giant"),
            );
            t.battlefield(P0, "Shivan Dragon");
            let mine = t.named_on_battlefield("Shivan Dragon");
            let c = came_at(t, n, &[obj(d)]);
            let mut all = objs(&[a.bear, a.jace, b.bear, b.jace, g, mine[0], mine[1]]);
            all.extend([pl(P0), pl(P1)]);
            offered(t, &all);
            may_regenerate(t, d);
            let mut f = fork(t);
            res(t, &["Shivan Dragon@1 -> G1"]);
            assert_eq!(dealt(t, c, obj(d)), 1);
            // The damage is prevented: the Dragon isn't dealt damage.
            let salve = pay(&mut f, P1, "Healing Salve");
            f.cast(P1, salve).modes(&[1]).target(d).go();
            f.resolve();
            res(&mut f, &[]);
            // No Dragon.
            vanish(t, c);
            let c = came_at(t, n, &[obj(g)]);
            res(t, &["Hill Giant@1 dmg 1"]);
            vanish(t, c);
            came_at(t, n, &[pl(P1)]);
            res(t, &["P1 life -1"]);
        }),
    ]);
}

#[test]
fn it_enters_and_destroys_all_of_a_kind() {
    cr!("603.6a", "701.8a");
    cases(&[
        // "When Ob Nixilis enters, destroy all tapped creatures your opponents control. You
        // gain 1 life for each creature destroyed this way."
        ("Ob Nixilis, the Ascended", |_, n| {
            cr!("701.19b", "702.12b");
            let t = &mut TestGame::new(3);
            let (a, b, c) = (zoo(t, P0), zoo(t, P1), zoo(t, P2));
            let g = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Craw Wurm");
            let m = t.battlefield(P2, "Darksteel Myr");
            t.battlefield(P2, "Air Elemental");
            for x in [a.bear, b.bear, b.ring, b.jace, c.bear, c.land, g, r, m] {
                tap(t, x);
            }
            // One is indestructible, and one regenerates: they aren't destroyed.
            shield(t, r);
            came(t, n);
            let want = [
                "Grizzly Bears@1 -> G1",
                "Hill Giant@1 -> G1",
                "Grizzly Bears@2 -> G2",
                "P0 life +3",
            ];
            tokens_alike(t, &want);
            res(t, &want);
        }),
        // "When this creature enters, if you cast it from your hand, destroy all non-Dinosaur
        // creatures."
        ("Wakening Sun's Avatar", |t, n| {
            cr!("603.4");
            ruling!("Wakening Sun's Avatar", "If you put Wakening Sun's Avatar onto the battlefield from your hand without casting it, its ability won't trigger.");
            ruling!("Wakening Sun's Avatar", "If you cast a creature spell that enters the battlefield as a copy of Wakening Sun's Avatar, such as Clone, the enters-the-battlefield ability will trigger.");
            zoo(t, P0);
            let b = zoo(t, P1);
            t.battlefield(P0, "Raptor Companion");
            t.battlefield(P1, "Raptor Companion");
            not_from_hand(t, n, 0);
            cast_n(t, P0, n, &[], 0);
            t.resolve();
            stacked(t, 1, "it was cast from hand");
            may_regenerate(t, b.bear);
            let want = ["Grizzly Bears@0 -> G0", "Grizzly Bears@1 -> G1"];
            tokens_alike(t, &want);
            res(t, &want);
            cloned_from_hand(t, n);
        }),
        // "When this creature enters, if you cast it from your hand, destroy all nonartifact,
        // nonblack creatures. They can't be regenerated."
        ("Reiver Demon", |t, n| {
            cr!("603.4", "701.19c");
            ruling!(
                "Reiver Demon",
                "will still trigger as long as you cast that creature spell from your hand"
            );
            zoo(t, P0);
            let b = zoo(t, P1);
            for p in [P0, P1] {
                t.battlefield(p, "Bog Imp");
                t.battlefield(p, "Ornithopter");
            }
            shield(t, b.bear);
            not_from_hand(t, n, 0);
            cast_n(t, P0, n, &[], 0);
            t.resolve();
            stacked(t, 1, "it was cast from hand");
            let want = ["Grizzly Bears@0 -> G0", "Grizzly Bears@1 -> G1"];
            tokens_alike(t, &want);
            res(t, &want);
            cloned_from_hand(t, n);
        }),
        // "When this creature enters, if you cast it, destroy all nonartifact creatures."
        ("Crystalline Entity", |t, n| {
            cr!("603.4");
            zoo(t, P0);
            let b = zoo(t, P1);
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P1, "Ornithopter");
            cast_n(t, P0, n, &[], 0);
            t.resolve();
            stacked(t, 1, "it was cast");
            may_regenerate(t, b.bear);
            let want = ["Grizzly Bears@0 -> G0", "Grizzly Bears@1 -> G1"];
            tokens_alike(t, &want);
            res(t, &want);
            // Cast from exile it triggers too.
            t.battlefield(P1, "Grizzly Bears");
            not_from_hand(t, n, 1);
        }),
        // "Will of the council — When this creature enters, starting with you, each player votes
        // for grace or condemnation. If grace gets more votes, each player returns each creature
        // card from their graveyard to the battlefield. If condemnation gets more votes or the
        // vote is tied, destroy all creatures other than this creature."
        ("Magister of Worth", |_, n| {
            cr!("701.38a");
            ruling!(
                "Magister of Worth",
                "No player votes until the spell or ability resolves."
            );
            ruling!(
                "Magister of Worth",
                "You must vote for one of the available options. You can't abstain."
            );
            for (votes, grace) in [
                (vec![0, 1, 0], true),
                (vec![1, 0, 1], false),
                (vec![0, 0], true),
                (vec![0, 1], false),
                (vec![1, 0], false),
            ] {
                let k = votes.len();
                let t = &mut TestGame::new(k);
                let theirs = zoo(t, P1);
                zoo(t, P0);
                t.battlefield(P1, "Watchwolf");
                for p in [P0, P1] {
                    t.graveyard(p, "Hill Giant");
                    t.graveyard(p, "Forest");
                }
                t.graveyard(P1, "Raptor Companion");
                for (i, v) in votes.iter().enumerate() {
                    vote(t, PlayerId(i as u8), *v);
                }
                let m = came(t, n);
                assert!(voters(t).is_empty(), "before it resolves");
                {
                    // P1 owns and controls Magister by then.
                    let f = &mut fork_answered(t);
                    f.g.obj_mut(m).owner = P1;
                    give(f, m, P1);
                    f.resolve_all();
                    assert_eq!(voters(f), [P0, P1, P2][..k], "in turn order from P0");
                }
                if grace {
                    res(
                        t,
                        &[
                            "Hill Giant@G0 -> B0",
                            "Hill Giant@G1 -> B1",
                            "Raptor Companion@G1 -> B1",
                        ],
                    );
                } else {
                    may_regenerate(t, theirs.bear);
                    let want = [
                        "Grizzly Bears@0 -> G0",
                        "Grizzly Bears@1 -> G1",
                        "Watchwolf@1 -> G1",
                    ];
                    tokens_alike(t, &want);
                    res(t, &want);
                }
                assert_eq!(voters(t), [P0, P1, P2][..k], "in turn order from P0");
                assert_eq!(last_options(t).len(), 2, "grace or condemnation");
            }
        }),
    ]);
}

#[test]
fn when_you_do_something_as_it_enters_destroy_or_when_an_aura_falls_off() {
    cr!("603.12", "701.8a");
    cases(&[
        // "When this Equipment enters, you may pay {2}. When you do, for each opponent, destroy
        // up to one target creature or planeswalker that player controls."
        ("Lich's Relic", |_, n| {
            let t = &mut TestGame::new(3);
            let a = zoo(t, P0);
            tap(t, a.land);
            let (b, c) = (zoo(t, P1), zoo(t, P2));
            // (P1 could pay {2} too.)
            untap(t, b.ring);
            t.lands(P0, "Wastes", 3);
            came(t, n);
            assert_eq!(aimed(t), 0, "no target yet");
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            assert_eq!((aimed(&f), untapped(&f, P0, "Wastes")), (0, 3));
            for (at, want) in [
                (
                    vec![vec![obj(b.bear)], vec![obj(c.jace)]],
                    vec!["Grizzly Bears@1 -> G1", "Jace Beleren@2 -> G2"],
                ),
                (
                    vec![vec![], vec![obj(c.bear)]],
                    vec!["Grizzly Bears@2 -> G2"],
                ),
                (vec![vec![], vec![]], vec![]),
            ] {
                let f = &mut fork(t);
                for e in &at {
                    f.answer_targets(P0, e);
                }
                f.answer_yes(P0, true);
                f.resolve();
                stacked(f, 1, "P0 paid");
                assert_eq!((untapped(f, P0, "Wastes"), yn(f)), (1, 1), "for {{2}}");
                nth_offer(f, 1, (0, 1), &objs(&[b.bear, b.jace]));
                nth_offer(f, 0, (0, 1), &objs(&[c.bear, c.jace]));
                if at[1] == [obj(c.bear)] {
                    may_regenerate(f, c.bear);
                }
                res(f, &want);
            }
        }),
        // "When Killmonger enters, you may sacrifice another creature. When you do, destroy
        // target nonland permanent an opponent controls."
        ("Killmonger, Scourge of Wakanda", |t, n| {
            cr!("701.21a");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let o = t.battlefield(P0, "Ornithopter");
            // (P0 controls a token and P1's Giant too.)
            let (tok, g) = (token(t, P0), t.battlefield(P1, "Hill Giant"));
            give(t, g, P0);
            let k = came(t, n);
            let mut f = fork(t);
            may_sac(&mut f, None);
            f.resolve();
            stacked(&mut f, 0, "nothing was sacrificed");
            assert!(f.on_battlefield(a.bear) && f.on_battlefield(o) && f.on_battlefield(k));
            only_asked_p0(&f);
            may_sac(t, Some(o));
            aim(t, b.jace);
            // P1 owns and controls Killmonger by now, in P1's turn: the ability is P0's.
            {
                let mut f = fork_answered(t);
                f.g.obj_mut(k).owner = P1;
                give(&mut f, k, P1);
                jump(&mut f, P1);
                f.resolve();
                stacked(&mut f, 1, "P0 sacrificed one");
                chose(&f, P0, (1, 1), &objs(&[a.bear, o, tok, g]));
                res(&mut f, &["Jace Beleren@1 -> G1"]);
                only_asked_p0(&f);
            }
            t.resolve();
            stacked(t, 1, "P0 sacrificed one");
            assert_eq!(yn(t), 1, "one question");
            chose(t, P0, (1, 1), &objs(&[a.bear, o, tok, g]));
            assert_eq!(t.zone(o), Zone::Graveyard(P0));
            offered(t, &objs(&[b.bear, b.ring, b.seal, b.jace]));
            may_regenerate(t, b.jace);
            res(t, &["Jace Beleren@1 -> G1"]);
            only_asked_p0(t);
        }),
        // "When The Fire Nation Drill enters, you may tap it. When you do, destroy target
        // creature with power 4 or less."
        ("The Fire Nation Drill", |t, n| {
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let e = t.battlefield(P1, "Air Elemental");
            t.battlefield(P1, "Mahamoti Djinn");
            // (Not a creature: a 3/3 Vehicle.)
            t.battlefield(P1, "Smuggler's Copter");
            let d = came(t, n);
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            assert_eq!(aimed(&f), 0);
            // Tapped already, it can't be tapped.
            let mut f = fork(t);
            tap(&mut f, d);
            f.answer_yes(P0, true);
            f.resolve();
            stacked(&mut f, 0, "it was tapped already");
            aim(t, e);
            t.answer_yes(P0, true);
            t.resolve();
            stacked(t, 1, "P0 tapped it");
            assert!(tapped(t, d) && yn(t) == 1);
            offered(t, &objs(&[a.bear, b.bear, e]));
            may_regenerate(t, e);
            res(t, &["Air Elemental@1 -> G1"]);
        }),
        // "Exploit. When this creature exploits a creature, destroy target planeswalker."
        ("Graf Reaver", |t, n| {
            cr!("702.110a", "702.110b");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let r = t.enter(P0, n);
            stacked(t, 1, "exploit");
            let mut f = fork(t);
            may_sac(&mut f, None);
            f.resolve();
            stacked(&mut f, 0, "it exploited nothing");
            may_sac(t, Some(a.bear));
            aim(t, b.jace);
            t.resolve();
            stacked(t, 1, "it exploited the Bears");
            assert_eq!(t.zone(a.bear), Zone::Graveyard(P0));
            offered(t, &objs(&[a.jace, b.jace]));
            may_regenerate(t, b.jace);
            res(t, &["Jace Beleren@1 -> G1"]);
            // Another creature exploits one.
            let m = t.battlefield(P0, "Memnite");
            t.enter(P0, "Silumgar Butcher");
            may_sac(t, Some(m));
            t.resolve();
            assert_eq!(t.zone(m), Zone::Graveyard(P0));
            stacked(t, 1, "only the Butcher's own ability");
            t.clear_answers();
            t.resolve_all();
            // It exploits itself.
            vanish(t, r);
            let r = t.enter(P0, n);
            may_sac(t, Some(r));
            aim(t, a.jace);
            t.resolve();
            stacked(t, 1, "it exploited itself");
            res(t, &["Jace Beleren@0 -> G0"]);
        }),
        // "Enchant creature. When this Aura is put into a graveyard from the battlefield,
        // destroy target nonblack creature."
        ("Chime of Night", |t, n| {
            cr!("603.10a", "704.5m");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let imp = t.battlefield(P1, "Bog Imp");
            t.battlefield(P1, "Scathe Zombies");
            discards_plainly(t, n);
            let (e, x) = (t.battlefield(P0, n), t.battlefield(P0, n));
            let holy = t.battlefield(P0, "Holy Strength");
            for y in [e, x, holy] {
                attach(t, y, imp);
            }
            dying(t, holy, 0);
            goes(t, x, Zone::Exile, 0);
            aim(t, b.bear);
            // Only the Aura is destroyed.
            {
                let mut f = fork_answered(t);
                f.g.destroy(e, None);
                stacked(&mut f, 1, "the Aura was put into the graveyard");
                assert!(f.on_battlefield(imp));
            }
            // The enchanted creature dies, and the Aura is put into the graveyard.
            t.g.destroy(imp, None);
            stacked(t, 1, "the Aura was put into the graveyard");
            assert_eq!(t.zone(e), Zone::Graveyard(P0));
            offered(t, &objs(&[a.bear, b.bear]));
            may_regenerate(t, b.bear);
            res(t, &["Grizzly Bears@1 -> G1"]);
        }),
    ]);
}
