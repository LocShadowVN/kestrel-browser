// src-servo/src/internal_pages/about.rs
#![forbid(unsafe_code)]
//! Trang giới thiệu & bảng phím tắt — kestrel://about.

use crate::internal_pages::{escape_html, KESTREL_LOGO_SVG, NAV_SHIM};

pub fn render(lang: &str, dark: bool) -> String {
    let vi = lang == "vi";
    let safe_lang = if vi { "vi" } else { "en" };
    let theme_class = if dark { "dark" } else { "light" };
    let t = |en: &str, vn: &str| -> String {
        if vi {
            vn.to_string()
        } else {
            en.to_string()
        }
    };

    let shortcuts: &[(&str, &str, &str)] = &[
        ("Ctrl + T", "New Tab", "Mở tab mới"),
        ("Ctrl + W / Middle-Click", "Close Tab", "Đóng tab hiện tại"),
        (
            "Ctrl + Shift + T",
            "Reopen Closed Tab",
            "Mở lại tab vừa đóng",
        ),
        (
            "Ctrl + L / Alt + D / F6",
            "Focus Omnibox",
            "Chọn thanh địa chỉ",
        ),
        ("Ctrl + F", "Find in Page", "Tìm kiếm trong trang"),
        ("Ctrl + D", "Bookmark Page", "Lưu / xóa dấu trang"),
        (
            "Ctrl + Shift + B",
            "Toggle Bookmarks Bar",
            "Ẩn / hiện thanh dấu trang",
        ),
        (
            "Ctrl + B / Ctrl + H",
            "Bookmarks / History",
            "Mở Dấu trang / Lịch sử",
        ),
        (
            "Ctrl + + / - / 0",
            "Zoom In / Out / Reset",
            "Phóng to / Thu nhỏ / 100%",
        ),
        (
            "Alt + Left / Right",
            "Back / Forward",
            "Quay lại / Tiến tới",
        ),
        ("Ctrl + R / F5", "Reload Page", "Tải lại trang"),
        ("F11", "Toggle Fullscreen", "Toàn màn hình"),
        ("Ctrl + ,", "Open Settings", "Mở Cài đặt"),
        (
            "Ctrl + Tab / 1–9",
            "Switch Tabs",
            "Chuyển nhanh giữa các tab",
        ),
    ];

    let mut sc_html = String::new();
    for (keys, en, vn) in shortcuts {
        let desc = if vi { vn } else { en };
        sc_html.push_str(&format!(
            r#"<div class="sc-row"><span class="sc-desc">{desc}</span><kbd>{keys}</kbd></div>"#,
            desc = escape_html(desc),
            keys = escape_html(keys),
        ));
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="{lang}" class="{theme_class}">
<head>
<meta charset="utf-8">
<title>Kestrel — {title}</title>
<style>
  :root {{
    --bg: #0b0d13; --fg: #f1f5f9; --muted: #94a3b8;
    --card: #131722; --card-alt: #0f131d; --border: #23293a; --border-hover: #475569;
    --accent: #f59e0b; --accent-soft: rgba(245, 158, 11, 0.14);
  }}
  html.light {{
    --bg: #f3f5f9; --fg: #0f172a; --muted: #475569;
    --card: #ffffff; --card-alt: #f8fafc; --border: #d8dee9; --border-hover: #94a3b8;
    --accent: #d97706; --accent-soft: #fef3c7;
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, Roboto, sans-serif;
    background: var(--bg); color: var(--fg); padding: 44px 24px 64px;
    line-height: 1.6;
  }}
  .container {{ max-width: 740px; margin: 0 auto; }}
  .card {{
    background: var(--card); border: 1px solid var(--border);
    border-radius: 16px; padding: 28px 30px; margin-bottom: 18px;
  }}
  .hero-row {{
    display: flex; align-items: center; gap: 18px; margin-bottom: 16px; flex-wrap: wrap;
  }}
  .logo-wrap {{ width: 64px; height: 64px; flex-shrink: 0; }}
  .logo-wrap svg {{ width: 100%; height: 100%; display: block; }}
  h1 {{ font-size: 28px; font-weight: 800; letter-spacing: -0.7px; }}
  .badges {{ display: flex; flex-wrap: wrap; gap: 8px; margin-top: 6px; }}
  .badge {{
    display: inline-block; background: var(--card-alt); border: 1px solid var(--border);
    color: var(--muted); padding: 3px 10px; border-radius: 999px; font-size: 11.5px; font-weight: 600;
  }}
  .badge.accent {{
    background: var(--accent-soft); border-color: transparent; color: var(--accent);
  }}
  p {{ margin: 10px 0; font-size: 14px; color: var(--muted); }}
  p strong {{ color: var(--fg); }}
  a {{ color: var(--accent); text-decoration: none; }}
  a:hover {{ text-decoration: underline; }}
  .nav-links {{ display: flex; gap: 8px; margin-top: 18px; flex-wrap: wrap; }}
  .btn-link {{
    text-decoration: none; font-size: 13px; color: var(--fg);
    background: var(--card-alt); border: 1px solid var(--border);
    padding: 7px 14px; border-radius: 9px; font-weight: 600;
  }}
  .btn-link:hover {{ border-color: var(--border-hover); text-decoration: none; }}
  h2 {{
    font-size: 12px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.9px;
    color: var(--muted); margin-bottom: 14px;
  }}
  .sc-grid {{
    display: grid; grid-template-columns: repeat(auto-fill, minmax(290px, 1fr)); gap: 8px;
  }}
  .sc-row {{
    display: flex; justify-content: space-between; align-items: center; gap: 10px;
    padding: 9px 12px; background: var(--card-alt); border: 1px solid var(--border);
    border-radius: 10px; font-size: 13px;
  }}
  .sc-desc {{ color: var(--fg); font-weight: 500; }}
  kbd {{
    font-family: monospace; font-size: 11.5px; font-weight: 600;
    background: var(--card); border: 1px solid var(--border);
    border-radius: 6px; padding: 2px 7px; color: var(--accent); white-space: nowrap;
  }}
</style>
</head>
<body>
  <div class="container">
    <div class="card">
      <div class="hero-row">
        <div class="logo-wrap">{logo_svg}</div>
        <div>
          <h1>Kestrel Browser</h1>
          <div class="badges">
            <span class="badge accent">v1.0.0-alpha</span>
            <span class="badge">Servo 0.9.0</span>
            <span class="badge">GTK4 Native</span>
            <span class="badge">adblock-rust</span>
          </div>
        </div>
      </div>
      <p>{desc}</p>
      <p><strong>{license_lbl}:</strong> GNU General Public License v3.0 · <strong>{repo_lbl}:</strong> <a href="https://github.com/LocShadowVN/kestrel-browser">github.com/LocShadowVN/kestrel-browser</a></p>
      <div class="nav-links">
        <a class="btn-link" href="kestrel://home">← {home_lbl}</a>
        <a class="btn-link" href="kestrel://settings">{settings_lbl}</a>
        <a class="btn-link" href="kestrel://bookmarks">{bookmarks_lbl}</a>
        <a class="btn-link" href="kestrel://history">{history_lbl}</a>
      </div>
    </div>

    <div class="card">
      <h2>{shortcuts_title}</h2>
      <div class="sc-grid">{sc_html}</div>
    </div>
  </div>
  <script>{shim}</script>
</body>
</html>"#,
        lang = escape_html(safe_lang),
        theme_class = theme_class,
        title = t("About Kestrel", "Giới thiệu Kestrel"),
        logo_svg = KESTREL_LOGO_SVG,
        desc = t(
            "An independent, pure-Rust, zero-telemetry Linux web browser pairing a native GTK4 chrome with the Servo 0.9 rendering engine, 6-slot shared-memory frame transport, and dual-layer ad & tracker Shields.",
            "Trình duyệt web độc lập viết hoàn toàn bằng Rust cho Linux, không thu thập dữ liệu, kết hợp giao diện GTK4 nguyên bản với nhân Servo 0.9, truyền khung hình bộ nhớ chia sẻ tốc độ cao và khiên chặn quảng cáo 2 tầng."
        ),
        license_lbl = t("License", "Giấy phép"),
        repo_lbl = t("Source", "Mã nguồn"),
        home_lbl = t("Home", "Trang chủ"),
        settings_lbl = t("Settings", "Cài đặt"),
        bookmarks_lbl = t("Bookmarks", "Dấu trang"),
        history_lbl = t("History", "Lịch sử"),
        shortcuts_title = t("Keyboard Shortcuts", "Phím tắt trình duyệt"),
        sc_html = sc_html,
        shim = NAV_SHIM,
    )
}
