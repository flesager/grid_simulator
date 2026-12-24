// SPDX-License-Identifier: GPL-3.0-or-later
//! The Bonnacon.

use super::*;

#[test]
fn the_bonnacon_flees_and_fires_at_the_player() {
    let (mut a, _) = facing_boss(1, 4);
    let away = |a: &Adventure| {
        let core = a.arena.boss().unwrap().parts(Role::Core).next().unwrap();
        let ((x, y), p) = (a.arena.structures()[core].center(), a.arena.player());
        (x - p.x).hypot(y - p.y)
    };
    let (mut most, mut hits) = (0, 0);
    for _ in 0..180 * 12 {
        hits += a.step(Input::default()).0.hit as u32;
        most = most.max(a.arena.projectiles().len());
    }
    assert!(most == 5 && hits > 0, "{most} balls at once, {hits} hits on a still player");
    assert!(away(&a) > 80.0, "it lets the player come at {}", away(&a));
    // Dying clears what is in flight.
    a.come_back();
    assert!(a.arena.projectiles().is_empty());
}

#[test]
fn the_bonnacon_trots_even_with_its_back_to_the_wall() {
    // The player near its rump, which it cannot flee: it still moves
    // aside.
    let (mut a, out) = facing_boss(1, 4);
    let core = a.arena.boss().unwrap().parts(Role::Core).next().unwrap();
    let (x, y) = a.arena.structures()[core].center();
    let near = (x + out.0 * 75.0, y + out.1 * 75.0);
    let mut moved = 0;
    for _ in 0..180 * 8 {
        a.arena.move_player_to(near);
        let before = a.arena.boss().unwrap().corner();
        a.step(Input::default());
        a.arena.add_hull(1);
        moved += (a.arena.boss().unwrap().corner() != before) as u32;
    }
    assert!(moved > 60, "{moved} steps in 8 seconds");
}
