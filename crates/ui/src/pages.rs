//! The household screens: Library, Cutters and Settings (developer decision #216). They are the
//! same in both arrangements: on a computer they fill the area under the menus and toolbar, on a
//! phone the screen under its top bar. Cutting itself stays on the Cut and Test Cut screens;
//! these screens only show the cutters and manage their queues.
use crate::{Desktop, Dialog, list, number, text};
use egui::{Color32, RichText, Ui, vec2};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    Library,
    Deleted,
    Project(String),
    Cutters,
    Settings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Name,
    LastCut,
    Newest,
}

/// Browsing for a destination folder: the folder or project being moved, and where the picker is.
#[derive(Clone, Debug)]
struct Picker {
    moving: Moving,
    path: Vec<String>,
}
#[derive(Clone, Debug)]
enum Moving {
    Folder(Vec<String>),
    Project { id: String, from: Vec<String> },
}

/// Local view state for the screens. Server data arrives in `Remote::pages`, by key.
#[derive(Default)]
pub struct PageState {
    pub path: Vec<String>,
    pub search: String,
    pub sort: Sort,
    confirming: Option<String>,
    picker: Option<Picker>,
    /// What has been asked for, by key, and from where, so it is asked for once and can be
    /// asked for again after a change.
    requested: BTreeMap<String, String>,
    textures: BTreeMap<String, egui::TextureHandle>,
    failed_textures: BTreeSet<String>,
    polled: f64,
}

/// Percent-encodes one URL component.
pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A time as a date and time, in UTC. The browser replaces this with the person's local time.
pub fn utc_time(unix: f64) -> String {
    if unix <= 0. {
        return "never".into();
    }
    let secs = unix as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y}-{m:02}-{d:02} {:02}:{:02} UTC",
        rem / 3600,
        rem % 3600 / 60
    )
}

/// A duration in plain words: "9 s", "3 min", "1 h 5 min".
pub fn minutes(seconds: f64) -> String {
    let s = seconds.max(0.).round() as u64;
    if s < 60 {
        return format!("{s} s");
    }
    let m = (s as f64 / 60.).round() as u64;
    if m >= 60 {
        format!("{} h {} min", m / 60, m % 60)
    } else {
        format!("{m} min")
    }
}

fn inches(mm: f64) -> String {
    format!("{:.1} in", mm / 25.4)
}

fn library_path(path: &[String]) -> String {
    format!("/api/v1/library?path={}", encode(&path.join("/")))
}

fn folder_label(path: &[Value]) -> String {
    if path.is_empty() {
        "Library".into()
    } else {
        path.iter().map(text).collect::<Vec<_>>().join(" / ")
    }
}

const DANGER: Color32 = Color32::from_rgb(190, 40, 40);
const WARN: Color32 = Color32::from_rgb(190, 120, 0);
const OK: Color32 = Color32::from_rgb(30, 115, 80);

/// What a person needs to know about a cutter, in plain words, and its tone.
pub fn describe(v: &Value) -> (String, Option<Color32>) {
    if v["online"] == false {
        return ("Off or unplugged".into(), Some(DANGER));
    }
    match text(&v["activity"]) {
        "check-cutter" => return ("Check the cutter: unload the mat".into(), Some(DANGER)),
        "testing" => return ("Test cutting".into(), Some(OK)),
        "cutting" => return ("Cutting".into(), Some(OK)),
        "paused" => return ("Paused".into(), Some(WARN)),
        "stopping" => return ("Stopping…".into(), Some(WARN)),
        "confirming-stop" => return ("Stopped, checking the cutter…".into(), Some(WARN)),
        _ => {}
    }
    let turn = !v["turn"].is_null();
    match text(&v["mat"]["state"]) {
        "none" if turn => ("Load a fresh mat".into(), Some(WARN)),
        "none" => ("No mat".into(), None),
        "unseen" => (
            "The loaded mat may already have been cut on: unload it and load it again with fresh material".into(),
            Some(WARN),
        ),
        "used" => ("Mat used: load fresh material".into(), Some(WARN)),
        "fresh" if v["mat_loaded"] != true => ("Checking the mat…".into(), None),
        _ => ("Fresh mat loaded".into(), Some(OK)),
    }
}

fn running(v: &Value) -> bool {
    matches!(
        text(&v["activity"]),
        "testing" | "cutting" | "paused" | "stopping"
    )
}

impl Desktop {
    /// Opens a screen, asking the server for what it shows.
    pub fn open_page(&mut self, page: Page) {
        self.dialog = None;
        self.phone_menu = false;
        self.pages.confirming = None;
        self.pages.picker = None;
        // Fresh data each time a screen is opened.
        self.pages.requested.clear();
        if let Page::Project(id) = &page {
            self.fields.remove(&format!("project-name:{id}"));
            self.fields.remove(&format!("project-notes:{id}"));
        }
        if page == Page::Settings {
            for key in self.fields.keys().cloned().collect::<Vec<_>>() {
                if key.starts_with("backup-") {
                    self.fields.remove(&key);
                }
            }
        }
        self.page = Some(page);
    }

    fn data(&self, key: &str) -> &Value {
        &self.remote.pages[key]
    }

    /// Asks for `path` once, keeping the answer under `key`.
    fn want(&mut self, key: &str, path: String) {
        if self.pages.requested.get(key) != Some(&path) {
            self.pages.requested.insert(key.into(), path.clone());
            self.send("fetch", json!({"key":key,"path":path}));
        }
    }

    /// One change on the server, then the listed keys read again. `steps` run in order and stop
    /// at the first refusal; a step with `store` keeps its answer under that key.
    fn call(&mut self, steps: Value, refresh: &[&str]) {
        let refetch: Vec<Value> = refresh
            .iter()
            .filter_map(|k| {
                self.pages
                    .requested
                    .get(*k)
                    .map(|p| json!({"key":k,"path":p}))
            })
            .collect();
        self.pages.confirming = None;
        self.send("call", json!({"steps":steps,"refetch":refetch}));
    }

    fn step(method: &str, path: String, body: Value) -> Value {
        json!({"method":method,"path":path,"body":body})
    }

    /// A button that asks once more before doing something that can't be undone.
    fn confirmed(
        &mut self,
        ui: &mut Ui,
        label: &str,
        id: &str,
        question: &str,
        enabled: bool,
    ) -> bool {
        if self.pages.confirming.as_deref() == Some(id) {
            let mut yes = false;
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(DANGER, question);
                if self.named_button(ui, "Yes", &format!("Confirm {id}"), !self.remote.pending) {
                    yes = true;
                    self.pages.confirming = None;
                }
                if self.named_button(ui, "Cancel", &format!("Cancel {id}"), true) {
                    self.pages.confirming = None;
                }
            });
            return yes;
        }
        if self.named_button(ui, label, id, enabled) {
            self.pages.confirming = Some(id.into());
        }
        false
    }

    fn field(
        &mut self,
        ui: &mut Ui,
        key: &str,
        label: &str,
        initial: &str,
        password: bool,
    ) -> String {
        let value = self
            .fields
            .entry(key.into())
            .or_insert_with(|| initial.to_owned());
        let r = ui.add(
            egui::TextEdit::singleline(value)
                .password(password)
                .hint_text(label)
                .desired_width(f32::INFINITY),
        );
        let value = value.clone();
        self.record(label, &r);
        crate::editable(ui, &r);
        value
    }

    /// A small picture from the server, fetched once by the page and cached as a texture.
    fn picture(&mut self, ui: &mut Ui, path: &str, size: f32) {
        if !self.pages.textures.contains_key(path) && !self.pages.failed_textures.contains(path) {
            if let Some(bytes) = self.thumbs.get(path) {
                match image::load_from_memory(bytes) {
                    Ok(image) => {
                        let rgba = image.to_rgba8();
                        let size = [rgba.width() as usize, rgba.height() as usize];
                        let image = egui::ColorImage::from_rgba_unmultiplied(size, &rgba);
                        let texture =
                            ui.ctx()
                                .load_texture(path, image, egui::TextureOptions::LINEAR);
                        self.pages.textures.insert(path.into(), texture);
                    }
                    Err(_) => {
                        self.pages.failed_textures.insert(path.into());
                    }
                }
            } else if !self.wanted_thumbs.iter().any(|p| p == path) {
                self.wanted_thumbs.push(path.into());
            }
        }
        if let Some(texture) = self.pages.textures.get(path) {
            ui.add(egui::Image::new(texture).max_size(vec2(size, size)));
        } else {
            ui.allocate_space(vec2(size, size));
        }
    }

    /// The open screen: its own row of destinations, then the screen.
    pub fn page_view(&mut self, ui: &mut Ui) {
        let Some(page) = self.page.clone() else {
            return;
        };
        if self.refused() {
            ui.colored_label(DANGER, &self.remote.message);
        }
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width().min(760.));
                match page {
                    Page::Library => self.library_page(ui),
                    Page::Deleted => self.deleted_page(ui),
                    Page::Project(id) => self.project_page(ui, &id),
                    Page::Cutters => self.cutters_page(ui),
                    Page::Settings => self.settings_page(ui),
                }
            });
    }

    // --- Library ---------------------------------------------------------------------------

    fn go_folder(&mut self, path: Vec<String>) {
        // Read again: the folder may have changed since it was last shown.
        self.pages
            .requested
            .remove(&format!("library:{}", path.join("/")));
        self.pages.path = path;
        self.pages.confirming = None;
        if self.page != Some(Page::Library) {
            self.open_page(Page::Library);
        }
    }

    fn breadcrumb(&mut self, ui: &mut Ui, path: &[String], here_is_link: bool) {
        if path.is_empty() && !here_is_link {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if self.named_button(
                ui,
                "Library",
                "Library root",
                here_is_link || !path.is_empty(),
            ) {
                self.go_folder(vec![]);
            }
            for i in 0..path.len() {
                ui.label("/");
                let last = i + 1 == path.len();
                if self.named_button(
                    ui,
                    &path[i],
                    &format!("Folder {}", path[..=i].join("/")),
                    here_is_link || !last,
                ) {
                    self.go_folder(path[..=i].to_vec());
                }
            }
        });
    }

    fn library_page(&mut self, ui: &mut Ui) {
        let path = self.pages.path.clone();
        let key = format!("library:{}", path.join("/"));
        self.want(&key, library_path(&path));
        if path.is_empty() {
            self.want("deleted", "/api/v1/deleted".into());
        }
        if self.pages.picker.is_some() {
            self.picker(ui);
            return;
        }
        ui.heading(path.last().map_or("Library", String::as_str));
        self.breadcrumb(ui, &path, false);
        ui.horizontal_wrapped(|ui| {
            let r = ui.add(
                egui::TextEdit::singleline(&mut self.pages.search)
                    .hint_text("Search all projects")
                    .desired_width((ui.available_width() - 150.).clamp(180., 480.)),
            );
            self.record("Search all projects", &r);
            crate::editable(ui, &r);
            let sort = &mut self.pages.sort;
            egui::ComboBox::from_id_salt("library-sort")
                .selected_text(match sort {
                    Sort::Name => "Name",
                    Sort::LastCut => "Last cut",
                    Sort::Newest => "Newest",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(sort, Sort::Name, "Name");
                    ui.selectable_value(sort, Sort::LastCut, "Last cut");
                    ui.selectable_value(sort, Sort::Newest, "Newest");
                });
        });
        let search = self.pages.search.trim().to_owned();
        if !search.is_empty() {
            self.want(
                "search",
                format!("/api/v1/library/search?text={}", encode(&search)),
            );
            let found = self.data("search").clone();
            if let Some(error) = found["error"].as_str() {
                ui.colored_label(DANGER, error);
            } else if found.is_null() {
                ui.spinner();
            } else {
                let mut found = list(&found);
                self.sort_projects(&mut found, |f| &f["job"]);
                if found.is_empty() {
                    ui.weak(format!("No project's name or notes contain “{search}”."));
                }
                for f in found {
                    self.project_row(ui, &f["job"], Some(&list(&f["folder"])));
                }
            }
            return;
        }
        self.folder_actions(ui, &path);
        let listing = self.data(&key).clone();
        if let Some(error) = listing["error"].as_str() {
            ui.colored_label(DANGER, error);
            return;
        }
        if listing.is_null() {
            ui.spinner();
            return;
        }
        let folders = list(&listing["folders"]);
        for folder in &folders {
            let name = text(folder).to_owned();
            let r = ui.add(
                egui::Button::new(format!("📁 {name}")).min_size(vec2(ui.available_width(), 0.)),
            );
            self.record(&format!("Open folder {name}"), &r);
            if r.clicked() {
                let mut next = path.clone();
                next.push(name);
                self.go_folder(next);
            }
        }
        if path.is_empty() {
            let deleted = list(self.data("deleted"));
            let label = if deleted.is_empty() {
                "🗑 Recently deleted · empty".to_owned()
            } else {
                format!(
                    "🗑 Recently deleted · {} item{}, kept 30 days",
                    deleted.len(),
                    if deleted.len() == 1 { "" } else { "s" }
                )
            };
            let r = ui.add(egui::Button::new(label).min_size(vec2(ui.available_width(), 0.)));
            self.record("Recently deleted", &r);
            if r.clicked() {
                self.open_page(Page::Deleted);
            }
        }
        let mut jobs = list(&listing["jobs"]);
        self.sort_projects(&mut jobs, |j| j);
        if jobs.is_empty() && folders.is_empty() {
            ui.weak(if path.is_empty() {
                "Nothing here yet. Save a project from the workspace."
            } else {
                "This folder is empty."
            });
        }
        for job in jobs {
            self.project_row(ui, &job, None);
        }
    }

    fn sort_projects(&self, items: &mut [Value], job: impl Fn(&Value) -> &Value) {
        let name = |a: &Value, b: &Value| {
            text(&a["name"])
                .to_lowercase()
                .cmp(&text(&b["name"]).to_lowercase())
        };
        let sort = self.pages.sort;
        items.sort_by(|a, b| {
            let (a, b) = (job(a), job(b));
            let by = |k: &str| number(&b[k]).total_cmp(&number(&a[k]));
            match sort {
                Sort::Name => name(a, b),
                Sort::LastCut => by("last_cut").then_with(|| name(a, b)),
                Sort::Newest => by("created_at").then_with(|| name(a, b)),
            }
        });
    }

    fn project_row(&mut self, ui: &mut Ui, job: &Value, folder: Option<&[Value]>) {
        let id = text(&job["id"]).to_owned();
        let name = text(&job["name"]).to_owned();
        let thumb = format!(
            "/api/v1/jobs/{}/revisions/{}/thumb",
            encode(&id),
            number(&job["current_revision"]) as u64
        );
        ui.push_id(&id, |ui| {
            ui.horizontal(|ui| {
                self.picture(ui, &thumb, 56.);
                ui.vertical(|ui| {
                    let r = ui.add(egui::Button::new(RichText::new(&name).strong()).frame(false));
                    self.record(&format!("Project {name}"), &r);
                    if r.clicked() {
                        self.open_page(Page::Project(id.clone()));
                    }
                    if let Some(folder) = folder {
                        ui.weak(format!("📁 {}", folder_label(folder)));
                    }
                    let cuts = number(&job["times_cut"]);
                    ui.weak(if cuts > 0. {
                        format!(
                            "Cut {cuts}× · last {}",
                            (self.when)(number(&job["last_cut"]))
                        )
                    } else {
                        "Not cut yet".into()
                    });
                    let notes = text(&job["notes"]);
                    if !notes.is_empty() {
                        ui.weak(notes.chars().take(80).collect::<String>());
                    }
                });
            });
        });
        ui.separator();
    }

    fn folder_actions(&mut self, ui: &mut Ui, path: &[String]) {
        let key = format!("library:{}", path.join("/"));
        ui.horizontal_wrapped(|ui| {
            if self.named_button(ui, "New folder", "New folder", true) {
                self.open_folder_dialog(path, false);
            }
            if !path.is_empty() {
                if self.named_button(ui, "Rename", "Rename this folder", true) {
                    self.open_folder_dialog(path, true);
                }
                if self.named_button(ui, "Move", "Move this folder", true) {
                    self.pages.picker = Some(Picker {
                        moving: Moving::Folder(path.to_vec()),
                        path: path[..path.len() - 1].to_vec(),
                    });
                }
                let listing = self.data(&key);
                let empty =
                    list(&listing["folders"]).is_empty() && list(&listing["jobs"]).is_empty();
                if self.confirmed(
                    ui,
                    "Delete",
                    "Delete this folder",
                    "Delete this empty folder?",
                    empty && !self.remote.pending,
                ) {
                    let parent = path[..path.len() - 1].to_vec();
                    self.call(
                        json!([Self::step(
                            "DELETE",
                            "/api/v1/library/folders".into(),
                            json!({"path":path.join("/")})
                        )]),
                        &[],
                    );
                    self.go_folder(parent);
                }
                if !empty {
                    ui.weak("Only an empty folder can be deleted.");
                }
            }
        });
    }

    /// Names a new folder inside `path`, or renames `path` itself.
    fn open_folder_dialog(&mut self, path: &[String], rename: bool) {
        self.settle();
        self.open_dialog(
            "folder",
            if rename {
                "Rename folder"
            } else {
                "New folder"
            },
        );
        if let Some(dialog) = &mut self.dialog {
            let name = path.last().filter(|_| rename).cloned().unwrap_or_default();
            dialog.value = json!({"path":path,"rename":rename,"name":name});
        }
    }

    /// The dialog stays open until the server accepts the name, so a refused one can be changed.
    /// Returns whether it was cancelled.
    pub fn folder_dialog(&mut self, ui: &mut Ui, d: &mut Dialog) -> bool {
        let rename = d.value["rename"] == true;
        let path: Vec<String> = list(&d.value["path"])
            .iter()
            .map(|p| text(p).to_owned())
            .collect();
        let parent = &path[..path.len() - usize::from(rename)];
        ui.weak(format!(
            "In {}",
            if parent.is_empty() {
                "Library".to_owned()
            } else {
                format!("Library / {}", parent.join(" / "))
            }
        ));
        let mut name = text(&d.value["name"]).to_owned();
        let field = ui.add(
            egui::TextEdit::singleline(&mut name)
                .hint_text("Folder name")
                .margin(vec2(8., if self.phone { 10. } else { 4. }))
                .desired_width(f32::INFINITY),
        );
        self.record("Folder name", &field);
        crate::editable(ui, &field);
        // On a phone the keyboard opens only from a tap on the field.
        if !self.phone && d.value["focused"] != true {
            d.value["focused"] = json!(true);
            field.request_focus();
        }
        d.value["name"] = json!(name);
        let name = name.trim();
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let ready = !name.is_empty() && !self.remote.pending;
        let mut cancelled = false;
        ui.horizontal(|ui| {
            let label = if rename {
                "Rename folder"
            } else {
                "Add folder"
            };
            if self.named_button(ui, label, label, ready) || (enter && ready) {
                let mut shown = parent.to_vec();
                let step = if rename {
                    shown.push(name.to_owned());
                    Self::step(
                        "POST",
                        "/api/v1/library/folders/rename".into(),
                        json!({"path":path.join("/"),"name":name}),
                    )
                } else {
                    Self::step(
                        "POST",
                        "/api/v1/library/folders".into(),
                        json!({"parent":parent.join("/"),"name":name}),
                    )
                };
                d.value["then"] = json!(shown);
                self.send(
                    "call",
                    json!({"steps":[step],"refetch":[],"close_dialog":true}),
                );
            }
            cancelled = self.named_button(ui, "Cancel", "Cancel folder name", true);
        });
        cancelled
    }

    /// A dialog's action succeeded: a named folder leads to the list that shows it, and on
    /// a phone a saved material or mat to its list.
    pub fn dialog_finished(&mut self) {
        if self.dialog_fills()
            && let Some(kind @ ("material-edit" | "mat-edit")) =
                self.dialog.as_ref().map(|d| d.kind.as_str())
        {
            let material = kind == "material-edit";
            return self.open_presets(material);
        }
        if let Some(d) = self.dialog.take()
            && let Some(path) = d.value["then"].as_array().filter(|_| d.kind == "folder")
        {
            self.go_folder(path.iter().map(|p| text(p).to_owned()).collect());
        }
    }

    /// Choosing a destination by browsing to it: the folder shown is where it goes.
    fn picker(&mut self, ui: &mut Ui) {
        let Some(picker) = self.pages.picker.clone() else {
            return;
        };
        let (heading, from, exclude) = match &picker.moving {
            Moving::Folder(path) => (
                format!("Move “{}”", path.last().cloned().unwrap_or_default()),
                path[..path.len() - 1].to_vec(),
                Some(path.clone()),
            ),
            Moving::Project { from, .. } => ("Move this project".into(), from.clone(), None),
        };
        ui.heading(heading);
        ui.weak("Open the folder it should go into, then choose Move here.");
        let key = format!("picker:{}", picker.path.join("/"));
        self.want(&key, library_path(&picker.path));
        ui.horizontal_wrapped(|ui| {
            if self.named_button(ui, "Library", "Picker root", !picker.path.is_empty()) {
                self.pages.picker.as_mut().unwrap().path.clear();
            }
            for i in 0..picker.path.len() {
                ui.label("/");
                if self.named_button(
                    ui,
                    &picker.path[i],
                    &format!("Picker folder {}", picker.path[..=i].join("/")),
                    i + 1 < picker.path.len(),
                ) {
                    self.pages.picker.as_mut().unwrap().path.truncate(i + 1);
                }
            }
        });
        let listing = self.data(&key).clone();
        if listing.is_null() {
            ui.spinner();
        }
        for folder in list(&listing["folders"]) {
            let mut next = picker.path.clone();
            next.push(text(&folder).to_owned());
            if exclude.as_ref() == Some(&next) {
                continue;
            }
            if self.named_button(
                ui,
                &format!("📁 {}", text(&folder)),
                &format!("Picker open {}", text(&folder)),
                true,
            ) {
                self.pages.picker.as_mut().unwrap().path = next;
            }
        }
        let here = if picker.path.is_empty() {
            "Library".to_owned()
        } else {
            picker.path.join(" / ")
        };
        let same = picker.path == from;
        ui.separator();
        ui.label(if same {
            format!("It's already in {here}.")
        } else {
            format!("Move to: {here}")
        });
        ui.horizontal(|ui| {
            if self.named_button(ui, "Move here", "Move here", !same && !self.remote.pending) {
                let to = picker.path.join("/");
                match &picker.moving {
                    Moving::Folder(path) => {
                        let mut moved = picker.path.clone();
                        moved.push(path.last().cloned().unwrap_or_default());
                        self.call(
                            json!([Self::step(
                                "POST",
                                "/api/v1/library/folders/move".into(),
                                json!({"path":path.join("/"),"to":to})
                            )]),
                            &[],
                        );
                        self.pages.picker = None;
                        self.go_folder(moved);
                    }
                    Moving::Project { id, .. } => {
                        let project = format!("project:{id}");
                        self.call(
                            json!([Self::step(
                                "POST",
                                format!("/api/v1/jobs/{}/move", encode(id)),
                                json!({"to":to})
                            )]),
                            &[project.as_str()],
                        );
                        self.pages.picker = None;
                    }
                }
            }
            if self.named_button(ui, "Cancel", "Cancel move", true) {
                self.pages.picker = None;
            }
        });
    }

    fn project_page(&mut self, ui: &mut Ui, id: &str) {
        let key = format!("project:{id}");
        self.want(&key, format!("/api/v1/jobs/{}", encode(id)));
        if self.pages.picker.is_some() {
            self.picker(ui);
            return;
        }
        let job = self.data(&key).clone();
        if let Some(error) = job["error"].as_str() {
            ui.colored_label(DANGER, error);
            return;
        }
        if job.is_null() {
            ui.spinner();
            return;
        }
        let d = &job["details"];
        let r = &job["revision"];
        let folder: Vec<String> = list(&job["folder"])
            .iter()
            .map(|f| text(f).to_owned())
            .collect();
        let name = text(&d["name"]).to_owned();
        ui.heading(&name);
        self.breadcrumb(ui, &folder, true);
        let revision = number(&d["current_revision"]) as u64;
        let base = format!("/api/v1/jobs/{}/revisions/{revision}", encode(id));
        self.picture(ui, &format!("{base}/preview"), 200.);
        ui.horizontal_wrapped(|ui| {
            if self.named_button(
                ui,
                "Open in the workspace",
                "Open in the workspace",
                !self.remote.pending,
            ) {
                self.send("open", json!({"project":{"job":id}}));
                self.page = None;
            }
            if self.named_button(ui, "Move", "Move to another folder", true) {
                self.pages.picker = Some(Picker {
                    moving: Moving::Project {
                        id: id.into(),
                        from: folder.clone(),
                    },
                    path: folder.clone(),
                });
            }
            if self.confirmed(
                ui,
                "Delete",
                "Delete project",
                "Move it to Recently deleted? It can be restored for 30 days.",
                !self.remote.pending,
            ) {
                self.call(
                    json!([Self::step(
                        "DELETE",
                        format!("/api/v1/jobs/{}", encode(id)),
                        json!(null)
                    )]),
                    &[],
                );
                self.go_folder(folder.clone());
            }
        });
        egui::Grid::new("project-facts")
            .num_columns(2)
            .show(ui, |ui| {
                let size = list(&r["size_mm"]);
                for (label, value) in [
                    ("Material", text(&r["material"]).to_owned()),
                    (
                        "Size",
                        if size.len() == 2 {
                            format!(
                                "{} × {}",
                                inches(number(&size[0])),
                                inches(number(&size[1]))
                            )
                        } else {
                            "—".into()
                        },
                    ),
                    (
                        "Time",
                        format!("about {}", minutes(number(&r["estimate_s"]))),
                    ),
                    ("Last cut", (self.when)(number(&d["last_cut"]))),
                    ("Times cut", format!("{}", number(&d["times_cut"]))),
                    ("Version", format!("{revision}")),
                ] {
                    ui.weak(label);
                    ui.label(value);
                    ui.end_row();
                }
            });
        ui.heading("Name and notes");
        let new_name = self.field(ui, &format!("project-name:{id}"), "Name", &name, false);
        let notes_key = format!("project-notes:{id}");
        let notes = self
            .fields
            .entry(notes_key)
            .or_insert_with(|| text(&d["notes"]).to_owned());
        let response = ui.add(
            egui::TextEdit::multiline(notes)
                .hint_text("Notes")
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
        let notes = notes.clone();
        self.record("Notes", &response);
        crate::editable(ui, &response);
        let changed = new_name.trim() != name || notes != text(&d["notes"]);
        if self.named_button(
            ui,
            "Save",
            "Save name and notes",
            changed && !self.remote.pending,
        ) {
            let mut body = json!({"based_on":d["details_revision"]});
            if new_name.trim() != name {
                body["name"] = json!(new_name.trim());
            }
            if notes != text(&d["notes"]) {
                body["notes"] = json!(notes);
            }
            self.call(
                json!([Self::step(
                    "PATCH",
                    format!("/api/v1/jobs/{}", encode(id)),
                    body
                )]),
                &[key.as_str()],
            );
        }
        ui.heading("Download");
        ui.horizontal_wrapped(|ui| {
            for (what, label) in [
                ("design", "Original design"),
                ("cut-lines", "Cut lines (SVG)"),
                ("project", "CutCraft project"),
            ] {
                if self.named_button(ui, label, &format!("Download {label}"), true) {
                    self.send("href", json!({"path":format!("{base}/{what}")}));
                }
            }
        });
        ui.heading("History");
        let history = list(&d["history"]);
        if history.is_empty() {
            ui.weak("Not cut yet.");
        }
        for e in history.iter().rev().take(15) {
            ui.label(format!(
                "{} · {}",
                if e["kind"] == "test" {
                    "Test cut"
                } else {
                    "Cut"
                },
                text(&e["ended"])
            ));
            ui.weak(format!(
                "{} · {} · {}",
                (self.when)(number(&e["at"])),
                text(&e["cutter"]),
                text(&e["by"])
            ));
        }
    }

    fn deleted_page(&mut self, ui: &mut Ui) {
        self.want("deleted", "/api/v1/deleted".into());
        ui.heading("Recently deleted");
        self.breadcrumb(ui, &[], true);
        ui.weak("Deleted projects stay here for 30 days.");
        let items = self.data("deleted").clone();
        if let Some(error) = items["error"].as_str() {
            ui.colored_label(DANGER, error);
            return;
        }
        if items.is_null() {
            ui.spinner();
            return;
        }
        let items = list(&items);
        if items.is_empty() {
            ui.weak("Nothing deleted in the last 30 days.");
        }
        for item in items {
            let entry = text(&item["entry"]).to_owned();
            let name = text(&item["name"]).to_owned();
            let from = folder_label(&list(&item["folder"]));
            ui.push_id(&entry, |ui| {
                ui.horizontal(|ui| {
                    if item["kind"] == "job" {
                        self.picture(ui, &format!("/api/v1/deleted/{}/thumb", encode(&entry)), 56.);
                    }
                    ui.vertical(|ui| {
                        ui.strong(&name);
                        ui.weak(format!(
                            "From {from} · deleted {}",
                            (self.when)(number(&item["deleted_at"]))
                        ));
                        ui.weak(format!(
                            "Permanently deleted on {}",
                            (self.when)(number(&item["expires_at"]))
                        ));
                        ui.horizontal_wrapped(|ui| {
                            if item["kind"] == "job" {
                                if self.named_button(
                                    ui,
                                    &format!("Restore to {from}"),
                                    &format!("Restore {name}"),
                                    !self.remote.pending,
                                ) {
                                    self.call(
                                        json!([Self::step("POST", format!("/api/v1/deleted/{}/restore", encode(&entry)), json!(null))]),
                                        &["deleted"],
                                    );
                                }
                            } else {
                                ui.weak("The whole library as it was before a restore. It can't be put back from here.");
                            }
                            if self.confirmed(
                                ui,
                                "Delete permanently",
                                &format!("Delete permanently {name}"),
                                "Delete it permanently? This can't be undone.",
                                !self.remote.pending,
                            ) {
                                self.call(
                                    json!([Self::step("DELETE", format!("/api/v1/deleted/{}", encode(&entry)), json!(null))]),
                                    &["deleted"],
                                );
                            }
                        });
                    });
                });
            });
            ui.separator();
        }
    }

    // --- Cutters ---------------------------------------------------------------------------

    fn job_name(&mut self, id: &str) -> String {
        let key = format!("job:{id}");
        self.want(&key, format!("/api/v1/jobs/{}", encode(id)));
        let name = text(&self.data(&key)["details"]["name"]);
        if name.is_empty() {
            "…".into()
        } else {
            name.into()
        }
    }

    fn cutters_page(&mut self, ui: &mut Ui) {
        ui.heading("Cutters");
        let cutters = list(&self.remote.state["cutters"]);
        if cutters.is_empty() {
            ui.weak("No cutters yet. Plug a Cameo into the server.");
        }
        if self.remote.state["update"]["waiting"] == true {
            ui.colored_label(WARN, "An update is waiting. Current cuts can finish; new cuts wait until the server restarts.");
        }
        for c in cutters {
            let id = text(&c["id"]).to_owned();
            ui.push_id(&id, |ui| {
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    self.cutter_card(ui, &id, &c);
                });
            });
        }
    }

    fn cutter_card(&mut self, ui: &mut Ui, id: &str, c: &Value) {
        let v = &c["view"];
        let name = text(&v["name"]);
        ui.heading(
            if c["simulated"] == true && !name.to_lowercase().contains("practice") {
                format!("{name} (practice)")
            } else {
                name.to_owned()
            },
        );
        let (status, tone) = describe(v);
        match tone {
            Some(colour) => ui.colored_label(colour, status),
            None => ui.label(status),
        };
        let act = |desktop: &mut Desktop, action: &str, body: Value| {
            desktop.send("cutter", json!({"id":id,"action":action,"body":body}));
        };
        if running(v) {
            let job = text(&v["turn"]["job"]["job_id"]).to_owned();
            let job = self.job_name(&job);
            ui.label(format!(
                "{}{job}",
                if v["kind"] == "test" {
                    "Test cut for "
                } else {
                    "Cutting "
                }
            ));
            if let Some(p) = v["progress"].as_object() {
                let fraction = number(&p["fraction"]).clamp(0., 1.) as f32;
                ui.add(egui::ProgressBar::new(fraction).show_percentage());
                ui.weak(format!(
                    "about {} left · cut {} of {}",
                    minutes(number(&p["remaining_s"])),
                    number(&p["passes_sent"]),
                    number(&p["passes_total"])
                ));
            } else {
                ui.weak("Starting…");
            }
            ui.horizontal(|ui| {
                let paused = v["activity"] == "paused";
                if v["activity"] != "stopping"
                    && self.named_button(
                        ui,
                        if paused { "Resume" } else { "Pause" },
                        &format!("{} {id}", if paused { "Resume" } else { "Pause" }),
                        true,
                    )
                {
                    act(self, if paused { "resume" } else { "pause" }, json!({}));
                }
                let stop = ui.add(
                    egui::Button::new(RichText::new("Stop").strong().color(Color32::WHITE))
                        .fill(Color32::from_rgb(200, 30, 30))
                        .min_size(vec2(96., 0.)),
                );
                self.record(&format!("Stop {id}"), &stop);
                if stop.clicked() {
                    self.send("cutter", json!({"id":id,"action":"stop"}));
                }
            });
        } else if let Some(turn) = v["turn"].as_object() {
            let job = self.job_name(text(&turn["job"]["job_id"]));
            let by = text(&turn["actor"]["user"]);
            ui.label(format!(
                "Up next: {job}{}",
                if by.is_empty() {
                    String::new()
                } else {
                    format!(" · queued by {by}")
                }
            ));
            ui.weak("Start it from the Cut screen of the project that queued it.");
            let turn_id = turn["id"].clone();
            ui.horizontal_wrapped(|ui| {
                if self.named_button(
                    ui,
                    "Done with this cutter",
                    &format!("Release {id}"),
                    !self.remote.pending,
                ) {
                    act(self, "release", json!({"turn":turn_id}));
                }
                if !list(&v["queue"]).is_empty()
                    && self.named_button(
                        ui,
                        "Skip for now",
                        &format!("Skip {id}"),
                        !self.remote.pending,
                    )
                {
                    act(self, "skip", json!({"turn":turn_id}));
                }
            });
        } else {
            ui.weak("Nothing queued. Open a project and choose Cut.");
        }
        if v["mat"]["state"] == "unseen"
            && v["mat_loaded"] == true
            && v["activity"] == "idle"
            && self.confirmed(
                ui,
                "It has fresh material",
                &format!("Fresh material {id}"),
                "Only if the loaded mat has fresh material where the cut goes. Confirm?",
                !self.remote.pending,
            )
        {
            act(self, "mat-fresh", json!({}));
        }
        if c["simulated"] == true {
            let loaded = v["mat_loaded"] == true;
            ui.horizontal(|ui| {
                ui.weak("Practice mat:");
                if self.named_button(
                    ui,
                    "Load mat",
                    &format!("Load mat {id}"),
                    !loaded && !self.remote.pending,
                ) {
                    act(self, "practice", json!({"load":true}));
                }
                if self.named_button(
                    ui,
                    "Unload mat",
                    &format!("Unload mat {id}"),
                    loaded && !self.remote.pending,
                ) {
                    act(self, "practice", json!({"load":false}));
                }
            });
        }
        let queue = list(&v["queue"]);
        if !queue.is_empty() {
            ui.strong("Queue");
        }
        for (i, q) in queue.iter().enumerate() {
            let job = self.job_name(text(&q["job"]["job_id"]));
            let by = text(&q["actor"]["user"]).to_owned();
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{}. {job}", i + 1));
                if !by.is_empty() {
                    ui.weak(format!("queued by {by}"));
                }
                if self.named_button(
                    ui,
                    "Remove",
                    &format!("Remove queued {} {id}", i + 1),
                    !self.remote.pending,
                ) {
                    act(self, "remove", json!({"turn":q["turn"]}));
                }
            });
        }
    }

    // --- Settings --------------------------------------------------------------------------

    fn settings_page(&mut self, ui: &mut Ui) {
        let me = self.remote.me.clone();
        let open = me["mode"] == "open";
        let admin = me["role"] == "admin";
        self.want("keys", "/api/v1/keys".into());
        if admin {
            self.want("backup", "/api/v1/backup".into());
        }
        if admin && !open {
            self.want("users", "/api/v1/users".into());
        }
        ui.heading("Settings");
        self.section(ui, "Account", "Account", true, |desktop, ui| {
            if open {
                desktop.first_user(ui);
            } else {
                desktop.account(ui, &me);
            }
        });
        if admin && !open {
            self.section(ui, "Users", "Users", false, |desktop, ui| {
                desktop.users(ui, &me)
            });
        }
        self.section(ui, "AI tools", "AI tools", false, |desktop, ui| {
            desktop.ai_tools(ui)
        });
        if admin {
            let (health, _) = self.backup_health();
            let title = format!("Library backup · {health}");
            self.section(ui, "Library backup", &title, false, |desktop, ui| {
                desktop.backup(ui)
            });
        }
        self.section(ui, "About", "About", false, |desktop, ui| {
            ui.label(format!(
                "CutCraft-Web {}",
                text(&desktop.remote.state["version"])
            ));
        });
    }

    /// A folding section whose header is recorded as `Section <id>`.
    fn section(
        &mut self,
        ui: &mut Ui,
        id: &str,
        title: &str,
        open: bool,
        body: impl FnOnce(&mut Desktop, &mut Ui),
    ) {
        let response = egui::CollapsingHeader::new(RichText::new(title).strong())
            .id_salt(id)
            .default_open(open)
            .show(ui, |ui| body(self, ui));
        self.record(&format!("Section {id}"), &response.header_response);
    }

    fn first_user(&mut self, ui: &mut Ui) {
        ui.label("Anyone on your network can use CutCraft. Add the first user to require logins; you'll be the admin, and only the AI tools you keep can connect.");
        let name = self.field(ui, "first-name", "User name", "", false);
        let password = self.field(
            ui,
            "first-password",
            "Password (at least 8 characters)",
            "",
            true,
        );
        let keys = list(self.data("keys"));
        if !keys.is_empty() {
            ui.label("AI tools approved so far. Tick the ones to keep:");
        }
        let mut keep = vec![];
        for k in keys {
            let id = text(&k["id"]).to_owned();
            let key = format!("keep-key:{id}");
            let mut on = self.fields.get(&key).is_some_and(|v| v == "1");
            let r = ui.checkbox(&mut on, text(&k["name"]));
            self.record(&format!("Keep {}", text(&k["name"])), &r);
            self.fields.insert(key, if on { "1" } else { "" }.into());
            if on {
                keep.push(id);
            }
        }
        if self.named_button(
            ui,
            "Add user and require logins",
            "Add user and require logins",
            !name.trim().is_empty() && password.len() >= 8 && !self.remote.pending,
        ) {
            self.call(
                json!([Self::step(
                    "POST",
                    "/api/v1/users/first".into(),
                    json!({"name":name.trim(),"password":password,"keep_keys":keep})
                )]),
                &[],
            );
            self.fields.remove("first-password");
        }
    }

    fn account(&mut self, ui: &mut Ui, me: &Value) {
        ui.label(format!(
            "Signed in as {} ({})",
            text(&me["user"]),
            if me["role"] == "admin" {
                "admin"
            } else {
                "user"
            }
        ));
        if self.named_button(ui, "Sign out", "Sign out", !self.remote.pending) {
            self.send("logout", json!({}));
        }
        ui.strong("Change your password");
        let old = self.field(ui, "account-old", "Current password", "", true);
        let new = self.field(
            ui,
            "account-new",
            "New password (at least 8 characters)",
            "",
            true,
        );
        if self.named_button(
            ui,
            "Save password",
            "Save password",
            !old.is_empty() && new.len() >= 8 && !self.remote.pending,
        ) {
            self.send("password", json!({"old":old,"new":new}));
            self.fields.remove("account-old");
            self.fields.remove("account-new");
        }
    }

    fn users(&mut self, ui: &mut Ui, me: &Value) {
        let users = self.data("users").clone();
        if let Some(error) = users["error"].as_str() {
            ui.colored_label(DANGER, error);
        }
        for u in list(&users) {
            let name = text(&u["name"]).to_owned();
            let admin = u["role"] == "admin";
            ui.push_id(&name, |ui| {
                ui.strong(&name);
                ui.weak(format!(
                    "{}{}{}",
                    if admin { "Admin" } else { "User" },
                    if me["user"] == u["name"] {
                        " · you"
                    } else {
                        ""
                    },
                    if u["must_change"] == true {
                        " · must choose a password"
                    } else {
                        ""
                    }
                ));
                let path = format!("/api/v1/users/{}", encode(&name));
                ui.horizontal_wrapped(|ui| {
                    if self.named_button(
                        ui,
                        if admin { "Make user" } else { "Make admin" },
                        &format!("Role {name}"),
                        !self.remote.pending,
                    ) {
                        self.call(
                            json!([Self::step(
                                "PATCH",
                                path.clone(),
                                json!({"role":if admin {"user"} else {"admin"}})
                            )]),
                            &["users"],
                        );
                    }
                    if me["user"] != u["name"]
                        && self.confirmed(
                            ui,
                            "Remove",
                            &format!("Remove user {name}"),
                            &format!("Remove {name}? Their own designs go to Recently deleted."),
                            !self.remote.pending,
                        )
                    {
                        self.call(
                            json!([Self::step("DELETE", path.clone(), json!(null))]),
                            &["users"],
                        );
                    }
                });
                // The button goes under the field: beside it, a phone has no room for both.
                ui.vertical(|ui| {
                    let key = format!("reset:{name}");
                    let password = self.field(ui, &key, "A temporary password", "", true);
                    if self.named_button(
                        ui,
                        "Reset password",
                        &format!("Reset password {name}"),
                        password.len() >= 8 && !self.remote.pending,
                    ) {
                        self.call(
                            json!([Self::step(
                                "PATCH",
                                path.clone(),
                                json!({"password":password})
                            )]),
                            &["users"],
                        );
                        self.fields.remove(&key);
                    }
                });
            });
            ui.separator();
        }
        ui.strong("Add a user");
        let name = self.field(ui, "new-user-name", "New user's name", "", false);
        let password = self.field(
            ui,
            "new-user-password",
            "First password (they choose their own at first login)",
            "",
            true,
        );
        let mut admin = self.fields.get("new-user-admin").is_some_and(|v| v == "1");
        let r = ui.checkbox(&mut admin, "Admin");
        self.record("New user is admin", &r);
        self.fields
            .insert("new-user-admin".into(), if admin { "1" } else { "" }.into());
        if self.named_button(
            ui,
            "Add user",
            "Add user",
            !name.trim().is_empty() && password.len() >= 8 && !self.remote.pending,
        ) {
            self.call(
                json!([Self::step("POST", "/api/v1/users".into(), json!({"name":name.trim(),"password":password,"role":if admin {"admin"} else {"user"}}))]),
                &["users"],
            );
            for key in ["new-user-name", "new-user-password", "new-user-admin"] {
                self.fields.remove(key);
            }
        }
    }

    fn ai_tools(&mut self, ui: &mut Ui) {
        ui.label("AI tools use CutCraft through MCP, acting as the person who made their key.");
        let keys = self.data("keys").clone();
        if let Some(error) = keys["error"].as_str() {
            ui.colored_label(DANGER, error);
        }
        let keys = list(&keys);
        if keys.is_empty() {
            ui.weak("No keys yet.");
        }
        for k in keys {
            let id = text(&k["id"]).to_owned();
            let name = text(&k["name"]).to_owned();
            ui.horizontal_wrapped(|ui| {
                ui.strong(&name);
                let user = text(&k["user"]);
                ui.weak(if user.is_empty() {
                    format!("approved by {}", text(&k["approved_by"]))
                } else {
                    format!("approved by {} · acts as {user}", text(&k["approved_by"]))
                });
                if self.confirmed(
                    ui,
                    "Remove",
                    &format!("Remove key {name}"),
                    &format!("Disconnect {name}?"),
                    !self.remote.pending,
                ) {
                    self.call(
                        json!([Self::step(
                            "DELETE",
                            format!("/api/v1/keys/{}", encode(&id)),
                            json!(null)
                        )]),
                        &["keys"],
                    );
                }
            });
        }
        ui.strong("Make a key");
        ui.vertical(|ui| {
            let name = self.field(ui, "key-name", "The AI tool's name, for example Claude on the laptop", "", false);
            if self.named_button(ui, "Make a key", "Make a key", !name.trim().is_empty() && !self.remote.pending) {
                self.send(
                    "call",
                    json!({"steps":[{"method":"POST","path":"/api/v1/keys","body":{"name":name.trim()},"store":"new-key"}],
                        "refetch":[{"key":"keys","path":"/api/v1/keys"}]}),
                );
                self.fields.remove("key-name");
            }
        });
        let made = self.data("new-key").clone();
        if let Some(key) = made["key"].as_str() {
            ui.label("Give the tool this address and key now. The key isn't shown again:");
            let address = format!("{}/mcp", self.remote.origin);
            ui.monospace(&address);
            let mut shown = key.to_owned();
            ui.add(
                egui::TextEdit::multiline(&mut shown)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
            ui.weak("It goes in an Authorization header: Bearer, then the key.");
            if self.named_button(ui, "Copy key", "Copy key", true) {
                ui.ctx().copy_text(key.to_owned());
            }
        }
    }

    fn backup_health(&self) -> (String, Option<Color32>) {
        let b = self.data("backup");
        let when = self.when;
        match text(&b["health"]) {
            "" => ("…".into(), None),
            "off" => ("not set up".into(), Some(DANGER)),
            "never" => ("not backed up yet".into(), Some(WARN)),
            "retrying" => (
                format!(
                    "failing since {}, trying again",
                    when(number(&b["failing_since"]))
                ),
                Some(WARN),
            ),
            "warning" => (text(&b["maintenance_warning"]).into(), Some(WARN)),
            "failed" => ("needs attention".into(), Some(DANGER)),
            _ => (
                format!("backed up {}", when(number(&b["last_success"]))),
                Some(OK),
            ),
        }
    }

    fn backup(&mut self, ui: &mut Ui) {
        let b = self.data("backup").clone();
        if let Some(error) = b["error"].as_str() {
            ui.colored_label(DANGER, error);
            return;
        }
        if b.is_null() {
            ui.spinner();
            return;
        }
        let now = ui.input(|i| i.time);
        if !b["running"].is_null() && now - self.pages.polled > 1.5 {
            // Show progress while a backup or restore runs.
            self.pages.polled = now;
            self.send("fetch", json!({"key":"backup","path":"/api/v1/backup"}));
        }
        if !b["running"].is_null() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(1500));
        }
        let (health, tone) = self.backup_health();
        match tone {
            Some(colour) => ui.colored_label(colour, format!("Backup: {health}")),
            None => ui.label(format!("Backup: {health}")),
        };
        if b["health"] == "off" {
            ui.colored_label(DANGER, "Your projects are only on this server's disk. Set up a backup to another computer.");
        }
        if b["last_attempt"]["ok"] == false {
            ui.colored_label(DANGER, text(&b["last_attempt"]["message"]));
        }
        if let Some(r) = b["running"].as_object() {
            ui.weak(format!(
                "{}: {} of {} files",
                if r["what"] == "restore" {
                    "Fetching"
                } else {
                    "Backing up"
                },
                number(&r["done_files"]),
                number(&r["total_files"])
            ));
        }
        ui.label("Every project is copied to another computer over SFTP, so a failed disk loses nothing.");
        ui.collapsing("How to set up the other computer", |ui| {
            for (name, steps) in GUIDES {
                ui.strong(*name);
                for step in *steps {
                    ui.label(format!("• {step}"));
                }
            }
        });
        let host = self.field(
            ui,
            "backup-host",
            "Computer (name or address)",
            text(&b["host"]),
            false,
        );
        let port_initial = match number(&b["port"]) as u64 {
            0 => "22".to_owned(),
            p => p.to_string(),
        };
        let port = self.field(ui, "backup-port", "Port", &port_initial, false);
        let user = self.field(ui, "backup-user", "User", text(&b["user"]), false);
        let folder = self.field(
            ui,
            "backup-folder",
            "Folder, for example cutcraft-backup",
            text(&b["folder"]),
            false,
        );
        let mut sign_in = self
            .fields
            .get("backup-sign-in")
            .cloned()
            .unwrap_or_else(|| text(&b["sign_in"]).to_owned());
        ui.horizontal(|ui| {
            ui.label("Sign in with");
            let r = ui.radio_value(&mut sign_in, "key".to_owned(), "The backup key");
            self.record("Sign in with the backup key", &r);
            let r = ui.radio_value(&mut sign_in, "password".to_owned(), "A password");
            self.record("Sign in with a password", &r);
        });
        self.fields.insert("backup-sign-in".into(), sign_in.clone());
        let mut password = String::new();
        if sign_in == "password" {
            password = self.field(
                ui,
                "backup-password",
                if b["has_password"] == true {
                    "Password (saved; type to change)"
                } else {
                    "Password"
                },
                "",
                true,
            );
            ui.weak("Stored on the server so backups can run on their own. Use an account just for backups.");
        } else if let Some(key) = b["public_key"].as_str().filter(|k| !k.is_empty()) {
            let mut shown = key.to_owned();
            ui.add(
                egui::TextEdit::multiline(&mut shown)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
            ui.horizontal(|ui| {
                if self.named_button(ui, "Copy key", "Copy backup key", true) {
                    ui.ctx().copy_text(key.to_owned());
                }
                if self.confirmed(
                    ui,
                    "New key",
                    "New backup key",
                    "Make a new key? The other computer then needs the new one.",
                    !self.remote.pending,
                ) {
                    self.call(
                        json!([Self::step("POST", "/api/v1/backup/key".into(), json!(null))]),
                        &["backup"],
                    );
                }
            });
            ui.weak("Add it to that user's authorized_keys on the other computer.");
        } else if self.named_button(
            ui,
            "Make a backup key",
            "Make a backup key",
            !self.remote.pending,
        ) {
            self.call(
                json!([Self::step("POST", "/api/v1/backup/key".into(), json!(null))]),
                &["backup"],
            );
        }
        if let Some(identity) = b["identity"].as_object() {
            ui.horizontal_wrapped(|ui| {
                ui.weak(format!(
                    "Identity: {} {} (accepted {})",
                    text(&identity["algorithm"]),
                    text(&identity["fingerprint"]),
                    (self.when)(number(&identity["accepted_at"]))
                ));
                if self.confirmed(
                    ui,
                    "Forget",
                    "Forget identity",
                    "Forget this identity? The next connection asks again.",
                    !self.remote.pending,
                ) {
                    self.call(
                        json!([Self::step(
                            "DELETE",
                            "/api/v1/backup/identity".into(),
                            json!({"host":identity["host"],"port":identity["port"]})
                        )]),
                        &["backup"],
                    );
                }
            });
        } else {
            ui.weak("The computer's identity is accepted on the first Test connection.");
        }
        let mut every = self
            .fields
            .get("backup-every")
            .cloned()
            .unwrap_or_else(|| text(&b["every"]).to_owned());
        egui::ComboBox::from_label("How often")
            .selected_text(match every.as_str() {
                "change" => "A few minutes after every change",
                "daily" => "Every day",
                "weekly" => "Every week",
                _ => "Only when I press Back up now",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut every,
                    "change".into(),
                    "A few minutes after every change",
                );
                ui.selectable_value(&mut every, "daily".into(), "Every day");
                ui.selectable_value(&mut every, "weekly".into(), "Every week");
                ui.selectable_value(&mut every, "manual".into(), "Only when I press Back up now");
            });
        self.fields.insert("backup-every".into(), every.clone());
        let mut weekday = self
            .fields
            .get("backup-weekday")
            .and_then(|v| v.parse().ok())
            .unwrap_or(number(&b["weekday"]) as usize);
        let mut at = text(&b["at"]).to_owned();
        if matches!(every.as_str(), "daily" | "weekly") {
            ui.horizontal(|ui| {
                if every == "weekly" {
                    egui::ComboBox::from_id_salt("backup-weekday")
                        .selected_text(WEEKDAYS[weekday.min(6)])
                        .show_ui(ui, |ui| {
                            for (i, day) in WEEKDAYS.iter().enumerate() {
                                ui.selectable_value(&mut weekday, i, *day);
                            }
                        });
                }
                ui.label("at");
                at = self.field(
                    ui,
                    "backup-at",
                    "Time, for example 03:00",
                    text(&b["at"]),
                    false,
                );
            });
        }
        self.fields
            .insert("backup-weekday".into(), weekday.to_string());
        let body = json!({
            "host":host.trim(),"port":port.trim().parse::<u64>().unwrap_or(22),"user":user.trim(),
            "folder":folder.trim(),"sign_in":sign_in,"every":every,
            "at":if at.trim().is_empty() {"03:00"} else {at.trim()},"weekday":weekday,
        });
        let mut body = body;
        if !password.is_empty() {
            body["password"] = json!(password);
        }
        let save = Self::step("PATCH", "/api/v1/backup".into(), body);
        let test =
            json!({"method":"POST","path":"/api/v1/backup/test","body":null,"store":"backup-test"});
        ui.horizontal_wrapped(|ui| {
            if self.named_button(ui, "Save", "Save backup settings", !self.remote.pending) {
                self.call(json!([save.clone()]), &["backup"]);
                self.fields.remove("backup-password");
            }
            if self.named_button(
                ui,
                "Test connection",
                "Test connection",
                !self.remote.pending,
            ) {
                self.call(json!([save.clone(), test.clone()]), &["backup"]);
                self.fields.remove("backup-password");
            }
            let running = b["running"]["what"] == "backup";
            if self.named_button(
                ui,
                if running {
                    "Backing up…"
                } else {
                    "Back up now"
                },
                "Back up now",
                !running && b["health"] != "off" && !self.remote.pending,
            ) {
                self.call(
                    json!([Self::step("POST", "/api/v1/backup/run".into(), json!(null))]),
                    &["backup"],
                );
            }
        });
        let tested = self.data("backup-test").clone();
        if let Some(unknown) = tested["identity_unknown"].as_object() {
            ui.label(text(&tested["message"]));
            ui.monospace(format!(
                "{} {}",
                text(&unknown["algorithm"]),
                text(&unknown["fingerprint"])
            ));
            ui.weak("On the other computer, ssh-keygen -lf on its host key shows the same.");
            if self.named_button(
                ui,
                "Accept this identity",
                "Accept this identity",
                !self.remote.pending,
            ) {
                self.call(
                    json!([
                        Self::step(
                            "POST",
                            "/api/v1/backup/identity".into(),
                            Value::Object(unknown.clone())
                        ),
                        test.clone()
                    ]),
                    &["backup"],
                );
            }
        } else if let Some(message) = tested["message"].as_str() {
            let free = number(&tested["free_bytes"]);
            let free = if free > 0. {
                format!(" {:.1} GB free there.", free / 1e9)
            } else {
                String::new()
            };
            ui.colored_label(OK, format!("✓ {message}{free}"));
        }
        ui.strong("Encryption");
        if b["encrypted"] == true {
            ui.label("🔒 On. The password is needed to restore; the server doesn't keep it.");
            if self.confirmed(
                ui,
                "Turn encryption off",
                "Turn encryption off",
                "Turn encryption off? The next backup turns the copy back into plain folders.",
                !self.remote.pending,
            ) {
                self.call(
                    json!([Self::step(
                        "POST",
                        "/api/v1/backup/encryption".into(),
                        json!({"password":null})
                    )]),
                    &["backup"],
                );
            }
        } else {
            ui.weak(
                "Off: the copy is plain folders that anyone with access to that computer can open.",
            );
            ui.weak("Without the password nobody can read an encrypted backup, including you: keep it somewhere safe.");
            let pass = self.field(
                ui,
                "backup-encrypt",
                "Password (at least 10 characters)",
                "",
                true,
            );
            let again = self.field(ui, "backup-encrypt-again", "The password again", "", true);
            if !again.is_empty() && pass != again {
                ui.colored_label(DANGER, "The two passwords differ.");
            }
            if self.named_button(
                ui,
                "Turn encryption on",
                "Turn encryption on",
                pass.len() >= 10 && pass == again && !self.remote.pending,
            ) {
                self.call(
                    json!([Self::step(
                        "POST",
                        "/api/v1/backup/encryption".into(),
                        json!({"password":pass})
                    )]),
                    &["backup"],
                );
                self.fields.remove("backup-encrypt");
                self.fields.remove("backup-encrypt-again");
            }
        }
        ui.strong("Restore");
        ui.weak("Brings the whole library back from the backup, for example on a new server after a disk failure.");
        let restore = self.data("restore").clone();
        if restore["restored"] == true {
            ui.colored_label(OK, "The library is restored.");
        } else if !restore["jobs"].is_null() {
            ui.label(format!(
                "The backup of {} ({}) has {} project{}.",
                text(&restore["from"]),
                (self.when)(number(&restore["updated"])),
                number(&restore["jobs"]),
                if number(&restore["jobs"]) == 1. {
                    ""
                } else {
                    "s"
                }
            ));
            if number(&restore["fonts"]) > 0. {
                ui.label(format!(
                    "{} library fonts will also be restored.",
                    number(&restore["fonts"])
                ));
            }
            ui.label("Replace this server's library with it? The current library goes to Recently deleted.");
            let allowed = restore["replace_allowed"] == true;
            if !allowed {
                ui.weak("A cutter is in use: Replace waits until no cutter has a turn or a queue.");
            }
            ui.horizontal(|ui| {
                if self.confirmed(
                    ui,
                    "Replace the library",
                    "Replace the library",
                    "Replace the whole library now?",
                    allowed && !self.remote.pending,
                ) {
                    self.call(
                        json!([{"method":"POST","path":"/api/v1/backup/restore/apply","body":null,"store":"restore"}]),
                        &["backup"],
                    );
                }
                if self.named_button(ui, "Cancel", "Cancel restore", !self.remote.pending) {
                    self.call(
                        json!([{"method":"DELETE","path":"/api/v1/backup/restore","body":null,"store":"restore"}]),
                        &[],
                    );
                }
            });
        } else {
            let password = if b["encrypted"] == true {
                self.field(
                    ui,
                    "backup-restore-password",
                    "The backup's password",
                    "",
                    true,
                )
            } else {
                String::new()
            };
            if self.named_button(
                ui,
                "Restore from the backup…",
                "Restore from the backup",
                b["health"] != "off" && !self.remote.pending,
            ) {
                let password = if password.is_empty() {
                    Value::Null
                } else {
                    json!(password)
                };
                self.call(
                    json!([{"method":"POST","path":"/api/v1/backup/restore","body":{"password":password},"store":"restore"}]),
                    &[],
                );
            }
        }
    }
}

const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Setting up the computer that receives the backup.
const GUIDES: &[(&str, &[&str])] = &[
    (
        "Mac",
        &[
            "System Settings ▸ General ▸ Sharing: turn on Remote Login.",
            "Allow access for your user, or better, a user made just for backups.",
            "Computer: the Mac's name (shown under Remote Login, ending in .local). Folder: for example cutcraft-backup, inside that user's home folder.",
        ],
    ),
    (
        "Windows",
        &[
            "Settings ▸ System ▸ Optional features ▸ Add a feature: OpenSSH Server. Then in Services, start OpenSSH SSH Server and set it to Automatic.",
            "Computer: the PC's name or address. User: your Windows user name. Folder: for example C:/Users/you/cutcraft-backup.",
            "For an administrator account, Windows reads keys from C:/ProgramData/ssh/administrators_authorized_keys instead of your own .ssh folder.",
        ],
    ),
    (
        "Linux",
        &[
            "Install and start the OpenSSH server.",
            "Put the backup key in the user's ~/.ssh/authorized_keys.",
            "Folder: for example /home/you/cutcraft-backup, or a path on a big disk.",
        ],
    ),
    (
        "Synology or another NAS",
        &[
            "Enable SSH and SFTP in the NAS's control panel.",
            "Use a user with access to a shared folder; the folder is then that share's path, for example /backup/cutcraft.",
            "Some NAS accounts can't use keys over SFTP: choose A password then.",
        ],
    ),
    (
        "The key",
        &[
            "Copy the backup key into the other computer's authorized_keys for the backup user, as one line.",
            "A user made only for backups limits what the server's key can reach if the server were ever lost or stolen.",
            "Make a new key if the old one may have leaked, then replace the line on the other computer.",
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(desktop: &mut Desktop, width: f32, height: f32) {
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, height),
                    )),
                    ..Default::default()
                },
                |root| desktop.frame(root),
            );
            output.textures_delta.clear();
        }
    }

    #[test]
    fn components_and_times_are_written_plainly() {
        assert_eq!(encode("a b/ü"), "a%20b%2F%C3%BC");
        assert_eq!(utc_time(0.), "never");
        assert_eq!(utc_time(1_700_000_000.), "2023-11-14 22:13 UTC");
        assert_eq!(minutes(9.), "9 s");
        assert_eq!(minutes(185.), "3 min");
        assert_eq!(minutes(3900.), "1 h 5 min");
    }

    #[test]
    fn every_screen_is_reachable_in_both_arrangements() {
        for (width, height) in [(1280., 800.), (390., 844.)] {
            let mut desktop = Desktop::default();
            desktop.remote.connected = true;
            desktop.remote.me =
                json!({"mode":"users","user":"admin","role":"admin","principal":"a"});
            for page in [Page::Library, Page::Cutters, Page::Settings] {
                desktop.open_page(page.clone());
                frame(&mut desktop, width, height);
                assert_eq!(desktop.page, Some(page.clone()));
                assert!(
                    !desktop.controls.contains_key("Back to workspace"),
                    "no strip of screens on {page:?}"
                );
                for (label, [_, _, right, _]) in &desktop.controls {
                    assert!(*right <= width, "{label} runs off {page:?} at {width}");
                }
            }
            let fetched: Vec<String> = desktop
                .intents
                .iter()
                .filter(|i| i.action == "fetch")
                .map(|i| text(&i.params["path"]).to_owned())
                .collect();
            for path in [
                "/api/v1/library?path=",
                "/api/v1/deleted",
                "/api/v1/keys",
                "/api/v1/backup",
                "/api/v1/users",
            ] {
                assert!(
                    fetched.iter().any(|p| p == path),
                    "{path} fetched at {width}×{height}"
                );
            }
        }
    }

    #[test]
    fn the_desktop_toolbar_returns_from_a_screen_even_during_a_cut() {
        let click = |desktop: &mut Desktop, ctx: &egui::Context, label: &str| {
            let run = |desktop: &mut Desktop, events| {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1280., 800.),
                    )),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |root| desktop.frame(root));
                output.textures_delta.clear();
            };
            run(desktop, vec![]);
            let [x0, y0, x1, y1] = desktop.controls[label];
            let pos = egui::pos2((x0 + x1) / 2., (y0 + y1) / 2.);
            run(desktop, vec![egui::Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                run(
                    desktop,
                    vec![egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    }],
                );
            }
        };
        for (screen, busy, label, sent) in [
            ("side-by-side", false, "Side by side", None),
            ("side-by-side", false, "Overlay", Some("overlay")),
            ("cut", true, "Cut Preview", None),
            ("cut", false, "Cut", None),
        ] {
            let mut desktop = Desktop {
                cutter: "practice".into(),
                ..Default::default()
            };
            desktop.remote.connected = true;
            desktop.remote.snapshot.design = Some(Default::default());
            desktop.remote.snapshot.ui.screen = screen.into();
            if busy {
                desktop.remote.state =
                    json!({"cutters":[{"id":"practice","view":{"activity":"cutting"}}]});
            }
            desktop.open_page(Page::Library);
            click(&mut desktop, &egui::Context::default(), label);
            assert_eq!(desktop.page, None, "{label} on {screen}");
            let shown = desktop
                .intents
                .iter()
                .find(|i| i.params["id"] == "view.show")
                .map(|i| text(&i.params["params"]["screen"]).to_owned());
            assert_eq!(shown.as_deref(), sent, "{label} on {screen}");
        }
    }

    #[test]
    fn the_library_lists_folders_and_projects_and_opens_one() {
        let mut desktop = Desktop::default();
        desktop.remote.connected = true;
        desktop.open_page(Page::Library);
        desktop.remote.pages = json!({
            "library:":{"folders":["Cards"],"jobs":[{"id":"j1","name":"Birthday","current_revision":2,"times_cut":0}]},
            "deleted":[],
        });
        frame(&mut desktop, 1280., 800.);
        assert!(desktop.controls.contains_key("Open folder Cards"));
        assert!(desktop.controls.contains_key("Project Birthday"));
        assert!(
            desktop
                .wanted_thumbs
                .iter()
                .any(|p| p == "/api/v1/jobs/j1/revisions/2/thumb")
        );
        desktop.go_folder(vec!["Cards".into()]);
        frame(&mut desktop, 1280., 800.);
        assert!(
            desktop
                .intents
                .iter()
                .any(|i| i.params["path"] == "/api/v1/library?path=Cards")
        );
    }

    #[test]
    fn folders_are_named_in_a_dialog_with_its_buttons_in_reach() {
        for (width, height) in [(360., 740.), (844., 390.), (1280., 800.)] {
            for rename in [false, true] {
                let mut desktop = Desktop::default();
                desktop.remote.connected = true;
                desktop.open_page(Page::Library);
                let path = vec!["Cards".to_owned(), "Old".to_owned()];
                desktop.go_folder(path.clone());
                desktop.open_folder_dialog(&path, rename);
                for _ in 0..3 {
                    frame(&mut desktop, width, height);
                }
                let submit = if rename {
                    "Rename folder"
                } else {
                    "Add folder"
                };
                for label in ["Folder name", submit, "Cancel folder name"] {
                    let [left, top, right, bottom] = desktop.controls[label];
                    assert!(
                        left >= 0. && top >= 0. && right <= width && bottom <= height,
                        "{label} at {width}×{height}"
                    );
                }
                if width == 360. {
                    // An iPhone's keyboard covers roughly the lower half.
                    assert!(desktop.controls[submit][3] < 370.);
                }
                // The server accepted it: the dialog closes and the list is read again.
                let next = if rename { "Cards/New" } else { "Cards/Old" };
                let then: Vec<&str> = next.split('/').collect();
                desktop.dialog.as_mut().unwrap().value["then"] = json!(then);
                desktop.intents.clear();
                desktop.remote.result = json!({"close_dialog":true});
                desktop.remote.result_id += 1;
                frame(&mut desktop, width, height);
                assert!(desktop.dialog.is_none());
                assert_eq!(desktop.pages.path.join("/"), next);
                let key = format!("library:{next}");
                assert!(desktop.intents.iter().any(|i| i.params["key"] == key));
            }
        }
    }

    #[test]
    fn a_refused_folder_name_keeps_the_dialog_and_what_was_typed() {
        let mut desktop = Desktop::default();
        desktop.remote.connected = true;
        desktop.open_page(Page::Library);
        desktop.open_folder_dialog(&[], false);
        desktop.dialog.as_mut().unwrap().value["name"] = json!("Cards");
        desktop.remote.message = "There is already a folder with that name.".into();
        desktop.remote.result = json!({"error_code":"exists"});
        desktop.remote.result_id += 1;
        assert!(desktop.refused());
        for _ in 0..3 {
            frame(&mut desktop, 360., 740.);
        }
        assert_eq!(desktop.dialog.as_ref().unwrap().value["name"], "Cards");
        // Opened again, it starts without the old refusal.
        desktop.open_folder_dialog(&[], false);
        assert!(!desktop.refused() && !desktop.has_message());
        desktop.remote.message = "Stop requested — waiting for the cutter".into();
        assert!(desktop.has_message(), "other messages still show");
    }

    #[test]
    fn cutters_show_status_and_stop_without_a_start_button() {
        let mut desktop = Desktop::default();
        desktop.remote.connected = true;
        desktop.remote.state = json!({"cutters":[{"id":"practice","simulated":true,"view":{
            "name":"Practice Cameo","online":true,"activity":"cutting","kind":"main","mat":{"state":"fresh"},"mat_loaded":true,
            "turn":{"id":"t1","job":{"job_id":"j1","revision":1}},"progress":{"fraction":0.5,"remaining_s":60,"passes_sent":1,"passes_total":2},
            "queue":[]}}]});
        desktop.open_page(Page::Cutters);
        frame(&mut desktop, 390., 844.);
        assert!(desktop.controls.contains_key("Stop practice"));
        assert!(desktop.controls.contains_key("Pause practice"));
        assert!(
            !desktop
                .controls
                .keys()
                .any(|k| k.starts_with("Start") || k == "Cut")
        );
    }
}
