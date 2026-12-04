// The public backend runs the same physics, levels and moves as the desktop.
#![allow(dead_code)]
#[path = "../src/boss.rs"]
mod boss;
#[path = "../src/game.rs"]
mod game;
#[path = "../src/hero.rs"]
mod hero;
#[path = "../src/input.rs"]
mod input;
#[path = "../src/level.rs"]
mod level;
#[path = "../src/math.rs"]
mod math;
#[path = "../src/net_sim.rs"]
mod net_sim;

use game::{Outcome, Run};
use input::Input;
use std::cell::RefCell;

struct Runner {
    run: Run,
    input: Input,
}

thread_local! {
    static RUNNERS: RefCell<Vec<Option<Runner>>> = const { RefCell::new(Vec::new()) };
}

fn runner(id: u32, action: impl FnOnce(&mut Runner) -> i32) -> i32 {
    RUNNERS.with_borrow_mut(|runners| {
        runners
            .get_mut(id as usize)
            .and_then(Option::as_mut)
            .map_or(-1, action)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn start(course: u32, hero: u32, power: u32) -> i32 {
    if course >= 100 || hero >= 3 || power >= 9 {
        return -1;
    }
    let new = Runner {
        run: net_sim::online_run(course as u8, hero as u8, power as u8),
        input: Input::default(),
    };
    RUNNERS.with_borrow_mut(|runners| {
        if let Some(index) = runners.iter().position(Option::is_none) {
            runners[index] = Some(new);
            index as i32
        } else {
            let index = runners.len();
            runners.push(Some(new));
            index as i32
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn stop(id: u32) {
    RUNNERS.with_borrow_mut(|runners| {
        if let Some(slot) = runners.get_mut(id as usize) {
            *slot = None;
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn tick(id: u32, mask: u32, shared_checkpoint: u32) -> i32 {
    if mask > u32::from(net_sim::INPUT_MASK) {
        return -1;
    }
    runner(id, |player| {
        let run = &mut player.run;
        net_sim::apply_checkpoint(run, shared_checkpoint as usize);
        net_sim::tick(run, &mut player.input, mask as u16);
        run.sound.clear();
        match run.outcome {
            Outcome::Running => 0,
            Outcome::Win => 1,
            Outcome::GameOver => 2,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn snapshot(id: u32, field: u32) -> i32 {
    runner(id, |player| {
        let run = &player.run;
        let p = &run.player;
        match field {
            0 => p.p.x.round() as i32,
            1 => p.p.y.round() as i32,
            2 => {
                if p.face < 0. {
                    -1
                } else {
                    1
                }
            }
            3 => i32::from(net_sim::pose_number(p.pose)),
            4 => i32::from(run.transformed()),
            5 => ((p.p.x / run.level.end.x).clamp(0., 1.) * 1000.) as i32,
            6 => run.selected as i32,
            7 => run.checkpoint as i32,
            8 => run.dticks as i32,
            9 => (run.pose_time() * 1000.).round() as i32,
            _ => -1,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_and_checkpoints_are_simulated() {
        let id = start(0, 0, 0) as u32;
        let x = snapshot(id, 0);
        for _ in 0..80 {
            assert_eq!(tick(id, 1 << input::RIGHT, 0), 0);
        }
        assert!(snapshot(id, 0) > x);
        tick(id, 1 << input::WHEEL, 1);
        assert_eq!(snapshot(id, 6), 1);
        assert_eq!(snapshot(id, 7), 1);
        assert_eq!(tick(id, u32::MAX, 0), -1);
        stop(id);
        assert_eq!(snapshot(id, 0), -1);
    }
}
