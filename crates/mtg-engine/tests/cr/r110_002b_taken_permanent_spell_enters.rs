//! CR 110.2b, 400.7a, 608.3a: a permanent spell another player gained control of (Commandeer,
//! Aethersnatch, Perplexing Chimera) becomes a permanent that player controls, and enters as
//! one: replacement effects see it enter under that player's control (CR 614.12), who is the
//! "you" of its text (CR 109.5) and makes the choices for it before it enters (CR 614.12a;
//! register `entering-would-be-controller-chooses`). Its controller by default is still the
//! player who cast it. Found reviewing item `research-settled-1`, point 2 (Mox Diamond, whose
//! own effect replaces its entering, taken with Commandeer): the caster chose, and the
//! caster's Grumgully gave it a counter.

use crate::r614_audit_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// A game of `players` in which it's P1's main phase, with `mine` (P1's) and `theirs`
/// (P0's) on the battlefield.
fn game(players: usize, mine: &[&str], theirs: &[&str]) -> TestGame {
    let mut t = TestGame::new(players);
    for (p, cards) in [(P1, mine), (P0, theirs)] {
        for c in cards {
            supported(c);
            t.battlefield(p, c);
        }
    }
    t.set_step(P1, Step::PrecombatMain);
    t
}

/// P1 casts `spell` and P0 gains control of it with `with` ("Gain control of target
/// spell."). The spell is still on the stack.
fn take(t: &mut TestGame, spell: &str, with: &str) -> ObjectId {
    let id = cast(t, P1, spell, &[]);
    cast(t, P0, with, &[obj(id)]);
    t.resolve();
    assert_eq!(t.obj_now(id).zone, Zone::Stack);
    assert_eq!(t.obj_now(id).controller, P0, "{with} takes {spell}");
    id
}

/// Who chose anything but what to do with priority since `from` decisions were asked (also what
/// they weren't asked, as there was one possible answer).
fn asked_since(t: &TestGame, from: usize) -> Vec<PlayerId> {
    let since = t.offered_since(from);
    let choice = |(_, d): &&(PlayerId, Decision)| !matches!(d, Decision::Priority { .. });
    since.iter().filter(choice).map(|(p, _)| *p).collect()
}

#[test]
fn replacement_effects_see_a_taken_permanent_spell_enter_under_its_new_controllers_control() {
    cr!("110.2b", "608.3a", "614.12", "122.6a");
    ruling!(
        "Doubling Season",
        "Planeswalkers will enter with double the normal number of loyalty counters."
    );
    // Grumgully, the Generous: "Each other non-Human creature you control enters with an
    // additional +1/+1 counter on it." Doubling Season: "If an effect would put one or more
    // counters on a permanent you control, it puts twice that many ..." Only P0's do
    // anything for a spell P0 took from P1.
    let counters = |spell: &str, kind: &str, others: [&[&str]; 2]| {
        let mut t = game(2, others[0], others[1]);
        let id = take(&mut t, spell, "Aethersnatch");
        t.resolve_all();
        assert!(t.on_battlefield(id), "{spell}");
        assert_eq!(t.obj_now(id).controller, P0, "{spell}");
        t.counters(t.g.current(id), kind)
    };
    let grumgully: &[&str] = &["Grumgully, the Generous"];
    assert_eq!(counters("Grizzly Bears", "+1/+1", [grumgully, &[]]), 0);
    assert_eq!(counters("Grizzly Bears", "+1/+1", [&[], grumgully]), 1);
    let season: &[&str] = &["Doubling Season"];
    assert_eq!(counters("Jace Beleren", "loyalty", [season, &[]]), 3);
    assert_eq!(counters("Jace Beleren", "loyalty", [&[], season]), 6);
    // Manglehorn: "Artifacts your opponents control enter tapped."
    for (others, tapped) in [
        ([&["Manglehorn"][..], &[]], true),
        ([&[], &["Manglehorn"]], false),
    ] {
        let mut t = game(2, others[0], others[1]);
        let ring = take(&mut t, "Sol Ring", "Commandeer");
        t.resolve_all();
        assert_eq!(t.obj_now(ring).controller, P0);
        assert_eq!(t.obj_now(ring).tapped, tapped, "{others:?}");
    }
}

#[test]
fn the_player_who_took_a_permanent_spell_makes_the_choices_for_it_as_it_enters() {
    cr!("110.2b", "109.5", "614.12a", "608.3a");
    interp!("entering-would-be-controller-chooses");
    ruling!(
        "Perplexing Chimera",
        "After the ability resolves, you control the spell. Any instance of “you” in that spell’s text now refers to you"
    );
    // P0's Perplexing Chimera: "Whenever an opponent casts a spell, you may exchange control
    // of this creature and that spell." Voice of All: "As this creature enters, choose a
    // color."
    supported("Perplexing Chimera");
    let mut t = game(2, &[], &["Perplexing Chimera"]);
    let chimera = t.named_on_battlefield("Perplexing Chimera")[0];
    t.answer_yes(P0, true);
    let voice = cast(&mut t, P1, "Voice of All", &[]);
    t.resolve();
    assert_eq!(t.obj_now(voice).controller, P0);
    assert_eq!(t.obj_now(chimera).controller, P1);
    let from = t.asked().len();
    t.resolve_all();
    assert!(t.on_battlefield(voice));
    assert!(t.obj_now(voice).choices.color.is_some());
    assert_eq!(asked_since(&t, from), [P0], "the color");

    // Clone: "You may have this creature enter as a copy of any creature on the
    // battlefield."
    let mut t = game(2, &["Runeclaw Bear"], &["Raging Goblin"]);
    let clone = take(&mut t, "Clone", "Aethersnatch");
    let goblin = t.named_on_battlefield("Raging Goblin")[0];
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(goblin)]);
    let from = t.asked().len();
    t.resolve_all();
    assert_eq!(t.obj_now(clone).chars.name.as_str(), "Raging Goblin");
    assert!(asked_since(&t, from).iter().all(|p| *p == P0));

    // Thunder-Thrash Elder: "Devour 3 (As this creature enters, you may sacrifice any number
    // of creatures.)": P0's, never P1's.
    let mut t = game(2, &["Runeclaw Bear"], &["Raging Goblin"]);
    let elder = take(&mut t, "Thunder-Thrash Elder", "Aethersnatch");
    let goblin = t.named_on_battlefield("Raging Goblin")[0];
    t.answer_choose(P0, &[obj(goblin)]);
    t.resolve_all();
    assert_eq!(plus_counters(&t, elder), 3);
    assert!(t.in_graveyard(P0, "Raging Goblin"));
    assert_eq!(t.named_on_battlefield("Runeclaw Bear").len(), 1);

    // Copy Enchantment entering as a copy of Pacifism ("Enchant creature"): P0 chooses what
    // it enchants (CR 303.4f).
    let mut t = game(2, &["Runeclaw Bear"], &["Raging Goblin"]);
    let bear = t.named_on_battlefield("Runeclaw Bear")[0];
    let goblin = t.named_on_battlefield("Raging Goblin")[0];
    let pacifism = t.battlefield(P1, "Pacifism");
    assert!(t.g.attach(pacifism, obj(goblin)));
    let copy = take(&mut t, "Copy Enchantment", "Commandeer");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(pacifism)]);
    t.answer_choose(P0, &[obj(bear)]);
    let from = t.asked().len();
    t.resolve_all();
    assert_eq!(t.obj_now(copy).chars.name.as_str(), "Pacifism");
    assert_eq!(t.obj_now(copy).attached_to, Some(obj(bear)));
    assert!(asked_since(&t, from).iter().all(|p| *p == P0));
}

#[test]
fn the_player_who_took_a_permanent_spell_puts_the_counters_it_enters_with_on_it() {
    cr!("110.2b", "122.6a");
    ruling!(
        "All Will Be One",
        "a permanent you control entering the battlefield with counters"
    );
    // All Will Be One: "Whenever you put one or more counters on a permanent or player, this
    // enchantment deals that much damage to target opponent, creature an opponent controls,
    // or planeswalker an opponent controls."
    let all: &[&str] = &["All Will Be One"];
    for (others, damage) in [([all, &[]], 0), ([&[], all], 3)] {
        let mut t = game(2, others[0], others[1]);
        take(&mut t, "Jace Beleren", "Aethersnatch");
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.answer_targets(P1, &[Entity::Player(P0)]);
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - damage);
        assert_eq!(t.life(P0), 20);
    }
}

#[test]
fn riot_is_given_and_chosen_by_the_player_who_took_the_creature_spell() {
    cr!("110.2b", "614.12", "614.12a", "702.136a");
    interp!("entering-would-be-controller-chooses");
    // Rhythm of the Wild: "Nontoken creatures you control have riot."
    for (others, riot) in [
        ([&["Rhythm of the Wild"][..], &[]], false),
        ([&[], &["Rhythm of the Wild"][..]], true),
    ] {
        let mut t = game(2, others[0], others[1]);
        let bears = take(&mut t, "Grizzly Bears", "Aethersnatch");
        // Not the counter: haste.
        t.answer_yes(P0, false);
        t.answer_yes(P1, false);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(plus_counters(&t, bears), 0);
        let haste = t.obj_now(bears).chars.has_keyword(KeywordKind::Haste);
        assert_eq!(haste, riot);
        let asked: &[PlayerId] = if riot { &[P0] } else { &[] };
        assert_eq!(asked_since(&t, from), asked);
    }
}

#[test]
fn the_player_who_took_mox_diamond_may_discard_a_land_card_for_it() {
    cr!("110.2b", "109.5", "614.6", "616.1");
    interp!("entering-would-be-controller-chooses");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Commandeer",
        "After Commandeer resolves, you control the targeted spell. Any instance of \"you\" in that spell's text now refers to you"
    );
    // P0 takes P1's Mox Diamond, with P1's Manglehorn ("Artifacts your opponents control
    // enter tapped.") on the battlefield and a land card in each hand. P0 orders the two
    // effects and may discard a land card; without the discard it's put into its owner's
    // graveyard.
    for discards in [true, false] {
        for first in [0, 1] {
            let mut t = game(2, &["Manglehorn"], &[]);
            let mox = take(&mut t, "Mox Diamond", "Commandeer");
            let island = t.hand(P0, "Island");
            t.hand(P1, "Swamp");
            pick_replacements(&mut t, P0, &[first]);
            t.answer_yes(P0, discards);
            t.answer_yes(P1, true);
            t.answer_choose(P0, &[obj(island)]);
            let from = t.asked().len();
            t.resolve_all();
            assert!(asked_since(&t, from).iter().all(|p| *p == P0));
            assert_eq!(replacement_choices(&t).len(), 1);
            assert!(t.in_hand(P1, "Swamp"));
            assert_eq!(t.in_graveyard(P0, "Island"), discards);
            if discards {
                assert!(t.on_battlefield(mox));
                assert_eq!(t.obj_now(mox).controller, P0);
                assert!(t.obj_now(mox).tapped, "{first}");
            } else {
                assert_eq!(t.zone(mox), Zone::Graveyard(P1));
            }
        }
    }
}

#[test]
fn a_taken_permanent_is_its_casters_again_once_the_player_who_took_it_leaves_the_game() {
    cr!("110.2b", "800.4a");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Sudden Substitution",
        "In a multiplayer game, if the controller of one of the objects leaves the game after Sudden Substitution resolves, the effect that gave them control of the spell or permanent expires."
    );
    // P0 exchanges control of a Raging Goblin and P1's spell. Mox Diamond, which enters by
    // its own "put this artifact onto the battlefield" as P0 discards a land card, is by
    // default its caster's as much as Sol Ring is.
    for spell in ["Sol Ring", "Mox Diamond"] {
        let mut t = game(3, &[], &["Raging Goblin"]);
        let goblin = t.named_on_battlefield("Raging Goblin")[0];
        let id = cast(&mut t, P1, spell, &[]);
        cast(&mut t, P0, "Sudden Substitution", &[obj(id), obj(goblin)]);
        t.resolve();
        assert_eq!(t.obj_now(goblin).controller, P1);
        let island = t.hand(P0, "Island");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(island)]);
        t.resolve_all();
        assert!(t.on_battlefield(id), "{spell}");
        assert_eq!(t.obj_now(id).controller, P0, "{spell}");
        assert_eq!(t.in_graveyard(P0, "Island"), spell == "Mox Diamond");
        t.g.player_loses(P0);
        t.settle();
        assert!(t.on_battlefield(id), "{spell}");
        assert_eq!(t.obj_now(id).controller, P1, "{spell}");
        assert!(!t.g.is_live(goblin), "it left with P0");
    }
}

#[test]
fn a_taken_creature_that_phased_out_is_its_casters_once_the_player_who_took_it_has_left() {
    cr!("110.2b", "702.26d", "702.26n", "800.4a");
    // P0 took P1's Grizzly Bears as they were cast, and P2 has them phase out (Reality Ripple:
    // "Target artifact, creature, or land phases out."). They're still P0's until P0 leaves
    // the game and the effect that gave P0 control ends.
    let mut t = game(3, &[], &[]);
    let bears = take(&mut t, "Grizzly Bears", "Aethersnatch");
    t.resolve_all();
    let bears = t.g.current(bears);
    cast(&mut t, P2, "Reality Ripple", &[obj(bears)]);
    t.resolve_all();
    assert!(t.g.obj(bears).phased_out);
    assert_eq!(t.g.obj(bears).controller, P0);
    t.g.player_loses(P0);
    t.settle();
    assert!(t.g.is_live(bears) && t.g.obj(bears).phased_out);
    assert_eq!(t.g.obj(bears).controller, P1);
    // P0's next turn would have begun after P2's: they phase in in P1's untap step after it.
    t.advance_to(P2, Step::Upkeep);
    assert!(t.g.obj(bears).phased_out);
    t.advance_to(P1, Step::Upkeep);
    assert!(!t.g.obj(bears).phased_out);
    assert_eq!(t.g.obj(bears).controller, P1);
}

#[test]
fn a_taken_spell_whose_caster_left_the_game_still_enters_under_the_player_who_took_it() {
    cr!("110.2b", "800.4a", "800.4b");
    // P1 casts P2's Runeclaw Bear, exiled with Gonti, Lord of Luxury, and P0 takes the
    // spell. P1 leaves the game: the spell is P0's and P2 owns the card, so it stays, and
    // it enters under P0's control, not under that of a player who has left.
    supported("Gonti, Lord of Luxury");
    let mut t = game(3, &[], &[]);
    let bear = t.library_top(P2, "Runeclaw Bear");
    t.answer_targets(P1, &[Entity::Player(P2)]);
    t.answer_choose(P1, &[obj(bear)]);
    t.enter(P1, "Gonti, Lord of Luxury");
    t.settle();
    t.resolve_all();
    assert_eq!(t.zone(bear), Zone::Exile);
    t.lands(P1, "Forest", 2);
    let exiled = t.g.current(bear);
    let spell = t.cast(P1, exiled).go();
    cast(&mut t, P0, "Aethersnatch", &[obj(spell)]);
    t.resolve();
    assert_eq!(t.obj_now(bear).controller, P0);
    t.g.player_loses(P1);
    t.resolve_all();
    assert!(t.on_battlefield(bear), "{}", t.dump_log());
    assert_eq!(t.obj_now(bear).controller, P0);
    assert_eq!(t.obj_now(bear).owner, P2);
}

#[test]
fn a_creature_spell_stays_the_player_who_took_its_through_gather_specimens() {
    cr!("110.2b", "400.7a", "614.12", "110.2");
    interp!("taken-spell-stays-with-its-taker");
    // P0 takes P1's Grizzly Bears, then P1 or P2 casts Gather Specimens ("If a creature
    // would enter under an opponent's control this turn, it enters under your control
    // instead."): the Bears are P0's, and enter as P0's (P0's Grumgully gives them a
    // counter). By default they're the caster of Gather Specimens', who has them once P0
    // leaves the game.
    for caster in [P1, P2] {
        let mut t = game(3, &[], &["Grumgully, the Generous"]);
        let bears = take(&mut t, "Grizzly Bears", "Aethersnatch");
        cast(&mut t, caster, "Gather Specimens", &[]);
        t.resolve();
        assert_eq!(t.obj_now(bears).zone, Zone::Stack);
        t.resolve_all();
        assert!(t.on_battlefield(bears));
        assert_eq!(t.obj_now(bears).controller, P0, "{caster}");
        assert_eq!(plus_counters(&t, bears), 1, "{caster}");
        t.g.player_loses(P0);
        t.settle();
        assert!(t.on_battlefield(bears));
        assert_eq!(t.obj_now(bears).controller, caster);
    }
}

#[test]
fn a_spell_that_enters_under_an_opponents_control_stays_with_the_player_who_took_it() {
    cr!("110.2b", "400.7a", "614.12a");
    interp!("taken-spell-stays-with-its-taker");
    interp!("entering-would-be-controller-chooses");
    // "This enchantment enters under the control of an opponent of your choice." P0 took the
    // spell: P0 chooses one (P2), who controls it once P0 has left the game.
    for (spell, with) in [
        ("Captive Audience", "Commandeer"),
        ("Xantcha, Sleeper Agent", "Aethersnatch"),
    ] {
        let mut t = game(3, &[], &[]);
        let id = take(&mut t, spell, with);
        t.answer_choose(P0, &[Entity::Player(P2)]);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(asked_since(&t, from), [P0], "{spell}");
        assert!(t.on_battlefield(id), "{spell}");
        assert_eq!(t.obj_now(id).controller, P0, "{spell}");
        t.g.player_loses(P0);
        t.settle();
        assert!(t.on_battlefield(id), "{spell}");
        assert_eq!(t.obj_now(id).controller, P2, "{spell}");
    }
}

#[test]
fn a_taken_spell_desertion_counters_doesnt_become_its_takers_permanent() {
    cr!("110.2a", "400.7", "701.6a");
    // Desertion: "Counter target spell. If an artifact or creature spell is countered this
    // way, put that card onto the battlefield under your control instead of into its owner's
    // graveyard." The spell P0 took from P1 doesn't resolve, so there's no permanent it
    // becomes for P0 to go on controlling (110.2b, 400.7a): the card enters under the control
    // of the player who cast Desertion, as Manglehorn ("Artifacts your opponents control enter
    // tapped.") sees too.
    for (deserter, tapped) in [(P2, [true, false]), (P1, [true, true]), (P0, [false, true])] {
        for (manglehorn, tapped) in [(P0, tapped[0]), (P2, tapped[1])] {
            let mut t = game(3, &[], &[]);
            t.battlefield(manglehorn, "Manglehorn");
            supported("Desertion");
            let id = take(&mut t, "Sol Ring", "Aethersnatch");
            cast(&mut t, deserter, "Desertion", &[obj(id)]);
            t.resolve_all();
            assert!(t.on_battlefield(id));
            let what = format!("{deserter:?}'s Desertion, {manglehorn:?}'s Manglehorn");
            assert_eq!(t.obj_now(id).controller, deserter, "{what}");
            assert_eq!(t.obj_now(id).tapped, tapped, "{what}");
            // Nor does it change hands when P0 leaves the game.
            if deserter != P0 {
                t.g.player_loses(P0);
                t.settle();
                assert!(t.on_battlefield(id), "{what}");
                assert_eq!(t.obj_now(id).controller, deserter, "{what}");
            }
        }
    }
}

#[test]
fn the_player_whose_desertion_countered_a_taken_spell_makes_the_choices_for_the_card() {
    cr!("109.5", "110.2a", "614.12a", "701.6a");
    interp!("entering-would-be-controller-chooses");
    // P2's Desertion counters the Mox Diamond P0 took from P1 ("If this artifact would enter,
    // you may discard a land card instead. ..."): it would enter under P2's control, so P2 may
    // discard a land card for it, and P2 orders its effect with the one of P0's Manglehorn
    // ("Artifacts your opponents control enter tapped."). Neither the player who took the
    // spell nor the one who cast it is asked anything.
    for discards in [true, false] {
        for first in [0, 1] {
            let mut t = game(3, &[], &["Manglehorn"]);
            supported("Desertion");
            let mox = take(&mut t, "Mox Diamond", "Aethersnatch");
            t.hand(P0, "Swamp");
            t.hand(P1, "Swamp");
            let island = t.hand(P2, "Island");
            cast(&mut t, P2, "Desertion", &[obj(mox)]);
            pick_replacements(&mut t, P2, &[first]);
            t.answer_yes(P0, true);
            t.answer_yes(P1, true);
            t.answer_yes(P2, discards);
            t.answer_choose(P2, &[obj(island)]);
            let from = t.asked().len();
            t.resolve_all();
            let asked = asked_since(&t, from);
            assert!(
                !asked.is_empty() && asked.iter().all(|p| *p == P2),
                "{asked:?}"
            );
            assert!(t.in_hand(P0, "Swamp") && t.in_hand(P1, "Swamp"));
            assert_eq!(t.in_graveyard(P2, "Island"), discards);
            if discards {
                assert!(t.on_battlefield(mox));
                assert_eq!(t.obj_now(mox).controller, P2);
                assert!(t.obj_now(mox).tapped, "{first}");
            } else {
                assert_eq!(t.zone(mox), Zone::Graveyard(P1));
            }
        }
    }
}
