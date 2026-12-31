//! CR 702.173 Freerunning.

use crate::common_k702_011_017::assert_supported;
use crate::common_k702_052_066::destroy;
use crate::common_k702_140_152::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const FREERUNNING: CastMethod = CastMethod::Keyword(KeywordKind::Freerunning);

/// P0 attacks P1 with `attackers` (P1 blocks with `blocks`) and goes to the postcombat
/// main phase.
fn attack_then_main(t: &mut TestGame, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    let decl: Vec<(ObjectId, Entity)> =
        attackers.iter().map(|a| (*a, Entity::Player(P1))).collect();
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&decl, blocks);
    t.advance_to(P0, Step::PostcombatMain);
}

#[test]
fn freerunning_after_an_assassin_dealt_combat_damage_to_a_player() {
    cr!("702.173", "702.173a");
    assert_supported("Eagle Vision");
    // Eagle Vision: {4}{U} sorcery, freerunning {1}{U}, "Draw three cards."
    let mut t = TestGame::new(2);
    let vision = t.hand(P0, "Eagle Vision");
    let assassin = t.battlefield(P0, "Royal Assassin");
    add_mana(&mut t, P0, ManaType::U, 2);
    assert!(!castable(&mut t, P0, vision, FREERUNNING));
    attack_then_main(&mut t, &[assassin], &[]);
    assert_eq!(t.life(P1), 19);
    add_mana(&mut t, P0, ManaType::U, 2);
    assert!(castable(&mut t, P0, vision, FREERUNNING));
    let hand = t.hand_size(P0);
    let spell = t.cast(P0, vision).method(FREERUNNING).go();
    // {1}{U} rather than {4}{U}; its mana value is unchanged.
    assert_eq!(pool(&t, P0), 0);
    assert_eq!(t.g.mana_value_of(spell), 5);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand - 1 + 3);
    // Only this turn.
    let vision = t.hand(P0, "Eagle Vision");
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    add_mana(&mut t, P0, ManaType::U, 2);
    assert!(!castable(&mut t, P0, vision, FREERUNNING));
}

#[test]
fn a_commander_counts_even_if_it_isnt_an_assassin() {
    cr!("702.173a");
    let mut t = TestGame::new(2);
    let vision = t.hand(P0, "Eagle Vision");
    let bears = t.battlefield(P0, "Grizzly Bears");
    // Another (non-commander, non-Assassin) creature isn't enough.
    attack_then_main(&mut t, &[bears], &[]);
    add_mana(&mut t, P0, ManaType::U, 2);
    assert!(!castable(&mut t, P0, vision, FREERUNNING));
    let mut t = TestGame::new(2);
    let vision = t.hand(P0, "Eagle Vision");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.objects[bears.0 as usize].is_commander = true;
    attack_then_main(&mut t, &[bears], &[]);
    add_mana(&mut t, P0, ManaType::U, 2);
    assert!(castable(&mut t, P0, vision, FREERUNNING));
}

#[test]
fn only_combat_damage_to_a_player_by_a_creature_you_control_counts() {
    cr!("702.173a");
    // Blocked: the Assassin dealt combat damage only to a creature.
    let mut t = TestGame::new(2);
    let vision = t.hand(P0, "Eagle Vision");
    let assassin = t.battlefield(P0, "Royal Assassin");
    let wall = t.battlefield(P1, "Wall of Stone");
    attack_then_main(&mut t, &[assassin], &[(wall, assassin)]);
    add_mana(&mut t, P0, ManaType::U, 2);
    assert!(!castable(&mut t, P0, vision, FREERUNNING));
    // An opponent's Assassin dealing combat damage doesn't let you freerun.
    let mut t = TestGame::new(2);
    let vision = t.hand(P0, "Eagle Vision");
    let assassin = t.battlefield(P1, "Royal Assassin");
    t.set_step(P1, Step::BeginningOfCombat);
    t.attack(&[(assassin, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 19);
    add_mana(&mut t, P0, ManaType::U, 2);
    t.g.turn.priority = Some(P0);
    assert!(!t
        .cast_options(P0, vision)
        .iter()
        .any(|o| o.method == FREERUNNING));
    // Noncombat damage from an Assassin doesn't count either.
    let mut t = TestGame::new(2);
    let vision = t.hand(P0, "Eagle Vision");
    t.battlefield(P0, "Royal Assassin");
    let shock = t.hand(P0, "Shock");
    add_mana(&mut t, P0, ManaType::R, 1);
    t.cast(P0, shock).target(Entity::Player(P1)).go();
    t.resolve_all();
    add_mana(&mut t, P0, ManaType::U, 2);
    assert!(!castable(&mut t, P0, vision, FREERUNNING));
}

#[test]
fn what_happens_to_the_assassin_afterwards_doesnt_matter() {
    cr!("702.173a");
    ruling!(
        "Eagle Vision",
        "Once an Assassin creature or commander you control deals combat damage to a player in a turn, you can cast spells for their freerunning costs for the rest of that turn. It doesn’t matter what happens to that Assassin or commander after that."
    );
    let mut t = TestGame::new(2);
    let vision = t.hand(P0, "Eagle Vision");
    let assassin = t.battlefield(P0, "Royal Assassin");
    attack_then_main(&mut t, &[assassin], &[]);
    destroy(&mut t, assassin);
    assert!(t.in_graveyard(P0, "Royal Assassin"));
    add_mana(&mut t, P0, ManaType::U, 2);
    assert!(castable(&mut t, P0, vision, FREERUNNING));
}

#[test]
fn a_freerunning_cost_may_be_a_non_mana_cost() {
    cr!("702.173a");
    assert_supported("Escape Detection");
    // Escape Detection: {1}{U}{U} instant, "Freerunning—Return a blue creature you control
    // to its owner's hand.", "Return target creature to its owner's hand. Draw a card."
    let mut t = TestGame::new(2);
    let escape = t.hand(P0, "Escape Detection");
    let assassin = t.battlefield(P0, "Royal Assassin");
    let crow = t.battlefield(P0, "Storm Crow");
    let giant = t.battlefield(P1, "Hill Giant");
    attack_then_main(&mut t, &[assassin], &[]);
    assert!(castable(&mut t, P0, escape, FREERUNNING));
    t.answer_choose(P0, &[Entity::Object(crow)]);
    t.cast(P0, escape).method(FREERUNNING).target(giant).go();
    assert!(t.in_hand(P0, "Storm Crow"));
    t.resolve_all();
    assert!(t.in_hand(P1, "Hill Giant"));
}

#[test]
fn if_this_spells_freerunning_cost_was_paid() {
    cr!("702.173a");
    assert_supported("Monastery Raid");
    // Monastery Raid: {2}{R} sorcery, "Freerunning {X}{R}", "Exile the top two cards of
    // your library. If this spell's freerunning cost was paid, exile the top X cards of
    // your library instead. You may play the exiled cards until the end of your next
    // turn."
    for freerunning in [false, true] {
        let mut t = TestGame::new(2);
        let raid = t.hand(P0, "Monastery Raid");
        let assassin = t.battlefield(P0, "Royal Assassin");
        let top: Vec<ObjectId> = (0..4).map(|_| t.library_top(P0, "Mountain")).collect();
        attack_then_main(&mut t, &[assassin], &[]);
        if freerunning {
            // X = 4: {4}{R}.
            add_mana(&mut t, P0, ManaType::R, 5);
            t.cast(P0, raid).method(FREERUNNING).x(4).go();
        } else {
            add_mana(&mut t, P0, ManaType::R, 3);
            t.cast(P0, raid).go();
        }
        assert_eq!(pool(&t, P0), 0);
        t.resolve_all();
        let exiled: Vec<ObjectId> = top
            .iter()
            .map(|c| t.g.current(*c))
            .filter(|c| t.zone(*c) == mtg_engine::object::Zone::Exile)
            .collect();
        assert_eq!(exiled.len(), if freerunning { 4 } else { 2 });
        // They may be played until the end of the next turn.
        t.g.turn.priority = Some(P0);
        assert!(t
            .g
            .legal_actions(P0)
            .contains(&mtg_engine::decision::Action::PlayLand { card: exiled[0] }));
    }
}

#[test]
fn assassin_spells_you_cast_have_freerunning() {
    cr!("702.173a", "611.3a");
    assert_supported("Ezio Auditore da Firenze");
    ruling!(
        "Ezio Auditore da Firenze",
        "Once an Assassin creature or commander you control deals combat damage to a player in a turn, you can cast spells for their freerunning costs for the rest of that turn."
    );
    // Ezio Auditore da Firenze: 3/2 menace Human Assassin, "Assassin spells you cast have
    // freerunning {B}{B}."
    let mut t = TestGame::new(2);
    let ezio = t.battlefield(P0, "Ezio Auditore da Firenze");
    // Royal Assassin: {1}{B}{B} Human Assassin.
    let assassin = t.hand(P0, "Royal Assassin");
    let bears = t.hand(P0, "Grizzly Bears");
    add_mana(&mut t, P0, ManaType::B, 2);
    assert!(!castable(&mut t, P0, assassin, FREERUNNING));
    attack_then_main(&mut t, &[ezio], &[]);
    add_mana(&mut t, P0, ManaType::B, 2);
    assert!(castable(&mut t, P0, assassin, FREERUNNING));
    assert!(!castable(&mut t, P0, bears, FREERUNNING));
    let spell = t.cast(P0, assassin).method(FREERUNNING).go();
    assert_eq!(pool(&t, P0), 0);
    assert!(t.obj(spell).chars.has_keyword(KeywordKind::Freerunning));
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Royal Assassin").len(), 1);
}

/// Puts `card` onto the battlefield under P0's control with Assassin chosen as it enters.
fn enter_naming_assassin(t: &mut TestGame, card: &str) {
    assert_supported(card);
    let types = &mtg_engine::types::subtype_lists().creature;
    let i = types.iter().position(|s| s == "Assassin").unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
    t.enter(P0, card);
}

/// Ashes of the Fallen ("Each creature card in your graveyard has the chosen creature type in
/// addition to its other types.") makes an Assassin of the card in the graveyard, not of the spell:
/// Ezio doesn't give it freerunning, and Brotherhood Headquarters' mana can't be spent on it.
/// Arcane Adaptation ("The same is true for creature spells you control and creature cards you own
/// that aren't on the battlefield.") makes one of both. The same whoever allows the casting: the
/// card itself (Gravecrawler, while its owner controls a Zombie) or Muldrotha.
#[test]
fn a_spell_is_given_freerunning_for_the_types_it_has_on_the_stack() {
    cr!("702.173a", "601.2a", "106.6");
    for (types, assassin) in [
        (None, false),
        (Some("Ashes of the Fallen"), false),
        (Some("Arcane Adaptation"), true),
    ] {
        for (card, allowed_by) in [
            ("Gravecrawler", "Walking Corpse"),
            ("Hill Giant", "Muldrotha, the Gravetide"),
        ] {
            let what = format!("{card} with {types:?}");
            let mut t = TestGame::new(2);
            t.battlefield(P0, allowed_by);
            let ezio = t.battlefield(P0, "Ezio Auditore da Firenze");
            if let Some(c) = types {
                enter_naming_assassin(&mut t, c);
            }
            let in_graveyard = t.graveyard(P0, card);
            attack_then_main(&mut t, &[ezio], &[]);
            t.lands(P0, "Swamp", 2);
            assert_eq!(
                castable(&mut t, P0, in_graveyard, FREERUNNING),
                assassin,
                "{what}"
            );
            let spell = t.cast(P0, in_graveyard).method(FREERUNNING).try_go();
            assert_eq!(spell.is_ok(), assassin, "{what}");
            // For its mana cost, {B} or {3}{R}, with the Headquarters' mana only.
            let mut t = TestGame::new(2);
            t.battlefield(P0, allowed_by);
            if let Some(c) = types {
                enter_naming_assassin(&mut t, c);
            }
            let in_graveyard = t.graveyard(P0, card);
            t.lands(P0, "Brotherhood Headquarters", 4);
            let spell = t.cast(P0, in_graveyard).try_go();
            assert_eq!(
                spell.is_ok(),
                assassin,
                "{what}: with the Headquarters' mana"
            );
        }
    }
}

#[test]
fn ezio_makes_a_player_with_10_or_less_life_lose() {
    cr!("603.12");
    ruling!(
        "Ezio Auditore da Firenze",
        "When Ezio’s triggered ability resolves, it checks to see if that player has 10 or less life at that time."
    );
    // "Whenever Ezio deals combat damage to a player, you may pay {W}{U}{B}{R}{G} if that
    // player has 10 or less life. When you do, that player loses the game."
    for life in [14, 13] {
        let mut t = TestGame::new(2);
        let ezio = t.battlefield(P0, "Ezio Auditore da Firenze");
        t.g.players[P1.idx()].life = life;
        for land in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
            t.lands(P0, land, 1);
        }
        t.answer_yes(P0, true);
        declare_attackers(&mut t, &[(ezio, Entity::Player(P1))]);
        // Until the end of combat, or the end of the game.
        t.g.run_until(10_000, |g| {
            g.result.is_some() || g.turn.step == Step::EndOfCombat
        });
        assert_eq!(t.life(P1), life - 3);
        assert_eq!(t.has_lost(P1), life - 3 <= 10);
    }
}

#[test]
fn mana_spendable_only_on_a_spell_that_has_freerunning() {
    cr!("702.173a", "106.6");
    assert_supported("Brotherhood Headquarters");
    // Brotherhood Headquarters: "{T}: Add {C}." "{T}: Add one mana of any color. Spend this
    // mana only to cast an Assassin spell or a spell that has freerunning, or to activate an
    // ability of an Assassin source."
    for (name, ok) in [
        ("Merciless Harlequin", true),
        ("Distract the Guards", true),
        ("Hill Giant", false),
        ("Grizzly Bears", false),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, "Brotherhood Headquarters", 4);
        let card = t.hand(P0, name);
        // Its normal cost ({2}{B}, {1}{W}{W}, {3}{R}) with the Headquarters' mana.
        assert_eq!(t.cast(P0, card).try_go().is_ok(), ok, "{name}");
    }
}
