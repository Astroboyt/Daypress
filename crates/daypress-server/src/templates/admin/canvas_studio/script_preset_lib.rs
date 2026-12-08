//! Canvas Studio's built-in preset library: our own ready-made pieces, from single buttons to
//! working menus and popups. `CS.presetLibrary()` builds it on first use.
//!
//! Each preset is `{ name, tags, at, groups, nodes }`. A node may carry `g` (a group key within
//! the preset), `ref` (a local name) and `csTarget` (`"@group"` or `["#ref"]`); inserting a preset
//! turns those into real group ids and element ids. `at` is `top` or `bottom` for pieces that
//! belong at an edge of the page. Coordinates are desktop px on a 1200px design.

pub const JS_PRESET_LIB: &str = r###"
(function() {
"use strict";
const CS = window.CS;
let cache = null;

CS.presetLibrary = () => cache || (cache = build());

function build() {
const gf = n => CS.gfStack ? CS.gfStack(n) : `"${n}", sans-serif`;
const SANS = gf("Inter"), GROT = gf("Space Grotesk"), SERIF = gf("Fraunces"), DISPLAY = gf("Instrument Serif"),
    MONO = gf("Space Mono"), HEAVY = gf("Archivo Black"), TALL = gf("Bebas Neue");
const INK = "#16171b", PAPER = "#f4f1ea", BLUE = "#3d5afe", CORAL = "#ff6b4a", LIME = "#d4f25a", LILAC = "#c9b8ff", GREEN = "#1f7a5a", GREY = "#6b6f78";
const px = v => v + "px";
const TR = ms => ["background-color", "color", "border-color", "box-shadow", "transform"].map(p => `${p} ${ms}ms ease`).join(", ");

/** Adds the preset-only extras to a node. */
function X(n, e) {
    if (!e) return n;
    if (e.g) n.g = e.g;
    if (e.ref) n.ref = e.ref;
    if (e.name) n.name = e.name;
    if (e.a) { const a = n.styles.data_attributes = n.styles.data_attributes || {}; Object.keys(e.a).forEach(k => { a["data-cs-" + k] = String(e.a[k]); }); }
    if (e.tgt) n.csTarget = e.tgt;
    if (e.hover) { n.styles.hover = e.hover; n.styles.transition = TR(e.ms || 250); }
    if (e.shape) CS.setShape(n, e.shape);
    if (e.css) n.styles.custom_css = e.css;
    return n;
}
const pick = (o) => { const e = {}; ["g", "ref", "name", "a", "tgt", "hover", "ms", "shape", "css"].forEach(k => { if (o && k in o) { e[k] = o[k]; delete o[k]; } }); return e; };
const node = (type, data, st, o) => { const e = pick(o); return X({ type, data, styles: Object.assign(st, o) }, e); };
const H = (text, x, y, w, fs, o) => node("Heading", { text, level: 2 }, { left: px(x), top: px(y), width: px(w), font_family: SANS, font_size: px(fs), font_weight: "700", line_height: "1.05", letter_spacing: "-1px", text_color: INK, margin_top: "0px", margin_bottom: "0px" }, o);
const T = (html, x, y, w, fs, o) => node("Text", { content_html: /^</.test(html) ? html : `<p>${html}</p>` }, { left: px(x), top: px(y), width: px(w), font_family: SANS, font_size: px(fs), line_height: "1.5", text_color: INK }, o);
const R = (x, y, w, h, fill, o) => node("Container", {}, { left: px(x), top: px(y), width: px(w), height: px(h), background_color: fill }, o);
const C = (x, y, d, fill, o) => R(x, y, d, d, fill, Object.assign({ border_radius: "50%" }, o));
const B = (text, x, y, w, h, o) => node("Button", { text, url: "#", target: "_self" }, { left: px(x), top: px(y), width: px(w), height: px(h), border_width: "0px", padding_left: "0px", padding_right: "0px", padding_top: "0px", padding_bottom: "0px", display: "flex", align_items: "center", justify_content: "center", font_family: SANS, font_size: "16px", font_weight: "600", text_color: "#ffffff", background_color: INK, border_radius: px(h / 2), text_decoration: "none" }, o);
const LINK = (text, x, y, w, o) => B(text, x, y, w, 40, Object.assign({ background_color: "transparent", text_color: INK, font_weight: "500", border_radius: "0px" }, o));
const IMG = (x, y, w, h, o) => node("Image", { src: "", alt: "" }, { left: px(x), top: px(y), width: px(w), height: px(h), object_fit: "cover" }, o);
const VID = (x, y, w, h, o) => node("Video", { url: "", aspect_ratio: "16/9", autoplay: false, muted: false, loop_video: false }, { left: px(x), top: px(y), width: px(w), height: px(h) }, o);
const MAP = (x, y, w, h, o) => node("Map", { address: "Amsterdam", zoom: 13 }, { left: px(x), top: px(y), width: px(w), height: px(h) }, o);
const FORM = (x, y, w, h, skin, vars, o) => {
    const a = Object.assign({ "form-skin": skin }, (o && o.a) || {});
    if (o) delete o.a;
    // Forms size to their fields; a card behind them comes from the form style (--cs-card).
    return node("Form", { form_id: "auto" }, Object.assign({ left: px(x), top: px(y), width: px(w) }, h ? { height: px(h) } : {}, { font_family: SANS, font_size: "15px", text_color: INK }),
        Object.assign({ a, css: Object.entries(vars || {}).map(([k, v]) => `--cs-${k}: ${v}`).join("; ") || undefined }, o));
};
const LINE = (x, y, w, color, o) => R(x, y, w, 1, color || "rgba(22,23,27,0.15)", o);
const anim = (fx, delay, extra) => Object.assign({ anim: fx }, delay ? { delay } : {}, extra || {});
const LOGO = (x, y, color) => H("Studio Nord", x, y, 220, 22, { letter_spacing: "-0.4px", text_color: color || INK });

// Pinned pieces (menus, popups) stay on screen and above the page.
const FIX = extra => Object.assign({ pin: "fixed-top" }, extra || {});
const pinZ = (z) => ({ z_index: String(z) });
/** A phone layout (375px wide screen) for a fixed piece: numbers are px. */
const PH = (n, m) => { n.styles.mobile = Object.fromEntries(Object.entries(m).map(([k, v]) => [k, typeof v === "number" ? v + "px" : v])); return n; };

return [
// ================================================================ interactive
{ cat: "Animated", group: "Interactive", icon: "spark", items: [
    { name: "Rise in, one by one", tags: ["Animated"], nodes: [
        T("New season", 0, 0, 300, 14, { text_color: GREY, a: anim("up") }),
        H("Things that move as you scroll", 0, 32, 640, 64, { a: anim("up", 120) }),
        T("Each line rises into place a moment after the one before.", 0, 190, 480, 19, { text_color: GREY, a: anim("up", 240) }),
        B("Start reading", 0, 270, 200, 56, { a: anim("up", 360) })] },
    { name: "Unblur headline", tags: ["Animated"], nodes: [H("Comes into focus", 0, 0, 900, 110, { font_family: DISPLAY, font_weight: "400", letter_spacing: "-3px", a: anim("blur", 0, { dur: 1400 }) })] },
    { name: "Parallax layers", tags: ["Parallax"], nodes: [
        C(0, 40, 360, CORAL, { a: { parallax: -30 } }), R(420, 0, 380, 460, LILAC, { a: { parallax: 20 } }),
        H("Depth", 160, 170, 700, 160, { font_family: HEAVY, font_weight: "400", letter_spacing: "-6px", a: { parallax: 45 } })] },
    { name: "Picture settles in", tags: ["Animated"], nodes: [IMG(0, 0, 900, 520, { a: anim("zoom-out", 0, { dur: 1600 }) })] },
    { name: "Spinning badge", tags: ["Animated"], nodes: [
        R(0, 0, 200, 200, LIME, { shape: "star", a: anim("spin", 0, { dur: 1200 }) }),
        H("NEW", 40, 82, 120, 32, { text_align: "center", font_family: HEAVY, font_weight: "400", letter_spacing: "0px", a: anim("fade", 500) })] },
    { name: "Opening titles", tags: ["Animated", "On load"], nodes: [
        H("Hello.", 0, 0, 800, 180, { font_family: TALL, font_weight: "400", letter_spacing: "0px", line_height: "0.9", a: anim("up", 0, { trigger: "load", dur: 1200 }) }),
        T("Plays the moment the page opens.", 6, 180, 420, 20, { text_color: GREY, a: anim("fade", 600, { trigger: "load" }) })] },
    { name: "From both sides", tags: ["Animated"], nodes: [
        R(0, 0, 520, 320, BLUE, { a: anim("left", 0, { dur: 1000 }) }), R(560, 60, 520, 320, CORAL, { a: anim("right", 150, { dur: 1000 }) })] }
] },
{ cat: "Hover", group: "Interactive", icon: "cursor", items: [
    { name: "Fill on hover", tags: ["Hover"], nodes: [B("Hover me", 0, 0, 220, 60, { background_color: "transparent", text_color: INK, border_width: "2px", border_style: "solid", border_color: INK, hover: { background_color: INK, text_color: "#ffffff" } })] },
    { name: "Colour swap", tags: ["Hover"], nodes: [B("Join now", 0, 0, 220, 60, { background_color: CORAL, hover: { background_color: LIME, text_color: INK } })] },
    { name: "Lift tile", tags: ["Hover"], nodes: [B("Read the story →", 0, 0, 380, 240, { background_color: PAPER, text_color: INK, align_items: "flex-end", justify_content: "flex-start", padding_left: "28px", padding_bottom: "26px", font_size: "22px", border_radius: "18px", border_width: "1px", border_style: "solid", border_color: "rgba(22,23,27,.08)", box_shadow: "0 2px 6px rgba(0,0,0,.06)", hover: { transform: "translateY(-8px)", box_shadow: "0 24px 60px rgba(0,0,0,.18)" }, ms: 350 })] },
    { name: "Grow picture", tags: ["Hover"], nodes: [IMG(0, 0, 520, 360, { border_radius: "14px", hover: { transform: "scale(1.04)", box_shadow: "0 24px 60px rgba(0,0,0,.25)" }, ms: 450 })] },
    { name: "Underline appears", tags: ["Hover"], nodes: [LINK("See all projects", 0, 0, 180, { font_size: "18px", border_style: "solid", border_width: "0px 0px 2px 0px", border_color: "transparent", hover: { border_color: INK } })] },
    { name: "Circle that grows", tags: ["Hover"], nodes: [B("Go", 0, 0, 140, 140, { background_color: BLUE, font_size: "22px", border_radius: "50%", hover: { background_color: INK, transform: "scale(1.12)" }, ms: 300 })] },
    { name: "Arrow nudge", tags: ["Hover"], nodes: [B("Next chapter  →", 0, 0, 260, 64, { background_color: LIME, text_color: INK, border_radius: "0px", hover: { transform: "translateY(-3px)", box_shadow: "6px 6px 0 #16171b" }, ms: 200 })] }
] },
{ cat: "Clicks", group: "Interactive", icon: "tap", items: [
    { name: "Read more", tags: ["Click"], groups: { more: "More text" }, nodes: [
        T("The short version sits here, two or three lines long, so visitors get the idea straight away.", 0, 0, 560, 19),
        B("Read more", 0, 100, 160, 48, { background_color: "transparent", text_color: INK, border_width: "1.5px", border_style: "solid", border_color: INK, a: { click: "toggle" }, tgt: "@more" }),
        T("And here is the longer version. It stays hidden until someone asks for it, then fades in below the button. Click again to hide it.", 0, 172, 560, 19, { g: "more", text_color: GREY, a: { start: "hidden" } })] },
    { name: "Hotspot on a picture", tags: ["Click"], groups: { tip: "Hotspot note" }, nodes: [
        IMG(0, 0, 720, 460, { border_radius: "12px" }),
        B("+", 420, 180, 44, 44, { background_color: "#ffffff", text_color: INK, font_size: "24px", font_weight: "400", box_shadow: "0 6px 18px rgba(0,0,0,.25)", a: { click: "toggle" }, tgt: "@tip", hover: { transform: "scale(1.15)" } }),
        R(476, 150, 230, 104, "#ffffff", { g: "tip", border_radius: "12px", box_shadow: "0 14px 40px rgba(0,0,0,.2)", a: { start: "hidden" } }),
        T("<p><strong>Hand-thrown vase</strong><br>Stoneware, 32 cm. Made to order.</p>", 494, 168, 200, 15, { g: "tip", a: { start: "hidden" } })] },
    { name: "Three hotspots", tags: ["Click"], groups: { a: "Note 1", b: "Note 2", c: "Note 3" }, nodes: [
        IMG(0, 0, 900, 520, { border_radius: "12px" }),
        ...[["a", 160, 140], ["b", 470, 300], ["c", 700, 120]].flatMap(([k, x, y], i) => [
            B(String(i + 1), x, y, 40, 40, { background_color: CORAL, font_size: "15px", a: { click: "toggle" }, tgt: "@" + k, hover: { transform: "scale(1.15)" } }),
            T(`<p><strong>Detail ${i + 1}</strong><br>Say something about this spot.</p>`, x + 52, y - 6, 180, 14, { g: k, background_color: "#ffffff", padding_top: "10px", padding_left: "12px", padding_right: "12px", padding_bottom: "10px", border_radius: "10px", box_shadow: "0 10px 30px rgba(0,0,0,.18)", a: { start: "hidden" } })])] }
] },
// ================================================================ elements
{ cat: "Typography", group: "Elements", icon: "type", items: [
    { name: "Display headline", nodes: [H("Make it big", 0, 0, 900, 120, { letter_spacing: "-4px", line_height: "0.95" })] },
    { name: "Editorial title", nodes: [H("A quieter kind of headline", 0, 0, 720, 60, { font_family: DISPLAY, font_weight: "400", letter_spacing: "-0.5px", line_height: "1.05" })] },
    { name: "Label and title", nodes: [T("Chapter one", 0, 0, 300, 14, { text_color: GREY, font_family: MONO, text_transform: "uppercase" }), H("Where it starts", 0, 30, 640, 64)] },
    { name: "Body column", nodes: [T("Write the paragraph here. A column around 60 to 70 characters wide reads comfortably at this size, with enough space between the lines.", 0, 0, 560, 19, { line_height: "1.6" })] },
    { name: "Pull quote", nodes: [R(0, 0, 4, 120, INK), T("“Say the one line people will remember.”", 28, 0, 560, 32, { font_family: SERIF, line_height: "1.25" })] },
    { name: "Big number", nodes: [H("87%", 0, 0, 420, 180, { font_family: HEAVY, font_weight: "400", letter_spacing: "-6px", line_height: "0.9" }), T("of readers finish a page that tells one story well.", 8, 180, 360, 18, { text_color: GREY })] },
    { name: "Bullet list", nodes: [T("<ul><li>Short points read faster</li><li>Keep each one to a line</li><li>Three to five is plenty</li></ul>", 0, 0, 480, 20, { line_height: "1.7" })] },
    { name: "Numbered list", nodes: [T("<ol><li>Pick the story</li><li>Find the pictures</li><li>Write the words last</li></ol>", 0, 0, 480, 20, { line_height: "1.7" })] },
    { name: "Serif and sans pair", nodes: [H("Notes on slow design", 0, 0, 700, 72, { font_family: SERIF, font_weight: "400", letter_spacing: "-1.5px" }), T("A pairing with contrast: an expressive serif for titles, a plain sans for reading.", 0, 100, 520, 18, { text_color: GREY })] },
    { name: "Monospace caption", nodes: [T("FIG. 01 — STUDIO, 2026", 0, 0, 400, 13, { font_family: MONO, letter_spacing: "1px", text_color: GREY })] }
] },
{ cat: "Buttons", group: "Elements", icon: "button", items: [
    { name: "Solid pill", nodes: [B("Get in touch", 0, 0, 200, 56, { hover: { background_color: "#34353b" } })] },
    { name: "Outline", nodes: [B("Learn more", 0, 0, 200, 56, { background_color: "transparent", text_color: INK, border_width: "2px", border_style: "solid", border_color: INK, hover: { background_color: INK, text_color: "#ffffff" } })] },
    { name: "Square block", nodes: [B("Start now", 0, 0, 220, 64, { border_radius: "0px", background_color: BLUE, hover: { background_color: INK } })] },
    { name: "Text link", nodes: [B("Read more →", 0, 0, 140, 32, { background_color: "transparent", text_color: INK, justify_content: "flex-start", border_radius: "0px", text_decoration: "underline", hover: { text_color: BLUE } })] },
    { name: "Gradient pill", nodes: [B("Try it free", 0, 0, 220, 60, { background_gradient: `linear-gradient(90deg, ${CORAL}, ${LILAC})`, text_color: INK, hover: { transform: "scale(1.04)" } })] },
    { name: "Arrow circle", nodes: [B("→", 0, 0, 72, 72, { font_size: "26px", font_weight: "400", border_radius: "50%", hover: { background_color: BLUE, transform: "rotate(-45deg)" }, ms: 300 })] },
    { name: "Squircle", nodes: [B("Download", 0, 0, 200, 60, { border_radius: "18px", background_color: GREEN, hover: { transform: "translateY(-2px)", box_shadow: "0 10px 30px rgba(0,0,0,.18)" } })] },
    { name: "Hard shadow", nodes: [B("Press me", 0, 0, 200, 60, { background_color: LIME, text_color: INK, border_radius: "0px", border_width: "2px", border_style: "solid", border_color: INK, box_shadow: "5px 5px 0 #16171b", hover: { transform: "translateY(3px)", box_shadow: "2px 2px 0 #16171b" }, ms: 120 })] },
    { name: "Two buttons", nodes: [B("Book a call", 0, 0, 190, 56), B("See pricing", 206, 0, 170, 56, { background_color: "transparent", text_color: INK, border_width: "1.5px", border_style: "solid", border_color: "rgba(22,23,27,.25)", hover: { border_color: INK } })] }
] },
{ cat: "Forms", group: "Elements", icon: "form", items: [
    { name: "Pills, stacked", tags: ["Form"], nodes: [FORM(0, 0, 420, 0, "pill")] },
    { name: "Subscribe in one row", tags: ["Form"], nodes: [FORM(0, 0, 640, 0, "inline", {}, { a: { "form-labels": "hide", "form-title": "hide" } })] },
    { name: "Underlined", tags: ["Form"], nodes: [FORM(0, 0, 460, 0, "underline", { accent: BLUE })] },
    { name: "Boxed", tags: ["Form"], nodes: [FORM(0, 0, 440, 0, "boxed", { r: "0px", accent: INK })] },
    { name: "Soft on colour", tags: ["Form"], nodes: [FORM(0, 0, 520, 0, "soft", { card: LILAC, pad: "40px", "card-r": "28px", field: "#ffffff", line: "transparent" })] },
    { name: "Dark", tags: ["Form"], nodes: [FORM(0, 0, 520, 0, "pill", { card: INK, pad: "40px", "card-r": "20px", accent: LIME, "on-accent": INK, field: "#26272b", "field-ink": "#ffffff", ink: "#ffffff", line: "rgba(255,255,255,.14)" }, { text_color: "#ffffff" })] }
] },
{ cat: "Media", group: "Elements", icon: "media", items: [
    { name: "Video with caption", nodes: [VID(0, 0, 800, 450, { border_radius: "12px" }), T("A short line about the film, who made it and when.", 0, 470, 560, 15, { text_color: GREY })] },
    { name: "Picture with caption", nodes: [IMG(0, 0, 640, 440), T("FIG. 01 — Caption in small type", 0, 456, 400, 13, { font_family: MONO, text_color: GREY })] },
    { name: "Two pictures", nodes: [IMG(0, 0, 520, 640), IMG(560, 120, 400, 520)] },
    { name: "Rounded picture", nodes: [IMG(0, 0, 480, 600, { border_radius: "240px" })] },
    { name: "Map card", nodes: [R(0, 0, 760, 380, PAPER, { border_radius: "20px", border_width: "1px", border_style: "solid", border_color: "rgba(22,23,27,.08)" }), MAP(380, 20, 360, 340, { border_radius: "12px" }), H("Visit us", 36, 40, 300, 40), T("<p>Keizersgracht 123<br>1015 CJ Amsterdam<br><br>Open Tuesday to Saturday, 10–6</p>", 36, 104, 300, 16)] }
] },
{ cat: "Cards", group: "Elements", icon: "card", items: [
    { name: "Feature card", nodes: [R(0, 0, 360, 260, PAPER, { border_radius: "20px", border_width: "1px", border_style: "solid", border_color: "rgba(22,23,27,.08)" }), C(28, 28, 56, CORAL), H("Fast by default", 28, 120, 300, 28, { letter_spacing: "-0.5px" }), T("One sentence on why this matters to the person reading.", 28, 166, 300, 16, { text_color: GREY })] },
    { name: "Profile", nodes: [IMG(0, 0, 200, 200, { border_radius: "50%" }), H("Ada Lindqvist", 0, 220, 300, 26, { letter_spacing: "-0.3px" }), T("Creative director", 0, 254, 300, 15, { text_color: GREY })] },
    { name: "Pricing", nodes: [R(0, 0, 360, 400, "#ffffff", { border_radius: "20px", border_width: "1px", border_style: "solid", border_color: "rgba(22,23,27,.12)" }), T("Studio", 32, 32, 200, 15, { text_color: GREY }), H("€24", 32, 60, 200, 64, { letter_spacing: "-2px" }), T("<ul><li>Unlimited pages</li><li>Custom domain</li><li>Forms and analytics</li></ul>", 32, 150, 296, 16, { line_height: "1.8" }), B("Choose Studio", 32, 316, 296, 52, { hover: { background_color: BLUE } })] },
    { name: "Quote card", nodes: [R(0, 0, 520, 250, LIME, { border_radius: "24px" }), T("“They took a vague idea and turned it into the best page we've ever had.”", 36, 36, 440, 24, { font_family: SERIF, line_height: "1.3" }), T("— Mira K., Founder", 36, 188, 300, 15)] },
    { name: "Stats row", nodes: [...[["12k", "readers a month"], ["48", "stories so far"], ["9.6", "average rating"]].flatMap(([v, l], i) => [H(v, i * 300, 0, 260, 80, { letter_spacing: "-3px" }), T(l, i * 300 + 4, 92, 240, 15, { text_color: GREY })])] },
    { name: "Event", nodes: [R(0, 0, 640, 160, PAPER, { border_radius: "16px", border_width: "1px", border_style: "solid", border_color: "rgba(22,23,27,.08)" }), H("14", 28, 26, 100, 64, { letter_spacing: "-2px" }), T("MAR", 30, 96, 100, 13, { font_family: MONO, text_color: GREY }), H("Open studio evening", 140, 36, 320, 28, { letter_spacing: "-0.4px" }), T("Doors at 7. Drinks and new work.", 140, 78, 320, 15, { text_color: GREY }), B("RSVP", 500, 52, 112, 48)] }
] },
// ================================================================ sections
{ cat: "Menus", group: "Sections", icon: "menu", items: [
    { name: "Top bar", at: "top", nodes: [R(0, 0, 1200, 80, "#ffffff"), LOGO(40, 26), LINK("Work", 760, 20, 100), LINK("About", 870, 20, 100), B("Contact", 1010, 20, 150, 40, { hover: { background_color: BLUE } })] },
    { name: "Centred logo", at: "top", nodes: [H("Studio Nord", 450, 26, 300, 24, { text_align: "center", letter_spacing: "-0.4px" }), LINK("Work", 40, 20, 100), LINK("Contact", 1060, 20, 100)] },
    { name: "Floating pill", tags: ["Fixed"], at: "top", nodes: [
        PH(R(340, 20, 520, 60, "rgba(255,255,255,.86)", { border_radius: "30px", box_shadow: "0 8px 30px rgba(0,0,0,.12)", a: FIX(), ...pinZ(30) }), { left: 16, top: 12, width: 343, height: 52, border_radius: 26 }),
        PH(H("Nord", 368, 37, 100, 22, { letter_spacing: "-0.4px", a: FIX(), ...pinZ(31) }), { left: 34, top: 27, width: 80, font_size: 18 }),
        PH(LINK("Work", 560, 30, 80, { font_size: "15px", a: FIX(), ...pinZ(31) }), { left: 160, top: 18, width: 58, height: 40, font_size: 14 }),
        PH(LINK("About", 640, 30, 80, { font_size: "15px", a: FIX(), ...pinZ(31) }), { left: 218, top: 18, width: 62, height: 40, font_size: 14 }),
        PH(B("Contact", 740, 30, 104, 40, { font_size: "15px", a: FIX(), ...pinZ(31) }), { left: 282, top: 20, width: 70, height: 36, font_size: 13, border_radius: 18 })] },
    { name: "Sticky bar", tags: ["Sticky"], at: "top", nodes: [
        R(0, 0, 1200, 72, INK, { a: { pin: "sticky" } }), H("Studio Nord", 40, 24, 220, 22, { letter_spacing: "-0.4px", text_color: "#ffffff", a: { pin: "sticky", "pin-offset": 24 } }),
        LINK("Work", 880, 16, 90, { text_color: "#ffffff", a: { pin: "sticky", "pin-offset": 16 } }),
        LINK("Contact", 980, 16, 120, { text_color: LIME, a: { pin: "sticky", "pin-offset": 16 } })] },
    { name: "Full-screen menu", tags: ["Click", "Fixed"], at: "top", groups: { menu: "Menu overlay" }, nodes: [
        LOGO(40, 30),
        PH(B("Menu", 1060, 24, 100, 44, { a: FIX({ click: "show" }), tgt: "@menu", ...pinZ(30), hover: { background_color: BLUE } }), { left: 279, top: 16, width: 80, height: 40, font_size: 14, border_radius: 20 }),
        R(0, 0, 1200, 800, INK, { g: "menu", name: "Menu backdrop", a: { start: "hidden", fill: "screen" }, ...pinZ(60) }),
        ...["Work", "Studio", "Journal", "Contact"].map((t, i) => PH(LINK(t, 80, 150 + i * 110, 700, { g: "menu", height: "96px", justify_content: "flex-start", font_family: TALL, font_size: "96px", font_weight: "400", text_color: "#ffffff", a: FIX({ start: "hidden" }), ...pinZ(61), hover: { text_color: LIME } }), { left: 24, top: 100 + i * 76, width: 327, height: 68, font_size: 60 })),
        PH(B("Close", 1060, 24, 100, 44, { g: "menu", background_color: "#ffffff", text_color: INK, a: FIX({ start: "hidden", click: "hide" }), tgt: "@menu", ...pinZ(62) }), { left: 279, top: 16, width: 80, height: 40, font_size: 14, border_radius: 20 })] },
    { name: "Side menu", tags: ["Click", "Fixed"], at: "top", groups: { side: "Side panel" }, nodes: [
        PH(B("☰", 1100, 24, 56, 56, { font_size: "22px", a: FIX({ click: "toggle" }), tgt: "@side", ...pinZ(30) }), { left: 307, top: 16, width: 52, height: 52, font_size: 20, border_radius: 26 }),
        PH(R(820, 0, 380, 800, PAPER, { g: "side", box_shadow: "-20px 0 60px rgba(0,0,0,.15)", a: FIX({ start: "hidden" }), ...pinZ(29) }), { left: 55, top: 0, width: 320, height: 1000 }),
        ...["Work", "Studio", "Journal", "Contact"].map((t, i) => PH(LINK(t, 860, 120 + i * 64, 280, { g: "side", height: "52px", justify_content: "flex-start", font_size: "32px", font_weight: "600", letter_spacing: "-0.5px", a: FIX({ start: "hidden" }), ...pinZ(30), hover: { text_color: CORAL } }), { left: 87, top: 96 + i * 56, width: 240, height: 48, font_size: 26 }))] }
] },
{ cat: "Popups", group: "Sections", icon: "popup", items: [
    { name: "Newsletter after 5 seconds", tags: ["On load", "Once"], at: "top", groups: { pop: "Popup" }, nodes: [
        R(0, 0, 1200, 800, "rgba(22,23,27,.55)", { g: "pop", name: "Popup backdrop", a: { start: "hidden", fill: "screen", "show-after": 5, once: 1, click: "hide" }, tgt: "@pop", ...pinZ(60) }),
        PH(R(360, 160, 480, 440, "#ffffff", { g: "pop", border_radius: "22px", a: FIX({ start: "hidden", "show-after": 5, once: 1 }), ...pinZ(61) }), { left: 16, top: 96, width: 343, height: 440, border_radius: 20 }),
        PH(H("Letters from the studio", 400, 200, 360, 34, { g: "pop", letter_spacing: "-0.6px", a: FIX({ start: "hidden", "show-after": 5, once: 1 }), ...pinZ(62) }), { left: 40, top: 128, width: 260, font_size: 28 }),
        PH(T("One email a month. New work, notes and the odd invitation.", 400, 284, 360, 16, { g: "pop", text_color: GREY, a: FIX({ start: "hidden", "show-after": 5, once: 1 }), ...pinZ(62) }), { left: 40, top: 206, width: 280, font_size: 15 }),
        PH(FORM(400, 350, 400, 0, "pill", {}, { g: "pop", a: { "form-title": "hide", "form-labels": "hide", pin: "fixed-top", start: "hidden", "show-after": 5, once: 1 }, ...pinZ(62) }), { left: 40, top: 272, width: 295, font_size: 15 }),
        PH(B("✕", 784, 176, 40, 40, { g: "pop", background_color: "rgba(22,23,27,.06)", text_color: INK, font_size: "16px", a: FIX({ start: "hidden", "show-after": 5, once: 1, click: "hide" }), tgt: "@pop", ...pinZ(63) }), { left: 315, top: 108, width: 32, height: 32, font_size: 14, border_radius: 16 })] },
    { name: "Split popup on click", tags: ["Click"], at: "top", groups: { pop: "Popup" }, nodes: [
        B("Open the offer", 40, 40, 200, 56, { a: { click: "show" }, tgt: "@pop", hover: { background_color: BLUE } }),
        R(0, 0, 1200, 800, "rgba(22,23,27,.6)", { g: "pop", name: "Popup backdrop", a: { start: "hidden", fill: "screen", click: "hide" }, tgt: "@pop", ...pinZ(60) }),
        PH(IMG(220, 160, 380, 480, { g: "pop", a: FIX({ start: "hidden" }), ...pinZ(61) }), { left: 16, top: 80, width: 343, height: 180 }),
        PH(R(600, 160, 380, 480, PAPER, { g: "pop", a: FIX({ start: "hidden" }), ...pinZ(61) }), { left: 16, top: 260, width: 343, height: 340 }),
        PH(H("20% off your first order", 636, 220, 310, 40, { g: "pop", font_family: SERIF, font_weight: "400", a: FIX({ start: "hidden" }), ...pinZ(62) }), { left: 40, top: 288, width: 295, font_size: 30 }),
        PH(T("Use the code below at checkout. Valid until the end of the month.", 636, 340, 300, 16, { g: "pop", text_color: GREY, a: FIX({ start: "hidden" }), ...pinZ(62) }), { left: 40, top: 388, width: 290, font_size: 15 }),
        PH(B("NORD20", 636, 430, 200, 52, { g: "pop", border_radius: "0px", background_color: CORAL, a: FIX({ start: "hidden" }), ...pinZ(62) }), { left: 40, top: 460, width: 180, height: 48, font_size: 16 }),
        PH(B("No thanks", 636, 570, 120, 32, { g: "pop", background_color: "transparent", text_color: GREY, font_size: "14px", text_decoration: "underline", a: FIX({ start: "hidden", click: "hide" }), tgt: "@pop", ...pinZ(62) }), { left: 40, top: 540, width: 120, height: 32, font_size: 14 })] },
    { name: "Cookie bar", tags: ["On load", "Once", "Fixed"], at: "bottom", groups: { bar: "Cookie bar" }, nodes: [
        PH(R(24, 0, 1152, 72, INK, { g: "bar", border_radius: "14px", a: { pin: "fixed-bottom", "pin-offset": 24, start: "hidden", "show-after": 1, once: 1 }, ...pinZ(50) }), { left: 12, bottom: 12, width: 351, height: 132, border_radius: 14 }),
        PH(T("We use a few cookies to see what people read. Nothing else.", 56, 24, 700, 15, { g: "bar", text_color: "#ffffff", a: { pin: "fixed-bottom", "pin-offset": 48, start: "hidden", "show-after": 1, once: 1 }, ...pinZ(51) }), { left: 28, bottom: 82, width: 319, font_size: 14 }),
        PH(B("OK", 1060, 14, 92, 44, { g: "bar", background_color: LIME, text_color: INK, a: { pin: "fixed-bottom", "pin-offset": 38, start: "hidden", "show-after": 1, once: 1, click: "hide" }, tgt: "@bar", ...pinZ(52) }), { left: 28, bottom: 28, width: 319, height: 44, font_size: 15, border_radius: 22 })] },
    { name: "Announcement strip", tags: ["Click"], at: "top", groups: { strip: "Announcement" }, nodes: [
        R(0, 0, 1200, 44, BLUE, { g: "strip" }),
        T("New: the spring collection is here. <u>Take a look</u>", 150, 11, 900, 15, { g: "strip", text_color: "#ffffff", text_align: "center" }),
        B("✕", 1150, 6, 32, 32, { g: "strip", background_color: "transparent", font_size: "14px", a: { click: "hide" }, tgt: "@strip" })] }
] },
{ cat: "Heroes", group: "Sections", icon: "hero", items: [
    { name: "Giant type", nodes: [
        H("We make quiet things loud.", 40, 0, 1120, 150, { font_family: HEAVY, font_weight: "400", letter_spacing: "-5px", line_height: "0.95", a: anim("up", 0, { trigger: "load", dur: 1100 }) }),
        T("A design studio for brands with something to say.", 44, 470, 420, 20, { text_color: GREY, a: anim("fade", 400, { trigger: "load" }) }),
        B("See the work", 44, 550, 200, 56, { a: anim("fade", 600, { trigger: "load" }), hover: { background_color: BLUE } })] },
    { name: "Split with picture", nodes: [
        T("Since 2014", 40, 120, 300, 14, { font_family: MONO, text_color: GREY }),
        H("Furniture for small rooms", 40, 150, 520, 76, { font_family: SERIF, font_weight: "400", letter_spacing: "-2px" }),
        T("Made by hand in Rotterdam, delivered across Europe.", 40, 340, 420, 19, { text_color: GREY }),
        B("Shop now", 40, 420, 180, 56, { hover: { background_color: GREEN } }),
        IMG(620, 0, 580, 640, { a: anim("zoom-out", 0, { trigger: "load", dur: 1600 }) })] },
    { name: "Centred", nodes: [
        T("Studio Nord", 300, 0, 600, 15, { text_align: "center", text_color: GREY }),
        H("Pages that people remember", 150, 40, 900, 96, { text_align: "center", letter_spacing: "-3px", line_height: "1" }),
        T("Start from a blank canvas or a preset, and make it yours.", 300, 260, 600, 20, { text_align: "center", text_color: GREY }),
        B("Get started", 410, 340, 180, 56, { hover: { background_color: BLUE } }),
        B("Watch the film", 606, 340, 184, 56, { background_color: "transparent", text_color: INK, border_width: "1.5px", border_style: "solid", border_color: "rgba(22,23,27,.25)", hover: { border_color: INK } })] },
    { name: "Dark poster", nodes: [
        R(0, 0, 1200, 720, INK, { background_gradient: "linear-gradient(160deg, #16171b 40%, #3d5afe)" }),
        H("NIGHT SHIFT", 40, 200, 1120, 220, { font_family: TALL, font_weight: "400", letter_spacing: "2px", line_height: "0.9", text_color: "#ffffff", a: anim("blur", 0, { trigger: "load", dur: 1400 }) }),
        T("An exhibition in four rooms. 12 April – 30 June.", 44, 440, 520, 20, { text_color: "rgba(255,255,255,.75)" }),
        B("Book tickets", 44, 520, 200, 56, { background_color: LIME, text_color: INK, hover: { background_color: "#ffffff" } })] },
    { name: "Editorial cover", nodes: [
        T("ISSUE 07 — SPRING", 40, 0, 400, 13, { font_family: MONO, letter_spacing: "1px" }),
        LINE(40, 36, 1120, INK),
        H("The art of doing less", 40, 80, 1120, 170, { font_family: DISPLAY, font_weight: "400", letter_spacing: "-5px", line_height: "0.9" }),
        IMG(640, 300, 520, 360), T("Twelve essays on slowing down, and the people who already have.", 40, 310, 440, 22, { font_family: SERIF })] }
] },
{ cat: "Content", group: "Sections", icon: "content", items: [
    { name: "Three features", nodes: [
        H("Why people choose us", 40, 0, 600, 48, { letter_spacing: "-1.2px" }),
        ...[["Considered", CORAL], ["Quick", LILAC], ["Personal", LIME]].flatMap(([t, c], i) => [C(40 + i * 380, 110, 48, c), H(t, 40 + i * 380, 186, 320, 26, { letter_spacing: "-0.4px" }), T("Two lines that explain this point in plain words, no jargon.", 40 + i * 380, 228, 320, 16, { text_color: GREY })])] },
    { name: "Numbered steps", nodes: [
        ...["Tell us what you need", "We sketch it out", "You get the finished page"].flatMap((t, i) => [H("0" + (i + 1), 40 + i * 380, 0, 100, 18, { font_family: MONO, font_weight: "400", letter_spacing: "0px", text_color: GREY }), LINE(40 + i * 380, 36, 340, INK), H(t, 40 + i * 380, 60, 320, 30, { letter_spacing: "-0.6px", line_height: "1.15" })])] },
    { name: "Testimonial", nodes: [
        T("“It felt less like hiring a studio and more like gaining a team that cared about the details as much as we did.”", 140, 0, 920, 40, { font_family: SERIF, text_align: "center", line_height: "1.25" }),
        C(568, 250, 64, LILAC), T("<p><strong>Jonas Berg</strong><br>Head of brand, Fjell</p>", 450, 330, 300, 15, { text_align: "center" })] },
    { name: "Logo row", nodes: [T("Trusted by teams at", 40, 0, 1120, 14, { text_align: "center", text_color: GREY }),
        ...["Fjell", "Oakhouse", "Nimbus", "Kettle", "Arcade"].map((t, i) => H(t, 40 + i * 230, 50, 200, 28, { text_align: "center", text_color: "#9a9da5", letter_spacing: "-0.4px", font_family: i % 2 ? SERIF : GROT }))] },
    { name: "Picture grid", nodes: [IMG(40, 0, 560, 380), IMG(620, 0, 260, 380), IMG(900, 0, 260, 180), IMG(900, 200, 260, 180), IMG(40, 400, 360, 260), IMG(420, 400, 740, 260)] },
    { name: "Two columns", nodes: [
        H("About the studio", 40, 0, 460, 48, { letter_spacing: "-1.2px" }),
        T("Write the first column here. Say who you are and what you care about, in two or three sentences.", 620, 6, 540, 18),
        T("The second paragraph can go into how you work: who you work with, how long things take, and what people get at the end.", 620, 106, 540, 18, { text_color: GREY })] },
    { name: "FAQ", tags: ["Click"], groups: { a1: "Answer 1", a2: "Answer 2" }, nodes: [
        H("Questions", 40, 0, 400, 48, { letter_spacing: "-1.2px" }),
        LINE(40, 90, 1120),
        LINK("How long does a project take?   +", 40, 110, 1120, { justify_content: "space-between", font_size: "22px", a: { click: "toggle" }, tgt: "@a1" }),
        T("Most pages take two to four weeks, from the first call to going live.", 40, 160, 800, 17, { g: "a1", text_color: GREY, a: { start: "hidden" } }),
        LINE(40, 220, 1120),
        LINK("Can I edit the page myself?   +", 40, 240, 1120, { justify_content: "space-between", font_size: "22px", a: { click: "toggle" }, tgt: "@a2" }),
        T("Yes. Everything is built in Canvas Studio, so you can change any word or picture.", 40, 290, 800, 17, { g: "a2", text_color: GREY, a: { start: "hidden" } }),
        LINE(40, 350, 1120)] }
] },
{ cat: "Footers", group: "Sections", icon: "footer", items: [
    { name: "Simple", at: "bottom", nodes: [LINE(40, 0, 1120), LOGO(40, 36), LINK("Instagram", 760, 28, 120, { font_size: "15px" }), LINK("LinkedIn", 880, 28, 120, { font_size: "15px" }), T("© 2026 Studio Nord", 1000, 37, 160, 14, { text_align: "right", text_color: GREY })] },
    { name: "Columns", at: "bottom", nodes: [
        R(0, 0, 1200, 320, PAPER), LOGO(40, 48),
        T("Making pages people remember since 2014.", 40, 90, 300, 15, { text_color: GREY }),
        ...[["Studio", "<p>About<br>Work<br>Journal</p>"], ["Contact", "<p>hello@nord.studio<br>+31 20 123 4567</p>"], ["Follow", "<p>Instagram<br>LinkedIn<br>Are.na</p>"]].flatMap(([h, b], i) => [T(h, 560 + i * 210, 50, 180, 13, { font_family: MONO, text_color: GREY }), T(b, 560 + i * 210, 80, 190, 15, { line_height: "1.9" })]),
        LINE(40, 250, 1120), T("© 2026 Studio Nord. All rights reserved.", 40, 270, 500, 13, { text_color: GREY })] },
    { name: "Big sign-off", at: "bottom", nodes: [
        R(0, 0, 1200, 460, INK),
        T("Have a project in mind?", 40, 60, 600, 18, { text_color: "rgba(255,255,255,.6)" }),
        B("hello@nord.studio", 40, 100, 1120, 160, { justify_content: "flex-start", background_color: "transparent", border_radius: "0px", font_family: HEAVY, font_size: "96px", font_weight: "400", letter_spacing: "-3px", text_color: "#ffffff", hover: { text_color: LIME } }),
        LINE(40, 360, 1120, "rgba(255,255,255,.2)"),
        T("© 2026 Studio Nord", 40, 392, 300, 14, { text_color: "rgba(255,255,255,.6)" }), T("Instagram · LinkedIn", 860, 392, 300, 14, { text_align: "right", text_color: "rgba(255,255,255,.6)" })] },
    { name: "Newsletter footer", tags: ["Form"], at: "bottom", nodes: [
        R(0, 0, 1200, 340, GREEN),
        H("Stay in the loop", 40, 60, 520, 56, { text_color: "#ffffff", letter_spacing: "-1.5px" }),
        T("New work and notes, once a month.", 40, 136, 420, 17, { text_color: "rgba(255,255,255,.75)" }),
        FORM(620, 70, 540, 0, "inline", { accent: LIME, "on-accent": INK, field: "rgba(255,255,255,.12)", "field-ink": "#ffffff", line: "rgba(255,255,255,.25)" }, { a: { "form-labels": "hide", "form-title": "hide" } }),
        T("© 2026 Studio Nord", 40, 280, 300, 13, { text_color: "rgba(255,255,255,.6)" })] }
] }
];
}
})();
"###;
