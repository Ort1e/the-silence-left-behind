# Changelog

What changed for players, newest first. Every change a player can see adds a line under `Unreleased`;
the releaser (`crates/releaser`) turns that section into the next version and uses it as the GitHub release notes.

A line goes under its category, kept in this order and written only when it has lines: `### Content` (new things to
play), `### Changes` (balance, rules, interface), `### Bug fixes`, `### Technical`. Releases before 1.5.0 have none.
A release's first bullet, above the categories, sums it up; the game shows it under the title.

## Unreleased

## 1.11.2 - 2027-01-01

### Changes

- The start menu is reworked: the title stays on top, the buttons move to the left, and a large shelf of books stands on the right, the whole room in a warm, dusty light.
- Gear, Collection and Help are now books on that shelf, joined by a new one for the powers and the relics, which leave the Collection. Each has its own leather, size and gilt bands; the one you point at rises, and a badge marks what you have not looked at yet.
- A book slides off the shelf and opens on its cover, then a contents spread; turn its pages with Left and Right. Each side of a page scrolls on its own. With reduced motion, everything is just there.
- The help has a double page per section. Opened during a run or a fight, it skips its cover and returns to the section you read last.
- You now choose your starting gear: click found pieces in the Gear book, one per slot. A run begins with exactly those; the random starting offer is gone.
- Closing the game in the middle of a reward or an event no longer loses the run: it resumes where it was.

### Bug fixes

- An attack whose target changed while it waited (a special summon during the declaration, for example) is declared again instead of being lost; not redeclared, it still counts as the monster's attack this turn.
- Special summoning from the deck or the graveyard now asks the battle position, attack or defense, when it resolves.

### Technical

- Internal cleanup of how a run's steps are played and saved.

## 1.11.1-beta - 2026-12-30

### Changes

- The campfire is now the Meditation spot.
- The card words in the help are in alphabetical order.
- Gear has its own screen in the start menu: each traveler's pieces by slot, with how tempered each one is.
- The Traveler button (T) is on every screen of a run, fights included: see your stats, gear and branches at any time.
- A piece of gear on offer says what you wear in its place.
- A mark shows where something new waits in Gear and in the Collection.
- The start menu is sorted, menu buttons have icons, and Reset progression moved to Options.
- The branches of your powers are now called Branches, and the Powers screen leads to them.
- The end of the tutorial now says which card of your deck finishes a fight.
- The boss of the first biome is a real test now, and it calls for help with a card you can destroy.
- Enemies on the first road start with much less life. The boss at the end of it keeps all of its own.
- In the first biome, enemies met before the chest keep to their opening cards.
- Lychgate's starter deck hits harder, and its trap now takes the attacker down.
- Dirgewrought's starter deck has more fighters and less recycling: an easier first road.

### Bug fixes

- A card that activates is now shown on the left, even with the pointer resting on another card.
- The bar on top of a fight shows the floor again, and a boss's life shows where its next act begins.
- A drawn curse no longer takes both your draw and your Normal Summon.
- "Once per turn" now holds everywhere it is written: a second copy no longer repeats an effect on summon, and Evening Verse is saved from destruction only once a turn.
- Using one "once per turn" effect of a card no longer uses up its other one.

## 1.11.0-beta - 2026-12-29

*Carried From Home*

- The road becomes your own: your traveler grows, wears what they carried from home, and keeps it from one run to the next.

### Content

- Your traveler grows during a run: winning fights gives points to place in Vigor, Focus or Memory.
- Each power now has two branches that change what it does, opened by your traveler's points and gear.
- Your traveler can wear gear: a tool, a garb and a token, found on bosses and at the Reminder, swapped between fights or sold. Some pieces are stronger together.
- Enemies grow stronger along the road, and the map shows how much before you choose your path.
- Elite fights: harder, marked on the map, and not always possible to walk around. An elite wears a piece of gear and uses it against you; beat it and the piece is yours.
- Rare pieces of gear change how a fight goes, and each Doctrine has a set of its own.
- Each traveler now keeps a binder: every piece of gear shown to them stays in it for good, and can be read in the Collection.
- A new run can set out with a piece from the binder.
- Beat a boss to temper what you wear: the piece is stronger for good.
- Winning opens a harder difficulty level for that traveler, chosen as you set out.

### Changes

- A new run now asks who sets out: each traveler has a portrait, their Doctrine and their best run. In a new save, a second one joins after your first run.
- Phones and touch screens are no longer supported: play with a mouse and keyboard, or a controller.
- In a fight, questions and what is happening are now written on the right, so the card you read on the left stays whole. A card activating from the board appears there at once instead of flying.
- In a fight, the last card you pointed at stays on the left until you point at another (Esc or right click closes it). A long text scrolls, with the mouse wheel too, instead of getting smaller.
- In a fight, a card you read is now shown whole, with its picture and numbers, above its text. A card being activated is read in that same place on the left.
- Cards you can play from your graveyard or another pile are now as large as your hand, on their own tray named after the pile, clearly apart from your hand.
- Until their artwork arrives, your cards are easier to tell apart: each has its own picture, in its family's color, with a small mark that says what it does.

## 1.10.0 - 2026-12-28

*Dress Rehearsal*

- A full run-through before the final act: effects that answer each other, events that take a turn, and new relics to build around.

### Content

- Many new relics, for every Doctrine and for none: some are small helps, a few change how your run plays. Some can only be found in one event.
- Quick-play spells, a new kind of card: use one from your hand in your turn, even in answer, or set it to answer in the enemy's turn.
- New Moon, for every Doctrine: turn a monster face-down, and it loses everything that affected it.
- A trap for every Doctrine that silences a monster for as long as it stays face-up. Beware: it can be used on yours.
- Events are reworked, with new ones in both biomes: some go on over several screens, some ask you to take a chance, and some leave you with a new curse.
- Mirror Bot, at events, is more careful with its life when its cards ask for it.

### Changes

- The classes are called Doctrines everywhere.
- The patch notes are one list you scroll, without pages.
- Dirgewrought Powers are unlocked by wins in a new order. What you already unlocked stays yours.
- Requiem can no longer be used when you have no banished card to take back.
- Interlude can also set a trap from your graveyard.
- Winning a run now also brings back a few memories of the Doctrine you played: its card texts are revealed in order, a little more of the story each time.
- The end of a run, and a few events, now say a little more about the road you are on.
- You now choose which Power a fight starts on, from the Powers screen. It is no longer drawn at random.
- Chests can now hold relics of no Doctrine, and several old relics are stronger.
- Relic texts are rewritten to say more clearly when they act.
- The Tuning Fork now makes your erosions deeper instead of cheaper.
- The map has a new look and now scrolls, opening on where you stand; only the fights you can pick next and the boss are named on it. The chest and the Reminder have new icons.
- Important moments now have their own scene: a boss's entrance, the end of a fight or a run, rests, chests, the Reminder and card rewards.
- Events have a new screen: each one has its own scene, choices are cards that show what they cost and give, and a roll is played out before your eyes.
- A face-down monster you have already seen stays readable, and a mark on the card tells when a monster is face-down or negated.
- Effects now form a chain of any length: each side can answer the last effect until both pass, then they resolve from the last to the first.
- When several of your effects trigger together, you choose their order. They wait for the current chain to end.
- An effect still resolves if its monster leaves the field after activating it: only a negation stops it.
- From its second effect, a chain numbers each card and resolves one number at a time; the fight log writes the same numbers.
- A few starting cards of both Doctrines hit a little harder or softer, to bring their runs closer.
- Mirror Bot gives up a card of its deck only when it is clearly bad for it, or a curse.
- Mirror Bot's runs are not compared with those of earlier versions.
- Card texts have a new layout: each effect says when it happens, then what it costs and what it does, on its own lines.
- Words with a meaning of their own are marked in card texts and in the help: point at one, or tap it, to read what it means. Right click a card (or press I, or hold your finger on it) to keep its text open.
- A card stays on the right of the board while its effect resolves, long enough to be read, traps and monster effects included.
- Pointing at a monster shows its ATK and DEF, and on the field what acts on it, with the card each effect comes from.
- The tutorial is new: a longer first fight that explains each part of the board and shows how a Cortege monster fetches your key card and pays for your big attacker.
- Anonymous analytics now send a random ID, renewed when cards or enemies change, so that one player can't pass for many. If you had accepted them, the game asks you again.
- The browser version always opens at its https address. Progress made at the http address stays there and does not follow.
- The end of a fight in a run is a single screen that says whether you won or lost and what comes next; the board is still one button away.

### Bug fixes

- The buttons of a menu row are all the same height, even when one label takes two lines.
- The collection's powers and relics are readable again: larger text, and the page scrolls.
- The run menu says "Powers" instead of "Inventory", and no longer repeats what the top bar already shows.
- The map legend no longer runs out of its box.
- Anonymous analytics count a lost run once, and also arrive from the browser version on other sites. The question now lists everything that is sent.
- A run changed by the console no longer enters the run history when it is lost or given up.
- A long report with lines of "===" is no longer refused.
- A monster that tags in now always comes from the cards its side plays from at that moment, never from later ones.
- With the relic that copies the cards you add, a Vestige is copied whenever there is room, also after you removed one.

### Technical

- Behind the scenes: the dev Workshop is reorganized around a home page that shows what needs doing, with nothing to see in play.

## 1.9.0 - 2026-12-23

*Intermission*

- A break between two acts: a stop on the map where memory shards buy what you need, and a new run to race every day.

### Content

- The Reminder, a new stop on the map: spend memory shards, won in fights, on cards, a relic, or the removal of a card.
- Rare cards no Doctrine owns, to answer what is across the field: for sale at the Reminder, and offered by some events.
- A daily run: the same seed and class for everyone each day (UTC), raced against Mirror Bot, with a result line to copy.

### Changes

- Some events now give memory shards in place of Life.
- Each climb is two floors longer, with more fights on the way; enemies stay gentler a floor longer.
- On a phone, no text is smaller than 11 px on screen and buttons are as tall as a finger needs (44 px).
- Lychgate's starting deck finds its Threshold more reliably: a new card searches a spell when banished, with more Lintels and fewer Wicks.
- Lychgate: Wick hits less hard and costs more life to come back; Hasp and Lintel hit harder.
- On a phone, card offers and your deck show whole cards: hold one to read it.
- On a phone, the map, start menu, collection, options and main buttons fit the screen better, and the long-press tip waits for your first fight.
- Lychgate's Ossuary is now a Rare card.
- Each Doctrine has a new trap, for you and for the enemy that plays your Doctrine.
- Bug reports now include the window size and the cards the screen offers.
- A few enemies' cards were reworked so their fights escalate more clearly.
- The opening pools of the Burrowers and the Lychgate enemy hold, negate and return fewer cards: that pressure now arrives later in the fight, not in the first turns.
- Mirror Bot shops at the Reminder.
- Mirror Bot no longer plays a card that would shuffle nothing back into its deck. Its runs are not compared with those of earlier versions.

### Bug fixes

- Card offers: at some window sizes the words under one card shrank to tiny text; they keep their size now.
- A report the server refuses now shows the server's reason, not just the status code.
- Downloaded versions: the help's "Show me" buttons are there, as in the web version.

### Technical

- Tests no longer use a clock or a timeout: they play the same on any machine.
- A developer study of card interactions (`devtools lab`).

## 1.8.0 - 2026-12-20

*From the Wings*

### Content

- Two new enemies wait in the Old Theater. One weeps over its own dead; the other feeds you your lines until your deck runs out. Some of their cards send cards from the top of a deck to the graveyard ("milled"), and some of them act every turn.
- Two new events in the Old Theater, and the last Deep Forest events leave it.

### Changes

- A boss fight opens with a title card: the boss's name beside a crowned skull, and a sting. A boss that plays several acts tells how many.
- The Flooded Pit's banished fish cannot return on the turn they are banished, its Rising Water gives +200 ATK, and its Current trap is available from the second pool on.
- The Flooded Pit's banished fish no longer come back at once: their owner chooses when to call them back, its herald can answer your moves with a return, and one of its traps now answers your attacks by summoning. Its spells cost one of its own fish banished from the graveyard.
- The help explains more: the graveyard, powers, fatigue, the run, and what happens when two monsters in attack position fight. On a phone its sections sit in two columns. A last section explains the words on the cards, and a `?` next to the response question and the hand limit opens the help on the matching section. A "Show me" button next to a rule sets up its board on the fight screen and guides you through the moves, then lets you try two of your own, with a line saying what you have just seen. Help sections now scroll instead of shrinking their text, and the two kinds of Quick are told apart in the card words.
- The journal has a console under it (wide windows, with a keyboard): type `help` for the commands. They can win a fight, add a card to the deck or unlock everything. A run that uses one is marked as cheated and unlocks, reveals and records nothing. The old "Win now", "Single fight" and "Unlock all" buttons are gone: they are commands now.
- On a wide window the fight's question and the help's "Show me" instructions now sit in a larger panel on the left, where the card preview shows when you point at a card; the buttons stay in the middle. In a "Show me" your moves are animated like in any fight, and a rule that forbids a move invites you to try it. The Cancel button of a card you hold now stands beside the card, no longer alone in the middle bar. In a "Show me", trying the move a rule forbids now tells you it is not allowed, and why.
- A short guided first fight is offered at the first "New run": it teaches one move at a time, you can skip it at any step, and replay it from the menu or the help.
- With your permission, an anonymous balance report can be sent after each run: the cards offered and picked, relics, deck, fights and their outcome, and your local winrate tier — no name, no identifier. It is asked once at the menu and can be changed in Options; a failed send stays on your device and is retried later.
- Options now shows one line per setting: a setting chosen among several values shows its current value, and a click opens its choice list to pick from.
- The journal and its console (key L) open on every screen now, not only during a run: the commands can be run from the menu too.

### Bug fixes

- Text now appears at its fitted size instead of visibly shrinking after a screen opens.
- Boss title cards keep their text inside the badge at every text size.
- The French tutorial now translates the guided action names, and Options scrolls instead of splitting its settings into pages.
- Resetting progression now asks for anonymous-analytics consent again, while keeping the other settings.
- The analytics consent prompt no longer overlaps the game title; its text and buttons have separate space on wide and phone screens.

## 1.7.1 - 2026-12-18

### Bug fixes

- The patch notes show a scroll bar when a page is longer than the window at a larger text size.

## 1.7.0 - 2026-12-18

*The Second Act*

### Content

- New foes in the second biome, and new events there.
- Some foes now take cards from the top of your deck: an empty deck hurts.
- A few foes have more traps and spells to set against you.
- A new event in the Deep Forest offers a Rare card of your class in exchange for a curse: a card that must be played the moment you draw it. A rest site swap or an event can get rid of it.

### Changes

- The Vestiges now go by that one name everywhere, in the help too.
- "Make a report" now has a Send button: your report goes straight to me, no account needed. You can add your own words to it (up to 1500 characters, on a computer).
- Text no longer overlaps or gets cut: with the larger text sizes, buttons, bars and titles shrink their words to fit, and the phase list, the question bar and the side buttons of a fight keep clear of one another.
- A card you play flies straight to its zone, without a detour to the right. Spells that don't stay on the board are still shown there.
- Boss fights open with a title card, announce each act with a banner and a sound, mark the acts on the boss's life bar, and have their own light.
- The Tragedy now plays two monsters a turn, and the Headliners' extras call each other.
- Rare cards are harder to find in card rewards.
- Some defensive monsters now destroy the first monster that attacks them, once while face-up.
- A fight whose opening hand has no monster you can summon without a tribute deals you a new hand, once.
- Evening Verse is a little weaker: less attack, and its on-summon effect now costs one of its materials.
- Card pickers (rewards, upgrades, swaps, removals) now show a highlight border and a check mark badge on the cards you selected.
- Card swaps at campfires and events now keep the same offer for a card if you go back and pick it again.
- Enemies in the first half of each biome (below the chest) start at 80% of their life points.
- The Tragedy fights harder in every act, and an enemy field spell now acts the moment it is played.
- Monsters of the second biome hit harder.
- Bosses move to their next act or phase as they lose life, not only as turns pass.
- Foes of the second biome bring out their strongest cards sooner: their turn line tells which of their turns they come from.
- Downbeat no longer costs a banish: it negates the attack and destroys the attacker.
- Swell also answers an enemy spell, and now really destroys the monster whose effect it negates. Shut Gate is removed from Lychgate, its least useful trap.
- Lychgate's Keeper is easier to bring out (one tribute, 2400 ATK / 2000 DEF, cheaper life costs), Lintel needs no tribute, and the Ossuary's life cost is lower.
- Behind the scenes: the dev Workshop edits enemies, classes, biomes and events in fields, with nothing to see in play.

### Technical

- The workshop's Devtools tab runs the devtools commands from a form built from `devtools::spec`: commands listed by stage, values checked before Run, jobs with progress, Cancel, Rerun and their output; the workshop links every name to its page, has one verb per action and saves with Ctrl+S; `workshop shot <out.png>` saves a picture of the window.
- Internal restructuring of the code, with nothing to see in play.
- The workshop's "Clear finished" also hides the finished jobs of the watched folders (their files stay).
- `matchups` and `sweep` play their fights on every core (about 3x faster with the planner bot, same numbers), take `--threads`, and keep their fights per enemy and stage: a second run, or one after an edit, only replays what changed.

## 1.6.1 - 2026-12-11

### Changes

- The patch notes scroll (wheel or finger) when a page is too long for the window. Click the seed in a fight to copy it.

### Bug fixes

- Cards with a picture no longer show a dark gap between the attack and defense boxes: the picture goes on under it.

## 1.6.0 - 2026-12-11

*Oui, UI !*

- A new look on every screen: new card artwork, a bigger and easier fight, and one frame for all the menus, with Back at the bottom left.

### Changes

- Options: the sound has the same level boxes as the music, without the − and + buttons.
- The web version has the background music too, loaded after your first click so the page still opens fast.
- Cards have new artwork: a gold and green frame with the name on top, attack and defense at the bottom; cards without attack and defense (spells, traps) have the frame without the empty boxes. Small cards keep a plain frame so they stay readable. A first hand-drawn illustration is in, more to come.
- Cards are easier to read: bigger on the board, names and numbers in bold, long names on two lines, and a card you point at shows whole and big with its text.
- The collection shows every card whole, and an enemy's page shows only the cards it can actually play.
- Cards in a fight carry a small ringed mark for what you can do with them (attack, play, choose, chosen), not only a glow.
- A monster in defense lies on its side at full size. Piles are compact buttons, and an opened graveyard, banished pile or deck spreads over the board.
- The fight has the run bar on top, with the deck, log, help and menu buttons. The map, events, campfires, chests, rewards, the deck, the log, the guide, help, the records and the collection use the same frame.
- Esc, B, Start and M work the same on every screen of a run, and abandoning a run asks first. Sound is no longer on M: it is in the run menu, Options and the controller's left stick click.
- The run menu lists your relics, and the relics button of the run bar opens them with their text.
- At a rest site you can swap a card for one of three others of the same rarity, instead of removing one.
- At a chest you can leave the relic behind: Take it, or Leave it.
- Options has two pages, turned with Previous and Next. It has a Motion option (Reduced keeps still what shakes or pulses), a Colors option (Colorblind), a text size option, and its own music volume.
- A slow, mysterious music loops in the background, and the sounds are now recorded effects instead of beeps.
- A Credits screen, next to Help, lists who made the game and what it uses.
- A "Preparing the cards…" message shows when the game starts and after a language change, while the cards are built.
- The patch notes scroll (wheel or finger) when a page is too long for the window. Click the seed in a fight to copy it.
- Clicking outside an opened graveyard, banished pile or deck closes it. On a phone and on wide screens, held cards and very long names fit their frame.

### Bug fixes

- Collection: the page list now fits above Back with all the classes.
- The error message (for example a refused seed) now sits above the bottom buttons and stays on screen on phones.
- Cards with a picture no longer show a dark gap between the attack and defense boxes: the picture goes on under it.
- The collection's hint line no longer runs over the top of the card grid on desktop.

### Technical

- More tests: `check` on `rules.ron` and win conditions, the collection's enemy pages, the rest-site tests of the session follow the card swap.
- `check` refuses a win condition in an enemy's early pools (Uncommon from pool 2, Rare in pool 3 only); the Dirgewrought mirror follows it.
- Layer levels of the interface are named in one place, and the screens ignore clicks on list places that are gone.
- The parts of the coming interface (bars, buttons by role, lists, tabs, pages, dialogs), each tested in both screen sizes.
- One test opens every screen, overlay and fight state on a wide screen and a phone, in English and French, and checks its buttons, texts, way back and controller paths.

## 1.5.1 - 2026-12-09

### Bug fixes

- On a phone, the report screen's text no longer runs over its buttons, and End turn no longer covers the piles.
- A card with a long name now shrinks it to fit, instead of running past the card.

### Technical

- A test lays the phone's screens out for real and fails if a button covers another or a text leaves its box.

## 1.5.0 - 2026-12-09

*The Curtain Rises*

### Content

- The run goes on past the Deep Forest: the Old Theater opens, with its own boss, enemies and events.
- A new set of cards for the second Doctrine, about paying and recovering life.

### Changes

- The report screen shows the project page and has a button that copies the report and opens a new issue there.
- Updates now have a name, shown on the menu and in the patch notes.
- Update names are also written in French.
- Balance: Dirgewrought's Evening Verse protects itself once per turn. Lychgate's answers to big monsters are stronger.
- A monster picked as a tribute shows a badge with its pick order ("1/2", "2/2"); hover it to see the cross that takes the pick back. When there is no choice, the monsters about to be sacrificed show it too while you confirm the summon.
- New Inventory on the map: your deck and your powers. Equipped powers now stay from fight to fight, instead of being asked before each one.
- A "Change powers" button in a fight lets you pick your powers again until your first move.
- Card text now says what "defense position" means: the monster guards and does not attack.
- A fight starts on the power you ended the last one on, instead of a random one.
- Summoning a high-level monster no longer sacrifices on the last click: choose the monsters, then confirm, and click a chosen one again (or cancel) to take it back. The prompt says how many are chosen.

### Technical

- The planner bot's simulations run about a third faster, and `picks` also measures relics and powers.
- The repository is tidied for a future open-source release: licenses, a contributing guide, a docs index.

## 1.4.0 - 2026-12-08

- Mirror Bot plays every run's seed beside you, with the same offers and its own choices; your run counts as usual. A new Records screen lists your runs. Turn on "Mirror Bot in the records" in the options to compare how far you both got, with badges.
- From a record you can watch Mirror Bot play its whole run, with pause, speed and skip fight.
- A record shows the route you took, and Mirror Bot's: pick a stop on the map to see what was gained, removed or lost there.
- From a fight on your route you can play it again for practice; from one on Mirror Bot's, watch how it played it.
- A seed now offers the same cards, relics and events at the same place on the map, whatever path led there, with or without Mirror Bot. Who goes first is drawn for each fight instead of alternating.
- Opening Tools on the map or between fights no longer shows the fight's board behind it.
- "Negated" now appears on the right monster when you have two copies of it.
- Lychgate's Long Wake is gone: Barred Way is its trap against attacks. A saved run that held Long Wake now holds a Barred Way instead.
- Cards are now drawn in hand-drawn frames, one for each kind of card.
- The buttons of a card in an open graveyard or banishment view now open on the card you clicked, not on its copy on the board.
- Dev tools: card values measured per class by playing fights, and a command list (`devtools help`).

## 1.3.0 - 2026-12-02

- You can now change a monster's battle position, attack or defense, once per turn before you attack (not the turn
  it was normal summoned). The enemy turns its monsters too: to defense when they can't win, to attack when they can.
- You can now answer when an enemy special summons a monster: a new moment to respond, before that monster's own
  effects, which only opens when you have something to answer with. A normal summon still can't be answered.
- Some enemy monsters now answer your moves with quick effects, and use them in their own turn too.
- A new button on the fight screen chooses when you are asked to answer: always, only when it's worth it, or never.
- Each class now starts a run with its own relic, which the chest never gives.
- The Lychgate class is stronger: its starting monsters hit harder.
- The Dirgewrought class is harder: its starting monsters and its field spell are weaker.
- A new class to play, with its own cards, powers and relics, chosen on the new run screen.

## 1.2.0 - 2026-12-01

- A new Help explains how the game works, by sections: the turn, summoning, battle, answering the enemy, costs and
  the Vestiges, in English and French. Point at a card it names (or press it long) to read the card. It opens from
  the menu, the Tools button and the options.
- The list of keys and controller buttons is now under Options > Touch and controls: `?`, F1, the right stick click
  and the Tools panel no longer open it. Options now scrolls so every setting stays within reach.
- The run screens show the biome you are in (the Deep Forest).
- Unfinished Spire (and its two upgrades) now gives its ATK to every Machine on the field, on both sides: your
  Reliquary monsters gain it too.
- When one of your monsters is destroyed, a trap that answers it can strike back: a new moment to respond, which only
  opens when you have such a trap set.
- Dirgewrought has new cards to find in your runs.
- Behind the scenes: a lot of work on the tools used to build and check the game, with nothing to see in play.

## 1.1.1 - 2026-11-30

- **In the browser**, the options offer Fullscreen again: after leaving it (Esc), you can go back without reloading
  the page.
- Your relics are shown in a fight, under your power: point at one to read it (on a phone, one button for all).
- More contrast: panel and button edges, secondary text and empty zones are easier to see, and the buttons that
  lead on (the menu, Start, Back) have a pale edge.
- When the enemy attacks and you can answer, its card no longer covers the message in the middle (its ATK and DEF
  stay visible too).
- Quick cards and the Spire's text: "in the enemy's turn, when they attack or activate an effect".

## 1.1.0 - 2026-11-30

- **Play with a controller** (in the browser, Xbox's included, on Windows, and on Linux when built from source): the
  D-pad or the left stick moves a ring over cards and buttons, which shows the same card text as the mouse; A clicks,
  B cancels or pauses, Y ends the turn, X skips the enemy's turn, RT confirms or shows its next move, Menu opens the
  tools, View your deck, LT the journal, LB and RB turn pages. The seed gets on-screen digits, and the help lists every
  button. The ring goes away when you use the mouse or a finger. The portable Linux download doesn't read controllers.
- LB and RB, and the Up and Down arrows, also turn the pages of the collection and of the patch notes.
- **On a phone** (a window in landscape less than 520 pixels high), the game has a layout of its own: bigger cards and
  text with less on screen at once, the card you hold your finger on shown on the side away from it, bigger buttons with
  Cancel and Log in a fight, the map running left to right, and every screen redrawn to fit. The computer's layout is
  unchanged.
- **Touch**: the seed of a new run can be typed with on-screen digits; a very quick tap on a slow phone is no longer
  lost.
- **Sound in the browser**: the web version now has sound, from your first press on the game.
- **Make a report**: for a problem or an idea, a button on the menu, in the options and pause, in the Tools panel and
  on the screen of a fight that could not start. It makes one text (version, settings, your run, its journal and the
  last fight, no file paths) that you Copy or Save as a file (a download in the browser) and send yourself; the game
  sends nothing.
- **Tools button**: the journal, your deck, sound, help and options are behind one button, top right, in a fight and
  on the map, at chests, campfires and events. Their keys work as before.
- **Journal of the run**: L, or Log in the Tools panel, opens everything that happened in your run, node by node (what you
  took, removed and found, how each fight ended) with each fight's log, on the map, at every stop and in a fight (up to
  what the board has shown). It is kept with your saved run, and in English like the fight log.
- **Patch notes**: after an update, the menu shows once what changed since you last played. The version number at
  the bottom of the menu opens the notes of every release (in English).
- **Options**: volume, mute, enemy turn speed, fullscreen and language (no longer on the start menu) on one screen, from the menu or as a pause in a
  fight and on the map (Esc, or Options in the Tools panel). Your settings are kept between sessions, and a reset keeps them.
- **Collection** (menu): every card you have seen face up in a run (offered, in your deck, drawn, or played by either
  side), the others face down; a page per class, the staples and event cards, each enemy; every power, locked or
  unlocked, and the relics found; how many cards and flavor texts you have found so far. A reset erases it (the
  reset warning now says so).
- In the collection, an enemy you have not met yet is named "???" until you have seen one of its cards.
- **Help** (? or F1, or Help in the Tools panel on the map, at chests, campfires, events and in a fight): every key and what
  the mouse or a finger does. The map has a legend of its nodes and colours, a fight shows its seed (a run fight, the
  run's), and on a touch screen the first touch tells once that holding a card reads it.
- **Your deck at any time in a run**: D, or Deck in the Tools panel, on the map, at chests, campfires and events, and
  in a fight shows every card of your run's deck, with its text on hover or a long press. Esc or the button closes it.
- The hand limit is checked when you end your turn, no longer during it: you can hold more than 5 cards while you
  play, then discard down to 5 to end the turn.
- You can normal summon a monster in defense position ("Summon in defense").
- Enemies tribute for their level 5 and higher monsters, as you do. The Old Stag tributes its living stag to grow into a
  higher-level form.
- Enemies play less each turn: 1 monster and 1 spell or trap, no longer a spell and a trap.
- Fights before the chest are softer: the enemy never reaches its third pool of cards there.
- The Gleaners' Falling Wing works once per fight, no longer every turn.
- After using a power, you choose the next one before the effects it caused (the summon effect of a monster it
  brought back). With only two powers equipped, the other one becomes the next without asking.
- You now choose the cards a cost takes (banish from the graveyard, shuffle back, tribute), like a discard; erosion still
  takes the top of the deck. Reprise lets you pick which banished cards to shuffle back, up to 3, and stop early.
- A run now starts with Overture only. Cadenza is unlocked from the first save: an event can give it during a run, like the
  powers that wins unlock.

## 1.0.0 - 2026-11-27

The first biome, the Deep Forest: a whole run, from the first fight to the boss.

- **Fights**: monsters, spells and traps, with a chain of responses, quick effects from the graveyard and negates;
  Cortege, Effigy, Accord and Amalgam summons, field spells and relics.
- **One class, Dirgewrought**: a starter deck, reward cards and 5 archetype powers, chosen before each fight.
- **A run of 10 floors**: a map with fights, events, chests, rest sites and a campfire; card and relic rewards; your life
  carries over from fight to fight.
- **Eight enemies** with their own decks: Ringborn, The Gleaners, The Burrowers, The Symbiotes, Thornledger, The Mire,
  The Old Stag and Lychgate, and a boss, Verdant Verdict, whose defeat gives a Unique upgrade.
- **Six events** with their own choices.
- **Progress kept between runs**: a save file, a run can be closed and resumed; a new save owns two powers, and each win against the
  boss unlocks the next one (Requiem, Interlude, then Finale); the boss reveals flavor texts as you beat it.
- **Languages**: English and French.
- **Platforms**: Linux, Windows and the web browser (with touch and long press).

Since the 0.1.3 test build:

- Rusted Music Box now sends 1 Dirgewrought monster to the graveyard at the start of each fight, not 2.
- Dirgewrought Reprise now draws 1 card when it shuffles 2 or more cards back into your deck.
- The Gleaners have their habits.
- Brass Lament is now Uncommon and can search any Dirgewrought card, not only a spell or trap.
- Buried Spire, an upgrade of Unfinished Spire, now brings back a Dirgewrought monster from your graveyard when banished,
  instead of searching your deck.
- French text fixes.
