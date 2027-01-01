//! Libraries, casting and permissions, round 7 (`docs/agents/items/cards7-libraries.md`):
//!
//! - "the owner of [target] draws N cards, then shuffles that creature into their library"
//!   (Unification);
//! - "you put that card onto the battlefield under your control and lose life equal to ..."
//!   (Jhoira, Weatherlight Corsair);
//! - "you may pay that much life" (Niv-Mizzet, Ghost Counsel);
//! - spells cast as an effect resolves: "you may cast a spell from their hand" (Kuroki,
//!   Thief of Talents), "if they do, you copy that spell" (Cmdr. Troi, Outgoing Empath),
//!   "for each player, you may cast a card that player milled this way" (The Ur-Sphinx),
//!   "then they may cast a spell from among those cards" (Itazura, Lingering Wick);
//! - "choose target spell .... That player may ..." (Brazen Bluff);
//! - an ability given to a card in exile, activated from there (Q, Stacking the Deck);
//! - cards two players exile face down, played by the player who exiled each (Vulcan
//!   Mind-Meld);
//! - "for each of those permanents, choose a different opponent" (Dack Fayden, Helping Hand);
//! - "exile the top card of two target players' libraries" (Mohiam, Imperial Truthsayer);
//! - "for each player who controlled a permanent destroyed this way, search your library for
//!   ..." (Shai-Hulud): one search for that many cards.

use super::choice_grammar_players::{CHOSEN_PLAYER, HIGHEST_NUMBER_CHOSEN};
use super::oracle_hardening_referents::{is_no_player_referent, no_player_referent};
use super::{AbilityPattern, EffectPattern, FollowupPattern};
use crate::ability::*;
use crate::choices::HIGHEST_NUMBER;
use crate::oracle::effects::{parse_clause, parse_sentence, Builder};
use crate::oracle::phrases::{end, parse_number, parse_object_phrase, parse_target};
use crate::oracle::CompileContext;
use crate::procedures::Procedure;
use crate::types::CardType;
use crate::zones::MAY_LOOK_AT_EXILED;

/// Performs `f`, undoing what it did to the builder if it fails.
fn attempt<T>(b: &mut Builder, f: impl FnOnce(&mut Builder) -> Option<T>) -> Option<T> {
    let saved = (
        b.targets.len(),
        b.it.clone(),
        b.it_player.clone(),
        b.named.len(),
    );
    let out = f(b);
    if out.is_none() {
        b.targets.truncate(saved.0);
        b.it = saved.1;
        b.it_player = saved.2;
        b.named.truncate(saved.3);
    }
    out
}

/// The last instruction of an effect, looking into sequences.
fn last(e: &Effect) -> &Effect {
    match e {
        Effect::Seq(v) => v.last().map_or(e, last),
        e => e,
    }
}

/// Appends an instruction to the previous ones.
fn append(prev: &mut Effect, e: Effect) {
    let old = std::mem::take(prev);
    *prev = Effect::seq(vec![old, e]);
}

/// "the owner of up to one target creature draws two cards, then shuffles that creature
/// into their library": the owner does both, in that order; without a target nobody does
/// anything (Unification's ruling).
fn owner_draws_then_shuffles(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("the owner of ")?;
    let (spec, tail) = parse_target(r)?;
    if !matches!(spec.max, Value::Const(1)) || !matches!(spec.what, TargetKind::Object(_)) {
        return None;
    }
    let (n, tail) = parse_number(tail.trim_start().strip_prefix("draws ")?)?;
    let n = match n {
        Value::Const(n) => Value::c(n),
        _ => return None,
    };
    let noun = tail
        .trim_start()
        .trim_start_matches("cards")
        .strip_prefix(", then shuffles that ")?
        .strip_suffix(" into their library")?;
    // "that creature" is the target.
    let phrase = &r[..r.len() - r.split_once(" draws ")?.1.len() - " draws ".len()];
    if !phrase.ends_with(&format!(" {noun}")) {
        return None;
    }
    let slot = b.add_target(spec, phrase);
    let what = Sel::Target(slot);
    let owner = PlayerRef::OwnerOf(Box::new(what.clone()));
    b.it = what.clone();
    b.it_player = owner.clone();
    Some(Effect::AsPlayer {
        who: owner.clone(),
        effect: Box::new(Effect::seq(vec![
            Effect::Draw {
                who: PlayerRef::You,
                n,
            },
            Effect::ShuffleIntoLibrary {
                what,
                library: owner,
            },
        ])),
    })
}

inventory::submit! { EffectPattern { name: "libraries 7: the owner of [target] draws N cards, then shuffles it into their library", priority: 90, parse: owner_draws_then_shuffles } }

/// "you put that card onto the battlefield under your control and lose life equal to that
/// permanent's mana value": the subject of both instructions is "you".
fn you_put_and_lose(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (first, second) = l.split_once(" and lose life equal to ")?;
    if !first.starts_with("you put ") || second.contains(" and ") {
        return None;
    }
    attempt(b, |b| {
        parse_clause(&format!("{first} and you lose life equal to {second}"), b)
    })
}

inventory::submit! { EffectPattern { name: "libraries 7: you put [a card] onto the battlefield and lose life equal to", priority: 90, parse: you_put_and_lose } }

/// "you may pay that much life" (the life or damage the trigger event is about, with no
/// instruction before it that could give another amount): "if you do" is whether it was
/// paid (CR 118.12, 119.4).
fn may_pay_that_much_life(l: &str, b: &mut Builder) -> Option<Effect> {
    const PAY: &str = "you may pay that much life";
    const AMOUNTS: [&str; 5] = [
        "gain life",
        "gains life",
        "lose life",
        "loses life",
        "damage",
    ];
    let first = |b: &Builder| {
        b.sentences == 0
            && crate::oracle::raw_text()
                .to_lowercase()
                .contains(&format!(", {PAY}"))
    };
    (end(l) == PAY && super::value_results::triggers_on(b, &AMOUNTS) && first(b)).then(|| {
        Effect::PayOptional {
            who: PlayerRef::You,
            cost: Cost::free().with(CostPart::PayLife(Value::EventAmount)),
            then: Box::new(Effect::Noop),
            otherwise: Box::new(Effect::Noop),
        }
    })
}

inventory::submit! { EffectPattern { name: "libraries 7: you may pay that much life", priority: 90, parse: may_pay_that_much_life } }

/// "you may cast a [quality] spell from their hand without paying its mana cost": as the
/// effect resolves (CR 608.2g), from the hand of the player the text is about.
fn cast_from_their_hand(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l)
        .strip_prefix("you may cast ")?
        .strip_suffix(" from their hand without paying its mana cost")
        .or_else(|| {
            end(l)
                .strip_prefix("you may cast ")?
                .strip_suffix(" from that player's hand without paying its mana cost")
        })?;
    let noun = r
        .strip_prefix("a ")
        .or_else(|| r.strip_prefix("an "))?
        .strip_suffix("spell")?;
    let mut fs = vec![Filter::InZone(ZoneKind::Hand)];
    let whose = super::value_results::their_rel(b)?;
    if matches!(whose, PlayerRel::You) {
        return None;
    }
    fs.push(Filter::OwnedBy(whose));
    fs.push(Filter::not(Filter::Type(CardType::Land)));
    if !noun.is_empty() {
        let card = format!("{noun}card");
        let (f, _, tail) = parse_object_phrase(&card)?;
        if !tail.trim().is_empty() {
            return None;
        }
        fs.push(f);
    }
    Some(cast_one_of(PlayerRef::You, Filter::and(fs)))
}

inventory::submit! { EffectPattern { name: "libraries 7: you may cast a spell from their hand without paying its mana cost", priority: 90, parse: cast_from_their_hand } }

/// `who` may cast one of the cards matching `f` without paying its mana cost (choosing
/// none is not casting one).
fn cast_one_of(who: PlayerRef, f: Filter) -> Effect {
    Effect::CastCard {
        who: who.clone(),
        what: Sel::Choose {
            chooser: who,
            filter: f,
            count: Value::c(1),
            up_to: true,
            store: None,
        },
        free: true,
        optional: false,
    }
}

/// Whether the effect ends with another player casting a spell.
fn ends_with_their_cast(e: &Effect) -> bool {
    match last(e) {
        Effect::AsPlayer { effect, .. } => match last(effect) {
            Effect::CastCard { .. } => true,
            Effect::May { effect, .. } => matches!(last(effect), Effect::CastCard { .. }),
            _ => false,
        },
        Effect::CastCard { who, .. } => !matches!(who, PlayerRef::You),
        _ => false,
    }
}

/// "if they do, you copy that spell": the spell the player cast as the effect resolved
/// (CR 400.7h, 707.10). Its new targets are the next sentence.
fn if_they_do_you_copy(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    if !matches!(
        end(l),
        "if they do, you copy that spell"
            | "if they do, copy that spell"
            | "if they do, you copy it"
            | "if they do, copy it"
    ) || !ends_with_their_cast(prev)
    {
        return false;
    }
    append(
        prev,
        Effect::If {
            cond: Condition::PrevHappened,
            then: Box::new(Effect::CopySpell {
                what: Sel::Var(vars::IT),
                count: Value::c(1),
                new_targets: false,
            }),
            otherwise: Box::new(Effect::Noop),
        },
    );
    true
}

inventory::submit! { FollowupPattern { name: "libraries 7: if they do, you copy that spell", priority: 90, apply: if_they_do_you_copy } }

/// "That player may exile it." after "Choose target spell an opponent controls.": the
/// spell's controller.
fn that_player_of_target_spell(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("that player may ")?;
    let Sel::Target(n) = b.it else {
        return None;
    };
    if !is_no_player_referent(&b.it_player) || b.in_trigger {
        return None;
    }
    // The only player named is the one who controls the only spell ("target spell an
    // opponent controls that targets a player" names two).
    let spec = b.targets.get(n as usize)?;
    if !matches!(spec.what, TargetKind::Spell(_))
        || !matches!(spec.max, Value::Const(1))
        || !spec.text.ends_with(" spell an opponent controls")
    {
        return None;
    }
    let e = attempt(b, |b| parse_clause(&format!("its controller may {r}"), b))?;
    b.it_player = PlayerRef::ControllerOf(Box::new(Sel::Target(n)));
    Some(e)
}

inventory::submit! { EffectPattern { name: "libraries 7: that player (the controller of the target spell) may", priority: 90, parse: that_player_of_target_spell } }

/// What marks, in the raw text an ability is compiled from, that it works in exile.
const ONLY_IF_EXILED: &str = "only if ~ is exiled.";

/// "[Cost]: Create a copy of ~. You may cast the copy. Activate only during your turn and
/// only if ~ is exiled.": the ability says where it functions (CR 113.6b), so it's
/// activated from exile, by the card's owner (CR 602.2).
fn activate_only_if_exiled(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let t = block.trim();
    let rest = [
        (
            " Activate only during your turn and only if ~ is exiled.",
            " Activate only during your turn.",
        ),
        (" Activate only if ~ is exiled.", ""),
    ]
    .iter()
    .find_map(|(s, with)| t.strip_suffix(s).map(|r| format!("{r}{with}")))?;
    let mut abilities =
        crate::oracle::with_raw_text(t, || crate::oracle::parse_ability(&rest, ctx))?;
    if abilities.len() != 1 {
        return None;
    }
    let a = abilities.pop()?;
    let AbilityKind::Activated(act) = &a.kind else {
        return None;
    };
    // A card in exile can't be tapped, sacrificed, discarded or exiled to pay a cost.
    let payable = |p: &CostPart| {
        matches!(
            p,
            CostPart::PayLife(_)
                | CostPart::Exile { .. }
                | CostPart::Discard { .. }
                | CostPart::Sacrifice { .. }
        )
    };
    if !act.cost.parts.iter().all(payable) {
        return None;
    }
    let mut act = act.clone();
    act.zone = FunctionZone::Exile;
    Some(vec![AbilityDef::new(AbilityKind::Activated(act), t)])
}

inventory::submit! { AbilityPattern { name: "libraries 7: activate only if ~ is exiled", priority: 40, parse: activate_only_if_exiled } }

/// "create a copy of ~" in an ability that works in exile (see [`activate_only_if_exiled`]):
/// the card itself, copied where it is (CR 707.12).
fn copy_of_this_card(l: &str, b: &mut Builder) -> Option<Effect> {
    if end(l) != "create a copy of ~" || !crate::oracle::raw_text().ends_with(ONLY_IF_EXILED) {
        return None;
    }
    b.it = Sel::Var(vars::CREATED);
    Some(Effect::CopyCard {
        what: Sel::This,
        named: None,
    })
}

inventory::submit! { EffectPattern { name: "libraries 7: create a copy of ~", priority: 90, parse: copy_of_this_card } }

/// "That nonland card gains "[ability]"" after cards were exiled until a nonland card was:
/// that card, in exile, if the ability is one that functions there.
fn exiled_card_gains(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(r) = l.strip_prefix("that nonland card gains ") else {
        return false;
    };
    // The card one player's cards were exiled until (see `r406_exile_until`), which "it"
    // means.
    let nonland = |f: &Filter| {
        let not_land = Filter::not(Filter::Type(CardType::Land));
        format!("{f:?}").contains(&format!("{not_land:?}"))
    };
    let exiled = |d: &Destination| d.zone == ZoneKind::Exile;
    let one_was_found = matches!(
        last(prev),
        Effect::RevealUntil { who: PlayerRef::You | PlayerRef::Target(_), filter, found_to, rest_to }
            if nonland(filter) && exiled(found_to) && exiled(rest_to)
    );
    if !one_was_found || !matches!(b.it, Sel::Var(vars::IT)) {
        return false;
    }
    let Some(e) = attempt(b, |b| {
        let e = parse_sentence(&format!("it gains {r}"), b)?;
        let Effect::Modify { mods, .. } = &e else {
            return None;
        };
        let works_there = |m: &Modification| {
            matches!(m, Modification::AddAbility(a)
                if matches!(&a.kind, AbilityKind::Activated(x) if x.zone == FunctionZone::Exile))
        };
        (!mods.is_empty() && mods.iter().all(works_there)).then_some(e)
    }) else {
        return false;
    };
    append(prev, e);
    true
}

inventory::submit! { FollowupPattern { name: "libraries 7: that nonland card gains [an ability that works in exile]", priority: 90, apply: exiled_card_gains } }

/// The cards each of the two players exiled face down.
const EXILED_BY_FIRST: Var = vars::USER + 63_001;
const EXILED_BY_SECOND: Var = vars::USER + 63_002;

/// One player looks at the top cards of a library, then exiles them face down, and may
/// look at them while they're exiled (CR 406.3); they're kept in `var`.
fn looks_and_exiles(who: PlayerRef, whose: PlayerRef, n: Value, var: Var) -> Vec<Effect> {
    vec![
        Effect::AsPlayer {
            who,
            effect: Box::new(Effect::seq(vec![
                Effect::Exile {
                    what: Sel::TopOfLibrary(whose, n),
                    face_down: true,
                    link: false,
                },
                Effect::Custom(MAY_LOOK_AT_EXILED.into()),
            ])),
        },
        Effect::Store {
            var,
            sel: Sel::Var(vars::IT),
        },
    ]
}

/// "the top card of your library, then exiles it face down", "the top two cards of their
/// library, then exile them face down": how many.
fn top_then_exile<'a>(r: &'a str, whose: &str, verb: &str) -> Option<(Value, &'a str)> {
    if let Some(x) = r.strip_prefix(&format!(
        "the top card of {whose} library, then {verb} it face down"
    )) {
        return Some((Value::c(1), x));
    }
    let (n, r) = parse_number(r.strip_prefix("the top ")?)?;
    n.as_const()?;
    let x = r.trim_start().strip_prefix(&format!(
        "cards of {whose} library, then {verb} them face down"
    ))?;
    Some((n, x))
}

/// "target opponent looks at the top card of your library, then exiles it face down", in a
/// text that says who may play each of the cards exiled: another sentence about "cards
/// exiled this way" would mean both players' cards, which only [`EACH_PLAYS`] keeps apart.
fn opponent_looks_and_exiles(l: &str, b: &mut Builder) -> Option<Effect> {
    if !crate::oracle::raw_text()
        .to_lowercase()
        .contains(EACH_PLAYS)
    {
        return None;
    }
    let (spec, tail) = parse_target(end(l))?;
    if !matches!(spec.what, TargetKind::Player(_)) || spec.fixed_min() != Some(1) {
        return None;
    }
    let r = tail.trim_start().strip_prefix("looks at ")?;
    let (n, x) = top_then_exile(r, "your", "exiles")?;
    if !x.is_empty() || !matches!(spec.max, Value::Const(1)) {
        return None;
    }
    let text = end(l)[..end(l).len() - tail.len()].trim().to_string();
    let slot = b.add_target(spec, &text);
    b.it_player = PlayerRef::Target(slot);
    b.it = Sel::Var(EXILED_BY_FIRST);
    // "your library": the player who controls the spell or ability.
    let yours = PlayerRef::ControllerOf(Box::new(Sel::This));
    Some(Effect::seq(looks_and_exiles(
        PlayerRef::Target(slot),
        yours,
        n,
        EXILED_BY_FIRST,
    )))
}

inventory::submit! { EffectPattern { name: "libraries 7: target opponent looks at the top cards of your library, then exiles them face down", priority: 90, parse: opponent_looks_and_exiles } }

/// Who exiled the cards kept in `var` (see [`looks_and_exiles`]).
fn exiler_of(e: &Effect, var: Var) -> Option<PlayerRef> {
    let Effect::Seq(v) = e else {
        return None;
    };
    v.windows(2)
        .find_map(|w| match (&w[0], &w[1]) {
            (Effect::AsPlayer { who, .. }, Effect::Store { var: x, .. }) if *x == var => {
                Some(who.clone())
            }
            _ => None,
        })
        .or_else(|| v.iter().find_map(|e| exiler_of(e, var)))
}

const EACH_PLAYS: &str = "for each card exiled this way, the player who exiled it may play it for as long as it remains exiled";

/// "You look at the top two cards of their library, then exile them face down." after the
/// opponent did the same, and "For each card exiled this way, the player who exiled it may
/// play it for as long as it remains exiled.": each player's permission is for the cards
/// they exiled (the permission ends when the card leaves exile, a new object, CR 400.7).
fn each_exiled_and_plays(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let Some(first) = exiler_of(prev, EXILED_BY_FIRST) else {
        return false;
    };
    if let Some(r) = l.strip_prefix("you look at ") {
        let Some((n, "")) = top_then_exile(r, "their", "exile") else {
            return false;
        };
        if exiler_of(prev, EXILED_BY_SECOND).is_some() {
            return false;
        }
        append(
            prev,
            Effect::seq(looks_and_exiles(PlayerRef::You, first, n, EXILED_BY_SECOND)),
        );
        b.it = Sel::Var(EXILED_BY_SECOND);
        return true;
    }
    if l != EACH_PLAYS {
        return false;
    }
    let Some(second) = exiler_of(prev, EXILED_BY_SECOND) else {
        return false;
    };
    let grant = |who, var| Effect::GrantPlayPermission {
        who,
        what: Sel::Var(var),
        duration: Duration::Permanent,
        free: false,
    };
    append(
        prev,
        Effect::seq(vec![
            grant(first, EXILED_BY_FIRST),
            grant(second, EXILED_BY_SECOND),
        ]),
    );
    true
}

inventory::submit! { FollowupPattern { name: "libraries 7: each player exiles cards face down and may play those they exiled", priority: 60, apply: each_exiled_and_plays } }

const DIFFERENT_OPPONENT: &str = "for each of those permanents, choose a different opponent";

/// Whether "those permanents" are ones the sentence before put onto the battlefield (one
/// about goading them may come between).
fn were_put_onto_the_battlefield() -> bool {
    let text = crate::oracle::raw_text().to_lowercase();
    let Some((before, _)) = text.split_once(DIFFERENT_OPPONENT) else {
        return false;
    };
    let before = before.trim_end();
    let before = before
        .strip_suffix("they're goaded for the rest of the game.")
        .unwrap_or(before)
        .trim_end_matches(['.', ' ']);
    let put = before.rsplit(". ").next().unwrap_or(before);
    put.contains("onto the battlefield") || put.contains("to the battlefield")
}

/// "For each of those permanents, choose a different opponent. Each opponent gains control
/// of the permanent for which they were chosen.": two sentences about one procedure
/// ([`Procedure::OpponentForEach`]); the first alone does nothing yet.
fn different_opponent_for_each(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    match end(l) {
        DIFFERENT_OPPONENT => {
            if !matches!(b.it, Sel::Var(vars::IT)) || !were_put_onto_the_battlefield() {
                return false;
            }
            append(
                prev,
                Effect::Procedure(Box::new(Procedure::OpponentForEach {
                    what: b.it.clone(),
                    gain_control: false,
                })),
            );
            true
        }
        "each opponent gains control of the permanent for which they were chosen" => {
            fn last_mut(e: &mut Effect) -> &mut Effect {
                if matches!(e, Effect::Seq(v) if !v.is_empty()) {
                    let Effect::Seq(v) = e else { unreachable!() };
                    let n = v.len() - 1;
                    return last_mut(&mut v[n]);
                }
                e
            }
            let Effect::Procedure(p) = last_mut(prev) else {
                return false;
            };
            let Procedure::OpponentForEach { gain_control, .. } = p.as_mut() else {
                return false;
            };
            !std::mem::replace(gain_control, true)
        }
        _ => false,
    }
}

inventory::submit! { FollowupPattern { name: "libraries 7: for each of those permanents, choose a different opponent", priority: 90, apply: different_opponent_for_each } }

/// "exile the top card of two target players' libraries": one card from each.
fn exile_top_of_target_players(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("exile the top ")?;
    let (n, r) = match r.strip_prefix("card of ") {
        Some(r) => (Value::c(1), r),
        None => {
            let (n, r) = parse_number(r)?;
            n.as_const()?;
            (n, r.trim_start().strip_prefix("cards of ")?)
        }
    };
    let phrase = r.strip_suffix("' libraries")?;
    let (spec, tail) = parse_target(phrase)?;
    if !tail.trim().is_empty()
        || !matches!(spec.what, TargetKind::Player(_))
        || matches!(spec.max, Value::Const(1))
    {
        return None;
    }
    let slot = b.add_target(spec, phrase);
    b.it = Sel::Var(vars::IT);
    // "That player" is none of them in particular.
    b.it_player = no_player_referent();
    Some(Effect::Exile {
        what: Sel::TopOfLibrary(PlayerRef::Target(slot), n),
        face_down: false,
        link: false,
    })
}

inventory::submit! { EffectPattern { name: "libraries 7: exile the top cards of N target players' libraries", priority: 91, parse: exile_top_of_target_players } }

/// The permanents destroyed, as they last existed.
const DESTROYED_THIS_WAY: Var = vars::USER + 63_003;

/// "For each player who controlled a permanent destroyed this way, search your library for a
/// basic land card or a Desert card." after "destroy all ...": one search for up to that
/// many cards (register `for-each-player-who-lost-something-one-search`).
fn search_for_each_controller(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let opponents = l.strip_prefix("for each opponent who controlled a ");
    let Some((noun, r)) = opponents
        .or_else(|| l.strip_prefix("for each player who controlled a "))
        .and_then(|r| r.split_once(" destroyed this way, "))
    else {
        return false;
    };
    // One instruction, the only one before, destroyed them all, and the sentence only has
    // you search (what is done with the cards found comes after it, once).
    if !matches!(
        prev,
        Effect::Destroy {
            what: Sel::All(_),
            ..
        }
    ) || b.sentences != 1
        || !r.starts_with("search your library for ")
        || r.contains(',')
    {
        return false;
    }
    let Some((f, false, "")) = parse_object_phrase(noun) else {
        return false;
    };
    let mut who = PlayerFilter::History(Box::new(Condition::SelNonEmpty(Sel::Matching(
        Box::new(Sel::Var(DESTROYED_THIS_WAY)),
        Filter::and(vec![f, Filter::ControlledBy(PlayerRel::Iterated)]),
    ))));
    if opponents.is_some() {
        who = PlayerFilter::And(vec![PlayerFilter::Opponent, who]);
    }
    let Some(search) = attempt(b, |b| {
        let mut e = parse_clause(r, b)?;
        let Effect::SearchCards(spec) = &mut e else {
            return None;
        };
        let [SearchPart {
            filter,
            count,
            up_to,
            ..
        }] = spec.parts.as_mut_slice()
        else {
            return None;
        };
        // Cards with a stated quality needn't all be found (CR 701.23b); plain cards must
        // be (CR 701.23d).
        if matches!(filter, Filter::Card | Filter::Any) {
            return None;
        }
        *up_to = true;
        if !matches!(count, Value::Const(1)) {
            return None;
        }
        *count = Value::CountPlayers(who);
        spec.for_each = true;
        Some(e)
    }) else {
        return false;
    };
    let old = std::mem::take(prev);
    *prev = Effect::seq(vec![
        old,
        Effect::Store {
            var: DESTROYED_THIS_WAY,
            sel: Sel::Before(Box::new(Sel::Var(vars::IT))),
        },
        search,
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "libraries 7: for each player who controlled a permanent destroyed this way, search your library", priority: 90, apply: search_for_each_controller } }

/// "For each player, you may cast a card that player milled this way without paying its mana
/// cost." after the players milled cards.
fn cast_one_milled_by_each(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    if end(l)
        != "for each player, you may cast a card that player milled this way without paying its mana cost"
        || !matches!(
            last(prev),
            Effect::Mill {
                who: PlayerRef::EachPlayer,
                ..
            }
        )
    {
        return false;
    }
    append(
        prev,
        Effect::Procedure(Box::new(Procedure::CastOneOfEachPlayers {
            from: Sel::Var(vars::IT),
        })),
    );
    true
}

inventory::submit! { FollowupPattern { name: "libraries 7: for each player, you may cast a card that player milled this way", priority: 90, apply: cast_one_milled_by_each } }

/// "~ deals that much damage to them" after "choose an opponent with the highest number":
/// that number, to that player (a follow-up, as "them" could be the cards exiled before).
fn that_much_damage_to_chosen(l: &str, b: &mut Builder) -> Option<Effect> {
    let head = end(l).strip_suffix(" deals that much damage to them")?;
    if !matches!(b.it_player, PlayerRef::Var(CHOSEN_PLAYER))
        || !b.named.iter().any(|(n, _)| n == HIGHEST_NUMBER_CHOSEN)
    {
        return None;
    }
    attempt(b, |b| {
        let mut e = parse_clause(&format!("{head} deals 1 damage to that player"), b)?;
        let Effect::DealDamage { amount, .. } = &mut e else {
            return None;
        };
        *amount = Value::Custom(HIGHEST_NUMBER.into());
        Some(e)
    })
}

fn that_much_damage(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(e) = that_much_damage_to_chosen(l, b) else {
        return false;
    };
    append(prev, e);
    true
}

inventory::submit! { FollowupPattern { name: "libraries 7: ~ deals that much damage (the highest number) to them", priority: 90, apply: that_much_damage } }

/// The cards exiled at the start of the effect, which "those cards" means later.
const THOSE_CARDS: Var = vars::USER + 63_004;
/// Marks, in [`Builder::named`], "a card from among them that wasn't cast this way".
const NOT_CAST: &str = "\u{1}libraries 7: not cast this way";

/// "[instruction], then they may cast a spell from among those cards without paying its
/// mana cost.": the player that instruction is about, from among the cards the effect
/// exiled earlier (those still in exile).
fn then_they_cast_from_among(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(first) = end(l).strip_suffix(
        ", then they may cast a spell from among those cards without paying its mana cost",
    ) else {
        return false;
    };
    // "Those cards": the cards exiled, which choosing numbers and a player left alone, and so
    // does an instruction that isn't about cards ("they mill three cards").
    if !matches!(b.it_player, PlayerRef::Var(CHOSEN_PLAYER))
        || !matches!(b.it, Sel::Var(vars::IT))
        || first.contains("card")
    {
        return false;
    }
    let who = b.it_player.clone();
    let Some(e) =
        that_much_damage_to_chosen(first, b).or_else(|| attempt(b, |b| parse_clause(first, b)))
    else {
        return false;
    };
    let among = Filter::and(vec![
        Filter::In(Box::new(Sel::Var(THOSE_CARDS))),
        Filter::InZone(ZoneKind::Exile),
    ]);
    let nonland = Filter::and(vec![
        among.clone(),
        Filter::not(Filter::Type(CardType::Land)),
    ]);
    b.it_player = who.clone();
    b.named.push((NOT_CAST.into(), Sel::All(among)));
    append(
        prev,
        Effect::seq(vec![
            Effect::Store {
                var: THOSE_CARDS,
                sel: Sel::Var(vars::IT),
            },
            e,
            cast_one_of(who, nonland),
        ]),
    );
    true
}

inventory::submit! { FollowupPattern { name: "libraries 7: ..., then they may cast a spell from among those cards", priority: 90, apply: then_they_cast_from_among } }

/// "you put a card from among them that wasn't cast this way into your hand".
fn put_one_not_cast(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let l = l.strip_prefix("you ").unwrap_or(l);
    if l != "put a card from among them that wasn't cast this way into your hand" {
        return None;
    }
    let (_, Sel::All(left)) = b.named.iter().rev().find(|(n, _)| n == NOT_CAST)?.clone() else {
        return None;
    };
    Some(Effect::Move {
        what: Sel::Choose {
            chooser: PlayerRef::You,
            filter: left,
            count: Value::c(1),
            up_to: false,
            store: None,
        },
        to: Destination::zone(ZoneKind::Hand),
    })
}

inventory::submit! { EffectPattern { name: "libraries 7: put a card from among them that wasn't cast this way into your hand", priority: 80, parse: put_one_not_cast } }
