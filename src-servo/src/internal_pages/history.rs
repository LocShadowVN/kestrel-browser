// src-servo/src/internal_pages/history.rs
#![forbid(unsafe_code)]
//! Trang lịch sử nội bộ — kestrel://history.

use crate::internal_pages::{escape_html, sanitize_href, NAV_SHIM};

pub fn render(records: &[(i64, String, String, Option<String>)], lang: &str, dark: bool) -> String {
    let vi = lang == "vi";
    let theme_class = if dark { "dark" } else { "light" };
    let muted_hex = if dark { "#94a3b8" } else { "#475569" };
    let t = |en: &str, vn: &str| -> String {
        if vi {
            vn.to_string()
        } else {
            en.to_string()
        }
    };

    let empty_msg = t("No browsing history yet.", "Chưa có lịch sử duyệt web nào.");

    let mut rows = String::new();
    for (id, url, title, ts) in records {
        let ts_display = ts.as_deref().unwrap_or("");
        let safe_url = sanitize_href(url);
        let display_title = if title.trim().is_empty() { url } else { title };
        rows.push_str(&format!(
            r#"<tr class="hist-row" data-search="{search}">
  <td class="title"><a class="title-link" href="{href}">{title}</a></td>
  <td class="url"><a href="{href}">{url_disp}</a></td>
  <td class="time">{time}</td>
  <td class="act">
    <a class="open-tab" href="{href}" target="_blank" title="{new_tab_tip}">↗</a>
    <button class="del-row" data-id="{id}" title="{del_tip}">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="{muted_hex}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>
    </button>
  </td>
</tr>"#,
            id = id,
            muted_hex = muted_hex,
            href = escape_html(&safe_url),
            title = escape_html(display_title),
            url_disp = escape_html(url),
            time = escape_html(ts_display),
            new_tab_tip = escape_html(&t("Open in new tab", "Mở trong tab mới")),
            del_tip = escape_html(&t("Delete entry", "Xóa mục này")),
            search = escape_html(&format!(
                "{} {}",
                display_title.to_lowercase(),
                url.to_lowercase()
            )),
        ));
    }

    let empty_row_style = if records.is_empty() {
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
    --card: #131722; --border: #23293a; --border-focus: #f59e0b;
    --accent: #f59e0b; --danger: #ef4444;
  }}
  html.light {{
    --bg: #f3f5f9; --fg: #0f172a; --muted: #475569;
    --card: #ffffff; --border: #d8dee9; --border-focus: #d97706;
    --accent: #d97706; --danger: #dc2626;
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, Roboto, sans-serif;
    background: var(--bg); color: var(--fg); padding: 40px 24px 64px;
  }}
  .container {{ max-width: 940px; margin: 0 auto; }}
  .header {{
    display: flex; justify-content: space-between; align-items: center;
    margin-bottom: 20px; flex-wrap: wrap; gap: 12px;
  }}
  .header-actions {{ display: flex; gap: 8px; align-items: center; }}
  h1 {{ font-size: 26px; font-weight: 800; letter-spacing: -0.5px; }}
  .count {{ font-size: 12.5px; color: var(--muted); margin-top: 3px; font-variant-numeric: tabular-nums; }}
  .clear-btn, .back-link {{
    padding: 7px 14px; border-radius: 9px; font-size: 13px; font-weight: 600;
    background: var(--card); color: var(--fg); text-decoration: none;
    border: 1px solid var(--border); cursor: pointer;
  }}
  .clear-btn:hover, .back-link:hover {{ border-color: var(--border-focus); }}
  .clear-btn.confirming {{ border-color: var(--danger); color: var(--danger); }}
  .filter-input {{
    width: 100%; padding: 10px 14px; margin-bottom: 14px; border-radius: 11px;
    border: 1px solid var(--border); background: var(--card); color: var(--fg); font-size: 13.5px; outline: none;
  }}
  .filter-input:focus {{ border-color: var(--border-focus); }}
  table {{
    width: 100%; border-collapse: collapse; background: var(--card);
    border: 1px solid var(--border); border-radius: 13px; overflow: hidden;
  }}
  th {{
    text-align: left; padding: 11px 16px; font-size: 11px; font-weight: 700;
    text-transform: uppercase; letter-spacing: 0.7px; color: var(--muted);
    border-bottom: 1px solid var(--border);
  }}
  td {{ padding: 11px 16px; font-size: 13px; border-bottom: 1px solid var(--border); }}
  tr:last-child td {{ border-bottom: none; }}
  .title {{ font-weight: 600; max-width: 260px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .title-link {{ color: var(--fg); text-decoration: none; }}
  .title-link:hover {{ color: var(--accent); text-decoration: underline; }}
  .url {{ max-width: 360px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .url a {{ color: var(--muted); text-decoration: none; }}
  .url a:hover {{ color: var(--fg); text-decoration: underline; }}
  .time {{ color: var(--muted); font-size: 12px; white-space: nowrap; font-variant-numeric: tabular-nums; }}
  .act {{ display: flex; gap: 4px; align-items: center; justify-content: flex-end; }}
  .open-tab, .del-row {{
    background: transparent; border: 1px solid transparent; color: var(--muted);
    border-radius: 7px; width: 26px; height: 26px; cursor: pointer; text-decoration: none;
    display: flex; align-items: center; justify-content: center; font-size: 13px;
  }}
  .open-tab:hover, .del-row:hover {{ border-color: var(--border-focus); color: var(--fg); }}
  .empty {{ text-align: center; color: var(--muted); padding: 38px; font-size: 13.5px; }}
</style>
</head>
<body>
  <div class="container">
    <div class="header">
      <div>
        <h1>{heading}</h1>
        <div class="count"><span id="hist-count-num">{count}</span> {entries_lbl}</div>
      </div>
      <div class="header-actions">
        <button id="clear-all" class="clear-btn" data-confirm="{confirm_lbl}">{clear_lbl}</button>
        <a class="back-link" href="kestrel://home">← {home_lbl}</a>
      </div>
    </div>

    <input type="text" id="hist-filter" class="filter-input" placeholder="{filter_ph}">

    <table>
      <thead><tr><th>{col_title}</th><th>URL</th><th>{col_time}</th><th></th></tr></thead>
      <tbody id="hist-body">
        {rows}
        <tr id="hist-empty-row" style="{empty_row_style}">
          <td colspan="4" class="empty">{empty_msg}</td>
        </tr>
      </tbody>
    </table>
  </div>
  <script>
    {shim}
    (function () {{
      var tbody = document.getElementById('hist-body');
      var countEl = document.getElementById('hist-count-num');
      var emptyRow = document.getElementById('hist-empty-row');

      function syncCount() {{
        var rows = tbody ? tbody.querySelectorAll('.hist-row') : [];
        if (countEl) countEl.textContent = String(rows.length);
        if (emptyRow) emptyRow.style.display = rows.length === 0 ? '' : 'none';
      }}

      var clearBtn = document.getElementById('clear-all');
      if (clearBtn) {{
        var armed = false;
        var origText = clearBtn.textContent;
        clearBtn.addEventListener('click', function () {{
          if (!armed) {{
            armed = true;
            clearBtn.classList.add('confirming');
            clearBtn.textContent = clearBtn.getAttribute('data-confirm') || 'Click again to confirm';
            setTimeout(function () {{
              armed = false;
              clearBtn.classList.remove('confirming');
              clearBtn.textContent = origText;
            }}, 3500);
            return;
          }}
          armed = false;
          clearBtn.classList.remove('confirming');
          clearBtn.textContent = origText;
          if (window.__kestrelSend) {{
            window.__kestrelSend({{ action: 'clear-history' }});
          }}
          if (tbody) {{
            tbody.querySelectorAll('.hist-row').forEach(function (r) {{ r.remove(); }});
          }}
          syncCount();
        }});
      }}

      document.addEventListener('click', function (e) {{
        var btn = e.target.closest('.del-row');
        if (!btn) return;
        var id = parseInt(btn.getAttribute('data-id'), 10);
        if (window.__kestrelSend) {{
          window.__kestrelSend({{ action: 'delete-history', id: id }});
        }}
        var tr = btn.closest('tr');
        if (tr) tr.remove();
        syncCount();
      }});

      var filterInput = document.getElementById('hist-filter');
      if (filterInput) {{
        filterInput.addEventListener('input', function () {{
          var q = filterInput.value.toLowerCase().trim();
          var visible = 0;
          document.querySelectorAll('#hist-body .hist-row').forEach(function (tr) {{
            var hay = tr.getAttribute('data-search') || '';
            var match = !q || hay.indexOf(q) !== -1;
            tr.style.display = match ? '' : 'none';
            if (match) visible++;
          }});
          if (emptyRow) emptyRow.style.display = visible === 0 ? '' : 'none';
        }});
      }}
    }})();
  </script>
</body>
</html>"#,
        lang = escape_html(lang),
        theme_class = theme_class,
        heading = t("Browsing History", "Lịch sử duyệt web"),
        count = records.len(),
        entries_lbl = t("entries", "mục"),
        clear_lbl = t("Clear History", "Xóa lịch sử"),
        confirm_lbl = escape_html(&t("Click again to confirm", "Nhấn lại để xác nhận xóa")),
        home_lbl = t("Home", "Trang chủ"),
        filter_ph = t("Search history...", "Tìm trong lịch sử..."),
        col_title = t("Title", "Tiêu đề"),
        col_time = t("Visited", "Thời gian"),
        rows = rows,
        empty_row_style = empty_row_style,
        empty_msg = empty_msg,
        shim = NAV_SHIM,
    )
}
