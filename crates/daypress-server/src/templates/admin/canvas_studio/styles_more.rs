//! Canvas Studio styles for Devices, Project settings, presets, the Layers list, comments and
//! the column and row guides.

pub const CSS_MORE: &str = r#"
/* Account menu */
#cs-menu { width: 260px; }
.cs-pop-btnlink { width: 100%; border: 0; background: none; text-align: left; font: inherit; color: var(--cs-ink); cursor: pointer; }

/* Devices */
#cs-devices-pop { width: 300px; padding-bottom: 6px; bottom: 84px; }
#cs-guides-pop { bottom: 84px; }
#cs-devices { display: flex; flex-direction: column; gap: 4px; padding: 0 10px; }
.cs-dev {
    display: grid; grid-template-columns: 52px 32px 1fr; align-items: center; gap: 10px; height: 56px; padding: 0 12px;
    border: 0; border-radius: 8px; background: transparent; color: var(--cs-ink); cursor: pointer; text-align: left;
}
.cs-dev:hover { background: rgba(0,0,0,0.05); }
.cs-dev[aria-selected="true"] { background: #fff; box-shadow: 0 1px 2px rgba(0,0,0,0.08); }
.cs-dev .w { color: var(--cs-muted); font-variant-numeric: tabular-nums; }
.cs-dev svg { width: 30px; height: 30px; stroke-width: 1.4; }
.cs-dev .n { color: var(--cs-muted); text-align: right; font-size: 12px; }
.cs-pad { padding: 0 18px 10px; }
.cs-muted { color: var(--cs-muted); }

/* Project settings */
#cs-project { top: 16px; bottom: 84px; width: 300px; display: flex; flex-direction: column; }
.cs-proj-body { flex: 1; overflow-y: auto; padding: 0 18px; }
.cs-proj-f { display: block; margin-bottom: 14px; }
.cs-proj-f > span { display: block; margin-bottom: 4px; font-weight: 500; color: var(--cs-ink); }
.cs-proj-f input, .cs-proj-f textarea {
    width: 100%; border: 0; border-bottom: 1px solid transparent; background: transparent; padding: 2px 0;
    font: 400 17px/1.35 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; color: var(--cs-ink); resize: none; outline: none;
}
.cs-proj-f input::placeholder, .cs-proj-f textarea::placeholder { color: #a5a5aa; }
.cs-proj-f input:focus, .cs-proj-f textarea:focus { border-bottom-color: var(--cs-blue); }
.cs-proj-url { display: flex; flex-wrap: wrap; align-items: baseline; }
.cs-proj-url > span { color: var(--cs-ink-2); word-break: break-all; }
.cs-proj-url input { flex: 1; min-width: 80px; }
.cs-proj-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; width: 100%; padding: 8px 0; border: 0; background: none; color: var(--cs-ink); font: inherit; text-align: left; }
.cs-proj-action { cursor: pointer; }
.cs-proj-action:hover { color: var(--cs-blue); }
.cs-proj-action svg { width: 16px; height: 16px; stroke: none; }
.cs-switch { position: relative; flex: none; width: 46px; height: 28px; padding: 0; border: 0; border-radius: 14px; background: #c9c9ce; cursor: pointer; transition: background 0.15s; }
.cs-switch i { position: absolute; left: 3px; top: 3px; width: 22px; height: 22px; border-radius: 50%; background: #fff; box-shadow: 0 1px 3px rgba(0,0,0,0.25); transition: transform 0.15s; }
.cs-switch[aria-checked="true"] { background: var(--cs-blue); }
.cs-switch[aria-checked="true"] i { transform: translateX(18px); }
.cs-proj-links { display: flex; flex-direction: column; padding: 0 18px; }
.cs-proj-links a, .cs-proj-links button {
    display: block; padding: 10px 0; border: 0; border-top: 1px solid var(--cs-line); background: none; text-align: left; cursor: pointer;
    font: 500 24px/1.15 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; letter-spacing: -0.4px; color: var(--cs-ink); text-decoration: none;
}
.cs-proj-links a:hover, .cs-proj-links button:hover { color: var(--cs-blue); }
#cs-proj-state { padding-top: 10px; margin: 0; border-top: 1px solid var(--cs-line); margin: 0 18px; padding-left: 0; padding-right: 0; }
.cs-publish { margin: 10px 18px 18px; height: 52px; border: 0; border-radius: 6px; background: #df5f2b; color: #fff; font: 500 15px/1 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; cursor: pointer; }
.cs-publish:hover { background: #c9521f; }
.cs-publish.is-live { background: #d4d4d8; color: var(--cs-ink); }
.cs-publish.is-live:hover { background: #c6c6cb; }

/* Guides card extras */
.cs-lt-tabs { align-items: baseline; }
.cs-lt-dots { display: flex; gap: 8px; margin-left: auto; align-self: center; }
.cs-lt-dots button { width: 8px; height: 8px; padding: 0; border: 0; border-radius: 50%; background: #c0c0c5; cursor: pointer; }
.cs-lt-dots button[aria-pressed="true"] { background: var(--cs-ink); }
.cs-lt-margins { grid-template-columns: repeat(4, 1fr); }
.cs-lt-gridnums { display: flex; flex-direction: column; gap: 2px; padding: 10px 0 4px; }
.cs-lt-gridnums label { display: flex; align-items: center; gap: 8px; }
.cs-lt-gridnums svg { width: 20px; height: 20px; stroke: var(--cs-ink); stroke-width: 1.2; }
.cs-lt-gridnums input { width: 120px; border: 0; background: transparent; color: var(--cs-blue); font: 400 52px/1 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; letter-spacing: -1px; padding: 0; outline: none; }
:root { --cs-row: rgba(90, 120, 255, 0.45); }
#cs-cols i { background: rgba(70, 95, 255, 0.16); box-shadow: none; }
#cs-cols b { position: absolute; inset: 0; }

/* Widgets presets */
#cs-widgets { max-height: calc(100vh - 110px); overflow-y: auto; overscroll-behavior: contain; }
.cs-presets-head { display: flex; flex-direction: column; gap: 2px; margin: 18px 6px 8px; padding-top: 14px; border-top: 1px solid var(--cs-line); }
.cs-presets-head .cs-pop-title { margin: 0; }
.cs-presets-head .cs-muted { font-size: 12px; }
.cs-pre-sub { margin: 14px 6px 6px; color: var(--cs-ink-2); font-size: 15px; }
.cs-pre-cat { display: flex; align-items: center; gap: 12px; width: 100%; padding: 6px; border: 0; border-radius: 8px; background: transparent; color: var(--cs-ink); cursor: pointer; text-align: left; font-size: 14px; }
.cs-pre-cat:hover { background: rgba(255,255,255,0.06); }
.cs-pre-cat i { display: grid; place-items: center; width: 48px; height: 48px; border-radius: 6px; background: #fff; color: #1c1c1e; flex: none; }
.cs-pre-cat i svg { width: 34px; height: 34px; stroke: currentColor; stroke-width: 2; }
.cs-pre-cat span:nth-of-type(1) { flex: 1; }
.cs-pre-items { margin: 2px 0 8px 66px; display: flex; flex-direction: column; gap: 2px; }
.cs-pre-item { display: flex; align-items: center; }
.cs-pre-item button:first-child { flex: 1; padding: 7px 8px; border: 0; border-radius: 6px; background: transparent; color: var(--cs-ink-2); text-align: left; cursor: pointer; font: inherit; }
.cs-pre-item button:first-child:hover { background: rgba(255,255,255,0.08); color: var(--cs-ink); }
.cs-pre-del { width: 26px; height: 26px; border: 0; border-radius: 6px; background: none; color: var(--cs-muted); cursor: pointer; font-size: 16px; }
.cs-pre-del:hover { color: #ff8b80; background: rgba(255,255,255,0.06); }
.cs-pre-save { margin-bottom: 4px; padding: 8px; border: 1px dashed #55555a; border-radius: 6px; background: none; color: var(--cs-ink); cursor: pointer; font: inherit; text-align: left; }
.cs-pre-save:disabled { color: var(--cs-muted); cursor: default; }
.cs-pre-empty { margin: 4px 8px; color: var(--cs-muted); font-size: 12px; }

/* Layers */
#cs-layers { width: 300px; max-height: calc(100vh - 110px); display: flex; flex-direction: column; }
.cs-layers-head { min-height: 56px; border-bottom: 1px solid var(--cs-line); margin: 0 14px; padding: 0; }
.cs-layers-head .cs-pop-title { margin: 0; }
#cs-layers-list { flex: 1; overflow-y: auto; padding: 8px 8px; }
#cs-layers-list li { height: 48px; gap: 10px; padding: 0 6px; }
#cs-layers-list li.is-nested { padding-left: 30px; }
.li { position: relative; display: grid; place-items: center; flex: none; width: 36px; height: 36px; border-radius: 6px; overflow: hidden; }
.li svg { width: 36px; height: 36px; stroke-width: 2.4; }
.li-text { border-radius: 50%; background: #fff; color: #111; }
.li-pic { background: #3f8f73 center / cover no-repeat; }
.li-btn { background: #c7291f; }
.li-btn b { width: 14px; height: 14px; border-radius: 50%; background: rgba(0,0,0,0.55); }
.li-vid { color: #8fb7ff; }
.li-vid svg { stroke-width: 2.2; }
.li-shape { border: 3px solid #f5cf45; border-radius: 8px; background: #2a2a2c; }
.li-shape b { width: 18px; height: 18px; border-radius: 3px; }
.li-shape.is-round, .li-shape.is-round b { border-radius: 50%; }
.li-shape svg { stroke-width: 3; }
.li-group { display: grid; grid-template-columns: 1fr 1fr; background: #fff; }
.li-group span:first-child { background: #fff; }
.li-group span:last-child { width: 100%; height: 100%; background: linear-gradient(#3f8f73 50%, #f5cf45 50%); }
.cs-layer-twist { display: grid; place-items: center; width: 16px; height: 16px; padding: 0; margin-right: -4px; border: 0; background: none; color: var(--cs-ink); cursor: pointer; }
.cs-layer-twist svg { width: 10px; height: 10px; fill: currentColor; stroke: none; transition: transform 0.12s; }
.cs-layer-twist.is-open svg { transform: rotate(90deg); }
.cs-layer-input { flex: 1; min-width: 0; height: 28px; padding: 0 6px; border: 1px solid var(--cs-sel); border-radius: 4px; background: #1c1c1e; color: var(--cs-ink); font: inherit; outline: none; }
.cs-layer-bg { display: flex; align-items: center; gap: 10px; margin: 0 8px 8px; padding: 8px 6px; border: 0; border-top: 1px solid var(--cs-line); border-radius: 0; background: none; color: var(--cs-ink-2); cursor: pointer; font: inherit; text-align: left; }
.cs-layer-bg:hover { color: var(--cs-ink); }
.cs-layer-bg i { width: 36px; height: 36px; border-radius: 6px; box-shadow: inset 0 0 0 1px rgba(255,255,255,0.15); }
.cs-layers-menu { position: absolute; top: 46px; right: 12px; z-index: 2; display: flex; flex-direction: column; min-width: 220px; padding: 6px; border-radius: 8px; background: #3a3a3d; box-shadow: 0 10px 30px rgba(0,0,0,0.4); }
.cs-layers-menu[hidden] { display: none; }
.cs-layers-menu button { display: flex; justify-content: space-between; gap: 12px; padding: 7px 8px; border: 0; border-radius: 5px; background: none; color: var(--cs-ink); cursor: pointer; font: inherit; text-align: left; }
.cs-layers-menu button:hover { background: rgba(255,255,255,0.08); }
.cs-layers-menu span { color: var(--cs-muted); }

/* Comments */
#cs-notes { position: absolute; inset: 0; pointer-events: none; z-index: 7; }
.cs-pin {
    position: absolute; display: grid; place-items: center; width: 28px; height: 28px; margin: -28px 0 0 0; padding: 0;
    border: 2px solid #fff; border-radius: 50% 50% 50% 0; background: #f0592a; color: #fff; font: 600 12px/1 -apple-system, system-ui, sans-serif;
    box-shadow: 0 3px 10px rgba(0,0,0,0.3); cursor: pointer; pointer-events: auto;
}
.cs-pin.is-resolved { background: #8e8e95; }
.cs-pin.is-open { background: #3d6dff; }
.cs-note-card {
    position: absolute; width: 260px; margin: 6px 0 0 18px; padding: 12px; border-radius: 10px; pointer-events: auto;
    background: #fff; color: #1c1c1e; box-shadow: 0 12px 40px rgba(0,0,0,0.3); font: 13px/1.45 -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
}
.cs-note-card p { margin: 6px 0 10px; white-space: pre-wrap; }
.cs-note-meta { color: #6b6f78; font-size: 12px; }
.cs-note-meta b { color: #1c1c1e; }
.cs-note-card textarea { width: 100%; border: 1px solid #d9d9dc; border-radius: 6px; padding: 8px; font: inherit; resize: vertical; outline: none; }
.cs-note-card textarea:focus { border-color: #3d6dff; }
.cs-note-acts { display: flex; justify-content: flex-end; gap: 6px; margin-top: 8px; }
.cs-note-acts button { height: 30px; padding: 0 12px; border: 0; border-radius: 6px; background: #ececed; color: #1c1c1e; cursor: pointer; font: inherit; font-weight: 500; }
.cs-note-acts button.primary { background: #1c1c1e; color: #fff; }
body.cs-commenting #cs-board, body.cs-commenting #cs-board * { cursor: crosshair !important; }
@media (prefers-reduced-motion: reduce) { .cs-switch, .cs-switch i, .cs-layer-twist svg { transition: none; } }
"#;
