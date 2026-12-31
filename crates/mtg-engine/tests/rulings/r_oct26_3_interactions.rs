//! Rulings item rulings-oct26-3 — situations next to the rulings of Star Trek's cards from L to
//! Z that the rulings don't spell out, worked out from the rules: other replacement effects,
//! copies of copies and of tokens, objects that leave and come back, several events at once,
//! and Two-Headed Giant.

use crate::r_oct26_1_common::{e, named, plus1};
use crate::r_oct26_3_common::*;
use crate::r_p001_common::replacement_choices_since;
use crate::r_p007_common::player_hexproof;
use crate::r_p023_common::wolf_token;
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s02_common::can_play_land;
use crate::r_s03_common::{respond, to_blockers};
use crate::r_s04_common::{add_mana, next_upkeep, untapped_lands};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{attached_to, give_control, has_kw};
use crate::r_s08_common::is_tapped;
use crate::r_s10_common::attacking;
use crate::r_s17_common::{become_copy, token_copy};
use crate::r_s19_common::add_lore;
use crate::r_s24_common::enter_together;
use crate::r_s25_common::{abilities_from, cast_new, name_now};
use crate::r_s26_common::new_tokens;
use crate::r_s29_common::put_counters;
use crate::r_s30_common::pick_replacement;
use crate::r_s33_common::set_life;
use mtg_engine::decision::Answer;
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 and P1 against P2 and P3.
fn two_headed_giant() -> TestGame {
    TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]))
}

/// Puts `n` counters on the permanent, whatever would double or forbid them.
fn has_counters(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.objects[id.0 as usize].counters.insert(kind.into(), n);
    t.g.dirty = true;
}

/// P0 copies the only ability of `of` on the stack with Strionic Resonator.
fn copy_ability(t: &mut TestGame, of: ObjectId) {
    let resonator = t.battlefield(P0, "Strionic Resonator");
    let ability = abilities_from(t, of);
    assert_eq!(ability.len(), 1);
    add_mana(t, P0, ManaType::C, 2);
    t.activate(P0, resonator, 0, &[e(ability[0])]).unwrap();
}

// ---------------------------------------------------------------------------------------
// Warp Speed: "Lands you control enter untapped."
// ---------------------------------------------------------------------------------------

#[test]
fn warp_speed_counts_for_the_player_the_land_enters_under() {
    cr!("110.2a", "614.12");
    // Path to Exile: "Its controller may search their library for a basic land card, put that
    // card onto the battlefield tapped": it's P0's land, though P1 cast the spell.
    for (warp, tapped) in [(P0, false), (P1, true)] {
        let mut t = TestGame::new(2);
        t.battlefield(warp, "Warp Speed");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let forest = t.library_top(P0, "Forest");
        t.answer_yes(P0, true);
        t.answer_choose_moved(P0, &[e(forest)]);
        cast_new(&mut t, P1, "Path to Exile", &[e(bears)]);
        t.resolve_all();
        assert_eq!(t.obj_now(forest).controller, P0);
        assert!(t.on_battlefield(forest));
        assert_eq!(is_tapped(&t, forest), tapped);
    }
    // Yavimaya Dryad: "a Forest card, put it onto the battlefield tapped under target
    // player's control": P1's land, though P0 puts it there.
    for (warp, tapped) in [(P0, true), (P1, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(warp, "Warp Speed");
        let forest = t.library_top(P0, "Forest");
        t.answer_targets(P0, &[FOE]);
        enter(&mut t, P0, "Yavimaya Dryad");
        t.answer_yes(P0, true);
        t.answer_choose_moved(P0, &[e(forest)]);
        t.resolve_all();
        assert!(t.on_battlefield(forest));
        assert_eq!(t.obj_now(forest).controller, P1);
        assert_eq!(is_tapped(&t, forest), tapped);
    }
}

#[test]
fn warp_speed_checks_the_permanent_as_it_would_exist() {
    cr!("614.12", "616.1c");
    // Copy Land becomes a copy of Boros Guildgate first; then the copied "This land enters
    // tapped" and Warp Speed's effect apply in the order P0 chooses.
    for (warp_first, tapped) in [(true, true), (false, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Warp Speed");
        let gate = t.battlefield(P1, "Boros Guildgate");
        if warp_first {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Warp Speed"));
        } else {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Guildgate"));
        }
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(gate)]);
        let from = t.asked().len();
        let copy = cast_new(&mut t, P0, "Copy Land", &[]);
        t.resolve_all();
        assert_eq!(name_now(&t, copy), "Boros Guildgate");
        assert_eq!(replacement_choices_since(&t, P0, from).len(), 1);
        assert_eq!(is_tapped(&t, copy), tapped);
    }
    // Under Blood Moon ("Nonbasic lands are Mountains.") the Guildgate would have no such
    // ability: there's nothing to order.
    for moon in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Warp Speed");
        if moon {
            t.battlefield(P1, "Blood Moon");
        }
        respond(&mut t, P0, |g, d| pick_replacement(g, d, "Warp Speed"));
        let from = t.asked().len();
        let gate = t.hand(P0, "Boros Guildgate");
        t.play_land(P0, gate).unwrap();
        let choices = replacement_choices_since(&t, P0, from);
        assert_eq!(choices.len(), usize::from(!moon));
        assert_eq!(is_tapped(&t, gate), !moon);
    }
    // Ashaya: "Nontoken creatures you control are Forest lands in addition to their other
    // types." Reassembling Skeleton ("Return this card from your graveyard to the battlefield
    // tapped.") would be a land under P0's control only with P0's Ashaya.
    for (ashaya, tapped) in [(Some(P0), false), (Some(P1), true), (None, true)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Warp Speed");
        if let Some(p) = ashaya {
            t.battlefield(p, "Ashaya, Soul of the Wild");
        }
        let skeleton = t.graveyard(P0, "Reassembling Skeleton");
        add_mana(&mut t, P0, ManaType::B, 2);
        t.activate(P0, skeleton, 0, &[]).unwrap();
        t.resolve_all();
        assert!(t.on_battlefield(skeleton));
        assert_eq!(is_tapped(&t, skeleton), tapped, "{ashaya:?}");
    }
}

#[test]
fn warp_speed_applied_last_beats_every_effect_that_taps_the_land() {
    cr!("614.5", "616.1", "616.1e", "616.1f");
    // P1's Kismet ("Artifacts, creatures, and lands your opponents control enter tapped.")
    // and the Guildgate's own ability: each applies once, and the last one decides.
    type Pick = fn(&mtg_engine::game::Game, &mtg_engine::decision::Decision) -> Option<Answer>;
    let warp: Pick = |g, d| pick_replacement(g, d, "Warp Speed");
    let kismet: Pick = |g, d| pick_replacement(g, d, "Kismet");
    let gate: Pick = |g, d| pick_replacement(g, d, "Guildgate");
    for (order, tapped) in [
        ([warp, gate, kismet], true),
        ([gate, warp, kismet], true),
        ([gate, kismet, warp], false),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Warp Speed");
        t.battlefield(P1, "Kismet");
        // (The one added last answers first.)
        for pick in order.into_iter().rev() {
            respond(&mut t, P0, pick);
        }
        let from = t.asked().len();
        let land = t.hand(P0, "Boros Guildgate");
        t.play_land(P0, land).unwrap();
        let options: Vec<usize> = replacement_choices_since(&t, P0, from)
            .iter()
            .map(Vec::len)
            .collect();
        assert_eq!(options, [3, 2]);
        assert_eq!(is_tapped(&t, land), tapped);
    }
    // P1's Thalia, Heretic Cathar ("Creatures and nonbasic lands your opponents control enter
    // tapped.") doesn't affect a basic land: it's untapped, with nothing to choose.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Warp Speed");
    t.battlefield(P1, "Thalia, Heretic Cathar");
    let from = t.asked().len();
    let forest = t.hand(P0, "Forest");
    t.play_land(P0, forest).unwrap();
    assert!(!is_tapped(&t, forest));
    assert!(replacement_choices_since(&t, P0, from).is_empty());
}

#[test]
fn a_land_put_onto_the_battlefield_attacking_enters_untapped() {
    cr!("508.4", "614.12");
    // Ilharg: "you may put a creature card from your hand onto the battlefield tapped and
    // attacking." Dryad Arbor is a land: untapped with Warp Speed, and attacking all the same.
    for warp in [false, true] {
        let mut t = TestGame::new(2);
        if warp {
            t.battlefield(P0, "Warp Speed");
        }
        let boar = t.battlefield(P0, "Ilharg, the Raze-Boar");
        let arbor = t.hand(P0, "Dryad Arbor");
        attack_with(&mut t, &[(boar, FOE)]);
        t.answer_yes(P0, true);
        t.answer_choose_moved(P0, &[e(arbor)]);
        t.resolve_all();
        assert!(t.on_battlefield(arbor) && attacking(&t, arbor));
        assert_eq!(is_tapped(&t, arbor), !warp);
    }
}

// ---------------------------------------------------------------------------------------
// The City on the Edge of Forever: "Permanents can't phase in."
// ---------------------------------------------------------------------------------------

#[test]
fn a_human_that_phases_in_first_stops_the_opponents_permanents() {
    cr!("502.1", "702.26a", "702.26b", "702.26c");
    const CITY: &str = "The City on the Edge of Forever";
    // P0's Human and P1's Giant are phased out. P0's untap step comes first: the Human is back
    // for P1's, and keeps the Giant out until the untap step after it has left.
    let mut t = TestGame::new(2);
    let city = t.enter(P0, CITY);
    t.resolve_all();
    move_to(&mut t, city, Zone::Exile);
    let human = tokens(&t, P0)[0];
    t.set_step(P1, Step::PrecombatMain);
    let giant = t.battlefield(P1, "Hill Giant");
    for id in [human, giant] {
        cast_new(&mut t, P1, "Reality Ripple", &[e(id)]);
        t.resolve_all();
        assert!(!phased_in(&t, id));
    }
    t.advance_to(P0, Step::Upkeep);
    assert!(phased_in(&t, human));
    t.advance_to(P1, Step::Upkeep);
    assert!(!phased_in(&t, giant));
    dies(&mut t, human);
    t.advance_to(P0, Step::Upkeep);
    assert!(!phased_in(&t, giant));
    t.advance_to(P1, Step::Upkeep);
    assert!(phased_in(&t, giant));
    // A second City phases out the first one's Human: once its own is gone too, nothing stops
    // P1's from phasing in, nor the first Human itself after that.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let mut humans = Vec::new();
    for p in [P0, P1] {
        let city = t.enter(p, CITY);
        t.resolve_all();
        humans.push(tokens(&t, p)[0]);
        move_to(&mut t, city, Zone::Exile);
    }
    assert!(!phased_in(&t, humans[0]) && phased_in(&t, humans[1]));
    dies(&mut t, humans[1]);
    t.advance_to(P1, Step::Upkeep);
    assert!(phased_in(&t, giant));
    assert!(!phased_in(&t, bears) && !phased_in(&t, humans[0]));
    t.advance_to(P0, Step::Upkeep);
    assert!(phased_in(&t, bears) && phased_in(&t, humans[0]));
}

// ---------------------------------------------------------------------------------------
// Troubling Tribbles: "create a token that's a copy of this creature."
// ---------------------------------------------------------------------------------------

#[test]
fn the_tribbles_token_goes_to_the_abilitys_controller() {
    cr!("603.3a", "608.2h", "707.10");
    const TRIBBLES: &str = "Troubling Tribbles";
    // P1 takes the Tribbles with P0's ability on the stack.
    let mut t = TestGame::new(2);
    let tribbles = t.battlefield(P0, TRIBBLES);
    next_upkeep(&mut t, P0);
    give_control(&mut t, tribbles, P1);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 1);
    assert!(tokens(&t, P1).is_empty());
    // The ability is copied and the Tribbles die: a token for each of the two.
    let mut t = TestGame::new(2);
    let tribbles = t.battlefield(P0, TRIBBLES);
    next_upkeep(&mut t, P0);
    copy_ability(&mut t, tribbles);
    dies(&mut t, tribbles);
    t.resolve_all();
    assert_eq!(named(&t, P0, TRIBBLES).len(), 2);
}

#[test]
fn tribbles_with_menace_make_tribbles_with_menace() {
    cr!("707.3", "707.9a");
    // P0's copy of P1's Tribbles "except it has menace" (Mirror Universe Intrusion): menace is
    // part of what the tokens it makes copy.
    let mut t = TestGame::new(2);
    let tribbles = t.battlefield(P1, "Troubling Tribbles");
    cast_new(&mut t, P0, "Mirror Universe Intrusion", &[e(tribbles)]);
    t.resolve_all();
    for n in [2, 4] {
        next_upkeep(&mut t, P0);
        t.resolve_all();
        let made = tokens(&t, P0);
        assert_eq!(made.len(), n);
        for id in made {
            assert_eq!(name_now(&t, id), "Troubling Tribbles");
            assert!(has_kw(&t, id, KeywordKind::Menace));
        }
    }
    assert!(!has_kw(&t, tribbles, KeywordKind::Menace));
}

// ---------------------------------------------------------------------------------------
// Replicator: "Create a tapped token that's a copy of target token you control."
// ---------------------------------------------------------------------------------------

/// P0's Replicator copies the token `of`. Returns the new token.
fn replicate(t: &mut TestGame, of: ObjectId) -> ObjectId {
    let replicator = t.battlefield(P0, "Replicator");
    add_mana(t, P0, ManaType::C, 2);
    let before = t.g.battlefield.clone();
    t.activate(P0, replicator, 0, &[e(of)]).unwrap();
    t.resolve_all();
    let made = new_tokens(t, P0, &before);
    assert_eq!(made.len(), 1);
    assert!(is_tapped(t, made[0]));
    made[0]
}

#[test]
fn replicator_copies_what_the_creating_effect_gave_a_token() {
    cr!("111.3", "702.129a", "707.2", "707.9a");
    // Kiki-Jiki: "Create a token that's a copy of target nonlegendary creature you control,
    // except it has haste. Sacrifice it at the beginning of the next end step." The new token
    // has haste, and isn't the one that's sacrificed.
    supported("Kiki-Jiki, Mirror Breaker");
    let mut t = TestGame::new(2);
    let kiki = t.battlefield(P0, "Kiki-Jiki, Mirror Breaker");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.activate(P0, kiki, 0, &[e(bears)]).unwrap();
    t.resolve_all();
    let token = tokens(&t, P0)[0];
    let copy = replicate(&mut t, token);
    assert_eq!(name_now(&t, copy), "Grizzly Bears");
    assert!(has_kw(&t, copy, KeywordKind::Haste));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(token) && t.on_battlefield(copy));
    // Champion of Wits, eternalized: "except it's a 4/4 black Zombie Snake Wizard with no mana
    // cost".
    supported("Champion of Wits");
    let mut t = TestGame::new(2);
    let champion = t.graveyard(P0, "Champion of Wits");
    add_mana(&mut t, P0, ManaType::U, 7);
    t.answer_yes(P0, false);
    t.activate(P0, champion, 0, &[]).unwrap();
    t.resolve_all();
    let token = tokens(&t, P0)[0];
    t.answer_yes(P0, false);
    let copy = replicate(&mut t, token);
    assert_eq!((t.pt(token), t.pt(copy)), ((4, 4), (4, 4)));
    let chars = &t.obj_now(copy).chars;
    assert_eq!(chars.colors, ColorSet::single(Color::Black));
    assert!(chars.has_subtype("Zombie") && chars.has_subtype("Snake"));
    assert!(chars.mana_cost.is_none());
}

#[test]
fn replicator_copies_a_double_faced_token_with_the_same_face_up() {
    cr!("111.10i", "707.2", "707.8a");
    // Eyes of Gitaxias: "Incubate 3." The copy of the Incubator token has no counters, and can
    // be transformed: with Glorious Anthem, the 0/0 Phyrexian token it becomes is a 1/1.
    supported("Eyes of Gitaxias");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Glorious Anthem");
    cast_new(&mut t, P0, "Eyes of Gitaxias", &[]);
    t.resolve_all();
    let incubator = tokens(&t, P0)[0];
    assert_eq!(plus1(&t, incubator), 3);
    let copy = replicate(&mut t, incubator);
    assert_eq!(name_now(&t, copy), name_now(&t, incubator));
    assert_eq!(plus1(&t, copy), 0);
    assert!(t.obj_now(copy).is(CardType::Artifact) && !t.obj_now(copy).is(CardType::Creature));
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, copy, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(copy).is(CardType::Creature));
    assert_eq!(t.pt(copy), (1, 1));
    // A copy of that one enters with its back face up.
    let phyrexian = replicate(&mut t, copy);
    assert_eq!(name_now(&t, phyrexian), name_now(&t, copy));
    assert!(t.obj_now(phyrexian).is(CardType::Creature));
    assert_eq!(t.pt(phyrexian), (1, 1));
}

#[test]
fn the_player_chooses_what_replicators_aura_token_enchants() {
    cr!("303.4f", "704.5z", "707.2");
    // Cursed Courtier (3/3): "create a Cursed Role token attached to it. (Enchanted creature
    // is 1/1.)" Replicator's effect doesn't say what the copy enchants: any creature, also
    // the Courtier itself, where only the newer of the two Roles stays.
    supported("Cursed Courtier");
    for n in 0..3 {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        let courtier = enter(&mut t, P0, "Cursed Courtier");
        t.resolve_all();
        let role = tokens(&t, P0)[0];
        assert_eq!(attached_to(&t, role), Some(e(courtier)));
        let host = [bears, giant, courtier][n];
        t.answer_choose(P0, &[e(host)]);
        let copy = replicate(&mut t, role);
        assert_eq!(attached_to(&t, copy), Some(e(host)), "{n}");
        assert_eq!(t.on_battlefield(role), host != courtier);
        assert_eq!((t.pt(host), t.pt(courtier)), ((1, 1), (1, 1)));
    }
}

// ---------------------------------------------------------------------------------------
// Nog, Ambitious Cadet: changes without a duration.
// ---------------------------------------------------------------------------------------

#[test]
fn nogs_changes_arent_copied_and_apply_over_a_copy_effect() {
    cr!("613.1a", "613.1d", "613.1f", "613.4b", "707.2");
    // A copy of Nog the Officer is Nog as printed.
    let (mut t, nog) = officer_nog();
    let copy = token_copy(&mut t, P1, nog)[0];
    assert_eq!(types(&t, copy), ["Ferengi", "Rogue"]);
    assert_eq!((t.pt(copy), surveils(&t, copy)), ((2, 2), 0));
    let forest = t.graveyard(P1, "Forest");
    t.set_step(P1, Step::PrecombatMain);
    assert!(!can_play_land(&mut t, P1, forest));
    // As a copy of Hill Giant (Cytoshape), he's still a 3/4 Ferengi Officer with what he
    // gained: the copy effect changes only what's under it.
    let (mut t, nog) = officer_nog();
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[e(nog)]);
    t.answer_choose(P0, &[e(giant)]);
    cast_new(&mut t, P0, "Cytoshape", &[]);
    t.resolve_all();
    assert_eq!(name_now(&t, nog), "Hill Giant");
    assert_eq!(types(&t, nog), ["Ferengi", "Officer"]);
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((3, 4), 1));
    assert!(!has_kw(&t, nog, KeywordKind::Menace));
    let forest = t.graveyard(P0, "Forest");
    assert!(can_play_land(&mut t, P0, forest));
}

#[test]
fn nogs_changes_and_humility_apply_in_timestamp_order() {
    cr!("613.1f", "613.4b", "613.7", "613.7a", "613.7b");
    // Humility ("All creatures lose all abilities and have base power and toughness 1/1.")
    // comes in response to the first ability, which is on the stack all the same.
    let mut t = TestGame::new(2);
    let nog = t.battlefield(P0, NOG);
    use_nog(&mut t, nog, 0);
    let humility = t.battlefield(P1, "Humility");
    t.settle();
    assert_eq!(t.pt(nog), (1, 1));
    t.resolve_all();
    assert_eq!(types(&t, nog), ["Ferengi", "Scout"]);
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((3, 4), 1));
    assert!(!has_kw(&t, nog, KeywordKind::Menace));
    dies(&mut t, humility);
    assert!(has_kw(&t, nog, KeywordKind::Menace));
    // One that comes later takes it all, except the creature types.
    t.battlefield(P1, "Humility");
    t.g.recompute();
    assert_eq!(types(&t, nog), ["Ferengi", "Scout"]);
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((1, 1), 0));
}

#[test]
fn nogs_last_ability_twice_gives_two_additional_lands() {
    cr!("305.2", "305.2a");
    // Maskwood Nexus, which comes later, makes the Officer a Scout again.
    let (mut t, nog) = officer_nog();
    t.battlefield(P0, "Maskwood Nexus");
    use_nog(&mut t, nog, 1);
    t.resolve_all();
    let played = (0..5)
        .filter(|_| {
            let forest = t.hand(P0, "Forest");
            t.play_land(P0, forest).is_ok()
        })
        .count();
    assert_eq!(played, 3);
}

// ---------------------------------------------------------------------------------------
// Mr. Spock: "If you would draw a card, draw two cards instead."
// ---------------------------------------------------------------------------------------

#[test]
fn mr_spocks_draws_are_limited_and_replaced_like_any_others() {
    cr!("101.2", "121.2", "614.11", "614.11a", "616.1", "616.1f");
    // P1's Narset: "Each opponent can't draw more than one card each turn."
    let mut t = TestGame::new(2);
    t.battlefield(P0, SPOCK);
    t.battlefield(P1, "Narset, Parter of Veils");
    cast_new(&mut t, P0, "Harmonize", &[]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
    // Teferi's Ageless Insight: "If you would draw a card except the first one you draw in
    // each of your draw steps, draw two cards instead." A draw becomes four; in P0's draw step
    // the first of Mr. Spock's two draws stays one.
    let mut t = TestGame::new(2);
    t.battlefield(P0, SPOCK);
    t.battlefield(P0, "Teferi's Ageless Insight");
    cast_new(&mut t, P0, "Accumulated Knowledge", &[]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 4);
    t.advance_to(P1, Step::Upkeep);
    let hand = t.hand_size(P0);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.hand_size(P0), hand + 3);
    // Underrealm Lich: "If you would draw a card, instead look at the top three cards of your
    // library, then put one into your hand and the rest into your graveyard." Applied first,
    // no draw is left to double. Words of Worship: "The next time you would draw a card this
    // turn, you gain 5 life instead": the same, or one of the two draws.
    for (card, spock_first, hand, graveyard, life) in [
        ("Underrealm Lich", true, 2, 4, 20),
        ("Underrealm Lich", false, 1, 2, 20),
        ("Words of Worship", true, 1, 0, 25),
        ("Words of Worship", false, 0, 0, 25),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, SPOCK);
        let other = t.battlefield(P0, card);
        if card == "Words of Worship" {
            add_mana(&mut t, P0, ManaType::C, 1);
            t.activate(P0, other, 0, &[]).unwrap();
            t.resolve_all();
        }
        if spock_first {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Mr. Spock"));
        } else {
            respond(&mut t, P0, |g, d| {
                pick_replacement(g, d, "Lich").or_else(|| pick_replacement(g, d, "Words"))
            });
        }
        cast_new(&mut t, P0, "Accumulated Knowledge", &[]);
        t.resolve_all();
        // (And Accumulated Knowledge itself in the graveyard.)
        assert_eq!(
            (t.hand_size(P0), t.graveyard_size(P0), t.life(P0)),
            (hand, graveyard + 1, life),
            "{card}, Mr. Spock's first: {spock_first}"
        );
    }
}

#[test]
fn mr_spock_and_laboratory_maniac_with_one_card_or_none_left() {
    cr!("104.2b", "614.11", "614.11a");
    // "If you would draw a card while your library has no cards in it, you win the game
    // instead": the second of the two draws, or the first.
    for left in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, SPOCK);
        t.battlefield(P0, "Laboratory Maniac");
        t.g.players[0].library.truncate(left);
        cast_new(&mut t, P0, "Accumulated Knowledge", &[]);
        t.resolve();
        assert!(!t.has_lost(P0) && t.has_lost(P1), "{left}");
    }
}

// ---------------------------------------------------------------------------------------
// Live Long and Prosper
// ---------------------------------------------------------------------------------------

#[test]
fn live_long_and_prosper_does_the_rest_if_life_cant_be_gained() {
    cr!("101.2", "101.3", "701.10d", "402.2");
    // P1's Erebos: "Your opponents can't gain life." P0's Platinum Emperion: "Your life total
    // can't change." P0 still draws as many cards as they have in hand.
    for (p, name) in [(P1, "Erebos, God of the Dead"), (P0, "Platinum Emperion")] {
        let mut t = TestGame::new(2);
        t.battlefield(p, name);
        set_life(&mut t, P0, 7);
        t.hand(P0, "Forest");
        cast_new(&mut t, P0, "Live Long and Prosper", &[]);
        t.resolve_all();
        assert_eq!((t.life(P0), t.hand_size(P0)), (7, 2), "{name}");
    }
    // "You have no maximum hand size until your next turn": ten cards stay through this turn's
    // cleanup step, and P0 discards down to seven in the next one's.
    let mut t = TestGame::new(2);
    for _ in 0..5 {
        t.hand(P0, "Forest");
    }
    cast_new(&mut t, P0, "Live Long and Prosper", &[]);
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.hand_size(P0), 10);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.hand_size(P0), 11);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.hand_size(P0), 7);
}

// ---------------------------------------------------------------------------------------
// Neelix and Sickbay: life gained.
// ---------------------------------------------------------------------------------------

#[test]
fn neelix_and_life_gained_from_a_single_source_or_none() {
    cr!("119.9", "120.3f", "702.15e");
    // Soulfire Grand Master: "Instant and sorcery spells you control have lifelink." Pyroclasm
    // deals 2 damage to each of four creatures: 8 life at once.
    supported("Soulfire Grand Master");
    let mut t = TestGame::new(2);
    let neelix = t.battlefield(P0, "Neelix, Moral Support");
    put_counters(&mut t, neelix, counters::PLUS1, 5);
    t.battlefield(P0, "Soulfire Grand Master");
    t.battlefield(P1, "Grizzly Bears");
    t.battlefield(P1, "Grizzly Bears");
    cast_new(&mut t, P0, "Pyroclasm", &[]);
    t.resolve();
    assert_eq!(t.life(P0), 28);
    assert_eq!(abilities_from(&t, neelix).len(), 1);
    // Species 8472 without a land: P0 gains 0 life, which is no event.
    let mut t = TestGame::new(2);
    let neelix = t.battlefield(P0, "Neelix, Moral Support");
    enter(&mut t, P0, "Species 8472");
    t.resolve();
    assert_eq!(t.life(P0), 20);
    assert!(abilities_from(&t, neelix).is_empty());
}

#[test]
fn only_life_you_gain_yourself_counts_in_two_headed_giant() {
    cr!("810.9", "120.3f", "702.15e");
    // Creatures with lifelink of both players deal combat damage at the same time: P0 gains
    // life once, and P1 once.
    let mut t = two_headed_giant();
    let neelix = t.battlefield(P0, "Neelix, Moral Support");
    let hawk = t.battlefield(P0, "Healer's Hawk");
    let child = t.battlefield(P1, "Child of Night");
    let life = t.life(P0);
    let foe = Entity::Player(P2);
    attack_with(&mut t, &[(hawk, foe), (child, foe)]);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(t.life(P0), life + 3);
    assert_eq!(abilities_from(&t, neelix).len(), 1);
    // Sickbay: "where X is one plus the amount of life you gained this turn": 1 + 1.
    let mut t = two_headed_giant();
    t.battlefield(P0, "Sickbay");
    let bears = t.battlefield(P0, "Grizzly Bears");
    gain(&mut t, P1, 3);
    gain(&mut t, P0, 1);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.answer_targets(P0, &[e(bears)]);
    t.resolve_all();
    assert_eq!(plus1(&t, bears), 2);
}

// ---------------------------------------------------------------------------------------
// "Whenever you attack" and "if a creature is attacking you" in Two-Headed Giant.
// ---------------------------------------------------------------------------------------

#[test]
fn whose_creatures_attack_whom_in_two_headed_giant() {
    cr!("508.3d", "805.10a");
    // "Whenever you attack": one or more creatures P0 controls, not only a teammate's.
    for mine in [true, false] {
        let mut t = two_headed_giant();
        let laan = t.battlefield(P0, "La'An Noonien-Singh, Security");
        let wurm = t.battlefield(P0, "Craw Wurm");
        let theirs = t.battlefield(P1, "Craw Wurm");
        let attacker = if mine { wurm } else { theirs };
        attack_with(&mut t, &[(attacker, Entity::Player(P2))]);
        assert_eq!(abilities_from(&t, laan).len(), usize::from(mine));
    }
    // Red Alert!: "This spell costs {2} less to cast if a creature is attacking you."
    for (attacked, paid) in [(P0, 1), (P1, 3)] {
        let mut t = two_headed_giant();
        t.lands(P0, "Mountain", 3);
        let bears = t.battlefield(P2, "Grizzly Bears");
        let alert = t.hand(P0, "Red Alert!");
        t.set_step(P2, Step::PrecombatMain);
        attack_with(&mut t, &[(bears, Entity::Player(attacked))]);
        t.cast_with(P0, alert, &[]).unwrap();
        assert_eq!(3 - untapped_lands(&t, P0), paid, "{attacked}");
    }
}

// ---------------------------------------------------------------------------------------
// Support Mission and Vengeance Mission: "put a quest counter on this enchantment."
// ---------------------------------------------------------------------------------------

#[test]
fn a_mission_counts_each_creature_of_one_event() {
    cr!("603.2c", "603.6a", "603.10a", "608.2h");
    // Two creatures enter together: the fourth counter, then the fifth.
    let mut t = TestGame::new(2);
    let mission = t.battlefield(P0, "Support Mission");
    put_counters(&mut t, mission, "quest", 3);
    let ids = enter_together(&mut t, &[(P0, "Grizzly Bears"), (P0, "Hill Giant")]);
    assert_eq!(abilities_from(&t, mission).len(), 2);
    t.resolve_all();
    let mut n = [plus1(&t, ids[0]), plus1(&t, ids[1])];
    n.sort_unstable();
    assert_eq!(n, [1, 2]);
    // Two die together: the sixth and the seventh.
    let mut t = TestGame::new(2);
    let mission = t.battlefield(P0, "Vengeance Mission");
    put_counters(&mut t, mission, "quest", 5);
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Grizzly Bears");
    cast_new(&mut t, P0, "Pyroclasm", &[]);
    t.resolve();
    assert_eq!(abilities_from(&t, mission).len(), 2);
    t.resolve_all();
    assert_eq!((t.counters(mission, "quest"), t.life(P1)), (7, 17));
    // Opalescence makes the Mission a creature that dies with the others: it sees itself die
    // too, and its counters are those it had as it left, which no more are put on.
    for (quests, lost) in [(6, 2), (7, 4)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Opalescence");
        let mission = t.battlefield(P0, "Vengeance Mission");
        put_counters(&mut t, mission, "quest", quests);
        t.battlefield(P1, "Grizzly Bears");
        t.set_step(P1, Step::PrecombatMain);
        cast_new(&mut t, P1, "Day of Judgment", &[]);
        t.resolve();
        assert_eq!(abilities_from(&t, mission).len(), 2);
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - lost);
    }
}

#[test]
fn a_mission_goes_by_the_counters_it_has_whatever_was_put_on_it() {
    cr!("101.2", "101.3", "608.2b", "614.16");
    // The quest counters before, a permanent that changes how many are put on, the counters
    // after, and the life P1 loses.
    for (quests, other, after, lost) in [
        (4, "Doubling Season", 6, 1),
        (5, "Doubling Season", 7, 2),
        (6, "Solemnity", 6, 1),
        (7, "Solemnity", 7, 2),
    ] {
        let mut t = TestGame::new(2);
        let mission = t.battlefield(P0, "Vengeance Mission");
        t.battlefield(P0, other);
        has_counters(&mut t, mission, "quest", quests);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_targets(P0, &[FOE]);
        dies(&mut t, bears);
        t.resolve_all();
        let now = (t.counters(mission, "quest"), t.life(P1));
        assert_eq!(now, (after, 20 - lost), "{quests}, {other}");
    }
    // Support Mission's +1/+1 counters are doubled as well.
    for (quests, n) in [(2, 2), (3, 4)] {
        let mut t = TestGame::new(2);
        let mission = t.battlefield(P0, "Support Mission");
        t.battlefield(P0, "Doubling Season");
        has_counters(&mut t, mission, "quest", quests);
        let bears = enter(&mut t, P0, "Grizzly Bears");
        t.resolve_all();
        assert_eq!(t.counters(mission, "quest"), quests + 2);
        assert_eq!(plus1(&t, bears), n);
    }
    // The opponent is no legal target any more: no quest counter either.
    let mut t = TestGame::new(2);
    let mission = t.battlefield(P0, "Vengeance Mission");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[FOE]);
    dies(&mut t, bears);
    player_hexproof(&mut t, P1);
    t.resolve_all();
    assert_eq!((t.counters(mission, "quest"), t.life(P1)), (0, 20));
}

#[test]
fn support_missions_creature_that_left_gets_no_counter() {
    cr!("101.3", "400.7");
    // Cloudshift with the ability on the stack: the creature that comes back is another one,
    // for which the ability triggers again. The first puts only the quest counter.
    let mut t = TestGame::new(2);
    let mission = t.battlefield(P0, "Support Mission");
    put_counters(&mut t, mission, "quest", 2);
    let bears = enter(&mut t, P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Cloudshift", &[e(bears)]);
    t.resolve();
    assert_eq!(abilities_from(&t, mission).len(), 2);
    t.resolve_all();
    assert_eq!(t.counters(mission, "quest"), 4);
    assert_eq!(plus1(&t, bears), 1);
}

// ---------------------------------------------------------------------------------------
// Primary Unimatrix Adjunct: "Artifact creatures you control have double strike."
// ---------------------------------------------------------------------------------------

#[test]
fn double_strike_gained_between_the_combat_damage_steps() {
    cr!("510.4", "702.4b", "702.4d");
    // White Knight (2/2, first strike) gains double strike and +1/+1 after the first step.
    let mut t = TestGame::new(2);
    let knight = t.battlefield(P0, "White Knight");
    attack_with(&mut t, &[(knight, FOE)]);
    t.advance_to(P0, Step::FirstStrikeDamage);
    assert_eq!(t.life(P1), 18);
    cast_new(&mut t, P0, "Kaya's Onslaught", &[e(knight)]);
    t.resolve_all();
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 15);
    // The Adjunct enters between the steps: Memnite (1/1) dealt no damage in the first, and
    // deals it once in the second.
    let mut t = TestGame::new(2);
    let knight = t.battlefield(P0, "White Knight");
    let memnite = t.battlefield(P0, "Memnite");
    attack_with(&mut t, &[(knight, FOE), (memnite, FOE)]);
    t.advance_to(P0, Step::FirstStrikeDamage);
    assert_eq!(t.life(P1), 18);
    enter(&mut t, P0, "Primary Unimatrix Adjunct");
    assert!(has_kw(&t, memnite, KeywordKind::DoubleStrike));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 17);
    // The Adjunct dies in the first step itself, blocked by Porcelain Legionnaire (3/1, first
    // strike): Memnite dealt its damage there and deals no more.
    let mut t = TestGame::new(2);
    let adjunct = t.battlefield(P0, "Primary Unimatrix Adjunct");
    let memnite = t.battlefield(P0, "Memnite");
    let legionnaire = t.battlefield(P1, "Porcelain Legionnaire");
    to_blockers(
        &mut t,
        &[(adjunct, FOE), (memnite, FOE)],
        &[(legionnaire, adjunct)],
    );
    t.advance_to(P0, Step::EndOfCombat);
    assert!(!t.on_battlefield(adjunct) && !t.on_battlefield(legionnaire));
    assert_eq!(t.life(P1), 19);
}

// ---------------------------------------------------------------------------------------
// Pure Energy: beamed up by returning one of its own targets.
// ---------------------------------------------------------------------------------------

#[test]
fn pure_energy_may_target_the_creature_its_cost_returns() {
    cr!("601.2c", "601.2d", "601.2h", "608.2b");
    // Targets and the division are chosen before costs are paid: the returned creature's
    // counter is lost, and with no other target the spell doesn't resolve.
    for both in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let card = t.graveyard(P0, "Pure Energy");
        t.lands(P0, "Plains", 3);
        t.answer_choose(P0, &[e(bears)]);
        let all = [e(bears), e(giant)];
        let targets = if both { &all[..] } else { &all[..1] };
        let beam = CastMethod::Keyword(KeywordKind::BeamMeUp);
        t.cast(P0, card).method(beam).targets(targets).go();
        assert_eq!(t.zone(bears), Zone::Hand(P0));
        t.resolve_all();
        assert_eq!(plus1(&t, giant), u32::from(both));
        // "Then exile this spell."
        assert_eq!(t.zone(card), Zone::Exile);
    }
}

// ---------------------------------------------------------------------------------------
// The Measure of a Man, Test of Priorities and Malfunctioning Holodeck: exiled cards.
// ---------------------------------------------------------------------------------------

/// Two more lore counters on P0's The Measure of a Man, and the chapters resolve.
fn last_chapters(t: &mut TestGame, saga: ObjectId) {
    for _ in 0..2 {
        add_lore(t, saga, 1);
        t.resolve_all();
    }
}

#[test]
fn the_measure_of_a_man_returns_its_exiled_cards_together() {
    cr!("603.6a", "607.3", "608.2f");
    // Soul Warden ("Whenever another creature enters, you gain 1 life.") and Grizzly Bears,
    // exiled by the first chapter and its copy in either order, return at the same time: she
    // sees the Bears enter. With the chapter's own 2 life, that's 3.
    for names in [
        ["Soul Warden", "Grizzly Bears"],
        ["Grizzly Bears", "Soul Warden"],
    ] {
        let mut t = TestGame::new(2);
        let [first, second] = names.map(|n| t.battlefield(P0, n));
        t.answer_targets(P0, &[e(first)]);
        let saga = enter(&mut t, P0, "The Measure of a Man");
        copy_ability(&mut t, saga);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[e(second)]);
        t.resolve_all();
        t.clear_answers();
        assert_eq!((t.zone(first), t.zone(second)), (Zone::Exile, Zone::Exile));
        last_chapters(&mut t, saga);
        assert!(t.on_battlefield(first) && t.on_battlefield(second));
        assert_eq!(t.life(P0), 23, "{names:?}");
    }
}

#[test]
fn the_measure_of_a_man_that_left_and_came_back_is_another() {
    cr!("113.7a", "400.7", "607.2a");
    const SAGA: &str = "The Measure of a Man";
    // The new object's last chapter returns only what its own first chapter exiled.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let ingot = t.battlefield(P1, "Darksteel Ingot");
    t.answer_targets(P0, &[e(bears)]);
    let saga = enter(&mut t, P0, SAGA);
    t.resolve_all();
    move_to(&mut t, saga, Zone::Exile);
    t.answer_targets(P0, &[e(ingot)]);
    move_to(&mut t, saga, Zone::Battlefield);
    t.resolve_all();
    assert_eq!((t.zone(bears), t.zone(ingot)), (Zone::Exile, Zone::Exile));
    last_chapters(&mut t, saga);
    assert!(t.on_battlefield(ingot));
    assert_eq!(t.zone(bears), Zone::Exile);
    // The Saga leaves with its last chapter ability on the stack: the card is returned all
    // the same.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[e(bears)]);
    let saga = enter(&mut t, P0, SAGA);
    t.resolve_all();
    add_lore(&mut t, saga, 1);
    t.resolve_all();
    add_lore(&mut t, saga, 1);
    move_to(&mut t, saga, Zone::Exile);
    t.resolve_all();
    assert!(t.on_battlefield(bears));
    assert_eq!(t.life(P0), 22);
}

#[test]
fn test_of_priorities_and_tokens_copies_and_end_steps() {
    cr!("111.7", "400.7", "603.7a", "603.7b");
    let exile = |t: &mut TestGame, id: ObjectId| {
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
        cast_new(t, P0, "Test of Priorities", &[e(id)]);
        t.resolve_all();
        assert!(!t.on_battlefield(id));
    };
    // A token ceases to exist in exile.
    let mut t = TestGame::new(2);
    let wolf = wolf_token(&mut t, P0);
    exile(&mut t, wolf);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(tokens(&t, P0).is_empty());
    // A creature that was a copy comes back as itself.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    become_copy(&mut t, bears, giant);
    exile(&mut t, bears);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(bears));
    assert_eq!(name_now(&t, bears), "Grizzly Bears");
    // Cast during an end step, it's the next one: "at the beginning of" this one has passed.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.advance_to(P0, Step::End);
    exile(&mut t, bears);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.zone(bears), Zone::Exile);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(bears));
}

#[test]
fn a_holodeck_that_left_and_came_back_is_another() {
    cr!("400.7", "610.3b");
    // It leaves and comes back with its ability on the stack: that one exiles nothing, though
    // a Malfunctioning Holodeck is there; the new one's ability exiles its own target.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[e(bears)]);
    let holodeck = enter(&mut t, P0, "Malfunctioning Holodeck");
    move_to(&mut t, holodeck, Zone::Exile);
    t.answer_targets(P0, &[e(giant)]);
    move_to(&mut t, holodeck, Zone::Battlefield);
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert_eq!(t.g.current(bears), bears);
    assert_eq!(t.zone(giant), Zone::Exile);
}

// ---------------------------------------------------------------------------------------
// Sela: "Whenever one or more cards leave your graveyard"; Worf: "double Worf's power".
// ---------------------------------------------------------------------------------------

#[test]
fn sela_and_cards_that_leave_your_graveyard_for_other_zones() {
    cr!("603.2c", "603.10a");
    supported("Elixir of Immortality");
    let sela = "Sela, Tal Shiar Paradox";
    // Elixir of Immortality: "Shuffle this artifact and your graveyard into their owner's
    // library": all at once.
    let mut t = TestGame::new(2);
    let source = t.battlefield(P0, sela);
    let elixir = t.battlefield(P0, "Elixir of Immortality");
    for name in ["Forest", "Shock", "Grizzly Bears"] {
        t.graveyard(P0, name);
    }
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, elixir, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(t.graveyard_size(P0), 0);
    assert_eq!(abilities_from(&t, source).len(), 1);
    // A card exiled to pay a cost (Tasha Yar's), and one from an opponent's graveyard.
    let mut t = TestGame::new(2);
    let source = t.battlefield(P0, sela);
    let tasha = t.graveyard(P0, "Tasha Yar, Out of Time");
    let theirs = t.graveyard(P1, "Forest");
    move_to(&mut t, theirs, Zone::Exile);
    assert!(abilities_from(&t, source).is_empty());
    add_mana(&mut t, P0, ManaType::R, 3);
    t.activate(P0, tasha, 0, &[]).unwrap();
    t.settle();
    assert_eq!(abilities_from(&t, source).len(), 1);
}

#[test]
fn worfs_power_is_doubled_from_what_it_is_each_time() {
    cr!("701.10b", "707.10");
    // Worf is 3/3 with two counters; his ability and a copy of it: 3, 6, 12.
    let mut t = TestGame::new(2);
    let worf = t.battlefield(P0, "Worf, Honor-Bound Warrior");
    put_counters(&mut t, worf, counters::PLUS1, 2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    attack_with(&mut t, &[(wurm, FOE)]);
    copy_ability(&mut t, worf);
    t.resolve_all();
    assert_eq!(t.pt(worf), (12, 3));
    // Power 0 (5 less Hydrosurge's 5) doubled is +0/+0: two more counters make it 2.
    let mut t = TestGame::new(2);
    let worf = t.battlefield(P0, "Worf, Honor-Bound Warrior");
    put_counters(&mut t, worf, counters::PLUS1, 4);
    let wurm = t.battlefield(P0, "Craw Wurm");
    attack_with(&mut t, &[(wurm, FOE)]);
    cast_new(&mut t, P1, "Hydrosurge", &[e(worf)]);
    t.resolve_all();
    assert_eq!(t.pt(worf), (0, 5));
    put_counters(&mut t, worf, counters::PLUS1, 2);
    assert_eq!(t.pt(worf), (2, 7));
}
