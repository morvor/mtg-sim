//! Single cards and rules, from modified permanents to companions: what Wizards' rules team
//! answered on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::{obj, put_counters};
use crate::r_s01_common::{attack_with, block_and_finish, stack_library, supported};
use crate::r_s02_common::can_cast;
use crate::r_s06_common::{activate_containing, attach_new, has_kw};
use crate::r_s25_common::cast_new;
use crate::wizards_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::saddle::is_saddled;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3l6uzctq5xz2k (Matt Tabak, Oct 19, 2024): a
/// creature with changeling is a Human, so it can't be the target of a mutating creature spell.
#[test]
fn a_changeling_is_no_target_for_a_mutating_spell() {
    cr!("702.140a", "702.73a");
    supported("Gemrazer");
    for (creature, legal) in [("Woodland Changeling", false), ("Grizzly Bears", true)] {
        let mut t = game_of(2);
        let creature = t.battlefield(P0, creature);
        let gemrazer = t.hand(P0, "Gemrazer");
        rich(&mut t, P0);
        let mutate = CastMethod::Keyword(KeywordKind::Mutate);
        let cast = t
            .cast(P0, gemrazer)
            .method(mutate)
            .target(creature)
            .try_go();
        assert_eq!(cast.is_ok(), legal);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lbkkmvqzrs2g (Matt Tabak, Nov 22, 2024),
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3meejefvoqs2u (Feb 8, 2026) and
/// https://bsky.app/profile/wotcjess.bsky.social/post/3mejjumhb2c2e (Jess Dunks, Feb 10, 2026): a
/// land with a Fortification attached isn't modified; counters, Equipment and its controller's
/// Auras modify. Ashaya makes Skyward Spider ("This creature has flying as long as it's modified.")
/// a land.
#[test]
fn a_fortified_land_isnt_modified() {
    cr!("700.9", "301.6");
    supported("Skyward Spider");
    supported("Darksteel Garrison");
    supported("C.A.M.P.");
    for (attached, modified) in [
        (Some("Darksteel Garrison"), false),
        (Some("C.A.M.P."), false),
        (Some("Leather Armor"), true),
        (None, true),
    ] {
        let mut t = game_of(2);
        t.battlefield(P0, "Ashaya, Soul of the Wild");
        let spider = t.battlefield(P0, "Skyward Spider");
        t.g.recompute();
        assert!(t.obj(spider).is(CardType::Land) && !has_kw(&t, spider, KeywordKind::Flying));
        match attached {
            Some(name) => {
                attach_new(&mut t, P0, name, spider);
                t.settle();
                let attached = t.named_on_battlefield(name)[0];
                assert_eq!(t.obj(attached).attached_to, Some(obj(spider)));
            }
            None => put_counters(&mut t, spider, "+1/+1", 1),
        }
        t.g.recompute();
        assert_eq!(
            has_kw(&t, spider, KeywordKind::Flying),
            modified,
            "{attached:?}"
        );
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lbx3prqyfk2u (Matt Tabak, Nov 27, 2024): with
/// Opposition Agent, its controller finds the card for the opponent's Hoarding Broodlord; it's
/// exiled face up, and only the Agent's controller may play it. And
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lcba2mzajb2g (Dec 1, 2024): under Dress Down
/// the Agent has no abilities and does nothing to the search.
#[test]
fn opposition_agent_takes_the_card_hoarding_broodlord_finds() {
    cr!("701.23a", "724.1", "613.1f");
    ruling!(
        "Opposition Agent",
        "The cards found in the search will be exiled rather than be put wherever"
    );
    supported("Opposition Agent");
    supported("Hoarding Broodlord");
    supported("Dress Down");
    for dressed_down in [false, true] {
        let mut t = game_of(2);
        t.set_step(P1, Step::PrecombatMain);
        t.battlefield(P0, "Opposition Agent");
        let cards = stack_library(&mut t, P1, &["Shivan Dragon", "Dark Ritual", "Swamp"]);
        if dressed_down {
            // (The Broodlord's own ability triggers as it enters only without Dress Down, which
            // enters once that ability is on the stack.)
            let broodlord = t.hand(P1, "Hoarding Broodlord");
            rich(&mut t, P1);
            t.cast(P1, broodlord).go();
            t.resolve();
            t.settle();
            t.battlefield(P0, "Dress Down");
            t.g.recompute();
        } else {
            t.enter(P1, "Hoarding Broodlord");
            t.settle();
        }
        assert_eq!(t.stack_len(), 1);
        // Each would find another card; P0's answers count while P0 controls P1.
        t.answer_choose(P0, &[obj(cards[1])]);
        t.answer_choose(P1, &[obj(cards[0])]);
        t.resolve_all();
        let (chooser, found, other) = if dressed_down {
            (P1, cards[0], cards[1])
        } else {
            (P0, cards[1], cards[0])
        };
        assert!(matches!(t.zone(t.g.current(other)), Zone::Library(_)));
        let found = t.g.current(found);
        assert_eq!(t.zone(found), Zone::Exile);
        assert_eq!(t.g.obj(found).face_down, dressed_down);
        for p in [P0, P1] {
            rich(&mut t, p);
            let may = can_cast(&mut t, p, found, CastMethod::Normal);
            assert_eq!(may, p == chooser, "{p} {dressed_down}");
        }
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lc2wop4hfk2f (Matt Tabak, Nov 29, 2024): the
/// last sentence of CR 702.19b leaves out battles, "probably" by oversight; an attacker with trample
/// whose blockers aren't all assigned lethal damage can assign none to the battle either.
#[test]
fn a_trampler_attacking_a_battle_must_assign_lethal_damage_to_all_its_blockers_first() {
    cr!("702.19b", "510.1c", "310.6");
    supported("Invasion of Segovia");
    // Colossal Dreadmaw (6/6) is blocked by a 2/2 and a 3/3; the battle has defense 4.
    for (division, dealt_to_battle, survivors) in [
        // Legal divisions.
        ([2, 3, 1], 1, [false, false]),
        ([6, 0, 0], 0, [false, true]),
        // Illegal: the Giant isn't assigned lethal damage.
        ([2, 0, 4], 1, [false, false]),
    ] {
        let mut t = game_of(2);
        t.answer_choose(P0, &[pl(P1)]);
        let siege = t.enter(P0, "Invasion of Segovia");
        t.resolve_all();
        assert_eq!(t.counters(siege, "defense"), 4);
        let maw = t.battlefield(P0, "Colossal Dreadmaw");
        let blockers = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P1, n));
        t.answer(P0, DecisionKind::Damage, Answer::Numbers(division.to_vec()));
        attack_with(&mut t, &[(maw, obj(siege))]);
        block_and_finish(&mut t, P1, &[(blockers[0], maw), (blockers[1], maw)]);
        assert_eq!(
            t.counters(siege, "defense"),
            4 - dealt_to_battle,
            "{division:?}"
        );
        assert_eq!(
            blockers.map(|b| t.on_battlefield(b)),
            survivors,
            "{division:?}"
        );
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lce7ikyxb22f (Matt Tabak, Dec 2, 2024): a
/// commander exiled face down from its owner's library may be put into the command zone.
#[test]
fn a_commander_exiled_face_down_by_expensive_taste_may_go_to_the_command_zone() {
    cr!("903.9a", "406.3");
    supported("Decadent Dragon");
    for accept in [false, true] {
        let mut t = TestGame::with_config(2, GameConfig::commander_game());
        t.set_step(P0, Step::PrecombatMain);
        let isamaru = stack_library(&mut t, P1, &["Isamaru, Hound of Konda", "Plains"])[0];
        t.g.objects[isamaru.0 as usize].is_commander = true;
        t.g.players[P1.idx()]
            .commander_names
            .push("Isamaru, Hound of Konda".into());
        let taste = t.hand(P0, "Decadent Dragon");
        rich(&mut t, P0);
        t.answer_yes(P1, accept);
        t.cast(P0, taste)
            .method(CastMethod::Half(1))
            .target(pl(P1))
            .go();
        t.resolve_all();
        let now = t.g.current(isamaru);
        assert_eq!(
            t.zone(now),
            if accept { Zone::Command } else { Zone::Exile }
        );
        assert_eq!(t.g.obj(now).face_down, !accept);
        let asked = t.asked();
        let offers = asked
            .iter()
            .filter(|(p, d)| *p == P1 && matches!(d, Decision::YesNo { .. }));
        assert_eq!(offers.count(), 1);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ldedl3p6zk2z and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ldeenvmpbk2z (Matt Tabak, Dec 15, 2024):
/// "this [type]" means the object that has the ability. Marvin has the ability of a Crawling Barrens
/// that is a creature, puts the counters on himself and may become the 0/0 himself.
#[test]
fn marvin_activates_an_animated_crawling_barrenss_ability_on_himself() {
    cr!("700.7", "205.1b", "613.4b");
    supported("Marvin, Murderous Mimic");
    supported("Crawling Barrens");
    let mut t = game_of(2);
    let marvin = t.battlefield(P0, "Marvin, Murderous Mimic");
    let barrens = t.battlefield(P0, "Crawling Barrens");
    assert!(!has_activated(&mut t, marvin, "+1/+1 counters"));
    rich(&mut t, P0);
    t.answer_yes(P0, true);
    activate_containing(&mut t, P0, barrens, "+1/+1 counters").unwrap();
    t.resolve_all();
    assert_eq!((t.pt(barrens), t.pt(marvin)), ((2, 2), (2, 2)));
    for (become_elemental, pt, elemental) in [(false, (4, 4), false), (true, (4, 4), true)] {
        t.answer_yes(P0, become_elemental);
        activate_containing(&mut t, P0, marvin, "+1/+1 counters").unwrap();
        t.resolve_all();
        assert_eq!(t.pt(marvin), pt);
        assert_eq!(is_a(&mut t, marvin, "Elemental"), elemental);
        // ("It's still a land": its other types stay too, CR 205.1b.)
        assert!(is_a(&mut t, marvin, "Toy"));
    }
    assert_eq!(t.counters(marvin, "+1/+1"), 4);
    assert_eq!(t.counters(barrens, "+1/+1"), 2);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ldorx4j3qc2a (Matt Tabak, Dec 19, 2024):
/// Prisoner's Dilemma doesn't say "vote", so Illusion of Choice ("You choose how each player votes
/// this turn.") has nothing to do with it.
#[test]
fn illusion_of_choice_doesnt_choose_for_prisoners_dilemma() {
    cr!("701.38c");
    supported("Prisoner's Dilemma");
    supported("Illusion of Choice");
    let mut t = game_of(3);
    islands_on_top(&mut t, P0, 2);
    cast_new(&mut t, P0, "Illusion of Choice", &[]);
    t.resolve_all();
    let from = t.asked().len();
    // P1: silence, P2: snitch.
    t.answer(P1, DecisionKind::Option, Answer::Index(0));
    t.answer(P2, DecisionKind::Option, Answer::Index(1));
    cast_new(&mut t, P0, "Prisoner's Dilemma", &[]);
    t.resolve_all();
    let choosers: Vec<PlayerId> = t.asked()[from..]
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseOption { .. }))
        .map(|(p, _)| *p)
        .collect();
    assert_eq!(choosers, vec![P1, P2]);
    assert_eq!([t.life(P1), t.life(P2)], [8, 20]);
}

/// Taps `pilot` alone for the saddle ability of `mount`; whether that was enough.
fn saddled_by(t: &mut TestGame, mount: ObjectId, pilot: ObjectId) -> bool {
    t.answer_choose(P0, &[obj(pilot)]);
    let ok = activate_containing(t, P0, mount, "Saddle").is_ok();
    t.resolve_all();
    assert_eq!(is_saddled(&t.g, mount), ok);
    ok
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lgbjp3nfj223 (Matt Tabak, Jan 21, 2025): the
/// Pilots of Born to Drive crew Vehicles with 2 more power, but saddle Mounts with their power of 1.
/// And https://bsky.app/profile/wotcmatt.bsky.social/post/3lgqpm2e7xk2n (Jan 27, 2025): Roadside
/// Assistance's Pilot, which "saddles Mounts ... as though its power were 2 greater", does so only
/// for a Mount, not for another creature with saddle.
#[test]
fn which_pilots_saddle_giant_beaver_alone() {
    cr!("702.171a", "205.1a");
    supported("Born to Drive");
    supported("Roadside Assistance");
    supported("Giant Beaver");
    supported("Trickery Charm");
    for (card, still_a_mount, enough) in [
        ("Born to Drive", true, false),
        ("Roadside Assistance", true, true),
        ("Roadside Assistance", false, false),
    ] {
        let mut t = game_of(2);
        // "Saddle 3"
        let beaver = t.battlefield(P0, "Giant Beaver");
        let source = t.hand(P0, card);
        rich(&mut t, P0);
        if card == "Born to Drive" {
            activate_containing(&mut t, P0, source, "Pilot").unwrap();
        } else {
            t.cast(P0, source).target(obj(beaver)).go();
        }
        t.resolve_all();
        let pilot = *crate::r_s01_common::with_subtype(&t, P0, "Pilot")
            .first()
            .unwrap();
        if !still_a_mount {
            loses_its_creature_types(&mut t, beaver);
        }
        assert_eq!(is_a(&mut t, beaver, "Mount"), still_a_mount);
        assert_eq!(saddled_by(&mut t, beaver, pilot), enough, "{card}");
    }
}

/// The creature types of `creature` become another one until end of turn (Trickery Charm: "Target
/// creature becomes the creature type of your choice until end of turn.").
fn loses_its_creature_types(t: &mut TestGame, creature: ObjectId) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    cast_new(t, P0, "Trickery Charm", &[obj(creature)]);
    t.resolve_all();
}

/// So with what triggers "whenever this creature saddles a Mount" (Canyon Vaulter): saddling a
/// creature that is no Mount isn't that.
#[test]
fn saddling_a_creature_that_is_no_mount_saddles_no_mount() {
    cr!("702.171c", "205.1a");
    supported("Canyon Vaulter");
    for mount in [true, false] {
        let mut t = game_of(2);
        let beaver = t.battlefield(P0, "Giant Beaver");
        let vaulter = t.battlefield(P0, "Canyon Vaulter");
        if !mount {
            loses_its_creature_types(&mut t, beaver);
        }
        assert_eq!(is_a(&mut t, beaver, "Mount"), mount);
        assert!(saddled_by(&mut t, beaver, vaulter));
        // "... that Mount or Vehicle gains flying until end of turn."
        assert_eq!(has_kw(&t, beaver, KeywordKind::Flying), mount);
    }
}

/// Taps `crew` for the crew ability of `what`; whether that was enough.
fn crewed_by(t: &mut TestGame, what: ObjectId, crew: &[ObjectId]) -> bool {
    let chosen: Vec<Entity> = crew.iter().map(|c| obj(*c)).collect();
    t.answer_choose(P0, &chosen);
    let ok = activate_containing(t, P0, what, "Crew").is_ok();
    t.clear_answers();
    t.resolve_all();
    assert!(crew.iter().all(|c| t.obj(*c).tapped == ok));
    ok
}

/// And with crewing: Quicksilver Elemental ("{U}: This creature gains all activated abilities of
/// target creature until end of turn.") with the crew ability of a crewed Vehicle is no Vehicle, so
/// what is said of crewing Vehicles isn't said of crewing it.
#[test]
fn crewing_a_creature_that_is_no_vehicle_crews_no_vehicle() {
    cr!("702.122b", "702.122d");
    supported("Quicksilver Elemental");
    for vehicle in [true, false] {
        let mut t = game_of(2);
        rich(&mut t, P0);
        // "Crew 3"
        let mech = t.battlefield(P0, "Mobilizer Mech");
        let giant = t.battlefield(P0, "Hill Giant");
        assert!(crewed_by(&mut t, mech, &[giant]));
        let quicksilver = t.battlefield(P0, "Quicksilver Elemental");
        t.activate(P0, quicksilver, 0, &[obj(mech)]).unwrap();
        t.resolve_all();
        let crewed = if vehicle { mech } else { quicksilver };
        assert_eq!(is_a(&mut t, crewed, "Vehicle"), vehicle);
        // (Neither crews the other.)
        t.g.tap(mech);
        t.g.tap(quicksilver);
        // 2/1: "This creature crews Vehicles as though its power were 2 greater."
        let pilot = t.battlefield(P0, "Hotshot Mechanic");
        assert_eq!(crewed_by(&mut t, crewed, &[pilot]), vehicle);
        // "Enchanted creature can't attack, block, or crew Vehicles."
        let grounded = t.battlefield(P0, "Hill Giant");
        attach_new(&mut t, P1, "Revoke Privileges", grounded);
        assert_eq!(crewed_by(&mut t, crewed, &[grounded]), !vehicle);
        // "Whenever this creature crews a Vehicle, that Vehicle gains haste until end of turn."
        let fanatic = t.battlefield(P0, "Speedway Fanatic");
        let other = t.battlefield(P0, "Hill Giant");
        assert!(crewed_by(&mut t, crewed, &[fanatic, other]));
        assert_eq!(has_kw(&t, crewed, KeywordKind::Haste), vehicle);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lgsrfau3xc27 (Matt Tabak, Jan 28, 2025):
/// Dryad Arbor has an ability, "{T}: Add {G}", for being a Forest, so it isn't a creature with no
/// abilities.
#[test]
fn dryad_arbor_gets_no_bonus_from_muraganda_petroglyphs() {
    cr!("305.6");
    supported("Muraganda Petroglyphs");
    let mut t = game_of(2);
    t.battlefield(P0, "Muraganda Petroglyphs");
    let arbor = t.battlefield(P0, "Dryad Arbor");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.recompute();
    assert_eq!((t.pt(arbor), t.pt(bears)), ((1, 1), (4, 4)));
    assert!(mana_abilities::could_produce(&t.g, arbor).contains(&mtg_engine::mana::ManaType::G));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lhmmnqo5fs24 (Matt Tabak, Feb 7, 2025): P1
/// goaded both of P0's creatures; P2 has Ghostly Prison. Attacking P2 with one and leaving the other
/// home obeys as many requirements as attacking P1 with both, but with the cost for the first paid
/// the other could attack too, for free.
#[test]
fn with_the_cost_for_one_goaded_attacker_paid_the_other_must_still_attack() {
    cr!("508.1d", "701.15b");
    interp!("attack-requirements-once-a-cost-is-paid");
    supported("Ghostly Prison");
    supported("Acquired Mutation");
    let mut t = game_of(3);
    t.battlefield(P2, "Ghostly Prison");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    for c in [bears, giant] {
        // "Enchanted creature gets +2/+2 and is goaded."
        attach_new(&mut t, P1, "Acquired Mutation", c);
    }
    t.set_step(P0, Step::BeginningOfCombat);
    t.g.recompute();
    let options = combat::attack_options(&t.g);
    let legal =
        |decl: &[(ObjectId, Entity)]| combat::attack_declaration_legal(&t.g, &options, decl);
    let (a, b) = (pl(P2), pl(P1));
    assert!(!legal(&[(bears, a)]));
    assert!(!legal(&[]));
    assert!(legal(&[(bears, a), (giant, b)]));
    assert!(legal(&[(bears, b), (giant, b)]));
    assert!(legal(&[(bears, a), (giant, a)]));
    assert!(!legal(&[(giant, b)]));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ljjltfnb7c2c (Matt Tabak, Mar 4, 2025): glyph
/// counters keep a creature from untapping only in its untap step; another effect untaps it and
/// takes no counter off, as it would with stun counters.
#[test]
fn a_creature_with_glyph_counters_can_be_untapped_by_an_effect() {
    cr!("122.1d", "502.3");
    supported("Glyph of Delusion");
    let mut t = game_of(2);
    let wall = t.battlefield(P0, "Wall of Stone");
    let giant = t.battlefield(P1, "Hill Giant");
    t.set_step(P1, Step::BeginningOfCombat);
    attack_with(&mut t, &[(giant, pl(P0))]);
    block_and_finish(&mut t, P0, &[(wall, giant)]);
    cast_new(&mut t, P0, "Glyph of Delusion", &[obj(wall), obj(giant)]);
    t.resolve_all();
    assert_eq!(t.counters(giant, "glyph"), 3);
    assert!(t.obj(giant).tapped);
    // "Untap all creatures you control."
    t.set_step(P1, Step::PostcombatMain);
    cast_new(&mut t, P1, "Vitalize", &[]);
    t.resolve_all();
    assert_eq!(
        (t.obj(giant).tapped, t.counters(giant, "glyph")),
        (false, 3)
    );
    // Tapped again, it stays so through P1's untap step.
    t.g.tap(giant);
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    assert!(t.obj(giant).tapped);
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3me2xqzjngs2i (Jess Dunks, Feb 4, 2026):
/// Necrotic Ooze has the ability of each of two Walls of Roots ("Activate only once each turn."), so
/// it activates it twice in a turn.
#[test]
fn necrotic_ooze_has_the_ability_of_each_wall_of_roots() {
    cr!("602.5c", "113.2c");
    supported("Necrotic Ooze");
    supported("Wall of Roots");
    let mut t = game_of(2);
    let ooze = t.battlefield(P0, "Necrotic Ooze");
    t.graveyard(P0, "Wall of Roots");
    t.graveyard(P1, "Wall of Roots");
    t.g.recompute();
    let uids: Vec<u64> = t
        .obj(ooze)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .map(|a| a.uid)
        .collect();
    assert_eq!(uids.len(), 2);
    for (i, activated) in [(0, true), (0, false), (1, true), (1, false)] {
        t.g.turn.priority = Some(P0);
        t.g.recompute();
        let uids: Vec<u64> = t
            .obj(ooze)
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
            .map(|a| a.uid)
            .collect();
        assert_eq!(
            t.g.activate_ability(P0, ooze, uids[i]).is_ok(),
            activated,
            "{i}"
        );
    }
    assert_eq!((mana(&t, P0), t.pt(ooze)), (2, (4, 1)));
}
