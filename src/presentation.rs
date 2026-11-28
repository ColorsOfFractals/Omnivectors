use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Shape, Stroke, Vec2};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Intro,
    Studio,
    Immersion,
}

pub struct Presentation {
    pub mode: Mode,
    pub vector: usize,
    pub fullscreen: bool,
    pub speed: f32,
    pub seed: u32,
    pub theme: usize,
    pub intensity: f32,
    pub hue: f32,
    pub saturation: f32,
    pub distortion: f32,
    pub scale: f32,
    pub rotation: f32,
    pub symmetry: u32,
    pub palette: usize,
    pub complexity: f32,
    pub glow: f32,
    pub trails: f32,
    pub audio_enabled: bool,
    pub audio_sensitivity: f32,
    pub audio_smoothing: f32,
    pub audio_levels: [f32; 4],
    pub audio_connected: bool,
    pub preview_texture: Option<egui::TextureId>,
    started: Instant,
}

impl Default for Presentation {
    fn default() -> Self {
        Self {
            mode: Mode::Intro,
            vector: 0,
            fullscreen: false,
            speed: 1.0,
            seed: 1,
            theme: 0,
            intensity: 1.0,
            hue: 0.0,
            saturation: 1.0,
            distortion: 0.0,
            scale: 1.0,
            rotation: 0.0,
            symmetry: 1,
            palette: 0,
            complexity: 1.0,
            glow: 1.0,
            trails: 0.0,
            audio_enabled: false,
            audio_sensitivity: 1.0,
            audio_smoothing: 0.65,
            audio_levels: [0.0; 4],
            audio_connected: false,
            preview_texture: None,
            started: Instant::now(),
        }
    }
}

impl Presentation {
    pub fn replay(&mut self) {
        self.started = Instant::now();
        self.mode = Mode::Intro;
    }

    pub fn draw(&mut self, ctx: &egui::Context) {
        match self.mode {
            Mode::Intro => self.intro(ctx),
            Mode::Studio => self.studio(ctx),
            Mode::Immersion => {}
        }

        if self.mode != Mode::Immersion {
            ctx.request_repaint();
        }
    }

    fn intro(&mut self, ctx: &egui::Context) {
        let t = self.started.elapsed().as_secs_f32();

        ctx.root_ui(|root| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(root, |ui| {
                    let rect = ui.max_rect();
                    let center = rect.center();
                    let scale = rect.width().min(rect.height());
                    let painter = ui.painter();

                    painter.rect_filled(rect, 0.0, Color32::from_rgb(9, 7, 28));

                    // Perspective starfield.
                    for i in 0..140 {
                        let f = i as f32;
                        let z = 1.0 - (f * 0.137 + t * 0.18).fract();
                        let a = f * 2.39996;
                        let r = (0.08 + z * z) * rect.width();

                        let p = center + Vec2::new(a.cos() * r, a.sin() * r);

                        let alpha = (z * 180.0) as u8;

                        painter.circle_filled(p, 0.4 + z * 2.2, Color32::from_white_alpha(alpha));
                    }

                    // Floating retro geometry.
                    for i in 0..9 {
                        let f = i as f32;
                        let a = t * 0.42 + f * 0.698;
                        let radius = scale * 0.34;

                        let p = center + Vec2::new(a.cos() * radius, a.sin() * radius * 0.72);

                        let size = scale * (0.035 + 0.012 * a.sin());

                        let tint = color(f * 0.11 + t * 0.03);

                        for trail in 0..5 {
                            let lag = trail as f32 * 0.08;
                            let rotation = t * 0.8 + f - lag;

                            let points: Vec<Pos2> = (0..4)
                                .map(|j| {
                                    let angle = rotation + j as f32 * std::f32::consts::FRAC_PI_2;

                                    p + Vec2::new(angle.cos() * size, angle.sin() * size)
                                })
                                .collect();

                            painter.add(Shape::closed_line(
                                points,
                                Stroke::new(1.5_f32, tint.gamma_multiply(1.0 / (trail + 1) as f32)),
                            ));
                        }
                    }

                    // Elastic, individually animated letters.
                    let letters: Vec<char> = "OMNIVECTORS".chars().collect();

                    let font_size = (rect.width() / 14.0).clamp(12.0, 92.0);

                    let spacing = font_size * 0.78;

                    for (i, letter) in letters.iter().enumerate() {
                        let f = i as f32;
                        let progress = ((t - 0.3 - f * 0.13) / 0.9).clamp(0.0, 1.0);

                        if progress <= 0.0 {
                            continue;
                        }

                        let bounce = elastic(progress);

                        let x = center.x + (f - (letters.len() - 1) as f32 / 2.0) * spacing;

                        let y = center.y - (1.0 - bounce) * scale * 0.55
                            + (t * 2.0 + f * 0.6).sin() * 3.0;

                        let pos = Pos2::new(x, y);
                        let font = FontId::proportional(font_size * bounce.max(0.1));

                        let tint = color(0.48 + f * 0.055);

                        // Layered extrusion.
                        for depth in (1..=7).rev() {
                            painter.text(
                                pos + Vec2::new(depth as f32 * 0.6, depth as f32),
                                Align2::CENTER_CENTER,
                                letter,
                                font.clone(),
                                Color32::from_rgb(48, 35, 90),
                            );
                        }

                        painter.text(pos, Align2::CENTER_CENTER, letter, font, tint);
                    }

                    if t > 2.8 {
                        // OMNI_CHROMATIC_GLOW
                        let tagline = "A little universe of everything.";
                        let size = (rect.width() * 0.018).clamp(10.0, 23.0);
                        let font = FontId::proportional(size);
                        let baseline = center.y + font_size * 1.1;

                        let glyphs: Vec<_> = tagline
                            .chars()
                            .map(|letter| {
                                let galley = painter.layout_no_wrap(
                                    letter.to_string(),
                                    font.clone(),
                                    Color32::WHITE,
                                );

                                (letter, galley.size().x)
                            })
                            .collect();

                        let total_width: f32 = glyphs.iter().map(|(_, width)| width + 0.5).sum();

                        let mut x = center.x - total_width * 0.5;

                        for (i, (letter, width)) in glyphs.iter().enumerate() {
                            let f = i as f32;
                            let progress = i as f32 / (glyphs.len() - 1) as f32;

                            // Match the title palette, shifted by 90 degrees.
                            let tint = color((0.48 + progress * 0.55 + 0.25).rem_euclid(1.0));

                            let pos = Pos2::new(
                                x + *width * 0.5,
                                baseline + (t * 2.0 + f * 0.35).sin() * 1.8,
                            );

                            x += *width + 0.5;

                            if *letter == ' ' {
                                continue;
                            }

                            let pulse = 0.75 + 0.25 * (t * 2.0 + f * 0.2).sin();

                            // Three concentric layers of colored glyph glow.
                            for ring in (1..=3).rev() {
                                let radius = ring as f32 * 1.15;
                                let alpha = (24.0 * pulse / ring as f32) as u8;

                                let glow = Color32::from_rgba_unmultiplied(
                                    tint.r(),
                                    tint.g(),
                                    tint.b(),
                                    alpha,
                                );

                                for step in 0..8 {
                                    let angle = step as f32 * std::f32::consts::TAU / 8.0;

                                    let offset =
                                        Vec2::new(angle.cos() * radius, angle.sin() * radius);

                                    painter.text(
                                        pos + offset,
                                        Align2::CENTER_CENTER,
                                        *letter,
                                        font.clone(),
                                        glow,
                                    );
                                }
                            }

                            painter.text(pos, Align2::CENTER_CENTER, *letter, font.clone(), tint);
                        }
                    }

                    if t > 3.4 {
                        let pulse = 0.65 + 0.35 * (t * 3.0).sin();

                        // OMNI_PLAYFUL_ENTRY
                        let prompt = "CLICK TO ENTER";
                        let count = prompt.chars().count();

                        let size = (rect.width() * 0.035).clamp(14.0, 30.0);

                        let spacing = size * 0.76;
                        let baseline = rect.bottom() - scale * 0.13;

                        for (i, letter) in prompt.chars().enumerate() {
                            if letter == ' ' {
                                continue;
                            }

                            let f = i as f32;
                            let phase = t * 3.0 + f * 0.5;

                            let x = center.x + (f - (count - 1) as f32 * 0.5) * spacing;

                            let y = baseline + phase.sin() * 3.5;

                            let pos = Pos2::new(x, y);

                            let font = FontId::proportional(size * (1.0 + phase.sin() * 0.045));

                            let tint = color((0.48 + f * 0.045 + t * 0.04).rem_euclid(1.0));

                            let brightness = 0.65 + pulse * 0.35;

                            for depth in (1..=4).rev() {
                                painter.text(
                                    pos + Vec2::new(depth as f32 * 0.6, depth as f32),
                                    Align2::CENTER_CENTER,
                                    letter,
                                    font.clone(),
                                    Color32::from_rgb(48, 35, 90).gamma_multiply(brightness),
                                );
                            }

                            painter.text(
                                pos,
                                Align2::CENTER_CENTER,
                                letter,
                                font,
                                tint.gamma_multiply(brightness),
                            );
                        }
                    }

                    let clicked = ui
                        .interact(rect, egui::Id::unique("intro_enter"), egui::Sense::click())
                        .clicked();

                    if clicked {
                        self.mode = Mode::Studio;
                    }
                });
        });
    }

    fn studio(&mut self, ctx: &egui::Context) {
        // OMNI_LIVING_STUDIO

        ctx.root_ui(|root| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(root, |ui| {
                    let bounds = ui.max_rect();
                    let t = self.started.elapsed().as_secs_f32();

                    Self::studio_background(ui.painter(), bounds, t, self.theme);

                    egui::ScrollArea::vertical()
                        .id_salt("omni_workshop_gradient")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add_space(28.0);

                            ui.vertical_centered(|ui| {
                                // OMNI_LIVING_TYPOGRAPHY
                                let title_width = ui.available_width().min(620.0).max(1.0);

                                let font_size = (title_width / 10.0).clamp(12.0, 60.0);

                                let (title_rect, _) = ui.allocate_exact_size(
                                    Vec2::new(title_width, font_size + 24.0),
                                    egui::Sense::hover(),
                                );

                                let painter = ui.painter();
                                let center = title_rect.center();
                                let letters: Vec<char> = "OMNIVECTORS".chars().collect();
                                let spacing = font_size * 0.78;

                                for (i, letter) in letters.iter().enumerate() {
                                    let f = i as f32;
                                    let phase = t * 2.0 + f * 0.6;

                                    let x =
                                        center.x + (f - (letters.len() - 1) as f32 / 2.0) * spacing;

                                    let y = center.y + phase.sin() * 4.0;

                                    let pos = Pos2::new(x, y);

                                    let font = FontId::proportional(
                                        font_size * (1.0 + phase.sin() * 0.025),
                                    );

                                    let tint =
                                        color((0.48 + f * 0.055 + t * 0.025).rem_euclid(1.0));

                                    // Original title sequence extrusion.
                                    for depth in (1..=7).rev() {
                                        painter.text(
                                            pos + Vec2::new(depth as f32 * 0.6, depth as f32),
                                            Align2::CENTER_CENTER,
                                            letter,
                                            font.clone(),
                                            Color32::from_rgb(48, 35, 90),
                                        );
                                    }

                                    painter.text(pos, Align2::CENTER_CENTER, letter, font, tint);
                                }

                                ui.label(
                                    RichText::new("T H E   V E C T O R   W O R K S H O P")
                                        .size(12.0)
                                        .color(Color32::from_rgb(185, 162, 231)),
                                );

                                ui.add_space(24.0);

                                // OMNI_WORKSHOP_V1
                                let width = ui.available_width().min(1200.0);

                                ui.allocate_ui_with_layout(
                                    Vec2::new(width, 0.0),
                                    egui::Layout::top_down(egui::Align::Center),
                                    |ui| {
                                        if width >= 760.0 {
                                            ui.columns(3, |columns| {
                                                self.workshop_library(&mut columns[0]);
                                                self.workshop_preview(&mut columns[1], t);
                                                self.workshop_tools(&mut columns[2]);
                                            });
                                        } else {
                                            self.workshop_library(ui);
                                            ui.add_space(12.0);
                                            self.workshop_preview(ui, t);
                                            ui.add_space(12.0);
                                            self.workshop_tools(ui);
                                        }
                                    },
                                );

                                ui.add_space(18.0);

                                if ui.button("Replay title sequence").clicked() {
                                    self.replay();
                                }

                                ui.add_space(12.0);

                                ui.label(
                                    RichText::new(format!(
                                        "{} WORLDS  /  INFINITE VARIATIONS",
                                        crate::vectors::VECTORS.len()
                                    ))
                                    .size(11.0)
                                    .color(Color32::from_rgb(160, 143, 200)),
                                );
                            });
                        });
                });
        });
    }

    const THEMES: [(&'static str, f32, [u8; 3]); 8] = [
        ("Dreamscape", 0.51, [9, 10, 25]),
        ("Synthwave", 0.82, [24, 8, 36]),
        ("Aurora", 0.36, [5, 23, 24]),
        ("Ember", 0.02, [30, 10, 7]),
        ("Glacier", 0.53, [8, 20, 36]),
        ("Monochrome", 0.0, [15, 15, 15]),
        ("Deep Space", 0.70, [9, 6, 30]),
        ("Candyland", 0.88, [30, 15, 35]),
    ];

    fn workshop_frame(&self) -> egui::Frame {
        let accent = self.workshop_accent();

        egui::Frame::NONE
            .fill(Color32::from_rgba_unmultiplied(7, 9, 22, 215))
            .stroke(Stroke::new(1.0_f32, accent.gamma_multiply(0.45)))
            .corner_radius(14.0)
            .inner_margin(16.0)
    }

    fn workshop_accent(&self) -> Color32 {
        if self.theme == 5 {
            Color32::from_gray(210)
        } else {
            color(Self::THEMES[self.theme].1)
        }
    }

    fn workshop_library(&mut self, ui: &mut egui::Ui) {
        self.workshop_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());

            ui.label(
                RichText::new("VECTOR LIBRARY")
                    .size(12.0)
                    .color(self.workshop_accent()),
            );

            ui.add_space(10.0);

            // OMNI_ADAPTIVE_LIBRARY
            let library_height = (ui.ctx().viewport_rect().height() * 0.40).clamp(220.0, 520.0);

            egui::ScrollArea::vertical()
                .id_salt("vector_library_scroll")
                .min_scrolled_height(library_height)
                .max_height(library_height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (category, start, end) in [
                        ("Original Worlds", 0usize, 6usize),
                        ("Geometry", 6usize, 11usize),
                        ("Cosmic", 11usize, 16usize),
                        ("Organic", 16usize, 21usize),
                        ("Digital", 21usize, 23usize),
                        ("Mathematical", 23usize, 25usize),
                        ("Digital Expansion", 25usize, 28usize),
                        ("Mathematical Expansion", 28usize, 31usize),
                    ] {
                        egui::CollapsingHeader::new(category)
                            .default_open(true)
                            .show(ui, |ui| {
                                for i in start..end {
                                    let vector = &crate::vectors::VECTORS[i];
                                    let fill = if self.vector == i {
                                        self.workshop_accent().gamma_multiply(0.20)
                                    } else {
                                        Color32::from_rgb(21, 23, 40)
                                    };

                                    let button = egui::Button::new(
                                        RichText::new(format!("{:02}   {}", i + 1, vector.name))
                                            .size(15.0),
                                    )
                                    .fill(fill)
                                    .corner_radius(6.0);

                                    if ui.add_sized([ui.available_width(), 32.0], button).clicked()
                                    {
                                        self.vector = i;
                                    }
                                }
                            });
                    }
                });

            ui.add_space(20.0);

            ui.label(
                RichText::new("INTERFACE THEMES")
                    .size(12.0)
                    .color(self.workshop_accent()),
            );

            ui.add_space(8.0);

            for (i, (name, hue, _)) in Self::THEMES.iter().enumerate() {
                let tint = if i == 5 {
                    Color32::from_gray(190)
                } else {
                    color(*hue)
                };

                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(14.0, 24.0), egui::Sense::hover());

                    ui.painter().rect_filled(rect, 4.0, tint);

                    if ui.selectable_label(self.theme == i, *name).clicked() {
                        self.theme = i;
                    }
                });
            }
        });
    }

    fn workshop_preview(&mut self, ui: &mut egui::Ui, t: f32) {
        self.workshop_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());

            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(crate::vectors::VECTORS[self.vector].name)
                        .size(23.0)
                        .color(self.workshop_accent()),
                );

                ui.add_space(10.0);

                let size = Vec2::new(ui.available_width(), 260.0);

                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());

                ui.painter()
                    .rect_filled(rect, 10.0, Color32::from_rgb(5, 7, 17));

                if let Some(texture) = self.preview_texture {
                    let width = rect.width().min(rect.height() * 16.0 / 9.0);
                    let height = width * 9.0 / 16.0;

                    let image_rect =
                        Rect::from_center_size(rect.center(), Vec2::new(width, height));

                    ui.painter().image(
                        texture,
                        image_rect,
                        Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else if self.vector == 0 {
                    self.preview(ui.painter(), rect);
                } else {
                    Self::studio_preview(ui.painter(), rect, t * self.speed, self.vector);
                }

                ui.add_space(8.0);

                ui.label(
                    RichText::new("LIVE GPU PREVIEW")
                        .size(10.0)
                        .color(Color32::from_gray(135)),
                );

                ui.label(crate::vectors::VECTORS[self.vector].description);

                ui.add_space(20.0);

                let start = egui::Button::new(RichText::new("Start Omnivector").size(20.0))
                    .fill(self.workshop_accent().gamma_multiply(0.30))
                    .stroke(Stroke::new(1.0_f32, self.workshop_accent()))
                    .corner_radius(8.0);

                if ui.add_sized([ui.available_width(), 48.0], start).clicked() {
                    self.mode = Mode::Immersion;
                }

                ui.add_space(10.0);

                ui.checkbox(&mut self.fullscreen, "Launch in fullscreen");
            });
        });
    }

    fn workshop_tools(&mut self, ui: &mut egui::Ui) {
        self.workshop_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());

            ui.label(
                RichText::new("CRAFTING BENCH")
                    .size(12.0)
                    .color(self.workshop_accent()),
            );

            ui.add_space(16.0);

            ui.label("MOTION");

            ui.add(egui::Slider::new(&mut self.speed, 0.1..=3.0).text("Speed"));

            ui.add_space(12.0);

            ui.label("PROCEDURAL VARIATION");

            ui.add(egui::Slider::new(&mut self.seed, 1..=100).text("Seed"));

            ui.add_space(10.0);

            if ui.button("Randomize variation").clicked() {
                let ticks = self.started.elapsed().as_nanos() as u64;
                self.seed = ((ticks ^ (ticks >> 17)) % 100 + 1) as u32;
            }

            if ui.button("Reset parameters").clicked() {
                self.speed = 1.0;
                self.seed = 1;
                self.intensity = 1.0;
                self.hue = 0.0;
                self.saturation = 1.0;
                self.distortion = 0.0;
                self.scale = 1.0;
                self.rotation = 0.0;
                self.symmetry = 1;
                self.palette = 0;
                self.complexity = 1.0;
                self.glow = 1.0;
                self.trails = 0.0;
            }

            ui.add_space(20.0);
            ui.separator();
            ui.add_space(12.0);

            ui.label(
                RichText::new("VISUAL SYNTHESIS")
                    .size(11.0)
                    .color(self.workshop_accent()),
            );
            let palettes = [
                "Original",
                "Ember",
                "Glacier",
                "Aurora",
                "Candyland",
                "Monochrome",
            ];
            egui::ComboBox::from_id_salt("visual_palette")
                .selected_text(palettes[self.palette])
                .show_ui(ui, |ui| {
                    for (i, name) in palettes.iter().enumerate() {
                        ui.selectable_value(&mut self.palette, i, *name);
                    }
                });
            ui.add(egui::Slider::new(&mut self.intensity, 0.0..=2.5).text("Intensity"));
            ui.add(egui::Slider::new(&mut self.hue, 0.0..=360.0).text("Hue"));
            ui.add(egui::Slider::new(&mut self.saturation, 0.0..=2.0).text("Saturation"));
            ui.add(egui::Slider::new(&mut self.distortion, 0.0..=1.0).text("Distortion"));
            ui.add(egui::Slider::new(&mut self.scale, 0.25..=3.0).text("Scale"));
            ui.add(egui::Slider::new(&mut self.rotation, -180.0..=180.0).text("Rotation"));
            ui.add(egui::Slider::new(&mut self.symmetry, 1..=16).text("Symmetry"));
            ui.separator();
            ui.add(egui::Slider::new(&mut self.complexity, 0.25..=2.0).text("Complexity"));
            ui.add(egui::Slider::new(&mut self.glow, 0.0..=3.0).text("Glow"));
            ui.add(
                egui::Slider::new(&mut self.trails, 0.0..=0.98)
                    .text("Trails")
                    .fixed_decimals(2),
            );

            ui.collapsing("Audio modulation", |ui| {
                ui.checkbox(&mut self.audio_enabled, "Enable system audio");

                let status = if self.audio_connected {
                    "WASAPI / Connected"
                } else if self.audio_enabled {
                    "Waiting for audio engine"
                } else {
                    "Audio modulation disabled"
                };

                ui.label(RichText::new(status).size(11.0));

                ui.add(
                    egui::Slider::new(&mut self.audio_sensitivity, 0.0..=3.0).text("Sensitivity"),
                );

                ui.add(egui::Slider::new(&mut self.audio_smoothing, 0.0..=0.95).text("Smoothing"));

                for (i, (name, tint)) in [
                    ("Bass / Scale", Color32::from_rgb(166, 118, 255)),
                    ("Mid / Distortion", Color32::from_rgb(65, 220, 210)),
                    ("High / Glow", Color32::from_rgb(255, 112, 192)),
                    ("RMS / Intensity", Color32::from_rgb(120, 230, 150)),
                ]
                .iter()
                .enumerate()
                {
                    ui.label(*name);
                    ui.add(
                        egui::ProgressBar::new(self.audio_levels[i].clamp(0.0, 1.0)).fill(*tint),
                    );
                }
            });
        });
    }

    fn studio_background(painter: &egui::Painter, rect: Rect, time: f32, theme: usize) {
        let t = time * 0.35;
        let w = rect.width();
        let h = rect.height();

        // Smooth, animated gradient mesh.
        let mut mesh = egui::Mesh::default();
        let cols = 32u32;
        let rows = 20u32;

        for y in 0..=rows {
            for x in 0..=cols {
                let u = x as f32 / cols as f32;
                let v = y as f32 / rows as f32;

                let a = (u * 5.0 + v * 3.0 + t).sin() * 0.5 + 0.5;

                let b = (u * 3.0 - v * 4.0 - t * 0.7).cos() * 0.5 + 0.5;

                let c = Color32::from_rgb(
                    (8.0 + a * 24.0) as u8,
                    (9.0 + b * 22.0) as u8,
                    (25.0 + a * 29.0 + b * 12.0) as u8,
                );

                let c = if theme == 0 {
                    c
                } else {
                    let (_, hue, base) = Self::THEMES[theme];
                    let tint = if theme == 5 {
                        Color32::from_gray(160)
                    } else {
                        color(hue + a * 0.08 + b * 0.06)
                    };
                    let k = 0.035 + a * 0.065 + b * 0.045;
                    Color32::from_rgb(
                        (base[0] as f32 + tint.r() as f32 * k).min(255.0) as u8,
                        (base[1] as f32 + tint.g() as f32 * k).min(255.0) as u8,
                        (base[2] as f32 + tint.b() as f32 * k).min(255.0) as u8,
                    )
                };

                mesh.colored_vertex(Pos2::new(rect.left() + u * w, rect.top() + v * h), c);
            }
        }

        for y in 0..rows {
            for x in 0..cols {
                let a = y * (cols + 1) + x;
                let b = a + 1;
                let c = a + cols + 1;
                let d = c + 1;

                mesh.add_triangle(a, b, c);
                mesh.add_triangle(b, d, c);
            }
        }

        painter.add(Shape::mesh(mesh));

        // Flowing waveform ribbons.
        for i in 0..36 {
            let f = i as f32;
            let mut points = Vec::with_capacity(161);

            for j in 0..=160 {
                let u = j as f32 / 160.0;

                let wave = (u * 7.0 + t + f * 0.09).sin() * h * 0.19
                    + (u * 3.0 - t * 0.7).sin() * h * 0.12;

                let y = rect.top() + h * 0.57 + wave + (f - 18.0) * h * 0.006;

                points.push(Pos2::new(rect.left() + u * w, y));
            }

            let tint = if theme == 5 {
                Color32::from_gray(190)
            } else {
                color((Self::THEMES[theme].1 + f * 0.011 + t.sin() * 0.035).rem_euclid(1.0))
            };

            let alpha = (18.0 + (f * 0.18).sin().abs() * 16.0) as u8;

            let line = Color32::from_rgba_unmultiplied(tint.r(), tint.g(), tint.b(), alpha);

            painter.add(Shape::line(points, Stroke::new(1.6_f32, line)));
        }
    }

    fn studio_preview(painter: &egui::Painter, rect: Rect, time: f32, vector: usize) {
        // Lightweight artistic thumbnails.
        let painter = painter.with_clip_rect(rect);
        let center = rect.center();
        let radius = rect.height() * 0.42;
        let t = time * 0.4;

        for i in 0..12 {
            let f = i as f32;
            let mut points = Vec::with_capacity(129);

            for j in 0..=128 {
                let a = j as f32 / 128.0 * std::f32::consts::TAU;

                let r = radius * (0.15 + f * 0.065);

                let p = match vector {
                    1 => {
                        let r = r * (1.0 + (t + f * 0.4).sin() * 0.15);
                        Vec2::new(a.cos() * r, a.sin() * r)
                    }
                    2 => {
                        let r = r + (a * 3.0 + t + f * 0.5).sin() * radius * 0.18;
                        Vec2::new(a.cos() * r, a.sin() * r)
                    }
                    3 => Vec2::new(
                        (a / std::f32::consts::TAU - 0.5) * rect.width(),
                        (a * 1.5 + t + f * 0.2).sin() * radius * 0.45 + (f - 6.0) * 5.0,
                    ),
                    4 => Vec2::new(a.cos() * r + (f * 3.0 + t).sin() * 40.0, a.sin() * r * 0.6),
                    _ => {
                        let angle = a + f * 0.26 + t;
                        let edge = a.cos().abs().max(a.sin().abs()).max(0.001);

                        Vec2::new(angle.cos() * r / edge, angle.sin() * r / edge)
                    }
                };

                points.push(center + p);
            }

            let tint = color((0.5 + f * 0.045 + t * 0.03).rem_euclid(1.0));

            if vector == 4 {
                for p in points.iter().step_by(24) {
                    painter.circle_filled(*p, 2.0, tint);
                }
            } else {
                painter.add(Shape::line(points, Stroke::new(1.3_f32, tint)));
            }
        }
    }

    fn preview(&self, painter: &egui::Painter, rect: Rect) {
        painter.rect_filled(rect, 12.0, Color32::from_rgb(6, 8, 20));

        let t = self.started.elapsed().as_secs_f32() * self.speed;

        let petals = 6.0 + (self.seed % 7) as f32 * 2.0;

        for i in 0..12 {
            let f = i as f32;
            let points: Vec<Pos2> = (0..=240)
                .map(|j| {
                    let a = j as f32 * std::f32::consts::TAU / 240.0;

                    let r = 8.0 + f * 5.4 + (a * petals + t + f * 0.35).sin() * (3.0 + f * 0.2);

                    rect.center() + Vec2::new(a.cos() * r, a.sin() * r)
                })
                .collect();

            painter.add(Shape::line(
                points,
                Stroke::new(
                    1.4_f32,
                    color(f * 0.07 + t * 0.03 + self.seed as f32 * 0.137),
                ),
            ));
        }
    }
}

fn elastic(x: f32) -> f32 {
    if x <= 0.0 || x >= 1.0 {
        return x;
    }

    1.0 + 2.0_f32.powf(-10.0 * x) * ((x * 10.0 - 0.75) * std::f32::consts::TAU / 3.0).sin()
}

fn color(h: f32) -> Color32 {
    let a = h * std::f32::consts::TAU;

    Color32::from_rgb(
        (170.0 + 80.0 * a.cos()) as u8,
        (170.0 + 80.0 * (a + 2.094).cos()) as u8,
        (170.0 + 80.0 * (a + 4.189).cos()) as u8,
    )
}
