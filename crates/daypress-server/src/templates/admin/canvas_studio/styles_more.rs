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
#cs-widgets.cs-lib { display: grid; grid-template-columns: 196px 1fr; width: min(790px, calc(100vw - 120px)); height: min(640px, calc(100vh - 110px)); padding: 0; overflow: hidden; }
.cs-lib-nav { padding: 12px 8px; overflow-y: auto; overscroll-behavior: contain; border-right: 1px solid var(--cs-line); }
.cs-lib-sub { margin: 14px 8px 4px; color: var(--cs-muted); font-size: 11.5px; letter-spacing: 0.02em; }
.cs-lib-cat { display: flex; align-items: center; gap: 10px; width: 100%; padding: 6px 8px; border: 0; border-radius: 7px; background: transparent; color: var(--cs-ink-2); cursor: pointer; text-align: left; font: inherit; font-size: 13.5px; }
.cs-lib-cat:hover { background: rgba(255,255,255,0.06); color: var(--cs-ink); }
.cs-lib-cat[aria-current="true"] { background: rgba(255,255,255,0.11); color: #fff; }
.cs-lib-cat i { display: grid; place-items: center; width: 26px; height: 26px; border-radius: 6px; background: rgba(255,255,255,0.08); flex: none; }
.cs-lib-cat[aria-current="true"] i { background: #fff; color: #1c1c1e; }
.cs-lib-cat i svg { width: 16px; height: 16px; fill: currentColor; stroke: currentColor; stroke-width: 1.4; stroke-linecap: round; stroke-linejoin: round; }
.cs-lib-cat span { flex: 1; }
.cs-lib-cat em { font-style: normal; color: var(--cs-muted); font-size: 12px; font-variant-numeric: tabular-nums; }
.cs-lib-main { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
.cs-lib-head { display: flex; align-items: center; gap: 12px; padding: 14px 16px 10px; }
.cs-lib-head .cs-pop-title { flex: 1; margin: 0; }
.cs-lib-search { display: flex; align-items: center; gap: 6px; width: 190px; padding: 0 10px; border-radius: 8px; background: var(--cs-field); color: var(--cs-muted); }
.cs-lib-search:focus-within { box-shadow: 0 0 0 1.5px var(--cs-sel); }
.cs-lib-search svg { width: 14px; height: 14px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
.cs-lib-search input { flex: 1; min-width: 0; height: 32px; border: 0; background: none; color: var(--cs-ink); font: inherit; font-size: 13px; outline: none; }
#cs-lib-tiles { padding: 0 12px 14px; overflow-y: auto; overscroll-behavior: contain; grid-template-columns: repeat(auto-fill, minmax(96px, 1fr)); align-content: start; }
#cs-presets { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; padding: 0 16px 16px; }
.cs-lib-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 14px; }
.cs-card { position: relative; display: flex; flex-direction: column; gap: 6px; padding: 0; border: 0; background: none; color: var(--cs-ink); cursor: grab; text-align: left; font: inherit; }
.cs-card-thumb { position: relative; display: block; width: 100%; height: 164px; padding: 0; overflow: hidden; border: 0; border-radius: 10px; background: #fff; cursor: inherit;
    box-shadow: inset 0 0 0 1px rgba(255,255,255,0.06); transition: box-shadow 0.15s ease, transform 0.15s ease; }
.cs-card:hover .cs-card-thumb { box-shadow: 0 0 0 2px var(--cs-sel); }
.cs-card:active { cursor: grabbing; }
.cs-card-thumb .cs-thumb-board { position: absolute; left: 0; top: 0; transform-origin: 0 0; text-align: left; }
.cs-card-meta { display: flex; align-items: center; gap: 6px; min-height: 22px; padding: 0 2px; }
.cs-card-name { flex: 1; font-size: 13px; color: var(--cs-ink-2); }
.cs-card:hover .cs-card-name { color: #fff; }
.cs-card-tags { display: flex; gap: 4px; flex-wrap: wrap; margin-top: -4px; padding: 0 2px; }
.cs-card-tags span { padding: 1px 6px; border-radius: 4px; background: rgba(255,255,255,0.07); color: var(--cs-muted); font-size: 10.5px; }
.cs-card-del { width: 22px; height: 22px; border: 0; border-radius: 5px; background: none; color: var(--cs-muted); cursor: pointer; font-size: 16px; line-height: 1; }
.cs-card-del:hover { color: #ff8b80; background: rgba(255,255,255,0.06); }
.cs-card-save { align-items: center; justify-content: center; height: 164px; border: 1.5px dashed #55555a; border-radius: 10px; color: var(--cs-ink-2); cursor: pointer; padding: 16px; text-align: center; font-size: 13px; }
.cs-card-save span { font-size: 28px; font-weight: 300; line-height: 1; }
.cs-card-save:hover:not(:disabled) { border-color: var(--cs-sel); color: #fff; }
.cs-card-save:disabled { color: var(--cs-muted); cursor: default; }
.cs-lib-empty { grid-column: 1 / -1; margin: 8px 2px; color: var(--cs-muted); font-size: 13px; }
.cs-thumb-board .cs-hidden-start { outline: none; }
.cs-thumb-board .cs-hidden-start::after { display: none; }
@media (prefers-reduced-motion: reduce) { .cs-card-thumb { transition: none; } }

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
