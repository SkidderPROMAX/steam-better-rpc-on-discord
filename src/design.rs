use crate::steam;
use eframe::egui::*;
pub const BG: Color32 = Color32::from_rgb(6, 10, 26);
pub const CARD: Color32 = Color32::from_rgb(16, 21, 43);
pub const BORDER: Color32 = Color32::from_rgb(48, 55, 86);
pub const DIM: Color32 = Color32::from_rgb(195, 201, 232);
pub const WHITE: Color32 = Color32::from_rgb(249, 249, 255);
pub const VIOLET: Color32 = Color32::from_rgb(97, 100, 255);
pub const GREEN: Color32 = Color32::from_rgb(55, 238, 131);
pub fn font(size: f32, bold: bool) -> FontId {
    FontId::new(
        size,
        if bold {
            FontFamily::Name("bold".into())
        } else {
            FontFamily::Proportional
        },
    )
}
pub fn setup(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    let dir = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:/Windows".into()))
        .join("Fonts");
    let mut bold = defs.families[&FontFamily::Proportional].clone();
    for (key, file) in [("bold", "segoeuib.ttf"), ("regular", "segoeui.ttf")] {
        if let Ok(bytes) = std::fs::read(dir.join(file)) {
            defs.font_data
                .insert(key.into(), FontData::from_owned(bytes).into());
            if key == "bold" {
                bold.insert(0, key.into())
            } else {
                defs.families
                    .get_mut(&FontFamily::Proportional)
                    .unwrap()
                    .insert(0, key.into())
            }
        }
    }
    defs.families.insert(FontFamily::Name("bold".into()), bold);
    ctx.set_fonts(defs);
    let mut style = (*ctx.style()).clone();
    style.visuals = Visuals::dark();
    style.visuals.override_text_color = Some(WHITE);
    style.visuals.selection.bg_fill = VIOLET;
    style.visuals.extreme_bg_color = BG;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, BORDER);
    style.text_styles.insert(TextStyle::Body, font(16., false));
    style.text_styles.insert(TextStyle::Button, font(16., true));
    ctx.set_style(style)
}
pub fn brand() -> IconData {
    let im = image::load_from_memory(include_bytes!(concat!(env!("OUT_DIR"), "/brand.ico")))
        .unwrap()
        .to_rgba8();
    IconData {
        width: im.width(),
        height: im.height(),
        rgba: im.into_raw(),
    }
}
pub fn texture(ctx: &Context, id: &str, im: image::RgbaImage) -> TextureHandle {
    ctx.load_texture(
        id,
        ColorImage::from_rgba_unmultiplied(
            [im.width() as usize, im.height() as usize],
            im.as_raw(),
        ),
        TextureOptions::LINEAR,
    )
}
#[derive(Default)]
pub struct Art {
    pub id: u32,
    pub hero: Option<TextureHandle>,
    pub icon: Option<TextureHandle>,
}
impl Art {
    pub fn load(ctx: &Context, id: u32) -> Self {
        let Some(dir) = steam::artwork(id) else {
            return Self {
                id,
                ..Default::default()
            };
        };
        let icon = steam::icon_hash(id)
            .and_then(|h| {
                let steam_root = dir.ancestors().nth(3)?;
                image::open(steam_root.join("steam/games").join(format!("{h}.ico")))
                    .or_else(|_| image::open(dir.join(format!("{h}.jpg"))))
                    .ok()
            })
            .map(|im| texture(ctx, "game", im.to_rgba8()));
        let hero = image::open(dir.join("library_hero.jpg"))
            .ok()
            .map(|im| texture(ctx, "banner", im.to_rgba8()));
        Self { id, hero, icon }
    }
}
pub fn picture(p: &Painter, tex: &TextureHandle, r: Rect, radius: u8) {
    let scale = tex.aspect_ratio() / r.aspect_ratio();
    let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2((1. / scale).min(1.), scale.min(1.)));
    p.add(epaint::RectShape::filled(r, radius, WHITE).with_texture(tex.id(), uv));
}
pub fn fade(p: &Painter, r: Rect, vertical: bool, a: u8, b: u8) {
    let mut mesh = Mesh::default();
    for (i, pos) in [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
    ]
    .into_iter()
    .enumerate()
    {
        let end = if vertical { i >= 2 } else { i == 1 || i == 2 };
        mesh.colored_vertex(
            pos,
            Color32::from_rgba_unmultiplied(5, 9, 27, if end { b } else { a }),
        );
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(mesh);
}
pub fn text(p: &Painter, at: Pos2, s: &str, size: f32, bold: bool, color: Color32, width: f32) {
    let mut job = epaint::text::LayoutJob::simple_singleline(s.into(), font(size, bold), color);
    job.wrap.max_width = width.max(1.);
    job.wrap.max_rows = 1;
    let g = p.layout_job(job);
    p.galley(at - vec2(0., g.size().y / 2.), g, color);
}
pub fn tile(p: &Painter, r: Rect, fill: Color32) {
    p.rect(r, 14., fill, Stroke::new(1_f32, BORDER), StrokeKind::Inside);
}
pub fn glyph(p: &Painter, c: Pos2, key: &str, s: f32) {
    let at = |x: f32, y: f32| c + vec2(x, y) * s / 24.;
    let pen = Stroke::new(1.8 * s / 24., DIM);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(
            pts.iter().map(|&(x, y)| at(x, y)).collect(),
            pen,
        ));
    };
    let ring = |x, y, r: f32| {
        p.circle_stroke(at(x, y), r * s / 24., pen);
    };
    match key {
        "Overview" => line(&[
            (-9., -2.),
            (0., -10.),
            (9., -2.),
            (9., 9.),
            (3., 9.),
            (3., 1.),
            (-3., 1.),
            (-3., 9.),
            (-9., 9.),
            (-9., -2.),
        ]),
        "Library" => {
            line(&[(-10., -4.), (0., -10.), (10., -4.), (0., 1.), (-10., -4.)]);
            for y in [0., 5.] {
                line(&[(-10., y), (0., y + 5.), (10., y)])
            }
        }
        "Settings" => {
            ring(0., 0., 7.);
            ring(0., 0., 2.5);
            for i in 0..8 {
                let d = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4) * s / 24.;
                p.line_segment([c + d * 7., c + d * 10.], pen);
            }
        }
        "Sharing" => {
            ring(-8., 0., 3.);
            for y in [-7., 7.] {
                ring(7., y, 3.);
                line(&[(-5., y * 0.18), (4., y * 0.82)])
            }
        }
        "Map" => {
            line(&[
                (-10., -6.),
                (-3., -9.),
                (4., -6.),
                (10., -9.),
                (10., 6.),
                (4., 9.),
                (-3., 6.),
                (-10., 9.),
                (-10., -6.),
            ]);
            line(&[(-3., -9.), (-3., 6.)]);
            line(&[(4., -6.), (4., 9.)])
        }
        "Elapsed time" => {
            ring(0., 1., 8.);
            line(&[(0., -4.), (0., 1.), (3., 3.)]);
            line(&[(-3., -10.), (3., -10.)])
        }
        "Server name" => {
            for y in [-4., 4.] {
                p.rect_stroke(
                    Rect::from_center_size(at(0., y), vec2(18., 7.) * s / 24.),
                    3.,
                    pen,
                    StrokeKind::Inside,
                );
                p.circle_filled(at(-5., y), 1., DIM);
            }
        }
        "AFK" => {
            ring(0., 0., 9.);
            p.circle_filled(at(4., -4.), s * 0.34, CARD);
            line(&[
                (-3., -10.),
                (-4., -6.),
                (-3., -2.),
                (1., 2.),
                (5., 3.),
                (9., 2.),
            ])
        }
        "refresh" => {
            ring(0., 0., 8.);
            line(&[(3., -4.), (8., -4.), (8., -10.)]);
            line(&[(-3., 4.), (-8., 4.), (-8., 10.)])
        }
        "discord" => {
            p.add(Shape::convex_polygon(
                [
                    (-11., 5.),
                    (-9., -5.),
                    (-5., -8.),
                    (5., -8.),
                    (9., -5.),
                    (11., 5.),
                    (6., 8.),
                    (3., 6.),
                    (-3., 6.),
                    (-6., 8.),
                ]
                .map(|(x, y)| at(x, y))
                .to_vec(),
                WHITE,
                Stroke::NONE,
            ));
            for x in [-4., 4.] {
                p.circle_filled(at(x, 0.), s * 0.09, CARD);
            }
        }
        _ => {
            line(&[
                (-10., 7.),
                (-11., 4.),
                (-8., -5.),
                (-6., -7.),
                (6., -7.),
                (8., -5.),
                (11., 4.),
                (10., 7.),
                (7., 7.),
                (4., 3.),
                (-4., 3.),
                (-7., 7.),
                (-10., 7.),
            ]);
            line(&[(-7., -2.), (-3., -2.)]);
            line(&[(-5., -4.), (-5., 0.)]);
            for (x, y) in [(4., -1.), (6., -3.)] {
                p.circle_filled(at(x, y), 1.2, DIM);
            }
        }
    }
}
