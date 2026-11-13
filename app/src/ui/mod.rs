// SPDX-License-Identifier: GPL-3.0-or-later
//! Cửa sổ chỉnh thông số. Mọi logic nằm ở `core`; file này chỉ nối widget với nó.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};

use crate::cli::WEIGHT_NAMES;
use crate::core::apply::{self, FONT_WEIGHT_KEY};
use crate::core::gtk4::{self, Gtk4Paths};
use crate::core::params::{Effect, ParamSpec, Target, PARAMS};
use crate::core::preset::{self, PresetDirs};
use crate::core::store::{DconfStore, Store};
use crate::core::values::{check_font_weight, PipelineValues, Preset, DEFAULT_FONT_WEIGHT};

const APP_ID: &str = "dev.thanhvu.TahoeGlass";

struct Ui {
    store: DconfStore,
    dirs: PresetDirs,
    window: adw::ApplicationWindow,
    toasts: adw::ToastOverlay,
    banner: adw::Banner,
    stack: adw::ViewStack,
    values: RefCell<[PipelineValues; 2]>,
    scales: RefCell<Vec<(Scope, &'static ParamSpec, gtk::Adjustment)>>,
    colors: RefCell<Vec<(Scope, gtk::ColorDialogButton)>>,
    weight: adw::ComboRow,
    /// Phần "Nạp preset" của menu; dựng lại mỗi khi danh sách preset đổi.
    presets_menu: gio::Menu,
    /// Menu con "Xoá preset đã lưu": chỉ preset của người dùng.
    delete_menu: gio::Menu,
    /// Chỉ hiện khi giao diện chưa được bật.
    enable_button: gtk::Button,
    /// Ghi các thay đổi đang chờ; chỉ hiện khi giao diện đã bật, chỉ bấm được khi có thay đổi.
    commit_button: gtk::Button,
    /// Dấu "có thay đổi chưa áp dụng": một icon, rê chuột vào thì hiện lời nhắc.
    hint: gtk::Image,
    /// Có giá trị trên màn hình chưa được ghi.
    dirty: Cell<bool>,
    applied: Cell<bool>,
    /// Đang đổ giá trị vào widget: bỏ qua tín hiệu "đã đổi".
    loading: Cell<bool>,
}

/// Một trang chỉnh một vùng, hoặc cả hai vùng cùng lúc.
#[derive(Clone, Copy)]
enum Scope {
    One(Target),
    All,
}

impl Scope {
    fn targets(self) -> Vec<Target> {
        match self {
            Scope::One(t) => vec![t],
            Scope::All => Target::ALL.to_vec(),
        }
    }

    /// Vùng dùng để hiện giá trị. Trang "Tất cả" hiện giá trị của popup.
    fn shown(self) -> Target {
        match self {
            Scope::One(t) => t,
            Scope::All => Target::Glass,
        }
    }
}

fn index(t: Target) -> usize {
    match t {
        Target::Glass => 0,
        Target::Bar => 1,
    }
}

/// "Tiêu đề: giải thích" hoặc "Tiêu đề (giải thích)" -> (tiêu đề, giải thích).
fn split_desc(desc: &str) -> (&str, &str) {
    match desc.find([':', '(']) {
        Some(i) => (desc[..i].trim(), desc[i..].trim_start_matches(':').trim()),
        None => (desc, ""),
    }
}

impl Ui {
    fn toast(&self, text: &str) {
        self.toasts.add_toast(adw::Toast::new(text));
    }

    fn report<T, E: std::fmt::Display>(&self, result: Result<T, E>) -> Option<T> {
        result.map_err(|e| self.toast(&e.to_string())).ok()
    }

    /// Đọc lại mọi thứ từ dconf và đổ vào widget.
    fn refresh(&self) {
        self.loading.set(true);
        let read: Result<Vec<PipelineValues>, _> =
            Target::ALL.into_iter().map(|t| apply::read_values(&self.store, t)).collect();
        let applied = read.is_ok();
        if let Ok(values) = read {
            let mut slot = self.values.borrow_mut();
            for (i, v) in values.into_iter().enumerate() {
                slot[i] = v;
            }
        }
        self.sync_widgets();
        self.loading.set(true);
        let weight = self
            .store
            .read(FONT_WEIGHT_KEY)
            .ok()
            .flatten()
            .and_then(|t| t.trim().parse::<i64>().ok())
            .and_then(check_font_weight)
            .unwrap_or(DEFAULT_FONT_WEIGHT);
        let nearest = WEIGHT_NAMES
            .iter()
            .enumerate()
            .min_by_key(|(_, (_, w))| w.abs_diff(weight))
            .map_or(0, |(i, _)| i);
        self.weight.set_selected(nearest as u32);

        self.applied.set(applied);
        self.stack.set_sensitive(applied);
        self.enable_button.set_visible(!applied);
        self.commit_button.set_visible(applied);
        self.hint.set_visible(applied);
        self.dirty.set(true);
        self.set_dirty(false);
        self.rebuild_presets();
        let mut notes = apply::warnings(&self.store);
        if !applied {
            notes.insert(0, "Giao diện chưa được bật. Bấm \"Bật giao diện\" để bắt đầu.".to_string());
        }
        self.banner.set_title(&notes.join("  "));
        self.banner.set_revealed(!notes.is_empty());
        self.loading.set(false);
    }

    /// Đổ `values` vào mọi thanh trượt và nút màu, không coi đó là thay đổi của người dùng.
    /// Chỉ đặt lại widget nào lệch, nên gọi được ngay trong lúc đang kéo một thanh trượt.
    fn sync_widgets(&self) {
        let was_loading = self.loading.replace(true);
        let values = self.values.borrow();
        for (scope, spec, adjustment) in self.scales.borrow().iter() {
            let value = values[index(scope.shown())].get(spec.name);
            if (adjustment.value() - value).abs() > 1e-9 {
                adjustment.set_value(value);
            }
        }
        for (scope, button) in self.colors.borrow().iter() {
            let c = values[index(scope.shown())].tint_color;
            let rgba = gtk::gdk::RGBA::new(c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32);
            if button.rgba() != rgba {
                button.set_rgba(&rgba);
            }
        }
        drop(values);
        self.loading.set(was_loading);
    }

    fn set_dirty(&self, dirty: bool) {
        if self.dirty.replace(dirty) == dirty {
            return;
        }
        self.commit_button.set_sensitive(dirty);
        // Dấu luôn chiếm chỗ, chỉ đổi độ trong: thanh tiêu đề không bị xê dịch.
        self.hint.set_opacity(if dirty { 1.0 } else { 0.0 });
    }

    /// Bộ số đang hiện trên màn hình (có thể chưa được ghi).
    fn on_screen(&self) -> Preset {
        let values = self.values.borrow();
        Preset {
            glass: values[0].clone(),
            bar: values[1].clone(),
            font_weight: WEIGHT_NAMES[self.weight.selected() as usize].1,
        }
    }

    /// Ghi mọi thay đổi đang chờ. Không có gì được ghi trước khi người dùng bấm "Áp dụng".
    fn commit(&self) {
        if self.report(apply::write_preset(&self.store, &self.on_screen())).is_some() {
            self.set_dirty(false);
            self.toast("Đã áp dụng");
        }
    }

    fn rebuild_presets(&self) {
        self.presets_menu.remove_all();
        for name in preset::list(&self.dirs) {
            let item = gio::MenuItem::new(Some(&name), None);
            item.set_action_and_target_value(Some("win.load-preset"), Some(&name.to_variant()));
            self.presets_menu.append_item(&item);
        }
        self.delete_menu.remove_all();
        for name in preset::list_user(&self.dirs) {
            let item = gio::MenuItem::new(Some(&name), None);
            item.set_action_and_target_value(Some("win.delete-preset"), Some(&name.to_variant()));
            self.delete_menu.append_item(&item);
        }
    }

    fn delete_preset(&self, name: &str) {
        if self.report(preset::delete(&self.dirs, name)).is_some() {
            self.toast(&format!("Đã xoá preset \"{name}\""));
        }
        self.rebuild_presets();
    }

    /// Bật giao diện lần đầu (lưu trạng thái cũ để hoàn tác), dùng một preset làm bộ số ban đầu.
    fn enable(&self, name: &str) {
        let Some(preset) = self.report(preset::load(&self.dirs, name)) else { return };
        if self.report(apply::apply(&self.store, &apply::default_state_file(), &preset)).is_some() {
            self.report(gtk4::link(&Gtk4Paths::system(), apply::theme_name(&self.store)));
            self.toast("Đã bật giao diện. Đăng xuất rồi đăng nhập lại nếu extension vừa được bật lần đầu.");
        }
        self.refresh();
    }

    /// Nạp một preset. Giao diện đang bật thì chỉ đổi bộ số; chưa bật thì bật luôn với preset đó.
    fn load_preset(&self, name: &str) {
        if !self.applied.get() {
            return self.enable(name);
        }
        let Some(preset) = self.report(preset::load(&self.dirs, name)) else { return };
        if self.report(apply::write_preset(&self.store, &preset)).is_some() {
            self.toast(&format!("Đã nạp preset \"{name}\""));
        }
        self.refresh();
    }

    fn revert(&self) {
        if self.report(apply::revert(&self.store, &apply::default_state_file())).is_some() {
            self.report(gtk4::unlink(&Gtk4Paths::system()));
            self.toast("Đã hoàn tác về trạng thái trước khi áp dụng.");
        }
        self.refresh();
    }

    fn save_preset(&self, name: &str) {
        if self.report(preset::save(&self.dirs, name, &self.on_screen())).is_some() {
            self.toast(&format!("Đã lưu preset \"{name}\". Nó nằm trong menu, mục \"Nạp preset\"."));
            self.rebuild_presets();
        }
    }
}

fn param_row(ui: &Rc<Ui>, scope: Scope, spec: &'static ParamSpec) -> adw::ActionRow {
    let (title, subtitle) = split_desc(spec.desc);
    let row = adw::ActionRow::builder().title(title).subtitle(subtitle).build();
    // Thanh trượt và ô nhập số dùng chung một Adjustment: kéo hay gõ đều được.
    let step = (spec.max - spec.min) / 200.0;
    let adjustment = gtk::Adjustment::new(spec.default, spec.min, spec.max, step, step * 10.0, 0.0);
    let scale = gtk::Scale::new(gtk::Orientation::Horizontal, Some(&adjustment));
    scale.set_draw_value(false);
    scale.set_width_request(220);
    scale.set_valign(gtk::Align::Center);
    scale.set_tooltip_text(Some(spec.name));
    let entry = gtk::SpinButton::new(Some(&adjustment), step, 2);
    entry.set_numeric(true);
    entry.set_width_chars(7);
    entry.set_valign(gtk::Align::Center);
    entry.set_tooltip_text(Some(&format!("{} đến {}", spec.min, spec.max)));
    let weak = Rc::downgrade(ui);
    adjustment.connect_value_changed(move |adjustment| {
        let Some(ui) = weak.upgrade() else { return };
        if ui.loading.get() {
            return;
        }
        let value = adjustment.value();
        let ok = {
            let mut values = ui.values.borrow_mut();
            scope.targets().into_iter().all(|t| values[index(t)].set(spec.name, value).is_ok())
        };
        if ok {
            ui.set_dirty(true);
            // Các trang khác hiện cùng tham số này phải khớp theo.
            ui.sync_widgets();
        }
    });
    row.add_suffix(&scale);
    row.add_suffix(&entry);
    ui.scales.borrow_mut().push((scope, spec, adjustment));
    row
}

fn color_row(ui: &Rc<Ui>, scope: Scope) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title("Màu phủ").subtitle("Chỉ thấy khi \"Phủ màu đặc\" lớn hơn 0").build();
    let dialog = gtk::ColorDialog::builder().with_alpha(true).build();
    let button = gtk::ColorDialogButton::new(Some(dialog));
    button.set_valign(gtk::Align::Center);
    let weak = Rc::downgrade(ui);
    button.connect_rgba_notify(move |button| {
        let Some(ui) = weak.upgrade() else { return };
        if ui.loading.get() {
            return;
        }
        let c = button.rgba();
        let color = [c.red(), c.green(), c.blue(), c.alpha()].map(|v| (f64::from(v) * 1000.0).round() / 1000.0);
        for t in scope.targets() {
            ui.values.borrow_mut()[index(t)].tint_color = color;
        }
        ui.set_dirty(true);
        ui.sync_widgets();
    });
    row.add_suffix(&button);
    ui.colors.borrow_mut().push((scope, button));
    row
}

fn page(ui: &Rc<Ui>, scope: Scope) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    if matches!(scope, Scope::All) {
        page.set_description("Mỗi thay đổi ở đây đặt cùng một giá trị cho popup, bar và dock. Số đang hiện là của popup.");
    }
    for (effect, title) in [(Effect::Refraction, "Kính"), (Effect::Luminosity, "Nền sau kính")] {
        let group = adw::PreferencesGroup::builder().title(title).build();
        for spec in PARAMS.iter().filter(|p| p.effect == effect) {
            group.add(&param_row(ui, scope, spec));
        }
        if effect == Effect::Refraction {
            group.add(&color_row(ui, scope));
        }
        page.add(&group);
    }
    page
}

fn ask_preset_name(ui: &Rc<Ui>) {
    let entry = gtk::Entry::builder().placeholder_text("tên-preset").activates_default(true).build();
    let dialog = adw::AlertDialog::builder().heading("Lưu preset").extra_child(&entry).build();
    dialog.add_responses(&[("cancel", "Huỷ"), ("save", "Lưu")]);
    dialog.set_default_response(Some("save"));
    dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);
    let weak = Rc::downgrade(ui);
    dialog.connect_response(None, move |_, response| {
        if response == "save" {
            if let Some(ui) = weak.upgrade() {
                ui.save_preset(entry.text().trim());
            }
        }
    });
    dialog.present(Some(&ui.window));
}

/// Hỏi lại trước khi xoá: xoá preset không khôi phục được.
fn confirm_delete(ui: &Rc<Ui>, name: &str) {
    let dialog = adw::AlertDialog::builder()
        .heading(format!("Xoá preset \"{name}\"?"))
        .body("Preset sẽ bị xoá hẳn và không khôi phục lại được. Giao diện đang dùng không đổi.")
        .build();
    dialog.add_responses(&[("cancel", "Huỷ"), ("delete", "Xoá")]);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");
    dialog.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
    let weak = Rc::downgrade(ui);
    let name = name.to_string();
    dialog.connect_response(None, move |_, response| {
        if response == "delete" {
            if let Some(ui) = weak.upgrade() {
                ui.delete_preset(&name);
            }
        }
    });
    dialog.present(Some(&ui.window));
}

fn build(app: &adw::Application) {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Tahoe Glass")
        .default_width(720)
        .default_height(760)
        .build();
    let stack = adw::ViewStack::new();
    let weight = adw::ComboRow::builder()
        .title("Độ đậm chữ")
        .subtitle("Bar, popup và Control Center")
        .model(&gtk::StringList::new(&WEIGHT_NAMES.map(|(name, _)| name)))
        .build();
    let ui = Rc::new(Ui {
        store: DconfStore,
        dirs: PresetDirs::system(),
        window: window.clone(),
        toasts: adw::ToastOverlay::new(),
        banner: adw::Banner::new(""),
        stack: stack.clone(),
        values: RefCell::new([PipelineValues::defaults(), PipelineValues::defaults()]),
        scales: RefCell::new(Vec::new()),
        colors: RefCell::new(Vec::new()),
        weight: weight.clone(),
        presets_menu: gio::Menu::new(),
        delete_menu: gio::Menu::new(),
        enable_button: gtk::Button::builder().label("Bật giao diện").css_classes(["suggested-action"]).build(),
        commit_button: gtk::Button::builder().label("Áp dụng").css_classes(["suggested-action"]).build(),
        hint: gtk::Image::builder()
            .icon_name("document-edit-symbolic")
            .tooltip_text("Có thay đổi chưa áp dụng. Bấm \"Áp dụng\" để ghi.")
            .css_classes(["warning"])
            .opacity(0.0)
            .build(),
        dirty: Cell::new(false),
        applied: Cell::new(false),
        loading: Cell::new(false),
    });

    stack.add_titled_with_icon(&page(&ui, Scope::All), Some("all"), "Tất cả", "edit-select-all-symbolic");
    stack.add_titled_with_icon(&page(&ui, Scope::One(Target::Glass)), Some("glass"), "Popup", "view-grid-symbolic");
    stack.add_titled_with_icon(&page(&ui, Scope::One(Target::Bar)), Some("bar"), "Bar và dock", "view-dual-symbolic");
    let text_page = adw::PreferencesPage::new();
    let text_group = adw::PreferencesGroup::builder().title("Chữ").build();
    text_group.add(&weight);
    text_page.add(&text_group);
    stack.add_titled_with_icon(&text_page, Some("text"), "Chữ", "font-x-generic-symbolic");

    let weak = Rc::downgrade(&ui);
    weight.connect_selected_notify(move |row| {
        let Some(ui) = weak.upgrade() else { return };
        if ui.loading.get() {
            return;
        }
        let _ = row;
        ui.set_dirty(true);
    });

    // Hành động: bật giao diện, nạp preset, hoàn tác, lưu preset.
    let enable_action = gio::SimpleAction::new("enable", None);
    let weak = Rc::downgrade(&ui);
    enable_action.connect_activate(move |_, _| {
        if let Some(ui) = weak.upgrade() {
            ui.enable("default");
        }
    });
    let commit_action = gio::SimpleAction::new("commit", None);
    let weak = Rc::downgrade(&ui);
    commit_action.connect_activate(move |_, _| {
        if let Some(ui) = weak.upgrade() {
            ui.commit();
        }
    });
    let load_action = gio::SimpleAction::new("load-preset", Some(glib::VariantTy::STRING));
    let weak = Rc::downgrade(&ui);
    load_action.connect_activate(move |_, name| {
        if let (Some(ui), Some(name)) = (weak.upgrade(), name.and_then(|n| n.str())) {
            ui.load_preset(name);
        }
    });
    let revert_action = gio::SimpleAction::new("revert", None);
    let weak = Rc::downgrade(&ui);
    revert_action.connect_activate(move |_, _| {
        if let Some(ui) = weak.upgrade() {
            ui.revert();
        }
    });
    let save_action = gio::SimpleAction::new("save-preset", None);
    let weak = Rc::downgrade(&ui);
    save_action.connect_activate(move |_, _| {
        if let Some(ui) = weak.upgrade() {
            ask_preset_name(&ui);
        }
    });
    let delete_action = gio::SimpleAction::new("delete-preset", Some(glib::VariantTy::STRING));
    let weak = Rc::downgrade(&ui);
    delete_action.connect_activate(move |_, name| {
        if let (Some(ui), Some(name)) = (weak.upgrade(), name.and_then(|n| n.str())) {
            confirm_delete(&ui, name);
        }
    });
    window.add_action(&delete_action);
    window.add_action(&enable_action);
    window.add_action(&commit_action);
    window.add_action(&load_action);
    window.add_action(&revert_action);
    window.add_action(&save_action);

    let menu = gio::Menu::new();
    menu.append_section(Some("Nạp preset"), &ui.presets_menu);
    let other = gio::Menu::new();
    other.append(Some("Lưu bộ số hiện tại thành preset…"), Some("win.save-preset"));
    other.append_submenu(Some("Xoá preset đã lưu"), &ui.delete_menu);
    other.append(Some("Tắt giao diện (hoàn tác)"), Some("win.revert"));
    menu.append_section(None, &other);

    ui.enable_button.set_action_name(Some("win.enable"));
    ui.commit_button.connect_clicked({
        let weak = Rc::downgrade(&ui);
        move |_| {
            if let Some(ui) = weak.upgrade() {
                ui.commit();
            }
        }
    });
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&adw::ViewSwitcher::builder().stack(&stack).policy(adw::ViewSwitcherPolicy::Wide).build()));
    header.pack_start(&ui.enable_button);
    header.pack_start(&ui.commit_button);
    header.pack_start(&ui.hint);
    header.pack_end(&gtk::MenuButton::builder().icon_name("open-menu-symbolic").menu_model(&menu).build());

    let body = gtk::Box::new(gtk::Orientation::Vertical, 0);
    body.append(&ui.banner);
    stack.set_vexpand(true);
    body.append(&stack);
    ui.toasts.set_child(Some(&body));
    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.set_content(Some(&ui.toasts));
    window.set_content(Some(&view));

    ui.refresh();
    // Giữ `ui` sống cùng cửa sổ.
    window.connect_close_request(move |_| {
        let _keep = &ui;
        glib::Propagation::Proceed
    });
    window.present();
}

pub fn run() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build);
    app.run_with_args::<&str>(&[])
}
