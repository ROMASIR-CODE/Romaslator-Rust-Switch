//! Live WASAPI audio-session control and output endpoint enumeration.
//!
//! Romaslator writes the core's own high-quality audio settings into the launch
//! INI (Cubeb/WASAPI by default), and uses the Windows audio session API to
//! change volume and mute on the already-running core process without a restart.

#[cfg(windows)]
mod win {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Guid {
        pub data1: u32,
        pub data2: u16,
        pub data3: u16,
        pub data4: [u8; 8],
    }

    impl Guid {
        pub const fn new(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Self {
            Self { data1, data2, data3, data4 }
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct PropKey {
        pub fmtid: Guid,
        pub pid: u32,
    }

    /// Win64 layout: first union (16), vt/reserved (12), padding (4), second union (16).
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct PropVariant {
        pub head: [u64; 2],
        pub vt: u16,
        pub reserved1: u16,
        pub reserved2: u32,
        pub reserved3: u32,
        pub value: [u64; 2],
    }

    #[link(name = "ole32")]
    extern "system" {
        pub fn CoInitializeEx(pv_reserved: *mut c_void, dw_co_init: u32) -> i32;
        pub fn CoUninitialize();
        pub fn CoCreateInstance(
            rclsid: *const Guid,
            punk_outer: *mut c_void,
            dw_cls_ctx: u32,
            riid: *const Guid,
            ppv: *mut *mut c_void,
        ) -> i32;
        pub fn CoTaskMemFree(pv: *mut c_void);
    }

    const CLSCTX_ALL: u32 = 0x17;
    const COINIT_MULTITHREADED: u32 = 0x0;
    const E_RENDER: u32 = 0;
    const E_MULTIMEDIA: u32 = 1;
    const DEVICE_STATE_ACTIVE: u32 = 0x1;
    const STGM_READ: u32 = 0;
    const VT_LPWSTR: u16 = 31;
    const RPC_E_CHANGED_MODE: i32 = 0x8001_0106_u32 as i32;

    const CLSID_MM_DEVICE_ENUMERATOR: Guid = Guid::new(
        0xBCDE0395, 0xE52F, 0x467C,
        [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E],
    );
    const IID_IMM_DEVICE_ENUMERATOR: Guid = Guid::new(
        0xA95664D2, 0x9614, 0x4F35,
        [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6],
    );
    const IID_IAUDIO_SESSION_MANAGER2: Guid = Guid::new(
        0x77AA99A0, 0x1BD6, 0x484F,
        [0x8B, 0xC7, 0x2C, 0x65, 0x4C, 0x9A, 0x9B, 0x6F],
    );
    const IID_IAUDIO_SESSION_CONTROL2: Guid = Guid::new(
        0xBFB7FF88, 0x7239, 0x4FC9,
        [0x8F, 0xA2, 0x07, 0xC9, 0x50, 0xBE, 0x9C, 0x6D],
    );
    const IID_ISIMPLE_AUDIO_VOLUME: Guid = Guid::new(
        0x87CE5498, 0x68D6, 0x44E5,
        [0x92, 0x15, 0x6D, 0xA4, 0x7E, 0xF8, 0x83, 0xD8],
    );
    const PKEY_DEVICE_FRIENDLY_NAME: PropKey = PropKey {
        fmtid: Guid::new(
            0xA45C254E, 0xDF1C, 0x4EFD,
            [0x80, 0x20, 0x67, 0xD1, 0x46, 0xA8, 0x50, 0xE0],
        ),
        pid: 14,
    };

    macro_rules! vcall {
        ($obj:expr, $idx:expr $(, $arg:expr => $ty:ty)* ; $ret:ty) => {{
            type FnPtr = unsafe extern "system" fn(*mut c_void $(, $ty)*) -> $ret;
            let vtbl = *(($obj) as *const *const *const c_void);
            let func: FnPtr = std::mem::transmute(*vtbl.add($idx));
            func($obj $(, $arg)*)
        }};
    }

    struct ComGuard {
        ptr: *mut c_void,
    }

    impl ComGuard {
        unsafe fn release(&mut self) {
            if !self.ptr.is_null() {
                vcall!(self.ptr, 2; u32);
                self.ptr = std::ptr::null_mut();
            }
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            unsafe { self.release() };
        }
    }

    /// COM is initialised per thread; `CoUninitialize` must only run when this
    /// call actually changed the thread's initialisation state.
    struct ComInit {
        owned: bool,
    }

    impl ComInit {
        fn enter() -> Option<Self> {
            let hr = unsafe { CoInitializeEx(std::ptr::null_mut(), COINIT_MULTITHREADED) };
            if hr == 0 || hr == 1 {
                Some(Self { owned: true })
            } else if hr == RPC_E_CHANGED_MODE {
                // COM already active on this thread in a different mode.
                Some(Self { owned: false })
            } else {
                None
            }
        }
    }

    impl Drop for ComInit {
        fn drop(&mut self) {
            if self.owned {
                unsafe { CoUninitialize() };
            }
        }
    }

    unsafe fn wide_from_ptr(ptr: *const u16) -> Option<String> {
        if ptr.is_null() {
            return None;
        }
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len = len.saturating_add(1);
            if len > 1024 {
                break;
            }
        }
        Some(String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len)))
    }

    fn enumerator() -> Option<ComGuard> {
        let mut raw: *mut c_void = std::ptr::null_mut();
        let hr = unsafe {
            CoCreateInstance(
                &CLSID_MM_DEVICE_ENUMERATOR,
                std::ptr::null_mut(),
                CLSCTX_ALL,
                &IID_IMM_DEVICE_ENUMERATOR,
                &mut raw,
            )
        };
        (hr >= 0 && !raw.is_null()).then_some(ComGuard { ptr: raw })
    }

    fn default_render_device(enm: &ComGuard) -> Option<ComGuard> {
        let mut raw: *mut c_void = std::ptr::null_mut();
        let hr = unsafe {
            vcall!(enm.ptr, 4, E_RENDER => u32, E_MULTIMEDIA => u32, &mut raw => *mut *mut c_void; i32)
        };
        (hr >= 0 && !raw.is_null()).then_some(ComGuard { ptr: raw })
    }

    fn query(raw: *mut c_void, iid: &Guid) -> Option<ComGuard> {
        let mut out: *mut c_void = std::ptr::null_mut();
        let hr = unsafe {
            vcall!(raw, 0, iid as *const Guid => *const Guid, &mut out => *mut *mut c_void; i32)
        };
        (hr >= 0 && !out.is_null()).then_some(ComGuard { ptr: out })
    }

    /// Set the WASAPI session volume/mute for exactly one process. Returns true
    /// once at least one matching session was updated.
    pub fn set_process_volume(pid: u32, volume: f32, muted: bool) -> bool {
        let Some(_com) = ComInit::enter() else { return false };
        let Some(enm) = enumerator() else { return false };
        let Some(device) = default_render_device(&enm) else { return false };
        let mut mgr: *mut c_void = std::ptr::null_mut();
        let hr = unsafe {
            vcall!(
                device.ptr, 3,
                &IID_IAUDIO_SESSION_MANAGER2 as *const Guid => *const Guid,
                CLSCTX_ALL => u32,
                std::ptr::null_mut() => *mut c_void,
                &mut mgr => *mut *mut c_void; i32
            )
        };
        if hr < 0 || mgr.is_null() {
            return false;
        }
        let mgr = ComGuard { ptr: mgr };
        let mut sessions: *mut c_void = std::ptr::null_mut();
        let hr = unsafe { vcall!(mgr.ptr, 5, &mut sessions => *mut *mut c_void; i32) };
        if hr < 0 || sessions.is_null() {
            return false;
        }
        let sessions = ComGuard { ptr: sessions };
        let mut count = 0i32;
        let hr = unsafe { vcall!(sessions.ptr, 3, &mut count => *mut i32; i32) };
        if hr < 0 {
            return false;
        }
        let level = volume.clamp(0.0, 100.0) / 100.0;
        let mute_flag = i32::from(muted || level <= 0.0);
        let mut updated = false;
        for idx in 0..count.min(256) {
            let mut ctrl: *mut c_void = std::ptr::null_mut();
            let hr = unsafe {
                vcall!(sessions.ptr, 4, idx => i32, &mut ctrl => *mut *mut c_void; i32)
            };
            if hr < 0 || ctrl.is_null() {
                continue;
            }
            let ctrl = ComGuard { ptr: ctrl };
            let Some(ctrl2) = query(ctrl.ptr, &IID_IAUDIO_SESSION_CONTROL2) else { continue };
            let mut owner = 0u32;
            let hr = unsafe { vcall!(ctrl2.ptr, 14, &mut owner => *mut u32; i32) };
            if hr < 0 || owner != pid {
                continue;
            }
            let Some(vol) = query(ctrl.ptr, &IID_ISIMPLE_AUDIO_VOLUME) else { continue };
            unsafe {
                vcall!(vol.ptr, 3, level => f32, std::ptr::null::<Guid>() => *const Guid; i32);
                vcall!(vol.ptr, 5, mute_flag => i32, std::ptr::null::<Guid>() => *const Guid; i32);
            }
            updated = true;
        }
        updated
    }

    /// Friendly names of active render endpoints, matching what Cubeb/WASAPI
    /// accepts in `[Audio] output_device`.
    pub fn output_devices() -> Vec<String> {
        let Some(_com) = ComInit::enter() else { return Vec::new() };
        let Some(enm) = enumerator() else { return Vec::new() };
        let mut collection: *mut c_void = std::ptr::null_mut();
        let hr = unsafe {
            vcall!(enm.ptr, 3, E_RENDER => u32, DEVICE_STATE_ACTIVE => u32, &mut collection => *mut *mut c_void; i32)
        };
        if hr < 0 || collection.is_null() {
            return Vec::new();
        }
        let collection = ComGuard { ptr: collection };
        let mut count = 0u32;
        let hr = unsafe { vcall!(collection.ptr, 3, &mut count => *mut u32; i32) };
        if hr < 0 {
            return Vec::new();
        }
        let mut names = Vec::new();
        for idx in 0..count.min(64) {
            let mut dev: *mut c_void = std::ptr::null_mut();
            let hr = unsafe {
                vcall!(collection.ptr, 4, idx => u32, &mut dev => *mut *mut c_void; i32)
            };
            if hr < 0 || dev.is_null() {
                continue;
            }
            let dev = ComGuard { ptr: dev };
            let mut store: *mut c_void = std::ptr::null_mut();
            let hr = unsafe {
                vcall!(dev.ptr, 4, STGM_READ => u32, &mut store => *mut *mut c_void; i32)
            };
            if hr < 0 || store.is_null() {
                continue;
            }
            let store = ComGuard { ptr: store };
            let mut pv: PropVariant = unsafe { std::mem::zeroed() };
            let hr = unsafe {
                vcall!(store.ptr, 5,
                    &PKEY_DEVICE_FRIENDLY_NAME as *const PropKey => *const PropKey,
                    &mut pv => *mut PropVariant; i32)
            };
            if hr >= 0 && pv.vt == VT_LPWSTR {
                let ptr = pv.value[0] as *const u16;
                if let Some(name) = unsafe { wide_from_ptr(ptr) } {
                    if !name.is_empty() && !names.contains(&name) {
                        names.push(name);
                    }
                }
                unsafe { CoTaskMemFree(ptr as *mut c_void) };
            }
        }
        names
    }
}

#[cfg(windows)]
pub fn set_process_volume(pid: u32, volume: f32, muted: bool) -> bool {
    win::set_process_volume(pid, volume, muted)
}

#[cfg(not(windows))]
pub fn set_process_volume(_pid: u32, _volume: f32, _muted: bool) -> bool {
    false
}

#[cfg(windows)]
pub fn output_devices() -> Vec<String> {
    win::output_devices()
}

#[cfg(not(windows))]
pub fn output_devices() -> Vec<String> {
    Vec::new()
}
