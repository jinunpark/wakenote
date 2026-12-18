use super::audio_target::{application_target, root_pid};
use crate::live_capture::{AudioFrame, AudioStreamHandle, LiveCaptureError};
use crate::source_watcher::WindowSnapshot;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, mpsc},
    thread,
    time::Duration,
};
use wasapi::{AudioClient, DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};
use windows::{
    Wdk::System::SystemServices::RtlGetVersion,
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM},
        System::{Diagnostics::ToolHelp::*, SystemInformation::OSVERSIONINFOW, Threading::*},
        UI::WindowsAndMessaging::*,
    },
    core::{BOOL, PWSTR},
};

fn build() -> u32 {
    let mut info = OSVERSIONINFOW {
        dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    if unsafe { RtlGetVersion(&mut info) }.is_ok() {
        info.dwBuildNumber
    } else {
        0
    }
}

pub fn supports_per_app() -> bool {
    super::audio_target::supports_per_app(build())
}

fn process_root(pid: u32) -> windows::core::Result<u32> {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)? };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut table = HashMap::new();
    unsafe {
        let mut next = Process32FirstW(snapshot, &mut entry);
        while next.is_ok() {
            let end = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            table.insert(
                entry.th32ProcessID,
                (
                    entry.th32ParentProcessID,
                    String::from_utf16_lossy(&entry.szExeFile[..end]),
                ),
            );
            next = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot)?;
    }
    Ok(root_pid(pid, &table))
}

fn image_name(pid: u32) -> Option<String> {
    let mut path = vec![0u16; 32768];
    let mut len = path.len() as u32;
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        result.ok()?;
    }
    let path = String::from_utf16_lossy(&path[..len as usize]);
    Some(
        std::path::Path::new(&path)
            .file_stem()?
            .to_string_lossy()
            .into_owned(),
    )
}

unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
    unsafe {
        if IsWindowVisible(hwnd).as_bool() {
            let mut title = vec![0; GetWindowTextLengthW(hwnd) as usize + 1];
            let len = GetWindowTextW(hwnd, &mut title);
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if len > 0 && pid != 0 {
                // EnumWindows calls us synchronously with the caller's vector.
                let result = &mut *(data.0 as *mut Vec<WindowSnapshot>);
                result.push(WindowSnapshot {
                    title: String::from_utf16_lossy(&title[..len as usize]),
                    app_name: image_name(pid).unwrap_or_default(),
                    pid: pid as i32,
                });
            }
        }
    }
    BOOL(1)
}

pub fn enumerate_windows() -> Result<Vec<WindowSnapshot>, String> {
    let mut result = Vec::new();
    unsafe {
        EnumWindows(
            Some(collect),
            LPARAM(std::ptr::from_mut(&mut result) as isize),
        )
    }
    .map_err(|e| e.to_string())?;
    Ok(result)
}

struct Stream {
    stop: mpsc::Sender<()>,
    worker: Option<thread::JoinHandle<()>>,
    error: Arc<Mutex<Option<String>>>,
}

impl AudioStreamHandle for Stream {
    fn runtime_error(&self) -> Option<String> {
        self.error.lock().ok()?.clone()
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

type Callback = Arc<dyn Fn(AudioFrame) + Send + Sync>;

pub fn start(
    pid: Option<i32>,
    rate: u32,
    callback: Callback,
) -> Result<Box<dyn AudioStreamHandle>, LiveCaptureError> {
    let (ready, started) = mpsc::channel();
    let (stop, stopping) = mpsc::channel();
    let error = Arc::new(Mutex::new(None));
    let failure = error.clone();
    let worker = thread::spawn(move || {
        if let Err(e) = capture(pid, rate, callback, &ready, stopping) {
            let message = format!("WASAPI loopback: {e}");
            *failure.lock().unwrap() = Some(message.clone());
            let _ = ready.send(Err(message));
        }
    });
    started
        .recv()
        .map_err(|e| LiveCaptureError::Cpal(e.to_string()))?
        .map_err(LiveCaptureError::Cpal)?;
    Ok(Box::new(Stream {
        stop,
        worker: Some(worker),
        error,
    }))
}

fn capture(
    pid: Option<i32>,
    rate: u32,
    callback: Callback,
    ready: &mpsc::Sender<Result<(), String>>,
    stopping: mpsc::Receiver<()>,
) -> Result<(), Box<dyn std::error::Error>> {
    let _com = super::ComApartment::enter()?;
    let mut client = match application_target(build(), pid.map(|p| p as u32)) {
        Some(pid) => AudioClient::new_application_loopback_client(process_root(pid)?, true)?,
        None => DeviceEnumerator::new()?
            .get_default_device(Direction::Render)?
            .get_iaudioclient()?,
    };
    // Capture on a render client enables LOOPBACK. WASAPI converts the mix
    // to mono float at the pipeline rate before delivering packets.
    let format = WaveFormat::new(32, 32, SampleType::Float, rate as usize, 1, None);
    client.initialize_client(
        &format,
        Direction::Capture,
        StreamMode::PollingShared {
            autoconvert: true,
            buffer_duration_hns: 1_000_000,
        },
        None,
    )?;
    let input = client.get_audiocaptureclient()?;
    let mut bytes = Vec::new();
    client.start_stream()?;
    ready.send(Ok(()))?;
    while matches!(
        stopping.recv_timeout(Duration::from_millis(5)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ) {
        while let Some(frames) = input.get_next_packet_size()?.filter(|&n| n > 0) {
            bytes.resize(frames as usize * 4, 0);
            let (read, _) = input.read_from_device(&mut bytes)?;
            if read == 0 {
                break;
            }
            callback(AudioFrame {
                samples: bytes[..read as usize * 4]
                    .chunks_exact(4)
                    .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                    .collect(),
                duration_ms: (u64::from(read) * 1000 / u64::from(rate)).max(1),
                captured_at: chrono::Utc::now(),
            });
        }
    }
    client.stop_stream()?;
    Ok(())
}
