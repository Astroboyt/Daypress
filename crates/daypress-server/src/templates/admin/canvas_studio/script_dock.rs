//! Canvas Studio docks and popovers: which popover is open, where anchored ones sit, the
//! account menu, view options (grid, guides, snap, sizes), zoom and the preview link.

pub const JS_DOCK: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, $ = CS.$, $$ = CS.$$;
const POPS = {
    menu: ["#cs-menu", "#cs-menu-btn"], pages: ["#cs-pages", "#cs-pages-btn"], devices: ["#cs-devices-pop", "#cs-devices-btn"],
    layers: ["#cs-layers", "#cs-layers-btn"], widgets: ["#cs-widgets", "#cs-add-btn"],
    select: ["#cs-selpop", "#cs-select-btn"], guides: ["#cs-guides-pop", "#cs-grid-btn"], project: ["#cs-project", "#cs-project-btn"],
    help: ["#cs-helppop", "#cs-help-btn"]
};
/** Popovers that stay open while you work on the page. */
const STICKY = ["layers", "project"];

CS.openPopName = () => Object.keys(POPS).find(k => !$(POPS[k][0]).hidden) || null;
CS.openPop = (name) => {
    Object.entries(POPS).forEach(([k, [pop, btn]]) => {
        $(pop).hidden = k !== name;
        $(btn).setAttribute(k === "menu" ? "aria-expanded" : "aria-pressed", String(k === name));
    });
    $("#cs-widgets").classList.remove("is-dragging");
    $("#cs-layers-menu").hidden = true;
    const render = { layers: CS.renderLayers, menu: CS.renderMenu, pages: CS.renderPages, guides: CS.renderGuidesCard, project: CS.renderProject, devices: CS.renderDevices, widgets: CS.renderPresets }[name];
    if (render) render();
    if (name) CS.placePop(name);
};
/** Every popover opens beside the toolbar, level with its button. */
CS.placePop = (name) => CS.placeBeside($(POPS[name][0]), $(POPS[name][1]));
CS.togglePop = name => CS.openPop(CS.openPopName() === name ? null : name);

CS.renderMenu = () => {
    $("#cs-menu-who").textContent = (S.boot.author ? "Signed in as " + S.boot.author + ". " : "") + "Editing “" + S.title + "”.";
};
const OPT_NAMES = { grid: "Grid", guides: "Guides", snap: "Snapping", sizes: "Size labels", tips: "Contextual tips" };
/** Flips one of the view options and remembers it in this browser. */
CS.toggleOpt = (k) => {
    S[k] = !S[k];
    try { localStorage.setItem("cs-" + k, S[k] ? "on" : "off"); } catch (e) {}
    CS.layoutFrame(); CS.renderSel(); CS.renderTop();
    if (CS.openPopName() !== "guides") CS.toast(OPT_NAMES[k] + (S[k] ? " on" : " off"));
};
/** Adds a widget in the middle of the part of the page that is on screen. */
CS.addAtCenter = (tool) => {
    const p = CS.viewCenter();
    CS.addWidget(tool, p.x, p.y);
};
CS.viewCenter = () => {
    const r = $("#cs-board").getBoundingClientRect(), sr = $("#cs-stage").getBoundingClientRect();
    const vx = (Math.max(r.left, sr.left) + Math.min(r.right, sr.right)) / 2;
    const vy = (Math.max(r.top, sr.top) + Math.min(r.bottom, sr.bottom - 80)) / 2;
    return { x: (vx - r.left) / S.zoom, y: (vy - r.top) / S.zoom };
};

CS.initDock = () => {
    const b = S.boot;
    $("#cs-initials").textContent = b.initials || "D";
    const prev = $("#cs-preview");
    CS.setLink(b.link, b.slug);
    prev.addEventListener("click", e => { if (S.dirty || S.saving) { e.preventDefault(); Promise.resolve(S.dirty ? CS.save(true) : S.saving).then(() => window.open(prev.href, "_blank", "noopener")); } });
    Object.keys(POPS).forEach(k => $(POPS[k][1]).addEventListener("click", () => CS.togglePop(k)));
    // Clicking elsewhere closes a popover, except the ones you keep open while working.
    document.addEventListener("pointerdown", e => {
        const open = CS.openPopName();
        if (!open || STICKY.includes(open)) return;
        const [pop, btn] = POPS[open];
        if (!e.target.closest(pop) && !e.target.closest(btn)) CS.openPop(null);
    }, true);
    $("#cs-menu-keys").addEventListener("click", () => { CS.openPop(null); $("#cs-help").hidden = false; });
    $("#cs-sel-blocks").addEventListener("click", () => CS.toggleBlocks());
    $("#cs-blocks-pill").addEventListener("click", () => CS.toggleBlocks(false));
    $("#cs-sel-lock").addEventListener("click", () => CS.toggleLock());
    $("#cs-sel-comment").addEventListener("click", () => CS.toggleComments());
    $$(".cs-tgl").forEach(t => t.addEventListener("click", () => CS.toggleOpt(t.dataset.tgl)));
    $("#cs-zoom-val").addEventListener("click", () => CS.setZoom(CS.fitZoom(), true));
    $("#cs-unstack").addEventListener("click", () => { CS.autoMobile(); CS.toast("Mobile now has its own layout. Arrange it by hand."); });
    $("#cs-help").addEventListener("click", e => { if (e.target.id === "cs-help" || e.target.closest("[data-close]")) $("#cs-help").hidden = true; });
    $("#cs-stage").addEventListener("wheel", e => {
        if (!(e.ctrlKey || e.metaKey)) return;
        e.preventDefault();
        CS.setZoom(S.zoom * Math.exp(-e.deltaY * 0.01));
    }, { passive: false });
    window.addEventListener("resize", () => { CS.layoutFrame(); CS.renderSel(); });
    window.addEventListener("beforeunload", e => { if (S.dirty || S.saving) { e.preventDefault(); e.returnValue = ""; } });
};
})();
"###;
