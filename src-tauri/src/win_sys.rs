use crate::i18n::AppMessage;
use crate::models::{ConflictReport, ServiceStateInfo};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn hidden_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub fn hidden_tokio_command(program: &str) -> tokio::process::Command {
    let mut cmd = tokio::process::Command::new(program);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub fn run_capture(program: &str, args: &[&str]) -> (i32, String) {
    match hidden_command(program).args(args).output() {
        Ok(out) => {
            let code = out.status.code().unwrap_or(-1);
            let mut text = String::from_utf8_lossy(&out.stdout).to_string();
            let err = String::from_utf8_lossy(&out.stderr);
            if !err.trim().is_empty() {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(&err);
            }
            (code, text.trim().to_string())
        }
        Err(e) => (-1, e.to_string()),
    }
}

#[cfg(windows)]
pub fn is_elevated() -> bool {
    use windows_sys::Win32::Security::{
        AllocateAndInitializeSid, CheckTokenMembership, FreeSid, SECURITY_NT_AUTHORITY,
    };
    const SECURITY_BUILTIN_DOMAIN_RID: u32 = 0x00000020;
    const DOMAIN_ALIAS_RID_ADMINS: u32 = 0x00000220;

    unsafe {
        let mut sid: *mut std::ffi::c_void = std::ptr::null_mut();
        let ok = AllocateAndInitializeSid(
            &SECURITY_NT_AUTHORITY,
            2,
            SECURITY_BUILTIN_DOMAIN_RID,
            DOMAIN_ALIAS_RID_ADMINS,
            0,
            0,
            0,
            0,
            0,
            0,
            &mut sid,
        );
        if ok == 0 {
            return false;
        }
        let mut is_member: i32 = 0;
        let checked = CheckTokenMembership(std::ptr::null_mut(), sid, &mut is_member);
        FreeSid(sid);
        checked != 0 && is_member != 0
    }
}

#[cfg(not(windows))]
pub fn is_elevated() -> bool {
    false
}

#[cfg(windows)]
static SINGLE_INSTANCE_MUTEX: std::sync::Mutex<Option<isize>> = std::sync::Mutex::new(None);

#[cfg(windows)]
pub fn focus_existing_window() {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };

    let title: Vec<u16> = OsStr::new("GEEZA").encode_wide().chain(Some(0)).collect();
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if !hwnd.is_null() {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            } else {
                ShowWindow(hwnd, SW_SHOW);
            }
            SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(not(windows))]
pub fn focus_existing_window() {}

#[cfg(windows)]
pub fn acquire_single_instance(wait_for_relaunch: bool) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;

    let name: Vec<u16> = OsStr::new("Local\\com.geeza.client.single-instance")
        .encode_wide()
        .chain(Some(0))
        .collect();

    let attempts = if wait_for_relaunch { 50 } else { 1 };
    for i in 0..attempts {
        unsafe {
            let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            if handle.is_null() {
                return true;
            }
            let err = GetLastError();
            if err == ERROR_ALREADY_EXISTS {
                CloseHandle(handle);
                if i + 1 < attempts {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    continue;
                }
                return false;
            }
            if let Ok(mut guard) = SINGLE_INSTANCE_MUTEX.lock() {
                *guard = Some(handle as isize);
            }
            return true;
        }
    }
    false
}

#[cfg(not(windows))]
pub fn acquire_single_instance(_wait_for_relaunch: bool) -> bool {
    true
}

#[cfg(windows)]
pub fn release_single_instance() {
    use windows_sys::Win32::Foundation::CloseHandle;
    if let Ok(mut guard) = SINGLE_INSTANCE_MUTEX.lock() {
        if let Some(raw) = guard.take() {
            unsafe {
                CloseHandle(raw as *mut std::ffi::c_void);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn release_single_instance() {}

#[cfg(windows)]
pub fn set_app_user_model_id() {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;

    let aumid: Vec<u16> = OsStr::new("com.geeza.client")
        .encode_wide()
        .chain(Some(0))
        .collect();
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(aumid.as_ptr());
    }
}

#[cfg(not(windows))]
pub fn set_app_user_model_id() {}

#[cfg(windows)]
fn focus_request_path() -> std::path::PathBuf {
    crate::storage::app_data_dir().join("focus-request")
}

#[cfg(windows)]
pub fn signal_focus_request() {
    let _ = std::fs::write(focus_request_path(), std::process::id().to_string());
}

#[cfg(windows)]
pub fn take_focus_request() -> bool {
    let path = focus_request_path();
    if path.is_file() {
        let _ = std::fs::remove_file(&path);
        return true;
    }
    false
}

#[cfg(not(windows))]
pub fn signal_focus_request() {}

#[cfg(not(windows))]
pub fn take_focus_request() -> bool {
    false
}

#[cfg(windows)]
pub fn relaunch_as_admin() -> Result<(), AppMessage> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let exe = std::env::current_exe()
        .map_err(|e| AppMessage::new("err.currentExeFailed").detail(e.to_string()))?;
    release_single_instance();
    let verb: Vec<u16> = OsStr::new("runas").encode_wide().chain(Some(0)).collect();
    let file: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
    let params: Vec<u16> = OsStr::new("--relaunch").encode_wide().chain(Some(0)).collect();

    let res = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if (res as isize) <= 32 {
        let _ = acquire_single_instance(false);
        return Err(AppMessage::new("err.uacCancelled"));
    }
    Ok(())
}

#[cfg(windows)]
pub fn run_update_watchdog(installer: &str, target_exe: &str, old_pid: u32) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, old_pid);
        if !proc.is_null() {
            let _ = WaitForSingleObject(proc, 20_000);
            CloseHandle(proc);
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(500));
    let _ = hidden_command(installer).arg("/S").status();
    let _ = std::fs::remove_file(installer);
    let _ = hidden_command(target_exe).spawn();
}

#[cfg(not(windows))]
pub fn run_update_watchdog(_installer: &str, _target_exe: &str, _old_pid: u32) {}

#[cfg(windows)]
pub fn spawn_update_watchdog(
    installer: &str,
    target_exe: &str,
    old_pid: u32,
) -> Result<(), AppMessage> {
    let current_exe = std::env::current_exe()
        .map_err(|e| AppMessage::new("err.updateInstallFailed").detail(e.to_string()))?;
    hidden_command(&current_exe.to_string_lossy())
        .args(["--update-watchdog", installer, target_exe, &old_pid.to_string()])
        .spawn()
        .map_err(|e| AppMessage::new("err.updateInstallFailed").detail(e.to_string()))?;
    Ok(())
}

#[cfg(not(windows))]
pub fn spawn_update_watchdog(_installer: &str, _target_exe: &str, _old_pid: u32) -> Result<(), AppMessage> {
    Err(AppMessage::new("err.windowsOnly"))
}

#[cfg(not(windows))]
pub fn relaunch_as_admin() -> Result<(), AppMessage> {
    Err(AppMessage::new("err.windowsOnly"))
}

#[cfg(windows)]
pub fn query_service(name: &str) -> ServiceStateInfo {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Services::{
        CloseServiceHandle, OpenSCManagerW, OpenServiceW, QueryServiceStatus, SC_MANAGER_CONNECT,
        SERVICE_PAUSED, SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_START_PENDING,
        SERVICE_STATUS, SERVICE_STOPPED, SERVICE_STOP_PENDING,
    };

    unsafe {
        let scm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT);
        if scm.is_null() {
            return ServiceStateInfo {
                name: name.to_string(),
                exists: false,
                state: "NOT_INSTALLED".to_string(),
            };
        }

        let wide_name: Vec<u16> = OsStr::new(name).encode_wide().chain(Some(0)).collect();
        let svc = OpenServiceW(scm, wide_name.as_ptr(), SERVICE_QUERY_STATUS);
        if svc.is_null() {
            CloseServiceHandle(scm);
            return ServiceStateInfo {
                name: name.to_string(),
                exists: false,
                state: "NOT_INSTALLED".to_string(),
            };
        }

        let mut status: SERVICE_STATUS = std::mem::zeroed();
        let ok = QueryServiceStatus(svc, &mut status);
        CloseServiceHandle(svc);
        CloseServiceHandle(scm);

        if ok == 0 {
            return ServiceStateInfo {
                name: name.to_string(),
                exists: true,
                state: "UNKNOWN".to_string(),
            };
        }

        let state = match status.dwCurrentState {
            SERVICE_RUNNING => "RUNNING",
            SERVICE_STOPPED => "STOPPED",
            SERVICE_START_PENDING => "START_PENDING",
            SERVICE_STOP_PENDING => "STOP_PENDING",
            SERVICE_PAUSED => "PAUSED",
            _ => "UNKNOWN",
        };

        ServiceStateInfo {
            name: name.to_string(),
            exists: true,
            state: state.to_string(),
        }
    }
}

#[cfg(not(windows))]
pub fn query_service(name: &str) -> ServiceStateInfo {
    ServiceStateInfo {
        name: name.to_string(),
        exists: false,
        state: "NOT_INSTALLED".to_string(),
    }
}

#[cfg(windows)]
pub fn read_installed_zapret_strategy() -> Option<String> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm
        .open_subkey(r"SYSTEM\CurrentControlSet\Services\zapret")
        .ok()?;
    let val: String = key.get_value("zapret-discord-youtube").ok()?;
    if val.trim().is_empty() {
        None
    } else {
        Some(val)
    }
}

#[cfg(not(windows))]
pub fn read_installed_zapret_strategy() -> Option<String> {
    None
}

#[cfg(windows)]
pub fn write_installed_zapret_strategy(strategy_stem: &str) -> Result<(), AppMessage> {
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_SET_VALUE};
    use winreg::RegKey;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm
        .open_subkey_with_flags(r"SYSTEM\CurrentControlSet\Services\zapret", KEY_SET_VALUE)
        .map_err(|e| AppMessage::new("err.registryOpen").detail(e.to_string()))?;
    key.set_value("zapret-discord-youtube", &strategy_stem)
        .map_err(|e| AppMessage::new("err.registryWrite").detail(e.to_string()))
}

#[cfg(not(windows))]
pub fn write_installed_zapret_strategy(_strategy_stem: &str) -> Result<(), AppMessage> {
    Ok(())
}

#[cfg(windows)]
fn snapshot_processes() -> Vec<(String, u32, u32)> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut processes = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return processes;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let proc_name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                if !proc_name.is_empty() {
                    processes.push((proc_name, entry.th32ProcessID, entry.th32ParentProcessID));
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    processes
}

#[cfg(not(windows))]
fn snapshot_processes() -> Vec<(String, u32, u32)> {
    Vec::new()
}

fn snapshot_running_process_names() -> Vec<String> {
    snapshot_processes()
        .into_iter()
        .map(|(name, _, _)| name)
        .collect()
}

fn filter_process_names(all_procs: &[String], targets: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    for proc_name in all_procs {
        for &target in targets {
            if proc_name.eq_ignore_ascii_case(target)
                && !found
                    .iter()
                    .any(|x: &String| x.eq_ignore_ascii_case(proc_name))
            {
                found.push(proc_name.clone());
            }
        }
    }
    found
}

pub fn list_matching_processes(names: &[&str]) -> Vec<String> {
    let all = snapshot_running_process_names();
    filter_process_names(&all, names)
}

pub fn kill_process_by_name(image_name: &str) -> (i32, String) {
    #[cfg(windows)]
    {
        use std::collections::HashSet;
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            OpenProcess, TerminateProcess, PROCESS_TERMINATE,
        };

        let procs = snapshot_processes();
        let roots: Vec<u32> = procs
            .iter()
            .filter(|(name, _, _)| name.eq_ignore_ascii_case(image_name))
            .map(|(_, pid, _)| *pid)
            .collect();
        if roots.is_empty() {
            return (0, String::new());
        }

        let mut levels: Vec<Vec<u32>> = vec![roots];
        let mut seen: HashSet<u32> = levels[0].iter().copied().collect();
        loop {
            let last = levels.last().unwrap();
            let mut children = Vec::new();
            for &parent in last {
                for (_, pid, ppid) in &procs {
                    if *ppid == parent && seen.insert(*pid) {
                        children.push(*pid);
                    }
                }
            }
            if children.is_empty() {
                break;
            }
            levels.push(children);
        }

        let mut killed = 0usize;
        let mut failed = 0usize;
        for pid in levels.into_iter().rev().flatten() {
            unsafe {
                let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
                if handle.is_null() {
                    continue;
                }
                let ok = TerminateProcess(handle, 1);
                CloseHandle(handle);
                if ok != 0 {
                    killed += 1;
                } else {
                    failed += 1;
                }
            }
        }
        let code = if failed == 0 && killed > 0 { 0 } else { -1 };
        (code, format!("terminated {killed}, failed {failed}"))
    }
    #[cfg(not(windows))]
    {
        let _ = image_name;
        (-1, String::new())
    }
}

static TCP_TIMESTAMPS_CHECKED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn ensure_tcp_timestamps_enabled() -> Result<bool, AppMessage> {
    use std::sync::atomic::Ordering;
    if TCP_TIMESTAMPS_CHECKED.load(Ordering::Relaxed) {
        return Ok(false);
    }
    let (_, out) = run_capture("netsh.exe", &["interface", "tcp", "show", "global"]);
    let already_enabled = out.lines().any(|l| {
        let lower = l.to_lowercase();
        (lower.contains("timestamps") || lower.contains("метки времени"))
            && (lower.contains("enabled") || lower.contains("включено"))
    });
    if already_enabled {
        TCP_TIMESTAMPS_CHECKED.store(true, Ordering::Relaxed);
        return Ok(false);
    }
    let (code, msg) = run_capture(
        "netsh.exe",
        &["interface", "tcp", "set", "global", "timestamps=enabled"],
    );
    if code != 0 {
        return Err(AppMessage::new("err.netshTimestamps")
            .with("code", code)
            .with("output", msg));
    }
    TCP_TIMESTAMPS_CHECKED.store(true, Ordering::Relaxed);
    Ok(true)
}

#[cfg(windows)]
pub fn get_system_proxy() -> (bool, Option<String>) {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings")
    else {
        return (false, None);
    };
    let enabled: u32 = key.get_value("ProxyEnable").unwrap_or(0);
    let server: Option<String> = key.get_value("ProxyServer").ok();
    (enabled == 1, server.filter(|s| !s.trim().is_empty()))
}

#[cfg(not(windows))]
pub fn get_system_proxy() -> (bool, Option<String>) {
    (false, None)
}

#[cfg(windows)]
mod proxy_settings {
    use crate::i18n::AppMessage;
    use std::io;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE};
    use winreg::types::ToRegValue;
    use winreg::{RegKey, RegValue};

    const NAMES: [&str; 3] = ["ProxyServer", "ProxyOverride", "ProxyEnable"];
    const BYPASS: &str = "localhost;127.*;10.*;172.16.*;172.17.*;172.18.*;172.19.*;172.20.*;172.21.*;172.22.*;172.23.*;172.24.*;172.25.*;172.26.*;172.27.*;172.28.*;172.29.*;172.30.*;172.31.*;192.168.*;<local>";

    fn open() -> Result<RegKey, AppMessage> {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(
                r"Software\Microsoft\Windows\CurrentVersion\Internet Settings",
                KEY_QUERY_VALUE | KEY_SET_VALUE,
            )
            .map_err(|e| AppMessage::new("err.internetSettingsOpen").detail(e.to_string()))
    }

    fn read(key: &RegKey, name: &str) -> io::Result<Option<RegValue>> {
        match key.get_raw_value(name) {
            Ok(value) => Ok(Some(value)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn write(key: &RegKey, name: &str, value: Option<&RegValue>) -> io::Result<()> {
        if let Some(value) = value {
            key.set_raw_value(name, value)
        } else {
            match key.delete_value(name) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
                result => result,
            }
        }
    }

    fn refresh() {
        use windows_sys::Win32::Networking::WinInet::{
            InternetSetOptionW, INTERNET_OPTION_REFRESH, INTERNET_OPTION_SETTINGS_CHANGED,
        };
        unsafe {
            InternetSetOptionW(std::ptr::null_mut(), INTERNET_OPTION_SETTINGS_CHANGED, std::ptr::null_mut(), 0);
            InternetSetOptionW(std::ptr::null_mut(), INTERNET_OPTION_REFRESH, std::ptr::null_mut(), 0);
        }
    }

    pub struct SystemProxyLease {
        previous: Vec<Option<RegValue>>,
        applied: Vec<RegValue>,
        owned: bool,
    }

    impl SystemProxyLease {
        pub fn install(server: &str) -> Result<Self, AppMessage> {
            let key = open()?;
            let previous = NAMES.iter().map(|name| read(&key, name))
                .collect::<io::Result<Vec<_>>>()
                .map_err(|e| AppMessage::new("err.proxySnapshot").detail(e.to_string()))?;
            let applied = vec![server.to_reg_value(), BYPASS.to_reg_value(), 1u32.to_reg_value()];
            let mut lease = Self { previous, applied, owned: true };
            for (index, name) in NAMES.iter().enumerate() {
                if let Err(error) = write(&key, name, Some(&lease.applied[index])) {

                    let _ = lease.restore_values(&key, false);
                    return Err(AppMessage::new("err.proxyServerWrite").detail(error.to_string()));
                }
            }
            refresh();
            Ok(lease)
        }

        fn restore_values(&mut self, key: &RegKey, only_owned: bool) -> Result<(), AppMessage> {

            if only_owned && read(key, NAMES[0])
                .map_err(|e| AppMessage::new("err.proxySnapshot").detail(e.to_string()))?
                .as_ref() != Some(&self.applied[0])
            {
                self.owned = false;
                return Ok(());
            }
            let mut first_error = None;

            for index in (0..NAMES.len()).rev() {
                let name = NAMES[index];
                let result = (|| {
                    if !only_owned || read(key, name)?.as_ref() == Some(&self.applied[index]) {
                        write(key, name, self.previous[index].as_ref())?;
                    }
                    Ok::<(), io::Error>(())
                })();
                if let Err(e) = result {
                    first_error.get_or_insert(e);
                }
            }
            if self.owned { refresh(); }
            if let Some(error) = first_error {
                return Err(AppMessage::new("err.proxyRestore").detail(error.to_string()));
            }
            self.owned = false;
            Ok(())
        }

        pub fn restore(&mut self) -> Result<(), AppMessage> {
            if self.owned {
                self.restore_values(&open()?, true)?;
            }
            Ok(())
        }
    }

    impl Drop for SystemProxyLease {
        fn drop(&mut self) {
            let _ = self.restore();
        }
    }

    pub fn disable_proxy() -> Result<(), AppMessage> {
        let key = open()?;
        key.set_value("ProxyEnable", &0u32)
            .map_err(|e| AppMessage::new("err.proxyEnableWrite").detail(e.to_string()))?;
        refresh();
        Ok(())
    }
}

#[cfg(windows)]
pub use proxy_settings::{disable_proxy, SystemProxyLease};

#[cfg(not(windows))]
pub struct SystemProxyLease;
#[cfg(not(windows))]
impl SystemProxyLease {
    pub fn install(_server: &str) -> Result<Self, AppMessage> { Ok(Self) }
    pub fn restore(&mut self) -> Result<(), AppMessage> { Ok(()) }
}
#[cfg(not(windows))]
pub fn disable_proxy() -> Result<(), AppMessage> { Ok(()) }

pub fn stop_zapret_and_windivert(delete_zapret_service: bool) -> Vec<AppMessage> {
    let mut actions = Vec::new();

    let z_svc = query_service("zapret");
    if z_svc.exists {
        if z_svc.state == "RUNNING" || z_svc.state == "START_PENDING" || z_svc.state == "STOP_PENDING" {
            let (c, out) = run_capture("sc.exe", &["stop", "zapret"]);
            actions.push(
                AppMessage::new("log.scStopZapret")
                    .with("code", c)
                    .with("output", out),
            );

            for _ in 0..30 {
                let st = query_service("zapret");
                if !st.exists || st.state == "STOPPED" {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
        if delete_zapret_service {
            let (c, out) = run_capture("sc.exe", &["delete", "zapret"]);
            actions.push(
                AppMessage::new("log.scDeleteZapret")
                    .with("code", c)
                    .with("output", out),
            );
        }
    }

    let running = list_matching_processes(&["winws2.exe", "winws.exe"]);
    let killed_any = !running.is_empty();
    for proc_name in running {
        let (c, out) = kill_process_by_name(&proc_name);
        actions.push(
            AppMessage::new("log.taskkillResult")
                .with("process", proc_name)
                .with("code", c)
                .with("output", out),
        );
    }
    if killed_any {
        std::thread::sleep(std::time::Duration::from_millis(250));
    }

    for drv in ["WinDivert", "WinDivert14"] {
        let info = query_service(drv);
        if info.exists {
            if info.state == "RUNNING" || info.state == "START_PENDING" || info.state == "STOP_PENDING" {
                let (c, _) = run_capture("sc.exe", &["stop", drv]);
                actions.push(
                    AppMessage::new("log.scStopDriver")
                        .with("driver", drv)
                        .with("code", c),
                );
                for _ in 0..25 {
                    let st = query_service(drv);
                    if !st.exists || st.state == "STOPPED" {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
            }
            let (c, _) = run_capture("sc.exe", &["delete", drv]);
            actions.push(
                AppMessage::new("log.scDeleteDriver")
                    .with("driver", drv)
                    .with("code", c),
            );
        }
    }

    actions
}

pub fn inspect_conflicts(managed_sing_box_running: bool) -> ConflictReport {
    let zapret_service = query_service("zapret");
    let installed_zapret_strategy = if zapret_service.exists {
        read_installed_zapret_strategy()
    } else {
        None
    };
    let wd = query_service("WinDivert");
    let windivert_service = if wd.state == "RUNNING" || wd.state == "START_PENDING" {
        wd
    } else {
        let wd14 = query_service("WinDivert14");
        if wd14.exists && (wd14.state == "RUNNING" || wd14.state == "START_PENDING" || !wd.exists) {
            wd14
        } else {
            wd
        }
    };

    let all_procs = snapshot_running_process_names();
    let winws_procs = filter_process_names(&all_procs, &["winws2.exe", "winws.exe"]);
    let winws_running = !winws_procs.is_empty();

    let mut external_processes = filter_process_names(
        &all_procs,
        &[
            "xray.exe",
            "v2ray.exe",
            "hiddify.exe",
            "nekobox_core.exe",
            "clash.exe",
            "mihomo.exe",
            "openvpn.exe",
            "wireguard.exe",
            "amneziawg.exe",
            "goodbyedpi.exe",
        ],
    );

    if !managed_sing_box_running {
        let sb = filter_process_names(&all_procs, &["sing-box.exe"]);
        external_processes.extend(sb);
    }

    let mut conflicting_services = Vec::new();
    for svc in [
        "GoodbyeDPI",
        "discordfix_zapret",
        "winws1",
        "winws2",
        "HappService",
    ] {
        let info = query_service(svc);
        if info.exists && info.state == "RUNNING" {
            conflicting_services.push(svc.to_string());
        }
    }

    let (system_proxy_enabled, system_proxy_server) = get_system_proxy();

    ConflictReport {
        zapret_service,
        installed_zapret_strategy,
        windivert_service,
        winws_running,
        external_processes,
        conflicting_services,
        system_proxy_enabled,
        system_proxy_server,
    }
}

pub struct DeviceSubscriptionInfo {
    pub hwid: String,
    pub os: String,
    pub os_version: String,
    pub device_model: String,
}

#[cfg(windows)]
pub fn get_device_subscription_info() -> DeviceSubscriptionInfo {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);

    let raw_guid = hklm
        .open_subkey(r"SOFTWARE\Microsoft\Cryptography")
        .ok()
        .and_then(|k| k.get_value::<String, _>("MachineGuid").ok())
        .unwrap_or_default();

    let clean_hwid: String = raw_guid
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '=')
        .take(64)
        .collect();

    let hwid = if clean_hwid.len() >= 10 {
        clean_hwid
    } else {
        "geeza-windows-desktop-0001".to_string()
    };

    let os_version = hklm
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .ok()
        .and_then(|k| {
            let build = k.get_value::<String, _>("CurrentBuildNumber").ok()?;
            let build_num: u32 = build.trim().parse().unwrap_or(0);
            if build_num >= 22000 {
                Some(format!("11 (Build {build_num})"))
            } else if build_num > 0 {
                Some(format!("10 (Build {build_num})"))
            } else {
                None
            }
        })
        .unwrap_or_else(|| "10".to_string());

    let device_model = std::env::var("COMPUTERNAME")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Windows PC".to_string());

    DeviceSubscriptionInfo {
        hwid,
        os: "Windows".to_string(),
        os_version,
        device_model,
    }
}

#[cfg(not(windows))]
pub fn get_device_subscription_info() -> DeviceSubscriptionInfo {
    DeviceSubscriptionInfo {
        hwid: "geeza-desktop-client-0001".to_string(),
        os: "Linux".to_string(),
        os_version: "1.0".to_string(),
        device_model: "Desktop".to_string(),
    }
}

#[cfg(windows)]
pub fn attach_child_kill_on_exit(pid: u32) {
    use std::sync::OnceLock;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
    };

    static JOB_HANDLE: OnceLock<usize> = OnceLock::new();
    let job_raw = *JOB_HANDLE.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return 0;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const std::ffi::c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if ok == 0 {
            CloseHandle(job);
            return 0;
        }
        job as usize
    });

    if job_raw == 0 {
        return;
    }

    unsafe {
        let proc_handle = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid);
        if !proc_handle.is_null() {
            let _ = AssignProcessToJobObject(job_raw as *mut std::ffi::c_void, proc_handle);
            CloseHandle(proc_handle);
        }
    }
}

#[cfg(not(windows))]
pub fn attach_child_kill_on_exit(_pid: u32) {}

#[cfg(windows)]
pub fn set_app_autostart(enabled: bool) -> Result<(), AppMessage> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_SET_VALUE,
        )
        .map_err(|e| AppMessage::new("err.autostartUpdate").detail(e.to_string()))?;

    if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| AppMessage::new("err.autostartUpdate").detail(e.to_string()))?;
        let value = format!("\"{}\" --autostart", exe.display());
        key.set_value("GEEZA", &value)
            .map_err(|e| AppMessage::new("err.autostartUpdate").detail(e.to_string()))?;
    } else {
        let _ = key.delete_value("GEEZA");
    }
    Ok(())
}

#[cfg(windows)]
pub fn ensure_app_autostart() -> Result<(), AppMessage> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE};
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_QUERY_VALUE | KEY_SET_VALUE,
        )
        .map_err(|e| AppMessage::new("err.autostartUpdate").detail(e.to_string()))?;

    let existing: Option<String> = key.get_value("GEEZA").ok();
    if let Some(value) = existing {
        let path = value.trim().trim_matches('"');
        if std::path::Path::new(path).is_file() {
            return Ok(());
        }
    }

    set_app_autostart(true)
}

#[cfg(not(windows))]
pub fn ensure_app_autostart() -> Result<(), AppMessage> {
    Ok(())
}

#[cfg(not(windows))]
pub fn set_app_autostart(_enabled: bool) -> Result<(), AppMessage> {
    Ok(())
}
