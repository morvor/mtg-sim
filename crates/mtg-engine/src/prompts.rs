//! The text of the questions asked while effects are performed and costs are paid: what the
//! player decides, in the words of the game (docs/AGENT_PROTOCOL.md: a request's `prompt` is
//! "a readable question").
//!
//! The instruction, selection or cost a question is about is put into words by the Oracle
//! renderer (`oracle::render`), as the card would say it to the player who is asked ("you"),
//! with the players and objects it refers to named: "You may sacrifice an artifact or
//! creature. If you do, draw two cards.", "Pay {3}? If you don't, counter Lightning Bolt.",
//! "Choose a nonland card in P1's hand. P1 discards that card."
//!
//! What surrounds the question is noted as effects are performed ([`Asking`]). Nothing here
//! changes what happens: only the text of a question depends on it.

use crate::ability::*;
use crate::casting::CastOption;
use crate::decision::Decision;
use crate::eval::Ctx;
use crate::game::Game;
use crate::kw::each_player_collect::{COLLECT, COLLECTED, PICK};
use crate::object::{CastMethod, GameObject, ObjKind, StackKind, Zone};
use crate::oracle::render::players::Case;
use crate::oracle::render::to_player::{
    had, in_one_sentence, of_each_player, offered, plain, whole, Naming,
};
use crate::oracle::render::{capitalize, join_list, number_word, FaceInfo, Renderer};
use crate::scry_rules::{OPTED, OPT_IN};
use crate::types::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};
use std::sync::Arc;

/// The longest text of a question: what follows from the answer is left out if it would be
/// longer.
const LONGEST: usize = 240;

/// What the instructions being performed tell about the question one of them asks.
#[derive(Clone, Debug, Default)]
pub struct Asking {
    /// The ability they belong to: a question of another one performed meanwhile (a
    /// replacement effect, a spell cast during a resolution) isn't about them.
    of: Option<AbilityOf>,
    /// The instruction players choose objects for ("return a land you control to its
    /// owner's hand").
    doing: Option<Arc<Effect>>,
    then: Option<Arc<Then>>,
}

/// The source, the ability on the stack and the ability's uid.
type AbilityOf = (Option<ObjectId>, Option<ObjectId>, u64);

/// The instruction an answer decides about: "if you do, draw two cards", "that player
/// discards that card", what the players who accept an offer do.
#[derive(Debug)]
struct Then {
    effect: Effect,
    /// Everything a player who accepts an offer does, if `effect` is only the first step.
    whole: Option<Effect>,
    /// The player who performs it ("you" in it).
    by: PlayerId,
    /// The variable the objects chosen are kept in.
    chosen: Option<Var>,
    /// It happens if one of the players offered the same does it (`true`), or if none of them
    /// does.
    if_anyone: Option<bool>,
}

fn ability_of(ctx: &Ctx) -> Option<AbilityOf> {
    Some((ctx.source, ctx.stack_obj, ctx.ability_uid))
}

impl Asking {
    fn doing(&self, ctx: &Ctx) -> Option<&Effect> {
        self.doing.as_deref().filter(|_| self.of == ability_of(ctx))
    }

    fn then(&self, ctx: &Ctx) -> Option<&Then> {
        self.then.as_deref().filter(|_| self.of == ability_of(ctx))
    }
}

/// The question an instruction asks last, whose answer the instruction after it can be
/// about.
enum Question {
    /// Whether to do it ("if you do"), and the variables that's noted in ("if a player
    /// does").
    Whether(Vec<Var>),
    /// Whether to take part in what the players who accept do.
    TakePart,
    /// Which objects, kept in a variable.
    Which(Var),
}

fn question(e: &Effect) -> Option<Question> {
    match e {
        Effect::May { effect, .. } if is_opt_in(effect) => Some(Question::TakePart),
        Effect::May { effect, .. } => {
            let mut noted = Vec::new();
            stored(effect, &mut noted);
            Some(Question::Whether(noted))
        }
        Effect::PayOptional {
            then, otherwise, ..
        } if matches!((&**then, &**otherwise), (Effect::Noop, Effect::Noop)) => {
            Some(Question::Whether(vec![]))
        }
        Effect::Store { var, sel } if chooses(sel) => Some(Question::Which(*var)),
        Effect::AsPlayer { effect, .. }
        | Effect::ForEachPlayer { effect, .. }
        | Effect::InTurnOrder { effect, .. } => question(effect),
        Effect::If {
            then, otherwise, ..
        } => question(then).or_else(|| question(otherwise)),
        Effect::Seq(v) => match v.split_last()? {
            (Effect::Custom(c), before) if c == COLLECT => question(before.last()?),
            (last, _) => question(last),
        },
        _ => None,
    }
}

fn is_opt_in(e: &Effect) -> bool {
    matches!(e, Effect::Custom(n) if n == OPT_IN)
}

fn chooses(s: &Sel) -> bool {
    match s {
        Sel::Choose { .. } => true,
        Sel::Union(v) => v.iter().any(chooses),
        _ => false,
    }
}

/// Before `now` is performed: notes which of the instructions `after` it (in the same
/// sequence) its question is about. Returns the notes to put back when it's done.
pub(crate) fn follow<'a>(
    g: &mut Game,
    now: &Effect,
    after: impl Iterator<Item = &'a Effect> + Clone,
    ctx: &Ctx,
) -> Asking {
    let outer = notes(g, ctx);
    let last = after.clone().next().is_none();
    let then = question(now).and_then(|q| {
        let anyone = if_anyone(&q, after.clone());
        let (effect, whole) = match &anyone {
            Some((_, effect)) => (effect.clone(), None),
            None => consequence(&q, after)?,
        };
        Some(Then {
            effect,
            whole,
            by: ctx.controller,
            chosen: match q {
                Question::Which(v) => Some(v),
                _ => None,
            },
            if_anyone: anyone.map(|(does, _)| does),
        })
    });
    // What follows the last one is what follows the whole sequence.
    if then.is_some() || !last {
        g.asking.then = then.map(Arc::new);
    }
    outer
}

/// Before `e` is performed: notes it if players choose objects for it. Returns the notes to
/// put back when it's done.
pub(crate) fn begin(g: &mut Game, e: &Effect, ctx: &Ctx) -> Asking {
    let outer = notes(g, ctx);
    // Objects that are only stored are chosen for a later instruction.
    let doing = choices(e) > 0 && !matches!(e, Effect::Store { .. });
    g.asking.doing = doing.then(|| Arc::new(e.clone()));
    outer
}

/// The notes so far; those about another ability are left out from now on.
fn notes(g: &mut Game, ctx: &Ctx) -> Asking {
    let of = ability_of(ctx);
    if g.asking.of == of {
        return g.asking.clone();
    }
    let new = Asking {
        of,
        ..Default::default()
    };
    std::mem::replace(&mut g.asking, new)
}

/// What comes first of `after` if it happens "if a player does" or "if no one does" what each
/// of them is offered in `q`: whether it's the former, and what happens.
fn if_anyone<'a>(
    q: &Question,
    mut after: impl Iterator<Item = &'a Effect>,
) -> Option<(bool, Effect)> {
    let (Question::Whether(noted), Effect::If { cond, then, .. }) = (q, after.next()?) else {
        return None;
    };
    let Condition::Compare(Value::Var(v), Cmp::Eq, Value::Const(n @ (0 | 1))) = cond else {
        return None;
    };
    noted.contains(v).then(|| (*n == 1, (**then).clone()))
}

/// The instruction among `after` that the answer to `q` decides about ([`Then::effect`] and
/// [`Then::whole`]).
fn consequence<'a>(
    q: &Question,
    after: impl Iterator<Item = &'a Effect>,
) -> Option<(Effect, Option<Effect>)> {
    let mut after = after;
    let e = match q {
        Question::Whether(_) => match after.next()? {
            e @ Effect::If { cond, .. } if about_the_answer(cond) => e,
            e @ Effect::Reflexive { .. } => e,
            _ => return None,
        },
        Question::TakePart => return accepted(&after.cloned().collect::<Vec<_>>()),
        Question::Which(v) => {
            let v = if *v == PICK { COLLECTED } else { *v };
            let mut chosen = None;
            let e = after
                .flat_map(|e| chosen_in_turn(e).unwrap_or(std::slice::from_ref(e)))
                .filter(|e| !matches!(e, Effect::Store { .. } | Effect::StoreValue { .. }))
                .inspect(|e| chosen = choose_a_player(e).then_some(*e).or(chosen))
                .find(|e| mentions(e, v))?;
            // "Choose a creature you control and an opponent": who that is comes first.
            match chosen.filter(|_| format!("{e:?}").contains("ChosenOpponent")) {
                Some(c) => return Some((Effect::Seq(vec![c.clone(), e.clone()]), None)),
                None => e,
            }
        }
    };
    Some((e.clone(), None))
}

/// The instructions of a move for which more is chosen in it ("Put one of those cards into
/// your hand, one into your graveyard, and one on the bottom of your library"): each choice is
/// about one of them.
fn chosen_in_turn(e: &Effect) -> Option<&[Effect]> {
    let Effect::OneMove(inner) = e else {
        return None;
    };
    match &**inner {
        Effect::Seq(v) if v.iter().any(|e| matches!(e, Effect::Store { .. })) => Some(v),
        _ => None,
    }
}

fn about_the_answer(c: &Condition) -> bool {
    match c {
        Condition::PrevHappened | Condition::PrevChosen => true,
        Condition::Not(c) => about_the_answer(c),
        Condition::And(v) => v.iter().any(about_the_answer),
        _ => false,
    }
}

fn mentions(e: &Effect, v: Var) -> bool {
    format!("{e:?}").contains(&format!("Var({v})"))
}

/// What a player who accepts an offer to "each player" does (for [`PlayerRef::Iterated`]):
/// its first step, and all of it.
fn accepted(after: &[Effect]) -> Option<(Effect, Option<Effect>)> {
    let mut who = vec![OPTED];
    for (i, e) in after.iter().enumerate() {
        match e {
            Effect::Store {
                var,
                sel: Sel::Var(v),
            } if who.contains(v) => who.push(*var),
            Effect::Store { .. } => {}
            Effect::ForEachPlayer {
                who: PlayerRef::Var(v),
                effect,
            } if who.contains(v) => {
                // ("For each opponent who does": the one asked, if they do.)
                let effect = who.iter().try_fold((**effect).clone(), |e, v| {
                    replaced(&e, &json!({ "Ref": { "Var": v } }), &json!("Any"))
                })?;
                let first = first_step(&effect, &after[i + 1..]);
                return Some((first, Some(effect)));
            }
            // "Each player who does searches their library ...".
            Effect::Search { who: w, .. } | Effect::Scry { who: w, .. } => {
                let PlayerRef::Var(v) = w else { return None };
                let e = replaced(e, &json!({ "Var": v }), &json!("Iterated"))?;
                return who.contains(v).then_some((e, None));
            }
            _ => return None,
        }
    }
    None
}

/// Whether each of the players in turn is the one who does `e` ("each player who does draws
/// seven cards").
fn by_iterated(e: &Effect) -> bool {
    let e = serde_json::to_value(e).unwrap_or_default();
    let of = e.as_object().and_then(|m| m.values().next());
    of.is_some_and(|x| x["who"] == "Iterated")
}

/// The first thing one of the players does: with the objects each of them chooses first,
/// if those are moved together afterwards (`later`).
fn first_step(e: &Effect, later: &[Effect]) -> Effect {
    match e {
        Effect::AsPlayer { who, effect } => Effect::AsPlayer {
            who: who.clone(),
            effect: Box::new(first_step(effect, later)),
        },
        Effect::Seq(v) => {
            if let [Effect::Store { sel, .. }, Effect::Custom(c)] = v.as_slice() {
                let moved = later.iter().find(|x| mentions(x, COLLECTED));
                if let (true, Some(x)) = (c == COLLECT, moved) {
                    return done_to(x, sel).unwrap_or_else(|| e.clone());
                }
            }
            let start = v
                .iter()
                .position(|x| !matches!(x, Effect::Store { sel: Sel::None, .. }))
                .unwrap_or(0);
            // A choice and what's done with it are one step.
            match &v[start..] {
                [s @ Effect::Store { sel, .. }, x, ..] if chooses(sel) => {
                    Effect::Seq(vec![s.clone(), x.clone()])
                }
                [x, ..] => x.clone(),
                [] => e.clone(),
            }
        }
        _ => e.clone(),
    }
}

/// `e` done to `sel` instead of to the objects the players chose ([`COLLECTED`]).
fn done_to(e: &Effect, sel: &Sel) -> Option<Effect> {
    let mut e = e.clone();
    match &mut e {
        Effect::Move { what, to } => {
            *what = sel.clone();
            to.controller = None;
        }
        Effect::Exile { what, .. }
        | Effect::SacrificeObjects { what }
        | Effect::Destroy { what, .. }
        | Effect::Tap { what }
        | Effect::Untap { what } => *what = sel.clone(),
        _ => return None,
    }
    Some(e)
}

/// `e` with every `from` in its serialized form replaced by `to`.
fn replaced(e: &Effect, from: &Json, to: &Json) -> Option<Effect> {
    fn walk(j: &mut Json, from: &Json, to: &Json) {
        if j == from {
            *j = to.clone();
            return;
        }
        match j {
            Json::Object(m) => m.values_mut().for_each(|x| walk(x, from, to)),
            Json::Array(a) => a.iter_mut().for_each(|x| walk(x, from, to)),
            _ => {}
        }
    }
    let mut j = serde_json::to_value(e).ok()?;
    walk(&mut j, from, to);
    serde_json::from_value(j).ok()
}

/// How many separate choices of objects players make as `e` itself is performed (not as an
/// instruction inside it is).
fn choices(e: &Effect) -> usize {
    fn n(s: &Sel) -> usize {
        match s {
            Sel::Choose { .. } => 1,
            Sel::Union(v) => v.iter().map(n).sum(),
            _ => 0,
        }
    }
    match e {
        Effect::Store { sel: what, .. }
        | Effect::ForEach { sel: what, .. }
        | Effect::Destroy { what, .. }
        | Effect::Exile { what, .. }
        | Effect::SacrificeObjects { what }
        | Effect::Move { what, .. }
        | Effect::Tap { what }
        | Effect::Untap { what }
        | Effect::DealDamage { to: what, .. }
        | Effect::AddCounters { what, .. }
        | Effect::RemoveCounters { what, .. }
        | Effect::RemoveCountersUpTo { what, .. }
        | Effect::Modify { what, .. }
        | Effect::GainControl { what, .. }
        | Effect::CreateTokenCopy { of: what, .. }
        | Effect::CopySpell { what, .. }
        | Effect::CopyCard { what, .. }
        | Effect::Transform { what }
        | Effect::Regenerate { what }
        | Effect::Unattach { what }
        | Effect::PhaseOut { what }
        | Effect::TurnFaceUp { what }
        | Effect::TurnFaceDown { what }
        | Effect::PutSticker { what, .. }
        | Effect::ShuffleInto { what }
        | Effect::ShuffleIntoLibrary { what, .. }
        | Effect::NoteLinked { what, .. }
        | Effect::CastCard { what, .. }
        | Effect::PlayCard { what, .. }
        | Effect::GrantPlayPermission { what, .. }
        | Effect::ExileUntil { what, .. }
        | Effect::PhaseOutUntil { what, .. }
        | Effect::KeywordAction { what, .. } => n(what),
        Effect::BecomeCopy { what: a, of: b, .. }
        | Effect::BecomeCopyExcept { what: a, of: b, .. }
        | Effect::Attach { what: a, to: b }
        | Effect::AttachAsCreature { what: a, to: b }
        | Effect::MoveCounters { from: a, to: b, .. }
        | Effect::PutCountersOf { from: a, to: b, .. }
        | Effect::Fight { a, b }
        | Effect::ExchangeControl { a, b } => n(a) + n(b),
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// The questions
// ---------------------------------------------------------------------------

/// "You may [instruction]." asked of `p`, with what follows if they do.
pub(crate) fn may(g: &Game, p: PlayerId, effect: &Effect, ctx: &Ctx) -> String {
    let then = g.asking.then(ctx);
    let offer = |effect: &Effect, ctx: &Ctx| Effect::May {
        who: you(p, ctx),
        effect: Box::new(effect.clone()),
    };
    let said = if is_opt_in(effect) {
        // What the players who take part do, as `p` would do it.
        then.and_then(|t| {
            let mut as_p = ctx.clone();
            as_p.iter_player = Some(p);
            let mut offered = |e: &Effect| {
                as_p.controller = t.by;
                let mut root = json!(e);
                decide(g, &mut root, &as_p);
                let mut v = match Effect::deserialize(&root).ok()? {
                    Effect::Seq(v) => v,
                    e => vec![e],
                };
                // "You may discard your hand, then draw five cards. Snort deals 5 damage to
                // you."
                if let Some(Effect::AsPlayer {
                    who: PlayerRef::Iterated,
                    effect,
                }) = v.first()
                {
                    let own = offer(effect, &as_p);
                    v.remove(0);
                    let mut said = phrase(g, p, &[(&own, p)], &as_p)?;
                    said = in_one_sentence(&said);
                    if !v.is_empty() {
                        // "..., then draw seven cards": `p` does that too.
                        let theirs = v.iter().all(by_iterated);
                        let rest = phrase(g, p, &[(&Effect::Seq(v), t.by)], &as_p)?;
                        said = format!("{said}. {rest}");
                        if theirs {
                            said = in_one_sentence(&said);
                        }
                    }
                    return Some(ended(&said));
                }
                let e = match v.len() {
                    1 => v.remove(0),
                    _ => Effect::Seq(v),
                };
                say(g, p, &[(&offer(&e, &as_p), t.by)], &as_p)
            };
            let all = t.whole.as_ref().and_then(&mut offered);
            all.filter(|s| s.len() <= LONGEST)
                .or_else(|| offered(&t.effect))
        })
    } else {
        with_what_follows(g, p, &offer(effect, ctx), then, ctx)
    };
    let said = said.unwrap_or_else(|| match printed(g, p, ctx) {
        Some(t) => format!("Do what you may do? {t}"),
        None => "Do what you may do?".into(),
    });
    match unnamed(g, p, &said, ctx) {
        Some(about) => format!("For {about}: {said}"),
        None => said,
    }
}

/// The object or player a question is about, when it's asked for one after another ("for
/// each land, ...") and `said` doesn't name it.
fn unnamed(g: &Game, p: PlayerId, said: &str, ctx: &Ctx) -> Option<String> {
    let name = match crate::simultaneous::performed_for(ctx)? {
        Entity::Player(q) if q == p => return None,
        Entity::Player(q) => q.to_string(),
        Entity::Object(o) => object(g, p, o)?,
    };
    (!said.contains(&name)).then_some(name)
}

/// "Pay [cost]?" asked of `p`, with what follows if they do or don't.
pub(crate) fn pay(
    g: &Game,
    p: PlayerId,
    cost: &Cost,
    then: &Effect,
    otherwise: &Effect,
    ctx: &Ctx,
) -> String {
    let paid = capitalize(&payment(g, p, cost, ctx));
    let mut s = String::new();
    let mut add = |lead: &str, e: &Effect, by: PlayerId| {
        if matches!(e, Effect::Noop) {
            return;
        }
        if let Some(t) = phrase(g, p, &[(e, by)], ctx) {
            let t = sentences(&format!("{lead}{t}"));
            if paid.len() + s.len() + t.len() < LONGEST {
                let end = if s.is_empty() || s.ends_with(['.', '"']) {
                    ""
                } else {
                    "."
                };
                s = format!("{s}{end} {t}");
            }
        }
    };
    add("If you do, ", then, ctx.controller);
    add("If you don't, ", otherwise, ctx.controller);
    if let (Effect::Noop, Effect::Noop, Some(t)) = (then, otherwise, g.asking.then(ctx)) {
        add("", &t.effect, t.by);
    }
    match unnamed(g, p, &format!("{paid}{s}"), ctx) {
        Some(about) => format!("{paid} for {about}?{s}"),
        None => format!("{paid}?{s}"),
    }
}

/// Which objects `p` chooses for `sel`: the instruction they're chosen for ("Return a land
/// you control to its owner's hand"), or the choice with what it's for ("Choose a nonland
/// card in P1's hand. P1 discards that card").
pub(crate) fn choose(g: &Game, p: PlayerId, sel: &Sel, ctx: &Ctx) -> String {
    let me = ctx.controller;
    let sel = &counted(g, sel, ctx);
    let one = g.asking.doing(ctx).filter(|e| choices(e) == 1);
    let one = one.map(|e| any_of_one(g, e, ctx).unwrap_or_else(|| counted(g, e, ctx)));
    let then = g.asking.then(ctx).filter(|t| t.chosen.is_some());
    // Players sacrifice what they chose among what they control themselves.
    let own = |t: &Then| Then {
        effect: t.effect.clone(),
        whole: None,
        by: p,
        ..*t
    };
    let own = then.filter(|t| sacrificed_by(g, p, t, sel, ctx)).map(own);
    let then = own.as_ref().or(then);
    let store = |v: Var| Effect::Store {
        var: v,
        sel: sel.clone(),
    };
    let said = if let Some(e) = &one {
        say(g, p, &[(e, me)], ctx)
    } else if let Some(e) = then
        .filter(|t| t.chosen == Some(PICK))
        .and_then(|t| done_to(&t.effect, sel))
    {
        // The objects each player chose are moved together.
        say(g, p, &[(&e, me)], ctx)
    } else {
        match then {
            Some(t) => with_what_follows(g, p, &store(t.chosen.unwrap_or(PICK)), then, ctx),
            None => say(g, p, &[(&store(PICK), me)], ctx),
        }
    };
    said.or_else(|| Some(format!("Choose {}", chosen(g, p, sel, ctx)?)))
        .unwrap_or_else(|| match name_of_source(g, p, ctx) {
            Some(n) => format!("Choose for {n}"),
            None => "Choose which ones".into(),
        })
        .trim_end_matches('.')
        .to_string()
}

/// Whether what `p` chooses for `sel` is sacrificed (`t`), and `p` controls all it's chosen
/// from.
fn sacrificed_by(g: &Game, p: PlayerId, t: &Then, sel: &Sel, ctx: &Ctx) -> bool {
    let (Effect::SacrificeObjects { what: Sel::Var(v) }, Sel::Choose { filter, .. }) =
        (&t.effect, sel)
    else {
        return false;
    };
    let from = g.eval_sel(&Sel::All(filter.clone()), ctx);
    let theirs = |o: ObjectId| g.obj(o).controller == p;
    t.chosen == Some(*v) && from.iter().all(|e| e.object().is_some_and(theirs))
}

/// The objects of the choice `sel` as `p`, who chooses, is told: "a nonland card in P1's
/// hand".
fn chosen(g: &Game, p: PlayerId, sel: &Sel, ctx: &Ctx) -> Option<String> {
    let sel = read_by(g, p, sel, ctx.controller, ctx)?;
    let what = Speaker::new(g, p, ctx, vec![]).say(&sel, |r, s| r.sel(s, Case::Obj))?;
    Some(what.strip_suffix(" of your choice").unwrap_or(&what).into())
}

/// Which cards `p` finds, from `least` to `most` of those that match `filter`: "Search:
/// choose up to two basic land cards".
pub(crate) fn search(
    g: &Game,
    p: PlayerId,
    filter: &Filter,
    (least, most): (usize, usize),
    ctx: &Ctx,
) -> String {
    let sel = Sel::Choose {
        chooser: you(p, ctx),
        filter: filter.clone(),
        count: Value::Const(most as i32),
        up_to: least < most,
        store: None,
    };
    match chosen(g, p, &sel, ctx) {
        Some(what) => format!("Search: choose {what}"),
        None => "Search: choose cards".into(),
    }
}

/// Which cards of `cands`, looked at, revealed or found, `p` takes for `step` (a
/// [`DigStep::Take`]): "Put a creature card from among them onto the battlefield".
pub(crate) fn take(g: &Game, p: PlayerId, step: &DigStep, cands: &[ObjectId], ctx: &Ctx) -> String {
    let mut step = step.clone();
    // "Your hand" is said of the hand of the player asked: another player's cards don't go
    // there.
    let mut elsewhere = false;
    if let DigStep::Take { count, to, .. } = &mut step {
        if let Some(n) = count.as_mut().filter(|n| !matches!(n, Value::Const(_))) {
            *n = Value::Const(g.eval_value(n, ctx).clamp(0, 999) as i32);
        }
        elsewhere = matches!(
            to.zone,
            ZoneKind::Hand | ZoneKind::Graveyard | ZoneKind::Library
        ) && !crate::dig_steps::in_place(to)
            && cands.iter().any(|c| g.obj(*c).owner != p);
    }
    let e = Effect::DigStep(Box::new(step));
    let said = match elsewhere {
        true => None,
        false => say(g, p, &[(&e, ctx.controller)], ctx),
    };
    match said {
        Some(s) => s.trim_end_matches('.').to_string(),
        None => "Choose cards to take".into(),
    }
}

/// The step of taking `count` of the cards looked at or found that match `filter`, for
/// [`take`].
pub(crate) fn taking(filter: &Filter, count: usize, up_to: bool, to: &Destination) -> DigStep {
    DigStep::Take {
        from: Sel::Var(vars::DUG),
        chooser: PlayerRef::You,
        filter: filter.clone(),
        each_of: vec![],
        count: Some(Value::Const(count as i32)),
        up_to,
        random: false,
        reveal: false,
        to: to.clone(),
    }
}

/// The name of `card`, which `p` may play, if they know it: also one exiled face down that
/// they may look at (CR 406.3).
pub(crate) fn playable_card(g: &Game, p: PlayerId, card: ObjectId) -> String {
    known_card(g, p, card).unwrap_or_else(|| "this card".into())
}

fn known_card(g: &Game, p: PlayerId, card: ObjectId) -> Option<String> {
    let hidden = || {
        let o = g
            .try_obj(card)
            .filter(|o| o.face_down && o.zone == Zone::Exile)?;
        let may = crate::facedown::can_look_at(g, p, card);
        o.card
            .as_ref()
            .filter(|_| may)
            .map(|c| c.front().chars.name.to_string())
    };
    object(g, p, card).or_else(hidden)
}

/// How a card is cast as an effect resolves, if not for its mana cost alone: "without paying its
/// mana cost", "and pay {3} rather than pay its mana cost" (an amount that depends on the spell is
/// given if it's the same in each of `ways`), "and pay {R}{R} in addition to its other costs",
/// "for {2} less".
fn how_cast(g: &Game, ways: &[CastOption], free: bool) -> String {
    let pays = |c: &Cost| cost_as_instruction(c).replace("this card's", "its");
    let mut how = String::new();
    if free {
        how = format!(" {}", crate::casting::FREE);
    } else if let Some(cost) = crate::permissions::resolution_alt_cost(g) {
        let mut each: Vec<String> = ways
            .iter()
            .filter_map(|w| w.alt_cost.as_ref())
            .map(pays)
            .collect();
        each.dedup();
        let cost = match &each[..] {
            [one] => one.clone(),
            _ => pays(&cost),
        };
        how = format!(" and {cost} rather than pay its mana cost");
    }
    if let Some(extra) = &g.resolution_extra_cost {
        how += &format!(" and {} in addition to its other costs", pays(extra));
    }
    match g.resolution_cost_reduction {
        0 => how,
        n => format!("{how} for {{{n}}} less"),
    }
}

/// Whether to cast `card`, in one of `ways`: "Cast Bonecrusher Giant without paying its mana
/// cost?", or by the name of the only spell it could be: "Cast Stomp ...?".
pub(crate) fn whether_to_cast(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    ways: &[CastOption],
    free: bool,
) -> String {
    let what = match (known_card(g, p, card), ways) {
        (Some(_), [way]) => crate::casting::name_as(g, card, way).to_string(),
        (Some(name), _) => name,
        (None, _) => "this card".into(),
    };
    format!("Cast {what}{}?", how_cast(g, ways, free))
}

/// Whether to play `card`, as a land (`land`) or cast in one of `ways`: "Play Shatterskull
/// Smashing without paying its mana cost?". If it can't be a land, or can only be one, the
/// question says so: "Cast Stomp ...?", "Play Shatterskull, the Hammer Pass?".
pub(crate) fn whether_to_play(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    land: bool,
    ways: &[CastOption],
    free: bool,
) -> String {
    match known_card(g, p, card) {
        _ if !land => whether_to_cast(g, p, card, ways, free),
        Some(_) if ways.is_empty() => {
            format!("Play {}?", g.land_face_characteristics(card).name)
        }
        name => {
            let what = name.unwrap_or_else(|| "this card".into());
            format!("Play {what}{}?", how_cast(g, ways, free))
        }
    }
}

/// What the serialized choice `c` is of, if it's of "any number of them": up to all of them.
fn any_number_of(c: &Json) -> Option<&Json> {
    let of = c.pointer("/filter/In")?;
    (c["up_to"] == json!(true) && c.pointer("/count/CountSel") == Some(of)).then_some(of)
}

/// `e`, done to "any number of them" as its controller chooses, where that's one object: an
/// offer to do it to that ("You may have Grizzly Bears phase out").
fn any_of_one(g: &Game, e: &Effect, ctx: &Ctx) -> Option<Effect> {
    fn find(j: &Json) -> Option<(&Json, &Json)> {
        match j {
            Json::Object(m) => match m.get("Choose").and_then(any_number_of) {
                Some(of) => Some((j, of)),
                None => m.values().find_map(find),
            },
            Json::Array(a) => a.iter().find_map(find),
            _ => None,
        }
    }
    let j = serde_json::to_value(e).ok()?;
    let (choice, of) = find(&j)?;
    let them = g.eval_sel(&Sel::deserialize(of).ok()?, ctx);
    let effect = replaced(e, choice, of).filter(|_| them.len() == 1)?;
    Some(Effect::May {
        who: PlayerRef::You,
        effect: Box::new(effect),
    })
}

/// `x`, with how many objects a player chooses as a number (it's known as they choose), and
/// without the condition that they weren't chosen before (those aren't offered).
fn counted<T: Clone + Serialize + DeserializeOwned>(g: &Game, x: &T, ctx: &Ctx) -> T {
    fn walk(g: &Game, j: &mut Json, ctx: &Ctx) {
        match j {
            Json::Object(m) => {
                m.values_mut().for_each(|x| walk(g, x, ctx));
                let Some(c) = m.get_mut("Choose").filter(|c| c.get("chooser").is_some()) else {
                    return;
                };
                // ("Any number of them" is said so.)
                if any_number_of(c).is_some() {
                    return;
                }
                let n = Value::deserialize(&c["count"]).map(|v| match v {
                    Value::Const(_) => None,
                    v => Some(g.eval_value(&v, ctx)),
                });
                if let Ok(Some(n @ 1..=99)) = n {
                    c["count"] = json!({ "Const": n });
                }
                if let Some(parts) = c.pointer_mut("/filter/And").and_then(Json::as_array_mut) {
                    let before = |f: &Json| f.pointer("/Not/In/Var").is_some();
                    if parts.iter().any(|f| !before(f)) {
                        parts.retain(|f| !before(f));
                    }
                }
            }
            Json::Array(a) => a.iter_mut().for_each(|x| walk(g, x, ctx)),
            _ => {}
        }
    }
    let Ok(mut j) = serde_json::to_value(x) else {
        return x.clone();
    };
    walk(g, &mut j, ctx);
    T::deserialize(&j).unwrap_or_else(|_| x.clone())
}

/// Asks `p` which of the `options` of an instruction, those named by `labels`, to follow.
pub(crate) fn ask_option_of(
    g: &mut Game,
    p: PlayerId,
    options: &[(String, Effect)],
    labels: Vec<String>,
    ctx: &Ctx,
) -> usize {
    let prompt = match labels.len() {
        0 | 1 => String::new(),
        _ => choose_one(g, p, options, ctx),
    };
    g.ask_option(p, ctx.source, &prompt, labels)
}

/// Which option of an instruction `p` chooses: the instruction ("Tap or untap Grizzly
/// Bears") if it can be put into words.
fn choose_one(g: &Game, p: PlayerId, options: &[(String, Effect)], ctx: &Ctx) -> String {
    let e = Effect::ChooseOne {
        who: you(p, ctx),
        options: options.to_vec(),
    };
    match say(g, p, &[(&e, ctx.controller)], ctx).filter(|s| s.len() <= LONGEST) {
        Some(s) => s.trim_end_matches('.').to_string(),
        None => match name_of_source(g, p, ctx) {
            Some(n) => format!("Choose one for {n}"),
            None => "Choose one of the options".into(),
        },
    }
}

/// `p` as the instructions of `ctx` name them.
fn you(p: PlayerId, ctx: &Ctx) -> PlayerRef {
    if p == ctx.controller {
        PlayerRef::You
    } else {
        PlayerRef::Player(p)
    }
}

/// `e` as said to `p`, and what follows after it if both fit.
fn with_what_follows(
    g: &Game,
    p: PlayerId,
    e: &Effect,
    then: Option<&Then>,
    ctx: &Ctx,
) -> Option<String> {
    let me = ctx.controller;
    let both = |t: &Then| {
        let lead = match t.if_anyone {
            None => return say(g, p, &[(e, me), (&t.effect, t.by)], ctx),
            Some(true) => "If a player does",
            Some(false) => "If no one does",
        };
        let then = phrase(g, p, &[(&t.effect, t.by)], ctx)?;
        let own = say(g, p, &[(e, me)], ctx)?;
        Some(format!("{own} {}", ended(&format!("{lead}, {then}"))))
    };
    then.and_then(both)
        .filter(|s| s.len() <= LONGEST)
        .or_else(|| say(g, p, &[(e, me)], ctx))
}

// ---------------------------------------------------------------------------
// Costs and other words
// ---------------------------------------------------------------------------

/// A cost as an instruction to the player `p` who pays it: "pay {2}", "sacrifice a
/// creature", "pay {1} and discard a card".
pub(crate) fn payment(g: &Game, p: PlayerId, cost: &Cost, ctx: &Ctx) -> String {
    // "You" in a cost is the player who pays it.
    let payer = crate::event_causes::payer_ctx(ctx, p);
    let read = read_by(g, p, cost, p, &payer);
    Speaker::new(g, p, &payer, vec![])
        .say(read.as_ref().unwrap_or(cost), |r, c| r.cost_as_payment(c))
        .map_or_else(|| "pay the cost".into(), |s| had(&s))
}

/// A cost as an instruction ("pay {2}", "sacrifice a creature"), whoever pays it.
pub fn cost_as_instruction(c: &Cost) -> String {
    if c.is_free() {
        return "pay {0}".into();
    }
    of_no_game(c, |r, c| r.cost_as_payment(c)).unwrap_or_else(|| "pay the cost".into())
}

/// A cost as the player who pays it is told: "Pay {2}", "Sacrifice a creature".
pub fn cost_to_pay(c: &Cost) -> String {
    capitalize(&cost_as_instruction(c))
}

/// A cost as printed: "{2}, Sacrifice a creature".
pub fn cost(c: &Cost) -> String {
    match (&c.mana, c.parts.is_empty()) {
        (None, true) => "{0}".into(),
        (Some(m), true) => m.to_string(),
        _ => of_no_game(c, |r, c| r.cost(c)).unwrap_or_else(|| match &c.mana {
            Some(m) => format!("{m} and another cost"),
            None => "a cost".into(),
        }),
    }
}

fn of_no_game<T>(x: &T, f: impl FnOnce(&mut Renderer<'_>, &T) -> String) -> Option<String> {
    let info = FaceInfo::default();
    let mut r = Renderer::new(&info);
    let s = plain(&f(&mut r, x), "this card");
    (r.gaps.is_empty() && whole(&s) && is_plain(&s)).then_some(s)
}

/// The question whether to pay the optional additional cost `name` (or how often, if it's
/// `repeatable`) of the spell `source`, or of splicing the card `source` onto a spell:
/// "Pay the optional kicker cost ({2}{R})?", "Reveal a Dragon card from your hand as an
/// additional cost?".
pub fn optional_cost(g: &Game, source: ObjectId, name: &str, repeatable: bool) -> String {
    let Some(spell) = g.try_obj(source) else {
        // Read again after the cast it was asked in was reversed (CR 734.1).
        return match repeatable {
            true => format!("How many times do you pay the {name} cost?"),
            false => format!("Pay the optional {name} cost?"),
        };
    };
    let own = crate::cost_choices::own_choices(&spell.chars)
        .into_iter()
        .find_map(|c| match c {
            CostChange::OptionalAdditionalCost { name: n, cost } if n == name => Some(cost),
            _ => None,
        });
    if let Some(c) = own {
        return format!("{} as an additional cost?", cost_to_pay(&c));
    }
    let keyword = crate::keyword_impls::optional_additional_costs(g, source)
        .into_iter()
        .find_map(|(n, c, _)| (n == name).then(|| format!("{name} cost ({})", cost(&c))));
    match (keyword, repeatable) {
        (Some(k), true) => format!("How many times do you pay the {k}?"),
        (Some(k), false) => format!("Pay the optional {k}?"),
        (None, _) if name == "splice" => {
            format!("Splice {} onto the spell?", spell.chars.name)
        }
        (None, _) if name == crate::kw::gift::GIFT => "Promise a gift to an opponent?".into(),
        // One another object offers: "pay 2 life (Defiler of Vigor)".
        (None, true) => format!("How much do you pay as an additional cost: {name}?"),
        (None, false) => format!("{} as an additional cost?", capitalize(name)),
    }
}

/// The words for a zone: "P1's graveyard", "exile".
pub fn zone(z: Zone) -> String {
    match z {
        Zone::Library(p) => format!("{p}'s library"),
        Zone::Hand(p) => format!("{p}'s hand"),
        Zone::Graveyard(p) => format!("{p}'s graveyard"),
        Zone::Battlefield => "the battlefield".into(),
        Zone::Stack => "the stack".into(),
        Zone::Exile => "exile".into(),
        Zone::Command => "the command zone".into(),
        Zone::Ante => "the ante zone".into(),
        Zone::Outside(p) => format!("{p}'s cards from outside the game"),
        Zone::Nowhere => "nowhere".into(),
    }
}

/// Zones of one player as `reader` is told: "your graveyard and library".
pub(crate) fn zones(reader: PlayerId, of: PlayerId, kinds: &[ZoneKind]) -> String {
    let names: Vec<String> = kinds
        .iter()
        .map(|k| match k {
            ZoneKind::Library => "library".into(),
            ZoneKind::Hand => "hand".into(),
            ZoneKind::Graveyard => "graveyard".into(),
            _ => "other zones".to_string(),
        })
        .collect();
    let whose = match of == reader {
        true => "your".into(),
        false => format!("{of}'s"),
    };
    format!("{whose} {}", join_list(&names, "and"))
}

/// Moving "it" to a zone: "put it into P1's graveyard", "exile it".
pub fn moved_to(z: Zone) -> String {
    match z {
        Zone::Exile => "exile it".into(),
        Zone::Battlefield | Zone::Stack => format!("put it onto {}", zone(z)),
        _ => format!("put it into {}", zone(z)),
    }
}

/// What a replacement effect does with a spell as it resolves: "Exile it instead".
pub fn moved_instead(z: Zone) -> String {
    capitalize(&format!("{} instead", moved_to(z)))
}

/// An ability of the object named `name`: "Rest in Peace: If a card ...".
pub fn ability(name: &str, text: &str) -> String {
    match text.contains('~') {
        true => format!("{name}: {}", text.replace('~', name)),
        false => format!("{name}: {text}"),
    }
}

/// Options for a choice among effects, each with its text, its source and its controller: the
/// last two are added to texts that would otherwise be identical (two Ravenous Slimes
/// controlled by different players), so the player can tell them apart. The player is named
/// and the object numbered as the agent protocol does (`P1`, the object id of observations),
/// so the answer is the same in a replay or a restored snapshot.
pub fn told_apart(options: &[(&str, Option<ObjectId>, PlayerId)]) -> Vec<String> {
    let option = |(text, source, p): &(&str, Option<ObjectId>, PlayerId)| {
        if options.iter().filter(|o| o.0 == *text).count() < 2 {
            return text.to_string();
        }
        match source {
            Some(s) => format!("{text} (controlled by {p}, object {})", s.0),
            None => format!("{text} (controlled by {p})"),
        }
    };
    options.iter().map(option).collect()
}

/// "Choose Khans or Dragons", for a choice of a word.
pub fn choose_word(words: &[String]) -> String {
    match words.len() {
        0..=6 => format!("Choose {}", join_list(words, "or")),
        _ => "Choose a word".into(),
    }
}

/// A step or phase: "draw step", "combat phase".
pub fn step(k: StepKind) -> &'static str {
    match k {
        StepKind::Untap => "untap step",
        StepKind::Upkeep => "upkeep step",
        StepKind::Draw => "draw step",
        StepKind::Main => "main phase",
        StepKind::Combat => "combat phase",
        StepKind::End => "end step",
        StepKind::Turn => "turn",
    }
}

/// How a spell is cast: "Flashback", "For its mana cost".
pub fn cast_method(m: &CastMethod) -> String {
    match m {
        CastMethod::Normal => "For its mana cost".into(),
        CastMethod::Free => "Without paying its mana cost".into(),
        CastMethod::Keyword(k) => k.name().into(),
        CastMethod::FaceDown(k) => format!("Face down ({})", k.name()),
        CastMethod::Alternative(_) => "Alternative cost".into(),
        CastMethod::Half(_) => "Another half or face".into(),
    }
}

/// One of the ways to cast `card`: "Cast Mulldrifter (Evoke {2}{U})".
pub(crate) fn cast_as(g: &Game, card: ObjectId, o: &CastOption) -> String {
    let name = match o.method {
        CastMethod::FaceDown(_) => g.characteristics_to_cast(card).name,
        _ => g.face_characteristics(card, o.face).name,
    };
    let mut way = cast_method(&o.method);
    if o.prototyped {
        let prototype = crate::keywords::KeywordKind::Prototype.name();
        way = format!("{prototype}, {way}");
    }
    match &o.alt_cost {
        Some(c) => format!("Cast {name} ({way} {})", cost(c)),
        None => format!("Cast {name} ({way})"),
    }
}

/// An object or player as `viewer` may see it named.
pub(crate) fn entity(g: &Game, viewer: PlayerId, e: Entity) -> String {
    match e {
        Entity::Player(p) if p == viewer => "you".into(),
        Entity::Player(p) => p.to_string(),
        Entity::Object(o) => object(g, viewer, o).unwrap_or_else(|| "a hidden card".into()),
    }
}

/// The texts of a decision: its prompt first (if it has one), then its options in words.
fn texts(d: &mut Decision) -> Vec<&mut String> {
    match d {
        Decision::ChooseModes { modes: v, .. }
        | Decision::ChooseCastingMethod { options: v, .. }
        | Decision::ChooseReplacement { options: v } => v.iter_mut().collect(),
        Decision::OptionalCost { name: s, .. }
        | Decision::ChooseTargets { text: s, .. }
        | Decision::YesNo { prompt: s, .. }
        | Decision::ChooseEntities { prompt: s, .. }
        | Decision::ChooseNumber { prompt: s, .. }
        | Decision::NameCard { prompt: s, .. } => vec![s],
        Decision::Order { prompt, items: v }
        | Decision::ChooseOption {
            prompt, options: v, ..
        } => std::iter::once(prompt).chain(v).collect(),
        Decision::Priority { .. }
        | Decision::Mulligan { .. }
        | Decision::PutOnBottom { .. }
        | Decision::ChooseX { .. }
        | Decision::Divide { .. }
        | Decision::DeclareAttackers { .. }
        | Decision::DeclareBlockers { .. }
        | Decision::AssignCombatDamage { .. }
        | Decision::Scry { .. }
        | Decision::Surveil { .. } => vec![],
    }
}

/// `d`, asked of `p`, with the name of its source where the text of an ability has "~".
pub(crate) fn named(g: &Game, p: PlayerId, mut d: Decision) -> Decision {
    let source = match &d {
        Decision::ChooseModes { source, .. } | Decision::ChooseTargets { source, .. } => {
            Some(*source)
        }
        Decision::YesNo { source, .. }
        | Decision::ChooseEntities { source, .. }
        | Decision::ChooseOption { source, .. }
        | Decision::ChooseNumber { source, .. } => *source,
        _ => None,
    };
    let mut marked = texts(&mut d);
    marked.retain(|s| s.contains('~'));
    if !marked.is_empty() {
        // An ability on the stack is its source's.
        let source = source
            .and_then(|s| match &g.try_obj(s)?.stack.as_ref()?.kind {
                StackKind::Activated { source, .. } | StackKind::Triggered { source, .. } => {
                    Some(*source)
                }
                StackKind::Spell => None,
            })
            .or(source);
        let name = name_of_source(g, p, &Ctx::new(source, p));
        for s in marked {
            *s = s.replace('~', name.as_deref().unwrap_or("this object"));
        }
    }
    d
}

/// A text of `d` that doesn't tell a player what they decide: one in the engine's own
/// notation, or a bare "Choose".
pub fn unreadable(d: &Decision) -> Option<String> {
    let mut d = d.clone();
    let bare = |s: &str| {
        let s = s.trim().trim_end_matches([':', '.', '?']);
        matches!(s, "" | "Choose" | "Choose one")
    };
    let found = texts(&mut d).into_iter().find(|s| !is_plain(s) || bare(s));
    found.map(|s| s.clone())
}

/// Whether `s` is a text for a player: no names of the engine's own data structures.
pub fn is_plain(s: &str) -> bool {
    if s.contains(['⟨', '⟩', '~', '\u{1}']) || s.contains("{alt:") || s.contains("{opt:") {
        return false;
    }
    let chars: Vec<char> = s.chars().collect();
    for i in 0..chars.len() {
        let before = i.checked_sub(1).map(|j| chars[j]);
        match chars[i] {
            // `Draw(`, `Sacrifice {`, `[Forest`: a value's name, or a list. ("card(s)".)
            '(' if before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                && chars.get(i + 1..i + 3) != Some(&['s', ')']) =>
            {
                return false;
            }
            '{' if before == Some(' ')
                && chars[..i - 1].last().is_some_and(|c| c.is_alphanumeric())
                && chars.get(i + 1) == Some(&' ') =>
            {
                return false;
            }
            '[' => return false,
            // `who: You`, `Some`-less `None`: fields are lower case with `: `, checked by
            // the braces around them; a path is `::`.
            ':' if chars.get(i + 1) == Some(&':') => return false,
            // `PayLife`: a capital inside a word.
            c if c.is_uppercase()
                && before.is_some_and(|b| b.is_lowercase())
                && !camel_name(&chars, i) =>
            {
                return false;
            }
            _ => {}
        }
    }
    true
}

/// The first parts of words with a capital inside that card texts have ("McDonald",
/// "MacCready", "DeLoria", "SeeD", "PuPu", "MagicCon", "RadAway").
const NAMES_BEGIN: [&str; 8] = ["Mc", "Mac", "De", "See", "Pu", "Magic", "Ask", "Rad"];

/// Whether the capital at `i` is inside a word cards have. (The engine's names begin with a
/// capital and join whole words: `PayLife`, `InZone`.)
fn camel_name(chars: &[char], i: usize) -> bool {
    let start = chars[..i]
        .iter()
        .rposition(|c| !c.is_alphanumeric())
        .map_or(0, |j| j + 1);
    let word: String = chars[start..]
        .iter()
        .take_while(|c| c.is_alphanumeric())
        .collect();
    let begin: String = chars[start..i].iter().collect();
    word.starts_with(char::is_lowercase) || word == "InGen" || NAMES_BEGIN.contains(&begin.as_str())
}

/// The printed text of the ability being performed, quoted.
fn printed(g: &Game, p: PlayerId, ctx: &Ctx) -> Option<String> {
    let on_stack = ctx
        .stack_obj
        .and_then(|o| g.try_obj(o))
        .and_then(|o| o.stack.as_ref())
        .and_then(|s| match &s.kind {
            StackKind::Activated { ability, .. } | StackKind::Triggered { ability, .. } => {
                Some(ability.text.to_string())
            }
            StackKind::Spell => None,
        });
    let text = on_stack.or_else(|| {
        let o = g.try_obj(ctx.source?)?;
        let uid = ctx.ability_uid;
        let a = o.chars.abilities.iter().find(|a| a.uid == uid)?;
        Some(a.text.to_string())
    })?;
    let me = name_of_source(g, p, ctx).unwrap_or_else(|| "this object".into());
    let s = plain(&text, &me);
    (!s.is_empty() && s.len() <= 2 * LONGEST).then(|| format!("\"{s}\""))
}

// ---------------------------------------------------------------------------
// Saying an instruction to a player
// ---------------------------------------------------------------------------

/// The instructions `said`, each with the player who performs it ("you" in it), as
/// sentences for `reader`, if they can be put into words.
fn say(g: &Game, reader: PlayerId, said: &[(&Effect, PlayerId)], ctx: &Ctx) -> Option<String> {
    Some(ended(&phrase(g, reader, said, ctx)?))
}

/// `s` as sentences: with a full stop, and capitals.
fn ended(s: &str) -> String {
    let end = if s.ends_with(['.', '"']) { "" } else { "." };
    sentences(&format!("{s}{end}"))
}

/// As [`say`], to go on a sentence with ("if you do, " ...).
fn phrase(g: &Game, reader: PlayerId, said: &[(&Effect, PlayerId)], ctx: &Ctx) -> Option<String> {
    let mut v = Vec::new();
    let choosing = said.iter().any(|(e, _)| choose_a_player(e));
    for (e, by) in said {
        // The player chosen the last time isn't the one these instructions choose.
        let unchosen = choosing
            .then(|| replaced(e, &json!(PlayerRef::ChosenOpponent), &json!(CHOSEN_LATER)))
            .flatten();
        v.push(read_by(
            g,
            reader,
            unchosen.as_ref().unwrap_or(e),
            *by,
            ctx,
        )?);
    }
    if v.iter().all(|e| matches!(e, Effect::Noop)) {
        return None;
    }
    let e = match v.len() {
        1 => v.pop()?,
        _ => Effect::Seq(v),
    };
    let mut set = Vec::new();
    stored(&e, &mut set);
    // "Each opponent" is each of the opponents of the player who performs it.
    let theirs = said
        .first()
        .filter(|(_, by)| *by != reader)
        .map(|(_, by)| format!("{by}'s"));
    Speaker::new(g, reader, ctx, set).say(&e, |r, e| {
        r.opponents_of = theirs;
        r.effect(e)
    })
}

/// The player chosen by the instructions said themselves: "that player", no one yet.
const CHOSEN_LATER: PlayerRef = PlayerRef::Var(vars::USER + 60_103);

/// Whether a player is chosen as `e` is performed ("choose an opponent").
fn choose_a_player(e: &Effect) -> bool {
    match e {
        Effect::Choose { kind, .. } => matches!(kind, ChoiceKind::Opponent | ChoiceKind::Player),
        Effect::Seq(v) => v.iter().any(choose_a_player),
        _ => false,
    }
}

/// The first letter of each sentence as a capital.
fn sentences(s: &str) -> String {
    s.split(". ").map(capitalize).collect::<Vec<_>>().join(". ")
}

/// The variables `e` sets itself: what they hold before it is about something else.
fn stored(e: &Effect, out: &mut Vec<Var>) {
    match e {
        Effect::Store { var, sel } => {
            out.push(*var);
            if let Sel::Choose { store: Some(v), .. } = sel {
                out.push(*v);
            }
        }
        Effect::StoreValue { var, .. } => out.push(*var),
        Effect::Seq(v) => {
            for x in v {
                stored(x, out);
            }
            // "it", in the instructions after the first, is what that one acted on, unless
            // the first is about an "it" too.
            if v.len() > 1 {
                let own = [
                    vars::IT,
                    vars::CREATED,
                    vars::REVEALED,
                    vars::DAMAGED,
                    vars::SACRIFICED,
                    crate::discard_rules::DISCARDED,
                ];
                out.extend(own.into_iter().filter(|x| !mentions(&v[0], *x)));
            }
        }
        Effect::May { effect, .. }
        | Effect::AsPlayer { effect, .. }
        | Effect::ForEachPlayer { effect, .. }
        | Effect::ForEach { effect, .. } => stored(effect, out),
        Effect::If {
            then, otherwise, ..
        }
        | Effect::PayOptional {
            then, otherwise, ..
        } => {
            stored(then, out);
            stored(otherwise, out);
        }
        _ => {}
    }
}

/// `x`, (part of) an instruction the player `by` performs, as `reader` reads it: "you" is
/// `reader`, and `by` is named if that's someone else.
fn read_by<T: Serialize + DeserializeOwned>(
    g: &Game,
    reader: PlayerId,
    x: &T,
    by: PlayerId,
    ctx: &Ctx,
) -> Option<T> {
    let mut ctx = ctx.clone();
    ctx.controller = by;
    let mut root = serde_json::to_value(x).ok()?;
    on_their_turn(g, &mut root, &ctx);
    decide(g, &mut root, &ctx);
    let of_others = performed_by_others(g, reader, &mut root, &ctx);
    let mut paths = instructions(&root);
    paths.retain(|p| !within(p, &of_others));
    let valid = |j: &Json| T::deserialize(j).is_ok();
    let opponents: Vec<PlayerId> = g
        .players_in_game()
        .into_iter()
        .filter(|q| g.are_opponents(by, *q))
        .collect();
    // (Before anything is reworded: the player next to "you" is another one for `by`.)
    let is_reader = |path: &&String| {
        let who = root.pointer(path).map(PlayerRef::deserialize);
        who.and_then(Result::ok).is_some_and(|p| {
            !matches!(p, PlayerRef::You) && known_player(g, &p, path, &ctx) == Some(reader)
        })
    };
    let readers: Vec<String> = paths.iter().filter(is_reader).cloned().collect();
    for path in paths {
        let Some(node) = root.pointer(&path) else {
            continue;
        };
        let new: Vec<Json> = match node {
            Json::String(s) if by != reader => match s.as_str() {
                "You" => vec![json!({ "Player": by }), json!({ "Is": by })],
                "Opponent" | "NotYou" | "EachOpponent" | "EachOtherPlayer"
                    if opponents == [reader] =>
                {
                    vec![json!("You")]
                }
                _ => vec![],
            },
            // The one who sacrifices is named: "sacrifice ~" is said to the reader.
            Json::Object(m) if by != reader && m.contains_key("SacrificeObjects") => {
                vec![json!({ "AsPlayer": { "who": { "Player": by }, "effect": node } })]
            }
            // So is the one who looks at a hand; "you" in what they do is them, not the
            // reader whose hand it is ("P0 looks at your hand").
            Json::Object(m) if by != reader && m.contains_key("LookAtHand") => {
                let mut looks = node.clone();
                if looks["LookAtHand"]["who"] == json!("You") {
                    looks["LookAtHand"]["who"] = json!({ "Player": reader });
                }
                vec![json!({ "AsPlayer": { "who": { "Player": by }, "effect": looks } })]
            }
            _ => vec![],
        };
        let new = if !new.is_empty() {
            new
        } else if readers.contains(&path) {
            vec![json!("You")]
        } else {
            continue;
        };
        for n in new {
            let Some(old) = root.pointer_mut(&path).map(|x| std::mem::replace(x, n)) else {
                break;
            };
            if valid(&root) {
                break;
            }
            if let Some(x) = root.pointer_mut(&path) {
                *x = old;
            }
        }
    }
    T::deserialize(&root).ok()
}

/// Reads the instructions of `root` that name the player who performs them ("that player
/// ...") for that player, not for the one who performs the whole ("you" in them is that
/// player): what `reader` performs is said to them, without the name, and so is the delayed
/// trigger a player makes, which has no word for who made it ("at the beginning of the next
/// end step, ..."). The rest stay instructions for their player, in which the renderer says
/// "they" for "you". Returns the JSON pointers of what is read then.
fn performed_by_others(g: &Game, reader: PlayerId, root: &mut Json, ctx: &Ctx) -> Vec<String> {
    let mut read: Vec<String> = Vec::new();
    // Outer ones first.
    for path in instructions(root).into_iter().rev() {
        if within(&path, &read) {
            continue;
        }
        let Some(inner) = root.pointer(&path).and_then(|n| n.get("AsPlayer")) else {
            continue;
        };
        let (Ok(who), Ok(effect)) = (
            PlayerRef::deserialize(&inner["who"]),
            Effect::deserialize(&inner["effect"]),
        ) else {
            continue;
        };
        let said = known_player(g, &who, &path, ctx)
            .filter(|q| *q == reader || matches!(effect, Effect::DelayedTrigger { .. }))
            .and_then(|q| read_by(g, reader, &effect, q, ctx))
            .and_then(|e| serde_json::to_value(e).ok());
        match (said, root.pointer_mut(&path)) {
            (Some(said), Some(node)) => {
                *node = said;
                read.push(path);
            }
            _ => read.push(format!("{path}/AsPlayer/effect")),
        }
    }
    read
}

/// Says in what happens "during [player]'s next turn" who "that player" is, if that's known.
fn on_their_turn(g: &Game, root: &mut Json, ctx: &Ctx) {
    for path in instructions(root) {
        let Some(node) = root.pointer(&path).and_then(|n| n.get("DuringNext")) else {
            continue;
        };
        let (Ok(who), Ok(effect)) = (
            PlayerRef::deserialize(&node["who"]),
            Effect::deserialize(&node["effect"]),
        ) else {
            continue;
        };
        let said = known_player(g, &who, &path, ctx)
            .map(|q| json!(PlayerRef::Player(q)))
            .and_then(|q| replaced(&effect, &json!(PlayerRef::Iterated), &q));
        let effect = root.pointer_mut(&format!("{path}/DuringNext/effect"));
        if let (Some(said), Some(effect)) = (said, effect) {
            *effect = json!(said);
        }
    }
}

/// Which player `who`, in the instruction at the JSON pointer `path`, is, if that's one
/// player and known.
fn known_player(g: &Game, who: &PlayerRef, path: &str, ctx: &Ctx) -> Option<PlayerId> {
    // "Each player" of the instruction itself isn't anyone yet.
    let unknown = path.contains("/ForEachPlayer/effect") && of_each_player(who);
    match g.eval_players(who, ctx)[..] {
        [q] if !unknown && !names_several(who) => Some(q),
        _ => None,
    }
}

/// Leaves of the instructions of `root` that depend on who a player is ("you draw a card if an
/// opponent created a token this way") only those that apply, where that player is known; and
/// so of what happens "if a player does", the first of those who may.
fn decide(g: &Game, root: &mut Json, ctx: &Ctx) {
    let mut decided = false;
    for path in instructions(root) {
        let Some(node) = root.pointer(&path).and_then(|n| n.get("If")) else {
            continue;
        };
        let applies = match Condition::deserialize(&node["cond"]) {
            Ok(Condition::PlayerMatches(who, f)) => known_player(g, &who, &path, ctx)
                .filter(|_| says_who(&f))
                .map(|p| g.player_filter_matches(&f, p, ctx)),
            // Whether a player did already is noted by what happens as the first of them does.
            Ok(c @ Condition::Compare(Value::Var(v), _, Value::Const(_))) => {
                let known = ctx.nums.contains_key(&v) && !set_before(root, &path, v);
                (known && sets(&node["then"], v)).then(|| g.eval_cond(&c, ctx))
            }
            _ => None,
        };
        let Some(applies) = applies else {
            continue;
        };
        let said = node[if applies { "then" } else { "otherwise" }].clone();
        if let Some(node) = root.pointer_mut(&path) {
            *node = said;
            decided = true;
        }
    }
    // What does nothing isn't an instruction to a player.
    fn without_noops(j: &mut Json) {
        match j {
            Json::Object(m) => {
                if let Some(Json::Array(v)) = m.get_mut("Seq") {
                    let noop = json!(Effect::Noop);
                    if v.iter().any(|e| *e != noop) {
                        v.retain(|e| *e != noop);
                    }
                }
                m.values_mut().for_each(without_noops);
            }
            Json::Array(a) => a.iter_mut().for_each(without_noops),
            _ => {}
        }
    }
    if decided {
        without_noops(root);
    }
}

/// Whether the serialized instruction `e` sets the variable `v`.
fn sets(e: &Json, v: Var) -> bool {
    Effect::deserialize(e).is_ok_and(|e| {
        let mut set = Vec::new();
        stored(&e, &mut set);
        set.contains(&v)
    })
}

/// Whether `root` may set `v` before it comes to its instruction at the JSON pointer `path`.
fn set_before(root: &Json, path: &str, v: Var) -> bool {
    let mut node = root;
    let mut at = path.split('/').skip(1);
    while let (Some(kind), Some(part)) = (at.next(), at.next()) {
        let Some(inner) = node.pointer(&format!("/{kind}/{part}")) else {
            return true;
        };
        let before = match (kind, part) {
            ("Seq", i) => (node["Seq"].as_array().into_iter().flatten())
                .take(i.parse().unwrap_or(usize::MAX))
                .any(|e| sets(e, v)),
            ("PayOptional" | "If", "then" | "otherwise") | ("May" | "AsPlayer", "effect") => false,
            _ => true,
        };
        if before {
            return true;
        }
        node = inner;
    }
    false
}

/// Whether `f` is only about who a player is to another.
fn says_who(f: &PlayerFilter) -> bool {
    match f {
        PlayerFilter::Any
        | PlayerFilter::Is(_)
        | PlayerFilter::You
        | PlayerFilter::Opponent
        | PlayerFilter::NotYou => true,
        PlayerFilter::Not(f) => says_who(f),
        PlayerFilter::And(v) | PlayerFilter::Or(v) => v.iter().all(says_who),
        _ => false,
    }
}

/// The nodes ([`nodes`]) of the instructions `root` themselves: "you" in an ability they give
/// or a token has is whoever controls that permanent.
fn instructions(root: &Json) -> Vec<String> {
    let mut paths = Vec::new();
    nodes(root, String::new(), &mut paths);
    let ability = |p: &&String| {
        let node = root.pointer(p.as_str());
        node.is_some_and(|n| n.get("uid").is_some() && n.get("kind").is_some())
    };
    let abilities: Vec<String> = paths.iter().filter(ability).cloned().collect();
    paths.retain(|p| !within(p, &abilities));
    paths
}

/// Whether the node at the JSON pointer `path` is one of `nodes`, or in one.
fn within(path: &str, nodes: &[String]) -> bool {
    let rest = nodes.iter().filter_map(|n| path.strip_prefix(n.as_str()));
    rest.into_iter().any(|r| r.is_empty() || r.starts_with('/'))
}

/// The JSON pointers of the nodes of `j`, inner ones first.
fn nodes(j: &Json, at: String, out: &mut Vec<String>) {
    match j {
        Json::Object(m) => {
            for (k, x) in m {
                let k = k.replace('~', "~0").replace('/', "~1");
                nodes(x, format!("{at}/{k}"), out);
            }
        }
        Json::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                nodes(x, format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
    if matches!(j, Json::Object(_) | Json::String(_)) {
        out.push(at);
    }
}

/// Whether `p` is worded as a group ("each opponent") rather than as a player.
fn names_several(p: &PlayerRef) -> bool {
    matches!(
        p,
        PlayerRef::EachPlayer
            | PlayerRef::EachOpponent
            | PlayerRef::EachOtherPlayer
            | PlayerRef::Each(_)
            | PlayerRef::NoSinglePlayer
    )
}

/// The renderer for a text `reader` reads.
struct Speaker<'a> {
    names: Names<'a>,
    info: FaceInfo,
    me: String,
}

impl<'a> Speaker<'a> {
    fn new(g: &'a Game, reader: PlayerId, ctx: &Ctx, set: Vec<Var>) -> Speaker<'a> {
        let me = name_of_source(g, reader, ctx);
        let info = match ctx
            .source
            .and_then(|s| g.try_obj(s))
            .filter(|_| me.is_some())
        {
            Some(o) => FaceInfo::of_object(&o.chars),
            None => FaceInfo::default(),
        };
        let mut ctx = ctx.clone();
        ctx.controller = reader;
        Speaker {
            names: Names {
                g,
                ctx,
                reader,
                set,
            },
            info,
            me: me.unwrap_or_else(|| "this permanent".into()),
        }
    }

    /// `x` as `f` renders it, in plain words; `None` if some of it can't be put into words.
    fn say<T>(&self, x: &T, f: impl FnOnce(&mut Renderer<'_>, &T) -> String) -> Option<String> {
        let mut r = Renderer::naming(&self.info, &self.names);
        let s = offered(&plain(&f(&mut r, x), &self.me));
        (r.gaps.is_empty() && whole(&s) && is_plain(&s)).then_some(s)
    }
}

/// The names of what an ability refers to, as `reader` may know them.
struct Names<'a> {
    g: &'a Game,
    /// The ability's context, with `reader` as "you".
    ctx: Ctx,
    reader: PlayerId,
    /// Variables the instruction sets itself.
    set: Vec<Var>,
}

impl Names<'_> {
    fn player_name(&self, p: PlayerId) -> String {
        if p == self.reader {
            "you".into()
        } else {
            p.to_string()
        }
    }

    /// Up to three by name, more by number ("those 5 cards").
    fn all(&self, found: &[Entity]) -> Option<String> {
        if let [Entity::Object(o)] = found {
            if self.ctx.source == Some(*o) {
                return Some("~".into());
            }
        }
        let mut names = Vec::new();
        for e in found {
            match e {
                Entity::Player(p) => names.push(self.player_name(*p)),
                Entity::Object(o) => match object(self.g, self.reader, *o) {
                    Some(n) => names.push(n),
                    None if found.len() == 1 => return None,
                    None => {}
                },
            }
        }
        if names.len() == found.len() && names.len() <= 3 {
            return Some(join_list(&names, "and"));
        }
        let zones: Vec<Zone> = found
            .iter()
            .filter_map(|e| e.object())
            .map(|o| self.g.obj(o).zone)
            .collect();
        let noun = if zones.is_empty() {
            "players"
        } else if zones.iter().all(|z| *z == Zone::Battlefield) {
            "permanents"
        } else if zones.iter().all(|z| *z == Zone::Stack) {
            "spells"
        } else {
            "cards"
        };
        Some(format!("those {} {noun}", number_word(found.len() as i32)))
    }
}

impl Names<'_> {
    /// Whether `p` is the owner or controller of something the instruction names itself, which
    /// is nothing yet: what will be exiled or chosen.
    fn of_nothing_yet(&self, p: &PlayerRef) -> bool {
        let (PlayerRef::OwnerOf(s) | PlayerRef::ControllerOf(s)) = p else {
            return false;
        };
        let said = format!("{s:?}");
        self.set.iter().any(|v| said.contains(&format!("Var({v})")))
            || matches!(**s, Sel::Var(_)) && self.g.eval_sel(s, &self.ctx).is_empty()
    }
}

impl Naming for Names<'_> {
    fn selection(&self, s: &Sel) -> Option<String> {
        match s {
            Sel::Players(p) => return self.player(p),
            Sel::Var(v) if self.set.contains(v) => return None,
            Sel::Target(_)
            | Sel::AllTargets
            | Sel::Var(_)
            | Sel::TriggerObject
            | Sel::TriggerLki
            | Sel::TriggerOtherObject
            | Sel::TriggerObjects
            | Sel::TriggerPlayer
            | Sel::TriggerSpell
            | Sel::TriggerSpellTargets
            | Sel::AttachedTo
            | Sel::HostOf(_)
            | Sel::Linked
            | Sel::LinkedNoted
            | Sel::CreatorLinked
            | Sel::NotedCard => {}
            _ => return None,
        }
        let found = self.g.eval_sel(s, &self.ctx);
        match (s, found.as_slice()) {
            // A target that's gone.
            (Sel::Target(_) | Sel::AllTargets, []) => Some("it".into()),
            (_, []) => None,
            _ => self.all(&found).or_else(|| {
                // One the reader can't see.
                matches!(s, Sel::Target(_)).then(|| "it".into())
            }),
        }
    }

    fn player(&self, p: &PlayerRef) -> Option<String> {
        if matches!(p, PlayerRef::You) || names_several(p) {
            return None;
        }
        if matches!(p, PlayerRef::Var(v) if self.set.contains(v)) {
            return None;
        }
        if self.of_nothing_yet(p) {
            return None;
        }
        let found = self.g.eval_players(p, &self.ctx);
        match found.as_slice() {
            [] => Some("that player".into()),
            v => {
                let names: Vec<String> = v.iter().map(|q| self.player_name(*q)).collect();
                Some(join_list(&names, "and"))
            }
        }
    }

    fn comes_anew(&self, s: &Sel) -> bool {
        // (An ability on the stack isn't what it moves.)
        matches!(s, Sel::This)
            && self.g.eval_sel(s, &self.ctx).iter().any(|e| {
                let zone = e.object().map(|o| self.g.obj(o).zone);
                matches!(zone, Some(Zone::Stack | Zone::Hand(_) | Zone::Library(_)))
            })
    }

    fn relation(&self, r: PlayerRel) -> Option<String> {
        if matches!(
            r,
            PlayerRel::You
                | PlayerRel::Opponent
                | PlayerRel::Any
                | PlayerRel::NotYou
                | PlayerRel::Teammate
        ) {
            return None;
        }
        let found: Vec<PlayerId> = self
            .g
            .players_in_game()
            .into_iter()
            .filter(|p| self.g.player_rel_matches(r, *p, &self.ctx))
            .collect();
        match found.as_slice() {
            [p] => Some(self.player_name(*p)),
            _ => None,
        }
    }
}

/// The name of an object `viewer` may see, with its id if another object in its zone has
/// the same name (or had: "for each land destroyed this way, ... unless its controller pays
/// {2}" asks about lands that have left the battlefield).
fn object(g: &Game, viewer: PlayerId, id: ObjectId) -> Option<String> {
    let o = g.try_obj(id)?;
    let seen = crate::player_control::can_see(g, viewer, id) || crate::reveal::is_revealed(g, id);
    if o.face_down || !seen || o.chars.name.is_empty() {
        return None;
    }
    let name = &o.chars.name;
    let same = |x: &GameObject| x.id != id && x.chars.name == *name && !x.face_down;
    let shared = if o.zone == Zone::Nowhere {
        false
    } else if g.is_live(id) {
        g.zone_objects(o.zone).into_iter().any(|x| same(g.obj(x)))
    } else {
        (g.objects.iter()).any(|x| x.zone == o.zone && !g.is_live(x.id) && same(x))
    };
    Some(if shared {
        format!("{name} {id}")
    } else {
        name.to_string()
    })
}

/// The name of the object whose ability `ctx` performs, if `viewer` may see it.
fn name_of_source(g: &Game, viewer: PlayerId, ctx: &Ctx) -> Option<String> {
    let o = g.try_obj(ctx.source?)?;
    let seen = !o.face_down
        && (matches!(o.kind, ObjKind::Token | ObjKind::SpellCopy)
            || crate::player_control::can_see(g, viewer, o.id)
            || !matches!(o.zone, Zone::Hand(_) | Zone::Library(_) | Zone::Outside(_)));
    let name = match &ctx.source_lki {
        Some(c) if o.zone != Zone::Battlefield => c.name.to_string(),
        _ => o.chars.name.to_string(),
    };
    (seen && !name.is_empty()).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The engine's own notation (its data structures printed for debugging, the renderer's
    /// marks for text it couldn't say) isn't a text for a player.
    #[test]
    fn the_engines_notation_isnt_plain() {
        for s in [
            "Pay PayLife(Const(1))?",
            "You may: Draw { who: You, n: Const(1) }",
            "Pay [Tap, Sacrifice(1)]?",
            "Choose Type(Creature)",
            "Cast Flashback(Cost)",
            "mtg_engine::ability::Effect",
            "Move InGraveyard",
            "Choose ⟨a selection⟩",
            "Sacrifice ~",
            "{alt:Draw|You draw} a card",
        ] {
            assert!(!is_plain(s), "{s}");
        }
        for s in [
            "You may sacrifice an artifact or creature. If you do, draw two cards.",
            "Pay {1}{R}? If you don't, counter Lightning Bolt.",
            "Choose 2 card(s) to discard",
            "Cast Erase (Not the Urza's Legacy One) without paying its mana cost?",
            "Cast Mulldrifter (Evoke {2}{U})",
            "Return Sokka and MacCready to P1's hand",
            "Choose a creature: Phyrexian Rager #12",
            "Station 12+ | {G}, {T}: Add {G} for each creature you control.",
        ] {
            assert!(is_plain(s), "{s}");
        }
    }

    /// A question that names nothing it's about tells the player nothing, nor does an option
    /// in the engine's notation.
    #[test]
    fn a_question_says_what_it_decides() {
        let asks = |prompt: &str, options: &[&str]| {
            unreadable(&Decision::ChooseOption {
                source: None,
                prompt: prompt.into(),
                options: options.iter().map(|s| s.to_string()).collect(),
            })
        };
        for bare in ["Choose", "Choose one", "Choose:", " "] {
            assert_eq!(asks(bare, &["Draw a card"]), Some(bare.to_string()));
        }
        assert_eq!(
            asks("Choose one for Shock", &["Draw a card", "PayLife(2)"]),
            Some("PayLife(2)".to_string())
        );
        assert_eq!(
            asks("Choose one for Shock", &["Draw a card", "Pay 2 life"]),
            None
        );
    }
}
