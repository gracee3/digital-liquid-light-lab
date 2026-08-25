//! GPU instance, surface, device, and capability ownership.

use std::sync::Arc;
use thiserror::Error;
use tracing::{info, warn};
use winit::{dpi::PhysicalSize, window::Window};

#[derive(Debug, Error)]
pub enum GpuInitError {
    #[error("surface creation failed: {0}")]
    Surface(#[from] wgpu::CreateSurfaceError),
    #[error("no surface-compatible GPU adapter found")]
    NoAdapter,
    #[error(
        "selected adapter is CPU/software; explicitly set WGPU_ADAPTER_NAME or WGPU_POWER_PREF to permit it"
    )]
    AccidentalCpu,
    #[error("device creation failed: {0}")]
    Device(#[from] wgpu::RequestDeviceError),
    #[error("surface reports no supported formats or present modes")]
    NoSurfaceFormat,
}

#[derive(Clone, Debug)]
pub struct CapabilityReport {
    pub timestamp_queries: bool,
    pub max_texture_dimension_2d: u32,
    pub max_texture_dimension_3d: u32,
    pub max_compute_workgroups_per_dimension: u32,
}

pub struct GpuContext {
    pub instance: wgpu::Instance,
    pub surface: wgpu::Surface<'static>,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub capabilities: CapabilityReport,
    window: Arc<Window>,
}

impl GpuContext {
    /// Initialize a surface-compatible adapter, device, and configured surface.
    ///
    /// # Errors
    /// Returns a typed initialization error when surface, adapter, device, or format setup fails.
    pub async fn new(window: Arc<Window>) -> Result<Self, GpuInitError> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = instance.create_surface(window.clone())?;
        let adapter = wgpu::util::initialize_adapter_from_env_or_default(&instance, Some(&surface))
            .await
            .map_err(|_| GpuInitError::NoAdapter)?;
        let info = adapter.get_info();
        let explicit = std::env::var_os("WGPU_ADAPTER_NAME").is_some()
            || std::env::var_os("WGPU_POWER_PREF").is_some();
        if info.device_type == wgpu::DeviceType::Cpu && !explicit {
            return Err(GpuInitError::AccidentalCpu);
        }
        if info.device_type == wgpu::DeviceType::Cpu {
            warn!("PROMINENT WARNING: explicitly selected software/CPU rendering adapter");
        }
        let supported = adapter.features();
        let enabled = wgpu::Features::empty();
        let limits = adapter.limits();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("liquid-light-device"),
                required_features: enabled,
                required_limits: wgpu::Limits::downlevel_defaults()
                    .using_resolution(limits.clone()),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
            })
            .await?;
        device.set_device_lost_callback(|reason, message| {
            tracing::error!(?reason, %message, "GPU device lost");
        });
        device.on_uncaptured_error(Arc::new(|error| match error {
            wgpu::Error::OutOfMemory { .. } => {
                tracing::error!("GPU out of memory; rendering cannot continue safely");
            }
            other => tracing::error!(%other, "uncaptured GPU error"),
        }));
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .or_else(|| caps.formats.first().copied())
            .ok_or(GpuInitError::NoSurfaceFormat)?;
        let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
            wgpu::PresentMode::Mailbox
        } else {
            wgpu::PresentMode::Fifo
        };
        let alpha_mode = caps
            .alpha_modes
            .first()
            .copied()
            .ok_or(GpuInitError::NoSurfaceFormat)?;
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
        };
        surface.configure(&device, &config);
        let capabilities = CapabilityReport {
            timestamp_queries: supported.contains(wgpu::Features::TIMESTAMP_QUERY),
            max_texture_dimension_2d: limits.max_texture_dimension_2d,
            max_texture_dimension_3d: limits.max_texture_dimension_3d,
            max_compute_workgroups_per_dimension: limits.max_compute_workgroups_per_dimension,
        };
        info!(name=%info.name, backend=?info.backend, device_type=?info.device_type, vendor=info.vendor, device=info.device, driver=%info.driver, driver_info=%info.driver_info, ?format, ?present_mode, enabled_features=?enabled, timestamp_queries=capabilities.timestamp_queries, max_texture_2d=capabilities.max_texture_dimension_2d,max_texture_3d=capabilities.max_texture_dimension_3d,max_compute_workgroups=capabilities.max_compute_workgroups_per_dimension,"GPU initialized and surface configured");
        Ok(Self {
            instance,
            surface,
            adapter,
            device,
            queue,
            config,
            capabilities,
            window,
        })
    }
    #[must_use]
    pub fn window(&self) -> &Window {
        &self.window
    }
    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width > 0 && size.height > 0 {
            self.config.width = size.width;
            self.config.height = size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }
    pub fn reconfigure(&self) {
        self.surface.configure(&self.device, &self.config);
    }
}
