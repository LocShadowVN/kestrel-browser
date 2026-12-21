// src-servo/src/internal_pages/settings.rs
#![forbid(unsafe_code)]
//! Trang cài đặt nội bộ — kestrel://settings.
//! Đồng bộ hóa trạng thái `.active` trên mọi nút chọn khi Restore Defaults hoặc khi sửa tay input.

use crate::internal_pages::{escape_html, NAV_SHIM};

#[allow(dead_code)]
pub fn render(
    lang: &str,
    homepage: &str,
    search_engine: &str,
    dark: bool,
    adblock_level: u8,
) -> String {
    render_full(
        lang,
        homepage,
        search_engine,
        dark,
        adblock_level,
        shared::DEFAULT_USER_AGENT,
        true,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn render_full(
    lang: &str,
    homepage: &str,
    search_engine: &str,
    dark: bool,
    adblock_level: u8,
    user_agent: &str,
    restore_session: bool,
    show_bookmarks_bar: bool,
) -> String {
    let vi = lang == "vi";
    let safe_lang = if vi { "vi" } else { "en" };
    let theme_class = if dark { "dark" } else { "light" };

    let en_active = if !vi { " active" } else { "" };
    let vi_active = if vi { " active" } else { "" };

    let dark_active = if dark { " active" } else { "" };
    let light_active = if !dark { " active" } else { "" };

    let bm_on_active = if show_bookmarks_bar { " active" } else { "" };
    let bm_off_active = if !show_bookmarks_bar { " active" } else { "" };

    let restore_on_active = if restore_session { " active" } else { "" };
    let restore_off_active = if !restore_session { " active" } else { "" };

    let ab_0_active = if adblock_level == 0 { " active" } else { "" };
    let ab_1_active = if adblock_level == 1 { " active" } else { "" };
    let ab_2_active = if adblock_level >= 2 { " active" } else { "" };

    let brave_active = if search_engine.contains("brave.com") {
        " active"
    } else {
        ""
    };
    let ddg_active = if search_engine.contains("duckduckgo.com") {
        " active"
    } else {
        ""
    };
    let google_active = if search_engine.contains("google.com") {
        " active"
    } else {
        ""
    };
    let bing_active = if search_engine.contains("bing.com") {
        " active"
    } else {
        ""
    };

    let ua_chrome_active = if user_agent.contains("Chrome/") {
        " active"
    } else {
        ""
    };
    let ua_ff_active = if user_agent.contains("Firefox/") && !user_agent.contains("Servo/") {
        " active"
    } else {
        ""
    };
    let ua_safari_active = if user_agent.contains("Version/") && user_agent.contains("Safari/") {
        " active"
    } else {
        ""
    };
    let ua_servo_active = if user_agent.contains("Servo/") {
        " active"
    } else {
        ""
    };

    let t = |en: &str, vn: &str| -> String {
        if vi {
            vn.to_string()
        } else {
            en.to_string()
        }
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="{lang}" class="{theme_class}">
<head>
<meta charset="utf-8">
<title>Kestrel — {title}</title>
<style>
  :root {{
    --bg: #0b0d13; --fg: #f1f5f9; --muted: #94a3b8;
    --card: #131722; --card-alt: #0f131d; --border: #23293a; --border-focus: #f59e0b;
    --accent: #f59e0b; --accent-soft: rgba(245, 158, 11, 0.14);
    --btn-bg: #f59e0b; --btn-fg: #0b0d13;
  }}
  html.light {{
    --bg: #f3f5f9; --fg: #0f172a; --muted: #475569;
    --card: #ffffff; --card-alt: #f1f5f9; --border: #d8dee9; --border-focus: #d97706;
    --accent: #d97706; --accent-soft: #fef3c7;
    --btn-bg: #d97706; --btn-fg: #ffffff;
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, Roboto, sans-serif;
    background: var(--bg); color: var(--fg); padding: 40px 24px 64px;
  }}
  .container {{ max-width: 720px; margin: 0 auto; }}
  .top-bar {{ display: flex; justify-content: space-between; align-items: center; margin-bottom: 24px; }}
  h1 {{ font-size: 26px; font-weight: 800; letter-spacing: -0.5px; }}
  .back-link {{
    font-size: 13px; color: var(--fg); text-decoration: none; font-weight: 600;
    padding: 7px 14px; border: 1px solid var(--border); border-radius: 9px; background: var(--card);
  }}
  .back-link:hover {{ border-color: var(--border-focus); }}
  h2 {{
    font-size: 11.5px; font-weight: 700; text-transform: uppercase;
    letter-spacing: 1px; color: var(--muted); margin: 26px 0 10px;
  }}
  .field {{
    background: var(--card); border: 1px solid var(--border);
    border-radius: 13px; padding: 16px 18px; margin-bottom: 10px;
  }}
  .field-header {{
    display: flex; justify-content: space-between; align-items: center;
    gap: 12px; flex-wrap: wrap;
  }}
  label {{ display: block; font-size: 13.5px; font-weight: 600; margin-bottom: 3px; }}
  .hint {{ font-size: 12px; color: var(--muted); margin-bottom: 10px; line-height: 1.45; }}
  input[type=text] {{
    width: 100%; padding: 9px 12px; font-size: 13.5px;
    border: 1px solid var(--border); border-radius: 9px;
    background: var(--bg); color: var(--fg); outline: none;
  }}
  input[type=text]:focus {{ border-color: var(--border-focus); }}
  .seg-group {{ display: flex; gap: 6px; flex-wrap: wrap; }}
  .seg-group .seg-btn, .presets .seg-btn {{
    padding: 8px 14px; font-size: 12.5px; font-weight: 600;
    border-radius: 9px; border: 1px solid var(--border);
    background: var(--card-alt); color: var(--muted); cursor: pointer;
  }}
  .seg-btn:hover {{ border-color: var(--border-focus); color: var(--fg); }}
  .seg-btn.active {{
    background: var(--btn-bg); color: var(--btn-fg); border-color: var(--btn-bg);
  }}
  .shield-cards {{ display: flex; gap: 8px; flex-wrap: wrap; margin-top: 6px; }}
  .shield-card {{
    flex: 1 1 180px; text-align: left; padding: 13px 14px;
    border-radius: 11px; border: 1px solid var(--border);
    background: var(--card-alt); color: var(--fg); cursor: pointer;
  }}
  .shield-card:hover {{ border-color: var(--border-focus); }}
  .shield-card.active {{
    background: var(--btn-bg); color: var(--btn-fg); border-color: var(--btn-bg);
  }}
  .shield-card-title {{ font-size: 13px; font-weight: 700; margin-bottom: 3px; }}
  .shield-card-desc {{ font-size: 11.5px; opacity: 0.82; }}
  .presets {{ display: flex; gap: 6px; flex-wrap: wrap; margin-bottom: 10px; }}
  .actions {{ margin-top: 20px; display: flex; gap: 10px; flex-wrap: wrap; align-items: center; }}
  .btn-primary {{
    padding: 9px 18px; font-size: 13.5px; font-weight: 700;
    border: 1px solid var(--btn-bg); border-radius: 9px; cursor: pointer;
    background: var(--btn-bg); color: var(--btn-fg);
  }}
  .btn-secondary {{
    padding: 9px 16px; font-size: 13px; font-weight: 600;
    border: 1px solid var(--border); border-radius: 9px; cursor: pointer;
    background: var(--card); color: var(--fg);
  }}
  .btn-secondary:hover {{ border-color: var(--border-focus); }}
  .status {{ font-size: 13px; font-weight: 600; color: var(--accent); min-height: 18px; }}
  .about-row {{
    display: flex; justify-content: space-between; align-items: center;
    padding: 12px 18px; font-size: 13.5px;
  }}
  .about-row + .about-row {{ border-top: 1px solid var(--border); }}
  .about-card {{
    background: var(--card); border: 1px solid var(--border);
    border-radius: 13px; overflow: hidden;
  }}
  a {{ color: var(--accent); text-decoration: none; }}
  a:hover {{ text-decoration: underline; }}
  .badge {{
    font-size: 11px; padding: 2px 8px; border-radius: 999px;
    background: var(--accent-soft); color: var(--accent); font-weight: 600;
  }}
</style>
</head>
<body>
<div class="container">
  <div class="top-bar">
    <h1>{title}</h1>
    <a class="back-link" href="kestrel://home">← {home_lbl}</a>
  </div>

  <form id="settings-form" action="kestrel://settings" method="get">
    <h2>{appearance}</h2>
    <div class="field">
      <div class="field-header">
        <div>
          <label>{theme_label}</label>
          <div class="hint" style="margin-bottom:0;">{dark_hint}</div>
        </div>
        <div class="seg-group" id="theme-group">
          <button type="button" class="seg-btn{dark_active}" data-theme="dark">{dark_btn}</button>
          <button type="button" class="seg-btn{light_active}" data-theme="light">{light_btn}</button>
        </div>
      </div>
    </div>

    <div class="field">
      <div class="field-header">
        <div>
          <label>{bm_bar_label}</label>
          <div class="hint" style="margin-bottom:0;">{bm_bar_hint}</div>
        </div>
        <div class="seg-group" id="bmbar-group">
          <button type="button" class="seg-btn{bm_on_active}" data-bmbar="true">{show_btn}</button>
          <button type="button" class="seg-btn{bm_off_active}" data-bmbar="false">{hide_btn}</button>
        </div>
      </div>
    </div>

    <div class="field">
      <div class="field-header">
        <div>
          <label>{language_label}</label>
          <div class="hint" style="margin-bottom:0;">{language_hint}</div>
        </div>
        <div class="seg-group" id="lang-group">
          <button type="button" class="seg-btn{en_active}" data-lang="en">English</button>
          <button type="button" class="seg-btn{vi_active}" data-lang="vi">Tiếng Việt</button>
        </div>
      </div>
    </div>

    <h2>{privacy}</h2>
    <div class="field">
      <label>{shields_label} <span class="badge">adblock-rust + Anti-Adblock</span></label>
      <div class="hint">{shields_hint}</div>
      <div class="shield-cards" id="shields-group">
        <button type="button" class="shield-card{ab_0_active}" data-level="0">
          <div class="shield-card-title">{ab_off_title}</div>
          <div class="shield-card-desc">{ab_off_desc}</div>
        </button>
        <button type="button" class="shield-card{ab_1_active}" data-level="1">
          <div class="shield-card-title">{ab_std_title}</div>
          <div class="shield-card-desc">EasyList + EasyPrivacy</div>
        </button>
        <button type="button" class="shield-card{ab_2_active}" data-level="2">
          <div class="shield-card-title">{ab_agg_title}</div>
          <div class="shield-card-desc">Standard + Fanboy's Annoyances</div>
        </button>
      </div>
    </div>

    <div class="field">
      <label for="user_agent">{ua_label} <span class="badge">{ua_badge}</span></label>
      <div class="hint">{ua_hint}</div>
      <div class="presets" id="ua-group">
        <button type="button" class="seg-btn{ua_chrome_active}" data-ua="{default_ua}">Chrome (Default)</button>
        <button type="button" class="seg-btn{ua_ff_active}" data-ua="Mozilla/5.0 (X11; Linux x86_64; rv:136.0) Gecko/20100101 Firefox/136.0">Firefox</button>
        <button type="button" class="seg-btn{ua_safari_active}" data-ua="Mozilla/5.0 (Macintosh; Intel Mac OS X 14_7_1) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.3 Safari/605.1.15">Safari</button>
        <button type="button" class="seg-btn{ua_servo_active}" data-ua="Mozilla/5.0 (X11; Linux x86_64; rv:136.0) Servo/0.9 Firefox/136.0">Servo Native</button>
      </div>
      <input type="text" id="user_agent" name="user_agent" value="{ua_value}">
    </div>

    <h2>{general}</h2>
    <div class="field">
      <div class="field-header">
        <div>
          <label>{restore_label}</label>
          <div class="hint" style="margin-bottom:0;">{restore_hint}</div>
        </div>
        <div class="seg-group" id="restore-group">
          <button type="button" class="seg-btn{restore_on_active}" data-restore="true">{restore_on_btn}</button>
          <button type="button" class="seg-btn{restore_off_active}" data-restore="false">{restore_off_btn}</button>
        </div>
      </div>
    </div>

    <div class="field">
      <label for="search_engine">{search_label}</label>
      <div class="hint">{search_hint}</div>
      <div class="presets" id="preset-group">
        <button type="button" class="seg-btn{brave_active}" data-url="https://search.brave.com/search?q=">Brave Search</button>
        <button type="button" class="seg-btn{ddg_active}" data-url="https://duckduckgo.com/?q=">DuckDuckGo</button>
        <button type="button" class="seg-btn{google_active}" data-url="https://www.google.com/search?q=">Google</button>
        <button type="button" class="seg-btn{bing_active}" data-url="https://www.bing.com/search?q=">Bing</button>
      </div>
      <input type="text" id="search_engine" name="search_engine" value="{search_value}">
    </div>

    <div class="field">
      <label for="homepage">{homepage_label}</label>
      <div class="hint">{homepage_hint}</div>
      <input type="text" id="homepage" name="homepage" value="{homepage_value}">
    </div>

    <div class="field">
      <div class="field-header">
        <div>
          <label>{clear_data_label}</label>
          <div class="hint" style="margin-bottom:0;">{clear_data_hint}</div>
        </div>
        <button type="button" id="clear-history-btn" class="btn-secondary">{clear_history_btn}</button>
      </div>
    </div>

    <div class="actions">
      <button type="submit" class="btn-primary">{save}</button>
      <button type="button" id="reset-btn" class="btn-secondary">{reset}</button>
      <span class="status" id="status" data-saved-msg="{saved_msg}" data-cleared-msg="{cleared_msg}"></span>
    </div>
  </form>

  <h2 id="about">{about}</h2>
  <div class="about-card" id="about-card">
    <div class="about-row"><span>{version_label}</span><span class="badge">1.0.0-alpha</span></div>
    <div class="about-row"><span>{engine_label}</span><span>Servo 0.9.0 + adblock-rust</span></div>
    <div class="about-row"><span>{license_label}</span><span>GPL-3.0</span></div>
    <div class="about-row"><span>{source_label}</span><a href="https://github.com/LocShadowVN/kestrel-browser">GitHub</a></div>
  </div>
</div>

<script>{shim}</script>
<script>
(function () {{
  var DEFAULT_UA = '{default_ua}';
  var DEFAULT_SEARCH = 'https://search.brave.com/search?q=';
  var DEFAULT_HOME = 'kestrel://home';

  var state = {{
    language: '{lang}',
    dark_theme: {dark_js},
    adblock_level: {adblock_level},
    restore_session: {restore_js},
    show_bookmarks_bar: {bmbar_js}
  }};

  var form = document.getElementById('settings-form');
  var statusEl = document.getElementById('status');
  var savedMsg = (statusEl && statusEl.getAttribute('data-saved-msg')) || 'Settings applied.';
  var clearedMsg = (statusEl && statusEl.getAttribute('data-cleared-msg')) || 'History cleared.';
  var searchInput = document.getElementById('search_engine');
  var homeInput = document.getElementById('homepage');
  var uaInput = document.getElementById('user_agent');

  function showStatus(msg) {{
    if (!statusEl) return;
    statusEl.textContent = '✓ ' + msg;
  }}

  function syncActiveButtons() {{
    document.querySelectorAll('#theme-group .seg-btn').forEach(function (b) {{
      var isDark = b.getAttribute('data-theme') === 'dark';
      b.classList.toggle('active', isDark === state.dark_theme);
    }});
    document.querySelectorAll('#bmbar-group .seg-btn').forEach(function (b) {{
      var show = b.getAttribute('data-bmbar') === 'true';
      b.classList.toggle('active', show === state.show_bookmarks_bar);
    }});
    document.querySelectorAll('#lang-group .seg-btn').forEach(function (b) {{
      b.classList.toggle('active', b.getAttribute('data-lang') === state.language);
    }});
    document.querySelectorAll('#restore-group .seg-btn').forEach(function (b) {{
      var isRestore = b.getAttribute('data-restore') === 'true';
      b.classList.toggle('active', isRestore === state.restore_session);
    }});
    document.querySelectorAll('#shields-group .shield-card').forEach(function (c) {{
      var lvl = parseInt(c.getAttribute('data-level') || '1', 10);
      c.classList.toggle('active', lvl === state.adblock_level);
    }});
    var curUa = (uaInput && uaInput.value.trim()) || '';
    document.querySelectorAll('#ua-group .seg-btn').forEach(function (b) {{
      b.classList.toggle('active', b.getAttribute('data-ua') === curUa);
    }});
    var curSearch = (searchInput && searchInput.value.trim()) || '';
    document.querySelectorAll('#preset-group .seg-btn').forEach(function (b) {{
      b.classList.toggle('active', b.getAttribute('data-url') === curSearch);
    }});
  }}

  function pushSettings() {{
    var payload = {{
      action: 'save-settings',
      homepage: (homeInput && homeInput.value.trim()) || DEFAULT_HOME,
      search_engine: (searchInput && searchInput.value.trim()) || DEFAULT_SEARCH,
      user_agent: (uaInput && uaInput.value.trim()) || DEFAULT_UA,
      language: state.language,
      dark_theme: state.dark_theme,
      adblock_level: state.adblock_level,
      restore_session: state.restore_session,
      show_bookmarks_bar: state.show_bookmarks_bar
    }};
    if (window.__kestrelSend) {{
      window.__kestrelSend(payload);
      showStatus(savedMsg);
    }}
  }}

  document.querySelectorAll('#theme-group .seg-btn').forEach(function (btn) {{
    btn.addEventListener('click', function () {{
      state.dark_theme = btn.getAttribute('data-theme') === 'dark';
      document.documentElement.className = state.dark_theme ? 'dark' : 'light';
      syncActiveButtons();
      pushSettings();
    }});
  }});

  document.querySelectorAll('#bmbar-group .seg-btn').forEach(function (btn) {{
    btn.addEventListener('click', function () {{
      state.show_bookmarks_bar = btn.getAttribute('data-bmbar') === 'true';
      syncActiveButtons();
      pushSettings();
    }});
  }});

  document.querySelectorAll('#lang-group .seg-btn').forEach(function (btn) {{
    btn.addEventListener('click', function () {{
      state.language = btn.getAttribute('data-lang') || 'en';
      syncActiveButtons();
      pushSettings();
    }});
  }});

  document.querySelectorAll('#restore-group .seg-btn').forEach(function (btn) {{
    btn.addEventListener('click', function () {{
      state.restore_session = btn.getAttribute('data-restore') === 'true';
      syncActiveButtons();
      pushSettings();
    }});
  }});

  document.querySelectorAll('#shields-group .shield-card').forEach(function (card) {{
    card.addEventListener('click', function () {{
      state.adblock_level = parseInt(card.getAttribute('data-level') || '1', 10);
      syncActiveButtons();
      pushSettings();
    }});
  }});

  document.querySelectorAll('#ua-group .seg-btn').forEach(function (btn) {{
    btn.addEventListener('click', function () {{
      if (uaInput) uaInput.value = btn.getAttribute('data-ua') || '';
      syncActiveButtons();
      pushSettings();
    }});
  }});

  document.querySelectorAll('#preset-group .seg-btn').forEach(function (btn) {{
    btn.addEventListener('click', function () {{
      if (searchInput) searchInput.value = btn.getAttribute('data-url') || '';
      syncActiveButtons();
      pushSettings();
    }});
  }});

  if (uaInput) uaInput.addEventListener('input', syncActiveButtons);
  if (searchInput) searchInput.addEventListener('input', syncActiveButtons);

  if (form) {{
    form.addEventListener('submit', function (e) {{
      e.preventDefault();
      syncActiveButtons();
      pushSettings();
    }});
  }}

  var resetBtn = document.getElementById('reset-btn');
  if (resetBtn) {{
    resetBtn.addEventListener('click', function () {{
      state.language = 'en';
      state.dark_theme = true;
      state.adblock_level = 1;
      state.restore_session = true;
      state.show_bookmarks_bar = false;
      document.documentElement.className = 'dark';
      if (homeInput) homeInput.value = DEFAULT_HOME;
      if (searchInput) searchInput.value = DEFAULT_SEARCH;
      if (uaInput) uaInput.value = DEFAULT_UA;
      syncActiveButtons();
      if (window.__kestrelSend) {{
        window.__kestrelSend({{ action: 'reset-settings' }});
        showStatus(savedMsg);
      }}
    }});
  }}

  var clearHistBtn = document.getElementById('clear-history-btn');
  if (clearHistBtn) {{
    clearHistBtn.addEventListener('click', function () {{
      if (window.__kestrelSend) {{
        window.__kestrelSend({{ action: 'clear-history' }});
        showStatus(clearedMsg);
      }}
    }});
  }}
}})();
</script>
</body>
</html>"#,
        lang = safe_lang,
        theme_class = theme_class,
        default_ua = escape_html(shared::DEFAULT_USER_AGENT),
        dark_js = if dark { "true" } else { "false" },
        restore_js = if restore_session { "true" } else { "false" },
        bmbar_js = if show_bookmarks_bar { "true" } else { "false" },
        adblock_level = adblock_level,
        title = t("Settings", "Cài đặt"),
        home_lbl = t("Home", "Trang chủ"),
        general = t("SEARCH & STARTUP", "TÌM KIẾM & KHỞI ĐỘNG"),
        appearance = t("APPEARANCE & LANGUAGE", "GIAO DIỆN & NGÔN NGỮ"),
        privacy = t("KESTREL SHIELDS & COMPATIBILITY", "KHIÊN CHẮN & TƯƠNG THÍCH WEB"),
        about = t("ABOUT KESTREL", "GIỚI THIỆU"),
        theme_label = t("Browser Theme", "Giao diện trình duyệt"),
        dark_btn = t("Dark", "Tối (Dark)"),
        light_btn = t("Light", "Sáng (Light)"),
        dark_hint = t(
            "Switch instantly across chrome, internal pages, and websites (prefers-color-scheme).",
            "Chuyển đổi tức thì cho giao diện, trang nội bộ và các website hỗ trợ Dark Mode."
        ),
        bm_bar_label = t("Quick Bookmarks Bar", "Thanh dấu trang nhanh"),
        bm_bar_hint = t(
            "Show saved bookmarks right below the address bar (Ctrl+Shift+B).",
            "Hiển thị thanh dấu trang ngay dưới thanh địa chỉ (Ctrl+Shift+B)."
        ),
        show_btn = t("Show", "Hiện"),
        hide_btn = t("Hide", "Ẩn"),
        language_label = t("Display Language", "Ngôn ngữ hiển thị"),
        language_hint = t(
            "Applies immediately to browser menus, tooltips, and all internal pages.",
            "Áp dụng ngay cho toàn bộ menu, thanh công cụ và các trang nội bộ."
        ),
        restore_label = t("On Startup", "Khi khởi động trình duyệt"),
        restore_hint = t(
            "Continue where you left off or start with a fresh Homepage tab.",
            "Khôi phục các tab từ phiên trước hoặc mở mới trang chủ."
        ),
        restore_on_btn = t("Restore Session", "Khôi phục phiên cũ"),
        restore_off_btn = t("Open Homepage", "Mở Trang chủ"),
        shields_label = t("Ad & Tracker Blocking Level", "Mức độ chặn quảng cáo & tracker"),
        shields_hint = t(
            "Click to switch protection mode immediately across all tabs.",
            "Nhấn để chuyển đổi chế độ bảo vệ ngay lập tức trên mọi tab."
        ),
        ab_off_title = t("Off (Shields Down)", "Tắt (Shields Off)"),
        ab_off_desc = t("No filtering", "Không chặn mạng"),
        ab_std_title = t("Standard", "Tiêu chuẩn"),
        ab_agg_title = t("Aggressive", "Mạnh (Khuyên dùng)"),
        ua_label = t("User-Agent Spoofing", "Giả lập định danh trình duyệt (User-Agent)"),
        ua_badge = t("Web Compatibility", "Tương thích Web"),
        ua_hint = t(
            "Defaults to Desktop Chrome so websites serve full modern layouts (applies immediately to new tabs).",
            "Mặc định giả lập Chrome để các trang web trả về giao diện đầy đủ (áp dụng ngay cho tab mới)."
        ),
        ua_value = escape_html(user_agent),
        homepage_label = t("Homepage URL", "Địa chỉ trang chủ"),
        homepage_hint = t(
            "Opened when clicking Home or opening a new tab (Ctrl+T).",
            "Trang mở khi nhấn nút Home hoặc mở tab mới (Ctrl+T)."
        ),
        homepage_value = escape_html(homepage),
        search_label = t("Search Engine", "Công cụ tìm kiếm"),
        search_hint = t(
            "Click a preset below or enter a custom query URL (supports %s placeholder).",
            "Chọn nhanh bên dưới hoặc nhập URL tìm kiếm tùy chỉnh (hỗ trợ %s)."
        ),
        search_value = escape_html(search_engine),
        clear_data_label = t("Browsing History", "Lịch sử duyệt web"),
        clear_data_hint = t(
            "Delete all recorded browsing history from local SQLite storage.",
            "Xóa toàn bộ lịch sử duyệt web khỏi bộ nhớ SQLite cục bộ."
        ),
        clear_history_btn = t("Clear History", "Xóa lịch sử"),
        save = t("Save Changes", "Lưu thay đổi"),
        reset = t("Restore Defaults", "Khôi phục mặc định"),
        saved_msg = escape_html(&t("Settings applied.", "Đã áp dụng cài đặt.")),
        cleared_msg = escape_html(&t("Browsing history cleared.", "Đã xóa lịch sử duyệt web.")),
        version_label = t("Version", "Phiên bản"),
        engine_label = t("Engine", "Nhân trình duyệt"),
        license_label = t("License", "Giấy phép"),
        source_label = t("Source Code", "Mã nguồn"),
        en_active = en_active,
        vi_active = vi_active,
        dark_active = dark_active,
        light_active = light_active,
        bm_on_active = bm_on_active,
        bm_off_active = bm_off_active,
        restore_on_active = restore_on_active,
        restore_off_active = restore_off_active,
        ab_0_active = ab_0_active,
        ab_1_active = ab_1_active,
        ab_2_active = ab_2_active,
        ua_chrome_active = ua_chrome_active,
        ua_ff_active = ua_ff_active,
        ua_safari_active = ua_safari_active,
        ua_servo_active = ua_servo_active,
        brave_active = brave_active,
        ddg_active = ddg_active,
        google_active = google_active,
        bing_active = bing_active,
        shim = NAV_SHIM,
    )
}
