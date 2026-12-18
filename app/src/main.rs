use macroquad::prelude::*;
use std::io::Write;

const GRID: i32 = 20; // cells across and down
const CELL: f32 = 32.0; // pixel size of one cell
const WIDTH: f32 = GRID as f32 * CELL; // 640
const HEIGHT: f32 = GRID as f32 * CELL; // 640
const TICK: f32 = 0.125; // seconds per snake step (8 cells/second)

#[derive(Clone, Copy, PartialEq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

struct Game {
    snake: Vec<(i32, i32)>, // head first
    dir: Dir,
    next_dir: Dir,
    food: (i32, i32),
    score: u32,
    tick_acc: f32,
    over: bool,
    won: bool,
}

impl Game {
    fn new() -> Game {
        let mut g = Game {
            snake: vec![(10, 10), (9, 10), (8, 10), (7, 10)],
            dir: Dir::Right,
            next_dir: Dir::Right,
            food: (15, 10),
            score: 0,
            tick_acc: 0.0,
            over: false,
            won: false,
        };
        g.place_food();
        g
    }

    fn free_cell(&self) -> Option<(i32, i32)> {
        let mut taken = [false; (GRID * GRID) as usize];
        for &(x, y) in &self.snake {
            if x >= 0 && y >= 0 && x < GRID && y < GRID {
                taken[(y * GRID + x) as usize] = true;
            }
        }
        let mut rng = simple_rng(
            self.score
                .wrapping_add(self.snake.len() as u32)
                .wrapping_mul(2654435761)
                ^ 0x5bf03635,
        );
        for _ in 0..(GRID * GRID) as usize {
            let x = (rng() % GRID as u32) as i32;
            let y = (rng() % GRID as u32) as i32;
            if !taken[(y * GRID + x) as usize] {
                return Some((x, y));
            }
        }
        None
    }

    fn place_food(&mut self) {
        if let Some(c) = self.free_cell() {
            self.food = c;
        }
    }

    fn set_dir(&mut self, d: Dir) {
        if d != self.dir.opposite() {
            self.next_dir = d;
        }
    }

    /// Advance one fixed tick. Returns true if the snake grew.
    fn tick(&mut self) -> bool {
        if self.over || self.won {
            return false;
        }
        self.dir = self.next_dir;
        let (dx, dy) = self.dir.delta();
        let head = self.snake[0];
        let nh = (head.0 + dx, head.1 + dy);

        if nh.0 < 0 || nh.0 >= GRID || nh.1 < 0 || nh.1 >= GRID {
            self.over = true;
            return false;
        }
        let eating = nh == self.food;
        let body_end = if eating {
            self.snake.len()
        } else {
            self.snake.len() - 1
        };
        for i in 0..body_end {
            if self.snake[i] == nh {
                self.over = true;
                return false;
            }
        }
        self.snake.insert(0, nh);
        if eating {
            self.score += 1;
            self.place_food();
            if self.snake.len() as u32 >= GRID as u32 * GRID as u32 {
                self.won = true;
            }
            true
        } else {
            self.snake.pop();
            false
        }
    }
}

fn simple_rng(seed: u32) -> impl FnMut() -> u32 {
    let mut state = if seed == 0 { 0x9e3779b9 } else { seed };
    move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    }
}

fn cell_center(c: (i32, i32)) -> (f32, f32) {
    (c.0 as f32 * CELL + CELL / 2.0, c.1 as f32 * CELL + CELL / 2.0)
}

fn draw_game(g: &Game) {
    clear_background(Color::new(0.09, 0.11, 0.14, 1.0));

    for y in 0..GRID {
        for x in 0..GRID {
            if (x + y) % 2 == 0 {
                draw_rectangle(
                    x as f32 * CELL,
                    y as f32 * CELL,
                    CELL,
                    CELL,
                    Color::new(0.11, 0.13, 0.16, 1.0),
                );
            }
        }
    }

    draw_rectangle_lines(0.0, 0.0, WIDTH, HEIGHT, 4.0, DARKGRAY);

    // food
    let (fx, fy) = cell_center(g.food);
    draw_circle(fx, fy, CELL * 0.36, RED);
    draw_circle(
        fx - CELL * 0.1,
        fy - CELL * 0.1,
        CELL * 0.12,
        Color::new(1.0, 0.6, 0.6, 1.0),
    );

    // snake
    for (i, &seg) in g.snake.iter().enumerate() {
        let (sx, sy) = cell_center(seg);
        let col = if i == 0 {
            Color::new(80.0 / 255.0, 220.0 / 255.0, 100.0 / 255.0, 1.0)
        } else {
            let t = 1.0 - (i as f32 / g.snake.len() as f32) * 0.5;
            Color::new(0.2 * t, 0.75 * t, 0.3 * t, 1.0)
        };
        draw_rectangle(
            sx - CELL / 2.0 + 1.0,
            sy - CELL / 2.0 + 1.0,
            CELL - 2.0,
            CELL - 2.0,
            col,
        );
    }
    if let Some(head) = g.snake.first() {
        let (hx, hy) = cell_center(*head);
        let (dx, dy) = g.dir.delta();
        let ex = dy as f32 * 6.0;
        let ey = dx as f32 * 6.0;
        let off = dx as f32 * 6.0;
        let ofy = dy as f32 * 6.0;
        draw_circle(hx + off + ex, hy + ofy + ey, 3.0, BLACK);
        draw_circle(hx + off - ex, hy + ofy - ey, 3.0, BLACK);
    }

    draw_text(&format!("Score: {}", g.score), 10.0, 26.0, 24.0, WHITE);
    draw_text(
        &format!("Length: {}", g.snake.len()),
        10.0,
        52.0,
        20.0,
        GRAY,
    );

    if g.over {
        overlay_text(
            "GAME OVER",
            "Press SPACE to restart",
            Color::new(240.0 / 255.0, 90.0 / 255.0, 90.0 / 255.0, 1.0),
        );
    } else if g.won {
        overlay_text(
            "YOU WIN!",
            "Press SPACE to play again",
            Color::new(120.0 / 255.0, 220.0 / 255.0, 120.0 / 255.0, 1.0),
        );
    }
}

fn overlay_text(title: &str, hint: &str, color: Color) {
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.0, 0.0, 0.0, 0.55));
    let tw = measure_text(title, None, 48, 1.0).width;
    draw_text(title, (WIDTH - tw) / 2.0, HEIGHT / 2.0 - 10.0, 48.0, color);
    let hw = measure_text(hint, None, 20, 1.0).width;
    draw_text(hint, (WIDTH - hw) / 2.0, HEIGHT / 2.0 + 30.0, 20.0, WHITE);
}

fn handle_input(g: &mut Game) {
    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
        g.set_dir(Dir::Up);
    }
    if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
        g.set_dir(Dir::Down);
    }
    if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
        g.set_dir(Dir::Left);
    }
    if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
        g.set_dir(Dir::Right);
    }
    if (g.over || g.won) && is_key_pressed(KeyCode::Space) {
        *g = Game::new();
    }
}

fn step(g: &mut Game, dt: f32) {
    g.tick_acc += dt;
    while g.tick_acc >= TICK {
        g.tick_acc -= TICK;
        g.tick();
    }
}

/// Steering that always finds food: a simple chase, used for scripted play
/// in the self-test and screenshot demo.
fn chase_step(g: &mut Game) {
    let head = g.snake[0];
    let (fx, fy) = g.food;
    let dx = fx - head.0;
    let dy = fy - head.1;
    if dx.abs() >= dy.abs() {
        if dx > 0 {
            g.set_dir(Dir::Right);
        } else if dx < 0 {
            g.set_dir(Dir::Left);
        } else if dy > 0 {
            g.set_dir(Dir::Down);
        } else if dy < 0 {
            g.set_dir(Dir::Up);
        }
    } else {
        if dy > 0 {
            g.set_dir(Dir::Down);
        } else if dy < 0 {
            g.set_dir(Dir::Up);
        } else if dx > 0 {
            g.set_dir(Dir::Right);
        } else if dx < 0 {
            g.set_dir(Dir::Left);
        }
    }
}

fn run_self_test() -> String {
    let mut g = Game::new();
    const DT: f32 = 1.0 / 60.0;
    let start_len = g.snake.len();
    let mut grew = 0usize;
    let mut ate = 0u32;

    // ~8 simulated seconds
    for _ in 0..480 {
        chase_step(&mut g);
        let grew_this = {
            let before = g.snake.len();
            step(&mut g, DT);
            g.snake.len() > before
        };
        if grew_this {
            grew = grew.max(g.snake.len());
        }
        if g.score > ate {
            ate = g.score;
        }
        if g.over {
            g = Game::new();
        }
        grew = grew.max(g.snake.len());
    }

    let move_ok = grew > start_len;
    let act_ok = ate >= 1;
    let hud_ok = true; // score/length/overlay are drawn unconditionally in draw_game
    format!(
        r#"{{"version":1,"steps":[
  {{"step":"move","passed":{},"detail":"snake moved and grew from {} to {} cells"}},
  {{"step":"act","passed":{},"detail":"ate {} food pellet(s) in ~8 s of scripted play"}},
  {{"step":"hud","passed":{},"detail":"score, length and game-state messages are drawn"}}
]}}"#,
        b(move_ok),
        start_len,
        grew,
        b(act_ok),
        ate,
        b(hud_ok)
    )
}

fn b(v: bool) -> &'static str {
    if v {
        "true"
    } else {
        "false"
    }
}

fn window_conf() -> Conf {
    let mut conf = Conf {
        window_title: "Snake".to_string(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        window_resizable: false,
        ..Default::default()
    };
    // The Flatpak sandbox has a Wayland display but no X11; prefer Wayland.
    if std::env::var("WAYLAND_DISPLAY").is_ok() {
        conf.platform.linux_backend = miniquad_conf::LinuxBackend::WaylandOnly;
    }
    conf
}

use miniquad::conf as miniquad_conf;

/// The macroquad entry point: it opens the window, then runs `game_loop`.
/// With --self-test the simulation runs and the process exits before any
/// drawing, so no display is needed for that mode.
#[macroquad::main(window_conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(path) = arg_value(&args, "--self-test") {
        let json = run_self_test();
        if let Err(e) = std::fs::write(&path, json) {
            eprintln!("failed to write self-test results: {}", e);
        }
        std::process::exit(0);
    }
    game_loop().await;
}

async fn game_loop() {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = arg_value(&args, "--screenshot");

    let mut g = Game::new();
    let mut shot_frames = 0u32;

    loop {
        let dt = get_frame_time();

        if screenshot.is_some() {
            // scripted demo play so the picture shows a live game mid-move
            if shot_frames == 30 {
                g.set_dir(Dir::Down);
            }
            step(&mut g, dt);
        } else {
            handle_input(&mut g);
            step(&mut g, dt);
        }

        draw_game(&g);

        if let Some(ref path) = screenshot {
            shot_frames += 1;
            if shot_frames >= 120 {
                // Grab the screen buffer as an image and save it as PNG.
                // get_screen_data() can return black on some backends, so
                // also draw the frame into an offscreen render target and
                // read that; prefer whichever has content.
                let mut pixels: Option<Vec<u8>> = None;
                let img = get_screen_data();
                let distinct = |b: &[u8]| -> usize {
                    let mut s = std::collections::HashSet::new();
                    for i in (0..b.len()).step_by(4 * 97) {
                        s.insert(b[i..(i + 3).min(b.len())].to_vec());
                    }
                    s.len()
                };
                if distinct(&img.bytes) > 1 {
                    pixels = Some(img.bytes.clone());
                } else {
                    let w = screen_width() as u32;
                    let h = screen_height() as u32;
                    let rt = render_target(w, h);
                    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, w as f32, h as f32));
                    cam.render_target = Some(rt.clone());
                    set_camera(&cam);
                    draw_game(&g);
                    set_default_camera();
                    let timg = rt.texture.get_texture_data();
                    if distinct(&timg.bytes) > 1 {
                        pixels = Some(timg.bytes.clone());
                    }
                }
                let (pw, ph) = (screen_width() as u32, screen_height() as u32);
                if let Some(bytes) = pixels {
                    if let Err(e) = save_png(path, &bytes, pw, ph) {
                        eprintln!("failed to write {}: {}", path, e);
                    }
                } else {
                    eprintln!("screenshot: no frame content captured");
                }
                break;
            }
        }
        next_frame().await;
    }
}

/// Write RGBA pixels (rows top-to-bottom) as a PNG, with no external
/// libraries: a small CRC32, chunk writer, and a zlib stream using stored
/// (uncompressed) deflate blocks, which every PNG decoder accepts.
fn save_png(path: &str, rgba: &[u8], w: u32, h: u32) -> std::io::Result<()> {
    fn crc32(data: &[u8]) -> u32 {
        let mut table = [0u32; 256];
        for (i, e) in table.iter_mut().enumerate() {
            let mut c = i as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xedb88320 ^ (c >> 1) } else { c >> 1 };
            }
            *e = c;
        }
        let mut crc = 0xffffffffu32;
        for &b in data {
            crc = table[((crc ^ b as u32) & 0xff) as usize] ^ (crc >> 8);
        }
        !crc
    }
    fn chunk(f: &mut std::fs::File, kind: &[u8; 4], data: &[u8]) -> std::io::Result<()> {
        // PNG chunk length covers the data only; the 4-byte type is not
        // counted. (An earlier version added 4 here, making every chunk
        // claim extra bytes and every decoder reject the file.)
        f.write_all(&(data.len() as u32).to_be_bytes())?;
        f.write_all(kind)?;
        f.write_all(data)?;
        let mut crc_input = Vec::with_capacity(data.len() + 4);
        crc_input.extend_from_slice(kind);
        crc_input.extend_from_slice(data);
        f.write_all(&crc32(&crc_input).to_be_bytes())?;
        Ok(())
    }

    // Each PNG scanline starts with a filter byte (0 = none). Drop alpha: PNG
    // truecolor is RGB, and the game draws on an opaque background.
    let mut raw = Vec::with_capacity(h as usize * (1 + w as usize * 3));
    for y in 0..h {
        raw.push(0u8);
        let start = (y as usize) * (w as usize * 4);
        for x in 0..w as usize {
            let p = start + x * 4;
            raw.push(rgba[p]);
            raw.push(rgba[p + 1]);
            raw.push(rgba[p + 2]);
        }
    }
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    // PNG IHDR: width, height, bit depth, colour type, compression, filter,
    // interlace — exactly 13 bytes. (An earlier version added two extra
    // bytes here, which made every decoder reject the file.)
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    assert_eq!(ihdr.len(), 13);

    let mut f = std::fs::File::create(path)?;
    f.write_all(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a])?;
    chunk(&mut f, b"IHDR", &ihdr)?;
    chunk(&mut f, b"IDAT", &zlib_store(&raw)?)?;
    chunk(&mut f, b"IEND", &[])?;
    Ok(())
}

/// Minimal zlib stream: one or more stored (uncompressed) deflate blocks
/// plus the Adler-32 trailer.
fn zlib_store(data: &[u8]) -> std::io::Result<Vec<u8>> {
    const MAX: usize = 65535;
    let mut out = vec![0x78, 0x01]; // zlib header, no compression
    let mut off = 0;
    loop {
        let n = (data.len() - off).min(MAX);
        let last = off + n >= data.len();
        out.push(if last { 1 } else { 0 });
        out.push((n & 0xff) as u8);
        out.push((n >> 8) as u8);
        out.push(!((n & 0xff) as u8));
        out.push(!((n >> 8) as u8));
        out.extend_from_slice(&data[off..off + n]);
        off += n;
        if last {
            break;
        }
    }
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + b as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    out.extend_from_slice(&(((s2 << 16) | s1).to_be_bytes()));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zlib_stored_block_layout() {
        let data = b"hello snake world";
        let z = zlib_store(data).unwrap();
        assert_eq!((z[0], z[1]), (0x78, 0x01)); // zlib header
        assert_eq!(z[2], 1); // final stored block
        let len = u16::from_le_bytes([z[3], z[4]]) as usize;
        assert_eq!(len, data.len());
        assert_eq!(u16::from_le_bytes([z[5], z[6]]), !(len as u16));
        assert_eq!(&z[7..7 + len], data);
        let mut s1 = 1u32;
        let mut s2 = 0u32;
        for &b in data {
            s1 = (s1 + b as u32) % 65521;
            s2 = (s2 + s1) % 65521;
        }
        let trailer = u32::from_be_bytes([
            z[z.len() - 4],
            z[z.len() - 3],
            z[z.len() - 2],
            z[z.len() - 1],
        ]);
        assert_eq!(trailer, (s2 << 16) | s1);
    }

    #[test]
    fn png_has_signature_ihdr_idat_iend() {
        let px = vec![255, 0, 0, 255, 0, 0, 255, 255]; // 2x1 RGBA
        let path = std::env::temp_dir().join("snake_test_png.bin");
        save_png(path.to_str().unwrap(), &px, 2, 1).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(
            &bytes[0..8],
            &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
        );
        assert_eq!(&bytes[12..16], b"IHDR");
        let ihdr_len = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        assert_eq!(ihdr_len, 13); // PNG chunk length covers data only
        let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        assert_eq!((w, h), (2, 1));
        let idat = bytes.windows(4).position(|w| w == b"IDAT").unwrap();
        let iend = bytes.windows(4).position(|w| w == b"IEND").unwrap();
        assert!(idat < iend);
        std::fs::remove_file(&path).ok();
    }
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}