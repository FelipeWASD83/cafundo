#![windows_subsystem = "windows"]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use cafundo::game::{Game, LIMITS};
use cafundo::sound::Sound;
use cafundo::{ui, update};
use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
use game_ui_kit::Input;

struct App {
    game: Game,
    sound: Option<Sound>,
    last: Instant,
    fullscreen: Option<bool>,
    /// Folder to tell that the window is up, right after an update.
    tell: Option<PathBuf>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let options = self.game.world.save.options.clone();
        let rate = LIMITS[options.limit.min(LIMITS.len() - 1)];
        if rate.is_finite() && rate > 0.0 {
            let due = self.last + Duration::from_secs_f64(1.0 / rate);
            // Windows sleeps in big steps, so the last bit is waited awake.
            if let Some(rest) = due.checked_duration_since(Instant::now() + Duration::from_millis(2)) {
                std::thread::sleep(rest);
            }
            while Instant::now() < due {
                std::hint::spin_loop();
            }
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        if self.fullscreen != Some(options.fullscreen) {
            self.fullscreen = Some(options.fullscreen);
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(options.fullscreen));
        }
        self.game.frame(ui, dt);
        let sounds = std::mem::take(&mut self.game.world.sounds);
        if let Some(s) = &mut self.sound {
            s.master = if ctx.input(|i| i.focused) { options.master } else { 0.0 };
            (s.fx, s.music, s.inside_out) = (options.effects, options.music, self.game.world.scene.inside_out);
            s.update();
            for fx in sounds {
                s.play(fx);
            }
        }
        if let Some(data) = self.tell.take() {
            update::started(&data);
        }
        if self.game.world.quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }

    fn on_exit(&mut self) {
        self.game.world.keep();
        self.game.world.write();
    }
}

/// Keeps two windows from writing the same progress. Lives as long as the program.
fn claim(data: &std::path::Path) -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    let _ = std::fs::create_dir_all(data);
    std::fs::OpenOptions::new().write(true).create(true).truncate(false).share_mode(0).open(data.join("aberto")).ok()
}

/// The game is already open: its window comes to the front instead of a second one.
fn wake_other() {
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow};
    unsafe {
        if let Ok(h) = FindWindowW(None, windows::core::w!("Cafundó")) {
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            let _ = SetForegroundWindow(h);
        }
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = args.first().map(String::as_str);
    if arg == Some("--version") {
        std::process::exit(update::version_code(update::VERSION));
    }
    let progress = std::env::var_os("CAFUNDO_SAVE").map(PathBuf::from).or_else(|| std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Cafundo")));
    let Some(data) = progress else { return Ok(()) };
    if arg == Some("--watch-update") {
        update::watch(&data, args.get(1).and_then(|p| p.parse().ok()).unwrap_or(0));
        return Ok(());
    }
    let after_update = arg == Some("--after-update");
    // Right after an update the old version may still be closing.
    let mut held = None;
    for _ in 0..if after_update { 40 } else { 1 } {
        held = claim(&data);
        if held.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(if after_update { 250 } else { 0 }));
    }
    if held.is_none() {
        wake_other();
        return Ok(());
    }
    if !after_update {
        update::clean(&data);
    }
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = wgpu::Backends::from_env().unwrap_or(wgpu::Backends::VULKAN | wgpu::Backends::DX12);
    setup.power_preference = wgpu::PowerPreference::HighPerformance;
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/icone.png")).unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Cafundó").with_inner_size([1600.0, 900.0]).with_min_inner_size([960.0, 540.0]).with_icon(icon),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: WgpuConfiguration { wgpu_setup: WgpuSetup::CreateNew(setup), ..Default::default() },
        ..Default::default()
    };
    let game = Game::new(Some(&data), Input::new());
    let sound = Sound::new();
    let tell = after_update.then(|| data.clone());
    let done = eframe::run_native(
        "Cafundó",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_fonts(ui::skin::fonts());
            Ok(Box::new(App { game, sound, last: Instant::now(), fullscreen: None, tell }))
        }),
    );
    drop(held);
    done
}
