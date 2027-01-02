//! CR 615.5: what a prevention effect does besides preventing damage takes place right after the
//! damage would have been dealt. Several such effects are applied to damage dealt at the same time
//! to a player and their permanents: those applied to the same damage go on in the order that
//! player applied them in (CR 616.1), and which of the others does first is that player's choice,
//! not a matter of the order in which the damage happens to be given. See register `rider-order`.

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Answers each question among effects with the option that contains the next of `wanted`.
struct Picks {
    inner: Box<dyn Agent>,
    wanted: Vec<&'static str>,
}

impl Agent for Picks {
    fn decide(&mut self, g: &game::Game, p: PlayerId, d: &Decision) -> Answer {
        let scripted = self.inner.decide(g, p, d);
        let (Decision::ChooseReplacement { options } | Decision::ChooseOption { options, .. }) = d
        else {
            return scripted;
        };
        assert!(!self.wanted.is_empty(), "one more question: {options:?}");
        let wanted = self.wanted.remove(0);
        let at = options.iter().position(|o| o.contains(wanted));
        Answer::Index(at.unwrap_or_else(|| panic!("no {wanted:?} among {options:?}")))
    }

    fn only_choice(&mut self, g: &game::Game, p: PlayerId, d: &Decision) {
        self.inner.only_choice(g, p, d);
    }
}

fn picks(t: &mut TestGame, p: PlayerId, wanted: &[&'static str]) {
    let mut agents = t.g.agents.0.lock().unwrap();
    let inner = std::mem::replace(&mut agents[p.idx()], Box::new(decision::PassiveAgent));
    let wanted = wanted.to_vec();
    agents[p.idx()] = Box::new(Picks { inner, wanted });
}

/// The questions which of several effects does the rest of what it says first.
fn asked_for_the_order(t: &TestGame) -> usize {
    let asked = t.asked();
    let order = |(_, d): &&(PlayerId, Decision)| matches!(d, Decision::ChooseOption { .. });
    asked.iter().filter(order).count()
}

#[test]
fn a_player_chooses_which_of_their_effects_does_the_rest_first() {
    cr!("615.5", "616.1", "122.1c");
    interp!("rider-order");
    supported("Channel Harm");
    // P1's Hill Giant would deal 1 damage to P0 and 1 to P0's Grizzly Bears, which have a shield
    // counter, at the same time. P0's Channel Harm ("Prevent all damage that would be dealt to you
    // and permanents you control this turn by sources you don't control. If damage is prevented
    // this way, you may have Channel Harm deal that much damage to target creature.", the Bears)
    // prevents the first; for the other, P0 chooses the shield counter's effect. The counter is
    // removed and Channel Harm deals 1 damage to the Bears, in the order P0 chooses: the counter
    // prevents that damage if it's still there.
    for given in [[0, 1], [1, 0]] {
        for (first, damage) in [("Shield counter", 1), ("Channel Harm", 0)] {
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            t.g.add_counters(Entity::Object(bears), "shield", 1, None);
            t.lands(P0, "Plains", 6);
            cast_resolve(&mut t, P0, "Channel Harm", &[Entity::Object(bears)]);
            picks(&mut t, P0, &["Shield counter", first]);
            t.answer_yes(P0, true);
            let events = [
                (giant, Entity::Player(P0), 1),
                (giant, Entity::Object(bears), 1),
            ];
            t.g.deal_damage_batch(given.map(|i| events[i]).to_vec(), false);
            let about = format!("{first} first, the damage given as {given:?}");
            assert_eq!(asked_for_the_order(&t), 1, "{about}");
            assert_eq!(t.life(P0), 20, "{about}");
            assert_eq!(t.g.obj(bears).damage, damage, "{about}");
            assert_eq!(t.counters(bears, "shield"), 0, "{about}");
        }
    }
}

#[test]
fn effects_applied_to_the_same_damage_go_on_in_the_order_they_were_applied() {
    cr!("615.5", "616.1");
    interp!("rider-order");
    ruling!(
        "Vengeful Archon",
        "If multiple effects modify how damage will be dealt, the player who would be dealt damage chooses the order to apply the effects."
    );
    supported("Vengeful Archon");
    // P0 has activated Vengeful Archon's ability ("{X}: Prevent the next X damage that would be
    // dealt to you this turn. If damage is prevented this way, this creature deals that much
    // damage to target player or planeswalker.") with X = 1, and cast Channel Harm on P1's Hill
    // Giant. That would deal 2 damage to P0 and 1 to P0's Bears. P0 applies the Archon's effect
    // to the 2 damage first and Channel Harm to the rest of it, so the Archon deals its 1 damage
    // to P1 before Channel Harm deals 1 + 1 to the Giant: P0 has nothing to choose any more.
    for given in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        let archon = t.battlefield(P0, "Vengeful Archon");
        t.lands(P0, "Plains", 7);
        cast_resolve(&mut t, P0, "Channel Harm", &[Entity::Object(giant)]);
        t.g.turn.priority = Some(P0);
        t.answer(P0, DecisionKind::X, Answer::Number(1));
        let activated = t.activate(P0, archon, 0, &[Entity::Player(P1)]);
        activated.expect("the Archon's ability");
        t.resolve_all();
        picks(&mut t, P0, &["Vengeful Archon"]);
        t.answer_yes(P0, true);
        let before = t.g.turn_events.len() + t.g.events.len();
        let events = [
            (giant, Entity::Player(P0), 2),
            (giant, Entity::Object(bears), 1),
        ];
        t.g.deal_damage_batch(given.map(|i| events[i]).to_vec(), false);
        let about = format!("the damage given as {given:?}");
        assert_eq!(asked_for_the_order(&t), 0, "{about}");
        let events = t.g.turn_events.iter().chain(t.g.events.iter());
        let dealt: Vec<(Entity, u32)> = (events.skip(before))
            .filter_map(|e| match e {
                Event::Damage { target, amount, .. } => Some((*target, *amount)),
                _ => None,
            })
            .collect();
        let wanted = [(Entity::Player(P1), 1), (Entity::Object(giant), 2)];
        assert_eq!(dealt, wanted, "{about}");
        assert_eq!((t.life(P0), t.life(P1)), (20, 19), "{about}");
    }
}

#[test]
fn nobody_is_asked_if_none_of_the_effects_deals_damage() {
    cr!("615.5");
    interp!("rider-order");
    supported("Phantom Nomad");
    // Two Phantom Nomads ("If damage would be dealt to this creature, prevent that damage. Remove
    // a +1/+1 counter from this creature."): the order in which each loses its counter makes no
    // difference.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let nomads = [0, 1].map(|_| t.enter(P0, "Phantom Nomad"));
    let giant = t.battlefield(P1, "Hill Giant");
    t.settle();
    let damage = nomads.map(|n| (giant, Entity::Object(n), 3));
    t.g.deal_damage_batch(damage.to_vec(), false);
    assert_eq!(asked_for_the_order(&t), 0);
    for n in nomads {
        assert_eq!((t.counters(n, "+1/+1"), t.g.obj(n).damage), (1, 0));
    }
}
