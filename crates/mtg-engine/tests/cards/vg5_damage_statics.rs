//! verified-gap-5: static abilities that grant abilities dealing (or preventing) damage:
//! "{T}: this creature deals ..." granted by lords, Auras, Equipment, conditions and level
//! symbols, and damage triggers that exist only under a condition. Each case uses the
//! granted ability, checks who has it and who doesn't, and that it goes with its source.

use super::vg5_damage_common::*;
use super::vg5_p1p1_common::slots;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

#[test]
fn vg5_granted_damage_abilities_lords() {
    cr!("604.2", "611.3a", "613.1f", "602.2");
    cases(&[
        ("Quilled Sliver", |t, n| {
            // "All Slivers have "{T}: This permanent deals 1 damage to target attacking or
            // blocking creature.""
            ruling!(
                "Quilled Sliver",
                "Abilities that Slivers grant, as well as power/toughness boosts, are cumulative"
            );
            let quilled = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Venser's Sliver");
            let bears = t.battlefield(P0, "Grizzly Bears");
            // A Sliver that is no creature (a kindred artifact with changeling).
            let core = t.battlefield(P0, "Firdoch Core");
            let (giant, wall) = skirmish(t);
            assert_eq!(activated(t, bears).len(), 0, "not a Sliver");
            assert!(
                has_act(t, core, "1 damage"),
                "all Slivers, not all creatures"
            );
            act(t, P0, mine, "1 damage", &[obj(wall)]).expect("a Sliver");
            offers(
                t,
                &[obj(giant), obj(wall)],
                &[obj(quilled), obj(mine), obj(theirs), obj(bears), pl(P1)],
            );
            assert!(tapped(t, mine), "{{T}}");
            t.resolve_all();
            assert_eq!((damage(t, wall), damage(t, giant)), (1, 0));
            assert!(refused(t, P0, mine, "1 damage", &[obj(wall)]), "tapped");
            act(t, P0, quilled, "1 damage", &[obj(wall)]).expect("itself");
            t.resolve_all();
            assert_eq!(damage(t, wall), 2);
            assert!(refused(t, P0, theirs, "1 damage", &[obj(giant)]), "P1's");
            act(t, P1, theirs, "1 damage", &[obj(giant)]).expect("all Slivers");
            t.resolve_all();
            assert_eq!((damage(t, wall), damage(t, giant)), (2, 1));
            // Two of them grant the ability twice; none, not at all.
            let second = t.battlefield(P1, n);
            assert_eq!(activated(t, mine).len(), 2);
            kill(t, quilled);
            assert_eq!(activated(t, mine).len(), 1);
            kill(t, second);
            assert_eq!(activated(t, mine).len(), 0);
            assert!(!has_act(t, core, "1 damage"));
        }),
        ("Bladeback Sliver", |t, n| {
            // "Hellbent — As long as you have no cards in hand, Sliver creatures you control
            // have "{T}: This creature deals 1 damage to target player or planeswalker.""
            let me = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let jace = t.battlefield(P1, "Jace Beleren");
            t.hand(P1, "Opt");
            let have =
                |t: &mut TestGame| [me, mine, theirs, bears].map(|id| activated(t, id).len());
            assert_eq!(have(t), [1, 1, 0, 0], "P1's hand doesn't matter");
            let core = t.battlefield(P0, "Firdoch Core");
            assert!(!has_act(t, core, "1 damage"), "a Sliver, but no creature");
            act(t, P0, mine, "1 damage", &[obj(jace)]).expect("hellbent");
            offers(
                t,
                &[pl(P0), pl(P1), obj(jace)],
                &[obj(me), obj(mine), obj(theirs), obj(bears)],
            );
            assert!(tapped(t, mine), "{{T}}");
            t.resolve_all();
            assert_eq!(t.counters(jace, "loyalty"), 2);
            act(t, P0, me, "1 damage", &[pl(P1)]).expect("itself");
            // One card in hand: the ability is lost; the one on the stack still resolves.
            t.hand(P0, "Opt");
            assert_eq!(have(t), [0, 0, 0, 0]);
            t.resolve_all();
            assert_eq!((t.life(P1), t.life(P0)), (19, 20));
        }),
        ("Titan of Eternal Fire", |t, n| {
            // "Each Human creature you control has "{R}, {T}: This creature deals 1 damage to
            // any target.""
            let titan = t.battlefield(P0, n);
            let human = t.battlefield(P0, "Alaborn Trooper");
            let theirs = t.battlefield(P1, "Alaborn Trooper");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let jace = t.battlefield(P1, "Jace Beleren");
            let axe = t.battlefield(P1, "Bonesplitter");
            assert_eq!(
                [titan, human, theirs, bears].map(|id| activated(t, id).len()),
                [0, 1, 0, 0]
            );
            t.battlefield(P0, "Forest");
            assert!(refused(t, P0, human, "1 damage", &[pl(P1)]), "{{R}}");
            let mountain = t.battlefield(P0, "Mountain");
            act(t, P0, human, "1 damage", &[obj(titan)]).expect("{R}, {T}");
            offers(
                t,
                &[pl(P0), pl(P1), obj(titan), obj(theirs), obj(jace)],
                &[obj(axe), obj(mountain)],
            );
            assert!(tapped(t, human) && tapped(t, mountain));
            assert_eq!(open_mana(t, P0), 1, "the Forest");
            t.resolve_all();
            assert_eq!((damage(t, titan), t.life(P1)), (1, 20));
            kill(t, titan);
            assert_eq!(activated(t, human).len(), 0);
        }),
        ("Way of the Warlord", |t, n| {
            // "Planeswalkers you control have "[−4]: This planeswalker deals 2 damage to up
            // to one target creature or planeswalker and 2 damage to target player.""
            cr!("606.3", "606.6", "115.6");
            // Its other ability makes a Jace token with five loyalty counters.
            etb(t, P0, n);
            let jaces = subtype_ids(t, P0, "Jace");
            let jace = jaces[0];
            assert!(jaces.len() == 1 && t.obj_now(jace).is_token());
            assert_eq!(t.counters(jace, "loyalty"), 5);
            assert!(has_act(t, jace, "surveil 1") && has_act(t, jace, "draw a card"));
            let theirs = t.battlefield(P1, "Jace Beleren");
            let titan = t.battlefield(P1, "Craw Wurm");
            assert!(!has_act(t, theirs, "2 damage"), "not P1's planeswalker");
            assert!(!has_act(t, titan, "2 damage"), "not a creature");
            let axe = t.battlefield(P1, "Bonesplitter");
            act(t, P0, jace, "2 damage", &[obj(titan), pl(P1)]).expect("−4");
            assert_eq!(t.counters(jace, "loyalty"), 1, "−4");
            let c = target_choices(t, P0);
            let first = &c[c.len() - 2];
            assert!([obj(titan), obj(theirs), obj(jace)]
                .iter()
                .all(|e| first.contains(e)));
            assert!([obj(axe), pl(P0), pl(P1)]
                .iter()
                .all(|e| !first.contains(e)));
            offers(t, &[pl(P0), pl(P1)], &[obj(titan), obj(theirs)]);
            let s = slots(t, 2);
            assert_eq!((s[0].1, s[0].2, s[1].1, s[1].2), (0, 1, 1, 1));
            t.resolve_all();
            assert_eq!((damage(t, titan), t.life(P1), t.life(P0)), (2, 18, 20));
            assert_eq!(t.counters(theirs, "loyalty"), 3);
            // A printed planeswalker has it too: three loyalty counters aren't enough, four
            // are; no creature or planeswalker needs to be a target.
            let mut t = TestGame::new(2);
            let way = t.battlefield(P0, n);
            assert!(!has_act(&mut t, way, "2 damage"), "no planeswalker");
            let walker = t.battlefield(P0, "Jace Beleren");
            let titan = t.battlefield(P1, "Craw Wurm");
            assert!(refused(
                &mut t,
                P0,
                walker,
                "2 damage",
                &[obj(titan), pl(P1)]
            ));
            t.g.add_counters(obj(walker), "loyalty", 2, None);
            t.answer_targets(P0, &[]);
            act(&mut t, P0, walker, "2 damage", &[pl(P1)]).expect("−4");
            t.resolve_all();
            assert_eq!(t.counters(walker, "loyalty"), 1);
            assert_eq!((damage(&t, titan), t.life(P1)), (0, 18));
            kill(&mut t, way);
            assert!(!has_act(&mut t, walker, "2 damage"));
            // The first target may be a planeswalker, and the player may be P0.
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            let walker = t.battlefield(P0, "Jace Beleren");
            t.g.add_counters(obj(walker), "loyalty", 2, None);
            let theirs = t.battlefield(P1, "Jace Beleren");
            act(&mut t, P0, walker, "2 damage", &[obj(theirs), pl(P0)]).expect("−4");
            t.resolve_all();
            assert_eq!(t.counters(theirs, "loyalty"), 1);
            assert_eq!((t.life(P0), t.life(P1)), (18, 20));
        }),
    ]);
}

#[test]
fn vg5_granted_damage_abilities_conditional() {
    cr!("604.2", "611.3a", "613.1f");
    cases(&[
        ("Freewind Equenaut", |t, n| {
            // "As long as this creature is enchanted, it has "{T}: This creature deals 2
            // damage to target attacking or blocking creature.""
            let c = t.battlefield(P0, n);
            on(t, "Bonesplitter", c);
            let other = t.battlefield(P0, "Grizzly Bears");
            let aura = on(t, "Holy Strength", other);
            assert_eq!(activated(t, c).len(), 0, "equipped; another is enchanted");
            // An opponent's Aura enchants it as well.
            let theirs = t.battlefield(P1, "Holy Strength");
            assert!(t.g.attach(theirs, obj(c)));
            assert_eq!(activated(t, c).len(), 1);
            assert_eq!(activated(t, other).len(), 0);
            let (giant, wall) = skirmish(t);
            act(t, P0, c, "2 damage", &[obj(wall)]).expect("enchanted");
            offers(
                t,
                &[obj(giant), obj(wall)],
                &[obj(c), obj(other), obj(aura), pl(P1)],
            );
            assert!(tapped(t, c), "{{T}}");
            t.resolve_all();
            assert_eq!((damage(t, wall), damage(t, giant)), (2, 0));
            kill(t, theirs);
            assert_eq!(activated(t, c).len(), 0, "no longer enchanted");
        }),
        ("Pardic Arsonist", |t, n| {
            // "Threshold — As long as there are seven or more cards in your graveyard, this
            // creature has "When this creature enters, it deals 3 damage to any target.""
            cr!("603.6a");
            let fill = |t: &mut TestGame, p: PlayerId, k: usize| -> Vec<ObjectId> {
                (0..k).map(|_| t.graveyard(p, "Opt")).collect()
            };
            let cards = fill(t, P0, 7);
            let wurm = t.battlefield(P1, "Craw Wurm");
            let jace = t.battlefield(P1, "Jace Beleren");
            let axe = t.battlefield(P1, "Bonesplitter");
            let c = t.enter(P0, n);
            t.answer_targets(P0, &[obj(wurm)]);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            offers(
                t,
                &[pl(P0), pl(P1), obj(wurm), obj(jace), obj(c)],
                &[obj(axe), obj(cards[1])],
            );
            // The ability on the stack doesn't need threshold any more.
            t.g.move_object(cards[0], Zone::Exile, events::MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(damage(t, wurm), 3);
            // With threshold again, another creature entering doesn't have it.
            fill(t, P0, 1);
            etb(t, P0, "Grizzly Bears");
            assert_eq!(target_choices(t, P0).len(), 1, "this creature");
            // Six cards, and seven in P1's graveyard: nothing triggers, and reaching seven
            // later is too late.
            let mut t = TestGame::new(2);
            fill(&mut t, P0, 6);
            fill(&mut t, P1, 7);
            etb(&mut t, P0, n);
            fill(&mut t, P0, 1);
            t.resolve_all();
            assert!(target_choices(&t, P0).is_empty());
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
        }),
        ("Dawnsire, Sunstar Dreadnought", |t, n| {
            // "10+ | Whenever you attack, Dawnsire deals 100 damage to up to one target
            // creature or planeswalker."
            cr!("722.2", "603.2", "115.6");
            let setup = |t: &mut TestGame, charge: u32| {
                let d = t.battlefield(P0, n);
                t.g.add_counters(obj(d), "charge", charge, None);
                t.g.recompute();
                assert!(!t.obj_now(d).chars.is_creature(), "not at 20 yet");
                let bears = t.battlefield(P0, "Grizzly Bears");
                (d, bears, t.battlefield(P0, "Hill Giant"))
            };
            let (d, bears, giant) = setup(t, 10);
            // Indestructible, so that the damage shows.
            let myr = t.battlefield(P1, "Darksteel Myr");
            let jace = t.battlefield(P1, "Jace Beleren");
            let axe = t.battlefield(P1, "Bonesplitter");
            t.answer_targets(P0, &[obj(myr)]);
            declared(t, &[bears, giant]);
            assert_eq!(target_choices(t, P0).len(), 1, "once for the two attackers");
            assert_eq!(target_range(t), (0, 1));
            offers(
                t,
                &[obj(myr), obj(jace), obj(bears), obj(giant)],
                &[obj(axe), obj(d), pl(P0), pl(P1)],
            );
            assert_eq!(damage(t, myr), 100);
            // A planeswalker; no target at all.
            let mut t = TestGame::new(2);
            let (_, bears, _) = setup(&mut t, 10);
            let jace = t.battlefield(P1, "Jace Beleren");
            t.answer_targets(P0, &[obj(jace)]);
            declared(&mut t, &[bears]);
            assert!(t.in_graveyard(P1, "Jace Beleren"));
            let mut t = TestGame::new(2);
            let (_, bears, _) = setup(&mut t, 10);
            let wurm = t.battlefield(P1, "Craw Wurm");
            t.answer_targets(P0, &[]);
            declared(&mut t, &[bears]);
            assert_eq!(target_choices(&t, P0).len(), 1);
            assert_eq!((damage(&t, wurm), damage(&t, bears)), (0, 0));
            // Nine charge counters; an opponent's attack.
            let mut t = TestGame::new(2);
            let (_, bears, _) = setup(&mut t, 9);
            declared(&mut t, &[bears]);
            assert!(t.g.is_attacking(bears));
            assert!(target_choices(&t, P0).is_empty(), "nine counters");
            let mut t = TestGame::new(2);
            setup(&mut t, 10);
            let wurm = t.battlefield(P1, "Craw Wurm");
            t.set_step(P1, Step::PrecombatMain);
            declare(&mut t, &[(wurm, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            assert!(t.g.is_attacking(wurm));
            assert!(target_choices(&t, P0).is_empty(), "you attack");
            // "20+ | Flying", and an artifact creature.
            let mut t = TestGame::new(2);
            let (d, ..) = setup(&mut t, 19);
            t.g.add_counters(obj(d), "charge", 1, None);
            t.g.recompute();
            assert!([CardType::Artifact, CardType::Creature]
                .iter()
                .all(|k| is_a(&mut t, d, *k)));
            assert_eq!(pt(&mut t, d), (20, 20));
            assert!(kw(&mut t, d, K::Flying));
        }),
        ("Brimstone Mage", |t, n| {
            // "LEVEL 1-2 / 2/3 / {T}: This creature deals 1 damage to any target. / LEVEL 3+ /
            // 2/4 / {T}: This creature deals 3 damage to any target."
            cr!("711.2a", "711.2b", "711.4");
            ruling!(
                "Brimstone Mage",
                "A creature's level is based on how many level counters it has on it, not how many times its level up ability has been activated or has resolved."
            );
            ruling!(
                "Brimstone Mage",
                "they don't overwrite the creature's level up ability; it always has that."
            );
            let c = t.battlefield(P0, n);
            let wurm = t.battlefield(P1, "Ancient Brontodon");
            let axe = t.battlefield(P1, "Bonesplitter");
            t.battlefield(P0, "Hill Giant");
            let state = |t: &mut TestGame| {
                let p = pt(t, c);
                alone(t, c);
                (p, has_act(t, c, "1 damage"), has_act(t, c, "3 damage"))
            };
            assert_eq!(state(t), ((2, 2), false, false), "level 0");
            t.lands(P0, "Mountain", 3);
            assert!(act(t, P0, c, "level up", &[]).is_err(), "{{3}}{{R}}");
            t.battlefield(P0, "Mountain");
            act(t, P0, c, "level up", &[]).expect("{3}{R}");
            t.resolve_all();
            assert_eq!(state(t), ((2, 3), true, false), "level 1");
            // The second counter comes from elsewhere.
            t.g.add_counters(obj(c), "level", 1, None);
            assert_eq!(state(t), ((2, 3), true, false), "level 2");
            act(t, P0, c, "1 damage", &[obj(wurm)]).expect("{T}");
            offers(t, &[pl(P0), pl(P1), obj(wurm), obj(c)], &[obj(axe)]);
            assert!(tapped(t, c));
            t.resolve_all();
            assert_eq!(damage(t, wurm), 1);
            t.g.add_counters(obj(c), "level", 1, None);
            assert_eq!(state(t), ((2, 4), false, true), "level 3");
            t.g.untap(c);
            act(t, P0, c, "3 damage", &[obj(wurm)]).expect("{T}");
            offers(t, &[pl(P0), pl(P1), obj(wurm), obj(c)], &[obj(axe)]);
            assert!(tapped(t, c));
            t.resolve_all();
            assert_eq!(damage(t, wurm), 1 + 3);
            t.g.remove_counters(obj(c), "level", 1);
            assert_eq!(state(t), ((2, 3), true, false), "level 2 again");
            assert!(has_act(t, c, "level up"));
        }),
        ("Lavabelly Sliver", |t, n| {
            // "Sliver creatures you control have "When this creature enters, it deals 1 damage
            // to target player or planeswalker and you gain 1 life.""
            cr!("603.6a");
            let theirs = t.battlefield(P1, "Jace Beleren");
            t.answer_targets(P0, &[pl(P1)]);
            let me = etb(t, P0, n);
            offers(t, &[pl(P0), pl(P1), obj(theirs)], &[obj(me)]);
            assert_eq!((t.life(P0), t.life(P1)), (21, 19), "itself");
            t.answer_targets(P0, &[obj(theirs)]);
            etb(t, P0, "Metallic Sliver");
            assert_eq!(t.counters(theirs, "loyalty"), 2);
            assert_eq!((t.life(P0), t.life(P1)), (22, 19));
            // The entering creature deals the damage: a source that is an artifact, unlike
            // Lavabelly Sliver, whose damage P1's Sphere of Purity prevents.
            t.battlefield(P1, "Sphere of Purity");
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, "Metallic Sliver");
            assert_eq!((t.life(P0), t.life(P1)), (23, 19), "still a life");
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, "Muscle Sliver");
            assert_eq!((t.life(P0), t.life(P1)), (24, 18));
            // Not a Sliver; a Sliver that is no creature; an opponent's Sliver; no
            // Lavabelly Sliver.
            let asked = target_choices(t, P0).len();
            etb(t, P0, "Grizzly Bears");
            etb(t, P0, "Firdoch Core");
            etb(t, P1, "Metallic Sliver");
            kill(t, me);
            etb(t, P0, "Metallic Sliver");
            assert_eq!(target_choices(t, P0).len(), asked);
            assert!(target_choices(t, P1).is_empty());
            assert_eq!((t.life(P0), t.life(P1)), (24, 18));
        }),
    ]);
}

#[test]
fn vg5_granted_damage_abilities_attached() {
    cr!("604.2", "613.1f", "602.2");
    cases(&[
        ("Lightning Prowess", |t, n| {
            // "Enchanted creature has haste and "{T}: This creature deals 1 damage to any
            // target.""
            cr!("302.6", "702.10b");
            let c = t.battlefield_sick(P0, "Hill Giant");
            let other = t.battlefield_sick(P0, "Hill Giant");
            let wurm = t.battlefield(P1, "Craw Wurm");
            let aura = on(t, n, c);
            assert!(kw(t, c, K::Haste) && !kw(t, other, K::Haste));
            assert_eq!(activated(t, other).len(), 0);
            act(t, P0, c, "1 damage", &[obj(wurm)]).expect("haste lets it {T}");
            offers(
                t,
                &[pl(P0), pl(P1), obj(c), obj(other), obj(wurm)],
                &[obj(aura)],
            );
            assert!(tapped(t, c));
            t.resolve_all();
            assert_eq!(damage(t, wurm), 1);
            kill(t, aura);
            assert!(!kw(t, c, K::Haste));
            assert_eq!(activated(t, c).len(), 0);
            // On an opponent's creature, that opponent activates it.
            let mut t = TestGame::new(2);
            let theirs = t.battlefield(P1, "Hill Giant");
            on(&mut t, n, theirs);
            assert!(refused(&mut t, P0, theirs, "1 damage", &[pl(P1)]));
            act(&mut t, P1, theirs, "1 damage", &[pl(P0)]).expect("its controller");
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (19, 20));
        }),
        ("Sinstriker's Will", |t, n| {
            // "Enchanted creature has "{T}: This creature deals damage equal to its power to
            // target attacking or blocking creature.""
            cr!("608.2h");
            let c = t.battlefield(P0, "Alpine Grizzly");
            let other = t.battlefield(P0, "Alpine Grizzly");
            let aura = on(t, n, c);
            assert_eq!(activated(t, other).len(), 0);
            let (giant, wall) = skirmish(t);
            act(t, P0, c, "damage equal to its power", &[obj(wall)]).expect("{T}");
            offers(t, &[obj(giant), obj(wall)], &[obj(c), obj(other), pl(P1)]);
            assert!(tapped(t, c));
            // Its power as the ability resolves.
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            t.resolve_all();
            assert_eq!((damage(t, wall), damage(t, giant)), (5, 0));
            kill(t, aura);
            assert_eq!(activated(t, c).len(), 0);
        }),
        ("Arc Spitter", |t, n| {
            // "Equipped creature has "{1}: This creature deals 1 damage to target creature
            // that's blocking it.""
            let c = t.battlefield(P0, "Hill Giant");
            let axe = on(t, n, c);
            let other = t.battlefield(P0, "Craw Wurm");
            assert_eq!(activated(t, other).len(), 0);
            let wall = t.battlefield(P1, "Wall of Ice");
            let second = t.battlefield(P1, "Wall of Ice");
            let elsewhere = t.battlefield(P1, "Wall of Ice");
            let idle = t.battlefield(P1, "Wall of Ice");
            let land = t.battlefield(P0, "Forest");
            declare(t, &[(c, pl(P1)), (other, pl(P1))]);
            go_to(t, Step::DeclareAttackers);
            assert!(
                refused(t, P0, c, "1 damage", &[obj(wall)]),
                "no blocker yet"
            );
            assert!(!tapped(t, land));
            block(t, P1, &[(wall, c), (second, c), (elsewhere, other)]);
            go_to(t, Step::DeclareBlockers);
            act(t, P0, c, "1 damage", &[obj(wall)]).expect("{1}");
            offers(
                t,
                &[obj(wall), obj(second)],
                &[obj(elsewhere), obj(idle), obj(c), obj(other), pl(P1)],
            );
            assert!(tapped(t, land), "{{1}}");
            t.resolve_all();
            assert_eq!([wall, second].map(|w| damage(t, w)), [1, 0]);
            assert!(refused(t, P0, c, "1 damage", &[obj(wall)]), "no mana");
            // It costs no {T}, so it can be used again.
            t.battlefield(P0, "Forest");
            act(t, P0, c, "1 damage", &[obj(wall)]).expect("{1} again");
            t.resolve_all();
            assert_eq!(damage(t, wall), 2);
            kill(t, axe);
            assert_eq!(activated(t, c).len(), 0);
        }),
        ("Pathway Arrows", |_, n| {
            // "Equipped creature has "{2}, {T}: This creature deals 1 damage to target
            // creature. If a colorless creature is dealt damage this way, tap it.""
            // Returns whether the target was tapped, and the damage marked on it.
            let shoot = |name: &str, protected: bool| {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, "Hill Giant");
                let other = t.battlefield(P0, "Hill Giant");
                let arrows = on(&mut t, n, c);
                let target = t.battlefield(P1, name);
                let axe = t.battlefield(P1, "Bonesplitter");
                if protected {
                    t.battlefield(P1, "Inner Sanctum");
                }
                assert_eq!(activated(&mut t, other).len(), 0);
                t.battlefield(P0, "Forest");
                assert!(refused(&mut t, P0, c, "1 damage", &[obj(target)]), "{{2}}");
                t.battlefield(P0, "Forest");
                act(&mut t, P0, c, "1 damage", &[obj(target)]).expect("{2}, {T}");
                offers(
                    &t,
                    &[obj(c), obj(other), obj(target)],
                    &[obj(axe), obj(arrows), pl(P1)],
                );
                assert!(tapped(&t, c));
                assert_eq!(open_mana(&t, P0), 0);
                t.resolve_all();
                assert!(!tapped(&t, other));
                kill(&mut t, arrows);
                assert_eq!(activated(&mut t, c).len(), 0);
                (tapped(&t, target), damage(&t, target))
            };
            assert_eq!(shoot("Venser's Sliver", false), (true, 1), "colorless");
            assert_eq!(shoot("Craw Wurm", false), (false, 1), "green");
            // An artifact creature with a color isn't colorless.
            assert_eq!(shoot("Sundial, Dawn Tyrant", false), (false, 1), "white");
            assert_eq!(
                shoot("Venser's Sliver", true),
                (false, 0),
                "not dealt damage"
            );
        }),
        ("Healer's Headdress", |t, n| {
            // "Equipped creature gets +0/+2 and has "{T}: Prevent the next 1 damage that would
            // be dealt to any target this turn.""
            cr!("615.7", "514.2");
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let hat = on(t, n, c);
            assert_eq!((pt(t, c), pt(t, other)), ((3, 5), (3, 3)));
            assert!(!has_act(t, other, "prevent"));
            let wurm = t.battlefield(P1, "Ancient Brontodon");
            let src = t.battlefield(P1, "Hill Giant");
            let jace = t.battlefield(P0, "Jace Beleren");
            act(t, P0, c, "prevent", &[obj(wurm)]).expect("{T}");
            offers(
                t,
                &[pl(P0), pl(P1), obj(c), obj(wurm), obj(jace)],
                &[obj(hat)],
            );
            assert!(tapped(t, c));
            t.resolve_all();
            assert_eq!(deal(t, src, pl(P0), 2, false), 2, "not the target");
            assert_eq!(deal(t, src, obj(wurm), 3, false), 2, "1 of 3 prevented");
            assert_eq!(deal(t, src, obj(wurm), 3, false), 3, "used up");
            // A player; the shield ends with the turn.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            let hat = on(&mut t, n, c);
            let src = t.battlefield(P1, "Hill Giant");
            act(&mut t, P0, c, "prevent", &[pl(P0)]).expect("{T}");
            t.resolve_all();
            assert_eq!(deal(&mut t, src, pl(P0), 3, true), 2);
            p0_next_main(&mut t);
            act(&mut t, P0, c, "prevent", &[pl(P0)]).expect("untapped again");
            t.resolve_all();
            after_turn(&mut t);
            assert_eq!(deal(&mut t, src, pl(P0), 3, true), 3, "this turn");
            kill(&mut t, hat);
            assert_eq!(pt(&mut t, c), (3, 3));
            assert!(!has_act(&mut t, c, "prevent"));
        }),
        ("Blinding Powder", |t, n| {
            // "Equipped creature has "Unattach Blinding Powder: Prevent all combat damage that
            // would be dealt to this creature this turn.""
            cr!("701.3d", "615.1");
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let powder = on(t, n, c);
            assert!(!has_act(t, other, "prevent"));
            let wurms = [0, 1].map(|_| t.battlefield(P1, "Craw Wurm"));
            blocked(
                t,
                &[(c, pl(P1)), (other, pl(P1))],
                P1,
                &[(wurms[0], c), (wurms[1], other)],
            );
            act(t, P0, c, "prevent", &[]).expect("unattaching it");
            assert!(t.on_battlefield(powder));
            assert_eq!(t.obj_now(powder).attached_to, None, "unattached");
            assert!(!tapped(t, powder));
            assert!(!has_act(t, c, "prevent"), "no longer equipped");
            t.resolve_all();
            assert_eq!(deal(t, wurms[0], obj(c), 1, false), 1, "noncombat damage");
            go_to(t, Step::CombatDamage);
            assert_eq!([c, other].map(|x| damage(t, x)), [1, 6]);
            assert_eq!(
                damage(t, wurms[0]),
                3,
                "the damage it deals isn't prevented"
            );
            t.settle();
            assert!(t.on_battlefield(c) && !t.on_battlefield(other));
            assert_eq!(deal(t, wurms[0], obj(c), 1, true), 0, "all of it");
            after_turn(t);
            assert_eq!(deal(t, wurms[0], obj(c), 1, true), 1, "this turn");
        }),
        ("Samite Blessing", |t, n| {
            // "Enchanted creature has "{T}: The next time a source of your choice would deal
            // damage to target creature this turn, prevent that damage.""
            cr!("615.8", "609.7a");
            let setup = |t: &mut TestGame| {
                let c = t.battlefield(P0, "Hill Giant");
                let aura = on(t, n, c);
                let wurm = t.battlefield(P0, "Ancient Brontodon");
                let [src, other] = [0, 1].map(|_| t.battlefield(P1, "Hill Giant"));
                assert!(!has_act(t, wurm, "prevent"));
                act(t, P0, c, "prevent", &[obj(wurm)]).expect("{T}");
                assert!(tapped(t, c));
                offers(t, &[obj(c), obj(wurm), obj(src)], &[obj(aura), pl(P0)]);
                t.answer_choose(P0, &[obj(src)]);
                t.resolve_all();
                let offered = last_offered(t);
                assert!([src, other, aura, wurm]
                    .iter()
                    .all(|x| offered.contains(&obj(*x))));
                (c, aura, wurm, src, other)
            };
            let (c, aura, wurm, src, other) = setup(t);
            assert_eq!(deal(t, other, obj(wurm), 1, false), 1, "another source");
            assert_eq!(deal(t, src, obj(c), 1, false), 1, "another creature");
            assert_eq!(deal(t, src, pl(P0), 1, false), 1, "a player");
            assert_eq!(deal(t, src, obj(wurm), 5, true), 0, "however much");
            assert_eq!(deal(t, src, obj(wurm), 2, true), 2, "the next time");
            kill(t, aura);
            assert!(!has_act(t, c, "prevent"));
            let mut t = TestGame::new(2);
            let (_, _, wurm, src, _) = setup(&mut t);
            after_turn(&mut t);
            assert_eq!(deal(&mut t, src, obj(wurm), 2, false), 2, "this turn");
        }),
    ]);
}
