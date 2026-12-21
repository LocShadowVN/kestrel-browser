// src-servo/src/app.rs
#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::rc::Rc;

use gtk4::gdk;
use gtk4::gio;
use gtk4::prelude::*;
use gtk4::{Application, IconTheme};

use crate::chrome::style;
use crate::chrome::window::MainWindow;
use crate::storage::database::Database;
use crate::util::config::Config;

fn register_app_icons() {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let theme = IconTheme::for_display(&display);
    // Support running from a dev checkout (`assets/icons`) as well as installed hicolor paths.
    let candidates: [Option<PathBuf>; 3] = [
        std::env::current_dir().ok().map(|d| d.join("assets/icons")),
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|dir| dir.join("../../assets/icons"))),
        Some(PathBuf::from("/usr/share/icons/hicolor/scalable/apps")),
    ];
    for dir in candidates.into_iter().flatten() {
        if dir.is_dir() {
            theme.add_search_path(dir);
        }
    }
    gtk4::Window::set_default_icon_name("io.github.locshadowvn.Kestrel");
}

pub struct KestrelApp {
    db: Rc<Database>,
    config: Rc<Config>,
}

impl KestrelApp {
    pub fn new() -> Self {
        let db = Rc::new(Database::init());
        let config = Rc::new(Config::new(db.clone()));
        Self { db, config }
    }

    pub fn user_agent(&self) -> String {
        self.config.user_agent()
    }

    pub fn run(&self) -> glib::ExitCode {
        let app = Application::builder()
            .application_id("io.github.locshadowvn.Kestrel")
            .flags(gio::ApplicationFlags::HANDLES_OPEN)
            .build();

        let db = self.db.clone();
        let config = self.config.clone();

        app.connect_startup(|_app| {
            style::load();
            register_app_icons();
        });

        {
            let db = db.clone();
            let config = config.clone();
            app.connect_activate(move |app| {
                let window = MainWindow::new(app, db.clone(), config.clone(), None);
                window.present();
            });
        }

        app.connect_open(move |app, files, _hint| {
            let urls: Vec<String> = files
                .iter()
                .map(|f| f.uri().to_string())
                .filter(|u| !u.trim().is_empty())
                .collect();
            let initial = if urls.is_empty() { None } else { Some(urls) };
            let window = MainWindow::new(app, db.clone(), config.clone(), initial);
            window.present();
        });

        app.run()
    }
}
