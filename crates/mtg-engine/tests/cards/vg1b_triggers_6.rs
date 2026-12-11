//! Structure-coverage tests (item `verified-gap-1`, half B), part 6: more enters, attack,
//! combat-damage and upkeep triggers, library-looking spells and a few statics, whose
//! structures alone kept two or more round-trip cards from being verified. One card is
//! tested per structure (its other cards share it).

use super::vg1b_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::library::top_cards;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

// ---------------------------------------------------------------------------
// "When ~ enters, ..."
// ---------------------------------------------------------------------------

#[test]
fn raid_enters_if_you_attacked_target_opponent_discards() {
    cr!("207.2c", "603.4", "701.9a");
    // Deadeye Tormentor: "Raid — When ~ enters, if you attacked this turn, target opponent
    // discards a card."
    supported("Deadeye Tormentor");
    let mut t = TestGame::new(2);
    let card = t.hand(P1, "Grizzly Bears");
    etb(&mut t, P0, "Deadeye Tormentor");
    assert_eq!(t.zone(card), Zone::Hand(P1), "no attack this turn");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.attack(&[(bears, Entity::Player(P1))], &[]);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    etb(&mut t, P0, "Deadeye Tormentor");
    assert_eq!(t.zone(card), Zone::Graveyard(P1));
}

#[test]
fn enters_each_opponent_mills() {
    cr!("603.6a", "701.17a");
    // Manic Scribe: "When ~ enters, each opponent mills three cards."
    supported("Manic Scribe");
    let mut t = TestGame::new(2);
    etb(&mut t, P0, "Manic Scribe");
    assert_eq!(t.graveyard_size(P1), 3);
    assert_eq!(t.graveyard_size(P0), 0);
}

#[test]
fn enters_destroy_an_opponents_artifact_or_enchantment() {
    cr!("603.6a", "115.1", "701.8a");
    // Rambunctious Mutt: "When ~ enters, destroy target artifact or enchantment an
    // opponent controls."
    supported("Rambunctious Mutt");
    let mut t = TestGame::new(2);
    let anthem = t.battlefield(P1, "Glorious Anthem");
    let mine = t.battlefield(P0, "Sol Ring");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[obj(anthem)]);
    etb(&mut t, P0, "Rambunctious Mutt");
    let ch = target_choices(&t, P0).pop().unwrap();
    assert!(!ch.contains(&obj(mine)) && !ch.contains(&obj(bears)));
    assert!(!t.on_battlefield(anthem));
}

#[test]
fn enters_you_may_destroy_target_enchantment() {
    cr!("603.6a", "603.5", "701.8a");
    // War Priest of Thune: "When ~ enters, you may destroy target enchantment."
    supported("War Priest of Thune");
    let mut t = TestGame::new(2);
    let anthem = t.battlefield(P1, "Glorious Anthem");
    t.answer_targets(P0, &[obj(anthem)]);
    t.answer_yes(P0, true);
    etb(&mut t, P0, "War Priest of Thune");
    assert!(!t.on_battlefield(anthem));
    let mut t = TestGame::new(2);
    let anthem = t.battlefield(P1, "Glorious Anthem");
    t.answer_targets(P0, &[obj(anthem)]);
    t.answer_yes(P0, false);
    etb(&mut t, P0, "War Priest of Thune");
    assert!(t.on_battlefield(anthem), "declined");
}

#[test]
fn enters_target_small_creature_cant_be_blocked() {
    cr!("603.6a", "115.1", "509.1b");
    // Subterranean Scout: "When ~ enters, target creature with power 2 or less can't be
    // blocked this turn."
    supported("Subterranean Scout");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let wall = t.battlefield(P1, "Colossal Dreadmaw");
    t.answer_targets(P0, &[obj(bears)]);
    etb(&mut t, P0, "Subterranean Scout");
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(giant)));
    t.attack(&[(bears, Entity::Player(P1))], &[(wall, bears)]);
    assert!(t.on_battlefield(bears), "it couldn't be blocked");
    assert_eq!(t.life(P1), 18);
}

#[test]
fn enters_scry_then_draw() {
    cr!("603.6a", "701.22a", "121.1");
    // Omen of the Sea: "When ~ enters, scry 2, then draw a card."
    supported("Omen of the Sea");
    let mut t = TestGame::new(2);
    etb(&mut t, P0, "Omen of the Sea");
    assert_eq!(scries(&t), vec![2]);
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn enters_you_may_fetch_any_land_tapped() {
    cr!("603.6a", "603.5", "701.23a");
    // Golos, Tireless Pilgrim: "When ~ enters, you may search your library for a land
    // card, put that card onto the battlefield tapped, then shuffle."
    supported("Golos, Tireless Pilgrim");
    let mut t = TestGame::new(2);
    let bayou = t.library_top(P0, "Bayou");
    t.library_top(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bayou)]);
    etb(&mut t, P0, "Golos, Tireless Pilgrim");
    assert_eq!(last_offered(&t), vec![obj(bayou)], "a land card");
    assert!(
        t.on_battlefield(bayou),
        "any land card, not only a basic one"
    );
    assert!(t.obj_now(bayou).tapped);
    assert!(shuffled(&t, P0));
}

#[test]
fn enters_destroy_an_opponents_creature_dealt_damage_this_turn() {
    cr!("603.6a", "115.1", "701.8a");
    // Vraska's Finisher: "When ~ enters, destroy target creature or planeswalker an
    // opponent controls that was dealt damage this turn."
    supported("Vraska's Finisher");
    let mut t = TestGame::new(2);
    let hurt = t.battlefield(P1, "Craw Wurm");
    let fresh = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Shock", &[obj(hurt)]);
    t.answer_targets(P0, &[obj(hurt)]);
    etb(&mut t, P0, "Vraska's Finisher");
    let ch = target_choices(&t, P0).pop().unwrap();
    assert_eq!(ch, vec![obj(hurt)], "only the damaged creature");
    assert!(!ch.contains(&obj(fresh)));
    assert!(!t.on_battlefield(hurt));
}

#[test]
fn enters_untap_all_creatures_you_control() {
    cr!("603.6a", "701.26b");
    // Village Bell-Ringer: "When ~ enters, untap all creatures you control."
    supported("Village Bell-Ringer");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let land = t.battlefield(P0, "Forest");
    for x in [a, theirs, land] {
        t.g.tap(x);
    }
    etb(&mut t, P0, "Village Bell-Ringer");
    assert!(!t.obj_now(a).tapped);
    assert!(t.obj_now(theirs).tapped && t.obj_now(land).tapped);
}

#[test]
fn enters_tap_all_creatures_your_opponents_control() {
    cr!("603.6a", "701.26a");
    // Subjugator Angel: "When ~ enters, tap all creatures your opponents control."
    supported("Subjugator Angel");
    let mut t = TestGame::new(2);
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let mine = t.battlefield(P0, "Grizzly Bears");
    let land = t.battlefield(P1, "Forest");
    etb(&mut t, P0, "Subjugator Angel");
    assert!(t.obj_now(theirs).tapped);
    assert!(!t.obj_now(mine).tapped && !t.obj_now(land).tapped);
}

#[test]
fn enters_create_a_token_with_an_attack_trigger() {
    cr!("603.6a", "111.1", "508.1m");
    // Essenceknit Scholar: "When ~ enters, create a 1/1 black and green Pest creature token
    // with "Whenever ~ attacks, you gain 1 life.""
    supported("Essenceknit Scholar");
    let mut t = TestGame::new(2);
    etb(&mut t, P0, "Essenceknit Scholar");
    let p = tokens(&t, P0, "Pest");
    assert_eq!(p.len(), 1);
    let c = t.obj_now(p[0]).chars.colors;
    assert!(c.contains(Color::Black) && c.contains(Color::Green) && c.count() == 2);
    assert_eq!(t.pt(p[0]), (1, 1));
    t.g.objects[p[0].0 as usize].summoning_sick = false;
    t.attack(&[(p[0], Entity::Player(P1))], &[]);
    assert_eq!(t.life(P0), 21);
}

#[test]
fn enters_tokens_equal_to_devotion() {
    cr!("603.6a", "700.5", "111.1");
    // Evangel of Heliod: "When ~ enters, create a number of 1/1 white Soldier creature
    // tokens equal to your devotion to white."
    supported("Evangel of Heliod");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Glorious Anthem"); // {1}{W}{W}
    t.battlefield(P1, "Savannah Lions");
    etb(&mut t, P0, "Evangel of Heliod"); // {4}{W}{W}
    assert_eq!(tokens(&t, P0, "Soldier").len(), 4);
}

#[test]
fn enters_target_creature_of_a_type_gains_hexproof() {
    cr!("603.6a", "115.1", "702.11b");
    // Rattlechains: "When ~ enters, target Spirit gains hexproof until end of turn."
    supported("Rattlechains");
    let mut t = TestGame::new(2);
    let spirit = t.battlefield(P0, "Kami of the Hunt");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[obj(spirit)]);
    etb(&mut t, P0, "Rattlechains");
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(bears)));
    assert!(t.obj_now(spirit).has_keyword(KeywordKind::Hexproof));
}

#[test]
fn enters_exile_another_creature_you_control_until_the_next_end_step() {
    cr!("603.6a", "603.7a", "400.7");
    // Skyskipper Duo: "When ~ enters, exile up to one other target creature you control.
    // Return it to the battlefield under its owner's control at the beginning of the next
    // end step."
    supported("Skyskipper Duo");
    let mut t = TestGame::new(2);
    let bears = with_p1p1(&mut t, P0, "Grizzly Bears", 1);
    t.answer_targets(P0, &[obj(bears)]);
    etb(&mut t, P0, "Skyskipper Duo");
    assert_eq!(t.zone(bears), Zone::Exile);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let back = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(back.len(), 1);
    assert_eq!(t.counters(back[0], "+1/+1"), 0, "a new object");
}

#[test]
fn enters_look_at_five_and_put_a_land_onto_the_battlefield() {
    cr!("603.6a", "401.4");
    // Elvish Rejuvenator: "When ~ enters, look at the top five cards of your library. You
    // may put a land card from among them onto the battlefield tapped. Put the rest on the
    // bottom of your library in a random order."
    supported("Elvish Rejuvenator");
    let mut t = TestGame::new(2);
    let land = t.library_top(P0, "Forest");
    let bears = t.library_top(P0, "Grizzly Bears");
    t.answer_choose(P0, &[obj(land)]);
    etb(&mut t, P0, "Elvish Rejuvenator");
    assert_eq!(last_offered(&t), vec![obj(land)], "a land card");
    assert!(t.on_battlefield(land));
    assert!(t.obj_now(land).tapped);
    assert_eq!(t.zone(bears), Zone::Library(P0));
    assert!(
        !top_cards(&t.g, P0, 4).contains(&t.g.current(bears)),
        "on the bottom"
    );
}

#[test]
fn enters_look_at_four_and_take_a_noncreature_nonland_card() {
    cr!("603.6a", "701.20a");
    // Thundertrap Trainer: "When ~ enters, look at the top four cards of your library. You
    // may reveal a noncreature, nonland card from among them and put it into your hand.
    // ..."
    supported("Thundertrap Trainer");
    let mut t = TestGame::new(2);
    let ring = t.library_top(P0, "Sol Ring");
    let bears = t.library_top(P0, "Grizzly Bears");
    let forest = t.library_top(P0, "Forest");
    t.answer_choose(P0, &[obj(ring)]);
    etb(&mut t, P0, "Thundertrap Trainer");
    // (The fourth card, a typeless filler, is a noncreature, nonland card too.)
    let offered = last_offered(&t);
    assert!(offered.contains(&obj(ring)));
    assert!(
        !offered.contains(&obj(bears)) && !offered.contains(&obj(forest)),
        "not the creature or the land card"
    );
    assert_eq!(t.zone(ring), Zone::Hand(P0));
    assert_eq!(t.hand_size(P0), 1);
}

// ---------------------------------------------------------------------------
// Other triggers
// ---------------------------------------------------------------------------

#[test]
fn whenever_a_creature_type_you_control_enters_you_may_pay_to_return_this() {
    cr!("603.6a", "603.5", "118.12");
    // Unconventional Tactics: "Whenever a Zombie you control enters, you may pay {W}. If
    // you do, return ~ from your graveyard to your hand."
    supported("Unconventional Tactics");
    let mut t = TestGame::new(2);
    let c = t.graveyard(P0, "Unconventional Tactics");
    t.lands(P0, "Plains", 1);
    etb(&mut t, P0, "Grizzly Bears");
    assert_eq!(t.zone(c), Zone::Graveyard(P0), "not a Zombie");
    t.answer_yes(P0, true);
    etb(&mut t, P0, "Walking Corpse");
    assert_eq!(t.zone(c), Zone::Hand(P0));
    assert_eq!(untapped(&t, P0, "Plains"), 0, "paid {{W}}");
}

#[test]
fn artifact_creatures_deal_combat_damage_you_get_energy() {
    cr!("510.3a", "122.1", "107.14");
    // Automated Assembly Line: "Whenever one or more artifact creatures you control deal
    // combat damage to a player, you get {E}."
    supported("Automated Assembly Line");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Automated Assembly Line");
    let a = t.battlefield(P0, "Runed Servitor");
    let b = t.battlefield(P0, "Runed Servitor");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.attack(
        &[
            (a, Entity::Player(P1)),
            (b, Entity::Player(P1)),
            (bears, Entity::Player(P1)),
        ],
        &[],
    );
    t.resolve_all();
    assert_eq!(
        t.g.player(P0).counters.get("energy").copied(),
        Some(1),
        "one or more: once"
    );
}

#[test]
fn attacks_you_may_goad_a_creature_defending_player_controls() {
    cr!("508.1m", "701.15a", "603.5");
    // Goblin Racketeer: "Whenever ~ attacks, you may goad target creature defending player
    // controls."
    supported("Goblin Racketeer");
    let mut t = TestGame::new(3);
    let c = t.battlefield(P0, "Goblin Racketeer");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[obj(theirs)]);
    t.answer_yes(P0, true);
    t.attack(&[(c, Entity::Player(P1))], &[]);
    assert!(t.obj_now(theirs).goaded_by.contains(&P0));
}

#[test]
fn upkeep_sacrifice_unless_two_graveyard_cards_go_to_the_bottom() {
    cr!("603.2b", "118.12a");
    // Gurzigost: "At the beginning of your upkeep, sacrifice ~ unless you put two cards
    // from your graveyard on the bottom of your library."
    supported("Gurzigost");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Gurzigost");
    let a = t.graveyard(P0, "Grizzly Bears");
    let b = t.graveyard(P0, "Forest");
    t.advance_to(P0, Step::Upkeep);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(a), obj(b)]);
    t.resolve_all();
    assert!(t.on_battlefield(c));
    assert_eq!(t.zone(a), Zone::Library(P0));
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Gurzigost");
    t.graveyard(P0, "Grizzly Bears");
    t.advance_to(P0, Step::Upkeep);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(!t.on_battlefield(c), "only one card in the graveyard");
}

#[test]
fn saga_chapters_draw_then_discard() {
    cr!("714.2b", "714.3a", "121.1", "701.9a");
    // The Bath Song: "I, II — Draw two cards, then discard a card."
    supported("The Bath Song");
    let mut t = TestGame::new(2);
    let toss = t.hand(P0, "Hill Giant");
    t.answer_choose(P0, &[obj(toss)]);
    cast_resolve(&mut t, P0, "The Bath Song", &[]);
    assert_eq!(t.zone(toss), Zone::Graveyard(P0));
    assert_eq!(t.hand_size(P0), 2, "one + two - one");
}

// ---------------------------------------------------------------------------
// Spells that look at the library
// ---------------------------------------------------------------------------

#[test]
fn look_at_the_top_cards_put_one_into_hand() {
    cr!("401.4", "608.2");
    // Shimmer of Possibility: "Look at the top four cards of your library. Put one of them
    // into your hand and the rest on the bottom of your library in a random order."
    supported("Shimmer of Possibility");
    let mut t = TestGame::new(2);
    let a = t.library_top(P0, "Grizzly Bears");
    let b = t.library_top(P0, "Forest");
    t.answer_choose(P0, &[obj(a)]);
    cast_resolve(&mut t, P0, "Shimmer of Possibility", &[]);
    assert_eq!(t.zone(a), Zone::Hand(P0));
    assert_eq!(t.hand_size(P0), 1);
    assert!(
        !top_cards(&t.g, P0, 3).contains(&t.g.current(b)),
        "the rest on the bottom"
    );
}

#[test]
fn look_at_the_top_cards_take_cards_of_a_type() {
    cr!("401.4", "701.20a");
    // Adventurous Impulse: "Look at the top three cards of your library. You may reveal a
    // creature or land card from among them and put it into your hand. ..." / Arcane
    // Infusion: "... an instant or sorcery card ..." / Forging the Anchor: "... any number
    // of artifact cards ..."
    rows(
        &[
            ("Adventurous Impulse", "Forest", "Sol Ring"),
            ("Arcane Infusion", "Lightning Bolt", "Grizzly Bears"),
            ("Forging the Anchor", "Sol Ring", "Grizzly Bears"),
        ],
        |r| r.0,
        |&(name, right, wrong)| {
            supported(name);
            let mut t = TestGame::new(2);
            let r = t.library_top(P0, right);
            let w = t.library_top(P0, wrong);
            t.answer_choose(P0, &[obj(r)]);
            cast_resolve(&mut t, P0, name, &[]);
            assert_eq!(last_offered(&t), vec![obj(r)], "not the {wrong}");
            assert_eq!(t.zone(r), Zone::Hand(P0));
            assert_eq!(t.zone(w), Zone::Library(P0));
            assert_eq!(t.hand_size(P0), 1);
        },
    );
}

#[test]
fn search_for_up_to_two_cards_of_a_type() {
    cr!("701.23a", "701.20a", "701.24a");
    // Plea for Guidance: "Search your library for up to two enchantment cards, reveal
    // them, put them into your hand, then shuffle."
    supported("Plea for Guidance");
    let mut t = TestGame::new(2);
    let a = t.library_top(P0, "Glorious Anthem");
    let b = t.library_top(P0, "Ajani's Welcome");
    t.library_top(P0, "Grizzly Bears");
    t.answer_choose(P0, &[obj(a), obj(b)]);
    cast_resolve(&mut t, P0, "Plea for Guidance", &[]);
    let offered = last_offered(&t);
    assert_eq!(offered.len(), 2, "the two enchantment cards, not the Bears");
    assert!(offered.contains(&obj(a)) && offered.contains(&obj(b)));
    assert_eq!(t.zone(a), Zone::Hand(P0));
    assert_eq!(t.zone(b), Zone::Hand(P0));
    assert_eq!(t.hand_size(P0), 2);
    assert!(shuffled(&t, P0));
}

#[test]
fn mill_two_you_may_take_a_permanent_card_gain_two() {
    cr!("701.17a", "119.3");
    // Seed of Hope: "Mill two cards. You may put a permanent card from among the milled
    // cards into your hand. You gain 2 life."
    supported("Seed of Hope");
    let mut t = TestGame::new(2);
    let bears = t.library_top(P0, "Grizzly Bears");
    let bolt = t.library_top(P0, "Lightning Bolt");
    t.answer_yes(P0, true);
    t.answer_choose_moved(P0, &[obj(bears)]);
    cast_resolve(&mut t, P0, "Seed of Hope", &[]);
    let offered = last_offered(&t);
    assert!(
        !offered.contains(&obj(t.g.current(bolt))),
        "an instant isn't a permanent card"
    );
    assert!(t.in_hand(P0, "Grizzly Bears"));
    assert_eq!(t.zone(bolt), Zone::Graveyard(P0));
    assert_eq!(t.life(P0), 22);
}

#[test]
fn manifest_the_top_card_then_counters_on_it() {
    cr!("701.40a", "122.1");
    // Formless Nurturing: "Manifest the top card of your library, then put a +1/+1 counter
    // on it."
    supported("Formless Nurturing");
    let mut t = TestGame::new(2);
    t.library_top(P0, "Lightning Bolt");
    let c = pay(&mut t, P0, "Formless Nurturing");
    let before = t.g.battlefield.len();
    t.cast(P0, c).go();
    t.resolve_all();
    let m = *t.g.battlefield.last().unwrap();
    assert_eq!(t.g.battlefield.len(), before + 1);
    assert!(t.obj_now(m).face_down);
    assert_eq!(t.counters(m, "+1/+1"), 1);
    assert_eq!(t.pt(m), (3, 3));
}

// ---------------------------------------------------------------------------
// Statics
// ---------------------------------------------------------------------------

#[test]
fn creature_spells_you_cast_have_convoke() {
    cr!("702.51a", "604.2", "613.1f");
    // Eirdu, Carrier of Dawn: "Creature spells you cast have convoke."
    let name = "Eirdu, Carrier of Dawn // Isilu, Carrier of Twilight";
    supported(name);
    let mut t = TestGame::new(2);
    let e = t.battlefield(P0, name);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Llanowar Elves");
    t.lands(P0, "Mountain", 2);
    let c = t.hand(P0, "Hill Giant");
    let spell = t.cast(P0, c).go();
    // The spell on the stack has convoke.
    t.g.dirty = true;
    t.g.recompute();
    assert!(t.obj_now(spell).has_keyword(KeywordKind::Convoke));
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Hill Giant").len(),
        1,
        "two lands + two creatures"
    );
    let tapped = [e, a, b].iter().filter(|x| t.obj_now(**x).tapped).count();
    assert_eq!(tapped, 2);
    // A noncreature spell doesn't have convoke.
    let mut t = TestGame::new(2);
    t.battlefield(P0, name);
    t.battlefield(P0, "Grizzly Bears");
    let r = t.hand(P0, "Sol Ring");
    assert!(t.cast(P0, r).try_go().is_err());
}

#[test]
fn enchanted_creature_has_phasing_and_cant_be_blocked_except_by_walls() {
    cr!("702.26a", "509.1b", "303.4");
    // Cloak of Invisibility: "Enchanted creature has phasing and can't be blocked except
    // by Walls."
    supported("Cloak of Invisibility");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Cloak of Invisibility", &[obj(bears)]);
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Phasing));
    t.attack(&[(bears, Entity::Player(P1))], &[(giant, bears)]);
    assert!(
        t.on_battlefield(bears),
        "the Giant (not a Wall) couldn't block"
    );
    assert_eq!(t.life(P1), 18);
    // A Wall can block it.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let wall = t.battlefield(P1, "Wall of Stone");
    cast_resolve(&mut t, P0, "Cloak of Invisibility", &[obj(bears)]);
    t.attack(&[(bears, Entity::Player(P1))], &[(wall, bears)]);
    assert_eq!(t.life(P1), 20, "blocked by the Wall");
    assert_eq!(damage(&t, wall), 2);
}

#[test]
fn cant_be_blocked_by_creatures_with_horsemanship() {
    cr!("509.1b", "702.31b");
    // Zuo Ci, the Mocking Sage: "~ can't be blocked by creatures with horsemanship."
    supported("Zuo Ci, the Mocking Sage");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Zuo Ci, the Mocking Sage");
    let rider = t.battlefield(P1, "Shu Cavalry");
    t.attack(&[(c, Entity::Player(P1))], &[(rider, c)]);
    assert_eq!(t.life(P1), 19, "unblocked");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Zuo Ci, the Mocking Sage");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.attack(&[(c, Entity::Player(P1))], &[(bears, c)]);
    assert_eq!(t.life(P1), 20, "a creature without horsemanship blocks it");
}
