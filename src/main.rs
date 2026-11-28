#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod trails;
use omnivectors::presentation::{Mode, Presentation};
use std::{sync::Arc, time::Instant};
use winit::platform::windows::WindowAttributesExtWindows;

// OMNI_PRESENTATION_V1

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Fullscreen, Window, WindowId},
};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    resolution: [f32; 2],
    time: f32,
    seed: f32,
    craft_a: [f32; 4],
    craft_b: [f32; 4],
    craft_c: [f32; 4],
}

struct Renderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipelines: Vec<wgpu::RenderPipeline>,
    // OMNI_LIVE_PREVIEW
    _preview_texture: wgpu::Texture,
    preview_view: wgpu::TextureView,
    trails: trails::Trails,
    uniform: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
    presentation: Presentation,
    animation_time: f32,
    started: Instant,
    seed: f32,
}

impl Renderer {
    async fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();

        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window.clone())
            .expect("Surface creation failed");

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .expect("No compatible GPU adapter");

        let info = adapter.get_info();

        println!("[GPU] {}", info.name);
        println!("[BACKEND] {:?}", info.backend);
        println!("[DEVICE] {:?}", info.device_type);

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("Omnivectors Device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::Performance,
                ..Default::default()
            })
            .await
            .expect("GPU device creation failed");

        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("Surface configuration unavailable");

        config.present_mode = wgpu::PresentMode::Fifo;
        surface.configure(&device, &config);

        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Global Parameters"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Global Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Global Bind Group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Genesis Pipeline Layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });

        let pipelines: Vec<wgpu::RenderPipeline> = omnivectors::vectors::VECTORS
            .iter()
            .map(|vector| {
                println!("[VECTOR] Compiling {}", vector.name);

                let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some(vector.name),
                    source: wgpu::ShaderSource::Wgsl(vector.shader.into()),
                });

                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("Genesis Pipeline"),
                    layout: Some(&pipeline_layout),
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vs_main"),
                        buffers: &[],
                        compilation_options: Default::default(),
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some("fs_main"),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: config.format,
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
            })
            .collect();

        println!("[ENGINE] Genesis initialized");
        println!("[CONTROLS] F11 fullscreen | Space variation | Esc exit");

        let egui_ctx = egui::Context::default();
        egui_ctx.set_visuals(egui::Visuals::dark());

        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(device.limits().max_texture_dimension_2d as usize),
        );

        let mut egui_renderer = egui_wgpu::Renderer::new(
            &device,
            config.format,
            egui_wgpu::RendererOptions::default(),
        );

        let preview_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Omnivectors Live Preview"),
            size: wgpu::Extent3d {
                width: 640,
                height: 360,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let preview_view = preview_texture.create_view(&Default::default());

        let preview_id =
            egui_renderer.register_native_texture(&device, &preview_view, wgpu::FilterMode::Linear);

        let trails = trails::Trails::new(&device, config.format);

        let mut presentation = Presentation::default();
        presentation.preview_texture = Some(preview_id);

        println!("[PREVIEW] Live GPU texture initialized: 640x360");

        println!("[PRESENTATION] GPU interface initialized");

        Self {
            egui_ctx,
            egui_state,
            egui_renderer,
            presentation,
            animation_time: 0.0,
            surface,
            device,
            queue,
            config,
            pipelines,
            _preview_texture: preview_texture,
            preview_view,
            trails,
            uniform,
            bind_group,
            started: Instant::now(),
            seed: 1.0,
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }

        self.trails.invalidate();
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    fn render(
        &mut self,
        window: &Window,
        controls_visible: bool,
    ) -> Result<(), wgpu::CurrentSurfaceTexture> {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) |
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            status => return Err(status),
        };

        let now = Instant::now();
        let dt = now.duration_since(self.started).as_secs_f32();
        self.started = now;

        // OMNI_AUDIO_MODULATION_V1
        if self.presentation.audio_enabled {
            omnivectors::audio::start();
        }

        let audio = omnivectors::audio::snapshot();
        self.presentation.audio_connected = audio.connected;

        let sensitivity = self.presentation.audio_sensitivity;

        let targets = if self.presentation.audio_enabled {
            [
                (audio.bass * 8.0 * sensitivity).clamp(0.0, 1.0),
                (audio.mid * 8.0 * sensitivity).clamp(0.0, 1.0),
                (audio.high * 16.0 * sensitivity).clamp(0.0, 1.0),
                (audio.rms * 5.0 * sensitivity).clamp(0.0, 1.0),
            ]
        } else {
            [0.0; 4]
        };

        let retention = self
            .presentation
            .audio_smoothing
            .powf(dt.clamp(0.001, 0.1) * 60.0);

        for i in 0..4 {
            self.presentation.audio_levels[i] =
                self.presentation.audio_levels[i] * retention + targets[i] * (1.0 - retention);
        }

        let previous_mode = self.presentation.mode;
        if previous_mode == Mode::Immersion {
            self.presentation.fullscreen = window.fullscreen().is_some();
        }

        let input = self.egui_state.take_egui_input(window);
        let ctx = self.egui_ctx.clone();

        let output = ctx.run_pass(input, |ctx| {
            self.presentation.draw(ctx);

            if self.presentation.mode == Mode::Immersion && controls_visible {
                egui::Area::new(egui::Id::unique("immersion_controls"))
                    .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -24.0])
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.button("Vector Studio").clicked() {
                                    self.presentation.mode = Mode::Studio;
                                }

                                if ui.button("Next Vector").clicked() {
                                    self.presentation.vector = (self.presentation.vector + 1)
                                        % omnivectors::vectors::VECTORS.len();
                                }

                                if ui.button("Variation").clicked() {
                                    self.presentation.seed = self.presentation.seed.wrapping_add(1);
                                }

                                ui.add(
                                    egui::Slider::new(&mut self.presentation.speed, 0.1..=3.0)
                                        .text("Speed"),
                                );

                                let label = if self.presentation.fullscreen {
                                    "Windowed"
                                } else {
                                    "Fullscreen"
                                };

                                if ui.button(label).clicked() {
                                    self.presentation.fullscreen = !self.presentation.fullscreen;
                                }
                            });
                        });
                    });
            }
        });

        self.egui_state
            .handle_platform_output(window, output.platform_output);

        if self.presentation.mode == Mode::Immersion
            && self.presentation.fullscreen != window.fullscreen().is_some()
        {
            if self.presentation.fullscreen {
                window.set_fullscreen(Some(Fullscreen::Borderless(window.current_monitor())));
            } else {
                window.set_fullscreen(None);
            }
        }

        if previous_mode != self.presentation.mode {
            println!("[PRESENTATION] Mode changed");
        }

        self.seed = self.presentation.seed as f32;
        self.animation_time += dt.min(0.1) * self.presentation.speed;

        let paint_jobs = ctx.tessellate(output.shapes, output.pixels_per_point);

        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point: output.pixels_per_point,
        };

        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas {
                self.egui_renderer
                    .update_texture(&self.device, &self.queue, *id, delta);
            }
        }
        let [bass, mid, high, rms] = if self.presentation.audio_enabled {
            self.presentation.audio_levels
        } else {
            [0.0; 4]
        };

        let globals = Globals {
            resolution: if self.presentation.mode == Mode::Studio {
                [640.0, 360.0]
            } else {
                [self.config.width as f32, self.config.height as f32]
            },
            time: self.animation_time,
            seed: self.seed,
            craft_a: [
                self.presentation.intensity * (1.0 + rms * 0.35),
                self.presentation.hue,
                self.presentation.saturation,
                self.presentation.distortion + mid * 0.25,
            ],
            craft_b: [
                self.presentation.scale * (1.0 + bass * 0.18),
                self.presentation.rotation,
                self.presentation.symmetry as f32,
                self.presentation.palette as f32,
            ],
            craft_c: [
                self.presentation.complexity,
                self.presentation.glow * (1.0 + high * 0.55),
                0.0,
                0.0,
            ],
        };

        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&globals));

        let view = frame.texture.create_view(&Default::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Genesis Frame"),
            });

        // OMNI_TEMPORAL_FEEDBACK_V1
        let studio = self.presentation.mode == Mode::Studio;

        let use_trails = self.presentation.trails > 0.0 && self.presentation.mode != Mode::Intro;

        if use_trails {
            let (width, height) = if studio {
                (640, 360)
            } else {
                (self.config.width, self.config.height)
            };

            self.trails.prepare(
                &self.device,
                width,
                height,
                self.presentation.mode,
                self.presentation.vector,
                self.presentation.seed,
            );
        } else {
            self.trails.invalidate();
        }

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                multiview_mask: None,
                label: Some("Omnivectors World Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    depth_slice: None,
                    view: if use_trails {
                        self.trails.target()
                    } else if studio {
                        &self.preview_view
                    } else {
                        &view
                    },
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

            pass.set_pipeline(&self.pipelines[self.presentation.vector]);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        if use_trails {
            let destination = if studio { &self.preview_view } else { &view };

            self.trails.composite(
                &self.device,
                &self.queue,
                &mut encoder,
                destination,
                self.presentation.trails,
                dt,
            );
        }

        let extra_commands = self.egui_renderer.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &paint_jobs,
            &screen,
        );

        if !paint_jobs.is_empty() {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                multiview_mask: None,
                label: Some("Omnivectors Presentation"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    depth_slice: None,
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: if self.presentation.mode == Mode::Studio {
                            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            self.egui_renderer
                .render(&mut pass.forget_lifetime(), &paint_jobs, &screen);
        }

        self.queue.submit(
            extra_commands
                .into_iter()
                .chain(std::iter::once(encoder.finish())),
        );

        for id in &output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }
        self.queue.present(frame);

        Ok(())
    }
}

#[derive(Default)]
struct App {
    // OMNI_DEFERRED_VISIBILITY_V1
    first_frame_presented: bool,
    reveal_deadline: Option<Instant>,
    // OMNI_IMMERSION_V1
    last_activity: Option<Instant>,
    controls_pinned: bool,
    controls_visible: bool,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title("Omnivectors")
            .with_visible(false)
            .with_window_icon(omni_window_icon())
            .with_taskbar_icon(omni_window_icon())
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 907.0));

        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect("Window creation failed"),
        );
        #[cfg(target_os = "windows")]
        omni_wire_class_icons(&window);

        self.renderer = Some(pollster::block_on(Renderer::new(window.clone())));

        self.last_activity = Some(Instant::now());
        self.controls_visible = true;
        self.first_frame_presented = false;
        self.reveal_deadline = Some(
            Instant::now() + std::time::Duration::from_secs(3)
        );

        println!("[VISIBILITY] Window initialized hidden");

        window.request_redraw();
        self.window = Some(window);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(window) = &self.window else {
            return;
        };

        let Some(renderer) = &mut self.renderer else {
            return;
        };

        let ui_response = renderer.egui_state.on_window_event(window, &event);

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::CursorMoved { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::MouseWheel { .. } => {
                self.last_activity = Some(Instant::now());
                self.controls_visible = true;
                window.set_cursor_visible(true);
            }

            WindowEvent::Focused(false) => {
                self.controls_visible = self.controls_pinned;
                window.set_cursor_visible(true);
            }

            WindowEvent::Resized(size) => {
                renderer.resize(size.width, size.height);
            }

            WindowEvent::KeyboardInput { event, .. } => {
                if event.state.is_pressed() && !event.repeat {
                    self.last_activity = Some(Instant::now());
                    self.controls_visible = true;
                    window.set_cursor_visible(true);
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::F11) => {
                            if window.fullscreen().is_some() {
                                window.set_fullscreen(None);
                                window.set_cursor_visible(true);
                            } else {
                                window.set_fullscreen(Some(Fullscreen::Borderless(
                                    window.current_monitor(),
                                )));
                                window.set_cursor_visible(true);
                            }
                        }

                        PhysicalKey::Code(KeyCode::Escape)
                            if renderer.presentation.mode == Mode::Immersion =>
                        {
                            renderer.presentation.mode = Mode::Studio;
                            window.set_cursor_visible(true);
                        }

                        PhysicalKey::Code(KeyCode::Escape)
                            if renderer.presentation.mode == Mode::Intro =>
                        {
                            renderer.presentation.mode = Mode::Studio;
                        }

                        PhysicalKey::Code(KeyCode::Escape) => {
                            if window.fullscreen().is_some() {
                                window.set_fullscreen(None);
                                window.set_cursor_visible(true);
                            } else {
                                event_loop.exit();
                            }
                        }

                        PhysicalKey::Code(KeyCode::Tab)
                            if renderer.presentation.mode == Mode::Immersion =>
                        {
                            self.controls_pinned = !self.controls_pinned;
                            self.controls_visible = true;

                            println!("[CONTROLS] Pinned: {}", self.controls_pinned);
                        }

                        PhysicalKey::Code(KeyCode::Space)
                            if renderer.presentation.mode == Mode::Immersion
                                && !ui_response.consumed =>
                        {
                            renderer.presentation.seed = renderer.presentation.seed.wrapping_add(1);
                            renderer.seed = renderer.presentation.seed as f32;
                            println!("[VARIATION] Seed {}", renderer.seed);
                        }

                        _ => {}
                    }
                }
            }

            WindowEvent::RedrawRequested => {
                let size = window.inner_size();

                if size.width == 0 || size.height == 0 {
                    return;
                }

                match renderer.render(window, self.controls_visible) {
                    Ok(()) => {
                        if !self.first_frame_presented {
                            self.first_frame_presented = true;
                            self.reveal_deadline = None;

                            println!("[VISIBILITY] First GPU frame presented");

                            window.set_visible(true);

                            println!("[VISIBILITY] Window revealed");
                        }
                    }

                    Err(wgpu::CurrentSurfaceTexture::Outdated) => {
                        renderer.resize(size.width, size.height);
                    }

                    Err(wgpu::CurrentSurfaceTexture::Lost) => {
                        eprintln!("[SURFACE] Lost; rebuilding renderer");

                        self.renderer = None;
                        self.renderer = Some(pollster::block_on(
                            Renderer::new(window.clone())
                        ));
                    }

                    Err(wgpu::CurrentSurfaceTexture::Timeout) |
                    Err(wgpu::CurrentSurfaceTexture::Occluded) => {}

                    Err(wgpu::CurrentSurfaceTexture::Validation) => {
                        eprintln!("[SURFACE] Validation failure");
                        event_loop.exit();
                    }

                    Err(_) => {
                        eprintln!("[SURFACE] Unexpected acquisition status");
                        event_loop.exit();
                    }
                }
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if !self.first_frame_presented {
            if let Some(deadline) = self.reveal_deadline {
                if Instant::now() >= deadline {
                    if let Some(window) = &self.window {
                        window.set_visible(true);
                        self.reveal_deadline = None;

                        println!("[VISIBILITY] Fallback reveal");
                    }
                }
            }
        }
        if let Some(window) = &self.window {
            let idle = self
                .last_activity
                .map(|t| t.elapsed().as_secs_f32())
                .unwrap_or(0.0);

            let immersive = self
                .renderer
                .as_ref()
                .map(|r| r.presentation.mode == Mode::Immersion)
                .unwrap_or(false);

            let visible = !immersive || self.controls_pinned || (window.has_focus() && idle < 3.0);

            if visible != self.controls_visible {
                self.controls_visible = visible;

                println!(
                    "[IMMERSION] Controls {}",
                    if visible { "visible" } else { "hidden" }
                );
            }

            let cursor_visible =
                !immersive || window.fullscreen().is_none() || !window.has_focus() || visible;

            window.set_cursor_visible(cursor_visible);
        }
        if let Some(window) = &self.window {
            let size = window.inner_size();

            if size.width > 0 && size.height > 0 {
                window.request_redraw();
            }
        }
    }
}

// OMNI_WINDOWS_IDENTITY_V1
#[cfg(target_os = "windows")]
fn omni_set_application_identity() {
    #[link(name = "shell32")]
    extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(
            app_id: *const u16,
        ) -> i32;
    }

    let identity: Vec<u16> = "Omnivectors.Visualizer"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    let result = unsafe {
        SetCurrentProcessExplicitAppUserModelID(
            identity.as_ptr(),
        )
    };

    if result >= 0 {
        println!(
            "[IDENTITY] Omnivectors.Visualizer | HRESULT 0x{:08X}",
            result as u32
        );
    } else {
        eprintln!(
            "[IDENTITY ERROR] HRESULT 0x{:08X}",
            result as u32
        );
    }
}

// OMNI_CLASS_ICON_V1
#[cfg(target_os = "windows")]
fn omni_wire_class_icons(window: &winit::window::Window) {
    use winit::raw_window_handle::{
        HasWindowHandle, RawWindowHandle,
    };

    #[link(name = "user32")]
    extern "system" {
        fn SendMessageW(
            hwnd: isize,
            msg: u32,
            wparam: usize,
            lparam: isize,
        ) -> isize;

        fn SetClassLongPtrW(
            hwnd: isize,
            index: i32,
            value: isize,
        ) -> usize;

        fn GetClassLongPtrW(
            hwnd: isize,
            index: i32,
        ) -> usize;
    }

    let Ok(handle) = window.window_handle() else {
        eprintln!("[CLASS ICON] Window handle unavailable");
        return;
    };

    let RawWindowHandle::Win32(native) = handle.as_raw() else {
        return;
    };

    let hwnd = native.hwnd.get();

    const WM_GETICON: u32 = 0x007F;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    const GCLP_HICON: i32 = -14;
    const GCLP_HICONSM: i32 = -34;

    unsafe {
        let big = SendMessageW(hwnd, WM_GETICON, ICON_BIG, 0);
        let small = SendMessageW(hwnd, WM_GETICON, ICON_SMALL, 0);

        println!("[CLASS ICON] HWND: {}", hwnd);
        println!("[CLASS ICON] Window BIG: {}", big);
        println!("[CLASS ICON] Window SMALL: {}", small);

        if big == 0 || small == 0 {
            eprintln!("[CLASS ICON] Native icon unavailable");
            return;
        }

        let before_big = GetClassLongPtrW(hwnd, GCLP_HICON);
        let before_small = GetClassLongPtrW(hwnd, GCLP_HICONSM);

        println!("[CLASS ICON] Before BIG: {}", before_big);
        println!("[CLASS ICON] Before SMALL: {}", before_small);

        SetClassLongPtrW(hwnd, GCLP_HICON, big);
        SetClassLongPtrW(hwnd, GCLP_HICONSM, small);

        let after_big = GetClassLongPtrW(hwnd, GCLP_HICON);
        let after_small = GetClassLongPtrW(hwnd, GCLP_HICONSM);

        println!("[CLASS ICON] After BIG: {}", after_big);
        println!("[CLASS ICON] After SMALL: {}", after_small);

        if after_big == big as usize && after_small == small as usize {
            println!("[CLASS ICON] PASS: Both class icons assigned");
        } else {
            eprintln!("[CLASS ICON] FAIL: Assignment mismatch");
        }
    }
}

fn main() {
    #[cfg(target_os = "windows")]
    omni_set_application_identity();

    println!("=== OMNIVECTORS | GENESIS ===");

    let event_loop = EventLoop::new().expect("Event loop creation failed");

    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::default();

    event_loop.run_app(&mut app).expect("Application failed");
}

fn omni_window_icon() -> Option<winit::window::Icon> {
    let image = image::load_from_memory_with_format(
        include_bytes!("../assets/omnivectors.ico"),
        image::ImageFormat::Ico,
    )
    .ok()?;

    let rgba = image
        .resize(256, 256, image::imageops::FilterType::Lanczos3)
        .into_rgba8();

    let (width, height) = rgba.dimensions();

    winit::window::Icon::from_rgba(rgba.into_raw(), width, height).ok()
}
