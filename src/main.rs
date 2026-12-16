//! Study PK · 知识擂台: a same-screen quiz fighting game for two players.
//!
//! Environment:
//! - `STUDY_PK_WINDOW=WxH`: desktop window or capture size (capture defaults to 1024×768).
//! - `STUDY_PK_CAPTURE=DIR`: play a scripted match, save PNG screenshots to DIR, and exit.
//! - `STUDY_PK_CAPTURE_LAYOUT=1`: exercise a long bilingual prompt and answers during capture.

mod capture;
mod game;
mod gfx;
mod input;
mod rules;

use raylib_sys::{self as ffi, ConfigFlags as F};

/// Base 4:3 layout reference size (R36S). The actual window or handheld panel
/// may be any size or aspect ratio; every screen lays out from its real size.
const BASE_WIDTH: i32 = 640;
const BASE_HEIGHT: i32 = 480;
/// Store screenshots are captured at 1024×768 (R36MAX2) by default.
const CAPTURE_WIDTH: i32 = 1024;
const CAPTURE_HEIGHT: i32 = 768;

fn env_size(name: &str) -> Option<(i32, i32)> {
    let v = std::env::var(name).ok()?;
    let (w, h) = v.split_once('x').or_else(|| v.split_once('X'))?;
    let w: i32 = w.trim().parse().ok()?;
    let h: i32 = h.trim().parse().ok()?;
    (w > 0 && h > 0).then_some((w, h))
}

fn main() {
    let device = cfg!(all(target_os = "linux", feature = "gizlet-os"));
    let mut capture = capture::Capture::from_env();
    let asked = env_size("STUDY_PK_WINDOW");
    let title = gfx::cstr("Study PK · 知识擂台");
    let cap_size = capture.as_ref().map(|_| asked.unwrap_or((CAPTURE_WIDTH, CAPTURE_HEIGHT)));

    unsafe {
        ffi::SetTraceLogLevel(if device { ffi::TraceLogLevel::LOG_INFO } else { ffi::TraceLogLevel::LOG_WARNING } as i32);
        let mut flags = if capture.is_some() { 0 } else { F::FLAG_VSYNC_HINT as u32 };
        if !device && capture.is_none() {
            flags |= F::FLAG_WINDOW_RESIZABLE as u32 | F::FLAG_WINDOW_HIGHDPI as u32;
        }
        if capture.is_some() {
            flags |= F::FLAG_WINDOW_HIDDEN as u32;
            #[cfg(target_os = "macos")]
            {
                unsafe extern "C" {
                    fn glfwInitHint(hint: i32, value: i32);
                }
                // Keep scripted captures in the background on macOS.
                const GLFW_COCOA_MENUBAR: i32 = 0x0005_1002;
                glfwInitHint(GLFW_COCOA_MENUBAR, 0);
            }
        }
        ffi::SetConfigFlags(flags);
        let (init_w, init_h) = if device {
            // Open the handheld's DRM display at its own panel size (e.g. 640×480 on R36S,
            // 1024×768 on R36MAX2).
            (0, 0)
        } else if let Some((cw, ch)) = cap_size {
            (cw.min(BASE_WIDTH), ch.min(BASE_HEIGHT))
        } else {
            // Start small so macOS never rejects a window taller than the screen,
            // then size it to fit the current monitor below.
            asked.unwrap_or((BASE_WIDTH, BASE_HEIGHT))
        };
        ffi::InitWindow(init_w, init_h, title.as_ptr());
        if !ffi::IsWindowReady() || ffi::rlGetShaderIdDefault() == 0 {
            eprintln!("study-pk: the display could not be opened");
            std::process::exit(1);
        }
        if device {
            ffi::SetTraceLogLevel(ffi::TraceLogLevel::LOG_WARNING as i32);
        }
        if !device && capture.is_none() {
            ffi::SetWindowMinSize(320, 240);
            if asked.is_none() {
                let m = ffi::GetCurrentMonitor();
                let (mw, mh) = (ffi::GetMonitorWidth(m), ffi::GetMonitorHeight(m));
                if mw > 0 && mh > 0 {
                    let k = ((mw as f32 * 0.85) / BASE_WIDTH as f32)
                        .min((mh as f32 * 0.82) / BASE_HEIGHT as f32)
                        .clamp(1.0, 2.0);
                    let (ww, wh) = ((BASE_WIDTH as f32 * k).round() as i32, (BASE_HEIGHT as f32 * k).round() as i32);
                    ffi::SetWindowSize(ww, wh);
                    ffi::SetWindowPosition((mw - ww) / 2, ((mh - wh) / 2).max(30));
                } else {
                    ffi::SetWindowSize(CAPTURE_WIDTH, CAPTURE_HEIGHT);
                }
            }
        }
        ffi::SetExitKey(0);
        if capture.is_none() {
            ffi::SetTargetFPS(60);
            ffi::InitAudioDevice();
        }
    }

    let dir = gfx::app_dir();
    let assets = game::Assets::load(&dir);
    let seed = if capture.is_some() {
        7
    } else {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(7)
    };
    let mut game = game::Game::new(seed);
    let mut input = input::Input::new();

    // Capture mode renders into an offscreen target of exact requested pixels so
    // screenshots are independent of monitor size and Retina scaling. Interactive
    // runs draw directly to the window/display at its native resolution and DPI.
    let target = cap_size.map(|(cw, ch)| unsafe {
        let rt = ffi::LoadRenderTexture(cw, ch);
        ffi::SetTextureFilter(rt.texture, ffi::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
        rt
    });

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

        let (sw, sh, dpi) = if let Some((cw, ch)) = cap_size {
            (cw as f32, ch as f32, 1.0)
        } else {
            unsafe {
                let sw = ffi::GetScreenWidth().max(1) as f32;
                let sh = ffi::GetScreenHeight().max(1) as f32;
                let dpi = if device { 1.0 } else { ffi::GetWindowScaleDPI().x.max(1.0) };
                (sw, sh, dpi)
            }
        };
        let layout = game::Layout::new(sw, sh);
        assets.text.begin_frame(layout.u, dpi);

        if let Some(rt) = target {
            unsafe {
                ffi::BeginTextureMode(rt);
                ffi::ClearBackground(gfx::rgb(0, 0, 0));
                game.draw(&assets, &layout);
                ffi::EndTextureMode();
                if let (Some(name), Some(c)) = (shot, capture.as_ref()) {
                    let mut img = ffi::LoadImageFromTexture(rt.texture);
                    ffi::ImageFlipVertical(&mut img);
                    ffi::ImageFormat(&mut img, ffi::PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8 as i32);
                    let path = c.dir.join(format!("{name}.png"));
                    ffi::ExportImage(img, gfx::cstr(&path.to_string_lossy()).as_ptr());
                    ffi::UnloadImage(img);
                }
                // Keep the GLFW event loop ticking cleanly while hidden.
                ffi::BeginDrawing();
                ffi::ClearBackground(gfx::rgb(0, 0, 0));
                ffi::EndDrawing();
            }
        } else {
            unsafe {
                ffi::BeginDrawing();
                ffi::ClearBackground(gfx::rgb(0, 0, 0));
                game.draw(&assets, &layout);
                ffi::EndDrawing();
            }
        }

        if done {
            break;
        }
    }

    drop(assets);
    unsafe {
        if let Some(rt) = target {
            ffi::UnloadRenderTexture(rt);
        }
        if capture.is_none() && ffi::IsAudioDeviceReady() {
            ffi::CloseAudioDevice();
        }
        ffi::CloseWindow();
    }
}
