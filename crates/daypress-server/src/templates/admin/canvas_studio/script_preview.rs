//! Canvas Studio preview: the real public page in a full-screen frame, with a small dock for
//! Publish, Viewer settings (screen width), Share (link, new tab, download) and back to editing.

pub const JS_PREVIEW: &str = r###"
(function() {
"use strict";
const CS = window.CS, S = CS.state, $ = CS.$, $$ = CS.$$;
let width = 0;

const pageUrl = () => new URL($("#cs-preview").getAttribute("href"), location.origin).href;
function frameSrc() {
    const u = new URL(pageUrl());
    u.searchParams.set("cs-preview", Date.now().toString(36));
    return u.href;
}
function layout() {
    const stage = $("#cs-pv-stage");
    stage.classList.toggle("is-device", !!width);
    $("#cs-pv-frame").style.width = width ? width + "px" : "100%";
    $$("#cs-pv-size button").forEach(b => b.setAttribute("aria-checked", String(Number(b.dataset.w) === width)));
}
function renderPublish() {
    const live = S.status === "publish", b = $("#cs-pv-publish");
    b.textContent = live ? "Unpublish" : "Publish";
    b.classList.toggle("is-live", live);
}
function renderShare() {
    $("#cs-pv-url").value = pageUrl();
    $("#cs-pv-open").href = pageUrl();
    const note = S.status !== "publish" ? "This page is a draft. Only people who edit this site can open the link until you publish."
        : S.password ? "Visitors need the page password to see it." : "Anyone with the link can see the page.";
    $("#cs-pv-share-note").textContent = note;
}
function pop(which) {
    ["view", "share"].forEach(k => {
        const on = k === which && $("#cs-pv-" + k + "pop").hidden;
        $("#cs-pv-" + k + "pop").hidden = !on;
        $("#cs-pv-" + k).setAttribute("aria-pressed", String(on));
    });
    if (which === "share") renderShare();
}

/** Saves, then shows the page as visitors get it. */
CS.openPreview = async () => {
    if (S.editing) CS.stopEdit();
    if (S.dirty || S.saving) await (S.dirty ? CS.save(true) : S.saving);
    CS.openPop(null);
    S.previewing = true;
    document.body.classList.add("cs-previewing");
    $("#cs-pv").hidden = false;
    $("#cs-pv-frame").src = frameSrc();
    renderPublish(); layout(); pop(null);
};
CS.closePreview = () => {
    S.previewing = false;
    document.body.classList.remove("cs-previewing");
    $("#cs-pv").hidden = true;
    $("#cs-pv-frame").src = "about:blank";
};

/** The preview shows what visitors see, so the signed-in toolbar is taken out of the frame. */
function stripToolbar() {
    try {
        const doc = $("#cs-pv-frame").contentDocument;
        if (!doc || !doc.body) return;
        doc.body.classList.remove("admin-bar");
        const st = doc.createElement("style");
        st.textContent = "#wpadminbar{display:none!important}html,body{margin-top:0!important}";
        doc.head.appendChild(st);
        doc.addEventListener("keydown", e => { if (e.key === "Escape") CS.closePreview(); });
    } catch (e) {}
}
function init() {
    $("#cs-pv-frame").addEventListener("load", stripToolbar);
    $("#cs-preview").addEventListener("click", e => {
        if (e.metaKey || e.ctrlKey || e.shiftKey || e.button === 1) return; // a new tab on purpose
        e.preventDefault(); e.stopImmediatePropagation();
        CS.openPreview();
    }, true);
    $("#cs-pv-edit").addEventListener("click", CS.closePreview);
    $("#cs-pv-view").addEventListener("click", () => pop("view"));
    $("#cs-pv-share").addEventListener("click", () => pop("share"));
    $("#cs-pv-size").addEventListener("click", e => { const b = e.target.closest("[data-w]"); if (b) { width = Number(b.dataset.w); layout(); } });
    $("#cs-pv-reload").addEventListener("click", () => { $("#cs-pv-frame").src = frameSrc(); });
    $("#cs-pv-export").addEventListener("click", () => CS.exportHtml());
    $("#cs-pv-copy").addEventListener("click", async () => {
        const input = $("#cs-pv-url");
        try { await navigator.clipboard.writeText(input.value); }
        catch (e) { input.select(); document.execCommand("copy"); }
        CS.toast("Link copied.");
    });
    $("#cs-pv-publish").addEventListener("click", async () => {
        await CS.togglePublish();
        renderPublish(); renderShare();
        $("#cs-pv-frame").src = frameSrc();
    });
    // Clicking the page closes an open viewer or share card.
    $("#cs-pv-stage").addEventListener("pointerdown", () => pop(null));
    document.addEventListener("keydown", e => {
        if (!S.previewing) return;
        e.stopImmediatePropagation();
        if (e.key === "Escape") { if (!$("#cs-pv-viewpop").hidden || !$("#cs-pv-sharepop").hidden) pop(null); else CS.closePreview(); }
    }, true);
}
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init); else init();
})();
"###;
