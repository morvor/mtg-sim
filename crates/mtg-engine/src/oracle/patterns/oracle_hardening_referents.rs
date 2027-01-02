//! Pronouns with no antecedent.
//!
//! An instant's or sorcery's text is its spell ability (CR 113.3a): "it", "that
//! creature", "that player", "its controller" in it refer to an object or player an
//! earlier instruction mentioned (CR 608.2c), never to the spell itself, which oracle
//! text calls "~" ("this spell"). A permanent's ability may say "it" for the permanent
//! itself ("{1}: Put a +1/+1 counter on it" is rare, but "~ gets +1/+1. It gains
//! flying" is common), so there the effect parser's default referent stays the source.
//!
//! For spells, the effect parser's builder starts out with [`NO_REFERENT`] as what "it"
//! and "that player" mean. The pronoun resolvers ([`crate::oracle::effects::object_ref`],
//! [`crate::oracle::effects::player_ref`]) refuse to resolve a pronoun to it, and any
//! compiled ability that still contains it (a pattern that copied the builder's referent
//! directly) is rejected as unsupported by [`has_no_referent`]: a paragraph such as
//! "Search your library for a Dinosaur creature card, put it onto the battlefield, then
//! shuffle. It gains indestructible until your next turn." must not compile to the spell
//! gaining indestructible.
//!
//! "That creature", "that card", "that permanent" and the like are never the source even
//! for a permanent (oracle text calls the source "this creature"/"~"), so they don't
//! resolve to the source's default referent either (see
//! [`crate::oracle::effects::object_ref`]).

use crate::ability::*;
use crate::oracle::effects::Builder;

/// The variable standing for "no antecedent" (never stored by any instruction).
pub const NO_REFERENT: Var = 0x7ffe;

/// What "it" means before anything gave it an antecedent in a spell's text.
pub fn no_referent() -> Sel {
    Sel::Var(NO_REFERENT)
}

/// What "that player" means before anything gave it an antecedent in a spell's text.
pub fn no_player_referent() -> PlayerRef {
    PlayerRef::Var(NO_REFERENT)
}

/// Whether `s` is the "no antecedent" placeholder.
pub fn is_no_referent(s: &Sel) -> bool {
    matches!(s, Sel::Var(v) if *v == NO_REFERENT)
}

/// Whether `p` is the "no antecedent" placeholder, or a player defined by it ("its
/// controller" with no antecedent for "it").
pub fn is_no_player_referent(p: &PlayerRef) -> bool {
    match p {
        PlayerRef::Var(v) => *v == NO_REFERENT,
        PlayerRef::ControllerOf(s) | PlayerRef::OwnerOf(s) => is_no_referent(s),
        _ => false,
    }
}

/// Before a sentence of a spell's text is parsed: if nothing gave "it" an antecedent yet
/// and the spell itself is the sentence's subject ("~ deals 1 damage to each creature"),
/// "it" in later sentences refers to the spell ("If it was kicked, it deals 2 damage to
/// each creature instead."). So does "Then ~ deals damage to that player equal to its
/// power." (River Song).
pub fn note_subject(sentence: &str, b: &mut Builder) {
    let sentence = sentence.strip_prefix("Then ").unwrap_or(sentence);
    if is_no_referent(&b.it) && sentence.starts_with("~ ") {
        b.it = Sel::This;
    }
}

/// Before a sentence of a triggered ability's text is parsed: when the previous sentence
/// ended by naming the object itself ("Whenever a land you control enters, put a +1/+1
/// counter on this creature. It gains flying until end of turn."), or named only it
/// ("Whenever you cast an instant or sorcery spell, ~ gets +1/+1 until end of turn. Untap
/// it."), "it" refers to that object, the latest one named, not to the object or spell
/// the trigger condition named, unless the sentence says "that creature", "that spell",
/// or "that [another object]".
/// The same holds for the second half of "[...] ~, then it [...]", and for "he"/"she" on
/// cards naming a character.
pub fn note_object_last(prev: Option<&str>, sentence: &str, b: &mut Builder) {
    let Some(prev) = prev else {
        return;
    };
    let prev = prev.trim().trim_end_matches('.').trim_end();
    let lower = prev.to_lowercase();
    // "... put a +1/+1 counter on ~", or "~ gets +1/+1 until end of turn" naming nothing
    // else.
    let names_self_last = (prev.ends_with(" ~") && !prev.contains(" or ~"))
        || (prev.starts_with("~ ")
            && !lower.contains(" it")
            && !lower.contains("that ")
            && !lower.contains("target"));
    let next = sentence.to_lowercase();
    // "That creature" / "that spell" / "that scheme" still means the object the trigger
    // condition named.
    const NOT_OBJECTS: &[&str] = &[
        "player",
        "player's",
        "much",
        "many",
        "opponent",
        "opponent's",
        "way",
        "mana",
        "amount",
        "damage",
        "life",
        "number",
        "turn",
        "step",
        "phase",
        "combat",
        "time",
        "color",
        "type",
        "name",
        "choice",
        "mode",
        "counter",
        "counters",
    ];
    let words: Vec<&str> = next.split_whitespace().collect();
    let names_trigger_object = words
        .windows(2)
        .any(|w| w[0] == "that" && !NOT_OBJECTS.contains(&w[1].trim_end_matches([',', '.', ';'])))
        || next.contains("the copy");
    if names_self_last
        && !names_trigger_object
        && matches!(
            b.it,
            Sel::TriggerObject | Sel::TriggerLki | Sel::TriggerSpell | Sel::TriggerObjects
        )
    {
        b.it = Sel::This;
    }
    // "You may sacrifice an artifact. If you don't, tap ~ and it deals 2 damage to you."
    // (Yawgmoth Demon): after an instruction ending with "~", "it" is ~, not the
    // permanent an earlier instruction sacrificed (which wasn't, in this branch). Not when
    // "~" only qualifies what was sacrificed ("sacrifice a creature other than ~").
    if prev.ends_with(" ~")
        && !prev.contains(" or ~")
        && !lower.ends_with(" other than ~")
        && !names_trigger_object
        && matches!(b.it, Sel::Var(v) if v == vars::SACRIFICED)
    {
        b.it = Sel::This;
    }
}

/// "Reveal the top card of your library. If it's a land card, untap ~ and it gets +1/+1
/// until end of turn." (Harsh Deceiver), "Exile an artifact card from your graveyard: Put
/// a +1/+1 counter on ~, then it deals damage equal to its power to any target" (Rust
/// Harvester): when the first half of a clause ends by naming ~ and the second half's
/// subject is "it", that "it" is ~, the nearest antecedent, whatever an earlier sentence
/// or a cost made "it" refer to (a card revealed or exiled).
pub fn note_self_then_it(first: &str, second: &str, b: &mut Builder) {
    let first = first.trim().trim_end_matches('.').trim_end();
    if first.ends_with(" ~")
        && !first.contains(" or ~")
        && !first.to_lowercase().ends_with(" other than ~")
        && second.trim_start().starts_with("it ")
    {
        b.it = Sel::This;
    }
}

/// "Whenever you cast a spell, put a verse counter on ~, then it deals damage equal to
/// the number of verse counters on it ...", "... put a collection counter on ~. Then if
/// there are three or more collection counters on it, sacrifice it.": once an instruction
/// has put counters on the source, "it" is the source, not the spell that triggered the
/// ability.
pub fn note_counters_on_source(e: &mut Effect, b: &mut Builder) {
    if matches!(b.it, Sel::TriggerSpell)
        && matches!(
            last_instruction_mut(e),
            Effect::AddCounters {
                what: Sel::This,
                ..
            }
        )
    {
        b.it = Sel::This;
        // "that spell" still names the spell.
        for p in ["that spell", "that ability"] {
            b.named.push((p.to_string(), Sel::TriggerSpell));
        }
    }
}

/// "Create a 2/2 green Wolf creature token, then put a +1/+1 counter on it for each
/// creature card among those cards.": once the first half of a clause created one token,
/// "it" in the second half is that token (the nearest antecedent), whatever an earlier
/// sentence made "it" refer to (cards revealed or exiled, a target).
pub fn note_created_in_first_half(e: &mut Effect, b: &mut Builder) {
    let mut creates = 0;
    count_creates(e, &mut creates);
    if creates != 1 {
        return;
    }
    let single = match last_instruction_mut(e) {
        Effect::CreateToken { count, .. }
        | Effect::CreateTokenWithPT { count, .. }
        | Effect::CreateTokenCopy { count, .. } => matches!(count, Value::Const(1)),
        _ => false,
    };
    if single {
        b.it = Sel::Var(vars::CREATED);
    }
}

/// The cards the latest search found (see [`note_introduced`]).
pub const INTRODUCED: Var = vars::USER + 1101;

/// What "it" referred to before a text being parsed recorded found cards, so that it can
/// be restored if nothing referred to them (see [`finish_introduced`]).
#[derive(Default)]
pub struct Introduced(Option<Sel>);

/// After a sentence has been parsed: if it ended by bringing new objects into play —
/// creating tokens ("Create a 1/1 white Ally creature token. Put a +1/+1 counter on it
/// for each ...") or finding cards in a library ("Search your library for a Dinosaur
/// creature card, put it onto the battlefield, then shuffle. It gains indestructible ...")
/// — and "it" had no more specific antecedent than the source (or referred to objects an
/// earlier sentence brought into play: the latest ones are the antecedent), later
/// pronouns refer to those objects (the new objects the instruction recorded, CR 400.7).
///
/// Tokens are the objects the latest token-creating instruction created
/// ([`vars::CREATED`], which only such instructions change). The cards a search found are
/// recorded into [`INTRODUCED`] right after the search (inside the same optional or
/// conditional part): the variable the search itself sets ("the objects affected by the
/// most recent effect", [`vars::IT`]) is overwritten by later instructions ("..., then
/// shuffle. You may behold an Elf. If you do, untap that land.": beholding affects the
/// Elf).
pub fn note_introduced(e: &mut Effect, b: &mut Builder, intro: &mut Introduced) {
    let introduced = matches!(b.it, Sel::Var(v) if v == vars::CREATED || v == INTRODUCED);
    // "Whenever one or more creatures ... deal combat damage to a player, create a ...
    // token. Put ... counters on it": a plural trigger object is "them", never "it".
    let plural_trigger = matches!(b.it, Sel::TriggerObjects);
    if !(matches!(b.it, Sel::This) || is_no_referent(&b.it) || introduced || plural_trigger) {
        return;
    }
    let mut creates = 0;
    count_creates(e, &mut creates);
    let last = last_instruction_mut(e);
    if plural_trigger
        && !matches!(
            last,
            Effect::CreateToken { .. }
                | Effect::CreateTokenWithPT { .. }
                | Effect::CreateTokenCopy { .. }
        )
    {
        return;
    }
    match last {
        Effect::CreateToken { .. }
        | Effect::CreateTokenWithPT { .. }
        | Effect::CreateTokenCopy { .. }
            if creates == 1 =>
        {
            b.it = Sel::Var(vars::CREATED);
        }
        e if creates == 1 && creates_by_name(e) => b.it = Sel::Var(vars::CREATED),
        // "You may sacrifice a creature. If you do, you gain life equal to its power.":
        // the sacrificed permanent, as it last existed.
        Effect::Sacrifice {
            who: PlayerRef::You,
            count: Value::Const(1),
            ..
        } if !introduced
            && !crate::oracle::raw_text()
                .to_lowercase()
                .contains("that card") =>
        {
            // ("Return that card": the card in the graveyard, which this doesn't track.)
            b.it_is_sacrificed();
        }
        Effect::Search { .. } => {
            let search = std::mem::replace(last, Effect::Noop);
            *last = Effect::Seq(vec![
                search,
                Effect::Store {
                    var: INTRODUCED,
                    sel: Sel::Var(vars::IT),
                },
            ]);
            intro.0.get_or_insert_with(|| b.it.clone());
            b.it = Sel::Var(INTRODUCED);
        }
        _ => {}
    }
}

/// At the end of a text: keeps the [`INTRODUCED`] stores if something refers to the
/// found cards, or removes them and restores "it" otherwise (so the compiled
/// ability is unchanged for texts without such a pronoun). Done for each instruction before
/// they are joined into one effect, so each keeps its own shape.
pub fn finish_introduced(effects: Vec<Effect>, b: &mut Builder, intro: Introduced) -> Vec<Effect> {
    let Some(before) = intro.0 else {
        return effects;
    };
    let mentioned = effects.iter().any(|e| {
        serde_json::to_string(e).is_ok_and(|s| s.contains(&format!("{{\"Var\":{INTRODUCED}}}")))
    });
    if mentioned {
        return effects;
    }
    abandon_introduced(b, Introduced(Some(before)));
    effects
        .into_iter()
        .filter(|e| !is_introduced_store(e))
        .map(strip_introduced)
        .collect()
}

/// A text failed to parse: "it" no longer refers to cards it found.
pub fn abandon_introduced(b: &mut Builder, intro: Introduced) {
    if let Some(before) = intro.0 {
        if matches!(b.it, Sel::Var(v) if v == INTRODUCED) {
            b.it = before;
        }
    }
}

fn is_introduced_store(e: &Effect) -> bool {
    matches!(e, Effect::Store { var, .. } if *var == INTRODUCED)
}

/// Removes the [`INTRODUCED`] stores from an effect.
fn strip_introduced(e: Effect) -> Effect {
    match e {
        Effect::Seq(v) => Effect::seq(
            v.into_iter()
                .filter(|x| !is_introduced_store(x))
                .map(|x| crate::trigger_timing::stripped(x, strip_introduced))
                .collect(),
        ),
        Effect::If {
            cond,
            then,
            otherwise,
        } => Effect::If {
            cond,
            then: Box::new(strip_introduced(*then)),
            otherwise: Box::new(strip_introduced(*otherwise)),
        },
        Effect::May { who, effect } => Effect::May {
            who,
            effect: Box::new(strip_introduced(*effect)),
        },
        e => e,
    }
}

/// After an instruction that named a player as "its owner" or "its controller" ("Return
/// target permanent to its owner's hand, then that player discards a card.", "Counter
/// target spell unless its controller pays {1}. That player discards a card."): if
/// "that player" had no antecedent yet, it's that player now.
pub fn note_player_mention(text: &str, b: &mut Builder) {
    if !is_no_player_referent(&b.it_player) {
        return;
    }
    let l = text.to_lowercase();
    // "~'s owner draws a card, then that player may ..." (Pendant of Prosperity).
    for (p, owner) in [("~'s owner ", true), ("~'s controller ", false)] {
        if l.starts_with(p) {
            let this = Box::new(Sel::This);
            b.it_player = if owner {
                PlayerRef::OwnerOf(this)
            } else {
                PlayerRef::ControllerOf(this)
            };
            return;
        }
    }
    if is_no_referent(&b.it) {
        return;
    }
    // "Target creature's owner shuffles it into their library. Then that player ...",
    // "The owner of target artifact or creature ...": the player the subject names.
    let target_owner = l.starts_with("the owner of target ")
        || (l.starts_with("target ")
            && l.split_once("'s owner ")
                .is_some_and(|(x, _)| x.split(' ').count() <= 4));
    let target_controller = l.starts_with("the controller of target ")
        || (l.starts_with("target ")
            && l.split_once("'s controller ")
                .is_some_and(|(x, _)| x.split(' ').count() <= 4));
    let owner = l.contains("its owner") || (target_owner && matches!(b.it, Sel::Target(_)));
    let controller =
        l.contains("its controller") || (target_controller && matches!(b.it, Sel::Target(_)));
    // Neither, or both (ambiguous).
    if owner == controller {
        return;
    }
    let it = Box::new(b.it.clone());
    b.it_player = if owner {
        PlayerRef::OwnerOf(it)
    } else {
        PlayerRef::ControllerOf(it)
    };
}

/// The instruction an effect ends with (looking into sequences and optional parts).
fn last_instruction_mut(e: &mut Effect) -> &mut Effect {
    let descend = match &*e {
        Effect::Seq(v) => !v.is_empty(),
        Effect::May { .. } => true,
        Effect::If { otherwise, .. } => matches!(**otherwise, Effect::Noop),
        _ => false,
    };
    if !descend {
        return e;
    }
    match e {
        Effect::Seq(v) => {
            let n = v.len();
            last_instruction_mut(&mut v[n - 1])
        }
        Effect::May { effect, .. } => last_instruction_mut(effect),
        Effect::If { then, .. } => last_instruction_mut(then),
        other => other,
    }
}

fn count_creates(e: &Effect, n: &mut usize) {
    match e {
        Effect::Seq(v) => v.iter().for_each(|x| count_creates(x, n)),
        Effect::May { effect, .. } => count_creates(effect, n),
        Effect::If {
            then, otherwise, ..
        } => {
            count_creates(then, n);
            count_creates(otherwise, n);
        }
        Effect::CreateToken { .. }
        | Effect::CreateTokenWithPT { .. }
        | Effect::CreateTokenCopy { .. } => *n += 1,
        _ if creates_by_name(e) => *n += 1,
        _ => {}
    }
}

/// "Create a Baneslayer Angel token", "target opponent creates a tapped Baneslayer Angel
/// token" (CR 111.11).
fn creates_by_name(e: &Effect) -> bool {
    match e {
        Effect::Custom(n) => super::tokens_copies_create::is_named_token(n),
        Effect::AsPlayer { effect, .. } => {
            matches!(&**effect, Effect::Custom(n) if super::tokens_copies_create::is_named_token(n))
        }
        _ => false,
    }
}

/// Whether a compiled ability refers to an object or player through a pronoun that had
/// no antecedent (so the compiler didn't understand what it refers to): the spell's
/// [`NO_REFERENT`], or the trigger grammar's [`PlayerRef::NoSinglePlayer`] ("that player"
/// or "they" after a trigger condition naming several players, or none; CR 608.2c: the
/// text names no player for it to be).
pub fn has_no_referent(a: &AbilityDef) -> bool {
    let needle = format!("\"Var\":{NO_REFERENT}");
    serde_json::to_string(&a.kind)
        .is_ok_and(|s| s.contains(&needle) || s.contains("\"NoSinglePlayer\""))
}
