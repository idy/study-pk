//! Study PK · 知识擂台: a same-screen quiz fighting game for two players.

mod capture;
#[cfg(all(target_os = "linux", feature = "gizlet-os"))]
mod evdev;
mod game;
mod gfx;
mod input;
mod rules;

use raylib_sys::{self as ffi, ConfigFlags as F};

const WIDTH: i32 = 640;
const HEIGHT: i32 = 480;

fn main() {
    let device = cfg!(all(target_os = "linux", feature = "gizlet-os"));
    let mut capture = capture::Capture::from_env();
    let title = gfx::cstr("Study PK · 知识擂台");
    unsafe {
        ffi::SetTraceLogLevel(ffi::TraceLogLevel::LOG_WARNING as i32);
        let mut flags = F::FLAG_VSYNC_HINT as u32;
        if !device && capture.is_none() {
            flags |= F::FLAG_WINDOW_RESIZABLE as u32;
        }
        ffi::SetConfigFlags(flags);
        let (w, h) = if device || capture.is_some() { (WIDTH, HEIGHT) } else { (WIDTH * 2, HEIGHT * 2) };
        ffi::InitWindow(w, h, title.as_ptr());
        ffi::SetExitKey(0);
        ffi::SetTargetFPS(60);
        ffi::InitAudioDevice();
    }
    let dir = gfx::app_dir();
    let assets = game::Assets::load(&dir);
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7);
    let mut game = game::Game::new(seed);
    let mut input = input::Input::new();
    let target = unsafe { ffi::LoadRenderTexture(WIDTH, HEIGHT) };
    unsafe { ffi::SetTextureFilter(target.texture, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32) };
    while !unsafe { ffi::WindowShouldClose() } && !game.quit {
        let mut dt = unsafe { ffi::GetFrameTime() }.min(0.05);
        let mut frame = input.poll();
        let mut shot = None;
        let mut done = false;
        if let Some(c) = capture.as_mut() {
            dt = 1.0 / 60.0;
            (frame, shot, done) = c.next(&mut game);
        }
        game.update(&frame, dt, &assets);
        assets.text.begin_frame();
        unsafe {
            ffi::BeginTextureMode(target);
            ffi::ClearBackground(gfx::rgb(0, 0, 0));
            game.draw(&assets);
            ffi::EndTextureMode();
            if let (Some(name), Some(c)) = (shot, capture.as_ref()) {
                let mut img = ffi::LoadImageFromTexture(target.texture);
                ffi::ImageFlipVertical(&mut img);
                let path = c.dir.join(format!("{name}.png"));
                ffi::ExportImage(img, gfx::cstr(&path.to_string_lossy()).as_ptr());
                ffi::UnloadImage(img);
            }
            ffi::BeginDrawing();
            ffi::ClearBackground(gfx::rgb(0, 0, 0));
            let (sw, sh) = (ffi::GetScreenWidth() as f32, ffi::GetScreenHeight() as f32);
            let k = (sw / WIDTH as f32).min(sh / HEIGHT as f32);
            let (dw, dh) = (WIDTH as f32 * k, HEIGHT as f32 * k);
            let src = gfx::rect(0.0, 0.0, WIDTH as f32, -(HEIGHT as f32));
            let dest = gfx::rect((sw - dw) / 2.0, (sh - dh) / 2.0, dw, dh);
            ffi::DrawTexturePro(target.texture, src, dest, gfx::v(0.0, 0.0), 0.0, gfx::WHITE);
            ffi::EndDrawing();
        }
        if done {
            break;
        }
    }
    drop(assets);
    unsafe {
        ffi::UnloadRenderTexture(target);
        ffi::CloseAudioDevice();
        ffi::CloseWindow();
    }
}
