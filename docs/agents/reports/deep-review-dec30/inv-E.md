# inv-E: two open rules questions (investigated 2026-12-31)

CR = data/comprehensive-rules.txt, effective November 6, 2026. Rulings = data/rulings.jsonl.gz (all "wotc").
Dates of rule changes: Wizards' update bulletins and https://api.academyruins.com/cr/trace/<rule>.

## E1 (id 155): Crafty Cutpurse (A) and Gather Specimens (B)

| | who controls | who created it | who owns it | verdict |
|---|---|---|---|---|
| (a) A creates a creature token | **B** (Cutpurse doesn't apply after Gather Specimens) | A | A | control LIKELY, 82%; creator/owner SETTLED |
| (b) B creates a creature token | **B** | B | B | control SETTLED (96%: both readings agree); creator/owner SETTLED |

### The two readings of (a)

**Reading 1: A keeps the token (Gather Specimens, then Cutpurse). 18%.**
The token would enter under A's control; Gather Specimens makes that B's control; now it "would be created under an opponent's control", so Cutpurse becomes applicable and gives it back to A.

For it:
- 616.1f: "this process is repeated (taking into account only replacement or prevention effects that would now be applicable) until there are no more left to apply." 616.2: "A replacement or prevention effect can become applicable to an event as the result of another replacement or prevention effect that modifies the event."
- 701.7a defines creating as putting onto the battlefield ("put the specified number of tokens with the specified characteristics onto the battlefield"), so in plain English A then does create a token under B's control. And 616.1g only forbids choosing the inner effect *before* the outer one; it doesn't say in so many words that an outer effect can't become applicable afterwards.
- Crafty Cutpurse's own rulings (2018-01-19) speak of entering, not of creating: "The token would enter the battlefield under player A's control, so player B's effect affects it. Now that token would enter the battlefield under player B's control, so player A's effect affects it."
- The one direct answer found for this pair: Cranial Insertion, 2019-02-25, Nathan Long (signed as "Magic Rules NetRep" on the judge forum in 2017-18), https://www.cranial-insertion.com/article/2940 : "But now that your opponent would be getting tokens, the effect from your Cutpurse applies, and you steal the tokens back. We're out of replacement effects to apply (we don't apply the Specimens to the event again since it can only apply once per event), so the net result is that you end up with the tokens". No rule is cited and the create/enter distinction isn't mentioned; no correction was printed in the next three issues.

**Reading 2: B controls the token (only Gather Specimens applies). 82%.**
Cutpurse works on the *creation*, Gather Specimens on the *entry* contained in it. At the creation the token would be created under A's own control, so Cutpurse has nothing to replace; that stage is over when Gather Specimens changes the entry, and A is still the one creating the token.

For it:
- **Deciding source: an official ruling given six times, 2018 to 2026** (Divine Visitation 2018-10-05, Chatterfang 2021-06-18, Queen Allenal of Ruadach 2022-09-09, Stridehangar Automaton 2025-02-07, Draconic Visitor 2026-08-21, Holo-Engineer 2026-10-07): "If an effect changes under whose control a token would be **created**, that effect applies **before** Divine Visitation's effect applies. If an effect changes under whose control a token would **enter the battlefield**, that effect applies **after** Divine Visitation's effect **is able to be applied**." So once an entry-level control change is applied, the chance of a creation-level effect is gone. In the whole card pool the only card that changes under whose control a token would be created is Crafty Cutpurse, so the first sentence can only mean it; Gather Specimens is the only one of the second kind that isn't printed on the permanent itself (Xantcha, Pendant of Prosperity, Captive Audience, Abby).
- The same ruling explained with these two cards by name: Cranial Insertion, 2018-10-15, Callum Milne (forum moderator and judge), https://www.cranial-insertion.com/article/2813 : "there's a difference between an effect like Crafty Cutpurse, which changes under whose control the token is created, and an effect like Gather Specimens, which changes under whose control the token enters the battlefield. … When one effect wants to apply to the whole of an event and another wants to apply only to a component part, the effect that applies to the whole event must be applied first—this means that **no matter what, Gather Specimens will always be applied after Divine Visitation (or Crafty Cutpurse) has already been applied**." (Asked about Divine Visitation, not about A's own token.)
- 616.1g (616.1f until February 2022): "one replacement or prevention effect may apply to an event, and another may apply to an event contained within the first event. In this case, the second effect can't be chosen until after the first effect has been chosen." Its example: "entering the battlefield is an event contained within the event of creating a token".
- 701.7b, and why it was written: Guilds of Ravnica rules bulletin, Eli Shiffrin (rules manager), 2018-09-28, https://archive.ormos.uk/en/articles/feature/2018/09-28-guilds-of-ravnica-comprehensive-rules-changes : "We have a handful of rules that imply that creating a token and the token entering the battlefield are affected slightly differently with regard to replacement effects and continuous effects … This rule explicitly notes that replacement effects modifying the creation of tokens ignore continuous effects, while effects modifying how tokens enter the battlefield consider continuous effects."
- Gather Specimens doesn't change who creates the token (111.2: "The player who creates a token is its owner. The token enters the battlefield under that player's control."; judge blog, 2018-07-20, https://blogs.magicjudges.org/ftw/2018/07/20/m19-new-set-digest/ : "Effects like Crafty Cutpurse and Gather Specimens change which player controls the token, but not which player creates it.").
- The CR handles other two-level events in one direction too: 121.2a (the number of cards drawn "before considering any of the individual card draws. See rule 616.1g") and 120.4b-c (damage, then its results).
- Rules staff draw the same line elsewhere: Jess Dunks, 2026-01-22, https://bsky.app/profile/wotcjess.bsky.social/post/3mczprg3rds2m (Academy Manufactor before an entry-level copy effect: "It's a subtle distinction, but 616.1c is applying to replacement effects that cause an object entering to become a copy of something, not to creating a token that is already a copy of something as it enters.").

Against it: no official text names this pair in this order, and the ruling's "is able to be applied" is the only official wording that closes the earlier stage. An outer-level effect can become applicable late when the inner effect makes a *new* larger instruction (Thought Reflection turning one draw into "draw two cards", then Alms Collector: same Cranial Insertion issue 2813); Gather Specimens makes no new creation, it only changes the entry.

### (b), under both readings
B would create the token under B's control: Cutpurse applies (created under A's control). It would then enter under A's control, an opponent of B: Gather Specimens applies (enters under B's control). Cutpurse has had its "one opportunity to affect an event or any modified events that may replace that event" (614.5). Both cards' rulings give the same result for two copies of themselves in a two-player game ("Each replacement effect has now been used, so the token will enter the battlefield under player A's control", Cutpurse 2018-01-19; Gather Specimens 2008-10-01).

### (c) Creator and owner: SETTLED (97%)
- **Deciding source:** Core Set 2019 rules bulletin, Eli Shiffrin, 2018-07-06, on 110.5a (now 111.2), https://archive.ormos.uk/en/articles/feature/2018/07-06-core-set-2019-comprehensive-rules-changes : "Up until now, the owner of a token has been the player under whose control it entered the battlefield. … Now, **the owner of a token is the player who created it, no matter what Crafty Cutpurse says.**"
- Rulings: Xantcha 2018-07-13 ("the player who creates the token is its owner, not the player under whose control it enters the battlefield. This is a change from previous rules."); Magus of the Bridge 2021-06-18 ("…in some weird cases, different than the player under whose control it entered the battlefield"); Chatterfang 2025-01-24 ("nor do you have to be the one creating the tokens for Chatterfang's ability to apply. As long as the tokens are being created under your control…").
- Simon Matthee (retired judge), 2026-08-20, https://blogs.magicjudges.org/nametherule/pra-sos/ : "if Nona has resolved Crafty Cutpurse's triggered ability earlier in the turn and Alex creates a token, Alex is that token's owner, although she never controls it."
- Contrary-looking rulings: Peregrin Took 2023-06-16, Quina 2025-06-06, Donatello, the Brains 2026-01-27 ("you do have to be the one creating the tokens"). Their Oracle text says "created under your control"; Chatterfang's ruling with the same mistake was corrected on 2025-01-24, and Matthee (2026-03-19, https://blogs.magicjudges.org/nametherule/uub-tmt/) calls these three incorrect. (Worldwalker Helm's, 2024-04-12, fits its different Oracle text.) Rulings before July 2018 that give the token to "the player under whose control it entered" (Homeward Path, Chaos Warp 2011-09-22; Gruul Charm 2013-01-24; The Great Aurora 2015-06-22) are outdated.

### What changed between the rulings
"Create" became a keyword action with Kaladesh (2016-09); the contained-event rule (now 616.1g) came with Amonkhet (bulletin 2017-04-28, for Vizier of Many Faces and Anointed Procession); 614.16 with Ixalan (2017-09-28: Doubling Season also sees tokens made by replacement effects; it says nothing on control); Cutpurse's rulings 2018-01-19; ownership moved to the creator with Core Set 2019 (2018-07); the create/enter rule 701.7b and the ruling family with Guilds of Ravnica (2018-09/10). So Cutpurse's own rulings are older than the two changes that matter most.

### Test situation
Raise the Alarm (two 1/1 Soldiers), A's Cutpurse trigger and B's Gather Specimens both resolved this turn, in either order (order of resolution is irrelevant).
- Cast by A: reading 2, B controls 2 Soldiers owned by A (Homeward Path then gives both to A); reading 1, A controls 2.
- Cast by B: B controls and owns 2.
- Officially settled check of the same mechanism: A casts Raise the Alarm, B has resolved Gather Specimens and controls Divine Visitation: B gets two 1/1 Soldiers, not Angels.

## E2 (id 156): does a revealed companion stay revealed?

**Verdict: LIKELY that it stays revealed to all players for as long as it's outside the game (88%); shown only before the game, and again when it's put into the hand for {3}: 12%.**
The CR doesn't say how long this reveal lasts. An official ruling says it lasts at least until the game begins, and Wizards' own Japanese version of that ruling says it goes on after that.

So an opponent does know whether a wish took the companion: either the revealed card has left the place outside the game, or it's still there. If it's still there, they know only that the card taken was *not* the companion.

### Reading 1: it stays revealed (88%)

- **Deciding source: the Ikoria release notes**, compiled by Eli Shiffrin (rules manager), 2020-04-10, https://magic.wizards.com/en/news/feature/ikoria-lair-behemoths-and-commander-2020-edition-release-notes-2020-04-10 = the ruling of 2020-04-17 on nine of the ten Ikoria companions (Jegantha's list in the data lacks it), given again unchanged on 2024-11-08 (Lutri, Pauper Otter), i.e. after the last change of 103.2b (Unfinity, October 2022): "Before shuffling your deck to become your library, you may reveal one card from outside the game to be your companion if your starting deck meets the requirements of the companion ability. You can't reveal more than one. **It remains revealed outside the game as the game begins.**" Shuffling, opening hands and mulligans lie between the reveal and the beginning of the game, so this isn't the "brief time" of 701.20a, and no text says that the reveal ends there.
- **What "as the game begins" means: the same document in Wizards' own translations** (Word files linked from that page, https://media.wizards.com/2020/downloads/IKO_Release_Notes/ ; the Japanese one also at https://mtg-jp.com/gameplay/rules/docs/0033948/ ). None of the ten says "until the game begins". The Japanese goes clearly past the beginning of the game; Chinese, German and Spanish lean the same way; French, Italian, Portuguese, Russian and Korean are as literal as the English and add nothing:
  - Japanese (JP_MTGIKO_FAQ_20200306_releasedatemod.docx): 「ゲームが始まっても、それはゲームの外部にあり公開されたままである。」 = "**Even once the game has begun**, it is outside the game and stays revealed."
  - Simplified Chinese (CS_…20200309): 「游戏开始时，该牌会以已展示的状态持续位于游戏外。」 = "When the game begins, that card continues to be outside the game in the revealed state." Traditional Chinese the same.
  - German (DE_…20200306): "Sie bleibt aufgedeckt außerhalb der Partie, sowie die Partie beginnt." = "It stays face up outside the game as soon as the game begins"; the act of revealing is a different word there ("offen vorzeigen").
  - Spanish: "Permanece mostrada fuera del juego en cuanto empieza el juego." Italian: "All'inizio della partita, resta rivelata al di fuori della partita." French: "Elle reste révélée à l'extérieur de la partie au moment où la partie commence." Portuguese, Russian and Korean: the same words as the English.
  - (My translations into English. The English text is the original; the translations show how Wizards' translators understood it.)
- The next ruling (2020-06-01, 2024-11-08): "If you reveal a companion outside the game, **for as long as it remains there**, you may pay {3} any time you could cast a sorcery…".
- 701.20a, second sentence: "If an effect causes a card to be revealed, it remains revealed for as long as necessary to complete the parts of the effect that card is relevant to". The companion ability has a part that stays open all game (702.139a: "Once during the game … you may pay {3} and put that card into your hand"). My inference; no source draws it.
- No rule has the companion shown again when {3} is paid: 702.139a and 116.2g say only "put that card into your hand" / "put that card from outside the game into their hand". If the first reveal had ended, opponents couldn't check that the card taken is the companion; if it lasts, they can. My inference too. (So the question's "and again when it's put into the hand" has no rule behind it.)
- Wizards' helper card "Companion" (Ikoria token slot, tiko #13, 2020-04-24; text in data/oracle_cards.jsonl.gz): "As each game begins, you can place one card with companion here if your starting deck meets its condition. You may cast it once from here." So the card lies on a marked place during the game and isn't put back among the face-down sideboard cards. A play aid, not a rule; it doesn't say "face up"; outdated on casting.
- Purpose, Mark Rosewater (head designer), 2020-05-18, https://archive.ormos.uk/en/articles/makingmagic/2020/05-18-more-odds-ends-ikoria : "we wanted the companion requirement to be something the opponent could monitor as you played the deck".
- Low standing: Tanner Bromer (a player who says judges were asked), 2020-04-20, https://goodgriefgames.wordpress.com/2020/04/20/rules-lawyer-companion/ : "you must keep it visible for the duration of the game"; unsigned explainer, https://www.tabletopmeta.com/blog/mtg-companion-explained : "it stays revealed".

### Reading 2: it's only shown then (12%)

- 701.20a: "To reveal a card, show that card to all players for a brief time." 103.2b adds only "The revealed card remains **outside the game**", not "remains revealed".
- Where a reveal lasts, the CR says so: 103.2d and 123.2c for sticker sheets ("those sticker sheets remain revealed"), 103.6b ("The card remains revealed until the first turn begins"), 702.49b (ninjutsu), 702.57b (forecast), 702.94b (miracle). The sticker rule came in the same update (Unfinity, October 2022) that gave 103.2b its last sentence, so the difference was in front of the editors. No version of 103.2b/103.1b or 702.139a ever said that the companion stays revealed (histories: https://api.academyruins.com/cr/trace/103.2b and /702.139a).
- Strictly, the English ruling covers only the moment the game begins. The mechanics article (Matt Tabak, 2020-04-02, https://magic.wizards.com/en/news/feature/ikoria-lair-behemoths-mechanics-2020-04-02 ) says only "Just before the game begins, reveal your chosen companion to all players."
- The rules bulletins of 2020-04-10, 2020-06-23 and 2022-10-18, the banned-list announcement of 2020-06-01 that changed the mechanic, and the ten bulletins I read from April 2025 to November 2026 say nothing on it.

Why this weighs less: 701.20a's "brief time" is the default for reveals, and the ruling departs from it expressly ("remains revealed"). The CR's silence is a gap, not a contrary statement.

### What 400.11 adds
"Outside the game is not a zone" (400.11), so the rule on public and hidden zones (400.2) decides nothing either way; sideboard cards are outside the game (400.11a). Players have no right to look at an opponent's cards there: 724.4 ("If information about cards outside the game would be visible to the player being controlled, it's visible only to that player") and rulings such as Mindslaver's ("Controlling a player doesn't allow you to look at that player's sideboard"). So if the reveal didn't last, opponents could not check the companion later. Nothing stops a wish from taking the companion like any other card its owner has outside the game; then {3} can't be paid for it any more, because it no longer "remains there".

### Tournament policy (policy, not rules)
- MTR, effective 2026-02-27, https://media.wizards.com/ContentResources/WPN/MTG_MTR_2026_Feb27_EN.pdf : 2.3 step 4 (since 2023-11-13) "If a companion is being used, it is **noted**. After the first game, the companion does not need to be noted again; it is assumed to be in use until rescinded." 3.16: "Before each game begins, players must present their sideboard (if any) face down." (no exception for the companion). 4.1, free information: "Details of current game actions and past game actions that still affect the game state", so which card is the companion may be asked at any time.
- Toby Elliott (tournament policy), 2023-11-13, https://blogs.magicjudges.org/telliott/2023/11/13/policy-update-for-lost-caverns-of-ixalan/ : "Basically, once you present one, you're good for the match unless you want to change that."
- None of it says whether the card lies face up during the game. It neither supports nor contradicts reading 1.

### Wishes
Mastermind's Acquisition ("Put a card you own from outside the game into your hand.") and Death Wish ("You may put a card you own from outside the game into your hand. You lose half your life, rounded up.") reveal nothing, unlike Karn, the Great Creator or Granted ("You may reveal …"). Under both readings everyone knows which card was *chosen* as the companion; the readings differ only on whether opponents see it leave.

### Test situation
Player A (legal deck) reveals Lurrus of the Dream-Den as companion; Duress is also outside the game. A resolves Mastermind's Acquisition's second mode (or Death Wish).
- A takes Lurrus. Reading 1: B is shown Lurrus outside the game before, and no longer after, so B knows the new card in A's hand is Lurrus. Reading 2: B knows only that one unknown card came from outside the game.
- A takes Duress. Reading 1: B still sees Lurrus outside the game and so knows the new card isn't Lurrus, but not what it is; A may still pay {3}. Reading 2: B can't tell this case from the first.
- Without a wish: at any point of the game before {3} is paid, B's view of the game shows Lurrus as a revealed card outside the game (reading 1), or doesn't (reading 2).

### Searched without result
No post by Wizards' rules staff (Bluesky feeds of Jess Dunks, Matt Tabak and Eric Levine read; the new official Magic Rules Blog has two posts, neither on this), no judge-forum thread, no Cranial Insertion answer, nothing in Simon Matthee's "The Name of the Rule", the judge blogs' rules sites, the annotated MTR, mtg.wiki, or the Commander Rules Committee's 2020-04-20 update.

## Refused, blocked or left alone
- The session's permission check refused one command: running archive.ormos.uk's own search library outside a browser. Not tried again or another way; I read the archive's ordinary listing pages.
- Stack Exchange's API stopped answering after two queries (limit for this address); not used further.
- robots.txt names ClaudeBot: cards.scryfall.io (so the helper card's picture wasn't viewed, only its text in the local data) and themanagrove.com. Both left alone.
- web.archive.org: no connection. Wizards' pages for three old bulletins are gone (404) and were read in archive.ormos.uk.
- Web-search results showed the titles of a few issues of other Magic programs. None was opened or used.
