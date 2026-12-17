Andead's grunts: drop .wav recordings in this folder and they replace his synthesized
grunts. No code changes or rebuilds are needed; restart the game.

  excited*.wav   played for "(grunt!)": something he can SMASH, lift or eat
  anything else  played for "(grunt)"

- Any WAV: 8/16/24/32-bit PCM or 32/64-bit float, mono or stereo, any sample rate.
- About 0.3-1.0 s each; anything past 2 s is cut. Leading/trailing silence is trimmed
  and the level normalized, so don't worry about levels.
- 3-6 of each kind is plenty; they take turns. If only one kind exists, it plays for both.
- `cargo run --release -- --check` reports any file that won't load.

Every other character works the same way: make assets/voices/<name>/ (uruk, felyna,
otto, clippy, flo, dod, trent, salmonela, leena, logan, globold, rat) and its recordings
replace that character's babble.
