//! Comparing a rendering with the card's Oracle text.
//!
//! Both sides go through the same normalization ([`normalize_unit`]): reminder text
//! removed, the card's own name and "this creature/permanent/spell" shorthand replaced by
//! `~`, case, punctuation, whitespace and numbers in words vs digits made uniform.
//!
//! Wordings that differ but mean the same thing under the Comprehensive Rules are listed
//! in ONE place, [`EQUIVALENCES`] (string rewrites applied to both sides, each with its
//! justification) and [`IGNORED_WORDS`]. Keep the list small: an equivalence must never
//! hide a real difference in meaning. Each justification starts with the CR rule (or the
//! ruling) that makes the two wordings the same, or with "Wording only" when no rules
//! content differs (grammar, anaphora, word order, number, tense, contraction, synonym);
//! the list was read as a whole against the CR on Nov 10, 2026 (item register-sweep-1).
//! Two rules that hid a difference were removed then: "with the same name as ~" read as
//! "named ~" (an object's current name and its printed name differ, CR 201.2a, 201.5:
//! Spy Kit, clones), which had let the grandeur costs "Discard another card named ~",
//! compiled as the current name, pass (the compiler now reads them as the printed name);
//! and "at the beginning of the next upkeep" read as "the next turn's upkeep", which
//! differ in a turn with an additional upkeep step (Paradox Haze: created during the first,
//! "the next upkeep" is that turn's second, "the next turn's upkeep" the next turn's); the
//! parser compiled them alike then, and since small-fixes-7 each has its own trigger
//! (`TriggerCond::BeginningOf { Upkeep, Any }` and `turn_structure::next_turns_upkeep`).
//! A token's following "It gains ..." is no longer read as its text (Timothar, Baron of
//! Bats's ruling), only "It has ...".

use super::{render_card, RenderedFace};
use crate::card::CardDef;
use crate::keywords::KeywordKind;
use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

/// An allowed equivalence between two wordings: every match of `pattern` (a regex over
/// the lowercased, reminder-free text with `~` for self-references) is replaced by
/// `replacement` on both sides.
pub struct Equivalence {
    pub pattern: &'static str,
    pub replacement: &'static str,
    /// Why the two wordings mean the same thing.
    pub why: &'static str,
}

/// The allowed equivalences, applied in order.
pub const EQUIVALENCES: &[Equivalence] = &[
    Equivalence {
        pattern: r"\bequal to or less than\b",
        replacement: "less than or equal to",
        why: "Wording only (word order): \"equal to or less than N\" is \"less than or equal to \
              N\".",
    },
    Equivalence {
        pattern: r", until end of turn, (if [^.\n{}]+ instead)\.",
        replacement: ", $1 until end of turn.",
        why: "Wording only (word order): the duration of a replacement effect a triggered \
              ability creates applies to all of it, before or after it (as for a leading \
              duration, `SENTENCE_FORMS`).",
    },
    Equivalence {
        pattern: r"\b(creatures?|permanents?) that (?:isn't|aren't|is not|are not) (enchanted|equipped)\b",
        replacement: "un$2 $1",
        why: "Wording only (grammar): \"a creature that isn't enchanted\" and \"an \
              unenchanted creature\" negate the same quality, an Aura being attached to it \
              (an Equipment, for \"equipped\").",
    },
    Equivalence {
        pattern: r"\b(artifact|creature|enchantment|land|planeswalker|instant|sorcery|battle) card or (non-?[a-z]+ [a-z]+|legendary [a-z]+) card\b",
        replacement: "$1 or $2 card",
        why: "Wording only (grammar): \"artifact or non-Aura enchantment card\", \"a land or \
              legendary Turtle card\": the noun after the last alternative names both \
              alternatives (\"artifact card or non-Aura enchantment card\").",
    },
    Equivalence {
        pattern: r"\b(artifact|creature|enchantment|land|planeswalker|instant|sorcery|battle) spell or (non-?[a-z]+ [a-z]+) spell\b",
        replacement: "$1 or $2 spell",
        why: "Wording only (grammar): \"artifact or non-Aura enchantment spell\": the noun \
              after the last alternative names both alternatives (\"artifact spell or \
              non-Aura enchantment spell\").",
    },
    Equivalence {
        pattern: r"\b(target|each|all) ([a-z ]*?)(creatures?) that(?:'s| is| are) attacking or blocking\b",
        replacement: "$1 attacking or blocking $2$3",
        why: "Wording only (grammar): a relative clause for the adjectives: \"target \
              creature that's attacking or blocking\" is \"target attacking or blocking \
              creature\".",
    },
    Equivalence {
        pattern: r"\bcan block an additional ([a-z ]*?creatures?) each combat this turn\b",
        replacement: "can block an additional $1 this turn",
        why: "CR 509.1a, 611.2a: blockers are declared anew in each declare blockers step, \
              each chosen creature blocking one attacking creature (509.1a); an effect that \
              lasts \"this turn\" (611.2a) relaxes that limit at every declaration of the \
              turn, so \"can block an additional creature this turn\" allows the same blocks \
              as \"can block an additional creature each combat this turn\".",
    },
    Equivalence {
        pattern: r"\ba six-sided die\b",
        replacement: "a d6",
        why: "CR 706.1a: a d6 is a six-sided die.",
    },
    Equivalence {
        pattern: r"\b(two|three|four|five|x|\d+) six-sided dice\b",
        replacement: "$1 d6s",
        why: "CR 706.1a: a d6 is a six-sided die.",
    },
    Equivalence {
        pattern: r"\bthe owner of ~",
        replacement: "~'s owner",
        why: "Wording only (grammar): \"the owner of ~\" is \"~'s owner\".",
    },
    Equivalence {
        pattern: r"\bif no creatures are on the battlefield\b",
        replacement: "if there are no creatures on the battlefield",
        why: "Wording only (word order): the same condition, worded two ways.",
    },
    Equivalence {
        pattern: r"\bif (another|a) creature is on the battlefield\b",
        replacement: "if there is $1 creature on the battlefield",
        why: "Wording only (word order): the same condition, worded two ways.",
    },
    Equivalence {
        pattern: r"^(whenever [^,]+ dies, if [^,]+, return) the first card\b",
        replacement: "$1 that card",
        why: "Wording only (anaphora): Lifeline's errata wording \"return the first card\" \
              names the card the trigger condition named first, the creature card that \
              died, as \"that card\" does.",
    },
    Equivalence {
        pattern: r"\b(adds?) an amount of (\{[a-z0-9]\}) equal to the number of ",
        replacement: "$1 $2 for each ",
        why: "Wording only (number): \"an amount of {R} equal to the number of cards\" and \
              \"{R} for each card\" are the same amount of mana.",
    },
    Equivalence {
        pattern: r"(^|\n|[.:] )([a-z]+s) can't be blocked by ([a-z]+s)(\.|$)",
        replacement: "$1$3 can't block $2$4",
        why: "Wording only (voice): \"Warriors can't be blocked by Cowards\" and \"Cowards \
              can't block Warriors\" state one blocking restriction (CR 509.1b) from either \
              side; the same declarations are legal.",
    },
    Equivalence {
        pattern: r"\b(cards? (?:you|they|that player|an opponent|your opponents))(?:'ve| have| has)? drawn this turn\b",
        replacement: "$1 drew this turn",
        why: "Wording only (tense): \"cards you've drawn this turn\" and \"cards you drew \
              this turn\" are the same cards.",
    },
    Equivalence {
        pattern: r"\bat least (\d+|x|one|two|three|four|five|six|seven|eight|nine|ten)\b",
        replacement: "$1 or more",
        why: "Wording only (synonym): \"at least N\" is \"N or more\".",
    },
    Equivalence {
        pattern: r"(^|\n)it (has|have) ([^.\n]*) as long as ~ is on the battlefield\b",
        replacement: "$1~ $2 $3",
        why: "CR 113.6: the abilities of a permanent function only while it's on the \
              battlefield, so \"as long as ~ is on the battlefield, it has ...\" adds \
              nothing to \"~ has ...\".",
    },
    Equivalence {
        pattern: r"(^|\n)(you may (?:cast|play)\b[^.\n]*) as long as ~ is on the battlefield\b",
        replacement: "$1$2",
        why: "CR 113.6: the static abilities of a permanent function only while it's on \
              the battlefield, so \"as long as ~ is on the battlefield, you may cast ...\" \
              (Haakon, Stromgald Scourge's Knight spells) adds nothing to \"you may cast \
              ...\" on a permanent card; a permission that functions elsewhere says where \
              (\"you may cast ~ from your graveyard\").",
    },
    Equivalence {
        pattern: r#"\b(or (?:an)?other (?:creature|permanent)) with the same name( (?:deals?|enters?|dies|die|attacks?|blocks?|gets?|has|have)\b|[.,"])"#,
        replacement: "$1 with the same name as ~$2",
        why: "Wording only (grammar): \"~ or another creature with the same name deals \
              damage\" (Pirated Copy's granted ability) names no object to share the name \
              with, so it's the same name as ~, the object the sentence names first, which \
              the renderer spells out (\"with the same name as ~\"). Not \"named ~\": an \
              object's current name and its printed name differ (CR 201.2a, 201.5), and this \
              one follows the current name (a copy's).",
    },
    Equivalence {
        pattern: r"\bthe player ([a-z]+s)\b",
        replacement: "that player $1",
        why: "Wording only (anaphora): \"Its controller reveals cards ... The player puts \
              that card onto the battlefield\": \"the player\" and \"that player\" are the \
              player just named.",
    },
    Equivalence {
        pattern: r#"(^|[.:—•,] |\n|\bthen |\bif you do, )(target player|target opponent) ([a-z]+s)((?: (?:[^.;",{}]|\{(?:[^{},]|\{(?:[^{},]|\{[^{},]*\})*\})*\})*?)?)(,? and|,? then|,? and then|,) ([a-z]+s)\b"#,
        replacement: "$1$2 $3$4$5 that player $6",
        why: "Wording only (grammar): a clause without a subject after \"and\", \"then\" or \
              a comma shares the subject of the clause before it; for a targeted player, \
              \"target player draws three cards and loses 3 life\" is \"target player draws \
              three cards and that player loses 3 life\" (the same player). Written out so \
              that the subject isn't mistaken for the controller's (the next two entries).",
    },
    Equivalence {
        pattern: r#"(^|[.:—•,] |\n|\bthen |\band |\bif you do, )(each opponent|each player|each other player|target player|target opponent|that player|the player|defending player|its controller|its owner|an opponent|a player|\{alt:[^}]*player[^}]*\}) ([a-z]+s)((?: (?:[^.;",{}]|\{(?:[^{},]|\{(?:[^{},]|\{[^{},]*\})*\})*\})*?)?)(,? and|,? then|,? and then|,) ([a-z]+s)\b"#,
        replacement: "$1$2 $3$4$5 $2 $6",
        why: "Wording only (grammar): a clause without a subject after \"and\", \"then\" or \
              a comma shares the subject of the clause before it: \"each opponent sacrifices \
              a creature and loses 3 life\" is \"each opponent sacrifices a creature and \
              each opponent loses 3 life\". Written out, so that the subject isn't mistaken \
              for the controller's (see the next entry).",
    },
    Equivalence {
        pattern: r#"(^|[.:—•,] |\n|\bthen |\bif you do, )(each opponent|each player|each other player|target player|target opponent|that player|they|defending player|its controller|its owner|that [a-z]+'s (?:controller|owner)|an opponent|a player|\{alt:[^}]*player[^}]*\}) may ([^.;"{]*?),? and may\b"#,
        replacement: "$1$2 may $3 and $2 may",
        why: "Wording only (grammar): as above, for \"may\": in \"that player may copy ~ and \
              may choose new targets for the copy\", the player who may choose is that \
              player, not the ability's controller (so \"may\" without a subject, which is \
              the controller's after the next entry, isn't confused with it).",
    },
    Equivalence {
        pattern: r"\b(?:each|all) ([a-z-]+?)s? (?:other than|except for) ~(?:it\b)?",
        replacement: "each other $1",
        why: "Wording only (synonym): \"all creatures other than ~\" and \"all creatures \
              except for ~\" are \"each other creature\".",
    },
    Equivalence {
        pattern: r"\bwith an? (morph|megamorph|kicker|multikicker|cycling|flashback|suspend|ninjutsu|disguise|madness|evoke|echo|buyback|unearth|embalm|eternalize|escape|dash|blitz|bestow|prowl|outlast|equip|crew) ability\b",
        replacement: "with $1",
        why: "Wording only (grammar): a card \"with a morph ability\" is a card with morph; \
              the keyword names the ability (CR 702.1).",
    },
    Equivalence {
        pattern: r"\ba spell that's both (white|blue|black|red|green) and (white|blue|black|red|green)\b",
        replacement: "a $1 and $2 spell",
        why: "Wording only (grammar): \"a spell that's both white and black\" is \"a white \
              and black spell\", one spell with both colors.",
    },
    Equivalence {
        pattern: r"\ba spell that's ((?:(?:white|blue|black|red|green), )+)or (white|blue|black|red|green)\b",
        replacement: "a ${1}or $2 spell",
        why: "Wording only (grammar): a clause saying what a spell is describes it as the \
              adjectives do: \"a spell that's white, blue, black, or red\" is \"a white, \
              blue, black, or red spell\".",
    },
    Equivalence {
        pattern: r"\b(creatures? or planeswalkers?) that's (white|blue|black|red|green) or (white|blue|black|red|green)\b",
        replacement: "$2 or $3 $1",
        why: "Wording only (grammar): the same for colors: \"target creature or planeswalker \
              that's green or blue\" is \"target green or blue creature or planeswalker\".",
    },
    Equivalence {
        pattern: r"\b(target (?:face-up )?)exiled card((?: with [a-z]+)?(?: you own)?)",
        replacement: "${1}card$2 in exile",
        why: "Wording only (grammar): \"an exiled card\" is a card in the exile zone (CR \
              406.1), the participle for the prepositional phrase.",
    },
    Equivalence {
        pattern: r"\bthe (owner|controller) of (target (?:[a-z-]+ ){0,3}?(?:creature|permanent|spell|artifact|land|enchantment|card)(?: you control| an opponent controls)?)\b",
        replacement: "$2's $1",
        why: "Wording only (grammar): \"the owner of target creature\" is \"target \
              creature's owner\" (as \"the owner of ~\").",
    },
    Equivalence {
        pattern: r"\bif (\S+ or more) ([a-z ]*?cards?) (?:are|is) in (your|their|a) graveyard\b",
        replacement: "if there are $1 $2 in $3 graveyard",
        why: "Wording only (word order): \"if twenty or more creature cards are in your \
              graveyard\" and \"if there are twenty or more creature cards in your \
              graveyard\" are the same condition.",
    },
    Equivalence {
        pattern: r"\b(creatures?) that(?:'s| is| are) attacking\b",
        replacement: "$1 attacking",
        why: "Wording only (grammar): \"a creature that's attacking that player\" is \"a \
              creature attacking that player\".",
    },
    Equivalence {
        pattern: r"\bin addition to (its|their) other (?:creature|land) types\b",
        replacement: "in addition to $1 other types",
        why: "CR 205.1b, 305.7: an added creature type changes only the creature types, and \
              a land type added \"in addition\" only the land types (305.7: the land keeps \
              its land types and rules text); \"in addition to its other types\" keeps every \
              prior type (205.1b). All three keep the same types.",
    },
    Equivalence {
        pattern: r"\b(white|blue|black|red|green|colorless) legendary\b",
        replacement: "legendary $1",
        why: "Wording only (word order): \"red legendary creatures\" are \"legendary red \
              creatures\".",
    },
    Equivalence {
        pattern: r"\bthe blocking creature\b",
        replacement: "thatit",
        why: "Wording only (anaphora): \"Whenever ~ becomes blocked by a creature, the \
              blocking creature gets -1/-1\": the creature the trigger event named. (Where \
              the event names two creatures, \"Whenever a creature becomes blocked by a \
              creature with lesser power, destroy the blocking creature\", No Quarter, which \
              one the parser bound isn't caught by this comparison: see \"that creature\".)",
    },
    Equivalence {
        pattern: r"\bany other target\b",
        replacement: "another target",
        why: "Wording only (synonym): \"any other target\" is \"another target\", one other \
              than the targets already named.",
    },
    Equivalence {
        pattern: r"\b(\d+)-(\d+)\b",
        replacement: "$1 $2",
        why: "Wording only (punctuation): a range of die results in a results table, \"1-9\" \
              or \"1—9\".",
    },
    Equivalence {
        pattern: r"\b(?:have not|has not|haven't|hasn't) (cast|attacked|gained|lost)\b",
        replacement: "didn't $1",
        why: "Wording only (tense): \"if you haven't cast a spell this turn\" and \"if you \
              didn't cast a spell this turn\" ask the same thing about this turn.",
    },
    Equivalence {
        pattern: r"\bthat (?:was|were) attached to\b",
        replacement: "attached to",
        why: "CR 608.2h: \"gain control of all Equipment that were attached to it\" after \
              the creature left the battlefield uses its last known information, which is \
              what \"attached to it\" says of a creature that has left (the engine evaluates \
              a departed object by its last known information).",
    },
    Equivalence {
        pattern: r"\b(whenever|when) you play a card( from exile| from your graveyard)?,",
        replacement: "$1 you cast a spell$2 or play a land$2,",
        why: "CR 601.1a, 701.18b: playing a card is playing it as a land or casting it as a \
              spell.",
    },
    Equivalence {
        pattern: r"\ba graveyard has (\S+ or (?:more|fewer)) cards in it\b",
        replacement: "a player has $1 cards in their graveyard",
        why: "CR 404.1: each player has one graveyard, so a graveyard with twenty or more \
              cards in it is a player's graveyard with twenty or more cards in it.",
    },
    Equivalence {
        pattern: r"\bcontrol creatures named ([^,.]+?) and ([^,.]+?),",
        replacement: "control a creature named $1 and a creature named $2,",
        why: "Wording only (grammar): controlling creatures named A and B is controlling a \
              creature named A and a creature named B.",
    },
    Equivalence {
        pattern: r"(^|\n|[.:] )(~|it) can't attack or block unless ([^.]+)(\.|$)",
        replacement: "$1$2 can't attack unless $3. $2 can't block unless $3$4",
        why: "CR 508.1d, 509.1c: a condition or cost to attack is checked as attackers are \
              declared and one to block as blockers are declared; stated together (\"can't \
              attack or block unless ...\") or apart, the same declarations are legal.",
    },
    Equivalence {
        pattern: r"\bcontrolled by different players\b",
        replacement: "with different controllers",
        why: "Wording only (synonym): targets controlled by different players are targets \
              with different controllers.",
    },
    Equivalence {
        pattern: r"\bis equal to\b",
        replacement: "is",
        why: "Wording only (synonym): \"your maximum hand size is equal to X\" is \"is X\".",
    },
    Equivalence {
        pattern: r"\bin a command zone\b",
        replacement: "in the command zone",
        why: "CR 400.1, 408.1: the command zone is one zone, shared by all players.",
    },
    Equivalence {
        pattern: r"\b(creatures?|permanents?) on the battlefield ((?:with|named) \S+)",
        replacement: "$1 $2 on the battlefield",
        why: "Wording only (word order): \"other creatures on the battlefield with flying\".",
    },
    Equivalence {
        pattern: r"\b(gets?) an additional poison counter\b",
        replacement: "$1 a poison counter",
        why: "Wording only (synonym): a player who gets an additional poison counter gets a \
              poison counter; \"additional\" says only that it's in addition to the counters \
              another instruction gave.",
    },
    Equivalence {
        pattern: r"\bif your opponents would\b",
        replacement: "if an opponent would",
        why: "Wording only (number): the renderer words a replacement effect that applies to \
              each of your opponents as \"if your opponents would ...\" (Tainted Remedy, \
              Plague Drone); a player's life gain, draw or the like is that player's own \
              event, so the effect applies to each opponent's event, which is what the \
              cards' \"if an opponent would ...\" says.",
    },
    Equivalence {
        pattern: r"\b(creature|permanent) that's one or more colors\b",
        replacement: "colored $1",
        why: "CR 105.2: an object that is one or more of the five colors is colored (105.2a, \
              105.2b; a colorless object has no color, 105.2c).",
    },
    Equivalence {
        pattern: r"\byour life total can't change\b",
        replacement: "you can't gain life and you can't lose life",
        why: "CR 119.3, 119.4, 119.5: a life total changes only by life gained or lost \
              (119.3), which includes life paid (119.4) and a total set to a number (119.5).",
    },
    Equivalence {
        pattern: r"\b(put [^.]*?),? and the rest\b",
        replacement: "$1. put the rest",
        why: "Wording only (grammar): \"put that card into your hand and the rest on the \
              bottom of your library\": the verb is said once for both groups of cards.",
    },
    Equivalence {
        pattern: r"\b(?:all )?other cards revealed this way\b|\bthe rest of the revealed cards\b",
        replacement: "the rest",
        why: "Wording only (anaphora): after an instruction that takes some of the cards \
              revealed, \"all other cards revealed this way\" and \"the rest of the revealed \
              cards\" are the rest of them.",
    },
    Equivalence {
        pattern: r"\b(?:is|are) put into your graveyard from the battlefield\b",
        replacement: "you own dies",
        why: "CR 400.3, 700.4: a card goes to its owner's graveyard, so a permanent put into \
              your graveyard from the battlefield is one you own that dies.",
    },
    Equivalence {
        pattern: r"\bcycles? or discards? (a|another|one or more|two or more) ",
        replacement: "discard $1 ",
        why: "CR 702.29a, 702.29d: cycling a card discards it, and an ability that triggers \
              when a player \"cycles or discards\" a card triggers once when a card is \
              cycled, as one that triggers on discarding does.",
    },
    Equivalence {
        pattern: r"\bif (?:it|that spell) is countered this way, exile it instead of putting it into its owner's graveyard",
        replacement: "if it would be put into a graveyard from the stack, exile it instead",
        why: "CR 701.6a, 614.1a: a countered spell goes to its owner's graveyard from the \
              stack; the instruction's \"instead\" replaces that move with exile, as a \
              replacement of the event \"if it would be put into a graveyard from the \
              stack\" does.",
    },
    Equivalence {
        pattern: r"\bwhenever\b",
        replacement: "when",
        why: "Wording only (synonym): \"when\" and \"whenever\" both introduce a trigger \
              condition (CR 603.1), and no rule tells them apart.",
    },
    Equivalence {
        pattern: r"\bwhen ~ (enters?) and when (?:it|~) ",
        replacement: "when ~ $1 or ",
        why: "Wording only (grammar): \"When ~ enters and whenever it attacks, ...\" is one \
              triggered ability with two trigger events, like \"Whenever ~ enters or \
              attacks, ...\" (CR 603.1's form, \"[When/Whenever/At] [trigger condition or \
              event]\"); it triggers when either event happens.",
    },
    Equivalence {
        pattern: r"\bis put into a graveyard from the battlefield\b",
        replacement: "dies",
        why: "CR 700.4: \"dies\" means \"is put into a graveyard from the battlefield\".",
    },
    Equivalence {
        pattern: r"\bare put into a graveyard from the battlefield\b",
        replacement: "die",
        why: "CR 700.4 (plural).",
    },
    Equivalence {
        pattern: r"\b(a card(?: [^.,]*?)? would be put|cards? put) into (your|an opponent's) graveyard\b",
        replacement: "$1 into-the-graveyard-of $2",
        why: "Not made alike by the next entry: which cards \"creature cards put into your \
              graveyard this way\" and \"if a card would be put into your graveyard from \
              anywhere\" are about depends on whose graveyard it is.",
    },
    Equivalence {
        pattern: r"\b(to|into|on top of|on the bottom of|onto) (your|its owner's|their owners'|their owner's|its owners'|that player's|their) (hands?|library|libraries|graveyards?)\b",
        replacement: "$1 owner's $3",
        why: "CR 400.3: a card always goes to its owner's hand, library or graveyard, \
              whichever player's zone the text names (\"your hand\" on a card you own, \
              \"their hand\" for the cards a player moves from their own zones).",
    },
    Equivalence {
        pattern: r"\bfrom (your|a|an|their|its owner's|that player's|target player's|target opponent's|an opponent's|defending player's|enchanted player's|each|all|any) ((?:opponent's |player's )?)(graveyards?|hands?|library|libraries)\b",
        replacement: "in $1 $2$3",
        why: "Wording only (grammar): an object description says where the object is: \"a \
              creature card from your graveyard\" and \"a creature card in your graveyard\" \
              describe the same cards.",
    },
    Equivalence {
        pattern: r"\b(discards?) all the cards in (your|their) hand\b",
        replacement: "$1 $2 hand",
        why: "Wording only (synonym): a player's hand is the cards they hold (CR 402.1): \
              discarding all the cards in it is discarding that hand.",
    },
    Equivalence {
        pattern: r"\byou had (an?|one or more|two or more|three or more) ([a-z]+) enter the battlefield under your control\b",
        replacement: "$1 $2 entered the battlefield under your control",
        why: "Wording only (grammar): \"if you had a land enter the battlefield under your \
              control this turn\" asks whether a land entered the battlefield under your \
              control this turn.",
    },
    Equivalence {
        pattern: r"(^|[.:—•] )if ([^,.]+), (~ (?:doesn't|does not) untap during your untap step)\b",
        replacement: "$1$3 as long as $2",
        why: "CR 604.1: a static ability's effect applies whenever its condition is true \
              (\"~ doesn't untap during your untap step if it has a depletion counter on \
              it\"), which is what \"as long as\" says.",
    },
    Equivalence {
        pattern: r"\b(defending player\b[^.;\n]*?)\bdefending player's\b",
        replacement: "${1}their",
        why: "Wording only (anaphora): a pronoun for the player the sentence already named: \
              \"defending player loses 1 life for each card in their graveyard\" is \
              defending player's graveyard.",
    },
    Equivalence {
        pattern: r"\b(defending player\b[^.;\n]*?)\bdefending player controls\b",
        replacement: "${1}they control",
        why: "Wording only (anaphora): a pronoun for the player the sentence already named: \
              \"... to defending player equal to the number of artifacts they control\".",
    },
    Equivalence {
        pattern: r"\beach of your opponents\b",
        replacement: "each opponent",
        why: "Wording only (grammar): \"each of your opponents\" is \"each opponent\".",
    },
    Equivalence {
        pattern: r"\bone or more of your opponents\b",
        replacement: "one or more opponents",
        why: "Wording only (grammar): \"one or more of your opponents\" is \"one or more \
              opponents\".",
    },
    Equivalence {
        pattern: r"\b(deals?) (combat )?damage to your opponents\b",
        replacement: "${1} ${2}damage to one or more opponents",
        why: "CR 603.2c; Malcolm, Keen-Eyed Navigator ruling (2020-11-10): \"Whenever one or \
              more Pirates you control deal damage to your opponents\" triggers once for the \
              damage event however many opponents it reaches (\"Malcolm's triggered ability \
              will trigger even if Pirates you control deal damage to only a single \
              opponent\"), and its effect counts \"each opponent dealt damage\" (Malcolm, \
              Breeches): the same trigger as \"deal damage to one or more opponents\".",
    },
    Equivalence {
        pattern: r"\b(opponents?) you have\b",
        replacement: "$1",
        why: "Wording only (grammar): \"for each opponent you have\" counts your opponents.",
    },
    Equivalence {
        pattern: r"\bnon(artifact|creature|land|enchantment|legendary|token),? non(white|blue|black|red|green)\b",
        replacement: "non$2 non$1",
        why: "Wording only (word order): a \"nonartifact, nonblack creature\" is a \
              \"nonblack nonartifact creature\".",
    },
    Equivalence {
        pattern: r"\b(creatures?|creature tokens?)((?: you control)?) that(?:'s| is| are) (enchanted|equipped)( get\b| gets\b| have\b| has\b|[.,])",
        replacement: "$3 $1$2$4",
        why: "Wording only (grammar): a clause saying what an object is describes it as the \
              adjective does: \"creatures you control that are enchanted\" are \"enchanted \
              creatures you control\".",
    },
    Equivalence {
        pattern: r"\b(creatures?|permanents?)((?: you control| your opponents control| an opponent controls)?) that(?:'s| is| are) (?:an? )?([a-z-]+),? (or|and/or) (?:an? )?([a-z-]+)\b",
        replacement: "$3 $4 $5 $1$2",
        why: "Wording only (grammar): the same for kinds: \"each creature you control that's \
              a Wolf or a Werewolf\" is \"each Wolf or Werewolf creature you control\".",
    },
    Equivalence {
        pattern: r"\b(creatures?|permanents?)((?: you control| your opponents control| an opponent controls)?) that(?:'s| is| are) (?:an? )?([a-z-]+), (?:an? )?([a-z-]+), (or|and/or) (?:an? )?([a-z-]+)\b",
        replacement: "$3, $4, $5 $6 $1$2",
        why: "Wording only (grammar): the same with three kinds: \"each creature that's a \
              Barbarian, a Warrior, or a Berserker\".",
    },
    Equivalence {
        pattern: r"\b(exiles?) (?:all|each) (?:the )?cards (?:in|from) ((?:all|each) graveyards|(?:target player|target opponent|that player)'s (?:hand|graveyard|library))\b",
        replacement: "$1 $2",
        why: "Wording only (synonym): a zone and the cards in it (CR 400.1): exiling all \
              cards from all graveyards is exiling all graveyards.",
    },
    Equivalence {
        pattern: r"(^|\s)(~|it) attacks or blocks each combat if able\b",
        replacement: "$1$2 attacks each combat if able. $2 blocks each combat if able",
        why: "CR 508.1d, 509.1c: a requirement to attack each combat and one to block each \
              combat, stated together or apart.",
    },
    Equivalence {
        pattern: r"\bactivate only (once each turn|as a sorcery|during your turn) and only if ([^.]+?)(\.|$)",
        replacement: "activate only if $2 and only $1$3",
        why: "Wording only (word order): both restrictions on activating the ability apply \
              whichever is listed first.",
    },
    Equivalence {
        pattern: r"\byou have an? card in (your )?hand\b",
        replacement: "you have one or more cards in ${1}hand",
        why: "Wording only (number): having a card in hand is having one or more.",
    },
    Equivalence {
        pattern: r"\bwith no ((?:[a-z+/0-9-]+ )?)counters on\b",
        replacement: "without ${1}counters on",
        why: "Wording only (synonym): \"with no counters on it\" and \"without counters on \
              it\" are the same.",
    },
    Equivalence {
        pattern: r"\bprevent all (combat )?damage that would be dealt to and dealt by ([^.]+)\.",
        replacement: "prevent all ${1}damage that would be dealt to $2. prevent all ${1}damage that would be dealt by $2.",
        why: "Wording only (grammar): one prevention effect naming damage dealt to the \
              object and damage dealt by it, or two effects naming one each, prevent the \
              same damage.",
    },
    Equivalence {
        pattern: r"\bprevent all (combat )?damage (?:that )?((?:~|target [^.{}|]+?|[a-z][^.{}|]*?)) would deal to ([^.{}|]+?)((?: this turn)?)\.",
        replacement: "prevent all ${1}damage that would be dealt to $3 by $2$4.",
        why: "Wording only (voice): \"prevent all damage X would deal to Y\" is the damage \
              that would be dealt to Y by X.",
    },
    Equivalence {
        pattern: r"\bprevent all (combat )?damage (?:that )?((?:~|target [^.{}|]+?|[a-z][^.{}|]*?)) would deal\b",
        replacement: "prevent all ${1}damage that would be dealt by $2",
        why: "Wording only (voice): \"prevent all damage X would deal\" is the damage that \
              would be dealt by X.",
    },
    Equivalence {
        pattern: r"\bas long as it's your turn\b",
        replacement: "during your turn",
        why: "Wording only (synonym): a static ability that applies \"as long as it's your \
              turn\" applies during your turn.",
    },
    Equivalence {
        pattern: r"\b(?:has|have) the chosen creature type in addition to (its|their) other types\b",
        replacement: "is the chosen type in addition to $1 other types",
        why: "Wording only (synonym): an object that has a creature type in addition to its \
              other types is that subtype as well as what it was (CR 205.3).",
    },
    Equivalence {
        pattern: r"\bas long as it's an extra turn\b",
        replacement: "during extra turns",
        why: "Wording only (synonym): a static ability that applies \"as long as it's an \
              extra turn\" applies during each extra turn (CR 500.7) and no other.",
    },
    Equivalence {
        pattern: r"\byour life total is less than (\d+|[a-z]+)\b",
        replacement: "you have less than $1 life",
        why: "Wording only (synonym): a player's life total is the amount of life they have \
              (CR glossary, \"Life Total\").",
    },
    Equivalence {
        pattern: r"\byour life total is (\d+|[a-z]+) or less\b",
        replacement: "you have $1 or less life",
        why: "Wording only (synonym): a player's life total is the amount of life they have \
              (CR glossary, \"Life Total\").",
    },
    Equivalence {
        pattern: r"\blegendary nontoken\b",
        replacement: "nontoken legendary",
        why: "Wording only (word order): \"another nontoken legendary permanent\" and \
              \"another legendary nontoken permanent\" list the same two qualities.",
    },
    Equivalence {
        pattern: r"(^|[.:—•] |\n)(?:then )?for each (opponent|player), ([^.]+)\.",
        replacement: "$1$3 for each $2.",
        why: "Wording only (word order): \"for each opponent, create a token\" and \"create \
              a token for each opponent\" do the same thing once per opponent.",
    },
    Equivalence {
        pattern: r"\b(creatures?|permanents?)((?: you control| your opponents control| an opponent controls)?) that(?:'s| is| are) (?:an? )?((?:[a-z-]+, ){3,})(or|and/or) ([a-z-]+)\b",
        replacement: "$3$4 $5 $1$2",
        why: "Wording only (grammar): the same with a longer list of kinds: \"each other \
              creature you control that's a Cat, Elemental, Nightmare, Dinosaur, or Beast\".",
    },
    Equivalence {
        pattern: r"\bnontoken (white|blue|black|red|green)\b",
        replacement: "$1 nontoken",
        why: "Wording only (word order): a \"nontoken blue creature\" is a \"blue nontoken \
              creature\".",
    },
    Equivalence {
        pattern: r#"(^|[.:—•,] |\n|\bthen |\bif you do, )(~it|~|it) (gets|gains) ([^.;",{]*?)(,? and|,? then) (deals)\b"#,
        replacement: "$1$2 $3 $4$5 $2 $6",
        why: "Wording only (grammar): a clause without a subject shares the subject of the \
              clause before it: \"~ gets +1/+0 until end of turn and deals 1 damage to you\" \
              is \"~ gets +1/+0 until end of turn and ~ deals 1 damage to you\".",
    },
    Equivalence {
        pattern: r"\b(puts?|plus) an additional\b",
        replacement: "$1 a",
        why: "Wording only (synonym): \"put an additional +1/+1 counter on it\" puts one \
              counter; \"additional\" says only that it's in addition to the counters \
              another instruction or event gave.",
    },
    Equivalence {
        pattern: r"\b(draws?) (two|three|four|\d+) additional cards\b",
        replacement: "$1 $2 cards",
        why: "Wording only (synonym): \"that player draws two additional cards\" draws two \
              cards; \"additional\" says only that they're in addition to the draw for the \
              turn (CR 504.1).",
    },
    Equivalence {
        pattern: r"\b(exiles?|shuffles?) (?:all|each) (?:the )?cards (?:in|from) (your|their|its owner's|its controller's|that player's) (hand|graveyard|library)\b",
        replacement: "$1 $2 $3",
        why: "Wording only (synonym): a hand, graveyard or library and the cards in it (CR \
              400.1): exiling all the cards in your graveyard is exiling your graveyard.",
    },
    Equivalence {
        pattern: r"\bif you (?:don't|do not) put (?:it|that card|the card|thatit) onto the battlefield,",
        replacement: "if you don't,",
        why: "Wording only (anaphora): \"You may put it onto the battlefield. If you don't \
              put it onto the battlefield, ...\" repeats the optional instruction \"if you \
              don't\" refers to.",
    },
    Equivalence {
        pattern: r"\b(controls?|targets?) one or more\b",
        replacement: "$1 a",
        why: "Wording only (number): controlling or targeting one or more Eggs is \
              controlling or targeting an Egg (a condition, not a count of events).",
    },
    Equivalence {
        pattern: r"\b(gains?) x life, where x is the damage dealt this way\b",
        replacement: "$1 that many life",
        why: "Wording only (synonym): \"you gain life equal to the damage dealt this way\" \
              is \"that many life\".",
    },
    Equivalence {
        pattern: r"\b(enters?|entered|entering) the battlefield\b",
        replacement: "$1",
        why: "CR 603.6a (and the glossary, \"Enters the Battlefield\"): rules text now says \
              \"enters\" for \"enters the battlefield\".",
    },
    Equivalence {
        pattern: r"\bthis turn (as though (?:it|they) (?:had|were|weren't|wasn't) [^.,;{}|]+?)(\.|$)",
        replacement: "$1 this turn$2",
        why: "Wording only (word order): the duration's place: \"you may cast spells this \
              turn as though they had flash\" is \"... as though they had flash this turn\".",
    },
    Equivalence {
        pattern: r"\b(return|put) (?:in)?to (your|owner's|its owner's|their owners') hands? (each|all|target) ([^.;]+?)(\.|;|$)",
        replacement: "$1 $3 $4 to $2 hand$5",
        why: "Wording only (word order): \"return to your hand all creature cards in your \
              graveyard that ...\" (the long object last) is \"return all creature cards ... \
              to your hand\".",
    },
    Equivalence {
        pattern: r"\bif you have ([^.,;]+? in your (?:graveyard|library|hand))\b",
        replacement: "if there are $1",
        why: "Wording only (grammar): \"if you have four or more creature cards in your \
              graveyard\" asks whether there are that many there.",
    },
    Equivalence {
        pattern: r"\b(cards?|spells?|creatures?|permanents?) that (?:have|has) ",
        replacement: "$1 with ",
        why: "Wording only (grammar): \"a creature that has a -1/-1 counter on it\" is \"a \
              creature with a -1/-1 counter on it\".",
    },
    Equivalence {
        pattern: r"\b(creatures?) with ([a-z]+) (your opponents control|you control|an opponent controls)\b",
        replacement: "$1 $3 with $2",
        why: "Wording only (word order): \"creatures with flying your opponents control\" \
              are \"creatures your opponents control with flying\".",
    },
    Equivalence {
        pattern: r"\bexiled with (~it|~|it) with mana value ([^ .,|{}]+)",
        replacement: "with mana value $2 exiled with $1",
        why: "Wording only (word order): \"a creature card with mana value X exiled with \
              ~\".",
    },
    Equivalence {
        pattern: r"\bactivate no more than\b",
        replacement: "activate only",
        why: "Wording only (synonym): \"activate no more than twice each turn\" and \
              \"activate only twice each turn\" state the same limit on activating the \
              ability.",
    },
    Equivalence {
        pattern: r"\bone of your opponents\b",
        replacement: "an opponent",
        why: "Wording only (grammar): \"one of your opponents\" is \"an opponent\".",
    },
    Equivalence {
        pattern: r"\b(if [^.,;]+?) or if\b",
        replacement: "$1 or",
        why: "Wording only (grammar): \"activate only if A or if B\" is \"only if A or B\"; \
              the second \"if\" repeats the conjunction's condition word.",
    },
    Equivalence {
        pattern: r"\b(discards?|draws?|mills?) x cards, where x is the number of ([^.;]+)",
        replacement: "$1 a card for each $2",
        why: "CR 608.2h: the number an instruction needs is determined once as it's \
              followed, so \"discard a card for each Swamp you control\" discards X cards, \
              where X is the number of Swamps you control.",
    },
    Equivalence {
        pattern: r"\bx times, where x is the number of ([^.;]+)",
        replacement: "for each $1",
        why: "Wording only (number): doing something X times, where X is the number of \
              things, is doing it once for each of them: \"copy it for each time you've cast \
              your commander\", \"unless you pay {1} for each card in your hand\".",
    },
    Equivalence {
        pattern: r"\bx cards?,? where x is that many plus (\d+|one|two|three)\b",
        replacement: "that many cards plus $1",
        why: "Wording only (number): \"draw that many cards plus one\" is X cards, where X \
              is that many plus 1.",
    },
    Equivalence {
        pattern: r"\bfrom graveyards\b",
        replacement: "in graveyards",
        why: "Wording only (grammar), see \"from your graveyard\".",
    },
    Equivalence {
        pattern: r"\bfrom exile\b",
        replacement: "in exile",
        why: "Wording only (grammar), see \"from your graveyard\".",
    },
    Equivalence {
        pattern: r"\b(you|they)'ve\b",
        replacement: "$1",
        why: "Wording only (tense): \"if you've gained life this turn\" and \"if you gained \
              life this turn\" ask the same thing. (Before the subject \"you\" is dropped, \
              so \"you've cast\" and \"you cast\" are normalized alike, and normalizing a \
              normalized alternative of a rendering gives the same tokens.)",
    },
    Equivalence {
        pattern: r"\b(cards?|creatures?|lands?|permanents?|spells?|tokens?)(\}?) you (cast|create|discard|draw|exile|mill|play|sacrifice)\b",
        replacement: "$1$2 that-you $3",
        why: "Not dropped by the next entry: \"each other spell you cast this turn\" says who \
              cast it, and \"each other spell cast this turn\" doesn't.",
    },
    Equivalence {
        pattern: r"\byou (draw|discard|mill|scry|surveil|sacrifice|create|put|return|exile|search|reveal|look|shuffle|tap|untap|destroy|investigate|proliferate|seek|conjure|venture|explore|amass|populate|manifest|cloak|choose|add|counter|attach|transform|gain|lose|get|become|take|may|cast|pay|play|win|skip)\b",
        replacement: "$1",
        why: "CR 109.5, 608.2c: \"you\" is the object's controller and the controller \
              follows the instructions, so an instruction with no subject, \"draw a card\", \
              is \"you draw a card\". (A subject another player shares with an earlier \
              clause is written out first, see above.)",
    },
    Equivalence {
        pattern: r"(sacrifices? [^.]*?) of (?:their|his or her) choice\b|(sacrifice [^.]*?) of your choice\b",
        replacement: "$1$2",
        why: "Wording only (restatement): the player who sacrifices a permanent chooses \
              which (CR 701.21a: its controller moves it); \"of their choice\" restates it. \
              Another player's sacrifice \"of your choice\" isn't a restatement and stays.",
    },
    Equivalence {
        pattern: r"\bthat spell or ability\b",
        replacement: "it",
        why: "Wording only (anaphora): \"that spell or ability\" refers back to the one \
              already named.",
    },
    Equivalence {
        pattern: r"\bwould be dealt((?: to (?:[^.{}|]|\{[^{}]*\})+?)?) this turn (by|to) ((?:[^.{}|]|\{[^{}]*\})+?)(\.|$)",
        replacement: "would be dealt$1 $2 $3 this turn$4",
        why: "Wording only (word order): the duration's place in a prevention effect.",
    },
    Equivalence {
        pattern: r"\bthat (creature|permanent|card|spell|land|artifact|enchantment|planeswalker|token|aura|equipment|vehicle|battle|ability|object|source)s?'s\b",
        replacement: "thatit's",
        why: "Wording only (anaphora): \"that creature's\" and \"its\" both refer back to \
              the object the text already named; the renderer always uses the pronoun. Kept \
              apart from a plain \"its\" as `thatit`, which doesn't match the object itself \
              (see [`token_eq`]).",
    },
    Equivalence {
        pattern: r"\bcast a spell this way(,?) that artifact creature enters\b",
        replacement: "cast a spell this way$1 it enters",
        why: "Wording only (anaphora): \"If you cast a spell this way, that artifact creature \
              enters with a finality counter on it\": the permanent the spell becomes.",
    },
    Equivalence {
        pattern: r"\bthat (creature or planeswalker|creature or vehicle|artifact or creature|spell or ability)\b",
        replacement: "it",
        why: "Wording only (anaphora): \"that creature or planeswalker\" refers back to the \
              target already named.",
    },
    Equivalence {
        pattern: r"\b(that|the) (creature|permanent|card|spell|land|artifact|enchantment|planeswalker|token|aura|equipment|vehicle|battle|ability|object|source|copy)\b",
        replacement: "thatit",
        why: "Wording only (anaphora): \"that creature\" and \"it\" refer back to the object \
              already named (`thatit` matches \"it\", see [`token_eq`]). A pronoun the \
              parser bound to the wrong one of two objects other than ~ isn't caught by this \
              comparison (docs/agents/items/roundtrip-probe-1.md).",
    },
    Equivalence {
        pattern: r"\b(?:the|that|those) (?:exiled|discarded|revealed) (card|creature|permanent|artifact|spell)s?\b",
        replacement: "thatit",
        why: "Wording only (anaphora): \"Exile target creature. Return the exiled card \
              ...\": \"the exiled card\" and \"it\" refer back to the object the exile \
              instruction moved (the card in exile, CR 400.7); \"Discard a card. If the \
              discarded card was a land card, ...\" and \"Reveal a card at random from your \
              hand. ... where X is the revealed card's mana value\" likewise.",
    },
    Equivalence {
        pattern: r"\bthe (mana value|power|toughness) of (thatit|it)\b",
        replacement: "$2 $1",
        why: "Wording only (grammar): possessive: \"the mana value of the discarded card\" \
              is that card's mana value.",
    },
    Equivalence {
        pattern: r"\bif (it|thatit|that-object|~it|~) had\b",
        replacement: "if $1 has",
        why: "CR 608.2h: whether an object that left the battlefield had counters on it is \
              judged by its last known information, which is what \"if it has\" asks of it \
              (as \"if it was\", below; here after \"that creature\" is `thatit`).",
    },
    Equivalence {
        pattern: r"\b(those|the) (creatures|permanents|cards|spells|lands|artifacts|tokens|objects)\b",
        replacement: "them",
        why: "Wording only (anaphora, plural).",
    },
    Equivalence {
        pattern: r"(\bon |\bto |^|[.,:—] |\{alt:|\|)each of them\b",
        replacement: "${1}them",
        why: "Wording only (grammar): an instruction about a group of objects is about each \
              of them: \"put a +1/+1 counter on each of them\" and \"put a +1/+1 counter on \
              them\" put a counter on every object of the group, and \"each of them gets \
              +1/+1\" is \"they get +1/+1\".",
    },
    Equivalence {
        pattern: r#"(^|[.:—•] |\n)it ((?:[^."]|"[^"]*")*?) as long as (enchanted creature|enchanted permanent|equipped creature|enchanted land|enchanted artifact) is "#,
        replacement: "${1}$3 $2 as long as $3 is ",
        why: "Wording only (anaphora): \"Enchanted permanent gets -1/-1 as long as it's a \
              creature\" and \"As long as enchanted permanent is a creature, it gets \
              -1/-1\": the noun and the pronoun name the same object, one way or the other.",
    },
    Equivalence {
        pattern: r"\bat the beginning of each of your postcombat main phases\b",
        replacement: "at the beginning of your postcombat main phase",
        why: "CR 505.1a: every main phase of a turn after the first is a postcombat main \
              phase, so the ability triggers at each of them either way.",
    },
    Equivalence {
        pattern: r"\b(until end of turn|this turn)\. (?:it's|it is|they're|they are) still (?:an? )?(?:legendary |snow |basic )?(?:(?:artifact|enchantment|creature|planeswalker|kindred|battle|land) )*(?:artifact|enchantment|creature|planeswalker|kindred|battle|land)s?\b",
        replacement: "in addition to its other types $1",
        why: "CR 205.1b: an effect that says the object is \"still a [type]\" and one that \
              gives types \"in addition to its other types\" both keep all its prior card \
              types, supertypes and subtypes. (The sentence after a duration applies for \
              that duration.)",
    },
    Equivalence {
        pattern: r"(?:\. (?:it's|it is|they're|they are)| (?:that's|that is|that are)) still (?:an? )?(?:legendary |snow |basic )?(?:(?:artifact|enchantment|creature|planeswalker|kindred|battle|land) )*(?:artifact|enchantment|creature|planeswalker|kindred|battle|land)s?\b",
        replacement: " in addition to its other types",
        why: "CR 205.1b, as above.",
    },
    Equivalence {
        pattern: r"\buntil end of turn\b",
        replacement: "this turn",
        why: "CR 514.2: \"until end of turn\" and \"this turn\" effects both end in the \
              cleanup step.",
    },
    Equivalence {
        pattern: r#"\bit \{alt:gains\|has\} ""#,
        replacement: "it has \"",
        why: "CR 611.2a, 613.1f: an ability an effect gives an object for a duration (\"For \
              as long as that creature has a bounty counter on it, it has '...'\": Mathas, \
              Fiend Seeker; Obsidian Fireheart; Makeshift Mannequin) is one continuous \
              effect in layer 6 whether the text says \"has\" or \"gains\", so the renderer \
              marks such a grant `{alt:gains|has}`. (A token's \"It has\" is its text, CR \
              111.3, the next entry; \"It gains\" of a following sentence with no duration \
              isn't rewritten: Timothar, Baron of Bats's ruling of 2021-11-19.)",
    },
    Equivalence {
        pattern: r#"\. (it has|thatit has|they have) ""#,
        replacement: " with \"",
        why: "CR 111.3: the ability that creates a token defines its text, so a token \
              created \"with\" an ability and one that \"has\" it in the next sentence of \
              the same ability have the same copiable text. (\"It gains ...\" in a following \
              sentence is an effect, not the token's text: a copy of the Bat token Timothar, \
              Baron of Bats creates doesn't have the granted ability, its ruling of \
              2021-11-19, so \"gains\" isn't rewritten.)",
    },
    Equivalence {
        pattern: r"\breturned\b",
        replacement: "put",
        why: "Wording only (synonym): see \"return\" below: \"if a permanent was returned \
              to your hand from the battlefield this turn\" is one put into your hand from \
              the battlefield.",
    },
    Equivalence {
        pattern: r"\breturn(s?)\b",
        replacement: "put$1",
        why: "Wording only (synonym): \"return\" and \"put\" describe the same zone change, \
              named by its destination (\"return it to your hand\", \"put it into your \
              hand\"); \"return\" has no rules meaning of its own.",
    },
    Equivalence {
        pattern: r"\b(into|onto)\b",
        replacement: "to",
        why: "Wording only (grammar): prepositions of a destination zone (\"into your \
              hand\", \"onto the battlefield\").",
    },
    Equivalence {
        pattern: r"\bwith (x|\d+|an?|one|two|three|four|five|six|seven|eight|nine|ten) additional ((?:[a-z+/0-9-]+ ){0,2}counters?)\b",
        replacement: "with $1 $2",
        why: "CR 614.1c, 616.1: \"enters with two additional +1/+1 counters\" and \"enters \
              with two +1/+1 counters\" are each a replacement effect on the entering event, \
              applied along with any other \"enters with\" effect, so the permanent enters \
              with the counters of both. Only counters: \"you start the game with an \
              additional 7 life\" (The Slayer) isn't 7 life.",
    },
    Equivalence {
        pattern: r"\balso\b ",
        replacement: "",
        why: "Wording only: \"also\" has no rules meaning.",
    },
    Equivalence {
        pattern: r"\beach player's (upkeep|draw step|end step)\b",
        replacement: "each $1",
        why: "Wording only (synonym): each turn has one upkeep, one draw step and one end \
              step (CR 500.1), the active player's, so \"each player's upkeep\" and \"each \
              upkeep\" are the same steps.",
    },
    Equivalence {
        pattern: r"\bnumber of of\b",
        replacement: "number of",
        why: "Wording only: an artifact of rewriting \"for each of its colors\" to the \
              \"where X is the number of\" form.",
    },
    Equivalence {
        pattern: r"\bat the beginning of the end step\b",
        replacement: "at the beginning of each end step",
        why: "CR 513.1a; Ball Lightning ruling (2007-02-01): \"at the beginning of the end \
              step\" (the errata for \"at end of turn\") triggers in every turn's end step: \
              \"The creature is sacrificed at the end of every turn in which it is on the \
              battlefield.\"",
    },
    Equivalence {
        pattern: r"\b(gets?) an additional ([+-])",
        replacement: "$1 $2",
        why: "CR 613.4c: P/T modifications add up; \"an additional +2/-2\" is +2/-2.",
    },
    Equivalence {
        pattern: r"\b(is|are|was|were|do|does|has|have)n't\b",
        replacement: "$1 not",
        why: "Wording only (contraction).",
    },
    Equivalence {
        pattern: r"\ba player taps (an? [^.,]+?) for mana\b",
        replacement: "$1 is tapped for mana",
        why: "CR 106.12, 106.12a: only a player taps a permanent for mana (activating a mana \
              ability with {T} in its cost), so \"a player taps a land for mana\" and \"a \
              land is tapped for mana\" are the same event.",
    },
    Equivalence {
        pattern: r"\b(?:has|have) cast ([^.,;]*?) this turn\b",
        replacement: "cast $1 this turn",
        why: "Wording only (tense): \"if an opponent cast a blue spell this turn\" and \"if \
              an opponent has cast a blue spell this turn\" ask the same thing.",
    },
    Equivalence {
        pattern: r"\b(draws?) an additional card\b",
        replacement: "$1 a card",
        why: "Wording only (synonym): a triggered draw is in addition to the turn's draw (CR \
              504.1) whether or not it says so.",
    },
    Equivalence {
        pattern: r"(^|\. )([^.]+?) can't block (~|it)(\.|$)",
        replacement: "$1~ can't be blocked by $2$4",
        why: "Wording only (voice): \"creatures with power less than ~'s power can't block \
              it\" and \"~ can't be blocked by creatures with power less than its power\" \
              state one blocking restriction (CR 509.1b).",
    },
    Equivalence {
        pattern: r"\bthe exiled (card|creature|permanent)s\b",
        replacement: "the exiled $1",
        why: "Wording only (number).",
    },
    Equivalence {
        pattern: r"\bremove any number of (\S+) counters\b",
        replacement: "remove x $1 counters",
        why: "CR 107.3: a cost of \"any number of\" counters is paid with a number its \
              controller chooses, which is what X in a cost is.",
    },
    Equivalence {
        pattern: r"\b(a|an|another) ([a-z]+) and/or ([a-z]+)\b",
        replacement: "$1 $2 or $3",
        why: "Wording only (synonym): one object that's \"a Villain and/or artifact\" is one \
              that's a Villain or an artifact (or both).",
    },
    Equivalence {
        pattern: r"\band/or\b",
        replacement: "and",
        why: "Wording only (synonym): in a list of kinds, \"artifacts and/or enchantments\" \
              and \"artifacts and enchantments\" both mean the objects that are either.",
    },
    Equivalence {
        pattern: r"\b(they|you|we)'re\b",
        replacement: "$1 are",
        why: "Wording only (contraction).",
    },
    Equivalence {
        pattern: r"(^|[^~\w])(it|that|there|what|he|she)'s\b",
        replacement: "$1$2 is",
        why: "Wording only (contraction).",
    },
    Equivalence {
        pattern: r"\bif (it|its|thatit|thatit's|that-object|~it|~it's|~|~'s|the sacrificed (?:creature|permanent|artifact)(?:'s)?|\{alt:the sacrificed [^}]*\})((?: power| toughness| mana value)?) was\b",
        replacement: "if $1$2 is",
        why: "CR 608.2h, 400.7: a condition about an object checked after it left its zone \
              (\"Destroy target creature. If it was attacking, ...\", \"When ~ dies, if it \
              was a Human\") is judged by the object's last known information, which is what \
              the past tense describes; the ability language has one condition for both, and \
              the engine evaluates a moved object by its last known information.",
    },
    Equivalence {
        pattern: r"\b(spells?) in your (hand|graveyard) ((?:with|that shares?) [^.,]+?) without paying\b",
        replacement: "$1 $3 in your $2 without paying",
        why: "Wording only (word order): \"cast a spell in your hand with mana value 4 or \
              less\" and \"... a spell with mana value 4 or less in your hand\".",
    },
    Equivalence {
        pattern: r"\b(adds?) an additional\b",
        replacement: "$1",
        why: "Wording only (synonym): \"whenever a Forest is tapped for mana, add an \
              additional {G}\" adds {G}; \"additional\" says only that it's in addition to \
              the land's own mana (a triggered mana ability, CR 605.1b).",
    },
    Equivalence {
        pattern: r"\bx life,? where x is the life lost this way\b",
        replacement: "that many life",
        why: "Wording only (synonym): \"life equal to the life lost this way\" is the amount \
              of life the previous instruction made players lose, \"that many life\".",
    },
    Equivalence {
        pattern: r"\{x\} (less|more) to (cast|activate),? where x is the number of ([^.]+)",
        replacement: "{1} $1 to $2 for each $3",
        why: "Wording only (number): a cost reduced or increased by {X}, where X is a number \
              of objects, changes by {1} for each of them.",
    },
    Equivalence {
        pattern: r"\bthe number of (white|blue|black|red|green) mana symbols in the mana costs of permanents you control\b",
        replacement: "your devotion to $1",
        why: "CR 700.5: devotion to a color is the number of mana symbols of that color \
              among the mana costs of permanents that player controls.",
    },
    Equivalence {
        pattern: r"\banother\b",
        replacement: "other",
        why: "Wording only (number): \"another creature\" and \"other creatures\" both \
              exclude the object itself; the article and grammatical number are ignored \
              elsewhere.",
    },
    Equivalence {
        pattern: r"\byour (commanders?)\b",
        replacement: "$1 you own",
        why: "CR 903.3; Myth Unbound ruling (2018-12-07): a player's commander is a card of \
              their deck, an attribute of the card that stays whoever controls it (\"If \
              another player is somehow able to cast your commander, Myth Unbound's first \
              ability applies to that player's spell\"), so \"your commander\" is a \
              commander you own.",
    },
    Equivalence {
        pattern: r"\bthey\b",
        replacement: "them",
        why: "Wording only (case): \"they\" and \"them\" refer to the same objects.",
    },
    Equivalence {
        pattern: r"(^|[^\w~])(~|~it) (enters|enter|escapes|escape)( tapped)? with ([^.,;:{}|]*?\bcounters?) on it\b",
        replacement: "$1$2 $3$4 with $5 on ~it",
        why: "Wording only (anaphora): what an object enters or escapes with is on that object \
              (\"~ enters with a +1/+1 counter on it\", \"on him\").",
    },
    Equivalence {
        pattern: r"(^|[^\w~])(~|~it) (has|have) ([^.,;:{}|]*?\bcounters?) on it\b",
        replacement: "$1$2 $3 $4 on ~it",
        why: "Wording only (anaphora): the counters an object has are on that object (\"as long \
              as ~ has a +1/+1 counter on it\", \"on him\").",
    },
    Equivalence {
        pattern: r"\b(is|was|are|were) an (artifact|enchantment) and a creature\b",
        replacement: "$1 an $2 creature",
        why: "Wording only (grammar): what is an artifact and a creature is an artifact \
              creature.",
    },
    Equivalence {
        pattern: r"\b(artifact|enchantment|land) (creatures?)\b",
        replacement: "$1-$2",
        why: "Wording only: one word for \"artifact creatures\", which the comparison would \
              otherwise take for \"artifacts and creatures\" (it ignores \"and\" and \
              grammatical number).",
    },
    Equivalence {
        // (Also in the wordings the rendering offers, `{alt:a spell|a spell from ...}`, from
        // the last to the first.)
        pattern: r"\b(may (?:\{alt:(?:(?:[^{}]|\{[^{}]*\})*\|)?)?(?:play|cast) (?:\{alt:(?:(?:[^{}]|\{[^{}]*\})*\|)?(?:\{alt:)?)?)an? ",
        replacement: "${1}one ",
        why: "Wording only (article): \"you may cast a creature spell from your graveyard this \
              turn\" is one of them, \"you may cast creature spells ...\" any number (CR \
              601.3), and the comparison otherwise lets an article be left out and ignores \
              grammatical number.",
    },
    Equivalence {
        pattern: r"\bin addition to (?:his|her) other\b",
        replacement: "in addition to its other",
        why: "Wording only (anaphora): the types an object has besides those an effect adds \
              are its own, whatever the object is called.",
    },
    Equivalence {
        pattern: r"\b(if (?:that permanent|thatit) (?:was|is) an? \w+ planeswalker, )her controller\b",
        replacement: "${1}its controller",
        why: "Wording only (anaphora): Liliana's Defeat calls another permanent \"her\" once \
              it has said which character that is (a planeswalker type names one, CR 205.3j).",
    },
    Equivalence {
        pattern: r"\b(he|she|him|her)\b",
        replacement: "~self",
        why: "Wording only (anaphora): Oracle text of named characters refers to the \
              permanent by a gendered pronoun where other cards say \"it\". On every other \
              card legal in some format that does so (checked Dec 24, 2026) the pronoun \
              refers to the card itself, as \"him\" right after naming another creature \
              shows (\"~ becomes a copy of target creature. Prevent all damage that would be \
              dealt to him\"): `~self`, which the rendering must call `~` or `~it`, not \"it\" \
              (`token_eq`). \"Her\" is also the possessive (\"her power\"), whose \"'s\" isn't \
              compared.",
    },
    Equivalence {
        pattern: r"\bhis\b",
        replacement: "~self's",
        why: "Wording only (anaphora): see \"he\".",
    },
    Equivalence {
        pattern: r"\bthem\b",
        replacement: "it",
        why: "Wording only (number): grammatical number is ignored.",
    },
    Equivalence {
        pattern: r"\btheir\b",
        replacement: "its",
        why: "Wording only (number): \"their\" and \"its\" (grammatical number is ignored, \
              see singularization).",
    },
    Equivalence {
        pattern: r"\bwhen you spend this mana to\b",
        replacement: "when that mana is spent to",
        why: "CR 106.4, 106.6: mana an ability adds goes to the pool of the player its \
              effect names, here \"you\", and only that player spends it, so \"when you \
              spend this mana\" is when that mana is spent (a delayed trigger on the mana \
              being spent, 106.6).",
    },
    Equivalence {
        pattern: r"\bthe base power and toughness of ([^.,]+?) become (\d+/\d+)",
        replacement: "$1 has base power and toughness $2",
        why: "CR 613.4b, 611.2a: \"the base power and toughness of each creature ... become \
              0/2\" and \"each creature ... has base power and toughness 0/2\" set the same \
              characteristics in layer 7b; either way, an effect of a resolving ability with \
              no duration stated lasts until the end of the game.",
    },
];

/// The sentence-level rewrites `sentence_rewrites` applies to both sides (word order and
/// the forms of a number), listed with the [`EQUIVALENCES`] in the report.
pub const SENTENCE_FORMS: &[(&str, &str)] = &[
    (
        "\"Until end of turn, X.\" / \"As long as C, X.\" / \"At the beginning of the next end step, X.\" -> \"X until end of turn.\" ...",
        "Wording only (word order): a leading duration, condition or delayed time applies to the whole sentence wherever it's written.",
    ),
    (
        "\"Choose a creature type. [Instruction] ... the chosen type.\" -> \"[Instruction] ... the creature type of your choice.\" (also colors, card types, basic land types; when the next instruction uses the choice and nothing later does)",
        "CR 608.2c: the same choice, made as the instruction that uses it is followed.",
    ),
    (
        "\"If C, you may put/cast Y. Otherwise, X.\" and \"You may put/cast Y if C. Otherwise, X.\" -> \"If C, you may put/cast Y. If you don't, X.\"",
        "Treasure Chest ruling (2021-07-23): \"The ‘otherwise’ in the last ability refers to whether or not you put it onto the battlefield, not whether or not it's an artifact card. You may put it into your hand even if it's an artifact card.\"; Fecund Greenshell (2024-07-26) and Aid from the Cowl (2017-02-09) rule the same of their \"Otherwise\": after an optional instruction it also covers not doing it (so for Bre of Clan Stoutarm too).",
    ),
    (
        "\"If C, Y. Otherwise, X.\" and \"Y if C. Otherwise, X.\" -> \"X. If C, Y instead.\" (not after \"If you do\", whose \"Otherwise\" is \"If you don't\")",
        "Wording only (grammar): both state the same choice between two instructions.",
    ),
    (
        "\"X if C.\" -> \"If C, X.\" (not \"if able\", \"only if\", \"unless\")",
        "Wording only (word order): a trailing condition is the same condition.",
    ),
    (
        "\"You may pay P. If you don't, X.\" -> \"X unless you pay P.\"",
        "CR 118.12a: \"[Do something] unless [a player does something else]\" means the same thing as \"[A player may do something else]. If [that player doesn't], [do something].\"",
    ),
    (
        "\"N damage equal to V\", \"N life for each F\", \"+1/+1 for each F\", \"a card for each F\", ... -> \"X ..., where X is V\"",
        "Wording only (number): both describe the same number (CR 107.3: X defined by the text).",
    ),
    (
        "\"+2/+2 for each F\", \"2 damage to P for each F\", \"two cards for each F\" -> \"X ..., where X is 2 times the number of F\"",
        "Wording only (number): the same number, as above.",
    ),
    (
        "\"When C, at end of combat, X.\" -> \"When C, X at end of combat.\" (a single instruction ending the ability)",
        "Wording only (word order): a delayed trigger's time applies to the instruction wherever it's written (CR 603.7).",
    ),
    (
        "\"Choose target T. [Instruction] it ...\" -> \"[Instruction] target T ...\" (an instruction acting on it, not a condition)",
        "CR 601.2c, 602.2b: the target is chosen as the spell or ability is put on the stack either way.",
    ),
    (
        "\"up to X target T ..., where X is V\" -> \"up to V target T ...\"",
        "CR 601.2c: when the text defines the number of targets, that number is determined as the spell is cast, from the text's value or from an X standing for it alike.",
    ),
    (
        "\"with mana value X or less ..., where X is V\" -> \"with mana value less than or equal to V ...\"",
        "Wording only (number): the same comparison, with the number X stands for named in place (CR 107.3).",
    ),
];

/// Words dropped from both sides before comparing.
pub const IGNORED_WORDS: &[(&str, &str)] = &[
    (
        "and",
        "Joins clauses and list items; instructions are followed in order (CR 608.2c) \
         whether they're joined by \"and\", \"then\", or a period. A list of alternatives \
         still says \"or\". (Dropping it also makes \"all artifacts and creatures\" and \
         \"all artifact creatures\" compare alike, a known limit of this comparison; the \
         union is checked in play, see the tests of the roundtrip items.)",
    ),
    (
        "then",
        "Wording only (sequencing): instructions are followed in the order written whether or not \"then\" says so (CR 608.2c).",
    ),
];

/// Quantifier words that may be left out, but never stand for one another: "each X",
/// "all Xs" and a bare plural ("creatures you control get +1/+1") all mean every object
/// that matches; "a"/"an" vs none is grammatical number ("put a +1/+1 counter on each
/// creature" / "creatures with +1/+1 counters on them"). Normalized to `each` and `a`.
/// A side may leave one out where the other has a word that isn't a quantifier, but "a"
/// and "each" in the same place mismatch: "sacrifice a creature" isn't "sacrifice all
/// creatures", nor "if an opponent has ..." "if each opponent has ...".
pub const OPTIONAL_QUANTIFIERS: &[(&str, &str)] = &[
    (
        "each",
        "Universal quantification: \"each\", \"all\", or a bare plural.",
    ),
    (
        "a",
        "Indefinite article \"a\"/\"an\", or none with a plural.",
    ),
];

fn is_quantifier(t: &str) -> bool {
    t == "a" || t == "each"
}

/// Self-reference shorthand used on cards (CR 201.5a).
const SELF_REFS: &[&str] = &[
    "creature",
    "artifact",
    "enchantment",
    "land",
    "permanent",
    "spell",
    "card",
    "aura",
    "equipment",
    "vehicle",
    "token",
    "planeswalker",
    "saga",
    "battle",
    "class",
    "case",
    "room",
    "fortification",
    "spacecraft",
    "siege",
    "mount",
    "object",
    "scheme",
    "plane",
    "phenomenon",
    "conspiracy",
    "attraction",
    "contraption",
];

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
    out
}

/// Replaces the card's names and "this [object]" with `~`.
pub fn self_refs(text: &str, names: &[String]) -> String {
    let mut s = text.to_string();
    let mut names: Vec<&String> = names.iter().filter(|n| !n.is_empty()).collect();
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    for n in names {
        s = s.replace(n.as_str(), "~");
    }
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    match RE.get_or_init(|| Regex::new(&format!(r"(?i)\bthis ({})\b", SELF_REFS.join("|"))).ok()) {
        Some(re) => re.replace_all(&s, "~").to_string(),
        None => s,
    }
}

/// The names a card's text may use for itself.
pub fn self_names(def: &CardDef, face: usize) -> Vec<String> {
    let mut v = vec![def.name.to_string()];
    let fname = def.faces[face].chars.name.to_string();
    v.push(fname.clone());
    let legendary = def.faces[face]
        .chars
        .supertypes
        .contains(crate::types::Supertype::Legendary);
    if legendary {
        for n in [&fname] {
            if let Some((short, _)) = n.split_once(',') {
                v.push(short.to_string());
            }
            if let Some((short, _)) = n.split_once(" of ") {
                v.push(short.to_string());
            }
            if let Some((short, _)) = n.split_once(" the ") {
                v.push(short.to_string());
            }
            let words: Vec<&str> = n.split(' ').collect();
            if words.len() > 1 && words[0].len() >= 3 && words[0] != "The" {
                v.push(words[0].to_string());
            }
            // "Captain Kirk" (Captain James T. Kirk).
            v.extend(crate::oracle::self_refs::title_and_surname(n));
        }
    }
    v
}

fn number_words() -> &'static [(&'static str, &'static str)] {
    &[
        ("zero", "0"),
        ("one", "1"),
        ("two", "2"),
        ("three", "3"),
        ("four", "4"),
        ("five", "5"),
        ("six", "6"),
        ("seven", "7"),
        ("eight", "8"),
        ("nine", "9"),
        ("ten", "10"),
        ("eleven", "11"),
        ("twelve", "12"),
        ("thirteen", "13"),
        ("fourteen", "14"),
        ("fifteen", "15"),
        ("sixteen", "16"),
        ("seventeen", "17"),
        ("eighteen", "18"),
        ("nineteen", "19"),
        ("twenty", "20"),
        ("thirty", "30"),
        ("forty", "40"),
        ("fifty", "50"),
        ("ninety-nine", "99"),
        ("hundred", "100"),
        ("once", "1 time"),
        ("twice", "2 times"),
    ]
}

/// Singular form of a token (grammatical number is ignored).
fn singular(w: &str) -> String {
    if w.len() <= 3 || w.starts_with('{') || w.contains('/') {
        return match w {
            "has" => "have".into(),
            "is" | "are" => "is".into(),
            "was" | "were" => "was".into(),
            "its" => "it".into(),
            "does" => "do".into(),
            other => other.to_string(),
        };
    }
    match w {
        "does" => return "do".into(),
        "doesn't" | "don't" => return "don't".into(),
        "isn't" | "aren't" => return "isn't".into(),
        "wasn't" | "weren't" => return "wasn't".into(),
        // "When ~ die", of a card naming two characters.
        "dies" => return "die".into(),
        _ => {}
    }
    // "Zombies", "Faeries", "Pixies": nouns ending in "ie".
    if [
        "zombies", "faeries", "pixies", "cookies", "rookies", "zombie's",
    ]
    .contains(&w)
    {
        return w.trim_end_matches('s').trim_end_matches('\'').to_string();
    }
    if let Some(stem) = w.strip_suffix("ies") {
        return format!("{stem}y");
    }
    if let Some(stem) = w.strip_suffix("ves") {
        if ["el", "dwar", "wol", "werewol", "sel", "hal"]
            .iter()
            .any(|s| stem.ends_with(s))
        {
            return format!("{stem}f");
        }
    }
    for suf in ["ches", "shes", "sses", "xes"] {
        if w.ends_with(suf) {
            return w[..w.len() - 2].to_string();
        }
    }
    if w.ends_with("ss") || w.ends_with("us") || w.ends_with("is") {
        return w.to_string();
    }
    if let Some(stem) = w.strip_suffix('s') {
        return stem.to_string();
    }
    w.to_string()
}

/// A plural noun for objects or players that no clause starts with as its verb.
fn is_plural_object_noun(w: &str) -> bool {
    matches!(
        w,
        "creatures"
            | "planeswalkers"
            | "artifacts"
            | "enchantments"
            | "lands"
            | "permanents"
            | "cards"
            | "spells"
            | "tokens"
            | "battles"
            | "instants"
            | "sorceries"
            | "players"
            | "opponents"
    )
}

/// Normalizes one unit (an ability line or keyword) into comparable tokens.
pub fn normalize_unit(text: &str) -> Vec<String> {
    let mut s = text
        .replace(['\u{2212}', '\u{2013}'], "-")
        .replace('\u{2019}', "'")
        .replace(['\u{201C}', '\u{201D}'], "\"")
        .to_lowercase();
    s = sentence_rewrites(&s);
    // (With one space before a mode or a line, as before any other sentence: the patterns
    // see where it begins.)
    s = s.replace('•', " ");
    s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    for (e, re) in EQUIVALENCES.iter().zip(equivalence_regexes()) {
        let Some(re) = re else {
            continue;
        };
        // Until nothing changes (a few rounds): "each player draws two cards, then
        // discards three cards, then loses 4 life" names the subject once per clause.
        for _ in 0..6 {
            let n = re
                .replace_all(&s, |c: &regex::Captures| {
                    // The shared-subject rewrites ("... and [verb]s"): a plural noun after
                    // "and" lists objects, it isn't a clause ("sacrifices a creature with
                    // the greatest mana value among creatures and planeswalkers they
                    // control").
                    if e.replacement.ends_with(" $6")
                        && c.get(6).is_some_and(|w| is_plural_object_noun(w.as_str()))
                    {
                        return c[0].to_string();
                    }
                    let mut out = String::new();
                    c.expand(e.replacement, &mut out);
                    out
                })
                .to_string();
            if n == s {
                break;
            }
            s = n;
        }
    }
    // Tokenize: keep {..} symbols, +1/+1, ~, words with apostrophes and hyphens.
    let mut tokens = Vec::new();
    let mut cur = String::new();
    // Braces nest: "{alt:they pay {2}|that player pays {2}}" is one token.
    let mut depth = 0usize;
    for ch in s.chars() {
        if depth > 0 {
            cur.push(ch);
            match ch {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        tokens.push(std::mem::take(&mut cur));
                    }
                }
                _ => {}
            }
            continue;
        }
        match ch {
            '{' => {
                if !cur.is_empty() {
                    tokens.push(std::mem::take(&mut cur));
                }
                cur.push(ch);
                depth = 1;
            }
            c if c.is_alphanumeric() || matches!(c, '\'' | '+' | '-' | '/' | '~' | '*') => {
                cur.push(c)
            }
            // A quotation mark: a quoted ability's "enchanted creature" is another
            // object's (see [`attached_anaphora`]).
            '"' => {
                if !cur.is_empty() {
                    tokens.push(std::mem::take(&mut cur));
                }
                tokens.push(QUOTE.into());
            }
            _ => {
                if !cur.is_empty() {
                    tokens.push(std::mem::take(&mut cur));
                }
            }
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    let mut out = Vec::new();
    for t in tokens {
        if t == QUOTE {
            out.push(t);
            continue;
        }
        let t = t.trim_matches('\'').to_string();
        let t = t
            .strip_suffix("'s")
            .or_else(|| t.strip_suffix("s'"))
            .map(|x| x.to_string())
            .unwrap_or(t);
        let t = t.trim_end_matches('-').to_string();
        if t.is_empty() || t == "-" {
            continue;
        }
        let t = match number_words().iter().find(|(w, _)| *w == t) {
            Some((_, d)) => d.to_string(),
            None => t,
        };
        // A brace token ({T}, {alt:...}) is one token, spaces included.
        let parts: Vec<&str> = if t.starts_with('{') {
            vec![t.as_str()]
        } else {
            t.split(' ').collect()
        };
        for part in parts {
            let p = if part == "an" {
                "a".to_string()
            } else if part == "all" {
                "each".to_string()
            } else {
                singular(part)
            };
            if IGNORED_WORDS.iter().any(|(w, _)| *w == p) {
                continue;
            }
            out.push(p);
        }
    }
    attached_anaphora(expand_symbol_counts(out))
}

/// "Pay eight {E}" is "pay {E}{E}{E}{E}{E}{E}{E}{E}": a count of energy or ticket symbols
/// spelled as a number (CR 107.14, 107.17).
fn expand_symbol_counts(tokens: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if let (Ok(n), Some(next)) = (tokens[i].parse::<usize>(), tokens.get(i + 1)) {
            if (next == "{e}" || next == "{tk}") && (1..=20).contains(&n) {
                for _ in 0..n {
                    out.push(next.clone());
                }
                i += 2;
                continue;
            }
        }
        out.push(tokens[i].clone());
        i += 1;
    }
    out
}

/// A quotation mark among the tokens, for [`attached_anaphora`] only.
const QUOTE: &str = "\"";

/// After the first "enchanted creature" (or "equipped creature", ...) in a unit, later
/// ones may be "it": both refer to the object the source is attached to (anaphora). Not "an
/// equipped creature", which is any of them, and not across a quotation mark: in "As long as
/// enchanted permanent is an Equipment, it has \"Equipped creature has flying.\"" the quoted
/// ability's equipped creature is the Equipment's.
fn attached_anaphora(tokens: Vec<String>) -> Vec<String> {
    let heads = ["creature", "permanent", "land", "artifact", "planeswalker"];
    let any = ["a", "another", "each", "other", "target"];
    let mut out: Vec<String> = Vec::new();
    let mut seen: Option<String> = None;
    let mut i = 0;
    while i < tokens.len() {
        let t = &tokens[i];
        if t == QUOTE {
            seen = None;
            i += 1;
            continue;
        }
        let is_attached = (t == "enchanted" || t == "equipped" || t == "fortified")
            && tokens
                .get(i + 1)
                .is_some_and(|n| heads.contains(&n.as_str()))
            && !out.last().is_some_and(|b| any.contains(&b.as_str()));
        if is_attached {
            if seen.as_ref() == Some(t) {
                out.push("it".into());
            } else {
                out.push(t.clone());
                out.push(tokens[i + 1].clone());
                seen = Some(t.clone());
            }
            i += 2;
            continue;
        }
        out.push(t.clone());
        i += 1;
    }
    out
}

/// The compiled patterns of [`EQUIVALENCES`], in order (`None` for one that doesn't
/// compile, which the tests check never happens).
pub fn equivalence_regexes() -> &'static [Option<Regex>] {
    static CACHE: OnceLock<Vec<Option<Regex>>> = OnceLock::new();
    CACHE.get_or_init(|| {
        EQUIVALENCES
            .iter()
            .map(|e| Regex::new(e.pattern).ok())
            .collect()
    })
}

/// "Choose up to two. Return those cards from your graveyard to your hand.\n• Target
/// artifact card.\n• Target creature card." (Call Damage Control) is "Choose up to two —\n•
/// Return target artifact card from your graveyard to your hand.\n• Return target creature
/// card ...": Wording only (CR 700.2): modes that are only target descriptions for one
/// instruction stated once before them; each chosen mode is that instruction about its own
/// target, "those cards" being the chosen modes' targets.
fn target_description_modes(s: &str) -> Option<String> {
    let mut lines = s.lines();
    let head = lines.next()?;
    let bullets: Vec<&str> = lines.collect();
    if bullets.len() < 2 {
        return None;
    }
    let (header, instruction) = head.split_once(". ")?;
    if !header.starts_with("choose ") || instruction.contains(". ") {
        return None;
    }
    let (before, after) = ["those cards", "them"].iter().find_map(|p| {
        instruction.match_indices(p).find_map(|(i, _)| {
            let b = &instruction[..i];
            let a = &instruction[i + p.len()..];
            let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
            (edge(b.chars().next_back()) && edge(a.chars().next())).then_some((b, a))
        })
    })?;
    let mut out = format!("{header} —");
    for b in bullets {
        let t = b.strip_prefix("• target ")?.strip_suffix('.')?;
        if t.contains(['.', ',']) {
            return None;
        }
        out.push_str(&format!("\n• {before}target {t}{after}"));
    }
    Some(out)
}

/// Sentence-level rewrites (word order): a leading "Until end of turn, ..." or "As long
/// as ..., ..." clause moves to the end of its sentence; "X ..., where X is V" and
/// "equal to V" forms are made uniform; modes that are only target descriptions become
/// modes stating the instruction (`target_description_modes`).
fn sentence_rewrites(s: &str) -> String {
    if let Some(r) = target_description_modes(s) {
        return sentence_rewrites(&r);
    }
    static LEAD: OnceLock<Option<Regex>> = OnceLock::new();
    let lead = LEAD.get_or_init(|| {
        // A rendering's `{alt:...}` / `{opt:...}` (braces nest three deep) is one piece of
        // the sentence, periods inside it included.
        let brace = r"\{(?:[^{}]|\{(?:[^{}]|\{[^{}]*\})*\})*\}";
        Regex::new(&format!(r#"(^|[.:—•] |\n|")(until end of turn|until your next turn|this turn|as long as [^,]+|for as long as [^,]+|at the beginning of the next end step|until the end of your next turn|until your next end step|during your turn|during turns other than yours|during each of your turns|at the beginning of the next turn's upkeep|at the beginning of the next upkeep|at the beginning of the next cleanup step|at the beginning of your next upkeep|at end of combat), ((?:[^."{{]|"[^"]*"|{brace})*?"[^"]*\.""?|(?:[^."{{]|"[^"]*"|{brace})+?\.)"#))
            .ok()
    });
    let mut s = s.to_string();
    // "Choose a creature type. Untap all creatures of the chosen type." / "Untap all
    // creatures of the creature type of your choice.": the same choice, made as the
    // instruction that uses it is followed (CR 608.2c), when nothing later uses it.
    static CHOSEN: OnceLock<Option<Regex>> = OnceLock::new();
    if let Some(re) = CHOSEN.get_or_init(|| {
        Regex::new(r"(^|[.:—•] |\n|, )choose an? (color|card type|creature type|basic land type)(?:\.|,) (?:then )?([^.\n]*?)(?:\bthe chosen (?:type|color|card type|creature type|basic land type)\b|\bthat (?:type|color)\b|\{alt:the chosen (?:type|color)\|that (?:type|color)\})").ok()
    }) {
        let mut out = String::new();
        let mut last = 0;
        for c in re.captures_iter(&s) {
            let m = c.get(0).map_or(0..0, |m| m.range());
            let later = &s[m.end..];
            let next_line = later.find('\n').map_or(later, |i| &later[..i]);
            // Only when the choice is used by the very next instruction: anything done in
            // between (revealing a hand, drawing) could inform the choice, so moving the
            // choice past it would hide a misordered compilation (Persecute: the color
            // is chosen before the hand is revealed).
            let between = &c[3];
            if next_line.contains("chosen")
                || next_line.contains("that type")
                || between.contains(" and ")
                || between.contains(" then ")
            {
                continue;
            }
            out.push_str(&s[last..m.start]);
            out.push_str(&format!("{}{}the {} of your choice", &c[1], &c[3], &c[2]));
            last = m.end;
        }
        out.push_str(&s[last..]);
        s = out;
    }
    // "You may pay {3}{B}. If you don't, return it ..." and "Return it ... unless you pay
    // {3}{B}" are the same choice (CR 118.12, 118.12a); "Pay {4}{R}. If you don't, ..."
    // too: the payment is a cost, which the player may choose not to pay (CR 118.12).
    static MAY_PAY: OnceLock<Option<Regex>> = OnceLock::new();
    if let Some(re) = MAY_PAY.get_or_init(|| {
        Regex::new(r"(^|[.:—•] |\n|, )(?:then )?(?:you may )?pay ([^.]+)\. if you don't, ([^.]+)\.")
            .ok()
    }) {
        s = re.replace_all(&s, "${1}$3 unless you pay $2.").to_string();
    }
    // "If C, you may put Y. Otherwise, X.": X happens if C doesn't hold or Y isn't done
    // (Fecund Greenshell, Treasure Chest and Aid from the Cowl rulings), as with "If you
    // don't, X." after it.
    static MAY_OTHERWISE: OnceLock<[Option<Regex>; 2]> = OnceLock::new();
    let [leading, trailing_may] = MAY_OTHERWISE.get_or_init(|| {
        [
            Regex::new(r"(^|[.:—•] |\n)if ([^,.]+), you may ((?:put|cast) [^.]+)\. otherwise, ([^.]+)\.")
                .ok(),
            Regex::new(
                r"(^|[.:—•] |\n|, )you may ((?:put|cast) [^.,:]+?) if ([^,.]+)\. otherwise, ([^.]+)\.",
            )
            .ok(),
        ]
    });
    if let Some(re) = leading {
        s = re
            .replace_all(&s, "${1}if $2, you may $3. if you don't, $4.")
            .to_string();
    }
    if let Some(re) = trailing_may {
        s = re
            .replace_all(&s, "${1}if $3, you may $2. if you don't, $4.")
            .to_string();
    }
    // "If C, Y. Otherwise, X." and "X. If C, Y instead." state the same choice.
    static OTHERWISE: OnceLock<[Option<Regex>; 2]> = OnceLock::new();
    let [instead, otherwise] = OTHERWISE.get_or_init(|| {
        [
            Regex::new(r"(^|[.:—•] |\n)(if|the next time) ([^,.]+), instead ([^.]+)\.").ok(),
            Regex::new(r"(^|[.:—•] |\n)if ([^,.]+), ([^.]+)\. otherwise, ([^.]+)\.").ok(),
        ]
    });
    if let Some(instead) = instead {
        s = instead
            .replace_all(&s, "${1}${2} $3, $4 instead.")
            .to_string();
    }
    if let Some(otherwise) = otherwise {
        s = otherwise
            .replace_all(&s, |c: &regex::Captures| {
                // "If you do, Y. Otherwise, X.": "otherwise" is "if you don't", which the
                // rendering may say either way (the instruction it's about comes before).
                if matches!(&c[2], "you do" | "they do" | "that player does") {
                    return c[0].to_string();
                }
                format!("{}{}. if {}, {} instead.", &c[1], &c[4], &c[2], &c[3])
            })
            .to_string();
    }
    // "Draw a card if C. Otherwise, X." (the condition after its instruction): the same.
    static TRAILING_OTHERWISE: OnceLock<Option<Regex>> = OnceLock::new();
    if let Some(re) = TRAILING_OTHERWISE.get_or_init(|| {
        Regex::new(r"(^|[.:—•] |\n|, )([^.,:]+?) if ([^,.]+)\. otherwise, ([^.]+)\.").ok()
    }) {
        s = re
            .replace_all(&s, |c: &regex::Captures| {
                let (body, cond) = (&c[2], &c[3]);
                if body.starts_with("if ")
                    || body.ends_with(" only")
                    || cond == "able"
                    || body.contains(" unless ")
                {
                    return c[0].to_string();
                }
                format!("{}{}. if {cond}, {body} instead.", &c[1], &c[4])
            })
            .to_string();
    }
    // "X if C." and "If C, X." state the same condition (a trailing "if able" or "only
    // if" is something else). A rendering's alternatives may be in either part.
    static TRAILING_IF: OnceLock<Option<Regex>> = OnceLock::new();
    let trailing = TRAILING_IF.get_or_init(|| {
        Regex::new(
            r"(^|[.:—•] |\n)((?:[^.:—•\n{}]|\{(?:[^{}]|\{[^{}]*\})*\})+?) if ((?:[^.,:\n{}]|\{(?:[^{}]|\{[^{}]*\})*\})+)\.",
        )
        .ok()
    });
    let Some(trailing) = trailing else {
        return s;
    };
    // Two rounds: a match takes the period the next sentence's match starts after ("Put a
    // +1/+1 counter on it if it's a creature. Put a loyalty counter on it if it's a
    // planeswalker.").
    for _ in 0..2 {
        s = trailing
            .replace_all(&s, |c: &regex::Captures| {
                let (lead, body, cond) = (&c[1], &c[2], &c[3]);
                let keep = body.starts_with("if ")
                    || body.ends_with(" only")
                    || body.ends_with(" as though")
                    || cond == "able"
                    || cond.starts_with("able ")
                    || body.contains(" unless ")
                    || body.contains("\"");
                // After a trigger condition, "When ~ enters, draw a card if C" is checked only
                // as the ability resolves; "When ~ enters, if C, draw a card" is an
                // intervening "if" clause (CR 603.4), checked when it triggers too: the two
                // aren't the same, so the sentence stays as it is.
                let trigger = body.starts_with("when ")
                    || body.starts_with("whenever ")
                    || body.starts_with("at the beginning ");
                if keep || trigger {
                    return c[0].to_string();
                }
                format!("{lead}if {cond}, {body}.")
            })
            .to_string();
    }
    s = leading_for_each(&s);
    for (re, rep) in where_x_rewrites() {
        s = re.replace_all(&s, *rep).to_string();
    }
    s = scaled_for_each(&s);
    s = compared_to_x(&s);
    // "Choose target creature. Put a +1/+1 counter on it." / "Put a +1/+1 counter on
    // target creature.": the target is chosen as the spell or ability is put on the stack
    // either way (CR 601.2c, 602.2b); the instruction that first uses it names it.
    static CHOOSE_TARGET: OnceLock<Option<Regex>> = OnceLock::new();
    if let Some(re) = CHOOSE_TARGET.get_or_init(|| {
        Regex::new(r"(^|[.:—•] |\n|, )choose ((?:up to \w+ |any number of )?(?:other )?target [^.,]+?)\. ((?:[a-z+/0-9{},-]+ ){1,8}?)(each of them|it|thatit|them|that creature|that permanent|that card|the chosen creature|the chosen card)\b").ok()
    }) {
        // Only an instruction that acts on it ("tap it", "put a +1/+1 counter on it"),
        // not a condition about something else ("if you control a creature with a
        // counter on it"), nor one whose "it" isn't, or may not be, the target
        // ([`names_the_target`]), nor the effect of a delayed trigger, whose target would be
        // chosen each time it triggers ([`in_a_delayed_effect`]). A target already referred to
        // ("the owners of those cards shuffle them ...") has been named.
        s = re
            .replace_all(&s, |c: &regex::Captures| {
                let lead = &c[3];
                if lead.starts_with("if ")
                    || lead.contains(" with ")
                    || lead.starts_with("as ")
                    || lead.contains("choose ")
                    || lead.split(' ').any(|w| matches!(w, "it" | "them" | "those"))
                    || in_a_delayed_effect(lead)
                    || !names_the_target(&c[2], lead, &c[4])
                {
                    return c[0].to_string();
                }
                format!("{}{}{}", &c[1], lead, &c[2])
            })
            .to_string();
    }
    // "Choose target creature. Reveal cards ... That creature gets +X/-X ...": the same,
    // with the target named where it's first used (as above); only "that [noun]", which
    // refers back to what was chosen, is taken for the target.
    static CHOOSE_THAT: OnceLock<Option<Regex>> = OnceLock::new();
    if let Some(re) = CHOOSE_THAT.get_or_init(|| {
        Regex::new(r"(^|[.:—•] |\n|, )choose ((?:up to (?:one|1) )?(?:another |other )?target [^.,]+?)\. ([^\n]*?)\bthat (spell or ability|creature|player|opponent|permanent|spell|card|artifact|land|planeswalker)\b").ok()
    }) {
        s = re
            .replace_all(&s, |c: &regex::Captures| {
                // The noun must be the target's ("target opponent ... that player").
                let head = c[2].split_whitespace().last().unwrap_or("").to_string();
                let noun = &c[4];
                let fits = c[2].contains(noun)
                    || (noun == "player" && (head == "opponent" || head == "player"));
                // Not into the effect of a delayed trigger ("Choose target creature.
                // Whenever you attack this turn, ~ deals damage to that creature"): a
                // target named there is chosen each time it triggers (CR 603.3d), not once
                // as the ability is activated. (In its trigger condition, "When target
                // creature dies this turn", it can only be the ability's.)
                let delayed = in_a_delayed_effect(&c[3]);
                if !fits || c[3].contains("choose ") || delayed {
                    return c[0].to_string();
                }
                format!("{}{}{}", &c[1], &c[3], &c[2])
            })
            .to_string();
    }
    // "Tap up to X target creatures, where X is V." / "up to V target creatures": the
    // number of targets X stands for, named in place (CR 107.3).
    static TARGETS_X: OnceLock<Option<Regex>> = OnceLock::new();
    if let Some(re) = TARGETS_X.get_or_init(|| {
        Regex::new(r"\b(up to |)x ((?:other )?target [^.]*?), where x is ([^.]+?)(\.|$)").ok()
    }) {
        // When the clause uses X again ("up to X target creatures you control get +X/+X
        // ..., where X is V"), the definition stays for the other X.
        s = re
            .replace_all(&s, |c: &regex::Captures| {
                if c[2]
                    .split(|ch: char| !ch.is_alphanumeric())
                    .any(|w| w == "x")
                {
                    return format!(
                        "{}{} {}, where x is {}{}",
                        &c[1], &c[3], &c[2], &c[3], &c[4]
                    );
                }
                format!("{}{} {}{}", &c[1], &c[3], &c[2], &c[4])
            })
            .to_string();
    }
    // "When ~ blocks, at end of combat, destroy it." / "..., destroy it at end of
    // combat.": a delayed trigger's time after a trigger condition, too.
    static DELAYED: OnceLock<Option<Regex>> = OnceLock::new();
    if let Some(re) = DELAYED.get_or_init(|| {
        Regex::new(r#"(, )(at the beginning of the next end step|at the beginning of the next turn's upkeep|at the beginning of the next upkeep|at the beginning of the next cleanup step|at the beginning of your next upkeep|at end of combat), ([^.]+)\.(\n|$)"#).ok()
    }) {
        // Only a single instruction ending the ability: in "..., at end of combat, exile
        // it, then return it" or "... exile it. Return it ..." the time applies to more.
        s = re
            .replace_all(&s, |c: &regex::Captures| {
                if c[3].contains(" then ")
                    || c[3].contains(", then")
                    || delays_a_choice_of_target(&c[2], &c[3])
                {
                    return c[0].to_string();
                }
                format!("{}{} {}.{}", &c[1], &c[3], &c[2], &c[4])
            })
            .to_string();
    }
    // "When ~ enters, until end of turn, whenever another creature dies, ...": a
    // duration after a trigger condition moves to the end of its sentence too.
    static MID_DURATION: OnceLock<Option<Regex>> = OnceLock::new();
    static MID_TRIGGER_DURATION: OnceLock<Option<Regex>> = OnceLock::new();
    if let Some(re) = MID_TRIGGER_DURATION.get_or_init(|| {
        Regex::new(r#"(, )(until end of turn|this turn), (whenever|when) ([^,."]+), "#).ok()
    }) {
        // A delayed trigger for the duration: "whenever another creature dies this turn".
        s = re.replace_all(&s, "$1$3 $4 $2, ").to_string();
    }
    if let Some(re) = MID_DURATION
        .get_or_init(|| Regex::new(r#"(, )(until end of turn|this turn), ([^."]+)\."#).ok())
    {
        s = re.replace_all(&s, "$1$3 $2.").to_string();
    }
    let Some(lead) = lead else {
        return s;
    };
    for _ in 0..3 {
        // The clause goes to the end of the sentence, before a "where X is" that defines
        // a number in it.
        let n = lead
            .replace_all(&s, |c: &regex::Captures| {
                let (start, clause) = (&c[1], &c[2]);
                if delays_a_choice_of_target(clause, &c[3]) {
                    return c[0].to_string();
                }
                // A sentence ending with a quoted ability ('has "X."'): the clause goes
                // after the quotation, which is part of the sentence ('has "X" as long as
                // ...'), unless the clause itself is quoted.
                if let Some(head) = c[3].strip_suffix(".\"") {
                    if start != "\"" {
                        return format!("{start}{head}.\" {clause}.");
                    }
                    return format!("{start}{head} {clause}.\"");
                }
                // The sentence ends with its last period, or with a quoted ability's.
                let body = c[3].strip_suffix('.').unwrap_or(&c[3]);
                let duration = clause == "until end of turn" || clause == "this turn";
                match body.split_once(", where x is ") {
                    Some((head, x)) if duration && !body.contains('"') => {
                        format!("{start}{head} {clause}, where x is {x}.")
                    }
                    _ => format!("{start}{body} {clause}."),
                }
            })
            .to_string();
        if n == s {
            break;
        }
        s = n;
    }
    s
}

/// Whether a time that comes before an instruction ("At the beginning of the next end step,
/// target land deals 3 damage to that creature.") makes a difference to when its target is
/// chosen: as the delayed trigger is put on the stack (CR 603.3d), not as the spell or
/// ability is that creates it ("Destroy target creature at the beginning of the next end
/// step.").
fn delays_a_choice_of_target(clause: &str, body: &str) -> bool {
    clause.starts_with("at ") && (body.starts_with("target ") || body.contains(" target "))
}

/// Whether what follows `before` is in the effect of a delayed trigger that begins there
/// ("Whenever you attack this turn, ~ deals damage to ..."), not in its trigger condition.
fn in_a_delayed_effect(before: &str) -> bool {
    ["when ", "whenever ", "at the beginning ", "at end of "]
        .iter()
        .filter_map(|w| {
            before
                .match_indices(w)
                .filter(|(i, _)| {
                    *i == 0 || before[..*i].ends_with(". ") || before[..*i].ends_with(", ")
                })
                .map(|(i, _)| i)
                .last()
        })
        .max()
        .is_some_and(|i| before[i..].contains(", "))
}

/// Whether `word` ("it", "that creature", "each of them") in an instruction beginning with
/// `lead` right after "Choose `target`." is that target, and nothing else it could be: the
/// noun and the number are the target's, and for a bare pronoun the instruction has no
/// earlier clause that acts on, or makes, something else ("Create a 1/1 white Soldier
/// creature token and put a +1/+1 counter on it": the token). "For each of them, ..." says how
/// often something is done, and what is done names the target.
fn names_the_target(target: &str, lead: &str, word: &str) -> bool {
    let several = target.starts_with("any number of ")
        || target.starts_with("up to ")
            && !["up to one ", "up to 1 "]
                .iter()
                .any(|n| target.starts_with(n));
    let player = target.ends_with(" player") || target.ends_with(" opponent");
    if let Some(noun) = word
        .strip_prefix("that ")
        .or_else(|| word.strip_prefix("the chosen "))
    {
        return !several && target.contains(noun);
    }
    let fits = match word {
        "each of them" => several && !lead.ends_with("for "),
        "them" => several || player,
        _ => !several && !player,
    };
    // (Words before a comma that are no clause of their own: a duration.)
    let clause = lead
        .strip_prefix("until end of turn, ")
        .or_else(|| lead.strip_prefix("until your next turn, "))
        .unwrap_or(lead);
    fits && ![" and ", ", ", " then "].iter().any(|w| clause.contains(w))
}

/// "For each card discarded this way, creatures you control get +1/+0 until end of turn."
/// -> "Creatures you control get +1/+0 until end of turn for each card discarded this
/// way.": one instruction scaled by a count, wherever the count is named (CR 608.2h: it's
/// counted once). Not an instruction that refers to each of the counted things ("for
/// each creature, its controller ..."), nor one with a choice to repeat ("... unless you
/// pay ...", performed once for each).
fn leading_for_each(s: &str) -> String {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    let Some(re) =
        R.get_or_init(|| Regex::new(r"(^|[.:—•] |\n|, )for each ([^,.]+), ([^.]+)\.").ok())
    else {
        return s.to_string();
    };
    re.replace_all(s, |c: &regex::Captures| {
        let (thing, clause) = (&c[2], &c[3]);
        // (Words of a rendering's alternatives count too: "{alt:that creature|it}".)
        let words: Vec<&str> = clause.split([' ', '|', '{', '}', ':']).collect();
        let refers = words.iter().any(|w| {
            matches!(
                *w,
                "it" | "its" | "it's" | "that" | "those" | "them" | "they" | "their" | "thatit"
            )
        });
        if refers
            || clause.contains(" unless ")
            || clause.contains(" for each ")
            || matches!(thing, "opponent" | "player")
        {
            return c[0].to_string();
        }
        format!("{}{clause} for each {thing}.", &c[1])
    })
    .to_string()
}

/// "Gets +2/+2 for each F", "deals 2 damage to you for each F", "draw two cards for each
/// F" -> "... X ..., where X is 2 times the number of F" (CR 107.3), as
/// [`where_x_rewrites`] does for one of each.
fn scaled_for_each(s: &str) -> String {
    static R: OnceLock<[Option<Regex>; 3]> = OnceLock::new();
    let [pt, damage, cards] = R.get_or_init(|| {
        [
            Regex::new(r"\b(gets?) ([+-])(\d+)/([+-])(\d+) ((?:until end of turn |this turn )?)for each ([^.]+?)(\.|$)").ok(),
            Regex::new(r"\b(deals?) (\d+) damage to ([^.]+?) for each ([^.]+?)(\.|$)").ok(),
            Regex::new(r"\b(draws?|mills?|discards?) (\d+) cards for each ([^.]+?)(\.|$)").ok(),
        ]
    });
    let mut s = s.to_string();
    if let Some(re) = pt {
        s = re
            .replace_all(&s, |c: &regex::Captures| {
                let (p, t) = (&c[3], &c[5]);
                // One number scales both (or one with the other 0): "+2/+2", "+2/+0".
                let n = match (p, t) {
                    (a, b) if a == b => a,
                    (a, "0") => a,
                    ("0", b) => b,
                    _ => return c[0].to_string(),
                };
                if n == "1" || n == "0" {
                    return c[0].to_string();
                }
                let x = |v: &str| if v == "0" { "0" } else { "x" };
                format!(
                    "{} {}{}/{}{} {}, where x is {n} times the number of {}{}",
                    &c[1],
                    &c[2],
                    x(p),
                    &c[4],
                    x(t),
                    c[6].trim_end(),
                    &c[7],
                    &c[8]
                )
            })
            .to_string();
    }
    if let Some(re) = damage {
        s = re
            .replace_all(&s, |c: &regex::Captures| {
                if &c[2] == "1" {
                    return c[0].to_string();
                }
                format!(
                    "{} x damage to {}, where x is {} times the number of {}{}",
                    &c[1], &c[3], &c[2], &c[4], &c[5]
                )
            })
            .to_string();
    }
    if let Some(re) = cards {
        s = re
            .replace_all(&s, |c: &regex::Captures| {
                if &c[2] == "1" {
                    return c[0].to_string();
                }
                format!(
                    "{} x cards, where x is {} times the number of {}{}",
                    &c[1], &c[2], &c[3], &c[4]
                )
            })
            .to_string();
    }
    s
}

/// "With mana value X or less ..., where X is V" -> "with mana value less than or equal to
/// V ...": the same comparison with the number named in place (CR 107.3).
fn compared_to_x(s: &str) -> String {
    static R: OnceLock<Option<(Regex, Regex)>> = OnceLock::new();
    let Some((re, word)) = R.get_or_init(|| {
        Some((
            Regex::new(r"\bx or (less|greater)\b([^.]*?), where x is ([^.]+?)(\.|$)").ok()?,
            Regex::new(r"\bx\b").ok()?,
        ))
    }) else {
        return s.to_string();
    };
    re.replace_all(s, |c: &regex::Captures| {
        // Only when that X is the only one the definition is for.
        if word.is_match(&c[2]) {
            return c[0].to_string();
        }
        format!("{} than or equal to {}{}{}", &c[1], &c[3], &c[2], &c[4])
    })
    .to_string()
}

/// Amounts stated as "equal to V" or "for each F" are rewritten to the "X ..., where X is
/// V" form (CR 107.3: X is defined by the text): both describe the same number.
fn where_x_rewrites() -> &'static [(Regex, &'static str)] {
    static R: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    R.get_or_init(|| {
        [
            (r"\b(cards?) revealed this way\b", "$1 from among them"),
            (r"\bdeals? damage equal to ([^.]+?) divided as you choose among ([^.]+?)(\.|$)", "deals x damage divided as you choose among $2, where x is $1$3"),
            (r"\bdeals? damage equal to ([^.]+?) to ([^.]+?)(\.|$)", "deals x damage to $2, where x is $1$3"),
            (r"\bdeals? damage to ([^.]+?) equal to ([^.]+?)(\.|$)", "deals x damage to $1, where x is $2$3"),
            (r"\b(gains?|loses?) life equal to ([^.]+?)(\.|$)", "$1 x life, where x is $2$3"),
            (r"\b(gains?|loses?) 1 life for each ([^.]+?)(\.|$)", "$1 x life, where x is the number of $2$3"),
            (r"\b(gains?|loses?) (\d+|two|three|four|five) life for each ([^.]+?)(\.|$)", "$1 x life, where x is $2 times the number of $3$4"),
            (r"\b(gets? [+-]x/[+-][x0]), where x is ([^,.]+), and (has|have|is|are|gains?) ([^.]+?)(\.|$)", "$1 and $3 $4, where x is $2$5"),
            (r"\b(gets?) ([+-])1/([+-])1 for each ([^.]+?) and (has|have|is|are|gains?) ([^.]+?)(\.|$)", "$1 ${2}x/${3}x and $5 $6, where x is the number of $4$7"),
            (r"\b(gets?) ([+-])1/([+-])0 for each ([^.]+?) and (has|have|is|are|gains?) ([^.]+?)(\.|$)", "$1 ${2}x/${3}0 and $5 $6, where x is the number of $4$7"),
            (r"\b(gets?) ([+-])2/([+-])2 for each ([^.]+?) and (has|have|is|are|gains?) ([^.]+?)(\.|$)", "$1 ${2}x/${3}x and $5 $6, where x is 2 times the number of $4$7"),
            (r"\b(gets?) ([+-])1/([+-])1 ((?:until end of turn |this turn )?)for each ([^.]+?)(\.|$)", "$1 ${2}x/${3}x $4, where x is the number of $5$6"),
            (r"\b(gets?) ([+-])1/([+-])0 ((?:until end of turn |this turn )?)for each ([^.]+?)(\.|$)", "$1 ${2}x/${3}0 $4, where x is the number of $5$6"),
            (r"\b(gets?) ([+-])0/([+-])1 ((?:until end of turn |this turn )?)for each ([^.]+?)(\.|$)", "$1 ${2}0/${3}x $4, where x is the number of $5$6"),
            (r"\b(draws?) cards equal to ([^.]+?)(\.|$)", "$1 x cards, where x is $2$3"),
            (r"\b(mills?) cards equal to ([^.]+?)(\.|$)", "$1 x cards, where x is $2$3"),
            (r"\bputs? an? (\S+) counter on ([^.,]+?) for each ([^.]+?)(\.|$)", "put x $1 counters on $2, where x is the number of $3$4"),
            // The same kind of counter both times (a regex can't compare the two kinds).
            (r"\benters? with an? (\+1/\+1) counter on (?:~it|it) plus an additional \+1/\+1 counter on (?:~it|it) for each ([^.]+?)(\.|$)", "enters with x $1 counters on it, where x is 1 plus the number of $2$3"),
            (r"\benters? with an? (?:additional )?(\S+) counter on (?:~it|it|them) for each ([^.]+?)(\.|$)", "enters with x $1 counters on it, where x is the number of $2$3"),
            (r"\benters? with (two|three|four|\d+) (\S+) counters on it for each ([^.]+?)(\.|$)", "enters with x $2 counters on it, where x is $1 times the number of $3$4"),
            (r"\b(enters?|puts?) (with )?a number of (\S+) counters on ([^.]+?) equal to ([^.]+?)(\.|$)", "$1 ${2}x $3 counters on $4, where x is $5$6"),
            (r"\b(draws?) a card for each ([^.]+?)(\.|$)", "$1 x cards, where x is the number of $2$3"),
            (r"\b(creates?) an? ([^.]+?) tokens?((?: with [^.]+?| that is tapped and attacking)?) for each ([^.]+?)(\.|$)", "$1 x $2 tokens$3, where x is the number of $4$5"),
            (r"\b(mills?) a card for each ([^.]+?)(\.|$)", "$1 x cards, where x is the number of $2$3"),
            (r"\b(creates?) a number of ([^.]+?) tokens?((?: with [^.]+?)?) equal to ([^.]+?)(\.|$)", "$1 x $2 tokens$3, where x is $4$5"),
            (r"\b(discards?|draws?|mills?) a number of cards equal to ([^.]+?)(\.|$)", "$1 x cards, where x is $2$3"),
            (r"(^|[.:—•] |\n|, )for each ([^,.]+), (creates?) an? ([^.]+?) tokens?((?: with [^.]+?)?)(\.|$)", "${1}$3 x $4 tokens$5, where x is the number of $2$6"),
            (r"\bputs? a number of (\S+) counters equal to ([^.]+?) on ([^.]+?)(\.|$)", "put x $1 counters on $3, where x is $2$4"),
        ]
        .into_iter()
        .filter_map(|(p, r)| Regex::new(p).ok().map(|re| (re, r)))
        .collect()
    })
}

/// The ability words, in lowercase, read from the list of CR 207.2c: they have no rules
/// meaning.
fn ability_words() -> &'static HashSet<String> {
    static WORDS: OnceLock<HashSet<String>> = OnceLock::new();
    WORDS.get_or_init(|| {
        mtg_data::comprehensive_rules()
            .get("207.2c")
            .and_then(|r| r.text.split_once("The ability words are "))
            .map(|(_, list)| {
                list.trim_end()
                    .trim_end_matches('.')
                    .split(", ")
                    .map(|w| w.strip_prefix("and ").unwrap_or(w))
                    .map(|w| w.replace('\u{2019}', "'"))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Labels before an em dash that aren't ability or flavor words.
const NOT_FLAVOR: &[&str] = &[
    "companion",
    "boast",
    "exhaust",
    "forecast",
    "max speed",
    "power-up",
    "to solve",
    "solved",
    "choose",
    "level up",
    "ward",
    "equip",
    "cumulative upkeep",
    "echo",
];

/// A word with a digit in it other than an ordinal ("3rd", "98th": "Follow the 3rd Rule —"
/// is a flavor word; "Equip 2 —" isn't).
fn has_digit_but_no_ordinal(w: &str) -> bool {
    let rest = w.trim_start_matches(|c: char| c.is_ascii_digit());
    let ordinal = rest.len() < w.len() && matches!(rest, "st" | "nd" | "rd" | "th");
    !ordinal && w.chars().any(|c| c.is_ascii_digit())
}

/// Strips a leading ability word (CR 207.2c) or flavor word (CR 207.2d): "Landfall — ".
fn strip_ability_word(line: &str) -> String {
    let Some((head, rest)) = line.split_once(" — ") else {
        return line.to_string();
    };
    // Saga chapters with a flavor word: "I — Aerial Blast — effect" (CR 715.2b, 207.2d).
    if head
        .split(", ")
        .all(|n| !n.is_empty() && n.chars().all(|c| matches!(c, 'I' | 'V' | 'X')))
    {
        let inner = strip_ability_word(rest);
        return format!("{head} — {inner}");
    }
    let h = head.trim().to_lowercase().replace('\u{2019}', "'");
    if ability_words().contains(&h) {
        return rest.to_string();
    }
    let words: Vec<&str> = head.split_whitespace().collect();
    // A keyword's own label is the keyword, or the keyword and its number ("Suspend 17
    // — "); a flavor word only starts like one ("Scavenge the Dead", "Unearthly Power").
    let keyword_label = |n: &str| {
        h == n
            || h.strip_prefix(n).is_some_and(|r| {
                r.trim_start()
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_digit() || c == 'x' || c == '{')
            })
    };
    // "Blade of ~ — ...": a flavor word may name the card (not "~ — ...").
    let self_named = head.contains('~') && words.len() > 1 && words[0] != "~";
    let flavor = !words.is_empty()
        && words.len() <= 7
        && head.chars().next().is_some_and(|c| c.is_uppercase())
        && !head.contains(['{', ':', '"', '\n', '•', '|'])
        // One with a comma is written like a title ("Temba, His Arms Wide — ").
        && (!head.contains(',') || crate::oracle::is_title_cased(head))
        && (!head.contains('~') || self_named)
        && !words.iter().any(|w| has_digit_but_no_ordinal(w))
        && !NOT_FLAVOR.iter().any(|n| h.starts_with(n))
        && !KeywordKind::ALL
            .iter()
            .any(|k| keyword_label(&k.name().to_lowercase()))
        && !head
            .split(", ")
            .all(|n| n.chars().all(|c| matches!(c, 'I' | 'V' | 'X')));
    if flavor {
        rest.to_string()
    } else {
        line.to_string()
    }
}

/// Splits a face's normalized Oracle text into comparison units: one per ability line,
/// keyword lines split into one unit per keyword, bullets joined to their modal line.
pub fn oracle_units(text: &str, names: &[String]) -> Vec<String> {
    let text = strip_reminder(text);
    let text = self_refs(&text, names);
    let mut lines: Vec<String> = Vec::new();
    for l in text.lines() {
        let l = l.trim();
        if l.is_empty() {
            continue;
        }
        if l.starts_with('•') || l.starts_with(|c: char| c.is_ascii_digit()) && l.contains('|') {
            if let Some(last) = lines.last_mut() {
                last.push('\n');
                // A mode's flavor word ("• Cure Wounds — You gain 2 life.", CR 207.2d).
                match l.strip_prefix("• ") {
                    Some(m) => {
                        last.push_str("• ");
                        // A mode's flavor word may be the card's name ("• Typhoid Mary —
                        // Draw a card." on Typhoid Mary, Fractured).
                        let m = m.strip_prefix("~ — ").unwrap_or(m);
                        last.push_str(&strip_ability_word(m));
                    }
                    // A striation's ability word ("8+ | Multivector Assault Mode —
                    // Whenever ~ deals ...", CR 207.2c-d, 722.2).
                    None => match l.split_once(" | ") {
                        Some((level, m)) => {
                            last.push_str(level);
                            last.push_str(" | ");
                            last.push_str(&strip_ability_word(m));
                        }
                        None => last.push_str(l),
                    },
                }
                continue;
            }
        }
        lines.push(strip_ability_word(l));
    }
    let mut out = Vec::new();
    for l in lines {
        match keyword_items(&l) {
            Some(items) => out.extend(items),
            None => out.push(l),
        }
    }
    out
}

/// If a line is a keyword line, its keywords (one per protection quality).
fn keyword_items(line: &str) -> Option<Vec<String>> {
    let l = line.trim().trim_end_matches('.');
    if l.contains('"') || l.contains(':') {
        return None;
    }
    let lower = l.to_lowercase();
    let starts_kw = |s: &str| -> bool {
        let s = s.trim();
        s.ends_with("walk")
            || s.contains("cycling")
            || s.starts_with("partner with")
            || s.starts_with("bands with other")
            || s.starts_with("megamorph")
            || s.starts_with("multikicker")
            || s.starts_with("daybound")
            || s.starts_with("nightbound")
            || s.starts_with("totem armor")
            || KeywordKind::ALL.iter().any(|k| {
                let n = k.name().to_lowercase();
                s.starts_with(&n)
                    && s[n.len()..]
                        .chars()
                        .next()
                        .is_none_or(|c| !c.is_alphanumeric())
            })
    };
    if !starts_kw(&lower) {
        return None;
    }
    if l.contains('—') {
        return Some(vec![l.to_string()]);
    }
    // Split on top-level commas/semicolons.
    let mut items: Vec<String> = Vec::new();
    let mut depth = 0;
    let mut cur = String::new();
    for ch in l.chars() {
        match ch {
            '{' => {
                depth += 1;
                cur.push(ch)
            }
            '}' => {
                depth -= 1;
                cur.push(ch)
            }
            ',' | ';' if depth == 0 => items.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    items.push(cur);
    let mut merged: Vec<String> = Vec::new();
    for it in items {
        let t = it.trim().to_string();
        if t.is_empty() {
            continue;
        }
        let tl = t.to_lowercase();
        let continues = merged.last().is_some_and(|p| {
            let p = p.to_lowercase();
            (p.starts_with("protection from") || p.starts_with("hexproof from"))
                && (tl.starts_with("from ") || tl.starts_with("and from ") || !starts_kw(&tl))
        });
        if continues {
            if let Some(last) = merged.last_mut() {
                last.push_str(", ");
                last.push_str(&t);
            }
        } else {
            if !starts_kw(&tl) {
                return None;
            }
            merged.push(t);
        }
    }
    // "Protection from black and from red" stands for one ability per quality
    // (CR 702.16g, 702.11f); "from each color" for one per color (CR 702.16h).
    let mut out = Vec::new();
    for m in merged {
        let ml = m.to_lowercase();
        let head = if ml.starts_with("protection from ") {
            Some("protection from ")
        } else if ml.starts_with("hexproof from ") {
            Some("hexproof from ")
        } else {
            None
        };
        match head {
            Some(h) => {
                let rest = &m[h.len()..];
                let rl = rest.to_lowercase();
                if rl == "each color" || rl == "all colors" {
                    for c in ["white", "blue", "black", "red", "green"] {
                        out.push(format!("{h}{c}"));
                    }
                    continue;
                }
                let parts: Vec<String> = rest
                    .split(", and from ")
                    .flat_map(|p| p.split(", from "))
                    .flat_map(|p| p.split(" and from "))
                    .map(|p| p.trim().to_string())
                    .collect();
                for p in parts {
                    out.push(format!("{h}{p}"));
                }
            }
            None => out.push(m),
        }
    }
    Some(out)
}

/// The result of comparing one card.
#[derive(Clone, Debug)]
pub struct CardCheck {
    pub name: String,
    pub pass: bool,
    /// Per face: (Oracle units, rendered units).
    pub faces: Vec<(Vec<String>, Vec<String>)>,
    /// Gaps found while rendering.
    pub gaps: Vec<String>,
    /// Oracle units with no match, and rendered units with no match.
    pub unmatched_oracle: Vec<String>,
    pub unmatched_rendered: Vec<String>,
    /// Some of the card's abilities are hand-written (`crate::cards`), not compiled from
    /// its text: what they do is in code, which the renderer can't put into words.
    pub hand_written: bool,
}

/// Renders a card and compares it with its Oracle text.
pub fn check_card(def: &CardDef) -> CardCheck {
    let rendered: Vec<RenderedFace> = render_card(def);
    let mut faces = Vec::new();
    let mut gaps = Vec::new();
    let mut unmatched_oracle = Vec::new();
    let mut unmatched_rendered = Vec::new();
    let mut pass = true;
    for (i, (face, r)) in def.faces.iter().zip(rendered.iter()).enumerate() {
        let names = self_names(def, i);
        let oracle = oracle_units(&face.chars.rules_text, &names);
        let mut c = compare_face(&r.lines, &oracle, &names);
        if !c.0.is_empty() || !c.1.is_empty() {
            for m in [&r.merged, &r.static_if].into_iter().flatten() {
                let c2 = compare_face(m, &oracle, &names);
                if c2.0.is_empty() && c2.1.is_empty() {
                    c = c2;
                    break;
                }
            }
        }
        gaps.extend(r.gaps.iter().cloned());
        gaps.extend(super::unsaid::unsaid(face, i));
        let (uo, ur, mine) = c;
        if !uo.is_empty() || !ur.is_empty() {
            pass = false;
            unmatched_oracle.extend(uo);
            unmatched_rendered.extend(ur);
        }
        faces.push((oracle, mine));
    }
    if !gaps.is_empty() {
        pass = false;
    }
    CardCheck {
        name: def.name.to_string(),
        pass,
        faces,
        gaps,
        unmatched_oracle,
        unmatched_rendered,
        hand_written: !def.manual_text().is_empty(),
    }
}

/// Compares rendered lines with a face's Oracle units: (unmatched Oracle units,
/// unmatched rendered units, the rendered units), both unmatched lists empty when the face
/// matches.
fn compare_face(
    lines: &[String],
    oracle: &[String],
    names: &[String],
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mine: Vec<String> = lines
        .iter()
        .flat_map(|l| {
            let l = self_refs(l, names);
            match keyword_items(&l) {
                Some(items) => items,
                None => vec![l],
            }
        })
        .collect();
    let (uo, ur) = diff_units(oracle, &mine);
    if uo.is_empty() && ur.is_empty() {
        return (uo, ur, mine);
    }
    // "Solved — A and B." (CR 720.3c): B too works only once the Case is solved, so its
    // rendering says so. In order, a B without the label would match (a Case's solved
    // ability is its last).
    let solved = |u: &&String| u.starts_with("Solved — ");
    if mine.iter().skip_while(|u| !solved(u)).any(|u| !solved(&u)) {
        return (uo, ur, mine);
    }
    // Fall back to comparing in order (one line may compile to several abilities, or
    // several lines to one): first with the units that matched one to one left out, then
    // the whole face.
    let in_order = |o: &[String], m: &[String]| {
        let all_o: Vec<String> = o.iter().flat_map(|u| normalize_unit(u)).collect();
        let all_m: Vec<String> = m.iter().flat_map(|u| normalize_unit(u)).collect();
        let units_m: Vec<Vec<String>> = m.iter().map(|u| normalize_unit(u)).collect();
        let mut starts = Vec::new();
        let mut n = 0;
        for u in o {
            starts.push(n);
            n += normalize_unit(u).len();
        }
        tokens_match(&all_o, &all_m) || shared_subject_match(&all_o, &starts, &units_m)
    };
    if in_order(&uo, &ur) || in_order(oracle, &mine) {
        return (Vec::new(), Vec::new(), mine);
    }
    (uo, ur, mine)
}

/// Whether two normalized token sequences are the same. The renderer's `~it` (the object
/// itself, just mentioned) matches "~" or "it": cards refer to an object that a trigger
/// condition just named either by its name or by "it".
///
/// A rendering can also say that a part is optional, `{opt:it}`, or give alternative
/// wordings, `{alt:that player|its controller}`, where the AST alone can't tell which one a
/// card uses for the same meaning ("~ gets +1/+0 and can't be blocked" / "~ gets +1/+0.
/// It can't be blocked.").
pub fn tokens_match(a: &[String], b: &[String]) -> bool {
    seq_match(a, b) || seq_match(b, a)
}

/// An `{opt:...}` / `{alt:...|...}` token: (optional, alternatives).
fn special_token(t: &str) -> Option<(bool, Vec<Vec<String>>)> {
    if let Some(inner) = t.strip_prefix("{opt:").and_then(|x| x.strip_suffix('}')) {
        return Some((true, vec![normalize_unit(inner)]));
    }
    if let Some(inner) = t.strip_prefix("{alt:").and_then(|x| x.strip_suffix('}')) {
        return Some((false, split_top_level(inner).map(normalize_unit).collect()));
    }
    None
}

/// The alternatives of an `{alt:...}` token: split at each `|` outside nested braces.
fn split_top_level(s: &str) -> impl Iterator<Item = &str> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0usize, 0);
    for (i, ch) in s.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            '|' if depth == 0 => {
                parts.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&s[start..]);
    parts.into_iter()
}

/// Matches `r` (which may contain special tokens) against `o`.
fn seq_match(r: &[String], o: &[String]) -> bool {
    fn go(
        r: &[String],
        o: &[String],
        i: usize,
        j: usize,
        failed: &mut std::collections::HashSet<(usize, usize)>,
    ) -> bool {
        if i == r.len() {
            return o[j..].iter().all(|t| is_quantifier(t));
        }
        if failed.contains(&(i, j)) {
            return false;
        }
        // A quantifier one side leaves out (see `OPTIONAL_QUANTIFIERS`).
        let r_q = is_quantifier(&r[i]);
        let o_q = o.get(j).is_some_and(|t| is_quantifier(t));
        if (r_q && !o_q && go(r, o, i + 1, j, failed))
            || (o_q && !r_q && go(r, o, i, j + 1, failed))
        {
            return true;
        }
        let ok = match special_token(&r[i]) {
            Some((optional, alts)) => {
                (optional && go(r, o, i + 1, j, failed))
                    || alts.iter().any(|alt| {
                        (j..=o.len())
                            .any(|k| seq_match(alt, &o[j..k]) && go(r, o, i + 1, k, failed))
                    })
            }
            None => j < o.len() && token_eq(&r[i], &o[j]) && go(r, o, i + 1, j + 1, failed),
        };
        if !ok {
            failed.insert((i, j));
        }
        ok
    }
    // Fast path: no special tokens or quantifiers.
    if !r
        .iter()
        .chain(o)
        .any(|t| t.starts_with("{opt:") || t.starts_with("{alt:") || is_quantifier(t))
    {
        return r.len() == o.len() && r.iter().zip(o).all(|(x, y)| token_eq(x, y));
    }
    go(r, o, 0, 0, &mut std::collections::HashSet::new())
}

/// Token equality for [`tokens_match`].
///
/// "That creature" (normalized to `thatit`) matches "it", but not the object itself
/// (`~it`): once a card has named itself again, it calls another object "that creature"
/// precisely because "it" would now be itself ("Whenever another creature enters,
/// sacrifice ~. If you do, destroy that creature."). The renderer says `that-object` for
/// such an object, which matches only "that creature".
///
/// "He", "she", "him" and "her" (normalized to `~self`) are the object itself: they match "~"
/// and `~it`, not the "it" the renderer says for another object.
pub fn token_eq(x: &str, y: &str) -> bool {
    let personal = |x: &str, y: &str| x == "~self" && (y == "~" || y == "~it");
    x == y
        || personal(x, y)
        || personal(y, x)
        || (x == "~it" && (y == "~" || y == "it"))
        || (y == "~it" && (x == "~" || x == "it"))
        || (x == "thatit" && y == "it")
        || (y == "thatit" && x == "it")
        || (x == "that-object" && y == "thatit")
        || (y == "that-object" && x == "thatit")
}

/// Whether the rendered units, in order, spell the Oracle tokens when a unit may drop
/// the subject it shares with the previous unit: two abilities printed on one line with
/// one subject ("Enchanted creature gets +1/+0 and can't be blocked.").
///
/// `starts` are the positions where Oracle units (lines) begin: the shared subject is
/// left out only inside an Oracle line, never at the start of one.
fn shared_subject_match(oracle: &[String], starts: &[usize], units: &[Vec<String>]) -> bool {
    // Where a unit can end when it starts at `pos`: a quantifier left out on one side
    // (`OPTIONAL_QUANTIFIERS`) changes the length.
    let ends = |t: &[String], pos: usize| -> Vec<usize> {
        (t.len().saturating_sub(4)..=t.len() + 4)
            .filter(|n| pos + n <= oracle.len() && tokens_match(&oracle[pos..pos + n], t))
            .map(|n| pos + n)
            .collect()
    };
    // A unit may also leave out a trailing condition it shares with the next unit: "~
    // gets +2/+2 and can't block as long as ..." states the condition once for both
    // (a sentence's condition applies to all of it, see `SENTENCE_FORMS`).
    let variants = |i: usize| -> Vec<(&[String], bool)> {
        let u = &units[i];
        let mut v: Vec<(&[String], bool)> = vec![(u.as_slice(), false)];
        if let Some(next) = units.get(i + 1) {
            let lcs = u
                .iter()
                .rev()
                .zip(next.iter().rev())
                .take_while(|(a, b)| a == b)
                .count();
            for k in (3..=lcs).rev() {
                let suf = &u[u.len() - k..];
                if suf[..3] == ["as", "long", "as"] && k < u.len() {
                    v.push((&u[..u.len() - k], true));
                    break;
                }
            }
        }
        v
    };
    // Positions reached, and where the unit ending there began if it left out a
    // condition: then the next unit continues the same sentence, either sharing its
    // subject ("~ gets +2/+2 and can't block as long as ...") or naming another one ("~
    // gets +2/+2 and creatures you control have vigilance"), not repeating the subject as
    // a new sentence would ("~ gets +2/+2. ~ can't block as long as ...", whose condition
    // doesn't apply to the first sentence; the comparison doesn't see the period).
    let mut positions = std::collections::BTreeSet::from([(0usize, None::<usize>)]);
    for i in 0..units.len() {
        let mut next = std::collections::BTreeSet::new();
        for (u, dropped) in variants(i) {
            // A dropped condition is said by the next unit, in the same Oracle line.
            let ends = |t: &[String], pos: usize, from: usize| -> Vec<(usize, Option<usize>)> {
                ends(t, pos)
                    .into_iter()
                    .filter(|e| !dropped || (*e < oracle.len() && !starts.contains(e)))
                    .map(|e| (e, dropped.then_some(from)))
                    .collect()
            };
            for &(pos, dropped_from) in &positions {
                if dropped_from.is_none_or(|f| oracle[f] != oracle[pos]) {
                    next.extend(ends(u, pos, pos));
                }
                if i == 0 || starts.contains(&pos) {
                    continue;
                }
                let prev = &units[i - 1];
                // One sentence with a condition at its end says it of all its verbs: "~ gets
                // +2/+2 and can attack as long as ..." isn't "~ gets +2/+2" and "~ can attack
                // as long as ...", unless the unit before left the same condition out or has
                // one of its own ("~ has trample as long as ..., haste as long as ...").
                if dropped_from.is_none() && has_condition(u) && !has_condition(prev) {
                    continue;
                }
                let lcp = prev
                    .iter()
                    .zip(u)
                    .take_while(|(a, b)| token_eq(a, b))
                    .count();
                for k in (1..=lcp.min(6)).rev() {
                    // The dropped words must be the whole subject of both units: a predicate
                    // starts right after them in each ("creatures you control have haste and
                    // attack ..." can't drop just "creatures" of "creatures attack ..."), or
                    // they end with a shared verb ("~ enters tapped and with ... counters").
                    let verb_shared = starts_predicate(&u[k - 1..]);
                    if !verb_shared && (!starts_predicate(&prev[k..]) || !starts_predicate(&u[k..]))
                    {
                        continue;
                    }
                    next.extend(ends(&u[k..], pos, pos));
                }
            }
        }
        if next.is_empty() {
            return false;
        }
        positions = next;
    }
    positions.contains(&(oracle.len(), None))
}

/// Whether a normalized unit has a condition ("... as long as ...").
fn has_condition(u: &[String]) -> bool {
    u.windows(3).any(|w| w == ["as", "long", "as"])
}

/// Whether normalized tokens begin with a verb (the predicate after a subject).
fn starts_predicate(t: &[String]) -> bool {
    const VERBS: &[&str] = &[
        "have",
        "get",
        "gain",
        "lose",
        "is",
        "was",
        "can't",
        "can",
        "cannot",
        "attack",
        "block",
        "deal",
        "don't",
        "enter",
        "become",
        "must",
        "cost",
        "untap",
        "tap",
        "may",
        "phase",
        "fight",
        "explore",
        "connive",
        "put",
        "draw",
        "discard",
        "create",
        "return",
        "sacrifice",
        "exile",
        "destroy",
        "add",
        "gets",
        "assign",
        "skip",
        "play",
        "cast",
        "look",
        "reveal",
        "search",
        "shuffle",
        "mill",
        "scry",
        "surveil",
        "win",
        "transform",
        "perpetually",
        "also",
        "isn't",
        "wasn't",
        "do",
        "remain",
        "count",
        "loses",
        "deals",
        "would",
        "copy",
        "counter",
        "choose",
        "pay",
        "planeswalk",
        "venture",
        "investigate",
        "proliferate",
        "regenerate",
        "mutate",
    ];
    t.first().is_some_and(|w| VERBS.contains(&w.as_str()))
}

/// Multiset difference of units by normalized tokens.
fn diff_units(oracle: &[String], mine: &[String]) -> (Vec<String>, Vec<String>) {
    let mut mine_left: Vec<(Vec<String>, &String)> =
        mine.iter().map(|m| (normalize_unit(m), m)).collect();
    let mut uo = Vec::new();
    for o in oracle {
        let n = normalize_unit(o);
        if let Some(pos) = mine_left.iter().position(|(m, _)| tokens_match(&n, m)) {
            mine_left.remove(pos);
        } else {
            uo.push(o.clone());
        }
    }
    let ur = mine_left.into_iter().map(|(_, m)| m.clone()).collect();
    (uo, ur)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(texts: &[&str]) -> Vec<Vec<String>> {
        texts.iter().map(|t| normalize_unit(t)).collect()
    }

    /// The first and last word of the list, one with an apostrophe, one of several words and
    /// one that ends in a number (which no flavor word does).
    #[test]
    fn ability_words_are_read_from_the_rule() {
        mtg_data::cr!("207.2c");
        assert!(ability_words().len() > 60, "{}", ability_words().len());
        for w in [
            "adamant",
            "council's dilemma",
            "strange new worlds",
            "descend 4",
            "will of the council",
        ] {
            assert!(ability_words().contains(w), "{w}");
        }
        assert_eq!(
            strip_ability_word("Descend 4 — Draw a card."),
            "Draw a card."
        );
        assert_eq!(
            strip_ability_word("Council\u{2019}s dilemma — Draw a card."),
            "Draw a card."
        );
    }

    /// "and planeswalkers" after a shared subject is a list of objects, not a clause
    /// sharing the subject; "and loses 3 life" is.
    #[test]
    fn a_plural_noun_after_and_is_not_a_shared_subject_clause() {
        let s = normalize_unit(
            "Each opponent sacrifices a creature with the greatest mana value among creatures and planeswalkers they control.",
        )
        .join(" ");
        assert!(!s.contains("each opponent planeswalker"), "{s}");
        let s = normalize_unit("Each opponent sacrifices a creature and loses 3 life.").join(" ");
        assert!(s.contains("creature each opponent lose"), "{s}");
    }

    /// A condition stated once for "A and B" applies to both; for "A. As long as X, B"
    /// it applies only to B, so rendering the condition on A too must not match.
    #[test]
    fn a_shared_condition_covers_only_its_own_sentence() {
        let m = units(&[
            "~ gets +2/+2 as long as you control an Island.",
            "~ has flying as long as you control an Island.",
        ]);
        let same_sentence =
            normalize_unit("As long as you control an Island, ~ gets +2/+2 and has flying.");
        assert!(shared_subject_match(&same_sentence, &[0], &m));
        let other_subject = normalize_unit(
            "As long as you control an Island, ~ gets +2/+2 and creatures you control have flying.",
        );
        let m2 = units(&[
            "~ gets +2/+2 as long as you control an Island.",
            "Creatures you control have flying as long as you control an Island.",
        ]);
        assert!(shared_subject_match(&other_subject, &[0], &m2));
        let two_sentences =
            normalize_unit("~ gets +2/+2. As long as you control an Island, ~ has flying.");
        assert!(!shared_subject_match(&two_sentences, &[0], &m));
    }

    /// "Choose target creature. Tap it." says "tap target creature" (CR 601.2c), but only
    /// where "it" is the target, chosen as the ability is put on the stack: each of these pairs
    /// is what a misreading would have rendered, and none is the same text.
    #[test]
    fn a_chosen_target_is_named_only_where_it_is_meant() {
        mtg_data::cr!("601.2c", "603.3d");
        let same = |a: &str, b: &str| normalize_unit(a) == normalize_unit(b);
        for (chosen, named) in [
            ("Choose target creature. Tap it.", "Tap target creature."),
            (
                "Choose up to one other target creature. When it dies this turn, draw a card.",
                "When up to one other target creature dies this turn, draw a card.",
            ),
            (
                "Choose target creature you control. Until end of turn, that creature has base power and toughness 4/4.",
                "Until end of turn, target creature you control has base power and toughness 4/4.",
            ),
            (
                "Choose any number of target creatures. Put a +1/+1 counter on each of them.",
                "Put a +1/+1 counter on any number of target creatures.",
            ),
            (
                "Choose up to two target creature cards in your graveyard. Return them to the battlefield tapped.",
                "Return up to two target creature cards in your graveyard to the battlefield tapped.",
            ),
        ] {
            assert!(same(chosen, named), "{chosen}");
        }
        for (chosen, named) in [
            // The delayed trigger's own target, chosen each time it triggers (CR 603.3d).
            (
                "Choose target creature. Whenever you attack this turn, tap it.",
                "Whenever you attack this turn, tap target creature.",
            ),
            (
                "Choose target creature. At the beginning of your next upkeep, destroy it.",
                "At the beginning of your next upkeep, destroy target creature.",
            ),
            (
                "Choose target creature. Whenever you attack this turn, tap that creature.",
                "Whenever you attack this turn, tap target creature.",
            ),
            // The token, not the target.
            (
                "Choose target creature. Create a 1/1 white Soldier creature token and put a +1/+1 counter on it.",
                "Create a 1/1 white Soldier creature token and put a +1/+1 counter on target creature.",
            ),
            (
                "Choose target creature. Sacrifice an artifact, then exile it.",
                "Sacrifice an artifact, then exile target creature.",
            ),
            // How often something is done, not to what.
            (
                "Choose up to two target creatures. For each of them, draw a card.",
                "For up to two target creatures, draw a card.",
            ),
            // Not the target's noun or number.
            (
                "Choose target player. Destroy that creature.",
                "Destroy target player.",
            ),
            (
                "Choose target creature. Tap them.",
                "Tap target creature.",
            ),
            (
                "Choose any number of target creatures. Tap it.",
                "Tap any number of target creatures.",
            ),
        ] {
            let read = (normalize_unit(chosen), normalize_unit(named));
            assert_ne!(read.0, read.1, "{chosen}");
        }
    }

    /// The time of an instruction may come before or after it, unless the instruction has a
    /// target: a delayed trigger's is chosen as it's put on the stack (CR 603.3d), the spell's or
    /// ability's own as that is (CR 601.2c).
    #[test]
    fn an_instructions_time_moves_only_past_what_has_no_target() {
        mtg_data::cr!("601.2c", "603.3d");
        for (before, after, same) in [
            (
                "At the beginning of the next turn's upkeep, draw a card.",
                "Draw a card at the beginning of the next turn's upkeep.",
                true,
            ),
            (
                "When ~ enters, at the beginning of the next end step, draw a card.",
                "When ~ enters, draw a card at the beginning of the next end step.",
                true,
            ),
            (
                "At the beginning of the next end step, destroy target creature.",
                "Destroy target creature at the beginning of the next end step.",
                false,
            ),
            (
                "When ~ enters, at the beginning of the next end step, destroy target creature.",
                "When ~ enters, destroy target creature at the beginning of the next end step.",
                false,
            ),
        ] {
            let read = (normalize_unit(before), normalize_unit(after));
            assert_eq!(read.0 == read.1, same, "{before} / {after}: {read:?}");
        }
    }
}
