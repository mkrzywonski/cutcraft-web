//! The phone's menu: a full-screen view of collapsible cards named for what someone wants to do.
//! It runs the same actions as the desktop's menus. Undo, Redo, Cut, Test Cut, Stop and the views
//! are not repeated here, because the phone's top bar and tabs already hold them. Nor is zoom:
//! a pinch zooms and a double tap fits, and Controls sizes the design on the mat.
use crate::{Desktop, chrome, pages::Page};
use egui::{Color32, RichText, Stroke, Ui, vec2};
use serde_json::json;

/// Thumb-sized rows: Android recommends at least 48 points.
const ROW: f32 = 48.;
/// From this width the cards sit in two columns (a phone held sideways).
const TWO_COLUMNS: f32 = 600.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    Open,
    Design,
    Download,
    Supplies,
    View,
    Help,
    Settings,
}

impl Card {
    const ALL: [Self; 7] = [
        Self::Open,
        Self::Design,
        Self::Download,
        Self::Supplies,
        Self::View,
        Self::Help,
        Self::Settings,
    ];
    fn title(self) -> &'static str {
        match self {
            Self::Open => "Open a design",
            Self::Design => "This design",
            Self::Download => "Download to this device",
            Self::Supplies => "Cutters and supplies",
            Self::View => "View and units",
            Self::Help => "Help",
            Self::Settings => "Settings",
        }
    }
}

/// Which card is open: one at most (developer, 2026-12-30). It stays as it was left until a design
/// is opened or closed, when the most useful card opens again.
#[derive(Clone, Debug, Default)]
pub struct Cards {
    with_design: Option<bool>,
    open: Option<Card>,
    /// The card just opened, to be brought into view once the one it replaced has closed.
    reveal: Option<Card>,
}

impl Cards {
    fn sync(&mut self, design: bool) {
        if self.with_design != Some(design) {
            self.with_design = Some(design);
            self.open = Some(if design { Card::Design } else { Card::Open });
        }
    }
}

impl Desktop {
    pub fn phone_menu_view(&mut self, ui: &mut Ui) {
        let design = self.has_design();
        self.phone_cards.sync(design);
        egui::ScrollArea::vertical()
            .id_salt("phone-menu")
            .auto_shrink(false)
            .show(ui, |ui| {
                if !design {
                    ui.label(RichText::new("Open a design to use the dimmed items.").weak());
                }
                if ui.available_width() >= TWO_COLUMNS {
                    ui.columns(2, |columns| {
                        for (i, card) in Card::ALL.into_iter().enumerate() {
                            self.phone_card(&mut columns[usize::from(i >= 3)], card);
                        }
                    });
                } else {
                    for card in Card::ALL {
                        self.phone_card(ui, card);
                    }
                }
            });
    }

    fn phone_card(&mut self, ui: &mut Ui, card: Card) {
        let mut title = card.title().to_owned();
        if card == Card::Design
            && let Some(design) = &self.remote.snapshot.design
        {
            title = format!(
                "{title} · {}{}",
                design.name,
                if design.unsaved { " •" } else { "" }
            );
        }
        let open = self.phone_cards.open == Some(card);
        let header = chrome::card(ui, &title, ROW, open, |ui| {
            ui.spacing_mut().interact_size.y = ROW;
            ui.spacing_mut().item_spacing.y = 2.;
            ui.spacing_mut().button_padding.x = 8.;
            ui.spacing_mut().icon_width = 22.;
            ui.spacing_mut().icon_width_inner = 14.;
            // Rows read as a list; the card is already the frame around them.
            let idle = &mut ui.visuals_mut().widgets.inactive;
            idle.weak_bg_fill = Color32::TRANSPARENT;
            idle.bg_stroke = Stroke::NONE;
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                self.phone_card_rows(ui, card);
            });
        });
        self.record(&format!("Menu card {}", card.title()), &header);
        if self.phone_cards.reveal == Some(card) {
            self.phone_cards.reveal = None;
            let mut shown = header.rect;
            shown.max.y = ui.min_rect().bottom();
            // A card taller than the view shows its top.
            let align = (shown.height() > ui.clip_rect().height()).then_some(egui::Align::TOP);
            ui.scroll_to_rect_animation(shown, align, egui::style::ScrollAnimation::none());
        }
        if header.clicked() {
            self.phone_cards.open = (!open).then_some(card);
            self.phone_cards.reveal = self.phone_cards.open;
        }
    }

    /// A row that leaves the menu for what it opened or did.
    fn phone_row(&mut self, ui: &mut Ui, label: &str, enabled: bool) -> bool {
        let clicked = self.menu_item(ui, label, enabled);
        if clicked {
            self.phone_menu = false;
        }
        clicked
    }

    fn phone_dialog_row(&mut self, ui: &mut Ui, label: &str, kind: &str, title: &str) {
        if self.phone_row(ui, label, true) {
            self.open_dialog(kind, title);
        }
    }

    fn phone_card_rows(&mut self, ui: &mut Ui, card: Card) {
        let design = self.has_design();
        match card {
            Card::Open => {
                if self.phone_row(ui, "Library…", true) {
                    self.open_page(Page::Library);
                }
                if self.phone_row(ui, "Recent designs…", true) {
                    self.send("uploads", json!({}));
                    self.open_dialog("uploads", "Recent designs");
                }
                if self.phone_row(ui, "Open file…", true) {
                    self.send("upload", json!({}));
                }
                self.phone_dialog_row(
                    ui,
                    "Print-and-cut template…",
                    "template",
                    "Print-and-cut template",
                );
            }
            Card::Design => {
                if self.phone_row(ui, "Save to Library", design) {
                    self.save(false);
                }
                if self.phone_row(ui, "Save to Library As…", design) {
                    self.save(true);
                }
                if self.phone_row(ui, "Replace artwork from file…", design) {
                    self.send("upload", json!({"update":true}));
                }
                self.phone_dialog_row(ui, "History…", "history", "History");
                if self.phone_row(ui, "Close design", design) {
                    self.open_dialog("close", "Close design");
                }
            }
            Card::Download => {
                for (kind, label) in crate::toolbar::DOWNLOADS {
                    if self.phone_row(ui, label, design) {
                        self.send("download", json!({"kind":kind}));
                    }
                }
            }
            Card::Supplies => {
                if self.phone_row(ui, "Cutters and queue…", true) {
                    self.open_page(Page::Cutters);
                }
                self.phone_dialog_row(ui, "Materials…", "materials", "Materials…");
                self.phone_dialog_row(ui, "Mats…", "mats", "Mats…");
                if self.phone_row(ui, "Fonts…", true) {
                    self.open_dialog("fonts", "Fonts…");
                    self.send("fonts", json!({}));
                }
            }
            Card::View => self.phone_view_rows(ui),
            Card::Help => {
                for (kind, label) in crate::toolbar::HELP {
                    self.phone_dialog_row(ui, label, kind, label);
                }
                self.phone_dialog_row(ui, "Manual", "manual", "User manual");
            }
            Card::Settings => {
                // The page holds the AI connection; Preferences holds the font size and theme.
                if self.phone_row(ui, "Settings", true) {
                    self.open_page(Page::Settings);
                }
                self.phone_dialog_row(ui, "Preferences…", "preferences", "Preferences…");
            }
        }
    }

    /// These rows keep the menu open, so several can be changed in one visit.
    fn phone_view_rows(&mut self, ui: &mut Ui) {
        let moves = ui.checkbox(&mut self.tool_motion, "Show moves between cuts");
        self.record("Show moves between cuts", &moves);
        let spot = ui.checkbox(&mut self.show_test, "Show test-cut spot");
        self.record("Show test-cut spot", &spot);
        ui.horizontal(|ui| {
            // Two choices side by side, both outlined so the other one reads as a button.
            let outline = ui.visuals().widgets.noninteractive.fg_stroke.color;
            ui.visuals_mut().widgets.inactive.bg_stroke =
                Stroke::new(1., outline.gamma_multiply(0.4));
            let gap = ui.spacing().item_spacing.x;
            let width = (ui.available_width() - gap) / 2.;
            for (units, label) in [("inches", "Inches"), ("millimetres", "Millimetres")] {
                let choice = ui.add(
                    egui::Button::new(label)
                        .selected(self.remote.snapshot.ui.units == units)
                        .min_size(vec2(width, ROW)),
                );
                self.record(&format!("Units {units}"), &choice);
                if choice.clicked() {
                    self.command("settings.units", json!({"units":units}));
                }
            }
        });
        if self.menu_item(ui, "Reset panel layout", true) {
            self.reset_panel_layout();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Phone {
        desktop: Desktop,
        ctx: egui::Context,
        size: egui::Vec2,
    }
    impl Phone {
        fn new(design: bool, width: f32, height: f32) -> Self {
            let mut desktop = Desktop::default();
            desktop.remote.connected = true;
            if design {
                desktop.remote.snapshot.design = Some(Default::default());
            }
            let mut phone = Self {
                desktop,
                ctx: egui::Context::default(),
                size: vec2(width, height),
            };
            phone.frame(vec![]);
            phone.tap("Phone menu");
            phone
        }
        fn frame(&mut self, events: Vec<egui::Event>) {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
                events,
                ..Default::default()
            };
            let mut output = self.ctx.run_ui(input, |root| self.desktop.frame(root));
            output.textures_delta.clear();
        }
        fn tap(&mut self, label: &str) {
            let [left, top, right, bottom] = self.desktop.controls[label];
            let pos = egui::pos2((left + right) / 2., (top + bottom) / 2.);
            assert!(pos.y < self.size.y, "{label} is off screen at {pos:?}");
            self.frame(vec![egui::Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                self.frame(vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                }]);
            }
            self.frame(vec![]);
        }
        /// Long enough that the next tap starts afresh.
        fn pause(&mut self) {
            for _ in 0..30 {
                self.frame(vec![]);
            }
        }
        fn shows(&self, label: &str) -> bool {
            self.desktop.controls.contains_key(label)
        }
        fn open_card(&mut self, card: Card) {
            self.desktop.phone_cards.open = Some(card);
            self.frame(vec![]);
        }
        fn cut(&mut self) {
            self.desktop.cutter = "practice".into();
            self.desktop.remote.state =
                json!({"cutters":[{"id":"practice","view":{"activity":"cutting"}}]});
            self.frame(vec![]);
        }
    }

    const TABS: [&str; 5] = ["Artwork", "Cut lines", "Overlay", "Preview", "Controls"];

    #[test]
    fn the_menu_fills_the_view_above_the_tabs() {
        for (width, height) in [(360., 740.), (844., 390.)] {
            let phone = Phone::new(true, width, height);
            assert!(phone.shows("Menu card This design"));
            for label in ["Menu File", "Phone menu", "Phone cut"] {
                assert!(!phone.shows(label), "{label}");
            }
            assert!(phone.desktop.controls["Menu card Open a design"][1] < 20.);
        }
    }

    #[test]
    fn the_tabs_are_always_there_and_lead_to_their_view() {
        for design in [false, true] {
            for (width, height) in [(360., 740.), (844., 390.)] {
                let mut phone = Phone::new(design, width, height);
                for page in [
                    None,
                    Some(Page::Library),
                    Some(Page::Cutters),
                    Some(Page::Settings),
                ] {
                    for menu in [false, true] {
                        for tab in TABS {
                            if let Some(page) = page.clone() {
                                phone.desktop.open_page(page);
                            }
                            phone.desktop.phone_menu = menu;
                            phone.frame(vec![]);
                            for tab in TABS {
                                let [left, _, right, bottom] =
                                    phone.desktop.controls[&format!("Phone tab {tab}")];
                                assert!(left >= 0. && right <= width && bottom <= height);
                            }
                            phone.tap(&format!("Phone tab {tab}"));
                            assert!(phone.desktop.page.is_none() && !phone.desktop.phone_menu);
                            let at = TABS.iter().position(|t| *t == tab).unwrap();
                            assert_eq!(phone.desktop.phone_tab as usize, at);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_tab_leaves_the_cut_screen_but_not_while_a_cut_runs() {
        let shown = |phone: &Phone| {
            let sent = |i: &crate::Intent| i.params["id"] == "view.show";
            phone.desktop.intents.iter().any(sent)
        };
        let cut_screen = || {
            let mut phone = Phone::new(true, 360., 740.);
            phone.desktop.phone_menu = false;
            phone.desktop.remote.snapshot.ui.screen = "cut".into();
            phone.frame(vec![]);
            phone
        };
        let mut phone = cut_screen();
        phone.tap("Phone tab Overlay");
        assert!(shown(&phone));
        assert_eq!(phone.desktop.phone_tab, crate::phone::PhoneTab::Overlay);

        let mut phone = cut_screen();
        phone.cut();
        phone.tap("Phone tab Overlay");
        assert!(!shown(&phone), "dimmed during a cut");
        for page in [None, Some(Page::Library)] {
            phone.desktop.phone_menu = page.is_none();
            phone.desktop.page = page;
            phone.frame(vec![]);
            assert!(phone.shows("Phone stop"));
            phone.tap("Phone tab Overlay");
            assert!(phone.desktop.page.is_none() && !phone.desktop.phone_menu);
            assert!(!shown(&phone), "back to the cut screen, which stays");
        }
    }

    #[test]
    fn the_useful_card_starts_open_and_only_one_is_open_at_a_time() {
        let mut phone = Phone::new(false, 360., 740.);
        assert!(phone.shows("Open file…") && !phone.shows("Close design"));
        phone.tap("Menu card Help");
        assert!(phone.shows("Manual") && !phone.shows("Open file…"));
        phone.tap("Menu card Help");
        assert!(!phone.shows("Manual"), "tapping the open card closes it");
        phone.tap("Menu card Help");
        phone.desktop.remote.snapshot.design = Some(Default::default());
        phone.frame(vec![]);
        assert!(phone.shows("Close design") && !phone.shows("Manual"));
    }

    #[test]
    fn every_desktop_menu_item_is_in_the_menu_the_top_bar_or_the_tabs() {
        let mut phone = Phone::new(true, 360., 740.);
        let mut seen = std::collections::BTreeMap::new();
        for card in Card::ALL {
            phone.open_card(card);
            seen.extend(phone.desktop.controls.clone());
        }
        for label in [
            "Library…",
            "Recent designs…",
            "Open file…",
            "Print-and-cut template…",
            "Save to Library",
            "Save to Library As…",
            "Replace artwork from file…",
            "History…",
            "Close design",
            "Project (.cutcraft)",
            "Original design",
            "Cutters and queue…",
            "Materials…",
            "Mats…",
            "Fonts…",
            "Show moves between cuts",
            "Show test-cut spot",
            "Units inches",
            "Units millimetres",
            "Reset panel layout",
            "How to save designs for cutting",
            "Troubleshooting",
            "Set up AI tools",
            "Problem report…",
            "About CutCraft",
            "Manual",
            "Settings",
            "Preferences…",
        ] {
            assert!(seen.contains_key(label), "{label}");
            let [left, top, right, bottom] = seen[label];
            assert!(bottom - top >= ROW - 0.5, "{label} is thumb-sized");
            assert!(left >= 0. && right <= 360., "{label} fits the phone");
            let wide = if label.starts_with("Units") {
                140.
            } else {
                290.
            };
            assert!(right - left >= wide, "{label} takes taps across its row");
        }
        for label in ["Zoom in", "Zoom out", "Fit in window"] {
            assert!(
                !seen.contains_key(label),
                "{label} is a gesture on the phone"
            );
        }
        phone.tap("Phone tab Artwork");
        for label in [
            "Phone undo",
            "Phone redo",
            "Phone cut",
            "Phone test cut",
            "Phone tab Artwork",
            "Phone tab Cut lines",
            "Phone tab Overlay",
            "Phone tab Preview",
        ] {
            assert!(phone.shows(label), "{label}");
        }
    }

    #[test]
    fn actions_leave_the_menu_and_view_choices_stay_in_it() {
        let mut phone = Phone::new(true, 360., 740.);
        phone.tap("History…");
        assert!(!phone.desktop.phone_menu);
        assert_eq!(phone.desktop.dialog.as_ref().unwrap().kind, "history");

        let mut phone = Phone::new(true, 360., 740.);
        phone.tap("Menu card View and units");
        phone.tap("Show test-cut spot");
        phone.tap("Units millimetres");
        assert!(phone.desktop.phone_menu && phone.desktop.show_test);
        assert_eq!(
            phone.desktop.intents.last().unwrap().params["id"],
            "settings.units"
        );
    }

    #[test]
    fn a_tap_opens_a_preset_and_large_screens_replace_the_menu() {
        let mut phone = Phone::new(false, 360., 740.);
        phone.desktop.remote.snapshot.ui.materials = vec![json!({"name":"Card stock"})];
        phone.open_card(Card::Supplies);
        phone.tap("Materials…");
        assert!(!phone.desktop.phone_menu && !phone.shows("Close dialog"));
        phone.tap("Preset Card stock");
        let editor = phone.desktop.dialog.as_ref().unwrap();
        assert_eq!(editor.kind, "material-edit");
        assert_eq!(editor.original.as_deref(), Some("Card stock"));
        phone.tap("Cancel edit");
        assert_eq!(phone.desktop.dialog.as_ref().unwrap().kind, "materials");
        for label in TABS {
            assert!(phone.shows(&format!("Phone tab {label}")), "{label}");
        }
        phone.tap("Phone tab Overlay");
        assert!(phone.desktop.dialog.is_none());
    }

    #[test]
    fn items_that_need_a_design_are_shown_but_do_nothing_without_one() {
        let mut phone = Phone::new(false, 360., 740.);
        phone.tap("Menu card This design");
        phone.tap("Close design");
        assert!(phone.desktop.phone_menu && phone.desktop.dialog.is_none());
    }

    #[test]
    fn stop_stays_in_reach_while_the_menu_is_open() {
        for (width, height) in [(360., 740.), (844., 390.)] {
            let mut phone = Phone::new(true, width, height);
            phone.cut();
            phone.open_card(Card::Settings);
            phone.tap("Phone stop");
            let sent = phone.desktop.intents.last().unwrap();
            assert_eq!(
                (sent.action.as_str(), &sent.params["action"]),
                ("cutter", &json!("stop"))
            );
        }
    }

    #[test]
    fn a_phone_held_sideways_gets_two_columns() {
        let phone = Phone::new(true, 844., 390.);
        let left = phone.desktop.controls["Menu card Open a design"];
        let right = phone.desktop.controls["Menu card Cutters and supplies"];
        assert!(right[0] > left[2] && (right[1] - left[1]).abs() < 1.);
        assert!(right[2] <= 844.);
    }

    #[test]
    fn an_opened_card_stays_in_view_when_the_one_above_it_closes() {
        for (width, height) in [(360., 500.), (844., 390.)] {
            let mut phone = Phone::new(true, width, height);
            for from in Card::ALL {
                for to in Card::ALL.into_iter().filter(|to| *to != from) {
                    phone.open_card(from);
                    let header = format!("Menu card {}", to.title());
                    // Scroll to the end, as someone looking for a lower card would.
                    phone.frame(vec![
                        egui::Event::PointerMoved(egui::pos2(100., 200.)),
                        egui::Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: vec2(0., -900.),
                            phase: egui::TouchPhase::Move,
                            modifiers: Default::default(),
                        },
                    ]);
                    phone.pause();
                    let bottom = phone.desktop.controls["Phone tab Artwork"][1];
                    let [_, y0, _, y1] = phone.desktop.controls[&header];
                    if y0 < 0. || y1 > bottom {
                        continue;
                    }
                    phone.tap(&header);
                    phone.pause();
                    let [_, y0, _, y1] = phone.desktop.controls[&header];
                    assert!(phone.desktop.phone_cards.open == Some(to));
                    assert!(y0 >= 0. && y1 <= bottom, "{from:?} to {to:?}: {y0}..{y1}");
                }
            }
        }
    }

    #[test]
    fn a_double_tap_fits_the_artwork_in_every_view_but_never_resizes_the_design() {
        use crate::phone::PhoneTab;
        for tab in [PhoneTab::Artwork, PhoneTab::Lines, PhoneTab::Overlay] {
            let mut phone = Phone::new(true, 360., 740.);
            phone.tap("Phone tab Artwork");
            phone.desktop.phone_tab = tab;
            phone.desktop.zoom = 3.;
            phone.desktop.pan = vec2(40., -25.);
            phone.pause();
            phone.tap("Preview canvas");
            assert_eq!(phone.desktop.zoom, 3., "{tab:?}: one tap changes nothing");
            phone.tap("Preview canvas");
            assert_eq!(
                (phone.desktop.zoom, phone.desktop.pan),
                (1., egui::Vec2::ZERO),
                "{tab:?}"
            );
        }
        let mut phone = Phone::new(true, 360., 740.);
        phone.tap("Phone tab Artwork");
        phone.desktop.phone_tab = PhoneTab::Preview;
        phone.pause();
        phone.tap("Preview canvas");
        phone.tap("Preview canvas");
        let resized = |i: &crate::Intent| i.params["id"] == "design.size";
        assert!(!phone.desktop.intents.iter().any(resized));
    }

    /// A finger that lands at `from`, slides to `to` and lifts, then stays away for `pause` frames.
    fn touch(phone: &mut Phone, from: [f32; 2], to: [f32; 2], pause: usize) {
        let button = |pos: [f32; 2], pressed| egui::Event::PointerButton {
            pos: pos.into(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        phone.frame(vec![
            egui::Event::PointerMoved(from.into()),
            button(from, true),
        ]);
        phone.frame(vec![egui::Event::PointerMoved(to.into())]);
        phone.frame(vec![]);
        phone.frame(vec![button(to, false), egui::Event::PointerGone]);
        for _ in 0..pause {
            phone.frame(vec![]);
        }
    }

    #[test]
    fn a_double_tap_allows_for_fingers_but_not_for_panning() {
        let zoomed = || {
            let mut phone = Phone::new(true, 360., 740.);
            phone.tap("Phone tab Artwork");
            phone.desktop.zoom = 12.;
            phone.pause();
            phone
        };
        for (name, first, second, pause, fits) in [
            ("exact", [200., 400.], [200., 400.], 5, true),
            ("30 points apart", [200., 400.], [218., 424.], 5, true),
            ("slow", [200., 400.], [200., 400.], 20, true),
            ("two separate taps", [200., 400.], [200., 400.], 40, false),
            ("two places", [100., 300.], [250., 500.], 5, false),
        ] {
            for slide in [0., 10.] {
                let mut phone = zoomed();
                touch(&mut phone, first, [first[0] + slide, first[1]], pause);
                touch(&mut phone, second, [second[0], second[1] + slide], 1);
                let fitted = phone.desktop.zoom == 1. && phone.desktop.pan == egui::Vec2::ZERO;
                assert_eq!(fitted, fits, "{name}, sliding {slide}");
            }
        }
        let mut phone = zoomed();
        for _ in 0..3 {
            touch(&mut phone, [200., 400.], [160., 400.], 3);
        }
        assert_eq!(phone.desktop.zoom, 12., "quick pans are not taps");
        assert!(phone.desktop.pan.x < -60.);
    }

    #[test]
    fn a_pinch_zooms_the_artwork() {
        let mut phone = Phone::new(true, 360., 740.);
        phone.tap("Phone tab Artwork");
        let finger = |id: u64, phase, y| egui::Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(id),
            phase,
            pos: egui::pos2(180., y),
            force: None,
        };
        use egui::TouchPhase::{Move, Start};
        phone.frame(vec![
            egui::Event::PointerMoved(egui::pos2(180., 300.)),
            finger(1, Start, 300.),
            finger(2, Start, 400.),
        ]);
        for y in [420., 460., 500.] {
            phone.frame(vec![finger(2, Move, y)]);
        }
        assert!(phone.desktop.zoom > 1.5, "zoom {}", phone.desktop.zoom);
    }
}
