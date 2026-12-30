// ARGB pixels shared by the executable and both tray states.
pub fn pixels(pending: bool) -> [u32; 1024] {
    let mut pixels = [0u32; 1024];
    for y in 0..32 {
        for x in 0..32 {
            let dx = (x as f32 - 15.5).abs();
            let dy = (y as f32 - 15.5).abs();
            if (dx - 9.).max(0.).powi(2) + (dy - 9.).max(0.).powi(2) > 46. {
                continue;
            }
            let (u, v) = (x as i32, y as i32);
            let bolt = if v <= 17 {
                u >= 20 - v * 2 / 3 && u <= 22 - v / 4
            } else {
                u >= 17 - v / 5 && u <= 34 - v * 4 / 5
            };
            pixels[y * 32 + x] = if pending && x > 20 && y > 20 {
                0xffffac37
            } else if (4..=28).contains(&v) && bolt {
                0xffddff80
            } else {
                0xff394dd1
            };
        }
    }
    pixels
}
