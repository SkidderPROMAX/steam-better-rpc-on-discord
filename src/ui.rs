use super::*;
use crate::design::*;
use eframe::egui::*;
fn label(t: impl Into<String>, size: f32, c: Color32) -> RichText {
    RichText::new(t).size(size).color(c)
}
fn toggle(ui: &mut Ui, b: &mut bool) {
    let (r, res) = ui.allocate_exact_size(vec2(38., 22.), Sense::click());
    if res.clicked() {
        *b = !*b
    }
    let t = ui.ctx().animate_bool(res.id, *b);
    ui.painter().rect_filled(
        r,
        11.,
        if *b {
            VIOLET
        } else {
            Color32::from_rgb(64, 73, 93)
        },
    );
    ui.painter().circle_filled(
        r.left_center() + vec2(11. + 16. * t, 0.),
        7.,
        if *b { BG } else { WHITE },
    );
    res.on_hover_cursor(CursorIcon::PointingHand);
}
fn card() -> Frame {
    Frame::new().fill(CARD).corner_radius(16).inner_margin(20)
}
struct Window {
    art: Art,
    mark: TextureHandle,
    prefs: Settings,
    path: PathBuf,
    tx: Sender<Settings>,
    rx: Receiver<View>,
    v: View,
    tab: usize,
    search: String,
    error: bool,
    updated: Instant,
    addr: String,
}

fn switch(ui: &mut Ui, r: Rect, key: &str, b: &mut bool) {
    let res = ui
        .interact(r, ui.id().with(key), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if res.clicked() {
        *b = !*b
    }
    let t = ui.ctx().animate_bool(res.id, *b);
    let p = ui.painter();
    p.rect_filled(
        r,
        14.,
        if *b {
            VIOLET
        } else {
            Color32::from_rgb(73, 78, 100)
        },
    );
    p.circle_filled(
        r.left_center() + vec2(13. + t * (r.width() - 26.), 0.),
        if res.hovered() { 11. } else { 10. },
        WHITE,
    );
}
impl Window {
    fn sidebar(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let p = ui.painter();
        p.vline(r.right() - 1., r.y_range(), Stroke::new(1_f32, BORDER));
        picture(
            p,
            &self.mark,
            Rect::from_min_size(r.min + vec2(14., 21.), vec2(38., 38.)),
            10,
        );
        text(
            p,
            r.min + vec2(62., 40.),
            "Better Steam RPC",
            15.,
            true,
            WHITE,
            137.,
        );
        for (i, key) in ["Overview", "Library", "Settings"].iter().enumerate() {
            let row = Rect::from_min_size(
                r.min + vec2(10., 97. + 54. * i as f32),
                vec2(r.width() - 21., 46.),
            );
            let res = ui
                .interact(row, Id::new(key), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if res.clicked() {
                self.tab = i;
            }
            if self.tab == i || res.hovered() {
                p.rect_filled(
                    row,
                    9.,
                    if self.tab == i {
                        Color32::from_rgb(61, 62, 162)
                    } else {
                        CARD
                    },
                );
            }
            glyph(p, row.left_center() + vec2(26., 0.), key, 24.);
            text(
                p,
                row.left_center() + vec2(54., 0.),
                key,
                18.,
                self.tab == i,
                WHITE,
                120.,
            );
        }
    }
    fn overview(&mut self, ui: &mut Ui) {
        let v = &self.v;
        let width = ui.available_width();
        let h = (ui.available_height() - 427.).clamp(258., 400.);
        let (r, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
        let p = ui.painter_at(r);
        if let Some(tex) = &self.art.hero {
            picture(&p, tex, r, 0)
        } else {
            p.rect_filled(r, 0., Color32::from_rgb(43, 50, 128));
            for i in 0..24 {
                let offset = vec2(5. * i as f32, -3. * i as f32);
                p.circle_stroke(
                    r.right_center() - vec2(155., 0.) + offset,
                    130.,
                    Stroke::new(1_f32, Color32::from_rgb(99, 113, 215)),
                );
            }
        }
        fade(&p, r, false, 255, 18);
        fade(&p, r, false, 238, 0);
        fade(&p, r, true, 0, 125);
        let title = if v.id == 0 {
            "Waiting for a game"
        } else {
            &v.name
        };
        let icon = self.art.icon.as_ref();
        let x = r.left() + 24.;
        let cy = r.center().y - 43.;
        let show = icon.is_some() && self.prefs.icons;
        if show {
            picture(
                &p,
                icon.unwrap(),
                Rect::from_min_size(pos2(x, cy - 45.), vec2(90., 90.)),
                18,
            )
        }
        let left = if show { x + 110. } else { x };
        let tw = r.right() - left - 18.;
        let size = (tw * 1.65 / title.chars().count().max(1) as f32).clamp(24., 45.);
        text(&p, pos2(left, cy - 20.), title, size, true, WHITE, tw);
        text(
            &p,
            pos2(left, cy + 24.),
            "Better Steam RPC",
            22.,
            false,
            DIM,
            tw,
        );
        let detail = if !self.prefs.enabled {
            "Sharing paused"
        } else if v.id == 0 {
            "Launch a game in Steam to get started."
        } else if v.details.is_empty() {
            &v.source
        } else {
            &v.details
        };
        glyph(&p, pos2(x + 13., cy + 78.), "Game mode", 26.);
        text(
            &p,
            pos2(x + 42., cy + 78.),
            detail,
            18.,
            false,
            WHITE,
            width - 84.,
        );
        let elapsed = now().saturating_sub(v.start);
        let timer = format!(
            "{:02}:{:02}:{:02}",
            elapsed / 3600,
            elapsed / 60 % 60,
            elapsed % 60
        );
        let y = cy + 125.;
        let timed = v.id != 0 && self.prefs.fields[4];
        let mut xx = x;
        if timed {
            glyph(&p, pos2(xx + 12., y), "Elapsed time", 26.);
            text(&p, pos2(xx + 42., y), &timer, 21., true, WHITE, 115.);
            xx += 162.;
            p.vline(xx, y - 13. ..=y + 13., Stroke::new(1_f32, DIM));
            xx += 22.;
        }
        p.circle_filled(
            pos2(xx + 6., y),
            6.,
            if v.live && self.prefs.enabled {
                GREEN
            } else {
                DIM
            },
        );
        let status = if v.status.is_empty() {
            "Connecting..."
        } else {
            &v.status
        };
        text(&p, pos2(xx + 25., y), status, 17., false, WHITE, 170.);
        xx += 191.;
        if xx + 194. < r.right() {
            p.vline(xx, y - 13. ..=y + 13., Stroke::new(1_f32, DIM));
            glyph(&p, pos2(xx + 31., y), "refresh", 23.);
            text(
                &p,
                pos2(xx + 53., y),
                "Refresh every 10s",
                16.,
                false,
                WHITE,
                155.,
            );
        }
        ui.add_space(12.);
        let (area, _) = ui.allocate_exact_size(vec2(width, 389.), Sense::hover());
        let p = ui.painter_at(area);
        let w = (width - 58.) / 2.;
        let mut cards = [Rect::NOTHING; 2];
        for (i, key) in ["Sharing", "Discord Preview"].iter().enumerate() {
            let card = Rect::from_min_size(
                area.min + vec2(20. + (w + 18.) * i as f32, 0.),
                vec2(w, 389.),
            );
            cards[i] = card;
            tile(&p, card, CARD);
            glyph(
                &p,
                card.min + vec2(39., 36.),
                if i == 0 { key } else { "discord" },
                31.,
            );
            text(
                &p,
                card.min + vec2(70., 36.),
                key,
                23.,
                true,
                WHITE,
                w - 75.,
            );
            p.hline(
                card.left() + 22. ..=card.right() - 22.,
                card.top() + 70.,
                Stroke::new(1_f32, BORDER),
            );
        }
        let a = cards[0];
        let prefs = &mut self.prefs;
        switch(
            ui,
            Rect::from_center_size(a.right_top() + vec2(-47., 36.), vec2(53., 28.)),
            "master",
            &mut prefs.enabled,
        );
        for (i, key) in ["Map", "Game mode", "Elapsed time", "Server name", "AFK"]
            .iter()
            .enumerate()
        {
            let y = a.top() + 107. + 60. * i as f32;
            glyph(&p, pos2(a.left() + 41., y), key, 27.);
            text(
                &p,
                pos2(a.left() + 78., y),
                key,
                18.,
                false,
                WHITE,
                w - 155.,
            );
            let option = match i {
                0 => &mut prefs.fields[0],
                1 => &mut prefs.fields[1],
                2 => &mut prefs.fields[4],
                3 => &mut prefs.share_server,
                _ => &mut prefs.show_idle,
            };
            switch(
                ui,
                Rect::from_center_size(pos2(a.right() - 47., y), vec2(48., 26.)),
                key,
                option,
            );
            if i != 4 {
                p.hline(
                    a.left() + 24. ..=a.right() - 24.,
                    y + 30.,
                    Stroke::new(1_f32, BORDER),
                );
            }
        }
        let b = cards[1];
        let inner = Rect::from_min_max(b.min + vec2(20., 90.), b.max - vec2(20., 24.));
        tile(&p, inner, Color32::from_rgb(31, 36, 59));
        let avatar = inner.min + vec2(50., 50.);
        p.circle_filled(avatar, 31., VIOLET);
        glyph(&p, avatar, "discord", 34.);
        p.circle(
            avatar + vec2(23., 20.),
            9.,
            if v.live && prefs.enabled { GREEN } else { DIM },
            Stroke::new(3_f32, CARD),
        );
        text(
            &p,
            inner.min + vec2(97., 36.),
            "Your profile",
            20.,
            true,
            WHITE,
            inner.width() - 108.,
        );
        let playing = if !prefs.enabled {
            "Sharing paused".to_owned()
        } else if v.id == 0 {
            "No game detected".to_owned()
        } else {
            format!("Playing {title}")
        };
        text(
            &p,
            inner.min + vec2(97., 63.),
            &playing,
            16.,
            false,
            DIM,
            inner.width() - 106.,
        );
        let activity = Rect::from_min_max(inner.min + vec2(14., 96.), inner.max - vec2(14., 14.));
        p.rect_filled(activity, 11., CARD);
        if prefs.enabled && v.id != 0 {
            let mut pos = activity.min + vec2(17., 29.);
            if show {
                let sz = (activity.width() * 0.25).min(86.);
                picture(
                    &p,
                    icon.unwrap(),
                    Rect::from_min_size(activity.min + vec2(17., 19.), vec2(sz, sz)),
                    15,
                );
                pos.x += sz + 17.;
            }
            let limit = activity.right() - pos.x - 10.;
            text(&p, pos, title, 19., true, WHITE, limit);
            text(
                &p,
                pos + vec2(0., 25.),
                "Better Steam RPC",
                15.,
                false,
                DIM,
                limit,
            );
            let mut job =
                epaint::text::LayoutJob::simple(v.details.clone(), font(15., false), WHITE, limit);
            job.wrap.max_rows = 2;
            p.galley(pos + vec2(0., 40.), p.layout_job(job), WHITE);
            if timed {
                glyph(
                    &p,
                    activity.left_bottom() + vec2(28., -24.),
                    "Elapsed time",
                    21.,
                );
                text(
                    &p,
                    activity.left_bottom() + vec2(51., -24.),
                    &timer,
                    17.,
                    false,
                    DIM,
                    140.,
                );
            }
        } else {
            text(
                &p,
                activity.left_center() + vec2(17., 0.),
                "No activity to share",
                17.,
                false,
                DIM,
                activity.width() - 30.,
            );
        }
    }

    fn pages(&mut self, ui: &mut Ui) {
        let v = &self.v;
        ui.add_space(20.);
        ui.horizontal(|ui|{
 ui.add_space(12.);
 ui.vertical(|ui|{
 ui.set_width(ui.available_width()-20.);
 match self.tab{
  1=>{card().show(ui,|ui|{
 ui.set_width(ui.available_width());ui.label(label("Installed on Steam",21.,WHITE));ui.add_space(12.);
 ui.add(TextEdit::singleline(&mut self.search).hint_text("Search by title or App ID").desired_width(f32::INFINITY).margin(10.));
 ui.add_space(12.);
 let q=self.search.to_lowercase();
 for (id,name) in &v.games{if !name.to_lowercase().contains(&q)&&!id.to_string().contains(&q){continue}
 ui.horizontal(|ui|{ui.set_min_height(38.);ui.label(label(name,15.,if *id==v.id{VIOLET}else{WHITE}));ui.label(label(id.to_string(),12.,DIM));ui.with_layout(Layout::right_to_left(Align::Center),|ui|{ui.label(label(match id{730|570=>"Game State Integration",252490=>"Optional server monitor",4000=>"Steam profile + map",_=>"Steam activity"},13.,DIM));});});ui.separator();}
 if v.games.is_empty(){ui.label("No Steam manifests found yet.");}
 ui.add_space(16.);
 ui.label(label("Popular games · 200 automatic profiles",19.,WHITE));
 ui.label(label("Sorted by peak concurrent players in this selection. No setup required.",13.,DIM));
 let mut games:Vec<_>=catalog::GAMES.values().filter(|g|q.is_empty()||g.name.to_lowercase().contains(&q)||g.category.to_lowercase().contains(&q)||g.app_id.contains(&q)).collect();
 games.sort_by_key(|g|std::cmp::Reverse(g.peak));
 for g in games{
 ui.horizontal(|ui|{
 ui.label(label(&g.name,14.,WHITE));
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{ui.label(label(g.peak.to_string(),13.,DIM));ui.label(label(&g.category,13.,VIOLET));});
 });
 }
 });},
 _=>{card().show(ui,|ui|{ui.set_width(ui.available_width());ui.label(label("Steam profile & activity",19.,WHITE));ui.add_space(10.);
 let p=&mut self.prefs;
 for (setting,title) in [(&mut p.profile,"Read public Steam activity"),(&mut p.icons,"Square game icon"),(&mut p.stage,"Menu, hub, lobby or in game"),(&mut p.session,"Solo, local or online multiplayer"),(&mut p.share_server,"Share server names from Steam"),(&mut p.show_idle,"Show AFK after inactivity")]{
 ui.horizontal(|ui|{ui.set_min_height(31.);ui.label(label(title,15.,WHITE));ui.with_layout(Layout::right_to_left(Align::Center),|ui|toggle(ui,setting));});}
 if p.show_idle{ui.add(Slider::new(&mut p.idle_minutes,1..=60).text("minutes without Windows input"));}
 ui.label(label("Steam Community receives your Steam account ID to check public activity. Only recognized details are shared. Controller input may not reset AFK.",13.,DIM));
 ui.add_space(15.);ui.label(label("Discovery & servers",19.,WHITE));
 for (i,title) in [(2,"Match score"),(3,"Personal K/D/A"),(5,"Look up missing names on the Steam Store"),(6,"Share monitored Rust server name"),(7,"Share monitored Rust server population")]{
 ui.horizontal(|ui|{ui.set_min_height(38.);ui.label(label(title,15.,WHITE));ui.with_layout(Layout::right_to_left(Align::Center),|ui|toggle(ui,&mut self.prefs.fields[i]));});}
 ui.add_space(12.);ui.label(label("Rust server monitor",18.,WHITE));ui.label(label("Optional. While Rust runs, query a selected server. Population is server-wide and does not indicate your party or connection.",14.,DIM));
 ui.horizontal(|ui|{ui.add(TextEdit::singleline(&mut self.addr).hint_text("host:query-port").margin(8.));if ui.button("Apply").clicked(){self.prefs.server=self.addr.trim().to_string()}});
 ui.add_space(18.);ui.label(&v.config);ui.label(label("Local integrations",18.,WHITE));ui.label(label("CS2 and Dota 2 are configured automatically when installed. Restart the game once after setup. Discord desktop must be running with activity sharing enabled.",14.,DIM));
 });}
 }

 });
 });
    }
}
impl eframe::App for Window {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        while let Ok(view) = self.rx.try_recv() {
            if view.id != self.art.id {
                self.art = Art::load(ctx, view.id)
            }
            self.v = view;
            self.updated = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        let old = self.prefs.clone();
        SidePanel::left("navigation")
            .exact_width(206.)
            .resizable(false)
            .frame(Frame::new().fill(BG))
            .show(ctx, |ui| self.sidebar(ui));
        CentralPanel::default()
            .frame(Frame::new().fill(BG))
            .show(ctx, |ui| {
                ScrollArea::vertical().id_salt(self.tab).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if self.tab == 0 {
                        self.overview(ui)
                    } else {
                        self.pages(ui)
                    }
                    if self.error {
                        ui.colored_label(Color32::LIGHT_RED, "Could not save preferences.");
                    }
                });
            });
        if old != self.prefs {
            self.error =
                fs::write(&self.path, serde_json::to_vec_pretty(&self.prefs).unwrap()).is_err();
            let _ = self.tx.send(self.prefs.clone());
        }
    }
}
pub fn run(
    prefs: Settings,
    path: PathBuf,
    tx: Sender<Settings>,
    rx: Receiver<View>,
) -> eframe::Result {
    let addr = prefs.server.clone();
    eframe::run_native(
        "Better Steam RPC",
        eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_inner_size([1140., 800.])
                .with_min_inner_size([930., 560.])
                .with_icon(brand()),
            ..Default::default()
        },
        Box::new(move |cc| {
            setup(&cc.egui_ctx);
            let data = brand();
            let mark = cc.egui_ctx.load_texture(
                "brand",
                ColorImage::from_rgba_unmultiplied([256, 256], &data.rgba),
                TextureOptions::LINEAR,
            );
            Ok(Box::new(Window {
                mark,
                art: Art::default(),
                prefs,
                path,
                tx,
                rx,
                v: View::default(),
                tab: 0,
                search: String::new(),
                error: false,
                updated: Instant::now(),
                addr,
            }))
        }),
    )
}
