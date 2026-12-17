//! Rectangle post-effects on [`super::Framebuffer`] (`dim_changed`, cloak
//! refraction, fade).

use super::{Framebuffer, Rgb, SavedRect};

impl Framebuffer {
    /// Darken what was drawn over a saved rectangle (a building remembered
    /// under the SD fog): each changed pixel is scaled by `keep` / 256.
    pub fn dim_changed(&mut self, saved: &SavedRect, keep: u32) {
        for yy in 0..saved.h {
            let row = (saved.y + yy) as usize * self.width as usize + saved.x as usize;
            for xx in 0..saved.w {
                let old = saved.pixels[(yy * saved.w + xx) as usize];
                let new = self.pixels[row + xx as usize];
                if old != new {
                    let ch = |s: u32| ((new >> s) & 0xff) * keep / 256;
                    self.pixels[row + xx as usize] =
                        (new & 0xff00_0000) | (ch(16) << 16) | (ch(8) << 8) | ch(0);
                }
            }
        }
    }

    /// Cloak look: where something was drawn over the saved background,
    /// show the background seen through it, displaced sideways by a
    /// ripple that moves with `phase`, lightly lit by the unit (`keep` /
    /// 256 of the unit's colour).  Retail's cloaked draw function shifts
    /// the screen pixels behind the unit's shape the same way.
    pub fn refract_rect(&mut self, saved: &SavedRect, keep: u8, phase: u32) {
        for yy in 0..saved.h {
            let row = (saved.y + yy) as usize * self.width as usize + saved.x as usize;
            // Two to four pixels, changing every couple of rows.
            let shift = 2 + ((yy as u32 / 2 + phase) % 3) as i32;
            for xx in 0..saved.w {
                let old = saved.pixels[(yy * saved.w + xx) as usize];
                let new = self.pixels[row + xx as usize];
                if old == new {
                    continue;
                }
                let sx = (xx + shift).clamp(0, saved.w - 1);
                let behind = Rgb(saved.pixels[(yy * saved.w + sx) as usize]);
                self.pixels[row + xx as usize] = behind.blend(Rgb(new), keep).0;
            }
        }
    }

    /// Blend what was drawn over a saved rectangle back towards the saved
    /// pixels: `keep` (0..=255) is how much of the new drawing remains.  A
    /// cloaked unit is drawn normally and then faded this way.
    pub fn fade_rect(&mut self, saved: &SavedRect, keep: u8) {
        for yy in 0..saved.h {
            let row = (saved.y + yy) as usize * self.width as usize + saved.x as usize;
            for xx in 0..saved.w {
                let old = Rgb(saved.pixels[(yy * saved.w + xx) as usize]);
                let new = Rgb(self.pixels[row + xx as usize]);
                if old.0 != new.0 {
                    self.pixels[row + xx as usize] = old.blend(new, keep).0;
                }
            }
        }
    }
}
