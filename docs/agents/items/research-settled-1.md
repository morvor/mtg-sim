# research-settled-1: how a permanent enters, and moves that are one move

Settled from evidence on Dec 23 under the user's delegation ("Do as much as possible yourself"); none goes against an answer of theirs. For each: read the case in
docs/agents/reports/online-research-dec23-2/skeptic_3.md (it wins over the `out_` files; then `arch_1.md`), implement the "cleaner form" it gives, and set the register entry to decided, with "Settled
from outside sources, Dec 23" and the sources (URL, date, author and standing) in its Why.
1. **1c, rows 14 and 108:** work out the whole entry with every permanent still where it is; sacrifices, returns and the like happen only as the permanent enters (Milne, Jan 6, 2017,
   https://apps.magicjudges.org/forum/topic/31843/). Thromok devouring Corpsejack Menace gets doubled counters; Rescuer Sphinx returning Metallic Mimic gets the Mimic's counter. Also the Kalitas half: when
   Thalia, Heretic Cathar dies alone to Kalitas the Zombie enters tapped (`open_batch_statics` skips events that happen alone). The user's Nov 20 entry `simultaneous-entries-ordered-by-controller` stands, but
   three examples written into it flip (Thief of Blood with Master Biomancer, Ixidron with Clone, Sutured Ghoul with Golgari Grave-Troll): check each against its card's rulings, and list them in the report.
2. **2b, row 90:** what is already settled about how a permanent enters (tapped, a copy, counters, controller) survives an "instead" of its own (Mox Diamond, Lotus Vale, Heart of Yavimaya; Vesuva copying
   Lotus Vale). The player still orders "enters tapped" against "enters untapped". engine-fixes-dec23-2 may already have fixed the Vesuva part: merge first. Lotus Vale with too few lands waits for the user.
3. **4a, `entering-counter-modifiers-after-enters-with`:** the controller orders counter modifiers among the "enters with" effects (Thing in the Ice with Master Biomancer and Doubling Season: 4 and 4 is
   possible; Spike Feeder, Master Biomancer and an opponent's Vorinclex: 3). Quote CR 616.1g and why it doesn't forbid this. Hardened Scales' extra counter with tribute (row 22) stays as it is: the user decides.
4. **3a, row 91:** "put that card there and the rest here" with one verb is one move of all the cards at once (Oath of Druids with Dragon Breath triggers); a repeated verb (Gamekeeper, Avenging Druid) or a
   separate sentence is two. About 252 cards: compile it in one place, and test each wording. This also keeps `dig_steps.rs`'s cards from being shuffled away.
Reviewer at effort max. Re-sweep the cards touched (`--names`, --threads 2): the 252 included. Land in chunks, one per point. Notify.
