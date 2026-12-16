#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave37/agent01.rs
// ===========================================================================
// Wave 37 translation batch 01 (target: `src/client.rs`).
//
// Translated: `0x00555550`, `0x007a5220`, `0x007a52a0`, `0x007af730`,
// `0x007af750`, `0x007af760`, `0x0095ddf0`.
// Skipped: `FUN_0061eeb0` (SEH/string-temporary boilerplate around unrecovered
// opaque callees `FUN_0064c480` and `FUN_0061da70`).

/// Outcome returned by [`w37a01_publish_option_flag`] when the gate check
/// passes and the option object is updated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct W37a01OptionPublishOutcome {
    /// Final EH state tag (`1` for precheck lock path, `2` for normal path).
    pub state: u8,
    /// Whether `FUN_0053b060(obj + 0x24)` ran on the precheck-failure path.
    pub locked_slot_24: bool,
    /// Whether `FUN_0053af40(&variant)` ran after `FUN_0053b1e0` returned false.
    pub applied_variant: bool,
    /// Value written to `*(u8 *)(obj + 0x60)`.
    pub dirty_flag_60: bool,
}

/// `0x00555550`: worker-thread entry trampoline.
///
/// Mirrors the retail sequence over the thread descriptor `param_1`:
/// 1. If the inline thread name at `+0x04` is non-empty (`has_name`), sets
///    the thread description via `FUN_00c66430`.
/// 2. If the affinity mask at `+0x28` is non-zero, applies it via
///    `FUN_00c66410(affinity_mask, 0)`.
/// 3. If the priority at `+0x2c` differs from the default `4`, applies it via
///    `FUN_00c66530(priority)`.
/// 4. Calls virtual `run()` (`vtable[1]`), then virtual deleting destructor
///    `destroy(true)` (`vtable[0](1)`), and returns `0`.
#[allow(clippy::too_many_arguments)]
pub fn w37a01_thread_entry(
    has_name: bool,
    affinity_mask: u32,
    priority: u32,
    set_name: impl FnOnce(),
    set_affinity: impl FnOnce(u32),
    set_priority: impl FnOnce(u32),
    run: impl FnOnce(),
    destroy: impl FnOnce(bool),
) -> u32 {
    if has_name {
        set_name();
    }
    if affinity_mask != 0 {
        set_affinity(affinity_mask);
    }
    if priority != 4 {
        set_priority(priority);
    }
    run();
    destroy(true);
    0
}

/// `0x007a5220`: flushes a pending `U+FFFD` replacement scalar into the UTF-32
/// counter (`FUN_007a4a70` / `crate::client::w36a01_utf32_count`).
///
/// Clears bits `0xc000_0000` of `*state` before invoking the count pass.  When
/// that pass succeeds (`0`), advances `*src_pos` by 1 scalar (`+4` bytes in
/// retail) if bit 31 of the saved state was set; if it fails with a status
/// other than `3`, restores bit 31 from the saved state and sets `0x4000_0000`.
pub fn w37a01_utf32_count_flush_replacement(
    src_pos: &mut usize,
    count: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let saved = *state;
    *state = saved & 0x3fff_ffff;
    let mut rep_pos = 0usize;
    let rc = crate::client::w36a01_utf32_count(&[0xfffd], &mut rep_pos, count, state, flags);
    if rc == 0 {
        if (saved as i32) < 0 {
            *src_pos += 1;
        }
        0
    } else {
        if rc != 3 {
            *state = (saved & 0x8000_0000) | (*state & 0x3fff_ffff) | 0x4000_0000;
        }
        rc
    }
}

/// `0x007a52a0`: flushes a pending `U+FFFD` replacement scalar into `dst`
/// (`FUN_007a4bb0` / `crate::client::w36a01_utf32_copy`).
///
/// Clears bits `0xc000_0000` of `*state` before invoking the copy pass.  When
/// that pass succeeds (`0`), advances `*src_pos` by 1 scalar (`+4` bytes in
/// retail) if bit 31 of the saved state was set; if it fails with a status
/// other than `3`, restores bit 31 from the saved state and sets `0x4000_0000`.
pub fn w37a01_utf32_copy_flush_replacement(
    src_pos: &mut usize,
    dst: &mut [u32],
    dst_pos: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let saved = *state;
    *state = saved & 0x3fff_ffff;
    let mut rep_pos = 0usize;
    let rc = crate::client::w36a01_utf32_copy(&[0xfffd], &mut rep_pos, dst, dst_pos, state, flags);
    if rc == 0 {
        if (saved as i32) < 0 {
            *src_pos += 1;
        }
        0
    } else {
        if rc != 3 {
            *state = (saved & 0x8000_0000) | (*state & 0x3fff_ffff) | 0x4000_0000;
        }
        rc
    }
}

/// `0x007af730`: reads the cached option byte at `+0x04` of the singleton
/// returned by `FUN_007aefe0` when `FUN_00a8de20()` (`is_ready`) is true;
/// returns `0` otherwise.
pub fn w37a01_read_option_flag(
    is_ready: impl FnOnce() -> bool,
    read_byte4: impl FnOnce() -> u8,
) -> u8 {
    if !is_ready() {
        return 0;
    }
    read_byte4()
}

/// `0x007af750`: updates the fourth option-gate byte (`DAT_00f30ef3`) to
/// `value`.
pub fn w37a01_set_option_gate_3(gate_3: &mut u8, value: u8) {
    *gate_3 = value;
}

/// `0x007af760`: publishes boolean/byte `value` to the option singleton
/// (`FUN_007aefe0`), gated by the five global bytes `DAT_00f30ef0..=DAT_00f30ef4`.
///
/// When `value != 0` and any of the five gate bytes is `0`, returns `None`
/// immediately without touching the option object.  Otherwise constructs the
/// variant `(1, value)` and runs either the tagged `+0x78` guard precheck
/// path (`FUN_0053b060`, `dirty_flag_60 = true`, `FUN_0053cac0`, `state = 1`)
/// or the `FUN_0053b1e0` / `FUN_0053af40` apply path (`state = 2`), always
/// finishing with `FUN_0053bda0`.
#[allow(clippy::too_many_arguments)]
pub fn w37a01_publish_option_flag(
    value: u8,
    gates: [u8; 5],
    guard_present: bool,
    obj_flag_60: &mut bool,
    precheck: impl FnOnce(u8) -> bool,
    second_check: impl FnOnce(u8) -> bool,
    on_lock_slot: impl FnOnce(),
    on_apply: impl FnOnce(u8),
    on_commit: impl FnOnce(),
    on_cleanup: impl FnOnce(),
) -> Option<W37a01OptionPublishOutcome> {
    if value != 0 && gates.contains(&0) {
        return None;
    }

    let mut locked_slot_24 = false;
    let mut applied_variant = false;

    let state = if guard_present && !precheck(value) {
        on_lock_slot();
        *obj_flag_60 = true;
        locked_slot_24 = true;
        on_commit();
        1
    } else {
        if !second_check(value) {
            on_apply(value);
            *obj_flag_60 = true;
            applied_variant = true;
        }
        on_commit();
        2
    };
    on_cleanup();

    Some(W37a01OptionPublishOutcome {
        state,
        locked_slot_24,
        applied_variant,
        dirty_flag_60: *obj_flag_60,
    })
}

/// `0x0095ddf0`: reads `n` big-endian bytes from `buf` into a `u32`, reading
/// `0` for each byte past the end of `buf.data` (`FUN_0095ddd0` /
/// `stbtt__buf_get`).  Returns `0` without advancing `buf` when `n <= 0`.
pub fn w37a01_buf_get_be(buf: &mut crate::client::W36a02Buf<'_>, n: i32) -> u32 {
    let mut acc = 0u32;
    if n > 0 {
        for _ in 0..n {
            let byte = crate::client::w36a02_buf_get8(buf);
            acc = (acc << 8) | u32::from(byte);
        }
    }
    acc
}

#[cfg(test)]
mod tests_wave37_agent01 {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn thread_entry_branches() {
        let events = RefCell::new(Vec::new());
        let rc = w37a01_thread_entry(
            true,
            0x0f,
            2,
            || events.borrow_mut().push("name".to_string()),
            |m| events.borrow_mut().push(format!("aff:{m}")),
            |p| events.borrow_mut().push(format!("prio:{p}")),
            || events.borrow_mut().push("run".to_string()),
            |d| events.borrow_mut().push(format!("drop:{d}")),
        );
        assert_eq!(rc, 0);
        assert_eq!(
            *events.borrow(),
            vec!["name", "aff:15", "prio:2", "run", "drop:true"]
        );

        let skipped = RefCell::new(Vec::new());
        let rc2 = w37a01_thread_entry(
            false,
            0,
            4,
            || skipped.borrow_mut().push("name"),
            |_| skipped.borrow_mut().push("aff"),
            |_| skipped.borrow_mut().push("prio"),
            || skipped.borrow_mut().push("run"),
            |_| skipped.borrow_mut().push("drop"),
        );
        assert_eq!(rc2, 0);
        assert_eq!(*skipped.borrow(), vec!["run", "drop"]);
    }

    #[test]
    fn utf32_flush_replacement_helpers() {
        let mut src_pos = 3usize;
        let mut count = 1usize;
        let mut state = 0xc000_0000u32;
        assert_eq!(
            w37a01_utf32_count_flush_replacement(&mut src_pos, &mut count, &mut state, 0),
            0
        );
        assert_eq!(src_pos, 4);
        assert_eq!(count, 2);
        assert_eq!(state, 0x8000_0000);

        let mut src_pos_no_adv = 3usize;
        let mut count2 = 0usize;
        let mut state2 = 0x4000_0000u32;
        assert_eq!(
            w37a01_utf32_count_flush_replacement(&mut src_pos_no_adv, &mut count2, &mut state2, 0),
            0
        );
        assert_eq!(src_pos_no_adv, 3);
        assert_eq!(count2, 1);

        let mut copy_src = 2usize;
        let mut dst = [0u32; 1];
        let mut dst_pos = 0usize;
        let mut state3 = 0xc000_0000u32;
        assert_eq!(
            w37a01_utf32_copy_flush_replacement(
                &mut copy_src,
                &mut dst,
                &mut dst_pos,
                &mut state3,
                0
            ),
            0
        );
        assert_eq!(copy_src, 3);
        assert_eq!(dst, [0xfffd]);
        assert_eq!(dst_pos, 1);

        // Full destination returns 2 and re-arms bit 0x4000_0000 while keeping bit 31.
        let mut full_src = 5usize;
        let mut full_dst = [0u32; 0];
        let mut full_dst_pos = 0usize;
        let mut full_state = 0xc000_0000u32;
        assert_eq!(
            w37a01_utf32_copy_flush_replacement(
                &mut full_src,
                &mut full_dst,
                &mut full_dst_pos,
                &mut full_state,
                0
            ),
            2
        );
        assert_eq!(full_src, 5);
        assert_eq!(full_state & 0xc000_0000, 0xc000_0000);
    }

    #[test]
    fn option_flag_read_gate_and_publish() {
        assert_eq!(w37a01_read_option_flag(|| false, || 9), 0);
        assert_eq!(w37a01_read_option_flag(|| true, || 7), 7);

        let mut gate_3 = 0u8;
        w37a01_set_option_gate_3(&mut gate_3, 1);
        assert_eq!(gate_3, 1);

        // Nonzero value blocked by any zero gate byte.
        let mut flag60 = false;
        assert_eq!(
            w37a01_publish_option_flag(
                1,
                [1, 1, 0, 1, 1],
                true,
                &mut flag60,
                |_| unreachable!(),
                |_| unreachable!(),
                || unreachable!(),
                |_| unreachable!(),
                || unreachable!(),
                || unreachable!(),
            ),
            None
        );

        // Value 0 bypasses the gate check and runs precheck takeover when precheck returns false.
        let trace = RefCell::new(Vec::new());
        let out1 = w37a01_publish_option_flag(
            0,
            [0, 0, 0, 0, 0],
            true,
            &mut flag60,
            |v| {
                trace.borrow_mut().push(format!("pre:{v}"));
                false
            },
            |_| unreachable!(),
            || trace.borrow_mut().push("lock24".to_string()),
            |_| unreachable!(),
            || trace.borrow_mut().push("commit".to_string()),
            || trace.borrow_mut().push("cleanup".to_string()),
        );
        assert_eq!(
            out1,
            Some(W37a01OptionPublishOutcome {
                state: 1,
                locked_slot_24: true,
                applied_variant: false,
                dirty_flag_60: true,
            })
        );
        assert!(flag60);
        assert_eq!(
            *trace.borrow(),
            vec!["pre:0", "lock24", "commit", "cleanup"]
        );

        // Normal path with second_check returning false applies variant and sets flag60.
        let mut flag60_b = false;
        let trace2 = RefCell::new(Vec::new());
        let out2 = w37a01_publish_option_flag(
            1,
            [1, 1, 1, 1, 1],
            false,
            &mut flag60_b,
            |_| unreachable!(),
            |v| {
                trace2.borrow_mut().push(format!("chk:{v}"));
                false
            },
            || unreachable!(),
            |v| trace2.borrow_mut().push(format!("apply:{v}")),
            || trace2.borrow_mut().push("commit".to_string()),
            || trace2.borrow_mut().push("cleanup".to_string()),
        );
        assert_eq!(
            out2,
            Some(W37a01OptionPublishOutcome {
                state: 2,
                locked_slot_24: false,
                applied_variant: true,
                dirty_flag_60: true,
            })
        );
        assert!(flag60_b);
        assert_eq!(
            *trace2.borrow(),
            vec!["chk:1", "apply:1", "commit", "cleanup"]
        );
    }

    #[test]
    fn buf_get_be_reads_and_pads_eof() {
        let data = [0x12u8, 0x34, 0x56];
        let mut buf = crate::client::W36a02Buf::new(&data);
        assert_eq!(w37a01_buf_get_be(&mut buf, 0), 0);
        assert_eq!(w37a01_buf_get_be(&mut buf, -2), 0);
        assert_eq!(buf.cursor, 0);

        assert_eq!(w37a01_buf_get_be(&mut buf, 2), 0x1234);
        assert_eq!(buf.cursor, 2);

        // Reading 3 bytes with only 1 byte left pads trailing bytes with 0.
        assert_eq!(w37a01_buf_get_be(&mut buf, 3), 0x0056_0000);
        assert_eq!(buf.cursor, 3);
    }
}
