//! CR 713.8c, 731.3c: "If it's a Spirit, put a +1/+1 counter on it.": what an instruction does
//! with each of the cards that a melded or merged permanent became (register
//! `an-if-about-the-cards-of-one-permanent-is-asked-of-each`). Few cards say such a thing, so
//! most of these spells are made up. (More in `r731_every_card_an_effect_finds.rs`.)

use crate::merged_permanents_second_look::{main_phase, merged};
use crate::r105_util::card_from_text;
use crate::r614_audit_common::{cast_resolve, obj, plus_counters, supported};
use crate::r730_merging::mutate_with;
use mtg_engine::ability::{
    vars, AbilityKind, Condition, Destination, Effect, Filter, PlayerRef, Sel, Value, ZoneKind,
};
use mtg_engine::card::card;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

const ABUELO: &str = "Abuelo, Ancestral Echo";
const OCTOPUS: &str = "Sea-Dasher Octopus";
const BEARS: &str = "Grizzly Bears";

fn it() -> Sel {
    Sel::Var(vars::IT)
}

fn a_counter() -> Effect {
    Effect::AddCounters {
        what: it(),
        kind: types::counters::PLUS1.into(),
        n: Value::Const(1),
    }
}

fn when(cond: Condition, then: Effect, otherwise: Effect) -> Effect {
    Effect::If {
        cond,
        then: Box::new(then),
        otherwise: Box::new(otherwise),
    }
}

fn its(f: Filter) -> Condition {
    Condition::SelMatches(it(), f)
}

fn a_spirit() -> Condition {
    its(Filter::Subtype("Spirit".into()))
}

/// P0 casts an instant that says `text`, then does `more`; it resolves.
fn instant(t: &mut TestGame, text: &str, more: Vec<Effect>, targets: &[ObjectId]) {
    let mut def = card_from_text("Half a Flux", "{0}", "Instant", None, text);
    for a in &mut def.faces[0].chars.abilities {
        let mut ability = (**a).clone();
        if let AbilityKind::Spell(s) = &mut ability.kind {
            let first = std::mem::replace(&mut s.body.effect, Effect::Noop);
            s.body.effect = Effect::Seq(std::iter::once(first).chain(more.clone()).collect());
        }
        *a = ability.into();
    }
    let spell = t.custom(P0, def, Zone::Hand(P0));
    t.g.turn.priority = Some(P0);
    let targets: Vec<Entity> = targets.iter().map(|o| obj(*o)).collect();
    t.cast(P0, spell).targets(&targets).go();
    t.resolve_all();
}

const FLUX: &str = "Exile target creature you control, then return that card to the battlefield \
                    under its owner's control.";
const TWO: &str = "Exile two target creatures you control, then return those cards to the \
                   battlefield under their owner's control.";

/// Abuelo, a white and blue Spirit, with Sea-Dasher Octopus on top of it.
fn abuelo(t: &mut TestGame) -> ObjectId {
    let one = t.battlefield(P0, ABUELO);
    let octopus = t.g.create_card_object(card(OCTOPUS), P0, Zone::Nowhere);
    merge::merge(&mut t.g, octopus, one, true);
    t.settle();
    one
}

/// The +1/+1 counters on the only permanent with each of these names.
fn counters(t: &TestGame, names: &[&str]) -> Vec<u32> {
    let on = |name: &&str| {
        let found = t.named_on_battlefield(name);
        assert_eq!(found.len(), 1, "{name}: {}", t.dump_log());
        plus_counters(t, found[0])
    };
    names.iter().map(on).collect()
}

#[test]
fn an_if_about_several_permanents_isnt_asked_of_each() {
    cr!("608.2c", "713.8c", "731.3c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // "If they're Spirits, put a +1/+1 counter on each of them.": of two creatures that were two
    // cards each, and of two that were a card each (another merged creature had died).
    let more = || vec![when(a_spirit(), a_counter(), Effect::Noop)];
    let mut t = main_phase();
    let two = [abuelo(&mut t), merged(&mut t, P0, BEARS, true)];
    instant(&mut t, TWO, more(), &two);
    let all = [ABUELO, OCTOPUS, BEARS, "Gemrazer"];
    assert_eq!(counters(&t, &all), [0, 0, 0, 0]);
    for (other, each) in [(BEARS, 0), ("Kami of Ancient Law", 1)] {
        let mut t = main_phase();
        let died = merged(&mut t, P1, "Craw Wurm", true);
        t.g.destroy(died, None);
        t.settle();
        let two = [ABUELO, other].map(|c| t.battlefield(P0, c));
        instant(&mut t, TWO, more(), &two);
        assert_eq!(counters(&t, &[ABUELO, other]), [each, each]);
    }
    // One that was two cards: "If it's a Spirit" is true of one of them.
    let mut t = main_phase();
    let one = abuelo(&mut t);
    instant(&mut t, FLUX, more(), &[one]);
    assert_eq!(counters(&t, &[ABUELO, OCTOPUS]), [1, 0]);
}

#[test]
fn cards_that_were_one_permanent_before_are_asked_about_together() {
    cr!("400.7", "608.2c", "731.3c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // They died as one creature, and something else put both onto the battlefield. "Choose two
    // target creatures. If they're Spirits, put a +1/+1 counter on each of them."
    let mut t = main_phase();
    let one = abuelo(&mut t);
    t.g.destroy(one, None);
    t.settle();
    let two = [ABUELO, OCTOPUS].map(|c| {
        let card = t.g.find_in_zone(Zone::Graveyard(P0), c)[0];
        let to = Zone::Battlefield;
        let back = t.g.move_object(card, to, MoveCause::Effect, Some(P0));
        back.expect("on the battlefield")
    });
    t.settle();
    let chosen = Effect::Store {
        var: vars::IT,
        sel: Sel::Target(0),
    };
    let more = vec![chosen, when(a_spirit(), a_counter(), Effect::Noop)];
    instant(&mut t, "Tap two target creatures.", more, &two);
    assert!(two.iter().all(|c| t.obj(*c).tapped), "{}", t.dump_log());
    assert_eq!(counters(&t, &[ABUELO, OCTOPUS]), [0, 0]);
    // "Return target creature you control to its owner's hand. Then put all creature cards from
    // your hand onto the battlefield. If they're Spirits, ...": those in a hand are as many cards,
    // whatever they were before.
    let mut t = main_phase();
    let one = abuelo(&mut t);
    let from_hand = Effect::Move {
        what: Sel::All(Filter::And(vec![
            Filter::InZone(ZoneKind::Hand),
            Filter::Type(CardType::Creature),
        ])),
        to: Destination::battlefield(),
    };
    let more = vec![from_hand, when(a_spirit(), a_counter(), Effect::Noop)];
    let bounce = "Return target creature you control to its owner's hand.";
    instant(&mut t, bounce, more, &[one]);
    assert_eq!(counters(&t, &[ABUELO, OCTOPUS]), [0, 0]);
    // "Return two target creature cards from your graveyard to the battlefield. If they're
    // Spirits, ...": so are those in the graveyard since the creature died.
    let mut t = main_phase();
    let one = abuelo(&mut t);
    t.g.destroy(one, None);
    t.settle();
    let two = [ABUELO, OCTOPUS].map(|c| t.g.find_in_zone(Zone::Graveyard(P0), c)[0]);
    let back = "Return two target creature cards from your graveyard to the battlefield.";
    let more = vec![when(a_spirit(), a_counter(), Effect::Noop)];
    instant(&mut t, back, more, &two);
    assert_eq!(counters(&t, &[ABUELO, OCTOPUS]), [0, 0]);
}

#[test]
fn a_condition_within_a_condition_is_asked_of_those_the_first_is_true_of() {
    cr!("608.2c", "731.3c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // "If it's blue, then if it's a Spirit, put a +1/+1 counter on it." Abuelo and the Octopus are
    // blue, Gemrazer is green.
    let blue = || its(Filter::Color(Color::Blue));
    let nested = when(
        blue(),
        when(a_spirit(), a_counter(), Effect::Noop),
        Effect::Noop,
    );
    let all = [ABUELO, OCTOPUS, "Gemrazer"];
    let mut t = main_phase();
    let one = abuelo(&mut t);
    mutate_with(&mut t, P0, "Gemrazer", one, true);
    instant(&mut t, FLUX, vec![nested], &[one]);
    assert_eq!(counters(&t, &all), [1, 0, 0]);
    // What's said after that is about each of them again.
    let mut t = main_phase();
    let one = abuelo(&mut t);
    mutate_with(&mut t, P0, "Gemrazer", one, true);
    let more = vec![
        when(blue(), a_counter(), Effect::Noop),
        when(a_spirit(), a_counter(), Effect::Noop),
        a_counter(),
    ];
    instant(&mut t, FLUX, more, &[one]);
    assert_eq!(counters(&t, &all), [3, 2, 1]);
}

#[test]
fn a_condition_about_it_and_something_else_is_asked_of_each_card() {
    cr!("608.2c", "731.3c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // "If it's a Spirit and you control an Island, put a +1/+1 counter on it."
    let island = || {
        let island = Filter::Subtype("Island".into());
        Condition::Exists(Filter::And(vec![
            Filter::InZone(ZoneKind::Battlefield),
            island,
        ]))
    };
    for lands in [0, 1] {
        for either in [false, true] {
            let mut t = main_phase();
            t.lands(P0, "Island", lands);
            let one = abuelo(&mut t);
            let both = vec![island(), a_spirit()];
            let cond = match either {
                true => Condition::Or(both),
                false => Condition::And(both),
            };
            instant(
                &mut t,
                FLUX,
                vec![when(cond, a_counter(), Effect::Noop)],
                &[one],
            );
            let expected = match (either, lands) {
                (true, 1) => [1, 1],
                (false, 0) => [0, 0],
                _ => [1, 0],
            };
            assert_eq!(
                counters(&t, &[ABUELO, OCTOPUS]),
                expected,
                "{either} {lands}"
            );
        }
    }
}

#[test]
fn if_you_do_after_a_condition_true_of_none_of_the_cards() {
    cr!("608.2c", "731.3c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // "If it's a Spirit, put a +1/+1 counter on it. If you do, draw a card."
    let draw = Effect::Draw {
        who: PlayerRef::You,
        n: Value::Const(1),
    };
    let more = || {
        let if_you_do = when(Condition::PrevHappened, draw.clone(), Effect::Noop);
        vec![when(a_spirit(), a_counter(), Effect::Noop), if_you_do]
    };
    let mut t = main_phase();
    let one = abuelo(&mut t);
    let hand = t.hand_size(P0);
    instant(&mut t, FLUX, more(), &[one]);
    assert_eq!(t.hand_size(P0), hand + 1);
    let mut t = main_phase();
    let one = merged(&mut t, P0, BEARS, true);
    let hand = t.hand_size(P0);
    instant(&mut t, FLUX, more(), &[one]);
    assert_eq!(counters(&t, &[BEARS, "Gemrazer"]), [0, 0]);
    assert_eq!(t.hand_size(P0), hand);
}

#[test]
fn what_is_done_otherwise_is_done_with_each_card() {
    cr!("608.2c", "731.3c");
    supported("Hallowed Respite");
    // "Exile target nonlegendary creature, then return it to the battlefield under its owner's
    // control. If it entered under your control, put a +1/+1 counter on it. Otherwise, tap it."
    for p in [P0, P1] {
        for on_top in [true, false] {
            let mut t = main_phase();
            let one = merged(&mut t, p, BEARS, on_top);
            cast_resolve(&mut t, P0, "Hallowed Respite", &[obj(one)]);
            for name in [BEARS, "Gemrazer"] {
                let back = t.named_on_battlefield(name)[0];
                assert_eq!(plus_counters(&t, back), u32::from(p == P0), "{name}");
                assert_eq!(t.obj(back).tapped, p == P1, "{name}");
            }
        }
    }
}

#[test]
fn what_follows_a_condition_is_about_what_each_card_became() {
    cr!("608.2c", "713.8c", "731.3c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // "If it's a Spirit, put a +1/+1 counter on it. Otherwise, exile it, then return it to the
    // battlefield under its owner's control. You gain 1 life for each of them. Put a +1/+1 counter
    // on each of them." The Octopus is another object by then.
    let again = Effect::Seq(vec![
        Effect::Exile {
            what: it(),
            face_down: false,
            link: false,
        },
        Effect::Move {
            what: it(),
            to: Destination::battlefield(),
        },
    ]);
    let life = |of: Sel| Effect::GainLife {
        who: PlayerRef::You,
        n: Value::CountSel(Box::new(of)),
    };
    let more = vec![
        when(a_spirit(), a_counter(), again.clone()),
        life(it()),
        a_counter(),
    ];
    let mut t = main_phase();
    let one = abuelo(&mut t);
    instant(&mut t, FLUX, more, &[one]);
    assert_eq!(counters(&t, &[ABUELO, OCTOPUS]), [2, 1]);
    assert_eq!(t.life(P0), 22);
    // "... Otherwise, put it into its owner's hand. You gain 1 life for each of them."
    let to_hand = Effect::Move {
        what: it(),
        to: Destination::zone(ZoneKind::Hand),
    };
    let more = vec![when(a_spirit(), a_counter(), to_hand), life(it())];
    let mut t = main_phase();
    let one = abuelo(&mut t);
    instant(&mut t, FLUX, more, &[one]);
    assert_eq!((t.hand_size(P0), t.life(P0)), (1, 22), "{}", t.dump_log());
    // The same with what's chosen beside another creature: "Choose a Wall. ... If it's a Spirit,
    // choose it. Otherwise, [the same], then choose it. You gain 1 life for each chosen creature."
    let chosen = vars::USER + 65_001;
    let choose = |what: Sel| Effect::Store {
        var: chosen,
        sel: Sel::Union(vec![Sel::Var(chosen), what]),
    };
    let more = vec![
        choose(Sel::All(Filter::And(vec![
            Filter::InZone(ZoneKind::Battlefield),
            Filter::Subtype("Wall".into()),
        ]))),
        when(
            a_spirit(),
            choose(it()),
            Effect::Seq(vec![again, choose(it())]),
        ),
        life(Sel::Var(chosen)),
    ];
    let mut t = main_phase();
    t.battlefield(P1, "Wall of Omens");
    let one = abuelo(&mut t);
    instant(&mut t, FLUX, more, &[one]);
    assert_eq!(t.life(P0), 23);
}

#[test]
fn what_is_done_otherwise_with_the_card_that_died() {
    cr!("603.10a", "608.2c", "731.3c");
    interp!("an-if-about-the-cards-of-one-permanent-is-asked-of-each");
    // "Whenever another creature you control dies, return that card to its owner's hand if it's a
    // Spirit card. Otherwise, exile that card." (The first sentence is worded like Oathkeeper,
    // Takeno's Daisho.)
    let text = "Whenever another creature you control dies, return that card to its owner's hand \
                if it's a Spirit card.";
    let mut watcher = card_from_text("Watcher", "{0}", "Enchantment", None, text);
    for a in &mut watcher.faces[0].chars.abilities {
        let mut ability = (**a).clone();
        let AbilityKind::Triggered(triggered) = &mut ability.kind else {
            panic!("{ability:?}")
        };
        let Effect::If { otherwise, .. } = &mut triggered.body.effect else {
            panic!("{triggered:?}")
        };
        **otherwise = Effect::Exile {
            what: Sel::TriggerLki,
            face_down: false,
            link: false,
        };
        *a = ability.into();
    }
    let mut t = main_phase();
    t.custom(P0, watcher, Zone::Battlefield);
    let one = abuelo(&mut t);
    t.g.destroy(one, None);
    t.settle();
    t.resolve_all();
    assert!(t.in_hand(P0, ABUELO), "{}", t.dump_log());
    assert!(t.in_exile(OCTOPUS), "{}", t.dump_log());
}

#[test]
fn cards_are_counted_by_what_they_were() {
    cr!("608.2c", "713.8c", "731.3c");
    supported("Gorging Vulture");
    // "When this creature enters, mill four cards. You gain 1 life for each creature card milled
    // this way.", after a merged creature has died.
    let mut t = main_phase();
    let one = abuelo(&mut t);
    t.g.destroy(one, None);
    t.settle();
    for name in ["Island", BEARS, "Forest", "Craw Wurm"] {
        t.library_top(P0, name);
    }
    cast_resolve(&mut t, P0, "Gorging Vulture", &[]);
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), 6, "{}", t.dump_log());
    assert_eq!(t.life(P0), 22);
}
