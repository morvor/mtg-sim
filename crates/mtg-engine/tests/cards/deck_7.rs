//! cards7-deck: the commanders with a deck-construction ability (rulebreaker), played. What
//! their decks can have is in `tests/cr/r903_rulebreaker_decks.rs`, the cost of Whtz's
//! ability in `tests/cr/r103_starting_deck_size.rs`, Sahir's eminence ability in
//! `tests/cr/r113_006b_triggers_only_if_command_zone.rs`.

use super::structure_seed_common::{count_subtype, declare, go_to, subtype_ids, supported};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn maular_doubles_power_and_toughness_of_big_attackers() {
    // "Whenever a creature you control with mana value 7 or greater attacks, double its power
    // and toughness until end of turn."
    cr!("202.3e", "701.10a", "701.10b");
    release_note!("Maular, the Next Evolution", "cad5c5ca");
    release_note!("Maular, the Next Evolution", "61ae5c84");
    supported("Maular, the Next Evolution");
    let mut t = TestGame::new(2);
    t.g.players[1].life = 100;
    // {5}{G}{G}, 10/10.
    let maular = t.battlefield(P0, "Maular, the Next Evolution");
    // {X}{6}, 5/4: X is 0 on the battlefield.
    let serpent = t.battlefield(P0, "Bladecoil Serpent");
    // {4}{W}{W}, 6/6.
    let titan = t.battlefield(P0, "Sun Titan");
    // {5}{U}{U}, 5/5.
    let sphinx = t.battlefield(P0, "Sphinx of the Final Word");
    let counters = |t: &mut TestGame, n: u32| {
        let c = &mut t.g.objects[sphinx.0 as usize].counters;
        c.insert("+1/+1".into(), n);
        t.g.dirty = true;
        t.g.recompute();
    };
    let all = [maular, serpent, titan, sphinx];
    declare(&mut t, &all.map(|a| (a, Entity::Player(P1))));
    t.advance_to_step(Step::DeclareAttackers);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    // What's doubled is its power and toughness as the ability resolves: 6/6.
    counters(&mut t, 1);
    t.resolve_all();
    assert_eq!(t.pt(maular), (20, 20));
    assert_eq!(t.pt(sphinx), (12, 12));
    assert_eq!(t.pt(serpent), (5, 4));
    assert_eq!(t.pt(titan), (6, 6));
    // "+X/+Y", not a new base: a counter put on it later adds 1.
    counters(&mut t, 2);
    assert_eq!(t.pt(sphinx), (13, 13));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(maular), (10, 10));
    assert_eq!(t.pt(sphinx), (7, 7));
}

#[test]
fn grizzlegom_counts_each_basic_land_type() {
    // "Whenever Grizzlegom attacks, create a 1/1 white Soldier creature token for each Plains
    // you control. Draw a card for each Island you control. Each opponent loses 1 life for
    // each Swamp you control. Put a +1/+1 counter on Grizzlegom for each Mountain you control.
    // You gain 1 life for each Forest you control."
    cr!("305.6", "205.3i", "508.1m");
    supported("Grizzlegom, Hurloon Hero");
    let mut t = TestGame::new(3);
    let grizzlegom = t.battlefield(P0, "Grizzlegom, Hurloon Hero");
    let (power, toughness) = t.pt(grizzlegom);
    // Two Plains, three Islands, a Swamp, four Mountains, two Forests; a dual land is both.
    for (land, n) in [
        ("Tundra", 2),
        ("Watery Grave", 1),
        ("Taiga", 2),
        ("Mountain", 2),
        ("Shivan Reef", 1),
    ] {
        t.lands(P0, land, n);
    }
    t.lands(P1, "Plains", 5);
    let hand = t.hand_size(P0);
    declare(&mut t, &[(grizzlegom, Entity::Player(P1))]);
    t.advance_to_step(Step::DeclareAttackers);
    t.settle();
    t.resolve_all();
    assert_eq!(count_subtype(&t, P0, "Soldier"), 2);
    assert_eq!(t.hand_size(P0), hand + 3);
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [22, 19, 19]);
    assert_eq!(t.pt(grizzlegom), (power + 4, toughness + 4));
}

#[test]
fn tolabow_makes_otters_for_instants_and_sorceries() {
    // "Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Otter creature
    // token with prowess."
    cr!("603.3", "702.108a");
    release_note!("Tolabow, Loch Rascal", "8cbb1367");
    release_note!("Tolabow, Loch Rascal", "65fdb7b0");
    supported("Tolabow, Loch Rascal");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tolabow, Loch Rascal");
    t.lands(P0, "Volcanic Island", 3);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    // The Otter is there before the Bolt has resolved; that spell gave it nothing.
    assert_eq!((t.life(P1), count_subtype(&t, P0, "Otter")), (20, 2));
    let otter = *subtype_ids(&t, P0, "Otter")
        .iter()
        .find(|o| t.obj(**o).is_token())
        .unwrap();
    assert_eq!((t.stack_len(), t.pt(otter)), (1, (1, 1)));
    t.resolve_all();
    assert_eq!((t.life(P1), t.pt(otter)), (17, (1, 1)));
    // The next one does; an opponent's makes none.
    let opt = t.hand(P0, "Opt");
    t.cast(P0, opt).go();
    t.settle();
    t.resolve_all();
    assert_eq!((count_subtype(&t, P0, "Otter"), t.pt(otter)), (3, (2, 2)));
    // It's created even if the spell is countered meanwhile.
    t.lands(P1, "Island", 2);
    let opt = t.hand(P0, "Opt");
    let opt = t.cast(P0, opt).go();
    t.settle();
    let counterspell = t.hand(P1, "Counterspell");
    t.cast(P1, counterspell).target(opt).go();
    t.resolve();
    assert_eq!(t.g.find_in_zone(Zone::Graveyard(P0), "Opt").len(), 2);
    assert_eq!(count_subtype(&t, P0, "Otter"), 3);
    t.resolve_all();
    assert_eq!(count_subtype(&t, P0, "Otter"), 4);
    t.lands(P1, "Mountain", 1);
    let shock = t.hand(P1, "Shock");
    t.cast(P1, shock).target(P0).go();
    t.settle();
    t.resolve_all();
    assert_eq!(count_subtype(&t, P0, "Otter"), 4);
}

#[test]
fn whtz_draws_a_card_and_gains_life() {
    // "{3}, {T}: You draw a card and gain 1 life."
    cr!("602.2");
    supported("Whtz, the Bibliophile");
    let mut t = TestGame::new(2);
    let whtz = t.battlefield(P0, "Whtz, the Bibliophile");
    t.lands(P0, "Island", 3);
    let hand = t.hand_size(P0);
    t.activate(P0, whtz, 0, &[]).unwrap();
    assert_eq!((t.hand_size(P0), t.life(P0)), (hand, 20));
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.life(P0)), (hand + 1, 21));
    go_to(&mut t, Step::End);
    t.lands(P0, "Island", 3);
    assert!(t.activate(P0, whtz, 0, &[]).is_err(), "it's tapped");
}
