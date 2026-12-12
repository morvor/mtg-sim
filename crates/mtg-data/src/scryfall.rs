//! Scryfall "Oracle Cards" bulk data.
//!
//! See <https://scryfall.com/docs/api/bulk-data> and
//! <https://scryfall.com/docs/api/cards> for the field definitions. Only the fields
//! relevant to game play are deserialized.

use flate2::read::GzDecoder;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// One face of a multi-face card (split, flip, transform, MDFC, adventure, ...).
#[derive(Debug, Clone, Deserialize, Default)]
pub struct CardFace {
    pub name: String,
    #[serde(default)]
    pub mana_cost: String,
    #[serde(default)]
    pub type_line: Option<String>,
    #[serde(default)]
    pub oracle_text: Option<String>,
    #[serde(default)]
    pub colors: Option<Vec<String>>,
    #[serde(default)]
    pub color_indicator: Option<Vec<String>>,
    #[serde(default)]
    pub power: Option<String>,
    #[serde(default)]
    pub toughness: Option<String>,
    #[serde(default)]
    pub loyalty: Option<String>,
    #[serde(default)]
    pub defense: Option<String>,
    #[serde(default)]
    pub layout: Option<String>,
}

/// A related card entry (tokens a card makes, meld pieces, combo pieces).
#[derive(Debug, Clone, Deserialize, Default)]
pub struct RelatedCard {
    pub id: String,
    pub component: String,
    pub name: String,
    #[serde(default)]
    pub type_line: String,
}

/// A card object from the Oracle Cards bulk file.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct ScryfallCard {
    pub id: String,
    #[serde(default)]
    pub oracle_id: String,
    pub name: String,
    /// An alternate name printed on this printing, with the Oracle name in a secondary
    /// title bar (CR 201.6). It has no effect on game play.
    #[serde(default)]
    pub flavor_name: Option<String>,
    pub layout: String,
    #[serde(default)]
    pub mana_cost: Option<String>,
    #[serde(default)]
    pub cmc: Option<f64>,
    #[serde(default)]
    pub type_line: Option<String>,
    #[serde(default)]
    pub oracle_text: Option<String>,
    #[serde(default)]
    pub colors: Option<Vec<String>>,
    #[serde(default)]
    pub color_identity: Vec<String>,
    #[serde(default)]
    pub color_indicator: Option<Vec<String>>,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub power: Option<String>,
    #[serde(default)]
    pub toughness: Option<String>,
    #[serde(default)]
    pub loyalty: Option<String>,
    #[serde(default)]
    pub defense: Option<String>,
    #[serde(default)]
    pub hand_modifier: Option<String>,
    #[serde(default)]
    pub life_modifier: Option<String>,
    #[serde(default)]
    pub produced_mana: Option<Vec<String>>,
    #[serde(default)]
    pub card_faces: Option<Vec<CardFace>>,
    #[serde(default)]
    pub all_parts: Option<Vec<RelatedCard>>,
    #[serde(default)]
    pub legalities: HashMap<String, String>,
    #[serde(default)]
    pub games: Vec<String>,
    #[serde(default)]
    pub set: String,
    #[serde(default)]
    pub set_type: String,
    #[serde(default)]
    pub rarity: String,
    #[serde(default)]
    pub reserved: bool,
    #[serde(default)]
    pub game_changer: Option<bool>,
    #[serde(default)]
    pub edhrec_rank: Option<u32>,
    #[serde(default)]
    pub attraction_lights: Option<Vec<u32>>,
    /// MTG Arena's id (`grpId`) of the printing in the bulk file, if it is on Arena. One
    /// printing per Oracle card, so other printings' Arena ids aren't here.
    #[serde(default)]
    pub arena_id: Option<u32>,
}

/// The Scryfall formats played with paper cards. A card legal, restricted or banned in one
/// of them has a paper printing ([`ScryfallCard::is_paper`]). The other formats Scryfall
/// lists (alchemy, historic, timeless, brawl, standardbrawl, gladiator, competitivebrawl,
/// penny, future, ...) are Arena or MTGO formats, or not formats a card's legality there
/// says anything about paper printings for.
pub const PAPER_FORMATS: &[&str] = &[
    "standard",
    "pioneer",
    "modern",
    "legacy",
    "vintage",
    "pauper",
    "commander",
    "oathbreaker",
    "paupercommander",
    "duel",
    "oldschool",
    "premodern",
    "predh",
];

/// Digital versions of paper cards that the legality rule of [`ScryfallCard::is_paper`]
/// would count as paper: their oracle record is online-only and differs from the paper
/// card's, yet Scryfall lists it legal in a paper format. "Name Sticker" Goblin is the MTGO
/// version of the Unfinity card _____ Goblin (it rolls a d20 instead of using a name
/// sticker) and is listed legal in Commander; _____ Goblin itself stays a paper card.
pub const DIGITAL_VERSIONS: &[&str] = &["\"Name Sticker\" Goblin"];

/// The words of the two dexterity cards (Chaos Orb, Falling Star), which are deferred
/// (`docs/DEFERRED.md`): "Flip this artifact onto the playing area from a height of at
/// least one foot" (lowercase, for [`ScryfallCard::deferred_reason`]).
pub const DEXTERITY_TEXT: &str = "from a height of at least one foot";

/// The Conspiracy cards whose draft abilities need a simulated draft table in which each
/// player sees different booster packs (`docs/DEFERRED.md`, "Conspiracy face-down draft
/// cards"); `FACE_DOWN_DRAFT_CARDS` in `scripts/rulings_batches.py` mirrors this list.
pub const FACE_DOWN_DRAFT_CARDS: &[&str] = &[
    "Agent of Acquisitions",
    "Archdemon of Paliano",
    "Deal Broker",
    "Illusionary Informant",
    "Whispergear Sneak",
];

/// Cards whose sticker abilities need sticker sheets and are deferred with them
/// (`docs/DEFERRED.md`, "Cards deferred with the sheets"); `STICKER_DEFERRED_CARDS` in
/// `scripts/rulings_batches.py` mirrors this list.
pub const STICKER_DEFERRED_CARDS: &[&str] = &[
    "Wizards of the _____",
    "_____ Goblin",
    "Wolf in _____ Clothing",
    "Last Voyage of the _____",
    "_____ _____ Rocketship",
    "Pin Collection",
    "Roxi, Publicist to the Stars",
    "Done for the Day",
    "Goblin Airbrusher",
    "Wee Champion",
    "A Good Day to Pie",
    "_____ Balls of Fire",
    "Make a _____ Splash",
    "Tusk and Whiskers",
    "Unlawful Entry",
    "Fight the _____ Fight",
    "Ambassador Blorpityblorpboop",
    "Clandestine Chameleon",
    "Scampire",
    "Lineprancers",
    "Proficient Pyrodancer",
    "Baaallerina",
    "_____ _____ _____ Trespasser",
    "Sword-Swallowing Seraph",
];

/// True if `text` contains `word` as a whole word, ignoring case (ASCII letters and
/// digits count as word characters).
fn has_word_ci(text: &str, word: &str) -> bool {
    let lower = text.to_lowercase();
    let word = word.to_lowercase();
    let mut from = 0;
    while let Some(pos) = lower[from..].find(&word) {
        let start = from + pos;
        let end = start + word.len();
        let before_ok = lower[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let after_ok = lower[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

impl ScryfallCard {
    /// True for a paper card: one with a paper printing. Every tool decides "paper" by this
    /// one rule (and `deferred()` in `scripts/rulings_batches.py` mirrors it in Python).
    ///
    /// The oracle record's `games` describes one printing only. For about a thousand
    /// cards that printing is an online-only reprint (Masters Edition I–IV, Tempest
    /// Remastered, Vintage Masters, MTGO duel decks, Arena starter cards, promos), so
    /// `games` lacks "paper" although the card has paper printings (City of Traitors,
    /// Fastbond, Memnite, Raging Goblin). So a card is paper if its `games` is empty or
    /// includes "paper", or if it is legal, restricted or banned in a format played with
    /// paper cards ([`PAPER_FORMATS`]). What this leaves out is what `docs/DEFERRED.md`
    /// defers: cards with no paper printing (Alchemy and Arena-only sets, legal only in
    /// Arena formats) and digital versions of cards (the "A-" rebalanced cards, and the few
    /// online-only versions listed legal in a paper format, [`DIGITAL_VERSIONS`]).
    pub fn is_paper(&self) -> bool {
        if DIGITAL_VERSIONS.contains(&self.name.as_str()) {
            return false;
        }
        self.games.is_empty()
            || self.games.iter().any(|g| g == "paper")
            || PAPER_FORMATS
                .iter()
                .any(|f| matches!(self.legality(f), Some("legal" | "restricted" | "banned")))
    }

    /// True for layouts that represent real, playable Magic cards (as opposed to
    /// art cards, tokens, emblems, and oversized variant cards).
    pub fn is_playable_card(&self) -> bool {
        !matches!(
            self.layout.as_str(),
            "art_series" | "token" | "double_faced_token" | "emblem" | "front_card"
        )
    }

    /// True for an Unfinity sticker sheet (type line "Stickers"). Sticker sheets aren't
    /// cards that are played; they are deferred (`docs/DEFERRED.md`), so coverage reports
    /// leave them out and count them separately.
    pub fn is_sticker_sheet(&self) -> bool {
        self.type_line.as_deref() == Some("Stickers")
    }

    /// Why this card is out of scope for the project by owner decision, if it is
    /// (`docs/DEFERRED.md`): a Contraption or a card that assembles them, or a host or
    /// augment card. `out_of_scope` in `scripts/rulings_batches.py` mirrors this; the
    /// rulings counts of the two tools are compared by `crates/mtg-tools/tests`.
    pub fn out_of_scope_reason(&self) -> Option<&'static str> {
        if matches!(self.layout.as_str(), "host" | "augment") {
            return Some("host/augment");
        }
        let text: String = self
            .faces()
            .iter()
            .map(|f| {
                format!(
                    "{} {}",
                    f.type_line.as_deref().unwrap_or(""),
                    f.oracle_text.as_deref().unwrap_or("")
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        if text.contains("Contraption") || has_word_ci(&text, "assemble") {
            return Some("Contraptions");
        }
        None
    }

    /// Why this card is deferred, if it is (`docs/DEFERRED.md`): a digital-only card, a
    /// sticker sheet, a card legal in no format, one of the two dexterity cards, a
    /// Conspiracy face-down draft card, or a card deferred with the sticker sheets.
    /// `deferred` in `scripts/rulings_batches.py` mirrors this.
    pub fn deferred_reason(&self) -> Option<&'static str> {
        if !self.is_paper() {
            return Some("digital-only");
        }
        if self
            .type_line
            .as_deref()
            .is_some_and(|t| t.contains("Stickers"))
        {
            return Some("sticker sheet");
        }
        if !self.is_legal_somewhere() {
            return Some("not legal in any format");
        }
        // A physical flip onto the table. Of the cards that get here (legal or restricted
        // somewhere) this matches exactly Chaos Orb and Falling Star; the other cards with
        // these words (Cover the Spot, Landfill, Orcish Paratroopers, Trapeze Artist) are
        // legal in no format.
        if self.faces().iter().any(|f| {
            f.oracle_text
                .as_deref()
                .is_some_and(|t| t.to_lowercase().contains(DEXTERITY_TEXT))
        }) {
            return Some("dexterity card");
        }
        if FACE_DOWN_DRAFT_CARDS.contains(&self.name.as_str()) {
            return Some("Conspiracy face-down draft card");
        }
        if STICKER_DEFERRED_CARDS.contains(&self.name.as_str()) {
            return Some("deferred with the sticker sheets");
        }
        None
    }

    /// True if the card is legal (or restricted) in at least one format.
    pub fn is_legal_somewhere(&self) -> bool {
        self.legalities
            .values()
            .any(|v| v == "legal" || v == "restricted")
    }

    /// Legality in the named format (`"standard"`, `"commander"`, ...).
    pub fn legality(&self, format: &str) -> Option<&str> {
        self.legalities.get(format).map(String::as_str)
    }

    /// The faces of this card; single-faced cards yield one synthetic face built from
    /// the top-level fields.
    pub fn faces(&self) -> Vec<CardFace> {
        match &self.card_faces {
            Some(f) if !f.is_empty() => f.clone(),
            _ => vec![CardFace {
                name: self.name.clone(),
                mana_cost: self.mana_cost.clone().unwrap_or_default(),
                type_line: self.type_line.clone(),
                oracle_text: self.oracle_text.clone(),
                colors: self.colors.clone(),
                color_indicator: self.color_indicator.clone(),
                power: self.power.clone(),
                toughness: self.toughness.clone(),
                loyalty: self.loyalty.clone(),
                defense: self.defense.clone(),
                layout: None,
            }],
        }
    }
}

/// All Oracle cards, indexed by Oracle ID and by (case-insensitive) name.
pub struct CardDatabase {
    cards: Vec<ScryfallCard>,
    by_oracle_id: HashMap<String, usize>,
    by_name: HashMap<String, Vec<usize>>,
}

impl CardDatabase {
    pub fn load(path: &Path) -> std::io::Result<Self> {
        let file = File::open(path)?;
        let reader: Box<dyn BufRead> = if path.extension().is_some_and(|e| e == "gz") {
            Box::new(BufReader::with_capacity(1 << 20, GzDecoder::new(file)))
        } else {
            Box::new(BufReader::with_capacity(1 << 20, file))
        };
        let mut cards = Vec::with_capacity(40_000);
        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim().trim_end_matches(',');
            if trimmed.is_empty() || trimmed == "[" || trimmed == "]" {
                continue;
            }
            let card: ScryfallCard = serde_json::from_str(trimmed)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            cards.push(card);
        }
        Ok(Self::from_cards(cards))
    }

    pub fn from_cards(cards: Vec<ScryfallCard>) -> Self {
        let mut by_oracle_id = HashMap::with_capacity(cards.len());
        let mut by_name: HashMap<String, Vec<usize>> = HashMap::with_capacity(cards.len() * 2);
        for (i, c) in cards.iter().enumerate() {
            if !c.oracle_id.is_empty() {
                by_oracle_id.entry(c.oracle_id.clone()).or_insert(i);
            }
            by_name.entry(c.name.to_lowercase()).or_default().push(i);
            if let Some(faces) = &c.card_faces {
                for f in faces {
                    let key = f.name.to_lowercase();
                    if key != c.name.to_lowercase() {
                        by_name.entry(key).or_default().push(i);
                    }
                }
            }
        }
        // Prefer real playable cards over tokens/art cards with the same name, a card
        // with exactly that name over a card with a face of that name ("Jump" vs
        // "Encouraging Aviator // Jump"), and a card legal in some format over a
        // playtest card with the same name (Red Herring, Pick Your Poison).
        for (key, idxs) in by_name.iter_mut() {
            idxs.sort_by_key(|&i| {
                let c = &cards[i];
                (
                    !c.is_playable_card(),
                    c.name.to_lowercase() != *key,
                    !c.is_legal_somewhere(),
                    i,
                )
            });
        }
        Self {
            cards,
            by_oracle_id,
            by_name,
        }
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &ScryfallCard> {
        self.cards.iter()
    }

    /// Looks up a card by exact (case-insensitive) name. Accepts full names of
    /// multi-face cards ("Fire // Ice") or any single face name ("Fire"). Real cards
    /// are preferred over tokens with the same name.
    pub fn by_name(&self, name: &str) -> Option<&ScryfallCard> {
        self.by_name
            .get(&name.to_lowercase())
            .and_then(|v| v.first())
            .map(|&i| &self.cards[i])
    }

    /// Looks up a token (layout `token` / `double_faced_token`) by name.
    pub fn token_by_name(&self, name: &str) -> Option<&ScryfallCard> {
        self.by_name.get(&name.to_lowercase()).and_then(|v| {
            v.iter()
                .map(|&i| &self.cards[i])
                .find(|c| c.layout == "token" || c.layout == "double_faced_token")
        })
    }

    /// All cards with the given name (a real card plus possibly tokens/art cards).
    pub fn all_by_name(&self, name: &str) -> Vec<&ScryfallCard> {
        self.by_name
            .get(&name.to_lowercase())
            .map(|v| v.iter().map(|&i| &self.cards[i]).collect())
            .unwrap_or_default()
    }

    pub fn by_oracle_id(&self, oracle_id: &str) -> Option<&ScryfallCard> {
        self.by_oracle_id.get(oracle_id).map(|&i| &self.cards[i])
    }
}
