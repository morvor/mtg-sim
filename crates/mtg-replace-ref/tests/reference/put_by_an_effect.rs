//! "If an effect would put one or more counters on a permanent" and "If an effect would create
//! one or more tokens" (CR 614.16), when what first would happen isn't an effect (README readings
//! 5 and 6).

use crate::cards_counters::vizier;
use crate::cards_counters_by::vorinclex;
use crate::common::*;

/// P0's permanent the counters are put on.
const IT: Target = Target::Object(10);
/// The ids of the effects: Doubling Season's (tokens, counters), Pir's, Vorinclex's (doubling,
/// halving), Vizier of Remedies'.
const TOKENS: EffectId = 1;
const SEASON: EffectId = 2;
const PIR: EffectId = 3;
const DOUBLE: EffectId = 4;
const HALVE: EffectId = 5;
const VIZIER: EffectId = 6;
const OTHER: EffectId = 7;

fn modify(multiply: u32, add: i64) -> Action {
    Action::ModifyCount {
        multiply,
        divide: 1,
        add,
    }
}

fn permanents(controller: PlayerRel) -> RecipientFilter {
    RecipientFilter::object(ObjFilter {
        zone: Some(Zone::Battlefield),
        ..ObjFilter::any().controlled_by(controller)
    })
}

/// P0's permanent 10 of a type, and P0's Doubling Season.
fn game(players: u32, kind: CardType) -> S {
    let mut s = S::new(players);
    s.bf(10, P0, chars("It", &[kind]));
    assert_eq!(doubling_season(&mut s, TOKENS, 20, P0), (TOKENS, SEASON));
    s
}

/// `game`, with a creature with wither for each player from the second on (30 + the player).
fn withered(players: u32) -> S {
    let mut s = game(players, Creature);
    for p in 1..players {
        s.creature(30 + p, p, "Wither", 3, 3);
        s.obj(30 + p).chars.keywords = vec!["wither".into()];
    }
    s
}

/// P0's Pir, Imaginative Rascal: "If one or more counters would be put on a permanent your team
/// controls, that many plus one of each of those kinds of counters are put on that permanent
/// instead."
fn pir(s: &mut S) {
    s.creature(21, P0, "Pir, Imaginative Rascal", 1, 1);
    let pattern = Pattern::counters(permanents(PlayerRel::You), None);
    s.eff(Effect::static_ability(PIR, 21, P0, pattern, modify(1, 1)));
}

/// Innkeeper's Talent at level 3: "If you would put one or more counters on a permanent or
/// player, put twice that many of each of those kinds of counters on that permanent or player
/// instead."
fn innkeepers_talent(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) {
    s.bf(id, controller, chars("Innkeeper's Talent", &[Enchantment]));
    let pattern = Pattern::PutCounters {
        on: RecipientFilter::any(),
        counter: None,
        effect_only: false,
        by: Some(PlayerRel::You),
    };
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        pattern,
        modify(2, 0),
    ));
}

/// Counters put as a cost or by a turn-based action, by P0.
fn not_an_effect(counter: &str, amount: u32) -> Event {
    Event::PutCounters {
        target: IT,
        counter: counter.into(),
        amount,
        by_effect: false,
        by: Some(P0),
        parts: vec![],
    }
}

fn count(out: &Outcome, t: Target, kind: &str) -> u32 {
    let m = match t {
        Target::Player(p) => &out.state.player(p).unwrap().counters,
        Target::Object(o) => &out.state.obj(o).unwrap().counters,
    };
    m.get(kind).copied().unwrap_or(0)
}

/// The one counters event that happened: who put how many, and whether an effect did.
fn put(out: &Outcome) -> Vec<(PlayerId, u32, bool)> {
    let mut puts = out.events().into_iter().filter_map(|e| match e {
        Event::PutCounters {
            amount,
            by_effect,
            by,
            parts,
            ..
        } => Some(match by {
            Some(p) => vec![(*p, *amount, *by_effect)],
            None => parts
                .iter()
                .map(|p| (p.by, p.amount, p.by_effect.unwrap_or(*by_effect)))
                .collect(),
        }),
        _ => None,
    });
    let one = puts.next().unwrap_or_default();
    assert!(puts.next().is_none());
    one
}

/// The effects offered in each `apply_effect` decision.
fn asked(out: &Outcome) -> Vec<Vec<EffectId>> {
    let ids = |d: &Decision| {
        let id = |o: &OptionValue| match o {
            OptionValue::Effect(e) => *e,
            other => panic!("{other:?}"),
        };
        d.options.iter().map(id).collect()
    };
    out.decisions
        .iter()
        .filter(|d| d.kind == DecisionKind::ApplyEffect)
        .map(ids)
        .collect()
}

fn in_part_of(p: PlayerId) -> Answer {
    Answer::Value(OptionValue::Player(p))
}

#[test]
fn a_loyalty_cost_another_effect_has_changed_is_doubled() {
    cr!("614.16", "616.1f", "616.2", "606.4", "118.11");
    ruling!(
        "Doubling Season",
        "This is because those counters are put on as a cost, not as an effect."
    );
    // A +2 loyalty ability: 2 counters with Doubling Season alone, 3 with Pir alone, and
    // (2 + 1) x 2 with both. Doubling Season can't be applied first, so nothing is chosen.
    for (season, with_pir, n) in [
        (true, false, 2),
        (false, true, 3),
        (true, true, 6),
        (false, false, 2),
    ] {
        let mut s = game(2, Planeswalker);
        if !season {
            s.input.effects.clear();
        }
        if with_pir {
            pir(&mut s);
        }
        s.step(vec![not_an_effect("loyalty", 2)]);
        let out = s.run();
        assert_eq!(count(&out, IT, "loyalty"), n, "{season} {with_pir}");
        assert_eq!(out.decisions, vec![]);
        // What happens says whether an effect puts them.
        assert_eq!(put(&out), vec![(P0, n, with_pir)]);
        if season && with_pir {
            assert_eq!(out.applied(), vec![PIR, SEASON]);
        }
    }
}

#[test]
fn a_loyalty_cost_with_three_effects_in_every_order() {
    cr!("614.16", "616.1", "616.1e", "616.1f");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "If two or more effects attempt to modify how many counters would be put onto a permanent you control, you choose the order to apply those effects"
    );
    // +2, with Pir and P0's Vorinclex. Pir first: 3, doubled twice. Vorinclex first: 4, then
    // Pir's 5 doubled, or 8 and Pir's one more.
    for (script, then, n) in [
        ([PIR, SEASON], vec![SEASON, DOUBLE], 12),
        ([PIR, DOUBLE], vec![SEASON, DOUBLE], 12),
        ([DOUBLE, PIR], vec![SEASON, PIR], 10),
        ([DOUBLE, SEASON], vec![SEASON, PIR], 9),
    ] {
        let mut s = game(2, Planeswalker);
        pir(&mut s);
        vorinclex(&mut s, DOUBLE, 22, P0);
        s.step(vec![not_an_effect("loyalty", 2)]);
        s.script(script.map(pick_effect).to_vec());
        let out = s.run();
        assert_eq!(count(&out, IT, "loyalty"), n, "{script:?}");
        assert_eq!(asked(&out), vec![vec![PIR, DOUBLE], then], "{script:?}");
        assert!(out.decisions.iter().all(|d| !d.defaulted));
    }
}

#[test]
fn wither_counters_another_effect_has_changed_are_doubled() {
    cr!("614.16", "616.1f", "120.3d", "120.4c");
    ruling!(
        "Selesnya Loft Gardens",
        "Any -1/-1 counters that are placed on a creature because of wither or infect are also not doubled."
    );
    // 3 wither damage: 3 counters with Doubling Season alone, 2 with Vizier alone, (3 - 1) x 2
    // with both.
    for (season, with_vizier, n) in [(true, false, 3), (false, true, 2), (true, true, 4)] {
        let mut s = withered(2);
        if !season {
            s.input.effects.clear();
        }
        if with_vizier {
            vizier(&mut s, VIZIER, 23, P0);
        }
        s.step(vec![Event::combat_damage(31, IT, 3)]);
        let out = s.run();
        assert_eq!(count(&out, IT, "-1/-1"), n);
        assert_eq!(put(&out), vec![(P1, n, with_vizier)]);
        assert_eq!(out.decisions, vec![]);
    }
}

#[test]
fn a_sagas_turn_based_lore_counter() {
    cr!("614.16", "703.4f", "715.3c", "715.3a");
    // Doubling Season alone leaves it at one; Pir makes it two, and both four.
    for (season, with_pir, n) in [(true, false, 1), (false, true, 2), (true, true, 4)] {
        let mut s = game(2, Enchantment);
        if !season {
            s.input.effects.clear();
        }
        if with_pir {
            pir(&mut s);
        }
        s.step(vec![not_an_effect("lore", 1)]);
        let out = s.run();
        assert_eq!(count(&out, IT, "lore"), n);
        assert_eq!(out.decisions, vec![]);
    }
    // The one it enters with is a replacement effect's (715.3a): doubled from the start.
    let mut s = game(2, Artifact);
    s.add(11, P0, Zone::Stack, chars("Saga", &[Enchantment]));
    s.eff(Effect::self_ability(
        OTHER,
        11,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterWithCounters {
            counter: "lore".into(),
            amount: 1,
        },
    ));
    s.step(vec![Event::resolve_permanent(11, P0)]);
    assert_eq!(count(&s.run(), Target::Object(11), "lore"), 2);
}

#[test]
fn an_effect_about_who_puts_them_makes_only_those_players_counters_an_effects() {
    cr!("614.16", "120.3d", "120.4c", "616.1f");
    // P1's 2 and P2's 3 wither damage to P0's creature, with P1's Innkeeper's Talent: P1's part
    // becomes 4, put by an effect, which Doubling Season doubles; P2's 3 are still the result
    // of damage.
    let mut s = withered(3);
    innkeepers_talent(&mut s, OTHER, 24, P1);
    let dealt = || vec![Event::damage(31, IT, 2), Event::damage(32, IT, 3)];
    s.step(dealt());
    let out = s.run();
    assert_eq!(put(&out), vec![(P1, 8, true), (P2, 3, false)]);
    assert_eq!(count(&out, IT, "-1/-1"), 11);
    assert_eq!(out.decisions, vec![]);
    assert_eq!(out.applied(), vec![OTHER, SEASON]);
    // Without it, none is doubled.
    let mut s = withered(3);
    s.step(dealt());
    let out = s.run();
    assert_eq!(put(&out), vec![(P1, 2, false), (P2, 3, false)]);

    // P1's Vorinclex: P1's part doubled, P2's halved to 1. Doubling Season applies once, to
    // what an effect puts by then.
    for (script, parts) in [
        ([DOUBLE, SEASON], [8, 1]),
        ([DOUBLE, HALVE], [8, 2]),
        ([HALVE, SEASON], [4, 2]),
        ([HALVE, DOUBLE], [8, 2]),
    ] {
        let mut s = withered(3);
        vorinclex(&mut s, DOUBLE, 22, P1);
        s.step(dealt());
        s.script(script.map(pick_effect).to_vec());
        let out = s.run();
        let expected = vec![(P1, parts[0], true), (P2, parts[1], true)];
        assert_eq!(put(&out), expected, "{script:?}");
        let second = if script[0] == DOUBLE { HALVE } else { DOUBLE };
        assert_eq!(asked(&out), vec![vec![DOUBLE, HALVE], vec![SEASON, second]]);
    }
}

#[test]
fn an_effect_about_all_of_them_makes_all_of_them_an_effects() {
    cr!("614.16", "614.6", "616.1f");
    ruling!(
        "Vizier of Remedies",
        "Vizier of Remedies causes only one counter fewer to be put on that creature."
    );
    // P1's 2 and P2's 3: Vizier takes one from either part, and Pir adds one to either; both
    // parts are put by that effect, the one it left as it was too.
    for (minus, from, parts) in [
        (true, P1, [2, 6]),
        (true, P2, [4, 4]),
        (false, P1, [6, 6]),
        (false, P2, [4, 8]),
    ] {
        let mut s = withered(3);
        if minus {
            vizier(&mut s, VIZIER, 23, P0);
        } else {
            pir(&mut s);
        }
        s.step(vec![Event::damage(31, IT, 2), Event::damage(32, IT, 3)]);
        s.script(vec![in_part_of(from)]);
        let out = s.run();
        assert_eq!(put(&out), vec![(P1, parts[0], true), (P2, parts[1], true)]);
        assert_eq!(asked(&out), Vec::<Vec<EffectId>>::new());
        assert_eq!(out.decisions.len(), 1);
    }
    // One counter of each: P2's is all that is left of them, and an effect's.
    let mut s = withered(3);
    vizier(&mut s, VIZIER, 23, P0);
    s.step(vec![Event::damage(31, IT, 1), Event::damage(32, IT, 1)]);
    s.script(vec![in_part_of(P1)]);
    assert_eq!(put(&s.run()), vec![(P2, 2, true)]);
}

/// "If one or more counters would be put on a permanent you control, one is put on it instead"
/// (no such card).
fn only_one(s: &mut S) {
    let pattern = Pattern::counters(permanents(PlayerRel::You), None);
    s.eff(Effect::resolved(OTHER, None, P0, pattern, modify(0, 1)));
}

#[test]
fn an_effect_that_leaves_the_number_as_it_was_or_nothing() {
    cr!("614.16", "614.6", "614.7");
    // One counter instead of one: another event with the same number, which the effect puts.
    for (cost, n) in [(1, 2), (3, 2)] {
        let mut s = game(2, Planeswalker);
        only_one(&mut s);
        s.step(vec![not_an_effect("loyalty", cost)]);
        let out = s.run();
        assert_eq!(count(&out, IT, "loyalty"), n);
        assert_eq!(out.applied(), vec![OTHER, SEASON]);
    }
    // One counter less than one: nothing is put, and there is nothing to double.
    let mut s = withered(2);
    vizier(&mut s, VIZIER, 23, P0);
    s.step(vec![Event::damage(31, IT, 1)]);
    let out = s.run();
    assert_eq!(put(&out), vec![]);
    assert_eq!(out.applied(), vec![VIZIER]);
}

#[test]
fn two_effects_about_what_an_effect_puts_are_ordered_once_they_apply() {
    cr!("614.16", "616.1", "616.1e", "616.1f");
    // With "If an effect would put one or more counters on a permanent you control, it puts that
    // many plus one" (no such card): neither applies to the +2, both to what Pir makes of it, 3.
    for (first, n) in [(SEASON, 7), (OTHER, 8)] {
        let mut s = game(2, Planeswalker);
        pir(&mut s);
        let pattern = Pattern::PutCounters {
            on: permanents(PlayerRel::You),
            counter: None,
            effect_only: true,
            by: None,
        };
        s.eff(Effect::resolved(OTHER, None, P0, pattern, modify(1, 1)));
        s.step(vec![not_an_effect("loyalty", 2)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(count(&out, IT, "loyalty"), n);
        assert_eq!(asked(&out), vec![vec![SEASON, OTHER]]);
    }
}

#[test]
fn an_effect_about_what_an_effect_puts_leaves_the_other_parts() {
    cr!("614.16", "614.6");
    // "If an effect would put one or more counters on a permanent, you gain that much life
    // instead" (no such card): only P1's part, which the Talent doubled. In the input, P2's part
    // is said to be an effect's.
    let run = |s: &mut S| {
        s.input.effects.retain(|e| e.id != SEASON);
        let pattern = Pattern::PutCounters {
            on: RecipientFilter::any(),
            counter: None,
            effect_only: true,
            by: None,
        };
        let gain = Template::GainLife {
            player: PlayerExpr::You,
            amount: AmountExpr::EventAmount,
        };
        let action = Action::ReplaceWith { events: vec![gain] };
        s.eff(Effect::resolved(8, None, P0, pattern, action));
        s.run()
    };
    let mut s = withered(3);
    innkeepers_talent(&mut s, OTHER, 24, P1);
    s.step(vec![Event::damage(31, IT, 2), Event::damage(32, IT, 3)]);
    let out = run(&mut s);
    assert_eq!(put(&out), vec![(P2, 3, false)]);
    assert_eq!(life(&out, P0), 24);

    let mut s = withered(3);
    let mut parts = vec![CounterPart::new(P1, 2), CounterPart::new(P2, 3)];
    parts[1].by_effect = Some(true);
    let mut ev = not_an_effect("-1/-1", 0);
    if let Event::PutCounters { parts: p, .. } = &mut ev {
        *p = parts;
    }
    s.step(vec![ev]);
    let out = run(&mut s);
    assert_eq!(put(&out), vec![(P1, 2, false)]);
    assert_eq!(life(&out, P0), 23);
}

#[test]
fn counters_a_permanent_enters_with_are_an_effects_from_the_start() {
    cr!("614.16", "614.1c", "306.5b", "616.1e");
    ruling!(
        "Pir, Imaginative Rascal",
        "it enters with that many plus one instead"
    );
    // A planeswalker entering with 3: its controller orders the two effects.
    for (first, n) in [(PIR, 8), (SEASON, 7)] {
        let mut s = game(2, Artifact);
        pir(&mut s);
        s.add(11, P0, Zone::Stack, chars("Planeswalker", &[Planeswalker]));
        s.eff(Effect::self_ability(
            OTHER,
            11,
            P0,
            Pattern::enters(ObjFilter::this()),
            Action::EnterWithCounters {
                counter: "loyalty".into(),
                amount: 3,
            },
        ));
        s.step(vec![Event::resolve_permanent(11, P0)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(count(&out, Target::Object(11), "loyalty"), n);
        assert_eq!(asked(&out), vec![vec![SEASON, PIR]]);
    }
}

#[test]
fn counters_on_a_player_arent_on_a_permanent() {
    cr!("614.16", "120.3b");
    // Winding Constrictor: "If you would get one or more counters, you get that many plus one of
    // each of those kinds of counters instead." 2 damage from a source with infect: 3 poison
    // counters, which an effect puts, but not on a permanent.
    let mut s = withered(2);
    s.obj(31).chars.keywords = vec!["infect".into()];
    s.creature(25, P0, "Winding Constrictor", 2, 3);
    s.eff(Effect::static_ability(
        OTHER,
        25,
        P0,
        Pattern::counters(RecipientFilter::player(PlayerRel::You), None),
        modify(1, 1),
    ));
    s.step(vec![Event::damage(31, Target::Player(P0), 2)]);
    let out = s.run();
    assert_eq!(count(&out, Target::Player(P0), "poison"), 3);
    assert_eq!(put(&out), vec![(P1, 3, true)]);
    assert_eq!(out.applied(), vec![OTHER]);
}

fn tokens(out: &Outcome) -> usize {
    let there = |o: &&Object| o.token && o.zone == Zone::Battlefield;
    out.state.objects.iter().filter(there).count()
}

#[test]
fn a_turn_based_draw_replaced_by_tokens_or_counters() {
    cr!("614.16", "504.1", "614.11");
    // Words of Wilding: "The next time you would draw a card this turn, create a 2/2 green Bear
    // creature token instead." Ormos, Archive Keeper: "If you would draw a card while your
    // library has no cards in it, instead put five +1/+1 counters on Ormos."
    let draw = |events, condition| {
        let mut s = game(2, Creature);
        s.input.state.step = Step::Draw;
        let mut e = Effect::static_ability(
            OTHER,
            10,
            P0,
            Pattern::Draw {
                player: PlayerRel::You,
                except_first_in_own_draw_step: false,
            },
            Action::ReplaceWith { events },
        );
        e.condition = condition;
        s.eff(e);
        s.step(vec![Event::draw(P0, 1)]);
        s.run()
    };
    let bear = Template::CreateTokens {
        controller: PlayerExpr::You,
        count: AmountExpr::Fixed(1),
        token: TokenSpec {
            chars: creature_chars("Bear", 2, 2),
            ..Default::default()
        },
    };
    let out = draw(vec![bear], None);
    assert_eq!(tokens(&out), 2);
    let five = Template::PutCounters {
        on: RecipientExpr::Object(ObjExpr::Source),
        counter: "+1/+1".into(),
        amount: AmountExpr::Fixed(5),
    };
    let out = draw(vec![five], Some(Condition::YourLibraryEmpty));
    assert_eq!(count(&out, IT, "+1/+1"), 10);
}

#[test]
fn combat_damage_replaced_or_prevented_with_counters_or_tokens() {
    cr!("614.16", "510.2", "615.5");
    // Combat damage isn't an effect; what a replacement effect has happen instead, and the
    // additional effect of a prevention effect, are.
    let counters = |on| Template::PutCounters {
        on,
        counter: "+1/+1".into(),
        amount: AmountExpr::EventAmount,
    };
    let created = Template::CreateTokens {
        controller: PlayerExpr::You,
        count: AmountExpr::EventAmount,
        token: Default::default(),
    };
    // Phytohydra's "put that many +1/+1 counters on it instead", Vigor's "Put a +1/+1 counter on
    // that creature for each 1 damage prevented this way", and tokens for damage prevented.
    let instead = Action::ReplaceWith {
        events: vec![counters(RecipientExpr::EventRecipient)],
    };
    let prevented = |then| Action::Prevent {
        amount: PreventAmount::All,
        then: vec![then],
    };
    for (action, on_it, created) in [
        (instead, 6, 0),
        (prevented(counters(RecipientExpr::EventRecipient)), 6, 0),
        (prevented(created), 0, 6),
    ] {
        let mut s = withered(2);
        let pattern = Pattern::damage(ObjFilter::any(), permanents(PlayerRel::You));
        s.eff(Effect::static_ability(OTHER, 20, P0, pattern, action));
        s.step(vec![Event::combat_damage(31, IT, 3)]);
        let out = s.run();
        assert_eq!(count(&out, IT, "+1/+1"), on_it);
        assert_eq!(tokens(&out), created);
        assert!(damage_dealt(&out).is_empty());
    }
}

/// Adrix and Nev, Twincasters: "If one or more tokens would be created under your control, twice
/// that many of those tokens are created instead."
fn adrix_and_nev(s: &mut S) {
    s.creature(25, P0, "Adrix and Nev, Twincasters", 2, 2);
    let pattern = Pattern::CreateTokens {
        controller: PlayerRel::You,
        effect_only: false,
    };
    s.eff(Effect::static_ability(OTHER, 25, P0, pattern, modify(2, 0)));
}

#[test]
fn tokens_created_as_a_cost() {
    cr!("614.16", "118.12", "702.24a", "616.1f", "118.11");
    ruling!(
        "B.O.B. (Bevy of Beebles)",
        "such cards apply only to effects and not costs"
    );
    ruling!(
        "B.O.B. (Bevy of Beebles)",
        "first loyalty ability would cause you to create two Beebles"
    );
    // P1 pays for Varchild's War-Riders: "Cumulative upkeep—Have an opponent create a 1/1 red
    // Survivor creature token." No effect creates it, so P0's Doubling Season alone doesn't
    // double it, as the first ruling has it. Adrix and Nev, worded as the second one's Primal
    // Vigor, do, and from then on an effect creates them: 4 with both, and nothing for P0 to
    // choose. A token an effect creates is doubled by each from the start.
    for (by_effect, season, adrix, n, choice) in [
        (false, true, false, 1, vec![]),
        (false, false, true, 2, vec![]),
        (false, true, true, 4, vec![]),
        (true, true, false, 2, vec![]),
        (true, false, true, 2, vec![]),
        (true, true, true, 4, vec![vec![TOKENS, OTHER]]),
    ] {
        let mut s = game(2, Creature);
        if !season {
            s.input.effects.clear();
        }
        if adrix {
            adrix_and_nev(&mut s);
        }
        s.step(vec![Event::CreateTokens {
            controller: P0,
            count: 1,
            token: TokenSpec {
                chars: creature_chars("Survivor", 1, 1),
                ..Default::default()
            },
            by_effect,
        }]);
        let out = s.run();
        assert_eq!(tokens(&out), n, "{by_effect} {season} {adrix}");
        assert_eq!(asked(&out), choice);
        // What happens says whether an effect creates them.
        let says = |e: &Event| match e {
            Event::CreateTokens { by_effect, .. } => Some(*by_effect),
            _ => None,
        };
        let said: Vec<bool> = out.events().into_iter().filter_map(says).collect();
        assert_eq!(said, vec![by_effect || adrix]);
    }
}

#[test]
fn three_effects_on_the_counters_two_players_put() {
    cr!("614.16", "616.1", "616.1e", "616.1f");
    // P1's 2 and P2's 3 wither damage. P0's Doubling Season, P1's Innkeeper's Talent (P1's part
    // only) and Vizier of Remedies or Pir: one less or one more, in the part P0 chooses. That
    // comes before the other two, after both or between them. Doubling Season can be chosen as
    // soon as an effect puts some of the counters, and doubles those.
    let [talent, season] = [OTHER, SEASON].map(pick_effect);
    for (fixed, part, amounts) in [
        (VIZIER, P1, [[4, 6], [7, 3], [6, 6]]),
        (VIZIER, P2, [[8, 4], [8, 2], [8, 4]]),
        (PIR, P1, [[12, 6], [9, 3], [10, 6]]),
        (PIR, P2, [[8, 8], [8, 4], [8, 8]]),
    ] {
        let (fix, part) = (pick_effect(fixed), in_part_of(part));
        for (script, second, [ones, twos]) in [
            ([&fix, &part, &season], OTHER, amounts[0]),
            ([&fix, &part, &talent], OTHER, amounts[0]),
            ([&talent, &season, &part], fixed, amounts[1]),
            ([&talent, &fix, &part], fixed, amounts[2]),
        ] {
            let mut s = withered(3);
            if fixed == VIZIER {
                vizier(&mut s, VIZIER, 23, P0);
            } else {
                pir(&mut s);
            }
            innkeepers_talent(&mut s, OTHER, 24, P1);
            s.step(vec![Event::damage(31, IT, 2), Event::damage(32, IT, 3)]);
            s.script(script.map(Clone::clone).to_vec());
            let out = s.run();
            let expected = vec![(P1, ones, true), (P2, twos, true)];
            assert_eq!(put(&out), expected, "{script:?}");
            assert_eq!(asked(&out), vec![vec![fixed, OTHER], vec![SEASON, second]]);
        }
    }
}

#[test]
fn a_part_halved_to_nothing_leaves_the_other_as_it_was() {
    cr!("614.16", "616.1f", "614.7");
    // 1 and 1 wither damage, with P1's Vorinclex: P1's is doubled, P2's halved to nothing. If
    // that comes first, what is left is still a result of damage, until P1's is doubled.
    for script in [vec![DOUBLE, SEASON], vec![DOUBLE, HALVE], vec![HALVE]] {
        let mut s = withered(3);
        vorinclex(&mut s, DOUBLE, 22, P1);
        s.step(vec![Event::damage(31, IT, 1), Event::damage(32, IT, 1)]);
        s.script(script.iter().map(|e| pick_effect(*e)).collect());
        let out = s.run();
        assert_eq!(put(&out), vec![(P1, 4, true)], "{script:?}");
        assert_eq!(asked(&out).len(), script.len());
        if script == [HALVE] {
            assert_eq!(out.applied(), vec![HALVE, DOUBLE, SEASON]);
        }
    }
}

#[test]
fn two_doubling_seasons_once_an_effect_puts_them() {
    cr!("614.16", "614.5", "616.1e");
    ruling!(
        "Doubling Season",
        "If there are two Doubling Seasons on the battlefield"
    );
    // A +2 loyalty ability with Pir: 3, and then each of them doubles.
    let mut s = game(2, Planeswalker);
    pir(&mut s);
    doubling_season(&mut s, 11, 26, P0);
    s.step(vec![not_an_effect("loyalty", 2)]);
    let out = s.run();
    assert_eq!(count(&out, IT, "loyalty"), 12);
    assert_eq!(asked(&out), vec![vec![SEASON, 12]]);
}

#[test]
fn json_forms_of_tokens_created_as_a_cost() {
    cr!("614.16");
    // `effect_only` is left out for "If one or more tokens would be created".
    let run = |effect_only: &str, by_effect: &str| -> serde_json::Value {
        let input = format!(
            r#"{{
  "state": {{"players": [{{"id": 0}}, {{"id": 1}}], "objects": []}},
  "effects": [{{"id": 1, "controller": 0, "origin": {{"kind": "resolved"}},
               "pattern": {{"kind": "create_tokens", "controller": "you"{effect_only}}},
               "action": {{"kind": "modify_count", "multiply": 2, "add": 0}}}}],
  "steps": [[{{"kind": "create_tokens", "controller": 0, "count": 1{by_effect}}}]]
}}"#
        );
        let out = run_json(&input).unwrap();
        let out: serde_json::Value = serde_json::from_str(&out).unwrap();
        let mut events = out["groups"][0].as_array().unwrap().clone();
        events.retain(|e| e["kind"] == "create_tokens");
        serde_json::json!([events[0]["count"], events[0]["by_effect"]])
    };
    let (effects, cost) = (r#", "effect_only": true"#, r#", "by_effect": false"#);
    for (effect_only, by_effect, expected) in [
        (effects, cost, serde_json::json!([1, false])),
        ("", cost, serde_json::json!([2, true])),
        (effects, "", serde_json::json!([2, true])),
        ("", "", serde_json::json!([2, true])),
    ] {
        assert_eq!(run(effect_only, by_effect), expected);
    }
}

#[test]
fn json_forms_of_parts_an_effect_puts() {
    cr!("614.16");
    // The Talent of the test above, from the text: in the output the event isn't an effect's, and
    // the part that is says so.
    let input = |parts: &str, by_effect: &str| {
        format!(
            r#"{{
  "state": {{"players": [{{"id": 0}}, {{"id": 1}}, {{"id": 2}}],
            "objects": [{{"id": 10, "owner": 0, "controller": 0, "chars": {{"types": ["creature"]}}}}]}},
  "effects": [{{"id": 1, "controller": 1, "origin": {{"kind": "resolved"}},
               "pattern": {{"kind": "put_counters", "by": "you"}},
               "action": {{"kind": "modify_count", "multiply": 2, "add": 0}}}}],
  "steps": [[{{"kind": "put_counters", "target": {{"object": 10}}, "counter": "-1/-1",
              "by_effect": {by_effect}, "parts": {parts}}}]]
}}"#
        )
    };
    let run = |parts, by_effect| -> serde_json::Value {
        let out = run_json(&input(parts, by_effect)).unwrap();
        serde_json::from_str::<serde_json::Value>(&out).unwrap()["groups"][0][0].clone()
    };
    let event = |by_effect: bool, amount: u32, parts: serde_json::Value| {
        serde_json::json!({"kind": "put_counters", "target": {"object": 10}, "counter": "-1/-1",
            "amount": amount, "by_effect": by_effect, "by": null, "parts": parts})
    };
    let mixed = serde_json::json!([{"by": 1, "amount": 4, "by_effect": true},
                                   {"by": 2, "amount": 3}]);
    assert_eq!(
        run(
            r#"[{"by": 1, "amount": 2}, {"by": 2, "amount": 3}]"#,
            "false"
        ),
        event(false, 7, mixed.clone())
    );
    // In the input either way of saying it will do; the output has the one.
    let other = r#"[{"by": 1, "amount": 2}, {"by": 2, "amount": 3, "by_effect": false}]"#;
    assert_eq!(run(other, "true"), event(false, 7, mixed));
    // All of them put by an effect: only the event says so.
    let all = r#"[{"by": 1, "amount": 2}, {"by": 2, "amount": 3, "by_effect": true}]"#;
    let plain = serde_json::json!([{"by": 1, "amount": 4}, {"by": 2, "amount": 3}]);
    assert_eq!(run(all, "false"), event(true, 7, plain));
}
