//! Opening the screen, in the mode nearest 60 Hz, with a GL ES 3 context; and the pad.

use std::ffi::c_void;

use crate::{cs, keys, sdl};

pub(crate) struct Pad {
    pub(crate) handle: *mut c_void,
    pub(crate) joystick: *mut c_void,
    pub(crate) name: String,
    /// SDL's joystick button for the bottom, right, left and top face buttons, found from the
    /// kernel's codes; -1 where it is not known.
    pub(crate) faces: [i32; 4],
}

/// A full-screen (or 640x480 windowed) GL ES 3 window, vsynced, switched to the display's mode
/// nearest 60 Hz when full screen (the world steps sixty times a second). Returns the window, its
/// context and the refresh rate of the mode it is in.
pub(crate) fn open_window(
    sdl: &sdl::Sdl,
    windowed: bool,
    said: &mut Vec<String>,
) -> Result<(*mut c_void, *mut c_void, f32), String> {
    let mut desktop = sdl::DisplayMode::zeroed();
    // SAFETY: writes one display mode into `desktop`.
    let have_desktop = unsafe { (sdl.GetDesktopDisplayMode)(0, &raw mut desktop) } == 0;
    let (width, height) = if !windowed && have_desktop && desktop.w > 0 {
        (desktop.w, desktop.h)
    } else {
        (640, 480)
    };
    // SAFETY: GL attributes are plain settings, set before the window is made.
    unsafe {
        (sdl.GL_ResetAttributes)();
        (sdl.GL_SetAttribute)(sdl::GL_CONTEXT_PROFILE_MASK, sdl::GL_CONTEXT_PROFILE_ES);
        (sdl.GL_SetAttribute)(sdl::GL_CONTEXT_MAJOR_VERSION, 3);
        (sdl.GL_SetAttribute)(sdl::GL_CONTEXT_MINOR_VERSION, 0);
        (sdl.GL_SetAttribute)(sdl::GL_RED_SIZE, 8);
        (sdl.GL_SetAttribute)(sdl::GL_GREEN_SIZE, 8);
        (sdl.GL_SetAttribute)(sdl::GL_BLUE_SIZE, 8);
        (sdl.GL_SetAttribute)(sdl::GL_DEPTH_SIZE, 16);
        (sdl.GL_SetAttribute)(sdl::GL_STENCIL_SIZE, 0);
        (sdl.GL_SetAttribute)(sdl::GL_DOUBLEBUFFER, 1);
    }
    let mut flags = sdl::WINDOW_OPENGL | sdl::WINDOW_SHOWN;
    if !windowed {
        flags |= sdl::WINDOW_FULLSCREEN_DESKTOP;
    }
    let title = cs("Treaty");
    // SAFETY: a NUL-terminated title and plain numbers.
    let window = unsafe {
        (sdl.CreateWindow)(
            title.as_ptr(),
            sdl::WINDOWPOS_CENTERED,
            sdl::WINDOWPOS_CENTERED,
            width,
            height,
            flags,
        )
    };
    if window.is_null() {
        // SAFETY: SDL's own message.
        let message = sdl::text(unsafe { (sdl.GetError)() });
        return Err(format!("no window: {message}"));
    }
    // SAFETY: the window was just made with OpenGL.
    let context = unsafe { (sdl.GL_CreateContext)(window) };
    if context.is_null() {
        // SAFETY: SDL's own message, then the window is let go.
        let why = sdl::text(unsafe { (sdl.GetError)() });
        // SAFETY: the window is ours and unused.
        unsafe { (sdl.DestroyWindow)(window) };
        return Err(format!("no OpenGL ES 3 context: {why}"));
    }
    // SAFETY: both were just made.
    unsafe {
        (sdl.GL_MakeCurrent)(window, context);
        (sdl.ShowCursor)(0);
    }
    let mut hz = if have_desktop {
        desktop.refresh_rate as f32
    } else {
        0.0
    };
    if !windowed && have_desktop {
        // The panel's system starts at 58.5 Hz; the world steps sixty times a second, so the mode
        // nearest sixty is taken, as Gameguy takes it.
        let mut best: Option<sdl::DisplayMode> = None;
        // SAFETY: a plain query.
        let n = unsafe { (sdl.GetNumDisplayModes)(0) };
        for m in 0..n {
            let mut mode = sdl::DisplayMode::zeroed();
            // SAFETY: writes one display mode.
            if unsafe { (sdl.GetDisplayMode)(0, m, &raw mut mode) } != 0 {
                continue;
            }
            if mode.w != desktop.w
                || mode.h != desktop.h
                || mode.refresh_rate < 59
                || mode.refresh_rate > 61
            {
                continue;
            }
            if best.is_none_or(|b| (mode.refresh_rate - 60).abs() < (b.refresh_rate - 60).abs()) {
                best = Some(mode);
            }
        }
        if let Some(mode) = best
            && mode.refresh_rate != desktop.refresh_rate
        {
            // SAFETY: the window is ours; the mode was given by SDL.
            let ok = unsafe {
                (sdl.SetWindowDisplayMode)(window, &raw const mode) == 0
                    && (sdl.SetWindowFullscreen)(window, sdl::WINDOW_FULLSCREEN) == 0
            };
            if ok {
                said.push(format!(
                    "display: switched from its {} Hz mode to its {} Hz mode",
                    desktop.refresh_rate, mode.refresh_rate
                ));
                hz = mode.refresh_rate as f32;
            } else {
                // SAFETY: SDL's own message.
                let message = sdl::text(unsafe { (sdl.GetError)() });
                said.push(format!(
                    "display: could not switch to its {} Hz mode: {message}",
                    mode.refresh_rate
                ));
            }
        }
    }
    // SAFETY: a plain setting of the current context.
    unsafe { (sdl.GL_SetSwapInterval)(1) };
    Ok((window, context, hz))
}

/// The first game controller, with its face buttons found by the kernel's codes.
pub(crate) fn open_pad(sdl: &sdl::Sdl, said: &mut Vec<String>) -> Option<Pad> {
    // SAFETY: plain queries and an open by index, as SDL documents.
    let count = unsafe { (sdl.NumJoysticks)() };
    for i in 0..count {
        // SAFETY: as above.
        if unsafe { (sdl.IsGameController)(i) } == 0 {
            continue;
        }
        // SAFETY: as above.
        let handle = unsafe { (sdl.GameControllerOpen)(i) };
        if handle.is_null() {
            continue;
        }
        // SAFETY: the controller was just opened.
        let joystick = unsafe { (sdl.GameControllerGetJoystick)(handle) };
        let name = if joystick.is_null() {
            String::new()
        } else {
            // SAFETY: as above.
            sdl::text(unsafe { (sdl.JoystickName)(joystick) })
        };
        let mut faces = [-1i32; 4];
        if let Ok(text) = std::fs::read_to_string("/proc/bus/input/devices")
            && let Some(codes) = keys::keys_of(&text, &name)
        {
            // SAFETY: as above.
            let buttons = unsafe { (sdl.JoystickNumButtons)(joystick) };
            for (i, code) in [0x130u32, 0x131, 0x134, 0x133].into_iter().enumerate() {
                if let Some(index) = keys::sdl_index(codes, code)
                    && index < buttons
                {
                    faces[i] = index;
                }
            }
        }
        // SAFETY: as above.
        let label = sdl::text(unsafe { (sdl.GameControllerName)(handle) });
        said.push(if faces[0] < 0 && faces[1] < 0 {
            format!("controls: {label}; face buttons by SDL's own names")
        } else {
            format!(
                "controls: {label}; face buttons by the kernel's codes: bottom {}, right {}, left {}, top {}",
                faces[0], faces[1], faces[2], faces[3]
            )
        });
        return Some(Pad {
            handle,
            joystick,
            name,
            faces,
        });
    }
    said.push(format!(
        "controls: no game controller found ({count} joysticks)"
    ));
    None
}
