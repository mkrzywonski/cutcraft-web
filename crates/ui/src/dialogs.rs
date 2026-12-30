use crate::{Desktop, Dialog, list, number, text};
use egui::{Context, Ui};
use serde_json::{Value, json};
/// Long lists and editors, which take a computer window's full height.
const TALL: [&str; 6] = [
    "materials",
    "mats",
    "material-edit",
    "mat-edit",
    "fonts",
    "uploads",
];
/// Others that fill a phone's screen with those, like its pages (developer, 2026-12-30). Questions
/// and one-field dialogs still float.
const PAGES: [&str; 11] = [
    "preferences",
    "history",
    "cut-history",
    "template",
    "problem-report",
    "about",
    "manual",
    "font-licences",
    "troubleshooting",
    "ai-help",
    "design-help",
];
pub fn fills_phone(kind: &str) -> bool {
    TALL.contains(&kind) || PAGES.contains(&kind)
}

impl Desktop {
    /// Whether the open dialog is one that fills the phone's screen instead of floating.
    pub fn dialog_fills(&self) -> bool {
        self.phone && self.dialog.as_ref().is_some_and(|d| fills_phone(&d.kind))
    }
    /// Draws such a dialog between the phone's top bar and its tabs.
    pub fn dialog_page(&mut self, ui: &mut Ui) {
        let Some(mut d) = self.dialog.take() else {
            return;
        };
        let (open, done) = self.dialog_contents(ui, &mut d, true);
        if open && !done && self.dialog.is_none() {
            self.dialog = Some(d);
        }
    }
    /// The Materials or Mats list, where its editor and its deletion lead back to.
    pub fn open_presets(&mut self, material: bool) {
        let (kind, title) = if material {
            ("materials", "Materials")
        } else {
            ("mats", "Mats")
        };
        self.open_dialog(kind, title);
    }
    pub fn dialogs(&mut self, ctx: &Context) {
        if self.dialog_fills() {
            return;
        }
        let Some(mut d) = self.dialog.take() else {
            return;
        };
        let id = egui::Id::new(("dialog", d.kind.as_str()));
        let mut area = egui::Modal::default_area(id);
        if self.phone && matches!(d.kind.as_str(), "folder" | "save" | "dimension") {
            // Near the top, clear of the on-screen keyboard.
            area = area.anchor(egui::Align2::CENTER_TOP, egui::vec2(0., 16.));
        }
        let modal = egui::Modal::new(id)
            .area(area)
            .frame(egui::Frame::window(&ctx.style_of(ctx.theme())).inner_margin(20))
            .show(ctx, |ui| {
                ui.set_width(620_f32.min(ctx.content_rect().width() - 60.));
                if TALL.contains(&d.kind.as_str()) {
                    ui.set_height((ctx.content_rect().height() - 100.).clamp(200., 760.));
                }
                self.dialog_contents(ui, &mut d, false)
            });
        let (mut open, done) = modal.inner;
        // A dialog is centred by its last size: draw it again when that changes, for example as the
        // phone's keyboard comes and goes.
        let size = modal.response.rect.size();
        let seen = id.with("size");
        if ctx.data_mut(|d| d.get_temp::<egui::Vec2>(seen)) != Some(size) {
            ctx.data_mut(|d| d.insert_temp(seen, size));
            ctx.request_repaint();
        }
        if modal.should_close() {
            open = false;
        }
        if !open || (done && self.dialog.is_none()) {
            self.close_after_save = false;
        }
        if (!open || done) && d.kind == "folder" {
            self.settle();
        }
        if open && !done && self.dialog.is_none() {
            self.dialog = Some(d);
        }
    }
    /// A dialog's heading and body. Returns whether it stays open and whether it is finished.
    fn dialog_contents(&mut self, ui: &mut Ui, d: &mut Dialog, page: bool) -> (bool, bool) {
        let ctx = &ui.ctx().clone();
        let (mut open, mut done) = (true, false);
        ui.horizontal(|ui| {
            ui.heading(&d.title);
            if page {
                return;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let close = ui.add(egui::Button::new("×")).on_hover_text("Close dialog");
                self.record("Close dialog", &close);
                if close.clicked() {
                    open = false;
                }
            });
        });
        if self.remote.snapshot.busy_key.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(self.remote.snapshot.busy.as_deref().unwrap_or("Preparing…"));
                self.cancel_preparation_button(ui);
            });
        }
        if self.cut_busy() && !page {
            ui.horizontal(|ui| {
                ui.strong("Cutter active");
                if self.button(ui, "Stop now", true) {
                    self.send("cutter", json!({"id":self.cutter,"action":"stop"}));
                }
            });
        }
        ui.separator();
        if self.refused() {
            ui.colored_label(egui::Color32::RED, &self.remote.message);
        }
        let editor = matches!(d.kind.as_str(), "material-edit" | "mat-edit");
        let body_height = if editor {
            ui.available_height() - ui.spacing().interact_size.y - 18.
        } else if page {
            ui.available_height()
        } else {
            ctx.content_rect().height() - 150.
        };
        // Room for the whole body when it grows, for example by a refusal above it.
        let grows = !matches!(
            d.kind.as_str(),
            "materials" | "mats" | "material-edit" | "mat-edit" | "fonts" | "uploads"
        );
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt(d.kind.as_str())
            .max_height(body_height.max(80.))
            .min_scrolled_height(if grows { body_height.max(80.) } else { 64. });
        if editor && !d.shown {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        d.shown = true;
        scroll.show(ui,|ui|{
                    match d.kind.as_str(){
                        "materials"|"mats"=>self.library_dialog(ui,d),
                        "material-edit"|"mat-edit"=>{self.editor(ui,d);},
                        "dimension"=>{
                            ui.label("Linked proportions; the top-left corner stays fixed. You can include mm, cm, in or fractions.");
                            let mut value=text(&d.value["length"]).to_owned();
                            let enter=ui.input(|i|i.key_pressed(egui::Key::Enter));
                            let field=crate::line(ui,&mut value);let response=ui.add(field);self.record("Dimension",&response);crate::editable(ui,&response);
                            d.value["length"]=json!(value);
                            let parsed=crate::panels::parse_length(&value,d.value["inches"]==true).filter(|v|*v>0.);
                            let submit=(response.has_focus()||response.lost_focus())&&enter;
                            if (self.button(ui,"Apply dimension",parsed.is_some()&&!self.remote.pending&&self.remote.connected)||submit) && let Some(value)=parsed {
                                let key=text(&d.value["size_key"]);
                                self.send("command",json!({"id":"design.size","params":{key:number(&d.value["source_length"])*value/number(&d.value["original_mm"]),"fixed_corner":"nw"},"incarnation":d.value["incarnation"],"revision":d.value["revision"],"close_dialog":true}));
                            }
                            if parsed.is_none(){ui.label("Enter a positive length.");}
                            if self.button(ui,"Cancel",true){done=true;}
                        },
                        "folder"=>done=self.folder_dialog(ui,d),
                        "save"=>{string_field(ui,"Name",&mut d.value["name"]);string_field(ui,"Folder (optional, / separated)",&mut d.value["folder"]);ui.horizontal(|ui|{if self.button(ui,"Save project",!self.remote.pending){let folder:Vec<_>=text(&d.value["folder"]).split('/').filter(|s|!s.is_empty()).collect();self.send("save",json!({"as":{"name":d.value["name"],"folder":folder},"close_after":self.close_after_save}));}
if self.button(ui,"Cancel",true){done=true;}});},
                        "fonts"=>{
                            ui.label("Library fonts are shared by everyone. Saved projects keep their letter shapes even after a font is removed.");
                            ui.horizontal(|ui|{
                                if self.button(ui,"Upload font…",!self.remote.pending){self.send("font-upload",json!({}));}
                                if self.button(ui,"Refresh fonts",!self.remote.pending){self.send("fonts",json!({}));}
                            });
                            if self.remote.fonts["loading"]==true {ui.weak("Checking available fonts… Library downloads and removal remain available.");}
                            if let Some(error)=self.remote.fonts["catalog_error"].as_str(){ui.colored_label(egui::Color32::RED,error);}
                            let project=list(&self.remote.fonts["project_fonts"]);
                            if !project.is_empty(){ui.heading("This project's fonts");}
                            for font in project {
                                ui.label(format!("{} · {} — {}",text(&font["family"]),text(&font["style"]),if font["available"]==true{"Available"}else{"Not on this server"}));
                                if font["available"]==true {
                                    if self.named_button(ui,"Download",&format!("Download project font {} {}",text(&font["family"]),text(&font["style"])),!self.remote.pending){self.send("font-download",json!({"id":font["download_id"]}));}
                                }else if self.named_button(ui,"Upload…",&format!("Upload missing font {}",text(&font["family"])),!self.remote.pending){self.send("font-upload",json!({}));}
                            }
                            ui.separator();ui.heading("Installed in the library");
                            for font in list(&self.remote.fonts["installed"]) {
                                ui.push_id(text(&font["id"]),|ui|{ui.group(|ui|{
                                    ui.strong(text(&font["name"]));
                                    for face in list(&font["faces"]){ui.label(format!("{} · {}",text(&face["family"]),text(&face["style"])));}
                                    ui.horizontal_wrapped(|ui|{
                                        if self.named_button(ui,"Download",&format!("Download library font {}",text(&font["name"])),!self.remote.pending){self.send("font-download",json!({"id":format!("library-{}",text(&font["id"])),"name":font["name"]}));}
                                        if self.named_button(ui,"Replace…",&format!("Replace {}…",text(&font["name"])),!self.remote.pending){self.send("font-upload",json!({"replace":font["id"]}));}
                                        if self.named_button(ui,"Remove…",&format!("Remove {}",text(&font["name"])),!self.remote.pending){self.open_dialog("font-remove","Remove shared font");if let Some(dialog)=&mut self.dialog{dialog.value=font.clone();}}
                                    });
                                });});
                            }
                            ui.separator();ui.heading("Available fonts");
                            if d.value["query"].is_null(){d.value["query"]=self.remote.fonts["query"].clone();}
                            let before=d.value["query"].clone();string_field(ui,"Find font",&mut d.value["query"]);
                            if before!=d.value["query"]{self.send("font-search",json!({"query":d.value["query"]}));}
                            ui.weak(format!("{} matching fonts. Showing up to 100; type to narrow the list.",self.remote.fonts["matches"].as_u64().unwrap_or(0)));
                            for font in list(&self.remote.fonts["fonts"]) {
                                ui.horizontal_wrapped(|ui|{
                                    ui.label(format!("{} · {} ({})",text(&font["family"]),text(&font["style"]),text(&font["origin"])));
                                    if self.named_button(ui,"Download",&format!("Download {} {}",text(&font["family"]),text(&font["style"])),!self.remote.pending){self.send("font-download",json!({"id":font["id"]}));}
                                });
                            }
                        },
                        "font-remove"=>{
                            ui.label(format!("Remove {} for everyone? Saved letter shapes are kept; new imports needing this font may require a substitute.",text(&d.value["name"])));
                            if self.button(ui,"Remove font",!self.remote.pending){self.send("font-remove",json!({"id":d.value["id"]}));if self.phone{self.open_dialog("fonts","Fonts");}done=true;}
                            if self.button(ui,"Keep font",true){if self.phone{self.open_dialog("fonts","Fonts");}done=true;}
                        },
                        "problem-report"=>{
                            ui.label("Download a report for the selected cutter with the app and engine versions, platform, cutter state, your plan reference and latest 50 cut outcomes.");
                            ui.label("Art, source text, coordinates, raw commands and errors, private paths and access keys are excluded. Nothing is uploaded automatically.");
                            let cutters=list(&self.remote.state["cutters"]);
                            let mut target=if self.cutter.is_empty(){cutters.first().map(|c|text(&c["id"]).to_owned()).unwrap_or_default()}else{self.cutter.clone()};
                            egui::ComboBox::from_id_salt("report-cutter").selected_text(&target).show_ui(ui,|ui|{
                                for cutter in &cutters {let id=text(&cutter["id"]);ui.selectable_value(&mut target,id.to_owned(),id);}
                            });
                            if self.button(ui,"Download problem report",self.remote.connected && !self.remote.pending && !target.is_empty()){self.send("download-cut-report",json!({"cutter":target}));}
                        },
                        "cut-history"=>{
                            ui.label("Your latest 50 recorded executions on this cutter. Pending is not proof that a cut completed. Reports contain outcomes, not artwork.");
                            if !self.remote.history_error.is_empty(){ui.label(&self.remote.history_error);}
                            let records=crate::list(&self.remote.cut_history["executions"]);
                            if records.is_empty(){ui.label("No recorded cuts are available for this account and cutter.");}
                            if self.button(ui,"Download cut report",self.remote.connected && !self.remote.pending && !self.cutter.is_empty()){self.send("download-cut-report",json!({}));}
                            for record in records {
                                ui.separator();
                                ui.strong(format!("{} — {}", if record["kind"]=="test"{"Test cut"}else{"Design cut"},text(&record["status"])));
                                ui.label(text(&record["when"]));
                                ui.label(text(&record["execution"]));
                                if !text(&record["reason"]).is_empty(){ui.label(text(&record["reason"]));}
                            }
                        },
                        "trace"=>{
                            ui.label("Adjust the trace, then apply it to preview the resulting cut lines. Undo restores the previous trace.");
                            let mut colours=text(&d.value["colours"]).to_owned();
                            ui.horizontal(|ui|{ui.radio_value(&mut colours,"one".into(),"One colour");ui.radio_value(&mut colours,"several".into(),"Several colours");});
                            d.value["colours"]=json!(colours);
                            numeric_field(ui,"Detail",&mut d.value["detail"],0.,100.,true);
                            numeric_field(ui,"Smoothness",&mut d.value["smoothness"],0.,100.,true);
                            if colours=="one"{numeric_field(ui,"Darkness threshold",&mut d.value["threshold"],0.,255.,true);}
                            let mut white=d.value["ignore_white"]==true;if ui.checkbox(&mut white,"Ignore white").changed(){d.value["ignore_white"]=json!(white);}
                            if self.button(ui,"Apply trace and preview",!self.remote.pending){self.command("prepare.decide",json!({"decision":d.value}));}
                        },
                        "material-save"=>{string_field(ui,"Material name",&mut d.value["name"]);if self.button(ui,"Save material",!self.remote.pending){self.command("materials.save_current",json!({"name":d.value["name"]}));}},
                        "template"=>{done=self.template_dialog(ui,d);},
                        "close"=>{ui.label("Close this design? Unsaved work is kept as a session draft when replaced; save a library copy to keep it permanently.");ui.horizontal(|ui|{if self.button(ui,"Save first",true){self.close_after_save=true;self.save(false);done=true;}
if self.button(ui,"Close design",!self.remote.pending){self.command("design.close",json!({}));done=true;}
if self.button(ui,"Cancel",true){done=true;}});},
                        "save-conflict"=>{
                            ui.label("This project has a newer library revision. Your current work is still here.");
                            if self.button(ui,"Reload saved project",!self.remote.pending) && let Some(saved)=self.remote.snapshot.design.as_ref().and_then(|d|d.saved.as_ref()){
                                self.send("open",json!({"project":{"job":saved.job},"replace_unsaved":true}));
                            }
                            if self.button(ui,"Save As a new project",!self.remote.pending){self.save(true);}
                        },
                        "delete"=>{
                            ui.label(format!("Delete {} from the library? Open designs keep their current settings.",text(&d.value["name"])));
                            if self.button(ui,"Delete preset",!self.remote.pending){self.command(if d.value["material"]==true{"materials.delete"}else{"mats.delete"},json!({"name":d.value["name"]}));if self.phone{self.open_presets(d.value["material"]==true);}done=true;}
                            if self.button(ui,"Cancel deletion",true){self.open_presets(d.value["material"]==true);}
                        },
                        "history"=>{for kind in ["undo","redo"]{ui.heading(kind);for step in list(&self.remote.snapshot.ui.history[kind]).iter().rev(){ui.label(format!("{} — {}",text(&step["label"]),text(&step["origin"])));}}},
                        "preferences"=>{
                            ui.heading("Interface");let appearance=ui.add_enabled(!self.remote.pending && self.remote.connected,egui::Checkbox::new(&mut self.dark,"Dark appearance"));self.record("Dark appearance",&appearance);if appearance.changed(){self.command("settings.appearance",json!({"dark":self.dark}));}
                            self.value_field(ui,"Text size (10–24 points)",self.remote.snapshot.ui.font_size as f64,"settings.font_size","points",None);
                            for units in ["millimetres","inches"]{if ui.radio(self.remote.snapshot.ui.units==units,units).clicked(){self.command("settings.units",json!({"units":units}));}}
                            if self.button(ui,"Restore default text size",true){self.command("settings.font_size",json!({"points":14}));}
                        },
                        "uploads"=>{
                            let field=crate::line(ui,&mut d.search).hint_text("Search");let search=ui.add(field);self.record("Search uploads",&search);crate::editable(ui,&search);
                            for item in list(&self.remote.uploads["designs"]) {let name=text(&item["name"]);if !name.to_lowercase().contains(&d.search.to_lowercase()){continue;}
                                if self.button(ui,name,!self.remote.pending){self.send("open",json!({"design":item["id"]}));}
                            }
                        },
                        "about"=>{ui.heading("CutCraft");ui.label(format!("Version {}",env!("CARGO_PKG_VERSION")));ui.label("Prepare, arrange and cut your designs. Your files stay on your CutCraft server.");if self.button(ui,"Font licences",true){self.open_dialog("font-licences","Bundled font licences");}
ui.label("Licensed under MIT OR Apache-2.0.");ui.hyperlink_to("Project on GitHub","https://github.com/mkrzywonski/cutcraft-web");
if self.button(ui,"User manual",true){self.open_dialog("manual","User manual");}},
                        "manual"=>help(ui,include_str!("../../../docs/help/manual.md")),
                        "font-licences"=>help(ui,include_str!("../../../docs/help/font-licences.md")),
                        "troubleshooting"=>help(ui,include_str!("../../../docs/help/troubleshooting.md")),
                        "ai-help"=>help(ui,include_str!("../../../docs/help/mcp.md")),
                        "design-help"=>help(ui,include_str!("../../../docs/help/design-guide.md")),
                        _=>{}
                    }
                });
        if editor {
            self.editor_actions(ui, d);
        }

        (open, done)
    }
    fn library_dialog(&mut self, ui: &mut Ui, d: &mut Dialog) {
        let material = d.kind == "materials";
        let default_name =
            text(&self.remote.snapshot.ui.defaults[if material { "material" } else { "mat" }])
                .to_owned();
        let mut entries = if material {
            self.remote.snapshot.ui.materials.clone()
        } else {
            self.remote.snapshot.ui.mats.clone()
        };
        entries.sort_by_key(|v| {
            (
                text(&v["name"]) != default_name,
                text(&v["name"]).to_lowercase(),
            )
        });
        if d.selected
            .as_ref()
            .is_some_and(|selected| !entries.iter().any(|v| text(&v["name"]) == selected))
        {
            d.selected = None;
        }
        let field = crate::line(ui, &mut d.search).hint_text("Search by name");
        let r = ui.add(field);
        crate::editable(ui, &r);
        let phone = self.phone;
        ui.horizontal_wrapped(|ui| {
            if self.button(ui, "New…", true) {
                let mut value = entries.first().cloned().unwrap_or(json!({}));
                value["name"] = json!("");
                self.edit_dialog(material, value, None);
            }
            // On a phone a tap opens the preset, and its editor has the rest.
            if phone {
                return;
            }
            if self.button(ui, "Edit…", d.selected.is_some())
                && let Some(value) = entries
                    .iter()
                    .find(|v| Some(text(&v["name"]).to_string()) == d.selected)
            {
                self.edit_dialog(material, value.clone(), d.selected.clone());
            }
            if self.button(ui, "Duplicate", d.selected.is_some())
                && let Some(value) = entries
                    .iter()
                    .find(|v| Some(text(&v["name"]).to_string()) == d.selected)
            {
                self.duplicate(material, value.clone());
            }
            if self.button(ui, "Delete", d.selected.is_some() && !self.remote.pending) {
                self.ask_delete(material, d.selected.as_deref());
            }
            if self.button(ui, "Use as default", d.selected.is_some()) {
                self.command(
                    "settings.new_design",
                    if material {
                        json!({"material":d.selected})
                    } else {
                        json!({"mat":d.selected})
                    },
                );
            }
        });
        ui.separator();
        let mut shown = 0;
        for value in entries {
            let name = text(&value["name"]);
            if !name.to_lowercase().contains(&d.search.to_lowercase()) {
                continue;
            }
            shown += 1;
            let card = egui::Frame::group(ui.style())
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if phone {
                        ui.strong(name);
                    }
                    let r = (!phone).then(|| {
                        ui.selectable_label(
                            d.selected.as_deref() == Some(name),
                            egui::RichText::new(name).strong(),
                        )
                    });
                    if let Some(r) = &r {
                        self.record(&format!("Preset {name}"), r);
                    }
                    if name == default_name {
                        let tag = ui.weak("Default");
                        self.record(&format!("Default preset {name}"), &tag);
                    }
                    if r.as_ref().is_some_and(|r| r.clicked()) {
                        d.selected = Some(name.into());
                    }
                    if r.as_ref().is_some_and(|r| r.double_clicked()) {
                        self.edit_dialog(material, value.clone(), Some(name.into()));
                    }
                    if material {
                        ui.weak(format!(
                            "Blade {} · Force {} · Speed {} · {} pass(es)",
                            value["blade"], value["force"], value["speed"], value["passes"]
                        ));
                    } else {
                        let inches = self.remote.snapshot.ui.units == "inches";
                        let factor = if inches { 25.4 } else { 1. };
                        ui.weak(format!(
                            "W {:.2} × H {:.2} {}{}",
                            number(&value["outer_mm"][0]) / factor,
                            number(&value["outer_mm"][1]) / factor,
                            if inches { "in" } else { "mm" },
                            if value["approximate"] == true {
                                " · Approximate"
                            } else {
                                ""
                            }
                        ));
                    }
                })
                .response;
            if phone {
                let tap = ui
                    .interact(
                        card.rect,
                        ui.id().with(("preset", name)),
                        egui::Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                tap.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
                ui.painter().text(
                    card.rect.right_center() - egui::vec2(14., 0.),
                    egui::Align2::RIGHT_CENTER,
                    "›",
                    egui::TextStyle::Heading.resolve(ui.style()),
                    ui.visuals().weak_text_color(),
                );
                self.record(&format!("Preset {name}"), &tap);
                if tap.clicked() {
                    self.edit_dialog(material, value.clone(), Some(name.into()));
                }
            }
            ui.add_space(6.);
        }
        if shown == 0 {
            ui.label("No matching presets.");
        }
    }
    /// A new preset from this one, under a name not in use.
    fn duplicate(&mut self, material: bool, mut value: Value) {
        let ui = &self.remote.snapshot.ui;
        let entries = if material { &ui.materials } else { &ui.mats };
        let base = format!("{} copy", text(&value["name"]));
        let mut name = base.clone();
        let mut suffix = 2;
        while entries
            .iter()
            .any(|entry| text(&entry["name"]).eq_ignore_ascii_case(&name))
        {
            name = format!("{base} {suffix}");
            suffix += 1;
        }
        value["name"] = json!(name);
        self.edit_dialog(material, value, None);
    }
    fn ask_delete(&mut self, material: bool, name: Option<&str>) {
        self.dialog = Some(Dialog {
            kind: "delete".into(),
            title: "Delete preset?".into(),
            value: json!({"name":name,"material":material}),
            ..Default::default()
        });
    }
    fn edit_dialog(&mut self, material: bool, value: Value, original: Option<String>) {
        let default_preset = original.as_deref().is_some_and(|name| {
            name == text(
                &self.remote.snapshot.ui.defaults[if material { "material" } else { "mat" }],
            )
        });
        self.dialog = Some(Dialog {
            kind: if material {
                "material-edit"
            } else {
                "mat-edit"
            }
            .into(),
            title: format!(
                "{} {}",
                if original.is_some() { "Edit" } else { "New" },
                if material { "material" } else { "mat" }
            ),
            value,
            original,
            default_preset,
            ..Default::default()
        });
    }
    fn editor_control(&mut self, label: &str, response: &egui::Response) {
        self.record(label, response);
        if response.gained_focus() {
            response.scroll_to_me(None);
        }
    }
    fn editor(&mut self, ui: &mut Ui, d: &mut Dialog) {
        let material = d.kind == "material-edit";
        let label = ui.label("Name");
        let mut name = text(&d.value["name"]).to_owned();
        let field = crate::line(ui, &mut name);
        let response = ui.add(field).labelled_by(label.id);
        self.editor_control("Preset name", &response);
        crate::editable(ui, &response);
        if response.changed() {
            d.value["name"] = json!(name);
        }
        let inches = self.remote.snapshot.ui.units == "inches";
        if material {
            ui.strong("Cut settings");
            for (key, label, max) in [
                ("blade", "Blade dial (set by hand)", 10),
                ("force", "Force", 33),
                ("speed", "Speed", 10),
            ] {
                let mut value = d.value[key].as_i64().unwrap_or(1);
                let response = crate::slider(ui, &mut value, 1..=max, label);
                self.editor_control(label, &response);
                if response.changed() {
                    d.value[key] = json!(value);
                }
            }
            ui.horizontal_wrapped(|ui| {
                ui.label("Cut");
                let mut passes = d.value["passes"].as_i64().unwrap_or(1);
                for (n, label) in [(1, "Once"), (2, "Twice"), (3, "Three times")] {
                    let response = ui.radio_value(&mut passes, n, label);
                    self.editor_control(label, &response);
                    if response.changed() {
                        d.value["passes"] = json!(passes);
                    }
                }
            });
            for (key, label) in [
                ("mirror", "Mirror by default (iron-on, shiny side down)"),
                ("roll", "Can be cut from a roll"),
            ] {
                let mut v = d.value[key] == true;
                let response = ui.checkbox(&mut v, label);
                self.editor_control(label, &response);
                if response.changed() {
                    d.value[key] = json!(v);
                }
            }
            let caption = ui.label("Loading notes");
            let mut notes = text(&d.value["notes"]).to_owned();
            let response = ui
                .add(
                    egui::TextEdit::multiline(&mut notes)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .hint_text("For example, load shiny carrier side down"),
                )
                .labelled_by(caption.id);
            self.editor_control("Loading notes", &response);
            crate::editable(ui, &response);
            if response.changed() {
                d.value["notes"] = json!(notes);
            }
            let advanced = egui::CollapsingHeader::new("Advanced").show(ui, |ui| {
                let mut method = text(&d.value["offset_method"]).to_owned();
                let response = egui::ComboBox::from_label("Blade compensation")
                    .selected_text(&method)
                    .show_ui(ui, |ui| {
                        for m in ["off", "software", "machine"] {
                            ui.selectable_value(&mut method, m.into(), m);
                        }
                    })
                    .response;
                self.editor_control("Blade compensation", &response);
                d.value["offset_method"] = json!(method);
                let response = numeric_field(
                    ui,
                    "Blade offset (mm)",
                    &mut d.value["offset_mm"],
                    0.,
                    1.,
                    false,
                );
                self.editor_control("Blade offset (mm)", &response);
                let response = numeric_field(
                    ui,
                    "Overcut (mm)",
                    &mut d.value["overcut_mm"],
                    0.,
                    2.,
                    false,
                );
                self.editor_control("Overcut (mm)", &response);
            });
            self.editor_control("Advanced", &advanced.header_response);
        } else {
            crate::mat::editor_diagram(ui, &d.value);
            let outer = [
                number(&d.value["outer_mm"][0]),
                number(&d.value["outer_mm"][1]),
            ];
            let sticky = &d.value["sticky_mm"];
            let mut margins = [
                sticky[0].clone(),
                sticky[1].clone(),
                json!(outer[0] - number(&sticky[2])),
                json!(outer[1] - number(&sticky[3])),
            ];
            let previous_corner = json!([sticky[0], sticky[1]]);
            for (i, label) in ["Mat width", "Mat height"].into_iter().enumerate() {
                self.editor_control(
                    label,
                    &draft_length(ui, label, &mut d.value["outer_mm"][i], 0., 2000., inches),
                );
            }
            ui.strong("Margins outside the sticky grid");
            for (margin, label) in margins.iter_mut().zip(["Left", "Top", "Right", "Bottom"]) {
                self.editor_control(
                    &format!("{label} margin"),
                    &draft_length(ui, label, margin, 0., 2000., inches),
                );
            }
            let corner = json!([margins[0], margins[1]]);
            for origin in ["grid_origin_mm", "cut_origin_mm"] {
                if d.value[origin] == previous_corner {
                    d.value[origin] = corner.clone();
                }
            }
            d.value["sticky_mm"] = json!([
                margins[0],
                margins[1],
                number(&d.value["outer_mm"][0]) - number(&margins[2]),
                number(&d.value["outer_mm"][1]) - number(&margins[3])
            ]);
            ui.strong("Rulers");
            for (i, edge) in ["Top", "Right", "Bottom", "Left"].into_iter().enumerate() {
                let mut unit = text(&d.value["rulers"][i]).to_owned();
                let response = egui::ComboBox::from_label(format!("{edge} ruler"))
                    .selected_text(&unit)
                    .show_ui(ui, |ui| {
                        for u in ["inches", "centimetres", "none"] {
                            ui.selectable_value(&mut unit, u.into(), u);
                        }
                    })
                    .response;
                self.editor_control(&format!("{edge} ruler"), &response);
                d.value["rulers"][i] = json!(unit);
            }
            let origins = ui.collapsing("Ruler and cutter origins", |ui| {
                for (key, label) in [
                    ("grid_origin_mm", "Ruler zero"),
                    ("cut_origin_mm", "Cutter start"),
                ] {
                    for (axis, edge) in ["left", "top"].into_iter().enumerate() {
                        let response = draft_length(
                            ui,
                            &format!("{label} from {edge}"),
                            &mut d.value[key][axis],
                            0.,
                            2000.,
                            inches,
                        );
                        self.editor_control(&format!("{label} from {edge}"), &response);
                    }
                }
            });
            self.editor_control("Ruler and cutter origins", &origins.header_response);
            let mut class = text(&d.value["class"]).to_owned();
            let response = egui::ComboBox::from_label("Loads as")
                .selected_text(if class == "mat12x24" {
                    "12 × 24 in"
                } else {
                    "12 × 12 in"
                })
                .show_ui(ui, |ui| {
                    for (id, label) in [("mat12x12", "12 × 12 in"), ("mat12x24", "12 × 24 in")] {
                        ui.selectable_value(&mut class, id.into(), label);
                    }
                })
                .response;
            self.editor_control("Loads as", &response);
            d.value["class"] = json!(class);
            let mut approximate = d.value["approximate"] == true;
            let response = ui.checkbox(&mut approximate, "Approximate measurements");
            self.editor_control("Approximate measurements", &response);
            if response.changed() {
                d.value["approximate"] = json!(approximate);
            }
        }
        let default = ui.checkbox(&mut d.default_preset, "Default for new designs");
        self.editor_control("Default for new designs", &default);
        if self.phone && d.original.is_some() {
            ui.separator();
            ui.horizontal(|ui| {
                if self.button(ui, "Duplicate", true) {
                    self.duplicate(material, d.value.clone());
                }
                if self.button(ui, "Delete…", !self.remote.pending) {
                    self.ask_delete(material, d.original.as_deref());
                }
            });
        }
    }

    fn editor_actions(&mut self, ui: &mut Ui, d: &Dialog) {
        let material = d.kind == "material-edit";
        ui.separator();
        ui.horizontal(|ui| {
            if self.named_button(
                ui,
                if material {
                    "Save material"
                } else {
                    "Save mat"
                },
                "Save changes",
                !self.remote.pending,
            ) {
                let params = if material {
                    json!({"material":d.value,"rename_from":d.original,"default":d.default_preset})
                } else {
                    json!({"mat":d.value,"rename_from":d.original,"default":d.default_preset})
                };
                self.command(
                    if material {
                        "materials.save"
                    } else {
                        "mats.save"
                    },
                    params,
                );
            }
            if self.named_button(ui, "Cancel", "Cancel edit", true) {
                self.open_presets(material);
            }
        });
    }
    /// Print-and-cut template: choose or type the sheet size, then download a page with the
    /// registration marks (`registration.template`). Returns true when the dialog is finished.
    fn template_dialog(&mut self, ui: &mut Ui, d: &mut Dialog) -> bool {
        use cutcraft_web_protocol::PRINT_PAGE_SIZES;
        let inches = self.remote.snapshot.ui.units == "inches";
        let show = |mm: f64| {
            if inches {
                format!("{:.2}", mm / 25.4)
            } else {
                format!("{mm:.1}")
            }
        };
        ui.label("A blank page with registration marks for your Cameo. Place your artwork on it in your design program, print it at 100 % (Actual size), then open the design here and cut the printed sheet.");
        ui.add_space(6.);
        let custom = PRINT_PAGE_SIZES.len();
        let mut choice = d.value["choice"]
            .as_u64()
            .map_or(0, |c| c as usize)
            .min(custom);
        let before = choice;
        let r = egui::ComboBox::from_label("Sheet size")
            .selected_text(
                PRINT_PAGE_SIZES
                    .get(choice)
                    .map_or("Custom size", |(label, _)| label),
            )
            .show_ui(ui, |ui| {
                for (i, (label, _)) in PRINT_PAGE_SIZES.iter().enumerate() {
                    ui.selectable_value(&mut choice, i, *label);
                }
                ui.selectable_value(&mut choice, custom, "Custom size");
            });
        self.record("Sheet size", &r.response);
        if choice != before || d.value["width"].is_null() {
            if let Some((_, [w, h])) = PRINT_PAGE_SIZES.get(choice) {
                d.value["width"] = json!(show(*w));
                d.value["height"] = json!(show(*h));
            }
            d.value["choice"] = json!(choice);
        }
        let mut size = [None, None];
        for (i, (key, label)) in [("width", "Width"), ("height", "Height")]
            .into_iter()
            .enumerate()
        {
            ui.horizontal(|ui| {
                ui.label(label);
                let mut value = text(&d.value[key]).to_owned();
                let r = ui.add_enabled(
                    choice == custom,
                    egui::TextEdit::singleline(&mut value).desired_width(90.),
                );
                crate::editable(ui, &r);
                self.record(&format!("Sheet {key}"), &r);
                ui.label(if inches { "in" } else { "mm" });
                d.value[key] = json!(value);
                size[i] = crate::panels::parse_length(&value, inches).filter(|v| *v > 0.);
            });
        }
        ui.weak("The sheet's top edge goes into the cutter first. Width is across the cutter, up to 12 in.");
        let mut done = false;
        ui.horizontal(|ui| {
            if self.button(
                ui,
                "Download template",
                size.iter().all(Option::is_some) && !self.remote.pending,
            ) && let [Some(w), Some(h)] = size
            {
                self.send(
                    "registration-template",
                    json!({"width_mm": w, "height_mm": h}),
                );
            }
            if self.button(ui, "Close", true) {
                done = true;
            }
        });
        if size.iter().any(Option::is_none) {
            ui.label("Enter the sheet's width and height.");
        }
        done
    }
}
fn string_field(ui: &mut Ui, label: &str, v: &mut Value) {
    let caption = ui.label(label);
    let mut s = text(v).to_owned();
    let field = crate::line(ui, &mut s);
    let r = ui.add(field).labelled_by(caption.id);
    crate::editable(ui, &r);
    if r.changed() {
        *v = json!(s);
    }
}
fn numeric_field(
    ui: &mut Ui,
    label: &str,
    v: &mut Value,
    min: f64,
    max: f64,
    integer: bool,
) -> egui::Response {
    ui.horizontal(|ui| {
        let caption = ui.label(label);
        let mut n = number(v);
        let response = ui
            .add(
                egui::DragValue::new(&mut n)
                    .range(min..=max)
                    .speed(if integer { 1. } else { 0.1 }),
            )
            .labelled_by(caption.id);
        crate::editable(ui, &response);
        if response.changed() {
            *v = if integer { json!(n as u64) } else { json!(n) };
        }
        response
    })
    .inner
}
fn help(ui: &mut Ui, source: &str) {
    for line in source.lines() {
        if line.starts_with('#') {
            ui.heading(line.trim_start_matches('#').trim());
        } else if !line.is_empty() {
            let mut rest = line;
            ui.horizontal_wrapped(|ui| {
                while let Some(start) = rest.find('[') {
                    let Some(mid) = rest[start..].find("](").map(|n| n + start) else {
                        break;
                    };
                    let Some(end) = rest[mid + 2..].find(')').map(|n| n + mid + 2) else {
                        break;
                    };
                    ui.label(&rest[..start]);
                    ui.hyperlink_to(&rest[start + 1..mid], &rest[mid + 2..end]);
                    rest = &rest[end + 1..];
                }
                ui.label(rest);
            });
        } else {
            ui.add_space(6.);
        }
    }
}

fn draft_length(
    ui: &mut Ui,
    label: &str,
    value: &mut Value,
    min: f64,
    max: f64,
    inches: bool,
) -> egui::Response {
    let factor = if inches { 25.4 } else { 1. };
    let mut n = number(value) / factor;
    ui.horizontal(|ui| {
        let caption = ui.label(label);
        let response = ui
            .add(
                egui::DragValue::new(&mut n)
                    .range(min / factor..=max / factor)
                    .speed(0.1 / factor)
                    .suffix(if inches { " in" } else { " mm" })
                    .custom_parser(move |s| {
                        crate::panels::parse_length(s, inches).map(|mm| mm / factor)
                    }),
            )
            .labelled_by(caption.id);
        crate::editable(ui, &response);
        if response.changed() {
            *value = json!(n * factor);
        }
        response
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The page opens the phone's keyboard for a tap inside these rectangles, so they must be
    /// exactly the fields a finger can reach.
    #[test]
    fn only_reachable_fields_open_the_keyboard() {
        let ctx = Context::default();
        let (mut search, mut name, mut force) = (String::new(), String::new(), 10_i64);
        let mut run = |dialog: bool| {
            for _ in 0..3 {
                crate::take_editables(&ctx);
                let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let r = ui.text_edit_singleline(&mut search);
                    crate::editable(ui, &r);
                    if dialog {
                        egui::Modal::new("editor".into()).show(ui.ctx(), |ui| {
                            let r = ui.text_edit_singleline(&mut name);
                            crate::editable(ui, &r);
                            crate::slider(ui, &mut force, 1..=33, "Force");
                            egui::ScrollArea::vertical().max_height(50.).show(ui, |ui| {
                                ui.add_space(300.);
                                let r = ui.text_edit_singleline(&mut name);
                                crate::editable(ui, &r);
                            });
                        });
                    }
                });
                out.textures_delta.clear();
            }
            crate::take_editables(&ctx).len()
        };
        assert_eq!(run(false), 1);
        // The dialog's name and the slider's number: not the page behind or the field scrolled away.
        assert_eq!(run(true), 2);
    }
    #[test]
    fn reopened_editor_accepts_name_focus_after_library_selection() {
        let mut desktop = Desktop::default();
        let ctx = Context::default();
        let frame = |desktop: &mut Desktop, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280., 900.),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| desktop.frame(ui));
            out.textures_delta.clear();
        };
        for _ in 0..2 {
            desktop.open_dialog("materials", "Materials");
            for _ in 0..3 {
                frame(&mut desktop, vec![]);
            }
            desktop.edit_dialog(true, json!({"name":"Material"}), Some("Material".into()));
            for _ in 0..3 {
                frame(&mut desktop, vec![]);
            }
            let rect = desktop.controls["Preset name"];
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
            assert!(
                ctx.text_edit_focused(),
                "clicking the reopened name must focus it"
            );
            frame(
                &mut desktop,
                vec![egui::Event::Key {
                    key: egui::Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
            desktop.dialog = None;
            frame(&mut desktop, vec![]);
        }
    }

    #[test]
    fn editing_default_preserves_its_flag_but_new_and_duplicate_start_unchecked() {
        let mut desktop = Desktop::default();
        desktop.remote.snapshot.ui.defaults = json!({"material":"Vinyl","mat":"My mat"});
        for (material, name) in [(true, "Vinyl"), (false, "My mat")] {
            desktop.edit_dialog(material, json!({"name":name}), Some(name.into()));
            assert!(desktop.dialog.as_ref().unwrap().default_preset);
            desktop.edit_dialog(material, json!({"name":format!("{name} copy")}), None);
            assert!(!desktop.dialog.as_ref().unwrap().default_preset);
            desktop.edit_dialog(material, json!({"name":"Other"}), Some("Other".into()));
            assert!(!desktop.dialog.as_ref().unwrap().default_preset);
        }
    }
}
