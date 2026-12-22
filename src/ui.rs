use super::*;
use eframe::egui::*;
const BG: Color32 = Color32::from_rgb(12, 15, 23);
const CARD: Color32 = Color32::from_rgb(24, 29, 42);
const DIM: Color32 = Color32::from_rgb(161, 173, 196);
const MINT: Color32 = Color32::from_rgb(111, 240, 201);
const WHITE: Color32 = Color32::from_rgb(242, 246, 255);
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
            MINT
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
impl eframe::App for Window {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        while let Ok(view) = self.rx.try_recv() {
            self.v = view;
            self.updated = Instant::now()
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        let old = self.prefs.clone();
        let v = &self.v;
        let panel = CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(26));
        panel.show(ctx,|ui|{
 ui.horizontal(|ui|{
 let (r,_)=ui.allocate_exact_size(vec2(40.,40.),Sense::hover());
 ui.painter().rect_filled(r,12.,MINT);
 for (i,h) in [10.,23.,16.].iter().enumerate(){let x=r.center().x+(i as f32-1.)*7.;ui.painter().rect_filled(Rect::from_center_size(pos2(x,r.center().y),vec2(4.,*h)),2.,BG);}
 ui.add_space(5.);
 ui.vertical(|ui|{ui.label(label("Steam Better RPC",21.,WHITE).strong());ui.label(label("DISCORD PRESENCE",10.,DIM));});
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{toggle(ui,&mut self.prefs.enabled);ui.label(label(if self.prefs.enabled{"Sharing on"}else{"Sharing off"},14.,WHITE));});
 });
 ui.add_space(20.);
 ui.horizontal(|ui|{for (i,title) in ["Overview","Game library","Settings"].iter().enumerate(){
 if ui.add(Button::new(label(*title,14.,if i==self.tab{BG}else{DIM}).strong()).fill(if i==self.tab{MINT}else{BG}).corner_radius(9).min_size(vec2(120.,34.))).clicked(){self.tab=i}
 }});
 ui.add_space(16.);
 ScrollArea::vertical().show(ui,|ui|{
 ui.set_min_width(ui.available_width());
 match self.tab{
 0=>{
 let (r,_)=ui.allocate_exact_size(vec2(ui.available_width(),186.),Sense::hover());
 let p=ui.painter_at(r);p.rect_filled(r,18.,Color32::from_rgb(36,40,73));
 let center=r.right_center()-vec2(82.,0.);
 for i in 0..13{let a=i as f32*0.16;let pts=(0..100).map(|j|{let t=j as f32*std::f32::consts::TAU/100.;center+emath::Rot2::from_angle(a)*vec2(116.*t.cos(),40.*t.sin())}).collect();p.add(Shape::closed_line(pts,Stroke::new(1.3_f32,Color32::from_rgb(98+i*6,110+i*9,228))));}
 let text=|y,s:&str,size,c|{p.with_clip_rect(Rect::from_min_max(r.min,r.max-vec2(180.,0.))).text(r.min+vec2(24.,y),Align2::LEFT_CENTER,s,FontId::proportional(size),c);};
 text(30.,if v.status.is_empty(){"Connecting…"}else{&v.status},15.,if v.live{MINT}else{DIM});
 text(78.,if v.id==0{"Waiting for a game"}else{&v.name},30.,WHITE);
 text(107.,if v.id==0{"Launch a game in Steam to get started."}else if !self.prefs.enabled{"Sharing is paused."}else{"Better Steam RPC"},15.,WHITE);
 if self.prefs.enabled{text(131.,&v.details,14.,MINT);}
 if v.id!=0{let elapsed=now().saturating_sub(v.start);let timer=if self.prefs.fields[4]{format!("    /    {:02}:{:02}:{:02}",elapsed/3600,elapsed/60%60,elapsed%60)}else{String::new()};text(155.,&format!("{}    /    App {}{}",v.source,v.id,timer),13.,DIM);}
 ui.add_space(16.);
 card().show(ui,|ui|{
 ui.set_width(ui.available_width());
 ui.label(label("Shared details",18.,WHITE).strong());
 ui.add_space(8.);
 for i in [0,1,2,3,4]{ui.horizontal(|ui|{ui.set_min_height(31.);ui.label(label(["Map","Game mode or hero","Match score","Personal K/D/A","Elapsed time"][i],15.,WHITE));ui.with_layout(Layout::right_to_left(Align::Center),|ui|{toggle(ui,&mut self.prefs.fields[i]);});});}
 ui.add_space(6.);ui.label(label("Available fields depend on the game. Changes are saved automatically.",13.,DIM));
 });
 ui.add_space(12.);
 ui.label(label(format!("{} Steam apps    /    Refresh every 10s    /    Last check {}s ago",v.games.len(),self.updated.elapsed().as_secs()),13.,DIM));
 if !v.config.is_empty(){ui.label(label(&v.config,13.,MINT));}
 },
 1=>{card().show(ui,|ui|{
 ui.set_width(ui.available_width());ui.label(label("Installed on Steam",21.,WHITE));ui.add_space(12.);
 ui.add(TextEdit::singleline(&mut self.search).hint_text("Search by title or App ID").desired_width(f32::INFINITY).margin(10.));
 ui.add_space(12.);
 let q=self.search.to_lowercase();
 for (id,name) in &v.games{if !name.to_lowercase().contains(&q)&&!id.to_string().contains(&q){continue}
 ui.horizontal(|ui|{ui.set_min_height(38.);ui.label(label(name,15.,if *id==v.id{MINT}else{WHITE}));ui.label(label(id.to_string(),12.,DIM));ui.with_layout(Layout::right_to_left(Align::Center),|ui|{ui.label(label(match id{730|570=>"Game State Integration",252490=>"Optional server monitor",4000=>"Steam profile + map",_=>"Steam activity"},13.,DIM));});});ui.separator();}
 if v.games.is_empty(){ui.label("No Steam manifests found yet.");}
 ui.add_space(16.);
 ui.label(label("Popular games · 200 automatic profiles",19.,WHITE));
 ui.label(label("Sorted by peak concurrent players in this selection. No setup required.",13.,DIM));
 let mut games:Vec<_>=catalog::GAMES.values().filter(|g|q.is_empty()||g.name.to_lowercase().contains(&q)||g.category.to_lowercase().contains(&q)||g.app_id.contains(&q)).collect();
 games.sort_by_key(|g|std::cmp::Reverse(g.peak));
 for g in games{
 ui.horizontal(|ui|{
 ui.label(label(&g.name,14.,WHITE));
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{ui.label(label(g.peak.to_string(),13.,DIM));ui.label(label(&g.category,13.,MINT));});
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
 for (i,title) in [(5,"Look up missing names on the Steam Store"),(6,"Share monitored Rust server name"),(7,"Share monitored Rust server population")]{
 ui.horizontal(|ui|{ui.set_min_height(38.);ui.label(label(title,15.,WHITE));ui.with_layout(Layout::right_to_left(Align::Center),|ui|toggle(ui,&mut self.prefs.fields[i]));});}
 ui.add_space(12.);ui.label(label("Rust server monitor",18.,WHITE));ui.label(label("Optional. While Rust runs, query a selected server. Population is server-wide and does not indicate your party or connection.",14.,DIM));
 ui.horizontal(|ui|{ui.add(TextEdit::singleline(&mut self.addr).hint_text("host:query-port").margin(8.));if ui.button("Apply").clicked(){self.prefs.server=self.addr.trim().to_string()}});
 ui.add_space(18.);ui.label(label("Local integrations",18.,WHITE));ui.label(label("CS2 and Dota 2 are configured automatically when installed. Restart the game once after setup. Discord desktop must be running with activity sharing enabled.",14.,DIM));
 });}
 }
 if self.error{ui.colored_label(Color32::LIGHT_RED,"Could not save preferences.");}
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
        "Steam Better RPC",
        eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_inner_size([780., 700.])
                .with_min_inner_size([600., 490.]),
            ..Default::default()
        },
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(Visuals::dark());
            Ok(Box::new(Window {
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
