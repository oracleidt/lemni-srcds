use std::process::{Command, ExitStatus};
use std::time::{Duration, Instant};

const CHILD_ENV: &str = "LEMNI_WATCHDOG_CHILD";
const QUICK_CRASH: Duration = Duration::from_secs(30);
const MAX_DELAY: u64 = 60;

pub fn is_child() -> bool {
    std::env::var_os(CHILD_ENV).is_some()
}

fn wanted(enabled: bool) -> bool {
    enabled && !is_child() && !crate::env_flag("LEMNI_NO_WATCHDOG") && !std::env::args().any(|a| a.eq_ignore_ascii_case("-norestart"))
}

fn clean_exit(status: &ExitStatus) -> bool {
    if status.success() {
        return true;
    }
    #[cfg(windows)]
    {
        matches!(status.code().map(|c| c as u32), Some(0xC000_013A))
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        matches!(status.signal(), Some(2) | Some(15)) || unix::stopping()
    }
}

fn describe(status: &ExitStatus) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = status.signal() {
            return format!("signal {sig}");
        }
    }
    match status.code() {
        Some(c) if c < 0 || c > 0xFFFF => format!("exit code {:#010x}", c as u32),
        Some(c) => format!("exit code {c}"),
        None => "unknown status".into(),
    }
}

static CLOSE_REQUESTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn close_requested() -> bool {
    CLOSE_REQUESTED.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn exit_now(code: i32) -> ! {
    crate::console::flush_output();
    let _ = std::io::Write::flush(&mut std::io::stdout());
    let _ = std::io::Write::flush(&mut std::io::stderr());
    #[cfg(windows)]
    unsafe {
        unsafe extern "C" {
            fn exit(code: i32) -> !;
        }
        exit(code)
    }
    #[cfg(not(windows))]
    std::process::exit(code)
}

pub fn child_setup() {
    #[cfg(target_os = "linux")]
    unix::die_with_parent();
    #[cfg(windows)]
    win::close_handler();
}

pub fn run_if_enabled(enabled: bool) {
    if !wanted(enabled) {
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(windows)]
    let job = win::setup();
    #[cfg(unix)]
    unix::setup();
    let mut delay = 5u64;
    loop {
        let started = Instant::now();
        let mut cmd = Command::new(&exe);
        cmd.args(&args).env(CHILD_ENV, "1");
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[Lemni] Anti-crash could not start the server ({e}), running without it");
                return;
            }
        };
        #[cfg(windows)]
        win::adopt(job, &child);
        #[cfg(unix)]
        unix::set_child(child.id() as i32);
        let status = match child.wait() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("[Lemni] Anti-crash lost track of the server ({e})");
                std::process::exit(1);
            }
        };
        if clean_exit(&status) {
            std::process::exit(status.code().unwrap_or(0));
        }
        if started.elapsed() < QUICK_CRASH {
            delay = (delay * 2).min(MAX_DELAY);
        } else {
            delay = 5;
        }
        eprintln!("[Lemni] Server stopped unexpectedly ({}), restarting in {delay} seconds", describe(&status));
        std::thread::sleep(Duration::from_secs(delay));
        #[cfg(unix)]
        if unix::stopping() {
            std::process::exit(0);
        }
    }
}

#[cfg(windows)]
mod win {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
    use windows_sys::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE};

    const CLOSE_EVENTS: [u32; 3] = [2, 5, 6];
    const CLOSE_WAIT_MS: u64 = 4800;

    unsafe extern "system" fn parent_ctrl(ev: u32) -> i32 {
        if CLOSE_EVENTS.contains(&ev) {
            std::thread::sleep(std::time::Duration::from_millis(CLOSE_WAIT_MS));
        }
        1
    }

    unsafe extern "system" fn child_ctrl(ev: u32) -> i32 {
        if !CLOSE_EVENTS.contains(&ev) {
            return 0;
        }
        super::CLOSE_REQUESTED.store(true, std::sync::atomic::Ordering::Relaxed);
        std::thread::sleep(std::time::Duration::from_millis(CLOSE_WAIT_MS - 300));
        terminate_self();
        1
    }

    pub fn close_handler() {
        unsafe {
            SetConsoleCtrlHandler(Some(child_ctrl), 1);
        }
    }

    pub fn terminate_self() {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
        unsafe {
            TerminateProcess(GetCurrentProcess(), 0);
        }
    }

    pub fn setup() -> HANDLE {
        unsafe {
            SetConsoleCtrlHandler(Some(parent_ctrl), 1);
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if !job.is_null() {
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                SetInformationJobObject(job, JobObjectExtendedLimitInformation, &info as *const _ as *const _, std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32);
            }
            job
        }
    }

    pub fn adopt(job: HANDLE, child: &std::process::Child) {
        if !job.is_null() {
            unsafe {
                AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE);
            }
        }
    }
}

#[cfg(unix)]
mod unix {
    use std::ffi::c_int;
    use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

    unsafe extern "C" {
        fn signal(signum: c_int, handler: usize) -> usize;
        fn kill(pid: c_int, sig: c_int) -> c_int;
        #[cfg(target_os = "linux")]
        fn prctl(option: c_int, arg2: u64, arg3: u64, arg4: u64, arg5: u64) -> c_int;
    }

    static CHILD: AtomicI32 = AtomicI32::new(0);
    static STOPPING: AtomicBool = AtomicBool::new(false);

    extern "C" fn on_signal(sig: c_int) {
        STOPPING.store(true, Ordering::SeqCst);
        if sig != 2 {
            let pid = CHILD.load(Ordering::SeqCst);
            if pid > 0 {
                unsafe { kill(pid, sig) };
            }
        }
    }

    pub fn setup() {
        unsafe {
            signal(2, on_signal as usize);
            signal(15, on_signal as usize);
            signal(1, on_signal as usize);
        }
    }

    pub fn set_child(pid: i32) {
        CHILD.store(pid, Ordering::SeqCst);
    }

    pub fn stopping() -> bool {
        STOPPING.load(Ordering::SeqCst)
    }

    #[cfg(target_os = "linux")]
    pub fn die_with_parent() {
        unsafe {
            prctl(1, 15, 0, 0, 0);
        }
    }
}
