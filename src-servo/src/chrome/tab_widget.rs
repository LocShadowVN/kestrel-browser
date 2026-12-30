// src-servo/src/chrome/tab_widget.rs
#![forbid(unsafe_code)]
//! Tab widget — thân tab (click để activate), nút X SVG, middle-click để đóng,
//! hiển thị favicon thực từ trang web / logo Kestrel Falcon, và menu chuột phải (Context Menu).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::gdk;
use gtk4::prelude::*;
use gtk4::{
    Box as GtkBox, Button, EventSequenceState, GestureClick, Image, Label, Orientation, Popover,
    Separator,
};

use crate::chrome::icons;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabContextAction {
    NewTab,
    Reload(u64),
    Duplicate(u64),
    Close(u64),
    CloseOthers(u64),
    CloseRight(u64),
    ReopenClosed,
}

pub struct TabWidget {
    container: GtkBox,
    favicon: Image,
    label: Label,
    close_button: Button,
    custom_favicon: RefCell<Option<gdk::MemoryTexture>>,
    is_loading: Cell<bool>,
    is_internal: Cell<bool>,
    vi: Rc<Cell<bool>>,
}

impl TabWidget {
    pub fn new<FA, FC, FX>(
        tab_id: u64,
        title: &str,
        initial_vi: bool,
        on_activate: FA,
        on_close: FC,
        on_context: FX,
    ) -> Rc<Self>
    where
        FA: Fn() + 'static,
        FC: Fn() + 'static,
        FX: Fn(TabContextAction) + 'static,
    {
        let on_close = Rc::new(on_close);
        let on_context = Rc::new(on_context);
        let vi = Rc::new(Cell::new(initial_vi));

        let container = GtkBox::new(Orientation::Horizontal, 0);
        container.add_css_class("kestrel-tab");
        container.set_size_request(148, -1);
        container.set_hexpand(false);
        container.set_vexpand(false);

        let body = Button::new();
        body.add_css_class("kestrel-tab-body");
        body.set_hexpand(true);
        body.set_vexpand(false);

        let favicon = icons::svg_image(icons::KESTREL_LOGO_COLOR, "web-browser-symbolic", 15);
        favicon.add_css_class("kestrel-tab-favicon");
        favicon.add_css_class("kestrel-color-icon");

        let label = Label::new(Some(title));
        label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        label.set_width_chars(10);
        label.set_max_width_chars(18);
        label.set_single_line_mode(true);
        label.set_hexpand(true);
        label.set_xalign(0.0);
        label.add_css_class("kestrel-tab-label");

        let body_content = GtkBox::new(Orientation::Horizontal, 7);
        body_content.append(&favicon);
        body_content.append(&label);
        body.set_child(Some(&body_content));
        body.connect_clicked(move |_| on_activate());

        let close_button = icons::svg_button(
            icons::CLOSE,
            "window-close-symbolic",
            13,
            if initial_vi {
                "Đóng tab (Ctrl+W)"
            } else {
                "Close tab (Ctrl+W)"
            },
        );
        close_button.add_css_class("kestrel-tab-close");
        close_button.set_vexpand(false);
        {
            let on_close_c = on_close.clone();
            close_button.connect_clicked(move |_| on_close_c());
        }

        // Middle-click (button 2) to close tab
        let middle_click = GestureClick::new();
        middle_click.set_button(2);
        {
            let on_close_c = on_close.clone();
            middle_click.connect_released(move |gesture, _n_press, _x, _y| {
                gesture.set_state(EventSequenceState::Claimed);
                on_close_c();
            });
        }
        container.add_controller(middle_click);

        // Right-click (button 3) tab context menu
        let right_click = GestureClick::new();
        right_click.set_button(3);
        {
            let container_c = container.clone();
            let on_ctx_c = on_context.clone();
            let vi_c = vi.clone();
            right_click.connect_released(move |gesture, _n_press, x, y| {
                gesture.set_state(EventSequenceState::Claimed);
                show_tab_context_menu(&container_c, x, y, tab_id, vi_c.get(), on_ctx_c.clone());
            });
        }
        container.add_controller(right_click);

        container.append(&body);
        container.append(&close_button);

        Rc::new(Self {
            container,
            favicon,
            label,
            close_button,
            custom_favicon: RefCell::new(None),
            is_loading: Cell::new(false),
            is_internal: Cell::new(true),
            vi,
        })
    }

    pub fn set_language(&self, vi: bool) {
        self.vi.set(vi);
        self.close_button.set_tooltip_text(Some(if vi {
            "Đóng tab (Ctrl+W)"
        } else {
            "Close tab (Ctrl+W)"
        }));
    }

    pub fn set_title(&self, title: &str) {
        let t = if title.trim().is_empty() {
            if self.vi.get() {
                "Tab mới"
            } else {
                "New Tab"
            }
        } else {
            title
        };
        self.label.set_text(t);
        self.container.set_tooltip_text(Some(t));
    }

    fn render_current_icon(&self) {
        if self.is_loading.get() {
            self.favicon.add_css_class("kestrel-color-icon");
            icons::set_image_svg(
                &self.favicon,
                icons::SPINNER_LOADING,
                "content-loading-symbolic",
                15,
            );
            return;
        }
        if self.is_internal.get() {
            self.favicon.add_css_class("kestrel-color-icon");
            icons::set_image_svg(
                &self.favicon,
                icons::KESTREL_LOGO_COLOR,
                "web-browser-symbolic",
                15,
            );
            return;
        }
        if let Some(tex) = self.custom_favicon.borrow().as_ref() {
            self.favicon.add_css_class("kestrel-color-icon");
            icons::set_image_texture(&self.favicon, tex, 15);
            return;
        }
        self.favicon.remove_css_class("kestrel-color-icon");
        icons::set_image_svg(&self.favicon, icons::GLOBE, "text-x-generic-symbolic", 15);
    }

    pub fn set_favicon_texture(&self, texture: &gdk::MemoryTexture) {
        *self.custom_favicon.borrow_mut() = Some(texture.clone());
        self.is_internal.set(false);
        self.render_current_icon();
    }

    pub fn clear_favicon_texture(&self, is_internal: bool) {
        *self.custom_favicon.borrow_mut() = None;
        self.is_internal.set(is_internal);
        self.render_current_icon();
    }

    #[allow(dead_code)]
    pub fn set_favicon(&self, icon_name: &str) {
        let is_internal = icon_name == "web-browser-symbolic";
        self.is_internal.set(is_internal);
        if is_internal {
            *self.custom_favicon.borrow_mut() = None;
        }
        self.render_current_icon();
    }

    pub fn set_loading(&self, loading: bool, is_internal: bool) {
        self.is_loading.set(loading);
        self.is_internal.set(is_internal);
        self.render_current_icon();
    }

    pub fn set_active(&self, active: bool) {
        if active {
            self.container.add_css_class("active");
        } else {
            self.container.remove_css_class("active");
        }
    }

    pub fn widget(&self) -> &GtkBox {
        &self.container
    }

    #[allow(dead_code)]
    pub fn close_button(&self) -> &Button {
        &self.close_button
    }
}

fn show_tab_context_menu(
    parent: &GtkBox,
    x: f64,
    y: f64,
    tab_id: u64,
    vi: bool,
    on_action: Rc<dyn Fn(TabContextAction)>,
) {
    let popover = Popover::builder().autohide(true).has_arrow(false).build();
    popover.set_parent(parent);
    let rect = gdk::Rectangle::new(x.round() as i32, y.round() as i32, 1, 1);
    popover.set_pointing_to(Some(&rect));

    let menu = GtkBox::new(Orientation::Vertical, 2);
    menu.add_css_class("kestrel-menu");

    let add_item = |label: &str, action: TabContextAction| {
        let btn = Button::with_label(label);
        btn.add_css_class("kestrel-menu-item");
        if let Some(lbl) = btn.child().and_downcast::<Label>() {
            lbl.set_xalign(0.0);
        }
        let pop_c = popover.clone();
        let on_c = on_action.clone();
        btn.connect_clicked(move |_| {
            pop_c.popdown();
            on_c(action);
        });
        menu.append(&btn);
    };

    add_item(
        if vi { "Mở tab mới" } else { "New Tab" },
        TabContextAction::NewTab,
    );
    add_item(
        if vi { "Tải lại tab" } else { "Reload Tab" },
        TabContextAction::Reload(tab_id),
    );
    add_item(
        if vi {
            "Nhân đôi tab"
        } else {
            "Duplicate Tab"
        },
        TabContextAction::Duplicate(tab_id),
    );

    let sep = Separator::new(Orientation::Horizontal);
    sep.add_css_class("kestrel-menu-separator");
    menu.append(&sep);

    add_item(
        if vi { "Đóng tab" } else { "Close Tab" },
        TabContextAction::Close(tab_id),
    );
    add_item(
        if vi {
            "Đóng các tab khác"
        } else {
            "Close Other Tabs"
        },
        TabContextAction::CloseOthers(tab_id),
    );
    add_item(
        if vi {
            "Đóng các tab bên phải"
        } else {
            "Close Tabs to the Right"
        },
        TabContextAction::CloseRight(tab_id),
    );

    let sep2 = Separator::new(Orientation::Horizontal);
    sep2.add_css_class("kestrel-menu-separator");
    menu.append(&sep2);

    add_item(
        if vi {
            "Mở lại tab vừa đóng"
        } else {
            "Reopen Closed Tab"
        },
        TabContextAction::ReopenClosed,
    );

    popover.set_child(Some(&menu));
    let pop_clean = popover.clone();
    popover.connect_closed(move |_| {
        pop_clean.unparent();
    });
    popover.popup();
}
