//! Situations Magic Online got wrong (docs/other-engines/index.tsv, source mtgo) that the
//! tests first named for them didn't play: written by the check of those tests
//! (docs/agents/reports/other-engines-spot-check.md).

use crate::r_p081_common::player_counters;
use crate::r_p144_common::on_top;
use crate::r_p163_common::shuffles;
use crate::r_s01_common::{attack_with, creatures, supported, tokens, with_subtype};
use crate::r_s02_common::{can_cast, destroy, target_candidates};
use crate::r_s06_common::{activate_containing, attach_new, damage};
use crate::r_s17_common::transform;
use crate::r_s25_common::{cast_new, change_copy_targets, name_now, spell_copies, targets_of};
use mtg_engine::decision::{Action, Answer};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::*;

fn game_of(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

#[test]
fn new_targets_for_gaeas_blessing_are_another_player_and_cards_of_that_players_graveyard() {
    cr!("115.7d", "707.10c", "608.2b");
    ruling!(
        "Gaea's Blessing",
        "If Gaea's Blessing has no legal target cards in a graveyard, either because its targets became illegal or because you didn't choose any, the target player shuffles their library."
    );
    supported("Gaea's Blessing");
    // "Target player shuffles up to three target cards from their graveyard into their library.
    // Draw a card." P0 casts it for P1 and P1's Bears, then copies it or chooses new targets
    // for it.
    for changer in ["Twincast", "Redirect"] {
        for (gone, new_card) in [(false, true), (false, false), (true, false)] {
            let what = format!("{changer}, {gone}, {new_card}");
            let mut t = game_of(2);
            let bears = t.graveyard(P1, "Grizzly Bears");
            let giant = t.graveyard(P0, "Hill Giant");
            let blessing = cast_new(&mut t, P0, "Gaea's Blessing", &[pl(P1), obj(bears)]);
            cast_new(&mut t, P0, changer, &[obj(blessing)]);
            if gone {
                t.g.exile_object(bears, None);
            }
            // The player becomes P0; the card P0's Giant, or it's left as it is.
            change_copy_targets(&mut t, P0, &[Some(pl(P0)), new_card.then_some(obj(giant))]);
            t.resolve();
            let spell = match changer {
                "Twincast" => spell_copies(&t)[0],
                _ => blessing,
            };
            // P1's Bears can't stay a target with P0 as the player if they're a legal one now:
            // then nothing changes. If they're gone they may stay, an illegal target.
            let changed = new_card || gone;
            let expected = match (changed, new_card) {
                (false, _) => [pl(P1), obj(bears)],
                (true, false) => [pl(P0), obj(bears)],
                (true, true) => [pl(P0), obj(giant)],
            };
            assert_eq!(targets_of(&t, spell), expected, "{what}");
            let hand = t.hand_size(P0);
            t.resolve();
            assert_eq!(t.hand_size(P0), hand + 1, "{what}");
            // Only the target player shuffles, and only a legal target goes along.
            let shuffled = if changed { [1, 0] } else { [0, 1] };
            assert_eq!([shuffles(&t, P0), shuffles(&t, P1)], shuffled, "{what}");
            let left = |card, p, moved| match moved {
                true => t.zone(card) != Zone::Graveyard(p),
                false => t.zone(card) == Zone::Graveyard(p),
            };
            assert!(left(giant, P0, new_card), "{what}");
            assert!(left(bears, P1, gone || !changed), "{what}");
            assert_eq!(t.zone(bears) == Zone::Exile, gone, "{what}");
        }
    }
}

#[test]
fn a_permanent_the_myriad_pools_made_a_copy_exiles_itself_and_returns_only_if_double_faced() {
    cr!("712.11a", "707.2", "702.167a");
    ruling!(
        "Nicol Bolas, the Ravager // Nicol Bolas, the Arisen",
        "If another permanent that isn't a double-faced card (such as Mirror Image) becomes a copy of Nicol Bolas, the Ravager, activating the ability to exile it and return it transformed will only exile it."
    );
    ruling!(
        "Tithing Blade // Consuming Sepulcher",
        "If a card that isn't a transforming double-faced card becomes a copy of a card with craft, it'll stay in exile if you activate the craft ability."
    );
    // "Whenever you cast a permanent spell using mana produced by The Myriad Pools, up to one
    // other target permanent you control becomes a copy of that spell until end of turn." Then
    // "Exile Nicol Bolas, then return him to the battlefield transformed", or craft. What
    // returns is the card itself.
    let spells: [(&str, &[&str], &[&str]); 2] = [
        (
            "Nicol Bolas, the Ravager // Nicol Bolas, the Arisen",
            &["Swamp", "Mountain", "Wastes"],
            &[
                "Island", "Swamp", "Mountain", "Wastes", "Wastes", "Wastes", "Wastes",
            ],
        ),
        (
            "Tithing Blade // Consuming Sepulcher",
            &["Swamp"],
            &["Swamp", "Swamp", "Swamp", "Swamp", "Swamp"],
        ),
    ];
    for (name, for_spell, for_ability) in spells {
        supported(name);
        for (copier, back) in [
            ("Delver of Secrets", Some("Insectile Aberration")),
            ("Hill Giant", None),
        ] {
            let mut t = game_of(2);
            let well = t.battlefield(P0, "The Everflowing Well // The Myriad Pools");
            transform(&mut t, well);
            let copier = t.battlefield(P0, copier);
            for land in for_spell {
                t.lands(P0, land, 1);
            }
            let card = t.hand(P0, name);
            t.answer_targets(P0, &[obj(copier)]);
            let spell = t.cast(P0, card).go();
            t.settle();
            t.resolve();
            t.g.recompute();
            let front = name.split(" // ").next().unwrap();
            assert_eq!(name_now(&t, copier), front);
            assert!(t.g.stack.contains(&spell));
            // The spell resolves; of two Nicol Bolases P0 keeps the copy (704.5j).
            t.answer_choose(P0, &[obj(copier)]);
            t.resolve_all();
            assert!(t.on_battlefield(copier), "{name}");
            for land in for_ability {
                t.lands(P0, land, 1);
            }
            let material = t.battlefield(P0, "Memnite");
            t.answer_choose(P0, &[obj(material)]);
            t.activate(P0, copier, 0, &[]).unwrap();
            t.resolve_all();
            match back {
                Some(back) => {
                    assert!(t.on_battlefield(copier), "{name}");
                    assert_eq!(name_now(&t, copier), back);
                }
                None => assert_eq!(t.zone(copier), Zone::Exile, "{name}"),
            }
        }
    }
}

#[test]
fn oath_of_teferi_lets_each_planeswalker_be_activated_twice() {
    cr!("606.3");
    ruling!(
        "Oath of Teferi",
        "you may activate the same ability of a planeswalker twice, or you may activate two different abilities of that planeswalker."
    );
    supported("Oath of Teferi");
    let mut t = game_of(2);
    t.battlefield(P0, "Oath of Teferi");
    // Jace: "+2: Each player draws a card." Ajani: "+1: You gain 2 life.", "−1: Put a +1/+1
    // counter on each creature you control. Those creatures gain vigilance until end of turn."
    let jace = t.battlefield(P0, "Jace Beleren");
    let ajani = t.battlefield(P0, "Ajani Goldmane");
    let bears = t.battlefield(P0, "Grizzly Bears");
    for (walker, ability) in [(jace, 0), (ajani, 0), (jace, 0), (ajani, 1)] {
        t.activate(P0, walker, ability, &[]).unwrap();
        t.resolve_all();
    }
    assert_eq!((t.hand_size(P0), t.life(P0)), (2, 22));
    assert_eq!(t.counters(bears, "+1/+1"), 1);
    for (walker, loyalty) in [(jace, 7), (ajani, 4)] {
        assert_eq!(t.counters(walker, "loyalty"), loyalty);
        assert!(t.activate(P0, walker, 0, &[]).is_err());
    }
}

#[test]
fn the_clues_of_wernogs_ability_draw_cards() {
    cr!("701.16a", "111.10f");
    supported("Wernog, Rider's Chaplain");
    // "When Wernog enters or leaves the battlefield, each opponent may investigate. Each
    // opponent who doesn't loses 1 life. You investigate X times, where X is one plus the
    // number of opponents who investigated this way."
    let mut t = game_of(3);
    t.answer_yes(P1, true);
    t.answer_yes(P2, false);
    t.enter(P0, "Wernog, Rider's Chaplain");
    t.resolve_all();
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 20, 19]);
    for (p, n) in [(P0, 2), (P1, 1), (P2, 0)] {
        let clues = with_subtype(&t, p, "Clue");
        assert_eq!(clues.len(), n);
        t.lands(p, "Wastes", 2 * n);
        for clue in clues {
            activate_containing(&mut t, p, clue, "Draw a card").unwrap();
            assert!(!t.on_battlefield(clue));
        }
        t.resolve_all();
        assert_eq!(t.hand_size(p), n);
    }
}

#[test]
fn vraska_asks_for_the_player_once_and_that_player_gets_the_poison_counters() {
    cr!("115.1c", "602.2b", "122.1f");
    supported("Vraska, Betrayal's Sting");
    // "−9: If target player has fewer than nine poison counters, they get a number of poison
    // counters equal to the difference."
    let mut t = game_of(3);
    let vraska = t.battlefield(P0, "Vraska, Betrayal's Sting");
    t.g.add_counters(obj(vraska), "loyalty", 5, None);
    for (p, n) in [(P1, 2), (P2, 3)] {
        t.g.add_counters(pl(p), "poison", n, None);
    }
    let from = t.asked().len();
    t.activate(P0, vraska, 2, &[pl(P2)]).unwrap();
    t.resolve_all();
    let targets = target_candidates(&t, P0, from);
    assert_eq!(targets, [vec![pl(P0), pl(P1), pl(P2)]]);
    let poison = [P0, P1, P2].map(|p| player_counters(&t, p, "poison"));
    assert_eq!(poison, [0, 2, 9]);
}

#[test]
fn gornogs_trigger_targets_a_creature_of_the_player_attacked() {
    cr!("115.1d", "603.3d", "508.1");
    supported("Gornog, the Red Reaper");
    // "Whenever one or more Warriors you control attack a player, target creature that player
    // controls becomes a Coward."
    let mut t = game_of(3);
    let gornog = t.battlefield(P0, "Gornog, the Red Reaper");
    let theirs = [P0, P1, P2].map(|p| t.battlefield(p, "Hill Giant"));
    let bears = t.battlefield(P2, "Grizzly Bears");
    let from = t.asked().len();
    t.answer_targets(P0, &[obj(bears)]);
    attack_with(&mut t, &[(gornog, pl(P2))]);
    t.resolve_all();
    let offered = target_candidates(&t, P0, from);
    assert_eq!(offered, [vec![obj(theirs[2]), obj(bears)]]);
    assert_eq!(with_subtype(&t, P2, "Coward"), [bears]);
    assert_eq!(with_subtype(&t, P0, "Coward").len(), 0);
    assert_eq!(with_subtype(&t, P1, "Coward").len(), 0);
}

#[test]
fn unscythe_attached_to_nothing_doesnt_trigger() {
    cr!("603.2", "301.5f");
    ruling!(
        "Unscythe, Killer of Kings",
        "Whenever a creature is put into a graveyard from the battlefield, check whether that creature had been dealt damage this turn by the creature that Unscythe is currently attached to."
    );
    supported("Unscythe, Killer of Kings");
    // The Bears, equipped with it, deal damage to a creature. That creature dies while Unscythe
    // is still attached, or once the Bears are gone.
    for attached in [true, false] {
        let mut t = game_of(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let unscythe = attach_new(&mut t, P0, "Unscythe, Killer of Kings", bears);
        let wall = t.battlefield(P1, "Wall of Stone");
        damage(&mut t, bears, 1, wall);
        if !attached {
            destroy(&mut t, bears);
            t.settle();
        }
        assert_eq!(t.obj_now(unscythe).attached_to.is_some(), attached);
        assert_eq!(t.stack_len(), 0);
        t.answer_yes(P0, true);
        destroy(&mut t, wall);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(attached));
        t.resolve_all();
        assert_eq!(with_subtype(&t, P0, "Zombie").len(), usize::from(attached));
        assert_eq!(t.zone(wall) == Zone::Exile, attached);
    }
}

#[test]
fn gluntchs_ability_with_two_players_left_goes_on() {
    cr!("608.2d", "800.4a");
    ruling!(
        "Gluntch, the Bestower",
        "If there are only two players in the game, you won't choose a third player, and no one will create Treasure tokens."
    );
    supported("Gluntch, the Bestower");
    // "At the beginning of your end step, choose a player. They put two +1/+1 counters on a
    // creature they control. Choose a second player to draw a card. Then choose a third player
    // to create two Treasure tokens."
    for left in [false, true] {
        let mut t = game_of(3);
        t.battlefield(P0, "Gluntch, the Bestower");
        let bears = t.battlefield(P1, "Grizzly Bears");
        if left {
            t.g.take_action(P2, Action::Concede);
            t.g.flush_events();
            t.settle();
        }
        let hand = t.hand_size(P0);
        for p in [P1, P0, P2] {
            t.answer_choose(P0, &[pl(p)]);
        }
        t.advance_to(P0, Step::End);
        t.settle();
        t.resolve_all();
        assert_eq!(t.counters(bears, "+1/+1"), 2);
        assert_eq!(t.hand_size(P0), hand + 1);
        let treasures = t.named_on_battlefield("Treasure Token").len();
        assert_eq!(treasures, if left { 0 } else { 2 });
        // The game goes on.
        t.clear_answers();
        t.advance_to(P1, Step::PrecombatMain);
        assert!(!t.has_lost(P0) && !t.has_lost(P1));
    }
}

#[test]
fn hallowed_moonlight_exiles_the_tokens_storms_copies_become() {
    cr!("614.1a", "707.10f", "702.40a");
    ruling!(
        "Hallowed Moonlight",
        "After Hallowed Moonlight resolves, if a creature token would be put onto the battlefield, it’s put into exile instead and then ceases to exist."
    );
    supported("Hallowed Moonlight");
    supported("Stormscale Scion");
    // "Until end of turn, if a creature would enter and it wasn't cast, exile it instead."
    for (before, scions) in [("Hallowed Moonlight", 1), ("Opt", 2)] {
        let mut t = game_of(2);
        cast_new(&mut t, P0, before, &[]);
        t.resolve_all();
        cast_new(&mut t, P0, "Stormscale Scion", &[]);
        t.settle();
        t.resolve();
        assert_eq!(spell_copies(&t).len(), 1, "storm copied it");
        t.resolve_all();
        let here = creatures(&t, P0);
        assert_eq!(here.len(), scions, "{before}");
        assert_eq!(tokens(&t, P0).len(), scions - 1, "{before}");
        // The token is in no zone at the end.
        assert!(t.g.exile.is_empty(), "{before}");
    }
}

#[test]
fn the_name_of_any_prepare_spell_can_be_chosen() {
    cr!("201.4", "201.4a", "201.4f", "723.5");
    ruling!(
        "Emeritus of Ideation // Ancestral Recall",
        "If an effect instructs you to choose a card name, you may choose the alternative prepare spell's name. Consider only the alternative characteristics to determine whether that is an appropriate name to choose."
    );
    supported("Council of the Absolute");
    // Council of the Absolute: "As this creature enters, choose a noncreature, nonland card
    // name. Your opponents can't cast spells with the chosen name." Both spells are cards
    // of their own too, and few formats allow those cards.
    for (card, spell, land) in [
        (
            "Emeritus of Ideation // Ancestral Recall",
            "Ancestral Recall",
            "Island",
        ),
        ("Grave Researcher // Reanimate", "Reanimate", "Swamp"),
    ] {
        supported(card);
        for name in [spell, "Shock"] {
            let mut t = TestGame::new(2);
            t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
            let council = t.enter(P0, "Council of the Absolute");
            assert_eq!(t.obj_now(council).choices.card_name.as_deref(), Some(name));
            // Emeritus of Ideation enters prepared; Grave Researcher becomes prepared at the
            // beginning of its controller's upkeep with three creature cards in the graveyard.
            for creature in ["Grizzly Bears", "Hill Giant", "Memnite"] {
                t.graveyard(P1, creature);
            }
            let creature = t.enter(P1, card);
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            t.advance_to(P1, Step::PrecombatMain);
            let copy = t.obj_now(creature).prepared.expect("prepared");
            assert_eq!(t.obj(copy).chars.name, spell);
            t.lands(P1, land, 1);
            assert_eq!(
                can_cast(&mut t, P1, copy, CastMethod::Normal),
                name != spell
            );
        }
    }
}

#[test]
fn after_days_undoing_nobody_gets_priority_unless_something_triggers_in_the_cleanup_step() {
    cr!("725.1d", "514.3", "514.3a");
    ruling!(
        "Day's Undoing",
        "If any triggered abilities do trigger during the process of ending the turn, they’re put onto the stack during the cleanup step. If this happens, players will have a chance to cast spells and activate abilities, then there will be another cleanup step before the turn ends."
    );
    supported("Day's Undoing");
    // Gnat Miser: "Each opponent's maximum hand size is reduced by one." Megrim: "Whenever an
    // opponent discards a card, this enchantment deals 2 damage to that player."
    for discards in [false, true] {
        let mut t = game_of(2);
        t.battlefield(P1, "Megrim");
        if discards {
            t.battlefield(P1, "Gnat Miser");
        }
        // Something P0 could do with priority.
        t.lands(P0, "Mountain", 1);
        on_top(&mut t, P0, &["Shock"]);
        cast_new(&mut t, P0, "Day's Undoing", &[]);
        t.resolve();
        let turn = t.g.turn.number;
        let (mut cleanups, mut priority) = (0, vec![]);
        for _ in 0..100 {
            let began = t.g.turn.stage == Stage::Begin;
            t.g.advance();
            if t.g.turn.number != turn {
                break;
            }
            assert_eq!(t.g.turn.step, Step::Cleanup);
            cleanups += usize::from(began);
            if t.g.turn.stage == Stage::Priority {
                priority.extend(t.g.turn.priority.filter(|p| !priority.contains(p)));
            }
        }
        assert_ne!(t.g.turn.number, turn, "the turn ended");
        let hand = if discards { 6 } else { 7 };
        assert_eq!(
            (t.hand_size(P0), t.life(P0)),
            (hand, if discards { 18 } else { 20 })
        );
        if discards {
            assert_eq!((cleanups, priority), (2, vec![P0, P1]));
        } else {
            assert_eq!((cleanups, priority), (1, vec![]));
        }
    }
}

#[test]
fn a_player_cant_see_an_opponents_number_as_they_choose_theirs_for_goblin_game() {
    cr!("101.4");
    ruling!(
        "Goblin Game",
        "write numbers on a piece of paper and reveal the numbers"
    );
    // "Each player hides at least one item, then all players reveal them simultaneously."
    supported("Goblin Game");
    let mut t = game_of(2);
    t.lands(P0, "Mountain", 7);
    let seen = crate::r_s01_common::watch(
        &mut t,
        P1,
        |d| matches!(d, mtg_engine::decision::Decision::ChooseNumber { .. }),
        |g| {
            let spell = *g.stack.last().unwrap();
            let shown = |to| mtg_engine::choices::choice_visible(g, spell, P0, to);
            let chosen = &g.obj(spell).choices.by_player;
            (chosen.iter().map(|c| c.0).collect(), shown(P0), shown(P1))
        },
    );
    t.answer(P0, DecisionKind::Number, Answer::Number(7));
    t.answer(P1, DecisionKind::Number, Answer::Number(3));
    cast_new(&mut t, P0, "Goblin Game", &[]);
    t.resolve_all();
    let seen: Vec<(Vec<PlayerId>, bool, bool)> = seen.lock().unwrap().clone();
    assert_eq!(seen, vec![(vec![P0], true, false)]);
    // P1 revealed the fewest: 3 life, then half of 17, rounded up.
    assert_eq!((t.life(P0), t.life(P1)), (13, 8));
}
