# Barks

The first time a hero comes near a kind of object in a room, they say one short line about it. Lines say what the thing is, and often who has the know-how to use it, without giving away a solution.

- Each hero says each line once per room, and never repeats it for a second identical object in the same room. Restarting the room doesn't replay lines.
- Nobody barks at what they can't see (a wall in the way, or the dark outside Sweet Pete's glow), or at something that has done its job (a pulled lever, a pressed button, a dropped ladder, a forklift that has moved).
- Refills, the shake and the fountain: a hero only barks about one once they've had one themselves, so nobody comments on another hero's snack.
- Pets (Jimothy, Sweet Pete, Clippy) never speak.
- Andead only grunts: `(grunt!)` for things he can do something to, `(grunt)` otherwise.
- Felyna says the same line as an elf or a panther.

Edit the lines in `assets/barks.ron`, then regenerate this file with `UPDATE_BARKS_DOC=1 cargo test -p whey_sim --test barks`.

Rooms: 01 Check-In · 02 DOD's Workshop · 03 Rest Day · 04 DOD's Final Exam · 05 Always Rerack Your Weights · 06 Mirror, Mirror · 07 Nap Time · 08 Fastball Special · 09 Salmonleena · 10 Trent's Totally Legit Meet · 11 Logan the Broserker · 12 Lights Out · 13 Pre-Workout · 14 Fine Print · 15 The Swarm · 16 Brody the Necrotrainer · 17 Grease Monkey · 18 Spotters · 19 Seesaw Session · 20 Ringmaster Squeak · 21 Bouldering · 22 Treadmillipede · 23 Web Design · 24 All Liars · 25 Hydra-Shawn · 26 Step Class · 27 Hot Yoga · 28 Couch Potato · 29 Matchmaking · 30 Rybak's Kitchen · 31 Keycard · 32 Quasit Quota · 33 Statue Garden · 34 Panic Button · 35 DOD · 36 MIL.

| Object | Rooms | Uruk | Andead | Felyna | Otto |
|---|---|---|---|---|---|
| Lever | 02, 03, 08, 09 | A lever. Leaders pull. Or delegate. | (grunt!) | A lever. Pull it and see what grows. | A lever. Binary input. I respect that. |
| Stiff (rusted) lever | 01, 02, 04, 07, 09, 11, 13, 15 | Rusted stiff. Good thing I'm swole. | (grunt!) | Rusted solid. Needs more muscle than me. | Rusted stiff. Not with these noodle arms. |
| Heavy lever | 01, 06 | Heavy lever. Even I can't budge it. Weird. | (grunt!) | That lever's rooted like an old cedar. | That lever needs force, not formulas. |
| Pin lever | 04, 07 | A locking pin. Pull it, stuff happens. | (grunt!) | A pin, holding something back. | A locking pin. Like a frozen cell. |
| Padlock | 11 | Padlocked. Nobody gave the leader a key? | (grunt!) | A padlock. No keys grow in this forest. | Padlock. Key lookup returned #N/A. |
| Breaker (stiff lever: the lights) | 12 | The breaker! Lights back on, by MUSCLE. | (grunt!) | The breaker. Way up, and stiff as a board. | Main breaker. Rusted. Not for noodle arms. |
| Pressure plate | 03, 04, 19, 21 | A pressure plate. Weigh-in time! | (grunt!) | A pressure plate. Paws on, please. | Pressure plate. Weight in, TRUE out. |
| Lift | 11 | A lift. Needs some real weight on it. | (grunt!) | A lift. It wants a heavy passenger. | A lift. IF(weight >= enough, UP). |
| Buzzer | 01 | A buzzer. Out of reach. Rude. | (grunt) | A buzzer, way back there. | A buzzer. Needs a hand. A small one. |
| Bell | 10 | A bell! Ring it for a new PR! | (grunt) | A bell. The judges must love that. | A bell. Needs a hand to ring it. |
| Curtain rope | 04 | A curtain rope. Too high to grab. | (grunt) | A curtain rope, way up there. | A rope, way up. Something sharp? |
| Target | – | A target! Hit it with something. | (grunt) | A target. I aim to please. | A target. Hit rate so far: 0%. |
| Shower valve (a hand turns it) | 12 | A valve in a pipe box. My hand won't fit. | (grunt) | The shower valve. Behind a grate, of course. | A valve behind a grate. Needs a small hand. |
| Scale | 05, 16 | A scale! Weigh-in. I'm all muscle. | (grunt!) | A scale. Don't you dare weigh me. | A scale. Finally, real numbers. |
| Podium scale | 10 | A podium. Tony would be proud. | (grunt!) | A podium with a scale in it. Odd. | Podium scale. Sort by weight, descending. |
| Door | 02, 03, 04, 05, 06, 09, 10, 12, 14, 16, 19, 20 | Locked door. Leaders find a way. | (grunt) | A shut door. Nature finds a way. | Locked. Opens when something is TRUE. |
| Hatch (1-tile door) | 09 | A tiny hatch. Not for these shoulders. | (grunt) | A little hatch. Critter-sized. | A tiny hatch. Row height: 1. |
| Shutter | 01 | A shutter. Closed for business. Rude. | (grunt) | A metal shutter. Cold, like a city. | A security shutter. Very secure. Good. |
| Curtain | 04 | A curtain. Something's backstage. | (grunt) | A curtain. What's behind it, I wonder? | A curtain. Hiding rows, like me. |
| Revolving door | 01 | Revolving door, stuck. Not a push job. | (grunt) | A jammed spinny door. Needs a breeze. | A revolving door. Circular reference. |
| Bridge (not there yet) | 04, 08, 11, 13 | A bridge outline. Not built yet. | (grunt) | A bridge that isn't there. Yet. | A dotted bridge. Placeholder value. |
| Drop shelf | 04, 09 | A little shelf. Folds away, I bet. | (grunt) | A little shelf. Cozy spot for a cat. | A hinged shelf. Probably load-bearing. |
| Forklift | 01 | A forklift! I'm certified. Basically. | (grunt) | A forklift. Diesel? Ugh, my lungs. | A forklift. Pallets are just tables. |
| Rolled-up rope ladder | 01, 07, 13, 15 | A rolled-up ladder. Like my sleeves. | (grunt) | A rope ladder, rolled up tight. | A rolled ladder. Something unrolls it. |
| Cracked wall | 02, 05, 23 | Cracked wall. Skipped its leg day. | (grunt!) | Cracked wall. It's on its last legs. | Cracked. One good hit and it's gone. |
| Mirror | 06, 11, 12, 17, 34 | A mirror! Hello, gorgeous. | (grunt!) | A mirror. I'm looking feline fine. | A mirror. I'm not running into that. |
| Cobweb | 02, 06 | Cobwebs. Who skipped cleaning day? | (grunt) | Webs. Nothing a little heat can't fix. | Spiders. Nope. Nope nope nope. |
| Bars | 01, 02, 03, 04, 05, 07, 09, 10, 11, 12, 18, 20, 28 | Bars. My traps would never fit. | (grunt) | Bars. Not even a kitten could squeeze. | Bars. Clippy-sized gaps, I calculated. |
| Climbing holds | 12, 18, 20, 21, 22 | Climbing holds! Chalk up, it's go time. | (grunt) | Holds. My arms are more twig than tree. | Climbing holds? I'll wait for an elevator. |
| Ladder or chain | 01, 03, 06, 07, 13, 15, 16, 18, 20, 24, 27, 35 | A ladder. Leaders go first. Follow me! | (grunt!) | A ladder. Climbing is for cats anyway. | A ladder. Rows go up. I can do rows. |
| Cat flap | 03, 14, 18 | What is this, a door for cats? | (grunt) | If I sits, I could fits. | I'm too big and Clippy is too weak to fit through that. |
| Hanging rope | 04 | A rope. Not even good for climbing. | (grunt) | A hemp rope. Highly flammable. | A rope. Something's hanging by a thread. |
| Vent or mousehole | 04, 08, 16, 19, 25, 28, 31, 33, 34, 35, 36 | A tiny tunnel. Too small for these lats. | (grunt) | A raccoon-sized hole. Hmm, Jimothy... | A mousehole. Not a fan of mice. |
| Salt on the floor | 12 | Salt on the floor. Electrolytes! | (grunt) | Salt. Pete won't go near it. Smart Pete. | Salt. Hostile to gastropods. Noted. |
| Protein station (Uruk) | 03, 06, 07, 08, 12, 14, 15, 17, 18, 22, 24, 30, 31, 32, 33, 34, 35 | My Uplink station! Ask me how! | (grunt) | Uplink powder. Smells like a pyramid. | Uplink station. Uruk's thing, not mine. |
| Turkey leg (Andead) | 01, 05, 06, 11, 18, 30, 35, 36 | A turkey leg. Andead's kind of protein. | (grunt!) | A turkey leg. My cat would approve. | Turkey leg. Andead's fuel. Not mine. |
| Bowl of beans (Felyna) | 04, 06, 07, 11, 13, 15, 16, 18, 20, 23, 25, 29, 30, 32, 33, 35, 36 | Beans. Keep those away from me. | (grunt) | Beans! Hold your noses, friends. | Beans. Felyna's fuel. Stand back. |
| Outlet (Otto) | 02, 04, 07, 08, 09, 10, 12, 13, 19, 21, 22, 23, 25, 27, 28, 29, 30, 31, 33, 34, 35, 36 | An outlet. For nerds. | (grunt) | An outlet. Not very green of you. | An outlet! My battery's best friend. |
| Burrito (Andead, Felyna) | 02 | A burrito? Bad macros, bro. | (grunt!) | Bean burrito! I'm burrito-ly excited. | A bean burrito. Not near my laptop. |
| Proffee (Uruk, Otto) | 03, 05, 11, 16, 17, 20 | Proffee. Liquid leadership. | (grunt) | Protein coffee? Seattle would riot. | Proffee. Caffeine is a valid fuel. |
| Gassy Cola (Felyna, Otto) | 01, 31, 34 | Gassy Cola? Empty calories, bro. | (grunt) | Gassy Cola. Bubbles for days. | Cola. Caffeine, my old friend. |
| Gainz Bar (Uruk, Andead) | 36 | A Gainz Bar! Ask me about my downline. | (grunt!) | A Gainz Bar. Mostly sawdust, I bet. | Gainz Bar. Not on my meal plan. |
| Cheat day platter (everyone) | – | Cheat day platter! Team bonding time. | (grunt!) | Cheat day platter! Something for all. | A platter. Shared resources. Nice. |
| Pre-workout shake | 13, 29 | Uplink pre-workout! I'm a distributor. | (grunt) | Pre-workout. That's not organic. | Pre-workout. Side effects not listed. |
| Water fountain | 13 | A fountain. Hydration is leadership. | (grunt) | A fountain! Glacier-fed, I hope. | A water fountain. Keep it off my laptop. |
| Weight plate | 05, 10, 11, 33 | A plate! Lifting is my department. | (grunt) | A weight plate. Too heavy for paws. | A weight plate. I'll let Uruk handle it. |
| Practice dummy | 02 | A practice dummy. Spot me, bro. | (grunt!) | A practice dummy. Poor thing. | A dummy. Not a hostile one. Right? |
| Exam dummy | 04 | A numbered dummy. Exam time! | (grunt!) | A numbered dummy. Part of the test? | A numbered dummy. Index noted. |
| Rat-costume dummy | 04 | A rat? No, a dummy in a costume. | (grunt!) | A rat! Oh, it's a costume. Cute. | A RAT! Oh. A dummy. I knew that. |
| DOD's sparring dummy | 03 | A sparring dummy. It swings back. | (grunt) | A sparring dummy. It looks swingy. | A sparring dummy. It hits back?! |
| Hug Pad | 09 | A Hug Pad. Team hugs. Very on brand. | (grunt) | A Hug Pad! Somebody needs a hug. | A Hug Pad. Built for two. Not me. |
| Heavy crate (Meathooks) | 13, 29, 31, 32 | Too heavy even for me. Weird again. | (grunt!) | Heavy as a fallen oak. Needs hooks. | Mass exceeds every hero but one. |
| Bone pile (skeleton rat, knocked out) | 12, 14, 16, 33, 34 | A pile of bones. Skipped his protein. | (grunt) | Bones. Quiet, or they'll get up. | A bone pile. Raw material. Heh. |
| Sleeping rat swarm (a heap you can climb) | 15 | Fifty rats. Great base. Don't wake it. | (grunt!) | Tread softly. Very, very softly. | A staircase of rats. I hate it. |
| Heavy bag (swinging; freeze it to stand on it) | 13 | A heavy bag. It hits back. Slowly. | (grunt) | It sways like a willow. A heavy one. | Pendulum. Period: suspiciously long. |
| Fan (a belch spins it) | 13 | A fan. Needs more hot air than me. | (grunt) | A fan. It wants a gust, not a hand. | A fan. Wind-powered, ironically. |
| Signature plate (Brody's waiver) | 14 | Sign here. With my whole body. | (grunt!) | A place to put my mark. Paw. Whatever. | Signature plate. Mind the clauses. |
| Brody's waiver (the fine print is on the wall) | 14 | A waiver! I waive everything. Got a pen? | (grunt) | Never sign anything you haven't sniffed. | Terms and conditions. Finally, some reading. |
| Brody the Necrotrainer (noise raises his bone piles) | 16 | A fellow coach! He'll LOVE my pitch. | (grunt) | He breathes. Breathers nap. | Necrotrainer. Shh. He hears everything. |
| Ringmaster Squeak (only Andead's charge knocks him out) | 20 | A ringmaster! I'd love to book him. | (grunt!) | Tiny sorcerer, big mouth. Classic. | Ringmaster. Pay-per-view. Overpriced. |
| Mage fist (punches its corner; frozen, it's a platform) | 20 | Floating fists! Never skip fist day. | (grunt) | Slow fist. Slow fists can be stopped. | Mage fist. Freeze it mid-swing: stairs. |
| Red corner (the whistle swaps you with the blue pad) | 20 | Red corner! The challenger's side! | (grunt!) | Step in, and the whistle blows. Hm. | Red corner. It swaps you with blue. |
| Blue pad (up by Squeak; only a heavyweight counts) | 20 | Blue corner. Heavyweights only. Me! | (grunt!) | A pad for big boys. I'm not one. | Blue pad. Weight class: not me. |
| Pocket sand (Andead can't see through it; a belch clears it) | 20 | Pocket sand! The OLDEST trick! | (grunt) | Dust. I could blow that away. | Particulates. Visibility zero. |
| Globold spotter (nothing it spots can be knocked out) | 18 | Never lift without a spotter. Or fight one. | (grunt!) | It watches its buddy. Who watches IT? | Trace precedents. Top of the chain first. |
| Seesaw (drop onto the up end to launch the down end; frozen, it's a step) | 19 | Drop sets! From the TOP rope! | (grunt!) | Little end, little cat. I see the plan. | Mass times height. Freeze it: stairs. |
| Falling boulder (freeze it for a foothold) | 21 | That rock would make a great step. | (grunt) | Pete! Mind your head! | I can pause that rock mid-drop. |
| Belay winch (Uruk cranks it from the deck) | 21 | Finally. A machine for my forearms. | (grunt) | Uruk, give it a crank. | Two hands. Sorry, Clippy. |
| Harness (Andead anchors it, then rides last) | 21 | Hop in. I'll crank from up top. | (grunt!) | You anchor, big guy. You ride last. | A lift! My preferred sport. |
| Generator treadmill | 22 | I could run all day. He will. | (grunt!) | He's faster when he's mad. | Power equals panic times speed. |
| Web junction | 23 | I can throw someone up there. | (grunt) | I smell silk. And breakfast. | Trace the dependents first. |
| Bisnakeles door | 24 | I'll open it. You do the math. | (grunt!) | I speak fluent hiss. | Check the truth table. |
| Hydra necks | 25 | Eyes on the cat, team. | (grunt!) | Who's a pretty distraction? | Six heads. One blind spot. |
| Class reset bell | 26 | From the top! | (grunt!) | Just the bells. We stay here. | Undo the whole set. |
| Yogurt pool | 27 | That counts as a protein shake. | (grunt!) | How long can you hold a breath? | He doesn't breathe. Convenient. |
| Couch Potato | 28 | Pass the remote. | (grunt) | Jimothy loves shiny buttons. | I can get a hand in there. |
| Flame elemental | 29 | Sauna's running a little hot. | (grunt) | One good breath ought to do it. | Do NOT add water. |
| Kitchen counter | 30 | I carry. You cover me. | (grunt) | Tell the chef I like it hot. | Protect the waiter! |
| Security camera | 31 | Big Brother skipped leg day. | (grunt!) | Does it count raccoons? | Block its line of sight. |
| Cancellation booth | 32 | Free trial? Where do I sign? | (grunt!) | I'll blow you out the back. | Read the fees before you sign. |
| Muscle statue | 33 | Look at those delts. | (grunt!) | Is that an ear or a doorway? | An ant can trade places. |
| Emergency button | 34 | Clear a lane before we start. | (grunt) | I need a bigger paw. | Do we HAVE to? |
| Mechanical shield | 35 | Which one wants chalk? | (grunt!) | I need to get behind that one. | One layer at a time. |
| Kransekake tower | 36 | I can see the layers. | (grunt!) | The middle is hollow! | That frosting needs chilling. |
