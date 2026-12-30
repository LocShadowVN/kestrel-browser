// src-servo/src/internal_pages/bookmarks.rs
#![forbid(unsafe_code)]
//! Trang bookmark nội bộ — kestrel://bookmarks.

use crate::internal_pages::{escape_html, host_label, sanitize_href, NAV_SHIM};

pub fn render(records: &[(i64, String, String)], lang: &str, dark: bool) -> String {
    let vi = lang == "vi";
    let theme_class = if dark { "dark" } else { "light" };
    let accent_hex = if dark { "#f59e0b" } else { "#d97706" };
    let muted_hex = if dark { "#94a3b8" } else { "#475569" };
    let t = |en: &str, vn: &str| -> String {
        if vi {
            vn.to_string()
        } else {
            en.to_string()
        }
    };

    let empty_text = t(
        "No bookmarks yet. Click the star icon in the address bar (or press Ctrl+D) to save a page.",
        "Chưa có trang đánh dấu nào. Nhấn biểu tượng ngôi sao trên thanh địa chỉ (hoặc Ctrl+D) để lưu trang.",
    );

    let mut rows = String::new();
    for (id, url, title) in records {
        let safe_url = sanitize_href(url);
        let display_title = if title.trim().is_empty() { url } else { title };
        let domain = host_label(url);
        rows.push_str(&format!(
            r#"<li class="item" data-search="{search_text}">
  <svg class="bm-icon" width="15" height="15" viewBox="0 0 24 24" fill="{accent_hex}" stroke="{accent_hex}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
  <a class="title" href="{href}">{title}</a>
  <span class="domain-pill">{domain}</span>
  <span class="url">{url_disp}</span>
  <a class="open-tab" href="{href}" target="_blank" title="{new_tab_tip}">↗</a>
  <button class="remove" data-id="{id}" data-url="{url_attr}" title="{remove_tip}">
    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="{muted_hex}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>
  </button>
</li>"#,
            id = id,
            accent_hex = accent_hex,
            muted_hex = muted_hex,
            href = escape_html(&safe_url),
            title = escape_html(display_title),
            domain = escape_html(&domain),
            url_disp = escape_html(url),
            url_attr = escape_html(url),
            new_tab_tip = escape_html(&t("Open in new tab", "Mở trong tab mới")),
            remove_tip = escape_html(&t("Remove bookmark", "Xóa dấu trang")),
            search_text = escape_html(&format!(
                "{} {}",
                display_title.to_lowercase(),
                url.to_lowercase()
            )),
        ));
    }

    let empty_style = if records.is_empty() {
        ""
    } else {
        "display:none;"
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="{lang}" class="{theme_class}">
<head>
<meta charset="utf-8">
<title>Kestrel — {heading}</title>
<style>
  :root {{
    --bg: #0b0d13; --fg: #f1f5f9; --muted: #94a3b8;
    --card: #131722; --card-alt: #0f131d; --border: #23293a; --border-focus: #f59e0b;
    --accent: #f59e0b; --accent-soft: rgba(245, 158, 11, 0.14);
    --btn-bg: #f59e0b; --btn-fg: #0b0d13;
  }}
  html.light {{
    --bg: #f3f5f9; --fg: #0f172a; --muted: #475569;
    --card: #ffffff; --card-alt: #f8fafc; --border: #d8dee9; --border-focus: #d97706;
    --accent: #d97706; --accent-soft: #fef3c7;
    --btn-bg: #d97706; --btn-fg: #ffffff;
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, Roboto, sans-serif;
    background: var(--bg); color: var(--fg); padding: 40px 24px 64px;
  }}
  .container {{ max-width: 860px; margin: 0 auto; }}
  .top-bar {{ display: flex; justify-content: space-between; align-items: center; margin-bottom: 20px; gap: 12px; flex-wrap: wrap; }}
  h1 {{ font-size: 26px; font-weight: 800; letter-spacing: -0.5px; }}
  .count {{ font-size: 12.5px; color: var(--muted); margin-top: 3px; font-variant-numeric: tabular-nums; }}
  .back-link {{
    font-size: 13px; color: var(--fg); text-decoration: none; font-weight: 600;
    padding: 7px 14px; border: 1px solid var(--border); border-radius: 9px; background: var(--card);
  }}
  .back-link:hover {{ border-color: var(--border-focus); }}
  .add-form {{
    display: flex; gap: 10px; margin-bottom: 14px; flex-wrap: wrap;
    background: var(--card); border: 1px solid var(--border); padding: 12px; border-radius: 13px;
  }}
  .add-form input {{
    flex: 1 1 200px; padding: 9px 12px; border-radius: 9px;
    border: 1px solid var(--border); background: var(--bg); color: var(--fg); font-size: 13.5px; outline: none;
  }}
  .add-form input:focus {{ border-color: var(--border-focus); }}
  .add-form button {{
    padding: 9px 18px; border-radius: 9px; border: none;
    background: var(--btn-bg); color: var(--btn-fg); font-size: 13px; font-weight: 700; cursor: pointer;
  }}
  .filter-input {{
    width: 100%; padding: 10px 14px; margin-bottom: 14px; border-radius: 11px;
    border: 1px solid var(--border); background: var(--card); color: var(--fg); font-size: 13.5px; outline: none;
  }}
  .filter-input:focus {{ border-color: var(--border-focus); }}
  ul {{ list-style: none; }}
  .item {{
    display: flex; align-items: center; gap: 11px; padding: 12px 15px;
    background: var(--card); border: 1px solid var(--border);
    border-radius: 11px; margin-bottom: 8px;
  }}
  .bm-icon {{ color: var(--accent); flex-shrink: 0; }}
  .item .title {{
    font-weight: 600; font-size: 13.5px; color: var(--fg); text-decoration: none;
    flex: 0 1 260px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }}
  .item .title:hover {{ color: var(--accent); text-decoration: underline; }}
  .domain-pill {{
    font-size: 11px; font-weight: 600; color: var(--muted);
    background: var(--card-alt); border: 1px solid var(--border);
    border-radius: 6px; padding: 2px 7px; white-space: nowrap; flex-shrink: 0;
  }}
  .item .url {{
    color: var(--muted); font-size: 12px; flex: 1 1 auto;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }}
  .open-tab, .item .remove {{
    background: transparent; border: 1px solid transparent; text-decoration: none;
    color: var(--muted); border-radius: 7px; width: 28px; height: 28px; font-size: 13px;
    cursor: pointer; display: flex; align-items: center; justify-content: center; flex-shrink: 0;
  }}
  .open-tab:hover, .item .remove:hover {{ border-color: var(--border-focus); color: var(--fg); }}
  .empty {{
    color: var(--muted); padding: 38px; text-align: center; font-size: 13.5px;
    background: var(--card); border: 1px solid var(--border);
    border-radius: 12px; list-style: none;
  }}
</style>
</head>
<body>
  <div class="container">
    <div class="top-bar">
      <div>
        <h1>{heading}</h1>
        <div class="count"><span id="bm-count-num">{count}</span> {items_lbl}</div>
      </div>
      <a class="back-link" href="kestrel://home">← {home_lbl}</a>
    </div>

    <form id="add-bm-form" class="add-form">
      <input type="text" id="bm-title" placeholder="{title_ph}">
      <input type="text" id="bm-url" placeholder="https://example.com" required>
      <button type="submit">{add_btn}</button>
    </form>

    <input type="text" id="bm-filter" class="filter-input" placeholder="{search_ph}">

    <ul id="bm-list">{rows}</ul>
    <div id="bm-empty" class="empty" style="{empty_style}">{empty_text}</div>
  </div>
  <script>
    {shim}
    (function () {{
      var listEl = document.getElementById('bm-list');
      var countEl = document.getElementById('bm-count-num');
      var emptyEl = document.getElementById('bm-empty');

      function normalizeBookmarkUrl(raw) {{
        var u = (raw || '').trim();
        if (!u) return '';
        var lower = u.toLowerCase();
        if (lower.indexOf('javascript:') === 0 || lower.indexOf('data:') === 0 || lower.indexOf('vbscript:') === 0) {{
          return '';
        }}
        if (lower.indexOf('http://') === 0 || lower.indexOf('https://') === 0 || lower.indexOf('kestrel://') === 0) {{
          return u;
        }}
        return 'https://' + u;
      }}

      function syncCount() {{
        var items = listEl ? listEl.querySelectorAll('.item') : [];
        if (countEl) countEl.textContent = String(items.length);
        if (emptyEl) emptyEl.style.display = items.length === 0 ? 'block' : 'none';
      }}

      function prependBookmarkDom(title, url) {{
        if (!listEl) return;
        var existingBtns = listEl.querySelectorAll('.remove');
        for (var i = 0; i < existingBtns.length; i++) {{
          if (existingBtns[i].getAttribute('data-url') === url) {{
            var existingLi = existingBtns[i].closest('.item');
            if (existingLi) {{
              var titleLink = existingLi.querySelector('.title');
              if (titleLink) titleLink.textContent = title;
              existingLi.setAttribute('data-search', (title + ' ' + url).toLowerCase());
              return;
            }}
          }}
        }}

        var li = document.createElement('li');
        li.className = 'item';
        li.setAttribute('data-search', (title + ' ' + url).toLowerCase());

        var iconWrap = document.createElement('span');
        iconWrap.innerHTML = '<svg class="bm-icon" width="15" height="15" viewBox="0 0 24 24" fill="{accent_hex}" stroke="{accent_hex}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>';
        if (iconWrap.firstChild) li.appendChild(iconWrap.firstChild);

        var a = document.createElement('a');
        a.className = 'title';
        a.href = url;
        a.textContent = title;

        var host = url;
        try {{ host = new URL(url).hostname || url; }} catch (_) {{}}
        var pill = document.createElement('span');
        pill.className = 'domain-pill';
        pill.textContent = host;

        var span = document.createElement('span');
        span.className = 'url';
        span.textContent = url;

        var openA = document.createElement('a');
        openA.className = 'open-tab';
        openA.href = url;
        openA.target = '_blank';
        openA.textContent = '↗';

        var btn = document.createElement('button');
        btn.className = 'remove';
        btn.setAttribute('data-url', url);
        btn.title = 'Remove';
        btn.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="{muted_hex}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>';

        li.appendChild(a);
        li.appendChild(pill);
        li.appendChild(span);
        li.appendChild(openA);
        li.appendChild(btn);
        listEl.insertBefore(li, listEl.firstChild);
        syncCount();
      }}

      document.addEventListener('click', function (e) {{
        var btn = e.target.closest('.remove');
        if (!btn) return;
        e.preventDefault();
        var idAttr = btn.getAttribute('data-id');
        var urlAttr = btn.getAttribute('data-url');
        if (window.__kestrelSend) {{
          var payload = {{ action: 'remove-bookmark' }};
          if (idAttr) payload.id = parseInt(idAttr, 10);
          if (urlAttr) payload.url = urlAttr;
          window.__kestrelSend(payload);
        }}
        var li = btn.closest('.item');
        if (li) li.remove();
        syncCount();
      }});

      var addForm = document.getElementById('add-bm-form');
      if (addForm) {{
        addForm.addEventListener('submit', function (e) {{
          e.preventDefault();
          var titleInput = document.getElementById('bm-title');
          var urlInput = document.getElementById('bm-url');
          var url = normalizeBookmarkUrl(urlInput.value);
          if (!url) return;
          var title = titleInput.value.trim() || url;
          prependBookmarkDom(title, url);
          if (window.__kestrelSend) {{
            window.__kestrelSend({{
              action: 'add-bookmark',
              title: title,
              url: url
            }});
          }}
          titleInput.value = '';
          urlInput.value = '';
        }});
      }}

      var filterInput = document.getElementById('bm-filter');
      if (filterInput) {{
        filterInput.addEventListener('input', function () {{
          var q = filterInput.value.toLowerCase().trim();
          var visible = 0;
          document.querySelectorAll('#bm-list .item').forEach(function (li) {{
            var hay = li.getAttribute('data-search') || '';
            var match = !q || hay.indexOf(q) !== -1;
            li.style.display = match ? 'flex' : 'none';
            if (match) visible++;
          }});
          if (emptyEl) emptyEl.style.display = visible === 0 ? 'block' : 'none';
        }});
      }}
    }})();
  </script>
</body>
</html>"#,
        lang = escape_html(lang),
        theme_class = theme_class,
        accent_hex = accent_hex,
        muted_hex = muted_hex,
        heading = t("Bookmarks", "Dấu trang"),
        count = records.len(),
        items_lbl = t("saved items", "trang đã lưu"),
        home_lbl = t("Home", "Trang chủ"),
        title_ph = t("Title (optional)", "Tiêu đề (tùy chọn)"),
        add_btn = t("Add Bookmark", "Thêm dấu trang"),
        search_ph = t("Filter bookmarks...", "Tìm kiếm trong dấu trang..."),
        rows = rows,
        empty_style = empty_style,
        empty_text = empty_text,
        shim = NAV_SHIM,
    )
}
