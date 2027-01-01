//! How often, for whom and with what numbers abilities trigger and resolve: what Wizards' rules
//! team answered on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::{obj, put_counters};
use crate::r_s01_common::{stack_library, supported, tokens, triggers_on_stack};
use crate::r_s02_common::{create_token, destroy};
use crate::r_s04_common::{next_upkeep, run_with};
use crate::r_s25_common::cast_new;
use crate::wizards_common::*;
use mtg_engine::classes::set_level;
use mtg_engine::decision::Answer;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::{CHARGE, LORE, PLUS1};
use mtg_engine::types::*;
use mtg_engine::*;

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lktpba3aws2c (Matt Tabak, Mar 20, 2025):
/// Roost Seek, the Omen of Sagu Wildling, shuffles its caster's library twice: as it says ("Search
/// your library for a basic land card, ..., then shuffle.") and as an Omen that resolved, so Cosi's
/// Trickster ("Whenever an opponent shuffles their library, you may put a +1/+1 counter on this
/// creature.") triggers twice. A plain search (Rampant Growth), once.
#[test]
fn an_omen_that_searches_has_its_casters_library_shuffled_twice() {
    cr!("721.3d", "701.24a", "603.2c");
    for name in ["Cosi's Trickster", "Sagu Wildling", "Rampant Growth"] {
        supported(name);
    }
    for (name, method, times) in [
        ("Sagu Wildling", CastMethod::Half(1), 2),
        ("Rampant Growth", CastMethod::Normal, 1),
    ] {
        let mut t = game_of(2);
        let trickster = t.battlefield(P1, "Cosi's Trickster");
        t.library_top(P0, "Forest");
        rich(&mut t, P0);
        let card = t.hand(P0, name);
        t.cast(P0, card).method(method).go();
        t.resolve();
        assert_eq!(t.stack_len(), times, "{name}: {}", t.dump_log());
        for _ in 0..times {
            t.answer_yes(P1, true);
        }
        t.resolve_all();
        assert_eq!(t.counters(trickster, PLUS1), times as u32);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lmpuf4o3ts2n (Matt Tabak, Apr 13, 2025):
/// Neerdiv ("Whenever you cast a spell from your graveyard or activate an ability of a card in your
/// graveyard, draw a card and put a +1/+1 counter on Neerdiv.") sees the ability of Merfolk Pupil
/// activated ("{1}{U}, Exile this card from your graveyard: Draw a card, then discard a card."),
/// though the card has left the graveyard to pay for it.
#[test]
fn neerdiv_sees_an_ability_whose_cost_exiles_its_card_from_the_graveyard() {
    cr!("602.2a", "602.2b", "603.2");
    supported("Neerdiv, Devious Diver");
    supported("Merfolk Pupil");
    let mut t = game_of(2);
    let neerdiv = t.battlefield(P0, "Neerdiv, Devious Diver");
    let pupil = t.graveyard(P0, "Merfolk Pupil");
    islands_on_top(&mut t, P0, 4);
    rich(&mut t, P0);
    t.activate(P0, pupil, 0, &[]).unwrap();
    assert_eq!(t.zone(pupil), Zone::Exile);
    t.settle();
    assert_eq!(t.stack_len(), 2, "the Pupil's ability and Neerdiv's");
    t.resolve();
    assert_eq!(t.counters(neerdiv, PLUS1), 1);
    assert_eq!(drawn(&t, P0), 1);
    t.resolve_all();
    assert_eq!(drawn(&t, P0), 2);
    // Activated from the battlefield, an ability isn't one of a card in the graveyard.
    let sorcerer = t.battlefield(P0, "Prodigal Sorcerer");
    t.activate(P0, sorcerer, 0, &[pl(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(neerdiv, PLUS1), 1);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lmsdk3xe2k23 (Matt Tabak, Apr 14, 2025):
/// Myrkul ("Whenever another nontoken creature you control dies, you may exile it. If you do, create
/// a token that's a copy of that card, except it's an enchantment and loses all other card types.")
/// and a manifested instant card that died: an instant keeps that type (205.1a), and so no such
/// token can enter the battlefield (304.4, 111.5).
#[test]
fn myrkul_makes_no_token_of_a_manifested_instant_card() {
    cr!("205.1a", "304.4", "111.5");
    supported("Myrkul, Lord of Bones");
    supported("Soul Summons");
    for (card, made) in [
        ("Lightning Bolt", false),
        ("Divination", false),
        ("Hill Giant", true),
    ] {
        let mut t = game_of(2);
        t.battlefield(P0, "Myrkul, Lord of Bones");
        t.library_top(P0, card);
        let before = t.g.battlefield.clone();
        cast_new(&mut t, P0, "Soul Summons", &[]);
        t.resolve_all();
        let new: Vec<ObjectId> = t.g.battlefield.iter().copied().collect();
        let manifested = new
            .into_iter()
            .find(|id| !before.contains(id) && t.obj(*id).is(CardType::Creature))
            .expect("manifested");
        assert_eq!(t.pt(manifested), (2, 2));
        t.answer_yes(P0, true);
        destroy(&mut t, manifested);
        t.resolve_all();
        assert!(t.in_exile(card), "{}", t.dump_log());
        let tokens = tokens(&t, P0);
        assert_eq!(tokens.len(), usize::from(made), "{card}");
        for id in tokens {
            let c = &t.obj(id).chars;
            assert_eq!(c.name, card);
            assert!(c.is(CardType::Enchantment) && !c.is(CardType::Creature));
        }
    }
}

const SEFRIS: &str = "Sefris of the Hidden Ways";

/// P0 controls Sefris ("Create Undead — Whenever you complete a dungeon, return target creature card
/// from your graveyard to the battlefield."), has a Hill Giant card in the graveyard and is in the
/// last room of Undercity, whose ability is on the stack and will put a second Sefris onto the
/// battlefield. Both of them; the legend rule, if it applies, keeps one.
fn second_sefris_to_come(t: &mut TestGame, keep_the_new_one: bool) -> [ObjectId; 2] {
    supported(SEFRIS);
    let first = t.battlefield(P0, SEFRIS);
    t.graveyard(P0, "Hill Giant");
    let into_undercity = mtg_engine::kwa::venture::venture_into("Undercity");
    run_with(t, P0, into_undercity.clone(), &[]);
    t.resolve_all();
    let (undercity, _) = mtg_engine::dungeons::marker(&t.g, P0).expect("in Undercity");
    // At Catacombs, the last room but one; then on to Throne of the Dead Three: "Reveal the top ten
    // cards of your library. Put a creature card from among them onto the battlefield with three
    // +1/+1 counters on it. ..."
    t.g.players[0].venture = Some((undercity, 7));
    let second = t.library_top(P0, SEFRIS);
    run_with(t, P0, into_undercity, &[]);
    t.settle();
    assert_eq!(t.g.players[0].venture.map(|(_, room)| room), Some(8));
    assert_eq!(t.stack_len(), 1, "the room's ability");
    t.answer_choose_moved(P0, &[obj(second)]);
    let kept = if keep_the_new_one { second } else { first };
    t.answer_choose_moved(P0, &[obj(kept)]);
    [first, second]
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lpsfcnm3ss2z (Matt Tabak, May 23, 2025, as
/// the rules are written; "maybe they should be" among those that look back): Undercity's last room
/// puts a second Sefris onto the battlefield. The legend rule and the dungeon's removal are
/// state-based actions performed at once, and completing a dungeon isn't among the events of 603.10,
/// so only the Sefris who stays triggers, whichever it is.
#[test]
fn only_the_sefris_who_stays_sees_the_dungeon_completed_as_the_other_goes() {
    cr!("603.10", "704.3", "704.5j", "704.5t", "309.7");
    for keep_the_new_one in [false, true] {
        let mut t = game_of(2);
        let [first, second] = second_sefris_to_come(&mut t, keep_the_new_one);
        let kept = if keep_the_new_one { second } else { first };
        t.resolve();
        assert_eq!(t.g.players[0].dungeons_completed, 1, "{}", t.dump_log());
        assert_eq!(t.named_on_battlefield(SEFRIS).len(), 1);
        assert!(t.on_battlefield(kept));
        assert_eq!(triggers_on_stack(&t, "complete a dungeon"), 1);
        // (That one's other ability sees the other Sefris put into the graveyard.)
        assert_eq!(triggers_on_stack(&t, "venture into the dungeon"), 1);
    }
}

/// See above: who sees the dungeon completed is who is there right after. Both with Mirror Gallery
/// ("The "legend rule" doesn't apply."), and none if the one that's kept is destroyed at the same
/// time. Dungeon Crawler ("Whenever you complete a dungeon, you may return this card from your
/// graveyard to your hand.") triggers only in the graveyard, and does if it's destroyed just then.
#[test]
fn who_sees_the_dungeon_completed_is_who_is_there_right_after() {
    cr!("603.10", "704.3", "704.5g", "704.5j", "704.5t", "113.6m");
    supported("Mirror Gallery");
    supported("Dungeon Crawler");
    for (gallery, damaged, sefrises, crawlers) in [
        (true, false, 2, 0),
        (false, false, 1, 0),
        (false, true, 0, 1),
    ] {
        let mut t = game_of(2);
        if gallery {
            t.battlefield(P0, "Mirror Gallery");
        }
        let crawler = t.battlefield(P0, "Dungeon Crawler");
        let [first, _] = second_sefris_to_come(&mut t, false);
        if damaged {
            // (Marked now, without a check, for them to be destroyed along with the rest.)
            for id in [first, crawler] {
                t.g.objects[id.0 as usize].damage = 10;
            }
        }
        t.g.resolve_top();
        t.settle();
        assert_eq!(t.g.players[0].dungeons_completed, 1, "{}", t.dump_log());
        assert_eq!(t.named_on_battlefield(SEFRIS).len(), sefrises);
        assert_eq!(t.on_battlefield(crawler), !damaged);
        assert_eq!(
            triggers_on_stack(&t, "complete a dungeon"),
            sefrises + crawlers
        );
        // Sefris's returns a target.
        let returning = triggers_on_stack(&t, "return target creature card");
        assert_eq!(returning, sefrises);
    }
}

/// P0 controls Jaws of Defeat ("Whenever a creature you control enters, target opponent loses life
/// equal to the difference between that creature's power and its toughness."), `name` enters, and
/// P0 casts `spells` at it in response, one after the other (with X). The life P1 loses.
fn jaws_of_defeat(name: &str, spells: &[(&str, Option<i64>)]) -> i32 {
    supported("Jaws of Defeat");
    supported(name);
    let mut t = game_of(2);
    t.battlefield(P0, "Jaws of Defeat");
    t.answer_targets(P0, &[pl(P1)]);
    let creature = t.enter(P0, name);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    rich(&mut t, P0);
    for (spell, x) in spells {
        supported(spell);
        let card = t.hand(P0, spell);
        let mut cast = t.cast(P0, card);
        if let Some(x) = x {
            cast = cast.x(*x);
        }
        cast.target(obj(creature)).go();
        t.resolve();
        assert_eq!(t.life(P1), 20);
    }
    t.resolve_all();
    20 - t.life(P1)
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lq3vdr6h2s2s (Matt Tabak, May 26, 2025): the
/// difference is that of the actual values, negative ones too, and the last known ones once the
/// creature has left: 4 for one last seen as a -3/-7.
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqn6uvno2k25 (Jun 2, 2025): its power and
/// toughness are those it has as the ability resolves, or those it last had.
#[test]
fn jaws_of_defeat_uses_the_values_as_it_resolves_negative_or_last_known_too() {
    cr!("608.2h", "107.1b");
    // Char-Rumbler enters as a -1/3. Jumbo Cactuar, a 1/7, is a -4/2 once Dismember ("Target creature
    // gets -5/-5 until end of turn.") has resolved.
    assert_eq!(jaws_of_defeat("Char-Rumbler", &[]), 4);
    assert_eq!(jaws_of_defeat("Jumbo Cactuar", &[("Dismember", None)]), 6);
    // Garruk's Gorehorn, a 7/3, last seen as a -3/-7.
    assert_eq!(jaws_of_defeat("Garruk's Gorehorn", &[]), 4);
    let shoal = ("Sickening Shoal", Some(10));
    assert_eq!(jaws_of_defeat("Garruk's Gorehorn", &[shoal]), 4);
    // Ball Lightning, a 6/1, last seen as a 1/-4.
    assert_eq!(jaws_of_defeat("Ball Lightning", &[("Dismember", None)]), 5);
    // Jumbo Cactuar: a 10/7 once Enrage ("Target creature gets +X/+0 until end of turn.")
    // has resolved with X = 9, then a 5/2 after Dismember, or last seen as a 0/-3 after Sickening
    // Shoal.
    assert_eq!(jaws_of_defeat("Jumbo Cactuar", &[]), 6);
    let enrage = ("Enrage", Some(9));
    assert_eq!(jaws_of_defeat("Jumbo Cactuar", &[enrage]), 3);
    assert_eq!(
        jaws_of_defeat("Jumbo Cactuar", &[enrage, ("Dismember", None)]),
        3
    );
    assert_eq!(jaws_of_defeat("Jumbo Cactuar", &[enrage, shoal]), 3);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lq5txl3mxc2s (Matt Tabak, May 27, 2025):
/// Y'shtola ("Whenever you cast a noncreature spell with mana value 3 or greater, Y'shtola deals 2
/// damage to each opponent and you gain 2 life.") with lifelink gains her controller life twice, so
/// Vito ("Whenever you gain life, target opponent loses that much life.") triggers twice. Dealing
/// damage to two opponents at once, she gains them 4 life in one go.
#[test]
fn yshtola_with_lifelink_gains_life_twice() {
    cr!("702.15b", "119.9", "608.2c");
    supported("Y'shtola, Night's Blessed");
    supported("Vito, Thorn of the Dusk Rose");
    for (players, lifelink) in [(2, true), (2, false), (3, true)] {
        let mut t = game_of(players);
        t.battlefield(P0, "Y'shtola, Night's Blessed");
        let vito = t.battlefield(P0, "Vito, Thorn of the Dusk Rose");
        rich(&mut t, P0);
        if lifelink {
            // "{3}{B}{B}: Creatures you control gain lifelink until end of turn."
            t.activate(P0, vito, 0, &[]).unwrap();
            t.resolve_all();
        }
        let card = t.hand(P0, "Divination");
        t.cast(P0, card).go();
        t.settle();
        assert_eq!(t.stack_len(), 2);
        t.resolve();
        let triggers = if lifelink { 2 } else { 1 };
        assert_eq!(triggers_on_stack(&t, "loses that much life"), triggers);
        let linked = if lifelink {
            2 * (players as i32 - 1)
        } else {
            0
        };
        assert_eq!(t.life(P0), 22 + linked);
        for _ in 0..triggers {
            t.answer_targets(P0, &[pl(P1)]);
        }
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - 2 - 2 - linked);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqr3ul3pm225 (Matt Tabak, Jun 4, 2025): "Put
/// one into your hand" is one of the cards revealed (Eye of Yawgmoth: "Reveal a number of cards from
/// the top of your library equal to the sacrificed creature's power. Put one into your hand and
/// exile the rest.") or looked at (Pillage the Bog: "Look at the top X cards of your library, where
/// X is twice the number of lands you control. Put one of them into your hand ..."): if there are
/// none, no card goes to the hand.
#[test]
fn one_of_no_cards_isnt_put_into_the_hand() {
    cr!("608.2c", "609.3", "107.1b");
    supported("Eye of Yawgmoth");
    supported("Pillage the Bog");
    // Ornithopter is a 0/2, Char-Rumbler a -1/3, Grizzly Bears a 2/2.
    for (creature, seen) in [
        ("Ornithopter", 0),
        ("Char-Rumbler", 0),
        ("Grizzly Bears", 2),
    ] {
        let mut t = game_of(2);
        let eye = t.battlefield(P0, "Eye of Yawgmoth");
        let creature = t.battlefield(P0, creature);
        islands_on_top(&mut t, P0, 3);
        let (library, hand) = (t.library_size(P0), t.hand_size(P0));
        rich(&mut t, P0);
        t.answer_choose(P0, &[obj(creature)]);
        t.activate(P0, eye, 0, &[]).unwrap();
        t.resolve_all();
        assert!(!t.on_battlefield(creature));
        assert_eq!(t.library_size(P0), library - seen);
        assert_eq!(t.hand_size(P0), hand + usize::from(seen > 0));
        let exiled = t.g.find_in_zone(Zone::Exile, "Island").len();
        assert_eq!(exiled, seen.saturating_sub(1));
    }
    for lands in [0, 1] {
        let mut t = game_of(2);
        t.lands(P0, "Forest", lands);
        rich(&mut t, P0);
        let card = t.hand(P0, "Pillage the Bog");
        islands_on_top(&mut t, P0, 3);
        t.cast(P0, card).go();
        let (library, hand) = (t.library_size(P0), t.hand_size(P0));
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + lands);
        assert_eq!(t.library_size(P0), library - lands);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqxd74myas23 and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqxddw4j7223 (Matt Tabak, Jun 6, 2025): a
/// creature spell that resolves and isn't a copy makes Overburden trigger ("Whenever a player puts a
/// nontoken creature onto the battlefield, that player returns a land they control to its owner's
/// hand."), for the spell's controller. A copy of one (Double Major: "Copy target creature spell you
/// control") becomes a token.
#[test]
fn overburden_sees_a_creature_spell_resolve_but_not_a_copy_of_one() {
    cr!("302.2", "608.3f");
    supported("Overburden");
    supported("Double Major");
    for copied in [false, true] {
        let mut t = game_of(2);
        t.battlefield(P1, "Overburden");
        let theirs = t.lands(P1, "Island", 2);
        let lands = t.lands(P0, "Forest", 4);
        rich(&mut t, P0);
        let card = t.hand(P0, "Grizzly Bears");
        let bears = t.cast(P0, card).go();
        if copied {
            let major = t.hand(P0, "Double Major");
            t.cast(P0, major).target(obj(bears)).go();
            t.resolve();
            t.resolve();
            // The copy has resolved.
            assert_eq!(tokens(&t, P0).len(), 1);
            assert_eq!(t.stack_len(), 1, "only the Bears spell: {}", t.dump_log());
        }
        t.resolve();
        assert_eq!(t.stack_len(), 1, "Overburden's ability");
        t.resolve_all();
        let left = lands.iter().filter(|l| t.on_battlefield(**l)).count();
        assert_eq!(left, 3);
        assert!(theirs.iter().all(|l| t.on_battlefield(*l)));
    }
}

/// See above: the wording of Overburden, and of Nature's Wrath, Thelon's Chant and Tourach's Chant,
/// names the player who put the permanent there, whoever controls the enchantment.
#[test]
fn overburdens_three_friends_name_the_player_who_plays_the_land() {
    cr!("305.1", "603.2");
    for (chant, land) in [("Thelon's Chant", "Swamp"), ("Tourach's Chant", "Forest")] {
        supported(chant);
        for p in [P0, P1] {
            let mut t = game_of(2);
            t.battlefield(P0, chant);
            t.set_step(p, Step::PrecombatMain);
            let card = t.hand(p, land);
            t.play_land(p, card).unwrap();
            t.resolve_all();
            let other = if p == P0 { P1 } else { P0 };
            assert_eq!((t.life(p), t.life(other)), (17, 20), "{chant}");
        }
    }
    // "Whenever a player puts an Island or blue permanent onto the battlefield, that player
    // sacrifices an Island or blue permanent of their choice."
    supported("Nature's Wrath");
    for p in [P0, P1] {
        let mut t = game_of(2);
        t.battlefield(P0, "Nature's Wrath");
        let (mine, theirs) = (t.battlefield(P0, "Island"), t.battlefield(P1, "Island"));
        t.set_step(p, Step::PrecombatMain);
        let card = t.hand(p, "Island");
        t.answer_choose(p, &[obj(if p == P0 { mine } else { theirs })]);
        t.play_land(p, card).unwrap();
        t.resolve_all();
        assert_eq!(t.on_battlefield(mine), p != P0);
        assert_eq!(t.on_battlefield(theirs), p != P1);
        assert_eq!(t.named_on_battlefield("Island").len(), 2);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lr45fihyok2c (Matt Tabak, Jun 8, 2025): all
/// the clashes of Hoarder's Greed ("You lose 2 life and draw two cards, then clash with an opponent.
/// If you win, repeat this process.") happen as it resolves. Marvo ("Whenever you win a clash, draw
/// a card. Then you may cast a spell from your hand with mana value 8 or less without paying its
/// mana cost.") triggers for each one won, and the abilities go on the stack once it's done.
#[test]
fn marvos_abilities_wait_for_all_the_clashes_of_hoarders_greed() {
    cr!("603.2", "603.3", "701.30d", "608.2c");
    supported("Hoarder's Greed");
    supported("Marvo, Deep Operative");
    let mut t = game_of(2);
    t.battlefield(P0, "Marvo, Deep Operative");
    // P0 draws two Islands and wins with the Giant, draws it and an Island and wins with the
    // Dreadmaw, draws it and an Island, and doesn't win with an Island.
    let cards = [
        "Island",
        "Island",
        "Hill Giant",
        "Island",
        "Colossal Dreadmaw",
        "Island",
        "Island",
        "Island",
        "Island",
    ];
    stack_library(&mut t, P0, &cards);
    cast_new(&mut t, P0, "Hoarder's Greed", &[]);
    t.resolve();
    assert_eq!(t.life(P0), 14, "three times");
    assert_eq!(drawn(&t, P0), 6, "no card of Marvo's yet");
    assert!(t.in_graveyard(P0, "Hoarder's Greed"));
    assert_eq!(triggers_on_stack(&t, "you win a clash"), 2);
    assert_eq!(t.stack_len(), 2);
    // One at a time, each with a spell cast that goes on top of the other.
    let giant = t.g.find_in_zone(Zone::Hand(P0), "Hill Giant")[0];
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(giant)]);
    t.resolve();
    assert_eq!(drawn(&t, P0), 7);
    assert_eq!(triggers_on_stack(&t, "you win a clash"), 1);
    assert_eq!(t.stack_len(), 2, "{}", t.dump_log());
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 0);
    t.resolve();
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
    assert_eq!(drawn(&t, P0), 7);
    t.resolve_all();
    assert_eq!(drawn(&t, P0), 8);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lrhnaplzic2c (Matt Tabak, Jun 13, 2025) and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lslwkwtcuk2n (Jun 27, 2025), in passing, as
/// the example an article should have used: with Innkeeper's Talent at level 3 ("If you would put
/// one or more counters on a permanent or player, put twice that many of each of those kinds of
/// counters on that permanent or player instead.") a Saga enters with two lore counters.
#[test]
fn a_saga_gets_twice_as_many_lore_counters_with_innkeepers_talent() {
    cr!("715.3a", "715.3c", "122.6a", "614.1a");
    supported("Innkeeper's Talent");
    supported("History of Benalia");
    for (level, entering, turned) in [(3, 2, 4), (2, 1, 2)] {
        let mut t = game_of(2);
        let talent = t.battlefield(P0, "Innkeeper's Talent");
        set_level(&mut t.g, talent, level);
        t.recompute();
        cast_new(&mut t, P0, "History of Benalia", &[]);
        t.resolve();
        let saga = t.named_on_battlefield("History of Benalia")[0];
        assert_eq!(t.counters(saga, LORE), entering);
        t.resolve_all();
        // "I, II — Create a 2/2 white Knight creature token with vigilance."
        assert_eq!(tokens(&t, P0).len(), entering as usize);
        next_upkeep(&mut t, P0);
        t.advance_to(P0, Step::PrecombatMain);
        assert_eq!(t.counters(saga, LORE), turned);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ls342ojgcc23 (Matt Tabak, Jun 20, 2025): The
/// Seriema ("7+ | Flying / Other tapped legendary creatures you control have indestructible.") has
/// both abilities of that part of its frame only with seven or more charge counters.
#[test]
fn the_seriema_gives_indestructible_only_at_seven_charge_counters() {
    cr!("722.2a", "722.2b");
    supported("The Seriema");
    for (counters, safe) in [(6, false), (7, true), (8, true)] {
        let mut t = game_of(2);
        let seriema = t.battlefield(P0, "The Seriema");
        put_counters(&mut t, seriema, CHARGE, counters);
        let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
        t.g.tap(isamaru);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.tap(bears);
        t.recompute();
        assert_eq!(t.obj_now(seriema).is(CardType::Creature), safe);
        destroy(&mut t, bears);
        assert!(!t.on_battlefield(bears), "not legendary");
        destroy(&mut t, isamaru);
        assert_eq!(t.on_battlefield(isamaru), safe, "{counters}");
        if safe {
            t.g.untap(isamaru);
            t.recompute();
            destroy(&mut t, isamaru);
            assert!(!t.on_battlefield(isamaru), "untapped");
        }
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ltuugja4fc2b (Matt Tabak, Jul 13, 2025):
/// whether a Spacecraft is an artifact creature is checked neither as station is activated nor as it
/// resolves, but constantly: it's one for as long as it has that many charge counters. Vampire
/// Hexmage: "Sacrifice this creature: Remove all counters from target permanent."
#[test]
fn a_spacecraft_is_a_creature_only_while_it_has_enough_charge_counters() {
    cr!("722.2b", "702.184a", "611.3a");
    supported("The Seriema");
    supported("Vampire Hexmage");
    let mut t = game_of(2);
    let seriema = t.battlefield(P0, "The Seriema");
    put_counters(&mut t, seriema, CHARGE, 6);
    // A 2/2, tapped for station.
    let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
    t.answer_choose(P0, &[obj(isamaru)]);
    t.activate(P0, seriema, 0, &[]).unwrap();
    t.recompute();
    assert!(t.obj(isamaru).tapped);
    assert!(!t.obj(seriema).is(CardType::Creature));
    t.resolve_all();
    assert_eq!(t.counters(seriema, CHARGE), 8);
    assert!(t.obj(seriema).is(CardType::Creature) && t.obj(seriema).is(CardType::Artifact));
    assert_eq!(t.pt(seriema), (5, 5));
    let hexmage = t.battlefield(P1, "Vampire Hexmage");
    t.activate(P1, hexmage, 0, &[obj(seriema)]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(seriema, CHARGE), 0);
    assert!(!t.obj(seriema).is(CardType::Creature) && t.obj(seriema).is(CardType::Artifact));
    // And again once it has them from elsewhere.
    put_counters(&mut t, seriema, CHARGE, 7);
    t.recompute();
    assert!(t.obj(seriema).is(CardType::Creature));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lsjvsloiys24 and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lsjvsm3jyk24 (Matt Tabak, Jun 26, 2025):
/// Pre-War Formalwear ("When this Equipment enters, return target creature card with mana value 3 or
/// less from your graveyard to the battlefield and attach this Equipment to it.") returns Cloud, who
/// isn't equipped yet as he enters and so triggers once. ("When Cloud enters, search your library
/// for an Equipment card ..." "As long as Cloud is equipped, if a triggered ability of Cloud or an
/// Equipment attached to it triggers, that ability triggers an additional time.")
#[test]
fn cloud_returned_by_pre_war_formalwear_enters_unequipped() {
    cr!("608.2c", "603.2d", "603.6a");
    let cloud_name = "Cloud, Midgar Mercenary";
    supported("Pre-War Formalwear");
    supported(cloud_name);
    let mut t = game_of(2);
    let cloud = t.graveyard(P0, cloud_name);
    t.answer_targets(P0, &[obj(cloud)]);
    t.enter(P0, "Pre-War Formalwear");
    t.resolve();
    let cloud = t.named_on_battlefield(cloud_name)[0];
    assert_eq!(t.pt(cloud), (4, 3), "equipped by now");
    assert_eq!(triggers_on_stack(&t, "for an Equipment card"), 1);
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lsjzo5tio22n (Matt Tabak, Jun 26, 2025, asked
/// about these cards and answering with the principle): each verb is its own action, in order, so the
/// token that Aether Snap exiles ("Remove all counters from all permanents and exile all tokens.")
/// has no counters by then, and Angelic Sleuth ("Whenever another permanent you control leaves the
/// battlefield, if it had counters on it, investigate.") doesn't trigger.
#[test]
fn a_token_that_aether_snap_exiles_has_no_counters() {
    cr!("608.2c", "603.10a", "603.4");
    interp!("for-each-tokens-counters-life-one-event");
    supported("Aether Snap");
    supported("Angelic Sleuth");
    for snapped in [true, false] {
        let mut t = game_of(2);
        t.battlefield(P0, "Angelic Sleuth");
        let soldier = create_token(&mut t, P0, "Soldier");
        let elf = create_token(&mut t, P0, "Elf");
        for id in [soldier, elf] {
            put_counters(&mut t, id, PLUS1, 2);
        }
        if snapped {
            cast_new(&mut t, P0, "Aether Snap", &[]);
            t.resolve();
        } else {
            destroy(&mut t, soldier);
        }
        assert!(!t.on_battlefield(soldier));
        assert_eq!(t.on_battlefield(elf), !snapped);
        assert_eq!(t.stack_len(), usize::from(!snapped), "{}", t.dump_log());
        t.resolve_all();
        let clues = t.g.permanents().filter(|o| o.chars.has_subtype("Clue"));
        assert_eq!(clues.count(), usize::from(!snapped));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lupmcahs2s2u (Matt Tabak, Jul 24, 2025) and
/// replies: "this creature" in Pactdoll Terror's ability ("Whenever this creature or another
/// artifact you control enters, each opponent loses 1 life and you gain 1 life.") is that object,
/// whatever its types are. The token Myrkul creates of it is an enchantment and nothing else.
#[test]
fn pactdoll_terror_sees_itself_enter_whatever_its_types_are() {
    cr!("700.7", "603.6a");
    supported("Pactdoll Terror");
    let mut t = game_of(2);
    t.battlefield(P0, "Myrkul, Lord of Bones");
    let terror = t.battlefield(P0, "Pactdoll Terror");
    t.answer_yes(P0, true);
    destroy(&mut t, terror);
    t.resolve();
    let token = tokens(&t, P0)[0];
    let c = &t.obj(token).chars;
    assert_eq!(c.name, "Pactdoll Terror");
    assert!(!c.is(CardType::Artifact) && !c.is(CardType::Creature));
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (21, 19));
    // Another permanent only if it's an artifact.
    t.enter(P0, "Grizzly Bears");
    t.settle();
    assert_eq!(t.stack_len(), 0);
    t.enter(P0, "Ornithopter");
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (22, 18));
}
