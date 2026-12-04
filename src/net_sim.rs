use crate::{
    game::{Pose, Run},
    hero::Hero,
    input::{Input, N, WHEEL},
};

pub const INPUT_MASK: u16 = (1 << N) - 1;

pub fn online_run(course: u8, hero: u8, power: u8) -> Run {
    let mut run = Run::new(course.into(), 0, power.into(), false);
    run.set_hero(Hero::from_byte(hero), 0, 0, 0);
    run
}

pub fn apply_checkpoint(run: &mut Run, checkpoint: usize) {
    run.checkpoint = run.checkpoint.max(checkpoint.min(run.level.flags.len()));
}

pub fn tick(run: &mut Run, input: &mut Input, mask: u16) {
    for action in 0..N {
        let down = mask & (1 << action) != 0;
        input.press[action] = down && !input.down[action];
        input.release[action] = !down && input.down[action];
        input.down[action] = down;
    }
    if input.press[WHEEL] {
        run.selected = (run.selected + 1) % 9;
    }
    run.update(input);
}

pub fn pose_number(pose: Pose) -> u8 {
    match pose {
        Pose::Idle => 0,
        Pose::Walk => 1,
        Pose::Run => 2,
        Pose::Sprint => 3,
        Pose::Jump => 4,
        Pose::Roll => 5,
        Pose::Charge => 6,
        Pose::Wait => 7,
        Pose::Crouch => 8,
        Pose::Brake => 9,
        Pose::Fly => 10,
        Pose::Swim => 11,
        Pose::Hurt => 12,
        Pose::Dead => 13,
        Pose::Win => 14,
        Pose::Cast(i) => 15 + i as u8,
        Pose::Strike => 24,
        Pose::Transform => 25,
    }
}
