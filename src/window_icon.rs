use winit::window::Icon;

pub fn create_window_icon() -> Option<Icon> {
    const SIZE: u32 = 64;
    let mut rgba = vec![0_u8; (SIZE * SIZE * 4) as usize];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let margin = 2_i32;
            let radius = 15_i32;
            let px = x as i32;
            let py = y as i32;
            let cx = if px < margin + radius {
                margin + radius
            } else if px >= SIZE as i32 - margin - radius {
                SIZE as i32 - margin - radius - 1
            } else {
                px
            };
            let cy = if py < margin + radius {
                margin + radius
            } else if py >= SIZE as i32 - margin - radius {
                SIZE as i32 - margin - radius - 1
            } else {
                py
            };
            let inside = (px - cx).pow(2) + (py - cy).pow(2) <= radius.pow(2);
            if !inside {
                continue;
            }

            let vertical = y as u16;
            let mut color = [
                17_u8.saturating_add((vertical / 8) as u8),
                27_u8.saturating_add((vertical / 5) as u8),
                48_u8.saturating_add((vertical / 3) as u8),
                255,
            ];

            let glyph = ((18..=27).contains(&x) && (15..=47).contains(&y))
                || ((18..=47).contains(&x) && (38..=47).contains(&y));
            if glyph {
                let glow = (x + y) as u8;
                color = [68, 210_u8.saturating_add(glow / 12), 220, 255];
            }

            let offset = ((y * SIZE + x) * 4) as usize;
            rgba[offset..offset + 4].copy_from_slice(&color);
        }
    }

    Icon::from_rgba(rgba, SIZE, SIZE).ok()
}
