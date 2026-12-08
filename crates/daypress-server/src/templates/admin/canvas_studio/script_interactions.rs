//! Canvas Studio interactions: what a click does, whether an element starts hidden on the live
//! page, hover states, and form styles.
//!
//! Stored as `data-cs-*` attributes (`click`, `target`, `start`, `show-after`, `once`, `fill`,
//! `form-skin`) that `daypress-ast` `render/canvas.rs` acts on, plus the `hover` style layer and
//! `transition`. A click target is kept in the editor as `node.csTarget` (a group id or element
//! ids) and written out as element ids before every save, so a target group stays current.

pub const JS_INTERACTIONS: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, esc = CS.esc;

// ---------------------------------------------------------------- click targets
/** Element ids a target stands for: every member of a group, or the listed elements. */
CS.targetIds = (t) => {
    if (!t) return [];
    if (typeof t === "string") return S.canvas.children.filter(n => n.group === t).map(n => n.id);
    return t.filter(id => CS.byId(id));
};
CS.refreshTargets = () => S.canvas.children.forEach(n => {
    if (!n.csTarget || !CS.da(n, "click")) return;
    const ids = CS.targetIds(n.csTarget);
    CS.setDa(n, "target", ids.join(" ") || null);
});
const save = CS.save;
CS.save = (quiet) => { CS.refreshTargets(); return save(quiet); };

function targetOptions(n) {
    const names = S.canvas.data.groups || {}, seen = new Set(), opts = [["", "Choose…"]];
    S.canvas.children.forEach(m => {
        if (m.group && !seen.has(m.group)) { seen.add(m.group); opts.push(["g:" + m.group, "Group: " + (names[m.group] || "Group") + (m.group === n.group ? " (this one)" : "")]); }
    });
    S.canvas.children.forEach(m => opts.push(["e:" + m.id, (m.id === n.id ? "This element: " : "") + CS.layerName(m)]));
    return opts;
}
const targetValue = n => !n.csTarget ? "" : typeof n.csTarget === "string" ? "g:" + n.csTarget : n.csTarget.length === 1 ? "e:" + n.csTarget[0] : "many";

// ---------------------------------------------------------------- inspector sections
const ACTIONS = [["", "Nothing"], ["toggle", "Show or hide…"], ["show", "Show…"], ["hide", "Hide…"], ["scroll", "Scroll to…"]];
const SHADOWS = [["", "No change"], ["0 10px 30px rgba(0,0,0,.18)", "Soft shadow"], ["0 24px 60px rgba(0,0,0,.28)", "Deep shadow"], ["none", "Remove shadow"]];

/** Grow (scale) and lift (px) read back from a hover transform. */
function hoverMotion(n) {
    const t = (n.styles.hover && n.styles.hover.transform) || "";
    const g = /scale\(([\d.]+)\)/.exec(t), l = /translateY\((-?[\d.]+)px\)/.exec(t);
    return { grow: g ? Math.round((Number(g[1]) - 1) * 100) : 0, lift: l ? -Number(l[1]) : 0 };
}
function hoverSpeed(n) { const m = /(\d+)ms/.exec(n.styles.transition || ""); return m ? Number(m[1]) : 250; }

CS.interactionSections = (n) => {
    const { fld, color, sel, sec, lab } = CS.ui, a = CS.da(n, "click") || "", hv = n.styles.hover || {};
    let click = sel('data-i="click"', ACTIONS, a);
    if (a) {
        const v = targetValue(n), opts = targetOptions(n);
        if (v === "many") opts.splice(1, 0, ["many", "Several elements (from a preset)"]);
        click += lab(a === "scroll" ? "Scroll to" : "Which") + sel('data-i="target"', opts, v);
        if (n.type === "Button" && n.data && n.data.url && n.data.url !== "#") click += `<p class="cs-note" style="margin-top:8px">The button also opens its link.</p>`;
    }
    let vis = `<label class="cs-check"><input type="checkbox" data-i="hidden"${CS.da(n, "start") === "hidden" ? " checked" : ""}> Hidden until something shows it</label>`;
    if (CS.da(n, "start") === "hidden") {
        vis += `<div class="cs-grid" style="margin-top:8px">${fld("Show after", 'type="number" min="0" step="0.5" data-i="after" placeholder="never"', CS.da(n, "show-after") || "")}</div>`;
        vis += `<label class="cs-check"><input type="checkbox" data-i="once"${CS.da(n, "once") === "1" ? " checked" : ""}> Only once per visit</label>`;
        vis += `<p class="cs-note" style="margin-top:8px">It stays visible here so you can edit it. Esc closes it on the live page.</p>`;
    }
    const m = hoverMotion(n);
    let hover = `${lab("Fill")}${color("background_color", hv.background_color || "", "h")}
        ${lab("Text")}${color("text_color", hv.text_color || "", "h")}
        ${lab("Border colour")}${color("border_color", hv.border_color || "", "h")}
        <div class="cs-grid" style="margin-top:6px">${fld("Grow %", 'type="number" min="-50" max="50" data-i="grow"', m.grow || "")}${fld("Lift", 'type="number" min="-40" max="40" data-i="lift"', m.lift || "")}</div>
        ${lab("Shadow")}${sel('data-i="hshadow"', SHADOWS, hv.box_shadow || "")}
        <div class="cs-grid" style="margin-top:6px">${fld("Speed", 'type="number" min="0" max="2000" step="50" data-i="speed"', hoverSpeed(n))}</div>
        <div class="cs-actions" style="margin-top:10px"><button class="cs-btn" data-i-act="preview-hover" aria-pressed="${S.hoverPreview === n.id}">${S.hoverPreview === n.id ? "Stop preview" : "Preview hover"}</button>${Object.keys(hv).length ? '<button class="cs-btn" data-i-act="clear-hover">Clear</button>' : ""}</div>`;
    // Forms, embeds and maps take their own clicks: they get visibility only.
    if (n.type === "Form" || n.type === "NativeForm") return formSection(n) + sec("Visibility", vis);
    if (n.type === "CustomHtml" || n.type === "Map") return sec("Visibility", vis);
    return sec("On click", click) + sec("Visibility", vis) + sec("Hover", hover);
};
/** For several selected elements (a popup's parts): visibility only. */
CS.multiInteraction = (nodes) => {
    const { fld, sec } = CS.ui, all = nodes.every(n => CS.da(n, "start") === "hidden");
    let vis = `<label class="cs-check"><input type="checkbox" data-i="hidden"${all ? " checked" : ""}> Hidden until something shows them</label>`;
    if (all) vis += `<div class="cs-grid" style="margin-top:8px">${fld("Show after", 'type="number" min="0" step="0.5" data-i="after" placeholder="never"', CS.da(nodes[0], "show-after") || "")}</div>
        <label class="cs-check"><input type="checkbox" data-i="once"${CS.da(nodes[0], "once") === "1" ? " checked" : ""}> Only once per visit</label>`;
    return sec("Visibility", vis);
};

/** Page inspector: hide the elements that start hidden, to work on what's under them. */
CS.pageInteractionSection = () => {
    const n = S.canvas.children.filter(m => CS.da(m, "start") === "hidden").length;
    if (!n) return "";
    return CS.ui.sec("Hidden elements", `<label class="cs-check"><input type="checkbox" data-i-page="showhidden"${document.body.classList.contains("cs-hide-hidden") ? "" : " checked"}> Show the ${n} element${n > 1 ? "s" : ""} that start hidden</label>
        <p class="cs-note" style="margin-top:8px">Popups and menus stay editable here. Turn this off to reach what's underneath.</p>`);
};

// ---------------------------------------------------------------- form styles
const SKINS = [["", "Plain (FormStudio's own look)"], ["pill", "Pills, stacked"], ["inline", "One row"], ["underline", "Underlined"], ["boxed", "Boxed"], ["soft", "Soft"]];
const VARS = [["--cs-accent", "Button", "#16171b"], ["--cs-on-accent", "Button text", "#ffffff"], ["--cs-field", "Field", "#ffffff"], ["--cs-field-ink", "Field text", "#16171b"], ["--cs-ink", "Labels", "#16171b"]];
function formSection(n) {
    const { color, sel, sec, lab } = CS.ui, skin = CS.da(n, "form-skin") || "";
    let body = sel('data-i="skin"', SKINS, skin);
    if (skin) {
        body += `<label class="cs-check"><input type="checkbox" data-i="nolabels"${CS.da(n, "form-labels") === "hide" ? " checked" : ""}> Hide field labels (placeholders only)</label>`;
        body += `<label class="cs-check"><input type="checkbox" data-i="notitle"${CS.da(n, "form-title") === "hide" ? " checked" : ""}> Hide the form title</label>`;
        body += VARS.map(([k, l, d]) => lab(l) + color(k, CS.decl(n, k) || d, "fv")).join("");
        body += lab("Fields and button") + `<div class="cs-grid">${CS.ui.fld("Radius", 'data-fv="--cs-r" spellcheck="false"', CS.decl(n, "--cs-r") || "999px")}</div>`;
        body += lab("Card behind the form") + color("--cs-card", CS.decl(n, "--cs-card") || "", "fv");
        body += `<div class="cs-grid" style="margin-top:6px">${CS.ui.fld("Padding", 'data-fv="--cs-pad" spellcheck="false" placeholder="0px"', CS.decl(n, "--cs-pad") || "")}${CS.ui.fld("Radius", 'data-fv="--cs-card-r" spellcheck="false" placeholder="0px"', CS.decl(n, "--cs-card-r") || "")}</div>`;
    }
    return sec("Form style", body);
}

// ---------------------------------------------------------------- board
const styleEl = CS.styleEl;
CS.styleEl = (el, n) => {
    styleEl(el, n);
    el.classList.toggle("cs-hidden-start", CS.da(n, "start") === "hidden");
    // On a stacked mobile page a fixed menu or popup piece with its own phone layout keeps it.
    const m = n.styles.mobile;
    if (CS.stacked() && /^fixed/.test(CS.da(n, "pin") || "") && m && CS.isSet(m.left) && (CS.isSet(m.top) || CS.isSet(m.bottom))) {
        const st = el.style;
        st.position = "absolute"; st.aspectRatio = ""; st.maxWidth = "";
        st.left = m.left; st.width = m.width || ""; st.height = m.height || "";
        if (CS.isSet(m.bottom)) { st.top = ""; st.bottom = m.bottom; } else st.top = m.top;
        if (CS.isSet(m.font_size)) st.fontSize = m.font_size;
    }
    [["form-skin"], ["form-labels"], ["form-title"]].forEach(([k]) => {
        const v = CS.da(n, k);
        if (v) el.setAttribute("data-cs-" + k, v); else el.removeAttribute("data-cs-" + k);
    });
    if (S.hoverPreview === n.id && n.styles.hover) {
        const h = n.styles.hover, st = el.style;
        if (h.background_color) st.background = h.background_color;
        if (h.text_color) st.color = h.text_color;
        if (h.border_color) st.borderColor = h.border_color;
        if (h.box_shadow) st.boxShadow = h.box_shadow;
        if (h.transform) st.transform = h.transform;
    }
};

// ---------------------------------------------------------------- edits
function setHoverMotion(n, grow, lift) {
    const h = n.styles.hover = n.styles.hover || {}, rot = CS.rot(n), parts = [];
    if (rot) parts.push(`rotate(${rot}deg)`);
    if (lift) parts.push(`translateY(${-lift}px)`);
    if (grow) parts.push(`scale(${Math.round((1 + grow / 100) * 1000) / 1000})`);
    if (lift || grow) h.transform = parts.join(" "); else delete h.transform;
}
function setSpeed(n, ms) {
    ms = Math.max(0, Math.min(2000, Math.round(ms)));
    n.styles.transition = ["background-color", "color", "border-color", "box-shadow", "transform"].map(p => `${p} ${ms}ms ease`).join(", ");
}
function tidyHover(n) {
    const h = n.styles.hover;
    if (h) Object.keys(h).forEach(k => { if (!CS.isSet(h[k])) delete h[k]; });
    if (h && !Object.keys(h).length) { delete n.styles.hover; delete n.styles.transition; }
    else if (h && !n.styles.transition) setSpeed(n, 250);
}
function apply(t, live) {
    const k = t.dataset.i, nodes = CS.selNodes(), v = t.type === "checkbox" ? t.checked : t.value.trim();
    const fn = () => nodes.forEach(n => {
        if (k === "click") { CS.setDa(n, "click", v || null); if (!v) { delete n.csTarget; CS.setDa(n, "target", null); } }
        else if (k === "target") {
            if (v === "many") return;
            n.csTarget = !v ? null : v.startsWith("g:") ? v.slice(2) : [v.slice(2)];
            if (!n.csTarget) delete n.csTarget;
            CS.setDa(n, "target", n.csTarget ? CS.targetIds(n.csTarget).join(" ") : null);
        }
        else if (k === "hidden") { CS.setDa(n, "start", v ? "hidden" : null); if (!v) { CS.setDa(n, "show-after", null); CS.setDa(n, "once", null); } }
        else if (k === "after") CS.setDa(n, "show-after", v === "" ? null : Math.max(0, Number(v) || 0));
        else if (k === "once") CS.setDa(n, "once", v ? "1" : null);
        else if (k === "grow" || k === "lift") { const m = hoverMotion(n); m[k] = Number(v) || 0; setHoverMotion(n, m.grow, m.lift); tidyHover(n); }
        else if (k === "hshadow") { n.styles.hover = n.styles.hover || {}; n.styles.hover.box_shadow = v; tidyHover(n); }
        else if (k === "speed") { if (n.styles.hover) setSpeed(n, Number(v) || 0); }
        else if (k === "skin") { CS.setDa(n, "form-skin", v || null); if (!v) { CS.setDa(n, "form-labels", null); CS.setDa(n, "form-title", null); } }
        else if (k === "nolabels") CS.setDa(n, "form-labels", v ? "hide" : null);
        else if (k === "notitle") CS.setDa(n, "form-title", v ? "hide" : null);
    });
    if (live) { fn(); CS.renderBoard(); CS.renderSel(); } else CS.change(fn);
}
function applyColor(t, live) {
    const nodes = CS.selNodes(), v = t.value.trim();
    const fn = () => nodes.forEach(n => {
        if (t.dataset.h) { n.styles.hover = n.styles.hover || {}; n.styles.hover[t.dataset.h] = v; tidyHover(n); }
        else if (t.dataset.fv) CS.setDecl(n, t.dataset.fv, v || null);
    });
    if (live) { fn(); CS.renderBoard(); CS.renderSel(); } else CS.change(fn);
}
CS.onInteractionChange = t => {
    if (t.dataset.iPage === "showhidden") { document.body.classList.toggle("cs-hide-hidden", !t.checked); CS.renderSel(); return true; }
    if (t.dataset.i !== undefined) { apply(t, false); return true; }
    if (t.dataset.h !== undefined || t.dataset.fv !== undefined) { applyColor(t, false); return true; }
    return false;
};
CS.onInteractionInput = t => {
    if ((t.dataset.h !== undefined || t.dataset.fv !== undefined) && t.type === "color") {
        applyColor(t, true);
        const txt = t.parentElement.querySelector("input:not([type=color])"); if (txt) txt.value = t.value;
        return true;
    }
    return t.dataset.i !== undefined || t.dataset.h !== undefined || t.dataset.fv !== undefined;
};
CS.onInteractionClick = b => {
    const a = b.dataset.iAct; if (!a) return false;
    const n = CS.selNodes()[0]; if (!n) return true;
    if (a === "preview-hover") { S.hoverPreview = S.hoverPreview === n.id ? null : n.id; CS.render(); }
    if (a === "clear-hover") CS.change(() => CS.selNodes().forEach(x => { delete x.styles.hover; delete x.styles.transition; }));
    return true;
};
})();
"###;
