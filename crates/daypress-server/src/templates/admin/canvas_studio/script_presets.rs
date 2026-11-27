//! Canvas Studio presets: ready-made pieces (type, buttons, menus) and the user's own saved
//! pieces, stored on the server at `/wp-json/daypress/v1/canvas-presets`. A preset lands in the
//! middle of the view as one group.

pub const JS_PRESETS: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, $ = CS.$, esc = CS.esc;
const SANS = '"Helvetica Neue", Helvetica, Arial, sans-serif', SERIF = 'Georgia, "Times New Roman", serif';
const px = v => v + "px";
const H = (text, x, y, w, fs, o) => ({ type: "Heading", data: { text, level: 2 }, styles: Object.assign({ left: px(x), top: px(y), width: px(w), font_family: SANS, font_size: px(fs), font_weight: "700", line_height: "1.05", letter_spacing: "-1px", text_color: "#16171b", margin_top: "0px", margin_bottom: "0px" }, o) });
const T = (text, x, y, w, fs, o) => ({ type: "Text", data: { content_html: `<p>${text}</p>` }, styles: Object.assign({ left: px(x), top: px(y), width: px(w), font_family: SANS, font_size: px(fs), line_height: "1.5", text_color: "#16171b" }, o) });
const R = (x, y, w, h, fill, o) => ({ type: "Container", data: {}, styles: Object.assign({ left: px(x), top: px(y), width: px(w), height: px(h), background_color: fill }, o) });
const B = (text, x, y, w, h, o) => ({ type: "Button", data: { text, url: "#", target: "_self" }, styles: Object.assign({ left: px(x), top: px(y), width: px(w), height: px(h), display: "flex", align_items: "center", justify_content: "center", font_family: SANS, font_size: "16px", font_weight: "600", text_color: "#ffffff", background_color: "#16171b", border_radius: px(h / 2), text_decoration: "none" }, o) });

const BUILTIN = [
    { cat: "Typography", icon: "type", items: [
        { name: "Display headline", nodes: [H("Make it big", 0, 0, 900, 120, { letter_spacing: "-4px", line_height: "0.95" })] },
        { name: "Editorial title", nodes: [H("A quieter kind of headline", 0, 0, 720, 56, { font_family: SERIF, font_weight: "400", letter_spacing: "-0.5px", line_height: "1.1" })] },
        { name: "Label and title", nodes: [T("Chapter one", 0, 0, 300, 14, { text_color: "#6b6f78" }), H("Where it starts", 0, 30, 640, 64)] },
        { name: "Body column", nodes: [T("Write the paragraph here. A column around 60 to 70 characters wide reads comfortably at this size.", 0, 0, 520, 19, { line_height: "1.6" })] },
        { name: "Pull quote", nodes: [R(0, 0, 4, 120, "#16171b"), T("“Say the one line people will remember.”", 28, 0, 560, 32, { font_family: SERIF, line_height: "1.25" })] }
    ] },
    { cat: "Buttons", icon: "button", items: [
        { name: "Solid pill", nodes: [B("Get in touch", 0, 0, 200, 56)] },
        { name: "Outline", nodes: [B("Learn more", 0, 0, 200, 56, { background_color: "transparent", text_color: "#16171b", border_width: "2px", border_style: "solid", border_color: "#16171b" })] },
        { name: "Square block", nodes: [B("Start now", 0, 0, 220, 64, { border_radius: "0px", background_color: "#3d5afe" })] },
        { name: "Text link", nodes: [B("Read more →", 0, 0, 140, 32, { background_color: "transparent", text_color: "#16171b", justify_content: "flex-start", border_radius: "0px", text_decoration: "underline" })] }
    ] },
    { cat: "Menus", icon: "menu", section: true, items: [
        { name: "Top bar", nodes: [R(0, 0, 1200, 80, "#ffffff"), H("Studio", 40, 24, 200, 26, { letter_spacing: "-0.5px" }), B("Work", 780, 20, 100, 40, { background_color: "transparent", text_color: "#16171b", font_weight: "500" }), B("About", 890, 20, 100, 40, { background_color: "transparent", text_color: "#16171b", font_weight: "500" }), B("Contact", 1010, 20, 150, 40)] },
        { name: "Centred logo", nodes: [H("Studio", 500, 24, 200, 28, { text_align: "center" }), B("Work", 40, 20, 100, 40, { background_color: "transparent", text_color: "#16171b", font_weight: "500" }), B("Contact", 1060, 20, 100, 40, { background_color: "transparent", text_color: "#16171b", font_weight: "500" })] }
    ] }
];
const ICONS = {
    saved: '<svg viewBox="0 0 36 36"><rect x="5" y="5" width="12" height="12" rx="2" fill="currentColor" stroke="none"/><path d="M19 17 25 6l6 11z" fill="currentColor" stroke="none"/><rect x="5" y="19" width="12" height="12" rx="6" fill="currentColor" stroke="none"/><rect x="19" y="19" width="12" height="12" rx="2" fill="currentColor" stroke="none"/></svg>',
    type: '<svg viewBox="0 0 36 36"><path d="M10 9h16M18 9v19" stroke-width="2.6"/></svg>',
    button: '<svg viewBox="0 0 36 36"><circle cx="18" cy="18" r="9" fill="currentColor" stroke="none"/></svg>',
    menu: '<svg viewBox="0 0 36 36"><rect x="5" y="7" width="26" height="22" rx="3"/><path d="M5 13h26"/></svg>'
};
let saved = null, openCat = null, loading = null;

async function loadSaved() {
    if (saved || loading) return loading;
    loading = (async () => {
        try { const r = await CS.api("/wp-json/daypress/v1/canvas-presets"); saved = r.ok ? await r.json() : []; }
        catch (e) { saved = []; }
        loading = null; CS.renderPresets();
    })();
    return loading;
}
async function storeSaved(next) {
    const r = await CS.api("/wp-json/daypress/v1/canvas-presets", { method: "PUT", body: JSON.stringify(next) });
    if (!r.ok) { const e = await r.json().catch(() => ({})); throw new Error(e.message || r.statusText); }
    saved = await r.json();
}

CS.renderPresets = () => {
    const host = $("#cs-presets"); if (!host) return;
    if (!saved) loadSaved();
    const cats = [{ cat: "Saved", icon: "saved", items: saved || [], saved: true }].concat(BUILTIN);
    let html = "";
    cats.forEach((c, i) => {
        if (i === 1) html += `<div class="cs-pre-sub">Elements</div>`;
        if (c.section && !cats[i - 1].section) html += `<div class="cs-pre-sub">Sections</div>`;
        const isOpen = openCat === c.cat;
        html += `<button class="cs-pre-cat" data-cat="${esc(c.cat)}" aria-expanded="${isOpen}"><i>${ICONS[c.icon]}</i><span>${esc(c.cat)}</span><span class="cs-muted">${c.saved && !saved ? "…" : c.items.length}</span></button>`;
        if (!isOpen) return;
        html += `<div class="cs-pre-items">`;
        if (c.saved) {
            html += `<button class="cs-pre-save" data-save${S.sel.length ? "" : " disabled"}>${S.sel.length ? "Save the selection as a preset" : "Select elements on the page to save them here"}</button>`;
            if (saved && !saved.length) html += `<p class="cs-pre-empty">Saved presets can be reused on every canvas page.</p>`;
        }
        c.items.forEach((it, j) => {
            html += `<div class="cs-pre-item"><button data-insert="${esc(c.cat)}" data-i="${j}">${esc(it.name)}</button>${c.saved ? `<button class="cs-pre-del" data-del="${j}" aria-label="Delete ${esc(it.name)}" title="Delete">×</button>` : ""}</div>`;
        });
        html += `</div>`;
    });
    host.innerHTML = html;
};

/** Places a preset in the middle of the view; several nodes become one group. */
function insert(nodes) {
    if (!nodes.length) return;
    const k = CS.W() / CS.W("desktop"), c = CS.viewCenter();
    const xs = nodes.map(n => CS.px(n.styles.left) || 0), ys = nodes.map(n => CS.px(n.styles.top) || 0);
    const minX = Math.min(...xs), minY = Math.min(...ys);
    const w = Math.max(...nodes.map((n, i) => xs[i] + (CS.px(n.styles.width) || 200))) - minX;
    const h = Math.max(...nodes.map((n, i) => ys[i] + (CS.px(n.styles.height) || 60))) - minY;
    const ox = Math.max(0, Math.min(CS.W("desktop") - w, c.x / k - w / 2)), oy = Math.max(0, c.y / k - h / 2);
    const gid = nodes.length > 1 ? "g_" + CS.uid().slice(3) : null;
    CS.change(() => {
        const copies = nodes.map(n => {
            const cp = JSON.parse(JSON.stringify(n));
            cp.id = CS.uid(); delete cp.group; delete cp.locked;
            cp.styles.left = Math.round((CS.px(cp.styles.left) || 0) - minX + ox) + "px";
            cp.styles.top = Math.round((CS.px(cp.styles.top) || 0) - minY + oy) + "px";
            if (gid) cp.group = gid;
            S.canvas.children.push(cp);
            return cp;
        });
        S.sel = copies.map(cp => cp.id);
    });
}
/** Saves elements as a reusable preset, positioned from their top-left corner. */
CS.savePreset = async (ids, fallbackName) => {
    const nodes = S.canvas.children.filter(n => ids.includes(n.id));
    if (!nodes.length) return CS.toast("There's nothing on the page to save yet.");
    const name = (prompt("Name this preset", fallbackName || "My preset") || "").trim();
    if (!name) return;
    const clean = nodes.map(n => {
        const c = JSON.parse(JSON.stringify(n));
        delete c.tablet; delete c.styles.tablet; delete c.styles.mobile; delete c.locked;
        return c;
    });
    try {
        await loadSaved();
        await storeSaved((saved || []).concat([{ id: "p_" + CS.uid().slice(3), name, nodes: clean }]));
        openCat = "Saved"; CS.renderPresets();
        CS.toast("Saved “" + name + "” to Presets.");
    } catch (err) { CS.toast("Couldn't save the preset: " + err.message); }
};

function init() {
    $("#cs-presets").addEventListener("click", async e => {
        const b = e.target.closest("button"); if (!b) return;
        if (b.dataset.cat) { openCat = openCat === b.dataset.cat ? null : b.dataset.cat; return CS.renderPresets(); }
        if (b.dataset.save !== undefined) return CS.savePreset(CS.withGroups(S.sel), "My preset");
        if (b.dataset.del !== undefined) {
            const it = saved[Number(b.dataset.del)];
            if (!confirm(`Delete the preset “${it.name}”?`)) return;
            try { await storeSaved(saved.filter(p => p !== it)); CS.renderPresets(); } catch (err) { CS.toast("Couldn't delete: " + err.message); }
            return;
        }
        if (b.dataset.insert) {
            const cat = b.dataset.insert === "Saved" ? { items: saved || [] } : BUILTIN.find(c => c.cat === b.dataset.insert);
            const it = cat && cat.items[Number(b.dataset.i)];
            if (it) { CS.openPop(null); insert(it.nodes); }
        }
    });
}
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init); else init();
})();
"###;
