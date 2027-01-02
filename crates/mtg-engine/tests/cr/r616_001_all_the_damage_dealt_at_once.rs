//! Effects that wait for damage being dealt ("If damage would be dealt to you, ... instead",
//! "All damage that would be dealt to you is dealt to ... instead") apply once to all the damage
//! dealt at the same time (CR 615.10, 616.1): the affected player makes one choice among several
//! of them, and what happens instead happens once, for the total. Effects about what a source
//! would deal ("If a source would deal damage to ...") apply to each source's damage on its own.
//! See register `effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it`.

use mtg_engine::ability::*;
use mtg_engine::card::CardDef;
use mtg_engine::damage_together::{extent, Extent};
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(names: &[&str]) {
    for name in names {
        let c = card(name);
        let u = c.unsupported_text();
        assert!(u.is_empty(), "{name}: {u:?}");
    }
}

/// The choices among replacement effects asked (player, options), from decision `from` on.
fn replacement_choices(t: &TestGame, from: usize) -> Vec<(PlayerId, Vec<String>)> {
    let asked = t.asked();
    let choices = asked[from..].iter().filter_map(|(p, d)| match d {
        Decision::ChooseReplacement { options } => Some((*p, options.clone())),
        _ => None,
    });
    choices.collect()
}

/// The question which of a player's prevention effects, applied to different damage dealt at the
/// same time, does the rest of what it says first (register `rider-order`).
fn which_goes_on_first(d: &Decision) -> Option<&[String]> {
    match d {
        Decision::ChooseOption {
            prompt, options, ..
        } if prompt.contains("does the rest of what it says first") => Some(options),
        _ => None,
    }
}

/// How often a player was asked that ([`which_goes_on_first`]).
fn asked_which_goes_on_first(t: &TestGame) -> usize {
    let asked = t.asked();
    (asked
        .iter()
        .filter(|(_, d)| which_goes_on_first(d).is_some()))
    .count()
}

/// `p`'s next choices among replacement effects, and of the one that goes on first
/// ([`which_goes_on_first`]): the options containing these, one after the other (the default
/// once they run out).
fn picks(t: &mut TestGame, p: PlayerId, options: &[&str]) {
    struct Picks {
        inner: Box<dyn Agent>,
        options: Vec<String>,
    }
    impl Agent for Picks {
        fn decide(&mut self, g: &game::Game, p: PlayerId, d: &Decision) -> Answer {
            let scripted = self.inner.decide(g, p, d);
            let options = match d {
                Decision::ChooseReplacement { options } => options.as_slice(),
                _ => match which_goes_on_first(d) {
                    Some(options) => options,
                    None => return scripted,
                },
            };
            if self.options.is_empty() {
                return scripted;
            }
            let wanted = self.options.remove(0);
            let at = options.iter().position(|o| o.contains(&wanted));
            Answer::Index(at.unwrap_or_else(|| panic!("no {wanted:?} among {options:?}")))
        }

        fn only_choice(&mut self, g: &game::Game, p: PlayerId, d: &Decision) {
            self.inner.only_choice(g, p, d);
        }
    }
    let mut agents = t.g.agents.0.lock().unwrap();
    let inner = std::mem::replace(&mut agents[p.idx()], Box::new(agents::RandomAgent::new(0)));
    agents[p.idx()] = Box::new(Picks {
        inner,
        options: options.iter().map(|o| o.to_string()).collect(),
    });
}

/// P1 attacks P0 with the creatures named, blocked as said by position.
fn attack(t: &mut TestGame, names: &[&str], blocks: &[(ObjectId, usize)]) -> Vec<ObjectId> {
    supported(names);
    let attackers: Vec<ObjectId> = names.iter().map(|n| t.battlefield(P1, n)).collect();
    t.set_step(P1, Step::BeginningOfCombat);
    let declared: Vec<_> = attackers.iter().map(|a| (*a, Entity::Player(P0))).collect();
    let blocks: Vec<_> = blocks.iter().map(|(b, i)| (*b, attackers[*i])).collect();
    t.attack(&declared, &blocks);
    attackers
}

/// P0 controls the Aura `name` attached to `host`.
fn enchant(t: &mut TestGame, name: &str, host: ObjectId) {
    let aura = t.battlefield(P0, name);
    assert!(t.g.attach(aura, Entity::Object(host)));
    t.settle();
}

/// The damage dealt to `to`: its source, how much, and whether it was combat damage.
fn dealt_to(t: &TestGame, to: impl Into<Entity>) -> Vec<(ObjectId, u32, bool)> {
    let to = to.into();
    let all = t.g.turn_events.iter().chain(t.g.events.iter());
    let dealt = all.filter_map(|e| match e {
        Event::Damage {
            source,
            target,
            amount,
            combat,
            ..
        } if *target == to => Some((*source, *amount, *combat)),
        _ => None,
    });
    dealt.collect()
}

#[test]
fn one_of_two_force_bubbles_replaces_all_combat_damage() {
    cr!("616.1", "614.6");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    ruling!(
        "Force Bubble",
        "Note that damage from multiple sources that happens at one time (such as combat damage) gives one choice, not one per source."
    );
    supported(&["Force Bubble"]);
    let mut t = TestGame::new(2);
    let bubbles = [
        t.battlefield(P0, "Force Bubble"),
        t.battlefield(P0, "Force Bubble"),
    ];
    let from = t.asked().len();
    // (Not the default, and only once: a second choice would get the default.)
    t.answer(P0, DecisionKind::Replacement, Answer::Index(1));
    attack(&mut t, &["Memnite", "Grizzly Bears"], &[]);
    let asked = replacement_choices(&t, from);
    assert_eq!(asked.len(), 1, "one choice for all of it: {asked:?}");
    assert_eq!((asked[0].0, asked[0].1.len()), (P0, 2));
    assert_eq!(t.counters(bubbles[0], "depletion"), 0);
    assert_eq!(t.counters(bubbles[1], "depletion"), 3);
    assert_eq!(t.life(P0), 20);
}

#[test]
fn one_of_two_pariahs_is_dealt_all_combat_damage() {
    cr!("616.1", "614.9");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    ruling!(
        "Pariah",
        "You can't divide damage dealt by one source or combat damage dealt by multiple creatures simultaneously."
    );
    ruling!("Pariah", "is still combat damage");
    supported(&["Pariah"]);
    let mut t = TestGame::new(2);
    let hosts = [
        t.battlefield(P0, "Wall of Stone"),
        t.battlefield(P0, "Wall of Stone"),
    ];
    for h in hosts {
        let pariah = t.battlefield(P0, "Pariah");
        assert!(t.g.attach(pariah, Entity::Object(h)));
    }
    t.settle();
    let from = t.asked().len();
    t.answer(P0, DecisionKind::Replacement, Answer::Index(1));
    let attackers = attack(&mut t, &["Memnite", "Grizzly Bears", "Hill Giant"], &[]);
    assert_eq!(replacement_choices(&t, from).len(), 1);
    assert_eq!(dealt_to(&t, hosts[0]), vec![]);
    // Each part keeps its source and is still combat damage.
    let mut dealt = dealt_to(&t, hosts[1]);
    dealt.sort();
    assert_eq!(
        dealt,
        vec![
            (attackers[0], 1, true),
            (attackers[1], 2, true),
            (attackers[2], 3, true)
        ]
    );
    assert_eq!(t.life(P0), 20);
}

/// Hardened Scales adds one counter to what's put on Phytohydra at once.
#[test]
fn phytohydra_gets_counters_once_for_damage_from_two_creatures() {
    cr!("614.6", "616.1");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Phytohydra", "Hardened Scales"]);
    let mut t = TestGame::new(2);
    let hydra = t.battlefield(P0, "Phytohydra");
    t.battlefield(P0, "Hardened Scales");
    supported(&["Memnite", "Grizzly Bears"]);
    let (a, b) = (
        t.battlefield(P1, "Memnite"),
        t.battlefield(P1, "Grizzly Bears"),
    );
    // P0's Phytohydra attacks, blocked by both.
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(hydra, P1.into())], &[(a, hydra), (b, hydra)]);
    assert_eq!(t.counters(hydra, "+1/+1"), 4, "1 + 2, and one more");
    assert_eq!(t.obj_now(hydra).damage, 0);
}

/// "If a Zombie you control would deal combat damage to a player" is about each Zombie's
/// damage: whether it's applied first is chosen for each of them.
#[test]
fn an_effect_on_a_sources_damage_applies_to_each_on_its_own() {
    cr!("616.1", "616.1f");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Undead Alchemist", "Force Bubble"]);
    const BUBBLE: &str = "depletion counters";
    const ALCHEMIST: &str = "mills";
    for (chosen, milled, counters) in [
        ([BUBBLE, BUBBLE], 0, 2),
        ([BUBBLE, ALCHEMIST], 1, 1),
        ([ALCHEMIST, BUBBLE], 1, 1),
        ([ALCHEMIST, ALCHEMIST], 2, 0),
    ] {
        let mut t = TestGame::new(2);
        let bubble = t.battlefield(P0, "Force Bubble");
        t.battlefield(P1, "Undead Alchemist");
        for _ in 0..10 {
            t.library_top(P0, "Forest");
        }
        let library = t.library_size(P0);
        let from = t.asked().len();
        picks(&mut t, P0, &chosen);
        attack(&mut t, &["Festering Goblin", "Festering Goblin"], &[]);
        assert_eq!(replacement_choices(&t, from).len(), 2, "{chosen:?}");
        assert_eq!(library - t.library_size(P0), milled, "{chosen:?}");
        assert_eq!(t.counters(bubble, "depletion"), counters, "{chosen:?}");
    }
}

/// Veteran Bodyguard takes the damage of the unblocked creatures only. It's one choice between
/// it and Force Bubble, also when the blocked trampler's damage comes first.
#[test]
fn an_effect_for_some_of_the_damage_leaves_the_rest_to_others() {
    cr!("616.1", "616.1f", "614.9");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    ruling!(
        "Veteran Bodyguard",
        "you can decide which one receives the redirected damage each time damage would be dealt to you"
    );
    ruling!(
        "Veteran Bodyguard",
        "the Bodyguard only takes damage from unblocked creatures"
    );
    supported(&["Veteran Bodyguard", "Force Bubble"]);
    let names = ["Colossal Dreadmaw", "Trained Armodon", "Grizzly Bears"];
    for (chosen, taken) in [("unblocked", 5), ("depletion counters", 0)] {
        for trampler in 0..3 {
            let mut names = names;
            names.swap(0, trampler);
            let mut t = TestGame::new(2);
            let bodyguard = t.battlefield(P0, "Veteran Bodyguard");
            t.battlefield(P0, "Force Bubble");
            let blocker = t.battlefield(P0, "Memnite");
            // The trampler assigns 1 to the Memnite and 5 to P0.
            t.answer(P1, DecisionKind::Damage, Answer::Numbers(vec![1, 5]));
            let from = t.asked().len();
            picks(&mut t, P0, &[chosen]);
            attack(&mut t, &names, &[(blocker, trampler)]);
            let asked = replacement_choices(&t, from);
            assert_eq!(asked.len(), 1, "one choice: {asked:?}");
            let dealt = dealt_to(&t, bodyguard);
            assert_eq!(dealt.iter().map(|d| d.1).sum::<u32>(), taken, "{names:?}");
            // (The Bubble, with 5 or 10 counters, was sacrificed.)
            assert!(t.in_graveyard(P0, "Force Bubble"));
            assert_eq!(t.life(P0), 20);
        }
    }
}

/// Once Kill-Suit Cultist's effect destroys the creature instead, it's for all the damage it
/// would be dealt.
#[test]
fn the_next_time_damage_would_be_dealt_is_all_of_it() {
    cr!("614.6", "616.1");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Kill-Suit Cultist", "Phytohydra"]);
    let mut t = TestGame::new(2);
    let hydra = t.battlefield(P0, "Phytohydra");
    let cultist = t.battlefield(P1, "Kill-Suit Cultist");
    t.lands(P1, "Swamp", 1);
    let blockers = [
        t.battlefield(P1, "Memnite"),
        t.battlefield(P1, "Grizzly Bears"),
    ];
    t.set_step(P0, Step::BeginningOfCombat);
    t.activate(P1, cultist, 0, &[Entity::Object(hydra)])
        .unwrap();
    t.resolve_all();
    let from = t.asked().len();
    picks(&mut t, P0, &["Kill-Suit Cultist"]);
    t.attack(
        &[(hydra, P1.into())],
        &[(blockers[0], hydra), (blockers[1], hydra)],
    );
    // One choice between putting counters on it and destroying it.
    assert_eq!(replacement_choices(&t, from).len(), 1);
    assert!(t.in_graveyard(P0, "Phytohydra"));
}

/// Dralnu's controller sacrifices permanents once, for the total.
#[test]
fn dralnu_has_permanents_sacrificed_once_for_all_the_damage() {
    cr!("614.6", "616.1");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    ruling!(
        "Dralnu, Lich Lord",
        "If Dralnu would be dealt more damage than the number of permanents you control, instead you sacrifice all permanents you control."
    );
    supported(&["Dralnu, Lich Lord", "Memnite", "Grizzly Bears"]);
    let mut t = TestGame::new(2);
    let dralnu = t.battlefield(P0, "Dralnu, Lich Lord");
    let lands = t.lands(P0, "Swamp", 5);
    let blockers = [
        t.battlefield(P1, "Memnite"),
        t.battlefield(P1, "Grizzly Bears"),
    ];
    t.set_step(P0, Step::BeginningOfCombat);
    let from = t.asked().len();
    let chosen: Vec<Entity> = lands[..3].iter().map(|l| Entity::Object(*l)).collect();
    t.answer_choose(P0, &chosen);
    t.attack(
        &[(dralnu, P1.into())],
        &[(blockers[0], dralnu), (blockers[1], dralnu)],
    );
    let asked = t.asked();
    let sacrifices = asked[from..]
        .iter()
        .filter(|(p, d)| matches!(d, Decision::ChooseEntities { min: 3, .. } if *p == P0));
    assert_eq!(sacrifices.count(), 1, "three at once");
    assert!(t.on_battlefield(dralnu));
    let left = lands.iter().filter(|l| t.on_battlefield(**l)).count();
    assert_eq!(left, 2);
}

/// Two Saving Graces: all the damage that would be dealt at once to P0 and to permanents P0
/// controls goes to one of the enchanted creatures.
#[test]
fn saving_graces_send_all_the_damage_to_one_creature() {
    cr!("616.1", "614.9");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    ruling!(
        "Saving Grace",
        "all damage that would be dealt at once to you and/or permanents you control is dealt to one of the enchanted creatures of your choice"
    );
    supported(&["Saving Grace", "Pyrohemia"]);
    let mut received = Vec::new();
    for option in [0, 1] {
        let mut t = TestGame::new(2);
        let hosts = ["Wall of Stone", "Wall of Wood"].map(|w| t.battlefield(P0, w));
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Plains", 4);
        for h in hosts {
            let grace = t.hand(P0, "Saving Grace");
            t.cast(P0, grace).target(h).go();
            t.resolve_all();
        }
        // Pyrohemia deals 1 damage to each creature and each player.
        let pyrohemia = t.battlefield(P1, "Pyrohemia");
        t.lands(P1, "Mountain", 1);
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Replacement, Answer::Index(option));
        t.activate(P1, pyrohemia, 0, &[]).unwrap();
        t.resolve_all();
        let asked = replacement_choices(&t, from);
        assert_eq!(asked.len(), 1, "one choice: {asked:?}");
        assert_eq!((t.life(P0), t.life(P1)), (20, 19));
        assert_eq!(t.obj_now(bears).damage, 0);
        received.push(hosts.map(|h| t.obj_now(h).damage));
    }
    received.sort();
    assert_eq!(received, [[0, 4], [4, 0]], "all of it to either of them");
}

/// Blood of the Martyr's "you may" is answered once for the damage a creature would be dealt.
#[test]
fn a_may_is_answered_once_for_a_creatures_damage() {
    cr!("616.1", "614.9");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Blood of the Martyr"]);
    let mut t = TestGame::new(2);
    let wall = t.battlefield(P0, "Wall of Stone");
    t.lands(P0, "Plains", 3);
    let blood = t.hand(P0, "Blood of the Martyr");
    let attackers = [
        t.battlefield(P1, "Memnite"),
        t.battlefield(P1, "Grizzly Bears"),
    ];
    t.set_step(P0, Step::BeginningOfCombat);
    t.cast(P0, blood).go();
    t.resolve_all();
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer_yes(P0, false);
    t.g.deal_damage_batch(
        attackers.iter().map(|a| (*a, wall.into(), 2)).collect(),
        true,
    );
    let asked = t.asked();
    let yes_no = |(_, d): &&(PlayerId, Decision)| matches!(d, Decision::YesNo { .. });
    assert_eq!(asked[from..].iter().filter(yes_no).count(), 1);
    assert_eq!((t.life(P0), t.obj_now(wall).damage), (16, 0));
}

/// "If damage would be dealt to another creature you control" (Vigor) is about each creature's
/// damage by itself: all sources' at once, and the other creatures' may go to Palisade Giant,
/// whose effect covers whatever is left. (The Giant is another creature too: what goes to it is
/// prevented for counters on it.)
#[test]
fn an_effect_on_damage_to_a_creature_applies_to_each_creature_on_its_own() {
    cr!("616.1", "616.1f", "700.1");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Vigor", "Palisade Giant", "Hill Giant", "Trained Armodon"]);
    const VIGOR: &str = "Vigor";
    const GIANT: &str = "Palisade Giant";
    for (chosen, counters, on_giant) in [
        ([VIGOR, VIGOR], [3, 2], 0),
        ([VIGOR, GIANT], [3, 0], 2),
        ([GIANT, VIGOR], [0, 2], 3),
        ([GIANT, GIANT], [0, 0], 5),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Vigor");
        let giant = t.battlefield(P0, "Palisade Giant");
        let attackers = ["Hill Giant", "Trained Armodon"].map(|n| t.battlefield(P0, n));
        let blockers = ["Memnite", "Grizzly Bears", "Grizzly Bears"].map(|n| t.battlefield(P1, n));
        t.set_step(P0, Step::BeginningOfCombat);
        let from = t.asked().len();
        picks(&mut t, P0, &chosen);
        t.attack(
            &attackers.map(|a| (a, P1.into())),
            &[
                (blockers[0], attackers[0]),
                (blockers[1], attackers[0]),
                (blockers[2], attackers[1]),
            ],
        );
        let asked = replacement_choices(&t, from);
        assert_eq!(asked.len(), 2, "one for each creature: {asked:?}");
        assert_eq!(
            attackers.map(|a| t.counters(a, "+1/+1")),
            counters,
            "{chosen:?}"
        );
        assert_eq!(t.counters(giant, "+1/+1"), on_giant, "{chosen:?}");
        let [a, b] = attackers;
        assert!([a, b, giant].iter().all(|x| dealt_to(&t, *x).is_empty()));
    }
}

/// "Prevent all damage that would be dealt to you and permanents you control this turn by
/// sources you don't control" (Channel Harm) is about all of that damage, whatever the number of
/// sources: one of two such spells prevents it all, a blocked creature's too, and deals that
/// much. (The judges' answers the register entry quotes are about this.)
#[test]
fn a_spells_prevention_of_all_damage_is_for_all_the_sources() {
    cr!("616.1", "615.5");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    ruling!(
        "Channel Harm",
        "you may have Channel Harm (not the original source) deal damage to the creature as part of that prevention effect"
    );
    supported(&["Channel Harm"]);
    for blocked in [false, true] {
        for option in [0, 1] {
            let mut t = TestGame::new(2);
            let targets = ["Wall of Stone", "Wall of Wood"].map(|w| t.battlefield(P1, w));
            let blocker = t.battlefield(P0, "Wall of Swords");
            t.lands(P0, "Plains", 12);
            t.set_step(P1, Step::BeginningOfCombat);
            for w in targets {
                let harm = t.hand(P0, "Channel Harm");
                t.cast(P0, harm).target(w).go();
                t.resolve_all();
            }
            let from = t.asked().len();
            t.answer(P0, DecisionKind::Replacement, Answer::Index(option));
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            let blocks = [(blocker, 0)];
            attack(
                &mut t,
                &["Memnite", "Grizzly Bears"],
                if blocked { &blocks } else { &[] },
            );
            let asked = replacement_choices(&t, from);
            assert_eq!(asked.len(), 1, "one choice for all of it: {asked:?}");
            assert_eq!(t.life(P0), 20);
            assert_eq!(dealt_to(&t, blocker), vec![]);
            let dealt = targets.map(|w| {
                let d = dealt_to(&t, w);
                d.iter().map(|x| (x.1, x.2)).collect::<Vec<_>>()
            });
            let mut wanted = [vec![], vec![]];
            wanted[option] = vec![(3, false)];
            assert_eq!(dealt, wanted, "blocked: {blocked}");
        }
    }
}

/// A creature's own effect, which lasts as long as it has a counter, prevents the damage to it, and
/// P0's Channel Harm the damage to P0. P0 chooses which of them does the rest of what it says
/// first: the creature has lost its last counter as Channel Harm deals damage to it, or the
/// counter prevents that damage too. The order in which the damage is given makes no difference.
#[test]
fn a_last_counter_is_removed_before_or_after_what_another_prevention_deals() {
    cr!("122.1c", "615.5", "616.1");
    interp!("rider-order");
    supported(&["Channel Harm"]);
    for (name, counter, own) in [
        ("Wall of Stone", counters::SHIELD, "Shield counter"),
        ("Undergrowth Champion", "+1/+1", "Undergrowth Champion"),
        ("Oathsworn Knight", "+1/+1", "Oathsworn Knight"),
        ("Polukranos, Unchained", "+1/+1", "Polukranos"),
        ("Magma Pummeler", "+1/+1", "Magma Pummeler"),
    ] {
        supported(&[name]);
        for (first, wanted) in [(own, vec![(3, false)]), ("Channel Harm", vec![])] {
            for creature_first in [true, false] {
                let mut t = TestGame::new(2);
                let creature = t.battlefield(P0, name);
                (t.g.obj_mut(creature).counters).insert(counter.into(), 1);
                let ogre = t.battlefield(P1, "Gray Ogre");
                t.lands(P0, "Plains", 6);
                t.set_step(P1, Step::BeginningOfCombat);
                let harm = t.hand(P0, "Channel Harm");
                t.cast(P0, harm).target(creature).go();
                t.resolve_all();
                assert_eq!(t.counters(creature, counter), 1, "{name}");
                // Either effect can prevent the damage to the creature: its own does.
                picks(&mut t, P0, &[own, first]);
                t.answer_yes(P0, true);
                let from = t.asked().len();
                let mut damage = vec![
                    (ogre, Entity::Object(creature), 2),
                    (ogre, Entity::Player(P0), 3),
                ];
                if !creature_first {
                    damage.reverse();
                }
                t.g.deal_damage_batch(damage, true);
                t.resolve_all();
                let asked = replacement_choices(&t, from);
                assert_eq!(asked.len(), 1, "{name}: {asked:?}");
                let case = format!("{name}, {first} first, creature first: {creature_first}");
                assert_eq!(asked_which_goes_on_first(&t), 1, "{case}");
                assert_eq!(t.life(P0), 20, "{case}");
                let left = t.g.obj(creature).counters.get(counter).copied();
                assert_eq!(left.unwrap_or(0), 0, "{case}");
                let dealt = dealt_to(&t, creature);
                let dealt: Vec<_> = dealt.iter().map(|x| (x.1, x.2)).collect();
                assert_eq!(dealt, wanted, "{case}");
            }
        }
    }
}

/// In combat the two effects are different players': P0's Channel Harm prevents the damage to
/// P0's Gray Ogre, and a counter on P1's creature the damage to that. Nobody has anything to
/// choose; what the active player's effect does as well comes first (CR 101.4). On P0's turn
/// Channel Harm deals its damage while P1's blocker still has its last counter, which prevents
/// it; on P1's turn P1's attacker has lost it, and dies.
#[test]
fn what_the_active_players_prevention_does_as_well_comes_first() {
    cr!("101.4", "122.1c", "510.2", "615.5");
    interp!("rider-order");
    supported(&["Channel Harm"]);
    for (name, counter) in [
        ("Hill Giant", counters::SHIELD),
        ("Undergrowth Champion", "+1/+1"),
    ] {
        supported(&[name]);
        for active in [P0, P1] {
            // In combat, and the same damage given in either order.
            for given in [None, Some([0, 1]), Some([1, 0])] {
                let case = format!("{name}, {active}'s turn, given as {given:?}");
                let mut t = TestGame::new(2);
                let ogre = t.battlefield(P0, "Gray Ogre");
                let creature = t.battlefield(P1, name);
                (t.g.obj_mut(creature).counters).insert(counter.into(), 1);
                t.g.dirty = true;
                t.settle();
                assert_eq!(t.pt(creature), (3, 3), "{case}");
                t.lands(P0, "Plains", 6);
                t.set_step(active, Step::BeginningOfCombat);
                let harm = t.hand(P0, "Channel Harm");
                t.cast(P0, harm).target(creature).go();
                t.resolve_all();
                t.answer_yes(P0, true);
                match given {
                    Some(given) => {
                        let events = [
                            (ogre, Entity::Object(creature), 2),
                            (creature, Entity::Object(ogre), 3),
                        ];
                        t.g.deal_damage_batch(given.map(|i| events[i]).to_vec(), true);
                        t.resolve_all();
                    }
                    None if active == P0 => {
                        t.attack(&[(ogre, Entity::Player(P1))], &[(creature, ogre)]);
                    }
                    None => t.attack(&[(creature, Entity::Player(P0))], &[(ogre, creature)]),
                }
                assert_eq!(asked_which_goes_on_first(&t), 0, "{case}");
                assert!(t.on_battlefield(ogre), "{case}");
                assert_eq!(t.obj_now(ogre).damage, 0, "{case}");
                let dealt = dealt_to(&t, creature).len();
                if active == P0 {
                    assert_eq!(dealt, 0, "{case}");
                    assert!(t.on_battlefield(creature), "{case}");
                    assert_eq!(t.counters(creature, counter), 0, "{case}");
                } else {
                    assert_eq!(dealt, 1, "{case}");
                    assert!(t.in_graveyard(P1, name), "3 damage, unprevented: {case}");
                }
            }
        }
    }
}

/// The same choice for counters a prevention effect puts. Test of Faith prevents the 2 damage to
/// Undergrowth Champion, which has no counters, and Channel Harm the 3 to P0. With Test of
/// Faith's two counters put on it first, the Champion prevents what Channel Harm deals to it and
/// loses one. With Channel Harm first, only the 1 that's left of Test of Faith's shield is
/// prevented.
#[test]
fn counters_are_put_before_or_after_what_another_prevention_deals() {
    cr!("615.5", "615.7", "616.1");
    interp!("rider-order");
    supported(&["Channel Harm", "Test of Faith", "Undergrowth Champion"]);
    for (order, dealt, left) in [
        (["Test of Faith", "Undergrowth Champion"].as_slice(), 0, 1),
        (["Channel Harm"].as_slice(), 2, 3),
    ] {
        for champion_first in [true, false] {
            let case = format!("{order:?}, champion first: {champion_first}");
            let mut t = TestGame::new(2);
            let champion = t.battlefield(P0, "Undergrowth Champion");
            let ogre = t.battlefield(P1, "Gray Ogre");
            t.lands(P0, "Plains", 8);
            t.set_step(P1, Step::BeginningOfCombat);
            for name in ["Channel Harm", "Test of Faith"] {
                let spell = t.hand(P0, name);
                t.cast(P0, spell).target(champion).go();
                t.resolve_all();
            }
            picks(&mut t, P0, &[&["Test of Faith"], order].concat());
            t.answer_yes(P0, true);
            let mut damage = vec![
                (ogre, Entity::Object(champion), 2),
                (ogre, Entity::Player(P0), 3),
            ];
            if !champion_first {
                damage.reverse();
            }
            t.g.deal_damage_batch(damage, true);
            t.resolve_all();
            assert_eq!(asked_which_goes_on_first(&t), 1, "{case}");
            assert_eq!(t.life(P0), 20, "{case}");
            let by_harm: u32 = dealt_to(&t, champion).iter().map(|d| d.1).sum();
            assert_eq!(by_harm, dealt, "{case}");
            assert_eq!(t.g.obj(champion).damage, dealt, "{case}");
            assert_eq!(t.counters(champion, "+1/+1"), left, "{case}");
        }
    }
}

/// Comeuppance prevents all of the damage or, Force Bubble chosen, none of it, though it deals
/// damage to each creature whose damage it prevented.
#[test]
fn a_prevention_that_does_something_for_each_source_is_still_chosen_once() {
    cr!("616.1", "615.5");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Comeuppance", "Force Bubble"]);
    for (chosen, returned, counters) in [("Comeuppance", [1, 2], 0), ("Force Bubble", [0, 0], 3)] {
        let mut t = TestGame::new(2);
        let bubble = t.battlefield(P0, "Force Bubble");
        t.lands(P0, "Plains", 4);
        t.set_step(P1, Step::BeginningOfCombat);
        let comeuppance = t.hand(P0, "Comeuppance");
        t.cast(P0, comeuppance).go();
        t.resolve_all();
        let from = t.asked().len();
        picks(&mut t, P0, &[chosen]);
        let attackers = attack(&mut t, &["Memnite", "Grizzly Bears"], &[]);
        assert_eq!(replacement_choices(&t, from).len(), 1, "{chosen}");
        let dealt = [0, 1].map(|i| dealt_to(&t, attackers[i]).iter().map(|d| d.1).sum::<u32>());
        assert_eq!(dealt, returned, "{chosen}");
        assert_eq!(t.counters(bubble, "depletion"), counters);
        assert_eq!(t.life(P0), 20);
    }
}

/// "If a source would deal 3 or less damage to this creature, prevent that damage" (Callous
/// Giant) is about each source's damage: its controller may have one creature's prevented and
/// the other's dealt to Palisade Giant.
#[test]
fn preventing_a_sources_damage_is_chosen_for_each_source() {
    cr!("616.1", "616.1f", "615.10");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Callous Giant", "Palisade Giant"]);
    const CALLOUS: &str = "Callous Giant";
    const PALISADE: &str = "Palisade Giant";
    for (chosen, redirected) in [
        ([CALLOUS, CALLOUS], vec![]),
        ([CALLOUS, PALISADE], vec![2]),
        ([PALISADE, CALLOUS], vec![1]),
        ([PALISADE, PALISADE], vec![1, 2]),
    ] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Callous Giant");
        let palisade = t.battlefield(P0, "Palisade Giant");
        let blockers = ["Memnite", "Grizzly Bears"].map(|n| t.battlefield(P1, n));
        t.set_step(P0, Step::BeginningOfCombat);
        let from = t.asked().len();
        picks(&mut t, P0, &chosen);
        t.attack(&[(giant, P1.into())], &blockers.map(|b| (b, giant)));
        let asked = replacement_choices(&t, from);
        assert_eq!(asked.len(), 2, "one for each source: {asked:?}");
        let dealt = dealt_to(&t, palisade);
        assert_eq!(
            dealt.iter().map(|d| d.1).collect::<Vec<_>>(),
            redirected,
            "{chosen:?}"
        );
        assert_eq!(dealt_to(&t, giant), vec![]);
    }
}

/// A shield counter prevents all the damage dealt to the permanent at once, and "the next 4
/// damage" (Mending Hands) is of all of it too ("the number of events or sources dealing it
/// doesn't matter"): which of the two effects comes first is chosen once. What Mending Hands
/// leaves of it is still prevented by one shield counter.
#[test]
fn a_shield_counters_prevention_is_for_all_the_damage() {
    cr!("122.1c", "615.7", "616.1", "616.1f");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const SHIELD: &str = "Shield counter";
    const PALISADE: &str = "Palisade Giant";
    const HANDS: &str = "Mending Hands";
    supported(&[PALISADE, HANDS]);
    // 1, 2 and 3 damage.
    let names = ["Memnite", "Grizzly Bears", "Trained Armodon"];
    for (other, blockers, chosen, counters_left, hands_left) in [
        (PALISADE, 2, SHIELD, 1, None),
        (PALISADE, 2, PALISADE, 2, None),
        (HANDS, 2, SHIELD, 1, Some(4)),
        (HANDS, 2, HANDS, 2, Some(1)),
        (HANDS, 3, SHIELD, 1, Some(4)),
        (HANDS, 3, HANDS, 1, None),
    ] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Hill Giant");
        t.g.add_counters(giant.into(), "shield", 2, None);
        t.set_step(P0, Step::BeginningOfCombat);
        if other == HANDS {
            t.lands(P0, "Plains", 1);
            let hands = t.hand(P0, HANDS);
            t.cast(P0, hands).target(giant).go();
            t.resolve_all();
        } else {
            t.battlefield(P0, other);
        }
        let blocks: Vec<_> = names[..blockers]
            .iter()
            .map(|n| (t.battlefield(P1, n), giant))
            .collect();
        let from = t.asked().len();
        picks(&mut t, P0, &[chosen]);
        t.attack(&[(giant, P1.into())], &blocks);
        let what = format!("{other}, {blockers} blockers: {chosen}");
        assert_eq!(replacement_choices(&t, from).len(), 1, "{what}");
        assert_eq!(t.counters(giant, "shield"), counters_left, "{what}");
        let left = t.g.replacements.iter().find_map(|r| r.remaining);
        assert_eq!(left, hands_left, "{what}");
        assert_eq!(dealt_to(&t, giant), vec![], "{what}");
    }
}

/// A shield counter prevents what's dealt to its permanent instead of something else too, one
/// counter for all of it, so it isn't asked whether that comes first. Nor is it because of an
/// effect on damage of a certain amount that has nothing to do with this damage: Forethought
/// Amulet's is about what instants and sorceries deal its controller, Callous Giant's about what
/// that Giant is dealt.
#[test]
fn whether_a_redirection_comes_first_is_asked_only_if_it_matters() {
    cr!("122.1c", "614.9", "616.1", "616.1f");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const PALISADE: &str = "Palisade Giant";
    const FURNACE: &str = "Furnace of Rath";
    let others = ["Forethought Amulet", "Callous Giant", "Divine Presence"];
    supported(&[&[PALISADE, FURNACE], &others[..]].concat());
    for other in [None].into_iter().chain(others.map(Some)) {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, PALISADE);
        t.g.add_counters(giant.into(), "shield", 2, None);
        if let Some(other) = other {
            t.battlefield(P1, other);
        }
        let [a, b] = ["Goblin Piker", "Hill Giant"].map(|c| t.battlefield(P1, c));
        let from = t.asked().len();
        let batch = vec![(a, giant.into(), 3), (b, P0.into(), 3)];
        t.g.deal_damage_batch(batch, false);
        t.g.settle();
        assert_eq!(replacement_choices(&t, from), vec![], "{other:?}");
        assert_eq!(dealt_to(&t, giant), vec![], "{other:?}");
        assert_eq!(
            (t.life(P0), t.counters(giant, "shield")),
            (20, 1),
            "{other:?}"
        );
    }
    // Twice what one source deals the Giant and P0, whichever way: only which effect comes first
    // for what P0 would be dealt is asked.
    for other in [None, Some("Forethought Amulet"), Some("Callous Giant")] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, PALISADE);
        t.battlefield(P1, FURNACE);
        if let Some(other) = other {
            t.battlefield(P1, other);
        }
        let a = t.battlefield(P1, "Goblin Piker");
        let from = t.asked().len();
        picks(&mut t, P0, &[PALISADE]);
        t.g.deal_damage_batch(vec![(a, giant.into(), 1), (a, P0.into(), 2)], false);
        assert_eq!(replacement_choices(&t, from).len(), 1, "{other:?}");
        let dealt: u32 = dealt_to(&t, giant).iter().map(|d| d.1).sum();
        assert_eq!((t.life(P0), dealt), (20, 6), "{other:?}");
    }
}

/// What a shield leaves of several sources' damage is still dealt at once: Phytohydra's effect
/// applies to it once, and Hardened Scales adds one counter.
#[test]
fn what_a_shield_leaves_of_several_sources_damage_is_still_dealt_at_once() {
    cr!("615.7", "616.1", "616.1f");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    ruling!(
        "Phytohydra",
        "Phytohydra's controller chooses which effect to apply first."
    );
    const HANDS: &str = "Mending Hands";
    supported(&["Phytohydra", "Hardened Scales", HANDS]);
    for (chosen, counters) in [(HANDS, 6 - 4 + 1), ("put that many", 6 + 1)] {
        let mut t = TestGame::new(2);
        let hydra = t.battlefield(P0, "Phytohydra");
        t.battlefield(P0, "Hardened Scales");
        t.set_step(P0, Step::BeginningOfCombat);
        t.lands(P0, "Plains", 1);
        let hands = t.hand(P0, HANDS);
        t.cast(P0, hands).target(hydra).go();
        t.resolve_all();
        let blockers = ["Memnite", "Grizzly Bears", "Trained Armodon"];
        let blocks = blockers.map(|n| (t.battlefield(P1, n), hydra));
        // Mending Hands prevents the Armodon's 3 and 1 of the Bears' 2: 1 and 1 are left.
        t.answer(P0, DecisionKind::Order, Answer::Indices(vec![2, 1, 0]));
        let from = t.asked().len();
        picks(&mut t, P0, &[chosen]);
        t.attack(&[(hydra, P1.into())], &blocks);
        assert_eq!(replacement_choices(&t, from).len(), 1, "{chosen}");
        assert_eq!(t.counters(hydra, "+1/+1"), counters, "{chosen}");
        assert_eq!(dealt_to(&t, hydra), vec![], "{chosen}");
    }
}

/// Of what several creatures would deal to P0 and Palisade Giant is dealt instead, P0 chooses what
/// Mending Hands on the Giant prevents, with what the Giant is dealt itself, unless P0 has it
/// prevent that first.
#[test]
fn a_shield_prevents_what_its_creatures_controller_chooses_of_damage_dealt_to_it_instead() {
    cr!("615.7", "614.9", "616.1", "616.1f");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const GIANT: &str = "Palisade Giant";
    const HANDS: &str = "Mending Hands";
    supported(&[GIANT, HANDS]);
    // Whether the Giant blocks Memnite, P0's choice then, the order P0 puts the damage in, and what
    // the Giant is dealt by each attacker.
    let cases = [
        (false, vec![], vec![2, 1, 0], [1, 1, 0]),
        (false, vec![], vec![0, 1, 2], [0, 0, 2]),
        (true, vec![GIANT], vec![2, 1, 0], [1, 1, 0]),
        (true, vec![HANDS], vec![1, 0], [0, 2, 0]),
    ];
    for (blocks, chosen, order, dealt) in cases {
        let what = format!("{blocks} {chosen:?} {order:?}");
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, GIANT);
        t.set_step(P1, Step::BeginningOfCombat);
        t.lands(P0, "Plains", 1);
        let hands = t.hand(P0, HANDS);
        t.cast(P0, hands).target(giant).go();
        t.resolve_all();
        t.answer(P0, DecisionKind::Order, Answer::Indices(order.clone()));
        let from = t.asked().len();
        picks(&mut t, P0, &chosen);
        let names = ["Memnite", "Grizzly Bears", "Trained Armodon"];
        let blocked = [(giant, 0)];
        let attackers = attack(&mut t, &names, &blocked[..usize::from(blocks)]);
        let choices = replacement_choices(&t, from);
        assert_eq!(choices.len(), chosen.len(), "{what} {choices:?}");
        let asked = t.asked();
        let orders = asked[from..].iter().filter_map(|(p, d)| match d {
            Decision::Order { items, .. } => Some((*p, items.len())),
            _ => None,
        });
        assert_eq!(orders.collect::<Vec<_>>(), [(P0, order.len())], "{what}");
        let expected = attackers.iter().zip(dealt).filter(|(_, n)| *n > 0);
        let expected: Vec<_> = expected.map(|(a, n)| (*a, n, true)).collect();
        let mut found = dealt_to(&t, giant);
        found.sort();
        assert_eq!(found, expected, "{what}");
        assert_eq!(t.life(P0), 20, "{what}");
    }
}

/// An effect on some of the damage to a creature ("Prevent all damage that would be dealt to this
/// creature by artifact sources", Argothian Treefolk) may come before one on all of it (Vigor),
/// which then applies to the rest, whichever source's damage comes first.
#[test]
fn an_effect_on_one_sources_damage_to_a_creature_may_come_before_one_on_all_of_it() {
    cr!("616.1", "616.1f");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Vigor", "Argothian Treefolk"]);
    for names in [["Memnite", "Grizzly Bears"], ["Grizzly Bears", "Memnite"]] {
        for (chosen, counters) in [("Argothian Treefolk", 2), ("Vigor", 3)] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Vigor");
            let treefolk = t.battlefield(P0, "Argothian Treefolk");
            let blocks = names.map(|n| (t.battlefield(P1, n), treefolk));
            t.set_step(P0, Step::BeginningOfCombat);
            let from = t.asked().len();
            picks(&mut t, P0, &[chosen]);
            t.attack(&[(treefolk, P1.into())], &blocks);
            let asked = replacement_choices(&t, from);
            assert_eq!(asked.len(), 1, "{names:?}: {asked:?}");
            assert_eq!(
                t.counters(treefolk, "+1/+1"),
                counters,
                "{names:?}: {chosen}"
            );
            assert_eq!(dealt_to(&t, treefolk), vec![], "{names:?}: {chosen}");
        }
    }
}

/// Effects on the damage to different recipients aren't chosen between (CR 616.1: "two or more
/// ... attempting to modify the way an event affects an object or player").
#[test]
fn effects_on_the_damage_to_different_recipients_arent_chosen_between() {
    cr!("616.1", "122.1c");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    interp!("questions-only-for-a-choice");
    supported(&["Force Bubble", "Phytohydra", "Earthquake"]);
    let mut t = TestGame::new(2);
    let bubble = t.battlefield(P0, "Force Bubble");
    let hydras = [0, 1].map(|_| t.battlefield(P0, "Phytohydra"));
    let shielded = [0, 1].map(|_| t.battlefield(P0, "Memnite"));
    for m in shielded {
        t.g.add_counters(m.into(), "shield", 1, None);
    }
    t.lands(P1, "Mountain", 4);
    t.set_step(P1, Step::PrecombatMain);
    let quake = t.hand(P1, "Earthquake");
    let from = t.asked().len();
    t.cast(P1, quake).x(3).go();
    t.resolve_all();
    assert_eq!(replacement_choices(&t, from), vec![]);
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.life(P1), 17);
    assert_eq!(t.counters(bubble, "depletion"), 3);
    for h in hydras {
        assert_eq!(t.counters(h, "+1/+1"), 3);
    }
    for m in shielded {
        assert!(t.g.is_live(m));
        assert_eq!(t.counters(m, "shield"), 0);
    }
}

/// With Pariah on a Phytohydra that's dealt damage itself, P0 has either effect come first: all
/// of the damage is replaced with counters at once, or only what the Phytohydra would be dealt
/// itself. Its effect had its one opportunity then (CR 614.5), so the rest is dealt to it.
/// Hardened Scales adds a counter for each placing.
#[test]
fn damage_dealt_to_a_creature_instead_joins_what_its_dealt_or_comes_after_it() {
    cr!("616.1", "616.1f", "614.5", "614.9");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Pariah", "Phytohydra", "Hardened Scales"]);
    let names = ["Trained Armodon", "Grizzly Bears", "Memnite"];
    for (blocked, power) in [3, 2, 1].into_iter().enumerate() {
        // All 6 damage at once and 1 more counter, or the blocked creature's only.
        for (chosen, counters) in [("Pariah", 6 + 1), ("put that many", power + 1)] {
            let mut t = TestGame::new(2);
            let hydra = t.battlefield(P0, "Phytohydra");
            enchant(&mut t, "Pariah", hydra);
            t.battlefield(P0, "Hardened Scales");
            let from = t.asked().len();
            picks(&mut t, P0, &[chosen]);
            let attackers = attack(&mut t, &names, &[(hydra, blocked)]);
            let asked = replacement_choices(&t, from);
            assert_eq!(asked.len(), 1, "{blocked}: {asked:?}");
            assert_eq!(t.life(P0), 20);
            let mut rest: Vec<_> = attackers.into_iter().zip([3, 2, 1]).collect();
            rest.remove(blocked);
            rest.retain(|_| chosen != "Pariah");
            let rest: Vec<_> = rest.into_iter().map(|(a, n)| (a, n, true)).collect();
            let mut dealt = dealt_to(&t, hydra);
            dealt.sort();
            assert_eq!(dealt, rest, "{blocked}: {chosen}");
            // (As it was on the battlefield: what's dealt to it may have destroyed it.)
            let on_it = t.g.obj(hydra).counters.get("+1/+1").copied();
            assert_eq!(on_it, Some(counters), "{blocked}: {chosen}");
        }
    }
}

/// A prevention effect does apply again to what it could have prevented a part of before (CR
/// 616.1f; 614.5 is about replacement effects, and CR 615.12a about unpreventable damage): the
/// damage Pariah has dealt to an Undergrowth Champion instead of to P0 is prevented as the
/// Champion's own is, and Vigor prevents both for the Bears Pariah enchants.
#[test]
fn a_prevention_effect_applies_to_what_a_redirection_brings_later() {
    cr!("614.5", "615.1a", "616.1", "616.1f");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Pariah", "Undergrowth Champion", "Vigor"]);
    for host in ["Undergrowth Champion", "Runeclaw Bear"] {
        for blocked in [0, 1] {
            let mut t = TestGame::new(2);
            let host_id = t.battlefield(P0, host);
            if host == "Undergrowth Champion" {
                t.g.add_counters(host_id.into(), "+1/+1", 3, None);
            } else {
                t.battlefield(P0, "Vigor");
            }
            enchant(&mut t, "Pariah", host_id);
            let names = ["Trained Armodon", "Grizzly Bears"];
            attack(&mut t, &names, &[(host_id, blocked)]);
            assert!(t.g.is_live(host_id), "{host} {blocked}");
            assert_eq!(dealt_to(&t, host_id), [], "{host} {blocked}");
            assert_eq!(t.life(P0), 20, "{host} {blocked}");
            // The Champion loses a counter; the Bear gets one for each of 5 damage.
            let counters = if host == "Runeclaw Bear" { 5 } else { 3 - 1 };
            assert_eq!(t.counters(host_id, "+1/+1"), counters, "{host} {blocked}");
        }
    }
}

/// Damage dealt to a creature instead of to a player is dealt with what else the creature is
/// dealt then: "Whenever this creature is dealt damage" triggers once.
#[test]
fn redirected_damage_and_a_creatures_own_are_dealt_at_once() {
    cr!("510.2", "614.9", "603.2c");
    ruling!("Ripjaw Raptor", "the enrage ability triggers only once");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Pariah", "Ripjaw Raptor"]);
    let mut t = TestGame::new(2);
    let raptor = t.battlefield(P0, "Ripjaw Raptor");
    enchant(&mut t, "Pariah", raptor);
    for _ in 0..3 {
        t.library_top(P0, "Forest");
    }
    let hand = t.g.player(P0).hand.len();
    let attackers = attack(&mut t, &["Grizzly Bears", "Hill Giant"], &[(raptor, 0)]);
    t.resolve_all();
    let mut dealt = dealt_to(&t, raptor);
    dealt.sort();
    assert_eq!(dealt, [(attackers[0], 2, true), (attackers[1], 3, true)]);
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.g.player(P0).hand.len(), hand + 1);
}

/// Vigor puts its counters on a creature once for all the damage it would be dealt: Hardened
/// Scales adds one, not one for each attacker.
#[test]
fn vigor_puts_counters_once_for_all_the_damage_to_a_creature() {
    cr!("615.5", "616.1");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Vigor", "Hardened Scales"]);
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Runeclaw Bear");
    t.battlefield(P0, "Vigor");
    t.battlefield(P0, "Hardened Scales");
    t.set_step(P0, Step::BeginningOfCombat);
    let blockers = ["Grizzly Bears", "Hill Giant"].map(|n| (t.battlefield(P1, n), bear));
    t.attack(&[(bear, P1.into())], &blockers);
    assert_eq!(dealt_to(&t, bear), []);
    assert_eq!(t.counters(bear, "+1/+1"), 2 + 3 + 1);
}

/// What Palisade Giant has a blocked trampler deal to it instead of to a creature and to P0 is
/// one source's damage to one creature: Torbran adds 2 to it once.
#[test]
fn one_sources_damage_redirected_from_two_recipients_to_one_is_one_event() {
    cr!("616.1f", "614.5", "614.9");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    interp!("one-source-one-recipient-at-once-is-one-damage-event");
    const GIANT: &str = "Palisade Giant";
    const TORBRAN: &str = "Torbran, Thane of Red Fell";
    supported(&[GIANT, TORBRAN]);
    for (chosen, dealt) in [
        ([GIANT, GIANT], 5 + 2),
        // Increased before it's redirected, the damage to each was damage of its own; and what was
        // increased then isn't again (CR 614.5), but the rest is.
        ([TORBRAN, TORBRAN], 5 + 2 + 2),
        ([TORBRAN, GIANT], 5 + 2 + 2),
        ([GIANT, TORBRAN], 5 + 2 + 2),
    ] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, GIANT);
        let blocker = t.battlefield(P0, "Memnite");
        t.battlefield(P1, TORBRAN);
        // The trampler assigns 1 to the Memnite and 4 to P0.
        t.answer(P1, DecisionKind::Damage, Answer::Numbers(vec![1, 4]));
        let from = t.asked().len();
        picks(&mut t, P0, &chosen);
        let trampler = attack(&mut t, &["Charging Monstrosaur"], &[(blocker, 0)])[0];
        assert_eq!(replacement_choices(&t, from).len(), 2, "{chosen:?}");
        assert_eq!(
            dealt_to(&t, giant),
            vec![(trampler, dealt, true)],
            "{chosen:?}"
        );
        assert_eq!(dealt_to(&t, blocker), vec![]);
        assert_eq!(t.life(P0), 20);
    }
}

/// Damage dealt to P0 that Palisade Giant has dealt to it instead is one event with what the same
/// spell deals to the Giant itself, unless P0 has the latter increased first.
#[test]
fn damage_redirected_to_what_its_source_deals_damage_is_one_event_with_it() {
    cr!("616.1", "616.1f", "614.5", "614.9");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    interp!("one-source-one-recipient-at-once-is-one-damage-event");
    const GIANT: &str = "Palisade Giant";
    const TORBRAN: &str = "Torbran, Thane of Red Fell";
    supported(&[GIANT, TORBRAN, "Arc Lightning"]);
    // (P0's damage is looked at before the Giant's, for which nothing is left to choose then if
    // that was increased already.)
    for (chosen, dealt) in [
        (vec![GIANT, GIANT], 3 + 2),
        (vec![GIANT, TORBRAN], 3 + 2 + 2),
        (vec![TORBRAN], 3 + 2 + 2),
    ] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, GIANT);
        t.battlefield(P1, TORBRAN);
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Mountain", 3);
        let arc = t.hand(P1, "Arc Lightning");
        t.answer(P1, DecisionKind::Divide, Answer::Numbers(vec![1, 2]));
        let targets = [Entity::Object(giant), Entity::Player(P0)];
        let arc = t.cast(P1, arc).targets(&targets).go();
        let from = t.asked().len();
        picks(&mut t, P0, &chosen);
        t.resolve_all();
        let choices = replacement_choices(&t, from);
        assert_eq!(choices.len(), chosen.len(), "{choices:?}");
        assert_eq!(dealt_to(&t, giant), vec![(arc, dealt, false)], "{chosen:?}");
        assert_eq!(t.life(P0), 20, "{chosen:?}");
    }
}

/// Whether an effect on damage of a certain amount applies to what a source deals to a recipient
/// is seen from all of that damage, with what the source deals to the recipient instead of to
/// something else, in whatever order it's looked at.
#[test]
fn an_effect_on_an_amount_of_damage_counts_what_is_redirected_there() {
    cr!("616.1f", "616.2", "614.9");
    interp!("one-source-one-recipient-at-once-is-one-damage-event");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const GIANT: &str = "Palisade Giant";
    const DICTATE: &str = "Dictate of the Twin Gods";
    const CALLOUS: &str = "Callous Giant";
    const PARIAH: &str = "Pariah";
    const MARAUDERS: &str = "Angrath's Marauders";
    const PRESENCE: &str = "Divine Presence";
    supported(&[GIANT, DICTATE, CALLOUS, PARIAH, MARAUDERS]);
    supported(&[PRESENCE, "Pestilence", "Harsh Judgment", "Earthquake"]);
    let p0 = Entity::Player(P0);
    // Divine Presence makes 4 or more damage 3: 2 to the Giant and 2 to P0.
    for giant_first in [true, false] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, GIANT);
        t.battlefield(P1, PRESENCE);
        let pestilence = t.battlefield(P1, "Pestilence");
        let mut damage = vec![(pestilence, giant.into(), 2), (pestilence, p0, 2)];
        if !giant_first {
            damage.reverse();
        }
        let from = t.asked().len();
        t.g.deal_damage_batch(damage, false);
        assert_eq!(
            dealt_to(&t, giant),
            [(pestilence, 3, false)],
            "{giant_first}"
        );
        assert_eq!(replacement_choices(&t, from), []);
    }
    // So it does if each 2 was doubled from 1, before it was redirected or after. (P0 chooses for
    // the damage to P0, and then for what the Giant is dealt itself: that can only wait for the
    // former if it isn't doubled yet.)
    for (chosen, asked) in [(DICTATE, 1), (GIANT, 2)] {
        for giant_first in [true, false] {
            let mut t = TestGame::new(2);
            let giant = t.battlefield(P0, GIANT);
            t.battlefield(P1, PRESENCE);
            t.battlefield(P1, DICTATE);
            let pestilence = t.battlefield(P1, "Pestilence");
            let mut damage = vec![(pestilence, giant.into(), 1), (pestilence, p0, 1)];
            if !giant_first {
                damage.reverse();
            }
            let from = t.asked().len();
            picks(&mut t, P0, &[chosen, chosen]);
            t.g.deal_damage_batch(damage, false);
            assert_eq!(
                replacement_choices(&t, from).len(),
                asked,
                "{chosen}, {giant_first}"
            );
            assert_eq!(
                dealt_to(&t, giant),
                [(pestilence, 3, false)],
                "{chosen}, {giant_first}"
            );
        }
    }
    // 1 damage to P0 and 3 to the Giant, which Angrath's Marauders double before Divine Presence
    // makes them 3 or they're joined by P0's, if that was doubled too; or the Giant's effect comes
    // first, and they're applied to 4 damage.
    for (chosen, dealt) in [
        (vec![MARAUDERS, PRESENCE], 3 + 2),
        (vec![MARAUDERS, GIANT], 3),
        (vec![GIANT, MARAUDERS], 3 + 2),
        (vec![GIANT, GIANT, PRESENCE], 3 * 2),
        (vec![GIANT, GIANT, MARAUDERS], 3),
    ] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, GIANT);
        t.battlefield(P1, PRESENCE);
        t.battlefield(P1, MARAUDERS);
        let pestilence = t.battlefield(P1, "Pestilence");
        let from = t.asked().len();
        picks(&mut t, P0, &chosen);
        t.g.deal_damage_batch(
            vec![(pestilence, giant.into(), 3), (pestilence, p0, 1)],
            false,
        );
        assert_eq!(
            replacement_choices(&t, from).len(),
            chosen.len(),
            "{chosen:?}"
        );
        assert_eq!(
            dealt_to(&t, giant),
            [(pestilence, dealt, false)],
            "{chosen:?}"
        );
    }
    // Divine Presence makes a creature's 5 damage 3 before Pariah adds P0's 2, or all 7 damage.
    for (chosen, dealt) in [(PRESENCE, 3 + 2), (PARIAH, 3)] {
        for player_first in [false, true] {
            let mut t = TestGame::new(2);
            let armodon = t.battlefield(P0, "Trained Armodon");
            enchant(&mut t, PARIAH, armodon);
            t.battlefield(P1, PRESENCE);
            let pestilence = t.battlefield(P1, "Pestilence");
            let mut damage = vec![(pestilence, armodon.into(), 5), (pestilence, p0, 2)];
            if player_first {
                damage.reverse();
            }
            let from = t.asked().len();
            picks(&mut t, P0, &[chosen]);
            t.g.deal_damage_batch(damage, false);
            assert_eq!(
                replacement_choices(&t, from).len(),
                1,
                "{chosen}, {player_first}"
            );
            let expected = [(pestilence, dealt, false)];
            assert_eq!(dealt_to(&t, armodon), expected, "{chosen}, {player_first}");
        }
    }
    // Harsh Judgment naming red has an Earthquake deal its 2 damage to P1 to P0, too.
    let mut t = TestGame::new(2);
    t.battlefield(P1, PRESENCE);
    t.answer(P1, DecisionKind::Option, Answer::Index(3));
    t.enter(P1, "Harsh Judgment");
    t.resolve_all();
    t.lands(P0, "Mountain", 3);
    let quake = t.hand(P0, "Earthquake");
    t.cast(P0, quake).x(2).go();
    t.resolve();
    assert_eq!((t.life(P0), t.life(P1)), (17, 20));
    // Callous Giant's effect prevents 2 and 2, one after the other, or not the 4 they are if
    // Pariah's comes first.
    for (chosen, dealt) in [(CALLOUS, 0), (PARIAH, 4)] {
        let mut t = TestGame::new(2);
        let callous = t.battlefield(P0, CALLOUS);
        enchant(&mut t, PARIAH, callous);
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Mountain", 3);
        let quake = t.hand(P1, "Earthquake");
        let quake = t.cast(P1, quake).x(2).go();
        let from = t.asked().len();
        picks(&mut t, P0, &[chosen]);
        t.resolve_all();
        assert_eq!(replacement_choices(&t, from).len(), 1, "{chosen}");
        let expected = [(quake, dealt, false)].into_iter().filter(|_| dealt > 0);
        assert_eq!(
            dealt_to(&t, callous),
            expected.collect::<Vec<_>>(),
            "{chosen}"
        );
        assert_eq!(t.life(P0), 20);
    }
}

/// What a Goblin Piker would deal to P0's Palisade Giant and to P0 are two events. Once P0 has had
/// Angrath's Marauders double the one, what's dealt to the Giant instead of P0 stays an event of its
/// own, which can be doubled: P0 isn't asked whether Torbran waits for it, who adds 2 to each.
#[test]
fn damage_doubled_on_its_own_doesnt_wait_for_what_isnt() {
    cr!("614.5", "616.1", "616.1f");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const GIANT: &str = "Palisade Giant";
    const TORBRAN: &str = "Torbran, Thane of Red Fell";
    const MARAUDERS: &str = "Angrath's Marauders";
    supported(&[GIANT, TORBRAN, MARAUDERS]);
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, GIANT);
    t.battlefield(P1, TORBRAN);
    t.battlefield(P1, MARAUDERS);
    let piker = t.battlefield(P1, "Goblin Piker");
    let from = t.asked().len();
    picks(&mut t, P0, &[GIANT, MARAUDERS, MARAUDERS]);
    let to_both = vec![(piker, giant.into(), 3), (piker, Entity::Player(P0), 1)];
    t.g.deal_damage_batch(to_both, false);
    let choices = replacement_choices(&t, from);
    let options: Vec<usize> = choices.iter().map(|(_, options)| options.len()).collect();
    assert_eq!(options, [3, 3, 2], "{choices:?}");
    assert_eq!(dealt_to(&t, giant), [(piker, 3 * 2 + 2 + 2 + 2, false)]);
    assert_eq!(t.life(P0), 20);
}

/// Whether Palisade Giant's effect comes before Torbran's P0 chooses for each source on its own,
/// and what the Giant is dealt itself may wait for what the same source would deal P0.
#[test]
fn a_redirection_is_put_in_order_with_an_effect_on_a_source_for_each_source() {
    cr!("616.1", "616.1f", "614.9");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const GIANT: &str = "Palisade Giant";
    const TORBRAN: &str = "Torbran, Thane of Red Fell";
    supported(&[GIANT, TORBRAN]);
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, GIANT);
    t.battlefield(P1, TORBRAN);
    let [a, b] = ["Goblin Piker", "Hill Giant"].map(|c| t.battlefield(P1, c));
    let from = t.asked().len();
    picks(&mut t, P0, &[TORBRAN, GIANT, GIANT]);
    let (p0, to_giant) = (Entity::Player(P0), Entity::Object(giant));
    (t.g).deal_damage_batch(vec![(a, to_giant, 1), (b, p0, 2), (a, p0, 2)], false);
    let choices = replacement_choices(&t, from);
    assert_eq!(choices.len(), 3, "{choices:?}");
    // (Torbran adds 2 once to what one of them deals.)
    let mut dealt = dealt_to(&t, giant);
    dealt.sort();
    assert_eq!(dealt, [(a, 1 + 2 + 2, false), (b, 2 + 2, false)]);
    assert_eq!(t.life(P0), 20);
}

/// Phytohydra's effect may wait for what Pariah has dealt to it instead of to P0, and Mending
/// Hands prevent 4 of that first, whichever damage is looked at first. (Hardened Scales shows
/// whether what's left is one lot with the rest.) Used on the Phytohydra's own damage first, its
/// effect isn't applied to what comes (CR 614.5): that's dealt to it.
#[test]
fn a_shield_may_come_before_a_redirection_that_other_damage_waits_for() {
    cr!("616.1", "616.1f", "614.5", "614.9", "615.7");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const PARIAH: &str = "Pariah";
    const HYDRA: &str = "put that many";
    const SHIELD: &str = "Mending Hands";
    supported(&[PARIAH, "Phytohydra", "Hardened Scales", SHIELD]);
    // P0's choices for their own 5 damage and for the Phytohydra's 2, its counters, and what the
    // Piker deals it.
    let choices = [
        ([SHIELD, PARIAH], 2 + 1 + 1, 0),
        ([SHIELD, HYDRA], 2 + 1, 1),
        ([PARIAH, PARIAH], 2 + 5 + 1, 0),
        ([PARIAH, HYDRA], 2 + 1, 5),
    ];
    for player_first in [false, true] {
        for (chosen, counters, left) in choices {
            let mut t = TestGame::new(2);
            let hydra = t.battlefield(P0, "Phytohydra");
            enchant(&mut t, PARIAH, hydra);
            t.battlefield(P0, "Hardened Scales");
            let [a, b] = ["Hill Giant", "Goblin Piker"].map(|c| t.battlefield(P1, c));
            t.lands(P0, "Plains", 3);
            let shield = t.hand(P0, SHIELD);
            t.cast(P0, shield).target(P0).go();
            t.resolve();
            let mut damage = vec![(a, Entity::Object(hydra), 2), (b, Entity::Player(P0), 5)];
            if player_first {
                damage.reverse();
            }
            let from = t.asked().len();
            picks(&mut t, P0, &chosen);
            t.g.deal_damage_batch(damage, false);
            let what = format!("{player_first} {chosen:?}");
            assert_eq!(replacement_choices(&t, from).len(), 2, "{what}");
            assert_eq!(t.counters(hydra, "+1/+1"), counters, "{what}");
            let dealt = [(b, left, false)].into_iter().filter(|_| left > 0);
            assert_eq!(dealt_to(&t, hydra), dealt.collect::<Vec<_>>(), "{what}");
            assert_eq!(t.life(P0), 20, "{what}");
        }
    }
}

/// Of Palisade Giant and Ancient Adamantoise, each has damage to the other dealt to it instead.
/// What the Giant is dealt itself may still wait for what the Adamantoise would be dealt before
/// Mending Hands prevents 4 of it, whichever is looked at first. The Giant's effect, used on that
/// damage, isn't on what the Giant itself would be dealt once the Adamantoise's has moved it (CR
/// 614.5).
#[test]
fn damage_waits_for_more_though_each_could_be_dealt_the_others() {
    cr!("616.1", "616.1f", "614.5", "614.9", "615.7");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const GIANT: &str = "Palisade Giant";
    const TURTLE: &str = "Ancient Adamantoise";
    const HANDS: &str = "Mending Hands";
    supported(&[GIANT, TURTLE, HANDS]);
    for (names, giants_first) in [
        ([GIANT, TURTLE], true),
        ([GIANT, TURTLE], false),
        ([TURTLE, GIANT], true),
        ([TURTLE, GIANT], false),
    ] {
        for waits in [true, false] {
            let what = format!("{names:?} {giants_first} {waits}");
            let mut t = TestGame::new(2);
            let mut both = names.map(|n| t.battlefield(P0, n));
            if names[0] == TURTLE {
                both.reverse();
            }
            let [giant, turtle] = both;
            let [a, b] = ["Hill Giant", "Goblin Piker"].map(|c| t.battlefield(P1, c));
            t.lands(P0, "Plains", 1);
            let hands = t.hand(P0, HANDS);
            t.cast(P0, hands).target(giant).go();
            t.resolve();
            let mut damage = vec![(a, giant.into(), 3), (b, turtle.into(), 5)];
            let mut piker_first = vec![1, 0];
            if !giants_first {
                damage.reverse();
                piker_first.reverse();
            }
            let from = t.asked().len();
            // What's left of the Goblin Piker's 5 damage goes to the Giant and back, and the Hill
            // Giant's 3 with it to the Adamantoise. (If that's looked at first, P0 is asked for
            // what it's dealt, too, which effect comes first.)
            let mut chosen = if waits {
                t.answer(P0, DecisionKind::Order, Answer::Indices(piker_first));
                vec![GIANT, HANDS]
            } else {
                vec![HANDS, HANDS]
            };
            if names[0] == TURTLE {
                chosen.insert(0, GIANT);
            }
            picks(&mut t, P0, &chosen);
            let to_turtle = if waits {
                vec![(a, 3, false), (b, 5 - 4, false)]
            } else {
                vec![(b, 5 - (4 - 3), false)]
            };
            t.g.deal_damage_batch(damage, false);
            let choices = replacement_choices(&t, from);
            assert_eq!(choices.len(), chosen.len(), "{what}: {choices:?}");
            assert_eq!(dealt_to(&t, giant), [], "{what}");
            let mut dealt = dealt_to(&t, turtle);
            dealt.sort();
            assert_eq!(dealt, to_turtle, "{what}");
        }
    }
}

/// An effect chosen to come after one that has damage dealt to a player instead is applied to all
/// of that player's damage at once: Chant of Vitu-Ghazi isn't offered for what P0 is dealt until
/// Treacherous Link's effect, put before it, has brought the rest, whichever damage is looked at
/// first.
#[test]
fn an_effect_put_after_a_redirection_waits_for_the_damage_it_brings() {
    cr!("616.1", "616.1f", "614.9", "615.1a");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const LINK: &str = "Treacherous Link";
    const CHANT: &str = "Chant of Vitu-Ghazi";
    const SANCTUARY: &str = "Crumbling Sanctuary";
    supported(&[LINK, CHANT, SANCTUARY]);
    // P0's choices, how many options each has, the life P0 gains and the cards exiled. 3 damage is
    // dealt to P0's Typhoid Rats, which Treacherous Link enchants, and 2 to P0.
    let cases = [
        (vec![CHANT, CHANT], vec![2, 2], 5, 0),
        (vec![CHANT, SANCTUARY], vec![2, 2], 3, 2),
        // (Used on P0's own damage before the rest comes, the Sanctuary isn't on that: CR 614.5.)
        (vec![LINK, SANCTUARY], vec![2, 2], 3, 2),
        (vec![LINK, LINK, CHANT], vec![2, 2, 2], 5, 0),
        (vec![LINK, LINK, SANCTUARY], vec![2, 2, 2], 0, 5),
    ];
    for player_first in [false, true] {
        for (chosen, options, gained, exiled) in &cases {
            let mut t = TestGame::new(2);
            let rats = t.battlefield(P0, "Typhoid Rats");
            t.battlefield(P0, SANCTUARY);
            enchant(&mut t, LINK, rats);
            t.set_step(P1, Step::PrecombatMain);
            t.lands(P0, "Plains", 8);
            let chant = t.hand(P0, CHANT);
            t.g.turn.priority = Some(P0);
            t.cast(P0, chant).go();
            t.resolve_all();
            for _ in 0..6 {
                t.library_top(P0, "Forest");
            }
            let library = t.g.player(P0).library.len();
            let [a, b] = ["Hill Giant", "Goblin Piker"].map(|c| t.battlefield(P1, c));
            let mut damage = vec![(a, Entity::Object(rats), 3), (b, Entity::Player(P0), 2)];
            if player_first {
                damage.reverse();
            }
            let from = t.asked().len();
            picks(&mut t, P0, chosen);
            t.g.deal_damage_batch(damage, false);
            let what = format!("{player_first} {chosen:?}");
            let choices = replacement_choices(&t, from);
            let offered: Vec<usize> = choices.iter().map(|(_, o)| o.len()).collect();
            assert_eq!(offered, *options, "{what}: {choices:?}");
            assert_eq!(t.life(P0), 20 + gained, "{what}");
            assert_eq!(library - t.g.player(P0).library.len(), *exiled, "{what}");
            assert_eq!(dealt_to(&t, rats), [], "{what}");
        }
    }
}

/// Harm's Way has 2 of a creature's 5 damage to P0 dealt to a Memnite of P0's instead. All of it is
/// still dealt at once, so P0 chooses which of two Ancient Adamantoises is dealt it once.
#[test]
fn one_sources_damage_that_a_shield_divides_is_still_dealt_at_once() {
    cr!("616.1", "616.1f", "614.9");
    ruling!(
        "Ancient Adamantoise",
        "You can't divide damage dealt by a single source between them."
    );
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const WAY: &str = "Harm's Way";
    supported(&[WAY, "Ancient Adamantoise"]);
    for chosen in [0, 1] {
        let mut t = TestGame::new(2);
        let turtles = [(); 2].map(|_| t.battlefield(P0, "Ancient Adamantoise"));
        let memnite = t.battlefield(P0, "Memnite");
        let giant = t.battlefield(P1, "Hill Giant");
        t.lands(P0, "Plains", 1);
        let way = t.hand(P0, WAY);
        t.answer_choose(P0, &[giant.into()]);
        t.cast(P0, way).target(memnite).go();
        t.resolve();
        let from = t.asked().len();
        picks(
            &mut t,
            P0,
            &[WAY, &*format!("object {}", turtles[chosen].0)],
        );
        t.g.deal_damage_batch(vec![(giant, Entity::Player(P0), 5)], false);
        let choices = replacement_choices(&t, from);
        assert_eq!(choices.len(), 2, "{choices:?}");
        // (The other's effect is applied to all of it then.)
        assert_eq!(dealt_to(&t, turtles[chosen]), []);
        assert_eq!(dealt_to(&t, turtles[1 - chosen]), [(giant, 5, false)]);
        assert_eq!(dealt_to(&t, memnite), []);
        assert_eq!(t.life(P0), 20);
    }
}

/// Harm's Way targeting the player it protects has 2 damage dealt to them instead of to them: what
/// the creature deals them is still one event, which Torbran adds 2 to once.
#[test]
fn damage_dealt_to_the_same_player_instead_isnt_another_event() {
    cr!("614.5", "614.9", "616.1f");
    interp!("one-source-one-recipient-at-once-is-one-damage-event");
    const WAY: &str = "Harm's Way";
    const TORBRAN: &str = "Torbran, Thane of Red Fell";
    supported(&[WAY, TORBRAN]);
    for first in [WAY, TORBRAN] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, TORBRAN);
        let piker = t.battlefield(P1, "Goblin Piker");
        t.lands(P0, "Plains", 1);
        let way = t.hand(P0, WAY);
        t.answer_choose(P0, &[piker.into()]);
        t.cast(P0, way).target(P0).go();
        t.resolve();
        let from = t.asked().len();
        picks(&mut t, P0, &[first]);
        t.g.deal_damage_batch(vec![(piker, Entity::Player(P0), 5)], false);
        let choices = replacement_choices(&t, from);
        assert_eq!(choices.len(), 1, "{first}: {choices:?}");
        assert_eq!(dealt_to(&t, P0), [(piker, 5 + 2, false)], "{first}");
        assert_eq!(t.life(P0), 20 - 5 - 2, "{first}");
    }
}

/// Of two Palisade Giants, one is dealt damage by the creature that also damages P0. With the
/// other Giant's effect first, all of it ends on the one: its own effect has had what the other is
/// dealt then dealt to it. With its own effect first, all of it ends on the other: its effect had
/// its one opportunity to affect the damage dealt at that time (CR 614.5), so what it's dealt
/// itself doesn't come back to it. Either way it isn't divided.
#[test]
fn two_redirections_to_each_other_are_put_in_one_order() {
    cr!("616.1", "616.1f", "614.5", "614.9");
    ruling!(
        "Palisade Giant",
        "you choose which redirection effect to apply"
    );
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    supported(&["Palisade Giant"]);
    for player_first in [false, true] {
        for (chosen, other_is_dealt, is_dealt) in [(0, 0, 7), (1, 7, 0)] {
            let mut t = TestGame::new(2);
            let giants = [(); 2].map(|_| t.battlefield(P0, "Palisade Giant"));
            let a = t.battlefield(P1, "Hill Giant");
            let mut damage = vec![
                (a, Entity::Object(giants[1]), 4),
                (a, Entity::Player(P0), 3),
            ];
            if player_first {
                damage.reverse();
            }
            let from = t.asked().len();
            picks(&mut t, P0, &[&*format!("object {}", giants[chosen].0)]);
            t.g.deal_damage_batch(damage, false);
            let what = format!("{player_first} {chosen}");
            let choices = replacement_choices(&t, from);
            assert_eq!(choices.len(), 1, "{what}: {choices:?}");
            assert_eq!(
                giants.map(|g| t.obj(g).damage),
                [other_is_dealt, is_dealt],
                "{what}"
            );
            assert_eq!(t.life(P0), 20, "{what}");
        }
    }
}

/// Palisade Giant's effect, chosen to come after Protector of the Crown's, is applied once to all
/// of the damage: to what the Protector is dealt instead of P0, and to what a creature of P0's is
/// dealt itself, whichever P0 is asked about first. All of one source's damage then ends on one of
/// the Giant and an Ancient Adamantoise, whose effects are on each other's: the one whose effect P0
/// has come first had its opportunity, and it's dealt to the other.
#[test]
fn a_redirection_of_several_recipients_damage_waits_for_those_before_it() {
    cr!("616.1", "616.1f", "614.5", "614.9");
    ruling!(
        "Ancient Adamantoise",
        "You can't divide damage dealt by a single source between them."
    );
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const PROTECTOR: &str = "Protector of the Crown";
    const GIANT: &str = "Palisade Giant";
    const TURTLE: &str = "Ancient Adamantoise";
    supported(&[PROTECTOR, GIANT, TURTLE]);
    for (creature, second) in [
        ("Memnite", GIANT),
        ("Memnite", TURTLE),
        (TURTLE, GIANT),
        (TURTLE, TURTLE),
        (GIANT, GIANT),
        (GIANT, TURTLE),
    ] {
        for player_first in [false, true] {
            let mut t = TestGame::new(2);
            let memnite = t.battlefield(P0, "Memnite");
            let [protector, giant, turtle] =
                [PROTECTOR, GIANT, TURTLE].map(|n| t.battlefield(P0, n));
            let a = t.battlefield(P1, "Hill Giant");
            let other = match creature {
                GIANT => giant,
                TURTLE => turtle,
                _ => memnite,
            };
            let mut damage = vec![(a, Entity::Object(other), 4), (a, Entity::Player(P0), 3)];
            // (Of the Memnite and P0, the one given first is asked about first.)
            let mut chosen = vec![PROTECTOR, second];
            if player_first {
                damage.reverse();
            } else if creature == "Memnite" {
                chosen.reverse();
            }
            let from = t.asked().len();
            picks(&mut t, P0, &chosen);
            t.g.deal_damage_batch(damage, false);
            let what = format!("{creature} {second} {player_first}");
            let choices = replacement_choices(&t, from);
            assert_eq!(choices.len(), 2, "{what}: {choices:?}");
            let (all, none) = match second {
                GIANT => (turtle, giant),
                _ => (giant, turtle),
            };
            assert_eq!(dealt_to(&t, all), [(a, 4 + 3, false)], "{what}");
            for id in [none, protector, memnite] {
                assert_eq!(dealt_to(&t, id), [], "{what}");
            }
            assert_eq!(t.life(P0), 20, "{what}");
        }
    }
}

/// So no effect on what the Giant is dealt comes in between: with Treacherous Link on it, all of the
/// damage dealt to it at once is dealt to P0 instead, and if the Giant's effect came first, to the
/// Protector instead of P0.
#[test]
fn an_effect_on_what_a_redirection_brings_from_several_recipients_is_for_all_of_it() {
    cr!("616.1", "616.1f", "614.5", "614.9");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const PROTECTOR: &str = "Protector of the Crown";
    const GIANT: &str = "Palisade Giant";
    const LINK: &str = "Treacherous Link";
    supported(&[PROTECTOR, GIANT, LINK]);
    for first in [PROTECTOR, GIANT] {
        for player_first in [false, true] {
            let mut t = TestGame::new(2);
            let [memnite, protector, giant] =
                ["Memnite", PROTECTOR, GIANT].map(|n| t.battlefield(P0, n));
            enchant(&mut t, LINK, giant);
            let a = t.battlefield(P1, "Hill Giant");
            let mut damage = vec![(a, Entity::Object(memnite), 4), (a, Entity::Player(P0), 3)];
            if player_first {
                damage.reverse();
            }
            let from = t.asked().len();
            picks(&mut t, P0, &[first]);
            t.g.deal_damage_batch(damage, false);
            let what = format!("{first} {player_first}");
            let choices = replacement_choices(&t, from);
            assert_eq!(choices.len(), 1, "{what}: {choices:?}");
            let amounts =
                |to: Entity| -> Vec<u32> { dealt_to(&t, to).iter().map(|d| d.1).collect() };
            let dealt = [Entity::Player(P0), protector.into()].map(amounts);
            let all = match first {
                PROTECTOR => [vec![4 + 3], vec![]],
                _ => [vec![], vec![4 + 3]],
            };
            assert_eq!(dealt, all, "{what}");
            assert_eq!(dealt_to(&t, giant), [], "{what}");
            assert_eq!(dealt_to(&t, memnite), [], "{what}");
        }
    }
}

/// While Palisade Giant's effect waits so for what Protector of the Crown is dealt, P0 may have it
/// come before Furnace of Rath's on what the Memnite is dealt, and isn't asked about that again.
#[test]
fn an_effect_chosen_to_come_first_while_it_waits_isnt_asked_about_again() {
    cr!("616.1", "616.1f", "614.9");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const PROTECTOR: &str = "Protector of the Crown";
    const GIANT: &str = "Palisade Giant";
    const FURNACE: &str = "Furnace of Rath";
    supported(&[PROTECTOR, GIANT, FURNACE]);
    for second in [GIANT, FURNACE] {
        let mut t = TestGame::new(2);
        let memnite = t.battlefield(P0, "Memnite");
        let [protector, giant] = [PROTECTOR, GIANT].map(|n| t.battlefield(P0, n));
        t.battlefield(P1, FURNACE);
        let a = t.battlefield(P1, "Hill Giant");
        let from = t.asked().len();
        picks(&mut t, P0, &[PROTECTOR, second, GIANT]);
        let damage = vec![(a, Entity::Player(P0), 3), (a, Entity::Object(memnite), 4)];
        t.g.deal_damage_batch(damage, false);
        let choices = replacement_choices(&t, from);
        assert_eq!(choices.len(), 3, "{second}: {choices:?}");
        let dealt: u32 = dealt_to(&t, giant).iter().map(|d| d.1).sum();
        assert_eq!(dealt, 2 * (3 + 4), "{second}");
        assert_eq!(dealt_to(&t, protector), [], "{second}");
        assert_eq!(dealt_to(&t, memnite), [], "{second}");
        assert_eq!(t.life(P0), 20, "{second}");
    }
}

/// Crumbling Sanctuary's effect is on the damage to each player, who chooses for theirs, the active
/// player first. P1's use of it for the 2 damage P1 is dealt isn't P0's: P0 still has their one
/// opportunity to have it affect the 3 damage Treacherous Link has dealt to P0 instead of their
/// creature. P0's own use is, for what comes to P0 only as P1 chooses after them: P1's Harm's Way
/// has 2 of the damage to P1 dealt to P0 instead. And what comes to P0 too late for P0's use isn't
/// too late for P1's, if P0's Captain's Maneuver has it dealt to P1 instead.
#[test]
fn an_effect_one_player_used_still_has_its_opportunity_for_another() {
    cr!("101.4", "614.5", "614.9", "616.1", "616.1f");
    ruling!("Crumbling Sanctuary", "The ability affects all players.");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const SANCTUARY: &str = "Crumbling Sanctuary";
    const LINK: &str = "Treacherous Link";
    const WAY: &str = "Harm's Way";
    const MANEUVER: &str = "Captain's Maneuver";
    supported(&[SANCTUARY, LINK, WAY, MANEUVER]);
    let game = |active: PlayerId| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, SANCTUARY);
        t.set_step(active, Step::PrecombatMain);
        let giant = t.battlefield(P1, "Hill Giant");
        (t, giant)
    };
    // How many cards each player exiles from their library for the damage, and how much life they
    // lose to it.
    let dealt = |t: &mut TestGame, damage: Vec<(ObjectId, Entity, u32)>| {
        let library = |t: &TestGame, p| t.g.player(p).library.len();
        let before = [P0, P1].map(|p| library(t, p));
        t.g.deal_damage_batch(damage, false);
        [P0, P1].map(|p| (before[p.idx()] - library(t, p), 20 - t.life(p)))
    };
    for active in [P0, P1] {
        let (mut t, giant) = game(active);
        let bears = t.battlefield(P0, "Grizzly Bears");
        enchant(&mut t, LINK, bears);
        let damage = vec![(giant, P1.into(), 2), (giant, bears.into(), 3)];
        let each = dealt(&mut t, damage);
        assert_eq!(each, [(3, 0), (2, 0)], "{active} is active");
    }
    for (active, of_p0) in [(P0, (1, 2)), (P1, (1 + 2, 0))] {
        let (mut t, giant) = game(active);
        t.lands(P1, "Plains", 1);
        let way = t.hand(P1, WAY);
        t.answer_choose(P1, &[giant.into()]);
        t.g.turn.priority = Some(P1);
        t.cast(P1, way).target(P0).go();
        t.resolve();
        picks(&mut t, P1, &[WAY]);
        let damage = vec![(giant, P0.into(), 1), (giant, P1.into(), 3)];
        let each = dealt(&mut t, damage);
        assert_eq!(each, [of_p0, (1, 0)], "{active} is active");
    }
    let (mut t, giant) = game(P0);
    let bears = t.battlefield(P0, "Grizzly Bears");
    enchant(&mut t, LINK, bears);
    t.lands(P0, "Plains", 2);
    t.lands(P0, "Mountain", 2);
    let maneuver = t.hand(P0, MANEUVER);
    t.cast(P0, maneuver).x(2).target(P0).target(P1).go();
    t.resolve();
    picks(&mut t, P0, &[SANCTUARY]);
    let damage = vec![(giant, P0.into(), 1), (giant, bears.into(), 2)];
    let each = dealt(&mut t, damage);
    assert_eq!(each, [(1, 0), (2, 0)]);
}

/// An effect on what one source would deal ("If ... would deal damage to you", Harsh Judgment) is
/// for each such event on its own: used on what an Earthquake would deal P0, it's applied to what
/// Treacherous Link has the Earthquake deal P0 instead of their creature, too, whichever of the two
/// effects comes first.
#[test]
fn an_effect_on_one_sources_damage_is_for_what_a_redirection_brings_too() {
    cr!("614.5", "614.9", "616.1", "616.1f");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const JUDGMENT: &str = "Harsh Judgment";
    const LINK: &str = "Treacherous Link";
    supported(&[JUDGMENT, LINK, "Earthquake"]);
    for first in [JUDGMENT, LINK] {
        let mut t = TestGame::new(2);
        // (Red.)
        t.answer(P0, DecisionKind::Option, Answer::Index(3));
        t.enter(P0, JUDGMENT);
        t.resolve_all();
        let giant = t.battlefield(P0, "Hill Giant");
        enchant(&mut t, LINK, giant);
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Mountain", 3);
        let quake = t.hand(P1, "Earthquake");
        t.cast(P1, quake).x(2).go();
        let from = t.asked().len();
        picks(&mut t, P0, &[first]);
        t.resolve();
        let choices = replacement_choices(&t, from);
        assert_eq!(choices.len(), 1, "{first}: {choices:?}");
        // P1 is dealt 2 itself, and what P0 and the Hill Giant would be dealt.
        assert_eq!((t.life(P0), t.life(P1)), (20, 20 - 2 - 2 - 2), "{first}");
        assert_eq!(dealt_to(&t, giant), [], "{first}");
    }
}

/// Blood of the Martyr's effect is on the damage to each creature. Used on what Warrior en-Kor is
/// dealt itself, it isn't applied to what Nomads en-Kor's ability then has dealt to the Warrior
/// (CR 614.5); but once the Warrior's ability has that dealt to the Grizzly Bears, it's applied to
/// what the Bears would be dealt.
#[test]
fn an_effect_used_on_one_creatures_damage_has_its_opportunity_for_anothers() {
    cr!("614.5", "614.9", "616.1", "616.1f");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const BLOOD: &str = "Blood of the Martyr";
    const NOMADS: &str = "Nomads en-Kor";
    const WARRIOR: &str = "Warrior en-Kor";
    supported(&[BLOOD, NOMADS, WARRIOR]);
    let mut t = TestGame::new(2);
    let [nomads, warrior, bears] = [NOMADS, WARRIOR, "Grizzly Bears"].map(|c| t.battlefield(P0, c));
    for (from, to) in [(nomads, warrior), (warrior, bears)] {
        t.activate(P0, from, 0, &[to.into()]).unwrap();
        t.resolve();
    }
    t.lands(P0, "Plains", 3);
    let blood = t.hand(P0, BLOOD);
    t.cast(P0, blood).go();
    t.resolve();
    let [a, b] = ["Hill Giant", "Goblin Piker"].map(|c| t.battlefield(P1, c));
    picks(&mut t, P0, &[NOMADS, BLOOD]);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    let damage = vec![(a, nomads.into(), 1), (b, warrior.into(), 1)];
    t.g.deal_damage_batch(damage, false);
    let mut dealt = dealt_to(&t, P0);
    dealt.sort();
    assert_eq!(dealt, [(a, 1, false), (b, 1, false)]);
    for creature in [nomads, warrior, bears] {
        assert_eq!(dealt_to(&t, creature), []);
    }
}

/// Harm's Way has the next 2 damage a source would deal P0 and their permanents dealt to another
/// target: 1 of what a Hill Giant would deal the Memnite and 1 of what it would deal the Grizzly
/// Bears, also if Treacherous Link has that dealt to P0 first. But used by P0, who chooses first, on
/// 1 damage to P0, it isn't applied to what the opponent's Pariah then has dealt to the Memnite, though
/// it's for 1 more (CR 614.5); it is if the opponent chooses first.
#[test]
fn a_redirection_of_the_next_damage_waits_for_what_was_chosen_to_come_before_it() {
    cr!("101.4", "614.5", "614.9", "616.1", "616.1f");
    ruling!("Harm's Way", "will redirect just 2 of that damage");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    const WAY: &str = "Harm's Way";
    const LINK: &str = "Treacherous Link";
    const PARIAH: &str = "Pariah";
    supported(&[WAY, LINK, PARIAH]);
    // P0's Memnite, and P1's Hill Giant, whose next 2 damage is dealt to P1's Wall of Stone.
    let game = |active: PlayerId| {
        let mut t = TestGame::new(2);
        let memnite = t.battlefield(P0, "Memnite");
        let [giant, wall] = ["Hill Giant", "Wall of Stone"].map(|c| t.battlefield(P1, c));
        t.set_step(active, Step::PrecombatMain);
        t.lands(P0, "Plains", 1);
        let way = t.hand(P0, WAY);
        t.answer_choose(P0, &[giant.into()]);
        t.g.turn.priority = Some(P0);
        t.cast(P0, way).target(wall).go();
        t.resolve();
        (t, memnite, giant, wall)
    };
    for first in [LINK, WAY] {
        for memnite_first in [false, true] {
            let (mut t, memnite, giant, wall) = game(P0);
            let bears = t.battlefield(P0, "Grizzly Bears");
            enchant(&mut t, LINK, bears);
            let mut damage = vec![(giant, bears.into(), 1), (giant, memnite.into(), 1)];
            if memnite_first {
                damage.reverse();
            }
            picks(&mut t, P0, &[first]);
            t.g.deal_damage_batch(damage, false);
            let what = format!("{first} {memnite_first}");
            assert_eq!(t.obj(wall).damage, 2, "{what}");
            assert_eq!(t.life(P0), 20, "{what}");
            assert_eq!([memnite, bears].map(|c| t.obj(c).damage), [0, 0], "{what}");
        }
    }
    for (active, to_memnite, to_wall) in [(P0, 1, 1), (P1, 0, 2)] {
        let (mut t, memnite, giant, wall) = game(active);
        let pariah = t.battlefield(P1, PARIAH);
        assert!(t.g.attach(pariah, Entity::Object(memnite)));
        t.settle();
        let damage = vec![(giant, P0.into(), 1), (giant, P1.into(), 1)];
        t.g.deal_damage_batch(damage, false);
        let dealt = [memnite, wall].map(|c| t.obj(c).damage);
        assert_eq!(dealt, [to_memnite, to_wall], "{active} is active");
        assert_eq!([P0, P1].map(|p| t.life(p)), [20, 20], "{active} is active");
    }
}

/// The effects on damage an ability has: its own, if it's a static ability, and those that are
/// created as it, or the spell it's an ability of, resolves (`true`).
fn effects_on_damage(a: &Ability) -> Vec<(ReplacementDef, bool)> {
    fn on_damage(e: &ReplacementEvent) -> bool {
        match e {
            ReplacementEvent::Damage { .. } | ReplacementEvent::NoncombatDamage { .. } => true,
            ReplacementEvent::Where { event, .. } => on_damage(event),
            _ => false,
        }
    }
    fn within(v: &serde_json::Value, out: &mut Vec<(ReplacementDef, bool)>) {
        use serde_json::Value::{Array, Object};
        match v {
            Object(m) => {
                if m.contains_key("self_replacement") && m.contains_key("action") {
                    let d = serde_json::from_value(v.clone()).expect("a replacement effect");
                    out.push((d, true));
                }
                m.values().for_each(|x| within(x, out));
            }
            Array(xs) => xs.iter().for_each(|x| within(x, out)),
            _ => {}
        }
    }
    let mut effects = Vec::new();
    match &a.kind {
        AbilityKind::Static(s) => {
            if let StaticEffect::Replacement(d) = &s.effect {
                effects.push((d.clone(), false));
            }
        }
        _ => within(&serde_json::to_value(a).unwrap(), &mut effects),
    }
    effects.retain(|(d, _)| on_damage(&d.event));
    effects
}

/// Every card's wording decides: effects that say what happens to damage that "would be dealt"
/// apply once to all of it, those about a source that "would deal" damage to each source's.
#[test]
fn the_wording_decides_whether_an_effect_applies_once_or_for_each_source() {
    cr!("614.1a", "615.1a", "616.1");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    // Static abilities' effects about what a source would deal; those about damage that would be
    // dealt; and the latter of spells and abilities that resolve.
    let mut checked = [0, 0, 0];
    let mut wrong = Vec::new();
    for sc in mtg_data::cards().iter().filter(|c| c.is_playable_card()) {
        let texts = sc.oracle_text.iter().chain(
            sc.card_faces
                .iter()
                .flatten()
                .filter_map(|f| f.oracle_text.as_ref()),
        );
        if !texts
            .into_iter()
            .any(|x| x.contains("would be dealt") || x.contains("would deal"))
        {
            continue;
        }
        let c = CardDef::from_scryfall(sc);
        for a in c.faces.iter().flat_map(|f| &f.chars.abilities) {
            let text = a.text.to_lowercase();
            let passive = text.contains("would be dealt");
            if passive == text.contains("would deal") {
                continue;
            }
            for (d, resolved) in effects_on_damage(a) {
                let changes_all = matches!(
                    d.action,
                    ReplacementAction::Redirect(_)
                        | ReplacementAction::Instead(_)
                        | ReplacementAction::Prevent
                        | ReplacementAction::PreventAndThen(None, _)
                );
                // (A resolved effect about what a source would deal is about one source: "the
                // next time a source of your choice would deal damage to you this turn". So is
                // "prevent all damage this creature would deal", and one spell deals damage at a
                // time.)
                let one_source = !passive
                    && (resolved
                        || text.contains("prevent all")
                        || text.contains("if a spell would deal"));
                if !changes_all || one_source {
                    continue;
                }
                checked[usize::from(passive) + usize::from(resolved)] += 1;
                if (extent(&d, resolved) != Extent::OneSource) != passive {
                    wrong.push(format!("{}: {}", c.name, a.text));
                }
            }
        }
    }
    assert!(
        checked[0] > 5 && checked[1] > 50 && checked[2] > 100,
        "{checked:?}"
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}
