//! Canvas Studio extras: Google Fonts, shape and line styles, and the Embed, Map and Form
//! widgets.
//!
//! Fonts come from `daypress-ast` `GOOGLE_FONT_FAMILIES`, the list the public stylesheet knows
//! how to load, so a font picked here is always loaded on the live page. Shapes other than
//! rectangles and ellipses are a `clip-path` kept in the node's `custom_css` declarations;
//! dashed and dotted lines are a top border on a zero-height box.

pub const JS_EXTRAS: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, $ = CS.$, esc = CS.esc, px = CS.px, isSet = CS.isSet;

// ---------------------------------------------------------------- fonts
const GF = (S.boot.googleFonts || []).slice().sort((a, b) => a.localeCompare(b));
const SERIF = /Serif|Garamond|Bodoni|Playfair|Merriweather|Lora|Baskerville|Fraunces|Newsreader|Crimson|Spectral|Gloock|Abril|Italiana/;
const generic = n => /Mono|Code/.test(n) ? "monospace" : SERIF.test(n) ? "serif" : /Caveat|Marker/.test(n) ? "cursive" : "sans-serif";
CS.gfStack = n => `"${n}", ${generic(n)}`;
/** The Google family a `font-family` value starts with, if it is one the live page loads. */
CS.gfName = ff => {
    const first = String(ff || "").split(",")[0].trim().replace(/^["']|["']$/g, "").toLowerCase();
    return GF.find(g => g.toLowerCase() === first) || null;
};
const loaded = new Set();
CS.loadFonts = (names) => {
    names = names.filter(n => n && !loaded.has(n));
    if (!names.length) return;
    names.forEach(n => loaded.add(n));
    const l = document.createElement("link");
    l.rel = "stylesheet";
    l.href = "https://fonts.googleapis.com/css2?" + names.map(n => "family=" + n.replace(/ /g, "+") + ":wght@300;400;500;600;700;800").join("&") + "&display=swap";
    // Text boxes change size once the font arrives; redraw the selection around them.
    l.onload = () => document.fonts && document.fonts.ready.then(() => CS.renderSel());
    document.head.appendChild(l);
};
function usedFonts() {
    const out = new Set();
    S.canvas.children.forEach(n => [n.styles, n.styles.tablet, n.styles.mobile].forEach(l => { const g = l && CS.gfName(l.font_family); if (g) out.add(g); }));
    return [...out];
}
const renderBoard = CS.renderBoard;
CS.renderBoard = () => { CS.loadFonts(usedFonts()); renderBoard(); };

/** The font picker: system fonts, then every Google font the live page can load. */
CS.fontSelect = (val) => {
    const opt = (v, l) => `<option value="${esc(v)}"${v === val ? " selected" : ""}>${esc(l)}</option>`;
    const g = CS.gfName(val);
    const known = CS.FONTS.some(f => f[1] === val) || (g && CS.gfStack(g) === val);
    let html = `<label class="cs-f full"><select data-s="font_family">`;
    if (val && !known) html += opt(val, g ? g : "Theme / custom");
    html += `<optgroup label="System">${CS.FONTS.map(([l, v]) => opt(v, l)).join("")}</optgroup>`;
    html += `<optgroup label="Google Fonts">${GF.map(n => opt(CS.gfStack(n), n)).join("")}</optgroup>`;
    return html + `</select></label>`;
};

// ---------------------------------------------------------------- custom_css declarations
/** `custom_css` as [property, value] pairs (declarations only; rule blocks are left alone). */
const decls = css => !css || css.includes("{") ? [] : css.split(";").map(d => {
    const i = d.indexOf(":");
    return i > 0 ? [d.slice(0, i).trim().toLowerCase(), d.slice(i + 1).trim()] : null;
}).filter(Boolean);
CS.decl = (n, prop) => { const d = decls(n.styles.custom_css).find(([k]) => k === prop); return d ? d[1] : null; };
CS.setDecl = (n, prop, value) => {
    if (isSet(n.styles.custom_css) && n.styles.custom_css.includes("{")) return;
    const list = decls(n.styles.custom_css).filter(([k]) => k !== prop);
    if (value) list.push([prop, value]);
    if (list.length) n.styles.custom_css = list.map(([k, v]) => `${k}: ${v}`).join("; ");
    else delete n.styles.custom_css;
};

// ---------------------------------------------------------------- shapes and lines
const SHAPES = {
    rect: ["Rectangle", null], ellipse: ["Ellipse", null],
    triangle: ["Triangle", "polygon(50% 0, 100% 100%, 0 100%)"],
    diamond: ["Diamond", "polygon(50% 0, 100% 50%, 50% 100%, 0 50%)"],
    pentagon: ["Pentagon", "polygon(50% 0, 100% 38%, 82% 100%, 18% 100%, 0 38%)"],
    hexagon: ["Hexagon", "polygon(25% 0, 75% 0, 100% 50%, 75% 100%, 25% 100%, 0 50%)"],
    star: ["Star", "polygon(50% 0, 61% 35%, 98% 35%, 68% 57%, 79% 91%, 50% 70%, 21% 91%, 32% 57%, 2% 35%, 39% 35%)"],
    arrow: ["Arrow", "polygon(0 35%, 62% 35%, 62% 8%, 100% 50%, 62% 92%, 62% 65%, 0 65%)"],
    cross: ["Cross", "polygon(35% 0, 65% 0, 65% 35%, 100% 35%, 100% 65%, 65% 65%, 65% 100%, 35% 100%, 35% 65%, 0 65%, 0 35%, 35% 35%)"]
};
CS.isLine = n => n.type === "Container" && (n.shape === "line" || (!n.shape && (px(n.styles.height) || 99) <= 4 && n.styles.border_radius !== "50%"));
CS.shapeOf = n => n.shape && SHAPES[n.shape] ? n.shape : n.styles.border_radius === "50%" ? "ellipse" : "rect";
CS.setShape = (n, k) => setShape(n, k);
function setShape(n, k) {
    n.shape = k;
    CS.setDecl(n, "clip-path", SHAPES[k][1]);
    if (k === "ellipse") n.styles.border_radius = "50%";
    else if (n.styles.border_radius === "50%") delete n.styles.border_radius;
    if (SHAPES[k][1]) { delete n.styles.box_shadow; delete n.styles.border_width; delete n.styles.border_style; delete n.styles.border_color; }
}
/** Line thickness, style and colour, whichever way the line is drawn. */
function lineOf(n) {
    const bt = /^(\d+(?:\.\d+)?)px\s+(solid|dashed|dotted)\s+(.+)$/.exec(n.styles.border_top || "");
    if (bt) return { t: Number(bt[1]), style: bt[2], c: bt[3] };
    return { t: Math.max(1, px(n.styles.height) || 2), style: "solid", c: n.styles.background_color || "#16171b" };
}
function setLine(n, o) {
    const L = Object.assign(lineOf(n), o), s = n.styles;
    n.shape = "line";
    if (L.style === "solid") {
        delete s.border_top; s.height = L.t + "px"; s.background_color = L.c;
        if (n.round) s.border_radius = L.t / 2 + "px"; else delete s.border_radius;
    } else {
        s.height = "0px"; delete s.background_color; delete s.border_radius;
        s.border_top = `${L.t}px ${L.style} ${L.c}`;
    }
}
const handlesFor = CS.handlesFor;
// A line, and a form that fits its fields, only change width.
CS.handlesFor = n => CS.isLine(n) || ((n.type === "Form" || n.type === "NativeForm") && !CS.isSet(n.styles.height)) ? ["e", "w"] : handlesFor(n);

const GRAD = /^linear-gradient\((-?\d+)deg,\s*([^,]+),\s*([^,]+)\)$/;
const SHADOWS = [["", "None"], ["0 2px 8px rgba(0,0,0,.12)", "Soft"], ["0 10px 30px rgba(0,0,0,.18)", "Medium"], ["0 24px 60px rgba(0,0,0,.28)", "Strong"]];

/** Appearance of a shape or line, in place of the generic fill/border section. */
CS.shapeSection = (n) => {
    const { fld, color, sel, sec, lab } = CS.ui, s = n.styles;
    if (CS.isLine(n)) {
        const L = lineOf(n);
        let body = `<div class="cs-grid">${fld("Weight", 'type="number" min="1" max="80" data-x="line-t"', L.t)}</div>`;
        body += lab("Style") + sel('data-x="line-style"', [["solid", "Solid"], ["dashed", "Dashed"], ["dotted", "Dotted"]], L.style);
        body += lab("Colour") + color("line-c", L.c, "x");
        if (L.style === "solid") body += `<label class="cs-check"><input type="checkbox" data-x="line-round"${n.round ? " checked" : ""}> Rounded ends</label>`;
        body += `<p class="cs-note" style="margin-top:8px">Rotate the line with the round handle or the ° field.</p>`;
        return sec("Line", body);
    }
    const k = CS.shapeOf(n), poly = !!SHAPES[k][1], g = GRAD.exec(s.background_gradient || "");
    let body = sel('data-x="shape"', Object.keys(SHAPES).map(key => [key, SHAPES[key][0]]), k);
    body += lab("Fill") + `<div class="cs-btnrow cs-seg"><button data-x-btn="fill" data-v="solid" aria-pressed="${!g}">Solid</button><button data-x-btn="fill" data-v="grad" aria-pressed="${!!g}">Gradient</button></div>`;
    if (g) {
        body += `<div class="cs-grid cs-grad" style="margin-top:6px">${color("grad-a", g[2].trim(), "x")}${color("grad-b", g[3].trim(), "x")}${fld("°", 'type="number" data-x="grad-angle"', g[1])}</div>`;
    } else body += `<div style="margin-top:6px">${color("background_color", s.background_color || "")}</div>`;
    if (!poly) {
        body += `<div class="cs-grid" style="margin-top:6px">${k === "ellipse" ? "" : fld("Radius", 'data-s="border_radius" spellcheck="false"', s.border_radius || "0")}${fld("Border", 'type="number" min="0" data-border="w"', px(s.border_width) || 0)}</div>`;
        if (px(s.border_width)) body += lab("Border") + `<div class="cs-grid">${sel('data-s="border_style"', [["solid", "Solid"], ["dashed", "Dashed"], ["dotted", "Dotted"], ["double", "Double"]], s.border_style || "solid")}</div>` + color("border_color", s.border_color || "#16171b");
        body += lab("Shadow") + sel('data-s="box_shadow"', SHADOWS, s.box_shadow || "");
    } else body += `<p class="cs-note" style="margin-top:8px">Cut-out shapes have no border or shadow.</p>`;
    return sec("Shape", body);
};

// ---------------------------------------------------------------- embed, map, form
const forms = S.boot.forms || [];
CS.widgetSection = (n) => {
    const { sel, sec, lab } = CS.ui, d = n.data || {};
    if (n.type === "CustomHtml") return sec("Embed",
        `${lab("Embed code")}<textarea class="cs-code" data-x="raw" rows="6" spellcheck="false" placeholder="<iframe src=&quot;https://…&quot;></iframe>">${esc(d.raw || "")}</textarea>
         <p class="cs-note" style="margin-top:6px">Paste embed code from YouTube, Spotify, Figma, Typeform, Calendly and the like. It fills this frame on the live page.</p>`);
    if (n.type === "Map") return sec("Map",
        `${lab("Address or place")}<label class="cs-f full"><input data-x="address" value="${esc(d.address || "")}" placeholder="Damrak 1, Amsterdam"></label>
         ${lab("Zoom")}<label class="cs-f full"><input type="range" min="3" max="20" data-x="zoom" value="${esc(d.zoom || 14)}"></label>`);
    if (n.type === "Form" || n.type === "NativeForm") {
        if (!forms.length) return sec("Form", `<p class="cs-note">There are no forms yet. Make one in FormStudio, then pick it here. Entries arrive in FormStudio's inbox.</p><a class="cs-btn block" href="/d-admin/forms" target="_blank" rel="noopener">Open FormStudio</a>`);
        return sec("Form", `${lab("Form")}${sel('data-x="form"', [[0, "Choose a form"]].concat(forms.map(f => [f.id, f.title || "Form " + f.id])), d.form_id || 0)}
            ${d.form_id ? "" : '<p class="cs-note cs-warn">Choose a form, or visitors will see a placeholder that can\'t be sent.</p>'}
            <div class="cs-actions" style="margin-top:8px"><a class="cs-btn" href="/d-admin/forms${d.form_id ? "?form_id=" + d.form_id : ""}" target="_blank" rel="noopener">Edit in FormStudio</a></div>
            <p class="cs-note" style="margin-top:8px">Fields and the thank-you message are set in FormStudio. Its own styling is used on the live page.</p>`);
    }
    return "";
};

const make = CS.make;
CS.make = (tool) => {
    const id = CS.uid();
    switch (tool) {
        case "embed": return { id, type: "CustomHtml", data: { raw: "" }, styles: { width: "560px", height: "315px" } };
        case "map": return { id, type: "Map", data: { address: "Amsterdam", zoom: 13 }, styles: { width: "560px", height: "360px" } };
        case "form": return { id, type: "Form", data: { form_id: (forms[0] && forms[0].id) || 0 },
            styles: { width: "440px", height: "460px", font_family: CS.FONTS[0][1], font_size: "15px", text_color: "#16171b" } };
        case "line": { const n = make(tool); n.shape = "line"; return n; }
        case "triangle": case "star": case "hexagon": case "diamond": {
            const n = make("rect"); setShape(n, tool); n.styles.background_color = "#f5cf45"; n.styles.width = n.styles.height = "240px"; return n;
        }
    }
    return make(tool);
};

/** Board elements for the widgets the core renderer doesn't draw. */
const SANDBOX = "allow-scripts allow-popups allow-presentation";
/** The https address of embed code that is just one iframe pointing at another site, or null. */
function singleFrame(raw) {
    const t = document.createElement("template");
    t.innerHTML = String(raw || "").trim();
    const els = t.content.children;
    if (els.length !== 1 || els[0].tagName !== "IFRAME") return null;
    try {
        const u = new URL(els[0].getAttribute("src") || "", location.href);
        return u.protocol === "https:" && u.origin !== location.origin ? u.href : null;
    } catch (e) { return null; }
}
CS.extraEl = (n) => {
    const d = n.data || {}, el = document.createElement("div");
    if (n.type === "CustomHtml") {
        el.className = "cs-embed";
        if (!String(d.raw || "").trim()) el.innerHTML = `<div class="cs-ph"><div>&lt;/&gt;<br>Embed: paste code in the panel</div></div>`;
        else if (singleFrame(d.raw)) {
            // A lone iframe from another site is already isolated from the editor: show it as is.
            const src = singleFrame(d.raw), f = document.createElement("iframe");
            f.src = src; f.setAttribute("tabindex", "-1"); f.setAttribute("loading", "lazy");
            f.setAttribute("allow", "autoplay; encrypted-media; picture-in-picture; fullscreen");
            el.appendChild(f);
        } else {
            // Other code runs in a sandboxed frame with no access to the editor; clicks go to the board.
            const f = document.createElement("iframe");
            f.setAttribute("sandbox", SANDBOX); f.setAttribute("tabindex", "-1");
            f.srcdoc = "<style>html,body{margin:0;height:100%;overflow:hidden}body>iframe{display:block;width:100%;height:100%;border:0}</style>" + d.raw;
            el.appendChild(f);
        }
        return el;
    }
    if (n.type === "Map") {
        el.className = "cs-embed";
        const q = encodeURIComponent(d.address || "");
        el.innerHTML = q ? `<iframe tabindex="-1" loading="lazy" referrerpolicy="no-referrer-when-downgrade" src="https://maps.google.com/maps?q=${q}&t=m&z=${parseInt(d.zoom, 10) || 14}&output=embed&iwloc=near"></iframe>`
            : `<div class="cs-ph"><div>Map: add an address</div></div>`;
        return el;
    }
    if (n.type === "Form" || n.type === "NativeForm") {
        const f = forms.find(x => x.id === d.form_id);
        const fields = f && f.fields.length ? f.fields : [{ label: "Your name", type: "text" }, { label: "Email", type: "email" }, { label: "Message", type: "textarea" }];
        if (CS.da && CS.da(n, "form-skin")) {
            // The same structure as the live FormStudio form, so the form style CSS applies to both.
            el.className = "cs-formskin";
            const ph = x => esc(x.placeholder || (CS.da(n, "form-labels") === "hide" ? x.label : ""));
            el.innerHTML = `<div class="dp-native-form-card"><h3>${esc(f ? f.title : d.form_id === "auto" ? "Get in touch" : "Choose a form in the panel")}</h3><form onsubmit="return false"><div>`
                + fields.slice(0, 8).map(x => `<div class="dp-form-field-wrap">${x.type === "checkbox" ? `<label><input type="checkbox" tabindex="-1"> ${esc(x.label)}</label>`
                    : `<label>${esc(x.label)}</label>${x.type === "textarea" ? `<textarea tabindex="-1" readonly placeholder="${ph(x)}"></textarea>` : `<input tabindex="-1" readonly placeholder="${ph(x)}">`}`}</div>`).join("")
                + `</div><button type="submit" tabindex="-1">${esc((f && f.submit) || "Send")}</button></form></div>`;
            return el;
        }
        el.className = "cs-formmock";
        el.innerHTML = (f ? `<div class="cs-fm-title">${esc(f.title)}</div>` : `<div class="cs-fm-title cs-muted">Form: choose one in the panel</div>`)
            + fields.slice(0, 8).map(x => x.type === "checkbox" ? `<div class="cs-fm-check"><i></i>${esc(x.label)}</div>`
                : `<div class="cs-fm-field"><span>${esc(x.label)}</span><i${x.type === "textarea" ? ' class="tall"' : ""}>${esc(x.placeholder || "")}</i></div>`).join("")
            + `<div class="cs-fm-btn">Send</div>`;
        return el;
    }
    return null;
};

/** Styles the core renderer doesn't map: top borders (dashed lines), gradients, clip-paths. */
const styleEl = CS.styleEl;
CS.styleEl = (el, n) => {
    styleEl(el, n);
    const r = p => CS.raw(n, p), st = el.style;
    if (r("border_top")) st.borderTop = r("border_top");
    if (r("background_gradient")) st.backgroundImage = r("background_gradient");
    if (n.type === "Map" || n.type === "CustomHtml") st.background = st.background || "#e9e9ec";
    decls(r("custom_css")).forEach(([k, v]) => { try { st.setProperty(k, v); } catch (e) { /* ignore */ } });
};

// ---------------------------------------------------------------- inspector events
function sel1() { return CS.selNodes(); }
function onX(t, live) {
    const k = t.dataset.x, v = t.value, nodes = sel1();
    if (!nodes.length || k === undefined) return false;
    const apply = () => nodes.forEach(n => {
        const d = n.data = n.data || {};
        if (k === "shape") setShape(n, v);
        else if (k === "line-t") setLine(n, { t: Math.max(1, Math.min(80, Number(v) || 1)) });
        else if (k === "line-style") setLine(n, { style: v });
        else if (k === "line-c") setLine(n, { c: v || "#16171b" });
        else if (k === "line-round") { n.round = t.checked; if (!t.checked) delete n.round; setLine(n, {}); }
        else if (k === "grad-a" || k === "grad-b" || k === "grad-angle") {
            const g = GRAD.exec(n.styles.background_gradient || "") || [0, "180", "#3d5afe", "#ff7657"];
            const a = k === "grad-a" ? v : g[2].trim(), b = k === "grad-b" ? v : g[3].trim(), ang = k === "grad-angle" ? (parseInt(v, 10) || 0) : g[1];
            n.styles.background_gradient = `linear-gradient(${ang}deg, ${a}, ${b})`;
        }
        else if (k === "raw") d.raw = t.value;
        else if (k === "address") d.address = v;
        else if (k === "zoom") d.zoom = parseInt(v, 10) || 14;
        else if (k === "form") d.form_id = parseInt(v, 10) || 0;
    });
    if (live) { apply(); CS.renderBoard(); CS.renderSel(); }
    else CS.change(apply);
    return true;
}
CS.onExtraChange = (t) => onX(t, false);
CS.onExtraInput = (t) => t.type === "color" && onX(t, true);
CS.onExtraClick = (b) => {
    if (b.dataset.xBtn !== "fill") return false;
    CS.change(() => sel1().forEach(n => {
        if (b.dataset.v === "grad") { if (!n.styles.background_gradient) n.styles.background_gradient = `linear-gradient(135deg, ${n.styles.background_color || "#3d5afe"}, #ff7657)`; }
        else delete n.styles.background_gradient;
    }));
    return true;
};
})();
"###;
