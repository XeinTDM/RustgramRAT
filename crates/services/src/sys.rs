use async_trait::async_trait;
use core_crate::error::{RatError, Result};
use core_crate::traits::ISystemService;
use std::sync::Mutex;
use sysinfo::System;

pub struct SystemService {
    sys: Mutex<System>,
}

impl Default for SystemService {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemService {
    pub fn new() -> Self {
        Self {
            sys: Mutex::new(System::new()),
        }
    }
}

#[async_trait]
impl ISystemService for SystemService {
    async fn get_system_info(&self) -> Result<String> {
        tokio::task::block_in_place(|| {
            let mut sys = self.sys.lock().unwrap_or_else(|e| e.into_inner());
            sys.refresh_memory();
            sys.refresh_cpu_usage();

            let os_name = System::name().unwrap_or_else(|| "Unknown".to_owned());
            let os_version = System::os_version().unwrap_or_else(|| "Unknown".to_owned());
            let host_name = System::host_name().unwrap_or_else(|| "Unknown".to_owned());
            let total_memory = sys.total_memory() / 1024 / 1024;
            let used_memory = sys.used_memory() / 1024 / 1024;
            let cpu_count = sys.cpus().len();

            let info = format!(
                "OS: {} {}\nHost: {}\nMemory: {} MB / {} MB\nCPUs: {}",
                os_name, os_version, host_name, used_memory, total_memory, cpu_count
            );

            Ok(info)
        })
    }

    async fn list_processes(&self) -> Result<Vec<String>> {
        tokio::task::block_in_place(|| {
            let mut sys = self.sys.lock().unwrap_or_else(|e| e.into_inner());
            sys.refresh_processes();

            let mut processes = Vec::new();
            for (pid, process) in sys.processes() {
                processes.push(format!("[{}] {}", pid, process.name()));
            }

            Ok(processes)
        })
    }

    async fn kill_process(&self, pid: u32) -> Result<()> {
        tokio::task::block_in_place(|| {
            let mut sys = self.sys.lock().unwrap_or_else(|e| e.into_inner());
            sys.refresh_processes();

            let sys_pid = sysinfo::Pid::from_u32(pid);
            if let Some(process) = sys.process(sys_pid) {
                if process.kill() {
                    Ok(())
                } else {
                    Err(RatError::CommandFailed(format!(
                        "Failed to kill process {}",
                        pid
                    )))
                }
            } else {
                Err(RatError::CommandFailed(format!(
                    "Process {} not found",
                    pid
                )))
            }
        })
    }

    async fn execute_command(&self, command: &str) -> Result<String> {
        let output = if cfg!(target_os = "windows") {
            tokio::process::Command::new("cmd")
                .args(["/C", command])
                .output()
                .await
        } else {
            tokio::process::Command::new("sh")
                .arg("-c")
                .arg(command)
                .output()
                .await
        };

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();

                let mut result = String::new();
                if !stdout.is_empty() {
                    result.push_str(&stdout);
                }
                if !stderr.is_empty() {
                    if !result.is_empty() {
                        result.push('\n');
                    }
                    result.push_str("ERROR:\n");
                    result.push_str(&stderr);
                }
                if result.is_empty() {
                    result = "Command executed with no output.".to_string();
                }
                Ok(result)
            }
            Err(e) => Err(RatError::CommandFailed(e.to_string())),
        }
    }

    async fn get_drives(&self) -> Result<String> {
        let disks = sysinfo::Disks::new_with_refreshed_list();
        let mut info = String::new();

        for disk in disks.list() {
            let name = disk.name().to_string_lossy();
            let file_system = disk.file_system().to_string_lossy();
            let total_space = disk.total_space() / 1024 / 1024 / 1024;
            let available_space = disk.available_space() / 1024 / 1024 / 1024;
            let mount_point = disk.mount_point().to_string_lossy();

            info.push_str(&format!(
                "Drive: {}\nMount: {}\nType: {}\nAvailable: {} GB / {} GB\n\n",
                name, mount_point, file_system, available_space, total_space
            ));
        }

        if info.is_empty() {
            Ok("No drives found.".to_string())
        } else {
            Ok(info)
        }
    }

    async fn set_monitor_state(&self, on: bool) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            use windows::Win32::UI::WindowsAndMessaging::{
                PostMessageW, HWND_BROADCAST, SC_MONITORPOWER, WM_SYSCOMMAND,
            };
            unsafe {
                let wparam = windows::Win32::Foundation::WPARAM(SC_MONITORPOWER as usize);
                let lparam = windows::Win32::Foundation::LPARAM(if on { -1 } else { 2 });
                let _ = PostMessageW(HWND_BROADCAST, WM_SYSCOMMAND, wparam, lparam);
            }
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            let arg = if on { "on" } else { "off" };
            let _ = tokio::process::Command::new("xset").args(["dpms", "force", arg]).output().await;
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            if on {
                let _ = tokio::process::Command::new("caffeinate").args(["-u", "-t", "1"]).output().await;
            } else {
                let _ = tokio::process::Command::new("pmset").args(["displaysleepnow"]).output().await;
            }
            Ok(())
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            Err(RatError::CommandFailed(
                "set_monitor_state is not supported on this OS".into(),
            ))
        }
    }

    async fn set_wallpaper(&self, file_path: &str) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::ffi::OsStrExt;
            use windows::Win32::UI::WindowsAndMessaging::{
                SystemParametersInfoW, SPIF_SENDWININICHANGE, SPIF_UPDATEINIFILE,
                SPI_SETDESKWALLPAPER,
            };

            let path_wide: Vec<u16> = std::ffi::OsStr::new(file_path)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();

            unsafe {
                let success = SystemParametersInfoW(
                    SPI_SETDESKWALLPAPER,
                    0,
                    Some(path_wide.as_ptr() as *mut std::ffi::c_void),
                    SPIF_UPDATEINIFILE | SPIF_SENDWININICHANGE,
                );
                if success.is_err() {
                    return Err(RatError::CommandFailed("Failed to set wallpaper".into()));
                }
            }
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            let path = format!("file://{}", file_path);
            let gsettings_res = tokio::process::Command::new("gsettings")
                .args(["set", "org.gnome.desktop.background", "picture-uri", &path])
                .output()
                .await;
            
            if let Ok(out) = gsettings_res {
                if out.status.success() {
                    return Ok(());
                }
            }

            let _ = tokio::process::Command::new("feh")
                .args(["--bg-scale", file_path])
                .output()
                .await;
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            let script = format!("tell application \"Finder\" to set desktop picture to POSIX file \"{}\"", file_path);
            let _ = tokio::process::Command::new("osascript")
                .args(["-e", &script])
                .output()
                .await;
            Ok(())
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            Err(RatError::CommandFailed(
                "set_wallpaper is not supported on this OS".into(),
            ))
        }
    }

    async fn manage_window(&self, title_or_pointer: &str, action: &str) -> Result<String> {
        let action_lower = action.to_lowercase();

        #[cfg(target_os = "windows")]
        {
            use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::{
                EnumWindows, GetWindowTextLengthW, GetWindowTextW, IsWindowVisible, PostMessageW,
                SetForegroundWindow, ShowWindow, SW_HIDE, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE,
                SW_SHOW, WM_CLOSE,
            };


            if action_lower == "list" {
                struct WindowList {
                    windows: Vec<String>,
                }
                unsafe extern "system" fn enum_window_list_callback(
                    hwnd: HWND,
                    lparam: LPARAM,
                ) -> BOOL {
                    let list = &mut *(lparam.0 as *mut WindowList);
                    if IsWindowVisible(hwnd).as_bool() {
                        let length = GetWindowTextLengthW(hwnd);
                        if length > 0 {
                            let mut buffer = vec![0u16; (length + 1) as usize];
                            GetWindowTextW(hwnd, &mut buffer);
                            let title = String::from_utf16_lossy(&buffer);
                            let title = title.trim_end_matches('\0');
                            list.windows.push(format!("[{}] {}", hwnd.0, title));
                        }
                    }
                    BOOL(1)
                }

                let mut list = WindowList {
                    windows: Vec::new(),
                };
                unsafe {
                    let _ = EnumWindows(
                        Some(enum_window_list_callback),
                        LPARAM(&mut list as *mut _ as isize),
                    );
                }
                if list.windows.is_empty() {
                    return Ok("No visible windows found.".to_string());
                }
                return Ok(list.windows.join("\n"));
            }

            let hwnd = if let Ok(ptr) = title_or_pointer.parse::<isize>() {
                HWND(ptr as _)
            } else {
                struct WindowSearch {
                    target_title: String,
                    exact_match: bool,
                    found_hwnd: HWND,
                }
                unsafe extern "system" fn enum_window_search_callback(
                    hwnd: HWND,
                    lparam: LPARAM,
                ) -> BOOL {
                    let search = &mut *(lparam.0 as *mut WindowSearch);
                    if IsWindowVisible(hwnd).as_bool() {
                        let length = GetWindowTextLengthW(hwnd);
                        if length > 0 {
                            let mut buffer = vec![0u16; (length + 1) as usize];
                            GetWindowTextW(hwnd, &mut buffer);
                            let title = String::from_utf16_lossy(&buffer);
                            let title = title.trim_end_matches('\0');
                            let title_lower = title.to_lowercase();

                            let is_match = if search.exact_match {
                                title_lower == search.target_title
                            } else {
                                title_lower.contains(&search.target_title)
                            };

                            if is_match {
                                search.found_hwnd = hwnd;
                                return BOOL(0);
                            }
                        }
                    }
                    BOOL(1)
                }

                let mut search = WindowSearch {
                    target_title: title_or_pointer.to_lowercase(),
                    exact_match: action_lower == "close",
                    found_hwnd: HWND::default(),
                };
                unsafe {
                    let _ = EnumWindows(
                        Some(enum_window_search_callback),
                        LPARAM(&mut search as *mut _ as isize),
                    );
                }
                search.found_hwnd
            };

            let is_null = hwnd == HWND::default();
            if is_null {
                return Err(RatError::CommandFailed(format!(
                    "Window not found: {}",
                    title_or_pointer
                )));
            }

            unsafe {
                match action_lower.as_str() {
                    "minimize" => {
                        ShowWindow(hwnd, SW_MINIMIZE);
                        Ok("Window minimized".to_string())
                    }
                    "maximize" => {
                        ShowWindow(hwnd, SW_MAXIMIZE);
                        Ok("Window maximized".to_string())
                    }
                    "restore" => {
                        ShowWindow(hwnd, SW_RESTORE);
                        Ok("Window restored".to_string())
                    }
                    "hide" => {
                        ShowWindow(hwnd, SW_HIDE);
                        Ok("Window hidden".to_string())
                    }
                    "show" => {
                        ShowWindow(hwnd, SW_SHOW);
                        Ok("Window shown".to_string())
                    }
                    "close" => {
                        let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                        Ok("Close message sent to window".to_string())
                    }
                    "foreground" | "focus" => {
                        SetForegroundWindow(hwnd);
                        Ok("Window brought to foreground".to_string())
                    }
                    _ => Err(RatError::CommandFailed(format!(
                        "Unknown action: {}",
                        action
                    ))),
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let output = tokio::process::Command::new("wmctrl").arg("-l").output().await.ok();
            
            if let Some(out) = output {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let mut id = String::new();
                for line in stdout.lines() {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 4 {
                        let title = parts[3..].join(" ");
                        let is_match = if action_lower == "close" {
                            title.to_lowercase() == title_or_pointer.to_lowercase()
                        } else {
                            title.to_lowercase().contains(&title_or_pointer.to_lowercase())
                        };
                        if is_match {
                            id = parts[0].to_string();
                            break;
                        }
                    }
                }

                if !id.is_empty() {
                    match action_lower.as_str() {
                        "close" => {
                            let _ = tokio::process::Command::new("wmctrl").args(["-i", "-c", &id]).output().await;
                            return Ok("Close message sent to window".to_string());
                        }
                        "foreground" | "focus" | "show" | "restore" => {
                            let _ = tokio::process::Command::new("wmctrl").args(["-i", "-a", &id]).output().await;
                            return Ok("Window brought to foreground".to_string());
                        }
                        _ => return Err(RatError::CommandFailed(format!("Action {} not supported on Linux via wmctrl", action))),
                    }
                }
            }
            Err(RatError::CommandFailed(
                "manage_window failed or only supported on Windows".into(),
            ))
        }
    }

    async fn shutdown(&self) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            let _ = tokio::process::Command::new("shutdown").args(["/s", "/t", "1"]).output().await;
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            let _ = tokio::process::Command::new("shutdown").args(["-h", "now"]).output().await;
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = tokio::process::Command::new("shutdown").args(["-h", "now"]).output().await;
            Ok(())
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            Err(RatError::CommandFailed("shutdown not supported".into()))
        }
    }

    async fn restart(&self) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            let _ = tokio::process::Command::new("shutdown").args(["/r", "/t", "1"]).output().await;
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            let _ = tokio::process::Command::new("reboot").output().await;
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = tokio::process::Command::new("shutdown").args(["-r", "now"]).output().await;
            Ok(())
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            Err(RatError::CommandFailed("restart not supported".into()))
        }
    }

    async fn logoff(&self) -> Result<()> {
        #[cfg(target_os = "windows")]
        {
            let _ = tokio::process::Command::new("shutdown").args(["/l"]).output().await;
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            let _ = tokio::process::Command::new("sh").args(["-c", "pkill -KILL -u $USER"]).output().await;
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = tokio::process::Command::new("osascript").args(["-e", "tell application \"System Events\" to log out"]).output().await;
            Ok(())
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            Err(RatError::CommandFailed("logoff not supported".into()))
        }
    }
}
