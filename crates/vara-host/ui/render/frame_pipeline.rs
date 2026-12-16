use crate::ui::components::frame::Frame;
use crate::ui::components::vertex::Vertex;

use wgpu::util::DeviceExt;

const INITIAL_BUFFER_SIZE: u64 = 1024 * 1024;

const QUAD_VERTICES: &[Vertex; 4] = &[
    Vertex { position: [0.0, 0.0] },
    Vertex { position: [1.0, 0.0] },
    Vertex { position: [1.0, 1.0] },
    Vertex { position: [0.0, 1.0] },
];

const QUAD_INDICES: &[u16; 6] = &[0, 1, 2, 0, 2, 3];

pub struct FramePipeline {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,

    instance_buffer: wgpu::Buffer,
    instance_capacity: u64,

    staging_buffer: Vec<Frame>,
    instance_count: u32,

    render_pipeline: wgpu::RenderPipeline,
}

impl FramePipeline {
    pub fn new(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../frame.wgsl").into()),
        });

        let render_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("render pipeline layout"),
            bind_group_layouts: &[],
            immediate_size: 0,
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("render pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(Vertex::desc()), Some(Frame::desc())],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },

            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),

            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),

                polygon_mode: wgpu::PolygonMode::Fill,

                unclipped_depth: false,

                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("vertex buffer"),
            usage: wgpu::BufferUsages::VERTEX,
            contents: bytemuck::cast_slice(QUAD_VERTICES),
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("index buffer"),
            usage: wgpu::BufferUsages::INDEX,
            contents: bytemuck::cast_slice(QUAD_INDICES),
        });

        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("instance buffer"),
            size: INITIAL_BUFFER_SIZE,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            vertex_buffer,
            index_buffer,
            instance_buffer,

            instance_capacity: INITIAL_BUFFER_SIZE,
            staging_buffer: Vec::with_capacity(256),
            instance_count: 0,

            render_pipeline,
        }
    }

    pub fn begin(&mut self){
        self.staging_buffer.clear();
        self.instance_count = 0;
    }

    pub fn draw_frame(&mut self, frame: Frame){
        self.staging_buffer.push(frame);
        self.instance_count += 1;
    }

    pub fn upload(&mut self,device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.staging_buffer.is_empty() {
            return;
        }

        let data = bytemuck::cast_slice(&self.staging_buffer);
        let required_size = data.len() as u64;

        if required_size > self.instance_capacity {

            self.instance_capacity = required_size.next_power_of_two();
            self.instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("instance buffer"),
                size: self.instance_capacity,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false
            })
        }

        queue.write_buffer(&self.instance_buffer, 0, data);
    }

    pub fn render(&self, render_pass: &mut wgpu::RenderPass) {

        if self.instance_count == 0 {
            return;
        }

        render_pass.set_pipeline(&self.render_pipeline);

        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);

        render_pass.draw_indexed(0..6, 0, 0..self.instance_count as u32);
    }
}
