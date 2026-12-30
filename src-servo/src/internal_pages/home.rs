// src-servo/src/internal_pages/home.rs
#![forbid(unsafe_code)]
//! Trang chủ nội bộ — kestrel://home.
//! Thiết kế Dashboard Obsidian Carbon & Alabaster Light với Logo Kestrel Falcon,
//! thống kê Kestrel Shields trực quan, tìm kiếm thông minh và lưới truy cập nhanh.

use crate::internal_pages::{escape_html, host_label, logo_svg_sized, sanitize_href, NAV_SHIM};

fn search_engine_name(search_engine: &str) -> &'static str {
    let s = search_engine.to_ascii_lowercase();
    if s.contains("brave.com") {
        "Brave Search"
    } else if s.contains("duckduckgo.com") {
        "DuckDuckGo"
    } else if s.contains("google.com") {
        "Google"
    } else if s.contains("bing.com") {
        "Bing"
    } else if s.contains("kagi.com") {
        "Kagi"
    } else if s.contains("startpage.com") {
        "Startpage"
    } else {
        "Custom Search"
    }
}

#[allow(dead_code)]
pub fn render(
    lang: &str,
    dark: bool,
    bookmark_count: usize,
    history_count: usize,
    adblock_level: u8,
) -> String {
    render_dashboard(
        lang,
        dark,
        bookmark_count,
        history_count,
        adblock_level,
        0,
        "https://search.brave.com/search?q=",
        &[],
    )
}

#[allow(clippy::too_many_arguments)]
pub fn render_dashboard(
    lang: &str,
    dark: bool,
    bookmark_count: usize,
    history_count: usize,
    adblock_level: u8,
    total_blocked: u64,
    search_engine: &str,
    top_bookmarks: &[(String, String)],
) -> String {
    let vi = lang == "vi";
    let safe_lang = if vi { "vi" } else { "en" };
    let theme_class = if dark { "dark" } else { "light" };
    let muted_hex = if dark { "#94a3b8" } else { "#475569" };
    let accent_hex = if dark { "#f59e0b" } else { "#d97706" };

    let t = |en: &str, vn: &str| -> String {
        if vi {
            vn.to_string()
        } else {
            en.to_string()
        }
    };

    let shield_status = match adblock_level {
        0 => t("Off", "Tắt"),
        2 => t("Aggressive", "Mạnh"),
        _ => t("Standard", "Tiêu chuẩn"),
    };
    let shield_dot_class = match adblock_level {
        0 => "dot-off",
        2 => "dot-agg",
        _ => "dot-std",
    };

    let kb_saved = total_blocked.saturating_mul(28);
    let data_saved_str = if kb_saved >= 1024 * 1024 {
        format!("{:.2} GB", (kb_saved as f64) / (1024.0 * 1024.0))
    } else if kb_saved >= 1024 {
        format!("{:.1} MB", (kb_saved as f64) / 1024.0)
    } else {
        format!("{} KB", kb_saved)
    };

    let engine_badge = search_engine_name(search_engine);

    let mut pinned_section = String::new();
    if !top_bookmarks.is_empty() {
        pinned_section.push_str(&format!(
            r#"<div class="section-label">{}</div><div class="quick-grid">"#,
            t("Your Bookmarks", "Dấu trang của bạn")
        ));
        for (url, title) in top_bookmarks.iter().take(6) {
            let safe_url = sanitize_href(url);
            let domain = host_label(url);
            let display = if title.trim().is_empty() {
                domain.as_str()
            } else {
                title.as_str()
            };
            let monogram: String = display
                .chars()
                .filter(|c| c.is_alphanumeric())
                .take(2)
                .collect::<String>()
                .to_uppercase();
            let badge_txt = if monogram.is_empty() {
                "★".to_string()
            } else {
                monogram
            };
            pinned_section.push_str(&format!(
                r#"<a class="site-tile pinned" href="{href}">
                  <div class="site-badge accent">{badge}</div>
                  <div class="site-info">
                    <div class="site-name">{name}</div>
                    <div class="site-domain">{domain}</div>
                  </div>
                </a>"#,
                href = escape_html(&safe_url),
                badge = escape_html(&badge_txt),
                name = escape_html(display),
                domain = escape_html(&domain),
            ));
        }
        pinned_section.push_str("</div>");
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="{lang}" class="{theme_class}">
<head>
<meta charset="utf-8">
<title>Kestrel — {title}</title>
<style>
  :root {{
    --bg: #0b0d13;
    --fg: #f1f5f9;
    --muted: #94a3b8;
    --card: #131722;
    --card-hover: #1a2030;
    --border: #23293a;
    --border-hover: #475569;
    --accent: #f59e0b;
    --accent-soft: rgba(245, 158, 11, 0.14);
    --success: #22c55e;
  }}
  html.light {{
    --bg: #f3f5f9;
    --fg: #0f172a;
    --muted: #475569;
    --card: #ffffff;
    --card-hover: #f8fafc;
    --border: #d8dee9;
    --border-hover: #94a3b8;
    --accent: #d97706;
    --accent-soft: #fef3c7;
    --success: #16a34a;
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, Roboto, sans-serif;
    background-color: var(--bg);
    color: var(--fg);
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 40px 24px 28px;
  }}
  a:focus-visible, button:focus-visible, input:focus-visible {{
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }}
  .hero {{
    display: flex;
    flex-direction: column;
    align-items: center;
    margin-bottom: 24px;
  }}
  .brand {{
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 14px;
    margin-bottom: 8px;
  }}
  .brand-mark {{
    width: 52px;
    height: 52px;
    flex-shrink: 0;
  }}
  .brand-mark svg {{
    width: 100%;
    height: 100%;
    display: block;
  }}
  .brand-text {{
    display: flex;
    align-items: baseline;
    gap: 10px;
  }}
  .logo {{
    font-size: 34px;
    font-weight: 800;
    letter-spacing: -1px;
    color: var(--fg);
  }}
  .engine-pill {{
    font-size: 11px;
    font-weight: 700;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent);
    letter-spacing: 0.3px;
  }}
  .tagline {{
    color: var(--muted);
    font-size: 13.5px;
    text-align: center;
  }}
  .search-form {{
    width: 100%;
    max-width: 640px;
    display: flex;
    align-items: center;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 16px;
    padding: 6px 8px 6px 16px;
    margin-bottom: 26px;
    transition: border-color 140ms ease, box-shadow 140ms ease;
  }}
  .search-form:focus-within {{
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }}
  .search-icon {{
    color: var(--muted);
    margin-right: 10px;
    flex-shrink: 0;
  }}
  .search-input {{
    flex: 1 1 auto;
    width: 100%;
    padding: 10px 4px;
    font-size: 15px;
    border: none;
    background: transparent;
    color: var(--fg);
    outline: none;
  }}
  .search-engine-tag {{
    font-size: 11px;
    font-weight: 600;
    color: var(--muted);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 7px;
    padding: 3px 8px;
    margin-right: 6px;
    white-space: nowrap;
  }}
  .kbd-hint {{
    font-family: monospace;
    font-size: 11px;
    color: var(--muted);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 2px 7px;
    margin-right: 6px;
  }}
  .search-btn {{
    background: var(--accent);
    border: none;
    color: #0b0d13;
    width: 36px;
    height: 36px;
    border-radius: 10px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: opacity 120ms ease;
  }}
  .search-btn:hover {{ opacity: 0.9; }}
  .stats-strip {{
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    width: 100%;
    max-width: 720px;
    margin-bottom: 28px;
  }}
  .stat-box {{
    flex: 1 1 156px;
    min-width: 148px;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 13px;
    padding: 14px 16px;
    text-decoration: none;
    color: var(--fg);
    cursor: pointer;
    transition: border-color 130ms ease, background-color 130ms ease;
  }}
  .stat-box:hover {{
    border-color: var(--border-hover);
    background: var(--card-hover);
  }}
  .stat-val {{
    font-size: 22px;
    font-weight: 700;
    letter-spacing: -0.5px;
    font-variant-numeric: tabular-nums;
    margin-bottom: 3px;
    display: flex;
    align-items: center;
    gap: 8px;
  }}
  .stat-lbl {{
    font-size: 11.5px;
    color: var(--muted);
  }}
  .dot {{
    width: 8px;
    height: 8px;
    border-radius: 50%;
    display: inline-block;
  }}
  .dot-std {{ background: var(--success); }}
  .dot-agg {{ background: var(--accent); }}
  .dot-off {{ background: var(--muted); }}
  .section-label {{
    width: 100%;
    max-width: 720px;
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.8px;
    color: var(--muted);
    margin: 2px 0 10px 4px;
  }}
  .quick-grid {{
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    width: 100%;
    max-width: 720px;
    margin-bottom: 22px;
  }}
  .site-tile {{
    flex: 1 1 164px;
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 11px 13px;
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 12px;
    color: var(--fg);
    text-decoration: none;
    cursor: pointer;
    transition: border-color 130ms ease, background-color 130ms ease;
    min-width: 0;
  }}
  .site-tile:hover {{
    background: var(--card-hover);
    border-color: var(--border-hover);
  }}
  .site-badge {{
    width: 32px;
    height: 32px;
    border-radius: 9px;
    background: var(--bg);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 11.5px;
    font-weight: 700;
    color: var(--fg);
    flex-shrink: 0;
  }}
  .site-badge.accent {{
    background: var(--accent-soft);
    border-color: transparent;
    color: var(--accent);
  }}
  .site-info {{
    overflow: hidden;
    min-width: 0;
  }}
  .site-name {{
    font-size: 13px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .site-domain {{
    font-size: 11px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .footer {{
    margin-top: auto;
    padding-top: 28px;
    font-size: 12px;
    color: var(--muted);
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    align-items: center;
    justify-content: center;
  }}
  .footer a {{
    color: var(--muted);
    text-decoration: none;
  }}
  .footer a:hover {{
    color: var(--fg);
  }}
  @media (prefers-reduced-motion: reduce) {{
    *, *::before, *::after {{ transition: none !important; }}
  }}
</style>
</head>
<body>
  <div class="hero">
    <div class="brand">
      <div class="brand-mark">{logo_svg}</div>
      <div class="brand-text">
        <div class="logo">Kestrel</div>
        <span class="engine-pill">Servo 0.9</span>
      </div>
    </div>
    <div class="tagline">{tagline}</div>
  </div>

  <form id="home-search-form" class="search-form" action="https://search.brave.com/search" method="get">
    <svg class="search-icon" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="{muted_hex}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>
    </svg>
    <input id="home-search-input" class="search-input" type="text" name="q" placeholder="{search_placeholder}" autocomplete="off" autofocus>
    <span class="search-engine-tag">{engine_badge}</span>
    <span class="kbd-hint">/</span>
    <button id="home-search-btn" class="search-btn" type="submit" title="Go" aria-label="Search">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#0b0d13" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>
      </svg>
    </button>
  </form>

  <div class="stats-strip">
    <a class="stat-box" href="kestrel://settings">
      <div class="stat-val"><span class="dot {shield_dot_class}"></span>{total_blocked}</div>
      <div class="stat-lbl">{blocked_lbl} ({shield_status})</div>
    </a>
    <a class="stat-box" href="kestrel://settings">
      <div class="stat-val">{data_saved}</div>
      <div class="stat-lbl">{saved_data_lbl}</div>
    </a>
    <a class="stat-box" href="kestrel://bookmarks">
      <div class="stat-val">{bookmark_count}</div>
      <div class="stat-lbl">{bookmarks_card} (Ctrl+B)</div>
    </a>
    <a class="stat-box" href="kestrel://history">
      <div class="stat-val">{history_count}</div>
      <div class="stat-lbl">{history_card} (Ctrl+H)</div>
    </a>
  </div>

  {pinned_section}

  <div class="section-label">{quick_lbl}</div>
  <div class="quick-grid">
    <a class="site-tile" href="https://github.com">
      <div class="site-badge">GH</div>
      <div class="site-info"><div class="site-name">GitHub</div><div class="site-domain">github.com</div></div>
    </a>
    <a class="site-tile" href="https://search.brave.com">
      <div class="site-badge">BR</div>
      <div class="site-info"><div class="site-name">Brave Search</div><div class="site-domain">search.brave.com</div></div>
    </a>
    <a class="site-tile" href="https://duckduckgo.com">
      <div class="site-badge">DD</div>
      <div class="site-info"><div class="site-name">DuckDuckGo</div><div class="site-domain">duckduckgo.com</div></div>
    </a>
    <a class="site-tile" href="https://vnexpress.net">
      <div class="site-badge">VN</div>
      <div class="site-info"><div class="site-name">VnExpress</div><div class="site-domain">vnexpress.net</div></div>
    </a>
    <a class="site-tile" href="https://en.wikipedia.org">
      <div class="site-badge">WK</div>
      <div class="site-info"><div class="site-name">Wikipedia</div><div class="site-domain">wikipedia.org</div></div>
    </a>
    <a class="site-tile" href="https://news.ycombinator.com">
      <div class="site-badge">YC</div>
      <div class="site-info"><div class="site-name">Hacker News</div><div class="site-domain">news.ycombinator.com</div></div>
    </a>
    <a class="site-tile" href="https://www.rust-lang.org">
      <div class="site-badge">RS</div>
      <div class="site-info"><div class="site-name">Rust</div><div class="site-domain">rust-lang.org</div></div>
    </a>
    <a class="site-tile" href="kestrel://settings">
      <div class="site-badge accent">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="{accent_hex}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
      </div>
      <div class="site-info"><div class="site-name">{settings_card}</div><div class="site-domain">kestrel://settings</div></div>
    </a>
  </div>

  <div class="footer">
    <span>Kestrel Browser</span>
    <span>·</span>
    <a href="kestrel://bookmarks">{bookmarks_card}</a>
    <span>·</span>
    <a href="kestrel://history">{history_card}</a>
    <span>·</span>
    <a href="kestrel://settings">{settings_card}</a>
    <span>·</span>
    <a href="kestrel://about">{about_lbl}</a>
  </div>

  <script>
    {shim}
    (function () {{
      var form = document.getElementById('home-search-form');
      var input = document.getElementById('home-search-input');
      var btn = document.getElementById('home-search-btn');

      function triggerSearch(e) {{
        if (!input) return;
        var q = input.value.trim();
        if (!q) {{
          if (e) e.preventDefault();
          return;
        }}
        if (window.__kestrelSend && window.__kestrelSend({{ action: 'navigate', url: q }})) {{
          if (e) e.preventDefault();
        }}
      }}

      if (form) form.addEventListener('submit', triggerSearch);
      if (btn) btn.addEventListener('click', triggerSearch);
      if (input) {{
        input.addEventListener('keydown', function (e) {{
          if (e.key === 'Enter' || e.keyCode === 13) triggerSearch(e);
        }});
      }}

      document.addEventListener('keydown', function (e) {{
        if (e.key === '/' && document.activeElement !== input) {{
          e.preventDefault();
          if (input) {{ input.focus(); input.select(); }}
        }}
      }});
    }})();
  </script>
</body>
</html>"##,
        lang = escape_html(safe_lang),
        theme_class = theme_class,
        title = t("New Tab", "Tab mới"),
        logo_svg = logo_svg_sized(52),
        muted_hex = muted_hex,
        accent_hex = accent_hex,
        engine_badge = escape_html(engine_badge),
        shield_dot_class = shield_dot_class,
        total_blocked = total_blocked,
        blocked_lbl = t("Ads & Trackers Blocked", "Quảng cáo & Tracker đã chặn"),
        data_saved = data_saved_str,
        saved_data_lbl = t("Est. Data Saved", "Dung lượng tiết kiệm"),
        tagline = t(
            "Fast, zero-telemetry Rust browser built on Servo 0.9 & GTK4",
            "Trình duyệt thuần Rust tốc độ cao, không theo dõi trên nền Servo 0.9 & GTK4"
        ),
        search_placeholder = t(
            "Search the web or type a URL...",
            "Tìm kiếm trên web hoặc nhập địa chỉ URL..."
        ),
        bookmarks_card = t("Bookmarks", "Dấu trang"),
        bookmark_count = bookmark_count,
        history_card = t("History", "Lịch sử"),
        history_count = history_count,
        settings_card = t("Settings", "Cài đặt"),
        quick_lbl = t("Quick Access", "Truy cập nhanh"),
        about_lbl = t("About & Shortcuts", "Giới thiệu & Phím tắt"),
        shield_status = shield_status,
        pinned_section = pinned_section,
        shim = NAV_SHIM,
    )
}
