// src-servo/src/chrome/adblock_button.rs
#![forbid(unsafe_code)]
//! Adblock button (Kestrel Shields) — Tích hợp trực tiếp bên trong thanh Omnibox,
//! tự ẩn huy hiệu số khi = 0 và hỗ trợ song ngữ EN / VI.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Image, Label, MenuButton, Orientation, Popover, ToggleButton};

use crate::chrome::icons;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdblockLevel {
    Off,
    Standard,
    Aggressive,
}

impl AdblockLevel {
    pub fn label(self, vi: bool) -> &'static str {
        match (self, vi) {
            (Self::Off, false) => "Off (Shields Down)",
            (Self::Off, true) => "Tắt (Shields Off)",
            (Self::Standard, false) => "Standard",
            (Self::Standard, true) => "Tiêu chuẩn",
            (Self::Aggressive, false) => "Aggressive",
            (Self::Aggressive, true) => "Mạnh (Khuyên dùng)",
        }
    }

    pub fn description(self, vi: bool) -> &'static str {
        match (self, vi) {
            (Self::Off, false) => "No network or cosmetic filtering",
            (Self::Off, true) => "Không chặn quảng cáo hay tracker",
            (Self::Standard, false) => "EasyList + EasyPrivacy",
            (Self::Standard, true) => "EasyList + EasyPrivacy",
            (Self::Aggressive, false) => "Standard + Fanboy's Annoyances",
            (Self::Aggressive, true) => "Tiêu chuẩn + Fanboy's Annoyances",
        }
    }

    pub fn svg(self) -> &'static str {
        match self {
            Self::Off => icons::SHIELD_OFF,
            Self::Standard => icons::SHIELD_STANDARD,
            Self::Aggressive => icons::SHIELD_AGGRESSIVE,
        }
    }

    pub fn fallback_icon(self) -> &'static str {
        match self {
            Self::Off => "security-low-symbolic",
            Self::Standard => "security-medium-symbolic",
            Self::Aggressive => "security-high-symbolic",
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Standard,
            2 => Self::Aggressive,
            _ => Self::Off,
        }
    }

    pub fn as_u8(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::Standard => 1,
            Self::Aggressive => 2,
        }
    }
}

pub struct AdblockButton {
    container: MenuButton,
    icon_img: Image,
    badge_label: Label,
    popover_stat_num: Label,
    stat_desc: Label,
    section_title: Label,
    last_tab_blocked: Cell<u32>,
    last_total_blocked: Cell<u64>,
    vi: Cell<bool>,
    #[allow(dead_code)]
    popover: Popover,
    current: Rc<Cell<AdblockLevel>>,
    toggles: Rc<RefCell<Vec<(AdblockLevel, ToggleButton, Label)>>>,
}

impl AdblockButton {
    pub fn new<F>(initial: AdblockLevel, on_change: F) -> Self
    where
        F: Fn(u8) + 'static,
    {
        let container = MenuButton::new();
        container.set_tooltip_text(Some("Kestrel Shields — Ad & Tracker Blocking"));
        container.add_css_class("kestrel-omnibox-shield");
        if initial == AdblockLevel::Off {
            container.add_css_class("shield-off");
        }

        let btn_content = GtkBox::new(Orientation::Horizontal, 4);
        let icon_img = icons::svg_image(initial.svg(), initial.fallback_icon(), 16);
        if initial != AdblockLevel::Off {
            icon_img.add_css_class("kestrel-color-icon");
        }
        let badge_label = Label::new(Some("0"));
        badge_label.add_css_class("kestrel-shield-count");
        badge_label.set_visible(false);
        btn_content.append(&icon_img);
        btn_content.append(&badge_label);
        container.set_child(Some(&btn_content));

        let current = Rc::new(Cell::new(initial));
        let on_change: Rc<dyn Fn(u8)> = Rc::new(on_change);

        let popover = Popover::new();
        popover.set_has_arrow(false);

        let menu = GtkBox::new(Orientation::Vertical, 0);
        menu.add_css_class("kestrel-menu");
        menu.add_css_class("kestrel-shield-popover");

        let header = GtkBox::new(Orientation::Vertical, 2);
        header.add_css_class("kestrel-shield-header");
        let popover_stat_num = Label::new(Some("0 (0 session total)"));
        popover_stat_num.add_css_class("kestrel-shield-stat-num");
        popover_stat_num.set_xalign(0.0);
        let stat_desc = Label::new(Some("Ads & trackers blocked on this page"));
        stat_desc.add_css_class("kestrel-shield-stat-label");
        stat_desc.set_xalign(0.0);
        header.append(&popover_stat_num);
        header.append(&stat_desc);
        menu.append(&header);

        let section_title = Label::new(Some("Shields Protection Level"));
        section_title.add_css_class("kestrel-menu-title");
        section_title.set_xalign(0.0);
        menu.append(&section_title);

        let toggles: Rc<RefCell<Vec<(AdblockLevel, ToggleButton, Label)>>> =
            Rc::new(RefCell::new(Vec::new()));
        let mut first_toggle: Option<ToggleButton> = None;

        for level in [
            AdblockLevel::Off,
            AdblockLevel::Standard,
            AdblockLevel::Aggressive,
        ] {
            let btn = ToggleButton::with_label(level.label(false));
            btn.add_css_class("kestrel-menu-item");
            btn.set_active(level == initial);

            if let Some(first) = &first_toggle {
                btn.set_group(Some(first));
            } else {
                first_toggle = Some(btn.clone());
            }

            let current_c = current.clone();
            let on_change_c = on_change.clone();
            let popover_c = popover.clone();
            let container_c = container.clone();
            let icon_img_c = icon_img.clone();
            btn.connect_toggled(move |b| {
                if b.is_active() && current_c.get() != level {
                    current_c.set(level);
                    icons::set_image_svg(&icon_img_c, level.svg(), level.fallback_icon(), 16);
                    if level == AdblockLevel::Off {
                        container_c.add_css_class("shield-off");
                        icon_img_c.remove_css_class("kestrel-color-icon");
                    } else {
                        container_c.remove_css_class("shield-off");
                        icon_img_c.add_css_class("kestrel-color-icon");
                    }
                    (on_change_c)(level.as_u8());
                    popover_c.popdown();
                }
            });

            menu.append(&btn);

            let desc = Label::new(Some(level.description(false)));
            desc.add_css_class("kestrel-menu-desc");
            desc.set_xalign(0.0);
            menu.append(&desc);

            toggles.borrow_mut().push((level, btn, desc));
        }

        popover.set_child(Some(&menu));
        container.set_popover(Some(&popover));

        Self {
            container,
            icon_img,
            badge_label,
            popover_stat_num,
            stat_desc,
            section_title,
            last_tab_blocked: Cell::new(u32::MAX),
            last_total_blocked: Cell::new(u64::MAX),
            vi: Cell::new(false),
            popover,
            current,
            toggles,
        }
    }

    pub fn widget(&self) -> &MenuButton {
        &self.container
    }

    pub fn set_language(&self, vi: bool) {
        self.vi.set(vi);
        self.container.set_tooltip_text(Some(if vi {
            "Kestrel Shields — Chặn quảng cáo & trình theo dõi"
        } else {
            "Kestrel Shields — Ad & Tracker Blocking"
        }));
        self.stat_desc.set_text(if vi {
            "Quảng cáo & tracker đã chặn trên trang này"
        } else {
            "Ads & trackers blocked on this page"
        });
        self.section_title.set_text(if vi {
            "Cấp độ bảo vệ Shields"
        } else {
            "Shields Protection Level"
        });
        for (lv, btn, desc) in self.toggles.borrow().iter() {
            btn.set_label(lv.label(vi));
            desc.set_text(lv.description(vi));
        }
        let tab = self.last_tab_blocked.get();
        let total = self.last_total_blocked.get();
        if tab != u32::MAX {
            self.update_stat_label(tab, total);
        }
    }

    pub fn set_level(&self, level: u8) {
        let l = AdblockLevel::from_u8(level);
        self.current.set(l);
        icons::set_image_svg(&self.icon_img, l.svg(), l.fallback_icon(), 16);
        if l == AdblockLevel::Off {
            self.container.add_css_class("shield-off");
            self.icon_img.remove_css_class("kestrel-color-icon");
        } else {
            self.container.remove_css_class("shield-off");
            self.icon_img.add_css_class("kestrel-color-icon");
        }
        for (lv, btn, _) in self.toggles.borrow().iter() {
            if btn.is_active() != (*lv == l) {
                btn.set_active(*lv == l);
            }
        }
    }

    fn update_stat_label(&self, tab_blocked: u32, total_blocked: u64) {
        let txt = if self.vi.get() {
            format!("{} (tổng {} phiên này)", tab_blocked, total_blocked)
        } else {
            format!("{} ({} session total)", tab_blocked, total_blocked)
        };
        self.popover_stat_num.set_text(&txt);
    }

    pub fn set_blocked_count(&self, tab_blocked: u32, total_blocked: u64) {
        if self.last_tab_blocked.get() == tab_blocked
            && self.last_total_blocked.get() == total_blocked
        {
            return;
        }
        self.last_tab_blocked.set(tab_blocked);
        self.last_total_blocked.set(total_blocked);

        if tab_blocked == 0 {
            self.badge_label.set_visible(false);
        } else {
            let compact = if tab_blocked > 999 {
                "999+".to_string()
            } else {
                tab_blocked.to_string()
            };
            self.badge_label.set_text(&compact);
            self.badge_label.set_visible(true);
        }
        self.update_stat_label(tab_blocked, total_blocked);
    }

    #[allow(dead_code)]
    pub fn current_level(&self) -> AdblockLevel {
        self.current.get()
    }
}
