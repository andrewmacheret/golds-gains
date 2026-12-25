# Golds Gains: No Whey Out — Game Design Document (Stage 1 draft)

> *"You were rolling initiative at the kitchen table. Now you're standing in a gym that smells like chalk, rubber, and destiny. The rules are 5.5e. The dress code is sleeveless. The only way out is a Gold membership."*

**Status:** ✅ Stage 1 approved. The ❓ items below are resolved by these locked decisions:

| Decision | Locked choice |
|---|---|
| Title | **Golds Gains: No Whey Out** |
| Engine | **Bevy** (pinned version) |
| Multiplayer | **C: local couch co-op + built-in online play with room codes** (§10; Parsec is the fallback) |
| Platforms | **macOS, Windows, Linux / Steam Deck** |
| Length | **Medium: ~30 rooms, 4–6 hours** |
| Art | **AI-authored, palette-indexed text sprites in the repo** (you may touch up later) |
| Voices | **You'll record Andead's grunts** (and possibly friends' barks). Synthesized babble is the fallback. |

---

## 1. Pitch

**Golds Gains: No Whey Out** is a cute pixel-art co-op puzzle platformer for 1–4 players, in the spirit of *The Lost Vikings* and *Trine*. Four heroes with very different (and very flawed) abilities have to cooperate to get through ~35 hand-built puzzle rooms and puzzle-bosses inside Golds Gains Gym. Their goal is to collect four Silver membership cards, trade them for the Gold card, and escape back to the real world.

- **The challenge is thinking, not reflexes.** Puzzles are hard and clever. Execution is forgiving.
- **Every character's flaw is also a puzzle tool.** Andead charges mindlessly, Otto runs away, Felyna toots, and Uruk can't resist a supplement shake.
- **It's built from your campaign:** DOD, the Globolds, Gym Rats, Logan, Brody, Ringmaster Squeak, the Hydra-Shawn, Barbarella & Rogre, the quasit sales reps, and MIL.

**Title:** *Golds Gains: No Whey Out* ("no whey out" = no way out, until you find the Gold card).

---

## 2. Design pillars

| # | Pillar | What it means in practice |
|---|---|---|
| 1 | **Brains over thumbs** | No puzzle needs precise timing. Throws show a trajectory preview. Moving hazards are slow, and Otto can freeze them. Effects last for a *number of actions*, not a number of seconds ("count, not clock"). |
| 2 | **Everyone is essential** | Almost every room needs at least 2 characters, and later rooms need all 4. No character is a passenger. |
| 3 | **Flaws are features** | Each hero has one comedic, predictable, telegraphed flaw. Puzzles turn those flaws into solutions. |
| 4 | **Fair, then fiendish** | Each mechanic is introduced, tested, then twisted. One "aha" per room. Instant room reset, with no punishment for experimenting. |
| 5 | **Lovingly low budget** | Chunky pixels, a tight palette, and a stitched-plush ("amigurumi") look as a nod to your crocheted assets. Charming, never cheap. |
| 6 | **The campaign, remixed** | Real names, real loot, real lines from the table. Inside jokes are fine, but newcomers should laugh too. |

---

## 3. Story

### 3.1 Framing
- **Prologue — "Session Zero":** a pixel kitchen table with dice, character sheets and snacks. A crit roll and a flash of light, and the four players wake up in the gym lobby as their characters.
  - Flo the globold receptionist asks for their memberships. They don't have any.
- **Goal:** there's only one exit, and it needs a **Gold Membership card**. Four **Silver cards** trade for one Gold. Three are scattered through the gym; DOD has the fourth.
- **Finale:** MIL, the Chief Executive Haunter, rises. After she's defeated, the party's fallen minions (Jimothy, Super Clippy, the skeletons) beckon them to the exit. Back at the table, someone asks, "…same time next week?" Credits.

### 3.2 Zones (campaign beats → levels)

```mermaid
flowchart LR
  P[Prologue<br/>Lobby & DOD's Workshop] --> Z1[Zone 1<br/>Free Weights]
  Z1 --> Z2[Zone 2<br/>Locker Room & Office]
  Z2 --> Z3[Zone 3<br/>The Boxing Ring]
  Z3 --> Z4[Zone 4<br/>Climbing Wall & Cardio]
  Z4 --> Z5[Zone 5<br/>Studio, Spa & Kitchen]
  Z5 --> Z6[Zone 6<br/>Server Room & Storeroom]
  Z6 --> F[Finale<br/>MIL]
```

| Zone | Setting | Campaign content | Boss / set piece | Unlocks |
|---|---|---|---|---|
| **Prologue** | Lobby, DOD's workshop classroom (cooking fire, workbench, training dummies), vending machine | Flo; DOD's lessons, with one tutorial room per hero | Training-dummy "final exam" | Base kits; DOD's voucher buys Uruk *Chalk Bullet*, Felyna *Sleeping Gas* and Otto *Protect Sheet* at the vending machine |
| **1. Free Weights** | Racks, benches, plate trees, mirrors | Gym Rats (Jake, Blake, Chad, Todd, Kyle, Spike); Globolds, including Salmonela + Leena fusing into **Salmonleena** (a friend); healing-juice vat | **Trent's Lifting Competition** (a non-combat weight-logic boss), then **Logan the Broserker** (chained, meathooks, hurls 45-lb plates) | Otto: *Freeze Panes* (Salmonleena); Uruk: *MLM Pitch* (Trent); Andead: *Logan's Meathooks* (Logan) |
| **2. Locker Room & Office** | Advent-coffin lockers, showers, Brody's desk | Waivers, "Rise and Grind" skeleton rats; the **1-HP rat swarm** (a wink: one clever combo deletes it, no tedium) | **Brody the Necrotrainer** | Otto: **Staff of the Necrotrainer** (raise a skeleton); Andead: *Devour* matters now |
| **3. The Boxing Ring** | Ring, kettlebell area, bleachers | Globold fight crowd, spotter globolds | **Ringmaster Squeak** (4 floating mage fists, *Split the Decision* position swaps, pocket sand, referee's whistle) | **Ring of Mage Fist → Super Clippy**; Silver card #1 |
| **4. Climbing Wall & Cardio** | Rope/hold walls, treadmills, rowers | Spider swarm and mother spider, spider eggs (Andead snack); **treadmillipedes**; **Bisnakeles** "all liars" riddle | **Hydra-Shawn** (Shawn, Jon, Xian, Ron, Tron, Vaughn; stumps regrow unless burned) | Felyna: Octopus form; Uruk: Belt of Hydra Ron; Silver card #2 |
| **5. Studio, Spa & Kitchen** | Aerobics studio, sauna, kitchen, yoga room | **Barbarella** & her globold jazzercise class with animated dumbbells; **Rogre** the masseuse; twin flame elementals; **Head Chef Rybak & Sue**; **Yogurt** the yoga slime with the two-headed dog; the **Couch Potato** (procrastination aura) | Matchmaking puzzle: get Barbarella & Rogre together (80s power-ballad dance cutscene), then the Rybak kitchen siege | Fork of Leftovers; Spoon of Namastir; Silver card #3 |
| **6. Server Room & Storeroom** | Server racks, keycard doors, muscle statues | Terminal riddles, the **panic button** (nobody press it), statue riddles ("weights", ants-on-a-table), **quasit sales reps Qzar, Kmart & Xfinity** pushing Silver Membership | **DOD** (definitely-not-TNT, Trash Picker-Upper claw, Mechanical Snoopy shields, the Mimic-rowave; disarm the bomb inside the dead mimic) | **Gold card**; Andead: **Hammer of Measure Twice**; Otto raises **UnDOD** |
| **Finale** | The exit hall | Tates (half-naked orc in a cake) warns them; MIL raises Brody, Logan and the elite rats | **MIL**, in four phases: Kransekake towers → Ghoulash swarm → lights out → **Sweet UnDOD of Mine** (almond golem) | Ending |

*Stage 4:* the room-by-room design (setups, solutions, shortcut blockers, recovery and the full unlock table) lives in [`PUZZLES.md`](PUZZLES.md), and the unlocks above follow its §2. A move a hero hasn't learned yet is locked (greyed out on the help page, with where it's learned), and a **reward card** on the room-clear screen announces each new move.

Each zone has about 4–5 puzzle rooms plus its set piece. That's ~30 rooms, 7–8 bosses, and roughly **4–6 hours** for a first playthrough. ❓

### 3.3 Tone
PG-13 gym-bro comedy: puns, fart jokes, trash talk, MLM pitches, and no real profanity. Gym rules are a running gag and appear as signage and enforcement mechanics ("ALWAYS RERACK YOUR WEIGHTS", "NO SKIPPING LEG DAY", "WIPE DOWN YOUR STATION", "UPLINK SUPPLEMENTS ONLY", "DON'T TOUCH THE FREEZER").

---

## 4. The heroes

All four share **Move, Jump, Interact** (pick up, throw, use) and a basic **Attack**. Each also has **up to 4 specials**, unlocked as the story goes (2–3 at the start), plus **one flaw**. Heroes have **no health**: a bite downs anyone and other hits knock heroes flying (§4.0, *Getting hit*), so toughness shows up in what each hero can do, not in a hit-point count.

### 4.0 Hero resources (one unit each)

*Added in the Stage 3 playtest revision: "we need abilities that run out to recharge, like felyna's farts."*

*Revised after the second playtest: "you have 1 unit of rage / fart / whatever, and when you eat a battery / food / whatever, it sticks around, so have to go walk back to it and use it to recharge."*

*Revised after the third playtest: power-ups and refills are fixed in place, some items charge more than one hero, and every hero starts every room with an empty power.*

*Revised after the fourth playtest: hero health is gone (one hit downs a hero), beaten enemies are only knocked out, Uruk's Chalk Bullet costs Swoll and commanding Andead is free.*

*Revised for Stage 3 revision 5: Andead no longer throws (Uruk is the only lifter), downed heroes stay down until Swoll Aura, arrows and blasts knock heroes flying instead of downing them, and Felyna's armadillo form is cut (Jimothy, now 10 lb, takes over its jobs). Later in revision 5, by the user's choice, nobody gets up on their own: Andead **hauls** a downed Uruk to one of his refills.*

Every hero holds **at most 1 unit** of their own resource (one pip on the HUD), modelled on Felyna's Gas. A special move uses it; moving, jumping, grabbing, throwing and the basic attack are free. **Every hero starts every room empty**, so the first job in a room is getting to a refill.

**Refills are fixed in place.** Nobody can pick them up, carry them or throw them. Touching (standing in) one charges **every hero it names, and only them**, every time. Refills are **never used up**: a hero who has used their unit walks back and charges again. **Running out is always recoverable** and never forces a room reset. Puzzles are gated by *where* the refills are, *which* heroes each one charges, and how far each hero must travel to them, never by counts (pillar 5). Resetting a room puts everything back as it started. Replay tests prove that wasting a unit in each room still leads to a clear.

| Hero | Resource | Uses the unit | Free |
|---|---|---|---|
| Uruk | **Swoll** | Chalk Bullet, Swoll Aura (only when it actually revives someone) | Command Andead, Spot Me (every lift and throw), climbing, the Back Day super-jump |
| Andead | **Rage** | SMASH (the only way to move a heavy lever) | Back Day, pulling levers, the charge |
| Felyna | **Gas** | Butt Thruster, Thunderous Belch, Fartflame, Sleeping Gas | Wild Shape, Jimothy, the revert toot |
| Otto | **Battery** | Protect Sheet, Freeze Panes (unfreezing is free), Clippy | Apply Slicer, Show Formulas |

**Refill items** (single-hero and shared; each charges exactly the heroes listed):

| Item | Charges | Flavor |
|---|---|---|
| **Protein Station** | Uruk | Uplink branded. First scoop free, the next forty on auto-ship. |
| **Turkey Leg** | Andead | Nobody knows where it came from. Andead didn't ask. |
| **Bowl of Beans** | Felyna | The magical fruit. Felyna calls them spell components. |
| **Wall Outlet** | Otto | Otto's laptop has been on 2% since the Q3 review. |
| **Bean Burrito** | Felyna + Andead | Felyna wants the beans. Andead wants the rest, wrapper included. |
| **Proffee** | Uruk + Otto | Protein plus coffee. Gains for Uruk, a clean inbox for Otto. |
| **Gassy Cola** | Felyna + Otto | Bubbles for Felyna, caffeine for Otto. Do not shake. |
| **Uplink Gainz Bar** | Uruk + Andead | 37 g protein, 0 g flavor. Sign up two friends for a free box! |
| **Cheat Day Platter** | everyone | Cheat day! Zero calories if nobody logs it in a spreadsheet. |

**Getting hit.** There are no hearts. A Protect Sheet bubble soaks any one hit.
- **Only a few hits down a hero** ("taking a rest day"): a rat's bite, a bonk from **DOD's sparring dummy** (it bonks whoever stands on its plate the moment the plate goes down) and one of Logan's plates in his cage. Arrows and blasts knock a hero flying instead: off the ledge, into the chasm, or back toward the start. Rooms put downing hazards only where Uruk can reach the hero.
- **Downed heroes keep their weight.** A downed hero still presses a plate or a scale, which is a puzzle tool (Rest Day). Swoll Aura reaches 4 tiles, **through walls and bars**.
- **Downed heroes stay down** until Uruk's **Swoll Aura** (1 Swoll) stands them back up on the spot. It costs nothing if nobody nearby is down. Pips and progress are kept.
- **Nobody gets up on their own**, Uruk included.
- *Uruk can't spot himself, so Andead hauls him.* Andead's Interact next to a downed Uruk grabs him by the ankle and **drags him along the floor** (slowly; no jumping, climbing, bracing or SMASH, and no ladders). The moment a downed Uruk touches **any refill that charges him** (Protein Station, Proffee, Uplink Gainz Bar, Cheat Day Platter) he gets up on the spot, charged. Andead lifts nothing else, ever.
- *Andead's flaw still wins:* if he sees an awake enemy mid-haul, he **drops Uruk and charges**. Put the enemy to sleep (or call Andead off) before hauling past it.
- *Rest day:* if **Uruk and Andead are both down**, nobody is left to get anyone up, so the game asks **"Rest day? Restart room"** (Restart / Cancel). Cancel leaves everything as it lies (another down hero may still tap out or the players may want to look around); the prompt comes back only after someone gets up and both go down again.
- *Tapping out (no soft-locks):* a downed hero, Uruk included, can **hold Jump for a second** to be helped back to their room-start spot, still down, where Uruk (or, for Uruk, Andead) can reach them. Felyna comes back as an elf. This covers a hero down somewhere awkward, without a restart.
- *Rule for rooms:* any room with a downing hazard also has a refill that charges Uruk, and Andead can drag Uruk along the floor from Uruk's start spot onto it (simulated by a test). Uruk never starts on one of his own refills.
- Falling into a pit puts a hero back at their start, unhurt.
- Revives are a puzzle tool: a hero who's bitten while doing their job can be revived *there* instead of walking back from the start.

**Knocked out, never killed.** An enemy reduced to 0 HP falls **asleep** with its HP restored. Uruk can carry, throw and set it down like any sleeper, and **noise wakes it** like any sleeper (a SMASH, Felyna's revert toot, a belch). Falling into a pit returns an enemy to its spawn, asleep. *Decision:* **Devour is cut.** With no hearts and no corpses there's nothing for it to restore, and fixed refills already feed Andead. *Open for Stage 4:* later-zone ideas below that mention corpses or Devour (Brody's skeletons, "Dead Weight", the Staff of the Necrotrainer) need re-working around knocked-out, napping enemies.

**Plates are set down, never thrown** ("always rerack your weights"). Whatever the throw power, releasing a weight plate places it in front of the carrier. This keeps heavy plates on the floor, where Uruk can always reach them again.

**Only Uruk lifts and throws.** He carries everyone except Andead (320 lb; nobody lifts him), Jimothy, every weight plate and napping or stunned enemies, up to **150 lb**. Andead lifts nothing: his strength shows in Back Day, SMASH and the charge. *Decision:* there is no push or drag; Uruk's 150 lb limit already covers every plate.

### 4.1 Dr. Uruk Huge — *The Leader* (Orc War Cleric) — 260 lb
> "Do you even lift, mortal? …No, seriously, I can get you a discount."

| Ability | Effect | Puzzle use |
|---|---|---|
| *Passive* **Dog Collar of Jump** | Highest jump in the party. Can climb climbing holds. | Reaches ledges nobody else can |
| **Spot Me** (Interact) | The party's only lifter, up to 150 lb: picks up and throws allies (not Andead), Jimothy, weight plates (set down, never thrown) and napping enemies. Shows an arc preview. Throws made mid-jump release at the apex automatically. | Throw Otto or Jimothy across gaps; carry a napping rat where it's needed |
| **Swoll Aura** (1 Swoll) | Stands every downed ally nearby back up, on the spot. Free if nobody needed it; any refill that names Uruk recharges it. | Revive a bitten hero where they fell instead of a walk back from the start |
| **"ANDEAD! HERE!" / "SMASH!"** (free) | Point at a spot or target. Andead goes there, or charges it. This overrides whoever is controlling Andead. | The "aim Andead" puzzles |
| **Chalk Bullet** *(Prologue end)* (Attack, 1 Swoll) | A fastball of chalk. Knocks out a rat, hits target buttons, briefly blinds, and later **reveals invisible things** (tripwires, hidden platforms, ghost globolds). | Reveal-then-solve rooms; one ranged shot per refill |
| **MLM Pitch** *(Trent, hold; free)* | Gym Rats (and an unchained Logan) within earshot stop to listen, stunned, for as long as Uruk keeps pitching and a moment after. Uruk can't move while pitching. | Hold guards in place while others act |

**Flaw — Supplement Problem:** Uruk *will* drink from any **Uplink EnerGainZ** pre-workout dispenser he walks past. Dispensers are fixed in place like refills.
- **Haste** for his next 3 jumps (double height and distance), then a **Crash**: he can't jump until he drinks water at a fountain.
- **Quasit sales reps** out-pitch *him*. While talking to one, Uruk is "recruited" and stands there nodding.
- Puzzles either need the haste, or need a route that keeps Uruk away from the dispenser.

### 4.2 Andead — *The Muscle* (Zombie Zealot Barbarian, played by "the DM") — 320 lb
> "HRRNGH." *(points at door, then at self, then flexes)*

| Ability | Effect | Puzzle use |
|---|---|---|
| *Passive* **Undead** | Doesn't breathe: walks along pool bottoms and through gas clouds. Immune to poison. | Underwater and gas-filled routes |
| *Passive* **320 lb of Dead Weight** | Lifts nothing and nobody lifts him: Uruk does all the carrying. Weighs down any plate he stands on. | Plates; anchors |
| **Pull** (Interact) | Pulls levers, even rusted stiff ones that familiars can't budge. | Stiff levers |
| **Haul** (Interact, next to a downed Uruk) | Drags a downed Uruk along the floor (no ladders, no jumps). Uruk gets up on touching any of his refills. Drops him to charge an awake enemy. | Reviving the reviver |
| **Back Day** | Crouches into a sturdy platform that anyone can stand on. **Uruk** (only he has the legs) gets a **super jump** off his back. Press again to stand up, even right next to a wall. | Stacks and launches |
| **SMASH** (1 Rage) | Big overhead swing that breaks cracked walls, flips heavy levers (nothing else moves them) and knocks enemies out. It's loud: the noise wakes nearby sleepers. After DOD: **Hammer of Measure Twice** (shockwave flips and launches objects). | Breakables; heavy levers |

**Flaw — Mindless Charge:** when an enemy enters his line of sight on the same level, Andead grunts, a big **"!"** pops up, and after a short wind-up he **charges in a straight line** until he hits something.
- He sees **through glass**, and only his charge breaks a gym mirror (along its whole height). Cobwebs block his view.
- It's 100% predictable and telegraphed. Only Uruk's command cancels or redirects it.
- He can't operate fiddly things: keypads, terminals and valves get *smashed* (occasionally that's the answer).
- He talks only in grunts and **pictogram speech bubbles**.
- When no player controls him, he **follows Uruk** like a loyal (dead) dog.

### 4.3 Felyna Cloudaker — *The Shapeshifter* (Circle of the Moon Druid, raised by Yetis) — 140 lb
> "Sorry. *Nature.*"

**Elf form: gas spells.** Each uses her one unit of **Gas**. She refills at any refill that names her (beans, a bean burrito, gassy cola, the cheat day platter), which never run out. **Farts come out of her back and belches out of her front**, and every effect matches its visual: to burn a web with Fartflame she faces *away* from it.

| Spell | Effect | Puzzle use |
|---|---|---|
| **Butt Thruster Turbo Boost** | Mid-air boost out the back (a directional double jump) | Extra reach |
| **Thunderous Belch** | Cone shockwave out the front: pushes enemies and light objects, blows out fires, spins fans and windmills, rings bells | Push puzzles, power generators |
| **Fartflame-thrower** | Short flame jet out the back: burns cobwebs, lights braziers, cooks food, cauterizes Hydra stumps | Fire puzzles |
| **Sleeping Gas** (Cropdust) *(Prologue end)* | Lingering cloud, left behind her, that puts enemies to sleep. **Sleeping enemies are walkable platforms.** Noise wakes them. | Stealth and platform puzzles |

**Wild Shape** (one button switches forms; the prototype has elf and panther):

| Form | Traits |
|---|---|
| **Panther** ("Feline-a"), 95 lb | Fast, long horizontal leap, pounce attack. Lighter than the elf. **Only the panther fits a cat flap.** |
| **Octopus** *(Zone 4)* | Swims, squeezes through underwater bars, suction-climbs glass, ink cloud blinds enemies |

**Familiars.** Felyna sits and channels while you drive the familiar, *Lost Vikings*-style. One familiar at a time.
- **Jimothy** (Seattle raccoon cryptid), 10 lb (*the armadillo form was cut; Jimothy took over its jobs*):
  - Squeezes through 1-tile vents and mouseholes. He counts on scales and plates like anyone else.
  - Uruk can carry and throw him like any light object (the fastball).
  - Pulls normal levers (not stiff ones), and carries one small item (key, keycard, fuse); later he steals from sleeping enemies.
  - Late unlock, the **Dagger of Teleportation**: Felyna swaps places with Jimothy.
- **Sweet Pete** (giant banana slug):
  - Crawls on walls and **ceilings**, and **glows** to light dark rooms for everyone.
  - Leaves a banana-scented trail. Enemies stop to lick it and get poisoned.
  - **Salt kills him** (salt piles, Rybak's kitchen).

**Flaw — Involuntary Emissions:**
- **Every time she shifts back to elf form, she toots.** It's loud: it wakes sleepers, alerts guards in a radius, and gently pushes tiny objects.
- Eating makes her **belch**, which is also loud.
- Stealth rooms are all about *where and when* Felyna changes back.

### 4.4 Otto Phillips McRow — *The Glass Cannon* (Clockwork Sorcerer, Excel Wizard) — 150 lb
> "Stand back, I'll handle this from— *nope, nope, nope*" *(sprints away)*

| Ability | Effect | Puzzle use |
|---|---|---|
| *Passive* **Show Formulas** | While Otto is selected, the world shows **numbers**: object weights, plate thresholds, hidden wiring and counters. | Math and logic rooms |
| **Apply Slicer!** (Attack) | 3 auto-targeting magic darts that never miss | Snipe switches and enemies at range |
| **I Summon Clippy!** (1 Battery) | A floating paperclip hand you fly anywhere within a tether. It passes through bars and grates (not walls), pulls levers, presses buttons and carries small items. After Squeak, **Super Clippy** gets boxing gloves and a cape: punches, breaks glass, shoves heavier objects. | The remote hand |
| **Protect Sheet!** *(Prologue end, 1 Battery)* | A bubble on any ally that absorbs the next hit: an arrow, a punch, a bite, fire, or salt for Pete. One bubble active at a time. | Survive the hazard |
| **Freeze Panes** *(Zone 1, 1 Battery)* | Freezes one object, enemy or projectile in place, **even mid-air**, until Otto releases it. Frozen things are solid. | Instant platforms; stop machinery |
| **PowerPoint Slide!** *(Zone 3)* | Greases a floor patch. Anything on it slides until it hits something. | Slide enemies into pits; slide Andead past his target |
| *Item* **Staff of the Necrotrainer** *(after Brody)* | Raise one skeleton from a corpse per room. It gets a random name: Sklevis Pressley, Skelly Clarkson, Bone Jovi, Bonald McBonald, Lady Jawjaw. It marches straight ahead, holds plates down, takes a hit and can be thrown. | A 5th "body", and in direct tension with Andead's hunger |

**Flaw — Ctrl+Alt+Flee:** when an enemy comes within a few tiles, Otto panics and **runs away**, toward the nearest ally, until he's safe. He's very brave from a distance, and since a bite downs a hero, running is often right.

**Bonus:** Clippy is the **hint system**. *"It looks like you're trying to cross a bottomless pit! Would you like help?"* There are three hint tiers, and the menus mention they're optional and judgment-free.

---

## 5. Combos (the puzzle vocabulary)

Most puzzles are built from these interactions. More will be found during Stage 4.

| A | + B | = Result |
|---|---|---|
| Andead **Back Day** | Uruk jump | Super jump (Uruk only) |
| Uruk **Spot Me** + Back Day super-jump | Jimothy | Fastball special: a 10 lb raccoon thrown from the apex into a far mousehole |
| Uruk **Spot Me** | A napping rat | A step stool, or a target dropped where Andead will see it and charge |
| Otto **Apply Slicer** | A sleeper behind glass | Wakes it, and Andead charges through the glass |
| Otto **Protect Sheet** | Anyone, then a hazard | One free hit (the user's example puzzle) |
| Otto **Freeze Panes** | A thrown object or ally, mid-air | Instant floating platform |
| Otto **Freeze Panes** | An enemy projectile (plate, arrow) | Projectile turned into a step |
| Felyna **Sleeping Gas** | Felyna **Fartflame** | 💥 Gas explosion: breaks walls, also hurts allies standing in it |
| Felyna **Sleeping Gas** | Enemies | Living platforms (until someone toots) |
| Otto **PowerPoint Slide** | Andead's **charge** | Andead slides way past the target into what's behind it |
| Otto **PowerPoint Slide** | Fartflame | Burning floor (blocks a path for a few actions) |
| Sweet Pete trail | Gym Rats | Rats stop to lick and get poisoned |
| Uruk **MLM Pitch** | Gym Rats | Stunned audience |
| Uruk **MLM Pitch** | Quasits | Uruk gets recruited (flaw) |
| Otto **raise skeleton** | Pressure plate | Free weight… unless Andead walks by and **devours** the corpse first |
| Felyna **Belch** | Fan / windmill | Power for doors and lifts |
| Clippy carry | Jimothy vent run | Item relay through two kinds of gaps |
| Andead's charge | Uruk's **"SMASH!"** | Aimed battering ram |

---

## 6. Players, swapping, and camera

- **Title menu:** Continue (the slot played last), New game (pick one of 3 slots; a used or damaged slot asks before starting over), Load game (each slot shows its furthest room, rooms cleared and Silver cards), Room select (only rooms the slot has reached), Scenes (replay the story scenes the slot has seen), Options, Help & Controls, Quit. Every keyboard layout and gamepad drives it: Up/Down choose, Jump or Enter picks, Interact, Esc or Start goes back. Picking a slot or room opens the lobby; a device that picked with Jump or Start is already joined.
- **Saves and progression:** 3 slots, auto-saved on every room clear, as `slot1.ron`–`slot3.ron` beside the settings file in the OS app-data folder. A slot records the furthest room reached, the rooms cleared, Silver cards and any collectibles, in a versioned format: older versions migrate, newer ones load what they can, and a missing or damaged file shows as empty or damaged and is set aside (`slotN.damaged.ron`) rather than crashing. Clearing a room unlocks the next. *Skip room* and watching the solution (F10) also unlock the next room but don't count as cleared. Ability unlocks follow the room, so they need no save data. The room list comes from the room files, so new zones appear without code changes. Dev tools stay ungated: PgUp/PgDn and `--room N` reach any room, and play with no slot picked saves nothing.
- **1–4 players, joined in a lobby.** The lobby comes after the title menu. Each device (keyboard layout A, B, C or D, or a gamepad) presses **Jump** to join explicitly, and sees itself listed with its hero. **Attack** leaves, **Left/Right** picks a hero, **Up/Down** picks the starting room among those the slot has reached, **Interact** opens help, and **Jump** again starts. No other key joins, so a stray press can't add a player. With nobody joined, Esc or Interact goes back to the title menu. Layouts A and B are the couch halves (WASD and arrows); C (TFGH with N M , . and 7 8 9) and D (`[ ; ' /` with Z X C V and 4 5 6) let four people share one keyboard, which is how four Parsec guests play on a Mac host (see `docs/PARSEC.md`).
- **Solo play is first-class.** One player controls all four heroes, swapping between them; the lobby, help and HUD say so.
- **Room title card:** entering a room (from the title, after a clear, Skip room or PgUp/PgDn) shows its name and subtitle over the room, which stays frozen. The card holds for at least 3 s, then until any joined player presses a key or button. That press only dismisses the card and doesn't reach the heroes. Restarts and watching a solution skip the card. Esc / Start on the card opens the pause menu.
- **Pause menu** (Esc / Start): headed by the room's name and subtitle. Resume, Help & Controls, Show hint, Restart room, Skip room, Players (join, drop out or change hero mid-game; the last player can't drop out), Options, Return to title (keeps the players), Quit game. If every player's device disconnects, the Players menu opens by itself.
- **Options** (from the title and pause menus, saved at once to the settings file): music, sound-effect and voice volume (0–10), screen shake on/off, text speed (how long speech bubbles stay up), window size (1–4× the 640×360 canvas) and fullscreen, and a controls page for each of keyboards A–D and the gamepad. Remapping: pick an action, press the new key or button, Esc/Start cancels. A key already used by any keyboard action (or a button already used on the pad) is refused with a message, so no key is ever bound twice; *Reset to defaults* restores the layout. Enter, Esc and Backspace are shared by all keyboards, and the pad's stick, D-pad and Start are fixed. The help pages, HUD and hint keycaps all draw the remapped keys.
- **Help pages:** a controls page (every action for all three device types, with the reader's column highlighted) one page per hero (resource and the refills that charge them, flaw, and each ability's button on the reader's device, cost and a one-line description), and a refills page (every item, who it charges, and a line of flavor). Left/Right turns pages; the last page viewed is saved in a small settings file and reopens next time. Room hints draw buttons as keycaps for the reader's own device.
- **Signs:** each room has exactly **one sign**, and it is pure flavor in the campaign's voice (gym rules, MLM pitches, spreadsheets, globolds). A sign never hints at or describes the solution. Help is opt-in: the pause menu's *Show hint* reveals hints one at a time, and F10 watches the recorded solution. Controls teaching lives on the help pages.
- **Swap:** press LB/RB to cycle to the next *unclaimed* hero. With 4 players, two players can agree to trade (both press Swap).
- **Unclaimed heroes:**
  - They stay put, *Lost Vikings*-style.
  - Andead is the exception: he follows Uruk.
  - A per-hero **"Follow me"** toggle lets a solo player herd the group.
- **Room exit:** all four heroes must reach the exit, like *Lost Vikings*.
- **Camera:** the internal resolution is **640×360**, which scales to an exact integer at 720p, 1080p, 1440p and 4K, so pixels stay crisp. Rooms mostly fit 1–2 screens.
  - The camera frames all *claimed* heroes and gently leashes players at the screen edges.
  - Off-screen heroes appear as edge portraits with arrows.
- **HUD:** each hero's card along the top shows who plays them, their one pip and a status word (DOWN, BRACED, HAULING, PANTHER…). The bottom row shows the menu and swap buttons, then a short, state-aware list of what P1's current hero can do (THROW / POWER while carrying, CLIMB on a ladder, each form's moves, HAUL URUK when Andead stands next to a downed Uruk, DRAG / LET GO while hauling, HOLD: BACK TO START while downed), drawn as that player's own keycaps; pip-costing moves carry the hero's pip icon.
- **Downed and failure:** a downed hero stays down until Swoll Aura revives them; a downed Uruk gets up when Andead hauls him onto one of his refills, and anyone downed can hold Jump to be helped back to the start (§4.0). The only dead end is Uruk and Andead both down, which brings up a "Rest day? Restart room" prompt (Restart / Cancel). **Reset Room** (hold, or the pause menu) restarts instantly; each room is its own checkpoint.
- **Return paths:** every spot a hero can reach has a way back to the start (ladders, climbable chains, drop-through shelves, pits that return you), checked automatically for each hero at every stage of solving each room (every combination of broken walls, burnt webs and opened gates).
- **Multiplayer mode:** local couch co-op, or online with a room code. Online, each player runs their own copy with their own controls, sound and key row. The host's save and room choice are used. Any player's menu holds the game for everyone, and a player who drops out leaves a hero the others can swap to until they rejoin with the same code.

---

## 7. Puzzle design

### 7.1 Rules for every room
1. **One core "aha."** Teach, then test, then twist.
2. **Deterministic.** Same inputs give the same result. Physics is simple and tile-based, not a physics engine.
3. **No timing walls.** Nothing requires a frame-perfect input. If something moves, it's slow, or Otto can freeze it.
4. **Readable.** You can see the whole problem. Hidden things are hinted (chalk dust, Show Formulas).
5. **Counts, not clocks.** Resources are counted: one unit each of Swoll, Rage, Gas and Battery (§4.0), one skeleton per room, one frozen object. Refills are places, not counts.
6. **Every hero matters.** Rooms list the heroes they require, and the difficulty curve tracks how many must cooperate.
   - *User guidelines (from Stage 3 revision 5, for every room from now on):*
     - **Every puzzle involves all four heroes.**
     - **Exactly one solution.** An alternate is fine only if it's just as complex.
     - **Keep restart-forcing failures to a minimum.** Misses cost a walk back, not a reset (§4.0, *Getting hit*; §6 *Return paths*).
7. **Replay-verified.** Every room ships with a recorded solution that's checked automatically in CI.
8. **Barks for every new object type.** A new kind of object gets a one-line bark for each hero in `assets/barks.ron` (§9.2, [`BARKS.md`](BARKS.md)). The tests won't pass without one.

### 7.2 Puzzle types (mixed throughout)
- **Traversal combos:** stacks, throws, freezes, boosts.
- **Weight and number logic:** plates, scales and racks, read via Show Formulas. Each form and hero has a weight, which matters.
- **Flaw exploitation:** aim Andead's charge, lure Otto's flee, schedule Felyna's toots, keep Uruk away from shakes.
- **Stealth and noise:** sleeping enemies, sound radii, Fog.
- **Relay and remote:** Clippy, Jimothy, Pete and skeletons doing work far from the party.
- **Pure riddles (a few, campaign-faithful):** Bisnakeles knights-and-knaves (all liars), the muscle statues ("weights", ants on a table → 1 second), and server-room terminal riddles.
- **Puzzle bosses:** each boss is a sequence of puzzles with clear tells, not a DPS check.

### 7.3 Sample puzzles (illustrative; the final list is agreed in Stage 4)

**① "Fastball Special" (your example) — Free Weights**
- **Setup:** a high ledge with a lever, across a gap too wide to jump. A globold archer with a resistance-band bow shoots *anything* that enters his sightline.
- **Solution:**
  1. Felyna summons Jimothy.
  2. Otto casts *Protect Sheet* on him.
  3. Andead braces with *Back Day*.
  4. Uruk, carrying Jimothy, super-jumps off Andead's back and throws at the apex (auto-release; the arc preview shows it lands).
  5. The arrow pops the bubble, Jimothy lands on the ledge, scurries through the mousehole and pulls the lever.
- **Twist:** Jimothy pulls normal levers but not stiff ones, so the lever choice decides who has to make the trip.
- *Prototype:* the sleeping rat was cut. The gap is a full chasm, and the lever drops a long bridge across it that stays down. The room has a wall outlet and a protein station by the start. The far ledge is long, so any straight medium or full throw from anywhere on Andead's brace lands; the archer hard-tracks anything thrown, so the bubble is always needed. An arrow doesn't down anyone: it **shoves them off the ledge into the chasm**, which returns heroes to the start and Jimothy to Felyna, so a botched throw is a walk back to the outlet and a retry, never a reset. *Equally complex alternate:* a sheeted elf Felyna thrown onto the ledge the same way, who then summons Jimothy there.

**② "Always Rerack Your Weights" — Free Weights**
- **Setup:** a door that opens only when its platform weighs **exactly** 135 lb.
- **Pieces:** 45, 25, 5 and 2.5 lb plates are scattered across the room. Uruk carries every plate (up to 150 lb); Clippy carries up to 5. Otto's *Show Formulas* reveals every weight, including the heroes' own.
- **Twist:** a *Rerack Golem* attacks anyone who leaves a plate off its rack. The final 10 lb is **Jimothy** sitting on the platform, while elf Felyna stands off the scale channeling him.
- *Prototype:* the plates are 45, 45, 25, 25, 2.5 and 2.5, plus a 5 behind Andead's SMASH-able shed that only Clippy can bring out. A test searches every combination of plates, heroes (elf 140 lb, panther 95 lb), and Jimothy (10 lb) and finds exactly one way to make 135: Jimothy plus 125 lb of plates (45 + 45 + 25 + 5 + 2.5 + 2.5). Plates are set down, never thrown, so the 45s can't be stranded on a ledge. All four heroes are needed: Andead's SMASH opens the shed, Uruk carries the plates and lifts Otto to his Proffee, Otto's Clippy fetches the 5, and Felyna's Jimothy is the last 10 lb.

*Prototype rooms also built:* **DOD's Workshop** (the tutorial: a bean burrito charges Felyna and Andead, an outlet charges Otto, and the stiff shelf lever is so high that only Uruk can reach it by super-jumping off Andead's Back Day) and **Mirror, Mirror** (two chrome-framed locker-room gym mirrors with flexing reflections, rebuilt in revision 5 to the guidelines above). Andead sees through glass and only his charge breaks a mirror, so each mirror needs a rat awake behind it:
  1. Otto darts the rat Kyle awake through the first mirror; Andead charges through it and knocks Kyle out.
  2. Andead's turkey leg (his Rage) hangs on a meat hook out of reach: Uruk carries the napping Kyle under it, and Andead uses him as a step stool.
  3. A cobweb blocks the second mirror: Felyna eats the beans and Fartflames it (facing away, of course).
  4. Uruk jump-throws Kyle over the second mirror, Otto's dart wakes him, and Andead charges through again.
  5. Only SMASH moves the heavy exit lever, and its noise is why the lever sits far from the sleepers.

  Every hero is essential. The first mirror fills its wall from floor to ceiling, and a ladder behind the second brings back anyone who hops it; the protein station by the start always lets Uruk recharge Swoll to revive a bitten hero, and a rat thrown short just naps again and can be carried back. A rat that lands on top of something narrow, like a mirror, hops down instead of pacing there forever.

**③ "Dead Weight" — Brody's Office**
- **Setup:** a pressure plate needs a heavy body. Brody re-raises any corpse in his aura as a skeleton rat. Andead *devours* any corpse he walks past.
- **Solution:**
  1. Felyna gasses Brody asleep, staying in elf form so nothing toots.
  2. Uruk *commands* Andead to the far wall so his hunger can't trigger.
  3. Otto raises a skeleton from a rat corpse, and the skeleton marches onto the plate.

**④ "Treadmillipede Crossing" — Cardio**
- **Setup:** a row of treadmill conveyors running in alternating directions, carried on the backs of slow treadmillipedes.
- **Solution:**
  - Otto *freezes* one segment to make a stable island.
  - Pete crawls across the ceiling to a power switch that reverses the others.
  - Otto *greases* the last belt so Uruk slides across it while carrying everyone else's stuff.

**⑤ "All Liars" — Bisnakeles**
- **Setup:** three snakes guard three doors, and *all* of them always lie. Players must deduce the safe door from their statements.
- **Twist:** Otto's *Show Formulas* turns each statement into a truth-table to help, but doesn't solve it. A wrong door drops you into a rat pit (a short fight, no restart).

**⑥ "Hydra-Shawn" — Boss**
- **Setup:** six named heads. A cut head grows back as *two* on its next turn unless its stump is burned with *Fartflame*.
- **The constraint:** Felyna holds one Gas, and the only beans are behind the Hydra, so every burn is a trip.
- **Solution:** Jimothy runs a vent to fetch beans while Andead and Uruk hold the line, and Otto freezes the two heads guarding the vent.

**⑦ "Couch Potato" — Spa**
- **Setup:** anyone entering his procrastination aura sits down to watch TV.
- **Solution:** Clippy steals the remote and changes the channel to an *Uplink infomercial*. That breaks the aura, but now Uruk is transfixed by the TV.

**⑧ "The Swarm" — Locker Room**
- **Setup:** fifty 1-HP rats, the DM's least favorite encounter.
- **Solution:** one *Sleeping Gas* plus one *Fartflame* ends it in a single glorious explosion. Brief, cathartic, and a lesson in combos.

### 7.4 Optional challenge
- **Golden Dumbbells:** each room hides one for a cleverer or harder alternate solution.
- **Rewards:** collectibles buy **cosmetic sleeveless shirts** at the vending machine: "SQUAT LEADER", "GO HARD OR GO TO THE BONE PILE", "DO YOU EVEN LIFT, MORTAL?", "WHEY-STED!", "MIND. BODY. MASS.".
- Nothing gates progression.

---

## 8. Combat and enemies

Combat is simple: one attack button per hero, enemies with 1–4 HP, and obvious tells. It mostly serves the puzzles.

| Enemy | Behavior | Puzzle hook |
|---|---|---|
| **Gym Rat** (Jake, Blake, Chad, Todd, Kyle, Spike) | Walks, trash-talks, melee | Triggers Andead's charge and Otto's flee; stunned by MLM Pitch |
| **Bro Rat** (T-Bone, Beefsteak, Diesel; Chad, Todd and Blake in Nap Time) | A front plate: darts and chalk can't hurt it, a belch shoves it but can't daze it, and only Andead's charge or SMASH knocks it out | Gas them, grease them, or Belch them off ledges |
| **Plate Chucker** | Lobs 45-lb plates in arcs | Freeze the plate mid-air to make a step; landed plates become pickups |
| **Globold archer / spotter** | Archer shoots anything in its sightline; spotter buffs rats | Bubble-shield puzzles; take out the spotter first |
| **Skeleton rats** (Brody, MIL) | Rise from corpses | Andead devours corpses to deny them |
| **Animated dumbbells** | Hop; weight class = HP and mass | Living weights for plates |
| **Spiders and the mother spider** | Web zones slow you; eggs | Fartflame burns webs; egg clutches are fixed refills for Andead and Felyna |
| **Treadmillipede** | Slow conveyor-backed bug | Moving and reversible platforms |
| **Flame elementals** | Patrol the sauna; ignite gas | Fire and gas interactions; shields |
| **Quasit sales reps** | Pitch Silver Membership | Uruk's kryptonite |
| **Mechanical Snoopys** | Stacked shield layers around DOD | Drain each layer by puzzle |
| **Ghoulash / Kransekake towers** | MIL finale minions and structures | Multi-hero finale sequences |

Bosses (8): training dummy, Trent, Logan, Brody, Squeak, Hydra-Shawn, DOD, MIL. Each one introduces or exam-tests a mechanic.

**Training dummies** (DOD's Final Exam) wear numbers and can't be lifted. One hangs from a rope, one sits on a pin rack, and one wears a **rat costume**, so it counts as an awake enemy (Andead charges it and Otto flees it). DOD's spring-loaded **sparring dummy** bonks whoever stands on its plate.

**Friendly NPCs** follow simple, readable rules the puzzles use: **Flo** (front desk), **DOD**, **Trent** (judges his own meet), **Salmonela** (follows Jimothy within 4 tiles), **Leena** (backs away from Andead) and **Salmonleena** (the two fused, on the Hug Pad).

**Logan the Broserker** is chained in his squat cage. He winds up slowly (a "!" over his head) and always throws: 45 lb plates at heroes, and faster at his own reflection when the gallery lever rolls a gym mirror in front of him. Plates that ricochet off the mirror weigh on the 180 lb lift, which raises the cage key and snaps his chain; any other loose plate goes back on his rack, so plates never run out. Freeze Panes on a plate in mid-air makes a step. He is armored, so darts, chalk and Andead's charge bounce off, and Andead sulks a moment after bouncing. Once unchained, the MLM Pitch makes him stop and listen, and only a listening Logan can be gassed to sleep. He slams the padlock shut if it's SMASHed while he's awake, and he won't let Andead brace inside his cage.

---

## 9. Art and audio direction

### 9.1 Visuals
- **Resolution:** 640×360 internal, integer-scaled. **16 px tiles.** Heroes are about 24–32 px tall with chibi, 2-heads-tall proportions.
- **Look — "amigurumi pixel":**
  - Characters and enemies read like crocheted plushies: 1-px stitch texture, button-ish eyes, soft round silhouettes, honoring your crocheted Super Clippy, Rat Bat and rats.
  - The gym is chunky and clean: rubber-floor charcoal, chalk white, sweaty gold, Uplink neon teal, protein-shake pink.
- **Palette:** a custom ~32-color palette shared by everything, so the game looks unified on a low budget.
- **Animation:** 4–8 frame loops for core actions. Squash and stretch on jumps and throws. Expressive idles (Andead's jaw falls off, Otto checks a spreadsheet, Felyna's familiars nuzzle, Uruk flexes at mirrors).
- **UI:** a custom pixel font. Dialog boxes with portraits. Andead "speaks" in pictograms.
- **Story scenes (built):** `assets/scenes.ron` holds the cast and the scenes; each plays once per save slot, outside the room sim, so replays and determinism never see it. A line types out over a dialog box with the speaker's portrait and name tag (Andead's lines are pictograms, voiced as grunts) and pushes a voice line. Any joined player's press finishes the line, then advances; Esc or Start skips the scene. Lines can bring up 2x-scaled storyboard panels drawn in `whey_view::story` (the intro's table, dice roll, whisk and gym lobby); scenes without one play over the dimmed room. A scene triggers on `new_game`, on a zone's first room (`zone:<P|1..6|F>`) or on a room code (`room:1-B1`), so scenes for rooms that don't exist yet attach when the rooms land. The intro, *Session Zero*, plays before the first room of a new game; each zone (Prologue, 1–6, Finale) opens with a short scene, and each boss (DOD's Final Exam, Trent, Logan, Brody, Squeak, Hydra-Shawn, Rybak, DOD, MIL) gets a line or two first. Bosses without a bust use their idle sprite, shrunk to fit the portrait frame. The room's sign and speech bubbles are hidden while a scene plays over it. The title menu's Scenes list replays the scenes the Continue slot has seen, in story order, over the room each plays in; a replay marks and saves nothing.
- **Ending and credits (built):** clearing the finale (`F`) in a save slot plays the ending (the fallen minions wave the heroes up the stairs; back at the kitchen table at dawn, "...same time next week?"), then the credits roll to the `credits` track: based on the D&D campaign run by the DM, Andrew (Andead); the four heroes; code, art and music by the AI coding sessions. Esc or Start skips the roll; once it has rolled, any press returns to the title. Without a slot (`--room`, dev play) the plain end screen shows instead. *Story mode* (no enemy damage, §10) is left out: some puzzles use downed heroes as a tool.
- **Pipeline (recommended):**
  - Sprites are authored by the AI build sessions as **palette-indexed text sprite files** that are compiled into texture atlases.
  - They're version-controlled, editable, consistent, and need no extra software.
  - Optionally, you can touch up any sprite in Aseprite later. ❓

### 9.2 Audio
- **Music** (built): original chiptune-plus ("gym bangers"). It's authored as text tracker files (`assets/music/*.trk`) and rendered live by a small Rust synth in the repo (`whey_music`), so no paid tools are needed.
  - 13 tracks: main theme, DOD's workshop, Free Weights pump-up, Brody's spooky office, Squeak's circus-boxing, climbing adventure, **Barbarella's jazzercise**, **the 80s power ballad** (Barbarella × Rogre), server room, a shared mid-boss battle theme (DOD's exam, Logan, Hydra-Shawn, Rybak), DOD boss, MIL finale (organ meets synth), and credits.
  - Each zone has its track, and bosses get a battle theme. Trent, Brody and Squeak stay on their zone's track, because their fights are puzzles more than brawls. A room can override its track with a `music` field.
  - Tracks have an intro and a seamless loop. Changing track crossfades. A room restart keeps the track playing, and the pause menu ducks it.
  - The synth has pulse, saw, triangle, sine, noise, two-operator FM (bells, e-piano, slap bass) and drawbar-organ voices, plus a drum machine, ping-pong echo, reverb and a soft limiter. It's deterministic and never clips, and it runs outside the sim, so replays and hashes don't change.
- **Volume:** music, SFX and voice volumes (0–10, default 8) in the settings file; F8 mutes for the session.
- **SFX:** procedurally generated (sfxr-style), plus a dedicated **fart/belch synthesizer** with many variants. You will hear every one.
- **Voices** (built): Animal-Crossing-style babble per character. Each character has its own pitch, formants, syllable rate and inflection, and a line with `!` in it gets livelier. Every speech bubble and bark is voiced, cut to the bubble's length, with one voice per speaker at a time; stage directions like `*fizz*` stay silent. Pets never speak. One voice per crowd: when several enemies of the same kind talk at once (a pack of rats spotting you), only the first gets a bubble and a voice.
  - **Barks** (built): the first time a hero comes near a kind of object in a room, they say one short line naming it, and often who has the know-how, without spoiling the solution. Once per hero per object kind per room; nothing hidden (in the dark) or already done (a pulled lever, a pressed button, a dropped ladder); a hero only mentions a power-up (refill, shake, fountain) after having one themselves, so nobody comments on another hero's snack; pets never speak; Andead only grunts, `(grunt!)` for things he can act on. Lines live in `assets/barks.ron` ([`BARKS.md`](BARKS.md)).
  - **Andead only grunts**, using synthesized grunts by default. **Optional and very much encouraged: you record Andead's grunts.** You *are* Andead. Drop WAVs in `assets/voices/andead/` (`excited*.wav` for `(grunt!)`) and they replace the synth, with no rebuild needed. Your friends could record their heroes too: any `assets/voices/<name>/` folder replaces that character's babble. The README has the details.

---

## 10. Technical proposal

| Area | Proposal |
|---|---|
| Language | Rust (stable) |
| Engine | **Bevy** (recommended), pinned to one version for the whole project. Its ECS suits many interacting puzzle entities, and it has built-in gamepad, audio and UI support plus asset hot-reload. *Alternative:* Macroquad, which is simpler and compiles faster but means more DIY for menus and UI. ❓ |
| Simulation | Fixed 60 Hz tick and custom tile-based kinematic platforming. Fully deterministic, which enables replays, automated solution tests and (if wanted) netcode. |
| Levels | Text-authored rooms (ASCII tile layers plus entity lists in RON) with hot-reload, written by the build sessions. No editor required. |
| Input | Four keyboard layouts (A–D, so up to 4 can share one keyboard) plus gamepads (Xbox, PlayStation, Switch Pro). Every action is remappable per layout and for pads in Options, saved in the settings file (§6). |
| Saves | **Built:** 3 slots auto-saved on every room clear, plus the settings file, in the OS-standard app-data folder. Versioned RON; damaged or unknown files never crash (§6). |
| Online (chose C, without a server of ours) | **A — Local only.** **B — Local + "play online" via Parsec:** no code; friends' controllers act as local pads. **C — Built-in online:** host-authoritative netcode with room codes over a relay. This is a big chunk of work, and it needs a small free-tier signaling/relay server account. Puzzles are latency-tolerant, so C is feasible. |
| Platforms ❓ | macOS (Apple Silicon) as primary. Windows and Linux builds via GitHub Actions (also Steam Deck friendly). A web (WASM) build is optional. |
| Quality | Unit tests for rules. **Replay tests that solve every room headlessly in CI.** Clippy/clean lint gates. A bug-bash checklist in Stage 5. |
| Accessibility | Remappable controls, colorblind-safe puzzle cues (shape + color), text speed, screen-shake toggle, window size and fullscreen, and the hint system. **No Story mode** (no enemy damage): some puzzles use downed heroes as a tool (P3, Zone 2's Fine Print), so it would break them. |
| Distribution | Zipped builds from CI. Unsigned on macOS, since Apple notarization costs $99/yr and isn't needed for personal use. itch.io-ready, but not published. |
| Repo | `andrewmacheret/golds-gains` (public), following your standards: MIT LICENSE.md, a README with setup steps, description and topics, Dependabot, and secret scanning with push protection. |

---

## 11. Scope, risks, mitigations

| Risk | Mitigation |
|---|---|
| Puzzles aren't actually clever | Stage 4 is dedicated to puzzle design: the full "puzzle bible" is reviewed with you, blocked out, playtested and replay-verified before polish |
| Andead or Otto flaws feel frustrating | Flaws are telegraphed and deterministic, and Uruk can override Andead. Flaws are tuned in the prototype, with a settings toggle as a last resort |
| Art volume (4 heroes × forms, ~25 enemies, 7 tilesets) | A shared palette, chibi scale and the text-sprite pipeline keep it tractable. Art is produced zone by zone |
| Bevy API churn and compile times | Pin the version, use dynamic linking for dev builds, and keep the engine surface small |
| Online netcode | Peer to peer over iroh: the host's address is derived from the room code, with public relays when a direct connection fails, so there's no server or account. Only inputs are sent, in a star through the host. Each copy runs the deterministic sim with 2 ticks of input delay and rolls back wrong guesses (up to 24 ticks). World hashes are compared every 120 ticks, and a copy that drifts is sent the room's input log again; rejoining works the same way |
| "Zero bugs" | Determinism plus solution replays in CI, plus a Stage 5 bug-bash pass across every room with 1, 2 and 4 players |

**Out of scope:** publishing, store pages, Apple notarization, achievements and platform SDKs, localization (English only), and a level editor for players.

---

## 12. Stage plan

| Stage | Deliverable | Gate (what you approve) |
|---|---|---|
| **1. Design** *(now)* | This GDD, plus your decisions (§ ❓) | "Yes, build this" |
| **2. Setup** | A checklist of things **you** install or sign up for. Likely: `rustup` (Rust toolchain), and an optional gamepad or two. Depending on decisions: Parsec account (B), free relay/signaling host account (C), Aseprite (optional). Xcode Command Line Tools are already present. | Everything installed; a "hello window" builds on your Mac |
| **3. Prototype** | A playable vertical slice: all 4 heroes with core kits, swapping, local co-op on gamepads, ~4 rooms (one tutorial, then combo rooms including "Fastball Special"), on-style but rough art, basic SFX | You play it: is it fun? Do the heroes feel right? |
| **4. Puzzle planning** | The puzzle bible: every room's goal, mechanics, intended solution(s) and difficulty curve, plus blockouts and replay tests | You sign off on the puzzle list |
| **5. Polish** | Full art and animation, music and SFX, menus (title, options, remapping, save slots, pause), dialog and cutscenes, bosses, online (if chosen), accessibility, CI builds for all platforms, and a zero-known-bug pass | Release candidate |
