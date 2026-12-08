//! Canvas Studio layers and groups. A group is a tag (`node.group`) shared by its members, which
//! stay flat on the canvas, so the public renderer needs nothing new. Layers lists the top
//! layer first, folds group members under a group row, and ends with the page Background.

pub const JS_LAYERS: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, $ = CS.$, $$ = CS.$$, esc = CS.esc;
const kids = () => S.canvas.children;
const open = new Set();
const groupNames = () => (S.canvas.data.groups = S.canvas.data.groups || {});

// ---------------------------------------------------------------- groups
/** Groups the selection, gathering its members next to the topmost one. */
CS.group = () => {
    const ids = CS.withGroups(S.sel);
    if (ids.length < 2) return CS.toast("Select two or more elements to group them.");
    const gid = "g_" + CS.uid().slice(3);
    CS.change(() => {
        const list = kids(), members = list.filter(n => ids.includes(n.id));
        const top = Math.max(...members.map(n => list.indexOf(n)));
        const rest = list.filter(n => !ids.includes(n.id));
        const at = rest.indexOf(list.slice(0, top + 1).filter(n => !ids.includes(n.id)).pop()) + 1;
        members.forEach(n => { n.group = gid; });
        rest.splice(at, 0, ...members);
        S.canvas.children = rest;
        S.sel = ids;
    });
    CS.hint("Grouped. ⌘-click picks one element inside.");
};
CS.ungroup = () => {
    const nodes = CS.selNodes().filter(n => n.group);
    if (!nodes.length) return;
    CS.change(() => { nodes.forEach(n => { delete n.group; }); CS.tidyGroups(); });
};
const groupLabel = (gid, i) => groupNames()[gid] || "Group";

// ---------------------------------------------------------------- names and icons
CS.layerName = n => layerName(n);
function layerName(n) {
    if (n.name) return n.name;
    const d = n.data || {};
    if (n.type === "Heading" || n.type === "Button") return d.text || n.type;
    if (n.type === "Text") return (d.content_html || "").replace(/<[^>]+>/g, " ").replace(/&nbsp;/g, " ").trim().slice(0, 40) || "Text";
    if (n.type === "Image") return d.alt || "Picture";
    if (n.type === "Container") return CS.isLine && CS.isLine(n) ? "Line" : n.shape && n.shape !== "rect" ? n.shape.charAt(0).toUpperCase() + n.shape.slice(1) : n.styles.border_radius === "50%" ? "Circle" : "Rectangle";
    if (n.type === "CustomHtml") return "Embed";
    if (n.type === "Form" || n.type === "NativeForm") return "Form";
    return n.type;
}
function icon(n) {
    const st = n.styles || {}, fill = esc(st.background_color || "#f5cf45");
    switch (n.type) {
        case "Heading": case "Text":
            return '<i class="li li-text"><svg viewBox="0 0 36 36"><path d="M11 10h14M18 10v17"/></svg></i>';
        case "Image": {
            const src = n.data && n.data.src;
            return src ? `<i class="li li-pic" style="background-image:url('${esc(src).replace(/'/g, "%27")}')"></i>` : '<i class="li li-pic"></i>';
        }
        case "Button": return `<i class="li li-btn" style="background:${fill}"><b></b></i>`;
        case "Video": return '<i class="li li-vid"><svg viewBox="0 0 36 36"><path d="M11 8.5v19l16-9.5z"/></svg></i>';
        case "CustomHtml": return '<i class="li li-vid"><svg viewBox="0 0 36 36"><path d="m14 12-6 6 6 6M22 12l6 6-6 6"/></svg></i>';
        case "Map": return '<i class="li li-vid"><svg viewBox="0 0 36 36"><path d="M18 28s-7-7.2-7-12a7 7 0 0 1 14 0c0 4.8-7 12-7 12z"/><circle cx="18" cy="16" r="2.5"/></svg></i>';
        case "Form": case "NativeForm": return '<i class="li li-vid"><svg viewBox="0 0 36 36"><path d="M10 11h16M10 18h16M10 25h9"/></svg></i>';
        default:
            if (st.border_radius === "50%") return `<i class="li li-shape is-round"><b style="background:${fill}"></b></i>`;
            if ((CS.px(st.height) || 9) <= 4) return `<i class="li li-shape"><svg viewBox="0 0 36 36"><path d="M8 28 28 8" style="stroke:${fill}"/></svg></i>`;
            return `<i class="li li-shape"><b style="background:${fill}"></b></i>`;
    }
}
const LOCK = '<svg viewBox="0 0 20 20"><rect x="5" y="9" width="10" height="7.5" rx="1.2"/><path d="M7 9V6.8a3 3 0 0 1 6 0V9"/></svg>';
const EYE = '<svg viewBox="0 0 20 20"><path d="M2 10s3-5.5 8-5.5S18 10 18 10s-3 5.5-8 5.5S2 10 2 10z"/><circle cx="10" cy="10" r="2.2"/></svg>';
const hiddenHere = n => n.styles["hide_" + S.bp] === true;

function row(n, nested) {
    const cls = [S.sel.includes(n.id) ? "is-sel" : "", hiddenHere(n) ? "is-hidden" : "", nested ? "is-nested" : ""].join(" ");
    return `<li draggable="true" data-id="${n.id}" class="${cls}">${icon(n)}<span class="cs-layer-name">${esc(layerName(n))}</span>`
        + (n.locked ? `<button class="cs-layer-eye is-on" data-lock title="Unlock">${LOCK}</button>` : "")
        + `<button class="cs-layer-eye" data-eye title="${hiddenHere(n) ? "Show" : "Hide"} on this device">${EYE}</button></li>`;
}
CS.renderLayers = () => {
    const panel = $("#cs-layers"); if (panel.hidden) return;
    const list = $("#cs-layers-list"), seen = new Set();
    // A group whose selection is partial (a ⌘-clicked member) opens so the member shows.
    kids().forEach(n => { if (n.group && S.sel.includes(n.id) && !CS.withGroups([n.id]).every(id => S.sel.includes(id))) open.add(n.group); });
    let html = "";
    kids().slice().reverse().forEach(n => {
        if (!n.group) { html += row(n, false); return; }
        if (seen.has(n.group)) return;
        seen.add(n.group);
        const members = kids().filter(m => m.group === n.group).reverse();
        const all = members.every(m => S.sel.includes(m.id)), isOpen = open.has(n.group);
        html += `<li draggable="true" data-group="${n.group}" class="cs-layer-group${all ? " is-sel" : ""}">`
            + `<i class="li li-group"><span></span><span></span></i>`
            + `<button class="cs-layer-twist${isOpen ? " is-open" : ""}" data-twist aria-label="${isOpen ? "Collapse" : "Expand"} group"><svg viewBox="0 0 10 10"><path d="M3 2l4 3-4 3z"/></svg></button>`
            + `<span class="cs-layer-name">${esc(groupLabel(n.group))}</span><span class="cs-muted">${members.length}</span></li>`;
        if (isOpen) members.forEach(m => { html += row(m, true); });
    });
    list.innerHTML = html || `<li class="cs-muted" style="cursor:default">Nothing on the page yet</li>`;
    $("#cs-layers-bg-sw").style.background = CS.raw(S.canvas, "background_color") || "#fff";
};

function rename(li) {
    const span = li.querySelector(".cs-layer-name"); if (!span) return;
    const input = document.createElement("input");
    input.className = "cs-layer-input"; input.value = span.textContent;
    span.replaceWith(input); input.focus(); input.select();
    let done = false;
    const finish = (save) => {
        if (done) return; done = true;
        const v = input.value.trim();
        if (save) CS.change(() => {
            if (li.dataset.group) { if (v) groupNames()[li.dataset.group] = v; else delete groupNames()[li.dataset.group]; }
            else { const n = CS.byId(li.dataset.id); if (v) n.name = v; else delete n.name; }
        });
        else CS.renderLayers();
    };
    input.addEventListener("keydown", e => { e.stopPropagation(); if (e.key === "Enter") finish(true); if (e.key === "Escape") finish(false); });
    input.addEventListener("blur", () => finish(true));
}

function initLayers() {
    const list = $("#cs-layers-list");
    list.addEventListener("click", e => {
        const li = e.target.closest("li[data-id], li[data-group]"); if (!li) return;
        if (li.dataset.group) {
            const gid = li.dataset.group;
            if (e.target.closest("[data-twist]")) { open.has(gid) ? open.delete(gid) : open.add(gid); return CS.renderLayers(); }
            const ids = kids().filter(n => n.group === gid).map(n => n.id);
            S.sel = e.shiftKey ? Array.from(new Set(S.sel.concat(ids))) : ids;
            return CS.render();
        }
        const id = li.dataset.id;
        if (e.target.closest("[data-lock]")) return CS.change(() => { delete CS.byId(id).locked; });
        if (e.target.closest("[data-eye]")) return CS.change(() => { const n = CS.byId(id); if (hiddenHere(n)) delete n.styles["hide_" + S.bp]; else n.styles["hide_" + S.bp] = true; });
        S.sel = e.shiftKey ? (S.sel.includes(id) ? S.sel.filter(x => x !== id) : S.sel.concat(id)) : [id];
        CS.render();
    });
    list.addEventListener("dblclick", e => { const li = e.target.closest("li[data-id], li[data-group]"); if (li && !e.target.closest("button")) rename(li); });

    // Drag to restack. A group row moves all of its members.
    let moving = null;
    const idsOf = li => li.dataset.group ? kids().filter(n => n.group === li.dataset.group).map(n => n.id) : [li.dataset.id];
    const clear = () => $$("#cs-layers-list li").forEach(x => x.classList.remove("is-drop-before", "is-drop-after"));
    list.addEventListener("dragstart", e => { const li = e.target.closest("li[data-id], li[data-group]"); moving = li && idsOf(li); e.dataTransfer.effectAllowed = "move"; e.dataTransfer.setData("text/plain", "layer"); });
    list.addEventListener("dragover", e => {
        const li = e.target.closest("li[data-id], li[data-group]"); if (!li || !moving) return;
        e.preventDefault(); clear();
        const r = li.getBoundingClientRect();
        li.classList.add(e.clientY < r.top + r.height / 2 ? "is-drop-before" : "is-drop-after");
    });
    list.addEventListener("drop", e => {
        const li = e.target.closest("li[data-id], li[data-group]"); if (!li || !moving) return;
        e.preventDefault();
        const target = idsOf(li), above = li.classList.contains("is-drop-before"), ids = moving;
        if (target.some(id => ids.includes(id))) return clear();
        CS.change(() => {
            const nodes = kids().filter(n => ids.includes(n.id)), rest = kids().filter(n => !ids.includes(n.id));
            const idx = target.map(id => rest.findIndex(n => n.id === id));
            // The list shows the top layer first, so "above" in the list is later in the array.
            rest.splice(above ? Math.max(...idx) + 1 : Math.min(...idx), 0, ...nodes);
            S.canvas.children = rest;
        });
    });
    list.addEventListener("dragend", () => { moving = null; clear(); });

    $("#cs-layers-bg").addEventListener("click", () => { S.sel = []; S.pagePanel = true; CS.render(); });
    const menu = $("#cs-layers-menu");
    $("#cs-layers-more").addEventListener("click", () => { menu.hidden = !menu.hidden; });
    menu.addEventListener("click", e => {
        const b = e.target.closest("[data-lm]"); if (!b) return;
        menu.hidden = true;
        const a = b.dataset.lm;
        if (a === "group") CS.group();
        else if (a === "ungroup") CS.ungroup();
        else if (a === "lock") CS.toggleLock();
        else if (a === "expand") { kids().forEach(n => n.group && open.add(n.group)); CS.renderLayers(); }
        else if (a === "collapse") { open.clear(); CS.renderLayers(); }
    });
}
CS.toggleLayers = () => CS.openPop($("#cs-layers").hidden ? "layers" : null);
window.CSInit.initLayers = initLayers;
})();
"###;
