//! Retail team colours: the eight shades of each slot colour, read from
//! `game\tunit.pcx`, for the SD unit drawing (palette entries 8..=15).

use crate::render::{PLAYER_COLORS, Rgb};

/// Each slot colour's eight retail shades from `game\tunit.pcx` (one
/// 128 x 1 row: eight pixels per player, coloured by the PCX's own
/// palette), once the client has read it.
static TEAM_RAMPS: std::sync::OnceLock<Vec<[Rgb; 8]>> = std::sync::OnceLock::new();

/// Decode `tunit.pcx` into per-player shade ramps.
pub fn tunit_ramps(pcx: &[u8]) -> Option<Vec<[Rgb; 8]>> {
    if pcx.len() < 128 + 769 || pcx[pcx.len() - 769] != 0x0c {
        return None;
    }
    let bpl = u16::from_le_bytes([pcx[66], pcx[67]]) as usize;
    let mut row = Vec::with_capacity(bpl);
    let mut i = 128;
    while row.len() < bpl && i < pcx.len() - 769 {
        let v = pcx[i];
        i += 1;
        if v >= 0xc0 {
            let n = (v & 0x3f) as usize;
            let c = *pcx.get(i)?;
            i += 1;
            row.extend(std::iter::repeat_n(c, n));
        } else {
            row.push(v);
        }
    }
    let pal = &pcx[pcx.len() - 768..];
    let ramps = row
        .as_chunks::<8>()
        .0
        .iter()
        .map(|c| {
            c.map(|ix| {
                let o = ix as usize * 3;
                Rgb::new(pal[o], pal[o + 1], pal[o + 2])
            })
        })
        .collect::<Vec<_>>();
    (!ramps.is_empty()).then_some(ramps)
}

/// Use the retail shade ramps for the slot colours (SD unit drawing).
pub fn set_team_ramps_from_tunit(pcx: &[u8]) -> bool {
    tunit_ramps(pcx).is_some_and(|r| TEAM_RAMPS.set(r).is_ok())
}

/// Read the retail shades from the install, if there is one.
pub fn load(install: Option<&crate::retail::RetailInstall>) {
    if let Some(pcx) = install.and_then(|i| i.read_by_path("game/tunit.pcx").ok()) {
        set_team_ramps_from_tunit(&pcx);
    }
}

/// `game/tunit.pcx` row index for extra lobby colours beyond the first 8
/// classic slots (`PLAYER_COLORS[0..8]`).
fn tunit_lobby_ramp(team: Rgb) -> Option<usize> {
    use crate::multiplayer::color_rgb;
    const EXTRA: [(usize, usize); 6] = [
        (3, 10),  // Tan
        (6, 9),   // Pale Yellow
        (10, 12), // Pale Green
        (11, 8),  // Green
        (12, 15), // Cyan
        (17, 13), // Bluish Grey
    ];
    EXTRA
        .iter()
        .find(|&&(choice, _)| color_rgb(choice) == team)
        .map(|&(_, ramp)| ramp)
}

/// Look up shade `k` (0 = brightest) for `team` within a decoded `tunit.pcx`
/// table.
pub fn shade_from_ramps(ramps: &[[Rgb; 8]], team: Rgb, k: u8) -> Option<Rgb> {
    let p = PLAYER_COLORS
        .iter()
        .position(|c| *c == team)
        .or_else(|| tunit_lobby_ramp(team))?;
    ramps.get(p).map(|r| r[k as usize & 7])
}

/// Shade `k` (0 = brightest) of a slot or lobby colour, once the ramps are loaded.
pub fn shade(team: Rgb, k: u8) -> Option<Rgb> {
    shade_from_ramps(TEAM_RAMPS.get()?, team, k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunit_rows_decode_into_eight_shades_per_player() {
        // A 16 x 1 PCX: raw bytes for player 0, an RLE run for player 1.
        let mut pcx = vec![0u8; 128];
        pcx[66] = 16;
        pcx.extend([1, 2, 3, 4, 5, 6, 7, 8]);
        pcx.extend([0xc8, 9]);
        pcx.push(0x0c);
        let mut pal = vec![0u8; 768];
        for i in 0..256 {
            pal[i * 3] = i as u8;
        }
        pcx.extend(pal);
        let r = tunit_ramps(&pcx).expect("ramps");
        assert_eq!(r.len(), 2);
        assert_eq!(r[0][0], Rgb::new(1, 0, 0));
        assert_eq!(r[0][7], Rgb::new(8, 0, 0));
        assert_eq!(r[1], [Rgb::new(9, 0, 0); 8]);
    }

    #[test]
    fn extra_lobby_colors_resolve_to_tunit_ramps() {
        let mut ramps = vec![[Rgb(0); 8]; 16];
        ramps[8][0] = Rgb::new(8, 128, 8);
        ramps[9][0] = Rgb::new(252, 252, 124);
        ramps[10][0] = Rgb::new(236, 196, 176);
        ramps[12][0] = Rgb::new(116, 164, 124);
        ramps[13][0] = Rgb::new(144, 144, 184);
        ramps[15][0] = Rgb::new(0, 228, 252);
        assert_eq!(
            shade_from_ramps(&ramps, crate::multiplayer::color_rgb(11), 0),
            Some(Rgb::new(8, 128, 8))
        );
        assert_eq!(
            shade_from_ramps(&ramps, crate::multiplayer::color_rgb(3), 0),
            Some(Rgb::new(236, 196, 176))
        );
        assert_eq!(
            shade_from_ramps(&ramps, crate::multiplayer::color_rgb(17), 0),
            Some(Rgb::new(144, 144, 184))
        );
        assert_eq!(
            shade_from_ramps(&ramps, crate::multiplayer::color_rgb(15), 0),
            None
        );
    }
}
