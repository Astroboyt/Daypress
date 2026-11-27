//! Canvas Studio Help: the Help popover (tour, shortcuts, docs, presets, updates, support), a
//! short product tour over the docks, and the Contextual tips switch that `CS.hint` obeys.

pub const JS_HELP: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, $ = CS.$;
S.tips = (() => { try { return localStorage.getItem("cs-tips") !== "off"; } catch (e) { return true; } })();
/** A tip about how something works; hidden when Contextual tips are off. */
CS.hint = (msg) => { if (S.tips) CS.toast(msg); };

const STEPS = [
    ["#cs-add-btn", "Widgets. Drop text, pictures, shapes, buttons and video, or a ready-made preset."],
    ["#cs-layers-btn", "Layers. Everything on the page, top layer first. Group with ⌘G, rename with a double-click."],
    ["#cs-devices-btn", "Devices. Desktop, tablet and mobile each keep their own arrangement."],
    ["#cs-pages-btn", "Pages. All your canvas pages, with new, duplicate and delete."],
    ["#cs-select-btn", "Blocks, locking and comments for the page."],
    ["#cs-grid-btn", "Guides and grid. Columns and rows to snap to, and how the page scales on wide screens."],
    ["#cs-project-btn", "Project settings. Name, description, address, password and publishing."],
    ["#cs-preview", "Preview the page as visitors see it."]
];
let step = -1;
function showStep() {
    const [sel, text] = STEPS[step], r = $(sel).getBoundingClientRect(), ring = $("#cs-tour-ring"), card = $("#cs-tour-card");
    Object.assign(ring.style, { left: r.left - 6 + "px", top: r.top - 6 + "px", width: r.width + 12 + "px", height: r.height + 12 + "px" });
    $("#cs-tour-text").textContent = text;
    $("#cs-tour-step").textContent = `${step + 1} of ${STEPS.length}`;
    $("#cs-tour-next").textContent = step === STEPS.length - 1 ? "Done" : "Next";
    const left = r.left + r.width / 2 < window.innerWidth / 2 ? r.right + 18 : r.left - 318;
    const top = Math.max(16, Math.min(window.innerHeight - 160, r.top + r.height / 2 - 50));
    Object.assign(card.style, { left: Math.max(16, Math.min(window.innerWidth - 316, left)) + "px", top: top + "px", bottom: "auto" });
}
CS.startTour = () => { CS.openPop(null); step = 0; $("#cs-tour").hidden = false; showStep(); };
const endTour = () => { step = -1; $("#cs-tour").hidden = true; };

function init() {
    const sw = $("#cs-tips-switch");
    sw.setAttribute("aria-checked", String(S.tips));
    sw.addEventListener("click", () => {
        S.tips = !S.tips; sw.setAttribute("aria-checked", String(S.tips));
        try { localStorage.setItem("cs-tips", S.tips ? "on" : "off"); } catch (e) {}
    });
    $("#cs-helppop").addEventListener("click", e => {
        const b = e.target.closest("[data-help]"); if (!b) return;
        const a = b.dataset.help;
        if (a === "tour") CS.startTour();
        else if (a === "keys") { CS.openPop(null); $("#cs-help").hidden = false; }
        else if (a === "templates") { CS.openPop("widgets"); const t = $("#cs-presets"); if (t) t.scrollIntoView({ block: "start" }); }
    });
    $("#cs-tour-next").addEventListener("click", () => { if (++step >= STEPS.length) endTour(); else showStep(); });
    $("#cs-tour-skip").addEventListener("click", endTour);
    document.addEventListener("keydown", e => { if (step >= 0 && e.key === "Escape") { e.stopImmediatePropagation(); endTour(); } }, true);
    window.addEventListener("resize", () => { if (step >= 0) showStep(); });
}
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init); else init();
})();
"###;
