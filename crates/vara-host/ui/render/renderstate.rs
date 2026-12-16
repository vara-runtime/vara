use std::sync::Arc;

use wgpu::{Device, Instance};
use winit::{event_loop::ActiveEventLoop, keyboard::KeyCode, window::Window};

use crate::ui::components::frame::Frame;
use super::frame_pipeline::FramePipeline;

pub struct RenderState {
    window: Arc<Window>,
    instance: Instance,
    surface: wgpu::Surface<'static>,
    device: Device,
    queue: wgpu::Queue,
    surface_config: wgpu::SurfaceConfiguration,
    needs_resize: bool,
    is_surface_configured: bool,
    frame_pipeline: FramePipeline
}

impl RenderState {
    pub async fn new(window: Arc<Window>) -> Result<Self,Box<dyn std::error::Error>> {

        let size = window.inner_size();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor{
            backends: wgpu::Backends::PRIMARY,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None
        });

        let surface = instance.create_surface(window.clone())?;
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptionsBase { 
            power_preference: wgpu::PowerPreference::default(), 
            force_fallback_adapter: false, 
            compatible_surface: Some(&surface),
            apply_limit_buckets: true
        }).await?;

        let (device,queue) = adapter.request_device(&wgpu::DeviceDescriptor {
            label: None,
            required_features: wgpu::Features::empty(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),

            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
            trace: wgpu::Trace::Off,
            default_queue: wgpu::QueueDescriptor::default()
        }).await?;

        let surface_caps = surface.get_capabilities(&adapter);

        let surface_format = surface_caps.formats.iter()
            .find(|f| f.has_srgb_suffix())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };

        let frame_pipeline = FramePipeline::new(&device, &surface_config);

        Ok(Self{
            window,
            instance,
            surface,
            device,
            queue,
            needs_resize: true,
            is_surface_configured: false,
            surface_config,
            frame_pipeline
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return
        }

        self.surface_config.width = width;
        self.surface_config.height = height;
        self.needs_resize = true
    }   

    pub fn handle_key(&self,event_loop: &ActiveEventLoop, code: KeyCode, is_pressed: bool) {
        match (code, is_pressed) {
            (KeyCode::Escape, true) => event_loop.exit(),
            _ => {}
        }
    }

    pub fn render(&mut self) -> Result<(),Box<dyn std::error::Error>> {
        
        if self.surface_config.width == 0 || self.surface_config.height == 0 {
            return Ok(())
        }

        if self.needs_resize {
            self.surface.configure(&self.device, &self.surface_config);
            self.needs_resize = false;
            self.is_surface_configured = true;
        }

        if !self.is_surface_configured {
            return Ok(())
        }

        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => {
                surface_texture
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.surface_config);
                return Ok(());
            } 
            wgpu::CurrentSurfaceTexture::Lost => {
                return Err("Lost device".into());
            }
        };

        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self.device.create_command_encoder(&wgpu::wgt::CommandEncoderDescriptor { 
            label: Some("Command Encoder")
        });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { 
                    view: &view, 
                    depth_slice: None, 
                    resolve_target: None, 
                    ops: wgpu::Operations { 
                        load: wgpu::LoadOp::Clear(wgpu::Color { 
                            r: 0.02, 
                            g: 0.02, 
                            b: 0.02, 
                            a: 1.0
                        }), 
                        store: wgpu::StoreOp::Store }
                })],

                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None
            });

            self.frame_pipeline.begin();

            self.frame_pipeline.draw_frame(Frame {
                position: [-0.98, 0.9],
                size: [1.95, 0.1],
                colour: [0.05, 0.05, 0.05, 1.0],
                corner_radius: 0.01,
                border_width: 0.005,
                border_colour: [1.0, 1.0, 1.0, 1.0],
            });
            self.frame_pipeline.draw_frame(Frame {
                position: [-0.98, 0.78],
                size: [1.95, 0.1],
                colour: [0.05, 0.05, 0.05, 1.0],
                corner_radius: 0.01,
                border_width: 0.005,
                border_colour: [1.0, 1.0, 1.0, 1.0],
            });

            self.frame_pipeline.upload(&self.device,&self.queue);
            self.frame_pipeline.render(&mut render_pass);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);

        Ok(())
    }
}