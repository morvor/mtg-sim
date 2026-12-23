//! Structure-coverage tests (item `verified-gap-5`): static abilities that change the power
//! and toughness of other permanents, or grant them pumps — Sliver lords, Auras with a
//! condition on what they enchant, "as long as ~ is equipped/enchanted/paired", lords
//! ("Insects and Spiders you control") — each alone keeping a round-trip card from being
//! verified. Each case checks the affected objects and unaffected decoys, before and after
//! the source leaves or its condition changes.

use super::vg5_common::*;
use super::vg5_static_pumps::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::soulbond::partner;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

use super::structure_activated_2::act;
use KeywordKind as K;

/// Slivers and decoys: two of P0's Slivers (the source among them), one of P1's, a
/// non-Sliver creature and a Sliver that isn't a creature (a changeling artifact, tapped so
/// that it doesn't pay for anything).
struct Slivers {
    src: ObjectId,
    metallic: ObjectId,
    theirs: ObjectId,
    bears: ObjectId,
    core: ObjectId,
}

fn slivers(t: &mut TestGame, n: &str) -> Slivers {
    let s = Slivers {
        src: t.battlefield(P0, n),
        metallic: t.battlefield(P0, "Metallic Sliver"),
        theirs: t.battlefield(P1, "Sliver Construct"),
        bears: t.battlefield(P0, "Grizzly Bears"),
        core: t.battlefield(P0, "Firdoch Core"),
    };
    t.g.tap(s.core);
    s
}

/// "All Sliver creatures have "{2}: This creature gets +a/+b until end of turn."" (`d`),
/// `text` being the pump: which creatures have it, its cost, whom it pumps and for how
/// long, and that the source's leaving takes it away.
fn sliver_pump(t: &mut TestGame, n: &str, d: (i32, i32), text: &str) {
    let s = slivers(t, n);
    for (c, k) in [(s.src, 1), (s.metallic, 1), (s.theirs, 1), (s.bears, 0)] {
        assert_eq!(acts(t, c, text), k, "Sliver creatures, any controller");
    }
    assert_eq!(acts(t, s.core, text), 0, "a Sliver that isn't a creature");
    t.battlefield(P0, "Wastes");
    assert!(act(t, P0, s.metallic, text, &[]).is_err(), "{{2}}");
    t.battlefield(P0, "Wastes");
    assert!(
        act(t, P0, s.theirs, text, &[]).is_err(),
        "only its controller"
    );
    act(t, P0, s.metallic, text, &[]).expect("the granted pump");
    t.resolve_all();
    assert_eq!(pt(t, s.metallic), (1 + d.0, 1 + d.1), "this creature");
    assert_eq!(pt(t, s.src), (2, 2), "not the source of the grant");
    assert_eq!(pt(t, s.theirs), (2, 2));
    t.lands(P1, "Wastes", 2);
    act(t, P1, s.theirs, text, &[]).expect("P1's Sliver has it");
    t.resolve_all();
    assert_eq!(pt(t, s.theirs), (2 + d.0, 2 + d.1));
    assert_eq!(pt(t, s.metallic), (1 + d.0, 1 + d.1));
    // Once it's a creature the changeling has the ability.
    t.lands(P0, "Wastes", 4);
    act(t, P0, s.core, "becomes a 4/4", &[]).expect("animated");
    t.resolve_all();
    assert_eq!(acts(t, s.core, text), 1, "a Sliver creature now");
    after_turn(t);
    assert_eq!(pt(t, s.metallic), (1, 1), "until end of turn");
    assert_eq!(pt(t, s.theirs), (2, 2));
    gone(t, s.src);
    assert_eq!(acts(t, s.metallic, text), 0, "the source left");
    assert_eq!(acts(t, s.theirs, text), 0);
}

#[test]
fn slivers_granting_pumps() {
    cr!("604.2", "611.3a", "613.1f", "602.2", "514.2", "702.73a");
    cases(&[
        // "All Sliver creatures have "{2}: This creature gets +1/+0 until end of turn.""
        ("Barbed Sliver", |t, n| {
            sliver_pump(t, n, (1, 0), "gets +1/+0");
            // Its creature type changed: Amoeboid Changeling makes it lose its types.
            ruling!(
                "Barbed Sliver",
                "it will no longer be affected by its own ability. Its ability will continue to affect other Sliver creatures."
            );
            *t = TestGame::new(2);
            let s = slivers(t, n);
            let a = t.battlefield(P0, "Amoeboid Changeling");
            act(t, P0, a, "loses all creature types", &[obj(s.src)]).unwrap();
            t.resolve_all();
            assert_eq!(acts(t, s.src, "gets +1/+0"), 0, "no longer a Sliver");
            assert_eq!(acts(t, s.metallic, "gets +1/+0"), 1);
            assert_eq!(acts(t, s.theirs, "gets +1/+0"), 1);
        }),
        // "All Sliver creatures have "{2}: This creature gets +1/+1 until end of turn.""
        ("Spectral Sliver", |t, n| {
            sliver_pump(t, n, (1, 1), "gets +1/+1");
            ruling!(
                "Spectral Sliver",
                "Abilities that Slivers grant, as well as power/toughness boosts, are cumulative."
            );
            *t = TestGame::new(2);
            let s = slivers(t, n);
            t.battlefield(P1, n);
            assert_eq!(acts(t, s.metallic, "gets +1/+1"), 2, "one from each");
            assert_eq!(acts(t, s.src, "gets +1/+1"), 2);
            assert_eq!(acts(t, s.bears, "gets +1/+1"), 0);
        }),
        // "All Sliver creatures have "{2}: This creature gets +0/+1 until end of turn.""
        ("Armor Sliver", |t, n| {
            sliver_pump(t, n, (0, 1), "gets +0/+1");
        }),
        // "All Slivers have "{1}, Sacrifice this permanent: Target Sliver creature gets +2/+2
        // until end of turn.""
        ("Firewake Sliver", |t, n| {
            let s = slivers(t, n);
            let text = "gets +2/+2";
            for c in [s.src, s.metallic, s.theirs, s.core] {
                assert_eq!(acts(t, c, text), 1, "every Sliver, creature or not");
            }
            assert_eq!(acts(t, s.bears, text), 0);
            assert!(
                act(t, P0, s.core, text, &[obj(s.metallic)]).is_err(),
                "{{1}}"
            );
            assert!(t.on_battlefield(s.core));
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            act(t, P0, s.core, text, &[obj(s.metallic)]).expect("the changeling's ability");
            offers(
                t,
                &[obj(s.metallic), obj(s.src), obj(s.theirs)],
                &[obj(s.core), obj(s.bears)],
            );
            assert!(t.in_graveyard(P0, "Firdoch Core"), "sacrificed as a cost");
            t.resolve_all();
            assert_eq!(pt(t, s.metallic), (3, 3));
            assert_eq!(pt(t, s.src), (1, 1));
            assert_eq!(pt(t, s.theirs), (2, 2));
            assert_eq!(untapped(t, P0, "Wastes"), 0, "{{1}} was paid");
            // P1's Sliver has it too; "this permanent" is that Sliver.
            t.battlefield(P1, "Wastes");
            act(t, P1, s.theirs, text, &[obj(s.src)]).expect("P1's Sliver");
            assert!(!t.on_battlefield(s.theirs) && t.on_battlefield(s.metallic));
            t.resolve_all();
            assert_eq!(pt(t, s.src), (3, 3));
            after_turn(t);
            assert_eq!(pt(t, s.metallic), (1, 1));
            gone(t, s.src);
            assert_eq!(acts(t, s.metallic, text), 0, "the source left");
        }),
        // "All Slivers have "{T}: Target Sliver creature gets +X/+0 until end of turn, where X
        // is the number of Slivers on the battlefield.""
        ("Magma Sliver", |t, n| {
            cr!("608.2h", "302.6");
            let s = slivers(t, n);
            t.graveyard(P0, "Metallic Sliver");
            let text = "gets +x/+0";
            for c in [s.src, s.metallic, s.theirs, s.core] {
                assert_eq!(acts(t, c, text), 1, "every Sliver, creature or not");
            }
            assert_eq!(acts(t, s.bears, text), 0);
            t.g.untap(s.core);
            act(t, P0, s.core, text, &[obj(s.metallic)]).expect("the changeling's ability");
            offers(
                t,
                &[obj(s.metallic), obj(s.src), obj(s.theirs)],
                &[obj(s.core), obj(s.bears)],
            );
            assert!(tapped(t, s.core), "{{T}}");
            let sick = t.battlefield_sick(P0, "Metallic Sliver");
            t.resolve_all();
            assert_eq!(pt(t, s.metallic), (6, 1), "five Slivers as it resolves");
            t.battlefield(P0, "Metallic Sliver");
            assert_eq!(pt(t, s.metallic), (6, 1), "X is determined once");
            assert_eq!(pt(t, s.src), (3, 3));
            assert_eq!(pt(t, s.theirs), (2, 2));
            assert!(
                act(t, P0, sick, text, &[obj(s.src)]).is_err(),
                "summoning sick"
            );
            assert!(
                act(t, P0, s.core, text, &[obj(s.src)]).is_err(),
                "already tapped"
            );
            t.clear_answers();
            after_turn(t);
            assert_eq!(pt(t, s.metallic), (1, 1));
            gone(t, s.src);
            assert_eq!(acts(t, s.metallic, text), 0, "the source left");
            assert_eq!(acts(t, s.core, text), 0);
        }),
    ]);
}

#[test]
fn auras_conditional_on_what_they_enchant() {
    cr!("604.2", "611.3a", "613.4c", "303.4m");
    cases(&[
        // "As long as enchanted creature is legendary, it gets +1/+1 and has ward {1}."
        ("Combat Research", |t, n| {
            cr!("702.21a");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Barktooth Warbeard");
            let a = on(t, n, bears);
            is(t, bears, (2, 2), &[K::Ward], false, "not legendary");
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            assert!(t.g.attach(a, obj(dog)));
            is(t, dog, (3, 3), &[K::Ward], true, "legendary");
            is(t, other, (6, 5), &[K::Ward], false, "not enchanted");
            // Ward {1}: P1's Shock is countered unless P1 pays {1}.
            for pays in [false, true] {
                t.lands(P1, "Mountain", 2);
                let before = untapped(t, P1, "Mountain");
                assert_eq!(before, 2);
                let s = t.hand(P1, "Shock");
                t.answer_yes(P1, pays);
                t.cast(P1, s).target(obj(dog)).go();
                t.resolve_all();
                assert_eq!(damage(t, dog), if pays { 2 } else { 0 });
                assert_eq!(untapped(t, P1, "Mountain"), if pays { 0 } else { 1 });
                for l in t.named_on_battlefield("Mountain") {
                    t.g.tap(l);
                }
            }
            // Your own spells don't trigger it.
            t.battlefield(P0, "Forest");
            let g = t.hand(P0, "Giant Growth");
            t.cast(P0, g).target(obj(dog)).go();
            t.resolve_all();
            assert_eq!(pt(t, dog), (6, 6));
            after_turn(t);
            gone(t, a);
            is(t, dog, (2, 2), &[K::Ward], false, "the Aura left");
        }),
        // "As long as enchanted creature is green, it gets +1/+1 and has indestructible. / As
        // long as enchanted creature is white, it gets +1/+1 and has flying."
        ("Shield of the Oversoul", |t, n| {
            ruling!(
                "Shield of the Oversoul",
                "If the enchanted creature is both of the listed colors, it will get both bonuses."
            );
            let lions = t.battlefield(P0, "Savannah Lions");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let wolf = t.battlefield(P0, "Watchwolf");
            let giant = t.battlefield(P0, "Hill Giant");
            let a = on(t, n, lions);
            is(t, lions, (3, 2), &[K::Flying], true, "white");
            works(t, lions, &[K::Flying]);
            assert!(!kw(t, lions, K::Indestructible), "not green");
            is(t, wolf, (3, 3), &[K::Flying], false, "not enchanted");
            assert!(t.g.attach(a, obj(bears)));
            is(t, bears, (3, 3), &[K::Flying], false, "green, not white");
            assert!(kw(t, bears, K::Indestructible));
            is(t, lions, (2, 1), &[K::Flying], false, "no longer enchanted");
            assert!(t.g.attach(a, obj(wolf)));
            let both = &[K::Flying, K::Indestructible];
            is(t, wolf, (5, 5), both, true, "green and white");
            assert!(t.g.attach(a, obj(giant)));
            is(t, giant, (3, 3), both, false, "red");
            assert!(t.g.attach(a, obj(lions)));
            gone(t, a);
            is(t, lions, (2, 1), &[K::Flying], false, "the Aura left");
        }),
        // "As long as enchanted permanent is an Equipment, it has "Equipped creature gets
        // +1/+1 and has trample.""
        ("Rune of Might", |t, n| {
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            let axe = on(t, "Bonesplitter", bears);
            on(t, "Bonesplitter", giant);
            let k = &[K::Trample];
            is(t, bears, (4, 2), k, false, "Bonesplitter alone");
            let r = on(t, n, axe);
            is(t, bears, (5, 3), k, true, "Bonesplitter and the Rune");
            works(t, bears, k);
            is(t, giant, (5, 3), k, false, "another Equipment");
            assert!(t.g.attach(axe, obj(giant)));
            is(t, bears, (2, 2), k, false, "no longer equipped");
            is(t, giant, (8, 4), k, true, "equipped with both");
            assert!(t.g.attach(r, obj(bears)));
            is(
                t,
                bears,
                (3, 3),
                k,
                true,
                "on a creature: the other ability",
            );
            is(t, giant, (7, 3), k, false, "the Equipment lost it");
            assert!(t.g.attach(r, obj(axe)));
            gone(t, r);
            is(t, giant, (7, 3), k, false, "the Rune left");
            // A permanent that's neither a creature nor an Equipment.
            ruling!(
                "Rune of Might",
                "Runes can target and be attached to any permanent, even one that isn't currently a creature or an Equipment."
            );
            let relic = t.battlefield(P0, "Darksteel Relic");
            let theirs = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(relic)]);
            offers(
                t,
                &[obj(relic), obj(theirs), obj(bears), obj(axe)],
                &[pl(P0), pl(P1)],
            );
            let r = t.named_on_battlefield(n)[0];
            assert_eq!(t.obj_now(r).attached_to, Some(obj(relic)));
            assert_eq!(t.hand_size(P0), 1, "draw a card");
            assert!(!is_a(t, relic, CardType::Creature));
            assert!(!kw(t, relic, K::Trample));
            let grants = |t: &TestGame, id: ObjectId| {
                let a = &t.obj_now(id).chars.abilities;
                a.iter().any(|a| a.text.contains("has trample"))
            };
            assert!(!grants(t, relic) && !grants(t, axe), "not an Equipment");
            assert!(t.g.attach(r, obj(axe)));
            t.g.recompute();
            assert!(grants(t, axe) && !grants(t, relic));
        }),
    ]);
}

#[test]
fn while_equipped_enchanted_or_paired() {
    cr!("604.2", "611.3a", "613.4c");
    cases(&[
        // "As long as this creature is enchanted, it gets +2/+2, has trample, and has "{R}:
        // This creature gets +1/+0 until end of turn.""
        ("Flaring Flame-Kin", |t, n| {
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            on(t, "Pacifism", other);
            let k = &[K::Trample];
            is(t, c, (2, 2), k, false, "another creature is enchanted");
            assert_eq!(acts(t, c, "gets +1/+0"), 0);
            let g = on(t, "Lightning Greaves", c);
            is(t, c, (2, 2), k, false, "equipped, not enchanted");
            gone(t, g);
            let a = on(t, "Flight", c);
            is(t, c, (4, 4), k, true, "enchanted");
            alone(t, c);
            works(t, c, k);
            assert_eq!(acts(t, c, "gets +1/+0"), 1);
            t.battlefield(P0, "Wastes");
            assert!(act(t, P0, c, "gets +1/+0", &[]).is_err(), "{{R}}");
            t.battlefield(P0, "Mountain");
            act(t, P0, c, "gets +1/+0", &[]).expect("the pump");
            t.resolve_all();
            assert_eq!(pt(t, c), (5, 4));
            after_turn(t);
            assert_eq!(pt(t, c), (4, 4), "until end of turn");
            gone(t, a);
            is(t, c, (2, 2), k, false, "no longer enchanted");
            assert_eq!(acts(t, c, "gets +1/+0"), 0);
        }),
        // "As long as this creature is equipped, each creature you control that's a Soldier or
        // a Knight gets +1/+1."
        ("Auriok Steelshaper", |t, n| {
            let c = t.battlefield(P0, n);
            let soldier = t.battlefield(P0, "Bastion Enforcer");
            let knight = t.battlefield(P0, "Benalish Cavalry");
            let both = t.battlefield(P0, "Angelfire Crusader");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Bastion Enforcer");
            let e = on(t, "Lightning Greaves", soldier);
            on(t, "Pacifism", c);
            for (x, want) in [(c, (1, 1)), (soldier, (3, 2)), (knight, (2, 2))] {
                assert_eq!(pt(t, x), want, "it's enchanted, another is equipped");
            }
            assert!(t.g.attach(e, obj(c)));
            assert_eq!(pt(t, c), (2, 2), "a Soldier itself");
            assert_eq!(pt(t, soldier), (4, 3));
            assert_eq!(pt(t, knight), (3, 3));
            assert_eq!(pt(t, both), (3, 4), "once for a Soldier and Knight");
            assert_eq!(pt(t, bears), (2, 2), "neither");
            assert_eq!(pt(t, theirs), (3, 2), "you control");
            gone(t, e);
            assert_eq!(pt(t, soldier), (3, 2), "no longer equipped");
            assert_eq!(pt(t, both), (2, 3));
            on(t, "Lightning Greaves", c);
            assert_eq!(pt(t, soldier), (4, 3));
            gone(t, c);
            assert_eq!(pt(t, soldier), (3, 2), "the source left");
        }),
        // "As long as Patriot is equipped, other creatures you control get +1/+0."
        ("Patriot, Young Avenger", |t, n| {
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let e = on(t, "Lightning Greaves", bears);
            on(t, "Pacifism", c);
            assert_eq!(pt(t, bears), (2, 2), "it's enchanted, another is equipped");
            assert_eq!(pt(t, giant), (3, 3));
            assert!(t.g.attach(e, obj(c)));
            assert_eq!(pt(t, bears), (3, 2));
            assert_eq!(pt(t, giant), (4, 3));
            assert_eq!(pt(t, c), (3, 2), "other creatures");
            assert_eq!(pt(t, theirs), (2, 2), "you control");
            gone(t, e);
            assert_eq!(pt(t, giant), (3, 3), "no longer equipped");
            on(t, "Lightning Greaves", c);
            assert_eq!(pt(t, giant), (4, 3));
            gone(t, c);
            assert_eq!(pt(t, giant), (3, 3), "the source left");
        }),
        // "Soulbond. As long as Stonewright is paired with another creature, each of those
        // creatures has "{R}: This creature gets +1/+0 until end of turn.""
        ("Stonewright", |t, n| {
            cr!("702.95a", "702.95b");
            let text = "gets +1/+0";
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            t.answer_choose(P0, &[]);
            let lone = etb(t, P0, n);
            assert_eq!(partner(&t.g, lone), None);
            assert_eq!(acts(t, lone, text), 0, "unpaired");
            gone(t, lone);
            t.answer_choose(P0, &[obj(bears)]);
            let c = etb(t, P0, n);
            assert_eq!(partner(&t.g, c), Some(bears));
            assert_eq!(acts(t, c, text), 1);
            assert_eq!(acts(t, bears, text), 1);
            assert_eq!(acts(t, giant, text), 0, "not paired with it");
            t.battlefield(P0, "Wastes");
            assert!(act(t, P0, bears, text, &[]).is_err(), "{{R}}");
            t.battlefield(P0, "Mountain");
            act(t, P0, bears, text, &[]).expect("the granted pump");
            t.resolve_all();
            assert_eq!(pt(t, bears), (3, 2), "this creature");
            assert_eq!(pt(t, c), (1, 1));
            t.battlefield(P0, "Mountain");
            act(t, P0, c, text, &[]).expect("its own pump");
            t.resolve_all();
            assert_eq!(pt(t, c), (2, 1));
            assert_eq!(pt(t, bears), (3, 2));
            after_turn(t);
            assert_eq!(pt(t, bears), (2, 2));
            assert_eq!(pt(t, c), (1, 1));
            kill(t, bears);
            assert_eq!(acts(t, c, text), 0, "its partner left");
            t.answer_choose(P0, &[obj(giant)]);
            gone(t, c);
            let c = etb(t, P0, n);
            assert_eq!(acts(t, giant, text), 1);
            kill(t, c);
            assert_eq!(acts(t, giant, text), 0, "Stonewright left");
        }),
    ]);
}

#[test]
fn lords_with_conditions_and_counts() {
    cr!("604.2", "611.3a", "613.4c");
    cases(&[
        // "All creatures get -X/-0, where X is the number of cards in your hand."
        ("Meishin, the Mind Cage", |t, n| {
            let m = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            for _ in 0..3 {
                t.hand(P1, "Forest");
            }
            assert_eq!(pt(t, mine), (3, 3), "an opponent's hand");
            t.hand(P0, "Forest");
            let c = t.hand(P0, "Forest");
            assert_eq!(pt(t, mine), (1, 3));
            assert_eq!(pt(t, theirs), (4, 4), "all creatures");
            let later = t.battlefield(P1, "Craw Wurm");
            assert_eq!(pt(t, later), (4, 4), "one that arrived later");
            gone(t, c);
            assert_eq!(pt(t, theirs), (5, 4), "one card left");
            gone(t, m);
            assert_eq!(pt(t, theirs), (6, 4), "the source left");
            assert_eq!(pt(t, mine), (3, 3));
        }),
        // "Artifact creatures and Heroes you control get +1/+1 for each Artificer you control
        // and each Artificer card in your graveyard."
        ("Cid, Timeless Artificer", |t, n| {
            let art = t.battlefield(P0, "Hexplate Golem");
            let hero = t.battlefield(P0, "Black Widow, Natasha Romanoff");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Memnite");
            let their_hero = t.battlefield(P1, "Black Widow, Natasha Romanoff");
            let c = t.battlefield(P0, n);
            assert_eq!(pt(t, art), (6, 8), "Cid is an Artificer you control");
            assert_eq!(pt(t, hero), (3, 3));
            assert_eq!(pt(t, bears), (2, 2), "neither");
            assert_eq!(pt(t, c), (4, 4), "neither itself");
            t.battlefield(P1, "Flamewright");
            t.graveyard(P1, "Flamewright");
            assert_eq!(pt(t, art), (6, 8), "an opponent's Artificers");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Flamewright");
            t.graveyard(P0, "Flamewright");
            assert_eq!(pt(t, art), (8, 10), "two Artificer cards in your graveyard");
            let f = t.battlefield(P0, "Flamewright");
            assert_eq!(pt(t, art), (9, 11));
            assert_eq!(pt(t, hero), (6, 6));
            assert_eq!(pt(t, theirs), (1, 1), "you control");
            assert_eq!(pt(t, their_hero), (2, 2));
            gone(t, f);
            assert_eq!(pt(t, hero), (5, 5));
            gone(t, c);
            assert_eq!(pt(t, art), (5, 7), "the source left");
            assert_eq!(pt(t, hero), (2, 2));
        }),
        // "Trample, myriad. As long as this creature is attacking, it gets +X/+0, where X is
        // the number of lands defending player controls."
        ("Elturel Survivors", |t, n| {
            cr!("508.5", "702.116a");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            t.lands(P0, "Forest", 5);
            t.lands(P1, "Forest", 2);
            t.lands(P2, "Forest", 3);
            t.battlefield(P2, "Darksteel Relic");
            assert_eq!(pt(t, c), (0, 4), "not attacking");
            t.answer_yes(P0, true);
            declare(t, &[(c, pl(P2))]);
            t.advance_to(P0, Step::DeclareAttackers);
            t.resolve_all();
            assert_eq!(pt(t, c), (3, 4), "P2's lands");
            let copies = all_tokens(t, P0);
            assert_eq!(copies.len(), 1, "myriad: one attacking the other opponent");
            assert_eq!(pt(t, copies[0]), (2, 4), "attacking P1: P1's lands");
            t.battlefield(P2, "Island");
            assert_eq!(pt(t, c), (4, 4));
            assert_eq!(pt(t, copies[0]), (2, 4));
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            assert_eq!((t.life(P1), t.life(P2)), (18, 16));
            assert_eq!(pt(t, c), (0, 4), "no longer attacking");
            // Blocking isn't attacking.
            after_turn(t);
            t.set_step(P1, Step::PrecombatMain);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.clear_answers();
            t.g.untap(c);
            declare(t, &[(b, pl(P0))]);
            block(t, P0, &[(c, b)]);
            t.advance_to(P1, Step::DeclareBlockers);
            assert!(t.g.is_blocking(c));
            assert_eq!(pt(t, c), (0, 4), "blocking");
        }),
        // "Delirium — As long as there are four or more card types among cards in your
        // graveyard, Insects and Spiders you control get +1/+1 and have deathtouch."
        ("The Swarmweaver", |t, n| {
            let c = etb(t, P0, n);
            let insects = tokens(t, P0, "Insect");
            assert_eq!(insects.len(), 2);
            let spider = t.battlefield(P0, "Giant Spider");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let their_insect = t.battlefield(P1, "Dune Beetle");
            let their_spider = t.battlefield(P1, "Giant Spider");
            three_types(t);
            let k = &[K::Deathtouch];
            is(t, insects[0], (1, 1), k, false, "three card types");
            is(t, spider, (2, 4), k, false, "three card types");
            let s = t.graveyard(P0, "Divination");
            is(t, insects[0], (2, 2), k, true, "an Insect");
            is(t, insects[1], (2, 2), k, true, "an Insect");
            is(t, spider, (3, 5), k, true, "a Spider");
            works(t, spider, k);
            is(t, bears, (2, 2), k, false, "neither");
            is(t, c, (2, 3), k, false, "a Scarecrow");
            is(t, their_insect, (1, 4), k, false, "an opponent's");
            is(t, their_spider, (2, 4), k, false, "an opponent's");
            gone(t, s);
            is(t, spider, (2, 4), k, false, "three card types again");
            t.graveyard(P0, "Divination");
            is(t, spider, (3, 5), k, true, "four");
            gone(t, c);
            is(t, spider, (2, 4), k, false, "the source left");
        }),
        // "Threshold — As long as there are seven or more cards in your graveyard, creatures
        // your opponents control get -1/-0."
        ("Mindwhisker", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P2, "Craw Wurm");
            threshold(t, a, (3, 3), (2, 3), &[]);
            t.graveyard(P0, "Forest");
            assert_eq!(pt(t, b), (5, 4), "each opponent's");
            assert_eq!(pt(t, mine), (3, 3), "your own");
            assert_eq!(pt(t, c), (3, 2));
            let later = t.battlefield(P1, "Craw Wurm");
            assert_eq!(pt(t, later), (5, 4));
            gone(t, c);
            assert_eq!(pt(t, a), (3, 3), "the source left");
            assert_eq!(pt(t, b), (6, 4));
        }),
        // "As long as you control four or more Humans, Humans you control get +2/+2."
        ("Greymond, Avacyn's Stalwart", |t, n| {
            let c = t.battlefield(P0, n);
            let h = t.battlefield(P0, "Elite Vanguard");
            t.battlefield(P0, "Youthful Knight");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Elite Vanguard");
            t.lands(P1, "Youthful Knight", 3);
            assert_eq!(pt(t, h), (2, 1), "three of yours, four of an opponent's");
            assert_eq!(pt(t, c), (3, 4));
            let x = t.battlefield(P0, "Elite Vanguard");
            assert_eq!(pt(t, h), (4, 3), "four, Greymond included");
            assert_eq!(pt(t, x), (4, 3));
            assert_eq!(pt(t, c), (5, 6), "a Human itself");
            assert_eq!(pt(t, bears), (2, 2), "not a Human");
            assert_eq!(pt(t, theirs), (2, 1), "you control");
            gone(t, x);
            assert_eq!(pt(t, h), (2, 1), "three again");
            t.lands(P0, "Elite Vanguard", 2);
            assert_eq!(pt(t, h), (4, 3), "five");
            gone(t, c);
            assert_eq!(pt(t, h), (2, 1), "the source left (four Humans remain)");
        }),
        // "Attacking creatures you control get +1/+0 and have trample."
        ("Breakneck Rider // Neck Breaker", |t, n| {
            let c = t.battlefield(P0, n);
            assert!(dfc::transform(&mut t.g, c));
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let k = &[K::Trample];
            is(t, c, (4, 3), k, false, "not attacking");
            is(t, bears, (2, 2), k, false, "not attacking");
            declared(t, &[c, bears]);
            is(t, c, (5, 3), k, true, "attacking itself");
            is(t, bears, (3, 2), k, true, "attacking");
            works(t, bears, k);
            is(t, giant, (3, 3), k, false, "not attacking");
            is(t, theirs, (2, 2), k, false, "not attacking");
            gone(t, c);
            is(t, bears, (2, 2), k, false, "the source left");
            // An opponent's attacker, and back after combat.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            assert!(dfc::transform(&mut t.g, c));
            let theirs = t.battlefield(P1, "Grizzly Bears");
            declared(t, &[c]);
            is(t, c, (5, 3), k, true, "attacking");
            t.advance_to(P0, Step::PostcombatMain);
            is(t, c, (4, 3), k, false, "after combat");
            assert_eq!(t.life(P1), 15);
            t.set_step(P1, Step::PrecombatMain);
            declare(t, &[(theirs, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(t.g.is_attacking(theirs));
            is(t, theirs, (2, 2), k, false, "an opponent's attacker");
        }),
        // "Commander creatures you control get +2/+2 and have haste."
        ("Bloodsworn Steward", |t, n| {
            cr!("903.3d", "702.10b");
            let c = t.battlefield(P0, n);
            let mine = t.battlefield_sick(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            // (A Background: a commander that isn't a creature.)
            let background = t.battlefield(P0, "Agent of the Iron Throne");
            for x in [mine, theirs, background] {
                t.g.objects[x.0 as usize].is_commander = true;
            }
            t.g.dirty = true;
            let plain = t.battlefield_sick(P0, "Grizzly Bears");
            let k = &[K::Haste];
            is(t, mine, (4, 4), k, true, "your commander");
            assert!(t.g.can_attack(mine) && !t.g.can_attack(plain));
            is(t, plain, (2, 2), k, false, "not a commander");
            is(t, c, (4, 4), k, false, "not a commander itself");
            is(t, theirs, (3, 3), k, false, "an opponent's commander");
            assert!(!kw(t, background, K::Haste), "commander creatures");
            let a = on(t, "Mind Control", theirs);
            is(t, theirs, (5, 5), k, true, "under your control now");
            gone(t, a);
            is(t, theirs, (3, 3), k, false, "back under theirs");
            gone(t, c);
            is(t, mine, (2, 2), k, false, "the source left");
        }),
    ]);
}
