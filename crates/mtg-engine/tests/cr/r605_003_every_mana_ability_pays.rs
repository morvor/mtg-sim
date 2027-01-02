//! Every activated mana ability in the card pool that may be activated while a cost is paid (CR
//! 601.2g, 602.2b, 605.3a) is one the automatic payment uses: the mana the player has after
//! activating it by hand pays for a spell that's offered without, and paid for by default.
//!
//! One card for each wording (the card's own name aside), on a board with what such abilities'
//! costs take and what their effects count. Not used, as the register's `automatic-mana-payment`
//! and `never-exerted-for-mana-automatically` say: one that exerts its permanent, and one that
//! makes mana only of the mana there is (Doubling Cube).

use crate::r105_util::card_from_text;
use mtg_engine::ability::*;
use mtg_engine::agents::RandomAgent;
use mtg_engine::card::{card, CardDb};
use mtg_engine::decision::{Action, Agent, PassiveAgent};
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;
use std::collections::BTreeSet;
use std::sync::Arc;

/// The end of the wordings that can't be activated on the board.
const NEVER_ACTIVATED: [&str; 2] = [
    "Activate only during an opponent's turn.",
    "Activate only if ~ is a creature.",
];

/// The end of the wordings that can't be activated while a spell is being cast, the timing being
/// that of casting an instant or a sorcery (CR 602.5d-e).
const NOT_WHILE_CASTING: [&str; 2] = [
    "Activate only as an instant.",
    "Activate only as a sorcery.",
];

/// The uids and texts of an object's activated mana abilities.
fn mana_abilities(g: &Game, id: ObjectId) -> Vec<(u64, String)> {
    let abilities = g.obj(id).chars.abilities.iter();
    let of = abilities.filter_map(|a| match &a.kind {
        AbilityKind::Activated(act) if act.is_mana_ability => Some((a.uid, a.text.to_string())),
        _ => None,
    });
    of.collect()
}

/// A board with what the costs of mana abilities take, and what these count; and the lands that
/// pay the mana some cost: colorless, or if that won't do of any color.
fn board() -> (Game, [Vec<ObjectId>; 2]) {
    let mut t = TestGame::new(2);
    let mut any = t.lands(P0, "Mana Confluence", 3);
    any.extend(t.lands(P0, "Forest", 2));
    let lands = [t.lands(P0, "Wastes", 5), any];
    let tapped = [
        (P0, "Plains"),
        (P0, "Island"),
        (P0, "Swamp"),
        (P0, "Mountain"),
        (P1, "Island"),
    ];
    for (p, name) in tapped {
        let id = t.battlefield(p, name);
        t.g.tap(id);
    }
    for name in [
        "Elvish Warrior",
        "Elvish Warrior",
        "Goblin Piker",
        "Isamaru, Hound of Konda",
        "Shivan Dragon",
        "Ornithopter",
        "Crusade",
    ] {
        t.battlefield(P0, name);
    }
    let token = |name: &str| CardDb::global().token(name).expect(name);
    let made_up =
        |name: &str, types: &str| Arc::new(card_from_text(name, "", types, Some((0, 1)), ""));
    for token in [
        token("Saproling"),
        token("Spirit"),
        token("Food"),
        token("Food"),
        made_up("Prism", "Artifact Creature — Prism"),
        made_up("Wood", "Creature — Wall"),
    ] {
        let id = t.place_def(P0, token, Zone::Battlefield);
        t.g.objects[id.0 as usize].kind = ObjKind::Token;
    }
    for name in ["Hill Giant", "Shock"] {
        t.hand(P0, name);
    }
    for name in [
        "Hill Giant",
        "Shock",
        "Elvish Warrior",
        "Crusade",
        "Ornithopter",
        "Plains",
        "Island",
        "Swamp",
        "Mountain",
        "Forest",
    ] {
        t.graveyard(P0, name);
    }
    for (p, kind, n) in [(P0, counters::ENERGY, 4), (P1, counters::POISON, 4)] {
        t.g.players[p.idx()].counters.insert(kind.into(), n);
    }
    t.g.players[0].speed = Some(4);
    t.set_step(P0, Step::PrecombatMain);
    (t.g.clone(), lands)
}

/// The card called `name` in `zone` of a copy of the board, with the counters its abilities are
/// about, tapped for {Q}, and a spell that costs `cost` in hand.
fn with(board: &Game, name: &str, zone: Zone, cost: &str) -> (Game, ObjectId, ObjectId) {
    let mut g = board.clone();
    g.set_agents(vec![Box::new(PassiveAgent), Box::new(PassiveAgent)]);
    let id = place_card(&mut g, P0, card(name), zone);
    for (_, text) in mana_abilities(&g, id) {
        let words: Vec<&str> = text.split_whitespace().collect();
        for two in words.windows(2) {
            if two[1].starts_with("counter") {
                let kind = two[0].to_lowercase();
                let counters = &mut g.objects[id.0 as usize].counters;
                counters.insert(kind.as_str().into(), 5);
            }
        }
        g.objects[id.0 as usize].tapped |= text.contains("{Q}");
    }
    let spell = card_from_text("Probe", cost, "Sorcery", None, "Draw a card.");
    let spell = place_card(&mut g, P0, Arc::new(spell), Zone::Hand(P0));
    g.turn.priority = Some(P0);
    g.dirty = true;
    g.recompute();
    (g, id, spell)
}

/// Taps the `lands` but for the first `n` of the `set`th of them: no more of them can pay.
fn leave(g: &mut Game, lands: &[Vec<ObjectId>; 2], (set, n): (usize, usize)) {
    for (i, of_set) in lands.iter().enumerate() {
        for land in of_set.iter().skip(if i == set { n } else { 0 }) {
            g.tap(*land);
        }
    }
}

/// Activates the first mana ability of each of the `lands` that are untapped, then that of `id`
/// with the text `text`, every choice made at random. Whether that could be done and there's mana
/// now.
fn by_hand(g: &mut Game, lands: &[Vec<ObjectId>; 2], id: ObjectId, text: &str, seed: u64) -> bool {
    let agent = |i: u64| Box::new(RandomAgent::new(seed * 7 + i)) as Box<dyn Agent>;
    g.set_agents((0..2).map(agent).collect());
    let first = lands.iter().flatten().filter(|land| !g.obj(**land).tapped);
    let first = first.map(|land| (*land, mana_abilities(g, *land)[0].0));
    let first: Vec<(ObjectId, u64)> = first.collect();
    let own = mana_abilities(g, id).into_iter().find(|(_, t)| t == text);
    let own = own.map(|(uid, _)| (id, uid));
    let done = first.into_iter().chain(own).all(|(source, ability)| {
        let action = Action::Activate { source, ability };
        g.perform_action(P0, action).is_ok()
    });
    g.set_agents(vec![Box::new(PassiveAgent), Box::new(PassiveAgent)]);
    done && g.stack.is_empty() && g.player(P0).mana_pool.total() > 0
}

/// A mana cost that takes all the mana of `P0`'s pool.
fn cost_of_the_pool(g: &Game) -> String {
    let symbol = |t: ManaType| match t {
        ManaType::W => "{W}",
        ManaType::U => "{U}",
        ManaType::B => "{B}",
        ManaType::R => "{R}",
        ManaType::G => "{G}",
        ManaType::C => "{C}",
    };
    let pool = g.player(P0).mana_pool.mana.iter();
    let mut symbols: Vec<&str> = pool.map(|m| symbol(m.ty)).collect();
    symbols.sort();
    symbols.concat()
}

#[test]
fn every_mana_ability_that_can_pay_does() {
    cr!("601.2g", "602.2b", "605.3a");
    interp!("automatic-mana-payment");
    interp!("never-exerted-for-mana-automatically");
    let not_used = ["Exert ", "Double the amount of each type of unspent mana"];
    let (board, lands) = board();
    let (mut lines, mut seen) = (BTreeSet::new(), BTreeSet::new());
    let (mut tried, mut never, mut wrong) = (0, Vec::new(), Vec::new());
    for sc in mtg_data::cards().iter() {
        let out = sc.out_of_scope_reason().is_some() || sc.deferred_reason().is_some();
        if out || !sc.is_playable_card() {
            continue;
        }
        // (Compiling a card takes longer than looking at its text: is there a line about adding
        // mana that no card before had?)
        let front = sc.faces()[0].oracle_text.clone().unwrap_or_default();
        let about_mana = front.lines().filter(|l| {
            let effect = l.split_once(':').map_or("", |(_, effect)| effect);
            let adds = ["dd ", "dds ", "Double the amount"]
                .iter()
                .any(|t| effect.contains(t));
            adds && lines.insert(l.replace(&sc.name, "~"))
        });
        if about_mana.count() == 0 {
            continue;
        }
        let def = card(&sc.name);
        let front = &def.faces[0].chars;
        let own = front.abilities.iter().filter_map(|a| match &a.kind {
            AbilityKind::Activated(act) if act.is_mana_ability => {
                let zone = match act.zone {
                    FunctionZone::Hand => Zone::Hand(P0),
                    FunctionZone::Graveyard => Zone::Graveyard(P0),
                    _ => Zone::Battlefield,
                };
                let text = a.text.to_string();
                seen.insert(text.clone()).then_some((text, zone))
            }
            _ => None,
        });
        for (text, zone) in own.collect::<Vec<_>>() {
            if NOT_WHILE_CASTING.iter().any(|t| text.ends_with(t)) {
                continue;
            }
            // With as few of the lands as those choices can do with.
            let (start, id, _) = with(&board, &sc.name, zone, "{0}");
            let of_sets = (0..2).flat_map(|set| (0..=5).map(move |n| (set, n)));
            let mut ways = (0..12).flat_map(|seed| of_sets.clone().map(move |used| (used, seed)));
            let works = ways.find_map(|(used, seed)| {
                let mut g = start.clone();
                leave(&mut g, &lands, used);
                by_hand(&mut g, &lands, id, &text, seed).then(|| (used, seed, cost_of_the_pool(&g)))
            });
            let Some((used, seed, cost)) = works else {
                never.push(format!("{}: {text}", sc.name));
                continue;
            };
            let (mut g, id, spell) = with(&board, &sc.name, zone, &cost);
            leave(&mut g, &lands, used);
            let cast = Action::Cast {
                card: spell,
                method: CastMethod::Normal,
            };
            // (Mana that may be spent only on some things may not pay for this.)
            if ["Spend this mana only", "can't be spent"]
                .iter()
                .any(|t| text.contains(t))
            {
                let mut now = g.clone();
                by_hand(&mut now, &lands, id, &text, seed);
                now.turn.priority = Some(P0);
                if now.perform_action(P0, cast.clone()).is_err() {
                    continue;
                }
            }
            tried += 1;
            let options = g.cast_options(P0, spell);
            let offered = options.iter().any(|o| g.can_begin_cast(P0, spell, o));
            let paid = g.perform_action(P0, cast);
            if !(offered && paid.is_ok()) && !not_used.iter().any(|t| text.contains(t)) {
                let name = &sc.name;
                wrong.push(format!("{name}: {text} for {cost}: {offered}, {paid:?}"));
            }
        }
    }
    println!("{} wordings, {tried} paid", seen.len());
    never.retain(|text| !NEVER_ACTIVATED.iter().any(|t| text.ends_with(t)));
    assert!(never.is_empty(), "never activated: {never:#?}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
