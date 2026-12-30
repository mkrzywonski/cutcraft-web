use crate::{Desktop, list, text};
use egui::{Key, Modifiers, Ui};
use serde_json::json;

/// The files a design can be downloaded as; `None` separates the design from what is cut.
pub const DOWNLOADS: [(&str, &str); 2] = [
    ("project", "Project (.cutcraft)"),
    ("original", "Original design"),
];
/// Help dialogs, titled as their menu items; the manual follows them.
pub const HELP: [(&str, &str); 5] = [
    ("design-help", "How to save designs for cutting"),
    ("troubleshooting", "Troubleshooting"),
    ("ai-help", "Set up AI tools"),
    ("problem-report", "Problem report…"),
    ("about", "About CutCraft"),
];

impl Desktop {
    pub fn menus(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            let menu = ui.menu_button("File", |ui| {
                // Two places work can live: the household's Library on the CutCraft server, and
                // files on this device. Each section says which one its items use.
                section(ui, "Library");
                if self.menu_item(ui, "Library…", true) {
                    self.open_page(crate::pages::Page::Library);
                    ui.close();
                }
                if self.menu_item(ui, "Save to Library", self.has_design()) {
                    self.save(false);
                    ui.close();
                }
                if self.menu_item(ui, "Save to Library As…", self.has_design()) {
                    self.save(true);
                    ui.close();
                }
                if self.menu_item(ui, "Recent designs…", true) {
                    self.send("uploads", json!({}));
                    self.open_dialog("uploads", "Recent designs");
                    ui.close();
                }
                ui.separator();
                section(ui, "This device");
                if self.menu_item(ui, "Open file…", true) {
                    self.send("upload", json!({}));
                    ui.close();
                }
                if self.menu_item(ui, "Replace artwork from file…", self.has_design()) {
                    self.send("upload", json!({"update":true}));
                    ui.close();
                }
                if self.menu_item(ui, "Print-and-cut template…", true) {
                    self.open_dialog("template", "Print-and-cut template");
                    ui.close();
                }
                let download = ui.menu_button("Download", |ui| {
                    for (kind, label) in DOWNLOADS {
                        if self.menu_item(ui, label, self.has_design()) {
                            self.send("download", json!({"kind":kind}));
                            ui.close();
                        }
                    }
                });
                self.record("Menu Download", &download.response);
                ui.separator();
                if self.menu_item(ui, "Close design", self.has_design()) {
                    self.open_dialog("close", "Close design");
                    ui.close();
                }
            });
            self.record("Menu File", &menu.response);
            let menu = ui.menu_button("Edit", |ui| {
                for (label, id) in [("Undo", "history.undo"), ("Redo", "history.redo")] {
                    if self.menu_item(ui, label, self.enabled(id)) {
                        self.command(id, json!({}));
                    }
                }
                if self.menu_item(ui, "History…", true) {
                    self.open_dialog("history", "History");
                    ui.close();
                }
                ui.separator();
                for (kind, label) in [
                    ("materials", "Materials…"),
                    ("mats", "Mats…"),
                    ("fonts", "Fonts…"),
                    ("preferences", "Preferences…"),
                ] {
                    if self.menu_item(ui, label, true) {
                        self.open_dialog(kind, label);
                        if kind == "fonts" {
                            self.send("fonts", json!({}));
                        }
                        ui.close();
                    }
                }
                if self.menu_item(ui, "Cutters…", true) {
                    self.open_page(crate::pages::Page::Cutters);
                    ui.close();
                }
                if self.menu_item(ui, "Settings…", true) {
                    self.open_page(crate::pages::Page::Settings);
                    ui.close();
                }
                if self.menu_item(ui, "AI connection…", true) {
                    self.open_page(crate::pages::Page::Settings);
                    ui.close();
                }
            });
            self.record("Menu Edit", &menu.response);
            let menu = ui.menu_button("View", |ui| {
                for (screen, label) in [
                    ("side-by-side", "Side by side"),
                    ("overlay", "Overlay"),
                    ("mat", "Cut Preview"),
                ] {
                    let selected = self.screen() == screen;
                    if ui
                        .add_enabled(
                            !self.cut_busy(),
                            egui::Button::selectable(selected, label).shortcut_text(
                                ui.ctx().format_shortcut(&egui::KeyboardShortcut::new(
                                    Modifiers::COMMAND,
                                    match screen {
                                        "side-by-side" => Key::Num1,
                                        "overlay" => Key::Num2,
                                        _ => Key::Num3,
                                    },
                                )),
                            ),
                        )
                        .clicked()
                    {
                        self.command("view.show", json!({"screen":screen}));
                        ui.close();
                    }
                }
                ui.separator();
                let zoom = self.view_controls_enabled();
                let [bigger, smaller, fit] = self.zoom_labels();
                if self.menu_item(ui, bigger, zoom) {
                    self.zoom_view(true);
                }
                if self.menu_item(ui, smaller, zoom) {
                    self.zoom_view(false);
                }
                if self.menu_item(ui, fit, zoom) {
                    self.fit_view();
                }
                ui.checkbox(&mut self.tool_motion, "Show moves between cuts");
                ui.checkbox(&mut self.show_test, "Show test-cut spot");
                ui.separator();
                for units in ["inches", "millimetres"] {
                    if ui
                        .radio(self.remote.snapshot.ui.units == units, units)
                        .clicked()
                    {
                        self.command("settings.units", json!({"units":units}));
                    }
                }
                if self.menu_item(ui, "Interface font size and theme…", true) {
                    self.open_dialog("preferences", "Preferences");
                    ui.close();
                }
                if self.menu_item(ui, "Reset panel layout", true) {
                    self.reset_panel_layout();
                }
            });
            self.record("Menu View", &menu.response);
            let menu = ui.menu_button("Cut", |ui| {
                if self.menu_item(ui, "Cut Preview", !self.cut_busy()) {
                    self.command("view.show", json!({"screen":"mat"}));
                    ui.close();
                }
                if self.menu_item(ui, "Stop now", self.cut_busy()) {
                    self.send("cutter", json!({"id":self.cutter,"action":"stop"}));
                    ui.close();
                }

                if self.menu_item(ui, "Cut…", self.ready() && !self.cut_busy()) {
                    self.enter_cut(false);
                    ui.close();
                }
                if self.menu_item(ui, "Test Cut…", self.has_design() && !self.cut_busy()) {
                    self.enter_cut(true);
                    ui.close();
                }
                if self.menu_item(ui, "Cutters and queue…", true) {
                    self.open_page(crate::pages::Page::Cutters);
                    ui.close();
                }
            });
            self.record("Menu Cut", &menu.response);
            let menu = ui.menu_button("Help", |ui| {
                for (kind, label) in HELP {
                    if self.menu_item(ui, label, true) {
                        self.open_dialog(kind, label);
                        ui.close();
                    }
                }
                if self.menu_item(ui, "Manual", true) {
                    self.open_dialog("manual", "User manual");
                    ui.close();
                }
            });
            self.record("Menu Help", &menu.response);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.menu_item(ui, "Settings", true) {
                    self.open_page(crate::pages::Page::Settings);
                }
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(
                            self.remote
                                .snapshot
                                .design
                                .as_ref()
                                .map(|d| format!("{}{}", d.name, if d.unsaved { " •" } else { "" }))
                                .unwrap_or_else(|| "CutCraft".into()),
                        )
                        .weak(),
                    )
                    .truncate(),
                );
            });
        });
    }
    pub fn reset_panel_layout(&mut self) {
        self.command("settings.panel", json!({"order":[],"locked":[],"open":{}}));
    }
    /// On the mat the size controls change the design, not the view.
    fn zoom_labels(&self) -> [&'static str; 3] {
        if self.screen() == "mat" {
            [
                "Make design bigger",
                "Make design smaller",
                "Fit design to mat",
            ]
        } else {
            ["Zoom in", "Zoom out", "Fit in window"]
        }
    }
    pub fn menu_item(&mut self, ui: &mut Ui, label: &str, enabled: bool) -> bool {
        let mut button = egui::Button::new(label);
        if !self.phone
            && let Some(shortcut) = menu_shortcut(label)
        {
            button = button.shortcut_text(ui.ctx().format_shortcut(&shortcut));
        }
        let response = ui.add_enabled(enabled, button);
        self.record(label, &response);
        response.clicked()
    }
    fn tool(
        &mut self,
        ui: &mut Ui,
        icon: crate::chrome::Icon,
        label: &str,
        tip: &str,
        selected: bool,
        enabled: bool,
    ) -> bool {
        let r = crate::chrome::tool(ui, icon, label, tip, selected, enabled);
        self.record(tip, &r);
        r.clicked()
    }
    pub fn toolbar(&mut self, ui: &mut Ui) {
        use crate::chrome::Icon;
        let layout = crate::chrome::ToolbarLayout::new(
            ui.available_width(),
            egui::TextStyle::Button.resolve(ui.style()).size,
        );
        ui.spacing_mut().item_spacing.x = 5.;
        ui.horizontal(|ui| {
            if self.tool(ui, Icon::Open, "", "Open file…", false, true) {
                self.send("upload", json!({}));
            }
            if !layout.compact
                && self.tool(
                    ui,
                    Icon::Save,
                    "",
                    "Save to Library",
                    false,
                    self.has_design(),
                )
            {
                self.save(false);
            }
            crate::chrome::divider(ui);
            if layout.history {
                self.history_tools(ui);
            }
            crate::chrome::divider(ui);
            // From the Library, Cutters or Settings these lead back, even while a cut runs.
            let views = self.page.is_some() || !self.cut_busy();
            if layout.compact {
                let icon = match self.screen() {
                    "overlay" => Icon::Overlay,
                    "mat" => Icon::Mat,
                    _ => Icon::SideBySide,
                };
                let view =
                    crate::chrome::tool(ui, icon, "", "Choose view", self.page.is_none(), views);
                self.record("Choose view", &view);
                egui::Popup::menu(&view).show(|ui| {
                    for (screen, label) in [
                        ("side-by-side", "Side by side"),
                        ("overlay", "Overlay"),
                        ("mat", "Cut Preview"),
                    ] {
                        if self.button(ui, label, views) {
                            self.show_view(screen);
                            ui.close();
                        }
                    }
                });
            } else {
                for (screen, icon, label) in [
                    ("side-by-side", Icon::SideBySide, "Side by side"),
                    ("overlay", Icon::Overlay, "Overlay"),
                    ("mat", Icon::Mat, "Cut Preview"),
                ] {
                    if self.tool(
                        ui,
                        icon,
                        if layout.labels { label } else { "" },
                        label,
                        self.page.is_none() && self.screen() == screen,
                        views,
                    ) {
                        self.show_view(screen);
                    }
                }
            }
            crate::chrome::divider(ui);
            if layout.zoom {
                self.zoom_tools(ui);
            }
            let more = crate::chrome::tool(ui, Icon::More, "", "More tools", false, true);
            self.record("More tools", &more);
            egui::Popup::menu(&more).show(|ui| {
                if layout.compact && self.button(ui, "Save to Library", self.has_design()) {
                    self.save(false);
                    ui.close();
                }
                if self.button(ui, "Recent designs…", true) {
                    self.send("uploads", json!({}));
                    self.open_dialog("uploads", "Recent designs");
                    ui.close();
                }
                if !layout.history {
                    ui.horizontal(|ui| self.history_tools(ui));
                }
                if !layout.zoom {
                    ui.horizontal(|ui| self.zoom_tools(ui));
                }
                ui.separator();
                let units = if self.remote.snapshot.ui.units == "inches" {
                    "millimetres"
                } else {
                    "inches"
                };
                if self.button(ui, &format!("Use {units}"), true) {
                    self.command("settings.units", json!({"units":units}));
                    ui.close();
                }
                for (kind, label) in [("materials", "Materials…"), ("mats", "Mats…")] {
                    if self.button(ui, label, true) {
                        self.open_dialog(kind, label);
                        ui.close();
                    }
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let page = self.page.is_some();
                let on_cut = self.screen() == "cut";
                let on_test = self.screen() == "test-cut";
                // From another screen these return to the cut screen instead of leaving it.
                let cut = on_cut && !page;
                let test = on_test && !page;
                if self.cut_busy() {
                    if self.tool(ui, Icon::Stop, "Stop", "Stop now", false, true) {
                        self.send("cutter", json!({"id":self.cutter,"action":"stop"}));
                    }
                    return;
                }
                if self.tool(
                    ui,
                    if cut { Icon::Exit } else { Icon::Cut },
                    if cut { "Exit" } else { "Cut" },
                    "Cut",
                    cut,
                    self.ready() || on_cut,
                ) {
                    if cut {
                        self.command("view.show", json!({"screen":"mat"}));
                    } else if on_cut {
                        self.page = None;
                    } else {
                        self.enter_cut(false);
                    }
                }
                if self.tool(
                    ui,
                    if test { Icon::Exit } else { Icon::TestCut },
                    if test { "Exit" } else { "Test Cut" },
                    "Test Cut",
                    test,
                    self.has_design(),
                ) {
                    if test {
                        self.command("view.show", json!({"screen":"mat"}));
                    } else if on_test {
                        self.page = None;
                    } else {
                        self.enter_cut(true);
                    }
                }
            });
        });
    }
    /// Shows a workspace view. From another screen it may only need to return to the one already
    /// there; while a cut runs, that is the cut screen.
    fn show_view(&mut self, screen: &str) {
        if self.page.is_some() && (self.cut_busy() || !self.has_design() || self.screen() == screen)
        {
            self.page = None;
        } else {
            self.command("view.show", json!({"screen":screen}));
        }
    }
    fn history_tools(&mut self, ui: &mut Ui) {
        use crate::chrome::Icon;
        if self.tool(
            ui,
            Icon::Undo,
            "",
            "Undo",
            false,
            self.enabled("history.undo"),
        ) {
            self.command("history.undo", json!({}));
        }
        if self.tool(
            ui,
            Icon::Redo,
            "",
            "Redo",
            false,
            self.enabled("history.redo"),
        ) {
            self.command("history.redo", json!({}));
        }
    }
    fn zoom_tools(&mut self, ui: &mut Ui) {
        use crate::chrome::Icon;
        let zoom = self.view_controls_enabled();
        if self.tool(
            ui,
            Icon::Minus,
            "",
            if self.screen() == "mat" {
                "Make design smaller"
            } else {
                "Zoom out"
            },
            false,
            zoom,
        ) {
            self.zoom_view(false);
        }
        if self.tool(
            ui,
            Icon::Plus,
            "",
            if self.screen() == "mat" {
                "Make design bigger"
            } else {
                "Zoom in"
            },
            false,
            zoom,
        ) {
            self.zoom_view(true);
        }
        if self.tool(
            ui,
            Icon::Fit,
            "",
            if self.screen() == "mat" {
                "Fit design to mat"
            } else {
                "Fit in window"
            },
            false,
            zoom,
        ) {
            self.fit_view();
        }
    }
    pub fn save(&mut self, as_new: bool) {
        if as_new
            || self
                .remote
                .snapshot
                .design
                .as_ref()
                .is_none_or(|d| d.saved.is_none())
        {
            self.open_dialog("save", "Save to Library");
            if let Some(d) = self.dialog.as_mut() {
                d.value = json!({"name":self.remote.snapshot.design.as_ref().map(|d|d.name.clone()).unwrap_or_default(),"folder":""});
            }
        } else {
            self.send("save", json!({"close_after":self.close_after_save}));
        }
    }
    pub fn enter_cut(&mut self, test: bool) {
        self.choose_cutter();
        self.command(
            "view.show",
            json!({"screen":if test{"test-cut"}else{"cut"}}),
        );

        self.send("select-cutter", json!({"cutter":self.cutter}));
    }
    /// Without a choice in this window yet: the cutter this browser used last, else the first one.
    fn choose_cutter(&mut self) {
        if !self.cutter.is_empty() {
            return;
        }
        let cutters = list(&self.remote.state["cutters"]);
        let last = &self.remote.preferences["cutter"];
        if let Some(c) = cutters
            .iter()
            .find(|c| c["id"] == *last)
            .or_else(|| cutters.first())
        {
            self.cutter = text(&c["id"]).into();
        }
    }
    /// The name of another design whose prepared cut this idle cutter still holds. The cut screen
    /// never draws it: it would look like the open design.
    fn other_designs_cut(&self) -> Option<String> {
        let copy = &self.remote.cut_preview["copy"];
        let design = self.remote.snapshot.design.as_ref()?;
        (!self.cut_busy() && !copy.is_null() && copy["source_sha256"] != design.source_sha256)
            .then(|| text(&copy["name"]).to_owned())
    }
    pub fn cut_busy(&self) -> bool {
        list(&self.remote.state["cutters"]).iter().any(|c| {
            c["id"] == self.cutter
                && matches!(
                    text(&c["view"]["activity"]),
                    "testing" | "cutting" | "paused" | "stopping" | "confirming-stop"
                )
        })
    }
    pub fn keyboard(&mut self, ctx: &egui::Context) {
        let pressed = |modifiers, key| {
            ctx.input_mut(|i| i.consume_shortcut(&egui::KeyboardShortcut::new(modifiers, key)))
        };
        // Stop remains available through modal dialogs, text editing and pending network work.
        if self.cut_busy() && pressed(Modifiers::NONE, Key::Escape) {
            self.send("cutter", json!({"id":self.cutter,"action":"stop"}));
            return;
        }
        if self.dialog.is_some() || ctx.text_edit_focused() {
            return;
        }
        let shift = Modifiers::COMMAND | Modifiers::SHIFT;
        if pressed(Modifiers::COMMAND, Key::O) {
            self.send("upload", json!({}));
        }
        if pressed(shift, Key::S) && self.has_design() {
            self.save(true);
        } else if pressed(Modifiers::COMMAND, Key::S) && self.has_design() {
            self.save(false);
        }
        if (pressed(shift, Key::Z) || pressed(Modifiers::COMMAND, Key::Y))
            && self.enabled("history.redo")
        {
            self.command("history.redo", json!({}));
        } else if pressed(Modifiers::COMMAND, Key::Z) && self.enabled("history.undo") {
            self.command("history.undo", json!({}));
        }
        if self.has_design() && !self.cut_busy() {
            for (key, screen) in [
                (Key::Num1, "side-by-side"),
                (Key::Num2, "overlay"),
                (Key::Num3, "mat"),
            ] {
                if pressed(Modifiers::COMMAND, key) {
                    self.command("view.show", json!({"screen":screen}));
                }
            }
        }
        if self.view_controls_enabled() {
            if pressed(Modifiers::COMMAND, Key::Num0) {
                self.fit_view();
            }
            if pressed(Modifiers::COMMAND, Key::Equals) || pressed(Modifiers::COMMAND, Key::Plus) {
                self.zoom_view(true);
            }
            if pressed(Modifiers::COMMAND, Key::Minus) {
                self.zoom_view(false);
            }
        }
    }
    fn view_controls_enabled(&self) -> bool {
        self.has_design()
            && !matches!(self.screen(), "cut" | "test-cut")
            && (self.screen() != "mat" || self.enabled("design.size"))
    }
    fn zoom_view(&mut self, bigger: bool) {
        if !self.view_controls_enabled() {
            return;
        }
        if self.screen() == "mat" {
            self.resize_step(if bigger { 1.1 } else { 1. / 1.1 });
        } else {
            self.zoom = (self.zoom * if bigger { 1.25 } else { 1. / 1.25 }).clamp(0.1, 50.);
        }
    }
    pub fn fit_view(&mut self) {
        if !self.view_controls_enabled() {
            return;
        }
        if self.screen() == "mat" {
            self.command("design.size", json!({"fit":true}));
        } else {
            self.zoom = 1.;
            self.pan = egui::Vec2::ZERO;
        }
    }
    fn resize_step(&mut self, factor: f64) {
        if let Some([w, _]) = self.remote.snapshot.ui.size_mm {
            self.command("design.size", json!({"width_mm":w*factor}));
        }
    }
    /// The cut screen's controls: cutter, material, loading, Start, progress, Pause and Stop.
    fn cut_controls(&mut self, ui: &mut Ui, test: bool) {
        ui.heading(if test { "Test Cut" } else { "Cut" });
        let cutters = list(&self.remote.state["cutters"]);
        self.choose_cutter();
        let before = self.cutter.clone();
        let name = cutters
            .iter()
            .find(|c| c["id"] == self.cutter)
            .and_then(|c| c["view"]["name"].as_str())
            .unwrap_or(&self.cutter)
            .to_owned();
        ui.add_enabled_ui(!self.cut_busy(), |ui| {
            egui::ComboBox::from_label("Cutter")
                .selected_text(name)
                .show_ui(ui, |ui| {
                    for c in &cutters {
                        let id = text(&c["id"]);
                        ui.selectable_value(&mut self.cutter, id.into(), text(&c["view"]["name"]));
                    }
                });
        });
        if self.cutter != before {
            self.send("select-cutter", json!({"cutter":self.cutter}));
        }
        let cutter = cutters
            .iter()
            .find(|c| c["id"] == self.cutter)
            .cloned()
            .unwrap_or_default();
        let v = cutter["view"].clone();
        ui.separator();
        let other = self.other_designs_cut();
        let held = self.remote.cut_preview["copy"]["id"].clone();
        let preview = if other.is_some() {
            serde_json::Value::Null
        } else {
            self.remote.cut_preview.clone()
        };
        let busy = self.cut_busy();
        let uncertain = !self.remote.start_recovery.is_null();
        if !busy {
            if !self.remote.history_error.is_empty() {
                ui.label(&self.remote.history_error);
            }
            if self.remote.cut_history["cutter"] == self.cutter
                && let Some(last) = list(&self.remote.cut_history["executions"]).first()
            {
                ui.strong(format!(
                    "Last {}: {}",
                    if last["kind"] == "test" {
                        "test cut"
                    } else {
                        "cut"
                    },
                    text(&last["status"])
                ));
                ui.label(text(&last["when"]));
                if last["status"] == "Interrupted" {
                    ui.label("What was cut is uncertain. Inspect the material and load fresh material before trying again.");
                }
                if last["status"] == "Stopped" {
                    ui.label("The cut was stopped. Inspect the material; it was not completed.");
                }
                if last["status"] != "Stopped" && !text(&last["reason"]).is_empty() {
                    ui.label(text(&last["reason"]));
                }
            }
            if self.button(ui, "Cut history…", true) {
                self.open_dialog("cut-history", "Your cut history");
            }
        }

        if self.remote.start_recovery["unreadable"] == true {
            ui.strong("Start is blocked");
            ui.label("The browser could not read its saved Start request. Restore access to browser session storage and reload. Other project controls remain available.");
        } else if uncertain {
            ui.strong("Start is not confirmed");
            ui.label(format!("Check cutter {} before trying again. Retry uses revision {} of the originally prepared copy, even if you have since edited the design.",text(&self.remote.start_recovery["cutter"]), self.remote.start_recovery["body"]["revision"]));
            if self.button(ui, "Check Start status", !self.remote.pending) {
                self.send("check-start", json!({}));
            }
            if self.button(ui, "Retry original Start", !self.remote.pending) {
                self.send("retry-start", json!({}));
            }
            if !busy && self.button(ui, "Stop now", true) {
                self.send(
                    "cutter",
                    json!({"id":self.remote.start_recovery["cutter"],"action":"stop"}),
                );
            }
        }

        let copy = &preview["copy"];
        let changed = self.remote.snapshot.design.as_ref().is_some_and(|design| {
            !copy.is_null()
                && (copy["project_revision"] != design.project_revision
                    || copy["source_sha256"] != design.source_sha256
                    || copy["incarnation"] != self.remote.snapshot.incarnation)
        });
        let cancelled = other.is_none() && v["turn"]["review_cancelled"] == true;
        if let Some(name) = &other {
            ui.label(if v["turn"]["job"]["job_id"] == held {
                format!("This cutter still has a cut prepared from “{name}”. Preparing this design replaces it.")
            } else {
                format!("A cut prepared from “{name}” is still waiting for this cutter.")
            });
        }
        if (changed || cancelled) && !busy {
            ui.strong(if changed {
                "Settings changed since this cut was prepared"
            } else {
                "This cut review was cancelled"
            });
            ui.label("Prepare the current settings to review the updated cut. Earlier test areas stay reserved on the same material.");
            if self.button(
                ui,
                if changed {
                    "Prepare updated cut"
                } else {
                    "Prepare cut again"
                },
                !self.remote.pending,
            ) {
                self.send("prepare-cut", json!({"cutter":self.cutter,"test":test}));
            }
        }
        let material = if preview["material"].is_object() {
            &preview["material"]
        } else if !busy && copy.is_null() {
            &self.remote.snapshot.ui.sheet["material"]
        } else {
            &serde_json::Value::Null
        };
        if material.is_object() {
            ui.strong(text(&material["name"]));
            ui.label(format!(
                "Blade {} · force {} · speed {} · {} pass(es)",
                material["blade"], material["force"], material["speed"], material["passes"]
            ));
        } else {
            ui.label("Recovering the reviewed material settings…");
        }
        for (n, step) in list(&preview["steps"]).iter().enumerate() {
            ui.label(format!("{}. {}", n + 1, text(step)));
        }
        let waiting = preview["copy"]["id"]
            .as_str()
            .is_some_and(|id| list(&v["queue"]).iter().any(|q| q["job"]["job_id"] == id));
        if let Some(seconds) = preview["estimate_s"].as_f64().filter(|s| s.is_finite()) {
            ui.label(format!("About {:.0} seconds (estimate)", seconds.ceil()));
        }
        if waiting {
            ui.strong("Waiting for this cutter");
            ui.label("Your prepared cut is in the queue. Start will be available when it is your turn and the mat is ready.");
        }
        if !waiting && (preview.is_null() || preview["geometry"].is_null()) {
            ui.label(if test {
                "Choose Cut pattern to review the pattern and loading instructions."
            } else {
                "Choose Cut this sheet to review the design and loading instructions."
            });
            if self.button(
                ui,
                if test {
                    "Cut pattern"
                } else {
                    "Cut this sheet"
                },
                !self.remote.pending && !self.cutter.is_empty(),
            ) {
                self.send("prepare-cut", json!({"cutter":self.cutter,"test":test}));
            }
        }
        ui.separator();
        let request_owned = self.remote.cutter_request.clone();
        let request = request_owned.as_str();
        let stopping = self.remote.stopping_cutter == self.cutter && !self.cutter.is_empty()
            || matches!(text(&v["activity"]), "stopping" | "confirming-stop");
        let state = text(&v["activity"]);
        ui.strong(match state {
            "testing" => "Test cut in progress",
            "cutting" => "Cutting",
            "paused" => "Paused",
            "stopping" => "Stopping — waiting for confirmation",
            "confirming-stop" => "Checking that the cutter stopped",
            "check-cutter" => "Check the cutter",
            _ => {
                if v["mat"]["state"] == "used" {
                    "Inspect the material"
                } else if v["mat_loaded"] == true {
                    "Mat loaded"
                } else {
                    "Load the mat"
                }
            }
        });
        if !busy && self.remote.snapshot.ui.sheet["print_and_cut"] == true {
            ui.label(
                "Print and cut: put the printed sheet at the mat's top-left corner, the side with the square first. The cutter finds the marks, then cuts.",
            );
        }
        if busy {
            if stopping {
                ui.spinner();
                ui.label("Waiting for the cutter to stop.");
            } else if v["progress"].is_null() {
                ui.label("Starting… checking the cutter is ready.");
            } else if v["progress"]["phase"] == "finding-marks" {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        "Finding the registration marks… Nothing is cut until they are found.",
                    );
                });
            } else {
                let fraction = (crate::number(&v["progress"]["fraction"]) as f32).clamp(0., 1.);
                ui.add(
                    egui::ProgressBar::new(fraction)
                        .text(format!("About {:.0}% (estimated)", fraction * 100.)),
                );
                if let Some(seconds) = v["progress"]["remaining_s"]
                    .as_f64()
                    .filter(|s| s.is_finite() && *s >= 0.)
                {
                    ui.label(if seconds < 1. {
                        "Less than a second remaining (estimate)".into()
                    } else {
                        format!("About {:.0} seconds remaining (estimate)", seconds.ceil())
                    });
                }
            }
            ui.strong("Estimated progress — not the blade’s exact position");
            if !preview["motion"].is_null() {
                for (colour, label) in [
                    (crate::motion::DONE, "Black: cut (estimated)"),
                    (crate::motion::TODO, "Red: still to cut"),
                    (
                        crate::motion::QUEUED,
                        "Orange: queued; blade may be anywhere along it",
                    ),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        let (r, _) =
                            ui.allocate_exact_size(egui::vec2(20., 12.), egui::Sense::hover());
                        ui.painter()
                            .rect_filled(r, 2., egui::Color32::from_gray(246));
                        ui.painter().line_segment(
                            [r.left_center(), r.right_center()],
                            egui::Stroke::new(2., colour),
                        );
                        ui.small(label);
                    });
                }
            } else {
                ui.small("Detailed motion preview unavailable.");
            }
            let pausing = state != "paused"
                && (request == "pause"
                    || v["pause_requested"] == true
                    || v["progress"]["phase"] == "pausing");
            if pausing && !stopping {
                ui.label("Pausing at the end of this cut…");
            }
            if self.button(
                ui,
                if request == "resume" {
                    "Resuming…"
                } else if state == "paused" {
                    "Resume"
                } else if pausing {
                    "Pausing…"
                } else {
                    "Pause"
                },
                !self.remote.pending
                    && !stopping
                    && !pausing
                    && matches!(state, "testing" | "cutting" | "paused"),
            ) {
                self.send(
                    "cutter",
                    json!({"id":self.cutter,"action":if state=="paused"{"resume"}else{"pause"}}),
                );
            }
            let stop = ui.add(
                egui::Button::new(
                    egui::RichText::new(if stopping { "Stopping…" } else { "Stop now" })
                        .color(egui::Color32::WHITE),
                )
                .fill(egui::Color32::from_rgb(166, 36, 39)),
            );
            self.record("Stop now", &stop);
            if stop.clicked() {
                self.send("cutter", json!({"id":self.cutter,"action":"stop"}));
            }
        } else {
            if v["mat"]["state"] == "unseen" && v["mat_loaded"] == true {
                ui.label("CutCraft did not see this mat load. Confirm only if it has fresh material where this cut will go.");
                if self.button(ui, "This mat has fresh material", !self.remote.pending) {
                    self.send("cutter", json!({"id":self.cutter,"action":"mat-fresh"}));
                }
            }
            let tests = v["turn"]["tests"].as_u64().unwrap_or(0);
            if test && tests > self.reviewed_tests && v["mat"]["state"] == "fresh" {
                ui.strong("Test cut finished");
                ui.label("Check how the pattern weeds. Adjust material settings if needed, or try another pattern.");
                if self.button(ui, "Try another pattern", !self.remote.pending) {
                    self.reviewed_tests = tests;
                }
            }
            let own_copy = preview.get("copy").filter(|c| !c.is_null());
            let ready = !uncertain
                && !changed
                && !cancelled
                && (!test || tests <= self.reviewed_tests)
                && self.remote.connected
                && !self.remote.pending
                && v["online"] == true
                && v["activity"] == "idle"
                && v["mat"]["state"] == "fresh"
                && v["mat_loaded"] == true
                && own_copy.is_some_and(|c| c["id"] == v["turn"]["job"]["job_id"])
                && !preview["geometry"].is_null();
            if self.named_button(
                ui,
                if request == "start" {
                    "Starting…"
                } else {
                    "Start"
                },
                "Start",
                ready,
            ) {
                let start = json!({"boot":self.remote.state["boot"],"kind":if test{"test"}else{"main"},"turn":v["turn"]["id"],"job_id":v["turn"]["job"]["job_id"],"revision":v["turn"]["job"]["revision"],"generation":v["mat"]["generation"],"action_epoch":v["action_epoch"]});
                self.send("start", json!({"cutter":self.cutter,"start":start}));
            }
            if v["mat"]["state"] == "used" {
                ui.strong("Fresh material needed");
                ui.label("Unload and load fresh material for another cut.");
            }
            if tests > 0 {
                ui.label(format!("{tests} test cut(s) on this mat. The next pattern stays clear of earlier tests."));
            }
            if self.button(ui, "Troubleshooting", true) {
                self.open_dialog("troubleshooting", "Troubleshooting");
            }
        }
        match request {
            "load" => {
                ui.spinner();
                ui.label("Checking that the mat is loaded…");
            }
            "unload" => {
                ui.spinner();
                ui.label("Checking that the mat is out…");
            }
            "prepare-cut" => {
                ui.spinner();
                ui.label("Preparing your cut…");
            }
            "start" => {
                ui.spinner();
                ui.label("Recording the cut and checking the cutter…");
            }
            _ => {}
        }
        if cutter["simulated"] == true {
            ui.separator();
            ui.label("Simulated Cameo — no physical motion");
            ui.horizontal(|ui| {
                for (load, label) in [(true, "Load virtual mat"), (false, "Unload virtual mat")] {
                    if self.button(
                        ui,
                        label,
                        !busy
                            && if load {
                                v["mat"]["state"] == "none"
                            } else {
                                v["mat_loaded"] == true
                            },
                    ) {
                        self.send(
                            "cutter",
                            json!({"id":self.cutter,"action":"practice","body":{"load":load}}),
                        );
                    }
                }
            });
        }
        if !busy && !uncertain && self.has_design() {
            egui::CollapsingHeader::new("Adjust material settings").show(ui, |ui| {
                self.group_body(ui, "Material");
            });
        }
    }

    pub fn cutting(&mut self, ui: &mut Ui) {
        let test = self.screen() == "test-cut";
        if self.phone {
            // One screen, as on the desktop: the cut steps under the mat on an upright phone,
            // beside it on a sideways one. The key and the cut's progress stay with the mat.
            let size = ui.available_size();
            let panel = if size.x > size.y {
                egui::Panel::right("phone-cut-controls").default_size(size.x * 0.5)
            } else {
                egui::Panel::bottom("phone-cut-controls").default_size(size.y * 0.5)
            };
            panel.resizable(false).show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("cut controls")
                    .auto_shrink(false)
                    .show(ui, |ui| self.cut_controls(ui, test));
            });
        } else {
            egui::Panel::right("loading-controls")
                .default_size(370.)
                .min_size(310.)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("cut controls")
                        .show(ui, |ui| self.cut_controls(ui, test));
                });
        }
        let saved = self.remote.geometry.clone();
        // Never substitute the editable draft when the owned cut preview is unavailable.
        let active = list(&self.remote.state["cutters"])
            .into_iter()
            .find(|c| c["id"] == self.cutter)
            .unwrap_or_default();
        let last = &self.remote.cut_history["executions"][0];
        let stopped = !self.cut_busy()
            && self.remote.cut_preview["copy"].is_null()
            && last["status"] == "Stopped"
            && last["kind"] == if test { "test" } else { "main" }
            && self.remote.last_execution_preview["cutter"] == self.cutter
            && last["execution"].is_string()
            && last["execution"] == self.remote.last_execution_preview["execution"];
        let reviewed = if stopped {
            ui.label("Stopped plan · Inspect the material to see where the cutter stopped.");
            Some(std::mem::replace(
                &mut self.remote.cut_preview,
                self.remote.last_execution_preview.clone(),
            ))
        } else {
            None
        };
        let unprepared = !self.cut_busy()
            && (self.remote.cut_preview["copy"].is_null() || self.other_designs_cut().is_some());
        self.remote.geometry = if unprepared {
            saved.clone()
        } else if self.cut_busy()
            && active["view"]["cutting"]["job_id"] != self.remote.cut_preview["copy"]["id"]
        {
            Default::default()
        } else {
            serde_json::from_value(self.remote.cut_preview["geometry"].clone()).unwrap_or_default()
        };
        if unprepared {
            ui.label("Not prepared — review this layout before starting.");
        }
        self.unprepared_cut_preview = unprepared;
        self.canvas(ui);
        self.unprepared_cut_preview = false;
        self.remote.geometry = saved;
        if let Some(reviewed) = reviewed {
            self.remote.cut_preview = reviewed;
        }
    }
}

/// A greyed heading naming where a menu section's items work.
fn section(ui: &mut Ui, name: &str) {
    ui.label(egui::RichText::new(name.to_uppercase()).weak().strong());
}

fn menu_shortcut(label: &str) -> Option<egui::KeyboardShortcut> {
    let (modifiers, key) = match label {
        "Open file…" => (Modifiers::COMMAND, Key::O),
        "Save to Library" => (Modifiers::COMMAND, Key::S),
        "Save to Library As…" => (Modifiers::COMMAND | Modifiers::SHIFT, Key::S),
        "Undo" => (Modifiers::COMMAND, Key::Z),
        "Redo" => (Modifiers::COMMAND | Modifiers::SHIFT, Key::Z),
        "Zoom in" | "Make design bigger" => (Modifiers::COMMAND, Key::Plus),
        "Zoom out" | "Make design smaller" => (Modifiers::COMMAND, Key::Minus),
        "Fit in window" | "Fit design to mat" => (Modifiers::COMMAND, Key::Num0),
        "Cut Preview" => (Modifiers::COMMAND, Key::Num3),
        "Stop now" => (Modifiers::NONE, Key::Escape),
        _ => return None,
    };
    Some(egui::KeyboardShortcut::new(modifiers, key))
}

#[cfg(test)]
mod interaction_tests {
    use super::*;

    fn key_input(key: Key, modifiers: Modifiers) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280., 900.),
            )),
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn unprepared_cut_shows_the_mat_and_material_but_never_substitutes_for_an_active_cut() {
        let mut desktop = Desktop {
            cutter: "practice".into(),
            ..Default::default()
        };
        desktop.remote.snapshot.design = Some(Default::default());
        desktop.remote.snapshot.ui.screen = "test-cut".into();
        desktop.remote.snapshot.ui.sheet = json!({"material":{"name":"Authored vinyl","blade":2,"force":10,"speed":3,"passes":1},"piece_mm":[100,100],"piece_at_mm":[0,0]});
        desktop.remote.geometry.mat = Some(cutcraft_web_protocol::MatGeometry {
            outer_mm: [330., 350.],
            sticky_mm: [10., 20., 320., 330.],
            origin_mm: [10., 20.],
            ..Default::default()
        });
        let ctx = egui::Context::default();
        for busy in [false, true] {
            desktop.remote.state = json!({"cutters":[{"id":"practice","view":{"activity":if busy {"testing"} else {"idle"},"cutting":if busy {json!({"job_id":"active-copy"})} else {json!(null)}}}]});
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1280., 900.),
                    )),
                    ..Default::default()
                },
                |ui| desktop.cutting(ui),
            );
            output.textures_delta.clear();
            let labels: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|s| {
                    if let egui::Shape::Text(t) = &s.shape {
                        Some(t.galley.text())
                    } else {
                        None
                    }
                })
                .collect();
            assert_eq!(
                labels.iter().any(|label| label.contains("Start corner")),
                !busy,
                "only an unprepared idle cut can show the draft mat"
            );
            if !busy {
                assert!(labels.iter().any(|s| s.contains("Blade 2 · force 10")));
                assert!(labels.iter().any(|s| s.starts_with("Not prepared")));
            }
            if busy {
                assert!(
                    !labels.iter().any(|s| s.contains("Blade 2")),
                    "active material must never come from the editable draft"
                );
            }
            assert!(!desktop.unprepared_cut_preview);
        }
    }

    #[test]
    fn the_cut_screen_never_draws_another_designs_prepared_cut() {
        for (source, job, own) in [
            ("open", "copy-1", true),
            ("other", "copy-1", false),
            ("other", "copy-2", false),
        ] {
            let mut desktop = Desktop {
                cutter: "cameo".into(),
                ..Default::default()
            };
            desktop.remote.connected = true;
            desktop.remote.snapshot.ui.screen = "cut".into();
            desktop.remote.snapshot.design = Some(cutcraft_web_protocol::DesignView {
                source_sha256: "open".into(),
                ..Default::default()
            });
            desktop.remote.cut_preview = json!({"copy":{"id":"copy-1","name":"Stickers","source_sha256":source,"project_revision":0,"incarnation":""},"geometry":{"id":"prepared"},"steps":["Load the stickers"]});
            // Everything else Start needs is in place.
            desktop.remote.state = json!({"cutters":[{"id":"cameo","view":{"activity":"idle","online":true,"mat_loaded":true,"mat":{"state":"fresh"},"turn":{"job":{"job_id":job},"review_cancelled":true}}}]});
            let ctx = egui::Context::default();
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1280., 900.),
                    )),
                    ..Default::default()
                },
                |ui| desktop.cutting(ui),
            );
            output.textures_delta.clear();
            let shows = |words: &str| {
                output.shapes.iter().any(
                    |s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().contains(words)),
                )
            };
            assert_eq!(shows("Load the stickers"), own);
            assert_eq!(shows("Not prepared"), !own);
            assert_eq!(shows("review was cancelled"), own);
            assert_eq!(shows("“Stickers”. Preparing"), !own && job == "copy-1");
            assert_eq!(shows("“Stickers” is still waiting"), job == "copy-2");
            assert_eq!(desktop.controls.contains_key("Cut this sheet"), !own);
        }
    }

    #[test]
    fn cut_uses_the_cutter_this_browser_used_last() {
        for (last, expected) in [
            (json!("cameo"), "cameo"),
            (json!("gone"), "practice"),
            (json!(null), "practice"),
        ] {
            let mut desktop = Desktop::default();
            desktop.remote.state = json!({"cutters":[{"id":"practice"},{"id":"cameo"}]});
            desktop.remote.preferences = json!({"cutter":last});
            desktop.enter_cut(false);
            assert_eq!(desktop.cutter, expected);
            let sent = desktop.intents.last().unwrap();
            assert_eq!(sent.params["cutter"], expected);
        }
    }

    #[test]
    fn toolbar_stays_on_one_line_at_supported_widths_and_font_sizes() {
        for width in [600., 640., 800., 1024., 1280.] {
            for size in [10., 14., 24.] {
                let mut desktop = Desktop::default();
                desktop.remote.snapshot.ui.font_size = size;
                desktop.remote.snapshot.design = Some(cutcraft_web_protocol::DesignView { name: "A very long authored project name that should truncate instead of widening the menu".into(), ..Default::default() });
                let ctx = egui::Context::default();
                for _ in 0..2 {
                    let mut output = ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(width, 900.),
                            )),
                            ..Default::default()
                        },
                        |ui| desktop.frame(ui),
                    );
                    output.textures_delta.clear();
                }
                let open = desktop.controls["Open file…"];
                let more = desktop.controls["More tools"];
                let cut = desktop.controls["Cut"];
                let test = desktop.controls["Test Cut"];
                for rect in [more, cut, test] {
                    assert!(
                        (rect[1] - open[1]).abs() < 2.,
                        "wrapped at {width}/{size}: {rect:?} vs {open:?}"
                    );
                    assert!(
                        rect[0] >= 0. && rect[2] <= width,
                        "offscreen at {width}/{size}: {rect:?}"
                    );
                }
                assert!(
                    more[2] < test[0],
                    "toolbar overlaps cut actions at {width}/{size}"
                );
                let expected = egui::Style::default();
                for (kind, font) in &ctx.global_style().text_styles {
                    assert!(
                        (font.size - expected.text_styles[kind].size * size / 14.).abs() < 0.01,
                        "all text styles scale once, including dialogs and headings"
                    );
                }
            }
        }
    }

    #[test]
    fn escape_stops_through_a_modal_and_pending_request() {
        let mut desktop = Desktop {
            cutter: "practice".into(),
            ..Default::default()
        };
        desktop.remote.pending = true;
        desktop.remote.snapshot.ui.screen = "cut".into();
        desktop.remote.state = json!({"cutters":[{"id":"practice","view":{"activity":"cutting"}}]});
        desktop.open_dialog("troubleshooting", "Troubleshooting");
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(key_input(Key::Escape, Modifiers::NONE), |ui| {
            desktop.frame(ui)
        });
        output.textures_delta.clear();
        assert!(
            desktop
                .intents
                .iter()
                .any(|i| i.action == "cutter"
                    && i.params == json!({"id":"practice","action":"stop"}))
        );
        assert!(
            desktop.controls.contains_key("Stop now"),
            "a visible Stop is also available in the modal"
        );
    }

    #[test]
    fn undo_in_a_text_field_does_not_undo_the_project() {
        let mut desktop = Desktop::default();
        desktop.remote.connected = true;
        desktop.remote.snapshot.ui.history = json!({"undo":[{"label":"project edit"}]});
        desktop.remote.snapshot.ui.commands = vec![json!({"id":"history.undo","enabled":true})];
        let ctx = egui::Context::default();
        let mut draft = "A material name".to_owned();
        let mut output = ctx.run_ui(Default::default(), |ui| {
            ui.add(egui::TextEdit::singleline(&mut draft).id(egui::Id::new("draft")))
                .request_focus();
        });
        output.textures_delta.clear();
        assert!(ctx.text_edit_focused());
        let mut output = ctx.run_ui(key_input(Key::Z, Modifiers::COMMAND), |ui| {
            desktop.keyboard(ui.ctx());
            ui.add(egui::TextEdit::singleline(&mut draft).id(egui::Id::new("draft")));
        });
        output.textures_delta.clear();
        assert!(desktop.intents.is_empty());
    }

    #[test]
    fn save_as_and_view_shortcuts_work_but_cut_screens_cannot_resize() {
        let mut desktop = Desktop::default();
        desktop.remote.snapshot.design = Some(Default::default());
        desktop.remote.snapshot.ui.screen = "side-by-side".into();
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(
            key_input(Key::S, Modifiers::COMMAND | Modifiers::SHIFT),
            |ui| desktop.keyboard(ui.ctx()),
        );
        output.textures_delta.clear();
        assert_eq!(desktop.dialog.as_ref().unwrap().kind, "save");
        desktop.dialog = None;
        let mut output = ctx.run_ui(key_input(Key::Num2, Modifiers::COMMAND), |ui| {
            desktop.keyboard(ui.ctx())
        });
        output.textures_delta.clear();
        assert!(desktop.intents.iter().any(|i|i.params["id"]=="view.show" && i.params["params"]["screen"]=="overlay"));
        desktop.intents.clear();
        for screen in ["cut", "test-cut"] {
            desktop.remote.snapshot.ui.screen = screen.into();
            let before = desktop.zoom;
            desktop.zoom_view(true);
            desktop.fit_view();
            assert_eq!(desktop.zoom, before);
            assert!(desktop.intents.is_empty());
        }
    }
}
