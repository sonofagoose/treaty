//! SDL2, loaded at run time with `dlopen`, so the program links nothing but the C library and runs
//! on whatever SDL2 and graphics driver the handheld's system ships (as Gameguy's
//! `game/src/plat/plat.zig` does). Only what Accord calls is here.

#![allow(non_snake_case)]

use std::ffi::{c_char, c_int, c_void};

use libloading::Library;

pub const INIT_AUDIO: u32 = 0x10;
pub const INIT_VIDEO: u32 = 0x20;
pub const INIT_JOYSTICK: u32 = 0x200;
pub const INIT_GAMECONTROLLER: u32 = 0x2000;
pub const INIT_EVENTS: u32 = 0x4000;

pub const GL_RED_SIZE: c_int = 0;
pub const GL_GREEN_SIZE: c_int = 1;
pub const GL_BLUE_SIZE: c_int = 2;
pub const GL_DOUBLEBUFFER: c_int = 5;
pub const GL_DEPTH_SIZE: c_int = 6;
pub const GL_STENCIL_SIZE: c_int = 7;
pub const GL_CONTEXT_MAJOR_VERSION: c_int = 17;
pub const GL_CONTEXT_MINOR_VERSION: c_int = 18;
pub const GL_CONTEXT_PROFILE_MASK: c_int = 21;
pub const GL_CONTEXT_PROFILE_ES: c_int = 4;

pub const WINDOW_FULLSCREEN: u32 = 0x1;
pub const WINDOW_OPENGL: u32 = 0x2;
pub const WINDOW_SHOWN: u32 = 0x4;
pub const WINDOW_FULLSCREEN_DESKTOP: u32 = 0x1001;
pub const WINDOWPOS_CENTERED: c_int = 0x2FFF_0000;

pub const EVENT_QUIT: u32 = 0x100;

pub const AUDIO_F32SYS: u16 = 0x8120;
pub const AUDIO_ALLOW_SAMPLES_CHANGE: c_int = 0x8;

pub const BUTTON_A: c_int = 0;
pub const BUTTON_B: c_int = 1;
pub const BUTTON_X: c_int = 2;
pub const BUTTON_Y: c_int = 3;
pub const BUTTON_BACK: c_int = 4;
pub const BUTTON_START: c_int = 6;
pub const BUTTON_LEFTSTICK: c_int = 7;
pub const BUTTON_RIGHTSTICK: c_int = 8;
pub const BUTTON_LEFTSHOULDER: c_int = 9;
pub const BUTTON_RIGHTSHOULDER: c_int = 10;
pub const BUTTON_DPAD_UP: c_int = 11;
pub const BUTTON_DPAD_DOWN: c_int = 12;
pub const BUTTON_DPAD_LEFT: c_int = 13;
pub const BUTTON_DPAD_RIGHT: c_int = 14;

pub const AXIS_LEFTX: c_int = 0;
pub const AXIS_LEFTY: c_int = 1;
pub const AXIS_RIGHTX: c_int = 2;
pub const AXIS_RIGHTY: c_int = 3;
pub const AXIS_TRIGGERLEFT: c_int = 4;
pub const AXIS_TRIGGERRIGHT: c_int = 5;

/// SDL's display mode.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisplayMode {
    pub format: u32,
    pub w: c_int,
    pub h: c_int,
    pub refresh_rate: c_int,
    pub driverdata: *mut c_void,
}

impl DisplayMode {
    pub fn zeroed() -> DisplayMode {
        DisplayMode {
            format: 0,
            w: 0,
            h: 0,
            refresh_rate: 0,
            driverdata: std::ptr::null_mut(),
        }
    }
}

pub type AudioCallback = Option<unsafe extern "C" fn(*mut c_void, *mut u8, c_int)>;

/// SDL's audio spec.
#[repr(C)]
pub struct AudioSpec {
    pub freq: c_int,
    pub format: u16,
    pub channels: u8,
    pub silence: u8,
    pub samples: u16,
    pub padding: u16,
    pub size: u32,
    pub callback: AudioCallback,
    pub userdata: *mut c_void,
}

/// SDL's event: 56 bytes, of which Accord reads only the type.
#[repr(C, align(8))]
pub struct Event {
    pub kind: u32,
    rest: [u8; 52],
}

impl Event {
    pub fn zeroed() -> Event {
        Event {
            kind: 0,
            rest: [0; 52],
        }
    }
}

macro_rules! sdl_functions {
    ($($name:ident : fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        /// The SDL2 functions Accord calls, found by name in the library.
        pub struct Sdl {
            _lib: Library,
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
        }

        impl Sdl {
            /// Loads SDL2 and finds every function, or says which is missing.
            pub fn load() -> Result<Sdl, String> {
                // SAFETY: loading SDL2 runs its initialisers, which only set up SDL itself. It is
                // the system's own library, loaded by name as Gameguy loads it.
                let lib = unsafe { Library::new("libSDL2-2.0.so.0") }
                    // SAFETY: as above, under the name some systems give it.
                    .or_else(|_| unsafe { Library::new("libSDL2.so") })
                    .map_err(|e| format!("SDL2 not found: {e}"))?;
                $(
                    // SAFETY: SDL2's headers give the function this C signature, and the pointer
                    // is used only while `_lib` keeps the library loaded.
                    let $name = unsafe {
                        *lib.get::<unsafe extern "C" fn($($arg),*) $(-> $ret)?>(
                            concat!("SDL_", stringify!($name), "\0").as_bytes(),
                        )
                        .map_err(|e| format!("SDL2 is missing SDL_{}: {e}", stringify!($name)))?
                    };
                )*
                Ok(Sdl { _lib: lib, $($name,)* })
            }
        }
    };
}

sdl_functions! {
    Init: fn(u32) -> c_int;
    SetHint: fn(*const c_char, *const c_char) -> c_int;
    Quit: fn();
    GetError: fn() -> *const c_char;
    GL_SetAttribute: fn(c_int, c_int) -> c_int;
    GL_ResetAttributes: fn();
    CreateWindow: fn(*const c_char, c_int, c_int, c_int, c_int, u32) -> *mut c_void;
    DestroyWindow: fn(*mut c_void);
    GL_CreateContext: fn(*mut c_void) -> *mut c_void;
    GL_DeleteContext: fn(*mut c_void);
    GL_MakeCurrent: fn(*mut c_void, *mut c_void) -> c_int;
    GL_SetSwapInterval: fn(c_int) -> c_int;
    GL_SwapWindow: fn(*mut c_void);
    GL_GetProcAddress: fn(*const c_char) -> *mut c_void;
    GL_GetDrawableSize: fn(*mut c_void, *mut c_int, *mut c_int);
    GetDesktopDisplayMode: fn(c_int, *mut DisplayMode) -> c_int;
    GetNumDisplayModes: fn(c_int) -> c_int;
    GetDisplayMode: fn(c_int, c_int, *mut DisplayMode) -> c_int;
    SetWindowDisplayMode: fn(*mut c_void, *const DisplayMode) -> c_int;
    SetWindowFullscreen: fn(*mut c_void, u32) -> c_int;
    ShowCursor: fn(c_int) -> c_int;
    PollEvent: fn(*mut Event) -> c_int;
    GetKeyboardState: fn(*mut c_int) -> *const u8;
    OpenAudioDevice: fn(*const c_char, c_int, *const AudioSpec, *mut AudioSpec, c_int) -> u32;
    PauseAudioDevice: fn(u32, c_int);
    CloseAudioDevice: fn(u32);
    GetCurrentAudioDriver: fn() -> *const c_char;
    GetCurrentVideoDriver: fn() -> *const c_char;
    NumJoysticks: fn() -> c_int;
    IsGameController: fn(c_int) -> c_int;
    GameControllerOpen: fn(c_int) -> *mut c_void;
    GameControllerClose: fn(*mut c_void);
    GameControllerName: fn(*mut c_void) -> *const c_char;
    GameControllerGetButton: fn(*mut c_void, c_int) -> u8;
    GameControllerGetAxis: fn(*mut c_void, c_int) -> i16;
    GameControllerGetJoystick: fn(*mut c_void) -> *mut c_void;
    JoystickName: fn(*mut c_void) -> *const c_char;
    JoystickGetButton: fn(*mut c_void, c_int) -> u8;
    JoystickNumButtons: fn(*mut c_void) -> c_int;
}

/// A C string from SDL as Rust text; empty for a null pointer.
pub fn text(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    // SAFETY: SDL returns null or a pointer to a NUL-terminated string it keeps alive.
    unsafe { std::ffi::CStr::from_ptr(p) }
        .to_string_lossy()
        .into_owned()
}
