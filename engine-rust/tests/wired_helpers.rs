//! Regression tests for retail wave helpers wired directly into engine paths.

use galaxycraft::client::w31a08_scroll_direction;
use galaxycraft::menu::GameOptions;
use galaxycraft::render::{Framebuffer, Rgb};
use galaxycraft::team_colors::tunit_ramps;

#[test]
fn tunit_ramps_uses_w26a13_pcx_rle_decode_for_runs_and_literals() {
    let mut pcx = vec![0u8; 128];
    pcx[66] = 16; // 2 players * 8 shades
    pcx.extend([1, 2, 3, 4, 5, 6, 7, 8]);
    pcx.extend([0xc8, 9]);
    pcx.push(0x0c);
    let mut pal = vec![0u8; 768];
    for i in 0..256 {
        pal[i * 3 + 1] = i as u8;
    }
    pcx.extend(pal);
    let ramps = tunit_ramps(&pcx).expect("valid 16x1 PCX");
    assert_eq!(ramps.len(), 2);
    assert_eq!(ramps[0][0], Rgb::new(0, 1, 0));
    assert_eq!(ramps[0][7], Rgb::new(0, 8, 0));
    assert_eq!(ramps[1], [Rgb::new(0, 9, 0); 8]);
}

#[test]
fn framebuffer_line_clips_all_four_edges_and_rejects_offscreen() {
    let c = Rgb::new(10, 200, 30);
    let mut fb = Framebuffer::new(16, 12);
    fb.line(-5, 3, 25, 3, c);
    assert_eq!(fb.get(0, 3), c);
    assert_eq!(fb.get(15, 3), c);
    assert_eq!(fb.get(0, 2), Rgb(0));

    fb.line(7, -10, 7, 30, c);
    assert_eq!(fb.get(7, 0), c);
    assert_eq!(fb.get(7, 11), c);

    let mut empty = Framebuffer::new(16, 12);
    empty.line(-20, -5, -1, 20, c);
    assert!(empty.pixels.iter().all(|&p| p == 0));
}

#[test]
fn mixer_gains_clamps_out_of_range_and_respects_enable_flags() {
    let mut opts = GameOptions {
        music_enabled: true,
        sfx_enabled: true,
        music_volume: 1.5,
        sfx_volume: -0.25,
        ..GameOptions::default()
    };
    assert_eq!(opts.mixer_gains(), (1.0, 0.0));
    opts.music_enabled = false;
    opts.sfx_volume = 0.72;
    assert_eq!(opts.mixer_gains(), (0.0, 0.72));
}

#[test]
fn w31a08_scroll_direction_matches_arrow_key_vectors() {
    let dir = |left, up, right, down| {
        w31a08_scroll_direction(None, &|vk| match vk {
            0x25 => left,
            0x26 => up,
            0x27 => right,
            0x28 => down,
            _ => false,
        })
    };
    assert_eq!(dir(false, false, false, false), (0, 0));
    assert_eq!(dir(true, false, false, false), (-1, 0));
    assert_eq!(dir(false, true, false, false), (0, -1));
    assert_eq!(dir(false, false, true, true), (1, 1));
    assert_eq!(dir(true, true, false, false), (-1, -1));
}
