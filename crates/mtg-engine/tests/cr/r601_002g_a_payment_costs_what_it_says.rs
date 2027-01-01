//! CR 601.2g-h: every payment offered for a cost can be made, and costs what it says, no more and
//! no less: the life lost, the damage and what deals it, the energy, what's sacrificed, exiled,
//! discarded, tapped, untapped and given or taken counters, and what won't untap, returns to a hand
//! or changes control for it. On random boards of permanents with mana abilities of every wording
//! in the card pool, and what their costs take, a spell is cast once with each of the payments it's
//! offered, and what happens is compared with the option's text, its `life` and the objects it
//! `takes`. The first is also the one made by default and for an answer that isn't an option. The
//! player is asked once, and never while what they can cast is judged. MTG_SAYS_SEED and
//! MTG_SAYS_BOARDS try other boards.

use crate::r105_util::card_from_text;
use mtg_engine::ability::*;
use mtg_engine::agents::RandomAgent;
use mtg_engine::card::{card, CardDb};
use mtg_engine::casting::MANA_ABILITY_RESOLVED;
use mtg_engine::decision::{Action, Agent, Answer, Decision, PassiveAgent, PaymentOption};
use mtg_engine::events::{CounterOrigin, Event};
use mtg_engine::game::EventObserver;
use mtg_engine::object::{CastMethod, GameObject, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{counters, Supertype};
use mtg_engine::*;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            r.below(2);
        }
        r
    }

    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % n as u64) as usize
    }

    fn of<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len())]
    }
}

/// The permanents with a mana ability, one for each wording: those that cost more than {T}, and the
/// others.
fn pool() -> [Vec<String>; 2] {
    let (mut lines, mut seen) = (BTreeSet::new(), BTreeSet::new());
    let mut out = [Vec::new(), Vec::new()];
    for sc in mtg_data::cards().iter() {
        let no = sc.out_of_scope_reason().is_some() || sc.deferred_reason().is_some();
        if no || !sc.is_playable_card() {
            continue;
        }
        let front = sc.faces()[0].oracle_text.clone().unwrap_or_default();
        let about_mana = front.lines().filter(|l| {
            let effect = l.split_once(':').map_or("", |(_, effect)| effect);
            effect.contains("dd ") && lines.insert(l.replace(&sc.name, "~"))
        });
        if about_mana.count() == 0 {
            continue;
        }
        let def = card(&sc.name);
        let front = &def.faces[0].chars;
        if !front.card_types.iter().any(|t| t.is_permanent_type()) {
            continue;
        }
        for a in &front.abilities {
            let AbilityKind::Activated(act) = &a.kind else {
                continue;
            };
            let there = !matches!(act.zone, FunctionZone::Hand | FunctionZone::Graveyard);
            if act.is_mana_ability && there && seen.insert(a.text.to_string()) {
                let (cost, effect) = a.text.split_once(':').unwrap_or(("", &a.text));
                let words = ["damage", "lose", "acrifice", "life"];
                let more = cost.trim() != "{T}"
                    || words.iter().any(|w| effect.contains(w))
                    || later(&a.text).is_some();
                let of = &mut out[usize::from(!more)];
                if !of.contains(&sc.name) {
                    of.push(sc.name.clone());
                }
            }
        }
    }
    out
}

/// What a mana ability of that text has become of its own permanent later, in the word the options
/// have for it.
fn later(text: &str) -> Option<&'static str> {
    let is = |(words, what): &(&str, &'static str)| text.contains(words).then_some(*what);
    let each = [
        ("doesn't untap during your next untap step", "leave"),
        // ("... doesn't untap during your untap step if it has a depletion counter on it.")
        ("Put a depletion counter on", "leave"),
        (
            "During your next untap step, as you untap your permanents, return",
            "return",
        ),
        ("An opponent gains control of", "give"),
    ];
    each.iter().find_map(is)
}

/// Whether the permanent doesn't untap in its controller's untap steps: "This artifact doesn't untap
/// during your untap step.", or a nonbasic land with Back to Basics.
fn stays_tapped(g: &Game, o: &GameObject) -> bool {
    let says = "doesn't untap during your untap step.";
    let named = |name: &str| g.permanents().any(|o| o.chars.name == name);
    let nonbasic = o.chars.is_land() && !o.chars.supertypes.contains(Supertype::Basic);
    o.chars.abilities.iter().any(|a| a.text.ends_with(says)) || nonbasic && named("Back to Basics")
}

/// What makes mana at the usual prices, so that there are several ways to pay.
const USUAL: [&str; 19] = [
    "Blood Pet",
    "Caves of Koilos",
    "City of Brass",
    "Mana Confluence",
    "Lotus Petal",
    "Treasure",
    "Ancient Tomb",
    "Nurturing Peatland",
    "Silent Clearing",
    "Phyrexian Altar",
    "Ashnod's Altar",
    "Gemstone Mine",
    "Springleaf Drum",
    "Aether Hub",
    "Thalakos Lowlands",
    "Veldt",
    "Mana Vault",
    "Forsaken City",
    "Forbidden Orchard",
];

/// What the costs of mana abilities take.
const TAKEN: [&str; 9] = [
    "Memnite",
    "Elvish Warrior",
    "Isamaru, Hound of Konda",
    "Goblin Piker",
    "Darksteel Relic",
    "Food",
    "Saproling",
    "Crusade",
    "Ornithopter",
];

/// The spell's other costs: the text, and what's done for them how many times.
const OTHER_COSTS: [(&str, &str, u32); 4] = [
    ("sacrifice a creature", "sacrifice", 1),
    ("discard a card", "discard", 1),
    ("exile a card from your graveyard", "exile", 1),
    ("pay 2 life", "life", 2),
];

/// Something done as a cost was paid, to what, and how much; and the permanent it was done to for
/// an ability that may be its own ({T}, {Q}).
#[derive(Clone, Debug, PartialEq)]
struct Done {
    what: String,
    to: String,
    n: u32,
    own: Option<ObjectId>,
}

fn done(what: &str, to: &str, n: u32) -> Done {
    let (what, to) = (what.to_string(), to.to_string());
    let own = None;
    Done { what, to, n, own }
}

/// What `ev` says was done to `P0`, or by them for a cost: not the counters that the effect of a
/// mana ability removes, nor what it untaps (`resolving`).
fn done_in(g: &Game, ev: &Event, resolving: bool) -> Option<Done> {
    let name = |o: &ObjectId| g.obj(*o).chars.name.to_string();
    Some(match ev {
        Event::Sacrificed { obj, player } if *player == P0 => done("sacrifice", &name(obj), 1),
        Event::ZoneChange {
            old,
            from: Zone::Battlefield | Zone::Hand(P0) | Zone::Graveyard(P0),
            to: Zone::Exile,
            ..
        } => done("exile", &name(old), 1),
        Event::Discarded { player, card, .. } if *player == P0 => done("discard", &name(card), 1),
        Event::CountersRemoved {
            target: Entity::Object(o),
            kind,
            n,
            ..
        } if !resolving => done(&format!("remove {kind}"), &name(o), *n),
        Event::CountersRemoved {
            target: Entity::Player(P0),
            kind,
            n,
            ..
        } if kind == counters::ENERGY => done("energy", "", *n),
        Event::CountersAdded {
            target: Entity::Object(o),
            kind,
            n,
            origin: CounterOrigin::Cost,
            ..
        } => done(&format!("put {kind}"), &name(o), *n),
        Event::Tapped { obj, .. } => Done {
            own: Some(*obj),
            ..done("tap", &name(obj), 1)
        },
        Event::Untapped { obj } if !resolving => Done {
            own: Some(*obj),
            ..done("untap", &name(obj), 1)
        },
        Event::Damage {
            source,
            target: Entity::Player(P0),
            amount,
            ..
        } => done("damage", &name(source), *amount),
        Event::LifeLost { player, amount } if *player == P0 => done("life", "", *amount),
        _ => return None,
    })
}

/// `all`, each kind of thing once.
fn summed(all: impl IntoIterator<Item = Done>) -> Vec<Done> {
    let mut out: Vec<Done> = Vec::new();
    for d in all {
        match out.iter_mut().find(|x| x.what == d.what && x.to == d.to) {
            Some(x) => x.n += d.n,
            None => out.push(d),
        }
    }
    out.sort_by(|a, b| (&a.what, &a.to).cmp(&(&b.what, &b.to)));
    out
}

const VERBS: [&str; 12] = [
    "collect ",
    "pay ",
    "lose ",
    "sacrifice ",
    "exile ",
    "discard ",
    "tap ",
    "untap ",
    "put ",
    "leave ",
    "return ",
    "give ",
];

/// The parts of an option's text: "1 damage from Caves of Koilos and sacrifice Blood Pet".
fn parts(text: &str) -> Vec<&str> {
    let begins = |s: &str| {
        let damage = || {
            let rest = s.trim_start_matches(|c: char| c.is_ascii_digit());
            rest.len() < s.len() && rest.starts_with(" damage from ")
        };
        VERBS.iter().any(|v| s.starts_with(v)) || s.starts_with("remove ") || damage()
    };
    let mut out = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < text.len() {
        let and = [", and ", ", ", " and "]
            .iter()
            .find(|and| text[i..].starts_with(**and) && begins(&text[i + and.len()..]));
        match and {
            Some(and) => {
                out.push(&text[start..i]);
                i += and.len();
                start = i;
            }
            None => i += text[i..].chars().next().map_or(1, char::len_utf8),
        }
    }
    out.push(&text[start..]);
    out
}

/// `text` without what's in parentheses, which tells objects of one name apart.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(" (") {
        out.push_str(before);
        rest = after.split_once(')').map_or("", |(_, after)| after);
    }
    out + rest
}

/// What a part of an option's text says: what's done, to which, by a text that has the names, or to
/// any (`None`), and to how many.
fn said(part: &str) -> (String, Option<String>, u32) {
    let number = |s: &str| match s {
        "a" | "one" => Some(1),
        s => s.parse::<u32>().ok(),
    };
    let part = plain(part).replacen("give an opponent ", "give ", 1);
    if let Some((n, of)) = part.split_once(" token") {
        let n = number(n.trim_start_matches("give ")).expect("how many");
        return (
            "token".into(),
            of.split_once(" for ").map(|(_, of)| of.into()),
            n,
        );
    }
    let (first, rest) = part.split_once(' ').expect("a verb");
    if let Some(from) = rest.strip_prefix("damage from ") {
        let n = first.parse().expect("how much damage");
        return ("damage".into(), Some(from.to_string()), n);
    }
    let (n, of) = rest.split_once(' ').unwrap_or((rest, ""));
    match (first, of) {
        ("pay" | "lose", _) if of == "life" || of.starts_with("life to ") => {
            return ("life".into(), None, n.parse().expect("how much life"));
        }
        ("pay", "energy") => return ("energy".into(), None, n.parse().expect("how much")),
        // ("Collect evidence 3": one or more cards, see `differs`.)
        ("collect", _) => return ("exile".into(), None, 1),
        ("remove" | "put", of) => {
            let (kind, of) = of.split_once(" counter").expect("counters");
            return (
                format!("{first} {kind}"),
                Some(of.into()),
                number(n).expect(n),
            );
        }
        _ => {}
    }
    let any = |s: &str| {
        ["card", "cards"]
            .iter()
            .any(|c| s.split(' ').next() == Some(c))
    };
    let which = match number(n) {
        Some(_) if any(of) || of.ends_with(" permanents") => None,
        _ => Some(rest.to_string()),
    };
    (first.to_string(), which, number(n).unwrap_or(1))
}

/// Whether what's `done` is what `text` says, the spell's `other` cost, and the life chosen for
/// symbols before; with what isn't.
fn differs(text: &str, other: Option<(&str, u32)>, before: u32, done: &[Done]) -> Option<String> {
    let mut says: Vec<_> = parts(text).into_iter().map(said).collect();
    says.extend(other.map(|(what, n)| (what.to_string(), None, n)));
    says.push(("life".into(), None, before));
    // (Damage is lost as life too.)
    for i in 0..says.len() {
        if says[i].0 == "damage" {
            says.push(("life".into(), None, says[i].2));
        }
    }
    // Each once: what's done is what's said, one for one.
    let says: Vec<(&String, &Option<String>)> = says
        .iter()
        .flat_map(|(what, of, n)| std::iter::repeat_n((what, of), *n as usize))
        .collect();
    let done: Vec<&Done> = done
        .iter()
        .flat_map(|d| std::iter::repeat_n(d, d.n as usize))
        .collect();
    let is = |i: usize, j: usize| {
        let ((what, of), d) = (says[i], done[j]);
        *what == d.what && of.as_ref().is_none_or(|of| of.contains(&d.to))
    };
    fn matched(
        i: usize,
        is: &dyn Fn(usize, usize) -> bool,
        seen: &mut [bool],
        whose: &mut [Option<usize>],
    ) -> bool {
        for j in 0..whose.len() {
            if !seen[j] && is(i, j) {
                seen[j] = true;
                if whose[j].is_none_or(|k| matched(k, is, seen, whose)) {
                    whose[j] = Some(i);
                    return true;
                }
            }
        }
        false
    }
    let mut whose = vec![None; done.len()];
    for (i, (what, of)) in says.iter().enumerate() {
        if !matched(i, &is, &mut vec![false; done.len()], &mut whose) {
            return Some(format!("{what} {of:?} not done"));
        }
    }
    // (What's given up can be tapped first.)
    let gone = |d: &Done| {
        let given_up =
            |x: &&&Done| ["sacrifice", "exile"].contains(&x.what.as_str()) && x.to == d.to;
        done.iter().filter(given_up).count()
    };
    let left = || {
        (done.iter().zip(&whose))
            .filter(|(_, by)| by.is_none())
            .map(|(d, _)| *d)
    };
    let evidence = text.contains("collect evidence");
    let more = |d: &&Done| {
        let as_many = left()
            .filter(|x| (&x.what, &x.to) == (&d.what, &d.to))
            .count();
        match d.what.as_str() {
            "tap" | "leave" | "return" | "give" => as_many > gone(d),
            "exile" => !evidence,
            _ => true,
        }
    };
    let more: Vec<&Done> = left().filter(more).collect();
    (!more.is_empty()).then(|| format!("also done: {more:?}"))
}

/// `done` without the damage of permanents the player chose to tap for something else's cost
/// ("Tap an untapped permanent you control"): a City of Brass where there was something else.
fn but_for_chosen(done: &[Done]) -> Vec<Done> {
    let mut out = done.to_vec();
    for tapped in done.iter().filter(|d| d.what == "tap") {
        let hurts = |d: &Done| d.what == "damage" && d.to == tapped.to;
        if let Some(k) = out.iter().position(hurts) {
            let n = out.remove(k).n;
            let life = |d: &Done| d.what == "life" && d.n == n;
            if let Some(k) = out.iter().position(life) {
                out.remove(k);
            }
        }
    }
    out
}

/// Answers the question which payment is made with `answer`, and the others at random or by
/// default.
struct Pays {
    answer: Answer,
    others: Box<dyn Agent>,
    asked: Arc<Mutex<Vec<Vec<PaymentOption>>>>,
    other: Arc<Mutex<Vec<String>>>,
}

impl Agent for Pays {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::ChoosePayment { options, .. } => {
                self.asked.lock().unwrap().push(options.clone());
                self.answer.clone()
            }
            d => {
                let answer = self.others.decide(g, p, d);
                let mut d = format!("{d:?}");
                d.truncate(300);
                self.other
                    .lock()
                    .unwrap()
                    .push(format!("{d} => {answer:?}"));
                answer
            }
        }
    }
}

/// What came of casting `spell` with one answer: whether it's cast, the questions asked, what was
/// done, and whether the player lost.
struct Cast {
    other: Vec<String>,
    life_chosen: u32,
    done: Vec<Done>,
    asked: Vec<Vec<PaymentOption>>,
    result: Result<(), String>,
    lost: bool,
    before: Game,
}

fn cast(board: &Game, spell: ObjectId, answer: Answer, others: Option<u64>) -> Cast {
    let mut g = board.clone();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (asks, others): (_, Box<dyn Agent>) = match others {
        Some(seed) => (asked.clone(), Box::new(RandomAgent::new(seed))),
        None => (asked.clone(), Box::new(PassiveAgent)),
    };
    let other = Arc::new(Mutex::new(Vec::new()));
    let pays = Pays {
        answer,
        others,
        asked: asks,
        other: other.clone(),
    };
    g.set_agents(vec![Box::new(pays), Box::new(PassiveAgent)]);
    let all = Arc::new(Mutex::new(Vec::new()));
    let (seen, gone) = (all.clone(), all.clone());
    let resolving = Mutex::new(false);
    let observer = EventObserver::new(move |g, ev| {
        let mut seen = seen.lock().unwrap();
        let mut resolving = resolving.lock().unwrap();
        // (Tapping or untapping a permanent for its own mana is no more than that.)
        if let Event::AbilityActivated {
            source,
            is_mana: true,
            ..
        } = ev
        {
            let activated = g.history.activated.last().map(|(_, _, uid)| *uid);
            let o = g.obj(*source);
            let of = o.chars.abilities.iter().find(|a| Some(a.uid) == activated);
            let taps = |c: &CostPart| matches!(c, CostPart::Tap | CostPart::Untap);
            let own = |d: &Done| d.own == Some(*source);
            let taps = of.is_some_and(|a| match &a.kind {
                AbilityKind::Activated(act) => act.cost.parts.iter().any(taps),
                _ => false,
            });
            if let Some(k) = seen.iter().rposition(own).filter(|_| taps) {
                seen.remove(k);
            }
            let taps = of.is_some_and(|a| match &a.kind {
                AbilityKind::Activated(act) => act.cost.has_tap(),
                _ => false,
            });
            let stays = || (taps && stays_tapped(g, o)).then_some("leave");
            let what = of.and_then(|a| later(&a.text)).or_else(stays);
            seen.extend(what.map(|what| done(what, &o.chars.name, 1)));
            // "Whenever you tap this land for mana, target opponent creates a 1/1 colorless Spirit
            // creature token."
            let gives = |a: &Arc<AbilityDef>| a.text.contains("for mana, target opponent creates");
            if taps && o.chars.abilities.iter().any(gives) {
                seen.push(done("token", &o.chars.name, 1));
            }
        }
        match ev {
            Event::AbilityActivated { is_mana: true, .. } => *resolving = true,
            Event::Custom { name, .. } if name == MANA_ABILITY_RESOLVED => *resolving = false,
            _ => {}
        }
        seen.extend(done_in(g, ev, *resolving));
    });
    g.observer = Some(observer.with_rollback(move |_| gone.lock().unwrap().clear()));
    let options = g.cast_options(P0, spell);
    let offered = options.iter().any(|o| g.can_begin_cast(P0, spell, o));
    assert!(asked.lock().unwrap().is_empty(), "asked before the cast");
    let action = Action::Cast {
        card: spell,
        method: CastMethod::Normal,
    };
    let result = g.perform_action(P0, action).map_err(|e| format!("{e:?}"));
    let result = match (offered, result) {
        (false, Ok(())) => Err("cast though it wasn't offered".into()),
        (true, Err(e)) => Err(format!("offered: {e}")),
        (_, r) => r,
    };
    g.flush_events();
    // What it triggered goes on the stack above the spell.
    g.settle();
    while g.stack.len() > 1 && !g.is_over() {
        g.resolve_top();
        g.settle();
    }
    let done = all.lock().unwrap().clone();
    let asked = asked.lock().unwrap().clone();
    let lost = g.player(P0).has_lost || g.player(P0).life <= 0;
    let other = other.lock().unwrap().clone();
    // "How will you pay {B/P}?" (CR 601.2b)
    let for_symbol = |s: &&String| s.contains("\"2 life\"] } => Index(2)");
    let life_chosen = 2 * other.iter().filter(for_symbol).count() as u32;
    Cast {
        other,
        life_chosen,
        done,
        asked,
        result,
        lost,
        before: board.clone(),
    }
}

/// A random board, and a spell in hand, with what its other cost is.
#[allow(clippy::type_complexity)]
fn board(
    r: &mut Rng,
    [dear, cheap]: &[Vec<String>; 2],
) -> (Game, ObjectId, Option<(&'static str, u32)>, String) {
    let mut t = TestGame::new(2);
    let mut names: Vec<String> = Vec::new();
    for _ in 0..1 + r.below(3) {
        names.push(match r.below(12) {
            0..=6 => r.of(dear).clone(),
            7 => r.of(cheap).clone(),
            _ => r.of(&USUAL).to_string(),
        });
    }
    for _ in 0..r.below(3) {
        names.push(r.of(&USUAL).to_string());
    }
    for _ in 0..r.below(4) {
        names.push(r.of(&TAKEN).to_string());
    }
    for name in &names {
        let token = ["Treasure", "Food", "Saproling"].contains(&name.as_str());
        let def = match token {
            true => CardDb::global().token(name).expect(name),
            false => card(name),
        };
        let id = t.place_def(P0, def, Zone::Battlefield);
        if token {
            t.g.objects[id.0 as usize].kind = ObjKind::Token;
        }
        let o = t.g.obj(id);
        let texts = o.chars.abilities.iter().map(|a| a.text.to_string());
        let texts: Vec<String> = texts.collect();
        for text in &texts {
            let words: Vec<&str> = text.split_whitespace().collect();
            for two in words.windows(2) {
                if two[1].starts_with("counter") && two[0] != "a" {
                    let kind = two[0].to_lowercase();
                    let n = 1 + r.below(3) as u32;
                    let counters = &mut t.g.objects[id.0 as usize].counters;
                    counters.insert(kind.as_str().into(), n);
                }
            }
        }
        let tapped = texts.iter().any(|t| t.contains("{Q}")) && r.below(2) == 0;
        t.g.objects[id.0 as usize].tapped = tapped;
    }
    let tapped = t.battlefield(P1, "Island");
    t.g.objects[tapped.0 as usize].tapped = true;
    for name in ["Hill Giant", "Shock"].iter().take(r.below(3)) {
        t.hand(P0, name);
    }
    for name in ["Hill Giant", "Shock", "Plains", "Ornithopter"]
        .iter()
        .take(r.below(5))
    {
        t.graveyard(P0, name);
    }
    if r.below(2) == 0 {
        t.g.players[0]
            .counters
            .insert(counters::ENERGY.into(), 1 + r.below(3) as u32);
    }
    let life = *r.of(&[20, 20, 20, 4, 3, 2, 1]);
    t.g.players[0].life = life;
    t.set_step(P0, Step::PrecombatMain);
    let symbols = 1 + r.below(3);
    let mut cost: String = (0..symbols)
        .map(|_| {
            *r.of(&[
                "{B}", "{B}", "{W}", "{R}", "{G}", "{U}", "{C}", "{B/P}", "{W/B}",
            ])
        })
        .collect();
    let generic = r.below(3);
    if generic > 0 {
        cost = format!("{{{generic}}}{cost}");
    }
    let other = (r.below(4) == 0).then(|| r.of(&OTHER_COSTS));
    let text = match other {
        Some((other, ..)) => {
            format!("As an additional cost to cast this spell, {other}.\nDraw a card.")
        }
        None => "Draw a card.".to_string(),
    };
    // Damage to the player may be prevented, once or each time, or be more. Or lands don't untap.
    let damage = match r.below(12) {
        4 => Some("Back to Basics".to_string()),
        0 => Some("Furnace of Rath".to_string()),
        1 => Some("Urza's Armor".to_string()),
        n @ 2..=3 => Some(format!(
            "Prevent the next {} damage that would be dealt to you this turn.",
            n - 1
        )),
        _ => None,
    };
    match &damage {
        Some(shield) if shield.starts_with("Prevent") => {
            let def = card_from_text("Test Shield", "{0}", "Instant", None, shield);
            let id = t.custom(P0, def, Zone::Hand(P0));
            t.cast(P0, id).go();
            t.resolve_all();
        }
        Some(name) => {
            t.battlefield(P0, name);
        }
        None => {}
    }
    let def = card_from_text("Test Rite", &cost, "Sorcery", None, &text);
    let spell = t.custom(P0, def, Zone::Hand(P0));
    t.g.dirty = true;
    t.g.recompute();
    let (hand, graveyard) = (t.g.players[0].hand.len(), t.g.players[0].graveyard.len());
    let on = format!(
        "{cost} ({:?}) with {names:?}, {} cards in hand, {graveyard} in the graveyard, {:?}, \
         {damage:?} and {life} life",
        other.map(|(o, ..)| o),
        hand - 1,
        t.g.players[0].counters,
    );
    let other = other.map(|(_, what, n)| (*what, *n));
    (t.g.clone(), spell, other, on)
}

#[test]
fn a_payment_costs_what_it_says() {
    cr!("601.2g", "601.2h", "605.3a");
    interp!("automatic-mana-payment", "payments-offered");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_SAYS_SEED").unwrap_or(1);
    let boards = from_env("MTG_SAYS_BOARDS").unwrap_or(120);
    let pool = pool();
    let (mut cast_at_all, mut asked, mut made) = (0, 0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for seed in first..first + boards {
        let mut r = Rng::new(seed);
        let (g, spell, other, on) = board(&mut r, &pool);
        let on = format!("seed {seed}: {on}");
        let by_default = cast(&g, spell, Answer::Default, None);
        cast_at_all += u32::from(by_default.result.is_ok());
        if let Err(e) = &by_default.result {
            // (Mana that may be spent only on some things is counted for any: register
            // `castability-is-optimistic`. The card of a permanent sacrificed for a mana ability of
            // its own that costs mana isn't counted for what exiles cards from the graveyard:
            // register `default-cost-helpers`.)
            let some = |has: fn(&str) -> bool| g.permanents().any(|o| has(&o.chars.rules_text));
            let restricted = some(|text| {
                let only = ["Spend this mana only", "This mana can't be spent"];
                only.iter().any(|only| text.contains(only))
            });
            let exiles = other.is_some_and(|(what, _)| what == "exile");
            let fed = exiles && some(|text| text.contains("acrifice"));
            if e.starts_with("cast") && !fed || e.starts_with("offered") && !restricted {
                wrong.push(format!("{e}: {on}"));
            }
            continue;
        }
        let [options] = &by_default.asked[..] else {
            if by_default.asked.len() > 1 {
                let asked = by_default.asked.len();
                wrong.push(format!("asked {asked} times: {on}"));
            }
            continue;
        };
        asked += 1;
        let texts: Vec<&str> = options.iter().map(|o| o.text.as_str()).collect();
        let distinct: BTreeSet<&&str> = texts.iter().collect();
        if distinct.len() < texts.len() || texts.len() < 2 {
            wrong.push(format!("offered {texts:?}: {on}"));
        }
        let invalid = cast(&g, spell, Answer::Index(options.len() + 7), None);
        for k in 0..options.len() {
            let with = |others| cast(&g, spell, Answer::Index(k), others);
            for (random, c) in [(false, with(None)), (true, with(Some(seed)))] {
                // (What's chosen before it may leave other payments, or one.)
                let [options] = &c.asked[..] else {
                    if !random || c.asked.len() > 1 {
                        let asked = c.asked.len();
                        wrong.push(format!(
                            "asked {asked} times: option {k} of {texts:?}: {on}"
                        ));
                    }
                    continue;
                };
                let texts: Vec<&str> = options.iter().map(|o| o.text.as_str()).collect();
                let option = &options[if k < options.len() { k } else { 0 }];
                made += 1;
                let how = format!(
                    "option {k} of {texts:?}, others at random: {random}: {on}; {:?}",
                    c.other
                );
                let of_other = other.map_or(0, |(what, n)| if what == "life" { n } else { 0 });
                if let Err(e) = &c.result {
                    // (Who announced more life than they have for symbols can't pay it.)
                    if (c.life_chosen + of_other) as i32 <= g.player(P0).life {
                        wrong.push(format!("not made: {e}: {how}"));
                    }
                    continue;
                }
                if k == 0 && !random {
                    for d in [&by_default, &invalid] {
                        if summed(d.done.clone()) != summed(c.done.clone()) {
                            wrong.push(format!("by default {:?}, not the first: {how}", d.done));
                        }
                    }
                }
                // (Who dies as the cost is paid isn't dealt the rest of the damage, or something
                // else happens instead.)
                if c.lost || (option.life + c.life_chosen + of_other) as i32 >= g.player(P0).life {
                    continue;
                }
                let done = match random {
                    true => but_for_chosen(&c.done),
                    false => c.done.clone(),
                };
                if let Some(e) = differs(&option.text, other, c.life_chosen, &done) {
                    wrong.push(format!("{e}: {:?}: {how}", summed(c.done.clone())));
                }
                let life: u32 = summed(done)
                    .iter()
                    .filter(|d| d.what == "life")
                    .map(|d| d.n)
                    .sum();
                if life != option.life + of_other + c.life_chosen {
                    wrong.push(format!("{life} life lost, not {}: {how}", option.life));
                }
                // What it takes is what's told, and there.
                for o in &option.takes {
                    let name = c.before.obj(*o).chars.name.to_string();
                    if !c.done.iter().any(|d| d.to == name) || !option.text.contains(&name) {
                        wrong.push(format!("takes {name}: {how}"));
                    }
                }
            }
        }
    }
    eprintln!("{boards} boards: {cast_at_all} cast, {asked} asked about, {made} payments made");
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
}
