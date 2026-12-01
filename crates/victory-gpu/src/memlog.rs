//! A periodic memory line for the log, in every build: the card's budget and
//! use as the system counts them, the process's and the PC's memory, and
//! what the texture code keeps and refuses for want of room.
//!
//! The richer memory lines of `copystat` exist only in diagnostics builds,
//! and the frame meter's five-second block logs the texture queue's room
//! but not what Windows counts for the process and the PC (commit, working
//! set, free RAM). This line adds those, beside the card's numbers, on one
//! line that a run's log can be searched for and read as a table: a few
//! system calls and atomic loads every few seconds, so a plain release build
//! logs it too. Every line starts with `MEMLOG`; sizes are in MB, and a pair
//! `a/b` is a count and its MB. It only reads: nothing the layer does
//! depends on it.
//!
//! `VICTORY_MEMLOG_SECS=<n>` sets the seconds between lines (5 when not
//! given; `0` leaves the lines out).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Milliseconds between lines: `VICTORY_MEMLOG_SECS` seconds, 5 when not
/// given or not a number, 0 for none.
fn interval_ms() -> u64 {
    static MS: OnceLock<u64> = OnceLock::new();
    *MS.get_or_init(|| {
        let secs = std::env::var("VICTORY_MEMLOG_SECS")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(5);
        secs.min(3600) * 1000
    })
}

/// Called about once a second from the frame meter: logs the line when the
/// interval has passed since the last one (the first call logs at once).
pub(crate) fn tick() {
    let every = interval_ms();
    if every == 0 {
        return;
    }
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = crate::host::now_ms();
    let last = LAST.load(Relaxed);
    if last != 0 && now.saturating_sub(last) < every {
        return;
    }
    LAST.store(now.max(1), Relaxed);
    log_line(now);
}

/// The process's memory in bytes: working set and its peak, committed
/// (private bytes) and its peak.
fn process() -> [u64; 4] {
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: our own process and a sized structure.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    [
        c.WorkingSetSize as u64,
        c.PeakWorkingSetSize as u64,
        c.PagefileUsage as u64,
        c.PeakPagefileUsage as u64,
    ]
}

/// The PC's memory in bytes: physical memory in all and free, the commit
/// limit (RAM and page file) and what is left to commit.
fn system() -> [u64; 4] {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: plain data the call fills in.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: a sized structure.
    unsafe { GlobalMemoryStatusEx(&mut m) };
    [
        m.ullTotalPhys,
        m.ullAvailPhys,
        m.ullTotalPageFile,
        m.ullAvailPageFile,
    ]
}

fn log_line(now: u64) {
    let mb = |bytes: u64| bytes >> 20;
    let host = crate::host::host();
    let t = now / 1000;
    let frame = crate::frame::current();

    // The card and the PC's memory shared with it, as the system counts
    // them for this process.
    let [own, shared] = host
        .and_then(|h| h.video_memory_groups())
        .unwrap_or_default();
    let (vram_budget, vram_used) = (mb(own[0]), mb(own[1]));
    let vram_free = vram_budget.saturating_sub(vram_used);
    let (shared_budget, shared_used) = (mb(shared[0]), mb(shared[1]));

    // The process, and the PC: commit is what Windows counts against RAM
    // plus page file, and a crash from running out of it ends the process.
    let [working, working_peak, commit, commit_peak] = process().map(mb);
    let [phys_total, phys_free, sys_limit, sys_left] = system().map(mb);
    let sys_commit = sys_limit.saturating_sub(sys_left);

    // What the texture code weighs: the line it fills the card up to, and
    // what it keeps back from it (`resource::room`).
    let room = match crate::resource::room_terms(host.and_then(|h| h.video_memory())) {
        Some([budget, used, blocks_free, card_kept, targets_kept, line]) => format!(
            "room_line={line} room_budget={budget} room_used={used} blocks_free={blocks_free} \
             card_kept={card_kept} targets_kept={targets_kept}"
        ),
        None => "room=n/a".to_string(),
    };

    // Passes that made no texture for want of room, since the start and
    // since the line before.
    static FULL_BEFORE: AtomicU64 = AtomicU64::new(0);
    let full = crate::draw::HEAP_TEXTURES_FULL.load(Relaxed);
    let full_new = full.saturating_sub(FULL_BEFORE.swap(full, Relaxed));

    // Host copies of textures: all alive, the title's among them, those let
    // go as idle and those made again after that (counts and MB).
    let [host_n, host_bytes] = [0, 1].map(|i| crate::resource::HOST_TEXTURES[i].load(Relaxed));
    let host_mb = mb(host_bytes);
    let kinds: [u64; 7] = std::array::from_fn(|i| crate::resource::KINDS[i].load(Relaxed));
    let (title_n, title_mb) = (kinds[0], mb(kinds[1]));
    let (let_go_n, let_go_mb) = (kinds[2], mb(kinds[3]));
    let (again_n, again_mb) = (kinds[4], mb(kinds[5]));
    let made_all = kinds[6];

    // Levels on demand (`tiles`): only when the switch made any.
    let stats: [u64; 11] = std::array::from_fn(|i| crate::tiles::STATS[i].load(Relaxed));
    let tiles = if stats[4] > 0 {
        format!(
            "tiles_alive={} tiles_given={} tile_heaps={} tiles_no_room={}",
            stats[0],
            mb(stats[2]),
            mb(stats[3]),
            stats[9]
        )
    } else {
        "tiles=off".to_string()
    };

    tracing::info!(
        "MEMLOG t={t}s frame={frame} vram_budget={vram_budget} vram_used={vram_used} \
         vram_free={vram_free} shared_budget={shared_budget} shared_used={shared_used} | \
         commit={commit} commit_peak={commit_peak} working_set={working} \
         working_set_peak={working_peak} sys_commit={sys_commit}/{sys_limit} \
         phys_free={phys_free}/{phys_total} | {room} full_passes={full} full_new={full_new} \
         host_tex={host_n}/{host_mb} title_copies={title_n}/{title_mb} \
         let_go={let_go_n}/{let_go_mb} made_again={again_n}/{again_mb} made_all={made_all} \
         {tiles}"
    );
}
