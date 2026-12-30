//! Phone arrangement (M5 proof of concept). A narrow window shows one full-screen view at a time:
//! the artwork, the cut lines, Overlay, Cut Preview or the Controls panel, chosen with
//! thumb-sized tabs at the bottom. Menu fills the screen with cards (`phone_menu`), and Stop is always a large red
//! button at the top while a cut runs. Every view and control is the desktop's own; only the
//! arrangement changes, so the phone keeps every capability.
use crate::Desktop;
use egui::{Color32, RichText, Ui, vec2};
use serde_json::json;

/// A window narrower or shorter than this (in points, which are CSS pixels) uses the phone
/// arrangement: Android/Material 3 compact width and compact height (developer, decisions #215).
pub const PHONE_WIDTH: f32 = 600.;
pub const PHONE_HEIGHT: f32 = 480.;
/// A window already showing one arrangement keeps it until it is this far past the threshold, so
/// dragging a window edge near 600 does not flicker between them.
const HYSTERESIS: f32 = 20.;

/// Which arrangement a window of `size` uses. `current` is the arrangement already shown, or
/// `None` when the page first opens, where the plain threshold applies.
pub fn phone_arrangement(current: Option<bool>, size: egui::Vec2) -> bool {
    let margin = match current {
        None => 0.,
        Some(true) => -HYSTERESIS,
        Some(false) => HYSTERESIS,
    };
    size.x < PHONE_WIDTH - margin || size.y < PHONE_HEIGHT - margin
}
const TAB_HEIGHT: f32 = 52.;
/// Tabs on a phone held sideways, where height is what runs out.
const SHORT_TAB_HEIGHT: f32 = 40.;
const TOP_HEIGHT: f32 = 44.;
/// Below this height the design line joins the top bar and Cut Preview drops its key.
const SHORT: f32 = 600.;

/// Recognises a finger's double tap. egui's own double click is made for a mouse: both clicks within
/// 6 points and 0.3 seconds, which fingers often miss.
#[derive(Clone, Debug, Default)]
pub struct Taps {
    /// Where and when the finger went down, and whether it has since slid or become a pinch.
    down: Option<(egui::Pos2, f64, bool)>,
    /// Where the previous tap was and when it ended.
    last: Option<(egui::Pos2, f64)>,
}

impl Taps {
    /// How far a finger may slide and still tap.
    const SLIDE: f32 = 16.;
    /// How far apart the two taps may land.
    const APART: f32 = 48.;
    /// The longest tap, and the longest pause between two, in seconds.
    const HOLD: f64 = 0.5;
    const PAUSE: f64 = 0.4;

    /// Call once a frame with the touched area; true when a second tap has just ended.
    pub fn double(&mut self, area: &egui::Response) -> bool {
        let (now, at, origin, start, pinch) = area.ctx.input(|i| {
            (
                i.time,
                i.pointer.interact_pos(),
                i.pointer.press_origin(),
                i.pointer.press_start_time(),
                i.multi_touch().is_some(),
            )
        });
        if area.is_pointer_button_down_on() && origin.is_some() {
            let (from, _, spoiled) =
                self.down
                    .get_or_insert((origin.unwrap_or_default(), start.unwrap_or(now), false));
            *spoiled |= pinch || at.is_some_and(|at| at.distance(*from) > Self::SLIDE);
            return false;
        }
        let down = self.down.take();
        if !area.clicked() && !area.drag_stopped() {
            return false;
        }
        // A tap shorter than a frame is only seen once it has ended.
        let Some((from, start, spoiled)) = down.or(at.map(|at| (at, now, false))) else {
            return false;
        };
        let slid = at.is_some_and(|at| at.distance(from) > Self::SLIDE);
        if spoiled || slid || now - start > Self::HOLD {
            self.last = None;
            return false;
        }
        let second = self.last.is_some_and(|(before, ended)| {
            before.distance(from) <= Self::APART && start - ended <= Self::PAUSE
        });
        self.last = (!second).then_some((from, now));
        second
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PhoneTab {
    #[default]
    Artwork,
    Lines,
    Overlay,
    Preview,
    Controls,
}

impl Desktop {
    pub fn phone_frame(&mut self, root: &mut Ui) {
        let cutting = matches!(self.remote.snapshot.ui.screen.as_str(), "cut" | "test-cut");
        // The status line appears only when it has something to say.
        let status = !self.remote.connected
            || self.remote.pending
            || self.remote.snapshot.busy.is_some()
            || self.has_message();
        // The menu has no bar of its own; Stop still shows over it.
        if !self.phone_menu {
            egui::Panel::top("phone-top").show(root, |ui| self.phone_top(ui, cutting));
        } else if self.cut_busy() {
            egui::Panel::top("phone-top").show(root, |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    self.phone_stop(ui);
                });
            });
        }
        egui::Panel::bottom("phone-tabs").show(root, |ui| self.phone_tabs(ui, cutting));
        if status {
            egui::Panel::bottom("phone-status").show(root, |ui| self.status(ui));
        }
        egui::CentralPanel::default().show(root, |ui| {
            if self.phone_menu {
                self.phone_menu_view(ui);
            } else if self.dialog_fills() {
                self.dialog_page(ui);
            } else if self.page.is_some() {
                self.page_view(ui);
            } else if cutting {
                // One view: the mat with the cut steps beside or under it.
                self.cutting(ui);
            } else if self.has_design() && self.phone_tab == PhoneTab::Controls {
                self.panel(ui);
            } else {
                self.canvas(ui);
            }
        });
    }

    fn phone_button(&mut self, ui: &mut Ui, label: &str, id: &str, enabled: bool) -> bool {
        let r = ui.add_enabled(
            enabled,
            egui::Button::new(label).min_size(vec2(TOP_HEIGHT, TOP_HEIGHT)),
        );
        self.record(id, &r);
        r.clicked()
    }

    /// Stop is never folded away and never waits behind other work.
    fn phone_stop(&mut self, ui: &mut Ui) {
        let stop = ui.add(
            egui::Button::new(
                RichText::new("STOP")
                    .strong()
                    .size(18.)
                    .color(Color32::WHITE),
            )
            .fill(Color32::from_rgb(200, 30, 30))
            .min_size(vec2(120., TOP_HEIGHT)),
        );
        self.record("Phone stop", &stop);
        if stop.clicked() {
            self.send("cutter", json!({"id":self.cutter,"action":"stop"}));
        }
    }

    fn phone_menu_button(&mut self, ui: &mut Ui) {
        let menu = ui.add(egui::Button::new("Menu").min_size(vec2(TOP_HEIGHT * 1.4, TOP_HEIGHT)));
        self.record("Phone menu", &menu);
        if menu.clicked() {
            if self.dialog_fills() {
                self.dialog = None;
            }
            self.phone_menu = true;
        }
    }

    fn phone_top(&mut self, ui: &mut Ui, cutting: bool) {
        let paged = self.page.is_some() || self.dialog_fills();
        let line = self
            .remote
            .snapshot
            .design
            .as_ref()
            .filter(|_| !paged)
            .map(|design| {
                let status = if design.cut_ready {
                    "ready to cut".to_owned()
                } else if design.issues > 0 {
                    format!("{} to resolve", design.issues)
                } else {
                    "not ready".to_owned()
                };
                format!("{} · {status}", design.name)
            });
        // Held sideways, the design line joins the top bar instead of taking a row of its own.
        let short = ui.ctx().content_rect().height() < SHORT;
        ui.horizontal(|ui| {
            if ui.available_width() < 420. {
                // Five buttons must fit a 360-point phone.
                ui.spacing_mut().item_spacing.x = 4.;
                ui.spacing_mut().button_padding.x = 8.;
            }
            self.phone_menu_button(ui);
            if !cutting && !paged {
                let undo = self.enabled("history.undo");
                if self.phone_button(ui, "Undo", "Phone undo", undo) {
                    self.command("history.undo", json!({}));
                }
                let redo = self.enabled("history.redo");
                if self.phone_button(ui, "Redo", "Phone redo", redo) {
                    self.command("history.redo", json!({}));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.cut_busy() {
                    self.phone_stop(ui);
                } else if paged {
                } else if cutting {
                    if self.phone_button(ui, "Exit", "Phone exit", true) {
                        self.command("view.show", json!({"screen":"mat"}));
                        self.phone_tab = PhoneTab::Preview;
                    }
                } else {
                    let ready = self.ready();
                    if self.phone_button(ui, "Cut", "Phone cut", ready) {
                        self.enter_cut(false);
                        self.phone_tab = PhoneTab::Controls;
                    }
                    let design = self.has_design();
                    if self.phone_button(ui, "Test Cut", "Phone test cut", design) {
                        self.enter_cut(true);
                        self.phone_tab = PhoneTab::Controls;
                    }
                }
                if short && let Some(line) = &line {
                    ui.add(egui::Label::new(RichText::new(line).weak()).truncate());
                }
            });
        });
        if !short && let Some(line) = line {
            ui.add(egui::Label::new(RichText::new(line).weak()).truncate());
        }
    }

    /// Shows a view, from wherever the phone is: the menu, the Library, Cutters, Settings or a cut
    /// screen. While a cut runs its screen is the only view, so a tab returns to that.
    fn show_tab(&mut self, tab: PhoneTab, cutting: bool) {
        self.phone_menu = false;
        self.page = None;
        if self.dialog_fills() {
            self.dialog = None;
        }
        if cutting && self.cut_busy() {
            return;
        }
        self.phone_tab = tab;
        if cutting {
            self.command("view.show", json!({"screen":"mat"}));
        }
    }

    /// The tabs are always there (developer, 2026-12-30). One is highlighted only while its view shows.
    fn phone_tabs(&mut self, ui: &mut Ui, cutting: bool) {
        let covered = self.phone_menu || self.page.is_some() || self.dialog_fills();
        let enabled = covered || !(cutting && self.cut_busy());
        let issues = self.remote.snapshot.design.as_ref().map_or(0, |d| d.issues);
        let controls = if issues > 0 {
            format!("Controls ({issues})")
        } else {
            "Controls".to_owned()
        };
        let tabs: Vec<(PhoneTab, String)> = vec![
            (PhoneTab::Artwork, "Artwork".into()),
            (PhoneTab::Lines, "Cut lines".into()),
            (PhoneTab::Overlay, "Overlay".into()),
            (PhoneTab::Preview, "Preview".into()),
            (PhoneTab::Controls, controls),
        ];
        let gap = 4.;
        ui.spacing_mut().item_spacing.x = gap;
        // The tab, not its text, sets the width: five tabs must fit a 360-point phone.
        ui.spacing_mut().button_padding = vec2(2., 6.);
        let width = (ui.available_width() - gap * (tabs.len() as f32 - 1.)) / tabs.len() as f32;
        let height = if ui.ctx().content_rect().height() < SHORT {
            SHORT_TAB_HEIGHT
        } else {
            TAB_HEIGHT
        };
        ui.horizontal(|ui| {
            for (tab, label) in tabs {
                let shown = !covered && !cutting && self.phone_tab == tab;
                let r = ui
                    .add_enabled_ui(enabled, |ui| {
                        ui.add_sized(
                            [width, height],
                            egui::Button::selectable(shown, RichText::new(&label).size(13.)),
                        )
                    })
                    .inner;
                self.record(&format!("Phone tab {label}"), &r);
                if r.clicked() {
                    self.show_tab(tab, cutting);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame_at(desktop: &mut Desktop, width: f32, height: f32) -> Vec<String> {
        let ctx = egui::Context::default();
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
        desktop.controls.keys().cloned().collect()
    }

    fn controls_at(width: f32) -> Vec<String> {
        let mut desktop = Desktop::default();
        desktop.remote.connected = true;
        frame_at(&mut desktop, width, 844.)
    }

    #[test]
    fn the_cut_screen_shows_the_mat_and_the_cut_steps_together_above_the_tabs() {
        for (width, height) in [(393., 852.), (852., 393.)] {
            let mut desktop = Desktop::default();
            desktop.remote.connected = true;
            desktop.remote.snapshot.ui.screen = "cut".into();
            desktop.remote.geometry.mat = Some(Default::default());
            let controls = frame_at(&mut desktop, width, height);
            assert!(
                controls.iter().any(|c| c == "Preview canvas"),
                "{controls:?}"
            );
            assert!(controls.iter().any(|c| c == "Start"), "{controls:?}");
            assert!(
                controls.iter().any(|c| c == "Phone tab Overlay"),
                "{controls:?}"
            );
        }
    }

    #[test]
    fn narrow_windows_use_the_phone_arrangement_and_wide_ones_the_desktop() {
        let phone = controls_at(390.);
        assert!(phone.iter().any(|c| c == "Phone menu"));
        assert!(
            !phone.iter().any(|c| c == "Menu File"),
            "desktop menu bar hidden until Menu is tapped"
        );
        let desktop = controls_at(1280.);
        assert!(!desktop.iter().any(|c| c == "Phone menu"));
    }

    #[test]
    fn the_window_size_chooses_the_arrangement_with_hysteresis() {
        let first = |w, h| phone_arrangement(None, egui::vec2(w, h));
        // Phones upright and sideways, iPads full screen and in Split View (CSS pixels).
        assert!(first(390., 844.), "phone, portrait");
        assert!(first(844., 390.), "phone, landscape: compact height");
        assert!(!first(744., 1133.), "iPad mini, portrait");
        assert!(!first(1180., 820.), "iPad, landscape");
        assert!(first(590., 820.), "11-inch iPad, half of Split View");
        assert!(!first(680., 1024.), "13-inch iPad, half of Split View");
        assert!(
            !first(600., 480.),
            "exactly at the thresholds is the desktop"
        );
        // Near the threshold, the arrangement already shown stays until 20 points past it.
        assert!(phone_arrangement(Some(true), egui::vec2(610., 800.)));
        assert!(!phone_arrangement(Some(true), egui::vec2(620., 800.)));
        assert!(!phone_arrangement(Some(false), egui::vec2(590., 800.)));
        assert!(phone_arrangement(Some(false), egui::vec2(579., 800.)));
        assert!(!phone_arrangement(Some(false), egui::vec2(1280., 470.)));
        assert!(phone_arrangement(Some(false), egui::vec2(1280., 459.)));
    }

    #[test]
    fn resizing_switches_live_and_the_first_frame_uses_the_plain_rule() {
        let mut desktop = Desktop::default();
        desktop.remote.connected = true;
        assert!(
            frame_at(&mut desktop, 590., 900.)
                .iter()
                .any(|c| c == "Phone menu")
        );
        assert!(
            frame_at(&mut desktop, 610., 900.)
                .iter()
                .any(|c| c == "Phone menu")
        );
        assert!(
            !frame_at(&mut desktop, 1024., 768.)
                .iter()
                .any(|c| c == "Phone menu")
        );
        assert!(
            !frame_at(&mut desktop, 590., 900.)
                .iter()
                .any(|c| c == "Phone menu")
        );
        assert!(
            frame_at(&mut desktop, 1024., 400.)
                .iter()
                .any(|c| c == "Phone menu")
        );
    }
}
