//! What our engine does at the readings the clean-room reference `mtg-replace-ref` marks
//! debatable (crates/mtg-replace-ref/README.md, "Readings where the rules leave room"),
//! and at the disagreements the comparison harness `mtg-replace-compare` found
//! (nversion-replacement-2; report docs/agents/reports/nversion-replacement-2.md).

use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P1 (two lands: a Forest and a Plains) plays Heart of Yavimaya against P0's Land
/// Equilibrium (P0 has two lands), applying first the effect at `first` of the order
/// offered (Land Equilibrium's first). Returns the game, Heart's card and the Forest.
fn heart_against_land_equilibrium(first: usize) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Land Equilibrium");
    t.lands(P0, "Plains", 2);
    let forest = t.battlefield(P1, "Forest");
    t.lands(P1, "Plains", 1);
    t.set_step(P1, Step::PrecombatMain);
    let heart = t.hand(P1, "Heart of Yavimaya");
    t.answer(P1, DecisionKind::Replacement, Answer::Index(first));
    t.answer_choose(P1, &[Entity::Object(forest)]);
    t.play_land(P1, heart).expect("play Heart of Yavimaya");
    t.resolve_all();
    (t, heart, forest)
}

#[test]
fn land_equilibrium_applied_after_heart_of_yavimaya_counts_the_forest_still_to_be_sacrificed() {
    // Reference reading 12: nothing has moved while the entry is worked out, whether or not
    // anything else enters with the land.
    cr!("616.1", "616.1f", "614.12a");
    interp!("entries-worked-out-before-anything-moves");
    ruling!(
        "Land Equilibrium",
        "If a land that would enter has its own \"If [this land] would enter\" replacement effect, the player who will control that land chooses which replacement effect to apply. After applying one, if the other one would still be applicable, it's then applied."
    );
    ruling!(
        "Heart of Yavimaya",
        "You have to sacrifice a forest before this card is put onto the battlefield"
    );
    // P1 controls two lands, as P0 does, until the Forest is sacrificed. Whichever effect is
    // applied first, Land Equilibrium applies: P1 sacrifices the Forest for Heart, and a land
    // after Heart entered.
    for first in [0, 1] {
        let (t, _, forest) = heart_against_land_equilibrium(first);
        let orders: Vec<_> = (t.asked().into_iter())
            .filter_map(|(p, d)| match d {
                Decision::ChooseReplacement { options } => Some((p, options)),
                _ => None,
            })
            .collect();
        assert_eq!(orders.len(), 1, "{orders:?}");
        assert!(orders[0].1[0].starts_with("Land Equilibrium"), "{orders:?}");
        assert!(!t.g.is_live(forest));
        assert_eq!(
            t.g.permanents().filter(|o| o.controller == P1).count(),
            1,
            "order {first}: Heart and the Plains, one of them sacrificed"
        );
    }
}

#[test]
fn mox_diamond_enters_when_rest_in_peace_exiles_the_discarded_land() {
    // Reference reading 4 ("if you do" after a cost replaced in part): the same.
    cr!("614.1a", "614.6", "701.9a");
    ruling!(
        "Rest in Peace",
        "If a card is discarded while Rest in Peace is on the battlefield, abilities that function when a card is discarded (such as madness) still work, even though that card never reaches a graveyard."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Rest in Peace");
    let forest = t.hand(P0, "Forest");
    t.lands(P0, "Island", 2);
    let mox = t.hand(P0, "Mox Diamond");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(forest)]);
    t.cast(P0, mox).go();
    t.resolve_all();
    assert!(t.on_battlefield(t.g.current(mox)));
    assert_eq!(t.zone(t.g.current(forest)), Zone::Exile);
}

#[test]
fn underrealm_lich_puts_the_chosen_card_and_the_rest_away_at_the_same_time() {
    cr!("608.2c", "608.2f", "614.11");
    interp!("dig-chosen-then-rest-separate-moves");
    // "... then put one into your hand and the rest into your graveyard.": one verb, one
    // action.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Underrealm Lich");
    let top: Vec<ObjectId> = t.g.players[0]
        .library
        .iter()
        .rev()
        .take(3)
        .copied()
        .collect();
    t.answer_choose(P0, &[Entity::Object(top[0])]);
    // The replacement log records, for the draw Underrealm Lich replaces, the zone changes
    // its instruction makes and the simultaneous batch each one belongs to.
    let (_, recs) = mtg_engine::replace_log::capture("lich", || t.g.draw_cards(P0, 1));
    let rec = recs
        .iter()
        .find(|r| matches!(r.event, mtg_engine::replace_log::EvSnap::Draw { .. }))
        .expect("the draw was offered to the pipeline");
    let batch_of = |to: &str| -> Vec<Option<u64>> {
        rec.nested
            .iter()
            .filter(|n| matches!(&n.event, mtg_engine::replace_log::EvSnap::Move { to: z, .. } if z == to))
            .map(|n| n.batch)
            .collect()
    };
    let (hand, graveyard) = (batch_of("hand"), batch_of("graveyard"));
    assert_eq!((hand.len(), graveyard.len()), (1, 2), "{:?}", rec.nested);
    assert_eq!(graveyard[0], graveyard[1], "the rest move together");
    assert_eq!(hand[0], graveyard[0], "and with the chosen card");
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(t.graveyard_size(P0), 2);
}

#[test]
fn kalitas_token_isnt_seen_entering_by_a_creature_dying_at_the_same_time() {
    cr!("614.6", "603.6a", "603.10");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Kalitas, Traitor of Ghet",
        "If Kalitas dies at the same time as creatures your opponents control, those creature cards will be exiled and you'll get that many Zombies."
    );
    // Day of Judgment destroys Kalitas, Soul Warden ("Whenever another creature enters,
    // you gain 1 life.") and an opponent's Grizzly Bears at the same time; Kalitas's
    // effect replaces the Bears dying with "exile that card and create a 2/2 black Zombie
    // creature token". The modified event happens instead of the Bears dying, at the same
    // time as the other creatures die (CR 614.6): Soul Warden isn't on the battlefield
    // after it to see the Zombie enter (CR 603.6a, 603.10).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kalitas, Traitor of Ghet");
    t.battlefield(P0, "Soul Warden");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Plains", 4);
    let doj = t.hand(P0, "Day of Judgment");
    t.cast(P0, doj).go();
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(bears)), Zone::Exile);
    assert_eq!(
        t.named_on_battlefield("Zombie Token").len(),
        1,
        "{}",
        t.dump_log()
    );
    assert_eq!(t.life(P0), 20, "{}", t.dump_log());
    // Grumgully, the Generous ("Each other non-Human creature you control enters with an
    // additional +1/+1 counter on it.") dying in the same event still gives the Zombie its
    // counter, as a permanent leaving at the same time as a creature enters still gives it
    // one (by analogy with Rhythm of the Wild's ruling, 2019-05-03, which can't be tested
    // here: Rhythm's riot is for nontoken creatures).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kalitas, Traitor of Ghet");
    t.battlefield(P0, "Grumgully, the Generous");
    t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Plains", 4);
    let doj = t.hand(P0, "Day of Judgment");
    t.cast(P0, doj).go();
    t.resolve_all();
    let zombie = t.named_on_battlefield("Zombie Token");
    assert_eq!(zombie.len(), 1, "{}", t.dump_log());
    assert_eq!(t.counters(zombie[0], "+1/+1"), 1, "{}", t.dump_log());
}

#[test]
fn notion_thief_doesnt_count_a_draw_attempted_from_an_empty_library() {
    // Reference reading 13 counts an attempted draw from an empty library as "the first
    // one they draw" in a draw step; our engine counts the cards drawn (CR 121.1).
    cr!("121.1", "121.4", "504.1");
    interp!("first-draw-in-draw-step-is-a-card-drawn");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Notion Thief");
    // P1 can't lose the game, and has no library: their draw step's draw is an attempt.
    t.battlefield(P1, "Platinum Angel");
    t.g.players[1].library.clear();
    t.advance_to(P1, Step::Draw);
    assert!(t.g.players[1].drew_from_empty_library);
    let p0_hand = t.hand_size(P0);
    // P1 is instructed to draw again in that draw step: no card was drawn yet, so this is
    // the first one they draw, and Notion Thief doesn't replace it.
    t.g.draw_cards(P1, 1);
    assert_eq!(t.hand_size(P0), p0_hand, "{}", t.dump_log());
    // Nor the next: P1 still hasn't drawn a card in this draw step. (The other reading
    // replaces both, and P0 draws two cards.)
    t.g.draw_cards(P1, 1);
    assert_eq!(t.hand_size(P0), p0_hand);
}

#[test]
fn life_floors_that_wouldnt_change_a_life_loss_arent_offered_to_order() {
    // Found by nversion-replacement-2: Worship and Fortune Thief were offered to be ordered
    // (CR 616.1) for any damage to their controller, even one that wouldn't reduce the
    // life total to less than 1, which neither applies to.
    cr!("616.1", "616.1e", "614.1a");
    ruling!(
        "Fortune Thief",
        "Fortune Thief's effect applies only if your life total is being reduced by damage. Other effects or costs (such as losing or paying life) can reduce your life total below 1 as normal."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Worship");
    t.battlefield(P0, "Fortune Thief");
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    t.g.turn.priority = Some(P1);
    let from = t.asked().len();
    t.cast(P1, bolt).target(P0).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
    let orders = |t: &TestGame, from: usize| {
        t.asked()[from..]
            .iter()
            .filter(|(_, d)| matches!(d, Decision::ChooseReplacement { .. }))
            .count()
    };
    assert_eq!(orders(&t, from), 0);
    // At 2 life, the 3 damage would reduce it to less than 1: both apply, and P0 orders
    // them.
    t.g.players[0].life = 2;
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    t.g.turn.priority = Some(P1);
    let from = t.asked().len();
    t.cast(P1, bolt).target(P0).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 1);
    assert_eq!(orders(&t, from), 1);
    // Losing life that isn't the result of damage (Sign in Blood: "Target player draws two
    // cards and loses 2 life.") reduces it below 1 as normal: neither applies, nothing is
    // asked.
    t.g.players[0].life = 1;
    t.lands(P0, "Swamp", 2);
    let sign = t.hand(P0, "Sign in Blood");
    let from = t.asked().len();
    t.cast(P0, sign).target(P0).go();
    t.resolve_all();
    assert_eq!(t.life(P0), -1);
    assert_eq!(orders(&t, from), 0);
}

#[test]
fn a_life_floor_applies_once_another_effect_makes_the_loss_reduce_the_life_total_below_it() {
    // Found by the review of nversion-replacement-2: a life floor offered while it wouldn't
    // change the loss could be applied first, doing nothing, and then not again after
    // another effect doubled the loss. It applies only once it would change the loss
    // (CR 616.1f, 616.2).
    cr!("616.1f", "616.2");
    ruling!(
        "Bloodletter of Aclazotz",
        "Bloodletter of Aclazotz's last ability doesn't change the amount of damage dealt to opponents."
    );
    ruling!(
        "Worship",
        "It reduces your life total to 1, not the damage to 1."
    );
    // P1 (3 life) controls Worship and a creature; on P0's turn, with Bloodletter of
    // Aclazotz, Shock deals 2 damage to P1: the 2 life loss alone wouldn't reduce 3 life to
    // less than 1, so only Bloodletter applies (no order asked), making it 4; Worship now
    // applies and P1 ends at 1. (Worship applied first, doing nothing, then Bloodletter:
    // P1 would end at -1 and lose.)
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Worship");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P0, "Bloodletter of Aclazotz");
    t.g.players[1].life = 3;
    t.lands(P0, "Mountain", 1);
    let shock = t.hand(P0, "Shock");
    t.answer(P1, DecisionKind::Replacement, Answer::Index(0));
    t.answer(P1, DecisionKind::Replacement, Answer::Index(0));
    let from = t.asked().len();
    t.cast(P0, shock).target(P1).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 1, "{}", t.dump_log());
    assert!(!t.has_lost(P1));
    // The damage dealt is still 2 (Bloodletter's ruling); only the life loss doubled.
    let dealt: Vec<u32> =
        t.g.turn_events
            .iter()
            .filter_map(|e| match e {
                mtg_engine::events::Event::Damage {
                    target: Entity::Player(p),
                    amount,
                    ..
                } if *p == P1 => Some(*amount),
                _ => None,
            })
            .collect();
    assert_eq!(dealt, vec![2]);
    let orders = t.asked()[from..]
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseReplacement { .. }))
        .count();
    assert_eq!(orders, 0);
}

#[test]
fn combat_damage_from_two_creatures_is_one_life_loss_event() {
    cr!("120.3a", "120.4d", "510.2");
    interp!("damage-life-loss-per-source");
    ruling!(
        "Exquisite Blood",
        "Damage dealt to an opponent usually causes that opponent to lose life."
    );
    // Exquisite Blood ("Whenever an opponent loses life, you gain that much life.")
    // triggers once for the two creatures' combat damage, for the total.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Exquisite Blood");
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Hill Giant");
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(a, Entity::Player(P1)), (b, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.life(P1), 15);
    assert_eq!(t.life(P0), 25);
    let lost: Vec<u32> =
        t.g.turn_events
            .iter()
            .filter_map(|e| match e {
                mtg_engine::events::Event::LifeLost { amount, .. } => Some(*amount),
                _ => None,
            })
            .collect();
    assert_eq!(lost, vec![5]);
}
