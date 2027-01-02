//! Scenarios built with our engine's `TestGame` from real cards: the reference's own test
//! inputs (crates/mtg-replace-ref/tests/reference) as far as they can be built, and the
//! reference's debatable readings. Each runs with the replacement log captured; the
//! records are compared like any other.

use mtg_data::scryfall::ScryfallCard;
use mtg_engine::ability::{
    AbilityDef, AbilityKind, ActivatedAbility, Cost, CostPart, Duration, Effect, LibraryPosition,
    PlayerRef, Sel,
};
use mtg_engine::card::CardDef;
use mtg_engine::decision::{Action, Answer, SpecialAction};
use mtg_engine::events::MoveCause;
use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::replace_log::{capture, Record};
use mtg_engine::replacement::{EtbInfo, MoveEv};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{counters, subtype_lists, CardType, CardTypeSet, Color};
use mtg_engine::*;

pub struct Scenario {
    pub name: &'static str,
    /// The reference test (or reading) it mirrors.
    pub mirrors: &'static str,
    pub run: fn(&mut TestGame),
}

/// Runs a scenario, returning the records it produced. A scenario that panics (a card
/// our engine can't do what the scenario asks of) produces the records made so far.
pub fn run(s: &Scenario) -> Vec<Record> {
    run_to_the_end(s).unwrap_or_else(|recs| {
        eprintln!("scenario {} panicked", s.name);
        recs
    })
}

/// Runs a scenario, returning the records it produced, those made so far as the error if it
/// panics.
pub fn run_to_the_end(s: &Scenario) -> Result<Vec<Record>, Vec<Record>> {
    let mut done = false;
    let (_, recs) = capture(s.name, || {
        let f = s.run;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut t = TestGame::new(2);
            f(&mut t);
        }));
        done = r.is_ok();
    });
    if done {
        Ok(recs)
    } else {
        Err(recs)
    }
}

/// Casts `name` (put into `p`'s hand) with `n` of `land` to pay for it, targeting
/// `targets`, and resolves it.
fn cast(t: &mut TestGame, p: PlayerId, name: &str, land: &str, n: usize, targets: &[Entity]) {
    t.lands(p, land, n);
    let c = t.hand(p, name);
    t.g.turn.priority = Some(p);
    let mut b = t.cast(p, c);
    for e in targets {
        b = b.target(*e);
    }
    b.go();
    t.resolve();
}

fn bolt(t: &mut TestGame, p: PlayerId, target: impl Into<Entity>) {
    cast(t, p, "Lightning Bolt", "Mountain", 1, &[target.into()]);
}

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// P0's Shock, Twincast's copy of it, and Twincast resolve.
fn shock_and_a_copy(t: &mut TestGame) {
    t.lands(P0, "Mountain", 1);
    let shock = t.hand(P0, "Shock");
    t.g.turn.priority = Some(P0);
    let shock = t.cast(P0, shock).target(pl(P1)).go();
    cast(t, P0, "Twincast", "Island", 2, &[o(shock)]);
    t.resolve_all();
}

/// P0's Grizzly Bears, enchanted with Hyena Umbra, and Hill Giant.
fn umbra_and_giant(t: &mut TestGame) {
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    cast(t, P0, "Hyena Umbra", "Plains", 1, &[o(bears)]);
}

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

/// P0's The Mimeoplasm enters under P0's Essence of the Wild ("Creatures you control enter as
/// a copy of this creature."), with two creature cards in graveyards; P0 applies the copy
/// effect at `first` among the two first.
fn mimeoplasm_under_an_essence(t: &mut TestGame, first: usize) {
    t.battlefield(P0, "Essence of the Wild");
    let wurm = t.graveyard(P1, "Craw Wurm");
    let giant = t.graveyard(P0, "Hill Giant");
    t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(wurm), o(giant)]);
    t.answer_choose(P0, &[o(wurm)]);
    let ooze = t.hand(P0, "The Mimeoplasm");
    enter_together(t, &[ooze], P0, None);
}

/// P0's The Mimeoplasm enters as a copy of a Clone card, with Hill Giant the other card; the
/// Clone's ability then has it enter as a copy of a Craw Wurm, or not.
fn mimeoplasm_copies_a_clone(t: &mut TestGame, copies: bool) {
    let wurm = t.battlefield(P1, "Craw Wurm");
    let clone = t.graveyard(P1, "Clone");
    let giant = t.graveyard(P0, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(clone), o(giant)]);
    t.answer_choose(P0, &[o(clone)]);
    let what: &[Entity] = if copies { &[o(wurm)] } else { &[] };
    t.answer_choose(P0, what);
    let ooze = t.hand(P0, "The Mimeoplasm");
    enter_together(t, &[ooze], P0, None);
}

/// P0 casts Altered Ego ("... except it enters with X additional +1/+1 counters on it.") with
/// X = 3.
fn cast_altered_ego(t: &mut TestGame) {
    t.lands(P0, "Forest", 4);
    t.lands(P0, "Island", 4);
    let ego = t.hand(P0, "Altered Ego");
    t.g.turn.priority = Some(P0);
    t.cast(P0, ego).x(3).go();
    t.resolve();
}

/// P1, at 3 life with Worship, is dealt 6 damage as their Child of Night (lifelink) deals 2.
fn worship_and_a_lifelink_blocker(t: &mut TestGame) {
    t.battlefield(P1, "Worship");
    let child = t.battlefield(P1, "Child of Night");
    t.g.players[1].life = 3;
    let maw = t.battlefield(P0, "Colossal Dreadmaw");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.attack(&[(maw, pl(P1)), (bears, pl(P1))], &[(child, bears)]);
}

/// Eye of Doom enters under P0's control ("When this artifact enters, each player chooses a
/// nonland permanent and puts a doom counter on it."), and both players choose P0's Darksteel
/// Relic: counters of two players in one event. P0 applies the effects on them in `order` (the
/// position of each among those offered), and has a change to only one player's counters made
/// to `part`'s.
fn both_players_doom_a_relic(t: &mut TestGame, order: &[usize], part: PlayerId) {
    let relic = t.battlefield(P0, "Darksteel Relic");
    for p in [P0, P1] {
        t.answer_choose(p, &[o(relic)]);
    }
    for i in order {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
    }
    t.answer_choose(P0, &[pl(part)]);
    t.enter(P0, "Eye of Doom");
    t.resolve_all();
}

/// In a game of three players, P0's Living Inferno ("Each of those creatures deals damage equal
/// to its power to this creature.") is dealt damage by P1's Septic Rats and P2's at once, with
/// the permanents `with` on the battlefield (a Class at level 3). P0 applies the effects on the
/// counters in `order` (the position of each among those offered), and has a change to only one
/// player's made to P2's.
fn infect_damage_of_two_opponents(t: &mut TestGame, with: &[(PlayerId, &str)], order: &[usize]) {
    *t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    for (p, card) in with {
        let c = t.battlefield(*p, card);
        if t.obj_now(c).chars.has_subtype("Class") {
            mtg_engine::classes::set_level(&mut t.g, c, 3);
        }
        t.answer_choose(P0, &[pl(P2)]);
    }
    for i in order {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
    }
    let inferno = t.battlefield(P0, "Living Inferno");
    let rats = [P1, P2].map(|p| o(t.battlefield(p, "Septic Rats")));
    t.answer_targets(P0, &rats);
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![4, 4]));
    t.activate(P0, inferno, 0, &[]).unwrap();
    t.resolve_all();
}

/// A Two-Headed Giant game, P0 and P1 against P2 and P3, with the permanents `with`:
/// `attackers` attack P2, `blockers` block the first of them, and combat damage is dealt. The
/// controller of the first of `with` has a change to only one player's counters made to `part`'s.
fn team_combat(
    t: &mut TestGame,
    with: &[(PlayerId, &str)],
    attackers: &[(PlayerId, &str)],
    blockers: &[(PlayerId, &str)],
    part: PlayerId,
) {
    *t = TestGame::with_config(
        4,
        GameConfig {
            variant: Variant::TwoHeadedGiant,
            teams: Some(vec![0, 0, 1, 1]),
            ..Default::default()
        },
    );
    let mut enter = |v: &[(PlayerId, &str)]| -> Vec<ObjectId> {
        v.iter().map(|(p, card)| t.battlefield(*p, card)).collect()
    };
    enter(with);
    let (attackers, blockers) = (enter(attackers), enter(blockers));
    t.set_step(P0, Step::BeginningOfCombat);
    let attack = attackers.iter().map(|a| (*a, pl(P2))).collect();
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
    t.advance_to(P0, Step::DeclareAttackers);
    let block = blockers.iter().map(|b| (*b, attackers[0])).collect();
    let defenders = t.g.primary_player(P2);
    t.answer(defenders, DecisionKind::Blockers, Answer::Blockers(block));
    t.advance_to(P0, Step::DeclareBlockers);
    t.answer_choose(with[0].0, &[pl(part)]);
    t.advance_to(P0, Step::CombatDamage);
}

/// Moves `objs` onto the battlefield at the same time (one simultaneous zone change), put
/// there by `by` under `controller`'s control (`None`: the default).
fn enter_together(t: &mut TestGame, objs: &[ObjectId], by: PlayerId, controller: Option<PlayerId>) {
    let moves = objs
        .iter()
        .map(|o| MoveEv {
            obj: *o,
            to: Zone::Battlefield,
            pos: LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: Some(by),
            etb: EtbInfo {
                controller,
                ..Default::default()
            },
            source: None,
        })
        .collect();
    t.g.move_objects(moves);
    t.settle();
}

/// Lotus Vale enters as a Forest its controller controls returns to their hand (one
/// simultaneous zone change, the Forest's listed first or last), so that it can't be
/// sacrificed for it (CR 614.13a); they control two Swamps too, which are.
fn lotus_vale_enters_as_a_forest_leaves(t: &mut TestGame, forest_first: bool) {
    let vale = t.hand(P0, "Lotus Vale");
    let forest = t.battlefield(P0, "Forest");
    t.lands(P0, "Swamp", 2);
    let mv = |obj, to, controller| MoveEv {
        obj,
        to,
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(P0),
        etb: EtbInfo {
            controller,
            ..Default::default()
        },
        source: None,
    };
    let mut moves = vec![
        mv(vale, Zone::Battlefield, Some(P0)),
        mv(forest, Zone::Hand(P0), None),
    ];
    if forest_first {
        moves.reverse();
    }
    t.g.move_objects(moves);
    t.settle();
}

/// Answers the next choice among replacement effects (CR 616.1) with option `index`.
fn pick(t: &mut TestGame, p: PlayerId, index: usize) {
    t.answer(p, DecisionKind::Replacement, Answer::Index(index));
}

/// A Memnite of P1's deals 3 damage to P1 and these amounts to the creature P1's Pariah is on,
/// which deals 3 to P0. P1 has Pariah's effect come before Angrath's Marauders'.
fn pariah_with_marauders(t: &mut TestGame, to_the_creature: &[u32]) {
    t.battlefield(P1, "Angrath's Marauders");
    let [elf, memnite] = ["Glistener Elf", "Memnite"].map(|c| t.battlefield(P1, c));
    let pariah = t.battlefield(P1, "Pariah");
    assert!(t.g.attach(pariah, o(elf)));
    t.settle();
    pick(t, P1, 1);
    let mut events = vec![(elf, pl(P0), 3), (memnite, pl(P1), 3)];
    events.extend(to_the_creature.iter().map(|n| (memnite, o(elf), *n)));
    t.g.deal_damage_batch(events, false);
}

/// A Hill Giant deals 3 damage to P1, who has Protector of the Crown, and 2 to P1's Memnite, which
/// Treacherous Link is on: `first`, the Protector's effect (0) or the Link's (1) comes first.
fn link_and_protector(t: &mut TestGame, first: usize) {
    t.battlefield(P1, "Protector of the Crown");
    let memnite = t.battlefield(P1, "Memnite");
    let link = t.battlefield(P0, "Treacherous Link");
    assert!(t.g.attach(link, o(memnite)));
    let giant = t.battlefield(P0, "Hill Giant");
    t.settle();
    pick(t, P1, first);
    let damage = vec![(giant, pl(P1), 3), (giant, o(memnite), 2)];
    t.g.deal_damage_batch(damage, false);
}

/// Perennation returns Mox Diamond with a hexproof counter and an indestructible counter, for
/// a Forest card.
fn perennation_on_mox_diamond(t: &mut TestGame) {
    t.lands(P0, "Plains", 1);
    t.lands(P0, "Swamp", 1);
    t.lands(P0, "Forest", 4);
    let forest = t.hand(P0, "Forest");
    let mox = t.graveyard(P0, "Mox Diamond");
    let spell = t.hand(P0, "Perennation");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(forest)]);
    t.cast(P0, spell).target(mox).go();
    t.resolve_all();
}

/// The same with Doubling Season, the effect `first` in the list being applied first.
fn doubled_mox_diamond(t: &mut TestGame, first: usize) {
    t.battlefield(P0, "Doubling Season");
    pick(t, P0, first);
    perennation_on_mox_diamond(t);
}

/// Lotus Vale is played for two Forests while an opponent controls Kismet, the effect `first`
/// in the list being applied first.
fn lotus_vale_against_kismet(t: &mut TestGame, first: usize) {
    t.battlefield(P1, "Kismet");
    t.lands(P0, "Forest", 2);
    let vale = t.hand(P0, "Lotus Vale");
    pick(t, P0, first);
    t.play_land(P0, vale).expect("Lotus Vale is played");
    t.settle();
}

/// Puts cards on top of `p`'s library, for the draws of a scenario.
fn stock(t: &mut TestGame, p: PlayerId) {
    for _ in 0..10 {
        t.library_top(p, "Forest");
    }
}

/// `id` (a 2/2) has 0 toughness from the next check of state-based actions on.
fn no_toughness(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize]
        .counters
        .insert(counters::MINUS1.into(), 2);
    t.g.dirty = true;
}

/// `p` gains control of `id`.
fn give_control(t: &mut TestGame, id: ObjectId, p: PlayerId) {
    let mut ctx = mtg_engine::eval::Ctx::new(None, p);
    ctx.targets = vec![vec![o(id)]];
    t.g.exec(
        &Effect::GainControl {
            what: Sel::Target(0),
            who: PlayerRef::You,
            duration: Duration::Permanent,
        },
        &mut ctx,
    );
    t.settle();
}

/// P1 loses the game as their Grizzly Bears dies, exiled for P0's The Darkness Crystal ("...
/// instead exile it and you gain 2 life"); P0's Nefarious Lich makes two draws of the life,
/// after the check (CR 121.7). P1 controls a Notion Thief ("If an opponent would draw a card
/// ..., instead that player skips that draw and you draw a card") until then: their own, or
/// `of_p2`: P2's, which entered under P1's control.
fn losing_with_notion_thief(t: &mut TestGame, of_p2: bool) {
    *t = TestGame::new(3);
    stock(t, P0);
    stock(t, P2);
    t.battlefield(P0, "The Darkness Crystal");
    t.battlefield(P0, "Nefarious Lich");
    if of_p2 {
        let thief = t.graveyard(P2, "Notion Thief");
        enter_together(t, &[thief], P1, Some(P1));
    } else {
        t.battlefield(P1, "Notion Thief");
    }
    let bears = t.battlefield(P1, "Grizzly Bears");
    no_toughness(t, bears);
    t.g.players[1].life = 0;
    t.settle();
}

/// Thunder-Thrash Elder (devour 3) and Heart of Yavimaya enter together, with Dryad Arbor
/// the only creature and the only Forest P0 controls: `first` is whose effect is applied
/// first (0: the Elder's), and each is given the Arbor if it's offered.
fn elder_and_heart(t: &mut TestGame, first: usize) {
    let arbor = t.battlefield(P0, "Dryad Arbor");
    let elder = t.graveyard(P0, "Thunder-Thrash Elder");
    let heart = t.graveyard(P0, "Heart of Yavimaya");
    pick(t, P0, first);
    t.answer_choose(P0, &[o(arbor)]);
    enter_together(t, &[elder, heart], P0, None);
}

/// Puts `n` counters of `kind` on `id`.
fn put(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.add_counters(o(id), kind, n, None);
}

/// P0's `name`, with nine +1/+1 counters, attacks and is blocked by P1's Hill Giant and
/// Grizzly Bears, whose damage can't be prevented (P1 controls Leyline of Punishment).
fn unpreventable_from_two_blockers(t: &mut TestGame, name: &str) {
    t.battlefield(P1, "Leyline of Punishment");
    let c = t.battlefield(P0, name);
    put(t, c, "+1/+1", 9);
    let a = t.battlefield(P1, "Hill Giant");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.attack(&[(c, pl(P1))], &[(a, c), (b, c)]);
}

/// P1 attacks P0, who controls `with` (each `(card, true)` attached to a Hill Giant of its own),
/// with `attackers`, and P0's choices among replacement effects are `order` (the position of
/// each among those offered). A `block`ing creature of P0's blocks the first attacker.
fn attacked_with(
    t: &mut TestGame,
    with: &[(&str, bool)],
    attackers: &[&str],
    block: Option<&str>,
    order: &[usize],
) {
    t.set_step(P1, Step::BeginningOfCombat);
    for (name, on_a_creature) in with {
        let c = t.battlefield(P0, name);
        if *on_a_creature {
            let giant = t.battlefield(P0, "Hill Giant");
            t.g.attach(c, o(giant));
        }
    }
    let blocker = block.map(|b| t.battlefield(P0, b));
    let attackers: Vec<ObjectId> = attackers.iter().map(|a| t.battlefield(P1, a)).collect();
    for i in order {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
    }
    let attack: Vec<_> = attackers.iter().map(|a| (*a, pl(P0))).collect();
    let blocks: Vec<_> = blocker.iter().map(|b| (*b, attackers[0])).collect();
    t.attack(&attack, &blocks);
}

/// Two creatures P0 controls beside Vigor and Palisade Giant attack and are blocked, one of
/// them by two creatures; P0's choice for each creature's damage is that of `picks`.
fn two_of_vigors_creatures_dealt_damage(t: &mut TestGame, picks: &[usize]) {
    t.battlefield(P0, "Vigor");
    t.battlefield(P0, "Palisade Giant");
    let [giant, armodon] = ["Hill Giant", "Trained Armodon"].map(|n| t.battlefield(P0, n));
    let [a, b, c] = ["Memnite", "Grizzly Bears", "Child of Night"].map(|n| t.battlefield(P1, n));
    for i in picks {
        pick(t, P0, *i);
    }
    t.attack(
        &[(giant, pl(P1)), (armodon, pl(P1))],
        &[(a, giant), (b, giant), (c, armodon)],
    );
}

/// `blockers` block P0's attacking Argothian Treefolk ("Prevent all damage that would be dealt to
/// this creature by artifact sources") beside Vigor; P0's choice between the two is `first`.
fn damage_to_a_treefolk_beside_vigor(t: &mut TestGame, blockers: &[&str], first: usize) {
    t.battlefield(P0, "Vigor");
    let treefolk = t.battlefield(P0, "Argothian Treefolk");
    let blockers: Vec<ObjectId> = blockers.iter().map(|n| t.battlefield(P1, n)).collect();
    pick(t, P0, first);
    let blocks: Vec<_> = blockers.iter().map(|b| (*b, treefolk)).collect();
    t.attack(&[(treefolk, pl(P1))], &blocks);
}

/// Three creatures block P0's attacking Phytohydra, which Mending Hands is to prevent the next 4
/// damage to, beside Hardened Scales; P0 puts their damage in this order, and their choice
/// between the two effects is `first`.
fn damage_to_a_shielded_phytohydra(t: &mut TestGame, order: &[usize], first: usize) {
    let hydra = t.battlefield(P0, "Phytohydra");
    t.battlefield(P0, "Hardened Scales");
    t.set_step(P0, Step::BeginningOfCombat);
    t.lands(P0, "Plains", 1);
    let hands = t.hand(P0, "Mending Hands");
    t.cast(P0, hands).target(hydra).go();
    t.resolve_all();
    let blockers =
        ["Memnite", "Grizzly Bears", "Trained Armodon"].map(|name| t.battlefield(P1, name));
    t.answer(P0, DecisionKind::Order, Answer::Indices(order.to_vec()));
    pick(t, P0, first);
    t.attack(&[(hydra, pl(P1))], &blockers.map(|b| (b, hydra)));
}

/// P0's Phytohydra, with Pariah on it, is dealt 2 damage and P0 5, which Mending Hands is to
/// prevent 4 of; `picks` are P0's choices for the Phytohydra's damage and for their own.
fn pariahs_phytohydra_and_a_shielded_player(t: &mut TestGame, picks: [usize; 2]) {
    let hydra = t.battlefield(P0, "Phytohydra");
    let pariah = t.battlefield(P0, "Pariah");
    assert!(t.g.attach(pariah, o(hydra)));
    t.battlefield(P0, "Hardened Scales");
    cast(t, P0, "Mending Hands", "Plains", 1, &[pl(P0)]);
    let [a, b] = ["Goblin Piker", "Hill Giant"].map(|c| t.battlefield(P1, c));
    for i in picks {
        pick(t, P0, i);
    }
    t.g.deal_damage_batch(vec![(a, o(hydra), 2), (b, pl(P0), 5)], false);
}

/// P0's Palisade Giant, which Mending Hands is to prevent the next 4 damage to, is dealt 3 damage
/// and Ancient Adamantoise 5; `picks` are P0's choices for the Giant's damage.
fn shielded_palisade_giant_and_adamantoise(t: &mut TestGame, picks: &[usize]) {
    let [giant, turtle] = ["Palisade Giant", "Ancient Adamantoise"].map(|c| t.battlefield(P0, c));
    cast(t, P0, "Mending Hands", "Plains", 1, &[o(giant)]);
    let [a, b] = ["Goblin Piker", "Hill Giant"].map(|c| t.battlefield(P1, c));
    for i in picks {
        pick(t, P0, *i);
    }
    t.g.deal_damage_batch(vec![(a, o(giant), 3), (b, o(turtle), 5)], false);
}

/// P1, who controls Torbran, has Arc Lightning deal 1 damage to P0's Palisade Giant and 2 to P0,
/// whose choices are `picks`.
fn arc_lightning_with_palisade_giant(t: &mut TestGame, picks: &[usize]) {
    let giant = t.battlefield(P0, "Palisade Giant");
    t.battlefield(P1, "Torbran, Thane of Red Fell");
    t.lands(P1, "Mountain", 3);
    t.set_step(P1, Step::PrecombatMain);
    let arc = t.hand(P1, "Arc Lightning");
    t.answer(P1, DecisionKind::Divide, Answer::Numbers(vec![1, 2]));
    for i in picks {
        pick(t, P0, *i);
    }
    t.cast(P1, arc).targets(&[o(giant), pl(P0)]).go();
    t.resolve_all();
}

/// Warrior en-Kor's ability is activated `n` times ("The next 1 damage that would be dealt to
/// this creature this turn is dealt to target creature you control instead"), and three
/// creatures deal it damage, which its controller puts in this order.
fn en_kor_shields_against_blockers(t: &mut TestGame, n: usize, order: &[usize]) {
    let warrior = t.battlefield(P0, "Warrior en-Kor");
    let wall = t.battlefield(P0, "Wall of Stone");
    let blockers = ["Memnite", "Grizzly Bears", "Hill Giant"].map(|name| t.battlefield(P1, name));
    t.set_step(P0, Step::BeginningOfCombat);
    for _ in 0..n {
        t.activate(P0, warrior, 0, &[o(wall)])
            .expect("it's activated");
        t.resolve();
    }
    t.answer(P0, DecisionKind::Order, Answer::Indices(order.to_vec()));
    t.attack(&[(warrior, pl(P1))], &blockers.map(|b| (b, warrior)));
}

/// P0 puts Breeding Pool onto the battlefield during P1's turn and pays 2 life for it, with
/// these permanents there.
fn breeding_pool_paid_for_under(t: &mut TestGame, with: &[(PlayerId, &str)]) {
    for (p, name) in with {
        t.battlefield(*p, name);
    }
    t.set_step(P1, Step::PrecombatMain);
    let pool = t.hand(P0, "Breeding Pool");
    t.answer_yes(P0, true);
    enter_together(t, &[pool], P0, Some(P0));
}

/// Mox Diamond is a creature Grumgully gives a counter.
const CREATURE_MOX: [(PlayerId, &str); 2] = [
    (P0, "March of the Machines"),
    (P0, "Grumgully, the Generous"),
];

/// P0 casts Mox Diamond, discarding a land card for it, with `others` on the battlefield;
/// the effect with index `first` is applied first.
fn mox_diamond_with(t: &mut TestGame, others: &[(PlayerId, &str)], first: usize) {
    for (p, c) in others {
        t.battlefield(*p, c);
    }
    let f = t.hand(P0, "Forest");
    pick(t, P0, first);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(f)]);
    cast(t, P0, "Mox Diamond", "Island", 2, &[]);
}

/// P0 plays Heart of Yavimaya, sacrificing a Forest, with Root Maze ("Artifacts and lands
/// enter tapped.") and Spelunking ("Lands you control enter untapped."), applying the
/// effects named `first` before the third.
fn heart_with_root_maze_and_spelunking(t: &mut TestGame, first: [&str; 2]) {
    t.battlefield(P0, "Root Maze");
    t.battlefield(P0, "Spelunking");
    let f = t.battlefield(P0, "Forest");
    let h = t.hand(P0, "Heart of Yavimaya");
    // The options are in the order Root Maze's, Spelunking's, Heart of Yavimaya's.
    let mut left = vec!["Root Maze", "Spelunking", "Heart of Yavimaya"];
    for name in first {
        let i = left.iter().position(|l| *l == name).expect("an option");
        left.remove(i);
        pick(t, P0, i);
    }
    t.answer_choose(P0, &[o(f)]);
    let _ = t.play_land(P0, h);
}

/// P1 casts `spell` and P0 gains control of it with `with`, paid for with `islands`. The
/// spell is still on the stack.
fn take(t: &mut TestGame, spell: &str, with: &str, islands: usize) {
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Forest", 2);
    let c = t.hand(P1, spell);
    let id = t.cast(P1, c).go();
    cast(t, P0, with, "Island", islands, &[o(id)]);
}

/// Helm of Obedience mills P1's library, an Island and a Darksteel Colossus P1 has shuffled
/// back into it as long as they may, with P0's `exiling`.
fn helm_mills_a_colossus(t: &mut TestGame, exiling: &[&str]) {
    let helm = t.battlefield(P0, "Helm of Obedience");
    for c in exiling {
        t.battlefield(P0, c);
    }
    t.lands(P0, "Plains", 1);
    t.g.player_mut(P1).library.clear();
    for c in ["Darksteel Colossus", "Island"] {
        t.library_top(P1, c);
    }
    // (The Colossus's own effect is found last; without it, the first of the others.)
    for _ in 0..20 {
        pick(t, P1, exiling.len());
    }
    t.answer(P0, DecisionKind::X, Answer::Number(1));
    let _ = t.activate(P0, helm, 0, &[pl(P1)]);
    t.resolve();
}

const ANGEL: &str = "Enduring Angel // Angelic Enforcer";

/// P0, at `life` with Enduring Angel (or a Clone of the opponent's) and Vampire Nighthawk
/// (lifelink), is dealt 7 damage as the Nighthawk deals 2, and ends at `ends_at` unless they
/// lose. `other`: a player's other permanent.
fn enduring_angel_damaged(
    t: &mut TestGame,
    clone: bool,
    other: Option<(PlayerId, &str)>,
    life: i32,
    ends_at: Option<i32>,
) {
    if clone {
        let angel = t.battlefield(P1, ANGEL);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(angel)]);
        t.enter(P0, "Clone");
        assert_eq!(t.named_on_battlefield("Enduring Angel").len(), 2);
    } else {
        t.battlefield(P0, ANGEL);
    }
    if let Some((p, name)) = other {
        t.battlefield(p, name);
    }
    t.g.players[0].life = life;
    let nighthawk = t.battlefield(P0, "Vampire Nighthawk");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let memnite = t.battlefield(P1, "Memnite");
    let damage = vec![
        (wurm, pl(P0), 6),
        (memnite, pl(P0), 1),
        (nighthawk, pl(P1), 2),
    ];
    t.g.deal_damage_batch(damage, true);
    t.settle();
    match ends_at {
        Some(n) => assert_eq!(t.life(P0), n),
        None => assert!(t.has_lost(P0)),
    }
}

/// In a game of three players, P0's Grizzly Bears attack P1 as their Hill Giant attacks P2, or
/// P1 too, with The Mindskinner and `others` of P0's: each opponent mills `milled` cards.
fn mindskinner_and_two_attackers(
    t: &mut TestGame,
    others: &[&str],
    giant_attacks: PlayerId,
    milled: usize,
) {
    *t = TestGame::new(3);
    for name in ["The Mindskinner"].iter().chain(others) {
        t.battlefield(P0, name);
    }
    for p in [P1, P2, P1, P2] {
        stock(t, p);
    }
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.attack(&[(bears, pl(P1)), (giant, pl(giant_attacks))], &[]);
    assert_eq!([t.graveyard_size(P1), t.graveyard_size(P2)], [milled; 2]);
}

/// P0 casts `spell` with Hostility and `other`: `tokens` Elemental Shamans, in a game of three
/// players.
fn hostility_and(t: &mut TestGame, spell: &str, other: &str, tokens: usize) {
    *t = TestGame::new(3);
    t.battlefield(P0, "Hostility");
    if !other.is_empty() {
        t.battlefield(P0, other);
    }
    t.set_step(P0, Step::PrecombatMain);
    cast(t, P0, spell, "Mountain", 3, &[]);
    assert_eq!([t.life(P1), t.life(P2)], [20, 20]);
    assert_eq!(
        t.named_on_battlefield("Elemental Shaman Token").len(),
        tokens
    );
}

/// P0 pays the first upkeep of Varchild's War-Riders ("Cumulative upkeep—Have an opponent
/// create a 1/1 red Survivor creature token.") with P1's `theirs` and their own `ours`: P1 has
/// `tokens`. The cost is part of the effect of the resolving ability.
fn war_riders_upkeep(t: &mut TestGame, theirs: &[&str], ours: &[&str], tokens: usize) {
    for (p, names) in [(P1, theirs), (P0, ours)] {
        for n in names {
            t.battlefield(p, n);
        }
    }
    t.battlefield(P0, "Varchild's War-Riders");
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Survivor Token").len(), tokens);
}

/// P0 activates "Create a 1/1 red Goblin creature token: Create a 1/1 red Goblin creature
/// token." with the permanents `with`: paying the cost creates `as_a_cost` tokens, the ability's
/// effect `by_an_effect`. (No card legal in some format has tokens created as the cost of a
/// spell or an activated ability, so this artifact is made for it.)
fn a_cost_that_creates_a_token(
    t: &mut TestGame,
    with: &[&str],
    as_a_cost: usize,
    by_an_effect: usize,
) {
    for n in with {
        t.battlefield(P0, n);
    }
    let text = "Create a 1/1 red Goblin creature token.";
    let mut idol = CardDef::from_scryfall(&ScryfallCard {
        name: "Goblin Idol".into(),
        layout: "normal".into(),
        type_line: Some("Sorcery".into()),
        oracle_text: Some(text.into()),
        ..Default::default()
    });
    let its = &mut idol.faces[0].chars;
    let AbilityKind::Spell(does) = &its.abilities[0].kind else {
        panic!("{text}: {:?}", its.abilities);
    };
    let body = does.body.clone();
    let cost = Cost::free().with(CostPart::Effect(Box::new(body.effect.clone())));
    let ability = AbilityKind::Activated(ActivatedAbility::new(cost, body));
    its.abilities = vec![AbilityDef::new(
        ability,
        "Create a Goblin: Create a Goblin.",
    )];
    its.card_types = CardTypeSet::single(CardType::Artifact);
    let idol = t.custom(P0, idol, Zone::Battlefield);
    let tokens = |t: &TestGame| t.named_on_battlefield("Goblin Token").len();
    t.set_step(P0, Step::PrecombatMain);
    t.activate(P0, idol, 0, &[]).unwrap();
    assert_eq!(tokens(t), as_a_cost);
    t.resolve_all();
    assert_eq!(tokens(t), as_a_cost + by_an_effect);
}

/// P0 activates "+2: Each opponent gets an emblem ..." of Chandra, Awakened Inferno with the
/// permanents `with`, applying the effects on the counters in `order` (the position of each
/// among those offered): `loyalty` counters are put.
fn chandras_plus_two(t: &mut TestGame, with: &[&str], order: &[usize], loyalty: u32) {
    for n in with {
        t.battlefield(P0, n);
    }
    let chandra = t.battlefield(P0, "Chandra, Awakened Inferno");
    let before = t.counters(chandra, "loyalty");
    for i in order {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
    }
    t.activate(P0, chandra, 0, &[]).unwrap();
    assert_eq!(t.counters(chandra, "loyalty") - before, loyalty);
}

/// P0's precombat main phase begins with History of Benalia at one lore counter and the
/// permanents `with`: `lore` counters are put on it.
fn next_chapter(t: &mut TestGame, with: &[&str], lore: u32) {
    for n in with {
        t.battlefield(P0, n);
    }
    let saga = t.battlefield(P0, "History of Benalia");
    // (Not put by anything the permanents would apply to.)
    t.g.objects[saga.0 as usize]
        .counters
        .insert(counters::LORE.into(), 1);
    t.set_step(P0, Step::Draw);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.counters(saga, counters::LORE), 1 + lore);
}

pub fn all() -> Vec<Scenario> {
    vec![
        // ---- zones: Rest in Peace, Leyline of the Void, Anafenza, Kalitas, Containment
        // Priest, Progenitus ----
        Scenario {
            name: "rest_in_peace_bolted_bear",
            mirrors: "cards_zones::rest_in_peace_cards_and_tokens_never_reach_a_graveyard",
            run: |t| {
                t.battlefield(P0, "Rest in Peace");
                let bear = t.battlefield(P1, "Grizzly Bears");
                bolt(t, P0, bear);
            },
        },
        Scenario {
            name: "rest_in_peace_token_dies",
            mirrors: "cards_zones::rest_in_peace_cards_and_tokens_never_reach_a_graveyard",
            run: |t| {
                t.battlefield(P1, "Rest in Peace");
                cast(t, P0, "Raise the Alarm", "Plains", 2, &[]);
                let tok = t.named_on_battlefield("Soldier Token");
                if let Some(x) = tok.first() {
                    bolt(t, P1, *x);
                }
            },
        },
        Scenario {
            name: "rest_in_peace_discard",
            mirrors: "cards_zones::rest_in_peace_discard_is_still_a_discard",
            run: |t| {
                t.battlefield(P0, "Rest in Peace");
                t.hand(P1, "Grizzly Bears");
                t.hand(P1, "Shock");
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
            },
        },
        Scenario {
            name: "discard_with_two_madness_abilities",
            mirrors: "CR 702.35a: which of a card's abilities exiles it, the same to the events",
            run: |t| {
                t.battlefield(P1, "Falkenrath Gorger");
                t.hand(P1, "Stromkirk Occultist");
                pick(t, P1, 1);
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
            },
        },
        Scenario {
            name: "rest_in_peace_destroyed_itself",
            mirrors: "cards_zones::rest_in_peace_destroyed_by_a_spell",
            run: |t| {
                let rip = t.battlefield(P1, "Rest in Peace");
                cast(t, P0, "Disenchant", "Plains", 2, &[o(rip)]);
            },
        },
        Scenario {
            name: "rest_in_peace_mill",
            mirrors: "cards_zones::rest_in_peace_cards_and_tokens_never_reach_a_graveyard",
            run: |t| {
                t.battlefield(P0, "Rest in Peace");
                cast(t, P0, "Thought Scour", "Island", 1, &[pl(P1)]);
            },
        },
        // A copy of a spell is neither a card nor a token (CR 108.2, 707.10): it goes to the
        // graveyard under "a card or token", as under "a card" (Wheel of Sun and Moon's
        // ruling; weekly run of Dec 26, a prepare spell's copy with Rest in Peace).
        Scenario {
            name: "rest_in_peace_copy_of_a_prepare_spell",
            mirrors: "rulings: a copy of a spell isn't exiled instead of going to a graveyard",
            run: |t| {
                t.battlefield(P1, "Rest in Peace");
                let bird = t.enter(P0, "Fatehold Chronologist // Peer Review");
                let copy = t.obj_now(bird).prepared.expect("prepared");
                t.lands(P0, "Plains", 5);
                t.lands(P0, "Island", 5);
                t.g.turn.priority = Some(P0);
                t.cast(P0, copy).go();
                t.resolve();
                // (Nothing applies to that; a card is exiled.)
                bolt(t, P0, pl(P1));
            },
        },
        Scenario {
            name: "festival_of_embers_twincast_copy",
            mirrors: "rulings: a copy of a spell isn't exiled instead of going to a graveyard",
            run: |t| {
                t.battlefield(P0, "Festival of Embers");
                shock_and_a_copy(t);
            },
        },
        Scenario {
            name: "necrodominance_twincast_copy",
            mirrors: "rulings: a copy of a spell isn't exiled instead of going to a graveyard",
            run: |t| {
                t.battlefield(P0, "Necrodominance");
                shock_and_a_copy(t);
            },
        },
        Scenario {
            name: "hades_twincast_copy",
            mirrors: "rulings: a copy of a spell isn't exiled instead of going to a graveyard",
            run: |t| {
                let emet = t.battlefield(P0, "Emet-Selch, Unsundered // Hades, Sorcerer of Eld");
                assert!(mtg_engine::dfc::transform(&mut t.g, emet));
                shock_and_a_copy(t);
            },
        },
        Scenario {
            name: "leyline_of_the_void_twincast_copy",
            mirrors: "rulings: a copy of a spell isn't exiled instead of going to a graveyard",
            run: |t| {
                t.battlefield(P1, "Leyline of the Void");
                shock_and_a_copy(t);
            },
        },
        Scenario {
            name: "leyline_of_the_void_discard_both",
            mirrors: "cards_zones::leyline_of_the_void_rulings",
            run: |t| {
                t.battlefield(P0, "Leyline of the Void");
                t.hand(P1, "Grizzly Bears");
                t.hand(P1, "Shock");
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
                let bear = t.battlefield(P0, "Grizzly Bears");
                bolt(t, P1, bear);
            },
        },
        Scenario {
            name: "leyline_of_the_void_opponent_token",
            mirrors: "cards_zones::leyline_of_the_void_rulings",
            run: |t| {
                t.battlefield(P0, "Leyline of the Void");
                t.set_step(P1, Step::PrecombatMain);
                cast(t, P1, "Raise the Alarm", "Plains", 2, &[]);
                let tok = t.named_on_battlefield("Soldier Token");
                if let Some(x) = tok.first() {
                    bolt(t, P1, *x);
                }
            },
        },
        Scenario {
            name: "anafenza_creature_dies_and_discard",
            mirrors: "cards_zones::anafenza_discard_and_tokens",
            run: |t| {
                t.battlefield(P0, "Anafenza, the Foremost");
                let bear = t.battlefield(P1, "Grizzly Bears");
                bolt(t, P0, bear);
                t.hand(P1, "Hill Giant");
                t.hand(P1, "Shock");
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
            },
        },
        Scenario {
            name: "anafenza_stolen_creature",
            mirrors: "cards_zones::anafenza_checks_the_card_in_the_zone_it_leaves",
            run: |t| {
                // A creature P1 owns that P0 controls dies.
                t.battlefield(P0, "Anafenza, the Foremost");
                let bear = t.battlefield(P0, "Grizzly Bears");
                t.g.objects[bear.0 as usize].owner = P1;
                bolt(t, P1, bear);
            },
        },
        Scenario {
            name: "kalitas_bolted_bear",
            mirrors: "cards_zones::kalitas_rulings",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                let bear = t.battlefield(P1, "Grizzly Bears");
                bolt(t, P0, bear);
            },
        },
        Scenario {
            name: "kalitas_dying_at_the_same_time",
            mirrors: "cards_zones::kalitas_dying_at_the_same_time",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                t.battlefield(P1, "Grizzly Bears");
                t.battlefield(P1, "Hill Giant");
                t.battlefield(P0, "Memnite");
                cast(t, P0, "Day of Judgment", "Plains", 4, &[]);
            },
        },
        Scenario {
            name: "kalitas_sacrificed_at_the_same_time",
            mirrors: "cards_zones::kalitas_sacrificed_at_the_same_time",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                t.battlefield(P1, "Grizzly Bears");
                cast(t, P0, "Diabolic Edict", "Swamp", 2, &[pl(P1)]);
            },
        },
        Scenario {
            name: "containment_priest_reanimated_and_cast",
            mirrors: "cards_zones::containment_priest_itself_and_cast_creatures",
            run: |t| {
                t.battlefield(P0, "Containment Priest");
                let g = t.graveyard(P1, "Hill Giant");
                cast(t, P0, "Reanimate", "Swamp", 1, &[o(g)]);
                cast(t, P0, "Grizzly Bears", "Forest", 2, &[]);
                cast(t, P0, "Raise the Alarm", "Plains", 2, &[]);
            },
        },
        Scenario {
            name: "progenitus_discarded",
            mirrors: "corpus: Progenitus",
            run: |t| {
                t.hand(P1, "Progenitus");
                t.hand(P1, "Shock");
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
            },
        },
        Scenario {
            name: "progenitus_and_rest_in_peace",
            mirrors: "corpus: Progenitus with Rest in Peace (616.1e)",
            run: |t| {
                t.battlefield(P0, "Rest in Peace");
                t.hand(P1, "Progenitus");
                t.hand(P1, "Shock");
                cast(t, P0, "Mind Rot", "Swamp", 3, &[pl(P1)]);
            },
        },
        // ---- counters and tokens ----
        Scenario {
            name: "doubling_season_tokens_and_counters",
            mirrors: "cards_counters::doubling_season_two_of_them_quadruple",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                cast(t, P0, "Raise the Alarm", "Plains", 2, &[]);
                let bear = t.battlefield(P0, "Grizzly Bears");
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(bear)]);
            },
        },
        Scenario {
            name: "two_doubling_seasons",
            mirrors: "cards_counters::doubling_season_two_of_them_quadruple",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Doubling Season");
                let bear = t.battlefield(P0, "Grizzly Bears");
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(bear)]);
            },
        },
        Scenario {
            name: "doubling_season_opponents_creature",
            mirrors: "cards_counters (controller filter)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                let bear = t.battlefield(P1, "Grizzly Bears");
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(bear)]);
            },
        },
        Scenario {
            name: "hardened_scales_then_doubling_season",
            mirrors: "cards_counters::hardened_scales_and_doubling_season_in_either_order",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Hardened Scales");
                let bear = t.battlefield(P0, "Grizzly Bears");
                pick(t, P0, 1);
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(bear)]);
            },
        },
        Scenario {
            name: "doubling_season_then_hardened_scales",
            mirrors: "cards_counters::hardened_scales_and_doubling_season_in_either_order",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Hardened Scales");
                let bear = t.battlefield(P0, "Grizzly Bears");
                pick(t, P0, 0);
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(bear)]);
            },
        },
        // (A permanent's entry, CR 616.1e-f, 616.2: the effects modifying how many counters
        // are put are ordered among the "enters with" effects, each applied once.)
        Scenario {
            name: "doubling_season_between_two_enters_with_effects",
            mirrors: "register entering-counter-modifiers-after-enters-with",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Grumgully, the Generous");
                // Its own two counters, Doubling Season, then Grumgully's: 5.
                pick(t, P0, 0);
                pick(t, P0, 1);
                cast(t, P0, "Spike Feeder", "Forest", 3, &[]);
            },
        },
        Scenario {
            name: "hardened_scales_between_two_enters_with_effects",
            mirrors: "register entering-counter-modifiers-after-enters-with",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Hardened Scales");
                t.battlefield(P0, "Grumgully, the Generous");
                // Grumgully's counter, Hardened Scales, its own two, then Doubling Season: 8.
                pick(t, P0, 1);
                pick(t, P0, 2);
                cast(t, P0, "Spike Feeder", "Forest", 3, &[]);
            },
        },
        Scenario {
            name: "planeswalker_with_oath_of_gideon_and_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (loyalty, CR 306.5b)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Oath of Gideon");
                // Oath of Gideon's counter, Doubling Season, then its loyalty.
                pick(t, P0, 1);
                pick(t, P0, 1);
                cast(t, P0, "Ajani Goldmane", "Plains", 4, &[]);
            },
        },
        Scenario {
            name: "two_modular_abilities_and_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 702.43b)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Blaster, Combat DJ // Blaster, Morale Booster");
                // One modular 1 (no question: nothing tells the two apart), then Doubling
                // Season, then the other modular 1.
                pick(t, P0, 1);
                cast(t, P0, "Arcbound Worker", "Wastes", 1, &[]);
            },
        },
        Scenario {
            name: "saga_with_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 715.3a)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                cast(t, P0, "History of Benalia", "Plains", 3, &[]);
            },
        },
        Scenario {
            name: "battle_with_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 310.4b)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                cast(t, P0, "Invasion of Segovia", "Island", 3, &[]);
            },
        },
        Scenario {
            name: "read_ahead_saga_with_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 715.3b)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.answer(P0, DecisionKind::Number, Answer::Number(2));
                cast(t, P0, "The Elder Dragon War", "Mountain", 4, &[]);
            },
        },
        // (Copies of a permanent the rules have enter with counters, CR 614.12, 707.2.)
        Scenario {
            name: "tokens_copying_a_planeswalker_with_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 306.5b, 707.2)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                let ajani = t.battlefield(P0, "Ajani Goldmane");
                cast(t, P0, "Mythos of Illuna", "Island", 4, &[o(ajani)]);
            },
        },
        Scenario {
            name: "copy_enchantment_copies_a_saga_with_doubling_season",
            mirrors: "register entering-counter-modifiers-after-enters-with (CR 616.1c, 715.3a)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                let saga = t.battlefield(P0, "History of Benalia");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(saga)]);
                cast(t, P0, "Copy Enchantment", "Island", 3, &[]);
            },
        },
        Scenario {
            name: "solemnity_over_an_entry_with_counters",
            mirrors: "cards_counters (a \"can't\" effect, CR 614.17c)",
            run: |t| {
                t.battlefield(P0, "Solemnity");
                t.battlefield(P0, "Doubling Season");
                cast(t, P0, "Spike Feeder", "Forest", 3, &[]);
            },
        },
        Scenario {
            name: "tatterkite_enters_with_renata",
            mirrors: "cards_counters::tatterkite_cant_have_counters_even_as_it_enters",
            run: |t| {
                t.battlefield(P0, "Renata, Called to the Hunt");
                cast(t, P0, "Tatterkite", "Island", 3, &[]);
            },
        },
        Scenario {
            // (Its copy can't have them either: random games, Gigantoplasm with The Tomb of
            // Aclazotz.)
            name: "clone_copies_a_tatterkite_with_renata",
            mirrors: "cards_counters::tatterkite_cant_have_counters_even_as_it_enters",
            run: |t| {
                t.battlefield(P0, "Renata, Called to the Hunt");
                let kite = t.battlefield(P1, "Tatterkite");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(kite)]);
                cast(t, P0, "Clone", "Island", 4, &[]);
            },
        },
        Scenario {
            name: "doubling_season_and_noncombat_wither",
            mirrors: "cards_counters::doubling_season_and_counters_from_wither_damage (reading 5)",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                let giant = t.battlefield(P0, "Hill Giant");
                cast(t, P0, "Puncture Blast", "Mountain", 3, &[o(giant)]);
            },
        },
        Scenario {
            name: "doubling_season_and_combat_wither",
            mirrors: "cards_counters::doubling_season_and_counters_from_wither_damage (reading 5)",
            run: |t| {
                t.battlefield(P1, "Doubling Season");
                let ripper = t.battlefield(P0, "Sickle Ripper");
                let giant = t.battlefield(P1, "Hill Giant");
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&[(ripper, pl(P1))], &[(giant, ripper)]);
            },
        },
        Scenario {
            name: "doubling_season_and_vorinclex_with_a_loyalty_cost",
            mirrors: "reading 5: counters put as a cost, once another effect has changed them",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Vorinclex, Monstrous Raider");
                let teferi = t.battlefield(P0, "Teferi, Time Raveler");
                t.activate(P0, teferi, 0, &[]).unwrap();
            },
        },
        Scenario {
            name: "doubling_season_and_vizier_of_remedies_with_combat_wither",
            mirrors: "reading 5: counters put by damage, once another effect has changed them",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                t.battlefield(P0, "Vizier of Remedies");
                let ripper = t.battlefield(P1, "Sickle Ripper");
                let giant = t.battlefield(P0, "Hill Giant");
                t.attack(&[(giant, pl(P1))], &[(ripper, giant)]);
            },
        },
        Scenario {
            name: "vorinclex_and_the_time_counters_of_a_suspended_card",
            mirrors: "rulings::other_engines_mtgo_3::vorinclex_doubles_no_counters_on_cards_in_exile",
            run: |t| {
                t.battlefield(P0, "Vorinclex, Monstrous Raider");
                t.lands(P0, "Island", 1);
                t.set_step(P0, Step::PrecombatMain);
                let card = t.hand(P0, "Ancestral Vision");
                let suspend = Action::Special(SpecialAction::Suspend { card });
                t.g.take_action(P0, suspend);
            },
        },
        Scenario {
            name: "winding_constrictor_and_the_time_counters_of_a_suspended_creature_card",
            mirrors: "cards::roundtrip_mutate_bugs::a_suspended_creature_card_is_no_creature_that_counters_are_put_on",
            run: |t| {
                t.battlefield(P0, "Winding Constrictor");
                t.battlefield(P0, "Lae'zel, Vlaakith's Champion");
                // A creature on the battlefield, which they apply to.
                let giant = t.battlefield(P0, "Hill Giant");
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(giant)]);
                assert_eq!(t.counters(giant, "+1/+1"), 3);
                t.lands(P0, "Mountain", 1);
                t.set_step(P0, Step::PrecombatMain);
                let card = t.hand(P0, "Keldon Halberdier");
                let suspend = Action::Special(SpecialAction::Suspend { card });
                t.g.take_action(P0, suspend);
            },
        },
        Scenario {
            name: "vizier_of_remedies_wither",
            mirrors: "cards_counters::vizier_of_remedies_wither_damage",
            run: |t| {
                t.battlefield(P0, "Vizier of Remedies");
                let giant = t.battlefield(P0, "Hill Giant");
                cast(t, P1, "Puncture Blast", "Mountain", 3, &[o(giant)]);
            },
        },
        Scenario {
            name: "solemnity_counters_and_wither",
            mirrors: "cards_counters::solemnity_infect_and_wither_damage",
            run: |t| {
                t.battlefield(P0, "Solemnity");
                let giant = t.battlefield(P0, "Hill Giant");
                cast(t, P0, "Battlegrowth", "Forest", 1, &[o(giant)]);
                cast(t, P1, "Puncture Blast", "Mountain", 3, &[o(giant)]);
            },
        },
        Scenario {
            name: "melira_infect",
            mirrors: "cards_counters::melira_rulings",
            run: |t| {
                t.battlefield(P1, "Melira, Sylvok Outcast");
                let elf = t.battlefield(P0, "Glistener Elf");
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&[(elf, pl(P1))], &[]);
            },
        },
        // ---- damage ----
        Scenario {
            name: "furnace_bolt_face",
            mirrors: "common::furnace",
            run: |t| {
                t.battlefield(P1, "Furnace of Rath");
                bolt(t, P0, P1);
            },
        },
        Scenario {
            name: "furnace_and_phyrexian_unlife",
            mirrors: "Phyrexian Unlife's ruling: damage that takes you to 0 or less life isn't changed, what you're dealt next is poison (which isn't compared)",
            run: |t| {
                t.battlefield(P0, "Furnace of Rath");
                t.battlefield(P1, "Phyrexian Unlife");
                t.g.players[1].life = 4;
                bolt(t, P0, P1);
                bolt(t, P0, P1);
            },
        },
        Scenario {
            name: "two_furnaces",
            mirrors: "cards_damage::furnace_of_rath_two_of_them_and_the_source",
            run: |t| {
                t.battlefield(P1, "Furnace of Rath");
                t.battlefield(P0, "Furnace of Rath");
                bolt(t, P0, P1);
            },
        },
        Scenario {
            name: "furnace_and_mending_hands",
            mirrors: "cards_damage::furnace_of_rath_and_mending_hands_in_either_order",
            run: |t| {
                t.battlefield(P1, "Furnace of Rath");
                cast(t, P1, "Mending Hands", "Plains", 1, &[pl(P1)]);
                bolt(t, P0, P1);
            },
        },
        Scenario {
            name: "torbran_bolt_and_combat",
            mirrors: "cards_damage::torbran_divides_then_adds",
            run: |t| {
                t.battlefield(P0, "Torbran, Thane of Red Fell");
                let bear = t.battlefield(P1, "Hill Giant");
                bolt(t, P0, P1);
                bolt(t, P0, bear);
            },
        },
        Scenario {
            name: "gisela_both_ways",
            mirrors: "cards_damage::gisela_doubles_from_any_source_and_divides_first",
            run: |t| {
                t.battlefield(P0, "Gisela, Blade of Goldnight");
                bolt(t, P0, P1);
                bolt(t, P1, P0);
            },
        },
        Scenario {
            name: "gisela_and_furnace",
            mirrors: "cards_damage::gisela_prevention_and_another_effect_in_the_recipients_order",
            run: |t| {
                t.battlefield(P0, "Gisela, Blade of Goldnight");
                t.battlefield(P1, "Furnace of Rath");
                bolt(t, P1, P0);
            },
        },
        Scenario {
            name: "worship_lethal_bolt",
            mirrors: "cards_damage::worship_reduces_the_life_total_to_one_not_the_damage",
            run: |t| {
                t.battlefield(P0, "Worship");
                t.battlefield(P0, "Grizzly Bears");
                t.g.players[0].life = 3;
                bolt(t, P1, P0);
            },
        },
        Scenario {
            name: "fortune_thief_at_one_and_below",
            mirrors: "cards_damage::fortune_thief_doesnt_apply_below_one_life",
            run: |t| {
                t.battlefield(P0, "Fortune Thief");
                t.g.players[0].life = 1;
                bolt(t, P1, P0);
                t.g.players[0].life = 0;
                bolt(t, P1, P0);
            },
        },
        Scenario {
            name: "pariah_redirects",
            mirrors: "cards_damage::pariah_multiple_and_combat_damage",
            run: |t| {
                let giant = t.battlefield(P0, "Hill Giant");
                let pariah = t.battlefield(P0, "Pariah");
                t.g.objects[pariah.0 as usize].attached_to = Some(o(giant));
                t.g.recompute();
                bolt(t, P1, P0);
            },
        },
        Scenario {
            name: "soul_scar_mage_bolt",
            mirrors: "cards_damage::soul_scar_mage_order_with_other_effects",
            run: |t| {
                t.battlefield(P0, "Soul-Scar Mage");
                let giant = t.battlefield(P1, "Hill Giant");
                bolt(t, P0, giant);
                // (After the prowess trigger.)
                t.resolve_all();
            },
        },
        Scenario {
            name: "soul_scar_mage_and_furnace",
            mirrors: "cards_damage::soul_scar_mage_order_with_other_effects",
            run: |t| {
                t.battlefield(P0, "Soul-Scar Mage");
                t.battlefield(P1, "Furnace of Rath");
                let giant = t.battlefield(P1, "Hill Giant");
                bolt(t, P0, giant);
                t.resolve_all();
            },
        },
        Scenario {
            name: "fog_combat",
            mirrors: "cr615::r615_1_prevented_damage_isnt_dealt",
            run: |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                t.lands(P1, "Forest", 1);
                let fog = t.hand(P1, "Fog");
                t.set_step(P0, Step::BeginningOfCombat);
                t.g.turn.priority = Some(P1);
                t.cast(P1, fog).go();
                t.resolve();
                t.attack(&[(a, pl(P1))], &[]);
            },
        },
        Scenario {
            name: "mending_hands_combat_two_sources",
            mirrors: "cr615 shields (reading 2)",
            run: |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Hill Giant");
                cast(t, P1, "Mending Hands", "Plains", 1, &[pl(P1)]);
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
            },
        },
        Scenario {
            name: "two_noble_vestiges_combat_three_sources",
            mirrors: "cr615 shields (reading 2): what the first shield prevented isn't there for the second",
            run: |t| {
                let attackers = ["Raging Goblin", "Grizzly Bears", "Hill Giant"]
                    .map(|name| (t.battlefield(P0, name), pl(P1)));
                for _ in 0..2 {
                    let vestige = t.battlefield(P1, "Noble Vestige");
                    t.g.turn.priority = Some(P1);
                    let _ = t.activate(P1, vestige, 0, &[pl(P1)]);
                    t.resolve();
                }
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&attackers, &[]);
            },
        },
        Scenario {
            name: "zealous_inquisitor_three_redirections_two_blockers",
            mirrors: "each \"the next 1 damage ... is dealt to target creature instead\" for damage of two sources, one of them to the Inquisitor itself",
            run: |t| {
                let inquisitor = t.battlefield(P0, "Zealous Inquisitor");
                let bears = t.battlefield(P1, "Grizzly Bears");
                let giant = t.battlefield(P1, "Hill Giant");
                t.lands(P0, "Plains", 6);
                for to in [giant, inquisitor, giant] {
                    t.g.turn.priority = Some(P0);
                    let _ = t.activate(P0, inquisitor, 0, &[Entity::Object(to)]);
                    t.resolve();
                }
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(
                    &[(inquisitor, pl(P1))],
                    &[(bears, inquisitor), (giant, inquisitor)],
                );
            },
        },
        Scenario {
            name: "stuffy_doll_enters",
            mirrors: "cards_damage::stuffy_doll_choice_and_damage_beyond_toughness",
            run: |t| {
                cast(t, P0, "Stuffy Doll", "Mountain", 5, &[]);
            },
        },
        // ---- draws ----
        Scenario {
            name: "thought_reflection_draw",
            mirrors: "cards_draw::thought_reflection_doubles_each_draw_once",
            run: |t| {
                t.battlefield(P0, "Thought Reflection");
                cast(t, P0, "Divination", "Island", 3, &[]);
            },
        },
        Scenario {
            name: "laboratory_maniac_empty_library",
            mirrors: "cards_draw::laboratory_maniac_cant_win_but_draw_still_replaced",
            run: |t| {
                t.battlefield(P0, "Laboratory Maniac");
                t.g.players[0].library.clear();
                cast(t, P0, "Opt", "Island", 1, &[]);
            },
        },
        Scenario {
            name: "notion_thief_opponent_draws",
            mirrors: "cards_draw::notion_thief_other_instructions_still_happen",
            run: |t| {
                t.battlefield(P0, "Notion Thief");
                cast(t, P0, "Inspiration", "Island", 4, &[pl(P1)]);
            },
        },
        Scenario {
            name: "notion_thief_first_draw_in_draw_step",
            mirrors: "cards_draw::notion_thief_first_draw_in_their_draw_step (reading 13)",
            run: |t| {
                t.battlefield(P0, "Notion Thief");
                t.advance_to(P1, Step::Draw);
                cast(t, P1, "Opt", "Island", 1, &[]);
            },
        },
        Scenario {
            name: "underrealm_lich_draw",
            mirrors: "cards_draw::underrealm_lich_rulings",
            run: |t| {
                t.battlefield(P0, "Underrealm Lich");
                cast(t, P0, "Opt", "Island", 1, &[]);
            },
        },
        Scenario {
            name: "underrealm_lich_and_rest_in_peace",
            mirrors: "cards_draw::underrealm_lich_and_rest_in_peace",
            run: |t| {
                t.battlefield(P0, "Underrealm Lich");
                t.battlefield(P1, "Rest in Peace");
                cast(t, P0, "Opt", "Island", 1, &[]);
            },
        },
        Scenario {
            name: "words_of_worship_and_wilding",
            mirrors: "cards_draw::words_cycle_choose_which_to_use_for_each_draw",
            run: |t| {
                let w = t.battlefield(P0, "Words of Worship");
                let b = t.battlefield(P0, "Words of Wilding");
                t.lands(P0, "Forest", 2);
                let _ = t.activate(P0, w, 0, &[]);
                t.resolve();
                let _ = t.activate(P0, b, 0, &[]);
                t.resolve();
                cast(t, P0, "Divination", "Island", 3, &[]);
            },
        },
        // ---- entering ----
        Scenario {
            name: "clone_copies_a_bear",
            mirrors: "cards_enter::clone_gets_the_copied_creatures_as_enters_abilities",
            run: |t| {
                let bear = t.battlefield(P1, "Grizzly Bears");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(bear)]);
                cast(t, P0, "Clone", "Island", 4, &[]);
            },
        },
        Scenario {
            // The Clone it's a copy of first lends it its own ability (CR 707.5, 707.9e), an
            // effect that isn't the one already applied (614.5).
            name: "clone_copies_a_clone_and_then_a_bear",
            mirrors: "cards_enter::clone_gets_the_copied_creatures_as_enters_abilities",
            run: |t| {
                // (It keeps the first Clone, which copied nothing, alive.)
                t.battlefield(P1, "Glorious Anthem");
                let bear = t.battlefield(P1, "Grizzly Bears");
                let clone = t.battlefield(P1, "Clone");
                for x in [clone, bear] {
                    t.answer_yes(P0, true);
                    t.answer_choose(P0, &[o(x)]);
                }
                cast(t, P0, "Clone", "Island", 4, &[]);
            },
        },
        Scenario {
            name: "clone_copies_nothing",
            mirrors: "cards_enter::clone_copying_nothing",
            run: |t| {
                t.battlefield(P1, "Grizzly Bears");
                t.answer_yes(P0, false);
                cast(t, P0, "Clone", "Island", 4, &[]);
            },
        },
        // ---- counters that go with a copy effect (CR 707.9e) ----
        Scenario {
            name: "the_mimeoplasm_copies_a_giant",
            mirrors: "m_the_mimeoplasm::enters_as_a_copy_of_one_with_counters_for_the_others_power",
            run: |t| {
                let bear = t.graveyard(P1, "Grizzly Bears");
                let giant = t.graveyard(P0, "Hill Giant");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(giant), o(bear)]);
                t.answer_choose(P0, &[o(giant)]);
                let ooze = t.hand(P0, "The Mimeoplasm");
                enter_together(t, &[ooze], P0, None);
            },
        },
        Scenario {
            name: "essence_of_the_wild_and_then_the_mimeoplasm",
            mirrors: "r616_001c_mimeoplasm_is_a_copy_effect: Essence of the Wild's applied first",
            run: |t| {
                mimeoplasm_under_an_essence(t, 0);
            },
        },
        Scenario {
            name: "the_mimeoplasm_and_then_essence_of_the_wild",
            mirrors: "r616_001c_mimeoplasm_is_a_copy_effect: Essence of the Wild's applied after",
            run: |t| {
                mimeoplasm_under_an_essence(t, 1);
            },
        },
        Scenario {
            name: "the_mimeoplasm_copies_a_clone_that_copies_a_wurm",
            mirrors: "r616_001c_mimeoplasm_is_a_copy_effect: the Clone's ability used",
            run: |t| {
                mimeoplasm_copies_a_clone(t, true);
            },
        },
        Scenario {
            name: "the_mimeoplasm_copies_a_clone_that_copies_nothing",
            mirrors: "r616_001c_mimeoplasm_is_a_copy_effect: the Clone's ability declined",
            run: |t| {
                mimeoplasm_copies_a_clone(t, false);
            },
        },
        Scenario {
            name: "altered_ego_copies_a_wurm",
            mirrors: "CR 707.9e: Altered Ego enters with X more counters",
            run: |t| {
                let wurm = t.battlefield(P1, "Craw Wurm");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(wurm)]);
                cast_altered_ego(t);
            },
        },
        Scenario {
            name: "altered_ego_copies_nothing",
            mirrors: "CR 707.9e: without a copy, no counters",
            run: |t| {
                // (It keeps the Ego alive.)
                t.battlefield(P0, "Glorious Anthem");
                t.battlefield(P1, "Craw Wurm");
                t.answer_yes(P0, false);
                cast_altered_ego(t);
            },
        },
        Scenario {
            name: "altered_ego_copies_a_clone_that_copies_a_wurm",
            mirrors: "CR 707.9e's example: the counters aren't put on it",
            run: |t| {
                t.battlefield(P1, "Glorious Anthem");
                let clone = t.battlefield(P1, "Clone");
                let wurm = t.battlefield(P1, "Craw Wurm");
                for x in [clone, wurm] {
                    t.answer_yes(P0, true);
                    t.answer_choose(P0, &[o(x)]);
                }
                cast_altered_ego(t);
            },
        },
        Scenario {
            name: "altered_ego_and_then_essence_of_the_wild",
            mirrors: "r616_001c_mimeoplasm_is_a_copy_effect::altered_egos_counters_are_lost_to_essence_of_the_wild_too",
            run: |t| {
                t.battlefield(P0, "Essence of the Wild");
                let wurm = t.battlefield(P1, "Craw Wurm");
                t.answer(P0, DecisionKind::Replacement, Answer::Index(1));
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(wurm)]);
                cast_altered_ego(t);
            },
        },
        Scenario {
            name: "metamorph_copies_an_artifact",
            mirrors: "cards_enter::metamorph_copying_a_noncreature_artifact_or_nothing",
            run: |t| {
                let m = t.battlefield(P1, "Memnite");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(m)]);
                cast(t, P0, "Phyrexian Metamorph", "Island", 4, &[]);
            },
        },
        Scenario {
            // An "enter as a copy ..., except ..." ability translated by its shape
            // (`ast::effect_of_parts`): it's an artifact, so Kismet has it enter tapped.
            name: "copy_artifact_copies_an_artifact_under_kismet",
            mirrors: "cards_enter::metamorph_copying_a_noncreature_artifact_or_nothing",
            run: |t| {
                t.battlefield(P1, "Kismet");
                let m = t.battlefield(P1, "Memnite");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(m)]);
                cast(t, P0, "Copy Artifact", "Island", 2, &[]);
            },
        },
        Scenario {
            name: "essence_of_the_wild_bear",
            mirrors: "cards_enter::essence_of_the_wild_external_effects_and_two_essences",
            run: |t| {
                t.battlefield(P0, "Essence of the Wild");
                cast(t, P0, "Grizzly Bears", "Forest", 2, &[]);
            },
        },
        Scenario {
            // One draw is two, each of which is a token instead: the first token, an
            // Essence of the Wild too, has an effect on how the second enters. (The next
            // draw is just two.)
            name: "a_token_instead_of_each_of_two_draws_with_essence_of_the_wild",
            mirrors: "(corpus decks: an effect of what entered since the draw was proposed)",
            run: |t| {
                t.battlefield(P0, "Essence of the Wild");
                t.battlefield(P0, "Thought Reflection");
                let w = t.battlefield(P0, "Words of Wilding");
                t.lands(P0, "Forest", 2);
                for _ in 0..2 {
                    let _ = t.activate(P0, w, 0, &[]);
                    t.resolve();
                }
                cast(t, P0, "Opt", "Island", 1, &[]);
                cast(t, P0, "Opt", "Island", 1, &[]);
            },
        },
        Scenario {
            name: "essence_of_the_wild_and_clone",
            mirrors: "cards_enter::essence_of_the_wild_and_clone_in_either_order",
            run: |t| {
                t.battlefield(P0, "Essence of the Wild");
                t.battlefield(P1, "Grizzly Bears");
                cast(t, P0, "Clone", "Island", 4, &[]);
            },
        },
        Scenario {
            name: "spelunking_guildgate",
            mirrors: "cards_enter::spelunking_order_with_a_lands_own_enters_tapped",
            run: |t| {
                t.battlefield(P0, "Spelunking");
                let g = t.hand(P0, "Dimir Guildgate");
                pick(t, P0, 1);
                let _ = t.play_land(P0, g);
            },
        },
        Scenario {
            name: "heart_of_yavimaya_with_a_forest",
            mirrors: "cards_enter::heart_of_yavimaya_however_it_enters",
            run: |t| {
                let f = t.battlefield(P0, "Forest");
                let h = t.hand(P0, "Heart of Yavimaya");
                t.answer_choose(P0, &[o(f)]);
                let _ = t.play_land(P0, h);
            },
        },
        Scenario {
            name: "heart_of_yavimaya_without_a_forest",
            mirrors: "cards_enter::heart_of_yavimaya_however_it_enters",
            run: |t| {
                let h = t.hand(P0, "Heart of Yavimaya");
                let _ = t.play_land(P0, h);
            },
        },
        Scenario {
            name: "lotus_vale_two_untapped",
            mirrors: "cards_enter::lotus_vale_never_enters_without_the_sacrifice",
            run: |t| {
                t.lands(P0, "Forest", 2);
                let v = t.hand(P0, "Lotus Vale");
                let _ = t.play_land(P0, v);
            },
        },
        Scenario {
            name: "lotus_vale_one_untapped",
            mirrors: "cards_enter::lotus_vale_never_enters_without_the_sacrifice (reading 4)",
            run: |t| {
                let l = t.lands(P0, "Forest", 2);
                t.g.objects[l[1].0 as usize].tapped = true;
                let v = t.hand(P0, "Lotus Vale");
                let _ = t.play_land(P0, v);
            },
        },
        Scenario {
            name: "lotus_vale_one_untapped_and_leyline_of_the_void",
            mirrors: "cards_enter::lotus_vale_never_enters_without_the_sacrifice (reading 4)",
            run: |t| {
                t.battlefield(P1, "Leyline of the Void");
                t.lands(P0, "Forest", 1);
                let v = t.hand(P0, "Lotus Vale");
                let _ = t.play_land(P0, v);
            },
        },
        Scenario {
            name: "mox_diamond_discard",
            mirrors: "cards_enter::mox_diamond_discard_or_never_enter",
            run: |t| {
                let f = t.hand(P0, "Forest");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(f)]);
                cast(t, P0, "Mox Diamond", "Island", 2, &[]);
            },
        },
        Scenario {
            name: "mox_diamond_decline",
            mirrors: "cards_enter::mox_diamond_discard_or_never_enter",
            run: |t| {
                t.hand(P0, "Forest");
                t.answer_yes(P0, false);
                cast(t, P0, "Mox Diamond", "Island", 2, &[]);
            },
        },
        Scenario {
            name: "mox_diamond_discard_with_rest_in_peace",
            mirrors: "reading 4: a cost replaced in part counts as done",
            run: |t| {
                t.battlefield(P1, "Rest in Peace");
                let f = t.hand(P0, "Forest");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(f)]);
                cast(t, P0, "Mox Diamond", "Island", 2, &[]);
            },
        },
        // What was settled about an entry its own "instead" replaces (register
        // `settled-entry-survives-its-own-instead`): in each order.
        Scenario {
            name: "mox_diamond_tapped_by_manglehorn_before_the_discard",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| mox_diamond_with(t, &[(P1, "Manglehorn")], 0),
        },
        Scenario {
            name: "mox_diamond_tapped_by_manglehorn_after_the_discard",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| mox_diamond_with(t, &[(P1, "Manglehorn")], 1),
        },
        Scenario {
            name: "creature_mox_diamond_given_grumgullys_counter_before_the_discard",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| mox_diamond_with(t, &CREATURE_MOX, 0),
        },
        Scenario {
            name: "creature_mox_diamond_given_grumgullys_counter_after_the_discard",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| mox_diamond_with(t, &CREATURE_MOX, 1),
        },
        Scenario {
            name: "gather_specimens_takes_a_creature_mox_diamond",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| {
                t.battlefield(P0, "March of the Machines");
                t.battlefield(P1, "Grumgully, the Generous");
                cast(t, P1, "Gather Specimens", "Island", 6, &[]);
                let f = t.hand(P1, "Forest");
                t.answer_yes(P1, true);
                t.answer_choose(P1, &[o(f)]);
                cast(t, P0, "Mox Diamond", "Island", 2, &[]);
            },
        },
        Scenario {
            name: "a_token_copy_of_lotus_vale_with_one_untapped_land",
            mirrors: "cards_enter::lotus_vale_never_enters_without_the_sacrifice (reading 4)",
            run: |t| {
                t.battlefield(P1, "Living Plane");
                let vale = t.battlefield(P1, "Lotus Vale");
                t.lands(P0, "Island", 6);
                let rite = t.hand(P0, "Rite of Replication");
                t.cast(P0, rite).target(vale).go();
                for (i, l) in t.named_on_battlefield("Island").into_iter().enumerate() {
                    t.g.obj_mut(l).tapped = i > 0;
                }
                t.resolve_all();
            },
        },
        Scenario {
            name: "a_token_copy_of_mox_diamond_with_no_land_card",
            mirrors: "cr614_006: a token its own \"instead\" puts into the graveyard",
            run: |t| {
                let saheeli = t.battlefield(P0, "Saheeli Rai");
                let mox = t.battlefield(P0, "Mox Diamond");
                let _ = t.activate(P0, saheeli, 1, &[o(mox)]);
                t.resolve();
            },
        },
        Scenario {
            name: "a_token_copy_of_mox_diamond_with_a_land_card",
            mirrors: "cr614_006: the card is discarded before the token enters",
            run: |t| {
                t.hand(P0, "Island");
                let saheeli = t.battlefield(P0, "Saheeli Rai");
                let mox = t.battlefield(P0, "Mox Diamond");
                t.answer_yes(P0, true);
                let _ = t.activate(P0, saheeli, 1, &[o(mox)]);
                t.resolve();
            },
        },
        Scenario {
            name: "a_tapped_token_copy_of_lotus_vale",
            mirrors: "cr614_006: the lands are sacrificed for a token created tapped",
            run: |t| {
                t.lands(P0, "Forest", 2);
                t.graveyard(P0, "Lotus Vale");
                t.enter(P0, "Sin, Spira's Punishment");
                t.resolve_all();
            },
        },
        Scenario {
            name: "two_vesuvas_returned_together",
            mirrors: "two cards that may enter as copies, each still in the graveyard",
            run: |t| {
                t.battlefield(P1, "Root Maze");
                t.battlefield(P1, "Orb of Dreams");
                let city = t.battlefield(P1, "City of Brass");
                let [a, b] = [0, 1].map(|_| t.graveyard(P0, "Vesuva"));
                // One copies City of Brass, the other nothing.
                t.answer_choose(P0, &[o(city)]);
                t.answer_choose(P0, &[]);
                enter_together(t, &[a, b], P0, Some(P0));
            },
        },
        Scenario {
            name: "heart_of_yavimaya_tapped_untapped_then_paid_for",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| heart_with_root_maze_and_spelunking(t, ["Root Maze", "Spelunking"]),
        },
        Scenario {
            name: "heart_of_yavimaya_untapped_paid_for_then_tapped",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| heart_with_root_maze_and_spelunking(t, ["Spelunking", "Heart of Yavimaya"]),
        },
        Scenario {
            name: "soldevi_excavations_with_a_tapped_and_an_untapped_island",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| {
                t.battlefield(P1, "Kismet");
                let tapped = t.battlefield(P0, "Island");
                t.g.obj_mut(tapped).tapped = true;
                t.battlefield(P0, "Island");
                let s = t.hand(P0, "Soldevi Excavations");
                pick(t, P0, 0);
                let _ = t.play_land(P0, s);
            },
        },
        Scenario {
            name: "the_other_lands_that_cost_a_land_with_kismet",
            mirrors: "reading 3: what is settled before an entry's own \"instead\"",
            run: |t| {
                t.battlefield(P1, "Kismet");
                for (land, cost, n) in [
                    ("Balduvian Trading Post", "Mountain", 1),
                    ("Kjeldoran Outpost", "Plains", 1),
                    ("Lake of the Dead", "Swamp", 1),
                    ("Scorched Ruins", "Forest", 2),
                ] {
                    t.lands(P0, cost, n);
                    let l = t.hand(P0, land);
                    pick(t, P0, 0);
                    let _ = t.play_land(P0, l);
                    t.g.players[0].lands_played_this_turn = 0;
                }
            },
        },
        Scenario {
            name: "heart_of_yavimaya_sacrifices_a_grumgully_that_is_a_forest",
            mirrors: "reading 3: an entry effect whose source is sacrificed for the entry",
            run: |t| {
                t.battlefield(P0, "Ashaya, Soul of the Wild");
                t.battlefield(P0, "Nature's Revolt");
                let g = t.battlefield(P0, "Grumgully, the Generous");
                let h = t.hand(P0, "Heart of Yavimaya");
                pick(t, P0, 1);
                t.answer_choose(P0, &[o(g)]);
                let _ = t.play_land(P0, h);
            },
        },
        // An entry sent to another zone takes nothing of how it was to enter there.
        Scenario {
            name: "manifested_card_exiled_by_containment_priest",
            mirrors: "cr614: an entry replaced by a move elsewhere",
            run: |t| {
                t.battlefield(P1, "Containment Priest");
                t.library_top(P0, "Runeclaw Bear");
                cast(t, P0, "Soul Summons", "Plains", 2, &[]);
            },
        },
        Scenario {
            name: "an_aura_enters_as_containment_priest_exiles_a_creature",
            mirrors: "Show and Tell: what the Aura enchants isn't a replacement's choice",
            run: |t| {
                let bear = t.battlefield(P0, "Runeclaw Bear");
                t.battlefield(P0, "Containment Priest");
                let aura = t.hand(P0, "Pacifism");
                let other = t.hand(P0, "Grizzly Bears");
                t.answer_choose(P0, &[o(bear)]);
                enter_together(t, &[aura, other], P0, Some(P0));
            },
        },
        Scenario {
            name: "loyal_cathar_returned_into_containment_priests_exile",
            mirrors: "cr614: an entry replaced by a move elsewhere",
            run: |t| {
                let cathar = t.battlefield(P0, "Loyal Cathar");
                t.battlefield(P1, "Containment Priest");
                bolt(t, P0, cathar);
                t.advance_to(P0, Step::End);
                t.resolve_all();
            },
        },
        // The owner may not have the card shuffled back forever (CR 733.3).
        Scenario {
            name: "helm_of_obedience_mills_darksteel_colossus_into_leyline_of_the_void",
            mirrors: "tests/cards/paper_loops.rs",
            run: |t| helm_mills_a_colossus(t, &["Leyline of the Void"]),
        },
        Scenario {
            name: "helm_of_obedience_mills_darksteel_colossus_with_two_effects_exiling_it",
            mirrors: "tests/cards/paper_loops.rs, with a choice left once the shuffle isn't one",
            run: |t| helm_mills_a_colossus(t, &["Leyline of the Void", "Rest in Peace"]),
        },
        Scenario {
            name: "grindstone_mills_darksteel_colossus_and_progenitus_into_leyline_of_the_void",
            mirrors: "tests/cr/r701_017c_milled_card_shuffled_back.rs",
            run: |t| {
                let blue = Color::ALL.iter().position(|c| *c == Color::Blue);
                t.answer(P0, DecisionKind::Option, Answer::Index(blue.unwrap_or(0)));
                t.enter(P0, "Painter's Servant");
                t.battlefield(P0, "Leyline of the Void");
                let stone = t.battlefield(P0, "Grindstone");
                t.lands(P0, "Wastes", 3);
                t.g.player_mut(P1).library.clear();
                for c in ["Darksteel Colossus", "Progenitus"] {
                    t.library_top(P1, c);
                }
                for _ in 0..20 {
                    pick(t, P1, 1);
                }
                let _ = t.activate(P0, stone, 0, &[pl(P1)]);
                t.resolve();
            },
        },
        // A permanent spell another player gained control of enters as theirs (CR 110.2b).
        Scenario {
            name: "commandeered_mox_diamond_under_its_casters_manglehorn",
            mirrors: "reading 7: the player who will control it",
            run: |t| {
                t.battlefield(P1, "Manglehorn");
                take(t, "Mox Diamond", "Commandeer", 7);
                let f = t.hand(P0, "Forest");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(f)]);
                t.resolve();
            },
        },
        Scenario {
            name: "taken_bears_with_both_players_grumgullys",
            mirrors: "reading 7: the player who will control it",
            run: |t| {
                for p in [P0, P1] {
                    t.battlefield(p, "Grumgully, the Generous");
                    t.battlefield(p, "Doubling Season");
                }
                take(t, "Grizzly Bears", "Aethersnatch", 6);
                t.resolve();
            },
        },
        Scenario {
            name: "taken_bears_gather_specimens_would_take",
            mirrors: "reading 7: the player who will control it",
            run: |t| {
                t.battlefield(P0, "Grumgully, the Generous");
                take(t, "Grizzly Bears", "Aethersnatch", 6);
                cast(t, P1, "Gather Specimens", "Island", 6, &[]);
                t.resolve();
            },
        },
        Scenario {
            name: "lotus_vale_returned_tapped",
            mirrors: "reading 3: what the instruction says about how the land enters",
            run: |t| {
                t.graveyard(P0, "Lotus Vale");
                t.lands(P0, "Forest", 4);
                let c = t.hand(P0, "Splendid Reclamation");
                t.g.turn.priority = Some(P0);
                t.cast(P0, c).go();
                t.lands(P0, "Plains", 2);
                t.resolve();
            },
        },
        Scenario {
            name: "lotus_vale_entering_with_a_land_and_a_copy_of_it",
            mirrors: "reading 3: a replacing sequence and the step's other events",
            run: |t| {
                t.lands(P0, "Forest", 4);
                let vale = t.graveyard(P0, "Lotus Vale");
                let land = t.graveyard(P0, "Plains");
                let copy = t.graveyard(P0, "Vesuva");
                enter_together(t, &[vale, land, copy], P0, None);
            },
        },
        Scenario {
            name: "lotus_vale_paid_for_as_a_land_enters",
            mirrors: "reading 3: what entered first is offered for the sequence's cost",
            run: |t| {
                t.lands(P0, "Forest", 2);
                let vale = t.graveyard(P0, "Lotus Vale");
                let land = t.graveyard(P0, "Plains");
                enter_together(t, &[vale, land], P0, None);
            },
        },
        Scenario {
            name: "lotus_vale_not_paid_for_as_a_land_enters",
            mirrors: "reading 3: a replacing sequence that puts the object elsewhere",
            run: |t| {
                let vale = t.graveyard(P0, "Lotus Vale");
                let land = t.graveyard(P0, "Plains");
                enter_together(t, &[vale, land], P0, None);
            },
        },
        Scenario {
            name: "two_lotus_vales_entering_together",
            mirrors: "reading 3: two replacing sequences",
            run: |t| {
                t.lands(P0, "Forest", 2);
                let a = t.graveyard(P0, "Lotus Vale");
                let b = t.graveyard(P0, "Lotus Vale");
                enter_together(t, &[a, b], P0, None);
            },
        },
        Scenario {
            name: "two_sheltered_valleys_entering_together",
            mirrors: "reading 3: two replacing sequences",
            run: |t| {
                let a = t.graveyard(P0, "Sheltered Valley");
                let b = t.graveyard(P0, "Sheltered Valley");
                enter_together(t, &[a, b], P0, None);
            },
        },
        Scenario {
            name: "sheltered_valley_second",
            mirrors: "cards_enter::sheltered_valley_sacrifices_the_others_first",
            run: |t| {
                t.battlefield(P0, "Sheltered Valley");
                let v = t.hand(P0, "Sheltered Valley");
                let _ = t.play_land(P0, v);
            },
        },
        Scenario {
            name: "land_equilibrium_opponent_plays",
            mirrors: "cards_enter::land_equilibrium_however_and_under_whoever",
            run: |t| {
                t.battlefield(P0, "Land Equilibrium");
                t.lands(P0, "Forest", 1);
                t.lands(P1, "Forest", 1);
                t.set_step(P1, Step::PrecombatMain);
                let l = t.hand(P1, "Forest");
                let _ = t.play_land(P1, l);
            },
        },
        Scenario {
            name: "land_equilibrium_and_heart_of_yavimaya",
            mirrors: "cards_enter::land_equilibrium_and_the_lands_own_replacement (reading 12)",
            run: |t| {
                t.battlefield(P0, "Land Equilibrium");
                t.lands(P0, "Plains", 2);
                let f = t.battlefield(P1, "Forest");
                t.lands(P1, "Plains", 1);
                t.set_step(P1, Step::PrecombatMain);
                let h = t.hand(P1, "Heart of Yavimaya");
                pick(t, P1, 1);
                t.answer_choose(P1, &[o(f)]);
                let _ = t.play_land(P1, h);
            },
        },
        Scenario {
            name: "breeding_pool_pay",
            mirrors: "cards_enter::breeding_pool_paid_by_the_player_who_will_control_it",
            run: |t| {
                let b = t.hand(P0, "Breeding Pool");
                t.answer_yes(P0, true);
                let _ = t.play_land(P0, b);
            },
        },
        Scenario {
            name: "breeding_pool_decline",
            mirrors: "cards_enter::breeding_pool_put_onto_the_battlefield_tapped",
            run: |t| {
                let b = t.hand(P0, "Breeding Pool");
                t.answer_yes(P0, false);
                let _ = t.play_land(P0, b);
            },
        },
        Scenario {
            name: "breeding_pool_with_spelunking",
            mirrors: "cards_enter::spelunking_order_with_a_lands_own_enters_tapped",
            run: |t| {
                t.battlefield(P0, "Spelunking");
                let b = t.hand(P0, "Breeding Pool");
                t.answer_yes(P0, false);
                let _ = t.play_land(P0, b);
            },
        },
        Scenario {
            name: "thunder_thrash_elder_devours",
            mirrors: "cr614::devour (reading 3)",
            run: |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Memnite");
                t.answer_choose(P0, &[o(a), o(b)]);
                cast(t, P0, "Thunder-Thrash Elder", "Mountain", 3, &[]);
            },
        },
        Scenario {
            name: "two_devourers_entering_together",
            mirrors: "cr614::r614_13b_creatures_entering_together_cant_share_a_devoured_creature (reading 3)",
            run: |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Memnite");
                let e1 = t.graveyard(P0, "Thunder-Thrash Elder");
                let e2 = t.graveyard(P0, "Thunder-Thrash Elder");
                t.answer_choose(P0, &[o(a)]);
                t.answer_choose(P0, &[o(b)]);
                enter_together(t, &[e1, e2], P0, None);
            },
        },
        Scenario {
            name: "kalitas_and_soul_warden_dying_together",
            mirrors: "reading 3: a replacement's sequence and the step's other events",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                t.battlefield(P0, "Soul Warden");
                t.battlefield(P1, "Grizzly Bears");
                cast(t, P0, "Day of Judgment", "Plains", 4, &[]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "darkness_crystal_exiling_rampaging_ferocidon",
            mirrors: "reading 3: a \"can't\" effect of the creature whose dying is replaced",
            run: |t| {
                t.battlefield(P1, "The Darkness Crystal");
                let f = t.battlefield(P0, "Rampaging Ferocidon");
                bolt(t, P1, f);
            },
        },
        Scenario {
            name: "lotus_vale_entering_as_a_forest_returns_to_hand",
            mirrors: "corpus: Lotus Vale, with an object that leaves in the same event",
            run: |t| lotus_vale_enters_as_a_forest_leaves(t, false),
        },
        Scenario {
            name: "a_forest_returning_to_hand_as_lotus_vale_enters",
            mirrors: "corpus: the same, with the object that leaves offered first",
            run: |t| lotus_vale_enters_as_a_forest_leaves(t, true),
        },
        Scenario {
            name: "land_equilibrium_first_then_heart",
            mirrors: "cards_enter::land_equilibrium_and_the_lands_own_replacement (reading 12)",
            run: |t| {
                t.battlefield(P0, "Land Equilibrium");
                t.lands(P0, "Plains", 2);
                let f = t.battlefield(P1, "Forest");
                t.lands(P1, "Plains", 1);
                t.set_step(P1, Step::PrecombatMain);
                let h = t.hand(P1, "Heart of Yavimaya");
                pick(t, P1, 0);
                t.answer_choose(P1, &[o(f)]);
                let _ = t.play_land(P1, h);
            },
        },
        Scenario {
            name: "breeding_pool_entering_under_another_players_control",
            mirrors: "cards_enter::breeding_pool_paid_by_the_player_who_will_control_it (reading 7)",
            run: |t| {
                let b = t.graveyard(P1, "Breeding Pool");
                t.answer_yes(P0, true);
                t.answer_yes(P1, true);
                enter_together(t, &[b], P0, Some(P0));
            },
        },
        Scenario {
            name: "notion_thief_after_a_draw_from_an_empty_library",
            mirrors: "cards_draw::notion_thief_first_draw_in_their_draw_step (reading 13)",
            run: |t| {
                t.battlefield(P0, "Notion Thief");
                t.battlefield(P1, "Platinum Angel");
                t.g.players[1].library.clear();
                t.advance_to(P1, Step::Draw);
                cast(t, P1, "Opt", "Island", 1, &[]);
            },
        },
        // ---- replace-ref-update: the reference's one-step reading 3, its reading 22 (what
        // can't be chosen as a permanent enters) and 23 (life floors) ----
        Scenario {
            name: "worship_with_a_lifelink_blocker",
            mirrors: "CR 120.4d (reading 23): the life the same damage event gains",
            run: worship_and_a_lifelink_blocker,
        },
        Scenario {
            name: "worship_and_awe_strike",
            mirrors: "CR 120.4d's example: two 5/5s, 2 life, Awe Strike on one",
            run: |t| {
                t.battlefield(P1, "Worship");
                t.battlefield(P1, "Memnite");
                t.g.players[1].life = 2;
                let a = t.battlefield(P0, "Shivan Dragon");
                let b = t.battlefield(P0, "Shivan Dragon");
                cast(t, P1, "Awe Strike", "Plains", 1, &[o(b)]);
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
            },
        },
        Scenario {
            name: "worship_with_a_lifelink_blocker_and_boon_reflection",
            mirrors: "reading 23: the life gained as the effects on it leave it",
            run: |t| {
                t.battlefield(P1, "Boon Reflection");
                worship_and_a_lifelink_blocker(t);
            },
        },
        Scenario {
            name: "worship_with_a_lifelink_blocker_and_sulfuric_vortex",
            mirrors: "reading 23: no life gained, so none counts",
            run: |t| {
                t.battlefield(P0, "Sulfuric Vortex");
                worship_and_a_lifelink_blocker(t);
            },
        },
        Scenario {
            name: "worship_with_a_lifelink_blocker_and_tainted_remedy",
            mirrors: "reading 23: a loss of life that isn't from damage comes on top",
            run: |t| {
                t.battlefield(P0, "Tainted Remedy");
                // (P1 stays in the game at -1 life.)
                t.battlefield(P1, "Platinum Angel");
                worship_and_a_lifelink_blocker(t);
            },
        },
        Scenario {
            name: "tainted_remedy_and_bloodletter_of_aclazotz",
            mirrors: "CR 616.1f: the life lost instead of gained, doubled",
            run: |t| {
                t.battlefield(P0, "Tainted Remedy");
                t.battlefield(P0, "Bloodletter of Aclazotz");
                t.g.gain_life(P1, 3);
            },
        },
        Scenario {
            name: "worship_and_awe_strike_with_sulfuric_vortex",
            mirrors: "reading 23: the life a prevention effect has the player gain, replaced",
            run: |t| {
                t.battlefield(P1, "Worship");
                t.battlefield(P1, "Memnite");
                t.battlefield(P0, "Sulfuric Vortex");
                t.g.players[1].life = 2;
                let a = t.battlefield(P0, "Shivan Dragon");
                let b = t.battlefield(P0, "Shivan Dragon");
                cast(t, P1, "Awe Strike", "Plains", 1, &[o(b)]);
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
            },
        },
        Scenario {
            name: "kalitas_and_grumgully_dying_together",
            mirrors: "reading 3: an effect that existed as the step was proposed (614.4)",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                t.battlefield(P0, "Grumgully, the Generous");
                t.battlefield(P1, "Grizzly Bears");
                cast(t, P0, "Day of Judgment", "Plains", 4, &[]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "kalitas_and_two_creatures_dying_in_one_check",
            mirrors: "CR 704.3: the state-based actions of one check are one event",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                t.battlefield(P1, "Grizzly Bears");
                t.battlefield(P1, "Hill Giant");
                cast(t, P0, "Sweltering Suns", "Mountain", 3, &[]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "imposing_sovereign_dying_alone_to_kalitas",
            mirrors: "reading 3, for the step's only event (the judge forum's topic 40342)",
            run: |t| {
                t.battlefield(P0, "Kalitas, Traitor of Ghet");
                let sovereign = t.battlefield(P1, "Imposing Sovereign");
                cast(t, P0, "Murder", "Swamp", 3, &[o(sovereign)]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "plague_drone_dying_alone_to_the_darkness_crystal",
            mirrors: "reading 3, for the step's only event: the life gained instead",
            run: |t| {
                t.battlefield(P0, "The Darkness Crystal");
                let drone = t.battlefield(P1, "Plague Drone");
                cast(t, P0, "Murder", "Swamp", 3, &[o(drone)]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "giant_cindermaw_dying_alone_to_the_darkness_crystal",
            mirrors: "CR 614.17a: a \"can't\" effect that existed before the event",
            run: |t| {
                t.battlefield(P0, "The Darkness Crystal");
                let maw = t.battlefield(P1, "Giant Cindermaw");
                cast(t, P0, "Murder", "Swamp", 3, &[o(maw)]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "forests_dying_with_ambush_commander_to_the_darkness_crystal",
            mirrors: "CR 614.6: the others are as they were before what replaces part of it",
            run: |t| {
                t.battlefield(P0, "The Darkness Crystal");
                t.battlefield(P1, "Ambush Commander");
                t.battlefield(P1, "Forest");
                t.battlefield(P1, "Forest");
                cast(t, P0, "Day of Judgment", "Plains", 4, &[]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "hyena_umbra_destroyed_as_another_creature_is",
            mirrors: "CR 702.89a, 614.6: one event with the other creature's",
            run: |t| {
                umbra_and_giant(t);
                cast(t, P0, "Day of Judgment", "Plains", 4, &[]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "hyena_umbra_destroyed_in_the_check_another_creature_dies_in",
            mirrors: "CR 702.89a, 704.3: one event with the other creature's",
            run: |t| {
                umbra_and_giant(t);
                cast(t, P0, "Sweltering Suns", "Mountain", 3, &[]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "crumbling_sanctuary_with_a_lifelink_blocker",
            mirrors: "CR 510.2, 614.6: cards exiled instead of damage, life gained for other damage",
            run: |t| {
                for _ in 0..3 {
                    t.library_top(P1, "Forest");
                }
                t.battlefield(P0, "Crumbling Sanctuary");
                let child = t.battlefield(P1, "Child of Night");
                let giant = t.battlefield(P0, "Hill Giant");
                let bears = t.battlefield(P0, "Grizzly Bears");
                t.attack(&[(giant, pl(P1)), (bears, pl(P1))], &[(child, giant)]);
            },
        },
        Scenario {
            name: "cards_drawn_instead_of_life_gained_for_lifelink",
            mirrors: "CR 121.7: the draws come after the damage event and all its life gains",
            run: |t| {
                for _ in 0..3 {
                    t.library_top(P1, "Forest");
                }
                t.battlefield(P1, "Nefarious Lich");
                let nighthawk = t.battlefield(P1, "Vampire Nighthawk");
                let giant = t.battlefield(P1, "Hill Giant");
                let hawk = t.battlefield(P0, "Healer's Hawk");
                let corpse = t.battlefield(P0, "Walking Corpse");
                let damage = vec![(nighthawk, o(corpse), 2), (hawk, o(giant), 1)];
                t.g.deal_damage_batch(damage, true);
                t.resolve_all();
            },
        },
        Scenario {
            name: "giant_cindermaw_and_a_bear_dying_to_the_darkness_crystal",
            mirrors: "CR 614.17a: a \"can't\" effect that existed before the event",
            run: |t| {
                t.battlefield(P0, "The Darkness Crystal");
                t.battlefield(P1, "Giant Cindermaw");
                t.battlefield(P1, "Grizzly Bears");
                cast(t, P0, "Day of Judgment", "Plains", 4, &[]);
                t.resolve_all();
            },
        },
        Scenario {
            name: "elder_devours_grumgully",
            mirrors: "reading 3: Rhythm of the Wild's ruling (2019-05-03), a source leaving as the cost",
            run: |t| {
                let g = t.battlefield(P0, "Grumgully, the Generous");
                t.answer_choose(P0, &[o(g)]);
                cast(t, P0, "Thunder-Thrash Elder", "Mountain", 3, &[]);
            },
        },
        Scenario {
            name: "stunning_reversal_and_a_creature_dying_together",
            mirrors: "CR 121.7, 704.3: the draws come after the rest of the check",
            run: |t| {
                for _ in 0..10 {
                    t.library_top(P0, "Forest");
                }
                cast(t, P0, "Stunning Reversal", "Swamp", 4, &[]);
                t.battlefield(P1, "Grizzly Bears");
                t.g.players[0].life = 2;
                t.lands(P0, "Mountain", 3);
                let quake = t.hand(P0, "Earthquake");
                t.g.turn.priority = Some(P0);
                t.cast(P0, quake).x(2).go();
                t.resolve_all();
            },
        },
        Scenario {
            name: "two_devourers_one_devours_samurai_of_the_pale_curtain",
            mirrors: "simultaneous::creatures_sacrificed_for_two_devour_abilities_leave_in_the_same_step",
            run: |t| {
                let a = t.battlefield(P0, "Samurai of the Pale Curtain");
                let b = t.battlefield(P0, "Grizzly Bears");
                let e1 = t.graveyard(P0, "Thunder-Thrash Elder");
                let e2 = t.graveyard(P0, "Thunder-Thrash Elder");
                t.answer_choose(P0, &[o(a)]);
                t.answer_choose(P0, &[o(b)]);
                enter_together(t, &[e1, e2], P0, None);
            },
        },
        Scenario {
            name: "notion_thief_devoured_and_the_draws_its_exile_causes",
            mirrors: "simultaneous::draws_that_follow_a_cost_see_the_effects_the_cost_left",
            run: |t| {
                for _ in 0..6 {
                    t.library_top(P0, "Forest");
                    t.library_top(P1, "Forest");
                }
                let thief = t.battlefield(P0, "Notion Thief");
                t.battlefield(P1, "The Darkness Crystal");
                t.battlefield(P1, "Nefarious Lich");
                t.answer_choose(P0, &[o(thief)]);
                cast(t, P0, "Thunder-Thrash Elder", "Mountain", 3, &[]);
            },
        },
        Scenario {
            name: "black_vise_enters",
            mirrors: "corpus: Black Vise",
            run: |t| {
                cast(t, P0, "Black Vise", "Island", 1, &[]);
            },
        },
        // ---- losing the game: what replaces it happens with the rest of the check ----
        Scenario {
            name: "stunning_reversal_draws_each_replaced_by_underrealm_lich",
            mirrors: "CR 121.2, 121.7; cards_draw::underrealm_lich_rulings",
            run: |t| {
                for _ in 0..3 {
                    stock(t, P0);
                }
                t.battlefield(P0, "Underrealm Lich");
                cast(t, P0, "Stunning Reversal", "Swamp", 4, &[]);
                t.g.players[0].life = 0;
                t.settle();
            },
        },
        Scenario {
            name: "stunning_reversal_and_everyone_else_losing",
            mirrors: "CR 104.2a, 704.3: the game is over before the draws",
            run: |t| {
                stock(t, P0);
                cast(t, P0, "Stunning Reversal", "Swamp", 4, &[]);
                t.g.players[0].life = 0;
                t.g.players[1].life = 0;
                t.settle();
            },
        },
        Scenario {
            name: "stunning_reversal_and_one_of_two_opponents_losing",
            mirrors: "CR 121.7, 704.3: the draws come after the other player lost",
            run: |t| {
                *t = TestGame::new(3);
                stock(t, P0);
                cast(t, P0, "Stunning Reversal", "Swamp", 4, &[]);
                t.battlefield(P1, "Razorkin Needlehead");
                t.g.players[0].life = 0;
                t.g.players[1].life = 0;
                t.settle();
                t.resolve_all();
            },
        },
        Scenario {
            name: "notion_thief_leaving_with_its_player_before_the_draws",
            mirrors: "leaving_the_game::a_losing_players_effects_dont_apply_to_what_follows_the_step",
            run: |t| losing_with_notion_thief(t, false),
        },
        Scenario {
            name: "notion_thief_that_entered_under_a_leaving_players_control",
            mirrors: "reading 24: it's exiled as that player leaves the game",
            run: |t| losing_with_notion_thief(t, true),
        },
        Scenario {
            name: "lichs_mirror_and_a_creature_dying_together",
            mirrors: "CR 614.6, 704.3: the shuffle and the death are one event",
            run: |t| {
                stock(t, P0);
                t.battlefield(P0, "Lich's Mirror");
                t.battlefield(P0, "Hill Giant");
                let bears = t.battlefield(P1, "Grizzly Bears");
                no_toughness(t, bears);
                t.g.players[0].life = 0;
                t.settle();
            },
        },
        Scenario {
            name: "lichs_mirror_shuffles_leyline_of_the_void_away",
            mirrors: "CR 614.4: the effects that exist as the check is made apply to all of it",
            run: |t| {
                stock(t, P0);
                t.battlefield(P0, "Lich's Mirror");
                t.battlefield(P0, "Leyline of the Void");
                let bears = t.battlefield(P1, "Grizzly Bears");
                no_toughness(t, bears);
                t.g.players[0].life = 0;
                t.settle();
            },
        },
        Scenario {
            name: "lichs_mirror_shuffles_its_owners_giant_cindermaw_away",
            mirrors: "reading 25: the life total is set after the draws (CR 121.7)",
            run: |t| {
                stock(t, P0);
                t.battlefield(P0, "Lich's Mirror");
                t.battlefield(P0, "Giant Cindermaw");
                t.g.players[0].life = 0;
                t.settle();
            },
        },
        Scenario {
            name: "lichs_mirror_shuffles_another_players_mirror_away",
            mirrors: "CR 614.4: the effects that exist as the check is made apply to all of it",
            run: |t| {
                stock(t, P0);
                stock(t, P1);
                t.battlefield(P0, "Lich's Mirror");
                let lent = t.battlefield(P0, "Lich's Mirror");
                give_control(t, lent, P1);
                t.g.players[0].life = 0;
                t.g.players[1].life = 0;
                t.settle();
            },
        },
        // ---- what can't be chosen as a permanent enters (CR 614.13a) ----
        Scenario {
            name: "forest_devoured_before_heart_of_yavimaya_needs_it",
            mirrors: "enter_choices: an object devoured can't be sacrificed for another entering",
            run: |t| elder_and_heart(t, 0),
        },
        Scenario {
            name: "forest_sacrificed_for_heart_of_yavimaya_before_the_devourer",
            mirrors: "enter_choices: an object sacrificed as one enters can't be devoured",
            run: |t| elder_and_heart(t, 1),
        },
        Scenario {
            name: "mox_diamond_and_a_land_entering_together",
            mirrors: "enter_choices: a card entering too can't be discarded for it",
            run: |t| {
                let mox = t.hand(P0, "Mox Diamond");
                let arbor = t.hand(P0, "Dryad Arbor");
                t.answer_yes(P0, true);
                enter_together(t, &[mox, arbor], P0, None);
            },
        },
        Scenario {
            name: "mox_diamond_a_land_entering_together_and_another_land",
            mirrors: "enter_choices: a card entering too can't be discarded for it",
            run: |t| {
                let mox = t.hand(P0, "Mox Diamond");
                let arbor = t.hand(P0, "Dryad Arbor");
                let forest = t.hand(P0, "Forest");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(forest)]);
                enter_together(t, &[mox, arbor], P0, None);
            },
        },
        // ---- a copy whose own effect replaces its entering ----
        Scenario {
            name: "sculpting_steel_as_a_mox_diamond",
            mirrors: "CR 616.1c, 614.12: the copied effect replaces the entering of the copy",
            run: |t| {
                let mox = t.battlefield(P1, "Mox Diamond");
                let forest = t.hand(P0, "Forest");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(mox)]);
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(forest)]);
                cast(t, P0, "Sculpting Steel", "Island", 3, &[]);
            },
        },
        Scenario {
            name: "vesuva_as_a_lotus_vale",
            mirrors: "CR 616.1c, 614.12: the copied effect replaces the entering of the copy",
            run: |t| {
                let vale = t.battlefield(P1, "Lotus Vale");
                let lands = t.lands(P0, "Island", 3);
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(vale)]);
                t.answer_choose(P0, &[o(lands[0]), o(lands[1])]);
                let vesuva = t.hand(P0, "Vesuva");
                t.play_land(P0, vesuva).unwrap();
                t.settle();
            },
        },
        Scenario {
            name: "two_vesuvas_entering_together_from_the_graveyard",
            mirrors: "CR 616.1c: each one's copy effect applies to its own entering, once",
            run: |t| {
                let vale = t.battlefield(P1, "Lotus Vale");
                let lands = t.lands(P0, "Island", 2);
                let a = t.graveyard(P0, "Vesuva");
                let b = t.graveyard(P0, "Vesuva");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(vale)]);
                t.answer_choose(P0, &[o(lands[0]), o(lands[1])]);
                enter_together(t, &[a, b], P0, None);
            },
        },
        // ---- entering with a permanent whose own effect puts it onto the battlefield ----
        Scenario {
            name: "vesuva_entering_with_heart_of_yavimaya",
            mirrors: "CR 614.6, 614.12: it isn't on the battlefield yet to be copied",
            run: |t| {
                let forest = t.battlefield(P0, "Forest");
                let wastes = t.battlefield(P0, "Wastes");
                let heart = t.graveyard(P0, "Heart of Yavimaya");
                let vesuva = t.graveyard(P0, "Vesuva");
                t.answer_choose(P0, &[o(forest)]);
                t.answer_choose(P0, &[o(wastes)]);
                enter_together(t, &[heart, vesuva], P0, None);
            },
        },
        Scenario {
            name: "metamorph_entering_with_mox_diamond",
            mirrors: "CR 614.6, 614.12: it isn't on the battlefield yet to be copied",
            run: |t| {
                let ring = t.battlefield(P0, "Sol Ring");
                let forest = t.hand(P0, "Forest");
                let mox = t.graveyard(P0, "Mox Diamond");
                let metamorph = t.graveyard(P0, "Phyrexian Metamorph");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(forest)]);
                t.answer_choose(P0, &[o(ring)]);
                enter_together(t, &[mox, metamorph], P0, None);
            },
        },
        Scenario {
            name: "echoing_deeps_entering_with_mox_diamond",
            mirrors: "simultaneous-entries-ordered-by-controller: the land card just discarded",
            run: |t| {
                let wastes = t.graveyard(P0, "Wastes");
                let forest = t.hand(P0, "Forest");
                let mox = t.graveyard(P0, "Mox Diamond");
                let deeps = t.graveyard(P0, "Echoing Deeps");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[o(forest)]);
                t.answer_choose(P0, &[o(wastes)]);
                enter_together(t, &[mox, deeps], P0, None);
            },
        },
        Scenario {
            name: "blackcleave_cliffs_entering_with_heart_of_yavimaya",
            mirrors: "reading 12: what an effect looks at is the game after the payment",
            run: |t| {
                t.battlefield(P0, "Forest");
                t.lands(P0, "Wastes", 2);
                let heart = t.graveyard(P0, "Heart of Yavimaya");
                let cliffs = t.graveyard(P0, "Blackcleave Cliffs");
                enter_together(t, &[heart, cliffs], P0, None);
            },
        },
        Scenario {
            name: "heart_of_yavimaya_and_a_devourer_each_with_its_own_sacrifice",
            mirrors: "reading 3: permanents entering at the same time pay at the same time",
            run: |t| {
                let forest = t.battlefield(P0, "Forest");
                let bears = t.battlefield(P0, "Grizzly Bears");
                let elder = t.graveyard(P0, "Thunder-Thrash Elder");
                let heart = t.graveyard(P0, "Heart of Yavimaya");
                pick(t, P0, 1);
                t.answer_choose(P0, &[o(forest)]);
                t.answer_choose(P0, &[o(bears)]);
                enter_together(t, &[elder, heart], P0, None);
            },
        },
        Scenario {
            name: "perennation_returning_mox_diamond",
            mirrors: "replaced-entry-is-the-entry-as-modified: counters",
            run: perennation_on_mox_diamond,
        },
        // An opponent's Kismet, or Doubling Season, applied before its own effect, then after.
        Scenario {
            name: "kismet_before_lotus_vales_own_effect",
            mirrors: "settled-entry-survives-its-own-instead",
            run: |t| lotus_vale_against_kismet(t, 0),
        },
        Scenario {
            name: "kismet_after_lotus_vales_own_effect",
            mirrors: "settled-entry-survives-its-own-instead",
            run: |t| lotus_vale_against_kismet(t, 1),
        },
        Scenario {
            name: "doubling_season_before_mox_diamonds_own_effect",
            mirrors: "settled-entry-survives-its-own-instead: counters",
            run: |t| doubled_mox_diamond(t, 1),
        },
        Scenario {
            name: "doubling_season_after_mox_diamonds_own_effect",
            mirrors: "settled-entry-survives-its-own-instead: counters",
            run: |t| doubled_mox_diamond(t, 0),
        },
        Scenario {
            name: "splendid_reclamation_against_land_equilibrium",
            mirrors: "Land Equilibrium: the land enters as the instruction has it, tapped",
            run: |t| {
                t.battlefield(P1, "Land Equilibrium");
                t.lands(P0, "Forest", 4);
                t.graveyard(P0, "Plains");
                let spell = t.hand(P0, "Splendid Reclamation");
                t.cast(P0, spell).go();
                t.resolve_all();
            },
        },
        // ---- how often a prevention effect's additional effect happens for damage dealt at the
        // same time (CR 615.5; the reference's reading 26) ----
        Scenario {
            name: "awe_strike_on_a_blocked_trampler",
            mirrors: "reading 26: one instance of a source's damage (615.8), one life gain",
            run: |t| {
                t.battlefield(P1, "Leyline of Hope");
                let bears = t.battlefield(P1, "Grizzly Bears");
                let maw = t.battlefield(P0, "Colossal Dreadmaw");
                cast(t, P1, "Awe Strike", "Plains", 1, &[o(maw)]);
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&[(maw, pl(P1))], &[(bears, maw)]);
            },
        },
        Scenario {
            name: "awe_strike_on_heartless_hidetsugu",
            mirrors: "reading 26: one source's damage to each player, one life gain",
            run: |t| {
                t.battlefield(P1, "Leyline of Hope");
                let h = t.battlefield(P0, "Heartless Hidetsugu");
                cast(t, P1, "Awe Strike", "Plains", 1, &[o(h)]);
                t.activate(P0, h, 0, &[]).unwrap();
                t.resolve_all();
            },
        },
        Scenario {
            name: "chant_of_vitu_ghazi_over_a_combat",
            mirrors: "reading 26: a \"this turn\" effect over several sources and recipients",
            run: |t| {
                t.battlefield(P1, "Leyline of Hope");
                let giant = t.battlefield(P1, "Hill Giant");
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Colossal Dreadmaw");
                cast(t, P1, "Chant of Vitu-Ghazi", "Plains", 8, &[]);
                t.set_step(P0, Step::BeginningOfCombat);
                t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(giant, a)]);
            },
        },
        Scenario {
            name: "nine_lives_and_unpreventable_damage_from_two_attackers",
            mirrors: "reading 26: \"if a source would deal damage\", once for each source",
            run: |t| {
                t.battlefield(P0, "Leyline of Punishment");
                t.battlefield(P1, "Nine Lives");
                let a = t.battlefield(P0, "Hill Giant");
                let b = t.battlefield(P0, "Grizzly Bears");
                t.attack(&[(a, pl(P1)), (b, pl(P1))], &[]);
            },
        },
        Scenario {
            name: "undergrowth_champion_and_unpreventable_damage_from_two_blockers",
            mirrors: "reading 26: damage that can't be prevented (615.12), from two sources",
            run: |t| unpreventable_from_two_blockers(t, "Undergrowth Champion"),
        },
        Scenario {
            name: "phantom_tiger_and_unpreventable_damage_from_two_blockers",
            mirrors: "reading 26: damage that can't be prevented (615.12), from two sources",
            run: |t| unpreventable_from_two_blockers(t, "Phantom Tiger"),
        },
        Scenario {
            name: "unbreathing_horde_and_unpreventable_damage_from_two_blockers",
            mirrors: "reading 26: damage that can't be prevented (615.12), from two sources",
            run: |t| unpreventable_from_two_blockers(t, "Unbreathing Horde"),
        },
        Scenario {
            name: "a_shield_counter_and_unpreventable_damage_from_two_blockers",
            mirrors: "reading 26, CR 122.1c: damage that can't be prevented, from two sources",
            run: |t| {
                t.battlefield(P1, "Leyline of Punishment");
                let maw = t.battlefield(P0, "Colossal Dreadmaw");
                put(t, maw, "shield", 3);
                let a = t.battlefield(P1, "Grizzly Bears");
                let b = t.battlefield(P1, "Memnite");
                t.attack(&[(maw, pl(P1))], &[(a, maw), (b, maw)]);
            },
        },
        // ---- counters several players put at once ----
        Scenario {
            name: "doom_counters_of_two_players_and_winding_constrictor",
            mirrors: "reading 6: one counter more in all, in the part the affected player chooses",
            run: |t| {
                t.battlefield(P0, "Winding Constrictor");
                both_players_doom_a_relic(t, &[], P1);
            },
        },
        Scenario {
            name: "doom_counters_of_two_players_and_doubling_season",
            mirrors: "reading 6: twice each player's counters",
            run: |t| {
                t.battlefield(P0, "Doubling Season");
                both_players_doom_a_relic(t, &[], P1);
            },
        },
        Scenario {
            name: "doom_counters_of_two_players_and_solemnity",
            mirrors: "reading 6: a \"can't\" effect stops them all",
            run: |t| {
                t.battlefield(P0, "Solemnity");
                t.battlefield(P0, "Winding Constrictor");
                both_players_doom_a_relic(t, &[], P1);
            },
        },
        Scenario {
            name: "doom_counters_of_two_players_winding_constrictor_then_vorinclex",
            mirrors: "reading 6: an effect that asks who puts the counters, after a fixed change",
            run: |t| {
                t.battlefield(P0, "Winding Constrictor");
                t.battlefield(P1, "Vorinclex, Monstrous Raider");
                both_players_doom_a_relic(t, &[0], P1);
            },
        },
        Scenario {
            name: "doom_counters_of_two_players_vorinclex_then_winding_constrictor",
            mirrors: "reading 6: an effect that asks who puts the counters, before a fixed change",
            run: |t| {
                t.battlefield(P0, "Winding Constrictor");
                t.battlefield(P1, "Vorinclex, Monstrous Raider");
                both_players_doom_a_relic(t, &[1, 1], P1);
            },
        },
        Scenario {
            name: "infect_damage_of_two_opponents_and_vizier_of_remedies",
            mirrors: "reading 6: one counter fewer in all",
            run: |t| infect_damage_of_two_opponents(t, &[(P0, "Vizier of Remedies")], &[]),
        },
        Scenario {
            name: "infect_damage_of_two_opponents_and_two_viziers_of_remedies",
            mirrors: "reading 6: two counters fewer in all",
            run: |t| {
                infect_damage_of_two_opponents(t, &[(P0, "Vizier of Remedies"); 2], &[]);
            },
        },
        Scenario {
            name: "infect_damage_of_two_opponents_and_vorinclex",
            mirrors: "reading 6: half of each opponent's counters",
            run: |t| {
                let vorinclex = [(P0, "Vorinclex, Monstrous Raider")];
                infect_damage_of_two_opponents(t, &vorinclex, &[]);
            },
        },
        Scenario {
            name: "infect_damage_of_two_opponents_innkeepers_talent_and_doubling_season",
            mirrors: "readings 5 and 6: only the part an effect has changed is an effect's",
            run: |t| {
                let with = [(P1, "Innkeeper's Talent"), (P0, "Doubling Season")];
                infect_damage_of_two_opponents(t, &with, &[]);
            },
        },
        Scenario {
            name: "infect_damage_of_two_opponents_doubling_season_between_vorinclexs_effects",
            mirrors: "readings 5 and 6: one part is an effect's, the other not yet",
            run: |t| {
                let with = [
                    (P0, "Doubling Season"),
                    (P1, "Vorinclex, Monstrous Raider"),
                ];
                infect_damage_of_two_opponents(t, &with, &[0, 0]);
            },
        },
        Scenario {
            name: "infect_blockers_of_two_teammates_and_vizier_of_remedies",
            mirrors: "reading 6: combat damage of creatures two players control (CR 805.10)",
            run: |t| {
                let blockers = [(P2, "Blight Mamba"), (P3, "Septic Rats")];
                let vizier = [(P0, "Vizier of Remedies")];
                team_combat(t, &vizier, &[(P0, "Craw Wurm")], &blockers, P3);
            },
        },
        Scenario {
            name: "infect_attackers_of_two_teammates_and_winding_constrictor",
            mirrors: "reading 6: poison counters two players give a player at once",
            run: |t| {
                let attackers = [(P0, "Blight Mamba"), (P1, "Septic Rats")];
                team_combat(t, &[(P2, "Winding Constrictor")], &attackers, &[], P1);
            },
        },
        Scenario {
            name: "infect_blockers_of_two_teammates_winding_constrictor_and_doubling_season",
            mirrors: "readings 5 and 6: each part of an event an effect has changed is doubled",
            run: |t| {
                let blockers = [(P2, "Blight Mamba"), (P3, "Septic Rats")];
                let with = [(P0, "Winding Constrictor"), (P0, "Doubling Season")];
                team_combat(t, &with, &[(P0, "Craw Wurm")], &blockers, P3);
            },
        },
        Scenario {
            name: "infect_and_toxic_attackers_and_winding_constrictor",
            mirrors: "reading 6: the poison counters of infect and toxic (CR 120.3g) are one event",
            run: |t| {
                t.battlefield(P1, "Winding Constrictor");
                let mamba = t.battlefield(P0, "Blight Mamba");
                let chorus = t.battlefield(P0, "Crawling Chorus");
                t.attack(&[(mamba, pl(P1)), (chorus, pl(P1))], &[]);
            },
        },
        Scenario {
            name: "circle_of_solace_and_a_creature_of_every_type",
            mirrors: "(a source of the chosen type because it's every creature type)",
            run: |t| {
                t.battlefield(P0, "Maskwood Nexus");
                let bear = t.battlefield(P0, "Grizzly Bears");
                let goblin = subtype_lists().creature.iter().position(|c| c == "Goblin");
                t.answer(P1, DecisionKind::Option, Answer::Index(goblin.unwrap_or(0)));
                let circle = t.enter(P1, "Circle of Solace");
                t.lands(P1, "Plains", 2);
                let _ = t.activate(P1, circle, 0, &[]);
                t.resolve();
                t.attack(&[(bear, pl(P1))], &[]);
            },
        },
        Scenario {
            name: "undergrowth_champion_blocked_by_excruciator_and_another",
            mirrors: "reading 26: damage that can be prevented and damage that can't at once",
            run: |t| {
                let champion = t.battlefield(P0, "Undergrowth Champion");
                put(t, champion, "+1/+1", 9);
                let a = t.battlefield(P1, "Excruciator");
                let b = t.battlefield(P1, "Memnite");
                t.attack(&[(champion, pl(P1))], &[(a, champion), (b, champion)]);
            },
        },
        Scenario {
            name: "two_force_bubbles_and_two_attackers",
            mirrors: "reading 32: one choice for all the combat damage",
            run: |t| {
                attacked_with(t, &[("Force Bubble", false), ("Force Bubble", false)], &["Grizzly Bears", "Memnite"], None, &[1]);
            },
        },
        Scenario {
            name: "two_pariahs_and_three_attackers",
            mirrors: "reading 32: all the combat damage to one creature",
            run: |t| {
                attacked_with(t, &[("Pariah", true), ("Pariah", true)], &["Grizzly Bears", "Memnite", "Child of Night"], None, &[1]);
            },
        },
        Scenario {
            name: "phytohydra_and_hardened_scales_and_two_blockers",
            mirrors: "reading 32: \"that many\" is the total",
            run: |t| {
                t.battlefield(P0, "Hardened Scales");
                let hydra = t.battlefield(P0, "Phytohydra");
                let a = t.battlefield(P1, "Hill Giant");
                let b = t.battlefield(P1, "Grizzly Bears");
                t.attack(&[(hydra, pl(P1))], &[(a, hydra), (b, hydra)]);
            },
        },
        Scenario {
            name: "pariah_then_force_bubble",
            mirrors: "reading 32: a redirection leaves nothing to the other effect",
            run: |t| {
                attacked_with(t, &[("Pariah", true), ("Force Bubble", false)], &["Grizzly Bears", "Memnite"], None, &[0]);
            },
        },
        Scenario {
            name: "force_bubble_then_pariah",
            mirrors: "reading 32: the other order",
            run: |t| {
                attacked_with(t, &[("Pariah", true), ("Force Bubble", false)], &["Grizzly Bears", "Memnite"], None, &[1]);
            },
        },
        Scenario {
            name: "two_palisade_giants_and_a_blocked_trampler",
            mirrors: "reading 32: damage to a player and their permanents",
            run: |t| {
                attacked_with(t, &[("Palisade Giant", false), ("Palisade Giant", false)], &["Colossal Dreadmaw", "Memnite"], Some("Grizzly Bears"), &[0]);
            },
        },
        Scenario {
            name: "two_palisade_giants_the_other_first",
            mirrors: "reading 32: damage to a player and their permanents",
            run: |t| {
                attacked_with(t, &[("Palisade Giant", false), ("Palisade Giant", false)], &["Colossal Dreadmaw", "Memnite"], Some("Grizzly Bears"), &[1]);
            },
        },
        Scenario {
            name: "nine_lives_then_force_bubble",
            mirrors: "reading 32: a source's damage by itself, then the rest",
            run: |t| {
                let with = [("Nine Lives", false), ("Force Bubble", false)];
                attacked_with(t, &with, &["Grizzly Bears", "Memnite"], None, &[0, 1]);
            },
        },
        Scenario {
            name: "nine_lives_for_each_and_force_bubble",
            mirrors: "reading 32: a counter for each source's damage",
            run: |t| {
                let with = [("Nine Lives", false), ("Force Bubble", false)];
                attacked_with(t, &with, &["Grizzly Bears", "Memnite"], None, &[0, 0]);
            },
        },
        Scenario {
            name: "nine_lives_after_force_bubble",
            mirrors: "reading 32: all of it at once, though Nine Lives applies too",
            run: |t| {
                let with = [("Nine Lives", false), ("Force Bubble", false)];
                attacked_with(t, &with, &["Grizzly Bears", "Memnite"], None, &[1]);
            },
        },
        Scenario {
            name: "phytohydra_before_the_pariah_on_it",
            mirrors: "reading 32: a redirection onto damage already there",
            run: |t| {
                t.battlefield(P0, "Hardened Scales");
                let hydra = t.battlefield(P0, "Phytohydra");
                let pariah = t.battlefield(P0, "Pariah");
                t.g.attach(pariah, o(hydra));
                t.set_step(P1, Step::BeginningOfCombat);
                let giant = t.battlefield(P1, "Hill Giant");
                let bears = t.battlefield(P1, "Grizzly Bears");
                t.answer(P0, DecisionKind::Replacement, Answer::Index(0));
                t.attack(&[(giant, pl(P0)), (bears, pl(P0))], &[(hydra, giant)]);
            },
        },
        Scenario {
            name: "force_bubble_before_what_two_redirections_bring",
            mirrors: "reading 32: damage that comes to the player after a second redirection",
            run: |t| {
                t.battlefield(P0, "Force Bubble");
                let memnite = t.battlefield(P0, "Memnite");
                let pariah = t.battlefield(P1, "Pariah");
                assert!(t.g.attach(pariah, o(memnite)));
                let giant = t.battlefield(P1, "Hill Giant");
                t.answer_choose(P0, &[o(giant)]);
                cast(t, P0, "Harm's Way", "Plains", 1, &[pl(P0)]);
                pick(t, P0, 0);
                t.g.deal_damage_batch(vec![(giant, pl(P0), 1), (giant, pl(P1), 2)], false);
            },
        },
        Scenario {
            name: "treacherous_link_before_protector_of_the_crown",
            mirrors: "reading 32: a redirection of what another has dealt to the player too",
            run: |t| link_and_protector(t, 1),
        },
        Scenario {
            name: "protector_of_the_crown_before_treacherous_link",
            mirrors: "reading 32: a redirection used before another brings the player more damage",
            run: |t| link_and_protector(t, 0),
        },
        Scenario {
            name: "crumbling_sanctuary_before_treacherous_link_then_empyrial_archangel",
            mirrors: "reading 32: of two effects, one used before a redirection brings more damage",
            run: |t| {
                t.battlefield(P0, "Crumbling Sanctuary");
                let archangel = t.battlefield(P0, "Empyrial Archangel");
                let memnite = t.battlefield(P0, "Memnite");
                let link = t.battlefield(P0, "Treacherous Link");
                assert!(t.g.attach(link, o(memnite)));
                let giant = t.battlefield(P1, "Hill Giant");
                t.settle();
                // The Sanctuary's effect for the damage to P0. For what the Link brings then only
                // the Archangel's is left.
                pick(t, P0, 0);
                let library = t.library_size(P0);
                t.g.deal_damage_batch(vec![(giant, pl(P0), 1), (giant, o(memnite), 3)], false);
                assert_eq!(t.library_size(P0), library - 1);
                assert_eq!(t.obj_now(archangel).damage, 3);
            },
        },
        Scenario {
            name: "pariah_on_a_phytohydra_that_is_dealt_damage_too",
            mirrors: "reading 32: a redirection onto damage already there",
            run: |t| {
                t.battlefield(P0, "Hardened Scales");
                let hydra = t.battlefield(P0, "Phytohydra");
                let pariah = t.battlefield(P0, "Pariah");
                t.g.attach(pariah, o(hydra));
                t.set_step(P1, Step::BeginningOfCombat);
                let giant = t.battlefield(P1, "Hill Giant");
                let bears = t.battlefield(P1, "Grizzly Bears");
                t.answer(P0, DecisionKind::Replacement, Answer::Index(1));
                t.attack(&[(giant, pl(P0)), (bears, pl(P0))], &[(hydra, giant)]);
            },
        },
        Scenario {
            name: "energy_field_and_force_bubble",
            mirrors: "reading 32: prevention of all, once",
            run: |t| {
                attacked_with(t, &[("Energy Field", false), ("Force Bubble", false)], &["Grizzly Bears", "Memnite"], None, &[1]);
            },
        },
        Scenario {
            name: "nine_lives_and_two_attackers",
            mirrors: "reading 32: each source",
            run: |t| {
                attacked_with(t, &[("Nine Lives", false)], &["Grizzly Bears", "Memnite"], None, &[]);
            },
        },
        Scenario {
            name: "vigor_and_palisade_giant_for_two_blocked_attackers",
            mirrors: "reading 32: \"another creature you control\" is each creature's damage",
            run: |t| two_of_vigors_creatures_dealt_damage(t, &[0, 1]),
        },
        Scenario {
            name: "palisade_giant_and_vigor_for_two_blocked_attackers",
            mirrors: "reading 32: the other order",
            run: |t| two_of_vigors_creatures_dealt_damage(t, &[1, 0]),
        },
        Scenario {
            name: "chant_of_vitu_ghazi_and_force_bubble",
            mirrors: "reading 32: a spell's prevention of all damage by creatures, once",
            run: |t| {
                cast(t, P0, "Chant of Vitu-Ghazi", "Plains", 8, &[]);
                attacked_with(t, &[("Force Bubble", false)], &["Grizzly Bears", "Memnite"], None, &[1]);
            },
        },
        Scenario {
            name: "chant_of_vitu_ghazi_before_the_pariah_on_vigors_creature",
            mirrors: "reading 32: the choice for all the damage to a player, asked about each source's there",
            run: |t| {
                let [vigor, giant, pariah] =
                    ["Vigor", "Hill Giant", "Pariah"].map(|c| t.battlefield(P0, c));
                assert!(t.g.attach(pariah, o(giant)));
                let [a, b] = ["Grizzly Bears", "Memnite"].map(|c| t.battlefield(P1, c));
                cast(t, P0, "Chant of Vitu-Ghazi", "Plains", 8, &[]);
                pick(t, P0, 1);
                t.g.deal_damage_batch(vec![(a, o(vigor), 1), (a, pl(P0), 1), (b, pl(P0), 1)], false);
            },
        },
        Scenario {
            name: "blessed_sanctuary_before_a_shield_counter",
            mirrors: "reading 32: the choice for all the damage to a creature, asked about each source's there",
            run: |t| {
                let memnite = t.battlefield(P1, "Memnite");
                put(t, memnite, "shield", 1);
                t.battlefield(P1, "Blessed Sanctuary");
                let [a, b] = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P0, c));
                cast(t, P0, "Chant of Vitu-Ghazi", "Plains", 8, &[]);
                pick(t, P1, 0);
                pick(t, P1, 0);
                let damage = vec![(a, pl(P0), 4), (b, pl(P1), 3), (b, o(memnite), 4), (a, o(memnite), 2)];
                t.g.deal_damage_batch(damage, false);
                assert_eq!(t.counters(memnite, "shield"), 1);
            },
        },
        Scenario {
            name: "shield_counter_before_what_warrior_en_kor_has_dealt_there",
            mirrors: "reading 32: a counter removed for the damage that was there before more came",
            run: |t| {
                t.battlefield(P0, "Inner Sanctum");
                let [bears, warrior] =
                    ["Grizzly Bears", "Warrior en-Kor"].map(|c| t.battlefield(P0, c));
                put(t, bears, "shield", 1);
                t.activate(P0, warrior, 0, &[o(bears)]).expect("it's activated");
                t.resolve();
                let [a, b] = ["Hill Giant", "Goblin Piker"].map(|c| t.battlefield(P1, c));
                // The Warrior's effect, not the Sanctum's, for the Giant's damage; the counter's for
                // the Piker's before the rest comes; then the Sanctum's for that.
                for i in [1, 0, 0] {
                    pick(t, P0, i);
                }
                t.g.deal_damage_batch(vec![(a, o(warrior), 4), (b, o(bears), 2)], false);
                assert_eq!(t.counters(bears, "shield"), 0);
            },
        },
        Scenario {
            name: "marauders_then_pariah_then_chant_of_vitu_ghazi",
            mirrors: "CR 614.5: what was doubled before it was redirected isn't doubled again",
            run: |t| {
                t.battlefield(P1, "Angrath's Marauders");
                let [elf, memnite] = ["Glistener Elf", "Memnite"].map(|c| t.battlefield(P1, c));
                let pariah = t.battlefield(P1, "Pariah");
                assert!(t.g.attach(pariah, o(elf)));
                cast(t, P1, "Chant of Vitu-Ghazi", "Plains", 8, &[]);
                // The Marauders' effect, then Pariah's, for the damage to P1. What the Elf is dealt
                // itself waits for Pariah's; the Chant's comes before the Marauders' there.
                for i in [0, 0, 1, 1] {
                    pick(t, P1, i);
                }
                t.g.deal_damage_batch(vec![(memnite, pl(P1), 1), (memnite, o(elf), 3)], false);
                assert_eq!(t.g.players[1].life, 20 + 2 + 3);
            },
        },
        Scenario {
            name: "palisade_giant_then_torbran_for_a_blocked_trampler",
            mirrors: "reading 32: one source's damage redirected from two recipients to one",
            run: |t| {
                t.battlefield(P1, "Torbran, Thane of Red Fell");
                attacked_with(t, &[("Palisade Giant", false)], &["Charging Monstrosaur"], Some("Memnite"), &[1, 1]);
            },
        },
        Scenario {
            name: "torbran_then_palisade_giant_for_a_blocked_trampler",
            mirrors: "reading 32: the other order",
            run: |t| {
                t.battlefield(P1, "Torbran, Thane of Red Fell");
                attacked_with(t, &[("Palisade Giant", false)], &["Charging Monstrosaur"], Some("Memnite"), &[0, 0]);
            },
        },
        Scenario {
            name: "torbran_for_a_blockers_damage_then_palisade_giant",
            mirrors: "CR 614.5: an effect applied to one part of what's redirected to one creature",
            run: |t| {
                t.battlefield(P1, "Torbran, Thane of Red Fell");
                attacked_with(t, &[("Palisade Giant", false)], &["Charging Monstrosaur"], Some("Memnite"), &[0, 1]);
            },
        },
        Scenario {
            name: "circle_of_solace_and_a_creature_of_every_type",
            mirrors: "Maskwood Nexus makes Grizzly Bears a Goblin, too",
            run: |t| {
                t.battlefield(P1, "Maskwood Nexus");
                let bears = t.battlefield(P1, "Grizzly Bears");
                let types = &mtg_engine::types::subtype_lists().creature;
                let goblin = types.iter().position(|x| x == "Goblin").unwrap_or(0);
                t.answer(P0, DecisionKind::Option, Answer::Index(goblin));
                let circle = t.enter(P0, "Circle of Solace");
                t.lands(P0, "Plains", 2);
                t.activate(P0, circle, 0, &[]).expect("it's activated");
                t.resolve_all();
                t.g.deal_damage_batch(vec![(bears, pl(P0), 2)], false);
            },
        },
        Scenario {
            name: "arc_lightning_with_palisade_giant_then_torbran",
            mirrors: "reading 32: one source's damage redirected to what it deals damage itself",
            // (What P0 is dealt is asked about first, then what the Giant is dealt itself.)
            run: |t| arc_lightning_with_palisade_giant(t, &[0, 1]),
        },
        Scenario {
            name: "arc_lightning_with_torbran_then_palisade_giant",
            mirrors: "reading 32: the other order",
            run: |t| arc_lightning_with_palisade_giant(t, &[0, 0]),
        },
        Scenario {
            name: "two_sources_damage_with_palisade_giant_then_torbran",
            mirrors: "reading 32: a redirection that comes first for one source's damage",
            run: |t| {
                let giant = t.battlefield(P0, "Palisade Giant");
                t.battlefield(P1, "Torbran, Thane of Red Fell");
                let [a, b] = ["Goblin Piker", "Hill Giant"].map(|c| t.battlefield(P1, c));
                // Of the Hill Giant's damage to P0, of the Piker's, and of what it deals the Giant.
                for i in [1, 0, 1] {
                    pick(t, P0, i);
                }
                let events = vec![(a, o(giant), 1), (b, pl(P0), 2), (a, pl(P0), 2)];
                t.g.deal_damage_batch(events, false);
            },
        },
        Scenario {
            name: "mending_hands_and_phytohydra_for_three_blockers",
            mirrors: "CR 615.7: a shield is for all the damage, and what it leaves is one event",
            run: |t| damage_to_a_shielded_phytohydra(t, &[2, 1, 0], 1),
        },
        Scenario {
            name: "phytohydra_and_mending_hands_for_three_blockers",
            mirrors: "CR 615.7: the other order",
            run: |t| damage_to_a_shielded_phytohydra(t, &[2, 1, 0], 0),
        },
        Scenario {
            name: "pariahs_creature_dealt_damage_by_the_same_source_then_doubled",
            mirrors: "reading 32: redirected damage with what its source deals there, doubled once",
            run: |t| pariah_with_marauders(t, &[4]),
        },
        Scenario {
            name: "pariahs_creature_dealt_damage_twice_by_the_same_source_then_doubled",
            mirrors: "reading 32: the same, of damage given as two events",
            run: |t| pariah_with_marauders(t, &[1, 3]),
        },
        Scenario {
            name: "mending_hands_on_palisade_giant_for_three_attackers",
            mirrors: "CR 615.7: which of the damage redirected to a creature a shield prevents",
            run: |t| {
                let giant = t.battlefield(P0, "Palisade Giant");
                cast(t, P0, "Mending Hands", "Plains", 1, &[o(giant)]);
                t.answer(P0, DecisionKind::Order, Answer::Indices(vec![2, 1, 0]));
                attacked_with(t, &[], &["Memnite", "Grizzly Bears", "Trained Armodon"], None, &[]);
            },
        },
        Scenario {
            name: "mending_hands_then_pariah_for_what_phytohydras_effect_waits_for",
            mirrors: "CR 616.1: another effect before the redirection that other damage waits for",
            run: |t| pariahs_phytohydra_and_a_shielded_player(t, [1, 1]),
        },
        Scenario {
            name: "pariah_then_mending_hands_for_what_phytohydras_effect_waits_for",
            mirrors: "CR 616.1: the other order",
            run: |t| pariahs_phytohydra_and_a_shielded_player(t, [1, 0]),
        },
        Scenario {
            name: "mending_hands_waits_for_what_an_adamantoise_would_be_dealt",
            mirrors: "CR 615.7: a shield beside two redirections, for all of a creature's damage",
            run: |t| shielded_palisade_giant_and_adamantoise(t, &[2, 1]),
        },
        Scenario {
            name: "mending_hands_before_what_an_adamantoise_would_be_dealt",
            mirrors: "CR 615.7: the same for what the creature is dealt itself first",
            run: |t| shielded_palisade_giant_and_adamantoise(t, &[1, 1]),
        },
        Scenario {
            name: "a_shield_counter_on_palisade_giant_beside_effects_on_amounts",
            mirrors: "CR 122.1c: all the damage to a permanent, redirected there or not",
            run: |t| {
                let giant = t.battlefield(P0, "Palisade Giant");
                put(t, giant, "shield", 2);
                t.battlefield(P1, "Divine Presence");
                let [a, b] = ["Goblin Piker", "Hill Giant"].map(|c| t.battlefield(P1, c));
                t.g.deal_damage_batch(vec![(a, o(giant), 3), (b, pl(P0), 3)], false);
            },
        },
        Scenario {
            name: "adventure_exiled_by_one_of_two_opponents_effects",
            mirrors: "616.1e: an effect the spell's controller chose before the move",
            run: |t| {
                t.battlefield(P1, "Leyline of the Void");
                t.battlefield(P1, "Dauthi Voidwalker");
                t.lands(P0, "Mountain", 2);
                let giant = t.hand(P0, "Bonecrusher Giant // Stomp");
                // (Among the Adventure's own effect, which comes first, and theirs.)
                t.answer(P0, DecisionKind::Replacement, Answer::Index(2));
                let half = CastMethod::Half(1);
                let stomp = t.cast(P0, giant).method(half).target(P1).go();
                t.resolve();
                assert_eq!(t.counters(stomp, "void"), 1);
            },
        },
        Scenario {
            name: "vigor_and_argothian_treefolk_for_the_second_blockers_damage",
            mirrors: "reading 32: an effect on some of the damage to a creature, not on the first event",
            run: |t| damage_to_a_treefolk_beside_vigor(t, &["Grizzly Bears", "Memnite"], 1),
        },
        Scenario {
            name: "vigor_and_argothian_treefolk_for_the_first_blockers_damage",
            mirrors: "reading 32: an effect on some of the damage to a creature, on the first event",
            run: |t| damage_to_a_treefolk_beside_vigor(t, &["Memnite", "Grizzly Bears"], 1),
        },
        Scenario {
            name: "earthquake_with_effects_on_each_recipients_damage",
            mirrors: "reading 32: effects on different recipients' damage",
            run: |t| {
                t.battlefield(P0, "Force Bubble");
                t.battlefield(P0, "Phytohydra");
                let memnite = t.battlefield(P0, "Memnite");
                put(t, memnite, "shield", 1);
                t.lands(P1, "Mountain", 4);
                t.set_step(P1, Step::PrecombatMain);
                let quake = t.hand(P1, "Earthquake");
                t.cast(P1, quake).x(3).go();
                t.resolve_all();
            },
        },
        Scenario {
            name: "three_en_kor_shields_and_three_blockers",
            mirrors: "CR 614.9: which of several sources' damage a \"next 1 damage\" effect redirects",
            run: |t| en_kor_shields_against_blockers(t, 3, &[1, 2, 0]),
        },
        Scenario {
            name: "six_en_kor_shields_and_three_blockers",
            mirrors: "CR 614.9: the same with some left",
            run: |t| en_kor_shields_against_blockers(t, 6, &[2, 0, 1]),
        },
        Scenario {
            name: "fetch_land_paid_for_under_bloodletter",
            mirrors: "reading 33: life paid is life lost",
            run: |t| {
                t.battlefield(P1, "Bloodletter of Aclazotz");
                let land = t.battlefield(P0, "Misty Rainforest");
                t.set_step(P1, Step::PrecombatMain);
                t.activate(P0, land, 0, &[]).expect("it's activated");
            },
        },
        Scenario {
            name: "breeding_pool_paid_for_under_bloodletter",
            mirrors: "reading 33: life paid as a land enters",
            run: |t| breeding_pool_paid_for_under(t, &[(P1, "Bloodletter of Aclazotz")]),
        },
        Scenario {
            name: "breeding_pool_paid_for_with_ashiok_under_bloodletter",
            mirrors: "reading 33: an effect on paying life applies before those on losing it",
            run: |t| {
                stock(t, P0);
                let with = [(P0, "Ashiok, Wicked Manipulator"), (P1, "Bloodletter of Aclazotz")];
                breeding_pool_paid_for_under(t, &with);
            },
        },
        Scenario {
            name: "pir_and_doubling_season_with_a_plus_two",
            mirrors: "reading 5: (2 + 1) x 2 = 6, with nothing to choose",
            run: |t| chandras_plus_two(t, &["Pir, Imaginative Rascal", "Doubling Season"], &[], 6),
        },
        Scenario {
            name: "pir_vorinclex_and_doubling_season_with_a_plus_two",
            mirrors: "reading 5: ((2 + 1) x 2) x 2 = 12, the first choice between Pir and Vorinclex only",
            run: |t| chandras_plus_two(t, &["Pir, Imaginative Rascal", "Vorinclex, Monstrous Raider", "Doubling Season"], &[0, 1], 12),
        },
        Scenario {
            name: "vorinclex_pir_and_doubling_season_with_a_plus_two",
            mirrors: "reading 5: (2 x 2) x 2 + 1 = 9, Pir last",
            run: |t| chandras_plus_two(t, &["Pir, Imaginative Rascal", "Vorinclex, Monstrous Raider", "Doubling Season"], &[1, 1], 9),
        },
        Scenario {
            name: "pir_and_a_sagas_next_chapter",
            mirrors: "reading 5: a lore counter put by a turn-based action (715.3c)",
            run: |t| next_chapter(t, &["Pir, Imaginative Rascal"], 2),
        },
        Scenario {
            name: "pir_and_doubling_season_with_a_sagas_next_chapter",
            mirrors: "reading 5: the same, then an effect's",
            run: |t| next_chapter(t, &["Pir, Imaginative Rascal", "Doubling Season"], 4),
        },
        Scenario {
            name: "enduring_angel_and_life_gained_in_the_same_event",
            mirrors: "life_reduced: at 5 life, 7 lost and 2 gained (reading 25)",
            run: |t| enduring_angel_damaged(t, false, None, 5, Some(3)),
        },
        Scenario {
            name: "enduring_angel_not_needed_for_life_gained_in_the_same_event",
            mirrors: "life_reduced: at 5 life, 7 lost and 4 gained leave 2 (CR 120.4c, 120.4d)",
            run: |t| enduring_angel_damaged(t, false, Some((P0, "Boon Reflection")), 5, Some(2)),
        },
        Scenario {
            name: "enduring_angel_not_needed_at_one_life",
            mirrors: "life_reduced: at 6 life, 7 lost and 2 gained leave 1, which isn't 0 or less",
            run: |t| enduring_angel_damaged(t, false, None, 6, Some(1)),
        },
        Scenario {
            name: "enduring_angel_with_tainted_remedy_and_lifelink",
            mirrors: "life_reduced: the Remedy applied to one of the losses (614.5)",
            run: |t| enduring_angel_damaged(t, false, Some((P1, "Tainted Remedy")), 5, Some(3)),
        },
        Scenario {
            name: "enduring_angel_with_tainted_remedy",
            mirrors: "life_reduced: what the life total becoming 3 is, a gain, replaced (119.5)",
            run: |t| {
                t.battlefield(P0, ANGEL);
                t.battlefield(P1, "Tainted Remedy");
                t.g.players[0].life = 2;
                let giant = t.battlefield(P1, "Hill Giant");
                t.g.deal_damage(giant, pl(P0), 3, true);
                assert_eq!(t.life(P0), 1);
            },
        },
        Scenario {
            name: "a_clone_of_enduring_angel_cant_transform",
            mirrors: "life_reduced: a single-faced copy (ruling of 2021-09-24)",
            run: |t| enduring_angel_damaged(t, true, None, 5, None),
        },
        Scenario {
            name: "mindskinner_with_sources_damaging_two_opponents",
            mirrors: "each_source: for each source and each opponent, 2 and 3 cards (reading 26)",
            run: |t| mindskinner_and_two_attackers(t, &[], P2, 5),
        },
        Scenario {
            name: "mindskinner_with_two_sources_damaging_one_opponent",
            mirrors: "each_source: for each source",
            run: |t| mindskinner_and_two_attackers(t, &[], P1, 5),
        },
        Scenario {
            name: "mindskinner_and_the_water_crystal_with_two_opponents",
            mirrors: "each_source: 2 + 4 and 3 + 4 cards",
            run: |t| mindskinner_and_two_attackers(t, &["The Water Crystal"], P2, 13),
        },
        Scenario {
            name: "mindskinner_and_the_water_crystal_with_one_opponent_damaged",
            mirrors: "each_source: 2 + 4 and 3 + 4 cards",
            run: |t| mindskinner_and_two_attackers(t, &["The Water Crystal"], P1, 13),
        },
        Scenario {
            name: "mindskinner_and_damage_that_cant_be_prevented",
            mirrors: "each_source: it happens all the same (615.12, reading 28)",
            run: |t| mindskinner_and_two_attackers(t, &["Leyline of Punishment"], P2, 5),
        },
        Scenario {
            name: "the_water_crystal_and_bruvac",
            mirrors: "each_source: the player who mills chooses the order, (5 + 4) x 2 = 18",
            run: |t| {
                t.battlefield(P0, "The Water Crystal");
                t.battlefield(P0, "Bruvac the Grandiloquent");
                stock(t, P1);
                stock(t, P1);
                t.answer(P1, DecisionKind::Replacement, Answer::Index(0));
                cast(t, P0, "Tome Scour", "Island", 1, &[pl(P1)]);
                assert_eq!(t.graveyard_size(P1), 18);
            },
        },
        Scenario {
            name: "bruvac_and_the_water_crystal",
            mirrors: "each_source: the other order, 5 x 2 + 4 = 14",
            run: |t| {
                t.battlefield(P0, "The Water Crystal");
                t.battlefield(P0, "Bruvac the Grandiloquent");
                stock(t, P1);
                stock(t, P1);
                t.answer(P1, DecisionKind::Replacement, Answer::Index(1));
                cast(t, P0, "Tome Scour", "Island", 1, &[pl(P1)]);
                assert_eq!(t.graveyard_size(P1), 14);
            },
        },
        Scenario {
            name: "the_water_crystal_and_a_mill_of_no_cards",
            mirrors: "each_source: no cards milled aren't one or more, so no four are added",
            run: |t| {
                let crystal = t.battlefield(P0, "The Water Crystal");
                stock(t, P1);
                t.lands(P0, "Island", 6);
                t.activate(P0, crystal, 0, &[]).unwrap();
                t.resolve_all();
                assert_eq!(t.graveyard_size(P1), 0);
            },
        },
        Scenario {
            name: "undead_alchemist_and_the_water_crystal",
            mirrors: "each_source: milling instead of damage is milling (2 + 4)",
            run: |t| {
                t.battlefield(P0, "The Water Crystal");
                t.battlefield(P0, "Undead Alchemist");
                stock(t, P1);
                let ghoul = t.battlefield(P0, "Scathe Zombies");
                t.attack(&[(ghoul, pl(P1))], &[]);
                assert_eq!((t.graveyard_size(P1), t.life(P1)), (6, 20));
            },
        },
        Scenario {
            name: "hostility_with_a_spell_damaging_two_opponents",
            mirrors: "each_source: 3 tokens for each opponent",
            run: |t| hostility_and(t, "Sizzle", "", 6),
        },
        Scenario {
            name: "hostility_and_doubling_season_with_two_opponents",
            mirrors: "each_source: the tokens are an effect's",
            run: |t| hostility_and(t, "Sizzle", "Doubling Season", 12),
        },
        Scenario {
            name: "war_riders_upkeep_with_doubling_season",
            mirrors: "put_by_an_effect::tokens_created_as_a_cost",
            run: |t| war_riders_upkeep(t, &["Doubling Season"], &[], 2),
        },
        Scenario {
            name: "war_riders_upkeep_with_primal_vigor",
            mirrors: "put_by_an_effect::tokens_created_as_a_cost",
            run: |t| war_riders_upkeep(t, &[], &["Primal Vigor"], 2),
        },
        Scenario {
            name: "war_riders_upkeep_with_doubling_season_and_primal_vigor",
            mirrors: "put_by_an_effect::tokens_created_as_a_cost",
            run: |t| war_riders_upkeep(t, &["Doubling Season"], &["Primal Vigor"], 4),
        },
        Scenario {
            name: "goblins_as_a_cost_with_doubling_season",
            mirrors: "put_by_an_effect::tokens_created_as_a_cost",
            run: |t| a_cost_that_creates_a_token(t, &["Doubling Season"], 1, 2),
        },
        Scenario {
            name: "goblins_as_a_cost_with_primal_vigor",
            mirrors: "put_by_an_effect::tokens_created_as_a_cost",
            run: |t| a_cost_that_creates_a_token(t, &["Primal Vigor"], 2, 2),
        },
        Scenario {
            name: "goblins_as_a_cost_with_doubling_season_and_primal_vigor",
            mirrors: "put_by_an_effect::tokens_created_as_a_cost",
            run: |t| {
                a_cost_that_creates_a_token(t, &["Doubling Season", "Primal Vigor"], 4, 4)
            },
        },
    ]
}
