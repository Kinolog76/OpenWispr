use std::fs::File;
use std::io::Write;
use std::path::Path;

fn generate_app_ico(out_path: &Path) -> std::io::Result<()> {
    const SIZE: usize = 64;
    // Generate 64x64 BGRA pixels (bottom-up for ICO BMP)
    let mut bgra = vec![0_u8; SIZE * SIZE * 4];

    let mut set_px = |x: i32, y: i32, r: u8, g: u8, b: u8, a: u8| {
        if x < 0 || y < 0 || x >= SIZE as i32 || y >= SIZE as i32 {
            return;
        }
        // Bottom-up row order for BMP inside ICO
        let row = (SIZE as i32 - 1 - y) as usize;
        let idx = (row * SIZE + x as usize) * 4;
        let sa = a as f32 / 255.0;
        let da = bgra[idx + 3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a > 0.0 {
            let blend = |src: u8, dst: u8| -> u8 {
                ((src as f32 * sa + dst as f32 * da * (1.0 - sa)) / out_a).round() as u8
            };
            bgra[idx] = blend(b, bgra[idx]);
            bgra[idx + 1] = blend(g, bgra[idx + 1]);
            bgra[idx + 2] = blend(r, bgra[idx + 2]);
            bgra[idx + 3] = (out_a * 255.0).round() as u8;
        }
    };

    let cx = 31.5_f32;
    let cy = 31.5_f32;
    let r = 23.0_f32;
    for y in 0..SIZE as i32 {
        for x in 0..SIZE as i32 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= r + 0.5 {
                let aa = (r + 0.5 - dist).clamp(0.0, 1.0);
                set_px(x, y, 46, 204, 113, (255.0 * aa) as u8);
            }
        }
    }

    for y in 17..=41 {
        for x in 25..=39 {
            let rx = (x as f32 - 32.0).abs();
            let in_cap = if y < 24 {
                let dy = 24.0 - y as f32;
                (rx * rx + dy * dy).sqrt() <= 6.5
            } else if y > 34 {
                let dy = y as f32 - 34.0;
                (rx * rx + dy * dy).sqrt() <= 6.5
            } else {
                true
            };
            if in_cap {
                set_px(x, y, 255, 255, 255, 235);
            }
        }
    }
    for y in 40..=51 {
        for x in 30..=34 {
            set_px(x, y, 255, 255, 255, 235);
        }
    }
    for y in 50..=53 {
        for x in 25..=39 {
            set_px(x, y, 255, 255, 255, 235);
        }
    }

    let and_mask = vec![0_u8; (SIZE / 8) * SIZE];
    let dib_size = 40 + bgra.len() + and_mask.len();

    let mut f = File::create(out_path)?;
    // ICONDIR
    f.write_all(&0_u16.to_le_bytes())?;
    f.write_all(&1_u16.to_le_bytes())?;
    f.write_all(&1_u16.to_le_bytes())?;
    // ICONDIRENTRY
    f.write_all(&[SIZE as u8, SIZE as u8, 0, 0])?;
    f.write_all(&1_u16.to_le_bytes())?;
    f.write_all(&32_u16.to_le_bytes())?;
    f.write_all(&(dib_size as u32).to_le_bytes())?;
    f.write_all(&22_u32.to_le_bytes())?;
    // BITMAPINFOHEADER
    f.write_all(&40_u32.to_le_bytes())?;
    f.write_all(&(SIZE as i32).to_le_bytes())?;
    f.write_all(&((SIZE * 2) as i32).to_le_bytes())?;
    f.write_all(&1_u16.to_le_bytes())?;
    f.write_all(&32_u16.to_le_bytes())?;
    f.write_all(&0_u32.to_le_bytes())?;
    f.write_all(&(bgra.len() as u32).to_le_bytes())?;
    f.write_all(&[0_u8; 16])?;
    f.write_all(&bgra)?;
    f.write_all(&and_mask)?;
    Ok(())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let out_dir = Path::new(&std::env::var_os("OUT_DIR").unwrap()).to_path_buf();
        let ico_path = out_dir.join("app.ico");
        generate_app_ico(&ico_path).expect("generate Windows application icon");
        let mut res = winres::WindowsResource::new();
        res.set_icon(&ico_path.to_string_lossy());
        res.compile().expect("compile Windows application resources");
    }
}
