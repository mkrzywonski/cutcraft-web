//! CutCraft's desktop presentation. The browser owns only interaction drafts and cached drawing;
//! all project changes are revision-checked commands sent to the existing controller.
mod artwork;
mod canvas;
pub mod chrome;
mod dialogs;
mod mat;
mod motion;
pub mod pages;
mod panels;
mod phone;
mod phone_menu;
mod toolbar;
#[cfg(target_arch = "wasm32")]
mod web;

use cutcraft_web_protocol::{Geometry, SessionSnapshot};
use egui::{Color32, Response, Ui};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Remote {
    pub snapshot: SessionSnapshot,
    pub geometry: Geometry,
    pub state: Value,
    /// The Library, Cutters and Settings screens' data, by key.
    pub pages: Value,
    /// This page's origin, for the MCP address.
    pub origin: String,
    pub uploads: Value,
    pub fonts: Value,
    pub me: Value,
    pub cut_preview: Value,
    pub cut_history: Value,
    pub last_execution_preview: Value,
    pub history_error: String,
    pub start_recovery: Value,
    pub preferences: Value,
    pub connected: bool,
    pub pending: bool,
    pub cutter_request: String,
    pub stopping_cutter: String,
    pub cancelling: bool,
    pub message: String,
    pub result: Value,
    pub result_id: u64,
    pub picture: String,
    pub picture_id: String,
    pub picture_key: String,
    pub picture_source: String,
    pub picture_region: Option<[f64; 4]>,
}
#[derive(Clone, Serialize)]
pub struct Intent {
    pub action: String,
    pub params: Value,
}
#[derive(Clone, Default)]
pub struct Dialog {
    /// Drawn at least once: an editor starts at its top, not where the last one was scrolled.
    pub shown: bool,
    pub kind: String,
    pub title: String,
    pub value: Value,
    pub original: Option<String>,
    pub search: String,
    pub selected: Option<String>,
    pub default_preset: bool,
}
pub struct Desktop {
    unprepared_cut_preview: bool,
    art_settle_until: f64,
    art_sent: Option<cutcraft_web_protocol::PictureRequest>,
    presentation_identity: Option<(String, String, String, String)>,
    pub remote: Remote,
    pub intents: Vec<Intent>,
    pub dialog: Option<Dialog>,
    pub fields: BTreeMap<String, String>,
    pub edit_fences: BTreeMap<String, (String, u64, String)>,
    pub controls: BTreeMap<String, [f32; 4]>,
    pub texture: Option<egui::TextureHandle>,
    pub texture_id: String,
    pub texture_source: String,
    pub texture_region: Option<[f64; 4]>,
    pub highlight: Vec<String>,
    pub peek: Vec<String>,
    pub zoom: f32,
    pub pan: egui::Vec2,
    pub drag_start: Option<canvas::CanvasDrag>,
    pub drag_delta: egui::Vec2,
    pub drag_settling: Option<canvas::Settling>,
    pub target: String,
    pub show_test: bool,
    pub tool_motion: bool,
    pub order: f32,
    pub playing: bool,
    pub cutter: String,
    pub last_result: u64,
    /// The refusal already dealt with, by result and message, so it isn't shown again. Any other
    /// message still shows, such as one about Stop.
    pub settled: Option<(u64, String)>,
    pub close_after_save: bool,
    pub reviewed_tests: u64,
    pub dark: bool,
    /// Phone arrangement (narrow windows): one full-screen view at a time.
    pub phone: bool,
    pub phone_tab: phone::PhoneTab,
    pub phone_menu: bool,
    pub phone_cards: phone_menu::Cards,
    pub taps: phone::Taps,
    /// Whether an arrangement has been chosen yet; the first frame uses the plain threshold.
    arranged: bool,
    /// The Library, Cutters or Settings screen, when one is open instead of the workspace.
    pub page: Option<pages::Page>,
    pub pages: pages::PageState,
    /// Pictures for the screens, by server path, as the browser fetched them.
    pub thumbs: BTreeMap<String, Vec<u8>>,
    /// Pictures the screens drew this frame that the browser hasn't supplied yet.
    pub wanted_thumbs: Vec<String>,
    /// Formats a time for people; the browser supplies its local time.
    pub when: fn(f64) -> String,
}
impl Default for Desktop {
    fn default() -> Self {
        Self {
            unprepared_cut_preview: false,
            presentation_identity: None,
            art_settle_until: 0.,
            art_sent: None,
            remote: Remote::default(),
            intents: vec![],
            dialog: None,
            fields: BTreeMap::new(),
            edit_fences: BTreeMap::new(),
            controls: BTreeMap::new(),
            texture: None,
            texture_id: String::new(),
            texture_source: String::new(),
            texture_region: None,
            highlight: vec![],
            peek: vec![],
            zoom: 1.,
            pan: egui::Vec2::ZERO,
            drag_start: None,
            drag_delta: egui::Vec2::ZERO,
            drag_settling: None,
            target: "design".into(),
            show_test: false,
            tool_motion: false,
            order: 1.,
            playing: false,
            cutter: String::new(),
            last_result: 0,
            settled: None,
            close_after_save: false,
            reviewed_tests: 0,
            dark: false,
            phone: false,
            phone_tab: phone::PhoneTab::default(),
            phone_menu: false,
            phone_cards: Default::default(),
            taps: Default::default(),
            arranged: false,
            page: None,
            pages: pages::PageState::default(),
            thumbs: BTreeMap::new(),
            wanted_thumbs: vec![],
            when: pages::utc_time,
        }
    }
}
impl Desktop {
    fn sync_presentation_identity(&mut self) {
        let source = self
            .remote
            .snapshot
            .design
            .as_ref()
            .map(|d| {
                if d.opened_source_sha256.is_empty() {
                    d.source_sha256.clone()
                } else {
                    d.opened_source_sha256.clone()
                }
            })
            .unwrap_or_default();
        let identity = (
            text(&self.remote.me["mode"]).to_owned(),
            text(&self.remote.me["principal"]).to_owned(),
            self.remote.snapshot.incarnation.clone(),
            source,
        );
        if self
            .presentation_identity
            .as_ref()
            .is_some_and(|old| old != &identity)
        {
            self.dialog = None;
            self.fields.clear();
            self.edit_fences.clear();
            self.intents.clear();
            self.highlight.clear();
            self.peek.clear();
            self.texture = None;
            self.texture_id.clear();
            self.texture_source.clear();
            self.texture_region = None;
            self.art_settle_until = 0.;
            self.art_sent = None;
            self.drag_start = None;
            self.drag_settling = None;
            self.drag_delta = egui::Vec2::ZERO;
            self.pan = egui::Vec2::ZERO;
            self.zoom = 1.;
            self.playing = false;
            self.order = 1.;
            self.close_after_save = false;
            self.reviewed_tests = 0;
            self.last_result = self.remote.result_id;
            self.page = None;
            self.pages = pages::PageState::default();
            self.thumbs.clear();
            self.wanted_thumbs.clear();
        }
        self.presentation_identity = Some(identity);
    }

    pub fn send(&mut self, action: &str, params: Value) {
        // Opening a design or showing another view returns to the workspace.
        if matches!(action, "open" | "upload")
            || (action == "command" && params["id"] == "view.show")
        {
            self.page = None;
        }
        self.intents.push(Intent {
            action: action.into(),
            params,
        });
    }
    pub fn command(&mut self, id: &str, params: Value) {
        self.send("command", json!({"id": id, "params": params,"incarnation":self.remote.snapshot.incarnation,"revision":self.remote.snapshot.revision}));
    }
    pub fn screen(&self) -> &str {
        let screen = self.remote.snapshot.ui.screen.as_str();
        // The phone chooses its view locally (spec: compact pages never call view.show), except for
        // the cut screens, which are a shared mode entered and left through commands.
        if self.phone && !matches!(screen, "cut" | "test-cut") {
            return match self.phone_tab {
                phone::PhoneTab::Artwork | phone::PhoneTab::Lines => "side-by-side",
                phone::PhoneTab::Overlay => "overlay",
                phone::PhoneTab::Preview => "mat",
                phone::PhoneTab::Controls => screen,
            };
        }
        screen
    }
    pub fn has_design(&self) -> bool {
        self.remote.snapshot.design.is_some()
    }
    pub fn ready(&self) -> bool {
        self.remote
            .snapshot
            .design
            .as_ref()
            .is_some_and(|d| d.cut_ready && d.sheet.as_ref().is_some_and(|s| s.plan_valid))
    }
    pub fn enabled(&self, id: &str) -> bool {
        if id == "history.undo" && list(&self.remote.snapshot.ui.history["undo"]).is_empty() {
            return false;
        }
        if id == "history.redo" && list(&self.remote.snapshot.ui.history["redo"]).is_empty() {
            return false;
        }
        !self.remote.pending
            && self.remote.connected
            && self
                .remote
                .snapshot
                .ui
                .commands
                .iter()
                .any(|c| c["id"] == id && c["enabled"] == true)
    }
    pub fn record(&mut self, label: &str, r: &Response) {
        self.controls.insert(
            label.into(),
            [r.rect.min.x, r.rect.min.y, r.rect.max.x, r.rect.max.y],
        );
    }
    /// Keep short visible labels separate from a control's stable identity.
    pub fn named_button(&mut self, ui: &mut Ui, label: &str, id: &str, enabled: bool) -> bool {
        let response = ui
            .push_id(id, |ui| ui.add_enabled(enabled, egui::Button::new(label)))
            .inner;
        self.record(id, &response);
        response.clicked()
    }
    pub fn button(&mut self, ui: &mut Ui, label: &str, enabled: bool) -> bool {
        let r = ui.add_enabled(enabled, egui::Button::new(label));
        self.record(label, &r);
        r.clicked()
    }
    pub fn action_button(&mut self, ui: &mut Ui, label: &str, id: &str, params: Value) {
        if self.button(ui, label, self.enabled(id)) {
            self.command(id, params);
        }
    }
    /// Whether the last action was refused and nobody has moved on from it yet.
    pub fn refused(&self) -> bool {
        self.remote.result.get("error_code").is_some() && self.has_message()
    }
    pub fn has_message(&self) -> bool {
        !self.remote.message.is_empty()
            && self
                .settled
                .as_ref()
                .is_none_or(|(id, m)| *id != self.remote.result_id || *m != self.remote.message)
    }
    pub fn settle(&mut self) {
        if self.refused() {
            self.settled = Some((self.remote.result_id, self.remote.message.clone()));
        }
    }
    pub fn open_dialog(&mut self, kind: &str, title: &str) {
        if self.phone && dialogs::fills_phone(kind) {
            // It takes the place of the page that was showing, and leaves nothing behind it.
            self.page = None;
            self.phone_menu = false;
        }
        self.dialog = Some(Dialog {
            kind: kind.into(),
            title: title.trim_end_matches('…').into(),
            ..Default::default()
        });
    }
    fn cancel_preparation_button(&mut self, ui: &mut Ui) {
        if let Some(key) = self.remote.snapshot.busy_key.clone()
            && self.named_button(
                ui,
                if self.remote.cancelling {
                    "Cancelling…"
                } else {
                    "Cancel preparation"
                },
                "Cancel preparation",
                self.remote.connected && !self.remote.cancelling,
            )
        {
            self.send(
                "cancel-preparation",
                json!({
                    "key":key, "incarnation":self.remote.snapshot.incarnation
                }),
            );
        }
    }
    pub fn frame(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        self.sync_presentation_identity();
        self.controls.clear();
        self.dark = self.remote.snapshot.ui.dark;
        if self.remote.result_id != self.last_result {
            self.last_result = self.remote.result_id;
            if self.remote.result["error_code"] == "saved-elsewhere" {
                self.open_dialog("save-conflict", "This project was saved elsewhere");
            }
            if self.remote.result.get("close_dialog") == Some(&Value::Bool(true)) {
                self.dialog_finished();
            }
        }
        ctx.set_theme(if self.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        let mut style = (**root.style()).clone();
        style.visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        let size = self.remote.snapshot.ui.font_size;
        let size = if size >= 10. { size } else { 14. };
        style.text_styles = egui::Style::default().text_styles;
        for font in style.text_styles.values_mut() {
            font.size *= size / 14.;
        }
        let current = self.arranged.then_some(self.phone);
        self.phone = phone::phone_arrangement(current, ctx.content_rect().size());
        self.arranged = true;
        if self.phone {
            // Thumb-sized targets: Apple and Google both recommend ~44–48 points.
            style.spacing.item_spacing = egui::vec2(10., 10.);
            style.spacing.button_padding = egui::vec2(14., 10.);
            style.spacing.interact_size.y = 40.;
            for font in style.text_styles.values_mut() {
                font.size *= 1.1;
            }
        } else {
            style.spacing.item_spacing = egui::vec2(8., 7.);
            style.spacing.button_padding = egui::vec2(10., 6.);
        }
        style.visuals.selection.bg_fill = Color32::from_rgb(24, 112, 96);
        style.visuals.selection.stroke.color = Color32::WHITE;
        ctx.set_global_style(style.clone());
        root.set_style(style);
        if self.remote.me["login_required"] == true
            || self.remote.me["must_change"] == true
            || self.remote.me["mode"] == "locked"
        {
            egui::CentralPanel::default().show(root, |ui| self.login(ui));
            return;
        }
        self.keyboard(&ctx);
        self.wanted_thumbs.clear();
        if self.phone {
            self.phone_frame(root);
            self.dialogs(&ctx);
            return;
        }
        egui::Panel::top("chrome").show(root, |ui| {
            self.menus(ui);
            ui.separator();
            self.toolbar(ui);
        });
        egui::Panel::bottom("status").show(root, |ui| self.status(ui));
        if self.page.is_some() {
            egui::CentralPanel::default().show(root, |ui| self.page_view(ui));
        } else if matches!(self.screen(), "cut" | "test-cut") {
            egui::CentralPanel::default().show(root, |ui| self.cutting(ui));
        } else {
            if self.has_design() {
                egui::Panel::right("controls")
                    .default_size(340.)
                    .min_size(270.)
                    .resizable(true)
                    .show(root, |ui| self.panel(ui));
            }
            egui::CentralPanel::default().show(root, |ui| self.canvas(ui));
        }
        self.dialogs(&ctx);
    }
    /// Connection, busy work, cancellation and the latest message: one line at the bottom.
    pub fn status(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(
                if self.remote.connected {
                    Color32::from_rgb(30, 115, 80)
                } else {
                    Color32::from_rgb(160, 60, 40)
                },
                if self.remote.connected {
                    "● Connected"
                } else {
                    "● Reconnecting — edits unavailable"
                },
            );
            if self.remote.pending || self.remote.snapshot.busy.is_some() {
                ui.spinner();
                ui.label(
                    self.remote
                        .snapshot
                        .busy
                        .as_deref()
                        .unwrap_or("Applying change…"),
                );
            }
            if self.dialog.is_none() {
                self.cancel_preparation_button(ui);
            }
            if self.has_message() {
                ui.label(&self.remote.message);
            }
        });
    }
    fn login(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui|{
            ui.add_space(70.);
            if self.remote.me["mode"]=="locked" {ui.heading("Account recovery required");ui.label("The server's account file could not be read. Ask the administrator to restore it or reset the administrator account from the command line.");return;}
            let change=self.remote.me["must_change"]==true;
            ui.heading(if change {"Choose a new password"} else {"Sign in to CutCraft"});
            if !change {
                let r=ui.add(egui::TextEdit::singleline(self.fields.entry("username".into()).or_default()).hint_text("Username"));self.record("Username",&r);editable(ui,&r);
            }
            let r=ui.add(egui::TextEdit::singleline(self.fields.entry("password".into()).or_default()).password(true).hint_text(if change {"Current password"}else{"Password"}));self.record("Password",&r);editable(ui,&r);
            if change {
                let r=ui.add(egui::TextEdit::singleline(self.fields.entry("new-password".into()).or_default()).password(true).hint_text("New password"));self.record("New password",&r);editable(ui,&r);
                if self.button(ui,"Change password",!self.remote.pending) {
                    let old=self.fields.remove("password").unwrap_or_default();let new=self.fields.remove("new-password").unwrap_or_default();
                    self.send("password",json!({"old":old,"new":new}));
                }
                if self.button(ui,"Sign out",!self.remote.pending){self.send("logout",json!({}));}
            } else if self.button(ui,"Sign in",!self.remote.pending) {
                let password=self.fields.remove("password").unwrap_or_default();self.send("login",json!({"username":self.fields.get("username"),"password":password}));
            }
            ui.label(&self.remote.message);
        });
    }
}
/// Text and number fields record where they are, so the page can give the browser's hidden
/// keyboard input focus during the tap itself: iOS opens its keyboard only inside the touch event.
pub fn editable(ui: &Ui, r: &Response) {
    // The keyboard's arrival shortens the window: keep the field being typed in on screen.
    let height = ui.ctx().content_rect().height();
    let seen = r.id.with("window-height");
    let before = ui.data_mut(|d| d.get_temp::<f32>(seen));
    ui.data_mut(|d| d.insert_temp(seen, height));
    if r.has_focus() && before.is_some_and(|before| before != height) {
        r.scroll_to_me(None);
    }
    // Only where a tap would reach the field: not scrolled away, behind a dialog or under a list.
    let shown = r.rect.intersect(ui.clip_rect());
    if !r.enabled()
        || !shown.is_positive()
        || !ui.memory(|m| m.allows_interaction(ui.layer_id()))
        || egui::Popup::is_any_open(ui.ctx())
    {
        return;
    }
    let rect = [shown.min.x, shown.min.y, shown.max.x, shown.max.y];
    ui.ctx().data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<[f32; 4]>>(egui::Id::new(EDITABLES))
            .push(rect)
    });
}
/// A one-line text field, as tall as a button where buttons are sized for fingers.
pub fn line<'t>(ui: &Ui, value: &'t mut String) -> egui::TextEdit<'t> {
    let field = egui::TextEdit::singleline(value);
    if ui.spacing().interact_size.y < 36. {
        return field;
    }
    field
        .margin(egui::vec2(8., 10.))
        .desired_width(f32::INFINITY)
}
/// A slider and its number, which can also be typed.
pub fn slider<N: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    label: &str,
) -> Response {
    ui.horizontal(|ui| {
        let slider = ui.add(egui::Slider::new(value, range.clone()).show_value(false));
        let speed = (range.end().to_f64() - range.start().to_f64()) / 100.;
        let number = ui.add(
            egui::DragValue::new(value)
                .range(range)
                .speed(speed)
                .max_decimals(if N::INTEGRAL { 0 } else { 2 }),
        );
        editable(ui, &number);
        let caption = ui.label(label);
        slider
            .labelled_by(caption.id)
            .union(number.labelled_by(caption.id))
    })
    .inner
}
const EDITABLES: &str = "cutcraft-editable-rects";
/// This frame's editable rectangles, cleared for the next frame.
pub fn take_editables(ctx: &egui::Context) -> Vec<[f32; 4]> {
    ctx.data_mut(|d| d.remove_temp::<Vec<[f32; 4]>>(egui::Id::new(EDITABLES)))
        .unwrap_or_default()
}
pub fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
pub fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.)
}
pub fn list(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

#[cfg(test)]
mod identity_tests {
    use super::*;

    #[test]
    fn preparation_cancel_stays_clickable_while_edits_are_pending() {
        let mut desktop = Desktop::default();
        desktop.remote.connected = true;
        desktop.remote.pending = true;
        desktop.remote.snapshot.incarnation = "current-session".into();
        desktop.remote.snapshot.busy = Some("Making cut-ready…".into());
        desktop.remote.snapshot.busy_key = Some("current-preparation".into());
        let ctx = egui::Context::default();
        let frame = |desktop: &mut Desktop, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1280., 900.),
                    )),
                    events,
                    ..Default::default()
                },
                |root| desktop.frame(root),
            );
            output.textures_delta.clear();
        };
        for _ in 0..3 {
            frame(&mut desktop, vec![]);
        }
        let rect = desktop.controls["Cancel preparation"];
        let pos = egui::pos2((rect[0] + rect[2]) / 2., (rect[1] + rect[3]) / 2.);
        frame(&mut desktop, vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(
                &mut desktop,
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
        }
        assert_eq!(desktop.intents.len(), 1);
        assert_eq!(desktop.intents[0].action, "cancel-preparation");
        assert_eq!(
            desktop.intents[0].params,
            json!({"key":"current-preparation","incarnation":"current-session"})
        );
        desktop.remote.snapshot.busy = None;
        desktop.remote.snapshot.busy_key = None;
        frame(&mut desktop, vec![]);
        assert!(!desktop.controls.contains_key("Cancel preparation"));
    }

    #[test]
    fn appearance_changes_reach_the_root_and_popup_style() {
        let mut desktop = Desktop::default();
        let ctx = egui::Context::default();
        for dark in [false, true, false, true] {
            desktop.remote.snapshot.ui.dark = dark;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1280., 800.),
                    )),
                    ..Default::default()
                },
                |root| {
                    desktop.frame(root);
                    assert_eq!(root.visuals().dark_mode, dark);
                },
            );
            output.textures_delta.clear();
            assert_eq!(
                ctx.theme(),
                if dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                }
            );
            assert_eq!(ctx.style_of(ctx.theme()).visuals.dark_mode, dark);
        }
    }

    #[test]
    fn another_account_cannot_inherit_dialog_drafts_or_pending_actions() {
        let mut desktop = Desktop::default();
        desktop.remote.me = json!({"mode":"users","principal":"first-account"});
        desktop.remote.snapshot.incarnation = "session".into();
        desktop.remote.snapshot.design = Some(cutcraft_web_protocol::DesignView {
            opened_source_sha256: "original-file".into(),
            ..Default::default()
        });
        desktop.sync_presentation_identity();
        desktop.open_dialog("save", "Save private project");
        desktop.fields.insert("name".into(), "Private name".into());
        desktop.reviewed_tests = 3;
        desktop.send("save", json!({}));
        desktop.remote.snapshot.revision += 1;
        desktop
            .remote
            .snapshot
            .design
            .as_mut()
            .unwrap()
            .source_sha256 = "another-page".into();
        desktop.sync_presentation_identity();
        assert!(
            desktop.dialog.is_some(),
            "an answer in the same source retains interaction drafts"
        );
        desktop.remote.me["principal"] = json!("second-account");
        desktop.sync_presentation_identity();
        assert!(desktop.dialog.is_none());
        assert!(desktop.fields.is_empty());
        assert!(desktop.intents.is_empty());
        assert_eq!(desktop.reviewed_tests, 0);
    }
}
