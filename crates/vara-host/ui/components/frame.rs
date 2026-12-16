#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Frame {
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub colour: [f32; 4],
    pub corner_radius: f32,
    pub border_width: f32,
    pub border_colour: [f32; 4],
}

impl Frame {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBUITES: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
            1 => Float32x2,
            2 => Float32x2,
            3 => Float32x4,
            4 => Float32,
            5 => Float32,
            6 => Float32x4,
        ];

        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Frame>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &ATTRIBUITES,
        }
    }
}
