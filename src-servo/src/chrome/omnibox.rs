// src-servo/src/chrome/omnibox.rs
#![forbid(unsafe_code)]
//! Omnibox — Thanh địa chỉ tích hợp:
//! [ Nút Bảo mật + Site Info Popover ] [ Ô nhập + Autocomplete Popover ] [ Zoom Badge ] [ Bookmark Star ] [ | ] [ Kestrel Shields ]

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Box as GtkBox, Button, Entry, EventControllerFocus, EventControllerKey, Image, Label,
    MenuButton, Orientation, Popover, Separator,
};

use crate::chrome::adblock_button::AdblockButton;
use crate::chrome::icons;

type SuggestionProvider = Rc<dyn Fn(&str) -> Vec<(String, String, bool)>>;
type ActivateCallback = Rc<dyn Fn(&str)>;

pub struct Omnibox {
    container: GtkBox,
    security_btn: MenuButton,
    security_icon: Image,
    site_status_lbl: Label,
    site_detail_lbl: Label,
    copy_url_btn: Button,
    security_state: Cell<u8>,
    entry: Entry,
    zoom_btn: Button,
    star_btn: Button,
    star_icon: Image,
    bookmarked: Cell<bool>,
    vi: Cell<bool>,
    programmatic: Rc<Cell<bool>>,
    suggest_popover: Popover,
    suggest_selected: Rc<Cell<Option<usize>>>,
    activate_cb: Rc<RefCell<Option<ActivateCallback>>>,
    suggest_provider: Rc<RefCell<Option<SuggestionProvider>>>,
}

impl Omnibox {
    pub fn new(adblock: &Rc<AdblockButton>) -> Self {
        let container = GtkBox::new(Orientation::Horizontal, 3);
        container.add_css_class("kestrel-omnibox-box");
        container.set_hexpand(true);

        // ---- Clickable Security / Site Info Button + Popover ----
        let security_icon = icons::svg_image(icons::KESTREL_BADGE, "web-browser-symbolic", 15);
        security_icon.add_css_class("kestrel-color-icon");

        let site_popover = Popover::new();
        site_popover.set_has_arrow(false);
        let site_box = GtkBox::new(Orientation::Vertical, 4);
        site_box.add_css_class("kestrel-site-info");

        let site_status_lbl = Label::new(Some("Kestrel Internal Page"));
        site_status_lbl.add_css_class("kestrel-site-status");
        site_status_lbl.set_xalign(0.0);

        let site_detail_lbl = Label::new(Some("Rendered locally by Kestrel Browser"));
        site_detail_lbl.add_css_class("kestrel-site-detail");
        site_detail_lbl.set_xalign(0.0);
        site_detail_lbl.set_wrap(true);
        site_detail_lbl.set_max_width_chars(34);

        let copy_url_btn = Button::new();
        copy_url_btn.add_css_class("kestrel-menu-item");
        let copy_row = GtkBox::new(Orientation::Horizontal, 8);
        copy_row.append(&icons::svg_image(
            icons::COPY_ICON,
            "edit-copy-symbolic",
            14,
        ));
        let copy_lbl = Label::new(Some("Copy Page URL"));
        copy_lbl.set_xalign(0.0);
        copy_row.append(&copy_lbl);
        copy_url_btn.set_child(Some(&copy_row));

        site_box.append(&site_status_lbl);
        site_box.append(&site_detail_lbl);
        site_box.append(&copy_url_btn);
        site_popover.set_child(Some(&site_box));

        let security_btn = MenuButton::new();
        security_btn.add_css_class("kestrel-omnibox-security");
        security_btn.set_child(Some(&security_icon));
        security_btn.set_tooltip_text(Some("Site Security & Page Info"));
        security_btn.set_popover(Some(&site_popover));

        // ---- Address / Search Entry ----
        let entry = Entry::builder()
            .placeholder_text("Search the web or enter address...")
            .hexpand(true)
            .build();
        entry.add_css_class("kestrel-omnibox-entry");

        {
            let entry_c = entry.clone();
            let pop_c = site_popover.clone();
            copy_url_btn.connect_clicked(move |_| {
                let txt = entry_c.text().to_string();
                if !txt.trim().is_empty() {
                    if let Some(display) = gdk::Display::default() {
                        display.clipboard().set_text(&txt);
                    }
                }
                pop_c.popdown();
            });
        }

        // ---- Autocomplete Suggestions Popover ----
        let suggest_popover = Popover::builder()
            .autohide(false)
            .has_arrow(false)
            .can_focus(false)
            .build();
        suggest_popover.set_parent(&container);
        suggest_popover.set_position(gtk4::PositionType::Bottom);

        let suggest_box = GtkBox::new(Orientation::Vertical, 2);
        suggest_box.add_css_class("kestrel-suggest-list");
        suggest_popover.set_child(Some(&suggest_box));

        let zoom_btn = Button::with_label("100%");
        zoom_btn.add_css_class("kestrel-omnibox-zoom");
        zoom_btn.set_tooltip_text(Some("Reset page zoom (Ctrl+0)"));
        zoom_btn.set_visible(false);

        let star_icon = icons::svg_image(icons::STAR_OUTLINE, "non-starred-symbolic", 15);
        let star_btn = Button::new();
        star_btn.set_child(Some(&star_icon));
        star_btn.add_css_class("kestrel-omnibox-action");
        star_btn.set_tooltip_text(Some("Bookmark this page (Ctrl+D)"));

        let divider = Separator::new(Orientation::Vertical);
        divider.add_css_class("kestrel-omnibox-divider");

        container.append(&security_btn);
        container.append(&entry);
        container.append(&zoom_btn);
        container.append(&star_btn);
        container.append(&divider);
        container.append(adblock.widget());

        let programmatic = Rc::new(Cell::new(false));
        let suggest_urls: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let suggest_buttons: Rc<RefCell<Vec<Button>>> = Rc::new(RefCell::new(Vec::new()));
        let suggest_selected: Rc<Cell<Option<usize>>> = Rc::new(Cell::new(None));
        let activate_cb: Rc<RefCell<Option<ActivateCallback>>> = Rc::new(RefCell::new(None));
        let suggest_provider: Rc<RefCell<Option<SuggestionProvider>>> = Rc::new(RefCell::new(None));

        // ---- Entry Changed → Populate Instant Suggestions ----
        {
            let prog_c = programmatic.clone();
            let provider_c = suggest_provider.clone();
            let pop_c = suggest_popover.clone();
            let box_c = suggest_box.clone();
            let urls_c = suggest_urls.clone();
            let btns_c = suggest_buttons.clone();
            let sel_c = suggest_selected.clone();
            let act_c = activate_cb.clone();
            let entry_c = entry.clone();
            let container_c = container.clone();

            entry.connect_changed(move |e| {
                if prog_c.get() {
                    return;
                }
                let q = e.text().to_string();
                let trimmed = q.trim();
                if trimmed.is_empty() || !e.has_focus() {
                    pop_c.popdown();
                    urls_c.borrow_mut().clear();
                    btns_c.borrow_mut().clear();
                    sel_c.set(None);
                    return;
                }

                let hits = provider_c
                    .borrow()
                    .as_ref()
                    .map(|f| f(trimmed))
                    .unwrap_or_default();

                while let Some(child) = box_c.first_child() {
                    box_c.remove(&child);
                }
                urls_c.borrow_mut().clear();
                btns_c.borrow_mut().clear();
                sel_c.set(None);

                if hits.is_empty() {
                    pop_c.popdown();
                    return;
                }

                for (url, title, is_bm) in hits {
                    let row_btn = Button::new();
                    row_btn.add_css_class("kestrel-suggest-item");
                    row_btn.set_can_focus(false);

                    let row = GtkBox::new(Orientation::Horizontal, 9);
                    let icon = if is_bm {
                        let im = icons::svg_image(icons::STAR_FILLED, "starred-symbolic", 14);
                        im.add_css_class("kestrel-color-icon");
                        im
                    } else {
                        icons::svg_image(icons::HISTORY_ICON, "document-open-recent-symbolic", 14)
                    };
                    row.append(&icon);

                    let text_col = GtkBox::new(Orientation::Vertical, 1);
                    text_col.set_hexpand(true);
                    let display_title = if title.trim().is_empty() {
                        &url
                    } else {
                        &title
                    };
                    let title_lbl = Label::new(Some(display_title));
                    title_lbl.add_css_class("kestrel-suggest-title");
                    title_lbl.set_xalign(0.0);
                    title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                    title_lbl.set_max_width_chars(56);

                    let url_lbl = Label::new(Some(&url));
                    url_lbl.add_css_class("kestrel-suggest-url");
                    url_lbl.set_xalign(0.0);
                    url_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                    url_lbl.set_max_width_chars(64);

                    text_col.append(&title_lbl);
                    text_col.append(&url_lbl);
                    row.append(&text_col);
                    row_btn.set_child(Some(&row));

                    {
                        let url_click = url.clone();
                        let pop_click = pop_c.clone();
                        let prog_click = prog_c.clone();
                        let entry_click = entry_c.clone();
                        let act_click = act_c.clone();
                        row_btn.connect_clicked(move |_| {
                            pop_click.popdown();
                            prog_click.set(true);
                            entry_click.set_text(&url_click);
                            prog_click.set(false);
                            if let Some(cb) = act_click.borrow().as_ref() {
                                cb(&url_click);
                            }
                        });
                    }

                    box_c.append(&row_btn);
                    urls_c.borrow_mut().push(url);
                    btns_c.borrow_mut().push(row_btn);
                }

                let target_w = container_c.width().clamp(360, 760);
                pop_c.set_size_request(target_w, -1);
                pop_c.popup();
            });
        }

        // ---- Keyboard Up/Down/Escape in Omnibox ----
        {
            let key_ctrl = EventControllerKey::new();
            let pop_c = suggest_popover.clone();
            let urls_c = suggest_urls.clone();
            let btns_c = suggest_buttons.clone();
            let sel_c = suggest_selected.clone();
            let entry_c = entry.clone();
            let prog_c = programmatic.clone();
            key_ctrl.connect_key_pressed(move |_, keyval, _, _| {
                if !pop_c.is_visible() {
                    return glib::Propagation::Proceed;
                }
                let len = urls_c.borrow().len();
                if len == 0 {
                    return glib::Propagation::Proceed;
                }
                match keyval {
                    gdk::Key::Escape => {
                        pop_c.popdown();
                        sel_c.set(None);
                        return glib::Propagation::Stop;
                    }
                    gdk::Key::Down | gdk::Key::Up => {
                        let next = match (sel_c.get(), keyval == gdk::Key::Down) {
                            (None, true) => 0,
                            (None, false) => len - 1,
                            (Some(i), true) => (i + 1) % len,
                            (Some(i), false) => (i + len - 1) % len,
                        };
                        sel_c.set(Some(next));
                        for (idx, b) in btns_c.borrow().iter().enumerate() {
                            if idx == next {
                                b.add_css_class("selected");
                            } else {
                                b.remove_css_class("selected");
                            }
                        }
                        if let Some(u) = urls_c.borrow().get(next) {
                            prog_c.set(true);
                            entry_c.set_text(u);
                            entry_c.set_position(-1);
                            prog_c.set(false);
                        }
                        return glib::Propagation::Stop;
                    }
                    _ => {}
                }
                glib::Propagation::Proceed
            });
            entry.add_controller(key_ctrl);
        }

        // ---- Hide suggestions when focus leaves omnibox ----
        {
            let focus_ctrl = EventControllerFocus::new();
            let pop_c = suggest_popover.clone();
            let sel_c = suggest_selected.clone();
            focus_ctrl.connect_leave(move |_| {
                pop_c.popdown();
                sel_c.set(None);
            });
            entry.add_controller(focus_ctrl);
        }

        Self {
            container,
            security_btn,
            security_icon,
            site_status_lbl,
            site_detail_lbl,
            copy_url_btn,
            security_state: Cell::new(0),
            entry,
            zoom_btn,
            star_btn,
            star_icon,
            bookmarked: Cell::new(false),
            vi: Cell::new(false),
            programmatic,
            suggest_popover,
            suggest_selected,
            activate_cb,
            suggest_provider,
        }
    }

    pub fn on_activate<F: Fn(&str) + 'static>(&self, cb: F) {
        let cb_rc: ActivateCallback = Rc::new(cb);
        *self.activate_cb.borrow_mut() = Some(cb_rc.clone());
        let pop_c = self.suggest_popover.clone();
        let sel_c = self.suggest_selected.clone();
        self.entry.connect_activate(move |entry| {
            pop_c.popdown();
            sel_c.set(None);
            let text = entry.text().to_string();
            cb_rc(&text);
        });
    }

    pub fn on_query_suggestions<F: Fn(&str) -> Vec<(String, String, bool)> + 'static>(
        &self,
        provider: F,
    ) {
        *self.suggest_provider.borrow_mut() = Some(Rc::new(provider));
    }

    pub fn on_bookmark_toggle<F: Fn() + 'static>(&self, cb: F) {
        self.star_btn.connect_clicked(move |_| cb());
    }

    pub fn on_zoom_reset<F: Fn() + 'static>(&self, cb: F) {
        self.zoom_btn.connect_clicked(move |_| cb());
    }

    pub fn set_zoom_percent(&self, percent: u32) {
        if percent == 100 {
            self.zoom_btn.set_visible(false);
        } else {
            self.zoom_btn.set_label(&format!("{}%", percent));
            self.zoom_btn.set_visible(true);
        }
    }

    pub fn set_language(&self, vi: bool) {
        self.vi.set(vi);
        self.entry.set_placeholder_text(Some(if vi {
            "Tìm kiếm trên web hoặc nhập địa chỉ..."
        } else {
            "Search the web or enter address..."
        }));
        self.zoom_btn.set_tooltip_text(Some(if vi {
            "Đặt lại thu phóng 100% (Ctrl+0)"
        } else {
            "Reset page zoom (Ctrl+0)"
        }));
        self.security_btn.set_tooltip_text(Some(if vi {
            "Thông tin bảo mật & trang web"
        } else {
            "Site Security & Page Info"
        }));
        if let Some(row) = self.copy_url_btn.child().and_downcast::<GtkBox>() {
            if let Some(lbl) = row.last_child().and_downcast::<Label>() {
                lbl.set_text(if vi {
                    "Sao chép địa chỉ URL"
                } else {
                    "Copy Page URL"
                });
            }
        }
        let is_bm = self.bookmarked.get();
        self.star_btn.set_tooltip_text(Some(match (is_bm, vi) {
            (true, true) => "Xóa dấu trang (Ctrl+D)",
            (true, false) => "Remove bookmark (Ctrl+D)",
            (false, true) => "Lưu dấu trang (Ctrl+D)",
            (false, false) => "Bookmark this page (Ctrl+D)",
        }));
        let current = self.entry.text().to_string();
        self.security_state.set(0);
        self.update_security_indicator(&current);
    }

    pub fn set_text(&self, text: &str) {
        if self.entry.text().as_str() != text {
            self.programmatic.set(true);
            self.entry.set_text(text);
            self.programmatic.set(false);
        }
        self.suggest_popover.popdown();
        self.suggest_selected.set(None);
        self.update_security_indicator(text);
    }

    #[allow(dead_code)]
    pub fn text(&self) -> String {
        self.entry.text().to_string()
    }

    pub fn set_bookmarked(&self, is_bookmarked: bool) {
        if self.bookmarked.get() == is_bookmarked {
            return;
        }
        self.bookmarked.set(is_bookmarked);
        let vi = self.vi.get();
        if is_bookmarked {
            self.star_btn.add_css_class("bookmarked");
            self.star_icon.add_css_class("kestrel-color-icon");
            icons::set_image_svg(&self.star_icon, icons::STAR_FILLED, "starred-symbolic", 15);
            self.star_btn.set_tooltip_text(Some(if vi {
                "Xóa dấu trang (Ctrl+D)"
            } else {
                "Remove bookmark (Ctrl+D)"
            }));
        } else {
            self.star_btn.remove_css_class("bookmarked");
            self.star_icon.remove_css_class("kestrel-color-icon");
            icons::set_image_svg(
                &self.star_icon,
                icons::STAR_OUTLINE,
                "non-starred-symbolic",
                15,
            );
            self.star_btn.set_tooltip_text(Some(if vi {
                "Lưu dấu trang (Ctrl+D)"
            } else {
                "Bookmark this page (Ctrl+D)"
            }));
        }
    }

    #[allow(dead_code)]
    pub fn is_bookmarked(&self) -> bool {
        self.bookmarked.get()
    }

    fn update_security_indicator(&self, url: &str) {
        let u = url.trim().to_ascii_lowercase();
        let new_state = if u.starts_with("https://") {
            1
        } else if u.starts_with("http://") {
            2
        } else if u.starts_with("kestrel://") || u == "kestrel:" {
            3
        } else {
            4
        };

        let vi = self.vi.get();
        let host = url::Url::parse(url.trim())
            .ok()
            .and_then(|parsed| parsed.host_str().map(str::to_string))
            .unwrap_or_else(|| url.trim().to_string());

        match new_state {
            1 => {
                self.site_status_lbl.set_text(if vi {
                    "Kết nối an toàn (HTTPS)"
                } else {
                    "Connection is secure (HTTPS)"
                });
                self.site_detail_lbl.set_text(&if vi {
                    format!("Lưu lượng tới {} được mã hóa TLS.", host)
                } else {
                    format!("Traffic to {} is encrypted over TLS.", host)
                });
            }
            2 => {
                self.site_status_lbl.set_text(if vi {
                    "Kết nối không mã hóa (HTTP)"
                } else {
                    "Connection is not secure (HTTP)"
                });
                self.site_detail_lbl.set_text(&if vi {
                    format!(
                        "Không nên nhập mật khẩu hoặc dữ liệu nhạy cảm trên {}.",
                        host
                    )
                } else {
                    format!("Avoid entering passwords or sensitive data on {}.", host)
                });
            }
            3 => {
                self.site_status_lbl.set_text(if vi {
                    "Trang nội bộ Kestrel"
                } else {
                    "Kestrel Internal Page"
                });
                self.site_detail_lbl.set_text(if vi {
                    "Trang được dựng cục bộ, không gửi dữ liệu ra ngoài."
                } else {
                    "Rendered locally by Kestrel with zero telemetry."
                });
            }
            _ => {
                self.site_status_lbl.set_text(if vi {
                    "Tìm kiếm hoặc nhập địa chỉ"
                } else {
                    "Search or enter address"
                });
                self.site_detail_lbl.set_text(if vi {
                    "Nhập tên miền, URL hoặc từ khóa tìm kiếm."
                } else {
                    "Type a domain, URL, or search query."
                });
            }
        }

        if self.security_state.get() == new_state {
            return;
        }
        self.security_state.set(new_state);

        match new_state {
            1 => {
                self.security_icon.add_css_class("kestrel-color-icon");
                icons::set_image_svg(
                    &self.security_icon,
                    icons::LOCK_SECURE,
                    "channel-secure-symbolic",
                    14,
                );
            }
            2 => {
                self.security_icon.add_css_class("kestrel-color-icon");
                icons::set_image_svg(
                    &self.security_icon,
                    icons::INFO_INSECURE,
                    "dialog-warning-symbolic",
                    14,
                );
            }
            3 => {
                self.security_icon.add_css_class("kestrel-color-icon");
                icons::set_image_svg(
                    &self.security_icon,
                    icons::KESTREL_BADGE,
                    "web-browser-symbolic",
                    15,
                );
            }
            _ => {
                self.security_icon.remove_css_class("kestrel-color-icon");
                icons::set_image_svg(
                    &self.security_icon,
                    icons::SEARCH_ICON,
                    "system-search-symbolic",
                    14,
                );
            }
        }
    }

    pub fn focus_and_select(&self) {
        self.entry.grab_focus();
        self.entry.select_region(0, -1);
    }

    pub fn widget(&self) -> &GtkBox {
        &self.container
    }
}

impl Drop for Omnibox {
    fn drop(&mut self) {
        if self.suggest_popover.parent().is_some() {
            self.suggest_popover.unparent();
        }
    }
}
