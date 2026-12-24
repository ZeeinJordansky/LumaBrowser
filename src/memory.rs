use std::{
    collections::HashSet,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

const CHECK_INTERVAL: Duration = Duration::from_secs(4);
const MIN_TRIM_INTERVAL: Duration = Duration::from_secs(20);

pub fn start_monitor(
    enabled: Arc<AtomicBool>,
    memory_limit_mb: Arc<AtomicU32>,
    on_trim: impl Fn(u64, u64, usize) + Send + Sync + 'static,
) {
    thread::spawn(move || {
        let callback = on_trim;
        let mut last_trim = Instant::now() - MIN_TRIM_INTERVAL;

        loop {
            thread::sleep(CHECK_INTERVAL);
            if !enabled.load(Ordering::Relaxed) {
                continue;
            }
            let limit = memory_limit_mb.load(Ordering::Relaxed).clamp(256, 32768) as u64;
            let before = process_tree_working_set_mb();

            if before <= limit || last_trim.elapsed() < MIN_TRIM_INTERVAL {
                continue;
            }

            let trimmed = trim_process_tree_working_sets();
            if trimmed == 0 {
                continue;
            }

            last_trim = Instant::now();
            let after = process_tree_working_set_mb();
            callback(before, after, trimmed);
        }
    });
}

#[cfg(target_os = "windows")]
fn process_tree_working_set_mb() -> u64 {
    process_tree_ids()
        .into_iter()
        .map(process_working_set_mb)
        .sum()
}

#[cfg(not(target_os = "windows"))]
fn process_tree_working_set_mb() -> u64 {
    0
}

#[cfg(target_os = "windows")]
fn trim_process_tree_working_sets() -> usize {
    process_tree_ids()
        .into_iter()
        .filter(|process_id| trim_process_working_set(*process_id))
        .count()
}

#[cfg(not(target_os = "windows"))]
fn trim_process_tree_working_sets() -> usize {
    0
}

#[cfg(target_os = "windows")]
fn process_tree_ids() -> Vec<u32> {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW,
            PROCESSENTRY32W, TH32CS_SNAPPROCESS,
        },
        System::Threading::GetCurrentProcessId,
    };

    let current_id = unsafe { GetCurrentProcessId() };
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot.is_null() || snapshot as isize == -1 {
        return vec![current_id];
    }

    let mut processes = Vec::<(u32, u32)>::new();
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

    unsafe {
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                processes.push((entry.th32ProcessID, entry.th32ParentProcessID));
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
    }

    let mut descendants = HashSet::from([current_id]);
    loop {
        let before = descendants.len();
        for (process_id, parent_id) in &processes {
            if descendants.contains(parent_id) {
                descendants.insert(*process_id);
            }
        }
        if descendants.len() == before {
            break;
        }
    }

    let mut result: Vec<u32> = descendants.into_iter().collect();
    result.sort_unstable();
    result
}

#[cfg(target_os = "windows")]
fn process_working_set_mb(process_id: u32) -> u64 {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::{
            ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX},
            Threading::{OpenProcess, PROCESS_QUERY_INFORMATION},
        },
    };

    let process = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION, 0, process_id) };
    if process.is_null() {
        return 0;
    }

    let mut counters: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
    counters.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;

    let success = unsafe {
        GetProcessMemoryInfo(
            process,
            (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
            counters.cb,
        )
    };

    unsafe { CloseHandle(process) };
    if success == 0 {
        0
    } else {
        (counters.WorkingSetSize as u64) / (1024 * 1024)
    }
}

#[cfg(target_os = "windows")]
fn trim_process_working_set(process_id: u32) -> bool {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::{
            ProcessStatus::EmptyWorkingSet,
            Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_SET_QUOTA},
        },
    };

    let process = unsafe {
        OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA, 0, process_id)
    };
    if process.is_null() {
        return false;
    }

    let success = unsafe { EmptyWorkingSet(process) };
    unsafe { CloseHandle(process) };
    success != 0
}
