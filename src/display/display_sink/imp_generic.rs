// given this is not built for aarch64 or x86_64 targets anymore... probably best checked with
// something like
// > cargo +stable check --target riscv64gc-unknown-linux-musl
// or maybe i686..

/// append `data` to `buf`, assuming `data` is less than 8 bytes and that `buf` has enough space
/// remaining to hold all bytes in `data`.
///
/// Safety: callers must ensure that `buf.capacity() - buf.len() >= data.len()`.
#[inline(always)]
pub unsafe fn append_string_lt_8_unchecked(buf: &mut alloc::string::String, data: &str) {
    // safety: `data` is utf-8 so buf is utf-8 with utf-8 appended
    let buf_bytes = unsafe { buf.as_mut_vec() };
    let len = data.len();
    let mut dest = buf_bytes.as_mut_ptr().add(buf_bytes.len());
    let mut src = data.as_ptr();
    if len & 4 != 0 {
        (dest as *mut u32).write_unaligned((src as *mut u32).read_unaligned());
        dest = dest.add(4);
        src = src.add(4);
    }
    if len & 2 != 0 {
        (dest as *mut u16).write_unaligned((src as *mut u16).read_unaligned());
        dest = dest.add(2);
        src = src.add(2);
    }
    if len & 1 != 0 {
        *dest = *src;
    }
    buf_bytes.set_len(buf_bytes.len() + len);
}

/// append `data` to `buf`, assuming `data` is less than 16 bytes and that `buf` has enough space
/// remaining to hold all bytes in `data`.
///
/// Safety: callers must ensure that `buf.capacity() - buf.len() >= data.len()`.
#[inline(always)]
pub unsafe fn append_string_lt_16_unchecked(buf: &mut alloc::string::String, data: &str) {
    // safety: `data` is utf-8 so buf is utf-8 with utf-8 appended
    let buf_bytes = unsafe { buf.as_mut_vec() };
    let len = data.len();
    let mut dest = buf_bytes.as_mut_ptr().add(buf_bytes.len());
    let mut src = data.as_ptr();
    if len & 8 != 0 {
        (dest as *mut u64).write_unaligned((src as *mut u64).read_unaligned());
        dest = dest.add(8);
        src = src.add(8);
    }
    if len & 4 != 0 {
        (dest as *mut u32).write_unaligned((src as *mut u32).read_unaligned());
        dest = dest.add(4);
        src = src.add(4);
    }
    if len & 2 != 0 {
        (dest as *mut u16).write_unaligned((src as *mut u16).read_unaligned());
        dest = dest.add(2);
        src = src.add(2);
    }
    if len & 1 != 0 {
        *dest = *src;
    }
    buf_bytes.set_len(buf_bytes.len() + len);
}

/// append `data` to `buf`, assuming `data` is less than 32 bytes and that `buf` has enough space
/// remaining to hold all bytes in `data`.
///
/// Safety: callers must ensure that `buf.capacity() - buf.len() >= data.len()`.
#[inline(always)]
pub unsafe fn append_string_lt_32_unchecked(buf: &mut alloc::string::String, data: &str) {
    // safety: `data` is utf-8 so buf is utf-8 with utf-8 appended
    let buf_bytes = unsafe { buf.as_mut_vec() };
    let len = data.len();
    let mut dest = buf_bytes.as_mut_ptr().add(buf_bytes.len());
    let mut src = data.as_ptr();
    if len & 16 != 0 {
        (dest as *mut u64).write_unaligned((src as *mut u64).read_unaligned());
        dest = dest.add(8);
        src = src.add(8);
        (dest as *mut u64).write_unaligned((src as *mut u64).read_unaligned());
        dest = dest.add(8);
        src = src.add(8);
    }
    if len & 8 != 0 {
        (dest as *mut u64).write_unaligned((src as *mut u64).read_unaligned());
        dest = dest.add(8);
        src = src.add(8);
    }
    if len & 4 != 0 {
        (dest as *mut u32).write_unaligned((src as *mut u32).read_unaligned());
        dest = dest.add(4);
        src = src.add(4);
    }
    if len & 2 != 0 {
        (dest as *mut u16).write_unaligned((src as *mut u16).read_unaligned());
        dest = dest.add(2);
        src = src.add(2);
    }
    if len & 1 != 0 {
        *dest = *src;
    }
    buf_bytes.set_len(buf_bytes.len() + len);
}
