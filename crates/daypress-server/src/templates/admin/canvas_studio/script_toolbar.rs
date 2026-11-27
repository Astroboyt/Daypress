//! Canvas Studio floating toolbar: one vertical bar holding every tool. Drag it by its handle
//! (or any empty part); on release it settles against the nearer side of the window, keeps its
//! height, and is remembered in this browser. Popovers open beside it, on the side with room.

pub const JS_TOOLBAR: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, $ = CS.$;
const EDGE = 16, KEY = "cs-toolbar";
let pos = { side: "left", top: null };
try { const saved = JSON.parse(localStorage.getItem(KEY) || "null"); if (saved && (saved.side === "left" || saved.side === "right")) pos = saved; } catch (e) {}

const tb = () => $("#cs-toolbar");
const onLeft = () => pos.side === "left";

/** Puts the toolbar on its side at its height, inside the window. */
function apply() {
    const el = tb(), h = el.offsetHeight, w = el.offsetWidth;
    const top = pos.top === null ? (window.innerHeight - h) / 2 : pos.top;
    el.style.top = Math.max(EDGE, Math.min(window.innerHeight - EDGE - h, top)) + "px";
    el.style.left = (onLeft() ? EDGE : window.innerWidth - EDGE - w) + "px";
    document.body.classList.toggle("cs-tb-left", onLeft());
    document.body.classList.toggle("cs-tb-right", !onLeft());
    CS.relayoutFloating();
}
function save() { try { localStorage.setItem(KEY, JSON.stringify(pos)); } catch (e) {} }

/** Places `el` next to the toolbar, level with `anchor`, kept inside the window. */
CS.placeBeside = (el, anchor) => {
    const t = tb().getBoundingClientRect(), a = (anchor || tb()).getBoundingClientRect();
    const w = el.offsetWidth, h = el.offsetHeight, gap = 12;
    const left = onLeft() ? t.right + gap : t.left - gap - w;
    const top = a.top + a.height / 2 - h / 2;
    Object.assign(el.style, {
        left: Math.max(EDGE, Math.min(window.innerWidth - EDGE - w, left)) + "px",
        top: Math.max(EDGE, Math.min(window.innerHeight - EDGE - h, top)) + "px",
        right: "auto", bottom: "auto"
    });
};
/** Re-places whatever floats next to the toolbar (open popover, Blocks pill). */
CS.relayoutFloating = () => {
    const open = CS.openPopName && CS.openPopName();
    if (open) CS.placePop(open);
    const pill = $("#cs-blocks-pill");
    if (pill && !pill.hidden) CS.placeBeside(pill, $("#cs-select-btn"));
};

function init() {
    const el = tb();
    let drag = null;
    el.addEventListener("pointerdown", e => {
        // Drag by the handle, or by any part of the bar that isn't a button.
        if (e.button !== 0 || (e.target.closest("button, a") && !e.target.closest("#cs-tb-grip"))) return;
        const r = el.getBoundingClientRect();
        drag = { dx: e.clientX - r.left, dy: e.clientY - r.top, moved: false, id: e.pointerId };
        e.preventDefault();
    });
    document.addEventListener("pointermove", e => {
        if (!drag) return;
        const x = e.clientX - drag.dx, y = e.clientY - drag.dy;
        if (!drag.moved && Math.hypot(x - el.offsetLeft, y - el.offsetTop) < 3) return;
        if (!drag.moved) {
            // Capture only once it is a real drag, so clicks and double-clicks on the handle still land.
            drag.moved = true; el.setPointerCapture(drag.id); el.classList.add("is-moving");
            if (CS.openPopName()) CS.openPop(null);
        }
        el.style.left = Math.max(0, Math.min(window.innerWidth - el.offsetWidth, x)) + "px";
        el.style.top = Math.max(0, Math.min(window.innerHeight - el.offsetHeight, y)) + "px";
    });
    const end = () => {
        if (!drag) return;
        const moved = drag.moved; drag = null;
        el.classList.remove("is-moving");
        if (!moved) return;
        const r = el.getBoundingClientRect();
        pos = { side: r.left + r.width / 2 < window.innerWidth / 2 ? "left" : "right", top: r.top };
        save(); apply();
    };
    document.addEventListener("pointerup", end);
    document.addEventListener("pointercancel", end);
    $("#cs-tb-grip").addEventListener("dblclick", () => { pos = { side: "left", top: null }; save(); apply(); });
    $("#cs-tb-grip").addEventListener("keydown", e => {
        // Keyboard: arrows move the bar to the other side or up and down.
        const step = e.shiftKey ? 80 : 20, t = el.offsetTop;
        if (e.key === "ArrowLeft" || e.key === "ArrowRight") pos.side = e.key === "ArrowLeft" ? "left" : "right";
        else if (e.key === "ArrowUp") pos.top = t - step;
        else if (e.key === "ArrowDown") pos.top = t + step;
        else return;
        e.preventDefault(); e.stopPropagation(); save(); apply();
    });
    window.addEventListener("resize", apply);
    apply();
}
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init); else init();
})();
"###;
