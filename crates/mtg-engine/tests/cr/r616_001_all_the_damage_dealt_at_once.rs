//! Effects that wait for damage being dealt ("If damage would be dealt to you, ... instead",
//! "All damage that would be dealt to you is dealt to ... instead") apply once to all the damage
//! dealt at the same time (CR 615.10, 616.1): the affected player makes one choice among several
//! of them, and what happens instead happens once, for the total. Effects about what a source
//! would deal ("If a source would deal damage to ...") apply to each source's damage on its own.
//! See register `effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it`.

use mtg_engine::ability::*;
use mtg_engine::card::CardDef;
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

/// `p`'s next choices among replacement effects: the options containing these, one after the
/// other (the default once they run out).
fn picks(t: &mut TestGame, p: PlayerId, options: &[&'static str]) {
    struct Picks {
        inner: Box<dyn Agent>,
        options: Vec<&'static str>,
    }
    impl Agent for Picks {
        fn decide(&mut self, g: &game::Game, p: PlayerId, d: &Decision) -> Answer {
            let scripted = self.inner.decide(g, p, d);
            let Decision::ChooseReplacement { options } = d else {
                return scripted;
            };
            if self.options.is_empty() {
                return scripted;
            }
            let wanted = self.options.remove(0);
            let at = options.iter().position(|o| o.contains(wanted));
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
        options: options.to_vec(),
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

/// Every card's wording decides: effects that say what happens to damage that "would be dealt"
/// apply once to all of it, those about a source that "would deal" damage to each source's.
#[test]
fn the_wording_decides_whether_an_effect_applies_once_or_for_each_source() {
    cr!("614.1a", "615.1a", "616.1");
    interp!("effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it");
    let mut checked = [0, 0];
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
            let AbilityKind::Static(s) = &a.kind else {
                continue;
            };
            let StaticEffect::Replacement(d) = &s.effect else {
                continue;
            };
            let on_damage = matches!(
                d.event,
                ReplacementEvent::Damage { .. } | ReplacementEvent::NoncombatDamage { .. }
            );
            let changes_all = matches!(
                d.action,
                ReplacementAction::Redirect(_)
                    | ReplacementAction::Instead(_)
                    | ReplacementAction::Prevent
                    | ReplacementAction::PreventAndThen(None, _)
            );
            let text = a.text.to_lowercase();
            let passive = text.contains("would be dealt");
            let active = text.contains("would deal");
            if !on_damage || !changes_all || passive == active {
                continue;
            }
            // (Preventing all damage and nothing else, it's the same either way.)
            if active && matches!(d.action, ReplacementAction::Prevent) {
                continue;
            }
            checked[usize::from(passive)] += 1;
            if mtg_engine::damage_together::applies_once_for_all(d) != passive {
                wrong.push(format!("{}: {}", c.name, a.text));
            }
        }
    }
    assert!(checked[0] > 5 && checked[1] > 50, "{checked:?}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
