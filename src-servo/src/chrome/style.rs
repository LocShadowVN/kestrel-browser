// src-servo/src/chrome/style.rs
#![forbid(unsafe_code)]
//! Global GTK4 CSS cho Kestrel Browser — Obsidian Carbon Dark & Alabaster Light
//! với điểm nhấn thương hiệu Falcon Amber (#F59E0B / #D97706), độ tương phản WCAG AA (>=4.5:1),
//! focus ring chuẩn tiếp cận bàn phím và chuyển động tinh tế.

const CSS: &str = r#"
/* ============================================================
   WINDOW & THEME PALETTE
   ============================================================ */
window.kestrel-window {
    background-color: #0b0d13;
    color: #f1f5f9;
}

window.kestrel-window.theme-light {
    background-color: #eef1f7;
    color: #0f172a;
}

/* Chuyển các icon SVG đơn sắc sáng sang màu than chì sắc nét trong Light Mode,
   đồng thời giữ nguyên màu gốc cho các icon màu thương hiệu / trạng thái (.kestrel-color-icon). */
window.theme-light .kestrel-tabs-scroll image:not(.kestrel-color-icon),
window.theme-light .kestrel-toolbar button.kestrel-toolbar-button image:not(.kestrel-color-icon),
window.theme-light .kestrel-toolbar menubutton.kestrel-toolbar-button image:not(.kestrel-color-icon),
window.theme-light .kestrel-omnibox-security image:not(.kestrel-color-icon),
window.theme-light .kestrel-omnibox-shield image:not(.kestrel-color-icon),
window.theme-light .kestrel-find-bar image:not(.kestrel-color-icon),
window.theme-light .kestrel-bookmarks-bar image:not(.kestrel-color-icon),
window.theme-light popover image:not(.kestrel-color-icon) {
    filter: brightness(0.22);
}

window.theme-light button.kestrel-omnibox-action:not(.bookmarked) image {
    filter: brightness(0.26);
}

/* Accessible keyboard focus indicator */
window.kestrel-window button:focus-visible,
window.kestrel-window togglebutton:focus-visible,
window.kestrel-window menubutton > button:focus-visible {
    outline: 2px solid rgba(245, 158, 11, 0.72);
    outline-offset: -2px;
}
window.theme-light button:focus-visible,
window.theme-light togglebutton:focus-visible,
window.theme-light menubutton > button:focus-visible {
    outline: 2px solid rgba(217, 119, 6, 0.75);
    outline-offset: -2px;
}

/* ============================================================
   INTEGRATED CSD TITLEBAR & TAB STRIP
   ============================================================ */
windowhandle.kestrel-titlebar {
    background: #090b10;
    border-bottom: 1px solid #181c28;
}
window.theme-light windowhandle.kestrel-titlebar {
    background: #dfe4ef;
    border-bottom: 1px solid #c9d0df;
}

.kestrel-tab-strip {
    background: transparent;
    padding: 5px 8px 0 10px;
    min-height: 40px;
}

.kestrel-brand-badge {
    margin: 0 8px 5px 2px;
    opacity: 0.96;
}

.kestrel-window-controls {
    margin: 0 0 4px 6px;
}
.kestrel-window-controls > button {
    background: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    min-width: 28px;
    min-height: 28px;
    border-radius: 7px;
    margin: 0 2px;
    color: #cbd5e1;
    transition: background-color 90ms ease, color 90ms ease;
}
.kestrel-window-controls > button:hover {
    background: rgba(255, 255, 255, 0.10);
    color: #ffffff;
}
.kestrel-window-controls > button.close:hover {
    background: #dc2626;
    color: #ffffff;
}
window.theme-light .kestrel-window-controls > button {
    color: #334155;
}
window.theme-light .kestrel-window-controls > button:hover {
    background: rgba(15, 23, 42, 0.08);
    color: #0f172a;
}
window.theme-light .kestrel-window-controls > button.close:hover {
    background: #dc2626;
    color: #ffffff;
}

.kestrel-tabs-scroll {
    background: transparent;
    border: none;
}
.kestrel-tabs-scroll scrollbar {
    min-height: 0;
    min-width: 0;
    opacity: 0;
    background: transparent;
}

.kestrel-tabs-area {
    min-height: 35px;
}

.kestrel-tab {
    background: transparent;
    border: 1px solid transparent;
    border-bottom: none;
    border-radius: 9px 9px 0 0;
    min-height: 34px;
    min-width: 144px;
    margin: 0 2px;
    color: #94a3b8;
    transition: background-color 110ms ease, border-color 110ms ease, color 110ms ease;
}
.kestrel-tab:hover {
    background: rgba(255, 255, 255, 0.055);
    color: #e2e8f0;
}
.kestrel-tab.active {
    background: #131722;
    color: #f8fafc;
    border-color: #212636;
    box-shadow: inset 0 2px 0 #f59e0b;
}

window.theme-light .kestrel-tab {
    background: transparent;
    color: #475569;
}
window.theme-light .kestrel-tab:hover {
    background: rgba(15, 23, 42, 0.055);
    color: #0f172a;
}
window.theme-light .kestrel-tab.active {
    background: #fafbfd;
    color: #0f172a;
    border-color: #d5dbe8;
    box-shadow: inset 0 2px 0 #d97706;
}

.kestrel-tab-body {
    background: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    outline: none;
    border-radius: 8px;
    padding: 3px 4px 3px 10px;
    margin: 0;
    min-width: 0;
    min-height: 0;
    color: inherit;
    font-size: 12.5px;
    font-weight: 500;
}
.kestrel-tab-body:hover,
.kestrel-tab-body:active {
    background: transparent;
    box-shadow: none;
}

.kestrel-tab-favicon {
    opacity: 0.85;
}
.kestrel-tab.active .kestrel-tab-favicon {
    opacity: 1;
}

.kestrel-tab-label {
    font-size: 12.5px;
    color: inherit;
}

.kestrel-tab-close {
    background: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    outline: none;
    border-radius: 6px;
    min-width: 22px;
    min-height: 22px;
    padding: 0;
    margin: 4px 5px 4px 2px;
    color: inherit;
    opacity: 0.44;
    transition: background-color 90ms ease, opacity 90ms ease;
}
.kestrel-tab:hover .kestrel-tab-close,
.kestrel-tab.active .kestrel-tab-close {
    opacity: 0.86;
}
.kestrel-tab-close:hover {
    background: rgba(255, 255, 255, 0.14);
    opacity: 1;
}
window.theme-light .kestrel-tab-close:hover {
    background: rgba(15, 23, 42, 0.1);
    opacity: 1;
}

.kestrel-new-tab-button {
    background: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    outline: none;
    border-radius: 8px;
    min-width: 31px;
    min-height: 31px;
    padding: 0;
    margin: 0 2px 4px 4px;
    color: #cbd5e1;
    transition: background-color 100ms ease;
}
.kestrel-new-tab-button:hover {
    background: rgba(255, 255, 255, 0.085);
}
window.theme-light .kestrel-new-tab-button:hover {
    background: rgba(15, 23, 42, 0.075);
}

/* ============================================================
   NAVIGATION TOOLBAR
   ============================================================ */
.kestrel-toolbar {
    background: #131722;
    padding: 5px 10px;
    border-bottom: 1px solid #212636;
    min-height: 46px;
}
window.theme-light .kestrel-toolbar {
    background: #fafbfd;
    border-bottom: 1px solid #d5dbe8;
}

button.kestrel-toolbar-button,
menubutton.kestrel-toolbar-button,
menubutton.kestrel-toolbar-button > button {
    background: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    outline: none;
    border-radius: 8px;
    min-width: 32px;
    min-height: 32px;
    padding: 0 5px;
    margin: 0 1px;
    color: #e2e8f0;
    transition: background-color 90ms ease, opacity 90ms ease;
}
button.kestrel-toolbar-button:disabled {
    opacity: 0.3;
}
button.kestrel-toolbar-button:hover:not(:disabled),
menubutton.kestrel-toolbar-button > button:hover {
    background: rgba(255, 255, 255, 0.085);
}
button.kestrel-toolbar-button:active:not(:disabled),
button.kestrel-toolbar-button:checked,
menubutton.kestrel-toolbar-button > button:active,
menubutton.kestrel-toolbar-button > button:checked {
    background: rgba(255, 255, 255, 0.14);
}
window.theme-light button.kestrel-toolbar-button:hover:not(:disabled),
window.theme-light menubutton.kestrel-toolbar-button > button:hover {
    background: rgba(15, 23, 42, 0.07);
}
window.theme-light button.kestrel-toolbar-button:active:not(:disabled),
window.theme-light menubutton.kestrel-toolbar-button > button:active,
window.theme-light menubutton.kestrel-toolbar-button > button:checked {
    background: rgba(15, 23, 42, 0.12);
}

menubutton.kestrel-toolbar-button > button > arrow,
menubutton.kestrel-omnibox-shield > button > arrow,
menubutton.kestrel-omnibox-security > button > arrow,
.kestrel-toolbar-button > arrow,
.kestrel-omnibox-shield > arrow,
.kestrel-omnibox-security > arrow {
    -gtk-icon-source: none;
    min-width: 0;
    min-height: 0;
    padding: 0;
    margin: 0;
}

/* ============================================================
   COMPOSITE OMNIBOX + SITE INFO + AUTOCOMPLETE
   ============================================================ */
.kestrel-omnibox-box {
    background: #0c0f16;
    border: 1px solid #252b3d;
    border-radius: 18px;
    padding: 1px 6px 1px 6px;
    min-height: 34px;
    margin: 0 8px;
    transition: border-color 120ms ease, background-color 120ms ease, box-shadow 120ms ease;
}
.kestrel-omnibox-box:focus-within {
    background: #0e121b;
    border-color: #f59e0b;
    box-shadow: 0 0 0 2px rgba(245, 158, 11, 0.22);
}
window.theme-light .kestrel-omnibox-box {
    background: #ffffff;
    border-color: #c8d0e0;
}
window.theme-light .kestrel-omnibox-box:focus-within {
    background: #ffffff;
    border-color: #d97706;
    box-shadow: 0 0 0 2px rgba(217, 119, 6, 0.18);
}

menubutton.kestrel-omnibox-security,
menubutton.kestrel-omnibox-security > button {
    background: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    outline: none;
    border-radius: 13px;
    min-width: 26px;
    min-height: 26px;
    padding: 0 5px;
    margin: 0;
    transition: background-color 90ms ease;
}
menubutton.kestrel-omnibox-security > button:hover,
menubutton.kestrel-omnibox-security > button:checked {
    background: rgba(255, 255, 255, 0.08);
}
window.theme-light menubutton.kestrel-omnibox-security > button:hover,
window.theme-light menubutton.kestrel-omnibox-security > button:checked {
    background: rgba(15, 23, 42, 0.07);
}

entry.kestrel-omnibox-entry,
entry.kestrel-omnibox-entry:focus,
entry.kestrel-omnibox-entry > text {
    background: transparent;
    background-image: none;
    color: #f1f5f9;
    border: none;
    box-shadow: none;
    outline: none;
    padding: 2px 4px;
    min-height: 24px;
    font-size: 13.5px;
    caret-color: #f59e0b;
}
entry.kestrel-omnibox-entry > text > selection {
    background: rgba(245, 158, 11, 0.32);
    color: #ffffff;
}
window.theme-light entry.kestrel-omnibox-entry,
window.theme-light entry.kestrel-omnibox-entry > text {
    color: #0f172a;
    caret-color: #d97706;
}
window.theme-light entry.kestrel-omnibox-entry > text > selection {
    background: rgba(217, 119, 6, 0.22);
    color: #0f172a;
}

button.kestrel-omnibox-zoom {
    background: rgba(245, 158, 11, 0.14);
    background-image: none;
    border: 1px solid rgba(245, 158, 11, 0.36);
    border-radius: 10px;
    padding: 0 8px;
    min-height: 22px;
    font-size: 11px;
    font-weight: 700;
    color: #fbbf24;
}
button.kestrel-omnibox-zoom:hover {
    background: rgba(245, 158, 11, 0.24);
}
window.theme-light button.kestrel-omnibox-zoom {
    background: #fef3c7;
    border-color: #f59e0b;
    color: #92400e;
}

button.kestrel-omnibox-action {
    background: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    outline: none;
    border-radius: 12px;
    min-width: 26px;
    min-height: 26px;
    padding: 0;
    margin: 0 1px;
    transition: background-color 90ms ease;
}
button.kestrel-omnibox-action:hover {
    background: rgba(255, 255, 255, 0.085);
}
window.theme-light button.kestrel-omnibox-action:hover {
    background: rgba(15, 23, 42, 0.07);
}

.kestrel-omnibox-divider {
    background: #252b3d;
    min-width: 1px;
    margin: 6px 3px;
}
window.theme-light .kestrel-omnibox-divider {
    background: #d5dbe8;
}

menubutton.kestrel-omnibox-shield,
menubutton.kestrel-omnibox-shield > button {
    background: transparent;
    background-image: none;
    border: none;
    box-shadow: none;
    outline: none;
    border-radius: 13px;
    min-height: 26px;
    padding: 0 7px;
    margin: 0;
    transition: background-color 90ms ease;
}
menubutton.kestrel-omnibox-shield > button:hover,
menubutton.kestrel-omnibox-shield > button:checked {
    background: rgba(255, 255, 255, 0.09);
}
window.theme-light menubutton.kestrel-omnibox-shield > button:hover,
window.theme-light menubutton.kestrel-omnibox-shield > button:checked {
    background: rgba(15, 23, 42, 0.07);
}

.kestrel-omnibox-shield.shield-off {
    opacity: 0.54;
}

.kestrel-shield-count {
    font-size: 11px;
    font-weight: 700;
    color: #fbbf24;
    background: rgba(245, 158, 11, 0.16);
    border-radius: 8px;
    padding: 1px 6px;
}
window.theme-light .kestrel-shield-count {
    color: #92400e;
    background: #fef3c7;
}

/* Autocomplete Suggestions Dropdown */
.kestrel-suggest-list {
    min-width: 440px;
    padding: 4px;
}
button.kestrel-suggest-item {
    background: transparent;
    background-image: none;
    border: 1px solid transparent;
    box-shadow: none;
    border-radius: 8px;
    padding: 7px 10px;
    color: #e2e8f0;
    transition: background-color 80ms ease;
}
button.kestrel-suggest-item:hover,
button.kestrel-suggest-item.selected {
    background: rgba(245, 158, 11, 0.14);
    border-color: rgba(245, 158, 11, 0.30);
}
window.theme-light button.kestrel-suggest-item {
    color: #0f172a;
}
window.theme-light button.kestrel-suggest-item:hover,
window.theme-light button.kestrel-suggest-item.selected {
    background: #fef3c7;
    border-color: #f59e0b;
}
.kestrel-suggest-title {
    font-size: 13px;
    font-weight: 600;
    color: inherit;
}
.kestrel-suggest-url {
    font-size: 11.5px;
    color: #94a3b8;
}
window.theme-light .kestrel-suggest-url {
    color: #475569;
}

/* Site Info Popover */
.kestrel-site-info {
    min-width: 260px;
    padding: 8px;
}
.kestrel-site-status {
    font-size: 13.5px;
    font-weight: 700;
    color: #f8fafc;
}
window.theme-light .kestrel-site-status {
    color: #0f172a;
}
.kestrel-site-detail {
    font-size: 12px;
    color: #94a3b8;
    margin-bottom: 8px;
}
window.theme-light .kestrel-site-detail {
    color: #475569;
}

/* ============================================================
   BOOKMARKS BAR (Ctrl+Shift+B)
   ============================================================ */
.kestrel-bookmarks-bar {
    background: #10141e;
    border-bottom: 1px solid #1e2333;
    padding: 3px 10px;
    min-height: 32px;
}
window.theme-light .kestrel-bookmarks-bar {
    background: #f1f4f9;
    border-bottom: 1px solid #d5dbe8;
}
button.kestrel-bm-pill {
    background: transparent;
    background-image: none;
    border: 1px solid transparent;
    box-shadow: none;
    border-radius: 7px;
    padding: 3px 9px;
    min-height: 24px;
    font-size: 12px;
    font-weight: 500;
    color: #cbd5e1;
    transition: background-color 90ms ease, color 90ms ease;
}
button.kestrel-bm-pill:hover {
    background: rgba(255, 255, 255, 0.08);
    color: #f8fafc;
}
window.theme-light button.kestrel-bm-pill {
    color: #334155;
}
window.theme-light button.kestrel-bm-pill:hover {
    background: rgba(15, 23, 42, 0.07);
    color: #0f172a;
}
.kestrel-bm-empty {
    font-size: 12px;
    color: #64748b;
    padding: 0 6px;
}

/* ============================================================
   FIND IN PAGE BAR (Ctrl+F)
   ============================================================ */
.kestrel-find-bar {
    background: #131722;
    border-bottom: 1px solid #222738;
    padding: 5px 12px;
}
window.theme-light .kestrel-find-bar {
    background: #eef1f7;
    border-bottom: 1px solid #d5dbe8;
}

entry.kestrel-find-entry,
entry.kestrel-find-entry > text {
    background: #0c0f16;
    color: #f1f5f9;
    border: 1px solid #2a3144;
    border-radius: 8px;
    padding: 2px 9px;
    min-height: 27px;
    font-size: 13px;
}
entry.kestrel-find-entry:focus-within {
    border-color: #f59e0b;
}
window.theme-light entry.kestrel-find-entry,
window.theme-light entry.kestrel-find-entry > text {
    background: #ffffff;
    color: #0f172a;
    border-color: #c8d0e0;
}
window.theme-light entry.kestrel-find-entry:focus-within {
    border-color: #d97706;
}

.kestrel-find-status {
    font-size: 12px;
    font-weight: 600;
    color: #94a3b8;
    padding: 0 8px;
    min-width: 68px;
}
.kestrel-find-status.no-match {
    color: #f87171;
}
window.theme-light .kestrel-find-status {
    color: #475569;
}
window.theme-light .kestrel-find-status.no-match {
    color: #dc2626;
}

/* ============================================================
   LOADING PROGRESS BAR & HOVER STATUS PILL
   ============================================================ */
progressbar.kestrel-progress {
    min-height: 2px;
    padding: 0;
    margin: 0;
    background: transparent;
}
progressbar.kestrel-progress trough {
    min-height: 2px;
    background: transparent;
    border: none;
}
progressbar.kestrel-progress progress {
    min-height: 2px;
    background-image: linear-gradient(90deg, #f59e0b, #fb923c);
    border: none;
    transition: all 80ms linear;
}
window.theme-light progressbar.kestrel-progress progress {
    background-image: linear-gradient(90deg, #d97706, #ea580c);
}

.kestrel-status-pill {
    background: rgba(15, 19, 28, 0.94);
    color: #e2e8f0;
    border: 1px solid #2b3246;
    border-radius: 7px;
    padding: 3px 10px;
    margin: 7px 10px;
    font-size: 11.5px;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.35);
}
window.theme-light .kestrel-status-pill {
    background: rgba(255, 255, 255, 0.96);
    color: #0f172a;
    border-color: #c8d0e0;
    box-shadow: 0 4px 12px rgba(15, 23, 42, 0.12);
}

/* ============================================================
   CONTENT AREA & POPOVER MENUS
   ============================================================ */
notebook.kestrel-content {
    background: #0d1017;
    border: none;
}
window.theme-light notebook.kestrel-content {
    background: #f4f6fa;
}

popover > contents {
    background: #151924;
    border-radius: 12px;
    padding: 6px;
    border: 1px solid #2a3044;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.52);
}
window.theme-light popover > contents {
    background: #ffffff;
    border: 1px solid #cfd6e6;
    box-shadow: 0 10px 28px rgba(15, 23, 42, 0.14);
}

.kestrel-menu {
    background: transparent;
    padding: 4px;
    min-width: 248px;
}

.kestrel-shield-popover {
    min-width: 280px;
    padding: 6px;
}

.kestrel-shield-header {
    background: rgba(245, 158, 11, 0.08);
    border: 1px solid rgba(245, 158, 11, 0.24);
    border-radius: 10px;
    padding: 10px 12px;
    margin-bottom: 8px;
}
window.theme-light .kestrel-shield-header {
    background: #fffbeb;
    border: 1px solid #fde68a;
}

.kestrel-shield-stat-num {
    font-size: 16.5px;
    font-weight: 700;
    color: #f8fafc;
}
window.theme-light .kestrel-shield-stat-num {
    color: #0f172a;
}

.kestrel-shield-stat-label {
    font-size: 11.5px;
    color: #94a3b8;
}
window.theme-light .kestrel-shield-stat-label {
    color: #475569;
}

/* Inline Zoom Row inside App Menu */
.kestrel-zoom-row {
    padding: 4px 6px 4px 10px;
}
.kestrel-zoom-label {
    font-size: 13px;
    font-weight: 500;
    color: #e2e8f0;
}
window.theme-light .kestrel-zoom-label {
    color: #0f172a;
}
button.kestrel-zoom-btn {
    background: rgba(255, 255, 255, 0.06);
    background-image: none;
    border: 1px solid #2a3144;
    border-radius: 7px;
    min-width: 28px;
    min-height: 26px;
    padding: 0 6px;
    font-size: 12px;
    font-weight: 600;
    color: #e2e8f0;
}
button.kestrel-zoom-btn:hover {
    background: rgba(255, 255, 255, 0.12);
}
window.theme-light button.kestrel-zoom-btn {
    background: #f1f5f9;
    border-color: #cbd5e1;
    color: #0f172a;
}
window.theme-light button.kestrel-zoom-btn:hover {
    background: #e2e8f0;
}

button.kestrel-menu-item,
togglebutton.kestrel-menu-item {
    background: transparent;
    background-image: none;
    border: 1px solid transparent;
    box-shadow: none;
    outline: none;
    border-radius: 8px;
    padding: 7px 11px;
    color: #e2e8f0;
    font-size: 13px;
    font-weight: 500;
}
button.kestrel-menu-item:disabled {
    opacity: 0.4;
}
button.kestrel-menu-item:hover:not(:disabled),
togglebutton.kestrel-menu-item:hover {
    background: rgba(255, 255, 255, 0.08);
    color: #ffffff;
}
togglebutton.kestrel-menu-item:checked {
    background: rgba(245, 158, 11, 0.14);
    border-color: rgba(245, 158, 11, 0.42);
    color: #fef3c7;
}
window.theme-light button.kestrel-menu-item,
window.theme-light togglebutton.kestrel-menu-item {
    color: #1e293b;
}
window.theme-light button.kestrel-menu-item:hover:not(:disabled),
window.theme-light togglebutton.kestrel-menu-item:hover {
    background: #f1f5f9;
    color: #0f172a;
}
window.theme-light togglebutton.kestrel-menu-item:checked {
    background: #fef3c7;
    border-color: #f59e0b;
    color: #78350f;
}

.kestrel-menu-shortcut {
    font-size: 11px;
    color: #94a3b8;
    font-family: monospace;
}
window.theme-light .kestrel-menu-shortcut {
    color: #64748b;
}

.kestrel-menu-title {
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.8px;
    color: #94a3b8;
    padding: 6px 11px 4px 11px;
}
window.theme-light .kestrel-menu-title {
    color: #64748b;
}

.kestrel-menu-desc {
    font-size: 11.5px;
    color: #94a3b8;
    padding: 0 11px 8px 11px;
}
window.theme-light .kestrel-menu-desc {
    color: #475569;
}

.kestrel-menu-separator {
    background: #252b3d;
    min-height: 1px;
    margin: 5px 8px;
}
window.theme-light .kestrel-menu-separator {
    background: #e2e8f0;
}
"#;

pub fn load() {
    let provider = gtk4::CssProvider::new();
    provider.load_from_string(CSS);
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
