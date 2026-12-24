//! Counters several players put on one permanent or player at the same time are one event,
//! with a part for each player (decided by the user, Dec 23; register
//! `damage-counters-put-by-different-players-one-event`): the wither and infect damage of
//! both opponents' creatures in a Two-Headed Giant game, the counters each player puts on the
//! permanent they chose (Eye of Doom), and those of a creature whose tribute was paid.

use crate::r_residue_counters_common::{asked_since, enter_together};
use crate::r_s01_common::{custom_card, supported};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// A Two-Headed Giant game in which P0 attacked with Craw Wurm (6/4), and `blockers` (P2's
/// and P3's) blocked it and dealt it their damage; `setup` first. P0 chooses `part` when asked
/// whose counters a change is made to. The game, the Wurm, and whether P0 was asked.
fn wurm_blocked(
    blockers: [&str; 2],
    part: PlayerId,
    setup: impl FnOnce(&mut TestGame),
) -> (TestGame, ObjectId, bool) {
    let mut t = crate::r_p044_common::two_headed_giant();
    setup(&mut t);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let a = t.battlefield(P2, blockers[0]);
    let b = t.battlefield(P3, blockers[1]);
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(wurm, Entity::Player(P2))]),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    let decider = t.g.primary_player(P2);
    t.answer(
        decider,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(a, wurm), (b, wurm)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    let from = t.asked().len();
    t.answer_choose(P0, &[Entity::Player(part)]);
    t.advance_to(P0, Step::CombatDamage);
    let asked = asked_since(&t, from).iter().any(|(p, d)| {
        *p == P0
            && matches!(d, Decision::ChooseEntities { candidates, .. }
                if *candidates == [Entity::Player(P2), Entity::Player(P3)])
    });
    (t, wurm, asked)
}

/// The numbers of counters put on `target` by each event of this turn, by player.
fn puts(t: &TestGame, target: Entity) -> Vec<Vec<(PlayerId, u32)>> {
    let on_it = |e: &&Event| matches!(e, Event::CountersAdded { target: x, .. } if *x == target);
    let shares = |e: &Event| {
        let shares = e.counters_put().into_iter();
        shares.map(|s| (s.by.expect("a player"), s.n)).collect()
    };
    t.g.turn_events.iter().filter(on_it).map(shares).collect()
}

#[test]
fn vizier_of_remedies_takes_one_counter_from_what_two_players_put_at_once() {
    cr!("120.3d", "614.5", "616.1", "805.10d");
    interp!("damage-counters-put-by-different-players-one-event");
    interp!("fixed-change-to-several-players-counters-in-one-chosen-part");
    ruling!(
        "Vizier of Remedies",
        "Its effect doesn’t apply separately for each creature dealing damage."
    );
    supported("Vizier of Remedies");
    supported("Septic Rats");
    // P2's and P3's Septic Rats (2/2, infect): 2 + 2 minus one, from the part P0 chooses.
    for (part, theirs) in [(P2, [1, 2]), (P3, [2, 1])] {
        let (t, wurm, asked) = wurm_blocked(["Septic Rats"; 2], part, |t| {
            t.battlefield(P0, "Vizier of Remedies");
        });
        assert!(asked, "{}", t.dump_log());
        assert_eq!(t.counters(wurm, counters::MINUS1), 3);
        assert_eq!(
            puts(&t, Entity::Object(wurm)),
            [vec![(P2, theirs[0]), (P3, theirs[1])]]
        );
    }
    // With two Viziers, two fewer.
    let (t, wurm, _) = wurm_blocked(["Septic Rats"; 2], P2, |t| {
        t.battlefield(P0, "Vizier of Remedies");
        t.battlefield(P0, "Vizier of Remedies");
    });
    assert_eq!(t.counters(wurm, counters::MINUS1), 2);
}

#[test]
fn winding_constrictor_adds_one_counter_to_what_two_players_put_at_once() {
    cr!("120.3b", "120.3d", "614.5");
    interp!("damage-counters-put-by-different-players-one-event");
    interp!("fixed-change-to-several-players-counters-in-one-chosen-part");
    supported("Winding Constrictor");
    let (t, wurm, asked) = wurm_blocked(["Blight Mamba"; 2], P3, |t| {
        t.battlefield(P0, "Winding Constrictor");
    });
    assert!(asked, "{}", t.dump_log());
    assert_eq!(t.counters(wurm, counters::MINUS1), 3);
    assert_eq!(puts(&t, Entity::Object(wurm)), [vec![(P2, 1), (P3, 2)]]);
}

#[test]
fn vorinclex_changes_each_players_part_of_the_counters() {
    cr!("120.3d", "122.6a", "614.5", "616.1");
    interp!("damage-counters-put-by-different-players-one-event");
    ruling!(
        "Vorinclex, Monstrous Raider",
        "cares deeply about who is putting the counters on the permanent or player"
    );
    supported("Vorinclex, Monstrous Raider");
    let vorinclex = |p: PlayerId| {
        move |t: &mut TestGame| {
            t.battlefield(p, "Vorinclex, Monstrous Raider");
        }
    };
    // P2's doubles P2's own part and leaves that of P3, a teammate, alone.
    let (t, wurm, asked) = wurm_blocked(["Septic Rats"; 2], P2, vorinclex(P2));
    assert!(!asked);
    assert_eq!(puts(&t, Entity::Object(wurm)), [vec![(P2, 4), (P3, 2)]]);
    // P0's halves each opponent's part, rounded down: nothing's left of the Mamba's one.
    let (t, wurm, _) = wurm_blocked(["Septic Rats"; 2], P2, vorinclex(P0));
    assert_eq!(puts(&t, Entity::Object(wurm)), [vec![(P2, 1), (P3, 1)]]);
    let (t, wurm, _) = wurm_blocked(["Septic Rats", "Blight Mamba"], P2, vorinclex(P0));
    assert_eq!(puts(&t, Entity::Object(wurm)), [vec![(P2, 1)]]);
}

#[test]
fn triggers_on_counters_see_one_event_and_each_player_their_own_part() {
    cr!("120.3d", "122.6a", "603.2c");
    interp!("damage-counters-put-by-different-players-one-event");
    interp!("fixed-change-to-several-players-counters-in-one-chosen-part");
    for c in ["Hapatra, Vizier of Poisons", "Nest of Scarabs"] {
        supported(c);
    }
    supported("Wickersmith's Tools");
    supported("Flourishing Defenses");
    // The Vizier takes the only counter P2's Mamba would put: P2's Hapatra ("Whenever you
    // put one or more -1/-1 counters on a creature") doesn't trigger, P3's does.
    let count = |t: &TestGame, name: &str, p: PlayerId| {
        let named = t.named_on_battlefield(name);
        named
            .iter()
            .filter(|o| t.g.obj(**o).controller == p)
            .count()
    };
    let (mut t, wurm, _) = wurm_blocked(["Blight Mamba"; 2], P2, |t| {
        t.battlefield(P0, "Vizier of Remedies");
        t.battlefield(P2, "Hapatra, Vizier of Poisons");
        t.battlefield(P3, "Hapatra, Vizier of Poisons");
    });
    assert_eq!(puts(&t, Entity::Object(wurm)), [vec![(P3, 1)]]);
    t.resolve_all();
    let snakes = (count(&t, "Snake Token", P2), count(&t, "Snake Token", P3));
    assert_eq!(snakes, (0, 1), "{}", t.dump_log());
    // Nest of Scarabs creates as many Insects as its controller's part; Wickersmith's Tools
    // ("one or more -1/-1 counters are put on a creature") triggers once, Flourishing
    // Defenses ("a -1/-1 counter is put") for each of the three.
    t = wurm_blocked(["Septic Rats", "Blight Mamba"], P2, |t| {
        t.battlefield(P2, "Nest of Scarabs");
        t.battlefield(P3, "Nest of Scarabs");
        t.battlefield(P0, "Wickersmith's Tools");
        t.battlefield(P1, "Flourishing Defenses");
        t.answer_yes(P1, true);
        t.answer_yes(P1, true);
        t.answer_yes(P1, true);
    })
    .0;
    t.resolve_all();
    assert_eq!(
        (count(&t, "Insect Token", P2), count(&t, "Insect Token", P3)),
        (2, 1)
    );
    let tools = t.named_on_battlefield("Wickersmith's Tools")[0];
    assert_eq!(t.counters(tools, "charge"), 1, "{}", t.dump_log());
    assert_eq!(count(&t, "Elf Warrior Token", P1), 3);
}

/// P2's and P3's creatures (Blight Mamba and Septic Rats) attack P0, whose permanents are
/// `with`; the poison counters each put on P0.
fn poisoned(with: &str) -> (TestGame, Vec<Vec<(PlayerId, u32)>>) {
    supported(with);
    let mut t = crate::r_p044_common::two_headed_giant();
    t.battlefield(P0, with);
    let a = t.battlefield(P2, "Blight Mamba");
    let b = t.battlefield(P3, "Septic Rats");
    t.set_step(P2, Step::BeginningOfCombat);
    let decl = [a, b].map(|c| (c, Entity::Player(P0)));
    let decider = t.g.primary_player(P2);
    t.answer(
        decider,
        DecisionKind::Attackers,
        Answer::Attackers(decl.to_vec()),
    );
    t.answer_choose(P0, &[Entity::Player(P3)]);
    t.advance_to(P2, Step::CombatDamage);
    let puts = puts(&t, Entity::Player(P0));
    (t, puts)
}

#[test]
fn poison_counters_two_players_give_at_once_are_one_event() {
    cr!("120.3b", "614.5");
    interp!("damage-counters-put-by-different-players-one-event");
    interp!("fixed-change-to-several-players-counters-in-one-chosen-part");
    // Melira, the Living Cure: "If you would get one or more poison counters, instead you get
    // one poison counter and you can't get additional poison counters this turn." P3's, as P0
    // chooses.
    let (_, puts) = poisoned("Melira, the Living Cure");
    assert_eq!(puts, [vec![(P3, 1)]]);
    // Winding Constrictor: "If you would get one or more counters, you get that many plus one
    // of each of those kinds of counters instead." (1 and 2.)
    let (_, puts) = poisoned("Winding Constrictor");
    assert_eq!(puts, [vec![(P2, 1), (P3, 3)]]);
}

#[test]
fn doom_counters_two_players_put_on_one_permanent_are_one_event() {
    cr!("101.4", "608.2e", "614.5", "122.7");
    interp!("damage-counters-put-by-different-players-one-event");
    ruling!(
        "Eye of Doom",
        "Then the doom counters are put on all the chosen permanents simultaneously."
    );
    supported("Eye of Doom");
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    let watch = t.custom(
        P0,
        custom_card(
            "Doom Watch",
            "Artifact",
            "{1}",
            None,
            "When the second doom counter is put on this artifact, you gain 1 life.\nWhenever one or more counters are put on this artifact, you gain 10 life.",
        ),
        Zone::Battlefield,
    );
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Winding Constrictor");
    // P0 chooses the Bears, P1 and P2 the Watch: its two counters plus one, P2's as P0
    // chooses, and the Bears' own plus one.
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.answer_choose(P1, &[Entity::Object(watch)]);
    t.answer_choose(P2, &[Entity::Object(watch)]);
    t.answer_choose(P0, &[Entity::Player(P2)]);
    enter_together(&mut t, &[(P0, "Eye of Doom")]);
    t.settle();
    t.resolve_all();
    assert_eq!(t.counters(bears, "doom"), 2, "{}", t.dump_log());
    assert_eq!(t.counters(watch, "doom"), 3, "{}", t.dump_log());
    assert_eq!(puts(&t, Entity::Object(watch)), [vec![(P1, 1), (P2, 2)]]);
    // Each ability triggered once.
    assert_eq!(t.life(P0), 31, "{}", t.dump_log());
}

#[test]
fn counters_a_creature_enters_with_are_put_in_one_event_whoever_puts_them() {
    cr!("122.6", "122.6a", "603.2c", "702.104a");
    interp!("damage-counters-put-by-different-players-one-event");
    interp!("entering-counters-one-event");
    supported("Enduring Scalelord");
    // Master Biomancer has P0 put two counters on Fanatic of Xenagos, and P1 pays its tribute
    // of one. Enduring Scalelord: "Whenever one or more +1/+1 counters are put on another
    // creature you control, you may put a +1/+1 counter on this creature."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Master Biomancer");
    let lord = t.battlefield(P0, "Enduring Scalelord");
    t.answer_yes(P1, true);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    let fanatic = enter_together(&mut t, &[(P0, "Fanatic of Xenagos")])[0];
    t.settle();
    t.resolve_all();
    assert_eq!(puts(&t, Entity::Object(fanatic)), [vec![(P0, 2), (P1, 1)]]);
    assert_eq!(t.counters(lord, counters::PLUS1), 1, "{}", t.dump_log());
}
