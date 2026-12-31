//! Replacement and prevention effects that apply once to all the damage that would be dealt
//! at the same time (CR 615.10, 616.1; register
//! `effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it`).
//!
//! "If damage would be dealt to you, ... instead" (Force Bubble) and "All damage that would be
//! dealt to you is dealt to enchanted creature instead" (Pariah) wait for damage being dealt,
//! whatever deals it: combat damage from three creatures is one event to them, "one choice, not
//! one per source" (Force Bubble's ruling), and it isn't divided among several of them
//! (Pariah's). Effects about what a source would deal ("If a source would deal damage to you",
//! Nine Lives; "If a creature would deal combat damage to you", Undead Alchemist) and those
//! that change an amount apply to each source's damage on its own. Those about the damage to one
//! creature, whichever it is ("If damage would be dealt to another creature you control", Vigor),
//! apply once to all of the damage to each ([`Extent`]).
//!
//! The pipeline carries one source's damage to one recipient in each event, so that each keeps
//! its source, and whether it's combat damage (CR 614.9). [`Game::replace_damage`] takes the
//! events of a batch through it in rounds, a round for the parts whose recipients one player
//! chooses for (CR 616.1). Which of two effects comes first is chosen once, for everything both
//! apply to, so that in a round each of them is applied once: to every part it meets in it. Damage
//! dealt to something else instead goes on in a later round (CR 616.1f), with the damage already
//! dealt to that; so it's looked at before what that would be dealt itself. A redirection of the
//! damage to several recipients (Palisade Giant's) waits for those chosen to come before it, so
//! that it's applied to all of the damage in one round. A replacement effect on all of the damage
//! gets one opportunity to affect it (CR 614.5), for each player who chooses for some of it: used
//! before one that has more of the damage dealt to that recipient, it isn't applied to what comes.
//! (A prevention effect is: only unpreventable damage is excepted, CR 615.12a.)

use crate::ability::{ReplacementAction, ReplacementDef, ReplacementEvent};
use crate::counter_rules::counter_replacements;
use crate::game::{Game, ReplacementInstance};
use crate::multiplayer::range::replacement_in_range;
use crate::replace_log::{self, Suspended};
use crate::replacement::{CandScope, Candidate, PartsOf, ReplEvent, ReplKey};
use crate::types::*;
use crate::zones::Instead;
use std::collections::{BTreeMap, VecDeque};

/// Which of the damage dealt at the same time an effect on damage applies to at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extent {
    /// One source's damage to one recipient ("If a source would deal damage to ...", Nine
    /// Lives; whatever changes the amount).
    OneSource,
    /// All of one source's damage ("If a creature would deal combat damage to you and/or one or
    /// more creatures you control, prevent X of that damage", Cover of Winter).
    OneSourceToAll,
    /// All the damage to one recipient ("If damage would be dealt to another creature you
    /// control", Vigor).
    OneRecipient,
    /// All the damage it applies to ("All damage that would be dealt to you and other permanents
    /// you control", Palisade Giant).
    All,
}

/// The [`Extent`] of `d`, a static ability's effect or, if `resolved`, that of a spell or
/// ability that has resolved, by its words.
pub fn extent(d: &ReplacementDef, resolved: bool) -> Extent {
    use crate::prevention::{
        about_a_source, about_an_amount, followup_about_recipient, followup_each_event,
    };
    // (A resolved effect is about one source, "the next time a source of your choice would deal
    // damage", or says "all damage that would be dealt to you by sources you don't control",
    // Channel Harm and Comeuppance.)
    let a_source = !resolved && about_a_source(&d.event);
    let (one_source, one_recipient) = match &d.action {
        _ if !on_damage(&d.event) => (true, true),
        ReplacementAction::PreventPerSource(_) => return Extent::OneSourceToAll,
        // ("Prevent the next 4 damage that would be dealt to any target": "the number of events
        // or sources dealing it doesn't matter", CR 615.7.)
        _ if limited(d, resolved) => (false, false),
        // ("... by unblocked creatures is dealt to this creature instead", Veteran
        // Bodyguard; not "it deals that damage to its controller instead", Harsh Judgment.)
        // ("... to any creature, you may have that damage dealt to you", Blood of the Martyr.)
        ReplacementAction::Redirect(to) => (!resolved && names_the_source(to), d.optional),
        ReplacementAction::Instead(e) => (
            a_source || !resolved && names_the_source(e),
            followup_about_recipient(e),
        ),
        // ("Prevent all damage that would be dealt to you by sources you don't control",
        // Energy Field; not "If a source would deal 3 or less damage to ~", Callous Giant.)
        ReplacementAction::Prevent => (about_an_amount(&d.event), false),
        // (Not "prevent that damage. The source's controller draws cards equal to the damage
        // prevented this way", Swans of Bryn Argoll.)
        ReplacementAction::PreventAndThen(None, e) => (
            a_source || followup_each_event(e) || !resolved && names_the_source(e),
            followup_about_recipient(e),
        ),
        _ => (true, true),
    };
    match (one_source, one_recipient) {
        (true, _) => Extent::OneSource,
        (false, true) => Extent::OneRecipient,
        (false, false) => Extent::All,
    }
}

/// Whether `d`, if `resolved`, is about "the next N damage": a shield, which is used up.
fn limited(d: &ReplacementDef, resolved: bool) -> bool {
    resolved
        && matches!(
            d.action,
            ReplacementAction::PreventAmount(_)
                | ReplacementAction::PreventAndThen(Some(_), _)
                | ReplacementAction::RedirectNext(..)
        )
}

fn on_damage(e: &ReplacementEvent) -> bool {
    match e {
        ReplacementEvent::Damage { .. }
        | ReplacementEvent::NoncombatDamage { .. }
        | ReplacementEvent::DamageCausedByTargeting(_) => true,
        ReplacementEvent::Where { event, .. } => on_damage(event),
        _ => false,
    }
}

/// Whether where damage is dealt instead, or what else happens, depends on what deals it.
fn names_the_source(to: &impl serde::Serialize) -> bool {
    serde_json::to_string(to).is_ok_and(|s| s.contains("TriggerOther"))
}

/// One source's damage to one recipient, on its way through the pipeline.
#[derive(Clone, Debug)]
struct Part {
    /// The position among the events of the batch of the one it's (part of) what became of.
    at: usize,
    /// Its place among the parts of a round: that position, unless the damage to its recipient
    /// was put in another order.
    place: usize,
    ev: ReplEvent,
    applied: Vec<ReplKey>,
    depth: u32,
    parts_of: Option<PartsOf>,
    /// The effect that had it, or some of it, dealt to this recipient, in the round before.
    moved_by: Option<(Application, Candidate)>,
    /// The effects that had their opportunity to affect the damage to this recipient before this
    /// was dealt to it (CR 614.5). They're in `applied`, too, while it's dealt to that.
    missed: Vec<Application>,
    /// It's looked at once more in the round, after the others ([`Round::back`]).
    again: bool,
}

impl Part {
    /// Its damage, and the effects already applied to it.
    fn so_far(&self) -> (&ReplEvent, &[ReplKey]) {
        (&self.ev, &self.applied)
    }

    /// Notes that `effects` have had their opportunity to affect what it's dealt to, if they're
    /// about that, and forgets those that aren't: all of them if another player chooses for it now.
    fn misses<'a>(&mut self, same_player: bool, effects: impl Iterator<Item = &'a Application>) {
        let (kept, gone): (Vec<_>, Vec<_>) =
            (self.missed.drain(..)).partition(|a| same_player && a.takes_in(&self.ev));
        self.missed = kept;
        self.applied.retain(|k| !gone.iter().any(|a| a.key == *k));
        for a in effects.filter(|a| a.takes_in(&self.ev)) {
            if !self.applied.contains(&a.key) {
                self.applied.push(a.key);
                self.missed.push(a.clone());
            }
        }
    }
}

/// What becomes of one event of the batch.
struct Outcome {
    /// Its parts still on their way.
    open: usize,
    results: Vec<ReplEvent>,
    /// Its record in the replacement log, while none of its parts is being replaced.
    log: Suspended,
}

/// An effect, and what it's applied to at once.
#[derive(Clone, Debug)]
pub(crate) struct Application {
    key: ReplKey,
    /// The static ability it's of (the parts one was compiled into are one effect): its source
    /// and text.
    ability: Option<(ObjectId, String)>,
    /// One source's damage only.
    from: Option<ObjectId>,
    /// The damage to one recipient only.
    to: Option<Entity>,
}

impl Application {
    /// That of `c` to the damage of `ev`.
    fn of(g: &Game, c: &Candidate, ev: &ReplEvent) -> Option<Application> {
        let (source, target) = who_to_what(ev)?;
        // (A keyword's prevention, protection's, is of each source's damage: CR 702.16e.)
        let extent = match extent(&c.def, matches!(c.key, ReplKey::Instance(_))) {
            Extent::OneSource => Extent::OneSource,
            _ if g.is_keyword_prevention(c.key, ev) => Extent::OneSource,
            extent => extent,
        };
        let by_source = matches!(extent, Extent::OneSource | Extent::OneSourceToAll);
        let by_recipient = matches!(extent, Extent::OneSource | Extent::OneRecipient);
        Some(Application {
            key: c.key,
            ability: match (c.key, c.source) {
                (ReplKey::Static(..), Some(s)) => Some((s, c.text.clone())),
                _ => None,
            },
            from: by_source.then_some(source),
            to: by_recipient.then_some(target),
        })
    }

    fn is(&self, other: &Application) -> bool {
        (self.from, self.to) == (other.from, other.to)
            && (self.key == other.key || self.ability.is_some() && self.ability == other.ability)
    }

    /// Whether the damage of `ev` would be part of what it's applied to.
    fn takes_in(&self, ev: &ReplEvent) -> bool {
        who_to_what(ev).is_some_and(|(source, target)| {
            self.from.is_none_or(|s| s == source) && self.to.is_none_or(|t| t == target)
        })
    }

    /// Whether it's of one part of the damage only.
    fn of_one_part(&self) -> bool {
        self.from.is_some() && self.to.is_some()
    }
}

/// Choices made: of two effects, the one that comes first wherever both apply.
type Order = Vec<(Application, Application)>;

/// A round of [`Game::replace_damage`], while one of its parts is being replaced.
#[derive(Clone, Debug)]
pub struct Round {
    /// The recipient of the part being replaced.
    to: Option<Entity>,
    order: Order,
    /// The effects applied in it that may take in several parts, or have damage dealt to something
    /// else.
    used: Vec<(Application, Candidate)>,
    /// The recipients whose damage waits for other damage: to be dealt to them instead, or to
    /// something else by an effect that comes before one on theirs too.
    receiving: Vec<Entity>,
    /// The part being replaced is put back behind the others: the effect chosen for it may have
    /// to wait for some of theirs ([`Round::may_wait_for_others`]).
    back: bool,
    /// The part being replaced was put back before.
    again: bool,
    /// The parts of the round not begun yet.
    waiting: VecDeque<Part>,
    /// Whether players are asked if damage is dealt to a recipient instead before an effect is
    /// applied to what the recipient is dealt.
    redirections: bool,
    /// Whether an effect on damage of a certain amount could apply to what redirections and
    /// others make of it ([`Game::amounts_count`]).
    amounts: bool,
    /// Whether a "you may" was done.
    answers: Vec<(Application, bool)>,
    /// What's done instead of damage: its position in `ZoneState::instead_waiting`.
    instead: Vec<(Application, usize)>,
    /// The parts that go on in a later round.
    parked: Vec<Part>,
}

impl Round {
    /// Whether `a` was chosen to come before `b`, or before one that comes before it.
    fn comes_before(&self, a: &Application, b: &Application) -> bool {
        let mut later = vec![a];
        let mut i = 0;
        while let Some(x) = later.get(i).copied() {
            for (_, then) in self.order.iter().filter(|(first, _)| first.is(x)) {
                if then.is(b) {
                    return true;
                }
                if !later.iter().any(|l| l.is(then)) {
                    later.push(then);
                }
            }
            i += 1;
        }
        false
    }

    fn unordered(&self, a: &Application, b: &Application) -> bool {
        !self.comes_before(a, b) && !self.comes_before(b, a)
    }

    /// The choices that hold for its player's next round, too: those of an effect on all of the
    /// damage made after one that has some of it dealt to something else, which goes on there.
    fn kept(&self) -> Order {
        let redirections = || self.used.iter().filter(|(_, c)| redirects(&c.def));
        let mut order = self.order.clone();
        order.retain(|(a, _)| {
            !a.of_one_part() && redirections().any(|(first, _)| self.comes_before(first, a))
        });
        order
    }
}

/// What a round leaves.
struct Rounded {
    /// The parts that go on.
    parked: Vec<Part>,
    /// The damage nothing more applies to.
    done: Vec<Part>,
    /// Whether an effect was applied to any part or any is done.
    progress: bool,
    /// The choices that hold for the player's next round.
    order: Order,
}

/// The source of damage, and what it's dealt to.
fn who_to_what(ev: &ReplEvent) -> Option<(ObjectId, Entity)> {
    match ev {
        ReplEvent::Damage { source, target, .. } => Some((*source, *target)),
        _ => None,
    }
}

fn target_of(ev: &ReplEvent) -> Option<Entity> {
    who_to_what(ev).map(|(_, target)| target)
}

fn amount_of(ev: &ReplEvent) -> u32 {
    match ev {
        ReplEvent::Damage { amount, .. } => *amount,
        _ => 0,
    }
}

fn redirects(d: &ReplacementDef) -> bool {
    matches!(
        d.action,
        ReplacementAction::Redirect(_) | ReplacementAction::RedirectNext(..)
    )
}

/// Whether `c` has all the damage it applies to dealt to something else, whatever it would be
/// dealt to.
fn redirects_all(c: &Candidate) -> bool {
    matches!(c.def.action, ReplacementAction::Redirect(_))
        && extent(&c.def, matches!(c.key, ReplKey::Instance(_))) == Extent::All
}

/// Whether `c`, once applied to some of the damage it's for all of, isn't to what is dealt to the
/// same recipient instead of something else later (CR 614.5: one opportunity, for a replacement
/// effect).
fn has_one_opportunity(c: &Candidate) -> bool {
    !crate::prevention::is_prevention(&c.def.action)
        && !crate::counter_rules::is_shield_prevention(&c.key)
}

/// How much damage the shield `c` is still for.
fn left_of(g: &Game, c: &Candidate) -> Option<u32> {
    let shield = g.replacements.iter().find(|r| Some(r.id) == c.instance);
    shield.and_then(|r| r.remaining)
}

/// The damage `ev` as `c` has it dealt to something else instead, if it does that.
fn redirected(g: &Game, c: &Candidate, ev: &ReplEvent) -> Option<ReplEvent> {
    let to = g.redirected_to(c, ev)?;
    let mut ev = ev.clone();
    if let ReplEvent::Damage { target, amount, .. } = &mut ev {
        *target = to;
        if matches!(c.def.action, ReplacementAction::RedirectNext(..)) {
            *amount = left_of(g, c).map_or(*amount, |n| n.min(*amount));
        }
    }
    Some(ev)
}

/// Whether it matters if `c` is applied to two lots of damage at once or to one before the other
/// comes: not if all it does is prevent or multiply the damage. Of "the next N damage" prevented,
/// it does if there's more: which of it.
fn counts_applications(g: &Game, c: &Candidate, damage: u32) -> bool {
    use crate::prevention::{about_an_amount, followup_each_event};
    if redirects(&c.def) {
        return true;
    }
    if limited(&c.def, matches!(c.key, ReplKey::Instance(_))) {
        return left_of(g, c).is_some_and(|n| n < damage);
    }
    about_an_amount(&c.def.event)
        || match &c.def.action {
            ReplacementAction::Prevent | ReplacementAction::Multiply(_) => false,
            // (What else it does is done once, for all it prevented.)
            ReplacementAction::PreventAndThen(None, e) => followup_each_event(e),
            _ => true,
        }
}

/// Whether all `c` does is prevent any damage it's applied to (and remove a shield counter, one for
/// all of it).
fn prevents_all(c: &Candidate) -> bool {
    matches!(c.def.action, ReplacementAction::Prevent)
        && !crate::prevention::about_an_amount(&c.def.event)
        || crate::counter_rules::is_shield_prevention(&c.key)
}

/// Damage that would be dealt to a recipient instead of something else.
struct Arriving {
    /// The effect that has it so.
    by: Application,
    candidate: Candidate,
    /// The damage as it is then.
    ev: ReplEvent,
    applied: Vec<ReplKey>,
}

impl Round {
    /// The damage of the round that is or could be dealt to `to` instead of something else.
    fn arriving(&self, g: &Game, to: Entity) -> Vec<Arriving> {
        let mut out = Vec::new();
        for part in self.parked.iter().filter(|p| target_of(&p.ev) == Some(to)) {
            if let Some((by, c)) = &part.moved_by {
                out.push(Arriving {
                    by: by.clone(),
                    candidate: c.clone(),
                    ev: part.ev.clone(),
                    applied: part.applied.clone(),
                });
            }
        }
        for part in self.waiting.iter().filter(|p| target_of(&p.ev) != Some(to)) {
            for c in g.damage_candidates(&part.ev, &part.applied) {
                let there = redirected(g, &c, &part.ev).filter(|ev| target_of(ev) == Some(to));
                let (Some(ev), Some(by)) = (there, Application::of(g, &c, &part.ev)) else {
                    continue;
                };
                let applied = [&part.applied[..], &[c.key]].concat();
                out.push(Arriving {
                    by,
                    candidate: c,
                    ev,
                    applied,
                });
            }
        }
        out
    }

    /// Whether `c`, a redirection of all of the damage (Palisade Giant's), waits for some that
    /// was dealt to something else in this round by an effect chosen to come before it: it's
    /// applied once, to that too.
    fn waits_for_moved(&self, g: &Game, (c, a): (&Candidate, &Application)) -> bool {
        redirects_all(c)
            && self.parked.iter().any(|p| {
                (p.moved_by.as_ref()).is_some_and(|(by, _)| self.comes_before(by, a))
                    && g.also_applies((c, a), p.so_far())
            })
    }

    /// Whether `c`, such a redirection, could have to wait for damage of the round that isn't
    /// looked at yet: another effect may have that dealt to something else first.
    fn may_wait_for_others(&self, g: &Game, (c, a): (&Candidate, &Application)) -> bool {
        let first = |p: &Part, other: &Candidate| {
            let b = Application::of(g, other, &p.ev);
            let there = redirected(g, other, &p.ev);
            let applied = [&p.applied[..], &[other.key]].concat();
            b.is_some_and(|b| !b.is(a) && !self.comes_before(a, &b))
                && there.is_some_and(|ev| g.also_applies((c, a), (&ev, &applied)))
        };
        redirects_all(c)
            && (self.waiting.iter())
                .any(|p| (g.damage_candidates(&p.ev, &p.applied).iter()).any(|o| first(p, o)))
    }

    /// Whether `a` was already applied to other damage.
    fn was_used(&self, a: &Application) -> bool {
        self.used.iter().any(|(u, _)| u.is(a))
    }

    /// How much damage the round has for `to`, but for what's [`Self::arriving`].
    fn damage_to(&self, to: Entity) -> u32 {
        let stayed = self.parked.iter().filter(|p| p.moved_by.is_none());
        let there = |p: &&Part| target_of(&p.ev) == Some(to);
        let parts = self.waiting.iter().chain(stayed).filter(there);
        parts.fold(0, |n, p| n.saturating_add(amount_of(&p.ev)))
    }
}

/// While a round is under way: makes `cands`, the effects that would be applied to `ev` next after
/// `applied`, those its player may choose among now, of two effects only the one chosen to come
/// first. If one of them would also take in damage that's dealt to this recipient instead of
/// something else (Pariah on a Phytohydra, which is dealt damage itself), the effect that does
/// that may come first too: such effects follow in `cands`, and are returned, as are those that
/// may but wait for damage dealt to something else ([`Round::waits_for_moved`]). `None` if the
/// damage goes on in a later round.
pub(crate) fn offer(
    g: &Game,
    ev: &ReplEvent,
    applied: &[ReplKey],
    cands: &mut Vec<Candidate>,
) -> Option<Vec<Application>> {
    let (Some(round), Some(to)) = (g.zones.damage_together.as_ref(), target_of(ev)) else {
        return Some(Vec::new());
    };
    if round.to != Some(to) || round.receiving.contains(&to) || round.back {
        return None;
    }
    let with_application = |c: Candidate| Application::of(g, &c, ev).map(|a| (c, a));
    let mut own: Vec<(Candidate, Application)> =
        cands.drain(..).filter_map(with_application).collect();
    let all: Vec<Application> = own.iter().map(|(_, a)| a.clone()).collect();
    own.retain(|(_, a)| !all.iter().any(|b| round.comes_before(b, a)));
    let (mut more, mut others): (Vec<Candidate>, Vec<Application>) = Default::default();
    if round.redirections && !own.is_empty() {
        let mut arriving = round.arriving(g, to);
        let damage = (arriving.iter().map(|x| &x.ev)).fold(
            amount_of(ev).saturating_add(round.damage_to(to)),
            |n, ev| n.saturating_add(amount_of(ev)),
        );
        let class = own.first().map(|(c, _)| c.class);
        arriving.retain(|x| Some(x.candidate.class) == class && !all.iter().any(|a| a.is(&x.by)));
        // Whether an effect would be applied to `x` too, and at once: one on what one source deals
        // to one recipient would if that's one event then.
        let joins = |(c, a): &(Candidate, Application), x: &Arriving| {
            a.takes_in(&x.ev)
                && (!a.of_one_part()
                    || g.as_one_event((ev, applied), (&x.ev, &x.applied)).is_some())
                && (crate::prevention::about_an_amount(&c.def.event)
                    || (g.damage_candidates(&x.ev, &x.applied).iter()).any(|y| y.key == c.key))
        };
        // One that was chosen to come after the effect that has the damage dealt so waits for it,
        // since it's applied once to all of it.
        let after = |own: &(Candidate, Application), x: &Arriving| {
            round.comes_before(&x.by, &own.1) && joins(own, x)
        };
        let (held, now): (Vec<_>, Vec<_>) =
            (own.into_iter()).partition(|own| arriving.iter().any(|x| after(own, x)));
        let (waiting, now): (Vec<_>, Vec<_>) =
            (now.into_iter()).partition(|(c, a)| round.waits_for_moved(g, (c, a)));
        own = now;
        if own.is_empty() {
            return None;
        }
        // The others may, if it matters. (What prevents all of the damage prevents what's dealt
        // there instead later, too.)
        let matters = |(c, a): &(Candidate, Application)| {
            let amounts = round.amounts && !prevents_all(c);
            !round.was_used(a) && (amounts || counts_applications(g, c, damage))
        };
        for x in arriving {
            let waits = |own: &(Candidate, Application)| {
                matters(own) && round.unordered(&own.1, &x.by) && joins(own, &x)
            };
            let known = others.iter().any(|o| o.is(&x.by));
            if !known && (own.iter().any(waits) || held.iter().any(|h| after(h, &x))) {
                more.push(x.candidate);
                others.push(x.by);
            }
        }
        for (c, a) in waiting {
            more.push(c);
            others.push(a);
        }
    }
    cands.extend(own.into_iter().map(|(c, _)| c));
    cands.extend(more);
    Some(others)
}

/// While a round is under way: `cands[pick]` was picked for `ev` among `cands`, the last of which
/// are `others` ([`offer`]). Whether it's applied to it now; if not, something else comes first.
pub(crate) fn picked(
    g: &mut Game,
    ev: &ReplEvent,
    cands: &[Candidate],
    pick: usize,
    others: Vec<Application>,
) -> bool {
    let (Some(_), Some(to)) = (&g.zones.damage_together, target_of(ev)) else {
        return true;
    };
    let own = cands.len() - others.len();
    let of = |c: &Candidate| Application::of(g, c, ev);
    let mut all: Vec<Application> = cands[..own].iter().filter_map(of).collect();
    all.extend(others);
    let Some(first) = all.get(pick).cloned() else {
        return true;
    };
    let Some(mut round) = g.zones.damage_together.take() else {
        return true;
    };
    for then in all {
        if !then.is(&first) && !round.comes_before(&then, &first) {
            round.order.push((first.clone(), then));
        }
    }
    let waits = pick >= own;
    if waits {
        round.receiving.push(to);
    }
    round.back = !waits
        && round.redirections
        && !round.again
        && round.may_wait_for_others(g, (&cands[pick], &first));
    let now = !waits && !round.back;
    let known = |(u, _): &(Application, Candidate)| u.key == first.key && u.is(&first);
    let matters = !first.of_one_part() || redirects(&cands[pick].def);
    if now && matters && !round.used.iter().any(known) {
        round.used.push((first, cands[pick].clone()));
    }
    g.zones.damage_together = Some(round);
    now
}

/// Whether, while a round is under way, `ev` is damage dealt to something else now than what's
/// being replaced was to be: even if no effect applies to it as it is, it goes on in a later round,
/// so that it can be dealt together with what else its source deals to that.
pub(crate) fn moved(g: &Game, ev: &ReplEvent) -> bool {
    let round = g.zones.damage_together.as_ref();
    round.is_some_and(|r| target_of(ev).is_some_and(|to| r.to != Some(to)))
}

/// `ev` goes on in a later round.
pub(crate) fn park(
    g: &mut Game,
    ev: ReplEvent,
    applied: Vec<ReplKey>,
    depth: u32,
    parts_of: Option<PartsOf>,
) {
    let Some(round) = &mut g.zones.damage_together else {
        return;
    };
    let mut before = ev.clone();
    if let (ReplEvent::Damage { target, .. }, Some(to)) = (&mut before, round.to) {
        *target = to;
    }
    let moved = target_of(&ev) != round.to;
    let last = applied.last().filter(|_| moved);
    let by = |(u, _): &&(Application, Candidate)| Some(&u.key) == last && u.takes_in(&before);
    let moved_by = round.used.iter().find(by).cloned();
    round.parked.push(Part {
        at: 0,
        place: 0,
        ev,
        applied,
        depth,
        parts_of,
        moved_by,
        missed: Vec::new(),
        again: std::mem::take(&mut round.back),
    });
}

/// Whether the player who may apply `c` ("you may have that damage dealt to you instead")
/// already decided to, for the damage that of `ev` is dealt together with.
pub(crate) fn answered(g: &Game, c: &Candidate, ev: &ReplEvent) -> Option<bool> {
    let round = g.zones.damage_together.as_ref()?;
    let this = Application::of(g, c, ev)?;
    let same = |(a, _): &&(Application, bool)| a.is(&this);
    round.answers.iter().find(same).map(|(_, yes)| *yes)
}

/// Notes the answer for [`answered`].
pub(crate) fn note_answer(g: &mut Game, c: &Candidate, ev: &ReplEvent, yes: bool) {
    let this = Application::of(g, c, ev);
    if let (Some(this), Some(round)) = (this, &mut g.zones.damage_together) {
        round.answers.push((this, yes));
    }
}

/// Whether `instead`, which `c` has happen instead of `ev`, is part of what waits to be done
/// instead of the other damage it's applied to: once, for the total.
pub(crate) fn joins_waiting(
    g: &mut Game,
    c: &Candidate,
    ev: &ReplEvent,
    instead: &Instead,
) -> bool {
    let this = Application::of(g, c, ev);
    let zones = &mut g.zones;
    let (Some(this), Some(round), Some(waiting)) =
        (this, &mut zones.damage_together, &mut zones.instead_waiting)
    else {
        return false;
    };
    let first = round.instead.iter().find(|(a, _)| a.is(&this));
    let Some(first) = first.and_then(|(_, i)| waiting.get_mut(*i)) else {
        if instead.effect.is_some() {
            round.instead.push((this, waiting.len()));
        }
        return false;
    };
    if let (Some(e), Some(more)) = (&mut first.ctx.event, &instead.ctx.event) {
        e.amount = e.amount.saturating_add(more.amount);
    }
    for k in &instead.applied {
        if !first.applied.contains(k) {
            first.applied.push(*k);
        }
    }
    true
}

impl Game {
    /// What becomes of damage events that would happen at the same time (CR 614–616), in the
    /// order they're given.
    pub(crate) fn replace_damage(&mut self, events: Vec<ReplEvent>) -> Vec<ReplEvent> {
        // (An event of its own, also while another batch's is being replaced.)
        let outer = self.zones.damage_together.take();
        let statics = self.statics.replacements.iter().map(|r| (&r.4, false));
        let lasting = self.replacements.iter().map(|r| (&r.def, true));
        let alone = |(d, resolved)| extent(d, resolved) == Extent::OneSource && !redirects(d);
        // (Shield counters', CR 122.1c, are for all of the damage to their permanent.)
        let counters = |e: &ReplEvent| !counter_replacements(self, e).is_empty();
        // (What a shield doesn't have dealt to something else of one source's damage goes on as an
        // event of its own.)
        let splits =
            |r: &ReplacementInstance| matches!(r.def.action, ReplacementAction::RedirectNext(..));
        let one_by_one = events.len() < 2 && !self.replacements.iter().any(splits)
            || statics.chain(lasting).all(alone) && !events.iter().any(counters);
        let out = if one_by_one {
            events.into_iter().flat_map(|e| self.replace(e)).collect()
        } else {
            self.replace_in_rounds(events)
        };
        self.zones.damage_together = outer;
        out
    }

    fn replace_in_rounds(&mut self, events: Vec<ReplEvent>) -> Vec<ReplEvent> {
        let context: Vec<ReplKey> = self.repl_context.last().cloned().unwrap_or_default();
        let mut outcomes: Vec<Outcome> = Vec::new();
        let mut open: Vec<Part> = Vec::new();
        for (at, ev) in events.into_iter().enumerate() {
            // (Its record begins with it as it's proposed, not with what's dealt to its recipient
            // instead of something else in it.)
            let log = replace_log::begin(self, &ev, "replace");
            outcomes.push(Outcome {
                open: 1,
                results: Vec::new(),
                log: replace_log::suspend(log),
            });
            open.push(Part {
                at,
                place: at,
                ev,
                applied: context.clone(),
                depth: 0,
                parts_of: None,
                moved_by: None,
                missed: Vec::new(),
                again: false,
            });
        }
        let statics = self.statics.replacements.iter().map(|r| &r.4);
        let lasting = self.replacements.iter().map(|r| &r.def);
        let effects: Vec<&ReplacementDef> = statics.chain(lasting).collect();
        let any_redirections = effects.iter().any(|d| redirects(d));
        let amounts = any_redirections
            && (effects.iter()).any(|d| crate::prevention::about_an_amount(&d.event))
            && self.amounts_count(&open);
        // Damage no effect applies to as it is may yet be dealt together with more: with what its
        // source would deal to something else, but deals to the same recipient instead. That
        // matters to an effect on damage of a certain amount.
        let mut at_rest: Vec<Part> = Vec::new();
        let mut chosen: BTreeMap<PlayerId, Order> = BTreeMap::new();
        // The effects each player used so far that have one opportunity to affect all of the
        // damage that player chooses for.
        let mut spent: BTreeMap<PlayerId, Vec<Application>> = BTreeMap::new();
        let mut progress = true;
        while !open.is_empty() {
            // CR 101.4, 616.1: in APNAP order.
            let apnap = self.apnap();
            let place = |g: &Game, p: &Part| {
                let q = g.affected_player(&p.ev);
                (apnap.iter().position(|x| *x == q).unwrap_or(usize::MAX), q)
            };
            let Some(first) = open.iter().map(|p| place(self, p)).min() else {
                break;
            };
            let (now, later): (Vec<Part>, Vec<Part>) =
                (open.into_iter()).partition(|p| place(self, p) == first);
            open = later;
            let mut now = self.in_order_for_shields(now);
            if any_redirections {
                now = self.in_order_of_redirections(now);
            }
            // (A redirection chosen to come first may no longer apply once its damage is
            // reached: nothing waits for it again.)
            let redirections = any_redirections && progress;
            let options = (redirections, amounts);
            let order = chosen.remove(&first.1).unwrap_or_default();
            let after =
                self.replace_round((first.1, now), order, &mut spent, options, &mut outcomes);
            progress = after.progress;
            for part in after.parked {
                self.goes_on(&mut open, part, &mut outcomes);
            }
            at_rest.extend(after.done);
            chosen.insert(first.1, after.order);
            if !amounts {
                self.happen(std::mem::take(&mut at_rest), &mut outcomes);
            }
            for part in std::mem::take(&mut at_rest) {
                let joins = |p: &Part| self.as_one_event(p.so_far(), part.so_far()).is_some();
                if let Some(i) = at_rest.iter().position(joins) {
                    let other = at_rest.remove(i);
                    open.push(other);
                } else if !open.iter().any(joins) {
                    at_rest.push(part);
                    continue;
                }
                progress = true;
                self.goes_on(&mut open, part, &mut outcomes);
            }
            open.sort_by_key(|p| p.place);
        }
        self.happen(at_rest, &mut outcomes);
        outcomes.into_iter().flat_map(|o| o.results).collect()
    }

    /// The parts of a round, damage that would be dealt to a recipient instead of something else
    /// in the order chosen for it and what else the recipient would be dealt, if there's a shield
    /// (CR 615.7). (That of the damage as it was proposed was chosen before.)
    fn in_order_for_shields(&mut self, mut parts: Vec<Part>) -> Vec<Part> {
        let mut recipients: Vec<Entity> = Vec::new();
        for to in (parts.iter().filter(|p| p.moved_by.is_some())).filter_map(|p| target_of(&p.ev)) {
            if !recipients.contains(&to) {
                recipients.push(to);
            }
        }
        for to in recipients {
            let (these, others): (Vec<Part>, Vec<Part>) =
                (parts.into_iter()).partition(|p| target_of(&p.ev) == Some(to));
            parts = others;
            let damage: Vec<ReplEvent> = these.iter().map(|p| p.ev.clone()).collect();
            let order = crate::prevention::order_of_damage(self, to, &damage)
                .unwrap_or_else(|| (0..these.len()).collect());
            let places = these.iter().map(|p| p.place);
            parts.extend((order.iter().zip(places)).map(|(i, place)| Part {
                place,
                ..these[*i].clone()
            }));
            parts.sort_by_key(|p| p.place);
        }
        parts
    }

    /// The parts of a round in the order they're looked at. The damage an effect could have dealt
    /// to another recipient comes before what that one would be dealt itself, so that by then it's
    /// known what else is dealt to it. (If that goes in a circle, the recipient that comes first
    /// doesn't depend on the order the damage was given in, which makes no difference.)
    fn in_order_of_redirections(&self, mut parts: Vec<Part>) -> Vec<Part> {
        let mut recipients: Vec<(Entity, Vec<Entity>)> = Vec::new();
        for p in &parts {
            let Some(to) = target_of(&p.ev) else {
                continue;
            };
            let effects = self.damage_effects(&p.ev, &p.applied);
            let others = (effects.iter()).filter_map(|c| target_of(&redirected(self, c, &p.ev)?));
            match recipients.iter_mut().find(|(r, _)| *r == to) {
                Some((_, instead)) => instead.extend(others),
                None => recipients.push((to, others.collect())),
            }
        }
        let mut out = Vec::new();
        while !recipients.is_empty() {
            let may_get_more = |to: &Entity| {
                (recipients.iter()).any(|(r, instead)| r != to && instead.contains(to))
            };
            let next = (recipients.iter().position(|(to, _)| !may_get_more(to)))
                .or_else(|| (0..recipients.len()).min_by_key(|i| recipients[*i].0));
            let (to, _) = recipients.remove(next.unwrap_or(0));
            let (these, others): (Vec<Part>, Vec<Part>) =
                (parts.into_iter()).partition(|p| target_of(&p.ev) == Some(to));
            out.extend(these);
            parts = others;
        }
        out.extend(parts);
        out
    }

    /// The damage of `parts` is dealt as it is.
    fn happen(&self, mut parts: Vec<Part>, outcomes: &mut [Outcome]) {
        parts.sort_by_key(|p| p.at);
        for part in parts {
            outcomes[part.at].results.push(part.ev);
            self.part_is_done(&mut outcomes[part.at]);
        }
    }

    /// Notes in the replacement log what became of an event if that was its last part.
    fn part_is_done(&self, outcome: &mut Outcome) {
        outcome.open -= 1;
        if outcome.open == 0 {
            let log = replace_log::resume(std::mem::take(&mut outcome.log));
            replace_log::end(self, log, &outcome.results);
        }
    }

    /// `part` goes on among the parts `open`: with what else its source would deal to the same
    /// recipient now, as one event (register
    /// `one-source-one-recipient-at-once-is-one-damage-event`).
    fn goes_on(&self, open: &mut Vec<Part>, part: Part, outcomes: &mut [Outcome]) {
        let Some((i, ev)) = (open.iter().enumerate())
            .find_map(|(i, p)| Some((i, self.as_one_event(p.so_far(), part.so_far())?)))
        else {
            open.push(part);
            return;
        };
        let whole = &mut open[i];
        whole.ev = ev;
        // (What an effect was applied to, it was, whichever part that is.)
        let really = |k: &ReplKey, applied: &[ReplKey], missed: &[Application]| {
            applied.contains(k) && !missed.iter().any(|a| a.key == *k)
        };
        let mut missed = [&whole.missed[..], &part.missed[..]].concat();
        missed.retain(|a| {
            !really(&a.key, &whole.applied, &whole.missed)
                && !really(&a.key, &part.applied, &part.missed)
        });
        whole.missed = missed;
        for k in part.applied {
            if !whole.applied.contains(&k) {
                whole.applied.push(k);
            }
        }
        whole.depth = whole.depth.max(part.depth);
        whole.parts_of = whole.parts_of.take().or(part.parts_of);
        whole.moved_by = whole.moved_by.take().or(part.moved_by);
        self.part_is_done(&mut outcomes[part.at]);
    }

    /// `a` with the key of each of the parts its ability was compiled into.
    fn of_one_ability(&self, a: &Application) -> Vec<Application> {
        let mut keys = vec![a.key];
        if let Some((source, text)) = &a.ability {
            for (src, _, _, ability, _) in &self.statics.replacements {
                let key = ReplKey::Static(*src, ability.uid);
                let this = || {
                    let name = &self.obj(*src).chars.name;
                    crate::prompts::ability(name, &ability.text) == *text
                };
                if src == source && !keys.contains(&key) && this() {
                    keys.push(key);
                }
            }
        }
        let with = |key| Application { key, ..a.clone() };
        keys.into_iter().map(with).collect()
    }

    /// The damage of `a` and `b`, each with the effects already applied to it, if one source
    /// would deal it to one recipient, and no effect applied to only one of them could yet be
    /// applied to the other (CR 614.5: it has had its opportunity to affect the one only).
    fn as_one_event(
        &self,
        (a, to_a): (&ReplEvent, &[ReplKey]),
        (b, to_b): (&ReplEvent, &[ReplKey]),
    ) -> Option<ReplEvent> {
        let mut ev = a.clone();
        match (&mut ev, b) {
            (
                ReplEvent::Damage {
                    source,
                    target,
                    amount,
                    combat,
                },
                ReplEvent::Damage {
                    source: s,
                    target: t,
                    amount: more,
                    combat: c,
                },
            ) if (&*source, &*target, &*combat) == (s, t, c) => {
                *amount = amount.saturating_add(*more);
            }
            _ => return None,
        }
        let (both, one): (Vec<ReplKey>, Vec<ReplKey>) =
            (to_a.iter().chain(to_b)).partition(|k| to_a.contains(k) && to_b.contains(k));
        let apart = !one.is_empty() && self.could_yet_apply(&one, &ev, both);
        (!apart).then_some(ev)
    }

    /// Whether one of the effects `keys` could be applied to `ev`, damage to which `applied` have
    /// been applied, as it is or once others have it dealt to something else (of two Palisade
    /// Giants, the first one's effect to what that Giant is dealt itself, after the other's).
    fn could_yet_apply(&self, keys: &[ReplKey], ev: &ReplEvent, applied: Vec<ReplKey>) -> bool {
        let mut recipients = vec![target_of(ev)];
        let mut next = vec![(ev.clone(), applied)];
        while let Some((ev, applied)) = next.pop() {
            for c in self.damage_effects(&ev, &applied) {
                if keys.contains(&c.key) {
                    return true;
                }
                let there = redirected(self, &c, &ev);
                if let Some(there) = there.filter(|ev| !recipients.contains(&target_of(ev))) {
                    recipients.push(target_of(&there));
                    next.push((there, [&applied[..], &[c.key]].concat()));
                }
            }
        }
        false
    }

    /// Whether an effect on damage of a certain amount could apply to that of `parts`, as it is or
    /// dealt to something else instead, if it were of that amount (not Callous Giant's, about what
    /// it's dealt itself, if it isn't dealt any).
    fn amounts_count(&self, parts: &[Part]) -> bool {
        let mut seen: Vec<(ObjectId, Entity)> = Vec::new();
        let mut next: Vec<ReplEvent> = parts.iter().map(|p| p.ev.clone()).collect();
        while let Some(ev) = next.pop() {
            match who_to_what(&ev) {
                Some(this) if !seen.contains(&this) => seen.push(this),
                _ => continue,
            }
            // ("3 or less", "4 or more".)
            for n in [1, 1_000_000] {
                let mut ev = ev.clone();
                if let ReplEvent::Damage { amount, .. } = &mut ev {
                    *amount = n;
                }
                for c in self.damage_effects(&ev, &[]) {
                    if crate::prevention::about_an_amount(&c.def.event) {
                        return true;
                    }
                    next.extend(redirected(self, &c, &ev));
                }
            }
        }
        false
    }

    /// Takes `parts` through a round in which `who` chooses, who made the choices `order` before.
    /// `spent` are the effects each player used in earlier rounds that have one opportunity to
    /// affect all of the damage that player chooses for.
    fn replace_round(
        &mut self,
        (who, parts): (PlayerId, Vec<Part>),
        order: Order,
        spent: &mut BTreeMap<PlayerId, Vec<Application>>,
        (redirections, amounts): (bool, bool),
        outcomes: &mut [Outcome],
    ) -> Rounded {
        let mut round = Round {
            to: None,
            order,
            used: Vec::new(),
            receiving: Vec::new(),
            back: false,
            again: false,
            waiting: VecDeque::from(parts),
            redirections,
            amounts,
            answers: Vec::new(),
            instead: Vec::new(),
            parked: Vec::new(),
        };
        let mut done: Vec<Part> = Vec::new();
        let mut progress = false;
        while let Some(part) = round.waiting.pop_front() {
            let (at, place, depth, missed) = (part.at, part.place, part.depth, part.missed);
            let log = replace_log::resume(std::mem::take(&mut outcomes[at].log));
            round.to = target_of(&part.ev);
            round.again = part.again;
            let begun = round.parked.len();
            self.zones.damage_together = Some(round);
            let out = self
                .atomically(|g| g.replace_damage_part(part.ev, part.applied, depth, part.parts_of));
            round = match self.zones.damage_together.take() {
                Some(r) => r,
                None => {
                    return Rounded {
                        parked: Vec::new(),
                        done,
                        progress: true,
                        order: Vec::new(),
                    }
                }
            };
            let parked = &mut round.parked[begun..];
            progress |= !matches!(parked, [p] if p.depth == depth);
            for p in parked.iter_mut() {
                (p.at, p.place, p.missed) = (at, place, missed.clone());
            }
            let parked = parked.len();
            let outcome = &mut outcomes[at];
            outcome.open = outcome.open - 1 + parked + out.len();
            if outcome.open == 0 {
                replace_log::end(self, log, &outcome.results);
            } else {
                outcome.log = replace_log::suspend(log);
            }
            done.extend(out.into_iter().map(|(ev, applied)| Part {
                at,
                place,
                ev,
                applied,
                depth,
                parts_of: None,
                moved_by: None,
                missed: missed.clone(),
                again: false,
            }));
            // (The part put back is the one parked last.)
            if let Some(part) = round.parked.pop_if(|p| p.again) {
                round.waiting.push_back(part);
            }
        }
        // CR 614.5: what was dealt to its recipient instead of something else comes too late for
        // those its player already used, unless it was chosen to come before them.
        let once = (round.used.iter()).filter(|(a, c)| a.from.is_none() && has_one_opportunity(c));
        let used = spent.entry(who).or_default();
        for (a, _) in once {
            for a in self.of_one_ability(a) {
                if !used.iter().any(|s| s.is(&a) && s.key == a.key) {
                    used.push(a);
                }
            }
        }
        let mut parked = std::mem::take(&mut round.parked);
        for part in &mut parked {
            let by = part.moved_by.as_ref().map(|(by, _)| by);
            let next = self.affected_player(&part.ev);
            // (What `who` chose says nothing of the effects another player used.)
            let late =
                |a: &&Application| by.is_some_and(|by| next != who || !round.comes_before(by, a));
            let used = spent.get(&next).into_iter().flatten();
            let late: Vec<Application> = used.filter(late).cloned().collect();
            part.misses(next == who, late.iter());
            if replace_log::enabled() {
                let missed = |k: &ReplKey| part.missed.iter().any(|a| a.key == *k);
                let applied: Vec<ReplKey> = (part.applied.iter().copied())
                    .filter(|k| !missed(k))
                    .collect();
                let mut effects = self.damage_effects(&part.ev, &applied);
                effects.retain(|c| missed(&c.key));
                let ev = replace_log::ev_snap(self, &part.ev);
                let effects = effects.iter().map(Candidate::logged);
                replace_log::too_late(&mut outcomes[part.at].log, ev, effects);
            }
        }
        Rounded {
            order: round.kept(),
            parked,
            done,
            progress,
        }
    }

    /// The replacement and prevention effects that could be applied next to `ev`, damage to
    /// which `applied` have been applied (CR 616.1).
    fn damage_candidates(&self, ev: &ReplEvent, applied: &[ReplKey]) -> Vec<Candidate> {
        let mut cands = self.damage_effects(ev, applied);
        let first = cands.iter().map(|c| c.class).min();
        cands.retain(|c| Some(c.class) == first);
        cands
    }

    /// Those that could be applied to it now or after others.
    fn damage_effects(&self, ev: &ReplEvent, applied: &[ReplKey]) -> Vec<Candidate> {
        let mut cands = self.replacement_candidates(ev, applied, CandScope::All);
        self.retain_applicable(&mut cands, ev);
        cands
    }

    /// Whether `c`, applied as `a`, takes in damage `ev`, to which `applied` have been applied,
    /// and can be applied to it.
    fn also_applies(
        &self,
        (c, a): (&Candidate, &Application),
        (ev, applied): (&ReplEvent, &[ReplKey]),
    ) -> bool {
        a.takes_in(ev) && (self.damage_effects(ev, applied).iter()).any(|y| y.key == c.key)
    }

    /// Drops the effects among `cands` that can't be applied to `ev` because of a player's
    /// range of influence or of what the damage is.
    pub(crate) fn retain_applicable(&self, cands: &mut Vec<Candidate>, ev: &ReplEvent) {
        // CR 801.13: not effects that would affect objects or players outside their
        // controller's range of influence.
        cands.retain(|c| replacement_in_range(self, c.controller, c.source, &c.def, ev));
        // "... can't be dealt instead to another permanent or player": redirections don't
        // apply to that damage (Whippoorwill, Lava Burst; CR 614.9).
        if let ReplEvent::Damage { source, target, .. } = ev {
            if crate::prevention::damage_cant_be_prevented_or_redirected(self, *source, *target) {
                cands.retain(|c| {
                    !matches!(
                        c.def.action,
                        ReplacementAction::Redirect(_) | ReplacementAction::RedirectNext(..)
                    )
                });
            }
        }
    }
}
