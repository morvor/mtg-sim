//! CR 614.17b: "If an event can't happen, a player can't choose to pay a cost that includes
//! that event." "You may [do something]. If you do" is such a cost (CR 118.12), so a player
//! can't destroy a permanent with indestructible for it, nor have a player whose life total
//! can't change lose life. An event that's only replaced is chosen all the same (CR 118.11).

use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Whether `p` was asked a yes/no question.
fn asked_whether(t: &TestGame, p: PlayerId) -> bool {
    let yes_no = |(q, d): &(PlayerId, Decision)| *q == p && matches!(d, Decision::YesNo { .. });
    t.asked().iter().any(yes_no)
}

#[test]
fn an_artifact_with_indestructible_cant_be_destroyed_as_a_cost() {
    cr!("614.17b", "118.11", "118.12", "608.2d", "702.12b", "701.19a");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // Floral Spuzzem (2/2): "Whenever this creature attacks and isn't blocked, you may destroy
    // target artifact defending player controls. If you do, this creature assigns no combat
    // damage this turn." P0 says yes, if asked.
    for (artifact, jar, asked, destroyed, life) in [
        ("Sol Ring", false, true, true, 20),
        // "Indestructible": P0 can't choose to destroy it, so the Spuzzem deals its 2 damage.
        ("Darksteel Ingot", false, false, false, 18),
        // Welding Jar's "Regenerate target artifact" replaces the destruction P0 chose.
        ("Sol Ring", true, true, false, 20),
    ] {
        let what = format!("{artifact}, regenerating: {jar}");
        let mut t = TestGame::new(2);
        let spuzzem = t.battlefield(P0, "Floral Spuzzem");
        let a = t.battlefield(P1, artifact);
        if jar {
            let jar = t.battlefield(P1, "Welding Jar");
            t.activate(P1, jar, 0, &[Entity::Object(a)])
                .expect("regenerates it");
            t.resolve_all();
        }
        t.answer_targets(P0, &[Entity::Object(a)]);
        t.answer_yes(P0, true);
        t.attack(&[(spuzzem, Entity::Player(P1))], &[]);
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(asked_whether(&t, P0), asked, "{what}: {}", t.dump_log());
        assert_eq!(!t.on_battlefield(a), destroyed, "{what}");
        assert_eq!(t.life(P1), life, "{what}: {}", t.dump_log());
        assert_eq!(t.obj_now(a).tapped, jar, "{what}: tapped as it regenerates");
    }
}

#[test]
fn a_player_whose_life_total_cant_change_cant_lose_life_as_a_cost() {
    cr!("614.17b", "118.12", "119.8", "608.2d");
    ruling!(
        "Platinum Emperion",
        "Spells and abilities that would normally cause you to gain or lose life still resolve, but the life-gain or life-loss part simply has no effect."
    );
    // P1 or P2 controls a Platinum Emperion: "Your life total can't change."
    for (emperion, able) in [(P2, true), (P1, false)] {
        // Ob Nixilis, the Fallen: "Landfall — Whenever a land you control enters, you may have
        // target player lose 3 life. If you do, put three +1/+1 counters on Ob Nixilis."
        let mut t = TestGame::new(3);
        t.battlefield(emperion, "Platinum Emperion");
        let ob = t.battlefield(P0, "Ob Nixilis, the Fallen");
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.answer_yes(P0, true);
        t.enter(P0, "Swamp");
        t.resolve_all();
        let (life, counters) = if able { (17, 3) } else { (20, 0) };
        assert_eq!(asked_whether(&t, P0), able, "{}", t.dump_log());
        assert_eq!(t.life(P1), life, "{}", t.dump_log());
        assert_eq!(t.counters(ob, counters::PLUS1), counters);
        // Bloodchief Ascension: "Whenever a card is put into an opponent's graveyard from
        // anywhere, if this enchantment has three or more quest counters on it, you may have
        // that player lose 2 life. If you do, you gain 2 life."
        let mut t = TestGame::new(3);
        t.battlefield(emperion, "Platinum Emperion");
        let quest = t.battlefield(P0, "Bloodchief Ascension");
        t.g.add_counters(Entity::Object(quest), "quest", 3, None);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_yes(P0, true);
        t.g.destroy(bears, None);
        t.resolve_all();
        let lives = if able { (22, 18) } else { (20, 20) };
        assert_eq!((t.life(P0), t.life(P1)), lives, "{}", t.dump_log());
    }
}

#[test]
fn a_player_whose_life_total_cant_change_sacrifices_for_choice_of_damnations() {
    cr!("614.17b", "118.12", "119.8");
    // "Target opponent chooses a number. You may have that player lose that much life. If you
    // don't, that player sacrifices all but that many permanents of their choice." P1 has a
    // Platinum Emperion and three Swamps. P0 can't have them lose 1 life; they can lose 0.
    for (number, asked, left) in [(1, false, 1), (0, true, 4)] {
        let mut t = TestGame::new(2);
        let emperion = t.battlefield(P1, "Platinum Emperion");
        t.lands(P1, "Swamp", 3);
        t.lands(P0, "Swamp", 6);
        let spell = t.hand(P0, "Choice of Damnations");
        t.answer(P1, DecisionKind::Number, Answer::Number(number));
        t.answer_yes(P0, true);
        t.answer_choose(P1, &[Entity::Object(emperion)]);
        t.set_step(P0, Step::PrecombatMain);
        t.cast(P0, spell).target(P1).go();
        t.resolve_all();
        assert_eq!(asked_whether(&t, P0), asked, "{number}: {}", t.dump_log());
        let mine = |o: &&ObjectId| t.obj_now(**o).controller == P1;
        assert_eq!(
            t.g.battlefield.iter().filter(mine).count(),
            left,
            "{number}"
        );
        assert!(t.on_battlefield(emperion) && t.life(P1) == 20);
    }
}
