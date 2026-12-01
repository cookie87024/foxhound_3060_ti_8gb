//! The title's texture level pool limit, sized for the console, lowered at
//! load (`VICTORY_TITLE_TEX_POOL_MB=<mb>`; off without it).
//!
//! Ported from ReTerryDavis/ReVIctory `e1ce7a3` (`stream_limits.rs`, author
//! zeex64, GPL-3.0-or-later), the pool part only: that file's two other
//! switches (`VICTORY_TITLE_STREAM_RING`, `VICTORY_TITLE_TEX_JOB_CAPS`)
//! raise streaming throughput and are left out. `Patched`, `matches` and
//! `write_code` come from its `constant_ring.rs`, which this tree does not
//! have.
//!
//! What the title does (game_scarlett_master.exe 1.0.2.1, image offsets):
//!
//! - **The texture level pool's limit.** +0x2479690 (`vic_InitStreamingBudgets`)
//!   sets the bytes of levels the title holds at most: 6,236 MB, or 3,977 MB
//!   on a Series S (+0x9c3e060). A level that would pass it is not taken and
//!   the over-limit mark is set (+0x98d26d0, by +0x221c0c0 and +0x14c640),
//!   which the texture manager asks about as it begins its frame (+0x9da980):
//!   with the mark it takes another cut-off for what it looks at than
//!   without. What it then does was not followed.
//!
//!   The title holds some 3 GB of levels (3,036 MB, peak 3,474, of 6,236 in
//!   play-20261128-164643-fast-softpages), and a card with 11 GB for this
//!   process has 3 to 3.5 GB left for their copies: the layer then lets copies
//!   go by age, where the title knows what it looks at.
//!
//!   `VICTORY_TITLE_TEX_POOL_MB=<mb>` (1,024 to 6,236): the limit. What could
//!   break: textures that stay at few levels, or whose levels are taken and
//!   let go over and over at the limit; and what else reads the limit
//!   (+0x19f4df0, +0xc17f40) was not followed. Never raised: the memory behind
//!   it is the title's own heaps.
//!
//! Each place's bytes (the whole function prefix) are compared before
//! anything is written; another build of the title is left alone and said so.

/// What became of a site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Patched {
    Done,
    /// Its bytes are not the ones expected: left alone.
    Differs,
    /// Outside the image, or Windows refused.
    Failed(&'static str),
}

/// A field of a window: its offset in the window, its width (1 or 4 bytes)
/// and the value the title has there.
pub struct Field {
    pub at: usize,
    pub width: usize,
    pub original: u32,
}

/// A stretch of the title's code compared whole, and the immediates in it
/// that are changed.
pub struct Window {
    pub at: usize,
    pub bytes: &'static [u8],
    pub fields: &'static [Field],
}

/// +0x2479690 up to the store of the pool's limit: `sub rsp, 28h ; call (is it
/// a Series S) ; test al, al ; mov .. ; mov r11, 185c00000h ; cmovnz .. ; mov
/// r9d, 0f8900000h ; .. ; cmovnz r11, r9 ; .. ; mov [limit], r11`.
pub const POOL: Window = Window {
    at: 0x247_9690,
    bytes: &[
        0x48, 0x83, 0xec, 0x28, 0xe8, 0xa7, 0xba, 0xbf, 0xfd, 0x84, 0xc0, 0xb8, 0x00, 0x00, 0x50,
        0x40, 0xb9, 0x00, 0x00, 0xf0, 0x73, 0xba, 0x00, 0x00, 0x60, 0x0f, 0x41, 0xb9, 0x00, 0x00,
        0x00, 0x01, 0x41, 0xba, 0x00, 0x00, 0x00, 0x04, 0x41, 0xb8, 0x00, 0x00, 0x80, 0x0c, 0x49,
        0xbb, 0x00, 0x00, 0xc0, 0x85, 0x01, 0x00, 0x00, 0x00, 0x48, 0x0f, 0x45, 0xc8, 0xb8, 0x00,
        0x00, 0x00, 0x06, 0x4d, 0x0f, 0x45, 0xd1, 0x41, 0xb9, 0x00, 0x00, 0x90, 0xf8, 0x48, 0x0f,
        0x45, 0xd0, 0xb8, 0x00, 0x00, 0x40, 0x06, 0x4d, 0x0f, 0x45, 0xd9, 0x4c, 0x0f, 0x45, 0xc0,
        0x45, 0x31, 0xc9, 0x48, 0x89, 0x15, 0xf4, 0x8f, 0x45, 0x07, 0x4c, 0x89, 0x15, 0x0d, 0x90,
        0x45, 0x07, 0x48, 0xc7, 0x05, 0x0a, 0x90, 0x45, 0x07, 0x00, 0x00, 0x80, 0x00, 0x48, 0x89,
        0x0d, 0xd3, 0x8f, 0x45, 0x07, 0x48, 0xc7, 0x05, 0xe0, 0x8f, 0x45, 0x07, 0x00, 0x00, 0x00,
        0x05, 0x48, 0x89, 0x05, 0xe1, 0x8f, 0x45, 0x07, 0x4c, 0x89, 0x15, 0xf2, 0x8f, 0x45, 0x07,
        0x48, 0xc7, 0x05, 0xef, 0x8f, 0x45, 0x07, 0x00, 0x00, 0x10, 0x00, 0x4c, 0x89, 0x1d, 0x28,
        0x49, 0x7c, 0x07,
    ],
    fields: &[
        // mov r11, 185c00000h: the limit, its low and its high half.
        Field {
            at: 0x2e,
            width: 4,
            original: 0x85c0_0000,
        },
        Field {
            at: 0x32,
            width: 4,
            original: 0x1,
        },
        // mov r9d, 0f8900000h: a Series S's.
        Field {
            at: 0x45,
            width: 4,
            original: 0xf890_0000,
        },
    ],
};

/// The limit's global (image offset).
pub const POOL_LIMIT: usize = 0x9c3_e060;

/// `VICTORY_TITLE_TEX_POOL_MB=<mb>`, 1,024 to the title's own 6,236. `None`
/// otherwise.
pub fn parse_pool(spec: &str) -> Option<u32> {
    spec.trim()
        .parse::<u32>()
        .ok()
        .filter(|mb| (1_024..=6_236).contains(mb))
}

/// The pool's fields for `mb` MB: the limit's halves, and a Series S's limit,
/// which is never raised.
pub fn pool_values(mb: u32) -> [u32; 3] {
    let bytes = u64::from(mb) << 20;
    let small = u64::from(POOL.fields[2].original).min(bytes);
    [bytes as u32, (bytes >> 32) as u32, small as u32]
}

/// The window's bytes with its fields set to `values`; `None` if a value
/// does not fit its field or the counts differ.
pub fn with_values(window: &Window, values: &[u32]) -> Option<Vec<u8>> {
    if values.len() != window.fields.len() {
        return None;
    }
    let mut out = window.bytes.to_vec();
    for (field, &value) in window.fields.iter().zip(values) {
        let bytes = value.to_le_bytes();
        if (field.width == 1 && value > 0xff) || (field.width != 1 && field.width != 4) {
            return None;
        }
        out.get_mut(field.at..field.at + field.width)?
            .copy_from_slice(&bytes[..field.width]);
    }
    Some(out)
}

/// The value the title has in each field, as its bytes say.
pub fn originals(window: &Window) -> Vec<u32> {
    window
        .fields
        .iter()
        .map(|f| {
            let mut v = [0; 4];
            v[..f.width].copy_from_slice(&window.bytes[f.at..f.at + f.width]);
            u32::from_le_bytes(v)
        })
        .collect()
}

/// Sets the fields of `window` in the image of `size` bytes at `base`.
///
/// # Safety
/// The image stays mapped and no thread runs its code yet.
#[cfg(windows)]
pub unsafe fn apply(base: usize, size: usize, window: &Window, values: &[u32]) -> Patched {
    let Some(code) = with_values(window, values) else {
        return Patched::Failed("a value does not fit the title's field");
    };
    // SAFETY: as the caller says.
    match unsafe { matches(base, size, window.at, window.bytes) } {
        Err(why) => return Patched::Failed(why),
        Ok(false) => return Patched::Differs,
        Ok(true) => {}
    }
    // Only the fields' bytes change; each is the immediate of one whole
    // instruction compared above.
    for field in window.fields {
        let at = field.at..field.at + field.width;
        // SAFETY: inside the window just compared; no thread runs it yet.
        if let Err(why) = unsafe { write_code(base + window.at + field.at, &code[at]) } {
            return Patched::Failed(why);
        }
    }
    Patched::Done
}

/// Writes `code` at `at` (title code, made writable for it and put back).
///
/// # Safety
/// `at..at + code.len()` is mapped code no thread runs yet.
#[cfg(windows)]
pub(crate) unsafe fn write_code(at: usize, code: &[u8]) -> Result<(), &'static str> {
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, VirtualProtect};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut old = 0;
    // SAFETY: as the caller says.
    unsafe {
        if VirtualProtect(at as *const _, code.len(), PAGE_EXECUTE_READWRITE, &mut old) == 0 {
            return Err("Windows would not make it writable");
        }
        std::ptr::copy_nonoverlapping(code.as_ptr(), at as *mut u8, code.len());
        VirtualProtect(at as *const _, code.len(), old, &mut old);
        FlushInstructionCache(GetCurrentProcess(), at as *const _, code.len());
    }
    Ok(())
}

/// The title's bytes at `offset` of the image, if they are `bytes`.
///
/// # Safety
/// The image of `size` bytes at `base` is mapped.
#[cfg(windows)]
pub(crate) unsafe fn matches(
    base: usize,
    size: usize,
    offset: usize,
    bytes: &[u8],
) -> Result<bool, &'static str> {
    if offset.checked_add(bytes.len()).is_none_or(|end| end > size) {
        return Err("outside the image");
    }
    // SAFETY: inside the mapped image (checked above).
    Ok(unsafe { std::slice::from_raw_parts((base + offset) as *const u8, bytes.len()) } == bytes)
}

#[cfg(windows)]
fn log(what: &str, offset: usize, done: Patched) {
    let site = format_args!("{offset:#x}");
    match done {
        Patched::Done => {
            tracing::info!(%site, "texture streaming: the title's {what} at title+site patched")
        }
        Patched::Differs => {
            println!("texture streaming: {what} not patched (another build of the title?)");
            tracing::warn!(%site, "texture streaming: {what} not patched, the title's bytes there are not the ones expected (another build?)");
        }
        Patched::Failed(why) => {
            println!("texture streaming: {what} not patched ({why})");
            tracing::warn!(%site, why, "texture streaming: {what} not patched");
        }
    }
}

/// Reads the switch and applies what it asks for, saying what was done.
///
/// # Safety
/// The image of `size` bytes at `base` stays mapped and no thread runs its
/// code yet.
#[cfg(windows)]
pub unsafe fn apply_asked(base: usize, size: usize) {
    if let Ok(spec) = std::env::var("VICTORY_TITLE_TEX_POOL_MB") {
        match parse_pool(&spec) {
            None => {
                eprintln!("VIctory: VICTORY_TITLE_TEX_POOL_MB={spec}: expected 1024 to 6236 (MB)")
            }
            Some(6_236) => {}
            Some(mb) => {
                // SAFETY: as the caller says.
                let done = unsafe { apply(base, size, &POOL, &pool_values(mb)) };
                log("texture level pool limit", POOL.at, done);
                if done == Patched::Done {
                    println!(
                        "texture streaming: the title holds at most {mb} MB of texture levels (its own 6236)"
                    );
                    tracing::info!(
                        mb,
                        "texture streaming: the title's texture level pool made smaller (VICTORY_TITLE_TEX_POOL_MB)"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pools_limit_is_only_lowered() {
        assert_eq!(parse_pool("2600"), Some(2_600));
        assert_eq!(parse_pool(" 6236 "), Some(6_236));
        assert_eq!(parse_pool("6237"), None);
        assert_eq!(parse_pool("1023"), None);
        assert_eq!(parse_pool("-1"), None);
        // The title's own value is what the bytes have.
        assert_eq!(pool_values(6_236), [0x85c0_0000, 1, 0xf890_0000]);
        assert_eq!(originals(&POOL), pool_values(6_236));
        assert_eq!(pool_values(2_600), [2_600 << 20, 0, 2_600 << 20]);
        assert_eq!(pool_values(4_096), [0, 1, 0xf890_0000]);
        // mov r11, imm64 ; mov r9d, imm32 ; the store that ends the window.
        assert_eq!(&POOL.bytes[0x2c..0x2e], &[0x49, 0xbb]);
        assert_eq!(&POOL.bytes[0x43..0x45], &[0x41, 0xb9]);
        let end = POOL.bytes.len();
        assert_eq!(&POOL.bytes[end - 7..end - 4], &[0x4c, 0x89, 0x1d]);
        assert_eq!(target(&POOL, end - 4, end), POOL_LIMIT as i64);
        let changed = with_values(&POOL, &pool_values(2_600)).unwrap();
        let differ: Vec<usize> = (0..changed.len())
            .filter(|&i| changed[i] != POOL.bytes[i])
            .collect();
        assert!(
            differ
                .iter()
                .all(|i| (0x2e..0x36).contains(i) || (0x45..0x49).contains(i)),
            "{differ:?}"
        );
    }

    /// The patched prefix itself, run in a fake image: the call answers as
    /// the console it is, and the limit the code stores is the one asked for.
    #[cfg(windows)]
    #[test]
    fn the_pools_limit_is_stored_by_the_titles_code() {
        use windows_sys::Win32::System::Memory::{
            MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree,
        };
        // The code's globals lie 0x7450000 to 0x77c0000 past it, the call
        // before it: an image of that span, committed where it is touched.
        const SPAN: usize = 0xa00_0000;
        const CALLED: usize = 0x7_5140;
        for (series_s, mb, want) in [
            (0u8, 2_600, 2_600u64 << 20),
            (0, 5_000, 5_000 << 20),
            (1, 2_600, 2_600 << 20),
            (1, 5_000, 0xf890_0000),
        ] {
            // SAFETY: fresh memory of our own, written and run inside it.
            unsafe {
                let image =
                    VirtualAlloc(std::ptr::null(), SPAN, MEM_RESERVE, PAGE_EXECUTE_READWRITE)
                        as *mut u8;
                assert!(!image.is_null());
                for at in [CALLED, POOL.at, 0x98d_2000, 0x9c3_e000] {
                    let page = image.add(at & !0xfff);
                    assert!(
                        !VirtualAlloc(page.cast(), 0x2000, MEM_COMMIT, PAGE_EXECUTE_READWRITE)
                            .is_null()
                    );
                }
                // mov al, imm8 ; ret.
                std::ptr::copy_nonoverlapping(
                    [0xb0, series_s, 0xc3].as_ptr(),
                    image.add(CALLED),
                    3,
                );
                std::ptr::copy_nonoverlapping(
                    POOL.bytes.as_ptr(),
                    image.add(POOL.at),
                    POOL.bytes.len(),
                );
                // add rsp, 28h ; ret.
                std::ptr::copy_nonoverlapping(
                    [0x48, 0x83, 0xc4, 0x28, 0xc3].as_ptr(),
                    image.add(POOL.at + POOL.bytes.len()),
                    5,
                );
                assert_eq!(
                    apply(image as usize, SPAN, &POOL, &pool_values(mb)),
                    Patched::Done
                );
                let f: extern "system" fn() = std::mem::transmute(image.add(POOL.at));
                f();
                assert_eq!(
                    image.add(POOL_LIMIT).cast::<u64>().read_unaligned(),
                    want,
                    "{series_s} {mb}"
                );
                assert_eq!(
                    apply(image as usize, SPAN, &POOL, &pool_values(mb)),
                    Patched::Differs,
                    "already patched"
                );
                VirtualFree(image.cast(), 0, MEM_RELEASE);
            }
        }
    }

    /// `rel32`/`disp32` at `bytes[at..at + 4]`, from the end of the
    /// instruction ending at `end` of `window`, as an image offset.
    fn target(window: &Window, at: usize, end: usize) -> i64 {
        let d = i32::from_le_bytes(window.bytes[at..at + 4].try_into().unwrap());
        (window.at + end) as i64 + i64::from(d)
    }

    #[cfg(windows)]
    #[test]
    fn applied_to_a_fake_image() {
        use windows_sys::Win32::System::Memory::{
            MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree,
        };
        // A fake function: mov r9d, 400h ; mov edx, 200h ; mov r8d, 80h ;
        // lea eax, [r9 + rdx] ; add eax, r8d ; ret.
        static CODE: [u8; 25] = [
            0x41, 0xb9, 0x00, 0x04, 0x00, 0x00, 0xba, 0x00, 0x02, 0x00, 0x00, 0x41, 0xb8, 0x80,
            0x00, 0x00, 0x00, 0x41, 0x8d, 0x04, 0x11, 0x44, 0x01, 0xc0, 0xc3,
        ];
        static FIELDS: [Field; 3] = [
            Field {
                at: 2,
                width: 4,
                original: 0x400,
            },
            Field {
                at: 7,
                width: 4,
                original: 0x200,
            },
            Field {
                at: 13,
                width: 4,
                original: 0x80,
            },
        ];
        let window = Window {
            at: 0x100,
            bytes: &CODE,
            fields: &FIELDS,
        };
        let elsewhere = Window {
            at: 0x200,
            bytes: &CODE,
            fields: &FIELDS,
        };
        let outside = Window {
            at: 0xfff0,
            bytes: &CODE,
            fields: &FIELDS,
        };
        // SAFETY: fresh memory of our own, written and run inside it.
        unsafe {
            let image = VirtualAlloc(
                std::ptr::null(),
                0x10000,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_EXECUTE_READWRITE,
            ) as *mut u8;
            assert!(!image.is_null());
            std::ptr::copy_nonoverlapping(CODE.as_ptr(), image.add(0x100), CODE.len());
            let mut other = CODE.to_vec();
            other[3] = 0x08; // mov r9d, 800h: another build
            std::ptr::copy_nonoverlapping(other.as_ptr(), image.add(0x200), other.len());
            let f: extern "system" fn() -> u32 = std::mem::transmute(image.add(0x100));
            assert_eq!(f(), 0x680);
            assert_eq!(
                apply(image as usize, 0x10000, &window, &[0x800, 0x400, 0x100]),
                Patched::Done
            );
            assert_eq!(f(), 0xd00);
            assert_eq!(
                apply(image as usize, 0x10000, &window, &[1, 2, 3]),
                Patched::Differs,
                "already patched"
            );
            assert_eq!(
                apply(image as usize, 0x10000, &elsewhere, &[1, 2, 3]),
                Patched::Differs
            );
            assert_eq!(
                std::slice::from_raw_parts(image.add(0x200), other.len()),
                &other[..],
                "left alone"
            );
            assert!(matches!(
                apply(image as usize, 0x10000, &outside, &[1, 2, 3]),
                Patched::Failed(_)
            ));
            assert!(matches!(
                apply(image as usize, 0x10000, &window, &[1, 2]),
                Patched::Failed(_)
            ));
            VirtualFree(image.cast(), 0, MEM_RELEASE);
        }
    }
}
