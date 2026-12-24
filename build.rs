use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() != "windows" {
        return;
    }

    let output_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
    let icon_path = output_dir.join("lumabrowser.ico");
    if let Err(err) = write_icon(&icon_path) {
        panic!("Could not generate the LumaBrowser icon: {err}");
    }

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(icon_path.to_str().expect("icon path is valid UTF-8"));
    resource.set("FileDescription", "LumaBrowser - Lightweight Web Browser");
    resource.set("ProductName", "LumaBrowser");
    resource.set("ProductVersion", env!("CARGO_PKG_VERSION"));
    resource.set("OriginalFilename", "LumaBrowser.exe");
    resource
        .compile()
        .expect("Could not embed the LumaBrowser Windows icon and version metadata");
}

fn write_icon(path: &std::path::Path) -> std::io::Result<()> {
    const WIDTH: u32 = 64;
    const HEIGHT: u32 = 64;
    const XOR_SIZE: usize = (WIDTH * HEIGHT * 4) as usize;
    const MASK_STRIDE: usize = ((WIDTH as usize + 31) / 32) * 4;
    const MASK_SIZE: usize = MASK_STRIDE * HEIGHT as usize;
    const DIB_SIZE: usize = 40 + XOR_SIZE + MASK_SIZE;
    const IMAGE_OFFSET: u32 = 22;
    const IMAGE_SIZE: u32 = DIB_SIZE as u32;

    let mut bytes = Vec::with_capacity(IMAGE_OFFSET as usize + DIB_SIZE);
    push_u16(&mut bytes, 0);
    push_u16(&mut bytes, 1);
    push_u16(&mut bytes, 1);

    bytes.push(WIDTH as u8);
    bytes.push(HEIGHT as u8);
    bytes.push(0);
    bytes.push(0);
    push_u16(&mut bytes, 1);
    push_u16(&mut bytes, 32);
    push_u32(&mut bytes, IMAGE_SIZE);
    push_u32(&mut bytes, IMAGE_OFFSET);

    push_u32(&mut bytes, 40);
    push_u32(&mut bytes, WIDTH);
    push_u32(&mut bytes, HEIGHT * 2);
    push_u16(&mut bytes, 1);
    push_u16(&mut bytes, 32);
    push_u32(&mut bytes, 0);
    push_u32(&mut bytes, XOR_SIZE as u32);
    push_u32(&mut bytes, 0);
    push_u32(&mut bytes, 0);
    push_u32(&mut bytes, 0);
    push_u32(&mut bytes, 0);

    for y in (0..HEIGHT).rev() {
        for x in 0..WIDTH {
            let inside = inside_rounded_rect(x, y);
            if !inside {
                bytes.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            let shade = (y / 5) as u8;
            let mut red = 17_u8.saturating_add(shade);
            let mut green = 28_u8.saturating_add(shade.saturating_mul(2));
            let mut blue = 49_u8.saturating_add(shade.saturating_mul(3));

            let is_l = ((18..=27).contains(&x) && (15..=47).contains(&y))
                || ((18..=47).contains(&x) && (38..=47).contains(&y));
            if is_l {
                red = 69;
                green = 218;
                blue = 224;
            }

            bytes.extend_from_slice(&[blue, green, red, 255]);
        }
    }

    bytes.resize(bytes.len() + MASK_SIZE, 0);
    fs::write(path, bytes)
}

fn inside_rounded_rect(x: u32, y: u32) -> bool {
    let x = x as i32;
    let y = y as i32;
    let margin = 2_i32;
    let radius = 15_i32;
    let max = 63 - margin;

    let nearest_x = if x < margin + radius {
        margin + radius
    } else if x > max - radius {
        max - radius
    } else {
        x
    };
    let nearest_y = if y < margin + radius {
        margin + radius
    } else if y > max - radius {
        max - radius
    } else {
        y
    };

    (x - nearest_x).pow(2) + (y - nearest_y).pow(2) <= radius.pow(2)
}

fn push_u16(output: &mut Vec<u8>, value: u16) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(output: &mut Vec<u8>, value: u32) {
    output.extend_from_slice(&value.to_le_bytes());
}
