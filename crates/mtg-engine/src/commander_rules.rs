//! Commander (CR 903): color identity (CR 903.4), the deck-construction rules that
//! depend on it (CR 903.5c, 903.5d, 903.12e) and a commander's abilities that change them
//! (CR 903.5e), a commander's color chosen before the game (CR 903.4b), bringing cards into a
//! Commander game from outside it (CR 903.11), and "your commander" (CR 903.3d, 903.3e).

use crate::ability::*;
use crate::card::CardDef;
use crate::deck::DeckProblem;
use crate::eval::Ctx;
use crate::game::{Game, Variant};
use crate::mana::{ManaSymbol, ManaType};
use crate::object::{Characteristics, ObjKind, Zone};
use crate::replacement::MoveEv;
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// `Value::Custom` name: "the greatest mana value among your commanders" (CR 903.3e).
pub const GREATEST_COMMANDER_MANA_VALUE: &str = "greatest mana value among your commanders";
/// `Effect::Custom` name prefix: a merged or melded commander that would be put into its
/// owner's hand or library goes to the command zone split up (CR 903.9c); the original
/// destination follows as JSON.
pub const SPLIT_TO_COMMAND_ZONE: &str = "commander split to command zone:";

/// The colors of the mana symbols in `text`, ignoring reminder text (CR 903.4, 903.4c).
fn text_symbol_colors(text: &str) -> ColorSet {
    let mut out = ColorSet::NONE;
    let mut depth = 0u32;
    let mut sym: Option<String> = None;
    for ch in text.chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            '{' if depth == 0 => sym = Some(String::new()),
            '}' => {
                if let Some(s) = sym.take() {
                    if let Some(m) = ManaSymbol::parse(&s) {
                        out = out.union(m.colors());
                    }
                }
            }
            c => {
                if let Some(s) = sym.as_mut() {
                    s.push(c);
                }
            }
        }
    }
    out
}

/// A card's color identity computed from its characteristics (CR 903.4): the colors of
/// the mana symbols in its mana costs and rules text — reminder text excluded
/// (CR 903.4c) — and the colors given by its color indicators and characteristic-defining
/// abilities, over every face: the back face of a double-faced card (CR 903.4d) and
/// alternative characteristics such as an adventurer card's Adventure (CR 903.4e).
pub fn computed_color_identity(card: &CardDef) -> ColorSet {
    let mut out = ColorSet::NONE;
    for f in &card.faces {
        let c = &f.chars;
        if let Some(m) = &c.mana_cost {
            out = out.union(m.colors());
        }
        if let Some(ind) = c.color_indicator {
            out = out.union(ind);
        }
        // A characteristic-defining ability's colors — unless the card says that ability
        // doesn't affect its color identity (Fallaji Wayfarer).
        if !c
            .rules_text
            .to_lowercase()
            .contains("doesn't affect its color identity")
        {
            out = out.union(c.colors);
        }
        out = out.union(text_symbol_colors(&c.rules_text));
    }
    out
}

/// A card's color identity (CR 903.4): for a real card, the one Scryfall established for
/// it (which already accounts for CR 903.4–903.4e); for a card made up for a game or a
/// test, the one computed from its characteristics. Either way, together with colors
/// added as the deck was built (a color chosen for the commander, CR 903.4b).
pub fn color_identity(card: &CardDef) -> ColorSet {
    if card.oracle_id.is_empty() {
        card.color_identity.union(computed_color_identity(card))
    } else {
        card.color_identity
    }
}

/// The color identity of the card `id` represents in a game, as established before the
/// game began (CR 903.4a) — including the color its owner chose for it before the game
/// if it's their commander (CR 903.4b). `None` for an object not represented by a card.
pub fn object_color_identity(g: &Game, id: ObjectId) -> Option<ColorSet> {
    let o = g.obj(id);
    let card = o.card.as_ref()?;
    let mut ci = color_identity(card);
    if o.is_commander && pregame_color_choice(card) {
        if let Some(c) = o.linked_choices.get(&PREGAME_LINK).and_then(|ch| ch.color) {
            ci.insert(c);
        }
    }
    Some(ci)
}

/// Whether a card has "If this card is your commander, choose a color before the game
/// begins" (CR 903.4b, 607.2p).
fn pregame_color_choice(card: &CardDef) -> bool {
    card.front().chars.abilities.iter().any(|a| {
        matches!(&a.kind, AbilityKind::Static(s)
            if matches!(&s.effect, StaticEffect::PregameChoice { kind: ChoiceKind::Color, .. }))
    })
}

/// A commander with a static ability that has its owner choose its color before the game
/// begins, with `color` chosen (CR 903.4b): the choice applies during deck construction,
/// and it's part of the commander's color identity. `None` if the card has no such
/// ability.
pub fn with_chosen_color(card: &CardDef, color: Color) -> Option<CardDef> {
    if !pregame_color_choice(card) {
        return None;
    }
    let mut def = card.clone();
    def.color_identity.insert(color);
    Some(def)
}

/// The combined color identity of the commanders `p` owns in the game (CR 903.4,
/// 702.124c), as established before the game began (CR 903.4a, 903.4b). `None` if they
/// have no commander (CR 903.4f).
pub fn commanders_identity(g: &Game, p: PlayerId) -> Option<ColorSet> {
    let mut out: Option<ColorSet> = None;
    for o in &g.objects {
        if o.is_commander && o.owner == p && g.is_live(o.id) {
            // The card that is the commander, if others represent the permanent with it (CR
            // 903.3b, 903.3c): the color identity is the one that card had as the game began.
            let mut cards = crate::merge::represented_by(g, o.id);
            cards.retain(|c| g.obj(*c).is_commander);
            for ci in cards.iter().filter_map(|c| object_color_identity(g, *c)) {
                out = Some(out.unwrap_or(ColorSet::NONE).union(ci));
            }
        }
    }
    out
}

/// The mana types of `p`'s commanders' color identity (see [`commanders_identity`]).
pub fn commander_identity_types(g: &Game, p: PlayerId) -> Vec<ManaType> {
    commanders_identity(g, p)
        .unwrap_or(ColorSet::NONE)
        .iter()
        .map(ManaType::from_color)
        .collect()
}

// --- Deck construction ----------------------------------------------------------------

const BASIC_TYPES: [(&str, Color); 5] = [
    ("Plains", Color::White),
    ("Island", Color::Blue),
    ("Swamp", Color::Black),
    ("Mountain", Color::Red),
    ("Forest", Color::Green),
];

/// The basic land types a card has (on any face).
fn basic_land_types(card: &CardDef) -> Vec<&'static str> {
    BASIC_TYPES
        .iter()
        .filter(|(t, _)| card.faces.iter().any(|f| f.chars.has_subtype(t)))
        .map(|(t, _)| *t)
        .collect()
}

/// The colors of mana a card with a basic land type could produce: those of its basic
/// land types' intrinsic mana abilities (CR 305.6) and of its other mana abilities.
fn producible_colors(card: &CardDef) -> ColorSet {
    let mut out = ColorSet::NONE;
    for (t, c) in BASIC_TYPES {
        if card.faces.iter().any(|f| f.chars.has_subtype(t)) {
            out.insert(c);
        }
    }
    for m in &card.produced_mana {
        if let Some(c) = m.color() {
            out.insert(c);
        }
    }
    out
}

fn is_basic_land(card: &CardDef) -> bool {
    let c = &card.front().chars;
    c.supertypes.contains(Supertype::Basic) && c.card_types.contains(CardType::Land)
}

/// Brawl: if the commander's color identity has no colors, the deck may contain any
/// number of basic lands of one basic land type (CR 903.12e) — they're exempt from the
/// color identity rules. Whether `card` is such a basic land.
pub fn brawl_basic_exception(card: &CardDef, commander_identity: &ColorSet, brawl: bool) -> bool {
    brawl
        && commander_identity.is_colorless()
        && is_basic_land(card)
        && !basic_land_types(card).is_empty()
}

/// CR 903.5d: a card with a basic land type may be included only if each color of mana it
/// could produce is in the commander's color identity. With the Brawl option and a
/// colorless commander, the deck may instead contain basic lands of one basic land type
/// (CR 903.12e).
pub fn basic_land_type_problems(
    cards: &[&Arc<CardDef>],
    commander: &CardDef,
    brawl: bool,
) -> Vec<DeckProblem> {
    let identity = color_identity(commander);
    let mut problems = Vec::new();
    let mut brawl_types: Vec<String> = Vec::new();
    for c in cards {
        if basic_land_types(c).is_empty() || any_mana_allowed(commander, c) {
            continue;
        }
        if brawl_basic_exception(c, &identity, brawl) {
            for t in basic_land_types(c) {
                if !brawl_types.iter().any(|x| x == t) {
                    brawl_types.push(t.to_string());
                }
            }
            continue;
        }
        let colors = producible_colors(c);
        if colors.union(identity) != identity
            && !problems.iter().any(
                |p| matches!(p, DeckProblem::ManaOutsideColorIdentity { name } if *name == c.name),
            )
        {
            problems.push(DeckProblem::ManaOutsideColorIdentity {
                name: c.name.to_string(),
            });
        }
    }
    if brawl_types.len() > 1 {
        problems.push(DeckProblem::BasicLandTypes { types: brawl_types });
    }
    problems
}

// --- Deck construction abilities of the commander (CR 903.5e) -------------------------

/// `StaticEffect::Custom` prefix of a commander's deck-construction ability (the ability
/// word rulebreaker; CR 903.5e, 113.6n). The rest is its [`DeckRule`]s as JSON.
pub const COMMANDER_DECK: &str = "commander deck:";

/// What a deck-construction ability of the deck's commander changes (CR 903.5e). It changes
/// only what it says: the other rules (one card of each name, 903.5b; exactly 100 cards,
/// 903.5a; ...) still apply.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeckRule {
    /// "A deck with this commander can have Angel cards of any color identity" (Seluma,
    /// Light of Aysen): a card of one of these kinds may be in the deck whatever its color
    /// identity (CR 903.5c). It says nothing of the mana a card with a basic land type could
    /// produce, so that rule (CR 903.5d) stays: register
    /// `rulebreaker-cards-of-any-color-identity-with-basic-land-types`.
    AnyColorIdentity(Vec<CardKind>),
    /// "... can have any basic land cards", "... any land cards" (Grizzlegom, Hurloon Hero):
    /// neither a card's color identity (CR 903.5c) nor the mana it could produce (CR 903.5d)
    /// keeps a card of one of these kinds out of the deck.
    Any(Vec<CardKind>),
    /// "The color identity of instant and sorcery cards in your deck can include one color of
    /// your choice not in your commander's color identity" (Tolabow, Loch Rascal): the
    /// colors, `colors` of them, are chosen once for the whole deck as it's built.
    ChosenColors { colors: u8, of: Vec<CardKind> },
    /// "... has no maximum deck size" (Whtz, the Bibliophile; CR 903.5a).
    NoMaximumSize,
}

/// A kind of cards a [`DeckRule`] is about: "artifact creature cards", "nonbasic land cards",
/// "creature cards with mana value 7 or greater".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardKind {
    /// Card types, supertypes and subtypes in lowercase, each perhaps after "non": a card
    /// must have every one of them.
    pub words: Vec<String>,
    pub mana_value: Option<(Cmp, u32)>,
}

/// Whether a word of a [`CardKind`] is a card type, supertype or subtype.
fn is_type_word(w: &str) -> bool {
    CardType::from_word(w).is_some()
        || Supertype::from_word(w).is_some()
        || subtype_from_lowercase(w).is_some()
}

impl CardKind {
    /// The kind `words` ("artifact creature", in lowercase) with a mana value. `None` if a
    /// word isn't a card type, supertype or subtype.
    pub fn parse(words: &str, mana_value: Option<(Cmp, u32)>) -> Option<CardKind> {
        let ok = |w: &str| is_type_word(w) || w.strip_prefix("non").is_some_and(is_type_word);
        words.split(' ').all(ok).then(|| CardKind {
            words: words.split(' ').map(str::to_string).collect(),
            mana_value,
        })
    }

    /// Whether `c`, a card's characteristics outside the game
    /// ([`characteristics_outside_the_game`](crate::kw::partner::characteristics_outside_the_game)),
    /// are of this kind. Its mana value there has X as 0 (CR 202.3e).
    fn matches(&self, c: &Characteristics) -> bool {
        let has = |w: &str| {
            CardType::from_word(w).is_some_and(|t| c.is(t))
                || Supertype::from_word(w).is_some_and(|t| c.supertypes.contains(t))
                || subtype_from_lowercase(w).is_some_and(|s| c.has_subtype(s))
        };
        self.words.iter().all(
            |w| match w.strip_prefix("non").filter(|_| !is_type_word(w)) {
                Some(w) => !has(w),
                None => has(w),
            },
        ) && self
            .mana_value
            .is_none_or(|(cmp, n)| cmp.eval(c.mana_value() as i64, n as i64))
    }
}

/// The static ability for `rules`. It functions before the game begins (CR 113.6n), not in
/// any zone of the game.
pub fn deck_rules_ability(rules: &[DeckRule]) -> Option<StaticAbility> {
    let json = serde_json::to_string(rules).ok()?;
    let mut s = StaticAbility::new(StaticEffect::Custom(
        format!("{COMMANDER_DECK}{json}").into(),
    ));
    s.zone = FunctionZone::Anywhere;
    Some(s)
}

/// The [`DeckRule`]s in a `StaticEffect::Custom` name, if it's one of those.
pub fn deck_rules_named(name: &str) -> Option<Vec<DeckRule>> {
    serde_json::from_str(name.strip_prefix(COMMANDER_DECK)?).ok()
}

fn deck_rules_of(a: &Ability) -> Option<Vec<DeckRule>> {
    match &a.kind {
        AbilityKind::Static(s) => match &s.effect {
            StaticEffect::Custom(n) => deck_rules_named(n),
            _ => None,
        },
        _ => None,
    }
}

/// What `commander`'s abilities change about the deck it leads (CR 903.5e).
fn deck_rules(commander: &CardDef) -> Vec<DeckRule> {
    let abilities = &commander.front().chars.abilities;
    abilities
        .iter()
        .filter_map(deck_rules_of)
        .flatten()
        .collect()
}

/// The deck's commanders as one card for the deck checks: the first commander with the
/// combined color identity of all of them (CR 702.124c, 903.5c) and the deck-construction
/// abilities of each of them (CR 903.5e: an ability of either commander applies).
pub fn combined_commander(commanders: &[Arc<CardDef>]) -> Option<CardDef> {
    let first = commanders.first()?;
    let mut combined = (**first).clone();
    for c in commanders.iter().skip(1) {
        combined.color_identity = combined.color_identity.union(color_identity(c));
        let extra: Vec<Ability> = c
            .front()
            .chars
            .abilities
            .iter()
            .filter(|a| deck_rules_of(a).is_some())
            .cloned()
            .collect();
        combined.faces[0].chars.abilities.extend(extra);
    }
    Some(combined)
}

/// Whether an ability of `commander` says the deck it leads has no maximum deck size (CR
/// 903.5a, 903.5e).
pub fn no_maximum_deck_size(commander: &CardDef) -> bool {
    deck_rules(commander).contains(&DeckRule::NoMaximumSize)
}

/// CR 903.5e: whether `card` is of one of the kinds that `which` finds in the abilities of
/// `commander`, which apply because it's the deck's commander.
fn commander_allows(
    commander: &CardDef,
    card: &CardDef,
    which: impl Fn(&DeckRule) -> Option<&[CardKind]>,
) -> bool {
    let rules = deck_rules(commander);
    let kinds: Vec<&CardKind> = rules.iter().filter_map(which).flatten().collect();
    if kinds.is_empty() {
        return false;
    }
    let c = crate::kw::partner::characteristics_outside_the_game(card);
    kinds.iter().any(|k| k.matches(&c))
}

/// Whether the commander lets `card` be in the deck whatever its color identity (CR 903.5c).
fn any_color_identity_allowed(commander: &CardDef, card: &CardDef) -> bool {
    commander_allows(commander, card, |r| match r {
        DeckRule::AnyColorIdentity(of) | DeckRule::Any(of) => Some(of),
        DeckRule::ChosenColors { .. } | DeckRule::NoMaximumSize => None,
    })
}

/// Whether the commander lets `card`, one with a basic land type, be in the deck whatever
/// mana it could produce (CR 903.5d).
fn any_mana_allowed(commander: &CardDef, card: &CardDef) -> bool {
    commander_allows(commander, card, |r| match r {
        DeckRule::Any(of) => Some(of),
        DeckRule::AnyColorIdentity(_) | DeckRule::ChosenColors { .. } | DeckRule::NoMaximumSize => {
            None
        }
    })
}

/// The sets of `n` of the colors `of` (all of them if there are fewer), in color order.
fn color_choices(of: ColorSet, n: u32) -> Vec<ColorSet> {
    let n = n.min(of.count());
    (0..1u32 << Color::ALL.len())
        .map(|bits| {
            let mut s = ColorSet::NONE;
            for (i, c) in Color::ALL.into_iter().enumerate() {
                if bits & (1 << i) != 0 {
                    s.insert(c);
                }
            }
            s
        })
        .filter(|s| s.count() == n && s.union(of) == of)
        .collect()
}

/// CR 903.5c: the cards whose color identity isn't within the commander's, except those an
/// ability of the commander lets into the deck (CR 903.5e) and Brawl's basic lands for a
/// colorless commander (CR 903.12e). A color its player chooses for the deck (Tolabow, Loch
/// Rascal) is the one that leaves the fewest such cards (the first, in the order white, blue,
/// black, red, green, among equals): the deck breaks the rule only if every choice does.
pub fn color_identity_problems<'a>(
    cards: impl IntoIterator<Item = (&'a str, &'a CardDef)>,
    commander: &CardDef,
    brawl: bool,
) -> Vec<DeckProblem> {
    let identity = color_identity(commander);
    let chosen: Vec<(u8, Vec<CardKind>)> = deck_rules(commander)
        .into_iter()
        .filter_map(|r| match r {
            DeckRule::ChosenColors { colors, of } => Some((colors, of)),
            _ => None,
        })
        .collect();
    // Each card outside the identity: its name, its colors, and which of the choices of
    // colors are about it.
    let mut outside: Vec<(&str, ColorSet, Vec<bool>)> = Vec::new();
    for (name, card) in cards {
        let ci = color_identity(card);
        if ci.union(identity) == identity
            || brawl_basic_exception(card, &identity, brawl)
            || any_color_identity_allowed(commander, card)
        {
            continue;
        }
        let about = if chosen.is_empty() {
            vec![]
        } else {
            let c = crate::kw::partner::characteristics_outside_the_game(card);
            let of = |(_, of): &(u8, Vec<CardKind>)| of.iter().any(|k| k.matches(&c));
            chosen.iter().map(of).collect()
        };
        outside.push((name, ci, about));
    }
    let mut others = ColorSet::NONE;
    for c in Color::ALL.into_iter().filter(|c| !identity.contains(*c)) {
        others.insert(c);
    }
    // Every way to choose the colors, one set for each ability that has some chosen.
    let mut choices: Vec<Vec<ColorSet>> = vec![vec![]];
    for (n, _) in &chosen {
        let sets = color_choices(others, *n as u32);
        choices = choices
            .iter()
            .flat_map(|c| sets.iter().map(|s| [c.as_slice(), &[*s]].concat()))
            .collect();
    }
    let left = |choice: &Vec<ColorSet>| -> Vec<&str> {
        let fits = |ci: ColorSet, about: &[bool]| {
            let mut may = identity;
            for (set, _) in choice.iter().zip(about).filter(|(_, about)| **about) {
                may = may.union(*set);
            }
            ci.union(may) == may
        };
        let not_in = outside.iter().filter(|(_, ci, about)| !fits(*ci, about));
        not_in.map(|(name, _, _)| *name).collect()
    };
    choices
        .iter()
        .map(left)
        .min_by_key(|names| names.len())
        .unwrap_or_default()
        .into_iter()
        .map(|name| DeckProblem::OutsideColorIdentity { name: name.into() })
        .collect()
}

// --- Cards from outside the game (CR 903.11) ----------------------------------------

/// CR 903.11, 903.11a: whether moving a card from outside a Commander game into it is
/// forbidden. Traditional cards can be brought in only by rules and special actions (a
/// companion, CR 702.139a) — not by other effects (wishes); and never a card with the same
/// name as a card in the player's starting deck or a card they own in the game, or with a
/// color outside their commander's color identity.
pub fn outside_game_move_forbidden(g: &Game, mv: &MoveEv) -> bool {
    if g.config.variant != Variant::Commander {
        return false;
    }
    let o = g.obj(mv.obj);
    let Zone::Outside(p) = o.zone else {
        return false;
    };
    if matches!(mv.to, Zone::Outside(_) | Zone::Nowhere) || o.kind != ObjKind::Card {
        return false;
    }
    let Some(card) = o.card.as_ref() else {
        return false;
    };
    if crate::variants::is_nontraditional(card) {
        return false;
    }
    // Brought in by an effect of a spell or ability.
    if mv.source.is_some() {
        return true;
    }
    let name = card.name.as_str();
    let in_starting_deck = g
        .start
        .starting_decks
        .get(&p)
        .is_some_and(|d| d.iter().any(|id| g.obj(*id).base.name == name));
    let owned_in_game = g.objects.iter().any(|x| {
        x.id != o.id
            && x.owner == p
            && x.next.is_none()
            && !matches!(x.zone, Zone::Outside(_) | Zone::Nowhere)
            && x.card.as_ref().is_some_and(|c| c.name == name)
    });
    let outside_identity =
        commanders_identity(g, p).is_some_and(|ci| color_identity(card).union(ci) != ci);
    in_starting_deck || owned_in_game || outside_identity
}

/// Whether `card` (outside the game) may be put into `to` in a Commander game by a rule or
/// special action (a companion, CR 702.139a): see [`outside_game_move_forbidden`].
pub fn may_bring_in(g: &Game, card: ObjectId, to: Zone) -> bool {
    !outside_game_move_forbidden(
        g,
        &MoveEv {
            obj: card,
            to,
            pos: LibraryPosition::Top,
            cause: crate::events::MoveCause::Effect,
            by: None,
            etb: Default::default(),
            source: None,
        },
    )
}

/// The commanders a source of combat damage is, for counting commander damage (CR 903.10a):
/// the cards that are commanders, among those that represent a merged or melded commander
/// (CR 903.3b, 903.3c), whatever the permanent's name is now.
pub fn commander_damage_keys(g: &Game, id: ObjectId) -> Vec<smol_str::SmolStr> {
    let own = crate::merge::first_component(g, id);
    let cards = crate::merge::represented_by(g, id).into_iter();
    let commanders = cards.filter(|c| g.obj(*c).is_commander);
    let key = |c: ObjectId| {
        // (The card that the permanent was before others merged with it is what that was.)
        let was = if c == own { id } else { c };
        crate::kw::partner::commander_damage_key(g, c, was)
    };
    commanders.map(key).collect()
}

// --- "Your commander" (CR 903.3d, 903.3e) --------------------------------------------

/// The commanders `p` owns, in any zone (CR 903.3e: including the library and hand).
pub fn commanders_of(g: &Game, p: PlayerId) -> Vec<ObjectId> {
    g.objects
        .iter()
        .filter(|o| {
            o.is_commander
                && o.owner == p
                && g.is_live(o.id)
                && !matches!(o.zone, Zone::Nowhere | Zone::Outside(_))
        })
        .map(|o| o.id)
        .collect()
}

/// "Your commander's mana value": the mana value of the commander you own, in whatever zone
/// it's in (CR 903.3e: "it can find the appropriate player's commander and see its current
/// characteristics, as modified by continuous effects and other rules, in all zones,
/// including that player's library and hand"). With two, you choose one of them as the
/// effect resolves (CR 702.124e; You Will Know True Suffering's ruling), once for the whole
/// effect ([`Value::OfChosen`]).
pub fn your_commanders_mana_value() -> Value {
    Value::OfChosen {
        filter: your_commander(),
        of: Box::new(Value::ManaValueOf(Box::new(Sel::Var(vars::TESTED)))),
        store: vars::CHOSEN_FOR_VALUE,
    }
}

/// A commander you own, in any zone ([`commanders_of`]).
pub fn your_commander() -> Filter {
    Filter::And(vec![
        Filter::Commander,
        Filter::OwnedBy(PlayerRel::You),
        Filter::Or(
            [
                ZoneKind::Battlefield,
                ZoneKind::Command,
                ZoneKind::Stack,
                ZoneKind::Graveyard,
                ZoneKind::Exile,
                ZoneKind::Hand,
                ZoneKind::Library,
                ZoneKind::Ante,
            ]
            .into_iter()
            .map(Filter::InZone)
            .collect(),
        ),
    ])
}

/// "The greatest mana value among your commanders", wherever they are (CR 903.3e); 0 if the
/// player has no commander.
pub fn custom_value(g: &Game, name: &str, ctx: &Ctx) -> Option<i64> {
    if name != GREATEST_COMMANDER_MANA_VALUE {
        return None;
    }
    Some(
        commanders_of(g, ctx.controller)
            .into_iter()
            .map(|c| g.mana_value_of(c) as i64)
            .max()
            .unwrap_or(0),
    )
}

// --- Returning to the command zone (CR 903.9b, 903.9c) ------------------------------

/// The action of the commander replacement effect (CR 903.9b) for a move: the command zone
/// instead; for a merged or melded commander, its commander card goes there and its other
/// components go where the permanent was going (CR 903.9c).
pub fn command_zone_instead(g: &Game, m: &MoveEv) -> ReplacementAction {
    if !crate::merge::is_merged(g, m.obj) {
        return ReplacementAction::MoveInstead(Destination::zone(ZoneKind::Command));
    }
    // (Its other components shuffled into its owner's library: who shuffles it.)
    let shuffled_by = match (m.to, m.pos) {
        (Zone::Library(p), LibraryPosition::Shuffled) => Some(crate::actions::shuffled_by(m, p)),
        _ => None,
    };
    let how = (m.to, m.pos, m.cause, m.by, shuffled_by, m.etb.then_shuffled);
    let dest = serde_json::to_string(&how).unwrap_or_default();
    ReplacementAction::Instead(Box::new(Effect::Custom(
        format!("{SPLIT_TO_COMMAND_ZONE}{dest}").into(),
    )))
}

/// Performs [`command_zone_instead`] for a merged or melded commander: it leaves for the
/// command zone, and its cards that aren't commanders go to the original destination.
pub fn custom_effect(g: &mut Game, name: &str, ctx: &Ctx) -> bool {
    let Some(json) = name.strip_prefix(SPLIT_TO_COMMAND_ZONE) else {
        return false;
    };
    let Ok((to, pos, cause, by, shuffled_by, then_shuffled)) = serde_json::from_str::<(
        Zone,
        LibraryPosition,
        crate::events::MoveCause,
        Option<PlayerId>,
        Option<PlayerId>,
        bool,
    )>(json) else {
        return true;
    };
    let Some(obj) = ctx.event.as_ref().and_then(|e| e.object) else {
        return true;
    };
    if !g.is_live(obj) {
        return true;
    }
    g.merges.commander_split = Some((obj, to));
    g.move_object_ev(MoveEv {
        obj,
        to: Zone::Command,
        pos,
        cause,
        by,
        etb: crate::replacement::EtbInfo {
            shuffled_by,
            then_shuffled,
            ..Default::default()
        },
        source: None,
    });
    true
}

// --- Commander Draft (CR 903.13) ------------------------------------------------------

/// Set codes of the draft boosters that give Commander Draft players extra options
/// (CR 903.13e, 903.13f; Mystery Booster Commander Edition by its release notes of Aug 3,
/// 2026, "Game Variant: Commander Draft").
pub const COMMANDER_LEGENDS: &str = "cmr";
pub const COMMANDER_MASTERS: &str = "cmm";
pub const BALDURS_GATE: &str = "clb";
pub const MYSTERY_BOOSTER_COMMANDER: &str = "mbc";

/// Checks a Commander Draft deck (CR 903.13f): the Commander deck construction rules
/// (CR 903.5) except that the deck must contain at least 60 cards with no maximum, it may
/// include any number of cards from the player's card pool with the same name, and with
/// Commander Masters or Mystery Booster Commander Edition boosters any card that can be a
/// commander by itself and whose color identity has one or fewer colors is considered to have
/// partner. `deck` includes the commanders; `pool` is the player's card pool; `sets` are the
/// codes of the draft boosters used. A player may add up to two cards named The Prismatic Piper
/// (with Commander Legends or Commander Masters boosters) or Faceless One (with Battle for
/// Baldur's Gate boosters) to their pool, but only as their commanders (CR 903.13e).
pub fn check_commander_draft_deck(
    deck: &[Arc<CardDef>],
    commanders: &[Arc<CardDef>],
    pool: &[Arc<CardDef>],
    sets: &[&str],
) -> Vec<DeckProblem> {
    use crate::kw::partner::{
        can_be_commander, commanders_problem, ineligible_commander, partner_abilities,
        PartnerAbility,
    };
    let mut problems = Vec::new();
    let refs: Vec<&CardDef> = commanders.iter().map(|c| c.as_ref()).collect();
    // Each of the two has partner: its own, or the one it's considered to have.
    let considered_partners = [COMMANDER_MASTERS, MYSTERY_BOOSTER_COMMANDER]
        .iter()
        .any(|s| sets.contains(s))
        && refs.len() == 2
        && refs.iter().all(|c| {
            (can_be_commander(c, false) && color_identity(c).count() <= 1)
                || partner_abilities(&c.front().chars).contains(&PartnerAbility::Partner)
        });
    if !considered_partners {
        if let Some(reason) = commanders_problem(&refs) {
            problems.push(DeckProblem::InvalidCommanders { reason });
        }
    }
    if let Some(reason) = ineligible_commander(&refs, false) {
        problems.push(DeckProblem::InvalidCommanders { reason });
    }
    let cards: Vec<&Arc<CardDef>> = deck
        .iter()
        .filter(|c| !crate::variants::is_nontraditional(c))
        .collect();
    if cards.len() < 60 {
        problems.push(DeckProblem::TooFewCards {
            have: cards.len(),
            min: 60,
        });
    }
    // The cards must come from the pool (basic lands may be added, CR 100.2b).
    let extra_allowed = |name: &str| -> usize {
        let named = |sets_ok: bool, n: &str| {
            if sets_ok && name == n {
                commanders.iter().filter(|c| c.name == n).count().min(2)
            } else {
                0
            }
        };
        named(
            sets.contains(&COMMANDER_LEGENDS) || sets.contains(&COMMANDER_MASTERS),
            "The Prismatic Piper",
        ) + named(sets.contains(&BALDURS_GATE), "Faceless One")
    };
    let mut names: Vec<&str> = cards.iter().map(|c| c.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    for name in names {
        let card = cards.iter().find(|c| c.name == name).expect("named card");
        if is_basic_land(card) {
            continue;
        }
        let have = cards.iter().filter(|c| c.name == name).count();
        let available = pool.iter().filter(|c| c.name == name).count() + extra_allowed(name);
        if have > available {
            problems.push(DeckProblem::NotInCardPool {
                name: name.to_string(),
            });
        }
    }
    // Color identity (CR 903.5c, 903.5d), unless a commander's ability lets a card be in
    // the deck whatever its color identity (CR 903.5e).
    let Some(combined) = combined_commander(commanders) else {
        return problems;
    };
    problems.extend(color_identity_problems(
        cards.iter().map(|c| (c.name.as_str(), c.as_ref())),
        &combined,
        false,
    ));
    problems.extend(basic_land_type_problems(&cards, &combined, false));
    problems
}
