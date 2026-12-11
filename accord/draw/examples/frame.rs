//! Draws the wheel with two cells lit, a call's ring, a line of text and the bench, headless, and
//! writes the frame as a PNG. Run only as: SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy cargo run
//! -p accord-draw --example frame [OUT.png]
use accord_draw::{BONE, Draw, hud};

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/a1-draw/frame.png".into());
    let config = accord_plat::Config {
        headless: true,
        ..accord_plat::Config::default()
    };
    let plat = accord_plat::Plat::open(&config, Box::new(|_, _| {})).expect("open");
    let mut d = Draw::new(plat.gl(), plat.size()).expect("draw");
    for frame in 0..3 {
        d.begin();
        hud::wheel(&mut d, [190.0, 240.0], 150.0, &[(0, 1.0), (12, 0.5)], 1.0);
        let c = hud::cell_centre([190.0, 240.0], 150.0, 0);
        d.ring(c, 30.0 + 20.0 * frame as f32, 3.0, [0.4, 1.0, 0.4, 0.8]);
        d.text(
            [20.0, 440.0],
            14.0,
            BONE,
            "Treaty, on Accord: lines of light.",
        );
        let rows = [
            hud::Row {
                key: "sound/palette.toml:call.level",
                value: 0.633,
                by_hand: false,
                integer: false,
                boolean: false,
            },
            hud::Row {
                key: "sound/palette.toml:call.ring",
                value: 4.37,
                by_hand: true,
                integer: false,
                boolean: false,
            },
            hud::Row {
                key: "sound/palette.toml:chord.voices",
                value: 8.0,
                by_hand: false,
                integer: true,
                boolean: false,
            },
        ];
        if frame == 2 {
            hud::bench(&mut d, &rows, 1);
        }
        d.end();
    }
    let pixels = d.read_pixels();
    let (w, h) = d.size();
    if let Some(dir) = std::path::Path::new(&out).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let file = std::fs::File::create(&out).expect("png file");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .expect("header")
        .write_image_data(&pixels)
        .expect("image");
    let lit = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[0] > 20 || p[1] > 20 || p[2] > 20)
        .count();
    println!("wrote {out}: {w}x{h}, {lit} pixels lit");
}
