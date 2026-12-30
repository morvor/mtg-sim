//! "If a source (a spell) you control would deal damage to an opponent, prevent that damage and
//! ...": the additional effect happens once for each source and each recipient, each time as an
//! event of its own (CR 615.5; README readings 26 and 32). It shows with effects that add
//! something to each milling or creation of tokens.

use crate::common::*;

const PREVENT: EffectId = 1;
const MORE: EffectId = 2;
const SECOND: EffectId = 3;
/// Two sources of P0's.
const A: ObjectId = 30;
const B: ObjectId = 31;
const TO_P1: Target = Target::Player(P1);
const TO_P2: Target = Target::Player(P2);

/// Three players with 40 cards in their libraries, and P0's two sources, spells on the stack.
fn game() -> S {
    let mut s = S::new(3);
    for p in [P0, P1, P2] {
        s.library(p, 1000 * (p + 1), 40);
    }
    for id in [A, B] {
        s.add(id, P0, Zone::Stack, chars("A spell", &[Sorcery]));
    }
    s
}

fn yours() -> ObjFilter {
    ObjFilter {
        zone: Some(Zone::Stack),
        ..ObjFilter::any().controlled_by(PlayerRel::You)
    }
}

fn to_an_opponent(source: ObjFilter) -> Pattern {
    Pattern::damage(source, RecipientFilter::player(PlayerRel::Opponent))
}

fn each_opponent_mills_that_many() -> Template {
    Template::ForEach {
        players: PlayersExpr::EachOpponent,
        template: Box::new(Template::Mill {
            player: PlayerExpr::Each,
            count: AmountExpr::EventDamage,
        }),
    }
}

/// The Mindskinner: "If a source you control would deal damage to an opponent, prevent that
/// damage and each opponent mills that many cards."
fn mindskinner(s: &mut S, eff: EffectId, id: ObjectId) {
    s.creature(id, P0, "The Mindskinner", 10, 1);
    let source = ObjFilter::any().controlled_by(PlayerRel::You);
    let action = Action::PreventEach {
        amount: PreventAmount::All,
        then: vec![each_opponent_mills_that_many()],
    };
    let e = Effect::static_ability(eff, id, P0, to_an_opponent(source), action);
    s.eff(e);
}

fn tokens_for_the_damage_prevented() -> Template {
    Template::CreateTokens {
        controller: PlayerExpr::You,
        count: AmountExpr::EventAmount,
        token: Default::default(),
    }
}

/// Hostility: "If a spell you control would deal damage to an opponent, prevent that damage.
/// Create a 3/1 red Elemental Shaman creature token with haste for each 1 damage prevented this
/// way."
fn hostility(s: &mut S) {
    s.creature(20, P0, "Hostility", 6, 6);
    let action = Action::PreventEach {
        amount: PreventAmount::All,
        then: vec![tokens_for_the_damage_prevented()],
    };
    let e = Effect::static_ability(PREVENT, 20, P0, to_an_opponent(yours()), action);
    s.eff(e);
}

fn modify(multiply: u32, add: i64) -> Action {
    Action::ModifyCount {
        multiply,
        divide: 1,
        add,
    }
}

/// P0's The Water Crystal: "If an opponent would mill one or more cards, they mill that many
/// cards plus four instead." Or Bruvac the Grandiloquent: "they mill twice that many cards
/// instead."
fn milling_more(s: &mut S, eff: EffectId, how: Action) {
    let id = 40 + eff;
    s.bf(id, P0, chars("The Water Crystal", &[Artifact]));
    let pattern = Pattern::Mill {
        player: PlayerRel::Opponent,
    };
    s.eff(Effect::static_ability(eff, id, P0, pattern, how));
}

/// Peregrin Took: "If one or more tokens would be created under your control, those tokens plus
/// an additional Food token are created instead." (The model makes it one more of the same.)
fn peregrin_took(s: &mut S) {
    s.creature(41, P0, "Peregrin Took", 2, 3);
    let pattern = Pattern::CreateTokens {
        controller: PlayerRel::You,
    };
    s.eff(Effect::static_ability(MORE, 41, P0, pattern, modify(1, 1)));
}

fn dealt(source: ObjectId, recipient: Target, amount: u32, preventable: bool) -> Event {
    Event::Damage {
        source,
        recipient,
        amount,
        combat: false,
        preventable,
        produced_by: None,
    }
}

/// How many cards P1 and P2 mill in each group in which cards are milled.
fn millings(out: &Outcome) -> Vec<[usize; 2]> {
    let of = |g: &Vec<Event>, owner: PlayerId| {
        g.iter()
            .filter(|e| {
                matches!(e, Event::ZoneChange(z) if z.cause == Cause::Mill
                    && out.state.obj(z.object).unwrap().owner == owner)
            })
            .count()
    };
    let all = out.groups.iter().map(|g| [of(g, P1), of(g, P2)]);
    all.filter(|n| *n != [0, 0]).collect()
}

/// How many tokens each instruction creates.
fn created(out: &Outcome) -> Vec<u32> {
    let count = |e: &Event| match e {
        Event::CreateTokens { count, .. } => Some(*count),
        _ => None,
    };
    out.events().into_iter().filter_map(count).collect()
}

/// 2 and 3 damage at the same time: from two sources to two opponents, from one source to two,
/// and from two sources to one.
fn two_and_three(preventable: bool) -> [Vec<Event>; 3] {
    [
        [(A, TO_P1), (B, TO_P2)],
        [(A, TO_P1), (A, TO_P2)],
        [(A, TO_P1), (B, TO_P1)],
    ]
    .map(|[(s, t), (s2, t2)]| vec![dealt(s, t, 2, preventable), dealt(s2, t2, 3, preventable)])
}

#[test]
fn the_mindskinner_mills_once_for_each_source_and_opponent() {
    cr!("615.5", "615.10", "616.1", "701.17a");
    ruling!(
        "Djeru, With Eyes Open",
        "1 damage from each of those sources to each of those planeswalkers is prevented"
    );
    ruling!(
        "Battletide Alchemist",
        "you may prevent X damage that source would deal to each of those players"
    );
    ruling!(
        "Plated Pegasus",
        "will prevent 1 damage that the spell would deal to each of them"
    );
    // A milling of 2 and then one of 3 for each opponent. With The Water Crystal, 6 and 7 (13
    // cards each; one milling of 5 would be of 9). The damage that can't be prevented is dealt.
    for preventable in [true, false] {
        for step in two_and_three(preventable) {
            for (crystal, expected) in [(false, [[2, 2], [3, 3]]), (true, [[6, 6], [7, 7]])] {
                let mut s = game();
                mindskinner(&mut s, PREVENT, 20);
                if crystal {
                    milling_more(&mut s, MORE, modify(1, 4));
                }
                s.step(step.clone());
                let out = s.run();
                assert_eq!(millings(&out), expected, "{step:?}");
                assert_eq!(out.decisions, vec![]);
                let lost = 40 - life(&out, P1) - life(&out, P2);
                assert_eq!(lost, if preventable { 0 } else { 5 });
            }
        }
    }
    // Only the 3 can be prevented: the same.
    let mut s = game();
    mindskinner(&mut s, PREVENT, 20);
    milling_more(&mut s, MORE, modify(1, 4));
    s.step(vec![dealt(A, TO_P1, 2, false), dealt(B, TO_P1, 3, true)]);
    let mut n = millings(&s.run());
    n.sort();
    assert_eq!(n, vec![[6, 6], [7, 7]]);
}

#[test]
fn two_mindskinners_mill_once() {
    cr!("616.1", "616.1f", "614.5");
    ruling!(
        "The Mindskinner",
        "Damage dealt to an opponent by a source you control will be replaced only once"
    );
    // Each opponent chooses for the damage dealt to them.
    let mut s = game();
    mindskinner(&mut s, PREVENT, 20);
    mindskinner(&mut s, SECOND, 21);
    s.step(two_and_three(true)[0].clone());
    s.script(vec![pick_effect(PREVENT), pick_effect(SECOND)]);
    let out = s.run();
    assert_eq!(millings(&out), vec![[2, 2], [3, 3]]);
    assert_eq!(out.applied(), vec![PREVENT, SECOND]);
    let choosers: Vec<PlayerId> = out.decisions.iter().map(|d| d.chooser).collect();
    assert_eq!(choosers, vec![P1, P2]);
}

#[test]
fn hostility_creates_tokens_once_for_each_spell_and_opponent() {
    cr!("615.5", "615.12", "111.1");
    // One spell damaging two opponents, or two spells: 2 tokens and then 3. With Peregrin Took 3
    // and 4 (one creation of 5 would be of 6).
    for step in two_and_three(true) {
        for (took, expected) in [(false, vec![2, 3]), (true, vec![3, 4])] {
            let mut s = game();
            hostility(&mut s);
            if took {
                peregrin_took(&mut s);
            }
            s.step(step.clone());
            let out = s.run();
            assert_eq!(created(&out), expected);
            // Each right after the step, in a group of its own.
            assert_eq!(out.groups.len(), 2);
        }
    }
    // "For each 1 damage prevented this way": none, for damage that can't be prevented, and so
    // nothing for Peregrin Took to add to.
    for step in two_and_three(false) {
        let mut s = game();
        hostility(&mut s);
        peregrin_took(&mut s);
        s.step(step);
        let out = s.run();
        assert_eq!(created(&out), Vec::<u32>::new());
        assert_eq!(out.applied(), vec![PREVENT, PREVENT]);
    }
}

#[test]
fn a_player_and_their_permanent_are_two_recipients() {
    cr!("615.5", "615.10");
    ruling!(
        "Djeru, With Eyes Open",
        "1 damage from each of those sources to each of those planeswalkers is prevented"
    );
    // "If a source would deal damage to an opponent or a permanent they control, prevent that
    // damage. Create a token for each 1 damage prevented this way" (no such card): one player
    // makes the choices for both, and it's still once for each.
    let mut s = game();
    s.creature(50, P1, "Theirs", 5, 5);
    peregrin_took(&mut s);
    let theirs = ObjFilter::any().controlled_by(PlayerRel::Opponent);
    let recipient = RecipientFilter::either(PlayerRel::Opponent, theirs);
    let action = Action::PreventEach {
        amount: PreventAmount::All,
        then: vec![tokens_for_the_damage_prevented()],
    };
    let pattern = Pattern::damage(ObjFilter::any(), recipient);
    s.eff(Effect::resolved(PREVENT, None, P0, pattern, action));
    let creature = Target::Object(50);
    s.step(vec![
        dealt(A, TO_P1, 2, true),
        dealt(A, creature, 3, true),
        dealt(B, creature, 1, true),
    ]);
    assert_eq!(created(&s.run()), vec![3, 4, 2]);
}

#[test]
fn an_effect_about_what_is_dealt_damage_happens_once() {
    cr!("615.5", "615.8", "615.13");
    ruling!("Undergrowth Champion", "will apply once to all that damage");
    // "If damage would be dealt to this creature, prevent that damage. Create a token for each 1
    // damage prevented this way", from a static ability; and "Prevent all damage that would be dealt
    // to your opponents this turn. Create ..." from a resolved spell, over both of them. With Peregrin
    // Took one more token, once.
    let action = Action::Prevent {
        amount: PreventAmount::All,
        then: vec![tokens_for_the_damage_prevented()],
    };
    let mut s = game();
    s.creature(20, P0, "This Creature", 5, 5);
    peregrin_took(&mut s);
    let to_this = Pattern::damage(ObjFilter::any(), RecipientFilter::object(ObjFilter::this()));
    let e = Effect::static_ability(PREVENT, 20, P0, to_this, action.clone());
    s.eff(e);
    let this = Target::Object(20);
    s.step(vec![dealt(A, this, 2, true), dealt(B, this, 3, true)]);
    assert_eq!(created(&s.run()), vec![6]);

    for step in two_and_three(true) {
        let mut s = game();
        peregrin_took(&mut s);
        let pattern = to_an_opponent(ObjFilter::any());
        s.eff(Effect::resolved(PREVENT, None, P0, pattern, action.clone()));
        s.step(step);
        assert_eq!(created(&s.run()), vec![6]);
    }
}

#[test]
fn milling_more_cards() {
    cr!("614.1a", "616.1", "701.17a", "701.17b");
    ruling!(
        "The Water Crystal",
        "each opponent mills eight more cards than originally instructed"
    );
    ruling!(
        "The Water Crystal",
        "If an opponent is instructed to put a card into their graveyard without using the word \"mill,\""
    );
    let mill = |player, count| Event::Mill { player, count };
    // P1 mills 2; two Crystals; a Crystal and a Bruvac, in the order P1 chooses; 0 cards; P0,
    // who isn't an opponent.
    let four = modify(1, 4);
    let twice = modify(2, 0);
    let cases = [
        (vec![four.clone()], None, mill(P1, 2), vec![[6, 0]]),
        (
            vec![four.clone(), four.clone()],
            Some(MORE),
            mill(P1, 2),
            vec![[10, 0]],
        ),
        (
            vec![four.clone(), twice.clone()],
            Some(MORE),
            mill(P1, 2),
            vec![[12, 0]],
        ),
        (
            vec![four.clone(), twice],
            Some(SECOND),
            mill(P1, 2),
            vec![[8, 0]],
        ),
        (vec![four.clone()], None, mill(P1, 0), vec![]),
        (vec![four.clone()], None, mill(P0, 2), vec![]),
        (vec![four.clone()], None, mill(P1, 38), vec![[40, 0]]),
        (
            vec![four],
            None,
            Event::ExileTop {
                player: P1,
                count: 2,
            },
            vec![],
        ),
    ];
    for (effects, first, ev, expected) in cases {
        let mut s = game();
        for (i, how) in effects.into_iter().enumerate() {
            milling_more(&mut s, MORE + i as EffectId, how);
        }
        let count = ev.amount();
        s.step(vec![ev.clone()]);
        s.script(first.map(pick_effect).into_iter().collect());
        let out = s.run();
        assert_eq!(millings(&out), expected, "{ev:?}");
        assert_eq!(out.decisions.len(), usize::from(first.is_some()));
        assert!(out.decisions.iter().all(|d| d.chooser == P1));
        if expected.is_empty() {
            assert!(out.applied().is_empty());
            assert_eq!(out.events().len() as u32, count);
        }
    }
}

#[test]
fn milling_instead_of_damage_is_milling() {
    cr!("614.1a", "614.6", "616.1f", "616.2");
    // Undead Alchemist: "If a Zombie you control would deal combat damage to a player, instead
    // that player mills that many cards." What replaces the damage is itself open to The Water
    // Crystal's effect.
    let mut s = game();
    milling_more(&mut s, MORE, modify(1, 4));
    let mills = Template::Mill {
        player: PlayerExpr::EventPlayer,
        count: AmountExpr::EventAmount,
    };
    let action = Action::ReplaceWith {
        events: vec![mills],
    };
    let pattern = to_an_opponent(yours());
    s.eff(Effect::resolved(PREVENT, None, P0, pattern, action));
    s.step(two_and_three(true)[2].clone());
    let out = s.run();
    // In one step, but each source's by itself: 6 + 7.
    assert_eq!(millings(&out), vec![[13, 0]]);
    let applied = out.applied();
    let times = |id: EffectId| applied.iter().filter(|e| **e == id).count();
    assert_eq!((times(PREVENT), times(MORE)), (2, 2));
}

#[test]
fn json_forms_of_the_mindskinner_and_the_water_crystal() {
    cr!("615.5", "701.17a");
    let input = r#"{
  "state": {"players": [{"id": 0}, {"id": 1, "life": 20, "library": [51, 52, 53, 54, 55, 56, 57, 58]}],
            "objects": [{"id": 20, "owner": 0, "controller": 0, "chars": {"types": ["creature"]}},
                        {"id": 51, "owner": 1, "zone": "library"},
                        {"id": 52, "owner": 1, "zone": "library"},
                        {"id": 53, "owner": 1, "zone": "library"},
                        {"id": 54, "owner": 1, "zone": "library"},
                        {"id": 55, "owner": 1, "zone": "library"},
                        {"id": 56, "owner": 1, "zone": "library"},
                        {"id": 57, "owner": 1, "zone": "library"},
                        {"id": 58, "owner": 1, "zone": "library"}]},
  "effects": [{"id": 1, "source": 20, "controller": 0, "origin": {"kind": "static"},
               "pattern": {"kind": "damage", "source": {"controller": "you"},
                           "recipient": {"player": "opponent"}},
               "action": {"kind": "prevent_each", "amount": "all", "then": [
                 {"kind": "for_each", "players": "each_opponent",
                  "template": {"kind": "mill", "player": "each", "count": "event_damage"}}]}},
              {"id": 2, "source": 20, "controller": 0, "origin": {"kind": "static"},
               "pattern": {"kind": "mill", "player": "opponent"},
               "action": {"kind": "modify_count", "multiply": 1, "add": 4}}],
  "steps": [[{"kind": "damage", "source": 20, "recipient": {"player": 1}, "amount": 2}]]
}"#;
    let out: serde_json::Value = serde_json::from_str(&run_json(input).unwrap()).unwrap();
    assert_eq!(out["groups"].as_array().unwrap().len(), 1);
    assert_eq!(out["groups"][0].as_array().unwrap().len(), 6);
    assert_eq!(
        out["applications"][1]["event"],
        serde_json::json!({"kind": "mill", "player": 1, "count": 2})
    );
}
