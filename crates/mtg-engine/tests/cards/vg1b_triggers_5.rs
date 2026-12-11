//! Structure-coverage tests (item `verified-gap-1`, half B), triggered abilities, part 5:
//! attack, block and combat-damage triggers, and triggers on casting, landfall, life gain,
//! discards and upkeeps, whose structures alone kept two or more round-trip cards from
//! being verified. One card is tested per structure (its other cards share it).

use super::vg1b_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// P1 attacks P0 with `attacker`; P0 blocks with `blocker`; combat runs to its end.
fn p1_attacks_into(t: &mut TestGame, attacker: ObjectId, blocker: ObjectId) {
    t.set_step(P1, Step::PrecombatMain);
    t.attack(&[(attacker, Entity::Player(P0))], &[(blocker, attacker)]);
}

// ---------------------------------------------------------------------------
// "Whenever ~ attacks, ..."
// ---------------------------------------------------------------------------

#[test]
fn attacks_attacking_creatures_get_plus_one() {
    cr!("508.1m", "611.2c", "613.4c");
    // Pianna, Nomad Captain: "Whenever ~ attacks, attacking creatures get +1/+1 until end
    // of turn."
    supported("Pianna, Nomad Captain");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Pianna, Nomad Captain");
    let other = t.battlefield(P0, "Grizzly Bears");
    let home = t.battlefield(P0, "Grizzly Bears");
    t.attack(&[(c, Entity::Player(P1)), (other, Entity::Player(P1))], &[]);
    assert_eq!(t.pt(c), (3, 3), "itself too");
    assert_eq!(t.pt(other), (3, 3));
    assert_eq!(t.pt(home), (2, 2));
    assert_eq!(t.life(P1), 14);
}

#[test]
fn attacks_creatures_you_control_get_a_bonus() {
    cr!("508.1m", "611.2c", "613.4c");
    // Wandering Musicians: "Whenever ~ attacks, creatures you control get +1/+0 until end
    // of turn." / Inspiring Unicorn: "... get +1/+1 ..." / Goblin General: "... Goblin
    // creatures you control get +1/+1 ..."
    rows(
        &[
            ("Wandering Musicians", (1, 0), true),
            ("Inspiring Unicorn", (1, 1), true),
            ("Goblin General", (1, 1), false),
        ],
        |r| r.0,
        |&(name, (dp, dt), all)| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let base = t.pt(c);
            let goblin = t.battlefield(P0, "Goblin Piker");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Goblin Piker");
            t.attack(&[(c, Entity::Player(P1))], &[]);
            assert_eq!(t.pt(c), (base.0 + dp, base.1 + dt));
            assert_eq!(t.pt(goblin), (2 + dp, 1 + dt));
            let b = if all { (2 + dp, 2 + dt) } else { (2, 2) };
            assert_eq!(t.pt(bears), b);
            assert_eq!(t.pt(theirs), (2, 1));
        },
    );
}

#[test]
fn attacks_put_counters_on_each_creature_you_control() {
    cr!("508.1m", "122.1");
    // Sally Pride, Lioness Leader: "Whenever ~ attacks, put a +1/+1 counter on each
    // creature you control."
    supported("Sally Pride, Lioness Leader");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Sally Pride, Lioness Leader");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.attack(&[(c, Entity::Player(P1))], &[]);
    assert_eq!(t.counters(c, "+1/+1"), 1);
    assert_eq!(t.counters(bears, "+1/+1"), 1);
    assert_eq!(t.counters(theirs, "+1/+1"), 0);
}

#[test]
fn attacks_you_may_tap_another_creature_to_be_unblockable() {
    cr!("508.1m", "603.5", "509.1b");
    // Gravelgill Scoundrel: "Whenever ~ attacks, you may tap another untapped creature you
    // control. If you do, ~ can't be blocked this turn."
    supported("Gravelgill Scoundrel");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Gravelgill Scoundrel");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let wall = t.battlefield(P1, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears)]);
    t.attack(&[(c, Entity::Player(P1))], &[(wall, c)]);
    assert!(t.obj_now(bears).tapped, "tapped for it");
    assert_eq!(t.life(P1), 19, "it couldn't be blocked");
    assert_eq!(damage(&t, c), 0);
}

#[test]
fn attacks_destroy_artifact_or_enchantment_defending_player_controls() {
    cr!("508.1m", "115.1", "506.2");
    // Kogla, the Titan Ape: "Whenever ~ attacks, destroy target artifact or enchantment
    // defending player controls."
    supported("Kogla, the Titan Ape");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Kogla, the Titan Ape");
    let ring = t.battlefield(P1, "Sol Ring");
    let mine = t.battlefield(P0, "Sol Ring");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[obj(ring)]);
    t.attack(&[(c, Entity::Player(P1))], &[]);
    let ch = target_choices(&t, P0).pop().unwrap();
    assert!(!ch.contains(&obj(mine)) && !ch.contains(&obj(bears)));
    assert!(!t.on_battlefield(ring));
}

#[test]
fn attacks_it_deals_one_to_each_opponent_and_you_gain_one() {
    cr!("508.1m", "120.3a", "119.3");
    // Screeching Soulbreaker: "Whenever ~ attacks, it deals 1 damage to each opponent and
    // you gain 1 life."
    supported("Screeching Soulbreaker");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Screeching Soulbreaker");
    t.attack(&[(c, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P0), 21);
    assert_eq!(t.life(P1), 18, "1 from the trigger and 1 combat damage");
}

#[test]
fn enters_or_attacks_you_may_fetch_a_basic_land() {
    cr!("603.6a", "508.1m", "701.23a");
    // Primeval Herald: "Whenever ~ enters or attacks, you may search your library for a
    // basic land card, put it onto the battlefield tapped, then shuffle."
    supported("Primeval Herald");
    let mut t = TestGame::new(2);
    t.library_top(P0, "Forest");
    t.library_top(P0, "Forest");
    t.answer_yes(P0, true);
    let c = etb(&mut t, P0, "Primeval Herald");
    assert_eq!(t.named_on_battlefield("Forest").len(), 1);
    t.g.objects[c.0 as usize].summoning_sick = false;
    t.answer_yes(P0, true);
    t.attack(&[(c, Entity::Player(P1))], &[]);
    let f = t.named_on_battlefield("Forest");
    assert_eq!(f.len(), 2);
    assert!(f.iter().all(|x| t.obj_now(*x).tapped));
}

#[test]
fn enters_or_attacks_you_may_loot() {
    cr!("603.6a", "508.1m", "603.5", "701.9a");
    // Loch Dragon: "Whenever ~ enters or attacks, you may discard a card. If you do, draw a
    // card."
    supported("Loch Dragon");
    let mut t = TestGame::new(2);
    let toss = t.hand(P0, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(toss)]);
    let c = etb(&mut t, P0, "Loch Dragon");
    assert_eq!(t.zone(toss), Zone::Graveyard(P0));
    assert_eq!(t.hand_size(P0), 1);
    t.g.objects[c.0 as usize].summoning_sick = false;
    t.answer_yes(P0, false);
    t.attack(&[(c, Entity::Player(P1))], &[]);
    assert_eq!(t.hand_size(P0), 1, "declined");
    assert_eq!(t.graveyard_size(P0), 1);
}

// ---------------------------------------------------------------------------
// Blocks
// ---------------------------------------------------------------------------

#[test]
fn becomes_blocked_by_a_creature_of_a_color_destroy_it() {
    cr!("509.1i", "701.8a", "701.19c");
    // Phyrexian Reaper: "Whenever ~ becomes blocked by a green creature, destroy that
    // creature. It can't be regenerated."
    supported("Phyrexian Reaper");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Phyrexian Reaper");
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.attack(&[(c, Entity::Player(P1))], &[(wurm, c)]);
    assert!(!t.on_battlefield(wurm), "destroyed before damage");
    assert!(t.on_battlefield(c), "the Wurm dealt no damage");
    // A nongreen blocker isn't destroyed.
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Phyrexian Reaper");
    let giant = t.battlefield(P1, "Hill Giant");
    t.attack(&[(c, Entity::Player(P1))], &[(giant, c)]);
    assert_eq!(t.zone(giant), Zone::Graveyard(P1), "3 combat damage");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Phyrexian Reaper");
    let maw = t.battlefield(P1, "Serra Angel");
    t.attack(&[(c, Entity::Player(P1))], &[(maw, c)]);
    assert!(t.on_battlefield(maw), "white");
}

#[test]
fn becomes_blocked_untap_it() {
    cr!("509.1i", "701.26b");
    // Silkenfist Order: "Whenever ~ becomes blocked, untap it."
    supported("Silkenfist Order");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Silkenfist Order");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.attack(&[(c, Entity::Player(P1))], &[(bears, c)]);
    assert!(!t.obj_now(c).tapped);
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Silkenfist Order");
    t.attack(&[(c, Entity::Player(P1))], &[]);
    assert!(t.obj_now(c).tapped, "unblocked");
}

#[test]
fn blocks_or_becomes_blocked_destroy_that_creature_at_end_of_combat() {
    cr!("509.1i", "603.7a", "701.8a");
    // Tangle Asp: "Whenever ~ blocks or becomes blocked by a creature, destroy that
    // creature at end of combat."
    supported("Tangle Asp");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Tangle Asp");
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.attack(&[(c, Entity::Player(P1))], &[(wurm, c)]);
    assert!(t.on_battlefield(wurm), "not before the end of combat step");
    t.resolve_all();
    assert!(!t.on_battlefield(wurm));
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Tangle Asp");
    let giant = t.battlefield(P1, "Hill Giant");
    p1_attacks_into(&mut t, giant, c);
    t.resolve_all();
    assert!(!t.on_battlefield(giant), "it blocked the Giant");
}

// ---------------------------------------------------------------------------
// Combat damage
// ---------------------------------------------------------------------------

#[test]
fn combat_damage_to_a_player_create_an_artifact_token_or_investigate() {
    cr!("510.3a", "111.10b", "701.16a");
    // Eager Trufflesnout: "Whenever ~ deals combat damage to a player, create a Food
    // token." / Undercover Crocodelf: "... investigate."
    rows(
        &[
            ("Eager Trufflesnout", "Food"),
            ("Undercover Crocodelf", "Clue"),
        ],
        |r| r.0,
        |&(name, sub)| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            t.attack(&[(c, Entity::Player(P1))], &[]);
            t.resolve_all();
            let tk = tokens(&t, P0, sub);
            assert_eq!(tk.len(), 1);
            assert!(t.obj_now(tk[0]).is(CardType::Artifact));
            // Blocked: no damage to a player, no token.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let wall = t.battlefield(P1, "Colossal Dreadmaw");
            t.attack(&[(c, Entity::Player(P1))], &[(wall, c)]);
            t.resolve_all();
            assert!(tokens(&t, P0, sub).is_empty());
        },
    );
}

#[test]
fn combat_damage_to_a_player_or_planeswalker_proliferate() {
    cr!("510.3a", "701.34a");
    // Guildpact Informant: "Whenever ~ deals combat damage to a player or planeswalker,
    // proliferate."
    supported("Guildpact Informant");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Guildpact Informant");
    let mine = with_p1p1(&mut t, P0, "Grizzly Bears", 1);
    t.answer_choose(P0, &[obj(mine)]);
    t.attack(&[(c, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.counters(mine, "+1/+1"), 2);
}

#[test]
fn combat_damage_to_a_player_that_player_discards_that_many() {
    cr!("510.3a", "701.9a");
    // Dreamstealer: "Whenever ~ deals combat damage to a player, that player discards that
    // many cards."
    supported("Dreamstealer");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Dreamstealer");
    t.g.add_counters(Entity::Object(c), "+1/+1", 1, None);
    for _ in 0..3 {
        t.hand(P1, "Grizzly Bears");
    }
    t.attack(&[(c, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.hand_size(P1), 1, "two damage: two cards");
    assert_eq!(t.graveyard_size(P1), 2);
}

#[test]
fn deals_damage_to_an_opponent_draw() {
    cr!("510.3a", "121.1");
    // Thieving Magpie: "Whenever ~ deals damage to an opponent, draw a card."
    supported("Thieving Magpie");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Thieving Magpie");
    t.attack(&[(c, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn a_creature_type_you_control_deals_combat_damage_put_a_counter_on_it() {
    cr!("510.3a", "122.1");
    // Rakish Heir: "Whenever a Vampire you control deals combat damage to a player, put a
    // +1/+1 counter on it."
    supported("Rakish Heir");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Rakish Heir");
    let vamp = t.battlefield(P0, "Falkenrath Forebear");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.attack(
        &[
            (c, Entity::Player(P1)),
            (vamp, Entity::Player(P1)),
            (bears, Entity::Player(P1)),
        ],
        &[],
    );
    t.resolve_all();
    assert_eq!(t.counters(c, "+1/+1"), 1);
    assert_eq!(t.counters(vamp, "+1/+1"), 1);
    assert_eq!(t.counters(bears, "+1/+1"), 0, "not a Vampire");
}

#[test]
fn equipped_creature_deals_combat_damage_create_a_treasure() {
    cr!("510.3a", "111.10a", "301.5a");
    // Prying Blade: "Whenever equipped creature deals combat damage to a player, create a
    // Treasure token."
    supported("Prying Blade");
    let mut t = TestGame::new(2);
    let blade = t.battlefield(P0, "Prying Blade");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let other = t.battlefield(P0, "Grizzly Bears");
    t.g.attach(blade, Entity::Object(bears));
    t.attack(
        &[(bears, Entity::Player(P1)), (other, Entity::Player(P1))],
        &[],
    );
    t.resolve_all();
    assert_eq!(tokens(&t, P0, "Treasure").len(), 1, "only the equipped one");
    assert_eq!(t.life(P1), 15, "+1/+0");
}

// ---------------------------------------------------------------------------
// Other events
// ---------------------------------------------------------------------------

#[test]
fn whenever_you_gain_life_untap_this() {
    cr!("603.2", "119.9", "701.26b");
    // Lurking Roper: "Whenever you gain life, untap ~."
    supported("Lurking Roper");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Lurking Roper");
    t.g.tap(c);
    t.g.gain_life(P1, 2);
    t.resolve_all();
    assert!(t.obj_now(c).tapped, "an opponent gained life");
    t.g.gain_life(P0, 2);
    t.resolve_all();
    assert!(!t.obj_now(c).tapped);
}

#[test]
fn landfall_create_a_token_or_gain_flying() {
    cr!("603.6a", "111.1", "611.2a");
    // Elfsworn Giant: "Landfall — Whenever a land you control enters, create a 1/1 green
    // Elf Warrior creature token." / Fledgling Griffin: "... ~ gains flying until end of
    // turn."
    supported("Elfsworn Giant");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Elfsworn Giant");
    etb(&mut t, P0, "Forest");
    etb(&mut t, P1, "Forest");
    let elf = tokens(&t, P0, "Elf");
    assert_eq!(elf.len(), 1);
    assert_eq!(t.pt(elf[0]), (1, 1));
    assert!(t.obj_now(elf[0]).chars.has_subtype("Warrior"));
    assert_eq!(
        t.obj_now(elf[0]).chars.colors,
        mtg_engine::types::ColorSet::single(mtg_engine::types::Color::Green)
    );
    assert!(tokens(&t, P1, "Elf").is_empty());
    supported("Fledgling Griffin");
    let mut t = TestGame::new(2);
    let g = t.battlefield(P0, "Fledgling Griffin");
    etb(&mut t, P1, "Forest");
    assert!(!t.obj_now(g).has_keyword(KeywordKind::Flying));
    etb(&mut t, P0, "Forest");
    assert!(t.obj_now(g).has_keyword(KeywordKind::Flying));
    next_turn(&mut t);
    assert!(!t.obj_now(g).has_keyword(KeywordKind::Flying));
}

#[test]
fn whenever_a_player_casts_a_spell_of_a_color_this_gets_bigger() {
    cr!("603.2", "601.2i", "613.4c");
    // Glade Gnarr: "Whenever a player casts a blue spell, ~ gets +2/+2 until end of turn."
    supported("Glade Gnarr");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Glade Gnarr");
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(&mut t, P1, "Divination", &[]);
    assert_eq!(t.pt(c), (6, 6), "an opponent's blue spell");
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(t.pt(c), (6, 6), "red");
}

#[test]
fn whenever_you_cast_a_colorless_spell_this_gets_power() {
    cr!("603.2", "601.2i", "105.2c");
    // Kozilek's Sentinel: "Whenever you cast a colorless spell, ~ gets +1/+0 until end of
    // turn."
    supported("Kozilek's Sentinel");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Kozilek's Sentinel");
    cast_resolve(&mut t, P0, "Sol Ring", &[]);
    assert_eq!(t.pt(c), (2, 4));
    cast_resolve(&mut t, P0, "Grizzly Bears", &[]);
    assert_eq!(t.pt(c), (2, 4), "green");
}

#[test]
fn whenever_an_artifact_you_control_enters_this_gets_power() {
    cr!("603.6a", "611.2a");
    // Phalanx Vanguard: "Whenever an artifact you control enters, ~ gets +1/+0 until end
    // of turn."
    supported("Phalanx Vanguard");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Phalanx Vanguard");
    etb(&mut t, P0, "Sol Ring");
    etb(&mut t, P1, "Sol Ring");
    assert_eq!(t.pt(c), (3, 2));
    next_turn(&mut t);
    assert_eq!(t.pt(c), (2, 2));
}

#[test]
fn beginning_of_combat_another_target_creature_gets_power() {
    cr!("603.2b", "115.1", "611.2a");
    // Haradrim Spearmaster: "At the beginning of combat on your turn, another target
    // creature you control gets +1/+0 until end of turn."
    supported("Haradrim Spearmaster");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Haradrim Spearmaster");
    let bears = t.battlefield(P0, "Grizzly Bears");
    go_to(&mut t, Step::BeginningOfCombat);
    t.answer_targets(P0, &[obj(bears)]);
    t.resolve_all();
    let ch = target_choices(&t, P0).pop().unwrap();
    assert!(!ch.contains(&obj(c)));
    assert_eq!(t.pt(bears), (3, 2));
}

#[test]
fn at_the_beginning_of_each_players_upkeep_that_player_discards() {
    cr!("603.2b", "701.9a", "503.1");
    // Necrogen Mists: "At the beginning of each player's upkeep, that player discards a
    // card."
    supported("Necrogen Mists");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Necrogen Mists");
    t.hand(P0, "Grizzly Bears");
    t.hand(P1, "Grizzly Bears");
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), 0, "P1 discards in its upkeep");
    assert_eq!(t.hand_size(P0), 1);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 0);
}

#[test]
fn revolt_end_step_counter() {
    cr!("603.2b", "603.4", "122.1");
    // Solemn Recruit: "Revolt — At the beginning of your end step, if a permanent left the
    // battlefield under your control this turn, put a +1/+1 counter on ~."
    supported("Solemn Recruit");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Solemn Recruit");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.counters(c, "+1/+1"), 0, "nothing left");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Solemn Recruit");
    let bears = t.battlefield(P0, "Grizzly Bears");
    kill(&mut t, bears);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.counters(c, "+1/+1"), 1);
}

#[test]
fn whenever_you_sacrifice_an_artifact_put_a_counter() {
    cr!("603.2", "701.21a", "122.1");
    // Magnetic Snuffler: "Whenever you sacrifice an artifact, put a +1/+1 counter on ~."
    supported("Magnetic Snuffler");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Magnetic Snuffler");
    let ring = t.battlefield(P0, "Sol Ring");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.sacrifice(ring, P0);
    t.g.sacrifice(bears, P0);
    t.resolve_all();
    assert_eq!(t.counters(c, "+1/+1"), 1, "only the artifact");
}

#[test]
fn whenever_you_discard_put_that_many_counters() {
    cr!("603.2", "701.9a", "122.1");
    // Scrounging Skyray: "Whenever you discard one or more cards, put that many +1/+1
    // counters on ~."
    supported("Scrounging Skyray");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Scrounging Skyray");
    let a = t.hand(P0, "Grizzly Bears");
    let b = t.hand(P0, "Hill Giant");
    t.answer_choose(P0, &[obj(a), obj(b)]);
    cast_resolve(&mut t, P0, "Mind Rot", &[Entity::Player(P0)]);
    assert_eq!(t.counters(c, "+1/+1"), 2);
}

#[test]
fn whenever_you_cast_a_spirit_or_arcane_spell_this_gets_bigger() {
    cr!("603.2", "601.2i");
    // Kami of the Hunt: "Whenever you cast a Spirit or Arcane spell, ~ gets +1/+1 until end
    // of turn."
    supported("Kami of the Hunt");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Kami of the Hunt");
    cast_resolve(&mut t, P0, "Kami of the Hunt", &[]);
    assert_eq!(t.pt(c), (3, 3), "a Spirit");
    cast_resolve(&mut t, P0, "Grizzly Bears", &[]);
    assert_eq!(t.pt(c), (3, 3), "a Bear");
}

#[test]
fn magecraft_put_a_counter() {
    cr!("207.2c", "603.2", "122.1");
    // Quandrix Pledgemage: "Magecraft — Whenever you cast or copy an instant or sorcery
    // spell, put a +1/+1 counter on ~."
    supported("Quandrix Pledgemage");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Quandrix Pledgemage");
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    cast_resolve(&mut t, P0, "Grizzly Bears", &[]);
    assert_eq!(t.counters(c, "+1/+1"), 1);
}

#[test]
fn upkeep_sacrifice_unless_you_return_a_land() {
    cr!("603.2b", "118.12a", "701.21a");
    // Living Tsunami: "At the beginning of your upkeep, sacrifice ~ unless you return a
    // land you control to its owner's hand."
    supported("Living Tsunami");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Living Tsunami");
    let land = t.battlefield(P0, "Island");
    t.advance_to(P0, Step::Upkeep);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(land)]);
    t.resolve_all();
    assert!(t.on_battlefield(c));
    assert_eq!(t.zone(land), Zone::Hand(P0));
    // No land: sacrificed.
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Living Tsunami");
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(!t.on_battlefield(c));
}

#[test]
fn upkeep_sacrifice_unless_you_put_a_graveyard_card_on_the_bottom() {
    cr!("603.2b", "118.12a");
    // Anurid Scavenger: "At the beginning of your upkeep, sacrifice ~ unless you put a card
    // from your graveyard on the bottom of your library."
    supported("Anurid Scavenger");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Anurid Scavenger");
    let g = t.graveyard(P0, "Grizzly Bears");
    t.advance_to(P0, Step::Upkeep);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(g)]);
    t.resolve_all();
    assert!(t.on_battlefield(c));
    assert_eq!(t.zone(g), Zone::Library(P0));
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Anurid Scavenger");
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(!t.on_battlefield(c), "an empty graveyard");
}

#[test]
fn upkeep_phases_out_unless_you_pay() {
    cr!("603.2b", "118.12a", "702.26b");
    // Vaporous Djinn: "At the beginning of your upkeep, ~ phases out unless you pay
    // {U}{U}."
    supported("Vaporous Djinn");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Vaporous Djinn");
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(t.obj_now(c).phased_out, "couldn't pay");
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Vaporous Djinn");
    t.lands(P0, "Island", 2);
    t.advance_to(P0, Step::Upkeep);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(!t.obj_now(c).phased_out, "paid");
}

#[test]
fn first_main_phase_add_mana() {
    cr!("603.2b", "505.1", "106.4");
    // Hulking Raptor: "At the beginning of your first main phase, add {G}{G}."
    supported("Hulking Raptor");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hulking Raptor");
    t.set_step(P0, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    let pool = t.g.player(P0).mana_pool.total();
    assert_eq!(pool, 2);
    let c = t.hand(P0, "Grizzly Bears");
    t.cast(P0, c).go();
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Grizzly Bears").len(),
        1,
        "paid with it"
    );
}

#[test]
fn whenever_you_tap_a_swamp_for_mana_add_an_additional_black() {
    cr!("605.1b", "106.12a");
    // Crypt Ghast: "Whenever you tap a Swamp for mana, add an additional {B}."
    supported("Crypt Ghast");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Crypt Ghast");
    let swamp = t.battlefield(P0, "Swamp");
    let forest = t.battlefield(P0, "Forest");
    t.activate(P0, swamp, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::B), 2);
    t.activate(P0, forest, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 3, "not a Swamp");
}

#[test]
fn equipped_creature_attacks_double_its_counters() {
    cr!("508.1m", "122.1", "701.10e");
    // Fractal Harness: "Whenever equipped creature attacks, double the number of +1/+1
    // counters on it."
    supported("Fractal Harness");
    let mut t = TestGame::new(2);
    let h = t.battlefield(P0, "Fractal Harness");
    let bears = with_p1p1(&mut t, P0, "Grizzly Bears", 2);
    t.g.attach(h, Entity::Object(bears));
    t.attack(&[(bears, Entity::Player(P1))], &[]);
    assert_eq!(t.counters(bears, "+1/+1"), 4);
    assert_eq!(t.life(P1), 14);
}
