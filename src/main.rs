#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod audio;
mod boss;
mod boss_art;
mod coast;
mod game;
mod hero;
mod input;
mod level;
mod math;
mod menu;
mod net_sim;
mod online;
mod platform;
mod public_online;
mod race;
mod render;
mod save;

use app::{App, Screen};
use input::{DEFAULT, Input, Raw};
use platform::{FrameClock, Platform};
use save::{RES, Save};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--smoke-test") {
        smoke_test();
        return;
    }
    if args.first().is_some_and(|a| a == "--render-preview") {
        let prefix = args.get(1).map_or("/tmp/kairox", String::as_str);
        render_coast_preview(prefix);
        let mut app = App::new(Save::default());
        app.draw();
        app.canvas
            .dump(&format!("{prefix}-title.ppm"))
            .expect("write title");
        app.screen = Screen::Menu;
        app.draw();
        app.canvas
            .dump(&format!("{prefix}-menu.ppm"))
            .expect("write menu");
        for (i, hero) in hero::Hero::ALL.into_iter().enumerate() {
            app.save.select(Some(i));
            app.save.started = i != 2;
            app.save.hero = hero;
            app.save.unlocked = i * 4;
            app.save.cursor = i * 4;
        }
        app.save.select(Some(0));
        app.screen = Screen::Saves;
        app.draw();
        app.canvas
            .dump(&format!("{prefix}-saves.ppm"))
            .expect("write saves");
        menu::roster(&mut app.canvas, hero::Hero::Kairox, true, "TRYB MANIA", 1.3);
        app.canvas
            .dump(&format!("{prefix}-heroes.ppm"))
            .expect("write heroes");
        app.start(0, false);
        let mut preview_input = Input::default();
        for _ in 0..35 {
            app.advance_frame(
                Raw {
                    focus: true,
                    ..Raw::default()
                },
                &mut preview_input,
            );
        }
        app.draw();
        app.canvas
            .dump(&format!("{prefix}-intro.ppm"))
            .expect("write intro");
        for _ in 0..170 {
            let mut raw = Raw {
                focus: true,
                ..Raw::default()
            };
            raw.set(39, true);
            let mut input = Input::default();
            input.update(raw, &DEFAULT);
            app.advance(&input);
        }
        app.draw();
        app.canvas
            .dump(&format!("{prefix}-game.ppm"))
            .expect("write game");
        let mut input = Input::default();
        app.start_boss(12);
        for _ in 0..68 {
            app.advance_frame(
                Raw {
                    focus: true,
                    ..Raw::default()
                },
                &mut input,
            );
        }
        app.draw();
        app.canvas
            .dump(&format!("{prefix}-boss.ppm"))
            .expect("write boss");
        app.start_race();
        for tick in 0..250 {
            let mut raw = Raw {
                focus: true,
                ..Raw::default()
            };
            if tick > 182 {
                raw.set(b'D', true);
            }
            if tick > 198 {
                raw.set(39, true);
            }
            app.advance_frame(raw, &mut input);
        }
        app.draw();
        app.canvas
            .dump(&format!("{prefix}-race.ppm"))
            .expect("write race");
        return;
    }
    let mut app = App::new(Save::disk());
    let Some(mut platform) = Platform::new(RES[app.save.resolution], app.save.full) else {
        eprintln!("Nie udało się otworzyć okna KAIROX MANIA.");
        std::process::exit(1);
    };
    let mut clock = FrameClock::new();
    let mut input = Input::default();
    while let Some(raw) = platform.poll() {
        app.advance_frame(raw, &mut input);
        if app.quit {
            break;
        }
        if app.display_changed {
            platform.display(RES[app.save.resolution], app.save.full);
            app.display_changed = false;
        }
        app.draw();
        platform.present(&app.canvas.pixels);
        platform.sound(&mut app.audio);
        clock.wait();
    }
    app.shutdown();
}

fn render_coast_preview(prefix: &str) {
    use game::{Pose, Run};
    use level::Coast;
    use math::v;
    use render::{Canvas, INK, Small, WHITE, stage};
    let mut canvas = Canvas::new();
    for id in [0, 8, 16, 20, 32] {
        let mut run = Run::new(id, 0, 0, false);
        let level = &run.level;
        let point = match level.zone.coast {
            Coast::Headland => level.loops.first().map(|track| v(track.x - 100., track.y)),
            Coast::Lagoon => level
                .pools
                .first()
                .map(|pool| v(pool.area.x - 22., pool.area.y)),
            Coast::Cliff => level
                .floor
                .windows(2)
                .find(|pair| pair[1].a.x > pair[0].b.x + 10.)
                .map(|pair| pair[0].b - v(49., 0.)),
            Coast::Cascade => level
                .floor
                .iter()
                .filter(|s| s.a.x > 400.)
                .min_by(|a, b| a.a.y.total_cmp(&b.a.y))
                .map(|s| s.a - v(100., 0.)),
            Coast::Grove => level
                .movers
                .first()
                .map(|platform| v(platform.p.x - 108., platform.p.y)),
        }
        .unwrap_or(level.start);
        let y = run.level.surface(point.x).map_or(point.y, |(y, _)| y);
        run.camera = v((point.x - 195.).max(0.), 18.);
        run.player.p = v(point.x, y - 10.);
        run.player.pose = Pose::Run;
        run.player.anim = 1.72;
        run.player.ground = true;
        run.clock = 1.3;
        stage(&mut canvas, &run);
        canvas.panel(146, 61, 348, 22, INK, run.level.zone.light);
        canvas.centered(320, 66, run.level.zone.name, Small, WHITE);
        canvas
            .dump(&format!("{prefix}-coast-{:02}.ppm", id + 1))
            .expect("write coast preview");
    }
}

fn smoke_test() {
    verify_mechanics();
    verify_update();
    verify_roster();
    use game::{Outcome, Run};
    use input::{JUMP, LEFT, POWER, RIGHT, UP};
    use level::{BlockKind, Landmark, Level};
    for id in 0..100 {
        let level = Level::make(id);
        assert!(
            level
                .landmarks
                .iter()
                .any(|&(_, kind)| kind == Landmark::Palms)
        );
        assert!(
            level
                .landmarks
                .iter()
                .any(|&(_, kind)| kind == Landmark::Flowers)
        );
        assert!(level.surface(72.).is_some() && level.surface(level.end.x).is_some());
        assert!(level.crystal.x > 330. && level.crystal.x < level.end.x);
        assert_eq!(level.arena.is_some(), id % 4 == 3);
        let mut g = Run::new(id, 0, 5, false);
        let mut input = Input::default();
        let mut old_x = 0.;
        let mut stalled = 0u32;
        let mut recover = 0;
        let budget = 6600;
        for tick in 0..budget {
            let mut raw = Raw {
                focus: true,
                ..Raw::default()
            };
            let p = &g.player;
            let enemy = g.boss.as_ref().filter(|b| b.engaged && b.hp > 0);
            let mut intent = 1.;
            if let Some(b) = enemy {
                if g.level.arena.is_some_and(|a| p.p.x < a.x + 19.) {
                    intent = 1.;
                } else if (b.p.x - p.p.x).abs() > 12. {
                    intent = (b.p.x - p.p.x).signum();
                } else {
                    intent = 0.;
                }
            }
            if stalled > 70 && enemy.is_none() {
                recover += 1;
                g.selected = if recover % 2 == 0 { 6 } else { 0 };
            } else if enemy.is_some() {
                g.selected = 5;
            } else if stalled < 12 {
                g.selected = 5;
            }
            if intent != 0. {
                raw.set(DEFAULT[if intent > 0. { RIGHT } else { LEFT }], true);
            }
            let gap = (6..60)
                .step_by(5)
                .any(|d| g.level.surface(p.p.x + d as f32).is_none());
            let wall = g.level.blocks.iter().any(|b| {
                !b.gone
                    && b.area.x >= p.p.x - 9.
                    && b.area.x < p.p.x + 49.
                    && b.area.near(p.p, 49.)
                    && (b.kind != BlockKind::Ice || p.p.y < b.area.y + b.area.h + 20.)
            });
            let spikes = g
                .level
                .spikes
                .iter()
                .any(|s| s.x >= p.p.x && s.x < p.p.x + 55. && (s.y - p.p.y).abs() < 35.);
            let over_enemy = g.level.enemies.iter().any(|e| {
                e.hp > 0 && e.p.x > p.p.x && e.p.x < p.p.x + 44. && (e.p.y - p.p.y).abs() < 35.
            });
            let want_jump = gap || wall || spikes || over_enemy || enemy.is_some() || stalled > 16;
            if want_jump && !p.on_loop() && tick % 20 < 15 {
                raw.set(DEFAULT[JUMP], true);
            }
            if g.selected == 0 && stalled > 70 {
                raw.set(DEFAULT[UP], true);
                raw.set(DEFAULT[POWER], true);
            }
            if g.selected == 6 && stalled > 70 && tick % 13 == 0 {
                raw.set(DEFAULT[POWER], true);
            }
            if g.selected == 5 && (enemy.is_some() || over_enemy || spikes) && tick % 12 == 0 {
                raw.set(DEFAULT[POWER], true);
            }
            input.update(raw, &DEFAULT);
            g.update(&input);
            g.sound.clear();
            if matches!(g.outcome, Outcome::Win) {
                break;
            }
            if matches!(g.outcome, Outcome::GameOver) {
                g.retry();
            }
            if (g.player.p.x - old_x).abs() < 0.4 {
                stalled += 1;
            } else {
                stalled = stalled.saturating_sub(4);
            }
            old_x = g.player.p.x;
        }
        assert!(
            matches!(g.outcome, Outcome::Win),
            "act {} failed at {:.0}/{} with boss hp {:?}, y {}",
            id + 1,
            g.player.p.x,
            g.level.length,
            g.boss.as_ref().map(|b| b.hp),
            g.player.p.y
        );
    }
    println!("100/100 acts completed by simulated keyboard input.");
}

fn verify_mechanics() {
    use game::Run;
    use input::{DOWN, JUMP, LEFT, POWER, RIGHT, UP};
    use level::BlockKind;
    use math::v;

    fn frames(run: &mut Run, input: &mut Input, actions: &[usize], count: usize) {
        for _ in 0..count {
            let mut raw = Raw {
                focus: true,
                ..Raw::default()
            };
            for &action in actions {
                raw.set(DEFAULT[action], true);
            }
            input.update(raw, &DEFAULT);
            run.update(input);
            run.sound.clear();
        }
    }

    let mut flight = Run::new(0, 0, 0, false);
    frames(&mut flight, &mut Input::default(), &[POWER, UP], 20);
    assert!(flight.player.p.y < 220. && flight.player.battery[0] < 100.);

    let mut pull = Run::new(0, 0, 1, false);
    let p = pull.player.p;
    pull.level.enemies[0].p = p + v(34., 0.);
    frames(&mut pull, &mut Input::default(), &[POWER], 18);
    assert!(pull.collected > 0 && pull.level.enemies[0].hp <= 0);

    let mut ice = Run::new(0, 0, 2, false);
    let a = ice.level.pools[0].area;
    ice.player.p = v(a.x - 45., a.y - 25.);
    frames(&mut ice, &mut Input::default(), &[POWER], 1);
    assert!(ice.level.pools[0].ice > 5.);

    let mut invert = Run::new(0, 0, 3, false);
    let mut keys = Input::default();
    frames(&mut invert, &mut keys, &[POWER, UP], 46);
    assert!(invert.player.ground && invert.player.gravity.y == -1. && invert.player.p.y == 54.);
    frames(&mut invert, &mut keys, &[RIGHT], 20);
    assert!(invert.player.p.x > 105. && invert.player.p.y == 54.);

    let mut wall = Run::new(0, 0, 3, false);
    let mut keys = Input::default();
    frames(&mut wall, &mut keys, &[POWER, LEFT], 40);
    assert!(wall.player.ground && wall.player.gravity.x == -1. && wall.player.p.x == 10.);
    frames(&mut wall, &mut keys, &[UP], 20);
    assert!(wall.player.p.y < 220. && wall.player.p.x == 10.);

    let mut phase = Run::new(0, 0, 4, false);
    let wall = phase
        .level
        .blocks
        .iter()
        .find(|b| b.kind == BlockKind::Phase && b.area.y + b.area.h == 270.)
        .unwrap()
        .area;
    phase.player.p = v(wall.x - 22., 260.);
    frames(&mut phase, &mut Input::default(), &[POWER, RIGHT], 30);
    assert!(phase.player.p.x > wall.x + wall.w);

    let mut chaos = Run::new(0, 0, 5, false);
    let p = chaos.player.p;
    chaos.level.enemies[0].p = p + v(46., 0.);
    frames(&mut chaos, &mut Input::default(), &[POWER], 1);
    assert!(chaos.level.enemies[0].hp <= 0 && chaos.player.aura[5] > 2.);

    let mut warp = Run::new(0, 0, 6, false);
    let start = warp.player.p.x;
    frames(&mut warp, &mut Input::default(), &[POWER, RIGHT], 1);
    assert!(warp.player.p.x > start + 120.);

    let mut strength = Run::new(0, 0, 7, false);
    let target = strength
        .level
        .blocks
        .iter()
        .position(|b| b.kind == BlockKind::Break)
        .unwrap();
    let block = strength.level.blocks[target].area;
    strength.player.p = v(block.x - 22., 260.);
    frames(&mut strength, &mut Input::default(), &[POWER, RIGHT], 26);
    assert!(strength.level.blocks[target].gone);

    let mut speed = Run::new(0, 0, 8, false);
    frames(&mut speed, &mut Input::default(), &[POWER, RIGHT], 16);
    assert!(speed.player.v.x > 10.);

    let mut dash = Run::new(0, 0, 0, false);
    let mut keys = Input::default();
    frames(&mut dash, &mut keys, &[], 16);
    frames(&mut dash, &mut keys, &[DOWN, JUMP], 21);
    assert!(dash.player.charging);
    frames(&mut dash, &mut keys, &[RIGHT], 10);
    assert!(dash.player.roll && dash.player.v.x > 7.);
    let mut drop_dash = Run::new(0, 0, 0, false);
    let mut keys = Input::default();
    frames(&mut drop_dash, &mut keys, &[], 16);
    frames(&mut drop_dash, &mut keys, &[JUMP], 9);
    frames(&mut drop_dash, &mut keys, &[], 4);
    for _ in 0..55 {
        frames(&mut drop_dash, &mut keys, &[JUMP], 1);
        if drop_dash.player.ground {
            break;
        }
    }
    assert!(drop_dash.player.ground && drop_dash.player.roll && drop_dash.player.v.x >= 8.);

    let mut track = Run::new(0, 0, 0, false);
    let start = track.level.loops[0].x;
    track.player.p = v(start - 28., 260.);
    track.player.v = v(6., 0.);
    track.player.ground = true;
    frames(&mut track, &mut Input::default(), &[RIGHT], 90);
    assert!(track.level.loops[0].done && track.collected >= 9);

    let path = std::env::temp_dir().join(format!("kairox-smoke-{}.dat", std::process::id()));
    let mut save = Save::open(&path);
    save.unlocked = 57;
    save.cursor = 57;
    save.checkpoint = 2;
    save.best[56] = 12345;
    save.shards[42] = true;
    save.flush().expect("first progress write");
    save.power = 8;
    save.flush().expect("replace existing progress");
    let reloaded = Save::open(&path);
    assert_eq!(
        (
            reloaded.unlocked,
            reloaded.cursor,
            reloaded.checkpoint,
            reloaded.power
        ),
        (57, 57, 2, 8)
    );
    assert_eq!(reloaded.best[56], 12345);
    assert!(reloaded.shards[42]);
    std::fs::remove_file(path).unwrap();
    println!("Nine powers, spin/drop dash, loop and save round-trip checked.");
}

fn verify_update() {
    use boss::ENCOUNTERS;
    use game::{Run, Sfx};
    use input::{JUMP, NEXT, POWER, RIGHT};
    use race::{Finish, Race};
    let mut app = App::new(Save::default());
    let mut menu_input = Input::default();
    let mut key = |app: &mut App, k: u8| {
        let mut raw = Raw {
            focus: true,
            ..Raw::default()
        };
        raw.set(k, true);
        raw.accept = k == 13;
        app.advance_frame(raw, &mut menu_input);
        app.advance_frame(
            Raw {
                focus: true,
                ..Raw::default()
            },
            &mut menu_input,
        );
    };
    key(&mut app, 13);
    assert!(app.screen == Screen::Menu);
    key(&mut app, 39);
    key(&mut app, 13);
    assert!(app.screen == Screen::Course);
    key(&mut app, 13);
    assert!(app.screen == Screen::Roster);
    key(&mut app, 13);
    assert!(app.screen == Screen::Roster);
    key(&mut app, 13);
    assert!(app.screen == Screen::Race);
    key(&mut app, 27);
    assert!(app.screen == Screen::RacePause);
    key(&mut app, 27);
    assert!(app.screen == Screen::Race);

    let mut race = Race::new(0, 0);
    let mut inputs = [Input::default(), Input::default()];
    let mut raw = Raw {
        focus: true,
        ..Raw::default()
    };
    raw.set(39, true);
    for _ in 0..240 {
        for (i, input) in inputs.iter_mut().enumerate() {
            input.update_local(raw, i);
        }
        race.tick(&inputs);
    }
    assert!(race.runners[0].player.p.x < 80. && race.runners[1].player.p.x > 160.);
    raw.second_pad[JUMP] = true;
    raw.pad[POWER] = true;
    for (i, input) in inputs.iter_mut().enumerate() {
        input.update_local(raw, i);
    }
    assert!(inputs[0].press[POWER] && !inputs[0].press[JUMP]);
    assert!(inputs[1].press[JUMP] && !inputs[1].press[POWER]);
    assert!(inputs[1].down[RIGHT] && !inputs[0].down[RIGHT]);
    race.runners[1].player.p = race.runners[1].level.end;
    race.tick(&inputs);
    assert_eq!(race.result, Some(Finish::Winner(1)));

    let mut boost = Run::new(0, 0, 0, false);
    let target = boost.level.boosters[0].p;
    boost.player.p = math::v(target.x - 16., target.y - 10.);
    boost.player.ground = true;
    boost.player.v.x = 3.;
    let mut push = Input::default();
    let mut raw = Raw {
        focus: true,
        ..Raw::default()
    };
    raw.set(39, true);
    push.update(raw, &DEFAULT);
    for _ in 0..4 {
        boost.update(&push);
    }
    assert!(boost.sound.iter().any(|s| matches!(s, Sfx::Boost)));

    for entry in &ENCOUNTERS {
        let practice = Run::practice(entry.act, 0);
        assert!(practice.practice && practice.rings > 0);
        let area = practice.level.arena.unwrap();
        assert!(area.point(practice.player.p));
        let boss = practice.boss.unwrap();
        assert_eq!(boss.encounter.unwrap().name, entry.name);
    }
    let path = std::env::temp_dir().join(format!("kairox-save-update-{}.dat", std::process::id()));
    let mut save = Save::open(&path);
    save.unlocked = 92;
    save.cursor = 89;
    save.best[11] = 2456;
    save.boss_best[12] = 1002;
    save.keys.swap(POWER, NEXT);
    save.flush().unwrap();
    let restored = Save::open(&path);
    assert_eq!(restored.boss_best[12], 1002);
    assert_eq!(restored.keys, DEFAULT);
    let mut bytes = b"KXM1".to_vec();
    bytes.extend([92, 89, 2, 0, 0, 0, 3, 55, 75, 0, 0, 0]);
    bytes.extend([37, 39, 38, 40, 90, 88, 67, 27, 16, 69, 81]);
    for best in save.best {
        bytes.extend(best.to_le_bytes());
    }
    bytes.extend(save.shards.map(u8::from));
    std::fs::write(&path, bytes).unwrap();
    let mut old = Save::open(&path);
    assert_eq!((old.keys[POWER], old.keys[NEXT]), (b'E', b'X'));
    assert_eq!(
        (
            old.active,
            old.unlocked,
            old.cursor,
            old.best[11],
            old.boss_best[12]
        ),
        (Some(0), 92, 89, 2456, 0)
    );
    old.select(Some(1));
    old.hero = hero::Hero::Violetta;
    old.started = true;
    old.charge = 179;
    old.select(Some(2));
    old.hero = hero::Hero::Zyrox;
    old.started = true;
    old.emeralds = 7;
    old.select(None);
    old.started = true;
    old.best[11] = 3456;
    old.charge = 599;
    old.flush().unwrap();
    let mut reload = Save::open(&path);
    assert_eq!(reload.active, Some(2));
    assert_eq!(
        (
            reload.slot(0).best[11],
            reload.slot(1).hero,
            reload.slot(1).charge,
            reload.emeralds
        ),
        (2456, hero::Hero::Violetta, 179, 7)
    );
    reload.erase(1);
    reload.flush().unwrap();
    let after = Save::open(&path);
    assert!(!after.slot(1).occupied() && after.slot(0).occupied() && after.slot(2).occupied());
    std::fs::remove_file(path).unwrap();
    println!("13 encounters, independent multiplayer input, result, boost and old saves checked.");
}

fn verify_roster() {
    use game::{Run, Sfx};
    use hero::Hero;
    use math::{r, v};

    fn keys(run: &mut Run, input: &mut Input, key_codes: &[u8], ticks: usize) {
        for _ in 0..ticks {
            let mut raw = Raw {
                focus: true,
                ..Raw::default()
            };
            for &key in key_codes {
                raw.set(key, true);
            }
            input.update(raw, &DEFAULT);
            run.update(input);
        }
    }

    let mut k = Run::new(0, 0, 0, false);
    k.set_hero(Hero::Kairox, 599, 0, 0);
    k.player.p = k.level.rings[0].p;
    let mut input = Input::default();
    keys(&mut k, &mut input, &[], 1);
    assert!(k.transformed() && k.ring_charge == 0 && k.form_left >= 29.9);
    let position = k.player.p;
    k.level
        .spikes
        .push(r(position.x - 7., position.y - 6., 14., 18.));
    k.player.inv = 0.;
    keys(&mut k, &mut input, &[], 1);
    assert_eq!((k.rings, k.lives), (1, 3));
    keys(&mut k, &mut input, &[66, 38], 22);
    assert!(
        k.player.p.y < position.y - 35.,
        "Super Kairox can fly while holding the hero skill."
    );

    let mut z = Run::new(0, 0, 0, false);
    z.set_hero(Hero::Zyrox, 0, 0, 0x13);
    let p = z.player.p;
    z.level.enemies[0].p = p + v(24., 0.);
    z.level.enemies[0].home = z.level.enemies[0].p;
    let mut input = Input::default();
    keys(&mut z, &mut input, &[66], 1);
    assert!(z.level.enemies[0].hp <= 0 && z.sound.iter().any(|s| matches!(s, Sfx::Strike(false))));
    keys(&mut z, &mut input, &[9], 1);
    assert!(z.transformed() && z.form_left >= 24.);
    keys(&mut z, &mut input, &[], 1);
    keys(&mut z, &mut input, &[9], 1);
    assert!(z.player.aura[5] > 0. && z.form_skill_cooldown > 0.);
    keys(&mut z, &mut input, &[66, 38], 12);
    assert!(z.player.p.y < p.y - 12.);

    let mut vlt = Run::new(0, 0, 0, false);
    vlt.set_hero(Hero::Violetta, 199, 0, 0);
    vlt.player.p = vlt.level.rings[0].p;
    let mut input = Input::default();
    keys(&mut vlt, &mut input, &[], 15);
    assert!(vlt.transformed() && vlt.ring_charge == 0);
    keys(&mut vlt, &mut input, &[90], 1);
    assert!(vlt.player.v.y < -7.5);
    let x = vlt.player.p.x;
    keys(&mut vlt, &mut input, &[9, 39], 1);
    assert!(vlt.player.p.x > x + 125.);
    keys(&mut vlt, &mut input, &[66], 1);
    assert!(vlt.sound.iter().any(|s| matches!(s, Sfx::Strike(true))));

    let mut duel = Run::sparring(0, 0);
    assert_eq!(duel.hero, Hero::Zyrox);
    assert!(duel.is_duel());
    keys(&mut duel, &mut Input::default(), &[], 130);
    assert!(
        duel.boss
            .as_ref()
            .is_some_and(|boss| boss.engaged && boss.time > 1.)
    );
    duel.retry();
    assert!(duel.is_duel());

    let mut app = App::new(Save::default());
    let mut input = Input::default();
    for pressed in [true, false, true, false, true, false] {
        let raw = Raw {
            focus: true,
            accept: pressed,
            ..Raw::default()
        };
        app.advance_frame(raw, &mut input);
    }
    assert!(app.screen == Screen::Roster);
    let mut raw = Raw {
        focus: true,
        ..Raw::default()
    };
    raw.set(37, true);
    app.advance_frame(raw, &mut input);
    app.advance_frame(
        Raw {
            focus: true,
            accept: true,
            ..Raw::default()
        },
        &mut input,
    );
    assert!(app.screen == Screen::ActIntro && app.save.hero == Hero::Violetta);
    for _ in 0..110 {
        app.advance_frame(
            Raw {
                focus: true,
                ..Raw::default()
            },
            &mut input,
        );
    }
    assert!(app.screen == Screen::Stage);
    println!("Three slots, no-save isolation, roster, duel, act cards and forms checked.");
}

#[cfg(test)]
mod control_tests {
    use super::*;
    use input::{DOWN, JUMP, LEFT, NEXT, PAUSE, POWER, RIGHT, ROLL, UP};

    #[test]
    fn space_and_wasd_work_with_old_bindings_and_jump_out_of_the_intro() {
        let mut app = App::new(Save::default());
        app.save.keys[POWER] = 32;
        app.save.keys[JUMP] = b'Z';
        app.start(0, false);
        let mut input = Input::default();
        let mut raw = Raw {
            focus: true,
            ..Raw::default()
        };
        raw.set(32, true);
        raw.set(b'D', true);
        app.advance_frame(raw, &mut input);
        assert!(app.screen == Screen::Stage && input.press[JUMP] && !input.down[POWER]);
        for _ in 0..12 {
            app.advance_frame(raw, &mut input);
        }
        let player = &app.game.as_ref().unwrap().player;
        assert!(player.v.y < 0. && player.p.x > 72.);
        let mut raw = Raw {
            focus: true,
            ..Raw::default()
        };
        raw.set(b'A', true);
        raw.set(b'S', true);
        app.advance_frame(raw, &mut input);
        assert!(input.down[LEFT] && input.down[DOWN] && !input.down[RIGHT]);
    }

    #[test]
    fn e_uses_power_even_with_an_old_custom_binding() {
        let mut app = App::new(Save::default());
        app.save.keys[POWER] = b'G';
        app.save.keys[NEXT] = b'E';
        app.start(0, false);
        let mut input = Input::default();
        let mut raw = Raw {
            focus: true,
            ..Raw::default()
        };
        for _ in 0..120 {
            app.advance_frame(raw, &mut input);
        }
        raw.set(b'E', true);
        raw.set(b'W', true);
        app.advance_frame(raw, &mut input);
        assert!(input.press[POWER] && !input.press[NEXT]);
        assert!(app.game.as_ref().unwrap().player.battery[0] < 100.);
    }

    #[test]
    fn pad_navigates_mania_and_plays_the_act() {
        let mut app = App::new(Save::default());
        let mut input = Input::default();
        let idle = Raw {
            focus: true,
            ..Raw::default()
        };
        let tap = |app: &mut App, input: &mut Input, action| {
            let mut raw = idle;
            raw.pad[action] = true;
            app.advance_frame(raw, input);
            app.advance_frame(idle, input);
        };
        tap(&mut app, &mut input, JUMP);
        tap(&mut app, &mut input, JUMP);
        assert!(app.screen == Screen::Saves);
        tap(&mut app, &mut input, ROLL);
        assert!(app.screen == Screen::Menu);
        tap(&mut app, &mut input, JUMP);
        tap(&mut app, &mut input, JUMP);
        tap(&mut app, &mut input, JUMP);
        assert!(app.screen == Screen::ActIntro);
        tap(&mut app, &mut input, JUMP);
        assert!(app.screen == Screen::Stage);
        tap(&mut app, &mut input, PAUSE);
        assert!(app.screen == Screen::Pause);
        tap(&mut app, &mut input, ROLL);
        assert!(app.screen == Screen::Stage);
        for _ in 0..60 {
            app.advance_frame(idle, &mut input);
        }
        tap(&mut app, &mut input, JUMP);
        assert!(app.game.as_ref().unwrap().player.v.y < -2.);
        let mut raw = idle;
        raw.pad[RIGHT] = true;
        raw.pad[UP] = true;
        raw.pad[POWER] = true;
        for _ in 0..16 {
            app.advance_frame(raw, &mut input);
        }
        let player = &app.game.as_ref().unwrap().player;
        assert!(player.p.x > 90. && player.battery[0] < 100.);
    }

    #[test]
    fn the_local_players_jump_independently() {
        let mut race = race::Race::new(0, 0);
        let mut inputs = [Input::default(), Input::default()];
        let mut raw = Raw {
            focus: true,
            ..Raw::default()
        };
        for _ in 0..198 {
            race.tick(&inputs);
        }
        assert!(race.runners.iter().all(|run| run.player.ground));
        raw.set(32, true);
        raw.set(b'D', true);
        raw.set(37, true);
        for (i, input) in inputs.iter_mut().enumerate() {
            input.update_local(raw, i);
        }
        assert!(inputs[0].press[JUMP] && !inputs[1].press[JUMP]);
        assert!(inputs[0].down[RIGHT] && inputs[1].down[LEFT]);
        race.tick(&inputs);
        assert!(race.runners[0].player.v.y < -4. && race.runners[1].player.ground);
        raw.set(b'F', true);
        for (i, input) in inputs.iter_mut().enumerate() {
            input.update_local(raw, i);
        }
        assert!(inputs[1].press[JUMP]);
        race.tick(&inputs);
        assert!(race.runners[1].player.v.y < -4.);

        raw.set(b'E', true);
        raw.set(b'W', true);
        raw.second_pad[POWER] = true;
        raw.second_pad[UP] = true;
        for (i, input) in inputs.iter_mut().enumerate() {
            input.update_local(raw, i);
        }
        assert!(inputs.iter().all(|input| input.press[POWER]));
        race.tick(&inputs);
        assert!(race.runners.iter().all(|run| run.player.battery[0] < 100.));
    }
}
