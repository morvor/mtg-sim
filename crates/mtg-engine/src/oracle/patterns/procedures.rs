//! One-shot procedures with choices and moves of their own ([`Effect::Procedure`],
//! `crate::procedures`), as grammar. Each wording is accepted with its natural parameters
//! (numbers, the objects it's about) and worded back by `oracle/render/procedures.rs`:
//!
//! - "Simultaneously, all phased-out creatures phase in and all creatures with phasing
//!   phase out." ([`Procedure::PhaseInAndOut`]).
//! - "that player simultaneously untaps each tapped artifact, creature, and land they
//!   control and taps each untapped artifact, creature, and land they control"
//!   ([`Procedure::ToggleTapped`]).
//! - "choose creatures you control one at a time until each creature you control has been
//!   chosen. Each of those creatures gets +1/+1 until end of turn for each creature chosen
//!   before it." ([`Procedure::OneAtATime`]).
//! - "Each player may tap any number of untapped white creatures they control. For each
//!   creature tapped this way, that player chooses up to two Plains. Then destroy all
//!   Plains that weren't chosen this way by any player." ([`Procedure::TapToSave`]).
//! - "Each player reveals their hand, chooses one card of each color from it, then
//!   discards all other nonland cards." ([`Procedure::KeepOneOfEachColor`]).
//! - "Look at target player's hand, the top card of that player's library, and any
//!   face-down creatures they control." ([`Procedure::LookAtHandTopAndFaceDown`]).
//! - "[~ deals X damage to target player or planeswalker.] That player or that
//!   planeswalker's controller may choose a creature they control and have ~ deal that
//!   damage to it instead." ([`Procedure::DamageTheyMayRedirect`]).
//! - "Flip a coin. If you win the flip, ... Double the life stakes with each flip."
//!   ([`Procedure::DoublingCoinFlips`]).
//! - "choose a player. They [A]. Choose a second player to [B]. Then choose a third player
//!   to [C]." ([`Procedure::DifferentPlayers`]).
//! - "Reveal the top five cards of your library. Put one of them into your hand. Then
//!   choose an opponent. They put one on the bottom ..." ([`Procedure::AlternatingPicks`]).
//! - "reveal the top ten cards of your library. For each color pair, choose a card that's
//!   exactly those colors from among them. ..." ([`Procedure::ColorPairPicks`]).
//! - "Return each Aura card from your graveyard to the battlefield. Only creatures can be
//!   enchanted this way." ([`Procedure::ReturnAurasOnto`]).
//! - "[you may draw two additional cards. If you do,] choose two cards in your hand drawn
//!   this turn. For each of those cards, pay 4 life or put the card on top of your
//!   library." ([`Procedure::PayLifeOrPutBack`]).
//! - "[For each creature your opponents control, create ... token.] Each of those tokens
//!   fights a different one of those creatures." ([`Procedure::CreateThenFightDifferent`]).
//! - "[Choose any number of target ...] For each of them, exile the top card of your
//!   library, then ~ deals damage equal to that card's mana value to that permanent or
//!   player." ([`Procedure::ExileTopThenDamageEach`]).
//! - "search that player's library for a card, then that player chooses a card name. ..."
//!   ([`Procedure::SearchThenTheyName`]).
//! - "Each player shuffles all permanents they own into their library, then reveals that
//!   many cards ..." ([`Procedure::Redeal`]).

use super::{AbilityPattern, EffectPattern, FollowupPattern, StaticPattern};
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::{end, parse_number, parse_object_phrase};
use crate::oracle::CompileContext;
use crate::procedures::Procedure;
use crate::types::CardType;

pub(crate) fn proc(p: Procedure) -> Effect {
    Effect::Procedure(Box::new(p))
}

/// A number word or digits, all of `s`.
fn num(s: &str) -> Option<u32> {
    match parse_number(s)? {
        (Value::Const(n), r) if r.trim().is_empty() && n >= 0 => Some(n as u32),
        _ => None,
    }
}

/// "artifact, creature, and land": card types listed with "and".
pub(crate) fn card_type_list(s: &str) -> Option<Vec<CardType>> {
    let s = s.trim();
    let words: Vec<&str> = if let Some((a, b)) = s.rsplit_once(", and ") {
        a.split(", ").chain(std::iter::once(b)).collect()
    } else if let Some((a, b)) = s.split_once(" and ") {
        vec![a, b]
    } else {
        vec![s]
    };
    words
        .into_iter()
        .map(|w| CardType::from_word(w.trim()))
        .collect()
}

/// What comes before an ability's instructions.
pub(crate) enum Head {
    Spell,
    Trigger(TriggerCond, PlayerRef),
    Cost(Cost),
}

/// Splits an ability block into its head and its instructions (lowercase, without the
/// final period). An ability word ("Parade! — ") is left out.
pub(crate) fn split_block(block: &str, ctx: &CompileContext) -> Option<(Head, String)> {
    let block = block.trim();
    let block = match block.split_once(" — ") {
        Some((word, rest)) if !word.contains(',') && !word.contains(':') => rest,
        _ => block,
    };
    if ctx.is_spell() {
        return Some((Head::Spell, end(&block.to_lowercase()).to_string()));
    }
    let lower = block.to_lowercase();
    if lower.starts_with("at ") || lower.starts_with("when ") || lower.starts_with("whenever ") {
        for (i, _) in lower.match_indices(", ") {
            if let Some((cond, _, player)) =
                crate::oracle::triggers::parse_trigger_condition(&lower[..i])
            {
                return Some((
                    Head::Trigger(cond, player),
                    end(&lower[i + 2..]).to_string(),
                ));
            }
        }
        return None;
    }
    let (cost_s, eff) = crate::oracle::split_cost(block)?;
    let (cost, loyalty) = crate::oracle::costs::parse_cost(cost_s)?;
    if loyalty {
        return None;
    }
    Some((Head::Cost(cost), end(&eff.to_lowercase()).to_string()))
}

/// The ability with `head`, `targets` and `effect`, with the oracle text `text`.
pub(crate) fn ability(
    head: Head,
    targets: Vec<TargetSpec>,
    effect: Effect,
    text: &str,
) -> Vec<Ability> {
    let body = Body::simple(targets, effect);
    let kind = match head {
        Head::Spell => AbilityKind::Spell(SpellAbility { body }),
        Head::Trigger(cond, _) => AbilityKind::Triggered(TriggeredAbility::new(cond, body)),
        Head::Cost(cost) => AbilityKind::Activated(ActivatedAbility::new(cost, body)),
    };
    vec![AbilityDef::new(kind, text)]
}

// ---------------------------------------------------------------------------------------
// One-sentence instructions.
// ---------------------------------------------------------------------------------------

/// "simultaneously, all phased-out creatures phase in and all creatures with phasing phase
/// out" (also "permanents").
fn p_phase_in_and_out(l: &str, _b: &mut Builder) -> Option<Effect> {
    let rest = end(l).strip_prefix("simultaneously, all phased-out ")?;
    let (noun, rest) = rest.split_once(" phase in and all ")?;
    let other = rest.strip_suffix(" with phasing phase out")?;
    if noun != other {
        return None;
    }
    let kind = match noun {
        "permanents" => None,
        n => Some(CardType::from_word(n.strip_suffix('s')?)?),
    };
    Some(proc(Procedure::PhaseInAndOut { kind }))
}

inventory::submit! { EffectPattern { name: "procedures: simultaneously, all phased-out [permanents] phase in and all [permanents] with phasing phase out", priority: 100, parse: p_phase_in_and_out } }

/// "that player simultaneously untaps each tapped artifact, creature, and land they
/// control and taps each untapped artifact, creature, and land they control".
fn p_toggle_tapped(l: &str, b: &mut Builder) -> Option<Effect> {
    let rest = end(l).strip_prefix("that player simultaneously untaps each tapped ")?;
    let (a, rest) = rest.split_once(" they control and taps each untapped ")?;
    let other = rest.strip_suffix(" they control")?;
    if a != other {
        return None;
    }
    let kinds = card_type_list(a)?;
    Some(proc(Procedure::ToggleTapped {
        who: b.it_player.clone(),
        kinds,
    }))
}

inventory::submit! { EffectPattern { name: "procedures: that player simultaneously untaps each tapped [types] they control and taps each untapped [types] they control", priority: 100, parse: p_toggle_tapped } }

/// "each player reveals their hand, chooses one card of each color from it, then discards
/// all other nonland cards".
fn p_keep_one_of_each_color(l: &str, _b: &mut Builder) -> Option<Effect> {
    let noun = end(l)
        .strip_prefix("each player reveals their hand, chooses one card of each color from it, then discards all other ")?;
    let (f, true, "") = parse_object_phrase(noun)? else {
        return None;
    };
    Some(proc(Procedure::KeepOneOfEachColor { discard: f }))
}

inventory::submit! { EffectPattern { name: "procedures: each player reveals their hand, chooses one card of each color from it, then discards all other [cards]", priority: 100, parse: p_keep_one_of_each_color } }

/// "look at target player's hand, the top card of that player's library, and any
/// face-down creatures they control".
fn p_look_at_hand_top_and_face_down(l: &str, b: &mut Builder) -> Option<Effect> {
    if end(l)
        != "look at target player's hand, the top card of that player's library, and any face-down creatures they control"
    {
        return None;
    }
    let i = b.add_target(TargetSpec::player(PlayerFilter::Any, ""), "target player");
    b.it_player = PlayerRef::Target(i);
    Some(proc(Procedure::LookAtHandTopAndFaceDown {
        who: PlayerRef::Target(i),
    }))
}

inventory::submit! { EffectPattern { name: "procedures: look at target player's hand, the top card of that player's library, and any face-down creatures they control", priority: 100, parse: p_look_at_hand_top_and_face_down } }

/// "that player or that planeswalker's controller may choose a creature they control and
/// have ~ deal that damage to it instead" after "~ deals [N] damage to target player or
/// planeswalker".
fn f_damage_they_may_redirect(s: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    if end(s)
        != "that player or that planeswalker's controller may choose a creature they control and have ~ deal that damage to it instead"
    {
        return false;
    }
    let Effect::DealDamage {
        source: Sel::This,
        amount,
        to: Sel::Target(0),
    } = prev
    else {
        return false;
    };
    // "That player or that planeswalker": the one target is a player or a planeswalker.
    let player_or_planeswalker = matches!(
        b.targets.as_slice(),
        [t] if matches!(&t.what, TargetKind::ObjectOrPlayer(Filter::Type(CardType::Planeswalker), _))
    );
    if !player_or_planeswalker {
        return false;
    }
    *prev = proc(Procedure::DamageTheyMayRedirect {
        amount: amount.clone(),
    });
    true
}

inventory::submit! { FollowupPattern { name: "procedures: that player or that planeswalker's controller may have ~ deal that damage to a creature they control instead", priority: 100, apply: f_damage_they_may_redirect } }

/// "each of those tokens fights a different one of those creatures" after "for each
/// [creature], create [tokens]".
fn f_fight_different(s: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    if end(s) != "each of those tokens fights a different one of those creatures" {
        return false;
    }
    let Effect::CreateToken {
        count: Value::Count(f),
        ..
    } = prev
    else {
        return false;
    };
    let prey = f.clone();
    *prev = proc(Procedure::CreateThenFightDifferent {
        create: Box::new(prev.clone()),
        prey,
    });
    true
}

inventory::submit! { FollowupPattern { name: "procedures: each of those tokens fights a different one of those creatures", priority: 100, apply: f_fight_different } }

/// "for each of them, exile the top card of your library, then ~ deals damage equal to
/// that card's mana value to that permanent or player" (after "choose any number of
/// target ..."): "them" are the targets.
fn p_exile_top_then_damage_each(l: &str, b: &mut Builder) -> Option<Effect> {
    if end(l)
        != "for each of them, exile the top card of your library, then ~ deals damage equal to that card's mana value to that permanent or player"
    {
        return None;
    }
    // The targets of the one instance of "target" before it, players and permanents.
    match b.targets.as_slice() {
        [t] if matches!(t.what, TargetKind::ObjectOrPlayer(..)) => {}
        _ => return None,
    }
    // "the exiled cards" after it.
    b.it = Sel::Var(vars::IT);
    Some(proc(Procedure::ExileTopThenDamageEach))
}

inventory::submit! { EffectPattern { name: "procedures: for each of them, exile the top card of your library, then ~ deals damage equal to that card's mana value to that permanent or player", priority: 100, parse: p_exile_top_then_damage_each } }

// ---------------------------------------------------------------------------------------
// Whole abilities.
// ---------------------------------------------------------------------------------------

/// "[trigger], choose creatures you control one at a time until each creature you control
/// has been chosen. Each of those creatures gets +N/+N until end of turn for each creature
/// chosen before it."
fn a_one_at_a_time(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (head, body) = split_block(block, ctx)?;
    let rest = body.strip_prefix("choose ")?;
    let (noun, rest) = rest.split_once(" you control one at a time until each ")?;
    let (one, rest) = rest.split_once(" you control has been chosen. each of those ")?;
    let (f, true, "") = parse_object_phrase(noun)? else {
        return None;
    };
    let (f1, false, "") = parse_object_phrase(one)? else {
        return None;
    };
    if format!("{f:?}") != format!("{f1:?}") {
        return None;
    }
    let rest = rest.strip_prefix(noun)?.strip_prefix(" gets +")?;
    let (p, rest) = rest.split_once("/+")?;
    let (t, rest) = rest.split_once(' ')?;
    if rest != format!("until end of turn for each {one} chosen before it") {
        return None;
    }
    let (p, t) = (num(p)? as i32, num(t)? as i32);
    let scaled = |n: i32| {
        Value::Mul(
            Box::new(Value::Const(n)),
            Box::new(Value::Var(crate::procedures::CHOSEN_BEFORE)),
        )
    };
    let each = Effect::Modify {
        what: Sel::Var(vars::IT),
        mods: vec![Modification::ModifyPT(scaled(p), scaled(t))],
        duration: Duration::EndOfTurn,
    };
    let what = Filter::and(vec![f, Filter::ControlledBy(PlayerRel::You)]);
    let e = proc(Procedure::OneAtATime {
        chooser: PlayerRef::You,
        what,
        each: Box::new(each),
    });
    Some(ability(head, vec![], e, block))
}

inventory::submit! { AbilityPattern { name: "procedures: choose [objects] one at a time until each has been chosen", priority: 100, parse: a_one_at_a_time } }

/// "Each player may tap any number of untapped [creatures] they control. For each creature
/// tapped this way, that player chooses up to [N] [permanents]. Then destroy all
/// [permanents] that weren't chosen this way by any player."
fn a_tap_to_save(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (head, body) = split_block(block, ctx)?;
    let rest = body.strip_prefix("each player may tap any number of untapped ")?;
    let (tap, rest) = rest.split_once(
        " they control. for each creature tapped this way, that player chooses up to ",
    )?;
    let (n, rest) = rest.split_once(' ')?;
    let (save, rest) = rest.split_once(". then destroy all ")?;
    let doomed = rest.strip_suffix(" that weren't chosen this way by any player")?;
    let (tap_f, true, "") = parse_object_phrase(tap)? else {
        return None;
    };
    if !matches!(&tap_f, Filter::And(v) if v.iter().any(|f| matches!(f, Filter::Type(CardType::Creature))))
        && !matches!(tap_f, Filter::Type(CardType::Creature))
    {
        return None;
    }
    let (save_f, _, "") = parse_object_phrase(save)? else {
        return None;
    };
    // "up to one Forest ... destroy all Forests": the same permanents.
    let (doomed_f, _, "") = parse_object_phrase(doomed)? else {
        return None;
    };
    if format!("{save_f:?}") != format!("{doomed_f:?}") {
        return None;
    }
    let e = proc(Procedure::TapToSave {
        tap: tap_f,
        per: num(n)?,
        save: save_f,
    });
    Some(ability(head, vec![], e, block))
}

inventory::submit! { AbilityPattern { name: "procedures: each player may tap [creatures] to choose up to N [permanents]; destroy the others", priority: 100, parse: a_tap_to_save } }

/// "Flip a coin. If you win the flip, you gain N life and target opponent loses N life,
/// and you decide whether to flip again. If you lose the flip, you lose N life and that
/// opponent gains N life, and that player decides whether to flip again. Double the life
/// stakes with each flip."
fn a_doubling_coin_flips(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (head, body) = split_block(block, ctx)?;
    let n = body.strip_prefix("flip a coin. if you win the flip, you gain ")?;
    let (n, rest) = n.split_once(' ')?;
    let want = format!(
        "life and target opponent loses {n} life, and you decide whether to flip again. if you lose the flip, you lose {n} life and that opponent gains {n} life, and that player decides whether to flip again. double the life stakes with each flip"
    );
    if rest != want {
        return None;
    }
    let target = TargetSpec::player(PlayerFilter::Opponent, "target opponent");
    let e = proc(Procedure::DoublingCoinFlips {
        opponent: PlayerRef::Target(0),
        stake: num(n)?,
    });
    Some(ability(head, vec![target], e, block))
}

inventory::submit! { AbilityPattern { name: "procedures: flip a coin for life stakes that double with each flip", priority: 100, parse: a_doubling_coin_flips } }

/// An instruction "they [verb] ... they control" said of a chosen player, as the
/// instruction that player performs ("put two +1/+1 counters on a creature you control").
/// One that also speaks of "you" (the ability's controller, not the chosen player) isn't
/// read: performed by the chosen player, "you" would mean them.
fn as_their_instruction(s: &str, ctx: &CompileContext) -> Option<Effect> {
    let s = s.trim();
    let s = s.strip_prefix("they ").unwrap_or(s);
    if s.split(|c: char| !c.is_alphanumeric())
        .any(|w| matches!(w, "you" | "your" | "yours" | "yourself"))
    {
        return None;
    }
    let s = s
        .replace(" they control", " you control")
        .replace(" their ", " your ");
    let mut b = Builder::new(ctx);
    let e = crate::oracle::effects::parse_effect_text(&s, &mut b)?;
    b.targets.is_empty().then_some(e)
}

/// "choose a player. They [A]. Choose a second player to [B]. Then choose a third player
/// to [C]."
fn a_different_players(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (head, body) = split_block(block, ctx)?;
    let rest = body.strip_prefix("choose a player. they ")?;
    let (a, rest) = rest.split_once(". choose a second player to ")?;
    let (b, c) = match rest.split_once(". then choose a third player to ") {
        Some((b, c)) => (b, Some(c)),
        None => (rest, None),
    };
    // Each instruction with its words (the prompt for choosing who performs it).
    let mut steps = vec![
        (a.to_string(), as_their_instruction(a, ctx)?),
        (b.to_string(), as_their_instruction(b, ctx)?),
    ];
    if let Some(c) = c {
        steps.push((c.to_string(), as_their_instruction(c, ctx)?));
    }
    Some(ability(
        head,
        vec![],
        proc(Procedure::DifferentPlayers(steps)),
        block,
    ))
}

inventory::submit! { AbilityPattern { name: "procedures: choose a player. they [A]. choose a second player to [B]. then choose a third player to [C]", priority: 100, parse: a_different_players } }

/// "Reveal the top N cards of your library. Put one of them into your hand. Then choose an
/// opponent. They put one on the bottom of your library. Then you put one into your hand.
/// Then they put one on the bottom of your library. Put the other into your hand."
fn a_alternating_picks(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (head, body) = split_block(block, ctx)?;
    let rest = body.strip_prefix("reveal the top ")?;
    let (n, rest) = rest.split_once(' ')?;
    if rest
        != "cards of your library. put one of them into your hand. then choose an opponent. they put one on the bottom of your library. then you put one into your hand. then they put one on the bottom of your library. put the other into your hand"
    {
        return None;
    }
    // The picks take four cards; the fifth is "the other".
    let n = num(n)?;
    if n != 5 {
        return None;
    }
    Some(ability(
        head,
        vec![],
        proc(Procedure::AlternatingPicks { n }),
        block,
    ))
}

inventory::submit! { AbilityPattern { name: "procedures: alternating picks from the revealed cards with a chosen opponent", priority: 100, parse: a_alternating_picks } }

/// "reveal the top N cards of your library. For each color pair, choose a card that's
/// exactly those colors from among them. Put the chosen cards into your hand and the rest
/// on the bottom of your library in a random order."
fn a_color_pair_picks(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (head, body) = split_block(block, ctx)?;
    let rest = body.strip_prefix("reveal the top ")?;
    let (n, rest) = rest.split_once(' ')?;
    if rest
        != "cards of your library. for each color pair, choose a card that's exactly those colors from among them. put the chosen cards into your hand and the rest on the bottom of your library in a random order"
    {
        return None;
    }
    Some(ability(
        head,
        vec![],
        proc(Procedure::ColorPairPicks { n: num(n)? }),
        block,
    ))
}

inventory::submit! { AbilityPattern { name: "procedures: for each color pair, choose a card that's exactly those colors from among the revealed cards", priority: 100, parse: a_color_pair_picks } }

/// "Return each Aura card from your graveyard to the battlefield. Only creatures can be
/// enchanted this way."
fn a_return_auras_onto(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (head, body) = split_block(block, ctx)?;
    let noun = body
        .strip_prefix("return each aura card from your graveyard to the battlefield. only ")?
        .strip_suffix(" can be enchanted this way")?;
    let (f, true, "") = parse_object_phrase(noun)? else {
        return None;
    };
    Some(ability(
        head,
        vec![],
        proc(Procedure::ReturnAurasOnto { onto: f }),
        block,
    ))
}

inventory::submit! { AbilityPattern { name: "procedures: return each aura card from your graveyard to the battlefield; only [objects] can be enchanted this way", priority: 100, parse: a_return_auras_onto } }

/// "[instructions]. If you do, choose N cards in your hand drawn this turn. For each of
/// those cards, pay N life or put the card on top of your library."
fn a_pay_life_or_put_back(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (head, body) = split_block(block, ctx)?;
    let (first, rest) = body.split_once(" if you do, choose ")?;
    let (n, rest) =
        rest.split_once(" cards in your hand drawn this turn. for each of those cards, pay ")?;
    let life = rest.strip_suffix(" life or put the card on top of your library")?;
    let mut b = Builder::new(ctx);
    b.in_trigger = matches!(head, Head::Trigger(..));
    let first = crate::oracle::effects::parse_effect_text(first, &mut b)?;
    if !b.targets.is_empty() {
        return None;
    }
    let e = Effect::Seq(vec![
        first,
        Effect::If {
            cond: Condition::PrevHappened,
            then: Box::new(proc(Procedure::PayLifeOrPutBack {
                n: num(n)?,
                life: num(life)?,
            })),
            otherwise: Box::new(Effect::Noop),
        },
    ]);
    Some(ability(head, vec![], e, block))
}

inventory::submit! { AbilityPattern { name: "procedures: if you do, choose N cards in your hand drawn this turn; pay N life or put each back", priority: 100, parse: a_pay_life_or_put_back } }

/// "search that player's library for a card, then that player chooses a card name. If you
/// searched for a creature card that doesn't have that name, you may put it onto the
/// battlefield under your control. Then that player shuffles."
fn a_search_then_they_name(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (head, body) = split_block(block, ctx)?;
    if body
        != "search that player's library for a card, then that player chooses a card name. if you searched for a creature card that doesn't have that name, you may put it onto the battlefield under your control. then that player shuffles"
    {
        return None;
    }
    let Head::Trigger(_, who) = &head else {
        return None;
    };
    let who = who.clone();
    Some(ability(
        head,
        vec![],
        proc(Procedure::SearchThenTheyName { who }),
        block,
    ))
}

inventory::submit! { AbilityPattern { name: "procedures: search that player's library for a card, then that player chooses a card name", priority: 100, parse: a_search_then_they_name } }

/// "Each player shuffles all permanents they own into their library, then reveals that
/// many cards from the top of their library. Each player puts all [types] cards revealed
/// this way onto the battlefield, then does the same for [types] cards, then puts all
/// cards revealed this way that weren't put onto the battlefield on the bottom of their
/// library."
fn a_redeal(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (head, body) = split_block(block, ctx)?;
    let rest = body.strip_prefix("each player shuffles all permanents they own into their library, then reveals that many cards from the top of their library. each player puts all ")?;
    let (first, rest) =
        rest.split_once(" cards revealed this way onto the battlefield, then does the same for ")?;
    let then = rest.strip_suffix(" cards, then puts all cards revealed this way that weren't put onto the battlefield on the bottom of their library")?;
    let e = proc(Procedure::Redeal {
        first: card_type_list(first)?,
        then: card_type_list(then)?,
    });
    Some(ability(head, vec![], e, block))
}

inventory::submit! { AbilityPattern { name: "procedures: each player shuffles their permanents into their library and puts revealed cards onto the battlefield", priority: 100, parse: a_redeal } }

// ---------------------------------------------------------------------------------------
// Game state and turn structure.
// ---------------------------------------------------------------------------------------

/// "reverse the game's turn order".
fn p_reverse_turn_order(l: &str, _b: &mut Builder) -> Option<Effect> {
    (end(l) == "reverse the game's turn order").then(|| proc(Procedure::ReverseTurnOrder))
}

inventory::submit! { EffectPattern { name: "procedures: reverse the game's turn order", priority: 100, parse: p_reverse_turn_order } }

/// "the player with the highest life total wins the game" (with a tie, nobody: see the
/// followup).
fn p_highest_life_total_wins(l: &str, _b: &mut Builder) -> Option<Effect> {
    (end(l) == "the player with the highest life total wins the game")
        .then(|| proc(Procedure::HighestLifeTotalWins { tie_is_draw: false }))
}

inventory::submit! { EffectPattern { name: "procedures: the player with the highest life total wins the game", priority: 100, parse: p_highest_life_total_wins } }

/// The procedure `e` is or ends with (behind conditions), mutably.
fn last_procedure(e: &mut Effect) -> Option<&mut Procedure> {
    match e {
        Effect::Procedure(p) => Some(p),
        Effect::If { then, .. } => last_procedure(then),
        Effect::Seq(v) => v.last_mut().and_then(last_procedure),
        _ => None,
    }
}

/// "If two or more players are tied for highest life total, the game is a draw." after
/// "[if ...,] the player with the highest life total wins the game": the alternative to
/// that win, under the same condition (register
/// `highest-life-total-tie-is-part-of-the-win`).
fn f_tie_is_draw(s: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    if end(s) != "if two or more players are tied for highest life total, the game is a draw" {
        return false;
    }
    match last_procedure(prev) {
        Some(Procedure::HighestLifeTotalWins { tie_is_draw }) if !*tie_is_draw => {
            *tie_is_draw = true;
            true
        }
        _ => false,
    }
}

inventory::submit! { FollowupPattern { name: "procedures: if two or more players are tied for highest life total, the game is a draw", priority: 100, apply: f_tie_is_draw } }

/// "look at the top two cards of your planar deck, put one on the bottom of your planar
/// deck and the other on top[, then planeswalk]".
fn p_planar_top_two(l: &str, _b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let rest = l.strip_prefix(
        "look at the top two cards of your planar deck, put one on the bottom of your planar deck and the other on top",
    )?;
    let top = proc(Procedure::PlanarTopTwo);
    match rest {
        "" => Some(top),
        ", then planeswalk" => Some(Effect::Seq(vec![
            top,
            Effect::KeywordAction {
                action: KeywordAction::Planeswalk,
                who: PlayerRef::You,
                what: Sel::None,
                n: Value::c(1),
            },
        ])),
        _ => None,
    }
}

inventory::submit! { EffectPattern { name: "procedures: look at the top two cards of your planar deck, put one on the bottom and the other on top", priority: 100, parse: p_planar_top_two } }

/// The steps and phases "chooses draw step, main phase, or combat phase" lists.
fn step_or_phase(w: &str) -> Option<StepKind> {
    Some(match w {
        "untap step" => StepKind::Untap,
        "upkeep step" => StepKind::Upkeep,
        "draw step" => StepKind::Draw,
        "main phase" => StepKind::Main,
        "combat phase" => StepKind::Combat,
        "end step" => StepKind::End,
        _ => return None,
    })
}

/// "that player chooses draw step, main phase, or combat phase": a choice among steps
/// and phases (what follows says what the choice does).
fn p_choose_step_or_phase(l: &str, b: &mut Builder) -> Option<Effect> {
    let list = end(l).strip_prefix("that player chooses ")?;
    let (a, last) = list.rsplit_once(", or ")?;
    let words: Vec<&str> = a.split(", ").chain(std::iter::once(last)).collect();
    if words.iter().any(|w| step_or_phase(w).is_none()) {
        return None;
    }
    Some(Effect::ChooseOne {
        who: b.it_player.clone(),
        options: words
            .into_iter()
            .map(|w| (w.to_string(), Effect::Noop))
            .collect(),
    })
}

inventory::submit! { EffectPattern { name: "procedures: that player chooses draw step, main phase, or combat phase", priority: 100, parse: p_choose_step_or_phase } }

/// What a chosen option skips: each instance of that step or phase this turn, for the
/// player (a one-shot "skip" replacement effect of theirs that isn't used up, CR 614.10).
pub(crate) fn skips_each_instance(who: PlayerRef, step: StepKind) -> Effect {
    Effect::AsPlayer {
        who,
        effect: Box::new(Effect::AddReplacement {
            def: ReplacementDef {
                event: ReplacementEvent::SkipStep {
                    step,
                    whose: PlayerRel::You,
                },
                action: ReplacementAction::Prevent,
                self_replacement: false,
                optional: false,
            },
            duration: Duration::EndOfTurn,
            uses: None,
        }),
    }
}

/// "The player skips each instance of the chosen step or phase this turn." after "that
/// player chooses [steps and phases]" (Fatespinner's ruling: also one added after the
/// ability resolved).
fn f_skips_each_instance(s: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    if end(s) != "the player skips each instance of the chosen step or phase this turn" {
        return false;
    }
    let Effect::ChooseOne { who, options } = prev else {
        return false;
    };
    if options.iter().any(|(_, e)| !matches!(e, Effect::Noop)) {
        return false;
    }
    let who = who.clone();
    for (w, e) in options.iter_mut() {
        let Some(step) = step_or_phase(w) else {
            return false;
        };
        *e = skips_each_instance(who.clone(), step);
    }
    true
}

inventory::submit! { FollowupPattern { name: "procedures: the player skips each instance of the chosen step or phase this turn", priority: 100, apply: f_skips_each_instance } }

// ---------------------------------------------------------------------------------------
// Copies and text changes.
// ---------------------------------------------------------------------------------------

fn static_ability(e: StaticEffect, text: &str) -> Vec<Ability> {
    vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(e)),
        text,
    )]
}

/// "All instances of color words in the text of spells and permanents are changed to the
/// chosen color word." (CR 612.2; the word chosen as the source entered).
fn s_color_words_to_chosen(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() {
        return None;
    }
    let what = end(l)
        .strip_prefix("all instances of color words in the text of ")?
        .strip_suffix(" are changed to the chosen color word")?;
    let affected = match what {
        "spells and permanents" => Filter::Or(vec![Filter::Permanent, Filter::SpellOnStack]),
        "permanents" => Filter::Permanent,
        _ => return None,
    };
    Some(static_ability(
        StaticEffect::Continuous {
            affected,
            mods: vec![Modification::ColorWordsToChosen],
        },
        text,
    ))
}

inventory::submit! { StaticPattern { name: "procedures: all instances of color words in the text of [objects] are changed to the chosen color word", priority: 100, parse: s_color_words_to_chosen } }

/// "As ~ enters, you may exile two creature cards from graveyards. If you do, it enters as
/// a copy of one of those cards with a number of additional +1/+1 counters on it equal to
/// the power of the other card."
fn s_enter_as_copy_of_one_exiled(
    l: &str,
    text: &str,
    ctx: &CompileContext,
) -> Option<Vec<Ability>> {
    if !ctx.is_permanent() {
        return None;
    }
    let rest = end(l).strip_prefix("as ~ enters, you may exile two ")?;
    let (noun, rest) = rest.split_once(" cards from graveyards. if you do, it enters as a copy of one of those cards with a number of additional ")?;
    let counter = rest.strip_suffix(" counters on it equal to the power of the other card")?;
    if counter != "+1/+1" {
        return None;
    }
    let what = Filter::and(vec![
        crate::oracle::phrases::parse_object_phrase(noun)
            .filter(|(_, _, r)| r.is_empty())?
            .0,
        Filter::Card,
    ]);
    let e = proc(Procedure::EnterAsCopyOfOneExiled {
        what,
        counter: counter.into(),
    });
    Some(static_ability(
        StaticEffect::Replacement(ReplacementDef {
            event: ReplacementEvent::EntersBattlefield(Filter::Source),
            action: ReplacementAction::AsEnters(Box::new(e)),
            self_replacement: false,
            optional: false,
        }),
        text,
    ))
}

inventory::submit! { StaticPattern { name: "procedures: as ~ enters, you may exile two [cards] from graveyards; it enters as a copy of one with counters equal to the other's power", priority: 100, parse: s_enter_as_copy_of_one_exiled } }

/// "until ~ is turned face down": for as long as it's face up (CR 611.2b: once it's
/// turned face down the effect has ended for good).
pub(crate) fn until_turned_face_down() -> Duration {
    Duration::WhileCondition(Condition::SelMatches(
        Sel::This,
        Filter::Not(Box::new(Filter::FaceDown)),
    ))
}

/// "As ~ enters or is turned face up, you may choose another creature on the battlefield.
/// If you do, until ~ is turned face down, it becomes a copy of that creature, except
/// [exceptions]." Two replacement effects (CR 614.1c, 614.1e): as it enters, the
/// "You may have ~ enter as a copy of another creature on the battlefield, except
/// [exceptions]" it amounts to (it enters as the copy, so the copied creature's enters
/// abilities apply: Vesuvan Shapeshifter's rulings, CR 707.5), whose copy effect lasts
/// until it's turned face down ([`Procedure::CopyEffectLasts`], a copy exception's
/// additional part, CR 707.9e); and as it's turned face up, it becomes a copy of the
/// chosen creature with the same exceptions and duration (CR 707.2, 708.8).
fn a_copy_until_turned_face_down(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !ctx.is_permanent() {
        return None;
    }
    let lower = block.trim().to_lowercase();
    let rest = lower.strip_prefix("as ~ enters or is turned face up, you may choose another ")?;
    let (noun, rest) = rest.split_once(
        " on the battlefield. if you do, until ~ is turned face down, it becomes a copy of that ",
    )?;
    let rest = rest.strip_prefix(noun)?.strip_prefix(", except ")?;
    // The exceptions as printed (a quoted ability keeps its case).
    let exceptions = &block.trim()[block.trim().len() - rest.len()..];
    let (f, false, "") = parse_object_phrase(noun)? else {
        return None;
    };
    let entering = crate::oracle::parse_ability(
        &format!("You may have ~ enter as a copy of another {noun} on the battlefield, except {exceptions}"),
        ctx,
    )?;
    let mut out = Vec::new();
    let mut mods = None;
    for a in entering {
        let mut kind = a.kind.clone();
        if let AbilityKind::Static(StaticAbility {
            effect:
                StaticEffect::Replacement(ReplacementDef {
                    action: ReplacementAction::AsEnters(e),
                    ..
                }),
            ..
        }) = &mut kind
        {
            let Effect::EnterCopyExceptions(m) = e.as_ref() else {
                return None;
            };
            mods = Some(m.clone());
            **e = Effect::Seq(vec![
                Effect::EnterCopyExceptions(m.clone()),
                Effect::EnterCopyExtra {
                    only_if: None,
                    mods: vec![],
                    effect: Box::new(proc(Procedure::CopyEffectLasts(until_turned_face_down()))),
                },
            ]);
        }
        if matches!(kind, AbilityKind::Unsupported(_)) {
            return None;
        }
        out.push(AbilityDef::new(kind, block));
    }
    let become_copy = Effect::BecomeCopyExcept {
        what: Sel::This,
        of: Sel::Choose {
            chooser: PlayerRef::You,
            filter: Filter::and(vec![
                Filter::Other,
                f,
                Filter::InZone(ZoneKind::Battlefield),
            ]),
            count: Value::Const(1),
            up_to: true,
            store: None,
        },
        duration: until_turned_face_down(),
        exceptions: mods?,
    };
    out.push(AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(
            ReplacementDef {
                event: ReplacementEvent::TurnedFaceUp,
                action: ReplacementAction::AsEnters(Box::new(become_copy)),
                self_replacement: false,
                optional: false,
            },
        ))),
        block,
    ));
    Some(out)
}

inventory::submit! { AbilityPattern { name: "procedures: as ~ enters or is turned face up, you may choose another creature; until ~ is turned face down, it becomes a copy of it", priority: 100, parse: a_copy_until_turned_face_down } }
