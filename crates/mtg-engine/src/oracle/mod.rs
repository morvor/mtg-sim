//! Oracle text compiler: turns Scryfall oracle text into [`crate::ability`] structures.
//!
//! Pipeline:
//! 1. **Normalize** ([`normalize`]): strip reminder text, replace self-references
//!    (the card's name, "this creature", "this spell", ...) with `~`, normalize dashes.
//! 2. **Split** into abilities: one per line; bullet lines (`•`) attach to the preceding
//!    modal line ("Choose one —").
//! 3. **Classify and parse** each ability ([`parse_ability`]): keyword lines, activated
//!    abilities (`cost: effect`), triggered abilities (`When/Whenever/At ...`), static
//!    abilities, and spell text (instants/sorceries).
//!
//! Anything not understood is kept as [`AbilityKind::Unsupported`] and reported in
//! [`Compiled::unsupported`], so card support can be measured precisely.

pub mod costs;
pub mod effects;
pub mod keywords;
pub mod patterns;
pub mod phrases;
pub mod render;
pub mod self_refs;
pub mod statics;
pub mod triggers;

use crate::ability::*;
use crate::card::Layout;
use crate::types::*;

/// Information about the card face being compiled.
pub struct CompileContext<'a> {
    pub card_name: &'a str,
    pub full_name: &'a str,
    pub type_line: &'a TypeLine,
    pub layout: Layout,
    pub face_index: usize,
    /// Scryfall's keyword list for the card (hints for keyword parsing).
    pub keywords: &'a [String],
    pub power: Option<&'a str>,
    pub toughness: Option<&'a str>,
}

impl CompileContext<'_> {
    pub fn is_spell(&self) -> bool {
        self.type_line.card_types.contains(CardType::Instant)
            || self.type_line.card_types.contains(CardType::Sorcery)
    }
    pub fn is_permanent(&self) -> bool {
        self.type_line.card_types.has_permanent_type()
    }
}

#[derive(Default)]
pub struct Compiled {
    pub abilities: Vec<Ability>,
    pub unsupported: Vec<String>,
    /// Blocks replaced by hand-written definitions ([`crate::cards`]).
    pub manual: Vec<String>,
}

thread_local! {
    static NO_MANUAL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static RAW_TEXT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    static CARD_NAME: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// The name of the card (face) being compiled on this thread, for phrases that name it
/// ("a creature named ~", CR 201.2) parsed where the compile context isn't at hand
/// (`FilterSuffixPattern`s). Empty when unknown.
pub fn card_name() -> String {
    CARD_NAME.with(|r| r.borrow().clone())
}

/// The raw (un-normalized) oracle text of the face being compiled on this thread.
/// Normalization merges the card's name and "this creature" into `~`; patterns that must
/// tell them apart (a quoted ability granted to another object, where "this creature" is
/// the object that gets it but the card's name is still the card) can look here.
pub fn raw_text() -> String {
    RAW_TEXT.with(|r| r.borrow().clone())
}

/// Runs `f` with [`raw_text`] reading `text` (a rewording of the face's text that a
/// pattern compiles instead of it), then restores it.
pub(crate) fn with_raw_text<R>(text: &str, f: impl FnOnce() -> R) -> R {
    let prev = RAW_TEXT.with(|r| r.replace(text.to_string()));
    let out = f();
    RAW_TEXT.with(|r| *r.borrow_mut() = prev);
    out
}

/// Runs `f` with hand-written definitions ([`crate::cards`]) disabled on this thread, so
/// that what the compiler parses on its own can be checked (`manual-check`).
pub fn without_manual<T>(f: impl FnOnce() -> T) -> T {
    let prev = NO_MANUAL.with(|c| c.replace(true));
    let r = f();
    NO_MANUAL.with(|c| c.set(prev));
    r
}

/// `text` with each character whose lowercase is another length in UTF-8 (the Kelvin sign,
/// 'İ', 'Ⱥ') written in lowercase. The compiler finds words in a lowercased copy of a text
/// and cuts the text itself at the same byte offsets, which then fall on the same
/// characters. (No Oracle text has such a character; arbitrary text can.)
pub(crate) fn case_stable(text: &str) -> std::borrow::Cow<'_, str> {
    let stable = |c: char| {
        let mut l = c.to_lowercase();
        l.next().is_some_and(|x| x.len_utf8() == c.len_utf8()) && l.next().is_none()
    };
    if text.chars().all(stable) {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if stable(c) {
            out.push(c);
        } else {
            out.extend(c.to_lowercase());
        }
    }
    std::borrow::Cow::Owned(out)
}

/// Compiles a face's oracle text.
pub fn compile(text: &str, ctx: &CompileContext) -> Compiled {
    let text = case_stable(text);
    let text: &str = &text;
    RAW_TEXT.with(|r| *r.borrow_mut() = text.to_string());
    let prev_name = CARD_NAME.with(|r| r.replace(ctx.card_name.to_string()));
    let mut out = Compiled::default();
    let norm = normalize(text, ctx);
    let manual_ok = !NO_MANUAL.with(|c| c.get());
    let blocks = crate::oracle_ext::group_blocks(split_abilities(&norm), ctx);
    // The same blocks with gendered and plural self-references made neuter and singular,
    // tried for a block that doesn't parse as written.
    let neuter_norm = normalize_neuter(text, ctx);
    let neuter_blocks = if neuter_norm == norm {
        vec![]
    } else {
        crate::oracle_ext::group_blocks(split_abilities(&neuter_norm), ctx)
    };
    let neuter_blocks = if neuter_blocks.len() == blocks.len() {
        neuter_blocks
    } else {
        vec![]
    };
    for (bi, block) in blocks.into_iter().enumerate() {
        // A genuinely unique ability written by hand (compile-first policy, see `cards`).
        if let Some(m) = manual_ok
            .then(|| crate::cards::lookup(ctx.full_name, ctx.face_index, &block))
            .flatten()
        {
            out.abilities.append(&mut (m.build)(ctx));
            out.manual.push(block);
            continue;
        }
        // A pronoun left without an antecedent, or an instruction to repeat a process
        // outside any process, means the text wasn't understood (so does a reflexive
        // ability read as having an intervening "if" its text doesn't have, and "that much"
        // read as the amount of an event in an ability that has none).
        let understood = |v: &Vec<Ability>| {
            !v.iter().any(|a| {
                patterns::oracle_hardening_referents::has_no_referent(a)
                    || crate::repeat_process::has_stray_repeat(a)
                    || patterns::filters_relational::unresolved(a)
                    || patterns::reflexive_intervening_if::misread(a)
                    || patterns::that_much_of_condition::misread(a)
            })
        };
        let parsed = parse_ability(&block, ctx).filter(understood).or_else(|| {
            let alt = neuter_blocks.get(bi).filter(|b| **b != block)?;
            parse_ability(alt, ctx)
                .filter(understood)
                .map(|v| v.into_iter().map(|a| with_text(a, &block)).collect())
        });
        match parsed {
            Some(mut abilities) => {
                // A static permission and its "this way" rider (CR 607.2h).
                patterns::played_this_way::link_riders(&mut abilities, bi);
                // "... and the rest ..." with one verb: one move (CR 608.2f).
                out.abilities
                    .append(&mut crate::one_move::join(abilities, &block))
            }
            None => {
                out.unsupported.push(block.clone());
                out.abilities.push(AbilityDef::new(
                    AbilityKind::Unsupported(block.clone()),
                    block,
                ));
            }
        }
    }
    statics::restrict_enchanted_creature(&mut out.abilities);
    patterns::other_than_attached::apply(&mut out.abilities, ctx);
    // Each "the power of a creature you control" a choice of its own, made as the
    // instruction that uses it is applied (CR 608.2d).
    crate::chosen_object_value::number_and_hoist(&mut out.abilities);
    // "The exiled card" of an ability that exiled it itself: the one it exiled this time.
    patterns::exiled_by_this_ability::apply(&mut out.abilities);
    // Characteristic-defining abilities implied by the type line/P/T.
    if let Some(cda) = statics::star_pt_cda(&norm, ctx) {
        // Replace an unsupported CDA line if the star P/T was handled.
        out.abilities.push(cda);
    }
    CARD_NAME.with(|r| *r.borrow_mut() = prev_name);
    out
}

/// The abilities of `block`, another of the card's blocks than the one being read ("It gains
/// ~'s other abilities"), as [`compile`] reads them.
pub(crate) fn parse_other_block(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    parse_ability(block, ctx).map(|v| crate::one_move::join(v, block))
}

/// `a` with the block text `text` (an ability parsed from another wording of its block
/// keeps the block's own text).
fn with_text(a: Ability, text: &str) -> Ability {
    if a.text == text {
        return a;
    }
    AbilityDef::with_link(a.kind.clone(), text, a.link)
}

/// Normalizes oracle text for parsing.
pub fn normalize(text: &str, ctx: &CompileContext) -> String {
    normalize_impl(text, ctx, false)
}

/// [`normalize`]; `alt`: also a planeswalker's first name that's its own subtype
/// ("Garruk" on Garruk Relentless), for blocks that don't parse otherwise.
fn normalize_impl(text: &str, ctx: &CompileContext, alt: bool) -> String {
    let mut s = strip_reminder(text);
    s = s
        .replace('\u{2212}', "-")
        .replace('\u{2014}', "—")
        .replace('\u{2019}', "'")
        .replace('\u{201C}', "\"")
        .replace('\u{201D}', "\"")
        // Older wording, still in the Oracle text of a few playtest cards (CR 202.3).
        .replace("converted mana cost", "mana value")
        // A comma inside a closing quote before "where X is" belongs to the sentence:
        // `tokens with "[ability]," where X is ...` (Vren, the Relentless).
        .replace(",\" where X is ", "\", where X is ");
    s = self_refs::thousands(&s);
    // Self references.
    let mut names: Vec<String> = vec![ctx.card_name.to_string()];
    if ctx.full_name != ctx.card_name {
        names.push(ctx.full_name.to_string());
    }
    if ctx.type_line.supertypes.contains(Supertype::Legendary) {
        if let Some((short, _)) = ctx.card_name.split_once(',') {
            names.push(short.to_string());
        }
        if let Some((short, _)) = ctx.card_name.split_once(" of ") {
            // "General Kudro" (General Kudro of Drannith): a title and a name.
            let titled = short
                .split_once(' ')
                .is_some_and(|(title, name)| self_refs::is_title(title) && !name.contains(' '));
            if !short.contains(' ') || titled {
                names.push(short.to_string());
            }
        }
        // A regnal number ("King Darien XLVIII" is "King Darien").
        if let Some((short, num)) = ctx.card_name.rsplit_once(' ') {
            if short.contains(' ') && num.len() > 1 && num.chars().all(|c| "IVXLCDM".contains(c)) {
                names.push(short.to_string());
            }
        }
        // "Captain Kirk" (Captain James T. Kirk).
        names.extend(self_refs::title_and_surname(ctx.card_name));
    }
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    // In a quoted ability granted to other objects, "named [the card's name]" is that name,
    // not a reference to the object that has the ability (Food Fight: "permanents named
    // Food Fight").
    // (A quote's text normalized on its own counts as quoted.)
    let quoted_alone =
        !s.contains('"') && RAW_TEXT.with(|r| r.borrow().contains(&format!("\"{}", text.trim())));
    let protected = if quoted_alone {
        let (inner, kept) = self_refs::protect_names_in_quotes(&format!("\"{s}\""), &names);
        (inner[1..inner.len() - 1].to_string(), kept)
    } else {
        self_refs::protect_names_in_quotes(&s, &names)
    };
    s = protected.0;
    for n in &names {
        // A short name, or a name that's also a subtype ("Assembly-Worker"), is the card
        // only as a whole word not used as the subtype (see `self_refs`).
        let subtype = crate::types::subtype_kind(n).is_some();
        if n.is_empty() {
        } else if subtype || (n != ctx.card_name && n != ctx.full_name) {
            s = self_refs::replace_self_name(&s, n, subtype);
        } else {
            s = s.replace(n.as_str(), "~");
        }
    }
    // Legendary cards are also called by the first word(s) of their name ("Whenever Edgar
    // attacks" on Edgar Markov, "Zur" for Zur the Enchanter, "Jedit Ojanen" for Jedit
    // Ojanen of Efrava): the longest such prefix first.
    if let Some(first) = short_first_name(ctx, alt) {
        let words: Vec<&str> = ctx.card_name.split(' ').collect();
        for k in (2..words.len()).rev() {
            let prefix = words[..k].join(" ");
            if words[k - 1]
                .chars()
                .next()
                .is_some_and(|c| c.is_uppercase())
            {
                s = replace_word(&s, &prefix, "~");
            }
        }
        if crate::types::subtype_kind(first).is_some() {
            s = self_refs::replace_self_name(&s, first, true);
        } else {
            s = replace_word(&s, first, "~");
        }
    }
    const SELF_REFS: [&str; 23] = [
        "this creature",
        "this artifact",
        "this enchantment",
        "this land",
        "this permanent",
        "this spell",
        "this card",
        "this Aura",
        "this Equipment",
        "this Vehicle",
        "this token",
        "this planeswalker",
        "this Saga",
        "this battle",
        "this Class",
        "this Case",
        "this Room",
        "this Fortification",
        "this Spacecraft",
        "this Siege",
        "this Mount",
        "this object",
        "this scheme",
    ];
    for r in SELF_REFS {
        s = replace_ci(&s, r, "~");
    }
    self_refs::restore_names(&s, &protected.1)
}

/// [`normalize`], with a planeswalker's first name that's its subtype read as its name
/// where it isn't used as the subtype, a legendary character's "he", "him" and "her"
/// (CR 201.5) and a plural name's verbs and "they" (see `self_refs`) in their neuter
/// singular forms: the text a block that doesn't parse as written is parsed from
/// instead.
pub fn normalize_neuter(text: &str, ctx: &CompileContext) -> String {
    let mut s = normalize_impl(text, ctx, true);
    if ctx.type_line.supertypes.contains(Supertype::Legendary) {
        s = self_refs::neuter_pronouns(&s);
    }
    self_refs::singular_self(&s)
}

/// The first word of a legendary card's name when it can stand for the card: not a
/// subtype ("Ajani", "Sliver"), a title ("Captain", "General") or an article.
fn short_first_name<'a>(ctx: &CompileContext<'a>, alt: bool) -> Option<&'a str> {
    if !ctx.type_line.supertypes.contains(Supertype::Legendary) || ctx.card_name.contains(',') {
        return None;
    }
    let (first, _) = ctx.card_name.split_once(' ')?;
    let ok = first.chars().count() >= 3
        && first.chars().next().is_some_and(|c| c.is_uppercase())
        && first
            .chars()
            .all(|c| c.is_alphabetic() || c == '-' || c == '\'')
        && !first.ends_with("'s")
        // A planeswalker's own subtype is its character's name ("Garruk Relentless",
        // "Sarkhan the Mad"); other subtypes aren't ("Sliver Queen").
        && (crate::types::subtype_kind(first).is_none()
            || (alt
                && crate::types::subtype_kind(first) == Some(crate::types::SubtypeKind::Planeswalker)
                && ctx.type_line.subtypes.iter().any(|s| s.as_str() == first)))
        && !self_refs::is_title(first)
        && !matches!(
            first,
            "The" | "Space" | "Lander" | "Marit" | "Mitotic" | "Professor"
        );
    ok.then_some(first)
}

/// Replaces whole-word, case-sensitive occurrences of `word` ("Edgar" but not
/// "Edgarian"; "Edgar's" is fine).
fn replace_word(s: &str, word: &str, rep: &str) -> String {
    let is_word = |c: char| c.is_alphanumeric() || c == '-';
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while let Some(pos) = s[i..].find(word) {
        let start = i + pos;
        let end = start + word.len();
        let before = s[..start].chars().next_back();
        let after = s[end..].chars().next();
        // Part of a longer proper name ("a token named Tuktuk the Returned").
        let rest = &s[end..];
        let rest = rest
            .strip_prefix(" the ")
            .or_else(|| rest.strip_prefix(" of "))
            .or_else(|| rest.strip_prefix(' '))
            .unwrap_or("");
        let longer_name = rest.chars().next().is_some_and(|c| c.is_uppercase());
        out.push_str(&s[i..start]);
        if before.is_some_and(|c| is_word(c) || c == '\'')
            || after.is_some_and(is_word)
            || longer_name
        {
            out.push_str(word);
        } else {
            out.push_str(rep);
        }
        i = end;
    }
    out.push_str(&s[i..]);
    out
}

fn replace_ci(s: &str, pat: &str, rep: &str) -> String {
    let lower = s.to_lowercase();
    let lp = pat.to_lowercase();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while let Some(pos) = lower[i..].find(&lp) {
        let start = i + pos;
        let end = start + lp.len();
        // Word boundary after.
        let next = lower[end..].chars().next();
        if next.is_some_and(|c| c.is_alphanumeric()) {
            out.push_str(&s[i..end]);
            i = end;
            continue;
        }
        out.push_str(&s[i..start]);
        out.push_str(rep);
        i = end;
    }
    out.push_str(&s[i..]);
    out
}

/// Removes parenthesized reminder text.
pub fn strip_reminder(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0;
    for ch in text.chars() {
        match ch {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            c if depth == 0 => out.push(c),
            _ => {}
        }
    }
    // Clean up spaces left behind.
    out.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Splits normalized text into ability blocks; bullets join their modal header.
pub fn split_abilities(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        if l.starts_with('•') && !out.is_empty() {
            let last = out.last_mut().unwrap();
            last.push('\n');
            last.push_str(l);
        } else {
            out.push(l.to_string());
        }
    }
    out
}

/// Parses one ability block. Returns None if not understood.
pub fn parse_ability(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let text = block.trim();
    // Ability words (CR 207.2c) have no rules meaning: "Landfall — Whenever ...".
    let text = strip_ability_word(text);
    // Pluggable whole-ability patterns (level up, class levels, sagas, ...).
    if let Some(v) = crate::oracle_ext::parse_ability_ext(text, ctx) {
        return Some(v);
    }
    // Keyword lines.
    if let Some(kws) = keywords::parse_keyword_line(text, ctx) {
        return Some(kws);
    }
    // Activated abilities: "cost: effect".
    if let Some((cost_s, eff_s)) = split_cost(text) {
        if let Some(a) = parse_activated(cost_s, eff_s, text, ctx) {
            return Some(vec![a]);
        }
        return None;
    }
    // Triggered abilities.
    let lower = text.to_lowercase();
    if lower.starts_with("when ") || lower.starts_with("whenever ") || lower.starts_with("at ") {
        if let Some(a) = triggers::parse_triggered(text, ctx) {
            return Some(vec![a]);
        }
        // An instant or sorcery's "Whenever a creature attacks this turn, ..." is a spell
        // ability creating a delayed triggered ability (CR 603.7b).
        if !ctx.is_spell() {
            return None;
        }
    }
    // Spell abilities for instants and sorceries.
    if ctx.is_spell() {
        if let Some(a) = statics::parse_spell_static(text, ctx) {
            return Some(vec![a]);
        }
        let body = effects::other_than_sole_target(effects::parse_body(text, ctx)?);
        return Some(vec![AbilityDef::new(
            AbilityKind::Spell(SpellAbility { body }),
            text,
        )]);
    }
    // Static abilities.
    statics::parse_static(text, ctx).map(|v| v.into_iter().collect())
}

/// Whether `s` is written like a title: every word begins with a capital letter but
/// articles, "and" and short prepositions ("Shaka, When the Walls Fell").
pub(crate) fn is_title_cased(s: &str) -> bool {
    s.split_whitespace().all(|w| {
        w.starts_with(|c: char| c.is_uppercase())
            || matches!(
                w,
                "of" | "the"
                    | "a"
                    | "an"
                    | "and"
                    | "to"
                    | "in"
                    | "on"
                    | "for"
                    | "with"
                    | "from"
                    | "at"
                    | "by"
            )
    })
}

/// Strips a leading ability word ("Landfall — ", "Threshold — ").
pub fn strip_ability_word(text: &str) -> &str {
    if let Some((head, rest)) = text.split_once(" — ") {
        let words = head.split_whitespace().count();
        // Flavor words can be longer ("Lord of the Pyrrhian Legions — Whenever ..."):
        // up to six words before a triggered ability (not a list of Saga chapters).
        // So can one before an activated ability with a mana cost ("I've Come Up with a
        // New Recipe! — {1}{G}{U}, {T}: ...").
        // So can a title-cased one before any other ability ("The Will of the Hive Mind —
        // Other creatures you control ...", "Top of the Food Chain — ~'s power is ...").
        let title_cased = is_title_cased(head);
        // A flavor word may contain a comma when it's title-cased ("In You, All Things
        // Are Possible — Whenever ...", CR 207.2d).
        let long_flavor_word = (!head.contains(',') || title_cased)
            && ((words <= 6 && (rest.starts_with("When") || rest.starts_with("At ")))
                || (words <= 8 && rest.starts_with('{'))
                || (words <= 7
                    && title_cased
                    && rest.starts_with(|c: char| c.is_uppercase() || c == '~')));
        let looks_like_word = (words <= 4 || long_flavor_word)
            // An ability word starts its line: not a mode's name on a later line
            // ("Tiered\n• Thunder — {0} — ...", CR 702.183a).
            && !head.contains('\n')
            && !head.contains(':')
            && !head.to_lowercase().starts_with("choose")
            // ("~ Formula": a flavor word with the card's name in it.)
            // ("10,000 Needles", "... Catch", "Throw ...": a flavor word may start with a
            // number or an ellipsis, CR 207.2d.)
            && head
                .trim_start_matches("...")
                .trim_start()
                .chars()
                .next()
                .is_some_and(|c| c.is_uppercase() || c == '~' || c.is_ascii_digit())
            && !head.contains('{')
            // Not a dash inside a quoted ability ("All creatures have "Boast — ...").
            && !head.contains('"')
            // "Companion — [condition]" is a keyword, not an ability word (CR 702.139a);
            // so are "Forecast — [activated ability]" (CR 702.57a) and "Max speed —
            // [ability]" (CR 702.178a).
            && head != "Companion"
            && head != "Forecast"
            && head != "Max speed"
            // Nor is "Power-up — [cost]: [effect]" (CR 702.193a).
            && head != "Power-up"
            // Nor is "Boast — [activated ability]" (CR 702.142a), nor "Exhaust —
            // [activated ability]" (CR 702.177a).
            && head != "Boast"
            && head != "Exhaust"
            // Nor are a Case's "To solve — [Condition]" and "Solved — [Ability]"
            // (CR 720.3).
            && head != "To solve"
            && head != "Solved";
        if looks_like_word {
            return rest;
        }
    }
    text
}

/// Splits "cost: effect" at the first top-level colon (not inside quotes).
pub fn split_cost(text: &str) -> Option<(&str, &str)> {
    let mut in_quote = false;
    for (i, ch) in text.char_indices() {
        match ch {
            '"' => in_quote = !in_quote,
            ':' if !in_quote => {
                let (c, e) = (&text[..i], &text[i + 1..]);
                // Heuristic: costs are short and don't start with trigger words.
                let cl = c.to_lowercase();
                if cl.starts_with("when") || cl.starts_with("at ") || c.len() > 120 {
                    return None;
                }
                return Some((c.trim(), e.trim()));
            }
            _ => {}
        }
    }
    None
}

fn parse_activated(cost_s: &str, eff_s: &str, full: &str, ctx: &CompileContext) -> Option<Ability> {
    // An amount chosen as the cost is paid ("Remove one or more +1/+1 counters from ~") is
    // the ability's X (see `patterns::cost_parts`).
    let amount_x = patterns::cost_parts::amount_as_x(cost_s);
    let cost_s = amount_x.as_ref().map_or(cost_s, |(c, _)| c.as_str());
    let (cost, loyalty) = costs::parse_cost(cost_s)?;
    // Activation restrictions at the end of the effect text — or, for a modal ability,
    // at the end of its header line ("{G}: Choose one. Activate only once each turn.").
    let modal_restricted = eff_s.split_once('\n').and_then(|(head, modes)| {
        let (h, timing, max, any) = costs::split_activation_restrictions(head);
        (h.len() < head.trim().len()).then(|| (format!("{h}\n{modes}"), timing, max, any))
    });
    let (eff_text, timing, max_per_turn, any_player) = match &modal_restricted {
        Some((t, timing, max, any)) => (t.as_str(), *timing, *max, *any),
        None => costs::split_activation_restrictions(eff_s),
    };
    // "This ability costs {1} less to activate for each ..." (CR 602.2b, 601.2f).
    let (eff_text, own_cost) =
        match patterns::activation_cost_modifiers::split_own_cost_sentence(eff_text) {
            Some((head, sentence)) => (head, Some(sentence)),
            None => (eff_text, None),
        };
    // "This ability can't be copied." (CR 113.6g, 707.10).
    let (eff_text, cant_be_copied) = match patterns::rule_statics::strip_cant_be_copied(eff_text) {
        Some(rest) => (rest, true),
        None => (eff_text.to_string(), false),
    };
    let eff_text = eff_text.as_str();
    // "X can't be 0." (CR 107.3a): a condition on the value announced for X in the cost.
    let cost_has_x = cost.mana.as_ref().is_some_and(|m| m.has_x())
        || cost.parts.iter().any(crate::casting::cost_part_has_x);
    let x_not_zero = cost_has_x
        .then(|| patterns::r107_x_cant_be_zero::strip(eff_text))
        .flatten();
    let eff_text = x_not_zero.as_deref().unwrap_or(eff_text);
    // "Spend only black mana on X." (see `payment_rules.rs`): a rule about paying the X in
    // the cost.
    let x_spend = cost_has_x
        .then(|| patterns::payment_rules::strip_x_spend(eff_text))
        .flatten();
    let eff_text = x_spend.as_ref().map_or(eff_text, |(t, _)| t.as_str());
    // "Remove any number of +1/+1 counters from ~: Create that many ... tokens."
    let amount_eff = amount_x
        .as_ref()
        .and_then(|_| patterns::cost_parts::effect_with_amount(eff_text));
    let eff_text = amount_eff.as_deref().unwrap_or(eff_text);
    // CR 400.7j: "the exiled card" is the card the cost exiled.
    // CR 107.3a, 107.3k: an X in the activation cost defines X for the ability.
    let x = patterns::value_grammar::cost_has_x(cost_s);
    let body = patterns::cost_parts::with_amount_x(amount_x.is_some(), || {
        patterns::value_grammar::with_x_defined(x, || {
            // "Sacrifice another creature: Draw X cards, where X is that creature's
            // power.": the sacrificed creature (see `patterns::value_results`).
            let sac_text = patterns::value_results::cost_sacrificed_text(&cost, eff_text);
            let eff_text = sac_text.as_deref().unwrap_or(eff_text);
            match crate::zones::cost_exiled_text(&cost, eff_text) {
                Some(text) => {
                    effects::parse_body_with_it(&text, ctx, Sel::Var(crate::zones::COST_EXILED))
                }
                // "{U}, Exile the top card of your library: If it's a snow land card, ...":
                // "it" would be the exiled card, but the effect has no referent for it
                // (it would read as the source): not read.
                None if crate::zones::cost_exiles_a_card(&cost)
                    && ["if it ", "if it's ", "if it’s "]
                        .iter()
                        .any(|p| eff_text.to_lowercase().starts_with(p)) =>
                {
                    None
                }
                // "Sacrifice another nontoken creature: Return that card to the
                // battlefield ...": the card the cost sacrificed (CR 400.7j).
                None => match patterns::value_results::cost_sacrificed_card(&cost, eff_text) {
                    Some(name) => effects::parse_body_naming(
                        eff_text,
                        ctx,
                        name,
                        Sel::Var(crate::ability::vars::SACRIFICED),
                    ),
                    None => effects::parse_body(eff_text, ctx),
                },
            }
        })
    })?;
    // CR 605.1a: no target, could add mana, not a loyalty ability, and neither its cost
    // nor its effect moves a card to or from a library.
    let is_mana = effects::is_mana_effect(&body.effect)
        && body.targets.is_empty()
        && !loyalty
        && !touches_library(&cost, &body.effect);
    // Target slots of one target each, for "if it targets ..." (0 if there are others).
    let target_slots = if body
        .targets
        .iter()
        .all(|t| t.max.as_const() == Some(1) && t.fixed_min() == Some(1))
    {
        body.targets.len()
    } else {
        0
    };
    let mut act = ActivatedAbility::new(cost, body);
    if let Some(sentence) = own_cost {
        act.own_cost_changes.push(
            patterns::activation_cost_modifiers::parse_own_cost_change_n(
                &sentence,
                target_slots,
                ctx,
            )?,
        );
    }
    act.timing = timing;
    act.max_per_turn = max_per_turn;
    act.is_loyalty = loyalty;
    act.is_mana_ability = is_mana;
    act.any_player = any_player;
    act.cant_be_copied = cant_be_copied;
    act.zone = activated_zone(cost_s, eff_text);
    if let Some((_, Some(c))) = amount_x {
        act.condition = Some(match act.condition.take() {
            Some(e) => Condition::And(vec![e, c]),
            None => c,
        });
    }
    if x_not_zero.is_some() {
        act.condition = Some(patterns::r107_x_cant_be_zero::condition(
            act.condition.take(),
        ));
    }
    if let Some((_, rule)) = x_spend {
        act.own_cost_changes.push(OwnCostChange {
            change: CostChange::Rule(rule),
            condition: None,
        });
    }
    Some(AbilityDef::new(AbilityKind::Activated(act), full))
}

/// `s` without its quoted parts: an ability granted in quotes ("creature cards in your
/// graveyard gain \"You may cast this card from your graveyard\"") says nothing about
/// where the ability granting it functions.
pub(crate) fn without_quotes(s: &str) -> String {
    s.split('"').step_by(2).collect::<Vec<_>>().join("\"\"")
}

/// Where an activated ability functions: one whose cost can be paid only from the hand
/// ("Exile this card from your hand", "Discard this card") functions from the hand
/// (CR 113.6j); one whose cost or effect moves the object out of a zone ("Return this card
/// from your graveyard to the battlefield") functions only in that zone (CR 113.6m).
fn activated_zone(cost: &str, effect: &str) -> FunctionZone {
    let (c, e) = (cost.to_lowercase(), without_quotes(&effect.to_lowercase()));
    let moves_self_from = |s: &str, zone: &str| {
        ["~", "this card", "this creature"].iter().any(|me| {
            s.match_indices(&format!("{me} from your {zone}"))
                .any(|(i, _)| {
                    // Not "counters on ~ from your graveyard" (Wishing Well: "... card
                    // with mana value equal to the number of coin counters on ~ from
                    // your graveyard"), where the zone is another card's.
                    // Nor "a card named ~ from your graveyard" (a name, CR 201.2).
                    let before = s[..i].trim_end();
                    !(before.ends_with(" on")
                        || before.ends_with(" of")
                        || before.ends_with(" named"))
                })
        })
    };
    // "Put ~ from exile onto the battlefield", "Return ~ and target land card from your
    // graveyard to the battlefield" (see `patterns::zone_move_grammar`).
    if let Some(z) = patterns::zone_move_grammar::self_move_zone(&e) {
        return z;
    }
    // "Exile ~ and two other cards named ~ from your graveyard" (Say Its Name): ~ heads a
    // list of objects the cost part moves out of that zone.
    let moves_self_among_from = |s: &str, zone: &str| {
        s.split(", ").any(|part| {
            let part = part.trim();
            ["exile ~ and ", "exile this card and "]
                .iter()
                .any(|p| part.starts_with(p))
                && part.ends_with(&format!("from your {zone}"))
        })
    };
    if moves_self_from(&c, "hand") || c.contains("discard ~") || c.contains("discard this card") {
        FunctionZone::Hand
    } else if moves_self_from(&c, "graveyard")
        || moves_self_from(&e, "graveyard")
        || moves_self_among_from(&c, "graveyard")
    {
        FunctionZone::Graveyard
    } else {
        FunctionZone::Battlefield
    }
}

/// The library as a zone, and the actions that move cards to or from it: an ability whose cost
/// or effect does is no mana ability (CR 605.1a).
pub(crate) const MOVES_LIBRARY_CARDS: &[&str] = &[
    "Library",
    "Draw",
    "Mill",
    "Search",
    "SearchCards",
    "Surveil",
    "Explore",
    "ShuffleIntoLibrary",
    "TopOfLibrary",
    "BottomOfLibrary",
    "PutFromHandOnLibrary",
    // Effects that take cards from the top of a library (looking at, revealing,
    // or exiling them) or put cards into one.
    "Dig",
    "DigStep",
    "RevealUntil",
    "ShuffleInto",
    "PutOnLibrary",
    "SearchPile",
    // Keyword actions that move cards to or from a library (CR 701).
    "Manifest",
    "ManifestDread",
    "Cloak",
    "Connive",
    "Discover",
    "Learn",
];

/// Whether a cost or effect moves cards to or from a library (drawing, milling, searching,
/// surveilling, putting cards into a library, ...). A triggered ability the effect creates
/// ("When you do, mill two cards.") is a separate ability: Shaun & Rebecca, Agents' "{T}:
/// Add {C}. When you do, mill two cards." is a mana ability (its ruling).
fn touches_library(cost: &Cost, effect: &Effect) -> bool {
    fn own_part(v: serde_json::Value) -> serde_json::Value {
        use serde_json::Value as J;
        match v {
            J::Object(m)
                if m.len() == 1
                    && ["Reflexive", "DelayedTrigger"]
                        .iter()
                        .any(|k| m.contains_key(*k)) =>
            {
                J::Null
            }
            J::Object(m) => J::Object(m.into_iter().map(|(k, v)| (k, own_part(v))).collect()),
            J::Array(a) => J::Array(a.into_iter().map(own_part).collect()),
            other => other,
        }
    }
    /// Whether the JSON names (as an enum variant: an object key or a unit-variant
    /// string) a library zone or an action that moves cards to or from a library. Exact
    /// names, so values that merely count such events ("for each card you've drawn this
    /// turn": `Draws`) don't count.
    fn names_library_move(v: &serde_json::Value) -> bool {
        use serde_json::Value as J;
        match v {
            J::String(s) => MOVES_LIBRARY_CARDS.contains(&s.as_str()),
            J::Object(m) => m
                .iter()
                .any(|(k, v)| MOVES_LIBRARY_CARDS.contains(&k.as_str()) || names_library_move(v)),
            J::Array(a) => a.iter().any(names_library_move),
            _ => false,
        }
    }
    let effect = serde_json::to_value(effect)
        .map(own_part)
        .unwrap_or_default();
    let cost = serde_json::to_value(cost).unwrap_or_default();
    names_library_move(&cost) || names_library_move(&effect)
}

/// Shifts `Sel::Target(i)` references by `offset` (used when combining spell bodies).
pub fn offset_targets(e: &Effect, offset: u8) -> Effect {
    if offset == 0 {
        return e.clone();
    }
    let json = serde_json::to_value(e).unwrap();
    let shifted = shift_json(json, offset);
    serde_json::from_value(shifted).unwrap_or_else(|_| e.clone())
}

fn shift_json(v: serde_json::Value, offset: u8) -> serde_json::Value {
    use serde_json::Value as J;
    match v {
        J::Object(mut m) => {
            if m.len() == 1 {
                if let Some(J::Number(n)) = m.get("Target") {
                    let k = n.as_u64().unwrap_or(0) + offset as u64;
                    m.insert("Target".into(), J::Number(k.into()));
                    return J::Object(m);
                }
            }
            J::Object(
                m.into_iter()
                    .map(|(k, v)| (k, shift_json(v, offset)))
                    .collect(),
            )
        }
        J::Array(a) => J::Array(a.into_iter().map(|x| shift_json(x, offset)).collect()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_reminder_text() {
        assert_eq!(
            strip_reminder("Flying (This creature can't be blocked.)"),
            "Flying"
        );
    }

    #[test]
    fn splits_cost() {
        assert_eq!(split_cost("{T}: Add {G}."), Some(("{T}", "Add {G}.")));
        assert_eq!(split_cost("Whenever you gain life, draw: nope"), None);
    }

    /// Every character of a case-stable text keeps its UTF-8 length in lowercase, so an
    /// offset found in the lowercased text falls on the same character in the text.
    #[test]
    fn case_stable_text_keeps_its_offsets_in_lowercase() {
        let mut buf = [0u8; 4];
        for c in (0..=0x10FFFF).filter_map(char::from_u32) {
            for x in case_stable(c.encode_utf8(&mut buf)).chars() {
                let mut l = x.to_lowercase();
                let one = l.next().is_some_and(|y| y.len_utf8() == x.len_utf8());
                assert!(one && l.next().is_none(), "{c:?}");
            }
        }
        let text = "Flying\n\u{2022} \u{c9}lan \u{2014} \u{3a3}";
        assert!(matches!(case_stable(text), std::borrow::Cow::Borrowed(_)));
        assert_eq!(case_stable("\u{212A}\u{130}\u{23A}"), "ki\u{307}\u{2C65}");
    }

    /// Texts that cut a string inside a character or past its end (found reviewing the
    /// oracle fuzz target's first crash, item coverage-fuzz-2): an offset found in one
    /// string used in another (a lowercased copy whose characters are of other lengths, the
    /// end of a line after its condition, a rewording of the line, a line trimmed by more
    /// than its period), a first character taken to be one byte, a subject taken to have
    /// words after it. They compile.
    #[test]
    fn offsets_from_another_string_dont_cut_inside_a_character() {
        fn ctx(type_line: &TypeLine) -> CompileContext<'_> {
            CompileContext {
                card_name: "Test Card",
                full_name: "Test Card",
                type_line,
                layout: Layout::Normal,
                face_index: 0,
                keywords: &[],
                power: None,
                toughness: None,
            }
        }
        let permanent = TypeLine::parse("Creature \u{2014} Human Wizard");
        let spell = TypeLine::parse("Sorcery");
        // The Kelvin sign is 3 bytes and its lowercase 'k' one; 'Ⱥ' is 2 and 'ⱥ' 3.
        let permanent_texts = [
            "\u{212A} this creature gets +1/+1.",
            "\u{212A}\u{212A}. Any player may pay {1} for that player to ignore this effect until end of turn.",
            "Each \u{23A} card in your graveyard has unearth \u{e9}.",
            "Each \u{23A} card in your hand has miracle \u{e9}.",
            "~ has first strike \u{212A} as long as it's blocking or blocked by a Goblin.",
            "\u{23A} spells you cast have prowl \u{e9}.",
            "\u{212A} as long as they all share a color.",
            "During your turn, \u{212A} and \u{23A}\u{23A} cost {1} less to cast.",
            "\u{212A} and can't be countered.",
            "\u{212A} and can't have counters put on it.",
            "~ can't attack \u{212A} unless defending player controls an Island.",
            "Each \u{23A}\u{23A}\u{23A}\u{23A}\u{23A}\u{23A}\u{23A}\u{23A}\u{23A}\u{23A} card in your hand has ninjutsu \u{e9}.",
            "Commander ninjutsu \u{212A}",
            "\u{212A}ic\u{212A}er {2}",
            "Whenever ~ attacks, if you control a creature named \u{23A}, \u{e9}\u{e9} draw a card.",
            "When ~ enters, \u{212A}. When you do, choose one \u{2014}\n\u{2022} Draw a card.\n\u{2022} You gain 1 life.",
            "When ~ enters, \u{212A}. When you remove a counter this way, choose one \u{2014}\n\u{2022} Draw a card.\n\u{2022} You gain 1 life.",
            "When ~ enters, choose one \u{212A} and draw a card \u{2014}\n\u{2022} Draw a card.\n\u{2022} You gain 1 life.",
            "\u{23A}\u{23A} and Goblins have \u{212A}x.",
            // The line after a condition, or reworded ("for every two" as "for each").
            "As long as ~ has a abcdefghijk\u{e9} counter on it, creatures you control get +1/+1 and can't have counters put on it.",
            "As long as ~ has a abcdefghijklmnopq\u{e9} counter on it, spells you cast cost {1} less to cast and can't be countered.",
            "As long as ~ has a abcdefghijk\u{e9} counter on it, creatures you control get +1/+1 as long as they all share a color.",
            "Spells you cast cost {1} less to cast for every two artifacts \u{e9}\u{e9}\u{e9}\u{e9} and can't be countered.",
            "During your turn, creatures you control get +1/+0 for every two artifacts \u{e9}\u{e9}\u{e9}\u{e9} and spells you cast cost {1} less to cast.",
            // A creature type's first letter.
            "~ has all activated abilities of all \u{e9} cards exiled with ~.",
        ];
        for text in permanent_texts {
            let _ = compile(text, &ctx(&permanent));
        }
        let spell_texts = [
            "As long as \u{23A} and ~ is in your graveyard, it has \u{e9}.",
            "If a is less than b, \u{212A} the difference.",
            "\u{212A}. X can't be greater than 3.",
            "\u{23A}\u{23A}\nCreate a 1/1 white Soldier creature token named \u{212A}x.",
            // Nothing after the subject.
            "Return the top creature card of your graveyard to the battlefield. It.",
            "Return the top creature card of your graveyard to the battlefield. That creature.",
            // A line's end trimmed by more than its period.
            "Choose one. \u{c9} has that base power and toughness, becomes that creature type, and gains that ability .\n\u{2022} 1/3 Turtle with hexproof.\n\u{2022} 2/2 Fox with vigilance.",
        ];
        for text in spell_texts {
            let _ = compile(text, &ctx(&spell));
        }
        // The same grammars still read their texts.
        for (text, type_line) in [
            (
                "Spells with flash you cast cost {1} less to cast and can't be countered.",
                &permanent,
            ),
            (
                "Return the top creature card of your graveyard to the battlefield. That creature gains haste until end of turn.",
                &spell,
            ),
        ] {
            let r = compile(text, &ctx(type_line));
            assert!(r.unsupported.is_empty(), "{text}: {:?}", r.unsupported);
        }
    }
}
