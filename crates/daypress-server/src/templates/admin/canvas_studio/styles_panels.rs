//! Canvas Studio floating panels: widgets, page menu, layers, properties, shortcuts and toast.
//! Panels are dark; they redefine the colour tokens so the field styles work on either theme.

pub const CSS_PANELS: &str = r#"
.cs-pop {
    --cs-ink: #f4f4f5; --cs-ink-2: #c3c3c8; --cs-muted: #8e8e95; --cs-line: #414145;
    --cs-field: #3b3b3f; --cs-chrome: var(--cs-pop);
    position: fixed; z-index: 40; background: var(--cs-pop); color: var(--cs-ink);
    border-radius: 10px; box-shadow: 0 16px 48px rgba(0,0,0,0.45), 0 0 0 1px rgba(255,255,255,0.05);
}
#cs-widgets, #cs-menu, #cs-layers { left: 16px; bottom: 84px; }
#cs-widgets { width: 340px; padding: 14px 12px 12px; }
#cs-widgets.is-dragging { opacity: 0; pointer-events: none; }
.cs-pop-title { font-size: 24px; font-weight: 500; letter-spacing: -0.3px; margin: 2px 6px 12px; }
.cs-tiles { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px 6px; }
.cs-tool {
    display: flex; flex-direction: column; align-items: center; gap: 7px;
    padding: 4px 0 8px; border: 0; border-radius: 10px; background: transparent;
    color: #d6d6da; cursor: grab; font-size: 13px;
}
.cs-tool:hover { background: rgba(255,255,255,0.06); color: #fff; }
.cs-tool:active { cursor: grabbing; }
.cs-ico { display: block; width: 76px; height: 76px; transition: transform 0.12s ease; }
.cs-ico svg { width: 100%; height: 100%; stroke: none; }
.cs-tool:hover .cs-ico { transform: scale(1.05); }
.cs-pop-hint { margin: 10px 6px 0; padding-top: 10px; border-top: 1px solid var(--cs-line); color: var(--cs-muted); font-size: 12px; line-height: 1.45; }
@media (prefers-reduced-motion: reduce) { .cs-ico { transition: none; } .cs-tool:hover .cs-ico { transform: none; } }

#cs-menu { width: 280px; padding: 14px; display: flex; flex-direction: column; gap: 6px; }
.cs-pop-label { color: var(--cs-muted); font-size: 12px; }
.cs-title {
    width: 100%; height: 36px; padding: 0 10px; border: 1px solid transparent; border-radius: 6px;
    background: var(--cs-field); color: var(--cs-ink); font: 600 14px/1 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif;
}
.cs-title:focus { outline: none; border-color: var(--cs-sel); }
.cs-pop-meta { margin: 4px 0 2px; color: var(--cs-ink-2); line-height: 1.45; }
.cs-pop-btn { height: 34px; border: 0; border-radius: 6px; background: #f1f1f2; color: #1c1c1e; font-weight: 600; cursor: pointer; }
.cs-pop-btn:hover { background: #fff; }
.cs-pop-link { display: block; padding: 7px 8px; margin: 0 -8px; border-radius: 6px; color: var(--cs-ink); text-decoration: none; }
.cs-pop-link:hover { background: rgba(255,255,255,0.07); }
.cs-pop-rule { height: 1px; margin: 4px 0; background: var(--cs-line); }

.cs-pop-panel { overflow-y: auto; overscroll-behavior: contain; }
#cs-layers { width: 260px; max-height: min(480px, calc(100vh - 120px)); }
#cs-inspector { top: 16px; right: 16px; width: 288px; max-height: calc(100vh - 32px); padding-bottom: 6px; z-index: 35; }

.cs-panel-head {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    min-height: 46px; padding: 0 14px; font-weight: 600; font-size: 14px;
}
.cs-muted { color: var(--cs-muted); font-weight: 400; }
.cs-sec { padding: 12px 14px 14px; border-top: 1px solid var(--cs-line); }
.cs-sec-title { display: flex; align-items: center; justify-content: space-between; margin-bottom: 10px; font-weight: 600; color: var(--cs-ink); }
.cs-note { margin: 0 0 10px; color: var(--cs-ink-2); line-height: 1.45; font-size: 12px; }
.cs-badge { display: inline-flex; align-items: center; gap: 6px; padding: 2px 8px; border-radius: 10px; background: rgba(255,255,255,0.1); color: var(--cs-ink-2); font-weight: 500; font-size: 12px; }
.cs-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
.cs-grid.cols-3 { grid-template-columns: 1fr 1fr 1fr; }
.cs-row { display: flex; align-items: center; gap: 6px; margin-top: 6px; }
.cs-row > * { flex: 1; min-width: 0; }
.cs-f {
    display: flex; align-items: center; height: 30px; padding: 0 0 0 8px;
    background: var(--cs-field); border: 1px solid transparent; border-radius: 6px; min-width: 0;
}
.cs-f:focus-within { border-color: var(--cs-sel); }
.cs-f > span { flex: none; width: 16px; color: var(--cs-muted); font-size: 11px; }
.cs-f > span.wide { width: auto; margin-right: 6px; }
.cs-f input, .cs-f select {
    flex: 1; min-width: 0; height: 100%; border: 0; background: transparent; padding: 0 8px 0 2px;
    font: inherit; font-size: 12px; color: var(--cs-ink); font-variant-numeric: tabular-nums; outline: none; color-scheme: dark;
}
.cs-f input:disabled { color: var(--cs-muted); }
.cs-f select { padding-right: 4px; cursor: pointer; }
.cs-f select option { background: #2e2e30; color: #f4f4f5; }
.cs-f input[type="color"] { flex: none; width: 22px; height: 22px; padding: 0; border-radius: 4px; cursor: pointer; }
.cs-f input[type="color"]::-webkit-color-swatch-wrapper { padding: 0; }
.cs-f input[type="color"]::-webkit-color-swatch { border: 1px solid rgba(255,255,255,0.18); border-radius: 4px; }
.cs-f.full { width: 100%; }
label.cs-label { display: block; margin: 10px 0 4px; color: var(--cs-ink-2); font-size: 12px; }
label.cs-label:first-child { margin-top: 0; }
.cs-btnrow { display: flex; gap: 2px; padding: 2px; background: var(--cs-field); border-radius: 6px; }
.cs-btnrow button {
    flex: 1; display: grid; place-items: center; height: 26px; border: 0; border-radius: 4px;
    background: transparent; color: var(--cs-ink-2); cursor: pointer; padding: 0;
}
.cs-btnrow button:hover { color: var(--cs-ink); background: rgba(255,255,255,0.08); }
.cs-btnrow button[aria-pressed="true"] { background: rgba(255,255,255,0.18); color: var(--cs-ink); }
.cs-btnrow svg { width: 16px; height: 16px; }
.cs-actions { display: flex; flex-wrap: wrap; gap: 6px; }
.cs-btn {
    display: inline-flex; align-items: center; height: 28px; padding: 0 10px; font-size: 12px;
    border: 1px solid var(--cs-line); border-radius: 6px; background: transparent;
    font-weight: 500; cursor: pointer; text-decoration: none; color: var(--cs-ink); white-space: nowrap;
}
.cs-btn:hover { background: rgba(255,255,255,0.07); border-color: #5a5a60; }
.cs-btn.danger { color: #ff8b80; }
.cs-btn.block { width: 100%; justify-content: center; margin-top: 8px; }
.cs-check { display: flex; align-items: flex-start; gap: 8px; margin-top: 8px; line-height: 1.4; cursor: pointer; font-size: 12px; }
.cs-check input { margin: 2px 0 0; accent-color: var(--cs-sel); }
.cs-empty { padding: 4px 14px 14px; color: var(--cs-ink-2); line-height: 1.5; font-size: 12px; }
.cs-icon-btn {
    display: inline-grid; place-items: center; width: 30px; height: 30px; padding: 0;
    border: 0; border-radius: 6px; background: transparent; color: var(--cs-ink-2); cursor: pointer;
}
.cs-icon-btn:hover { background: rgba(127,127,127,0.15); color: var(--cs-ink); }

/* Layers */
#cs-layers-list { list-style: none; margin: 0; padding: 0 6px 8px; }
#cs-layers-list li {
    display: flex; align-items: center; gap: 8px; height: 32px; padding: 0 6px 0 8px;
    border-radius: 6px; cursor: pointer; color: var(--cs-ink-2);
}
#cs-layers-list li:hover { background: rgba(255,255,255,0.06); color: var(--cs-ink); }
#cs-layers-list li.is-sel { background: var(--cs-sel-soft); color: var(--cs-ink); }
#cs-layers-list li.is-hidden .cs-layer-name { opacity: 0.45; text-decoration: line-through; }
#cs-layers-list li.is-drop-before { box-shadow: inset 0 2px 0 var(--cs-sel); }
#cs-layers-list li.is-drop-after { box-shadow: inset 0 -2px 0 var(--cs-sel); }
#cs-layers-list svg { width: 15px; height: 15px; }
.cs-layer-name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.cs-layer-eye { display: grid; place-items: center; width: 24px; height: 24px; border: 0; background: none; border-radius: 4px; color: var(--cs-muted); cursor: pointer; opacity: 0; }
#cs-layers-list li:hover .cs-layer-eye, #cs-layers-list li.is-hidden .cs-layer-eye { opacity: 1; }
.cs-layer-eye:hover { color: var(--cs-ink); background: rgba(255,255,255,0.1); }

/* Shortcuts dialog + toast */
.cs-modal { position: fixed; inset: 0; z-index: 50; display: grid; place-items: center; background: rgba(0,0,0,0.5); }
.cs-modal-card {
    --cs-ink: #f4f4f5; --cs-ink-2: #c3c3c8; --cs-muted: #8e8e95;
    width: min(460px, calc(100vw - 32px)); background: var(--cs-pop); color: var(--cs-ink); border-radius: 12px;
    box-shadow: 0 20px 60px rgba(0,0,0,0.5); padding-bottom: 12px;
}
.cs-keys { display: grid; grid-template-columns: auto 1fr; gap: 8px 16px; margin: 0; padding: 4px 16px 8px; }
.cs-keys dt { font-weight: 600; white-space: nowrap; font-variant-numeric: tabular-nums; }
.cs-keys dd { margin: 0; color: var(--cs-ink-2); }
#cs-toast {
    position: fixed; left: 50%; bottom: 92px; transform: translate(-50%, 12px);
    padding: 9px 14px; border-radius: 8px; background: #f1f1f2; color: #1c1c1e;
    opacity: 0; pointer-events: none; transition: opacity 0.18s, transform 0.18s; z-index: 60;
}
#cs-toast.is-on { opacity: 1; transform: translate(-50%, 0); }
@media (prefers-reduced-motion: reduce) { #cs-toast { transition: none; } }
@media (max-width: 720px) {
    #cs-widgets { width: calc(100vw - 32px); }
    .cs-ico { width: 60px; height: 60px; }
    .cs-status { display: none; }
}
"#;
