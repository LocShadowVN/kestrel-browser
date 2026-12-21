// src-servo/src/chrome/window.rs
#![forbid(unsafe_code)]
//! MainWindow — layout: tab strip → toolbar (with Bookmarks Bar & Find Bar) → overlay(content + status pill).
//! Kiến trúc `Rc<BrowserCtx>` gọn gàng, loại bỏ hoàn toàn nguy cơ `RefCell` double-borrow
//! và đồng bộ tức thì Favicon thực, Dark/Light `prefers-color-scheme`, Autocomplete,
//! Tab Context Menu, Session Restore, Find in Page, Page Zoom, và Fullscreen HTML5.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, EventControllerKey, Label, Orientation,
    Overlay, PropagationPhase,
};

use servo_gtk::user_content::{UserContentManager, UserScript};
use servo_gtk::{LoadEvent, WebView};

use crate::chrome::tab_widget::TabContextAction;
use crate::chrome::tabbar::TabBar;
use crate::chrome::toolbar::Toolbar;
use crate::engine::navigation;
use crate::internal_pages::{self, Page};
use crate::storage::database::Database;
use crate::util::config::Config;

const MAX_CLOSED_TABS: usize = 25;

/// Giải mã JSON an toàn kể cả khi chuỗi bị bọc 2 lớp (`"\"{\\\"action\\\":...}\""`).
fn parse_ipc_json(body: &str) -> Option<serde_json::Value> {
    let first = serde_json::from_str::<serde_json::Value>(body).ok()?;
    if let serde_json::Value::String(inner) = first {
        serde_json::from_str::<serde_json::Value>(&inner).ok()
    } else {
        Some(first)
    }
}

#[derive(Clone)]
struct TabEntry {
    tab_id: u64,
    webview: WebView,
    logical_url: Rc<RefCell<String>>,
    title: Rc<RefCell<String>>,
    blocked_count: Rc<Cell<u32>>,
    loading: Rc<Cell<bool>>,
    blob_synced_level: Rc<Cell<u8>>,
    zoom_percent: Rc<Cell<u32>>,
    nav_history: Rc<RefCell<Vec<String>>>,
    nav_index: Rc<Cell<usize>>,
    traversing_history: Rc<Cell<bool>>,
    #[allow(dead_code)]
    ucm: UserContentManager,
}

impl TabEntry {
    fn can_go_back(&self) -> bool {
        self.nav_index.get() > 0
    }

    fn can_go_forward(&self) -> bool {
        let len = self.nav_history.borrow().len();
        len > 0 && self.nav_index.get() + 1 < len
    }

    fn record_navigation(&self, url: &str) {
        let clean = url.trim();
        if clean.is_empty() || clean.starts_with("data:") {
            return;
        }
        let mut hist = self.nav_history.borrow_mut();
        let idx = self.nav_index.get();
        if let Some(current) = hist.get(idx) {
            if current.trim_end_matches('/') == clean.trim_end_matches('/') {
                if current != clean {
                    hist[idx] = clean.to_string();
                }
                return;
            }
        }
        if idx + 1 < hist.len() {
            hist.truncate(idx + 1);
        }
        hist.push(clean.to_string());
        self.nav_index.set(hist.len() - 1);
    }

    fn update_current_history_entry(&self, url: &str) {
        let clean = url.trim();
        if clean.is_empty() || clean.starts_with("data:") {
            return;
        }
        let mut hist = self.nav_history.borrow_mut();
        let idx = self.nav_index.get();
        if let Some(slot) = hist.get_mut(idx) {
            *slot = clean.to_string();
        }
    }
}

struct BrowserCtx {
    window: ApplicationWindow,
    tabs: RefCell<Vec<TabEntry>>,
    closed_tabs: RefCell<Vec<String>>,
    active_tab_id: Cell<u64>,
    total_blocked: Cell<u64>,
    tabbar: Rc<TabBar>,
    toolbar: Rc<Toolbar>,
    status_pill: Label,
    db: Rc<Database>,
    config: Rc<Config>,
}

impl BrowserCtx {
    fn find_tab(&self, tab_id: u64) -> Option<TabEntry> {
        self.tabs
            .borrow()
            .iter()
            .find(|t| t.tab_id == tab_id)
            .cloned()
    }

    fn active_tab(&self) -> Option<TabEntry> {
        self.find_tab(self.active_tab_id.get())
    }

    fn set_status_text(&self, text: &str) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            self.status_pill.set_visible(false);
            self.status_pill.set_text("");
        } else {
            self.status_pill.set_text(trimmed);
            self.status_pill.set_visible(true);
        }
    }

    fn set_window_chrome_fullscreen(&self, html_fullscreen: bool) {
        self.tabbar.strip_widget().set_visible(!html_fullscreen);
        self.toolbar.widget().set_visible(!html_fullscreen);
        if html_fullscreen {
            self.window.fullscreen();
        } else {
            self.window.unfullscreen();
        }
    }

    fn toggle_window_fullscreen(&self) {
        if self.window.is_fullscreen() {
            self.tabbar.strip_widget().set_visible(true);
            self.toolbar.widget().set_visible(true);
            self.window.unfullscreen();
        } else {
            self.window.fullscreen();
        }
    }

    fn apply_theme_everywhere(&self, dark: bool) {
        apply_window_theme(&self.window, dark);
        let dark_js = if dark { "true" } else { "false" };
        let html_cls = if dark { "dark" } else { "light" };
        let tabs_snapshot: Vec<TabEntry> = self.tabs.borrow().clone();
        for tab in tabs_snapshot {
            tab.webview.set_dark_theme(dark);
            let cur = tab.logical_url.borrow().clone();
            if internal_pages::is_internal(&cur) {
                let js = format!(
                    "window.__kestrelDarkTheme = {dark_js}; document.documentElement.className = '{html_cls}';"
                );
                tab.webview.evaluate_javascript(&js);
            } else {
                let js = format!("window.__kestrelDarkTheme = {dark_js};");
                tab.webview.evaluate_javascript(&js);
            }
        }
    }

    fn apply_language_everywhere(&self, lang: &str) {
        let vi = lang == "vi";
        self.toolbar.set_language(vi);
        self.tabbar.set_language(vi);
        self.refresh_bookmarks_ui();
    }

    fn sync_adblock_to_all_tabs(&self, level: u8) {
        let maybe_blob = crate::adblock_rules::try_get_blob_with_actual_level(level);
        let js_sync = format!("window.__kestrelShieldsLevel = {};", level);
        let tabs_snapshot: Vec<TabEntry> = self.tabs.borrow().clone();
        for tab in tabs_snapshot {
            tab.webview.evaluate_javascript(&js_sync);
            let cur = tab.logical_url.borrow().clone();
            if !internal_pages::is_internal(&cur) {
                tab.webview.set_adblock_level(level as i32);
                if level > 0 {
                    if let Some((blob, actual_level)) = maybe_blob {
                        if !blob.is_empty() && tab.blob_synced_level.get() != actual_level {
                            tab.webview.set_adblock_blob(blob.to_vec());
                            tab.blob_synced_level.set(actual_level);
                        }
                    }
                } else {
                    tab.blob_synced_level.set(0);
                }
            }
        }
    }

    fn refresh_bookmarks_ui(&self) {
        let items: Vec<(String, String)> = self
            .db
            .fetch_bookmarks()
            .unwrap_or_default()
            .into_iter()
            .map(|b| (b.url, b.title))
            .collect();
        self.toolbar.refresh_bookmarks_bar(&items);

        if let Some(tab) = self.active_tab() {
            let url = effective_display_url(&tab);
            self.toolbar
                .omnibox()
                .set_bookmarked(self.db.is_bookmarked(&url));
        }
    }

    fn toggle_bookmarks_bar(&self) {
        let next = !self.config.show_bookmarks_bar();
        let _ = self.config.set_show_bookmarks_bar(next);
        self.toolbar.set_bookmarks_bar_visible(next);
        if next {
            self.refresh_bookmarks_ui();
        }
    }

    fn apply_tab_zoom(&self, tab: &TabEntry, percent: u32, is_active: bool) {
        let clamped = percent.clamp(30, 300);
        tab.zoom_percent.set(clamped);
        let factor = (clamped as f64) / 100.0;
        tab.webview.set_zoom_level(factor);
        let js =
            format!("if (window.__kestrelSetZoom) {{ window.__kestrelSetZoom({factor:.2}); }}");
        tab.webview.evaluate_javascript(&js);
        if is_active {
            self.toolbar.set_zoom_percent(clamped);
        }
    }

    fn sync_chrome_for_tab(&self, tab: &TabEntry) {
        let display_url = effective_display_url(tab);
        self.toolbar.omnibox().set_text(&display_url);
        self.toolbar
            .omnibox()
            .set_bookmarked(self.db.is_bookmarked(&display_url));
        self.toolbar.set_zoom_percent(tab.zoom_percent.get());
        self.toolbar
            .adblock()
            .set_blocked_count(tab.blocked_count.get(), self.total_blocked.get());
        self.toolbar.set_loading(tab.loading.get());
        self.toolbar
            .set_nav_state(tab.can_go_back(), tab.can_go_forward());
        self.set_status_text("");

        let title = tab.title.borrow().clone();
        if title.trim().is_empty() {
            self.window.set_title(Some("Kestrel Browser"));
        } else {
            self.window
                .set_title(Some(&format!("{} — Kestrel Browser", title)));
        }
    }

    fn set_tab_and_window_title(&self, tab: &TabEntry, title: &str, is_active: bool) {
        *tab.title.borrow_mut() = title.to_string();
        self.tabbar.set_tab_title(tab.tab_id, title);
        if is_active {
            self.window
                .set_title(Some(&format!("{} — Kestrel Browser", title)));
        }
    }

    fn save_current_session(&self) {
        if !self.config.restore_session() {
            let _ = self.db.clear_session_tabs();
            return;
        }
        let active_id = self.active_tab_id.get();
        let ordered_ids = self.tabbar.tab_ids_in_order();
        let mut list = Vec::with_capacity(ordered_ids.len());
        for id in ordered_ids {
            if let Some(t) = self.find_tab(id) {
                let u = t.logical_url.borrow().clone();
                let url = if u.trim().is_empty() || u == "about:blank" {
                    "kestrel://home".to_string()
                } else {
                    u
                };
                let title = t.title.borrow().clone();
                list.push((url, title, t.tab_id == active_id));
            }
        }
        if let Err(e) = self.db.save_session_tabs(&list) {
            log::warn!("Failed to save session tabs: {e}");
        }
    }

    fn navigate_tab(&self, tab: &TabEntry, url: &str, is_active: bool, push_history: bool) {
        let clean_url = if let Some(q) = internal_pages::query_string(url) {
            if internal_pages::classify(url) == Some(Page::Settings) {
                self.apply_settings_query(q);
                "kestrel://settings"
            } else {
                url
            }
        } else if url.trim().is_empty() || url.trim() == "about:blank" {
            "kestrel://home"
        } else {
            url
        };

        *tab.logical_url.borrow_mut() = clean_url.to_string();
        tab.blocked_count.set(0);

        if push_history {
            tab.traversing_history.set(false);
            tab.record_navigation(clean_url);
        }

        if is_active {
            self.toolbar.omnibox().set_text(clean_url);
            self.toolbar
                .omnibox()
                .set_bookmarked(self.db.is_bookmarked(clean_url));
            self.toolbar
                .adblock()
                .set_blocked_count(0, self.total_blocked.get());
            self.toolbar
                .set_nav_state(tab.can_go_back(), tab.can_go_forward());
            self.set_status_text("");
        }

        let is_internal = internal_pages::is_internal(clean_url);
        self.tabbar
            .clear_tab_favicon_texture(tab.tab_id, is_internal);

        let lang = self.config.language();
        let dark = self.config.dark_theme();
        let vi = lang == "vi";

        match internal_pages::classify(clean_url) {
            Some(Page::Home) => {
                let top_bm: Vec<(String, String)> = self
                    .db
                    .fetch_bookmarks()
                    .unwrap_or_default()
                    .into_iter()
                    .take(6)
                    .map(|b| (b.url, b.title))
                    .collect();
                let html = internal_pages::home::render_dashboard(
                    &lang,
                    dark,
                    self.db.bookmark_count(),
                    self.db.history_count(),
                    self.config.adblock_level(),
                    self.total_blocked.get(),
                    &self.config.search_engine(),
                    &top_bm,
                );
                tab.webview.load_html(&html, None);
                self.set_tab_and_window_title(
                    tab,
                    if vi { "Tab mới" } else { "New Tab" },
                    is_active,
                );
            }
            Some(Page::About) => {
                let html = internal_pages::about::render(&lang, dark);
                tab.webview.load_html(&html, None);
                self.set_tab_and_window_title(
                    tab,
                    if vi {
                        "Giới thiệu Kestrel"
                    } else {
                        "About Kestrel"
                    },
                    is_active,
                );
            }
            Some(Page::Settings) => {
                let html = internal_pages::settings::render_full(
                    &lang,
                    &self.config.homepage(),
                    &self.config.search_engine(),
                    dark,
                    self.config.adblock_level(),
                    &self.config.user_agent(),
                    self.config.restore_session(),
                    self.config.show_bookmarks_bar(),
                );
                tab.webview.load_html(&html, None);
                self.set_tab_and_window_title(
                    tab,
                    if vi { "Cài đặt" } else { "Settings" },
                    is_active,
                );
            }
            Some(Page::History) => {
                let records = self
                    .db
                    .fetch_history(300)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|r| (r.id.unwrap_or(0), r.url, r.title, r.timestamp))
                    .collect::<Vec<_>>();
                let html = internal_pages::history::render(&records, &lang, dark);
                tab.webview.load_html(&html, None);
                self.set_tab_and_window_title(
                    tab,
                    if vi { "Lịch sử" } else { "History" },
                    is_active,
                );
            }
            Some(Page::Bookmarks) => {
                let records = self
                    .db
                    .fetch_bookmarks()
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|r| r.id.map(|id| (id, r.url, r.title)))
                    .collect::<Vec<_>>();
                let html = internal_pages::bookmarks::render(&records, &lang, dark);
                tab.webview.load_html(&html, None);
                self.set_tab_and_window_title(
                    tab,
                    if vi { "Dấu trang" } else { "Bookmarks" },
                    is_active,
                );
            }
            None => {
                let lv = self.config.adblock_level();
                tab.webview.set_adblock_level(lv as i32);
                if lv > 0 {
                    if let Some((blob, actual_level)) =
                        crate::adblock_rules::try_get_blob_with_actual_level(lv)
                    {
                        if !blob.is_empty() && tab.blob_synced_level.get() != actual_level {
                            tab.webview.set_adblock_blob(blob.to_vec());
                            tab.blob_synced_level.set(actual_level);
                        }
                    }
                }
                tab.webview.load_url(clean_url);
            }
        }
    }

    fn step_tab_history(&self, tab: &TabEntry, delta: isize) {
        let target_url = {
            let hist = tab.nav_history.borrow();
            if hist.is_empty() {
                return;
            }
            let cur = tab.nav_index.get() as isize;
            let next = cur + delta;
            if next < 0 || (next as usize) >= hist.len() {
                return;
            }
            let next_idx = next as usize;
            tab.nav_index.set(next_idx);
            hist[next_idx].clone()
        };

        tab.traversing_history.set(true);
        self.toolbar
            .set_nav_state(tab.can_go_back(), tab.can_go_forward());
        let is_active = self.active_tab_id.get() == tab.tab_id;
        self.navigate_tab(tab, &target_url, is_active, false);
    }

    fn reload_or_stop_tab(&self, tab: &TabEntry) {
        let is_active = self.active_tab_id.get() == tab.tab_id;
        let current_url = tab.logical_url.borrow().clone();
        let is_internal = internal_pages::is_internal(&current_url);

        if tab.loading.get() && !is_internal {
            tab.webview.evaluate_javascript("window.stop();");
            tab.loading.set(false);
            self.tabbar.set_tab_loading(tab.tab_id, false, false);
            if is_active {
                self.toolbar.set_loading(false);
            }
            return;
        }

        if is_internal {
            self.navigate_tab(tab, &current_url, is_active, false);
        } else {
            tab.blocked_count.set(0);
            if is_active {
                self.toolbar
                    .adblock()
                    .set_blocked_count(0, self.total_blocked.get());
            }
            tab.webview.reload();
        }
    }

    fn toggle_active_bookmark(&self) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let url = effective_display_url(&tab);
        if url.is_empty()
            || url.starts_with("data:")
            || url == "about:blank"
            || internal_pages::is_internal(&url)
        {
            return;
        }

        if self.db.is_bookmarked(&url) {
            if let Err(e) = self.db.remove_bookmark_by_url(&url) {
                log::warn!("Unbookmark failed: {e}");
            } else {
                self.toolbar.omnibox().set_bookmarked(false);
                self.refresh_bookmarks_ui();
            }
        } else {
            let title = tab
                .webview
                .title()
                .filter(|t| !t.trim().is_empty())
                .unwrap_or_else(|| url.clone());
            if let Err(e) = self.db.insert_bookmark(&url, &title) {
                log::warn!("Bookmark failed: {e}");
            } else {
                self.toolbar.omnibox().set_bookmarked(true);
                self.refresh_bookmarks_ui();
            }
        }
    }

    fn reopen_closed_tab(self: &Rc<Self>) {
        let reopened = self.closed_tabs.borrow_mut().pop();
        self.toolbar
            .set_reopen_enabled(!self.closed_tabs.borrow().is_empty());
        if let Some(url) = reopened {
            self.open_tab(&url);
        }
    }

    fn close_tab_by_id(self: &Rc<Self>, tab_id: u64) {
        if let Some(closing) = self.find_tab(tab_id) {
            let u = closing.logical_url.borrow().clone();
            if !u.is_empty() && u != "about:blank" && u != "kestrel://home" {
                let mut stack = self.closed_tabs.borrow_mut();
                if stack.len() >= MAX_CLOSED_TABS {
                    stack.remove(0);
                }
                stack.push(u);
            }
        }
        self.toolbar
            .set_reopen_enabled(!self.closed_tabs.borrow().is_empty());

        self.tabbar.close_tab(tab_id);
        self.tabs.borrow_mut().retain(|t| t.tab_id != tab_id);

        if self.tabs.borrow().is_empty() {
            let home = self.config.homepage();
            self.open_tab(&home);
        } else if let Some(new_active) = self.tabbar.active_tab_id() {
            self.active_tab_id.set(new_active);
            if let Some(tab) = self.find_tab(new_active) {
                self.sync_chrome_for_tab(&tab);
            }
        }
    }

    fn handle_tab_context_action(self: &Rc<Self>, action: TabContextAction) {
        match action {
            TabContextAction::NewTab => {
                let home = self.config.homepage();
                self.open_tab(&home);
                self.toolbar.omnibox().focus_and_select();
            }
            TabContextAction::Reload(id) => {
                if let Some(tab) = self.find_tab(id) {
                    self.reload_or_stop_tab(&tab);
                }
            }
            TabContextAction::Duplicate(id) => {
                if let Some(tab) = self.find_tab(id) {
                    let url = effective_display_url(&tab);
                    self.open_tab(&url);
                }
            }
            TabContextAction::Close(id) => {
                self.close_tab_by_id(id);
            }
            TabContextAction::CloseOthers(keep_id) => {
                let others: Vec<u64> = self
                    .tabbar
                    .tab_ids_in_order()
                    .into_iter()
                    .filter(|&id| id != keep_id)
                    .collect();
                for id in others {
                    self.close_tab_by_id(id);
                }
                self.tabbar.set_active_by_id(keep_id);
            }
            TabContextAction::CloseRight(anchor_id) => {
                let ordered = self.tabbar.tab_ids_in_order();
                if let Some(pos) = ordered.iter().position(|&id| id == anchor_id) {
                    let right_ids: Vec<u64> = ordered[pos + 1..].to_vec();
                    for id in right_ids {
                        self.close_tab_by_id(id);
                    }
                }
            }
            TabContextAction::ReopenClosed => {
                self.reopen_closed_tab();
            }
        }
    }

    fn apply_settings_query(&self, query: &str) {
        use std::collections::HashMap;
        let params: HashMap<String, String> = url::form_urlencoded::parse(query.as_bytes())
            .into_owned()
            .collect();
        if params.contains_key("reset") {
            let _ = self.config.reset_to_defaults();
            self.apply_theme_everywhere(self.config.dark_theme());
            self.apply_language_everywhere(&self.config.language());
            let lv = self.config.adblock_level();
            self.toolbar.set_adblock_level(lv);
            self.sync_adblock_to_all_tabs(lv);
            self.toolbar
                .set_bookmarks_bar_visible(self.config.show_bookmarks_bar());
            return;
        }
        if let Some(h) = params.get("homepage") {
            let _ = self.config.set_homepage(h);
        }
        if let Some(s) = params.get("search_engine").or_else(|| params.get("search")) {
            let _ = self.config.set_search_engine(s);
        }
        if let Some(ua) = params.get("user_agent") {
            let _ = self.config.set_user_agent(ua);
        }
        if let Some(l) = params.get("language") {
            let _ = self.config.set_language(l);
            self.apply_language_everywhere(l);
        }
        if let Some(d) = params.get("dark_theme").or_else(|| params.get("dark")) {
            let is_dark = d == "true" || d == "1" || d == "on";
            let _ = self.config.set_dark_theme(is_dark);
            self.apply_theme_everywhere(is_dark);
        }
        if let Some(r) = params.get("restore_session") {
            let restore = r != "false" && r != "0";
            let _ = self.config.set_restore_session(restore);
        }
        if let Some(b) = params.get("show_bookmarks_bar") {
            let show = b == "true" || b == "1" || b == "on";
            let _ = self.config.set_show_bookmarks_bar(show);
            self.toolbar.set_bookmarks_bar_visible(show);
        }
        if let Some(ab) = params
            .get("adblock_level")
            .and_then(|v| v.parse::<u8>().ok())
        {
            let _ = self.config.set_adblock_level(ab);
            self.toolbar.set_adblock_level(ab);
            self.sync_adblock_to_all_tabs(ab);
        }
    }

    fn open_tab(self: &Rc<Self>, url: &str) {
        let ucm = UserContentManager::new();
        ucm.register_script_message_handler("kestrel");
        let dark_js = if self.config.dark_theme() {
            "true"
        } else {
            "false"
        };
        let init_script = format!(
            "window.__kestrelShieldsLevel = {}; window.__kestrelDarkTheme = {};",
            self.config.adblock_level(),
            dark_js
        );
        ucm.add_script(&UserScript::new(&init_script));
        ucm.add_script(&UserScript::new(crate::compat::POLYFILL_SCRIPT));

        let ua = self.config.user_agent();
        let webview = WebView::with_user_content_manager_and_user_agent(&ucm, Some(&ua));
        webview.set_hexpand(true);
        webview.set_vexpand(true);
        webview.set_dark_theme(self.config.dark_theme());

        let logical_url = Rc::new(RefCell::new(url.to_string()));
        let tab_title = Rc::new(RefCell::new(
            if self.config.language() == "vi" {
                "Tab mới"
            } else {
                "New Tab"
            }
            .to_string(),
        ));
        let blocked_count = Rc::new(Cell::new(0u32));
        let loading = Rc::new(Cell::new(false));
        let blob_synced_level = Rc::new(Cell::new(0u8));
        let zoom_percent = Rc::new(Cell::new(100u32));
        let nav_history = Rc::new(RefCell::new(Vec::new()));
        let nav_index = Rc::new(Cell::new(0usize));
        let traversing_history = Rc::new(Cell::new(false));

        let tab_id = {
            let ctx = self.clone();
            let init_title = tab_title.borrow().clone();
            self.tabbar
                .add_tab(&webview, &init_title, move |closed_id| {
                    ctx.close_tab_by_id(closed_id);
                })
        };

        let entry = TabEntry {
            tab_id,
            webview: webview.clone(),
            logical_url: logical_url.clone(),
            title: tab_title.clone(),
            blocked_count: blocked_count.clone(),
            loading: loading.clone(),
            blob_synced_level: blob_synced_level.clone(),
            zoom_percent: zoom_percent.clone(),
            nav_history: nav_history.clone(),
            nav_index: nav_index.clone(),
            traversing_history: traversing_history.clone(),
            ucm: ucm.clone(),
        };

        self.tabs.borrow_mut().push(entry.clone());
        self.active_tab_id.set(tab_id);

        // ---- Page-to-native IPC message handler ----
        {
            let ctx = self.clone();
            let blocked_c = blocked_count.clone();
            ucm.connect_script_message_received(move |_ucm, _name, body| {
                let Some(v) = parse_ipc_json(body) else {
                    log::warn!("Invalid IPC JSON: {}", body);
                    return;
                };
                let action = v.get("action").and_then(|a| a.as_str()).unwrap_or("");
                let is_active = ctx.active_tab_id.get() == tab_id;

                match action {
                    "adblock-cosmetic-hit" => {
                        if ctx.config.adblock_level() == 0 {
                            return;
                        }
                        let hit = v
                            .get("count")
                            .and_then(|c| c.as_u64())
                            .unwrap_or(1)
                            .min(500) as u32;
                        let new_tab_count = blocked_c.get().saturating_add(hit);
                        let new_total = ctx.total_blocked.get().saturating_add(hit as u64);
                        blocked_c.set(new_tab_count);
                        ctx.total_blocked.set(new_total);
                        if is_active {
                            ctx.toolbar
                                .adblock()
                                .set_blocked_count(new_tab_count, new_total);
                        }
                    }
                    "link-hover" => {
                        if is_active {
                            let url = v.get("url").and_then(|u| u.as_str()).unwrap_or("");
                            ctx.set_status_text(url);
                        }
                    }
                    "find-result" => {
                        if is_active {
                            let current =
                                v.get("current").and_then(|c| c.as_u64()).unwrap_or(0) as usize;
                            let total =
                                v.get("total").and_then(|t| t.as_u64()).unwrap_or(0) as usize;
                            ctx.toolbar.set_find_status(current, total);
                        }
                    }
                    "open-new-tab" => {
                        if let Some(u) = v.get("url").and_then(|u| u.as_str()) {
                            let search_engine = ctx.config.search_engine();
                            let normalized =
                                navigation::normalize_url_with_search(u, &search_engine);
                            ctx.open_tab(&normalized);
                        }
                    }
                    "navigate" => {
                        if let Some(u) = v.get("url").and_then(|u| u.as_str()) {
                            let search_engine = ctx.config.search_engine();
                            let normalized =
                                navigation::normalize_url_with_search(u, &search_engine);
                            if let Some(tab) = ctx.find_tab(tab_id) {
                                ctx.navigate_tab(&tab, &normalized, is_active, true);
                            }
                        }
                    }
                    "save-settings" => {
                        let old_lang = ctx.config.language();
                        if let Some(h) = v.get("homepage").and_then(|x| x.as_str()) {
                            let _ = ctx.config.set_homepage(h);
                        }
                        if let Some(s) = v
                            .get("search_engine")
                            .or_else(|| v.get("search"))
                            .and_then(|x| x.as_str())
                        {
                            let _ = ctx.config.set_search_engine(s);
                        }
                        if let Some(ua) = v.get("user_agent").and_then(|x| x.as_str()) {
                            let _ = ctx.config.set_user_agent(ua);
                        }
                        if let Some(l) = v.get("language").and_then(|x| x.as_str()) {
                            let _ = ctx.config.set_language(l);
                        }
                        if let Some(d) = v
                            .get("dark_theme")
                            .or_else(|| v.get("dark"))
                            .and_then(|x| x.as_bool())
                        {
                            let _ = ctx.config.set_dark_theme(d);
                            ctx.apply_theme_everywhere(d);
                        }
                        if let Some(restore) = v.get("restore_session").and_then(|x| x.as_bool()) {
                            let _ = ctx.config.set_restore_session(restore);
                        }
                        if let Some(show_bm) = v.get("show_bookmarks_bar").and_then(|x| x.as_bool())
                        {
                            let _ = ctx.config.set_show_bookmarks_bar(show_bm);
                            ctx.toolbar.set_bookmarks_bar_visible(show_bm);
                            if show_bm {
                                ctx.refresh_bookmarks_ui();
                            }
                        }
                        if let Some(ab) = v.get("adblock_level").and_then(|x| {
                            x.as_u64()
                                .or_else(|| x.as_str().and_then(|s| s.parse::<u64>().ok()))
                        }) {
                            let level = (ab as u8).min(2);
                            let _ = ctx.config.set_adblock_level(level);
                            ctx.toolbar.set_adblock_level(level);
                            ctx.sync_adblock_to_all_tabs(level);
                        }
                        let new_lang = ctx.config.language();
                        if new_lang != old_lang {
                            ctx.apply_language_everywhere(&new_lang);
                            if let Some(tab) = ctx.find_tab(tab_id) {
                                let cur = tab.logical_url.borrow().clone();
                                if internal_pages::classify(&cur) == Some(Page::Settings) {
                                    ctx.navigate_tab(&tab, "kestrel://settings", is_active, false);
                                }
                            }
                        }
                    }
                    "reset-settings" => {
                        let _ = ctx.config.reset_to_defaults();
                        ctx.apply_theme_everywhere(ctx.config.dark_theme());
                        ctx.apply_language_everywhere(&ctx.config.language());
                        let lv = ctx.config.adblock_level();
                        ctx.toolbar.set_adblock_level(lv);
                        ctx.sync_adblock_to_all_tabs(lv);
                        ctx.toolbar
                            .set_bookmarks_bar_visible(ctx.config.show_bookmarks_bar());
                        if let Some(tab) = ctx.find_tab(tab_id) {
                            ctx.navigate_tab(&tab, "kestrel://settings", is_active, false);
                        }
                    }
                    "add-bookmark" => {
                        if let (Some(u), Some(t)) = (
                            v.get("url").and_then(|x| x.as_str()),
                            v.get("title").and_then(|x| x.as_str()),
                        ) {
                            let norm = navigation::normalize_url(u);
                            let title = if t.trim().is_empty() { &norm } else { t.trim() };
                            if let Err(e) = ctx.db.insert_bookmark(&norm, title) {
                                log::warn!("Add bookmark failed: {e}");
                            } else {
                                ctx.refresh_bookmarks_ui();
                            }
                        }
                    }
                    "remove-bookmark" => {
                        if let Some(id) = v.get("id").and_then(|x| x.as_i64()) {
                            let _ = ctx.db.remove_bookmark(id);
                        } else if let Some(u) = v.get("url").and_then(|x| x.as_str()) {
                            let norm = navigation::normalize_url(u);
                            let _ = ctx.db.remove_bookmark_by_url(&norm);
                            let _ = ctx.db.remove_bookmark_by_url(u);
                        }
                        ctx.refresh_bookmarks_ui();
                    }
                    "clear-bookmarks" => {
                        let _ = ctx.db.clear_bookmarks();
                        ctx.refresh_bookmarks_ui();
                        if let Some(tab) = ctx.find_tab(tab_id) {
                            let cur = tab.logical_url.borrow().clone();
                            ctx.navigate_tab(&tab, &cur, is_active, false);
                        }
                    }
                    "clear-history" => {
                        if let Err(e) = ctx.db.clear_history() {
                            log::warn!("Clear history failed: {e}");
                        }
                    }
                    "delete-history" => {
                        if let Some(id) = v.get("id").and_then(|x| x.as_i64()) {
                            let _ = ctx.db.delete_history_item(id);
                        }
                    }
                    _ => log::debug!("Unhandled IPC action: {}", action),
                }
            });
        }

        // ---- Title changed ----
        {
            let ctx = self.clone();
            let title_c = tab_title.clone();
            webview.connect_title_notify(move |wv| {
                let title = wv
                    .title()
                    .filter(|t| !t.trim().is_empty())
                    .unwrap_or_else(|| "Untitled".into());
                *title_c.borrow_mut() = title.clone();
                ctx.tabbar.set_tab_title(tab_id, &title);
                if ctx.active_tab_id.get() == tab_id {
                    ctx.window
                        .set_title(Some(&format!("{} — Kestrel Browser", title)));
                }
            });
        }

        // ---- Real Website Favicon Changed (Servo 0.9) ----
        {
            let ctx = self.clone();
            let logical_c = logical_url.clone();
            webview.connect_favicon_changed(move |wv| {
                let cur = logical_c.borrow().clone();
                if internal_pages::is_internal(&cur) {
                    return;
                }
                if let Some(tex) = wv.favicon_texture() {
                    ctx.tabbar.set_tab_favicon_texture(tab_id, &tex);
                }
            });
        }

        // ---- Native Hover Status Text Changed (Servo 0.9) ----
        {
            let ctx = self.clone();
            webview.connect_status_text_changed(move |_wv, text| {
                if ctx.active_tab_id.get() == tab_id {
                    ctx.set_status_text(text);
                }
            });
        }

        // ---- Native HTML5 Fullscreen State Changed (Servo 0.9) ----
        {
            let ctx = self.clone();
            webview.connect_fullscreen_changed(move |_wv, is_fullscreen| {
                if ctx.active_tab_id.get() == tab_id {
                    ctx.set_window_chrome_fullscreen(is_fullscreen);
                }
            });
        }

        // ---- Native window.close() Requested (Servo 0.9) ----
        {
            let ctx = self.clone();
            webview.connect_close_requested(move |_wv| {
                ctx.close_tab_by_id(tab_id);
            });
        }

        // ---- URI changed ----
        {
            let ctx = self.clone();
            let logical_c = logical_url.clone();
            let blocked_c = blocked_count.clone();
            let trav_c = traversing_history.clone();
            webview.connect_uri_notify(move |wv| {
                if let Some(uri) = wv.uri() {
                    if uri.starts_with("data:") {
                        return;
                    }
                    let current_logical = logical_c.borrow().clone();
                    if uri == "about:blank" && internal_pages::is_internal(&current_logical) {
                        return;
                    }
                    *logical_c.borrow_mut() = uri.clone();
                    if let Some(tab) = ctx.find_tab(tab_id) {
                        if trav_c.get() {
                            tab.update_current_history_entry(&uri);
                        } else {
                            tab.record_navigation(&uri);
                        }
                        if ctx.active_tab_id.get() == tab_id {
                            ctx.toolbar
                                .set_nav_state(tab.can_go_back(), tab.can_go_forward());
                        }
                    }
                    if ctx.active_tab_id.get() == tab_id {
                        ctx.toolbar.omnibox().set_text(&uri);
                        ctx.toolbar
                            .omnibox()
                            .set_bookmarked(ctx.db.is_bookmarked(&uri));
                        ctx.toolbar
                            .adblock()
                            .set_blocked_count(blocked_c.get(), ctx.total_blocked.get());
                    }
                }
            });
        }

        // ---- Load state changed ----
        {
            let ctx = self.clone();
            let logical_c = logical_url.clone();
            let loading_c = loading.clone();
            let synced_lvl_c = blob_synced_level.clone();
            let trav_c = traversing_history.clone();
            webview.connect_load_changed(move |wv, event| {
                let current_logical = logical_c.borrow().clone();
                let is_internal = internal_pages::is_internal(&current_logical);

                if !is_internal {
                    let lv = ctx.config.adblock_level();
                    if synced_lvl_c.get() != lv {
                        wv.set_adblock_level(lv as i32);
                        if lv > 0 {
                            if let Some((blob, actual_level)) =
                                crate::adblock_rules::try_get_blob_with_actual_level(lv)
                            {
                                if !blob.is_empty() && synced_lvl_c.get() != actual_level {
                                    wv.set_adblock_blob(blob.to_vec());
                                    synced_lvl_c.set(actual_level);
                                }
                            }
                        } else {
                            synced_lvl_c.set(0);
                        }
                    }
                }

                match event {
                    LoadEvent::Finished => {
                        trav_c.set(false);
                        if loading_c.get() {
                            loading_c.set(false);
                            ctx.tabbar.set_tab_loading(tab_id, false, is_internal);
                        }
                        if ctx.active_tab_id.get() == tab_id {
                            ctx.toolbar.set_loading(false);
                        }
                        if let Some(uri) = wv.uri() {
                            if uri.starts_with("http://") || uri.starts_with("https://") {
                                let title = wv
                                    .title()
                                    .filter(|t| !t.trim().is_empty())
                                    .unwrap_or_else(|| uri.clone());
                                let _ = ctx.db.insert_history(&uri, &title);
                            }
                        }
                    }
                    _ => {
                        if !loading_c.get() {
                            loading_c.set(true);
                            ctx.tabbar.set_tab_loading(tab_id, true, is_internal);
                        }
                        if ctx.active_tab_id.get() == tab_id {
                            ctx.toolbar.set_loading(true);
                        }
                    }
                }
            });
        }

        // ---- Adblock blocked (Network level) ----
        {
            let ctx = self.clone();
            let blocked_c = blocked_count.clone();
            webview.connect_adblock_blocked(move |_wv, url, resource_type| {
                let new_tab_count = blocked_c.get().saturating_add(1);
                let new_total = ctx.total_blocked.get().saturating_add(1);
                blocked_c.set(new_tab_count);
                ctx.total_blocked.set(new_total);
                log::debug!(
                    "[Shields] Blocked #{new_tab_count} (total {new_total}): {url} ({resource_type})"
                );
                if ctx.active_tab_id.get() == tab_id {
                    ctx.toolbar
                        .adblock()
                        .set_blocked_count(new_tab_count, new_total);
                }
            });
        }

        // ---- Popups (`target="_blank"` / `window.open`) ----
        {
            let ctx = self.clone();
            webview.connect_create_web_view(move |_wv, popup_url| {
                if !popup_url.trim().is_empty() {
                    ctx.open_tab(popup_url);
                }
            });
        }

        self.navigate_tab(&entry, url, true, true);
        self.tabbar.set_active_by_id(tab_id);
    }
}

pub struct MainWindow {
    window: ApplicationWindow,
}

impl MainWindow {
    pub fn new(
        app: &Application,
        db: Rc<Database>,
        config: Rc<Config>,
        initial_urls: Option<Vec<String>>,
    ) -> Self {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Kestrel Browser")
            .default_width(1420)
            .default_height(900)
            .build();
        window.set_icon_name(Some("io.github.locshadowvn.Kestrel"));
        window.add_css_class("kestrel-window");
        apply_window_theme(&window, config.dark_theme());

        let tabbar = Rc::new(TabBar::new());
        let ctx_slot: Rc<RefCell<Option<Rc<BrowserCtx>>>> = Rc::new(RefCell::new(None));

        let toolbar = Rc::new(Toolbar::new({
            let ctx_slot = ctx_slot.clone();
            move |level: u8| {
                log::info!("Adblock level changed to {level}");
                if let Some(ctx) = ctx_slot.borrow().as_ref() {
                    if let Err(e) = ctx.config.set_adblock_level(level) {
                        log::warn!("Failed to save adblock level: {e}");
                    }
                    ctx.sync_adblock_to_all_tabs(level);
                }
            }
        }));
        toolbar.set_adblock_level(config.adblock_level());
        toolbar.set_bookmarks_bar_visible(config.show_bookmarks_bar());

        let status_pill = Label::new(None);
        status_pill.add_css_class("kestrel-status-pill");
        status_pill.set_halign(Align::Start);
        status_pill.set_valign(Align::End);
        status_pill.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
        status_pill.set_max_width_chars(88);
        status_pill.set_can_target(false);
        status_pill.set_visible(false);

        let ctx = Rc::new(BrowserCtx {
            window: window.clone(),
            tabs: RefCell::new(Vec::new()),
            closed_tabs: RefCell::new(Vec::new()),
            active_tab_id: Cell::new(0),
            total_blocked: Cell::new(0),
            tabbar: tabbar.clone(),
            toolbar: toolbar.clone(),
            status_pill: status_pill.clone(),
            db,
            config,
        });
        *ctx_slot.borrow_mut() = Some(ctx.clone());

        // Apply initial language & bookmarks bar state
        ctx.apply_language_everywhere(&ctx.config.language());

        // ---- Session Save on Close ----
        {
            let ctx = ctx.clone();
            window.connect_close_request(move |_| {
                ctx.save_current_session();
                glib::Propagation::Proceed
            });
        }

        // ---- Toolbar Signals ----
        {
            let ctx = ctx.clone();
            toolbar.on_back(move || {
                if let Some(tab) = ctx.active_tab() {
                    ctx.step_tab_history(&tab, -1);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_forward(move || {
                if let Some(tab) = ctx.active_tab() {
                    ctx.step_tab_history(&tab, 1);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_reload(move || {
                if let Some(tab) = ctx.active_tab() {
                    ctx.reload_or_stop_tab(&tab);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_home(move || {
                let home = ctx.config.homepage();
                if let Some(tab) = ctx.active_tab() {
                    ctx.navigate_tab(&tab, &home, true, true);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_bookmark(move || ctx.toggle_active_bookmark());
        }
        {
            let ctx = ctx.clone();
            toolbar.on_bookmarks_button(move || {
                if let Some(tab) = ctx.active_tab() {
                    ctx.navigate_tab(&tab, "kestrel://bookmarks", true, true);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_bookmark_bar_open(move |url, new_tab| {
                if new_tab {
                    ctx.open_tab(url);
                } else if let Some(tab) = ctx.active_tab() {
                    ctx.navigate_tab(&tab, url, true, true);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_find(move |query, backwards| {
                if let Some(tab) = ctx.active_tab() {
                    let q_json =
                        serde_json::to_string(query).unwrap_or_else(|_| "\"\"".to_string());
                    let bw = if backwards { "true" } else { "false" };
                    let js = format!(
                        "if (window.__kestrelFind) {{ window.__kestrelFind({q_json}, {bw}); }}"
                    );
                    tab.webview.evaluate_javascript(&js);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_zoom_in(move || {
                if let Some(tab) = ctx.active_tab() {
                    let next = (tab.zoom_percent.get() + 10).min(300);
                    ctx.apply_tab_zoom(&tab, next, true);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_zoom_out(move || {
                if let Some(tab) = ctx.active_tab() {
                    let next = tab.zoom_percent.get().saturating_sub(10).max(30);
                    ctx.apply_tab_zoom(&tab, next, true);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_zoom_reset(move || {
                if let Some(tab) = ctx.active_tab() {
                    ctx.apply_tab_zoom(&tab, 100, true);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_fullscreen(move || ctx.toggle_window_fullscreen());
        }
        {
            let ctx = ctx.clone();
            toolbar.on_toggle_bookmarks_bar(move || ctx.toggle_bookmarks_bar());
        }
        {
            let ctx = ctx.clone();
            toolbar.on_toggle_theme(move || {
                let next = !ctx.config.dark_theme();
                let _ = ctx.config.set_dark_theme(next);
                ctx.apply_theme_everywhere(next);
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.omnibox().on_activate(move |text| {
                let search_engine = ctx.config.search_engine();
                let url = navigation::normalize_url_with_search(text, &search_engine);
                if let Some(tab) = ctx.active_tab() {
                    ctx.navigate_tab(&tab, &url, true, true);
                }
            });
        }
        {
            let db = ctx.db.clone();
            toolbar
                .omnibox()
                .on_query_suggestions(move |q| db.search_suggestions(q, 6));
        }
        {
            let ctx = ctx.clone();
            toolbar.on_new_tab(move || {
                let home = ctx.config.homepage();
                ctx.open_tab(&home);
                ctx.toolbar.omnibox().focus_and_select();
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_reopen_closed_tab(move || ctx.reopen_closed_tab());
        }
        {
            let ctx = ctx.clone();
            toolbar.on_bookmarks(move || {
                if let Some(tab) = ctx.active_tab() {
                    ctx.navigate_tab(&tab, "kestrel://bookmarks", true, true);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_history(move || {
                if let Some(tab) = ctx.active_tab() {
                    ctx.navigate_tab(&tab, "kestrel://history", true, true);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_settings(move || {
                if let Some(tab) = ctx.active_tab() {
                    ctx.navigate_tab(&tab, "kestrel://settings", true, true);
                }
            });
        }
        {
            let ctx = ctx.clone();
            toolbar.on_about(move || {
                if let Some(tab) = ctx.active_tab() {
                    ctx.navigate_tab(&tab, "kestrel://about", true, true);
                }
            });
        }
        {
            let window_c = window.clone();
            toolbar.on_quit(move || window_c.close());
        }

        // ---- TabBar Signals ----
        {
            let ctx = ctx.clone();
            tabbar.on_new_tab(move || {
                let home = ctx.config.homepage();
                ctx.open_tab(&home);
                ctx.toolbar.omnibox().focus_and_select();
            });
        }
        {
            let ctx = ctx.clone();
            tabbar.on_switch(move |tab_id| {
                if ctx.toolbar.is_find_bar_visible() {
                    if let Some(prev) = ctx.active_tab() {
                        prev.webview.evaluate_javascript(
                            "if (window.__kestrelFind) window.__kestrelFind('', false);",
                        );
                    }
                    ctx.toolbar.hide_find_bar();
                }
                ctx.active_tab_id.set(tab_id);
                if let Some(tab) = ctx.find_tab(tab_id) {
                    ctx.sync_chrome_for_tab(&tab);
                }
            });
        }
        {
            let ctx = ctx.clone();
            tabbar.on_tab_context_action(move |action| ctx.handle_tab_context_action(action));
        }

        // ---- Global Keyboard Shortcuts ----
        {
            let key_ctrl = EventControllerKey::new();
            key_ctrl.set_propagation_phase(PropagationPhase::Capture);
            let ctx = ctx.clone();

            key_ctrl.connect_key_pressed(move |_, keyval, _keycode, state| {
                let ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);
                let shift = state.contains(gdk::ModifierType::SHIFT_MASK);
                let alt = state.contains(gdk::ModifierType::ALT_MASK);

                if keyval == gdk::Key::Escape {
                    if ctx.toolbar.is_find_bar_visible() {
                        ctx.toolbar.hide_find_bar();
                        if let Some(tab) = ctx.active_tab() {
                            tab.webview.evaluate_javascript(
                                "if (window.__kestrelFind) window.__kestrelFind('', false);",
                            );
                        }
                        return glib::Propagation::Stop;
                    }
                    return glib::Propagation::Proceed;
                }

                if keyval == gdk::Key::F11 {
                    ctx.toggle_window_fullscreen();
                    return glib::Propagation::Stop;
                }

                if keyval == gdk::Key::F6 {
                    ctx.toolbar.omnibox().focus_and_select();
                    return glib::Propagation::Stop;
                }

                if keyval == gdk::Key::F5 || (ctrl && matches!(keyval, gdk::Key::r | gdk::Key::R)) {
                    if let Some(tab) = ctx.active_tab() {
                        ctx.reload_or_stop_tab(&tab);
                    }
                    return glib::Propagation::Stop;
                }

                if alt && keyval == gdk::Key::Left {
                    if let Some(tab) = ctx.active_tab() {
                        ctx.step_tab_history(&tab, -1);
                    }
                    return glib::Propagation::Stop;
                }

                if alt && keyval == gdk::Key::Right {
                    if let Some(tab) = ctx.active_tab() {
                        ctx.step_tab_history(&tab, 1);
                    }
                    return glib::Propagation::Stop;
                }

                if alt && keyval == gdk::Key::Home {
                    let home = ctx.config.homepage();
                    if let Some(tab) = ctx.active_tab() {
                        ctx.navigate_tab(&tab, &home, true, true);
                    }
                    return glib::Propagation::Stop;
                }

                if (alt && matches!(keyval, gdk::Key::d | gdk::Key::D))
                    || (ctrl
                        && matches!(
                            keyval,
                            gdk::Key::l | gdk::Key::L | gdk::Key::k | gdk::Key::K
                        ))
                {
                    ctx.toolbar.omnibox().focus_and_select();
                    return glib::Propagation::Stop;
                }

                if ctrl {
                    match keyval {
                        gdk::Key::t | gdk::Key::T => {
                            if shift {
                                ctx.reopen_closed_tab();
                            } else {
                                let home = ctx.config.homepage();
                                ctx.open_tab(&home);
                                ctx.toolbar.omnibox().focus_and_select();
                            }
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::f | gdk::Key::F => {
                            ctx.toolbar.toggle_find_bar();
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::plus | gdk::Key::equal | gdk::Key::KP_Add => {
                            if let Some(tab) = ctx.active_tab() {
                                let next_pct = (tab.zoom_percent.get() + 10).min(300);
                                ctx.apply_tab_zoom(&tab, next_pct, true);
                            }
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::minus | gdk::Key::underscore | gdk::Key::KP_Subtract => {
                            if let Some(tab) = ctx.active_tab() {
                                let next_pct = tab.zoom_percent.get().saturating_sub(10).max(30);
                                ctx.apply_tab_zoom(&tab, next_pct, true);
                            }
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::_0 | gdk::Key::KP_0 => {
                            if let Some(tab) = ctx.active_tab() {
                                ctx.apply_tab_zoom(&tab, 100, true);
                            }
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::w | gdk::Key::W => {
                            let id = ctx.active_tab_id.get();
                            ctx.close_tab_by_id(id);
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::d | gdk::Key::D => {
                            ctx.toggle_active_bookmark();
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::h | gdk::Key::H => {
                            if let Some(tab) = ctx.active_tab() {
                                ctx.navigate_tab(&tab, "kestrel://history", true, true);
                            }
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::b | gdk::Key::B => {
                            if shift {
                                ctx.toggle_bookmarks_bar();
                            } else if let Some(tab) = ctx.active_tab() {
                                ctx.navigate_tab(&tab, "kestrel://bookmarks", true, true);
                            }
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::comma => {
                            if let Some(tab) = ctx.active_tab() {
                                ctx.navigate_tab(&tab, "kestrel://settings", true, true);
                            }
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::q | gdk::Key::Q => {
                            ctx.window.close();
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::Tab
                        | gdk::Key::ISO_Left_Tab
                        | gdk::Key::Page_Down
                        | gdk::Key::Page_Up => {
                            let count = ctx.tabbar.count();
                            if count > 1 {
                                let cur = ctx.tabbar.active_index();
                                let prev = shift
                                    || keyval == gdk::Key::ISO_Left_Tab
                                    || keyval == gdk::Key::Page_Up;
                                let next = if prev {
                                    (cur + count - 1) % count
                                } else {
                                    (cur + 1) % count
                                };
                                ctx.tabbar.set_active(next);
                            }
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::_1 => {
                            ctx.tabbar.set_active(0);
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::_2 => {
                            ctx.tabbar.set_active(1);
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::_3 => {
                            ctx.tabbar.set_active(2);
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::_4 => {
                            ctx.tabbar.set_active(3);
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::_5 => {
                            ctx.tabbar.set_active(4);
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::_6 => {
                            ctx.tabbar.set_active(5);
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::_7 => {
                            ctx.tabbar.set_active(6);
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::_8 => {
                            ctx.tabbar.set_active(7);
                            return glib::Propagation::Stop;
                        }
                        gdk::Key::_9 => {
                            let n = ctx.tabbar.count();
                            if n > 0 {
                                ctx.tabbar.set_active(n - 1);
                            }
                            return glib::Propagation::Stop;
                        }
                        _ => {}
                    }
                }

                glib::Propagation::Proceed
            });

            window.add_controller(key_ctrl);
        }

        // ---- Layout: tab strip → toolbar → overlay(content + status pill) ----
        let content_overlay = Overlay::new();
        content_overlay.set_vexpand(true);
        content_overlay.set_hexpand(true);
        content_overlay.set_child(Some(tabbar.content_widget()));
        content_overlay.add_overlay(&status_pill);

        let vbox = GtkBox::new(Orientation::Vertical, 0);
        vbox.append(tabbar.strip_widget());
        vbox.append(toolbar.widget());
        vbox.append(&content_overlay);
        window.set_child(Some(&vbox));

        // ---- Startup Tabs: CLI URLs → Restore Session (if enabled) → Homepage ----
        if let Some(urls) = initial_urls {
            for u in &urls {
                let normalized =
                    navigation::normalize_url_with_search(u, &ctx.config.search_engine());
                ctx.open_tab(&normalized);
            }
        } else if ctx.config.restore_session() {
            let saved_tabs = ctx.db.load_session_tabs().unwrap_or_default();
            if saved_tabs.is_empty() {
                let homepage = ctx.config.homepage();
                ctx.open_tab(&homepage);
            } else {
                let mut active_idx = 0usize;
                for (idx, (url, _title, is_active)) in saved_tabs.iter().enumerate() {
                    if *is_active {
                        active_idx = idx;
                    }
                    ctx.open_tab(url);
                }
                ctx.tabbar.set_active(active_idx);
            }
        } else {
            let homepage = ctx.config.homepage();
            ctx.open_tab(&homepage);
        }

        Self { window }
    }

    pub fn present(&self) {
        self.window.present();
    }
}

fn effective_display_url(tab: &TabEntry) -> String {
    let logical = tab.logical_url.borrow().clone();
    if !logical.is_empty() && internal_pages::is_internal(&logical) {
        logical
    } else if let Some(uri) = tab.webview.uri() {
        if uri.starts_with("data:") || (uri == "about:blank" && !logical.is_empty()) {
            logical
        } else {
            uri
        }
    } else {
        logical
    }
}

fn apply_window_theme(window: &ApplicationWindow, dark: bool) {
    if dark {
        window.remove_css_class("theme-light");
    } else {
        window.add_css_class("theme-light");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ipc_json_single_and_double_encoded() {
        let single = r#"{"action":"navigate","url":"https://rust-lang.org"}"#;
        let parsed1 = parse_ipc_json(single).expect("single JSON");
        assert_eq!(parsed1["action"], "navigate");

        let double = r#""{\"action\":\"open-new-tab\",\"url\":\"https://servo.org\"}""#;
        let parsed2 = parse_ipc_json(double).expect("double JSON");
        assert_eq!(parsed2["action"], "open-new-tab");
        assert_eq!(parsed2["url"], "https://servo.org");
    }

    #[test]
    fn test_internal_about_page_classification() {
        assert_eq!(
            internal_pages::classify("kestrel://about"),
            Some(Page::About)
        );
        assert_eq!(
            internal_pages::classify("KESTREL://ABOUT/"),
            Some(Page::About)
        );
        assert_eq!(
            internal_pages::classify("kestrel://about?foo=1"),
            Some(Page::About)
        );
        assert_eq!(internal_pages::classify("kestrel://home"), Some(Page::Home));
        assert_eq!(
            internal_pages::classify("kestrel://settings"),
            Some(Page::Settings)
        );
    }
}
