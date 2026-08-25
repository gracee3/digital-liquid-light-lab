use liquid_light_core::{
    FixedStepAccumulator, FixedStepConfig, QualityProfile, WorldConfig, load_toml,
};
use liquid_light_gpu::GpuContext;
use liquid_light_instrument::{DiscreteAction, InstrumentSample, Vec3};
use liquid_light_render::Renderer;
use liquid_light_sim::{AnalyticPreviewBackend, SimulationBackend};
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
    event::{ElementState, KeyEvent, WindowEvent},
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
fn args() -> Result<(PathBuf, Option<u64>), String> {
    let mut root = std::env::var_os("LIQUID_LIGHT_ASSET_ROOT")
        .map_or_else(|| PathBuf::from("assets"), PathBuf::from);
    let mut frames = None;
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
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    Ok((root, frames))
}

struct Running {
    gpu: GpuContext,
    renderer: Renderer,
    simulation: AnalyticPreviewBackend,
    clock: FixedStepAccumulator,
    last: Instant,
    held: HashSet<KeyCode>,
    pending_impulse: bool,
    frames: u64,
    started: Instant,
}
struct App {
    assets: Assets,
    running: Option<Running>,
    exit_after: Option<u64>,
}
impl App {
    fn sample(r: &mut Running) -> InstrumentSample {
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
        for _ in 0..schedule.steps {
            let mut input = Self::sample(r);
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
                .with_title("Digital Liquid Light Lab — GPU pipeline proof")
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
            simulation: AnalyticPreviewBackend::new(self.assets.scene.seed),
            clock: FixedStepAccumulator::new(FixedStepConfig {
                step,
                max_catch_up_steps: self.assets.profile.max_catch_up_steps,
            }),
            last: Instant::now(),
            held: HashSet::new(),
            pending_impulse: false,
            frames: 0,
            started: Instant::now(),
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
    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(r) = &self.running {
            r.gpu.window().request_redraw();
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
    let (root, exit_after) = args().unwrap_or_else(|e| {
        eprintln!("error: {e}");
        std::process::exit(2)
    });
    let assets = load_assets(&root).unwrap_or_else(|e| {
        eprintln!("asset load failed from {}: {e}", root.display());
        std::process::exit(2)
    });
    info!(asset_root=%root.display(),scene=%assets.scene.id,profile=%assets.profile.id,"validated editable assets");
    let event_loop = EventLoop::new().expect("event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop
        .run_app(&mut App {
            assets,
            running: None,
            exit_after,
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
