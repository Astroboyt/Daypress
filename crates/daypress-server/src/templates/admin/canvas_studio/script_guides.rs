//! Canvas Studio guides and grid: column guides per layout (stored on the canvas, so they travel
//! with the page), the grid cell size, and the Guides / Grid settings card.

pub const JS_GUIDES: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, $ = CS.$;
const DEFAULTS = {
    desktop: { cols: 12, gutter: 20, left: 40, right: 40, row: 0, rowOffset: 0 },
    tablet: { cols: 8, gutter: 16, left: 32, right: 32, row: 0, rowOffset: 0 },
    mobile: { cols: 4, gutter: 12, left: 20, right: 20, row: 0, rowOffset: 0 }
};
const DEV = { desktop: "desktop", tablet: "tablet", mobile: "mobile" };
let tab = "guides";

/** Column settings for the current layout. */
CS.guideCfg = (bp) => {
    bp = bp || S.bp;
    const g = (S.canvas.data.guides || {})[bp] || {};
    return Object.assign({}, DEFAULTS[bp], g);
};
CS.gridSize = () => Math.max(4, parseInt(S.canvas.data.grid_size, 10) || 20);
CS.gridMajor = () => Math.max(1, Math.min(50, parseInt(S.canvas.data.grid_major, 10) || 5));
/** Baseline rows: one line every `row` px from `rowOffset`, when rows are set. */
CS.rowLines = () => {
    const c = CS.guideCfg(), H = CS.boardH(), out = [];
    if (!(c.row >= 4)) return out;
    for (let y = c.rowOffset; y <= H && out.length < 2000; y += c.row) out.push(y);
    return out;
};
/** Scale layout: the live page grows past its design width up to this many px (0 = off). */
const scaleLimit = () => { const v = CS.px(S.canvas.styles.max_width); return !v ? 3600 : v > CS.W("desktop") ? v : 0; };
const colWidth = (c, W) => (W - c.left - c.right - (c.cols - 1) * c.gutter) / c.cols;

/** Left and right edge of every column, in board px. */
CS.colLines = () => {
    const c = CS.guideCfg(), W = CS.W(), w = colWidth(c, W), out = [];
    if (!(w > 0)) return out;
    for (let i = 0; i < c.cols; i++) { const x = c.left + i * (w + c.gutter); out.push(x, x + w); }
    return out;
};
CS.renderCols = () => {
    const host = $("#cs-cols");
    if (!host) return;
    if (!S.guides || CS.stacked()) { host.innerHTML = ""; return; }
    const c = CS.guideCfg(), w = colWidth(c, CS.W()), z = S.zoom;
    let html = "";
    if (w > 0) for (let i = 0; i < c.cols; i++) html += `<i style="left:${(c.left + i * (w + c.gutter)) * z}px;width:${w * z}px"></i>`;
    if (c.row >= 4) html += `<b style="background-image:repeating-linear-gradient(to bottom, var(--cs-row) 0 1px, transparent 1px ${c.row * z}px);background-position:0 ${c.rowOffset * z}px"></b>`;
    host.innerHTML = html;
};
const baseLayout = CS.layoutFrame;
CS.layoutFrame = () => { baseLayout(); CS.renderCols(); };

// ---------------------------------------------------------------- settings card
const ICON = {
    cols: '<svg viewBox="0 0 30 40"><path d="M3 2v36M10 2v36M17 2v36M24 2v36"/></svg>',
    colw: '<svg viewBox="0 0 30 24"><path d="M6 2v20M12 2v20M18 2v20M24 2v20"/></svg>',
    gut: '<svg viewBox="0 0 30 24"><path d="M8 2v20M12 2v20M18 2v20M22 2v20"/></svg>',
    ml: '<svg viewBox="0 0 30 24"><rect x="3" y="6" width="24" height="12"/><path d="M3 6v12" stroke-width="3"/></svg>',
    mr: '<svg viewBox="0 0 30 24"><rect x="3" y="6" width="24" height="12"/><path d="M27 6v12" stroke-width="3"/></svg>',
    row: '<svg viewBox="0 0 30 24"><path d="M4 6h22M4 10h22M4 14h22M4 18h22"/></svg>',
    rowo: '<svg viewBox="0 0 30 24"><path d="M4 4h22" stroke-width="2.5"/><path d="M4 11h22M4 16h22M4 21h22" opacity=".5"/></svg>'
};
const num = (k, v, extra) => `<input class="cs-lt-num" type="number" data-g="${k}" value="${v}"${extra || ""}>`;
const DEVICES = ["desktop", "tablet", "mobile"];
CS.renderGuidesCard = () => {
    const card = $("#cs-guides-card");
    if (card.contains(document.activeElement) && document.activeElement.matches("input")) return;
    const dots = `<span class="cs-lt-dots">${DEVICES.map(bp => `<button data-dot="${bp}" aria-label="${bp} layout" title="${bp[0].toUpperCase() + bp.slice(1)}" aria-pressed="${S.bp === bp}"></button>`).join("")}</span>`;
    const tabs = `<div class="cs-lt-tabs" role="tablist"><button data-tab="guides" role="tab" aria-selected="${tab === "guides"}">Guides</button><button data-tab="grid" role="tab" aria-selected="${tab === "grid"}">Grid</button>${dots}</div>`;
    const lim = scaleLimit(), W = CS.W();
    const scale = `<div class="cs-lt-row"><span class="lbl">Scale layout</span><button class="cs-switch" data-scale role="switch" aria-checked="${!!lim}" aria-label="Scale layout"><i></i></button></div>
        ${lim ? `<div class="cs-lt-row"><span class="lbl">Limit scale at</span>${num("limit", lim, ' min="' + CS.W("desktop") + '" max="10000"')}</div>` : ""}
        <div class="cs-lt-row"><span class="lbl">Width <span class="sub">${S.bp === "desktop" ? (lim ? "grows to " + lim : "stays at this width") : S.bp}</span></span><span class="cs-lt-num" style="width:auto">${W}</span></div>`;
    if (tab === "grid") {
        card.innerHTML = tabs + scale + `<div class="cs-lt-gridnums">
            <label title="Strong line every N cells"><svg viewBox="0 0 20 20"><path d="M7 3v14M13 3v14M3 7h14M3 13h14"/></svg><input type="number" min="1" max="50" data-g="grid_major" value="${CS.gridMajor()}" aria-label="Strong line every N cells"></label>
            <label title="Cell size"><svg viewBox="0 0 20 20"><rect x="4" y="4" width="12" height="12"/></svg><input type="number" min="4" max="200" data-g="grid_size" value="${CS.gridSize()}" aria-label="Cell size"></label>
        </div><p class="cs-lt-note">The grid never shows on the live page.</p>`;
        return;
    }
    const c = CS.guideCfg(), w = colWidth(c, W);
    card.innerHTML = tabs + scale + `<div class="cs-lt-cols">
            <label class="cs-lt-big" title="Columns">${ICON.cols}<input type="number" min="1" max="24" data-g="cols" value="${c.cols}" aria-label="Columns"></label>
            <div class="cs-lt-cell" title="Column width">${ICON.colw}<span class="ro">${w > 0 ? Math.round(w * 10) / 10 : "–"}</span></div>
            <label class="cs-lt-cell" title="Gutter">${ICON.gut}${num("gutter", c.gutter, ' min="0" aria-label="Gutter"')}</label>
        </div>
        <div class="cs-lt-margins">
            <label class="cs-lt-cell" title="Row height (0 for no rows)">${ICON.row}${num("row", c.row, ' min="0" aria-label="Row height"')}</label>
            <label class="cs-lt-cell" title="Row offset from the top">${ICON.rowo}${num("rowOffset", c.rowOffset, ' min="0" aria-label="Row offset"')}</label>
            <label class="cs-lt-cell" title="Left margin">${ICON.ml}${num("left", c.left, ' min="0" aria-label="Left margin"')}</label>
            <label class="cs-lt-cell" title="Right margin">${ICON.mr}${num("right", c.right, ' min="0" aria-label="Right margin"')}</label>
        </div>`;
};
function applyGuide(input) {
    const k = input.dataset.g, v = Math.round(Number(input.value));
    if (!isFinite(v)) return CS.renderGuidesCard();
    CS.change(() => {
        if (k === "grid_size") { S.canvas.data.grid_size = Math.max(4, Math.min(200, v)); return; }
        if (k === "grid_major") { S.canvas.data.grid_major = Math.max(1, Math.min(50, v)); return; }
        if (k === "limit") { S.canvas.styles.max_width = Math.max(CS.W("desktop") + 1, Math.min(10000, v)) + "px"; return; }
        const all = S.canvas.data.guides = S.canvas.data.guides || {};
        const c = all[S.bp] = Object.assign(CS.guideCfg(), all[S.bp] || {});
        c[k] = k === "cols" ? Math.max(1, Math.min(24, v)) : Math.max(0, v);
    });
    if (!["grid_size", "grid_major", "limit"].includes(k) && !S.guides) CS.toggleOpt("guides");
    CS.renderGuidesCard();
}
function init() {
    const card = $("#cs-guides-card");
    card.addEventListener("click", e => {
        const b = e.target.closest("[data-tab], [data-dot], [data-scale]"); if (!b) return;
        if (b.dataset.tab) { tab = b.dataset.tab; CS.renderGuidesCard(); }
        else if (b.dataset.dot) CS.setDevice(b.dataset.dot);
        else {
            const on = !scaleLimit();
            CS.change(() => { if (on) delete S.canvas.styles.max_width; else S.canvas.styles.max_width = CS.W("desktop") + "px"; });
            CS.toast(on ? "The live page now grows with wide screens, up to 3600 px." : "The live page stays at its design width on wide screens.");
            CS.renderGuidesCard();
        }
    });
    card.addEventListener("change", e => { if (e.target.dataset.g) { applyGuide(e.target); } });
    card.addEventListener("keydown", e => { if (e.key === "Enter" && e.target.matches("input")) e.target.blur(); });
}
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init); else init();
})();
"###;
