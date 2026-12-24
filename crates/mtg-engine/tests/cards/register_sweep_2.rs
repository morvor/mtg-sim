//! Checks from the register sweep of Dec 2026 (docs/agents/items/register-sweep-2.md,
//! report docs/agents/reports/register-sweep-2.md): behaviors that items, mutation runs and
//! yield rows written since Nov 10 named as readings, "noticed, not investigated" or "not
//! checked against the engine", pinned here with the register entries the sweep added.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::object::{ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(
        c.is_fully_supported(),
        "{name}: unsupported {:?}",
        c.unsupported_text()
    );
}

/// The copies of spells on the stack, bottom first, with their controllers.
fn spell_copy_controllers(t: &TestGame) -> Vec<PlayerId> {
    t.g.stack
        .iter()
        .filter(|id| t.g.obj(**id).kind == ObjKind::SpellCopy)
        .map(|id| t.g.obj(*id).controller)
        .collect()
}

/// Tempt with Mayhem's ruling (2024-06-07) on the order of the copies, which ruling-conflicts-11
/// noticed but didn't check against the engine: each opponent in turn order decides and,
/// copying, puts their copy onto the stack; then the caster copies the spell once plus once
/// for each opponent who copied. So the caster's copies resolve first, then the opponents'
/// in the opposite order of their creation (the last opponent's first), not one APNAP
/// placement of all the copies at once (CR 405.3 would put the active player's lowest).
#[test]
fn tempt_with_mayhem_your_copies_resolve_first_then_the_opponents_last_made_first() {
    cr!("707.10", "405.2");
    ruling!(
        "Tempt with Mayhem",
        "This means that your copies of the spell will resolve first, followed by the copies created by your opponents in the opposite order in which they were created."
    );
    supported("Tempt with Mayhem");
    supported("Divination");
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 3);
    let div = t.hand(P0, "Divination");
    let spell = t.cast(P0, div).go();
    t.lands(P0, "Mountain", 3);
    let tm = t.hand(P0, "Tempt with Mayhem");
    t.answer_yes(P1, true);
    t.answer_yes(P2, true);
    t.cast(P0, tm).target(spell).go();
    t.resolve();
    // Bottom first: P1's copy, P2's copy, then P0's three (once, plus once for each of
    // P1 and P2).
    assert_eq!(
        spell_copy_controllers(&t),
        vec![P1, P2, P0, P0, P0],
        "{}",
        t.dump_log()
    );
}

/// Chaotic Transformation exiling permanents of two players: the players' reveal-until
/// processes are performed one after the other, in APNAP order, each whole (reveal, put
/// onto the battlefield, shuffle) before the next begins, as Divergent Transformations'
/// rulings have it for its two players. So the Grafdigger's Cage the active player's
/// process puts onto the battlefield stops the creature card the other player reveals
/// afterwards; with the other player active, their creature enters first.
#[test]
fn chaotic_transformation_two_players_processes_one_after_the_other_in_apnap_order() {
    cr!("608.2f", "101.4");
    interp!("processes-of-several-players-one-after-another");
    supported("Chaotic Transformation");
    supported("Grafdigger's Cage");
    for p0_active in [true, false] {
        // The active player casts it (a sorcery), on P0's Sol Ring and P1's Grizzly Bears.
        let caster = if p0_active { P0 } else { P1 };
        let mut t = TestGame::new(2);
        t.set_step(caster, Step::PrecombatMain);
        let ring = t.battlefield(P0, "Sol Ring");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.library_top(P0, "Grafdigger's Cage");
        t.library_top(P1, "Hill Giant");
        t.lands(caster, "Mountain", 6);
        let c = t.hand(caster, "Chaotic Transformation");
        t.cast(caster, c).target(ring).target(bears).go();
        t.resolve();
        assert_eq!(t.named_on_battlefield("Grafdigger's Cage").len(), 1);
        assert_eq!(
            t.named_on_battlefield("Hill Giant").len(),
            usize::from(!p0_active),
            "P0 active: {p0_active}\n{}",
            t.dump_log()
        );
    }
}

/// Vampire Nocturnus's "As long as the top card of your library is black" while the top
/// card is one that isn't revealed yet: Fling cast from the top of the library with Future
/// Sight leaves a black card on top, unrevealed until Fling is cast (CR 401.5), and Fling's
/// additional cost sacrifices Vampire Nocturnus while it is.
#[test]
fn vampire_nocturnus_doesnt_see_a_black_top_card_not_yet_revealed() {
    cr!("401.5", "601.2h", "608.2h");
    interp!("top-card-conditions-read-an-unrevealed-card");
    ruling!(
        "Fling",
        "Use the sacrificed creature's power as it last existed on the battlefield to determine how much damage Fling deals."
    );
    supported("Vampire Nocturnus");
    supported("Future Sight");
    supported("Fling");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Future Sight");
    let noct = t.battlefield(P0, "Vampire Nocturnus");
    t.library_top(P0, "Dark Ritual");
    let fling = t.library_top(P0, "Fling");
    t.lands(P0, "Mountain", 2);
    t.recompute();
    // Fling (red) on top: no bonus.
    assert_eq!(t.pt(noct), (3, 3));
    t.answer_choose(P0, &[Entity::Object(noct)]);
    t.cast(P0, fling).target(Entity::Player(P1)).go();
    t.resolve();
    // Sacrificed as a 3/3: the black card wasn't revealed yet.
    assert_eq!(t.life(P1), 20 - 3, "{}", t.dump_log());
}

/// Mul Daya Channelers' "As long as the top card of your library is a land card, this
/// creature has '{T}: Add two mana of any one color.'" while a spell is cast from the top of
/// the library: a land card under it isn't revealed yet, so it doesn't help pay for the
/// spell; and a land card already revealed goes on counting while a spell is cast from hand.
#[test]
fn mul_daya_channelers_ignores_a_land_not_yet_revealed_and_sees_one_already_revealed() {
    cr!("401.5", "601.2g", "601.2i");
    interp!("top-card-conditions-read-an-unrevealed-card");
    supported("Mul Daya Channelers");
    for from_library in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Future Sight");
        let channelers = t.battlefield(P0, "Mul Daya Channelers");
        t.library_top(P0, "Forest");
        let growth = if from_library {
            t.library_top(P0, "Giant Growth")
        } else {
            t.hand(P0, "Giant Growth")
        };
        t.recompute();
        let r = t.cast(P0, growth).target(channelers).try_go();
        assert_eq!(r.is_ok(), !from_library, "{r:?}");
        if from_library {
            // Once it's cast (with a Forest), the land card is revealed and counts.
            t.lands(P0, "Forest", 1);
            let growth = t.g.current(growth);
            t.cast(P0, growth).target(channelers).go();
            let mana = t.g.obj(channelers).chars.abilities.iter();
            assert!(
                mana.filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
                    .count()
                    > 0
            );
        }
    }
}

/// Baron Helmut Zemo on the battlefield, having attacked this turn, with fifteen black
/// mana symbols among six cards in P0's graveyard. Returns Zemo and the cards.
fn zemo(t: &mut TestGame) -> (ObjectId, Vec<ObjectId>) {
    let zemo = t.battlefield(P0, "Baron Helmut Zemo");
    let cards: Vec<ObjectId> = [
        "Phyrexian Obliterator",
        "Necropotence",
        "Dread Shade",
        "Sign in Blood",
        "Hypnotic Specter",
        "Dark Ritual",
    ]
    .iter()
    .map(|c| t.graveyard(P0, c))
    .collect();
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(zemo, Entity::Player(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    (zemo, cards)
}

/// Baron Helmut Zemo's boast, "Copy those exiled cards.", when one of the cards its cost
/// exiled has left exile before the ability resolves: it's copied with the others, from its
/// last known information, and can be cast from exile.
#[test]
fn baron_helmut_zemo_copies_a_card_its_cost_exiled_that_left_exile() {
    // The ability finds the cards its cost exiled (CR 400.7j); for the one that left exile
    // it uses the card's last known information (CR 608.2h).
    cr!("400.7j", "608.2h", "707.12");
    interp!("cards-the-cost-exiled-copied-from-last-known-information");
    supported("Baron Helmut Zemo");
    // Resolves the boast after Necropotence has left exile, casting `cast` (if any) of the
    // copies; returns the game and the copies made.
    let run = |cast: Option<ObjectId>| {
        let mut t = TestGame::new(2);
        let (zemo, cards) = self::zemo(&mut t);
        t.answer(P0, DecisionKind::X, Answer::Number(6));
        let all: Vec<Entity> = cards.iter().map(|c| Entity::Object(*c)).collect();
        t.answer_choose(P0, &all);
        assert!(t.activate(P0, zemo, 0, &[]).is_ok());
        let necro = t.g.current(cards[1]);
        assert_eq!(t.zone(necro), Zone::Exile);
        t.g.move_object(necro, Zone::Graveyard(P0), MoveCause::Effect, None);
        t.settle();
        if let Some(c) = cast {
            t.answer_choose(P0, &[Entity::Object(c)]);
        }
        t.resolve();
        let made: Vec<(String, ObjectId)> =
            t.g.objects
                .iter()
                .filter(|o| o.kind == ObjKind::CardCopy)
                .map(|o| (o.chars.name.to_string(), o.id))
                .collect();
        (t, made)
    };
    // A first run, casting none, names the copies: six, one of them of Necropotence.
    let (_, made) = run(None);
    assert_eq!(made.len(), 6, "{made:?}");
    let copy = made.iter().find(|(n, _)| n == "Necropotence");
    let (_, copy) = copy.unwrap_or_else(|| panic!("no copy of Necropotence: {made:?}"));
    // That copy can be cast; the card itself stays in the graveyard.
    let (mut t, _) = run(Some(*copy));
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Necropotence").len(), 1);
    assert!(t.in_graveyard(P0, "Necropotence"), "{}", t.dump_log());
}

/// The legend rule with a permanent that has several names: Spy Kit's equipped creature
/// has every nonlegendary creature card's name, and under Leyline of Singularity every
/// nonland permanent is legendary. Memnite with Spy Kit shares a name with Grizzly Bears
/// and with Hill Giant, which share none with each other: the legend rule applies to each
/// name, so their controller keeps one of the two named Grizzly Bears and one of the two
/// named Hill Giant.
#[test]
fn legend_rule_applies_name_by_name_to_a_permanent_with_several_names() {
    cr!("704.5j", "201.2a", "612.7");
    interp!("legend-rule-groups-shared-names-transitively");
    supported("Leyline of Singularity");
    supported("Spy Kit");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Leyline of Singularity");
    let kit = t.battlefield(P0, "Spy Kit");
    let memnite = t.battlefield(P0, "Memnite");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.settle();
    assert!([memnite, bears, giant].iter().all(|c| t.on_battlefield(*c)));
    assert!(t.g.attach(kit, memnite.into()));
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.answer_choose(P0, &[Entity::Object(giant)]);
    let from = t.asked().len();
    t.settle();
    let asked: Vec<Vec<Entity>> = t.asked()[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *p == P0 => Some(candidates.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(asked.iter().all(|c| c.len() == 2), "{asked:?}");
    // Memnite isn't kept for either name; the other two share none.
    assert!(t.on_battlefield(bears));
    assert!(!t.on_battlefield(memnite));
    assert!(t.on_battlefield(giant));
}

/// The same board, Memnite kept for both names: the other two go.
#[test]
fn legend_rule_a_permanent_kept_for_every_name_it_shares_stays() {
    cr!("704.5j", "201.2a", "612.7");
    interp!("legend-rule-groups-shared-names-transitively");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Leyline of Singularity");
    let kit = t.battlefield(P0, "Spy Kit");
    let memnite = t.battlefield(P0, "Memnite");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.settle();
    assert!(t.g.attach(kit, memnite.into()));
    t.answer_choose(P0, &[Entity::Object(memnite)]);
    t.answer_choose(P0, &[Entity::Object(memnite)]);
    t.settle();
    assert!(t.on_battlefield(memnite));
    assert!(!t.on_battlefield(bears));
    assert!(!t.on_battlefield(giant));
}

/// Two players each control two legendary permanents with the same name: the active player
/// chooses first, whoever's permanents have been on the battlefield longer.
#[test]
fn legend_rule_choices_of_several_players_are_made_in_apnap_order() {
    cr!("704.5j", "101.4");
    interp!("legend-rule-groups-shared-names-transitively");
    for active in [P0, P1] {
        let mut t = TestGame::new(2);
        t.set_step(active, Step::PrecombatMain);
        for p in [P0, P1] {
            t.battlefield(p, "Isamaru, Hound of Konda");
            t.battlefield(p, "Isamaru, Hound of Konda");
        }
        let from = t.asked().len();
        t.settle();
        let asked: Vec<PlayerId> = t.asked()[from..]
            .iter()
            .filter(|(_, d)| matches!(d, Decision::ChooseEntities { .. }))
            .map(|(p, _)| *p)
            .collect();
        let other = if active == P0 { P1 } else { P0 };
        assert_eq!(asked, vec![active, other]);
        assert_eq!(t.named_on_battlefield("Isamaru, Hound of Konda").len(), 2);
    }
}
