//! Canvas Studio Blocks mode (B): the page splits into horizontal blocks, one per row of
//! elements that overlap vertically (elements taller than 60% of the page count as background), with the empty space between them. Drag the line under a
//! space to grow or shrink it (everything below follows), drag a block to move it between its
//! neighbours, or duplicate and delete a whole block with its space.

pub const JS_BLOCKS: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, $ = CS.$;
let picked = null, sess = null;

/** Rows of elements on the current device, top to bottom, with the gaps around them. */
function compute() {
    // Very tall elements (page backgrounds) would join every row into one, so they stay out.
    const tall = H() * 0.6;
    const items = S.canvas.children.map(n => ({ n, b: CS.box(n.id) })).filter(x => x.b && x.b.h > 0 && x.b.h <= tall).sort((a, b) => a.b.y - b.b.y);
    const blocks = [];
    items.forEach(({ n, b }) => {
        const last = blocks[blocks.length - 1];
        if (last && b.y <= last.bottom) { last.bottom = Math.max(last.bottom, b.y + b.h); last.ids.push(n.id); }
        else blocks.push({ top: b.y, bottom: b.y + b.h, ids: [n.id] });
    });
    return blocks;
}
const H = () => $("#cs-board").offsetHeight;

CS.renderBlocks = () => {
    // Turning on auto-stacking for mobile (from page settings) ends Blocks there.
    if (S.blocks && CS.stacked()) { CS.toggleBlocks(false); return; }
    const host = $("#cs-blocks"), acts = $("#cs-blk-acts");
    host.hidden = !S.blocks; acts.hidden = true;
    if (!S.blocks) { host.innerHTML = ""; return; }
    const z = S.zoom, blocks = compute(), h = H();
    let html = "", prev = 0;
    const gap = (from, to, i) => {
        const size = Math.round(to - from);
        return `<div class="cs-gap" style="top:${from * z}px;height:${Math.max(0, to - from) * z}px">${size >= 8 ? `<span>${size}</span>` : ""}<i class="cs-gap-grip" data-gap="${i}" title="Drag to change this space"></i></div>`;
    };
    blocks.forEach((b, i) => {
        html += gap(prev, b.top, i);
        html += `<div class="cs-blk${picked === i ? " is-sel" : ""}" data-blk="${i}" style="top:${b.top * z}px;height:${(b.bottom - b.top) * z}px"></div>`;
        prev = b.bottom;
    });
    html += gap(prev, h, blocks.length);
    host.innerHTML = html;
    if (picked !== null && blocks[picked]) {
        const r = host.querySelector(`[data-blk="${picked}"]`).getBoundingClientRect();
        acts.hidden = false;
        acts.style.top = Math.max(16, Math.min(window.innerHeight - 220, r.top + r.height / 2 - 52)) + "px"; // clear of the bottom dock
    }
};
CS.toggleBlocks = (on) => {
    on = on === undefined ? !S.blocks : on;
    if (on && CS.stacked()) return CS.toast("Mobile stacks automatically, so there are no blocks to arrange. Choose “Arrange by hand” first.");
    if (on && S.commenting) CS.toggleComments(false);
    S.blocks = on; picked = null;
    document.body.classList.toggle("cs-blocking", on);
    $("#cs-blocks-pill").hidden = !on;
    if (on) CS.placeBeside($("#cs-blocks-pill"), $("#cs-select-btn"));
    $("#cs-sel-blocks").setAttribute("aria-pressed", String(on));
    if (CS.openPopName() === "select") CS.openPop(null);
    if (on) { S.sel = []; CS.render(); CS.hint("Drag the line under a space to resize it. Everything below moves with it."); }
    CS.renderBlocks();
};

/** Moves `ids` down by `d` px on this device, from the positions recorded in `start`. */
function shift(start, d) {
    start.forEach(({ id, y }) => CS.setPx(CS.byId(id), "top", Math.round(y + d)));
}
const tops = ids => ids.map(id => ({ id, y: CS.box(id).y }));

function startDrag(e) {
    const blocks = compute(), z = S.zoom;
    const grip = e.target.closest("[data-gap]"), blk = e.target.closest("[data-blk]");
    if (grip) {
        const i = Number(grip.dataset.gap), from = i ? blocks[i - 1].bottom : 0, to = i < blocks.length ? blocks[i].top : H();
        const below = blocks.slice(i).flatMap(b => b.ids);
        sess = { kind: "gap", sy: e.clientY, z, min: -(to - from), start: tops(below), h0: H(), started: false };
    } else if (blk) {
        const i = Number(blk.dataset.blk), b = blocks[i];
        picked = i;
        const above = i ? b.top - blocks[i - 1].bottom : b.top, below = (i + 1 < blocks.length ? blocks[i + 1].top : H()) - b.bottom;
        sess = { kind: "block", sy: e.clientY, z, min: -above, max: below, start: tops(b.ids), started: false };
        CS.renderBlocks();
    } else { picked = null; CS.renderBlocks(); }
}
function onMove(e) {
    if (!sess) return;
    let d = (e.clientY - sess.sy) / sess.z;
    if (!sess.started) { if (Math.abs(d) * sess.z < 3) return; sess.started = true; CS.checkpoint(); document.body.classList.add("cs-ns"); }
    d = Math.max(sess.min, sess.max === undefined ? d : Math.min(sess.max, d));
    shift(sess.start, d);
    if (sess.kind === "gap") CS.setPx(S.canvas, "height", Math.max(120, Math.round(sess.h0 + d)));
    CS.renderBoard(); CS.renderBlocks();
}
function onUp() {
    if (!sess) return;
    const s = sess; sess = null;
    document.body.classList.remove("cs-ns");
    if (s.started) { CS.render(); CS.renderBlocks(); }
}

/** Copies the picked block below itself and makes room for it. */
function duplicateBlock() {
    const blocks = compute(), b = blocks[picked]; if (!b) return;
    const size = b.bottom - b.top, room = size + 40;
    const below = blocks.slice(picked + 1).flatMap(x => x.ids), startBelow = tops(below), startOwn = tops(b.ids), h0 = H();
    CS.change(() => {
        shift(startBelow, room);
        CS.setPx(S.canvas, "height", Math.round(h0 + room));
        const copies = b.ids.map(id => { const c = CS.clone(CS.byId(id)); S.canvas.children.push(c); return c; });
        CS.regroup(copies);
        copies.forEach((c, i) => CS.setPx(c, "top", Math.round(startOwn[i].y + room)));
    });
    picked += 1; CS.renderBlocks();
}
/** Deletes the picked block and the space under it; everything below moves up. */
function deleteBlock() {
    const blocks = compute(), b = blocks[picked]; if (!b) return;
    // The last block takes the space above it instead, so the page keeps its bottom margin.
    const next = blocks[picked + 1], prev = blocks[picked - 1], h0 = H();
    const lift = next ? next.top - b.top : b.bottom - (prev ? prev.bottom : 0);
    const below = blocks.slice(picked + 1).flatMap(x => x.ids), startBelow = tops(below);
    CS.change(() => {
        S.canvas.children = S.canvas.children.filter(n => !b.ids.includes(n.id));
        shift(startBelow, -lift);
        CS.setPx(S.canvas, "height", Math.max(120, Math.round(h0 - lift)));
    });
    picked = null; CS.renderBlocks();
}

function init() {
    // Runs before the editor's own pointer handling, so blocks never start a selection.
    window.addEventListener("pointerdown", e => {
        if (!S.blocks || e.button !== 0 || !e.target.closest("#cs-blocks")) return;
        e.stopPropagation(); e.preventDefault();
        startDrag(e);
    }, true);
    document.addEventListener("pointermove", onMove);
    document.addEventListener("pointerup", onUp);
    $("#cs-blk-acts").addEventListener("click", e => {
        const b = e.target.closest("[data-ba]"); if (!b) return;
        if (b.dataset.ba === "dup") duplicateBlock(); else deleteBlock();
    });
    const baseLayout = CS.layoutFrame;
    CS.layoutFrame = () => { baseLayout(); if (S.blocks && !sess) CS.renderBlocks(); };
    $("#cs-stage").addEventListener("scroll", () => { if (S.blocks && picked !== null) CS.renderBlocks(); });
}
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init); else init();
})();
"###;
