//! Opens the machine headless, clears the offscreen screen to a colour, reads one pixel back and
//! prints it. Run only as: SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy cargo run -p accord-plat
//! --example headless
use glow::HasContext;

fn main() {
    let config = accord_plat::Config {
        headless: true,
        ..accord_plat::Config::default()
    };
    let mut plat = match accord_plat::Plat::open(&config, Box::new(|_, _| {})) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("could not open: {e}");
            std::process::exit(1);
        }
    };
    for line in &plat.said {
        println!("{line}");
    }
    let gl = plat.gl();
    let mut pixel = [0u8; 4];
    // SAFETY: the context is current; the pixel buffer is four bytes, one RGBA pixel.
    unsafe {
        gl.clear_color(0.25, 0.5, 0.75, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        gl.read_pixels(
            0,
            0,
            1,
            1,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelPackData::Slice(Some(&mut pixel)),
        );
    }
    let input = plat.poll();
    plat.present();
    println!(
        "size {:?}, pixel {:?}, quit {}",
        plat.size(),
        pixel,
        input.quit
    );
}
