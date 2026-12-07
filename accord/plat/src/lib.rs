//! The machine, as Accord meets it: SDL2 loaded at run time, the screen and its switch to the mode
//! nearest 60 Hz, a GL ES 3 context, the pad and the keyboard, the jack, and the sound thread whose
//! count of samples is the game's only clock. Carried from Gameguy's `game/src/plat/` and the parts
//! of `game/src/dark.zig` that open the screen and the sound. Later it moves into the console
//! repository, `../handy`, as the crate the synth shares, and SDL goes.

mod jack;
mod keys;
mod presses;
mod sdl;

use std::ffi::{CStr, CString, c_int, c_void};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Instant;

pub use jack::Path;
pub use presses::{Edge, Presses};

/// Seconds on the monotonic clock, the one the kernel stamps presses with.
pub fn now() -> f64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: clock_gettime writes one timespec, which `ts` is.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut ts) };
    ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9
}

/// A set of buttons, a bit to a button. The face buttons are named by where they sit, never by the
/// letters printed on them (on the R36S: bottom B, right A, left Y, top X).
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Hash)]
pub struct Buttons(pub u32);

impl Buttons {
    /// No button.
    pub const NONE: Buttons = Buttons(0);
    /// The bottom face button (printed B): jump; in a menu, back.
    pub const BOTTOM: Buttons = Buttons(1);
    /// The right face button (printed A): dash; in a menu, keep.
    pub const RIGHT: Buttons = Buttons(1 << 1);
    /// The left face button (printed Y): strike.
    pub const LEFT: Buttons = Buttons(1 << 2);
    /// The top face button (printed X): take hold.
    pub const TOP: Buttons = Buttons(1 << 3);
    pub const L1: Buttons = Buttons(1 << 4);
    pub const L2: Buttons = Buttons(1 << 5);
    pub const R1: Buttons = Buttons(1 << 6);
    pub const R2: Buttons = Buttons(1 << 7);
    pub const L3: Buttons = Buttons(1 << 8);
    pub const R3: Buttons = Buttons(1 << 9);
    pub const DPAD_UP: Buttons = Buttons(1 << 10);
    pub const DPAD_DOWN: Buttons = Buttons(1 << 11);
    pub const DPAD_LEFT: Buttons = Buttons(1 << 12);
    pub const DPAD_RIGHT: Buttons = Buttons(1 << 13);
    pub const START: Buttons = Buttons(1 << 14);
    pub const SELECT: Buttons = Buttons(1 << 15);

    /// Every button of `b` is in this set.
    pub fn has(self, b: Buttons) -> bool {
        b.0 != 0 && self.0 & b.0 == b.0
    }

    /// The buttons in this set and not in `b`.
    pub fn without(self, b: Buttons) -> Buttons {
        Buttons(self.0 & !b.0)
    }

    /// The name of a single button, as the bench and the logs say it.
    pub fn name(self) -> &'static str {
        const NAMES: [&str; 16] = [
            "bottom",
            "right",
            "left",
            "top",
            "L1",
            "L2",
            "R1",
            "R2",
            "L3",
            "R3",
            "up",
            "down",
            "dpad-left",
            "dpad-right",
            "start",
            "select",
        ];
        if self.0.count_ones() == 1 {
            NAMES[self.0.trailing_zeros() as usize]
        } else {
            "?"
        }
    }

    /// A single button by its name, as scripted hands write it.
    pub fn named(name: &str) -> Option<Buttons> {
        (0..16)
            .map(|i| Buttons(1 << i))
            .find(|b| b.name().eq_ignore_ascii_case(name))
    }
}

impl std::ops::BitOr for Buttons {
    type Output = Buttons;
    fn bitor(self, b: Buttons) -> Buttons {
        Buttons(self.0 | b.0)
    }
}

impl std::ops::BitOrAssign for Buttons {
    fn bitor_assign(&mut self, b: Buttons) {
        self.0 |= b.0;
    }
}

/// The hands at one look.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    /// What is held now.
    pub held: Buttons,
    /// What went down since the last look.
    pub pressed: Buttons,
    /// What came up since the last look.
    pub released: Buttons,
    /// The left stick, each axis from -1 to 1, down and right positive.
    pub left: [f32; 2],
    /// The right stick.
    pub right: [f32; 2],
    /// The window was closed, or Select and Start were held half a second.
    pub quit: bool,
}

/// How to open the machine.
#[derive(Clone, Debug)]
pub struct Config {
    /// No window, no sound device, no pad: an offscreen screen for frame dumps.
    pub headless: bool,
    /// A 640 by 480 window on a laptop, instead of the whole screen.
    pub windowed: bool,
    /// Samples a second: 48,000.
    pub rate: u32,
    /// Frames in a sound buffer: 128 (2.67 ms at 48 kHz), as Gameguy asks.
    pub audio_frames: u32,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            headless: false,
            windowed: false,
            rate: 48_000,
            audio_frames: 128,
        }
    }
}

/// What fills each sound buffer, on the sound thread: an interleaved stereo buffer and the sample
/// count at its first frame.
pub type Fill = Box<dyn FnMut(&mut [f32], u64) + Send + 'static>;

struct AudioState {
    fill: Fill,
    played: Arc<AtomicU64>,
    slowest_us: Arc<AtomicU32>,
    realtime: i32,
}

unsafe extern "C" fn audio_callback(user: *mut c_void, stream: *mut u8, len: c_int) {
    // SAFETY: `user` is the AudioState that Plat keeps boxed until it has closed the device, and SDL
    // calls this from one thread at a time.
    let state = unsafe { &mut *user.cast::<AudioState>() };
    if state.realtime < 0 {
        // SAFETY: sched_param is plain data; zero is a valid value of every field.
        let mut param: libc::sched_param = unsafe { std::mem::zeroed() };
        param.sched_priority = 30;
        // SAFETY: asks for real-time priority for this thread (0); the parameter outlives the call.
        state.realtime = i32::from(
            unsafe { libc::sched_setscheduler(0, libc::SCHED_FIFO, &raw const param) } == 0,
        );
    }
    let began = now();
    let floats = usize::try_from(len).unwrap_or(0) / 4;
    // SAFETY: SDL hands `len` bytes of 32-bit float samples, aligned for f32, for this call only.
    let out = unsafe { std::slice::from_raw_parts_mut(stream.cast::<f32>(), floats) };
    let first = state.played.load(Ordering::Relaxed);
    (state.fill)(out, first);
    state
        .played
        .store(first + (floats / 2) as u64, Ordering::Release);
    let us = ((now() - began) * 1e6) as u32;
    if us > state.slowest_us.load(Ordering::Relaxed) {
        state.slowest_us.store(us, Ordering::Relaxed);
    }
}

struct Pad {
    handle: *mut c_void,
    joystick: *mut c_void,
    name: String,
    /// SDL's joystick button for the bottom, right, left and top face buttons, found from the
    /// kernel's codes; -1 where it is not known.
    faces: [i32; 4],
}

#[derive(Default)]
struct FrameClock {
    began: Option<Instant>,
    last_swap: Option<Instant>,
    since: Option<Instant>,
    intervals: f64,
    work: f64,
    work_most: f64,
    n: u32,
}

/// The machine, open.
pub struct Plat {
    sdl: sdl::Sdl,
    window: *mut c_void,
    context: *mut c_void,
    gl: Arc<glow::Context>,
    size: (u32, u32),
    pad: Option<Pad>,
    audio: u32,
    audio_state: Option<Box<AudioState>>,
    played: Arc<AtomicU64>,
    slowest_us: Arc<AtomicU32>,
    jack: jack::Jack,
    before: Buttons,
    quit_hold: u32,
    screen_hz: f32,
    clock: FrameClock,
    /// What opening found, line by line, for the log.
    pub said: Vec<String>,
}

fn cs(s: &str) -> CString {
    CString::new(s).unwrap_or_default()
}

impl Plat {
    /// Opens the screen (offscreen when headless), a GL ES 3 context, the pad and the sound device,
    /// whose buffers `fill` fills on the sound thread. Headless opens no sound device and never
    /// calls `fill`.
    pub fn open(config: &Config, fill: Fill) -> Result<Plat, String> {
        let sdl = sdl::Sdl::load()?;
        let mut said = Vec::new();
        let hint = |name: &str, value: &str| {
            // SAFETY: two NUL-terminated strings that live across the call.
            unsafe { (sdl.SetHint)(cs(name).as_ptr(), cs(value).as_ptr()) };
        };
        if config.headless {
            hint("SDL_VIDEODRIVER", "offscreen");
            hint("SDL_AUDIODRIVER", "dummy");
        }
        hint("SDL_GAMECONTROLLER_USE_BUTTON_LABELS", "0");
        let flags = if config.headless {
            sdl::INIT_VIDEO | sdl::INIT_EVENTS
        } else {
            sdl::INIT_VIDEO
                | sdl::INIT_AUDIO
                | sdl::INIT_JOYSTICK
                | sdl::INIT_GAMECONTROLLER
                | sdl::INIT_EVENTS
        };
        // SAFETY: SDL_Init with known flags, once, before any other SDL call but hints.
        if unsafe { (sdl.Init)(flags) } != 0 {
            // SAFETY: GetError returns SDL's own last message.
            return Err(format!(
                "SDL_Init: {}",
                sdl::text(unsafe { (sdl.GetError)() })
            ));
        }
        let windowed = config.windowed || config.headless;
        let (window, context, screen_hz) = open_window(&sdl, windowed, &mut said)?;
        // SAFETY: the context is current on this thread, and SDL returns its GL functions by name.
        let gl = unsafe {
            glow::Context::from_loader_function_cstr(|name: &CStr| {
                (sdl.GL_GetProcAddress)(name.as_ptr()).cast_const()
            })
        };
        let (mut w, mut h) = (0, 0);
        // SAFETY: writes two ints, which live across the call.
        unsafe { (sdl.GL_GetDrawableSize)(window, &raw mut w, &raw mut h) };
        {
            use glow::HasContext;
            // SAFETY: plain queries of the current context.
            let (renderer, version) = unsafe {
                (
                    gl.get_parameter_string(glow::RENDERER),
                    gl.get_parameter_string(glow::VERSION),
                )
            };
            // SAFETY: SDL's own string.
            let driver = sdl::text(unsafe { (sdl.GetCurrentVideoDriver)() });
            said.push(format!("video: {driver}, {w}x{h}, {renderer} / {version}"));
        }
        let pad = if config.headless {
            None
        } else {
            open_pad(&sdl, &mut said)
        };
        let played = Arc::new(AtomicU64::new(0));
        let slowest_us = Arc::new(AtomicU32::new(0));
        let mut plat = Plat {
            sdl,
            window,
            context,
            gl: Arc::new(gl),
            size: (w.max(1) as u32, h.max(1) as u32),
            pad,
            audio: 0,
            audio_state: None,
            played,
            slowest_us,
            jack: jack::Jack::open(),
            before: Buttons::NONE,
            quit_hold: 0,
            screen_hz,
            clock: FrameClock::default(),
            said,
        };
        if !config.headless {
            plat.open_audio(config, fill);
        }
        Ok(plat)
    }

    fn open_audio(&mut self, config: &Config, fill: Fill) {
        let mut state = Box::new(AudioState {
            fill,
            played: Arc::clone(&self.played),
            slowest_us: Arc::clone(&self.slowest_us),
            realtime: -1,
        });
        let want = sdl::AudioSpec {
            freq: config.rate as c_int,
            format: sdl::AUDIO_F32SYS,
            channels: 2,
            silence: 0,
            samples: config.audio_frames as u16,
            padding: 0,
            size: 0,
            callback: Some(audio_callback),
            userdata: (&raw mut *state).cast(),
        };
        let mut have = sdl::AudioSpec {
            callback: None,
            userdata: std::ptr::null_mut(),
            ..want
        };
        // SAFETY: both specs live across the call; the callback's state is boxed and kept in self
        // until the device is closed.
        let device = unsafe {
            (self.sdl.OpenAudioDevice)(
                std::ptr::null(),
                0,
                &raw const want,
                &raw mut have,
                sdl::AUDIO_ALLOW_SAMPLES_CHANGE,
            )
        };
        if device == 0 {
            // SAFETY: SDL's own message.
            self.said.push(format!(
                "sound: none ({})",
                sdl::text(unsafe { (self.sdl.GetError)() })
            ));
            return;
        }
        // SAFETY: SDL's own string.
        let driver = sdl::text(unsafe { (self.sdl.GetCurrentAudioDriver)() });
        self.said.push(format!(
            "sound: {driver}, {} Hz, {} channels, {}-frame buffer ({:.2} ms)",
            have.freq,
            have.channels,
            have.samples,
            f64::from(have.samples) / f64::from(have.freq.max(1)) * 1000.0
        ));
        self.audio = device;
        self.audio_state = Some(state);
        // SAFETY: starts the device just opened.
        unsafe { (self.sdl.PauseAudioDevice)(device, 0) };
    }

    /// The GL ES 3 context, current on this thread.
    pub fn gl(&self) -> Arc<glow::Context> {
        Arc::clone(&self.gl)
    }

    /// The screen's size in pixels.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// The refresh rate of the mode the screen is in, in hertz (0 when unknown).
    pub fn screen_hz(&self) -> f32 {
        self.screen_hz
    }

    /// Frames handed to the sound device so far: the game's only clock.
    pub fn samples_played(&self) -> u64 {
        self.played.load(Ordering::Acquire)
    }

    /// The slowest sound buffer so far, in microseconds, and whether the sound thread got
    /// real-time priority.
    pub fn sound_health(&self) -> (u32, bool) {
        let realtime = self.audio_state.as_ref().is_some_and(|s| s.realtime == 1);
        (self.slowest_us.load(Ordering::Relaxed), realtime)
    }

    /// Whether headphones are in (the codec's playback path is HP).
    pub fn jack(&self) -> bool {
        self.jack.path() == Path::Headphones
    }

    /// The pad's shoulders and face buttons straight from the kernel, for the sound thread, when
    /// the pad's event device can be opened (on the handheld); None on a laptop.
    pub fn presses(&self) -> Option<Presses> {
        Presses::open(&self.pad.as_ref()?.name)
    }

    /// Looks at the hands.
    pub fn poll(&mut self) -> Input {
        self.clock.began = Some(Instant::now());
        let mut quit = false;
        let mut event = sdl::Event::zeroed();
        // SAFETY: writes one event into `event`, which is SDL_Event's size and alignment.
        while unsafe { (self.sdl.PollEvent)(&raw mut event) } != 0 {
            if event.kind == sdl::EVENT_QUIT {
                quit = true;
            }
        }
        let mut held = Buttons::NONE;
        let mut left = [0.0f32; 2];
        let mut right = [0.0f32; 2];
        if let Some(pad) = &self.pad {
            let button = |b: c_int| -> bool {
                // SAFETY: the controller is open for as long as self.
                unsafe { (self.sdl.GameControllerGetButton)(pad.handle, b) != 0 }
            };
            let axis = |a: c_int| -> i16 {
                // SAFETY: as above.
                unsafe { (self.sdl.GameControllerGetAxis)(pad.handle, a) }
            };
            for (b, bit) in [
                (sdl::BUTTON_LEFTSHOULDER, Buttons::L1),
                (sdl::BUTTON_RIGHTSHOULDER, Buttons::R1),
                (sdl::BUTTON_LEFTSTICK, Buttons::L3),
                (sdl::BUTTON_RIGHTSTICK, Buttons::R3),
                (sdl::BUTTON_DPAD_UP, Buttons::DPAD_UP),
                (sdl::BUTTON_DPAD_DOWN, Buttons::DPAD_DOWN),
                (sdl::BUTTON_DPAD_LEFT, Buttons::DPAD_LEFT),
                (sdl::BUTTON_DPAD_RIGHT, Buttons::DPAD_RIGHT),
                (sdl::BUTTON_START, Buttons::START),
                (sdl::BUTTON_BACK, Buttons::SELECT),
            ] {
                if button(b) {
                    held |= bit;
                }
            }
            // the face buttons by where they are, by the kernel's codes; else SDL's own names,
            // which are by position too
            for (i, (bit, fallback)) in [
                (Buttons::BOTTOM, sdl::BUTTON_A),
                (Buttons::RIGHT, sdl::BUTTON_B),
                (Buttons::LEFT, sdl::BUTTON_X),
                (Buttons::TOP, sdl::BUTTON_Y),
            ]
            .into_iter()
            .enumerate()
            {
                let raw = pad.faces[i];
                let down = if raw >= 0 && !pad.joystick.is_null() {
                    // SAFETY: the joystick belongs to the open controller.
                    unsafe { (self.sdl.JoystickGetButton)(pad.joystick, raw) != 0 }
                } else {
                    button(fallback)
                };
                if down {
                    held |= bit;
                }
            }
            if axis(sdl::AXIS_TRIGGERLEFT) > 16000 {
                held |= Buttons::L2;
            }
            if axis(sdl::AXIS_TRIGGERRIGHT) > 16000 {
                held |= Buttons::R2;
            }
            let stick = |a: c_int| (f32::from(axis(a)) / 32767.0).clamp(-1.0, 1.0);
            left = [stick(sdl::AXIS_LEFTX), stick(sdl::AXIS_LEFTY)];
            right = [stick(sdl::AXIS_RIGHTX), stick(sdl::AXIS_RIGHTY)];
        }
        self.keyboard(&mut held, &mut left, &mut right);
        let pressed = held.without(self.before);
        let released = self.before.without(held);
        self.before = held;
        if held.has(Buttons::SELECT | Buttons::START) {
            self.quit_hold += 1;
        } else {
            self.quit_hold = 0;
        }
        if self.quit_hold > 30 {
            quit = true;
        }
        Input {
            held,
            pressed,
            released,
            left,
            right,
            quit,
        }
    }

    /// Gameguy's keys, for playing on a laptop.
    fn keyboard(&self, held: &mut Buttons, left: &mut [f32; 2], right: &mut [f32; 2]) {
        let mut n: c_int = 0;
        // SAFETY: SDL returns its own array of n key states, alive while SDL is.
        let state = unsafe { (self.sdl.GetKeyboardState)(&raw mut n) };
        if state.is_null() || n <= 0 {
            return;
        }
        // SAFETY: as above: n bytes at `state`.
        let keys = unsafe { std::slice::from_raw_parts(state, n as usize) };
        let down = |code: usize| keys.get(code).is_some_and(|&k| k != 0);
        for (code, bit) in [
            (8, Buttons::R1),                       // E: call
            (21, Buttons::R2),                      // R: sing
            (20, Buttons::L1),                      // Q
            (29, Buttons::L2),                      // Z
            (44, Buttons::BOTTOM),                  // space: jump
            (225, Buttons::RIGHT),                  // left shift: dash
            (229, Buttons::RIGHT),                  // right shift
            (9, Buttons::LEFT),                     // F: strike
            (10, Buttons::TOP),                     // G: take hold
            (43, Buttons::START),                   // tab
            (42, Buttons::SELECT),                  // backspace
            (41, Buttons::SELECT | Buttons::START), // escape: both, to quit
            (30, Buttons::DPAD_UP),                 // 1
            (31, Buttons::DPAD_DOWN),               // 2
            (32, Buttons::DPAD_LEFT),               // 3
            (33, Buttons::DPAD_RIGHT),              // 4
            (23, Buttons::R3),                      // T
        ] {
            if down(code) {
                *held |= bit;
            }
        }
        let pair = |plus: usize, minus: usize| {
            f32::from(u8::from(down(plus))) - f32::from(u8::from(down(minus)))
        };
        if left[0] == 0.0 && left[1] == 0.0 {
            *left = [pair(7, 4), pair(22, 26)]; // D and A, S and W
        }
        if right[0] == 0.0 && right[1] == 0.0 {
            *right = [pair(79, 80), pair(81, 82)]; // the arrows
        }
    }

    /// Shows the frame drawn, waiting for the screen.
    pub fn present(&mut self) {
        let before = Instant::now();
        if let Some(began) = self.clock.began {
            let work = before.duration_since(began).as_secs_f64();
            self.clock.work += work;
            self.clock.work_most = self.clock.work_most.max(work);
        }
        // SAFETY: the window and its context are open for as long as self.
        unsafe { (self.sdl.GL_SwapWindow)(self.window) };
        let after = Instant::now();
        if let Some(last) = self.clock.last_swap {
            self.clock.intervals += after.duration_since(last).as_secs_f64();
            self.clock.n += 1;
        }
        self.clock.last_swap = Some(after);
        if self.clock.since.is_none() {
            self.clock.since = Some(after);
        }
    }

    /// About every five seconds, how the screen kept time: "the screen: a frame shown every X ms",
    /// as Gameguy logs it, and the work in a frame.
    pub fn frame_report(&mut self) -> Option<String> {
        let since = self.clock.since?;
        if since.elapsed().as_secs_f64() < 5.0 || self.clock.n == 0 {
            return None;
        }
        let n = f64::from(self.clock.n);
        let line = format!(
            "the screen: a frame shown every {:.2} ms on average over {} frames; the work in a frame {:.2} ms on average, {:.2} ms at most",
            self.clock.intervals / n * 1000.0,
            self.clock.n,
            self.clock.work / n * 1000.0,
            self.clock.work_most * 1000.0
        );
        self.clock = FrameClock {
            last_swap: self.clock.last_swap,
            since: Some(Instant::now()),
            ..FrameClock::default()
        };
        Some(line)
    }
}

impl Drop for Plat {
    fn drop(&mut self) {
        // SAFETY: closes what open made, in reverse; closing the audio device waits for its
        // callback to return, after which its state may be dropped.
        unsafe {
            if self.audio != 0 {
                (self.sdl.CloseAudioDevice)(self.audio);
            }
            if let Some(pad) = &self.pad {
                (self.sdl.GameControllerClose)(pad.handle);
            }
            (self.sdl.GL_DeleteContext)(self.context);
            (self.sdl.DestroyWindow)(self.window);
            (self.sdl.Quit)();
        }
        self.audio_state = None;
    }
}

/// A full-screen (or 640x480 windowed) GL ES 3 window, vsynced, switched to the display's mode
/// nearest 60 Hz when full screen (the world steps sixty times a second). Returns the window, its
/// context and the refresh rate of the mode it is in.
fn open_window(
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
        return Err(format!(
            "no window: {}",
            sdl::text(unsafe { (sdl.GetError)() })
        ));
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
        if let Some(mode) = best {
            if mode.refresh_rate != desktop.refresh_rate {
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
                    said.push(format!(
                        "display: could not switch to its {} Hz mode: {}",
                        mode.refresh_rate,
                        sdl::text(unsafe { (sdl.GetError)() })
                    ));
                }
            }
        }
    }
    // SAFETY: a plain setting of the current context.
    unsafe { (sdl.GL_SetSwapInterval)(1) };
    Ok((window, context, hz))
}

/// The first game controller, with its face buttons found by the kernel's codes.
fn open_pad(sdl: &sdl::Sdl, said: &mut Vec<String>) -> Option<Pad> {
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
        if let Ok(text) = std::fs::read_to_string("/proc/bus/input/devices") {
            if let Some(codes) = keys::keys_of(&text, &name) {
                // SAFETY: as above.
                let buttons = unsafe { (sdl.JoystickNumButtons)(joystick) };
                for (i, code) in [0x130u32, 0x131, 0x134, 0x133].into_iter().enumerate() {
                    if let Some(index) = keys::sdl_index(codes, code) {
                        if index < buttons {
                            faces[i] = index;
                        }
                    }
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
