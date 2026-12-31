// SPDX-License-Identifier: GPL-3.0-or-later
//! The music runs in the sound card's callback: once built, it must never ask
//! for memory, which could make it wait.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use music::{Accent, Boss, BossState, Color, Moment, Music, Scene};

thread_local! {
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

// SAFETY: the system's allocator does it all; asking is only counted.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ASKED.try_with(|a| a.set(a.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        let _ = ASKED.try_with(|a| a.set(a.get() + 1));
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

#[test]
fn once_built_the_music_asks_for_no_memory() {
    let mut music = Music::new(1, 48_000);
    let states = [BossState::Asleep, BossState::Fighting, BossState::Warning, BossState::Striking, BossState::Stunned];
    let before = ASKED.get();
    assert!(before > 0, "building it does ask");
    for second in 0..60u32 {
        let state = states[second as usize / 4 % 5];
        let boss = Some(Boss { number: second / 20, state, near: 1.0, wear: 0.5 });
        let scene = if second % 13 == 12 { Scene::Lost } else { Scene::Play };
        music.hear(Moment {
            scene,
            level: second / 10,
            fire: 1.0,
            enemies: 1.0,
            hull: 0.1,
            boss,
            ringing: None,
            bomb: false,
            song: [1.0; 4],
        });
        for accent in [
            Accent::Hit,
            Accent::Wave,
            Accent::Opened,
            Accent::Destroyed(Color::Red),
            Accent::Torn(Color::Green),
            Accent::Shot(Color::Blue),
            Accent::Shot(Color::Red),
        ] {
            music.accent(accent);
        }
        if second % 7 == 3 {
            music.accent(Accent::Bomb { lands_in: 0.9 });
            music.accent(Accent::BombBurst);
        }
        for _ in 0..48_000 {
            std::hint::black_box(music.next_frame());
        }
    }
    assert_eq!(ASKED.get() - before, 0);
}
