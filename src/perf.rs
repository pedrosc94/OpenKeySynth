//! Lightweight runtime performance metrics for the optional in-app overlay.
//!
//! FPS and latency come from actual render frames. Memory and GPU utilization are
//! sampled from the OS (Windows APIs) at a low frequency so the overlay itself stays
//! cheap. Other platforms fall back gracefully to unavailable metrics.

use std::time::{Duration, Instant};

pub struct PerfMonitor {
    pub fps: f32,
    pub frame_ms: f32,
    pub memory_mb: f32,
    pub gpu_pct: Option<f32>,
    frames: u32,
    window_start: Instant,
    last_frame: Option<Instant>,
    last_sample: Instant,
    gpu: GpuSampler,
}

impl PerfMonitor {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            fps: 0.0,
            frame_ms: 16.7,
            memory_mb: 0.0,
            gpu_pct: None,
            frames: 0,
            window_start: now,
            last_frame: None,
            last_sample: now.checked_sub(Duration::from_secs(1)).unwrap_or(now),
            gpu: GpuSampler::new(),
        }
    }

    /// Called at the start of every app render. Updates instantaneous frame latency
    /// and a rolling render rate over ~0.4 s windows.
    pub fn record_frame(&mut self, now: Instant) {
        if let Some(prev) = self.last_frame {
            let dt = now.duration_since(prev).as_secs_f32();
            if dt > 0.0001 && dt < 0.5 {
                let ms = dt * 1000.0;
                self.frame_ms += (ms - self.frame_ms) * 0.15;
            }
        }
        self.last_frame = Some(now);
        self.frames += 1;
        let elapsed = now.duration_since(self.window_start).as_secs_f32();
        if elapsed >= 0.4 {
            self.fps = self.frames as f32 / elapsed;
            self.frames = 0;
            self.window_start = now;
        }
    }

    /// Sample memory/GPU usage when the throttle interval has elapsed.
    pub fn sample_hardware(&mut self, now: Instant) {
        if now.duration_since(self.last_sample).as_secs_f32() < 0.65 {
            return;
        }
        self.last_sample = now;
        if let Some(mb) = process_memory_mb() {
            self.memory_mb = mb;
        }
        if let Some(pct) = self.gpu.sample() {
            self.gpu_pct = Some(pct);
        }
    }
}

#[cfg(target_os = "windows")]
fn process_memory_mb() -> Option<f32> {
    use windows_ffi::*;

    let mut counters: ProcessMemoryCounters = unsafe { std::mem::zeroed() };
    counters.cb = std::mem::size_of::<ProcessMemoryCounters>() as u32;
    let ok = unsafe {
        K32GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut counters,
            counters.cb,
        )
    };
    (ok != 0).then(|| counters.working_set_size as f32 / (1024.0 * 1024.0))
}

#[cfg(not(target_os = "windows"))]
fn process_memory_mb() -> Option<f32> {
    None
}

struct GpuSampler {
    #[cfg(target_os = "windows")]
    inner: Option<windows_ffi::GpuQuery>,
}

impl GpuSampler {
    fn new() -> Self {
        Self {
            #[cfg(target_os = "windows")]
            inner: windows_ffi::GpuQuery::new(),
        }
    }

    fn sample(&mut self) -> Option<f32> {
        #[cfg(target_os = "windows")]
        {
            self.inner.as_mut().and_then(|q| q.sample())
        }
        #[cfg(not(target_os = "windows"))]
        {
            None
        }
    }
}

#[cfg(target_os = "windows")]
mod windows_ffi {
    use std::ffi::c_void;

    pub type Handle = *mut c_void;

    #[repr(C)]
    pub struct ProcessMemoryCounters {
        pub cb: u32,
        pub page_fault_count: u32,
        pub peak_working_set_size: usize,
        pub working_set_size: usize,
        pub quota_peak_paged_pool_usage: usize,
        pub quota_paged_pool_usage: usize,
        pub quota_peak_non_paged_pool_usage: usize,
        pub quota_non_paged_pool_usage: usize,
        pub pagefile_usage: usize,
        pub peak_pagefile_usage: usize,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn GetCurrentProcess() -> Handle;
        pub fn K32GetProcessMemoryInfo(
            process: Handle,
            counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
        fn LoadLibraryW(name: *const u16) -> Handle;
        fn GetProcAddress(module: Handle, name: *const u8) -> *mut c_void;
        fn FreeLibrary(module: Handle) -> i32;
    }

    type PdhStatus = u32;
    const ERROR_SUCCESS: PdhStatus = 0;
    const PDH_MORE_DATA: PdhStatus = 0x8000_07D2;
    const PDH_FMT_DOUBLE: u32 = 0x0000_0200;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub union PdhValue {
        pub long_value: i32,
        pub double_value: f64,
        pub large_value: i64,
        pub ansi_string_value: *const i8,
        pub wide_string_value: *const u16,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct PdhFmtCounterValue {
        pub status: u32,
        pub value: PdhValue,
    }

    #[repr(C)]
    pub struct PdhFmtCounterValueItemW {
        pub name: *mut u16,
        pub value: PdhFmtCounterValue,
    }

    type PdhOpenQueryWFn = unsafe extern "system" fn(
        data_source: *const u16,
        user_data: usize,
        query: *mut Handle,
    ) -> PdhStatus;
    type PdhAddEnglishCounterWFn = unsafe extern "system" fn(
        query: Handle,
        path: *const u16,
        user_data: usize,
        counter: *mut Handle,
    ) -> PdhStatus;
    type PdhCollectQueryDataFn = unsafe extern "system" fn(query: Handle) -> PdhStatus;
    type PdhGetFormattedCounterArrayWFn = unsafe extern "system" fn(
        counter: Handle,
        format: u32,
        buffer_size: *mut u32,
        item_count: *mut u32,
        item_buffer: *mut PdhFmtCounterValueItemW,
    ) -> PdhStatus;
    type PdhCloseQueryFn = unsafe extern "system" fn(query: Handle) -> PdhStatus;

    struct PdhApi {
        open_query: PdhOpenQueryWFn,
        add_english_counter: PdhAddEnglishCounterWFn,
        collect: PdhCollectQueryDataFn,
        get_array: PdhGetFormattedCounterArrayWFn,
        close_query: PdhCloseQueryFn,
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe fn resolve(module: Handle, name: &[u8]) -> Option<*mut c_void> {
        let ptr = unsafe { GetProcAddress(module, name.as_ptr()) };
        (!ptr.is_null()).then_some(ptr)
    }

    impl PdhApi {
        fn load() -> Option<(Handle, Self)> {
            unsafe {
                let module = LoadLibraryW(wide("pdh.dll").as_ptr());
                if module.is_null() {
                    return None;
                }
                let open_query = resolve(module, b"PdhOpenQueryW\0")?;
                let add_english_counter =
                    resolve(module, b"PdhAddEnglishCounterW\0")?;
                let collect = resolve(module, b"PdhCollectQueryData\0")?;
                let get_array = resolve(module, b"PdhGetFormattedCounterArrayW\0")?;
                let close_query = resolve(module, b"PdhCloseQuery\0")?;
                Some((
                    module,
                    Self {
                        open_query: std::mem::transmute(open_query),
                        add_english_counter: std::mem::transmute(add_english_counter),
                        collect: std::mem::transmute(collect),
                        get_array: std::mem::transmute(get_array),
                        close_query: std::mem::transmute(close_query),
                    },
                ))
            }
        }
    }

    pub struct GpuQuery {
        module: Handle,
        api: PdhApi,
        query: Handle,
        counter: Handle,
    }

    impl GpuQuery {
        pub fn new() -> Option<Self> {
            unsafe {
                let (module, api) = PdhApi::load()?;
                let mut query: Handle = std::ptr::null_mut();
                let mut counter: Handle = std::ptr::null_mut();
                let path = wide("\\GPU Engine(*)\\Utilization Percentage");
                if (api.open_query)(std::ptr::null(), 0, &mut query) != ERROR_SUCCESS {
                    FreeLibrary(module);
                    return None;
                }
                if (api.add_english_counter)(query, path.as_ptr(), 0, &mut counter)
                    != ERROR_SUCCESS
                {
                    let _ = (api.close_query)(query);
                    FreeLibrary(module);
                    return None;
                }
                // Prime the rate counter; the next collection yields a value.
                let _ = (api.collect)(query);
                Some(Self {
                    module,
                    api,
                    query,
                    counter,
                })
            }
        }

        pub fn sample(&mut self) -> Option<f32> {
            unsafe {
                if (self.api.collect)(self.query) != ERROR_SUCCESS {
                    return None;
                }
                let mut size = 0u32;
                let mut count = 0u32;
                let mut status = (self.api.get_array)(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut size,
                    &mut count,
                    std::ptr::null_mut(),
                );
                if status != PDH_MORE_DATA && status != ERROR_SUCCESS {
                    return None;
                }
                if size == 0 || count == 0 {
                    return Some(0.0);
                }
                let words = (size as usize).div_ceil(std::mem::size_of::<u64>());
                let mut buffer: Vec<u64> = vec![0; words];
                status = (self.api.get_array)(
                    self.counter,
                    PDH_FMT_DOUBLE,
                    &mut size,
                    &mut count,
                    buffer.as_mut_ptr().cast::<PdhFmtCounterValueItemW>(),
                );
                if status != ERROR_SUCCESS {
                    return None;
                }
                let items = buffer.as_ptr() as *const PdhFmtCounterValueItemW;
                let mut total = 0.0f32;
                for i in 0..count as usize {
                    let item = &*items.add(i);
                    if item.value.status == ERROR_SUCCESS {
                        let pct = item.value.value.double_value;
                        if pct.is_finite() && pct > 0.0 {
                            total += pct as f32;
                        }
                    }
                }
                Some(total.clamp(0.0, 100.0))
            }
        }
    }

    impl Drop for GpuQuery {
        fn drop(&mut self) {
            unsafe {
                let _ = (self.api.close_query)(self.query);
                FreeLibrary(self.module);
            }
        }
    }
}
