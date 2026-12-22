//! Permissions to cast cards from unusual zones at unusual times:
//!
//! - "While you're searching your library, you may cast ~ from your library."
//!   ([`GameRule::CastWhileSearching`], functioning in the library).

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;

fn cast_while_searching(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() {
        return None;
    }
    if end(l).trim() != "while you're searching your library, you may cast ~ from your library" {
        return None;
    }
    let mut s = StaticAbility::new(StaticEffect::Rule(GameRule::CastWhileSearching(
        Filter::Source,
    )));
    s.zone = FunctionZone::Library;
    Some(vec![AbilityDef::new(AbilityKind::Static(s), text)])
}

inventory::submit! { StaticPattern { name: "cast ~ from your library while searching it", priority: 100, parse: cast_while_searching } }

const WHILE_ON_TOP: &str = "for as long as that card remains on top of your library, play with the top card of your library revealed and ";

/// "[cost]: Shuffle your library, then reveal the top card. Until end of turn, for as long
/// as that card remains on top of your library, play with the top card of your library
/// revealed and you may play that card without paying its mana cost." (Temporal
/// Aperture): the compiled "Until end of turn, you may play that card without paying its
/// mana cost." with the term `PlayTerms::while_on_top` (the card was revealed as the top
/// card, so playing with it revealed shows nothing new while it stays there).
fn play_while_on_top(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let block = block.trim();
    if block.contains('\n') || !block.contains("reveal the top card. Until end of turn, ") {
        return None;
    }
    let i = block.find(WHILE_ON_TOP)?;
    let plain = format!("{}{}", &block[..i], &block[i + WHILE_ON_TOP.len()..]);
    let v = crate::oracle::parse_ability(&plain, ctx)?;
    let [a] = v.as_slice() else {
        return None;
    };
    let mut kind = a.kind.clone();
    let body = match &mut kind {
        AbilityKind::Activated(act) => &mut act.body,
        AbilityKind::Triggered(t) => &mut t.body,
        AbilityKind::Spell(s) => &mut s.body,
        _ => return None,
    };
    let Effect::Seq(v) = &mut body.effect else {
        return None;
    };
    let Some(Effect::WithPlayTerms { terms, effect }) = v.last_mut() else {
        return None;
    };
    if !matches!(
        effect.as_ref(),
        Effect::GrantPlayPermission {
            duration: Duration::EndOfTurn,
            free: true,
            ..
        }
    ) {
        return None;
    }
    terms.while_on_top = true;
    Some(vec![AbilityDef::new(kind, block)])
}

inventory::submit! { super::AbilityPattern { name: "until end of turn, for as long as that card remains on top of your library, you may play it", priority: 60, parse: play_while_on_top } }

const YOURS_AND_LESSER: &str = "you may play the card you own exiled this way and each other card exiled this way with lesser mana value than it without paying their mana costs.";
const THOSE: &str = "you may play those cards without paying their mana costs.";

/// "... exiles the top card of their library. Until end of turn, you may play the card you
/// own exiled this way and each other card exiled this way with lesser mana value than it
/// without paying their mana costs." (Triple Triad): the compiled "you may play those
/// cards without paying their mana costs" for the cards exiled this way that you own or
/// whose mana value is less than that of the one you own (X is 0 off the stack, CR
/// 202.3e; Triple Triad's ruling).
fn yours_and_lesser(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let block = block.trim();
    if block.contains('\n') {
        return None;
    }
    let i = block.find(YOURS_AND_LESSER)?;
    let plain = format!(
        "{}{}{}",
        &block[..i],
        THOSE,
        &block[i + YOURS_AND_LESSER.len()..]
    );
    let v = crate::oracle::parse_ability(&plain, ctx)?;
    let [a] = v.as_slice() else {
        return None;
    };
    let mut kind = a.kind.clone();
    let body = match &mut kind {
        AbilityKind::Activated(act) => &mut act.body,
        AbilityKind::Triggered(t) => &mut t.body,
        AbilityKind::Spell(s) => &mut s.body,
        _ => return None,
    };
    let Effect::Seq(v) = &mut body.effect else {
        return None;
    };
    let Some(Effect::WithPlayTerms { effect, .. }) = v.last_mut() else {
        return None;
    };
    let Effect::GrantPlayPermission {
        what, free: true, ..
    } = effect.as_mut()
    else {
        return None;
    };
    let exiled = what.clone();
    if !matches!(exiled, Sel::Var(_)) {
        return None;
    }
    let yours = Sel::Matching(Box::new(exiled.clone()), Filter::OwnedBy(PlayerRel::You));
    *what = Sel::Matching(
        Box::new(exiled),
        Filter::Or(vec![
            Filter::OwnedBy(PlayerRel::You),
            Filter::ManaValue(Cmp::Lt, Box::new(Value::ManaValueOf(Box::new(yours)))),
        ]),
    );
    Some(vec![AbilityDef::new(kind, block)])
}

inventory::submit! { super::AbilityPattern { name: "you may play the card you own exiled this way and each other card exiled this way with lesser mana value", priority: 60, parse: yours_and_lesser } }

/// "While an opponent is searching their library, they exile each card they find. You may
/// play those cards for as long as they remain exiled, and you may spend mana as though it
/// were mana of any color to cast them." ([`GameRule::SearchFoundExiled`]).
fn search_found_exiled(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() {
        return None;
    }
    let t = block.trim();
    if t != "While an opponent is searching their library, they exile each card they find. You may play those cards for as long as they remain exiled, and you may spend mana as though it were mana of any color to cast them." {
        return None;
    }
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Rule(
            GameRule::SearchFoundExiled {
                searchers: PlayerFilter::Opponent,
            },
        ))),
        t,
    )])
}

inventory::submit! { super::AbilityPattern { name: "while an opponent is searching their library, they exile each card they find", priority: 60, parse: search_found_exiled } }
