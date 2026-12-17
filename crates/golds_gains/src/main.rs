//! Golds Gains: No Whey Out - Bevy shell. The sim, art, renderer and sounds live in the
//! `whey_*` crates; this draws the 640x360 CPU canvas into a window, runs the fixed
//! 60 Hz step, maps devices to heroes and plays sounds.

// Release builds on Windows open no console window behind the game.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod cli;
mod controls;
mod game;
mod hotreload;
mod players;
mod settings;
mod sfx;

use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::audio::Volume;
use bevy::image::ImageSampler;
use bevy::input::gamepad::Gamepad;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::{PresentMode, PrimaryWindow};
use bevy::winit::{UpdateMode, WinitSettings};
use whey_art::{Art, Canvas};
use whey_sfx::Sfx;
use whey_view::{H, W};

use crate::controls::PadSlots;
use crate::game::Game;
use crate::players::Device;

const TICK_NS: u128 = 1_000_000_000;
const MAX_STEPS_PER_FRAME: u128 = 4;

#[derive(Resource)]
struct Shell {
    game: Game,
    canvas: Canvas,
    opts: cli::Opts,
    /// Real time owed to the sim, in ns * 60.
    acc: u128,
    frames: u32,
    image: Handle<Image>,
    sounds: HashMap<Sfx, Handle<AudioSource>>,
}

#[derive(Component)]
struct Screen;

fn main() -> AppExit {
    let opts = match cli::parse(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("golds-gains: {e}");
            return AppExit::from_code(2);
        }
    };
    if opts.help {
        print!("{}", cli::HELP);
        return AppExit::Success;
    }
    let assets = whey_sim::assets_dir();
    if opts.check {
        return match check(&assets) {
            Ok(n) => {
                println!("golds-gains: {n} rooms verified with assets from {}", assets.display());
                AppExit::Success
            }
            Err(e) => {
                eprintln!("golds-gains: check failed ({}): {e}", assets.display());
                AppExit::error()
            }
        };
    }
    let game =
        Art::load(&assets).map_err(|e| e.to_string()).and_then(|art| Game::new(&assets, art, opts.room.as_deref()));
    let mut game = match game {
        Ok(g) => g,
        Err(e) => {
            eprintln!("golds-gains: {e}");
            return AppExit::error();
        }
    };
    game.use_settings(settings::default_path());
    if opts.room.is_some() {
        game.start_playing(Device::KeysA);
    }
    if opts.watch {
        game.start_watch();
    }

    let shot = opts.shot.is_some();
    let window = Window {
        title: "Golds Gains: No Whey Out".into(),
        resolution: (1280, 720).into(),
        present_mode: if shot { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync },
        ..default()
    };
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin { primary_window: Some(window), ..default() })
            .set(ImagePlugin::default_nearest()),
    )
    .insert_resource(ClearColor(Color::BLACK))
    .init_resource::<PadSlots>()
    .insert_resource(Shell {
        game,
        canvas: Canvas::new(W, H),
        opts,
        acc: 0,
        frames: 0,
        image: Handle::default(),
        sounds: HashMap::new(),
    })
    .add_systems(Startup, setup)
    .add_systems(Update, (run_frame, present, play_sounds).chain());
    if shot {
        app.insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::Continuous,
        });
    }
    app.run()
}

/// `--check`: the art compiles, the barks load and every room's golden solution replay still
/// clears it.
fn check(assets: &std::path::Path) -> Result<usize, String> {
    Art::load(assets).map_err(|e| format!("art: {e}"))?;
    whey_sim::barks::Barks::load(assets)?;
    let rooms = whey_sim::room_files(assets);
    if rooms.is_empty() {
        return Err("no rooms found".into());
    }
    for path in &rooms {
        let key = path.file_stem().unwrap_or_default().to_string_lossy();
        let def = whey_sim::load_room(assets, &key).map_err(|e| format!("{key}: {e}"))?;
        let replay = assets.join("solutions").join(format!("{key}.replay"));
        let text = std::fs::read_to_string(&replay).map_err(|e| format!("{}: {e}", replay.display()))?;
        let replay = whey_sim::Replay::parse(&text).map_err(|e| format!("{key}: {e}"))?;
        let (v, _) = whey_sim::replay::verify(&def, &replay);
        if !(v.cleared && v.hash_ok) {
            return Err(format!("{key}: solution replay failed: {v:?}"));
        }
    }
    Ok(rooms.len())
}

fn setup(
    mut commands: Commands,
    mut shell: ResMut<Shell>,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    let mut image = Image::new_fill(
        Extent3d { width: W as u32, height: H as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    shell.image = images.add(image);
    commands.spawn((Camera2d, Msaa::Off));
    commands.spawn((Sprite::from_image(shell.image.clone()), Transform::default(), Screen));
    if !shell.opts.mute {
        for &s in Sfx::ALL {
            let bytes: Arc<[u8]> = whey_sfx::render_wav(s).into();
            shell.sounds.insert(s, audio.add(AudioSource { bytes }));
        }
    }
}

fn run_frame(
    mut shell: ResMut<Shell>,
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    mut slots: ResMut<PadSlots>,
    mut exit: MessageWriter<AppExit>,
) {
    if controls::quit_pressed(&keys) {
        exit.write(AppExit::Success);
        return;
    }
    let shell = &mut *shell;
    let steps = if shell.opts.shot.is_some() {
        1
    } else {
        shell.acc += time.delta().as_nanos() * 60;
        let n = shell.acc / TICK_NS;
        if n > MAX_STEPS_PER_FRAME {
            shell.acc = 0;
            MAX_STEPS_PER_FRAME
        } else {
            shell.acc -= n * TICK_NS;
            n
        }
    };
    let pads: Vec<(Entity, &Gamepad)> = pads.iter().collect();
    let inp = controls::frame_input(&keys, &pads, &mut slots);
    shell.game.frame(&inp, steps as u32);
    if shell.game.quit {
        exit.write(AppExit::Success);
    }
}

fn present(
    mut shell: ResMut<Shell>,
    mut images: ResMut<Assets<Image>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut sprite: Single<&mut Transform, With<Screen>>,
    mut exit: MessageWriter<AppExit>,
) {
    let shell = &mut *shell;
    shell.game.draw(&mut shell.canvas);
    if let Some(mut img) = images.get_mut(&shell.image)
        && let Some(data) = img.data.as_mut()
    {
        shell.canvas.write_bytes(data);
    }

    let (pw, ph) = (window.physical_width(), window.physical_height());
    let sf = window.scale_factor();
    let fit = (pw as f32 / W as f32).min(ph as f32 / H as f32);
    let k = if fit >= 1.0 { fit.floor() } else { fit };
    let (dx, dy) = shell.game.view.shake(shell.game.frame);
    // Odd window sizes would put texel edges on half pixels.
    let half = |n: u32| if n % 2 == 1 { 0.5 } else { 0.0 };
    sprite.scale = Vec3::new(k / sf, k / sf, 1.0);
    sprite.translation.x = (dx as f32 * k + half(pw)) / sf;
    sprite.translation.y = (-dy as f32 * k + half(ph)) / sf;

    shell.frames += 1;
    if let Some(path) = &shell.opts.shot
        && shell.frames >= shell.opts.frames
    {
        match shell.canvas.scaled(2).save_png(std::path::Path::new(path)) {
            Ok(()) => {
                println!("saved {path} after {} frames", shell.frames);
                exit.write(AppExit::Success);
            }
            Err(e) => {
                eprintln!("golds-gains: {path}: {e}");
                exit.write(AppExit::error());
            }
        }
    }
}

fn play_sounds(mut commands: Commands, mut shell: ResMut<Shell>) {
    let mut sounds = std::mem::take(&mut shell.game.sounds);
    sounds.sort();
    sounds.dedup();
    for s in sounds {
        if let Some(h) = shell.sounds.get(&s) {
            commands
                .spawn((AudioPlayer::new(h.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(s.gain()))));
        }
    }
    // Barks are text-only for now: hero voices (Andead's grunts, babble) will play from here.
    shell.game.voices.clear();
}
