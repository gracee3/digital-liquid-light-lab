use liquid_light_core::{
    FixedStepAccumulator, FixedStepConfig, QualityProfile, WorldConfig, load_toml,
};
use liquid_light_gpu::GpuContext;
use liquid_light_instrument::{DiscreteAction, InstrumentSample, PointerAccumulator, Vec3};
use liquid_light_render::Renderer;
use liquid_light_sim::{AnalyticPreviewBackend, InteractivePlateBackend, SimulationBackend};
use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};
use tracing::{error, info, warn};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, KeyEvent, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{WindowAttributes, WindowId},
};

struct Assets {
    profile: QualityProfile,
    scene: WorldConfig,
}
fn load_assets(root: &Path) -> Result<Assets, String> {
    let scene: WorldConfig =
        load_toml(&root.join("scenes/bootstrap.toml")).map_err(|e| e.to_string())?;
    let profile: QualityProfile =
        load_toml(&root.join(format!("profiles/{}.toml", scene.quality_profile)))
            .map_err(|e| e.to_string())?;
    let _: liquid_light_core::MaterialConfig =
        load_toml(&root.join(format!("materials/{}.toml", scene.material)))
            .map_err(|e| e.to_string())?;
    Ok(Assets { profile, scene })
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Preview {
    Analytic,
    Plate,
}
struct Options {
    root: PathBuf,
    frames: Option<u64>,
    max_fps: u32,
    preview: Preview,
}
fn args() -> Result<Options, String> {
    let mut root = std::env::var_os("LIQUID_LIGHT_ASSET_ROOT")
        .map_or_else(|| PathBuf::from("assets"), PathBuf::from);
    let mut frames = None;
    let mut max_fps = 30;
    let mut preview = Preview::Plate;
    let mut a = std::env::args().skip(1);
    while let Some(arg) = a.next() {
        match arg.as_str() {
            "--asset-root" => root = PathBuf::from(a.next().ok_or("--asset-root requires a path")?),
            "--exit-after-frames" => {
                frames = Some(
                    a.next()
                        .ok_or("--exit-after-frames requires N")?
                        .parse()
                        .map_err(|_| "frame count must be an integer")?,
                );
            }
            "--max-fps" => {
                max_fps = a
                    .next()
                    .ok_or("--max-fps requires FPS")?
                    .parse()
                    .map_err(|_| "max FPS must be an integer")?;
                if !(1..=240).contains(&max_fps) {
                    return Err("max FPS must be in 1..=240".into());
                }
            }
            "--preview" => {
                preview = match a.next().as_deref() {
                    Some("analytic") => Preview::Analytic,
                    Some("plate") => Preview::Plate,
                    _ => return Err("--preview requires analytic or plate".into()),
                }
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    Ok(Options {
        root,
        frames,
        max_fps,
        preview,
    })
}

struct Running {
    gpu: GpuContext,
    renderer: Renderer,
    simulation: Box<dyn SimulationBackend>,
    clock: FixedStepAccumulator,
    last: Instant,
    held: HashSet<KeyCode>,
    pending_impulse: bool,
    frames: u64,
    started: Instant,
    pointer: PointerAccumulator,
    next_frame: Instant,
}
struct App {
    assets: Assets,
    running: Option<Running>,
    exit_after: Option<u64>,
    preview: Preview,
    frame_period: Duration,
}
impl App {
    fn sample(r: &mut Running, remaining_steps: u32) -> InstrumentSample {
        let x = f32::from(r.held.contains(&KeyCode::ArrowRight) || r.held.contains(&KeyCode::KeyD))
            - f32::from(r.held.contains(&KeyCode::ArrowLeft) || r.held.contains(&KeyCode::KeyA));
        let y = f32::from(r.held.contains(&KeyCode::ArrowUp) || r.held.contains(&KeyCode::KeyW))
            - f32::from(r.held.contains(&KeyCode::ArrowDown) || r.held.contains(&KeyCode::KeyS));
        let mut actions = vec![];
        if std::mem::take(&mut r.pending_impulse) {
            actions.push(DiscreteAction::Impulse { strength: 1. });
        }
        InstrumentSample {
            monotonic_ns: u64::try_from(r.started.elapsed().as_nanos()).unwrap_or(u64::MAX),
            tilt: Vec3 { x, y, z: 1. }.normalized_or_zero(),
            gravity: Vec3 {
                x: 0.,
                y: -1.,
                z: 0.,
            },
            orientation_xyzw: None,
            pressure: None,
            acceleration_m_s2: Vec3::default(),
            angular_velocity_rad_s: Vec3::default(),
            contacts: vec![],
            controls: BTreeMap::new(),
            actions,
            pointer: Some(r.pointer.distribute(remaining_steps)),
        }
        .normalized()
    }
    fn draw(&mut self, event_loop: &ActiveEventLoop) {
        let Some(r) = self.running.as_mut() else {
            return;
        };
        let size = r.gpu.window().inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        let now = Instant::now();
        let schedule = r.clock.push(now.saturating_duration_since(r.last));
        r.last = now;
        if !schedule.discarded.is_zero() {
            warn!(?schedule.discarded,"discarded excessive fixed-step backlog");
        }
        for step_index in 0..schedule.steps {
            let mut input = Self::sample(r, schedule.steps - step_index);
            r.simulation.advance(
                Duration::from_secs_f64(1.0 / f64::from(self.assets.profile.fixed_hz)),
                &mut input,
            );
        }
        let frame = match r.gpu.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
                r.gpu.reconfigure();
                frame
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                r.gpu.reconfigure();
                return;
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                error!("surface lost; exiting so the surface can be recreated on restart");
                event_loop.exit();
                return;
            }
            wgpu::CurrentSurfaceTexture::Timeout => {
                warn!("surface timeout");
                return;
            }
            wgpu::CurrentSurfaceTexture::Occluded => return,
            wgpu::CurrentSurfaceTexture::Validation => {
                error!("surface texture validation failure");
                return;
            }
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        r.renderer.render(
            &r.gpu,
            &view,
            r.simulation.render_state(schedule.interpolation),
        );
        r.gpu.queue.present(frame);
        r.frames += 1;
        r.next_frame = Instant::now() + self.frame_period;
        if r.frames <= 5 {
            info!(frame = r.frames, "presented frame");
        }
        if self.exit_after.is_some_and(|n| r.frames >= n) {
            info!(
                frames = r.frames,
                "smoke frame limit reached; exiting cleanly"
            );
            event_loop.exit();
        }
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.running.is_some() {
            return;
        }
        let window = match event_loop.create_window(
            WindowAttributes::default()
                .with_title("Digital Liquid Light Lab — kinematic plate preview")
                .with_inner_size(PhysicalSize::new(
                    self.assets.profile.output_dimensions[0],
                    self.assets.profile.output_dimensions[1],
                )),
        ) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                error!(%e,"window creation failed");
                event_loop.exit();
                return;
            }
        };
        let gpu = match pollster::block_on(GpuContext::new(window)) {
            Ok(g) => g,
            Err(e) => {
                error!(%e,"GPU initialization failed");
                event_loop.exit();
                return;
            }
        };
        let renderer = Renderer::new(&gpu);
        let step = Duration::from_secs_f64(1.0 / f64::from(self.assets.profile.fixed_hz));
        self.running = Some(Running {
            gpu,
            renderer,
            simulation: match self.preview {
                Preview::Analytic => Box::new(AnalyticPreviewBackend::new(self.assets.scene.seed)),
                Preview::Plate => Box::new(InteractivePlateBackend::new()),
            },
            clock: FixedStepAccumulator::new(FixedStepConfig {
                step,
                max_catch_up_steps: self.assets.profile.max_catch_up_steps,
            }),
            last: Instant::now(),
            held: HashSet::new(),
            pending_impulse: false,
            frames: 0,
            started: Instant::now(),
            pointer: PointerAccumulator::default(),
            next_frame: Instant::now(),
        });
    }
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.running = None;
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(r) = self.running.as_mut() else {
            return;
        };
        if r.gpu.window().id() != id {
            return;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => r.gpu.resize(size),
            WindowEvent::CursorMoved { position, .. } => {
                let size = r.gpu.window().inner_size();
                r.pointer
                    .moved([position.x, position.y], [size.width, size.height]);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => r.pointer.set_primary(state == ElementState::Pressed),
            WindowEvent::CursorLeft { .. } | WindowEvent::Focused(false) => r.pointer.cancel(),
            WindowEvent::RedrawRequested => self.draw(event_loop),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        repeat,
                        ..
                    },
                ..
            } => match (state, code) {
                (ElementState::Pressed, KeyCode::Escape) => event_loop.exit(),
                (ElementState::Pressed, KeyCode::Space) if !repeat => r.pending_impulse = true,
                (ElementState::Pressed, KeyCode::KeyR) if !repeat => {
                    r.simulation.reset(self.assets.scene.seed);
                    r.pointer.cancel();
                    r.clock.reset();
                    r.last = Instant::now();
                }
                (ElementState::Pressed, code) => {
                    r.held.insert(code);
                }
                (ElementState::Released, code) => {
                    r.held.remove(&code);
                }
            },
            _ => {}
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(r) = &self.running {
            let now = Instant::now();
            if now >= r.next_frame {
                r.gpu.window().request_redraw();
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(r.next_frame));
        }
    }
}
fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,wgpu_core=warn,wgpu_hal=warn".into()),
        )
        .init();
    let options = args().unwrap_or_else(|e| {
        eprintln!("error: {e}");
        std::process::exit(2)
    });
    let assets = load_assets(&options.root).unwrap_or_else(|e| {
        eprintln!("asset load failed from {}: {e}", options.root.display());
        std::process::exit(2)
    });
    info!(asset_root=%options.root.display(),scene=%assets.scene.id,profile=%assets.profile.id,preview=?options.preview,max_fps=options.max_fps,"validated editable assets");
    let event_loop = EventLoop::new().expect("event loop");
    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop
        .run_app(&mut App {
            assets,
            running: None,
            exit_after: options.frames,
            preview: options.preview,
            frame_period: Duration::from_secs_f64(1.0 / f64::from(options.max_fps)),
        })
        .expect("event loop failed");
}

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_light_core::MaterialConfig;
    #[test]
    fn every_asset_validates() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for name in [
            "water-like",
            "mineral-oil-like",
            "glycerin-like",
            "impossible-violet",
        ] {
            let _: MaterialConfig =
                load_toml(&root.join(format!("materials/{name}.toml"))).unwrap();
        }
        for name in [
            "desktop-reference",
            "mobile-balanced",
            "desktop-experimental-3d",
        ] {
            let _: QualityProfile = load_toml(&root.join(format!("profiles/{name}.toml"))).unwrap();
        }
        let _: WorldConfig = load_toml(&root.join("scenes/bootstrap.toml")).unwrap();
    }
}
