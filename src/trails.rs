use crate::Mode;

struct Target {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
}

impl Target {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat, width: u32, height: u32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Omni Tracer Target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let view = texture.create_view(&Default::default());

        Self {
            _texture: texture,
            view,
        }
    }
}

pub struct Trails {
    format: wgpu::TextureFormat,
    layout: wgpu::BindGroupLayout,
    feedback_pipeline: wgpu::RenderPipeline,
    copy_pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    current: Target,
    history: [Target; 2],
    size: [u32; 2],
    index: usize,
    valid: bool,
    mode: Mode,
    vector: usize,
    seed: u32,
}

impl Trails {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let texture_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };

        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Omni Tracer Layout"),
            entries: &[
                texture_entry(0),
                texture_entry(1),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Omni Tracer Pipeline Layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Omni Tracer Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("trails.wgsl").into()),
        });

        let pipeline = |entry: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };

        let feedback_pipeline = pipeline("fs_main");
        let copy_pipeline = pipeline("fs_copy");

        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Omni Tracer Decay"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            format,
            layout,
            feedback_pipeline,
            copy_pipeline,
            uniform,
            current: Target::new(device, format, 1, 1),
            history: [
                Target::new(device, format, 1, 1),
                Target::new(device, format, 1, 1),
            ],
            size: [1, 1],
            index: 0,
            valid: false,
            mode: Mode::Intro,
            vector: 0,
            seed: 0,
        }
    }

    pub fn invalidate(&mut self) {
        self.valid = false;
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
        mode: Mode,
        vector: usize,
        seed: u32,
    ) {
        if self.size != [width, height] {
            self.current = Target::new(device, self.format, width, height);

            self.history = [
                Target::new(device, self.format, width, height),
                Target::new(device, self.format, width, height),
            ];

            self.size = [width, height];
            self.valid = false;
            self.index = 0;
        }

        if self.mode != mode || self.vector != vector || self.seed != seed {
            self.valid = false;
        }

        self.mode = mode;
        self.vector = vector;
        self.seed = seed;
    }

    pub fn target(&self) -> &wgpu::TextureView {
        &self.current.view
    }

    fn group(
        &self,
        device: &wgpu::Device,
        current: &wgpu::TextureView,
        previous: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Omni Tracer Bindings"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(current),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(previous),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.uniform.as_entire_binding(),
                },
            ],
        })
    }

    fn pass(
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        pipeline: &wgpu::RenderPipeline,
        group: &wgpu::BindGroup,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            multiview_mask: None,
            label: Some("Omni Tracer Composite"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                depth_slice: None,
                view: target,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }

    pub fn composite(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        destination: &wgpu::TextureView,
        amount: f32,
        dt: f32,
    ) {
        let decay = if self.valid {
            amount.clamp(0.0, 0.98).powf(dt.clamp(0.001, 1.0) * 60.0)
        } else {
            0.0
        };

        queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[decay, 0.0_f32, 0.0, 0.0]),
        );

        let next = 1 - self.index;

        let feedback = self.group(device, &self.current.view, &self.history[self.index].view);

        Self::pass(
            encoder,
            &self.history[next].view,
            &self.feedback_pipeline,
            &feedback,
        );

        let copy = self.group(device, &self.history[next].view, &self.current.view);

        Self::pass(encoder, destination, &self.copy_pipeline, &copy);

        self.index = next;
        self.valid = true;
    }
}
