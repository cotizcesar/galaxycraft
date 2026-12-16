#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave36/agent06.rs
// ===========================================================================
// Wave 36 translation batch 06 (staging).
//
// Window: queue: 8 addresses, module `runtime.rs`.
// Translated: `0x00c9efcf`, `0x00c9f0ec`, `0x00c9f126`, `0x00ca03a4`.
// Skipped:
// - `FUN_00567eb0`: `patches=1`, opaque weapon/unit globals ending in
//   non-returning `FUN_005b4cd0`.
// - `FUN_0057dde0`: `patches=17`, opaque global `DAT_00f02d24` and call chain
//   ending in non-returning `FUN_00c86b6e`.
// - `FUN_005a6990`: SEH frame ending in `invalidInstructionException`.
// - `FUN_005ccbd0`: `rdtsc` + `FUN_004a97c0` anti-tamper obfuscation ending in
//   non-returning `FUN_00c87420`.

/// `0x00c9efcf`: parse a CRT `NAN` / `NAN(...)` token starting at `*ch`.
///
/// Matches `"NAN"`/`"nan"` (`DAT_00e503a0`/`DAT_00e503a4`), ungets and re-reads
/// the lookahead byte (`FUN_00ca03a4` + `FUN_00c9fa56`), then checks for an
/// optional parenthesized payload:
/// - `"(SNAN)"` / `"(snan)"` (`FUN_00c9f126`) -> unget lookahead, return `5`
/// - `"(IND)"` / `"(ind)"` (`FUN_00c9f0ec`) -> unget lookahead, return `6`
/// - `"([0-9A-Za-z_]*)"` -> return `4`
/// - anything else -> invoke `on_fail` (`FUN_00c9f914`) and return `4` when it
///   returns non-zero or `7` when it returns `0`.
pub fn w36a06_parse_nan<C>(
    ctx: &mut C,
    ch: &mut u8,
    mut next_byte: impl FnMut(&mut C) -> u8,
    mut unget_byte: impl FnMut(&mut C, i8),
    on_fail: impl FnOnce(&mut C) -> u8,
) -> i32 {
    const UPPER_NAN: [u8; 3] = *b"NAN";
    const LOWER_NAN: [u8; 3] = *b"nan";

    for i in 0..3 {
        if *ch != UPPER_NAN[i] && *ch != LOWER_NAN[i] {
            on_fail(ctx);
            return 7;
        }
        *ch = next_byte(ctx);
    }

    unget_byte(ctx, *ch as i8);
    *ch = next_byte(ctx);

    if *ch == b'(' {
        *ch = next_byte(ctx);
        if w36a06_match_snan_paren(ch, || next_byte(ctx)) {
            unget_byte(ctx, *ch as i8);
            return 5;
        }
        if w36a06_match_ind_paren(ch, || next_byte(ctx)) {
            unget_byte(ctx, *ch as i8);
            return 6;
        }
        while *ch != b')' {
            let c = *ch;
            if c == 0
                || (c.wrapping_sub(b'0') > 9
                    && c.wrapping_sub(b'a') > 25
                    && c.wrapping_sub(b'A') > 25
                    && c != b'_')
            {
                return if on_fail(ctx) != 0 { 4 } else { 7 };
            }
            *ch = next_byte(ctx);
        }
        return 4;
    }

    if on_fail(ctx) != 0 { 4 } else { 7 }
}

/// `0x00c9f0ec`: match case-insensitive `"IND)"` (`DAT_00e503b8`/`DAT_00e503bc`)
/// starting at `*ch`, advancing `*ch` via `next_byte` (`FUN_00c9fa56`) on each
/// matched byte. Returns `true` when all 4 bytes match (leaving `*ch` set to
/// the byte after `')'`).
pub fn w36a06_match_ind_paren(ch: &mut u8, mut next_byte: impl FnMut() -> u8) -> bool {
    const UPPER: [u8; 4] = *b"IND)";
    const LOWER: [u8; 4] = *b"ind)";

    let mut i = 0;
    while *ch == UPPER[i] || *ch == LOWER[i] {
        *ch = next_byte();
        i += 1;
        if i == 4 {
            return true;
        }
    }
    false
}

/// `0x00c9f126`: match case-insensitive `"SNAN)"` (`DAT_00e503a8`/`DAT_00e503b0`)
/// starting at `*ch`, advancing `*ch` via `next_byte` (`FUN_00c9fa56`) on each
/// matched byte. Returns `true` when all 5 bytes match (leaving `*ch` set to
/// the byte after `')'`).
pub fn w36a06_match_snan_paren(ch: &mut u8, mut next_byte: impl FnMut() -> u8) -> bool {
    const UPPER: [u8; 5] = *b"SNAN)";
    const LOWER: [u8; 5] = *b"snan)";

    let mut i = 0;
    while *ch == UPPER[i] || *ch == LOWER[i] {
        *ch = next_byte();
        i += 1;
        if i == 5 {
            return true;
        }
    }
    false
}

/// `0x00ca03a4`: decrement the 64-bit consumed-byte counter `count` by 1 and,
/// when `(limit == 0 || *count <= limit)` and `ch` is neither `0` nor `-1`,
/// push `i32::from(ch)` back via `unget` (`FUN_00ca03eb`).
pub fn w36a06_unget_bounded_char(count: &mut u64, limit: u64, ch: i8, unget: impl FnOnce(i32)) {
    *count = count.wrapping_sub(1);
    if (limit == 0 || *count <= limit) && ch != 0 && ch != -1 {
        unget(i32::from(ch));
    }
}

#[cfg(test)]
mod tests_wave36_agent06 {
    use super::*;

    struct Stream<'a> {
        bytes: &'a [u8],
        pos: usize,
        limit: u64,
        count: u64,
        ungets: Vec<i32>,
    }

    impl<'a> Stream<'a> {
        fn new(bytes: &'a [u8], limit: u64) -> Self {
            Self {
                bytes,
                pos: 0,
                limit,
                count: 0,
                ungets: Vec::new(),
            }
        }

        fn next_byte(&mut self) -> u8 {
            self.count = self.count.wrapping_add(1);
            if (self.limit == 0 || self.count <= self.limit) && self.pos < self.bytes.len() {
                let b = self.bytes[self.pos];
                self.pos += 1;
                return b;
            }
            0
        }

        fn unget_bounded(&mut self, ch: i8) {
            let ungets = &mut self.ungets;
            let pos = &mut self.pos;
            w36a06_unget_bounded_char(&mut self.count, self.limit, ch, |c| {
                ungets.push(c);
                *pos = pos.saturating_sub(1);
            });
        }
    }

    #[test]
    fn parse_nan_variants() {
        // SNAN payload (mixed case) -> 5 and ungets trailing byte.
        let mut s = Stream::new(b"aN(sNaN)x", 0);
        let mut ch = b'N';
        let res = w36a06_parse_nan(
            &mut s,
            &mut ch,
            Stream::next_byte,
            Stream::unget_bounded,
            |_| 0,
        );
        assert_eq!(res, 5);
        assert_eq!(s.ungets, vec![i32::from(b'(' as i8), i32::from(b'x' as i8)]);

        // IND payload -> 6 and ungets trailing byte.
        let mut s = Stream::new(b"an(Ind)y", 0);
        let mut ch = b'n';
        let res = w36a06_parse_nan(
            &mut s,
            &mut ch,
            Stream::next_byte,
            Stream::unget_bounded,
            |_| 0,
        );
        assert_eq!(res, 6);
        assert_eq!(s.ungets, vec![i32::from(b'(' as i8), i32::from(b'y' as i8)]);

        // Alphanumeric/underscore payload -> 4.
        let mut s = Stream::new(b"AN(Pay_09Z)", 0);
        let mut ch = b'N';
        let res = w36a06_parse_nan(
            &mut s,
            &mut ch,
            Stream::next_byte,
            Stream::unget_bounded,
            |_| 0,
        );
        assert_eq!(res, 4);

        // Invalid payload character -> calls on_fail (0 -> 7, non-zero -> 4).
        let mut s = Stream::new(b"an(ab!)", 0);
        let mut ch = b'n';
        assert_eq!(
            w36a06_parse_nan(
                &mut s,
                &mut ch,
                Stream::next_byte,
                Stream::unget_bounded,
                |_| 0
            ),
            7
        );
        let mut s = Stream::new(b"an(ab!)", 0);
        let mut ch = b'n';
        assert_eq!(
            w36a06_parse_nan(
                &mut s,
                &mut ch,
                Stream::next_byte,
                Stream::unget_bounded,
                |_| 1
            ),
            4
        );

        // Bare "NAN" without '(' -> depends on on_fail.
        let mut s = Stream::new(b"AN ", 0);
        let mut ch = b'N';
        assert_eq!(
            w36a06_parse_nan(
                &mut s,
                &mut ch,
                Stream::next_byte,
                Stream::unget_bounded,
                |_| 1
            ),
            4
        );

        // Prefix mismatch -> calls on_fail and returns 7.
        let mut failed = false;
        let mut s = Stream::new(b"NF", 0);
        let mut ch = b'I';
        let res = w36a06_parse_nan(
            &mut s,
            &mut ch,
            Stream::next_byte,
            Stream::unget_bounded,
            |_| {
                failed = true;
                1
            },
        );
        assert!(failed);
        assert_eq!(res, 7);
    }

    #[test]
    fn match_ind_and_snan_paren() {
        let rest = b"nD)z";
        let mut pos = 0;
        let mut ch = b'I';
        assert!(w36a06_match_ind_paren(&mut ch, || {
            let b = rest[pos];
            pos += 1;
            b
        }));
        assert_eq!(ch, b'z');

        let bad = b"nX)";
        let mut pos = 0;
        let mut ch = b'i';
        assert!(!w36a06_match_ind_paren(&mut ch, || {
            let b = bad[pos];
            pos += 1;
            b
        }));
        assert_eq!(ch, b'X');

        let rest = b"NaN)q";
        let mut pos = 0;
        let mut ch = b's';
        assert!(w36a06_match_snan_paren(&mut ch, || {
            let b = rest[pos];
            pos += 1;
            b
        }));
        assert_eq!(ch, b'q');

        let bad = b"nan_";
        let mut pos = 0;
        let mut ch = b'S';
        assert!(!w36a06_match_snan_paren(&mut ch, || {
            let b = bad[pos];
            pos += 1;
            b
        }));
        assert_eq!(ch, b'_');
    }

    #[test]
    fn unget_bounded_char_limits_and_sentinels() {
        // Under limit, valid char -> invokes unget with sign-extended i8.
        let mut count = 3;
        let mut got = None;
        w36a06_unget_bounded_char(&mut count, 5, -2, |c| got = Some(c));
        assert_eq!(count, 2);
        assert_eq!(got, Some(-2));

        // 64-bit borrow across low 32 bits, limit == 0 (unlimited).
        let mut count = 0x1_0000_0000;
        let mut got = None;
        w36a06_unget_bounded_char(&mut count, 0, b'A' as i8, |c| got = Some(c));
        assert_eq!(count, 0xffff_ffff);
        assert_eq!(got, Some(i32::from(b'A')));

        // Past limit -> decrements count but does not unget.
        let mut count = 7;
        let mut got = None;
        w36a06_unget_bounded_char(&mut count, 5, b'A' as i8, |c| got = Some(c));
        assert_eq!(count, 6);
        assert_eq!(got, None);

        // Sentinels 0 and -1 -> never unget.
        let mut count = 2;
        let mut got = None;
        w36a06_unget_bounded_char(&mut count, 5, 0, |c| got = Some(c));
        w36a06_unget_bounded_char(&mut count, 5, -1, |c| got = Some(c));
        assert_eq!(count, 0);
        assert_eq!(got, None);
    }
}
