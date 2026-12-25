//! Situations Magic Online got wrong (docs/other-engines/index.tsv, source mtgo) that the
//! tests first named for them didn't play: written by the check of those tests
//! (docs/agents/reports/other-engines-spot-check.md).

use crate::r_p081_common::player_counters;
use crate::r_p163_common::{reveals, shuffles};
use crate::r_s01_common::{attack_with, creatures, stack_library, supported, tokens, with_subtype};
use crate::r_s02_common::{can_cast, destroy, target_candidates};
use crate::r_s06_common::{
    activate_containing, attach_new, attached_to, damage, give_control, has_kw,
};
use crate::r_s17_common::transform;
use crate::r_s20_common::tap_for_mana;
use crate::r_s25_common::{cast_new, change_copy_targets, name_now, spell_copies, targets_of};
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::CardType;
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
    interp!("copys-new-targets-keep-the-unchanged-ones-legal");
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
    // Nine don't lose the game; the tenth does.
    assert!(!t.has_lost(P2));
    t.g.add_counters(pl(P2), "poison", 1, None);
    t.settle();
    assert!(t.has_lost(P2));
}

#[test]
fn gornogs_trigger_targets_a_creature_of_the_player_attacked() {
    cr!("115.1d", "603.3d", "508.3a");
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
    // name. Your opponents can't cast spells with the chosen name." Ancestral Recall and
    // Reanimate are cards of their own too, which few formats allow; Have a Bite isn't.
    for (card, spell, land) in [
        (
            "Emeritus of Ideation // Ancestral Recall",
            "Ancestral Recall",
            "Island",
        ),
        ("Grave Researcher // Reanimate", "Reanimate", "Swamp"),
        ("Adventurous Eater // Have a Bite", "Have a Bite", "Swamp"),
    ] {
        supported(card);
        for name in [spell, "Shock"] {
            let mut t = TestGame::new(2);
            t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
            let council = t.enter(P0, "Council of the Absolute");
            assert_eq!(t.obj_now(council).choices.card_name.as_deref(), Some(name));
            // The Emeritus and the Eater enter prepared; Grave Researcher becomes prepared at
            // the beginning of its controller's upkeep with three creature cards in the graveyard.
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
    cr!("725.1d", "725.1f", "514.3", "514.3a");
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
        // Something P0 could do with priority: "{T}: This creature deals 1 damage to any target."
        t.battlefield(P0, "Prodigal Pyromancer");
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

#[test]
fn awaken_the_maelstroms_copy_is_its_controllers_whoever_draws_and_owns_the_original() {
    cr!("111.2", "608.2d", "707.2");
    ruling!(
        "Invasion of Alara // Awaken the Maelstrom",
        "two targets: the player who will draw cards and the permanent an opponent controls that will be destroyed"
    );
    supported("Invasion of Alara // Awaken the Maelstrom");
    // "Target player draws two cards. You may put an artifact card from your hand onto the
    // battlefield. Create a token that's a copy of a permanent you control. Distribute three
    // +1/+1 counters among one, two, or three creatures you control. Destroy target permanent an
    // opponent controls." P1 draws, P0's Giant belongs to P1, and P2's Bears are destroyed.
    let mut t = game_of(3);
    let giant = t.battlefield(P1, "Hill Giant");
    give_control(&mut t, giant, P0);
    let bears = t.battlefield(P2, "Grizzly Bears");
    t.answer_choose(P0, &[pl(P2)]);
    let siege = t.enter(P0, "Invasion of Alara // Awaken the Maelstrom");
    t.resolve_all();
    let hands = [P0, P1, P2].map(|p| t.hand_size(p));
    let axe = t.battlefield(P0, "Bonesplitter");
    damage(&mut t, axe, 7, siege);
    t.clear_answers();
    t.answer_yes(P0, true);
    t.answer_yes(P0, false);
    t.answer_targets(P0, &[pl(P1)]);
    t.answer_targets(P0, &[obj(bears)]);
    t.answer_choose(P0, &[obj(giant)]);
    t.resolve_all();
    assert_eq!([P0, P1, P2].map(|p| tokens(&t, p).len()), [1, 0, 0]);
    let copy = tokens(&t, P0)[0];
    assert_eq!(name_now(&t, copy), "Hill Giant");
    assert_eq!(t.obj(copy).owner, P0);
    assert_eq!(t.counters(copy, "+1/+1") + t.counters(giant, "+1/+1"), 3);
    let drawn = [hands[0], hands[1] + 2, hands[2]];
    assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), drawn);
    assert!(!t.on_battlefield(bears));
}

#[test]
fn zuko_uses_up_his_four_modes_and_has_them_all_again_once_he_has_returned() {
    cr!("700.2b", "603.3c", "400.7");
    ruling!(
        "Zuko, Conflicted",
        "When Zuko, Conflicted is under an opponent's control, his triggered ability will trigger in their first main phase"
    );
    supported("Zuko, Conflicted");
    // "At the beginning of your first main phase, choose one that hasn't been chosen and you lose
    // 2 life — • Draw a card. • Put a +1/+1 counter on Zuko. • Add {R}. • Exile Zuko, then return
    // him to the battlefield under an opponent's control." The last one resolves, or Stifle
    // counters it.
    for countered in [false, true] {
        let mut t = game_of(2);
        let zuko = t.battlefield(P0, "Zuko, Conflicted");
        for mode in [2, 1, 0, 3] {
            t.advance_to(P0, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![mode]));
            t.settle();
            let hand = t.hand_size(P0);
            if mode == 3 && countered {
                let ability = *t.g.stack.last().unwrap();
                cast_new(&mut t, P1, "Stifle", &[obj(ability)]);
            }
            t.resolve_all();
            let got = (
                t.hand_size(P0) - hand,
                t.g.player(P0).mana_pool.count(ManaType::R),
                t.counters(zuko, "+1/+1"),
            );
            // (Zuko returned is a new object, without the counter.)
            let expected = match mode {
                2 => (0, 1, 0),
                1 => (0, 0, 1),
                0 => (1, 0, 1),
                _ => (0, 0, u32::from(countered)),
            };
            assert_eq!(got, expected, "mode {mode}, {countered}");
        }
        assert_eq!(t.life(P0), if countered { 14 } else { 12 });
        let p = if countered { P0 } else { P1 };
        assert_eq!(t.obj_now(zuko).controller, p);
        // The same Zuko has no mode left: no ability and no life lost. The new one has all four.
        t.advance_to(p, Step::Upkeep);
        t.advance_to(p, Step::PrecombatMain);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(!countered));
        t.resolve_all();
        assert_eq!(t.life(p), if countered { 14 } else { 18 });
        let offered: Vec<Vec<usize>> = t
            .asked()
            .into_iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseModes { available, .. } => Some(available),
                _ => None,
            })
            .collect();
        let mut expected = vec![vec![0, 1, 2, 3], vec![0, 1, 3], vec![0, 3], vec![3]];
        if !countered {
            expected.push(vec![0, 1, 2, 3]);
        }
        assert_eq!(offered, expected);
        t.advance_to(p, Step::End);
        assert!(!t.has_lost(P0) && !t.has_lost(P1));
    }
}

#[test]
fn rohirrim_chargers_sees_every_creature_exerted_and_none_that_isnt() {
    cr!("701.43a", "701.43d", "508.1g");
    ruling!(
        "Trueheart Twins",
        "These abilities trigger when you exert that creature or any other creature you control."
    );
    supported("Rohirrim Chargers");
    supported("Trueheart Twins");
    // Both 4/4 with "You may exert this creature as it attacks." The Chargers: "Whenever you exert
    // a creature, reveal cards from the top of your library until you reveal an Equipment card. Put
    // that card onto the battlefield attached to that creature, then put the rest on the bottom of
    // your library in a random order." The Twins: "Whenever you exert a creature, creatures you
    // control get +1/+0 until end of turn."
    for attacker in [0, 1] {
        for exert in [true, false] {
            let mut t = game_of(2);
            let mine = ["Rohirrim Chargers", "Trueheart Twins"].map(|n| t.battlefield(P0, n));
            let attacker = mine[attacker];
            let library = stack_library(&mut t, P0, &["Forest", "Bonesplitter", "Island"]);
            t.answer_yes(P0, exert);
            t.attack(&[(attacker, pl(P1))], &[]);
            let axe = library[1];
            assert_eq!(attached_to(&t, axe), exert.then_some(obj(attacker)));
            let top = if exert { library[2] } else { library[0] };
            assert_eq!(t.g.library_top(P0), Some(top));
            // 4 damage, or 4 + 2 (Bonesplitter) + 1 (the Twins).
            assert_eq!(t.life(P1), if exert { 13 } else { 16 });
            // It doesn't untap in P0's next untap step, but in the one after that.
            for tapped in [exert, false] {
                t.advance_to(P1, Step::Upkeep);
                t.advance_to(P0, Step::Upkeep);
                assert_eq!(t.obj(attacker).tapped, tapped);
            }
        }
    }
}

#[test]
fn sirocco_shows_the_whole_hand_and_takes_only_cards_that_are_both_blue_and_instants() {
    cr!("701.20a", "118.12a");
    supported("Sirocco");
    // "Target player reveals their hand. For each blue instant card revealed this way, that player
    // discards that card unless they pay 4 life." Opt is one, and so is Electrolyze, {1}{U}{R};
    // Divination is a blue sorcery, Shock a red instant.
    for pays in [false, true] {
        let mut t = game_of(2);
        let hand = ["Opt", "Electrolyze", "Divination", "Shock"].map(|n| t.hand(P1, n));
        t.answer_yes(P1, pays);
        t.answer_yes(P1, pays);
        cast_new(&mut t, P0, "Sirocco", &[pl(P1)]);
        t.resolve_all();
        let mut shown = reveals(&t, P1);
        shown.sort();
        assert_eq!(shown, hand);
        let kept = hand.map(|id| t.zone(id) == Zone::Hand(P1));
        assert_eq!(kept, [pays, pays, true, true]);
        assert_eq!(t.life(P1), if pays { 12 } else { 20 });
    }
}

#[test]
fn kitesail_larcenists_treasures_keep_their_supertypes_and_have_only_the_mana_ability() {
    cr!("205.1a", "205.4b", "613.1f", "115.6");
    ruling!(
        "Kitesail Larcenist",
        "They will retain any supertypes they had."
    );
    supported("Kitesail Larcenist");
    // "When this creature enters, for each player, choose up to one other target artifact or
    // creature that player controls. For as long as this creature remains on the battlefield, the
    // chosen permanents become Treasure artifacts with "{T}, Sacrifice this artifact: Add one mana
    // of any color" and lose all other abilities." P0 chooses nothing of their own, P1's Akroma
    // (legendary, with seven abilities) and P2's Sol Ring.
    let mut t = game_of(3);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let akroma = t.battlefield(P1, "Akroma, Angel of Wrath");
    let giant = t.battlefield(P1, "Hill Giant");
    let ring = t.battlefield(P2, "Sol Ring");
    let from = t.asked().len();
    for targets in [vec![], vec![obj(akroma)], vec![obj(ring)]] {
        t.answer_targets(P0, &targets);
    }
    t.enter(P0, "Kitesail Larcenist");
    t.resolve_all();
    let offered = target_candidates(&t, P0, from);
    let theirs = vec![obj(akroma), obj(giant)];
    assert_eq!(offered, [vec![obj(bears)], theirs, vec![obj(ring)]]);
    assert_eq!([bears, giant].map(|id| t.pt(id)), [(2, 2), (3, 3)]);
    assert!([bears, giant]
        .iter()
        .all(|id| t.obj(*id).is(CardType::Creature)));
    for (id, legendary) in [(akroma, true), (ring, false)] {
        let c = &t.obj(id).chars;
        let types: Vec<CardType> = c.card_types.iter().collect();
        assert_eq!(types, [CardType::Artifact]);
        assert_eq!(c.subtypes.to_vec(), ["Treasure"]);
        assert_eq!(c.is_legendary(), legendary);
        assert_eq!(c.abilities.len(), 1);
    }
    assert!(tap_for_mana(&mut t, P1, akroma, "Add one mana"));
    assert_eq!(t.g.player(P1).mana_pool.total(), 1);
    assert_eq!(t.zone(akroma), Zone::Graveyard(P1));
}

#[test]
fn memory_shuffles_the_library_of_a_player_with_an_empty_graveyard() {
    cr!("701.24d", "702.127a");
    supported("Commit // Memory");
    // "Aftermath. Each player shuffles their hand and graveyard into their library, then draws
    // seven cards." Memory itself is on the stack: P0 has one card in hand, P1 nothing at all.
    let mut t = game_of(2);
    let memory = t.graveyard(P0, "Commit // Memory");
    t.hand(P0, "Grizzly Bears");
    t.lands(P0, "Island", 6);
    let aftermath = CastMethod::Keyword(KeywordKind::Aftermath);
    t.cast(P0, memory).method(aftermath).go();
    assert_eq!([P0, P1].map(|p| t.graveyard_size(p)), [0, 0]);
    assert_eq!([P0, P1].map(|p| shuffles(&t, p)), [0, 0]);
    let libraries = [P0, P1].map(|p| t.library_size(p));
    t.resolve_all();
    assert_eq!([P0, P1].map(|p| shuffles(&t, p)), [1, 1]);
    assert_eq!([P0, P1].map(|p| t.hand_size(p)), [7, 7]);
    let left = [libraries[0] + 1 - 7, libraries[1] - 7];
    assert_eq!([P0, P1].map(|p| t.library_size(p)), left);
    assert_eq!(t.zone(memory), Zone::Exile);
}

#[test]
fn break_outs_creature_attacks_at_once_and_has_haste_only_that_turn() {
    cr!("702.10b", "611.2a", "514.2");
    supported("Break Out");
    // "You may reveal a creature card from among them. If that card has mana value 2 or less, you
    // may put it onto the battlefield and it gains haste until end of turn."
    let mut t = game_of(2);
    let bears = stack_library(&mut t, P0, &["Shock", "Grizzly Bears"])[1];
    t.answer_choose(P0, &[obj(bears)]);
    t.answer_yes(P0, true);
    cast_new(&mut t, P0, "Break Out", &[]);
    t.resolve_all();
    assert!(t.on_battlefield(bears) && has_kw(&t, bears, KeywordKind::Haste));
    let attacker = t.g.current(bears);
    t.attack(&[(attacker, pl(P1))], &[]);
    assert_eq!(t.life(P1), 18);
    t.advance_to(P1, Step::Upkeep);
    assert!(!has_kw(&t, bears, KeywordKind::Haste));
}

#[test]
fn evidence_collected_for_an_opponents_card_triggers_only_the_collectors_monitor() {
    cr!("701.59a", "109.5");
    ruling!(
        "Surveillance Monitor",
        "Surveillance Monitor's last ability triggers whenever you collect evidence for any reason"
    );
    supported("Surveillance Monitor");
    supported("Outrageous Robbery");
    supported("Vitu-Ghazi Inspector");
    // Outrageous Robbery: "Target opponent exiles the top X cards of their library face down. You
    // may look at and play those cards for as long as they remain exiled." P0 casts P1's
    // Inspector: "As an additional cost to cast this spell, you may collect evidence 6." The
    // Monitor: "Whenever you collect evidence, create a 1/1 colorless Thopter artifact creature
    // token with flying."
    for watcher in [P0, P1] {
        let mut t = game_of(2);
        let monitor = t.battlefield(watcher, "Surveillance Monitor");
        let inspector = stack_library(&mut t, P1, &["Vitu-Ghazi Inspector"])[0];
        t.lands(P0, "Swamp", 3);
        let robbery = t.hand(P0, "Outrageous Robbery");
        t.cast(P0, robbery).x(1).target(P1).go();
        t.resolve_all();
        let exiled = t.g.current(inspector);
        assert_eq!(t.zone(exiled), Zone::Exile);
        let wurms = [P0, P1].map(|p| t.graveyard(p, "Craw Wurm"));
        t.lands(P0, "Forest", 2);
        t.answer_choose(P0, &[obj(wurms[0])]);
        t.answer_targets(P0, &[obj(monitor)]);
        t.cast(P0, exiled).kicked(true).go();
        // The evidence comes from P0's graveyard.
        assert_eq!(t.zone(wurms[0]), Zone::Exile);
        assert_eq!(t.zone(wurms[1]), Zone::Graveyard(P1));
        t.resolve_all();
        // "When this creature enters, if evidence was collected, put a +1/+1 counter on target
        // creature and you gain 2 life."
        assert_eq!(t.obj_now(inspector).controller, P0);
        assert_eq!((t.counters(monitor, "+1/+1"), t.life(P0)), (1, 22));
        let thopters = [P0, P1].map(|p| with_subtype(&t, p, "Thopter").len());
        assert_eq!(thopters, if watcher == P0 { [1, 0] } else { [0, 0] });
    }
}

#[test]
fn creatures_without_abilities_have_none_while_and_after_they_enter_from_a_graveyard() {
    cr!("611.2e", "611.3c", "614.12", "613.1f");
    ruling!(
        "Xu-Ifit, Osteoharmonist",
        "If it has an ability that causes it to enter tapped, it will lose that ability before it can apply."
    );
    supported("Xu-Ifit, Osteoharmonist");
    supported("Portal to Phyrexia");
    supported("Dress Down");
    // Xu-Ifit: "Return target creature card from your graveyard to the battlefield. It's a
    // Skeleton in addition to its other types and has no abilities." Portal to Phyrexia: "At the
    // beginning of your upkeep, put target creature card from a graveyard onto the battlefield
    // under your control. It's a Phyrexian in addition to its other types." Dress Down:
    // "Creatures lose all abilities."
    let xu = ("Xu-Ifit, Osteoharmonist", "Skeleton");
    let portal = ("Portal to Phyrexia", "Phyrexian");
    for ((source, subtype), dress_down, enters, later) in [
        (xu, "never", false, false),
        (portal, "before", false, false),
        (portal, "after", true, false),
        (portal, "never", true, true),
    ] {
        // "When this creature enters, draw a card." "This creature enters tapped." "Whenever
        // another creature enters, you gain 1 life." "Other creatures you control get +1/+1."
        for name in [
            "Elvish Visionary",
            "Diregraf Ghoul",
            "Soul Warden",
            "Benalish Marshal",
        ] {
            let mut t = game_of(2);
            let card = t.graveyard(P0, name);
            let permanent = t.battlefield(P0, source);
            if source == "Portal to Phyrexia" {
                t.advance_to(P0, Step::Upkeep);
                t.answer_targets(P0, &[obj(card)]);
            } else {
                t.activate(P0, permanent, 0, &[obj(card)]).unwrap();
            }
            if dress_down == "before" {
                t.battlefield(P0, "Dress Down");
            }
            let hand = t.hand_size(P0);
            t.resolve_all();
            assert!(t.obj_now(card).chars.has_subtype(subtype));
            if dress_down == "after" {
                t.battlefield(P0, "Dress Down");
            }
            let bears = t.enter(P0, "Grizzly Bears");
            t.resolve_all();
            let got = (
                t.hand_size(P0) - hand,
                t.obj_now(card).tapped,
                t.life(P0),
                t.pt(bears).0,
            );
            let expected = (
                usize::from(enters && name == "Elvish Visionary"),
                enters && name == "Diregraf Ghoul",
                20 + i32::from(later && name == "Soul Warden"),
                2 + i32::from(later && name == "Benalish Marshal"),
            );
            assert_eq!(got, expected, "{name}, {source}, Dress Down {dress_down}");
        }
    }
}

#[test]
fn volraths_shapeshifter_has_the_types_color_and_mana_cost_of_the_top_creature_card() {
    cr!("612.6");
    ruling!(
        "Volrath's Shapeshifter",
        "this card uses the listed characteristics, including color and any other types"
    );
    supported("Volrath's Shapeshifter");
    // "As long as the top card of your graveyard is a creature card, this creature has the full
    // text of that card and has the text "{2}: Discard a card." (This creature has that card's
    // name, mana cost, color, types, abilities, power, and toughness.)" With Divination on top
    // it's itself again, as P1's is, whose graveyard is empty.
    let mut t = game_of(2);
    let shifter = t.battlefield(P0, "Volrath's Shapeshifter");
    for (top, like) in [
        ("Ornithopter", "Ornithopter"),
        ("Divination", "Volrath's Shapeshifter"),
        ("Akroma, Angel of Wrath", "Akroma, Angel of Wrath"),
    ] {
        t.graveyard(P0, top);
        let real = t.battlefield(P1, like);
        t.g.recompute();
        let [it, real] = [shifter, real].map(|id| t.obj(id).chars.clone());
        assert_eq!(it.name, like);
        assert_eq!(it.mana_cost, real.mana_cost, "{like}");
        assert_eq!(it.colors, real.colors, "{like}");
        assert_eq!(it.supertypes, real.supertypes, "{like}");
        assert_eq!(it.card_types, real.card_types, "{like}");
        assert_eq!(it.subtypes, real.subtypes, "{like}");
    }
}

#[test]
fn inkfathom_witch_changes_neither_blocked_attackers_nor_blockers_nor_creatures_at_home() {
    cr!("509.1h", "613.4b", "514.2");
    ruling!(
        "Inkfathom Witch",
        "is a creature that attacked and wasn't blocked"
    );
    supported("Inkfathom Witch");
    // "{2}{U}{B}: Each unblocked creature has base power and toughness 4/1 until end of turn."
    let mut t = game_of(2);
    let witch = t.battlefield(P0, "Inkfathom Witch");
    let free = t.battlefield(P0, "Hill Giant");
    let blocked = t.battlefield(P0, "Hill Giant");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let home = [P0, P1].map(|p| t.battlefield(p, "Grizzly Bears"));
    for land in ["Island", "Swamp", "Wastes", "Wastes"] {
        t.battlefield(P0, land);
    }
    let attackers = [witch, free, blocked].map(|id| (id, pl(P1)));
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(attackers.to_vec()),
    );
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(wurm, blocked)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.activate(P0, witch, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!([witch, free].map(|id| t.pt(id)), [(4, 1), (4, 1)]);
    let others = [blocked, wurm, home[0], home[1]].map(|id| t.pt(id));
    assert_eq!(others, [(3, 3), (6, 4), (2, 2), (2, 2)]);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 12);
    // Until end of turn.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!([witch, free].map(|id| t.pt(id)), [(1, 1), (3, 3)]);
}
