// src-servo/src/internal_pages/mod.rs
#![forbid(unsafe_code)]
//! Quản lý các trang nội bộ (`kestrel://`).

pub mod about;
pub mod bookmarks;
pub mod history;
pub mod home;
pub mod settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Settings,
    History,
    Bookmarks,
    About,
}

pub fn classify(url: &str) -> Option<Page> {
    let clean = url
        .trim()
        .split(&['?', '#'][..])
        .next()
        .unwrap_or("")
        .trim_end_matches('/')
        .to_ascii_lowercase();

    match clean.as_str() {
        "kestrel://home" | "kestrel://newtab" | "kestrel://" | "kestrel:" => Some(Page::Home),
        "kestrel://settings" => Some(Page::Settings),
        "kestrel://about" => Some(Page::About),
        "kestrel://history" => Some(Page::History),
        "kestrel://bookmarks" => Some(Page::Bookmarks),
        _ => None,
    }
}

pub fn is_internal(url: &str) -> bool {
    classify(url).is_some()
}

pub fn query_string(url: &str) -> Option<&str> {
    let without_hash = url.split('#').next().unwrap_or(url);
    without_hash.find('?').map(|i| &without_hash[i + 1..])
}

pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn sanitize_href(url: &str) -> String {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("kestrel://")
    {
        trimmed.to_string()
    } else if lower.starts_with("javascript:")
        || lower.starts_with("data:")
        || lower.starts_with("vbscript:")
        || lower.starts_with("file:")
    {
        "about:blank".to_string()
    } else {
        format!("https://{}", trimmed)
    }
}

pub fn host_label(url: &str) -> String {
    url::Url::parse(url.trim())
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_else(|| url.trim().to_string())
}

/// Shared inline SVG of the Kestrel Falcon emblem scaled for internal pages.
pub const KESTREL_LOGO_SVG: &str =
    include_str!("../../../assets/icons/io.github.locshadowvn.Kestrel.svg");

/// Returns the Falcon logo SVG with explicit pixel dimensions so Servo 0.9 sizes it crisply.
pub fn logo_svg_sized(px: u32) -> String {
    KESTREL_LOGO_SVG.replace(
        r#"width="256" height="256""#,
        &format!(r#"width="{px}" height="{px}""#),
    )
}

/// JS shim: gửi thông điệp từ trang nội bộ về tiến trình chính Kestrel qua console IPC.
pub const NAV_SHIM: &str = r#"
(function () {
  var PREFIX = '__servo_gtk_msg__';

  window.__kestrelSend = function (payload) {
    try {
      if (window.servoGtk && window.servoGtk.messageHandlers &&
          window.servoGtk.messageHandlers.kestrel) {
        window.servoGtk.messageHandlers.kestrel.postMessage(payload);
        return true;
      }
      console.log(PREFIX + JSON.stringify({ name: 'kestrel', body: payload }));
      return true;
    } catch (_) {
      return false;
    }
  };

  function sendNav(url, newTab) {
    return window.__kestrelSend({ action: newTab ? 'open-new-tab' : 'navigate', url: url });
  }

  document.addEventListener('click', function (e) {
    if (e.defaultPrevented || e.button !== 0 || e.altKey) {
      return;
    }
    var el = e.target;
    while (el && (!el.tagName || el.tagName.toUpperCase() !== 'A')) {
      el = el.parentElement;
    }
    if (!el) return;
    var href = (el.getAttribute('href') || '').trim();
    if (!href || href.charAt(0) === '#' || href.toLowerCase().indexOf('javascript:') === 0) {
      return;
    }
    if (href.indexOf('kestrel://') === 0 || href.indexOf('http://') === 0 || href.indexOf('https://') === 0) {
      e.preventDefault();
      var newTab = !!(e.ctrlKey || e.metaKey || el.getAttribute('target') === '_blank');
      sendNav(href, newTab);
    }
  }, true);
})();
"#;
