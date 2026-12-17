use super::*;

#[test]
fn lo_files_give_their_used_slots_and_refuse_garbage() {
    // Supply Depot shape: 2 frames, 22 slots, only slot 0 used.
    let mut d = Vec::new();
    d.extend_from_slice(&2u32.to_le_bytes());
    d.extend_from_slice(&22u32.to_le_bytes());
    d.extend_from_slice(&16u32.to_le_bytes());
    d.extend_from_slice(&60u32.to_le_bytes());
    for frame in 0..2 {
        let _ = frame;
        d.extend_from_slice(&[(-23i8) as u8, (-26i8) as u8]);
        for _ in 1..22 {
            d.extend_from_slice(&[127, 127]);
        }
    }
    assert_eq!(parse_lo_slots(&d), Some(vec![(0, -23, -26)]));
    assert_eq!(parse_lo_slots(&d[..20]), None, "cut short");
    assert_eq!(parse_lo_slots(b"garbage"), None);
    let mut huge = d.clone();
    huge[4..8].copy_from_slice(&100_000u32.to_le_bytes());
    assert_eq!(parse_lo_slots(&huge), None, "slot count capped");
}

#[test]
fn more_slots_burn_as_hit_points_fall() {
    assert_eq!(burning_slots(5, 1.0), 0);
    assert_eq!(burning_slots(5, 0.7), 0);
    assert_eq!(burning_slots(5, 0.5), 3);
    assert_eq!(burning_slots(5, 0.2), 5);
    assert_eq!(burning_slots(1, 0.5), 1, "the depot's single fire");
    assert_eq!(burning_slots(0, 0.1), 0);
}

#[test]
fn facings_follow_the_screen_compass() {
    assert_eq!(facing_of(0, -10), 0, "up");
    assert_eq!(facing_of(10, 0), 64, "right");
    assert_eq!(facing_of(0, 10), 128, "down");
    assert_eq!(facing_of(-10, 0), 192, "left");
}

/// Differential test against the retail direction routine
/// (`0x005692b0` with the arctangent search `0x00569120`): the engine's
/// floating-point `facing_of` must agree with the retail table lookup to
/// within one facing unit.  The retail table (64 ascending `tan * 256`
/// bounds) is rebuilt analytically, so no retail data is needed.
#[test]
fn facing_matches_the_retail_direction_routine() {
    use crate::sim::{w15a04_direction, w16a04_signed_table_search};
    let table: Vec<u32> = (0..0x40)
        .map(|k| ((k as f64 * std::f64::consts::PI / 128.0).tan() * 256.0).round() as u32)
        .collect();
    let mut worst = 0;
    for dy in (-300..=300).step_by(7) {
        for dx in (-300..=300).step_by(7) {
            if dx == 0 && dy == 0 {
                continue;
            }
            let retail = w15a04_direction(0, 0, dx, dy, |v| w16a04_signed_table_search(v, &table));
            let retail = retail.rem_euclid(256);
            let mine = facing_of(dx, dy) as i32;
            let diff = (retail - mine).rem_euclid(256);
            let diff = diff.min(256 - diff);
            worst = worst.max(diff);
            assert!(diff <= 1, "({dx},{dy}): retail {retail} engine {mine}");
        }
    }
    assert!(worst <= 1);
}
