//! The counters a permanent enters the battlefield with (CR 122.6, 614.1c), worked out while
//! the event of its entering is being replaced (`replacement.rs`, `Game::replace_rec`).
//!
//! Three kinds of effects decide them, and the player who'll control the permanent applies
//! them in any order the rules allow (CR 616.1e–f; register
//! `entering-counter-modifiers-after-enters-with`):
//!
//! - "enters with" effects (`ReplacementAction::EnterWithCounters`, tribute, devour, ...),
//!   which the pipeline finds as it finds any other effect;
//! - the same effects the rules give a permanent ([`EntryCounters::intrinsic`]): a
//!   planeswalker's loyalty (CR 306.5b), a battle's defense (CR 310.4), a Saga's lore
//!   counters (CR 715.3a–b), and those of an ability a copy effect's exception gives it ("it
//!   has vanishing 3"). (What an "enter as a copy, except it enters with ..." exception adds
//!   isn't ordered among them: it's part of the copy effect, CR 707.9e, applied before any
//!   of them, CR 616.1c);
//! - effects that modify how many counters are put ([`EntryCounters::modifiers`]: Hardened
//!   Scales, Doubling Season, Vorinclex, compleated). Each becomes applicable once the
//!   permanent would enter with counters it applies to (CR 616.2), and is applied once to
//!   the whole entry, to counters of every kind it applies to (CR 614.5,
//!   `entering-counters-one-event`): Thing in the Ice, given four ice counters and then
//!   doubled by Doubling Season, isn't doubled again once Master Biomancer adds two +1/+1
//!   counters.
//!
//! Counters that "can't be put" on the permanent (Solemnity, CR 614.17) aren't modified, and
//! are dropped once nothing more applies ([`Game::settle_entering_counters`]).

use crate::ability::*;
use crate::counters_together::{own_change, Change};
use crate::eval::Ctx;
use crate::game::Game;
use crate::replacement::{
    CandScope, Candidate, MoveEv, ReplEvent, ReplKey, ANY_CLASS, BACK_FACE_CLASS, CANT_CLASS,
};
use crate::types::*;

/// The keys of the effects the rules give an entering permanent (`ReplKey::Static` of the
/// entering object).
const LOYALTY_KEY: u64 = u64::MAX - 306;
const DEFENSE_KEY: u64 = u64::MAX - 310;
const LORE_KEY: u64 = u64::MAX - 715;
/// The counters a copy effect's exceptions have it enter with: this minus their position.
const COPY_EXTRA_KEY: u64 = u64::MAX - 7_090;
/// What they're called, after the name of what it enters as.
pub const COPY_EXTRA_TEXT: &str = "enters with the counters that go with its copy effect";

/// The class (`repl_class`) of an "enters with" effect: any of those that apply may be chosen
/// (CR 616.1e).
const ENTERS_WITH_CLASS: u8 = ANY_CLASS;
/// The class of the counters a copy effect's own exception adds ("except it enters with an
/// additional +1/+1 counter on it"), or that go with it otherwise ("it enters as a copy ... with a
/// number of additional +1/+1 counters on it", The Mimeoplasm): they're part of that effect (CR
/// 707.9e), so they're there once no other copy effect is left to apply, before any effect of the
/// class above.
const COPY_EXCEPTION_CLASS: u8 = BACK_FACE_CLASS;

/// Whether `c` gives an entering permanent counters that go with the copy effect it enters with.
pub(crate) fn goes_with_the_copy(c: &Candidate) -> bool {
    c.class == COPY_EXCEPTION_CLASS
}

/// Counters one player puts on an entering permanent (CR 122.6a): kind, number, player.
pub(crate) type Part = (CounterKind, u32, PlayerId);

/// The effects on an entering permanent's counters that apply now.
pub(crate) struct EntryCounters {
    pub intrinsic: Vec<Candidate>,
    pub modifiers: Vec<Candidate>,
    /// The counters it would be given now that can't be put on it (CR 614.17).
    pub cant_be_put: Vec<Part>,
}

/// Whether an effect is one of those the rules give an entering permanent
/// ([`EntryCounters::intrinsic`]), rather than an ability's or a resolved effect.
pub(crate) fn given_by_the_rules(key: ReplKey) -> bool {
    matches!(
        key,
        ReplKey::Static(_, LOYALTY_KEY | DEFENSE_KEY | LORE_KEY)
    )
}

/// Whether the effect modifies how many counters are put (rather than how a permanent
/// enters): applied to an entering permanent's counters by
/// [`Game::modify_entering_counters`].
pub(crate) fn modifies_counters(d: &ReplacementDef) -> bool {
    fn puts(e: &ReplacementEvent) -> bool {
        match e {
            ReplacementEvent::PutCounters { .. }
            | ReplacementEvent::PutCountersBy { .. }
            | ReplacementEvent::PutCountersMatching { .. } => true,
            ReplacementEvent::Where { event, .. } => puts(event),
            _ => false,
        }
    }
    puts(&d.event)
}

/// The event of `part` of the counters being put on `obj` as it enters.
fn part_event(obj: ObjectId, part: &Part) -> ReplEvent {
    ReplEvent::AddCounters {
        target: Entity::Object(obj),
        kind: part.0.clone(),
        n: part.1,
        source: None,
        by: Some(part.2),
        origin: crate::events::CounterOrigin::Effect,
    }
}

/// The counters `m` has its object enter with, one part for each kind and each player who
/// puts them: those its controller puts (CR 122.6a), then those the effects have other
/// players put (tribute's opponent, CR 702.104a).
pub(crate) fn parts(g: &Game, m: &MoveEv) -> Vec<Part> {
    let ctl = g.entering_controller(m);
    merged(
        m.etb
            .counters
            .iter()
            .map(|(k, n)| (k.clone(), *n, ctl))
            .chain(m.etb.counters_by.iter().cloned()),
    )
}

/// How many each of `parts` would be without the counters that go with the copy effect `m`'s object
/// enters with (those its controller, `ctl`, puts).
fn without_the_copys(parts: &[Part], m: &MoveEv, ctl: PlayerId) -> Vec<u32> {
    let the_copys = |kind: &CounterKind| -> u32 {
        let of_kind = m.etb.copy_counters.iter().filter(|c| c.0 == *kind);
        of_kind.map(|c| c.1).sum()
    };
    let others = parts.iter().map(|p| match p.2 == ctl {
        true => p.1.saturating_sub(the_copys(&p.0)),
        false => p.1,
    });
    others.collect()
}

/// Counters of one kind that one player puts are put at once, however many effects
/// contributed (`entering-counters-one-event`). Zero counters are none (CR 122.1).
pub(crate) fn merged(all: impl Iterator<Item = Part>) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    for (k, n, p) in all.filter(|x| x.1 > 0) {
        match out.iter_mut().find(|(k2, _, p2)| *k2 == k && *p2 == p) {
            Some(e) => e.1 = e.1.saturating_add(n),
            None => out.push((k, n, p)),
        }
    }
    out
}

fn set_parts(m: &mut MoveEv, ctl: PlayerId, parts: Vec<Part>) {
    let (own, others): (Vec<Part>, Vec<Part>) = parts.into_iter().partition(|p| p.2 == ctl);
    m.etb.counters = own.into_iter().map(|(k, n, _)| (k, n)).collect();
    m.etb.counters_by = others;
}

impl Game {
    /// The effects on the counters `m`'s object enters with that apply now, with the object
    /// on the battlefield as it would exist there (`Game::with_hypothetical_entry`).
    pub(crate) fn entry_counter_effects(&self, m: &MoveEv, applied: &[ReplKey]) -> EntryCounters {
        let mut modifiers: Vec<Candidate> = Vec::new();
        let mut cant_be_put: Vec<Part> = Vec::new();
        for part in parts(self, m) {
            let ev = part_event(m.obj, &part);
            let found = self.replacement_candidates(&ev, applied, CandScope::All);
            if found.iter().any(|c| c.class == CANT_CLASS) {
                cant_be_put.push(part);
                continue;
            }
            for c in found {
                // (CR 801.13.)
                let in_range = crate::multiplayer::range::replacement_in_range(
                    self,
                    c.controller,
                    c.source,
                    &c.def,
                    &ev,
                );
                if in_range && !modifiers.iter().any(|x| x.key == c.key) {
                    modifiers.push(c);
                }
            }
        }
        EntryCounters {
            intrinsic: self.intrinsic_entry_counters(m, applied),
            modifiers,
            cant_be_put,
        }
    }

    /// The "enters with counters" effects the rules give the entering permanent.
    fn intrinsic_entry_counters(&self, m: &MoveEv, applied: &[ReplKey]) -> Vec<Candidate> {
        let o = self.obj(m.obj);
        let controller = self.entering_controller(m);
        let effect = |key: u64, class: u8, kind: CounterKind, n: u32, text: &str| Candidate {
            key: ReplKey::Static(m.obj, key),
            source: Some(m.obj),
            link: 0,
            controller,
            def: ReplacementDef {
                event: ReplacementEvent::EntersBattlefield(Filter::Source),
                action: ReplacementAction::EnterWithCounters(kind, Value::Const(n as i32)),
                self_replacement: false,
                optional: false,
            },
            class,
            text: format!("{}: {text}", o.chars.name),
            instance: None,
        };
        let mut out: Vec<Candidate> = Vec::new();
        // (None once it has lost its abilities, these intrinsic ones included: Humility and a
        // planeswalker that is a creature; `entering_lore` asks the same.)
        let has = |t: CardType| o.is(t) && !o.chars.lost_abilities;
        if has(CardType::Planeswalker) {
            // A printed loyalty of X: the X of the spell that became it (CR 107.3m; a copy
            // of a spell has the original's, 707.10), 0 if it didn't enter as a spell
            // resolving.
            let loyalty = if o.chars.loyalty_is_x {
                m.etb.cast.as_ref().and_then(|c| c.x).unwrap_or(0) as i64
            } else {
                o.chars.loyalty.map_or(0, |l| l as i64)
            };
            if loyalty > 0 {
                out.push(effect(
                    LOYALTY_KEY,
                    ENTERS_WITH_CLASS,
                    counters::LOYALTY.into(),
                    loyalty as u32,
                    "enters with loyalty counters",
                ));
            }
        }
        if has(CardType::Battle) {
            let defense = o.chars.defense.map_or(0, |d| d as i64);
            if defense > 0 {
                out.push(effect(
                    DEFENSE_KEY,
                    ENTERS_WITH_CLASS,
                    counters::DEFENSE.into(),
                    defense as u32,
                    "enters with defense counters",
                ));
            }
        }
        // (The number for a Saga with read ahead is chosen as the effect is applied.)
        if crate::saga::entering_lore(self, m.obj).is_some() {
            out.push(effect(
                LORE_KEY,
                ENTERS_WITH_CLASS,
                counters::LORE.into(),
                1,
                "enters with lore counters",
            ));
        }
        if let (Some(copied), false) = (m.etb.copy_of, m.etb.copy_extras.is_empty()) {
            let extra = crate::copy_rules::copy_extra_counters(
                self,
                m.obj,
                Some(copied),
                &m.etb.copy_extras,
            );
            let added = extra
                .added
                .into_iter()
                .map(|(k, n)| (COPY_EXCEPTION_CLASS, k, n, COPY_EXTRA_TEXT.to_string()));
            // (Once it has become a copy of something else as it enters, it doesn't have the
            // abilities the copy effect gives it: Cursed Mirror.)
            let has_them = !m.etb.as_enters_effects.iter().any(|e| e.copies());
            let by_abilities = extra
                .by_abilities
                .into_iter()
                .filter(|_| has_them)
                .map(|(k, n, text)| (ENTERS_WITH_CLASS, k, n, text));
            // (Of each copy effect applied to it, its own.)
            let first = COPY_EXTRA_KEY - 100 * m.etb.before_copy.len() as u64;
            for (i, (class, k, n, text)) in added.chain(by_abilities).enumerate() {
                out.push(effect(first - i as u64, class, k, n, &text));
            }
        }
        out.retain(|c| !applied.contains(&c.key));
        out
    }

    /// As the effect that gives a Saga its lore counters is applied: with read ahead, its
    /// controller chooses how many (CR 702.155b, 715.3b).
    pub(crate) fn choose_entering_lore(&mut self, c: &mut Candidate, m: &MoveEv) {
        if c.key != ReplKey::Static(m.obj, LORE_KEY) {
            return;
        }
        let lore = self.with_hypothetical_entry(m, |g| crate::saga::entering_lore(g, m.obj));
        let n = match lore {
            Some(l) => l.choose(self, m.obj),
            None => return,
        };
        c.def.action =
            ReplacementAction::EnterWithCounters(counters::LORE.into(), Value::Const(n as i32));
        crate::replace_log::picked_def(&c.def);
    }

    /// Applies `c`, an effect that modifies how many counters are put, to the counters the
    /// permanent `m` moves enters with: to each part of them it applies to. One that adds a
    /// fixed number ("that many plus one"), or takes one away, does so once for each kind, to
    /// the part of it the player who'll control the permanent chooses if several players put
    /// some (CR 616.1; `entering-counter-addition-goes-to-the-controllers-part`,
    /// `counters_together.rs`).
    ///
    /// Those that go with the copy effect it enters with are the ones it wouldn't have without
    /// them ([`EtbInfo::copy_counters`](crate::replacement::EtbInfo::copy_counters); register
    /// `changed-counters-of-a-copy-effect-are-lost-with-it`).
    pub(crate) fn modify_entering_counters(&mut self, c: &Candidate, mut m: MoveEv) -> MoveEv {
        let ctl = self.entering_controller(&m);
        let mut after = parts(self, &m);
        let mut without = without_the_copys(&after, &m, ctl);
        let ev = m.clone();
        // For each kind of counter it applies to, its parts, and how it changes them.
        let changes = self.with_hypothetical_entry(&ev, |g| {
            let mut ctx = Ctx::new(c.source, c.controller);
            ctx.link = c.link;
            let mut kinds: Vec<(CounterKind, Vec<usize>, Change)> = Vec::new();
            for (i, part) in after.iter_mut().enumerate() {
                let ev = part_event(ev.obj, part);
                if g.would_be_prevented(&ev) || !g.still_modifies(c, &ev) {
                    continue;
                }
                match g.change_to_counters(&c.def.action, &ctx, &ev) {
                    None => {}
                    Some(Change::EachPart) => {
                        let modified = |n: u32| {
                            let ev = part_event(m.obj, &(part.0.clone(), n, part.2));
                            let after = g.modified_amount(own_change(&c.def.action), &ctx, ev);
                            after.map(|e| crate::replacement::event_amount(&e).unwrap_or(0))
                        };
                        if without[i] > 0 {
                            without[i] = modified(without[i]).unwrap_or(without[i]);
                        }
                        part.1 = modified(part.1).unwrap_or(part.1);
                    }
                    Some(change) => match kinds.iter_mut().find(|k| k.0 == part.0) {
                        Some(k) => k.1.push(i),
                        None => kinds.push((part.0.clone(), vec![i], change)),
                    },
                }
            }
            kinds
        });
        for (kind, of_kind, change) in changes {
            let theirs: Vec<(PlayerId, u32)> =
                of_kind.iter().map(|i| (after[*i].2, after[*i].1)).collect();
            let on = (Entity::Object(m.obj), &kind);
            let chosen = self.choose_counters_part(ctl, c.source, on, change, &theirs);
            let mut numbers: Vec<u32> = theirs.iter().map(|p| p.1).collect();
            change.apply(&mut numbers, chosen);
            let mut others: Vec<u32> = of_kind.iter().map(|i| without[*i]).collect();
            if others.iter().any(|n| *n > 0) {
                change.apply(&mut others, chosen);
            }
            for (i, (n, other)) in of_kind.into_iter().zip(numbers.into_iter().zip(others)) {
                after[i].1 = n;
                without[i] = other;
            }
        }
        let own = after.iter().zip(without).filter(|(p, _)| p.2 == ctl);
        m.etb.copy_counters = own
            .map(|(p, other)| (p.0.clone(), p.1.saturating_sub(other)))
            .filter(|c| c.1 > 0)
            .collect();
        set_parts(&mut m, ctl, after);
        m
    }

    /// Once nothing more modifies how the permanent `m` moves enters: the counters it's
    /// given are those worked out, without the ones that can't be put on it (CR 614.17), and
    /// `perform_move` puts exactly those.
    pub(crate) fn settle_entering_counters(&self, m: &mut MoveEv, cant_be_put: &[Part]) {
        let mut given = parts(self, m);
        given.retain(|p| !cant_be_put.contains(p));
        set_parts(m, self.entering_controller(m), given);
        m.etb.counters_settled = true;
    }
}
