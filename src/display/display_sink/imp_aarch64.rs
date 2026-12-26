//! `imp_aarch64` has specialized copies to append short strings to strings. buffer sizing must be
//! handled by callers, in all cases.
//!
//! the structure of all implementations here is, essentially, to take the size of the data to
//! append and execute a copy for each bit set in that size, from highest to lowest. some bits are
//! simply never checked if the input is promised to never be that large - if a string to append is
//! only 0..7 bytes long, it is sufficient to only look at the low three bits to copy all bytes.
//!
//! in this way, it is slightly more efficient to right-size which append function is used, if the
//! maximum size of input strings can be bounded well. if the maximum size of input strings cannot
//! be bounded, you shouldn't be using these functions.

/// append `data` to `buf`, assuming `data` is less than 8 bytes and that `buf` has enough space
/// remaining to hold all bytes in `data`.
///
/// Safety: callers must ensure that `buf.capacity() - buf.len() >= data.len()`.
#[inline(always)]
pub unsafe fn append_string_lt_8_unchecked(buf: &mut alloc::string::String, data: &str) {
    // Safety: we are appending only valid utf8 strings to `self.buf`, as `s` is known to
    // be valid utf8
    let buf = unsafe { buf.as_mut_vec() };
    let new_bytes = data.as_bytes();

    unsafe {
        let dest = buf.as_mut_ptr().offset(buf.len() as isize);
        let src = new_bytes.as_ptr();

        let rem = new_bytes.len() as isize;

        // set_len early because there is no way to avoid the following asm!() writing that
        // same number of bytes into buf
        buf.set_len(buf.len() + new_bytes.len());

        core::arch::asm!(
            "28:",
            "tbz {rem:w}, #2, 29f",
            "ldr {buf:w}, [{src}], #4",
            "str {buf:w}, [{dest}], #4",
            "29:",
            "tbz {rem:w}, #1, 30f",
            "ldrh {buf:w}, [{src}], #2",
            "strh {buf:w}, [{dest}], #2",
            "30:",
            "tbz {rem:w}, #0, 31f",
            "ldrb {buf:w}, [{src}]",
            "strb {buf:w}, [{dest}]",
            "31:",
            src = inout(reg) src => _,
            dest = inout(reg) dest => _,
            rem = in(reg) rem,
            buf = out(reg) _,
            options(nostack),
        );
    }
}

/// append `data` to `buf`, assuming `data` is less than 16 bytes and that `buf` has enough space
/// remaining to hold all bytes in `data`.
///
/// Safety: callers must ensure that `buf.capacity() - buf.len() >= data.len()`.
#[inline(always)]
pub unsafe fn append_string_lt_16_unchecked(buf: &mut alloc::string::String, data: &str) {
    // Safety: we are appending only valid utf8 strings to `self.buf`, as `s` is known to
    // be valid utf8
    let buf = unsafe { buf.as_mut_vec() };
    let new_bytes = data.as_bytes();

    unsafe {
        let dest = buf.as_mut_ptr().offset(buf.len() as isize);
        let src = new_bytes.as_ptr();

        let rem = new_bytes.len() as isize;

        // set_len early because there is no way to avoid the following asm!() writing that
        // same number of bytes into buf
        buf.set_len(buf.len() + new_bytes.len());

        core::arch::asm!(
            "27:",
            "tbz {rem:w}, #3, 28f",
            "ldr {buf:x}, [{src}], #8",
            "str {buf:x}, [{dest}], #8",
            "28:",
            "tbz {rem:w}, #2, 29f",
            "ldr {buf:w}, [{src}], #4",
            "str {buf:w}, [{dest}], #4",
            "29:",
            "tbz {rem:w}, #1, 30f",
            "ldrh {buf:w}, [{src}], #2",
            "strh {buf:w}, [{dest}], #2",
            "30:",
            "tbz {rem:w}, #0, 31f",
            "ldrb {buf:w}, [{src}]",
            "strb {buf:w}, [{dest}]",
            "31:",
            src = inout(reg) src => _,
            dest = inout(reg) dest => _,
            rem = in(reg) rem,
            buf = out(reg) _,
            options(nostack),
        );
    }
}

/// append `data` to `buf`, assuming `data` is less than 32 bytes and that `buf` has enough space
/// remaining to hold all bytes in `data`.
///
/// Safety: callers must ensure that `buf.capacity() - buf.len() >= data.len()`.
#[inline(always)]
pub unsafe fn append_string_lt_32_unchecked(buf: &mut alloc::string::String, data: &str) {
    // Safety: we are appending only valid utf8 strings to `self.buf`, as `s` is known to
    // be valid utf8
    let buf = unsafe { buf.as_mut_vec() };
    let new_bytes = data.as_bytes();

    unsafe {
        let dest = buf.as_mut_ptr().offset(buf.len() as isize);
        let src = new_bytes.as_ptr();

        let rem = new_bytes.len() as isize;

        // set_len early because there is no way to avoid the following asm!() writing that
        // same number of bytes into buf
        buf.set_len(buf.len() + new_bytes.len());

        core::arch::asm!(
            "26:",
            "tbz {rem:w}, #4, 27f",
            "ldr {buf:x}, [{src}], #8",
            "str {buf:x}, [{dest}], #8",
            "ldr {buf:x}, [{src}], #8",
            "str {buf:x}, [{dest}], #8",
            "27:",
            "tbz {rem:w}, #3, 28f",
            "ldr {buf:x}, [{src}], #8",
            "str {buf:x}, [{dest}], #8",
            "28:",
            "tbz {rem:w}, #2, 29f",
            "ldr {buf:w}, [{src}], #4",
            "str {buf:w}, [{dest}], #4",
            "29:",
            "tbz {rem:w}, #1, 30f",
            "ldrh {buf:w}, [{src}], #2",
            "strh {buf:w}, [{dest}], #2",
            "30:",
            "tbz {rem:w}, #0, 31f",
            "ldrb {buf:w}, [{src}]",
            "strb {buf:w}, [{dest}]",
            "31:",
            src = inout(reg) src => _,
            dest = inout(reg) dest => _,
            rem = in(reg) rem,
            buf = out(reg) _,
            options(nostack),
        );
    }
}
