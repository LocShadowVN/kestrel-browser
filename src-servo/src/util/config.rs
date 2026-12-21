// src-servo/src/util/config.rs
#![forbid(unsafe_code)]
//! Config — wrapper quanh Database, cache trong RAM và đồng bộ trạng thái với Adblock Engine.

use std::cell::RefCell;
use std::rc::Rc;

use shared::{AppConfig, DEFAULT_USER_AGENT};

use crate::adblock_rules;
use crate::storage::database::Database;

pub struct Config {
    db: Rc<Database>,
    cached: RefCell<AppConfig>,
}

impl Config {
    pub fn new(db: Rc<Database>) -> Self {
        let mut cached = AppConfig::default();
        if let Some(v) = db.load_config_item("search_engine") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                cached.search_engine = trimmed.to_string();
            }
        }
        if let Some(v) = db.load_config_item("homepage") {
            let trimmed = v.trim();
            if !trimmed.is_empty() && trimmed != "about:blank" {
                cached.homepage = trimmed.to_string();
            }
        }
        if let Some(v) = db.load_config_item("dark_theme") {
            cached.dark_theme = v == "true";
        }
        if let Some(v) = db.load_config_item("language") {
            cached.language = if v == "vi" { "vi".into() } else { "en".into() };
        }
        if let Some(v) = db.load_config_item("adblock_level") {
            cached.adblock_level = v.parse::<u8>().unwrap_or(1).min(2);
        }
        if let Some(v) = db.load_config_item("user_agent") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                cached.user_agent = trimmed.to_string();
            }
        }
        if let Some(v) = db.load_config_item("restore_session") {
            cached.restore_session = v != "false";
        }
        if let Some(v) = db.load_config_item("show_bookmarks_bar") {
            cached.show_bookmarks_bar = v == "true";
        }

        adblock_rules::set_active_level(cached.adblock_level);

        Self {
            db,
            cached: RefCell::new(cached),
        }
    }

    pub fn homepage(&self) -> String {
        self.cached.borrow().homepage.clone()
    }

    pub fn search_engine(&self) -> String {
        self.cached.borrow().search_engine.clone()
    }

    pub fn dark_theme(&self) -> bool {
        self.cached.borrow().dark_theme
    }

    pub fn language(&self) -> String {
        self.cached.borrow().language.clone()
    }

    pub fn adblock_level(&self) -> u8 {
        self.cached.borrow().adblock_level
    }

    pub fn user_agent(&self) -> String {
        self.cached.borrow().user_agent.clone()
    }

    pub fn restore_session(&self) -> bool {
        self.cached.borrow().restore_session
    }

    pub fn show_bookmarks_bar(&self) -> bool {
        self.cached.borrow().show_bookmarks_bar
    }

    pub fn set_homepage(&self, value: &str) -> Result<(), String> {
        let trimmed = value.trim();
        let v = if trimmed.is_empty() || trimmed == "about:blank" {
            "kestrel://home"
        } else {
            trimmed
        };
        self.db
            .save_config_item("homepage", v)
            .map_err(|e| e.to_string())?;
        self.cached.borrow_mut().homepage = v.to_string();
        Ok(())
    }

    pub fn set_search_engine(&self, value: &str) -> Result<(), String> {
        let v = if value.trim().is_empty() {
            "https://search.brave.com/search?q="
        } else {
            value.trim()
        };
        self.db
            .save_config_item("search_engine", v)
            .map_err(|e| e.to_string())?;
        self.cached.borrow_mut().search_engine = v.to_string();
        Ok(())
    }

    pub fn set_dark_theme(&self, value: bool) -> Result<(), String> {
        let s = if value { "true" } else { "false" };
        self.db
            .save_config_item("dark_theme", s)
            .map_err(|e| e.to_string())?;
        self.cached.borrow_mut().dark_theme = value;
        Ok(())
    }

    pub fn set_language(&self, value: &str) -> Result<(), String> {
        let v = if value == "vi" { "vi" } else { "en" };
        self.db
            .save_config_item("language", v)
            .map_err(|e| e.to_string())?;
        self.cached.borrow_mut().language = v.to_string();
        Ok(())
    }

    pub fn set_adblock_level(&self, level: u8) -> Result<(), String> {
        let l = level.min(2);
        self.db
            .save_config_item("adblock_level", &l.to_string())
            .map_err(|e| e.to_string())?;
        self.cached.borrow_mut().adblock_level = l;
        adblock_rules::set_active_level(l);
        Ok(())
    }

    pub fn set_user_agent(&self, value: &str) -> Result<(), String> {
        let v = if value.trim().is_empty() {
            DEFAULT_USER_AGENT
        } else {
            value.trim()
        };
        self.db
            .save_config_item("user_agent", v)
            .map_err(|e| e.to_string())?;
        self.cached.borrow_mut().user_agent = v.to_string();
        Ok(())
    }

    pub fn set_restore_session(&self, value: bool) -> Result<(), String> {
        let s = if value { "true" } else { "false" };
        self.db
            .save_config_item("restore_session", s)
            .map_err(|e| e.to_string())?;
        self.cached.borrow_mut().restore_session = value;
        Ok(())
    }

    pub fn set_show_bookmarks_bar(&self, value: bool) -> Result<(), String> {
        let s = if value { "true" } else { "false" };
        self.db
            .save_config_item("show_bookmarks_bar", s)
            .map_err(|e| e.to_string())?;
        self.cached.borrow_mut().show_bookmarks_bar = value;
        Ok(())
    }

    pub fn reset_to_defaults(&self) -> Result<(), String> {
        let defaults = AppConfig::default();
        self.set_homepage(&defaults.homepage)?;
        self.set_search_engine(&defaults.search_engine)?;
        self.set_dark_theme(defaults.dark_theme)?;
        self.set_language(&defaults.language)?;
        self.set_adblock_level(defaults.adblock_level)?;
        self.set_user_agent(&defaults.user_agent)?;
        self.set_restore_session(defaults.restore_session)?;
        self.set_show_bookmarks_bar(defaults.show_bookmarks_bar)?;
        Ok(())
    }
}
