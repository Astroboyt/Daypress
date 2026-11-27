//! Canvas Studio comments: notes pinned to a spot on the page, for whoever edits it next. They
//! live in the canvas data (`data.comments`), save with the page, and never render publicly.

pub const JS_NOTES: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, $ = CS.$, esc = CS.esc;
let openId = null, draft = null;
const list = () => (S.canvas.data.comments = S.canvas.data.comments || []);
/** Comments are stored in desktop px and scaled onto the current device. */
const k = () => CS.W() / CS.W("desktop");
const when = t => { try { return new Date(t).toLocaleString(undefined, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }); } catch (e) { return ""; } };

CS.toggleComments = (on) => {
    S.commenting = on === undefined ? !S.commenting : on;
    if (S.commenting && S.blocks) CS.toggleBlocks(false);
    document.body.classList.toggle("cs-commenting", S.commenting);
    $("#cs-sel-comment").setAttribute("aria-pressed", String(S.commenting));
    if (!S.commenting) { openId = null; draft = null; }
    if (CS.openPopName() === "select") CS.openPop(null);
    if (S.commenting) { S.sel = []; CS.render(); CS.hint("Click anywhere on the page to leave a comment. Esc to stop."); }
    CS.renderNotes();
};

CS.renderNotes = () => {
    const host = $("#cs-notes"); if (!host) return;
    const z = S.zoom * k(), items = list().filter(c => S.commenting || !c.resolved);
    let html = "";
    items.forEach(c => {
        const n = list().indexOf(c) + 1;
        html += `<button class="cs-pin${c.resolved ? " is-resolved" : ""}${openId === c.id ? " is-open" : ""}" data-pin="${c.id}" style="left:${c.x * z}px;top:${c.y * z}px" aria-label="Comment ${n}">${n}</button>`;
    });
    const card = (c, isDraft) => `<div class="cs-note-card" style="left:${c.x * z}px;top:${c.y * z}px">`
        + (isDraft
            ? `<textarea id="cs-note-text" rows="3" placeholder="Leave a note for whoever edits this next"></textarea><div class="cs-note-acts"><button data-note="cancel">Cancel</button><button class="primary" data-note="post">Comment</button></div>`
            : `<div class="cs-note-meta"><b>${esc(c.author || "Someone")}</b> · ${esc(when(c.at))}</div><p>${esc(c.text)}</p><div class="cs-note-acts"><button data-note="delete">Delete</button><button class="primary" data-note="resolve">${c.resolved ? "Reopen" : "Resolve"}</button></div>`)
        + `</div>`;
    if (draft) html += `<span class="cs-pin is-open" style="left:${draft.x * z}px;top:${draft.y * z}px">+</span>` + card(draft, true);
    else { const c = list().find(x => x.id === openId); if (c) html += card(c, false); }
    host.innerHTML = html;
    if (draft) { const t = $("#cs-note-text"); if (t && document.activeElement !== t) t.focus(); }
};

function boardPoint(e) {
    const r = $("#cs-board").getBoundingClientRect();
    return { x: (e.clientX - r.left) / S.zoom / k(), y: (e.clientY - r.top) / S.zoom / k() };
}
function init() {
    // Runs before the editor's own pointer handling, so comment clicks never select or move.
    window.addEventListener("pointerdown", e => {
        if (e.target.closest("#cs-notes")) { e.stopPropagation(); return; }
        if (!S.commenting || e.button !== 0 || !e.target.closest("#cs-frame")) return;
        e.stopPropagation(); e.preventDefault();
        const p = boardPoint(e);
        draft = { x: Math.max(0, p.x), y: Math.max(0, p.y) }; openId = null;
        CS.renderNotes();
    }, true);
    $("#cs-notes").addEventListener("click", e => {
        const pin = e.target.closest("[data-pin]");
        if (pin) { draft = null; openId = openId === pin.dataset.pin ? null : pin.dataset.pin; return CS.renderNotes(); }
        const b = e.target.closest("[data-note]"); if (!b) return;
        const a = b.dataset.note;
        if (a === "cancel") { draft = null; return CS.renderNotes(); }
        if (a === "post") {
            const text = ($("#cs-note-text").value || "").trim();
            if (!text) return;
            const c = { id: "c_" + CS.uid().slice(3), x: Math.round(draft.x), y: Math.round(draft.y), text, author: S.boot.author || "", at: new Date().toISOString(), resolved: false };
            draft = null; openId = c.id;
            CS.change(() => list().push(c));
            return CS.renderNotes();
        }
        const c = list().find(x => x.id === openId); if (!c) return;
        if (a === "resolve") CS.change(() => { c.resolved = !c.resolved; });
        if (a === "delete") { openId = null; CS.change(() => { S.canvas.data.comments = list().filter(x => x !== c); }); }
        CS.renderNotes();
    });
    $("#cs-notes").addEventListener("keydown", e => {
        e.stopPropagation();
        if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) { const b = $("#cs-notes [data-note=post]"); if (b) b.click(); }
        if (e.key === "Escape") { draft = null; openId = null; CS.renderNotes(); }
    });
    const baseLayout = CS.layoutFrame;
    CS.layoutFrame = () => { baseLayout(); CS.renderNotes(); };
}
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init); else init();
})();
"###;
