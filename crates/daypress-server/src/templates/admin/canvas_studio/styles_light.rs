//! Canvas Studio light panels and small floating controls: Pages, Guides and grid, the
//! selection and layout stacks above the right dock, page arrows and column guides.

pub const CSS_LIGHT: &str = r#"
.cs-light {
    --cs-ink: #1c1c1e; --cs-ink-2: #55555a; --cs-muted: #9a9aa0; --cs-line: #d9d9dc; --cs-field: #fff;
    --cs-blue: #2f7bf6;
    background: #ececed; color: var(--cs-ink);
}
.cs-lt-head { display: flex; align-items: center; gap: 6px; padding: 16px 18px 10px; }
.cs-lt-title { font-size: 26px; font-weight: 500; letter-spacing: -0.4px; margin-right: 6px; }
.cs-lt-arrow { display: grid; place-items: center; width: 22px; height: 20px; padding: 0; border: 1px solid #cfcfd3; border-radius: 4px; background: transparent; color: #8a8a90; cursor: pointer; }
.cs-lt-arrow svg { width: 14px; height: 14px; }
.cs-lt-arrow:hover:not(:disabled) { color: var(--cs-ink); border-color: #a9a9ae; }
.cs-lt-arrow:disabled { opacity: 0.4; cursor: default; }

/* Pages */
#cs-pages { left: 16px; bottom: 84px; width: 300px; max-height: calc(100vh - 110px); display: flex; flex-direction: column; }
#cs-pages-list { list-style: none; margin: 0; padding: 4px 18px 6px; overflow-y: auto; overscroll-behavior: contain; flex: 1; }
#cs-pages-list li { position: relative; margin-bottom: 16px; }
#cs-pages-list li.is-current::before { content: ""; position: absolute; left: -12px; top: 64px; width: 6px; height: 6px; border-radius: 50%; background: #f0592a; }
.cs-thumb { position: relative; display: block; width: 100%; aspect-ratio: 16 / 10; overflow: hidden; border-radius: 3px; background: #fff; cursor: pointer; padding: 0; border: 0; box-shadow: 0 0 0 1px rgba(0,0,0,0.06); }
#cs-pages-list li.is-current .cs-thumb { box-shadow: 0 0 0 2px var(--cs-blue); }
.cs-thumb-board { position: absolute; left: 0; top: 0; transform-origin: 0 0; overflow: hidden; pointer-events: none; font-family: "Helvetica Neue", Helvetica, Arial, sans-serif; color: #16171b; }
.cs-thumb-board > * { margin: 0; box-sizing: border-box; }
.cs-thumb-board .cs-ph { position: relative; display: block; width: 100%; height: 100%; background: #eceef1; }
.cs-thumb-board .cs-ph span, .cs-thumb-board .cs-ph div { display: none; }
.cs-thumb-board .cs-ph-wire svg { position: absolute; inset: 0; width: 100%; height: 100%; fill: none; stroke: #b9bdc6; stroke-width: 1; }
.cs-thumb-wrap { position: relative; }
.cs-thumb-acts { position: absolute; left: 0; right: 0; bottom: 14px; display: flex; justify-content: center; gap: 10px; opacity: 0; transition: opacity 0.12s; }
#cs-pages-list li:hover .cs-thumb-acts, #cs-pages-list li:focus-within .cs-thumb-acts { opacity: 1; }
.cs-thumb-acts button { display: grid; place-items: center; width: 34px; height: 34px; padding: 0; border: 0; border-radius: 50%; background: #fff; color: #1c1c1e; cursor: pointer; box-shadow: 0 2px 8px rgba(0,0,0,0.25); }
.cs-thumb-acts button:hover { background: #1c1c1e; color: #fff; }
.cs-thumb-acts svg { width: 17px; height: 17px; stroke-width: 1.8; }
.cs-page-meta { margin-top: 8px; line-height: 1.4; color: var(--cs-muted); font-size: 13px; }
.cs-page-meta b { color: var(--cs-ink); font-weight: 600; margin-right: 3px; }
.cs-page-meta .ttl { color: var(--cs-ink-2); }
.cs-page-meta .draft { color: #d0731c; }
.cs-lt-foot { display: flex; align-items: center; justify-content: space-between; padding: 8px 14px 12px; border-top: 1px solid var(--cs-line); }
.cs-lt-plus { display: grid; place-items: center; width: 40px; height: 40px; padding: 0; border: 0; border-radius: 8px; background: transparent; color: var(--cs-ink); cursor: pointer; }
.cs-lt-plus svg { width: 26px; height: 26px; stroke-width: 1.4; }
.cs-lt-plus:hover { background: rgba(0,0,0,0.06); }
.cs-lt-link { color: #f0592a; text-decoration: none; font-size: 13px; }
.cs-lt-link:hover { text-decoration: underline; }

/* Guides and grid */
#cs-guides-pop { width: 300px; padding: 0; background: transparent; box-shadow: none; }
.cs-lt-card { background: #ececed; border-radius: 10px; padding: 16px 18px 14px; box-shadow: 0 16px 48px rgba(0,0,0,0.4); }
.cs-lt-tabs { display: flex; gap: 10px; margin-bottom: 12px; }
.cs-lt-tabs button { border: 0; background: none; padding: 0; font: 500 24px/1.1 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; letter-spacing: -0.4px; color: #a5a5aa; cursor: pointer; }
.cs-lt-tabs button[aria-selected="true"] { color: var(--cs-ink); }
.cs-lt-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 9px 0; border-bottom: 1px solid var(--cs-line); }
.cs-lt-row:last-child { border-bottom: 0; }
.cs-lt-row .lbl { color: var(--cs-ink); }
.cs-lt-row .sub { color: var(--cs-muted); }
.cs-lt-num {
    width: 64px; border: 0; background: transparent; text-align: right; color: var(--cs-blue);
    font: 500 15px/1.2 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; font-variant-numeric: tabular-nums; padding: 2px 0;
}
.cs-lt-num:focus { outline: none; box-shadow: inset 0 -1px 0 var(--cs-blue); }
.cs-lt-cols { display: grid; grid-template-columns: 1.4fr 1fr 1fr; align-items: end; gap: 8px; padding: 8px 0 10px; border-bottom: 1px solid var(--cs-line); }
.cs-lt-big { display: flex; align-items: center; gap: 6px; }
.cs-lt-big svg { width: 30px; height: 40px; stroke: var(--cs-ink); stroke-width: 1.3; }
.cs-lt-big input { width: 70px; border: 0; background: transparent; color: var(--cs-blue); font: 400 52px/1 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; letter-spacing: -1px; padding: 0; }
.cs-lt-big input:focus { outline: none; }
.cs-lt-cell { display: flex; flex-direction: column; align-items: center; gap: 4px; color: var(--cs-ink); }
.cs-lt-cell svg { width: 30px; height: 24px; stroke-width: 1.2; }
.cs-lt-cell .cs-lt-num { width: 52px; text-align: center; }
.cs-lt-cell .ro { color: var(--cs-blue); font: 500 15px/1.2 -apple-system, system-ui, sans-serif; font-variant-numeric: tabular-nums; padding: 2px 0; }
.cs-lt-margins { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; padding-top: 10px; }
.cs-lt-note { margin: 8px 0 0; color: var(--cs-muted); font-size: 12px; line-height: 1.45; }
.cs-tglgrid { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin-top: 6px; }
.cs-tgl {
    display: flex; flex-direction: column; align-items: flex-start; gap: 5px; height: 64px; padding: 10px 14px;
    border: 0; border-radius: 8px; background: #ececed; color: var(--cs-ink); cursor: pointer; text-align: left;
    box-shadow: 0 10px 30px rgba(0,0,0,0.3);
}
.cs-tgl b { font: 500 24px/1 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; letter-spacing: -0.4px; }
.cs-tgl span { font-size: 12px; opacity: 0.7; }
.cs-tgl[aria-pressed="true"] { background: var(--cs-blue); color: #fff; }
.cs-tgl:hover { filter: brightness(0.97); }

/* Square stacks above the right dock */
.cs-stackpop { position: fixed; bottom: 84px; z-index: 40; display: flex; flex-direction: column; gap: 6px; }
.cs-sq {
    position: relative; display: grid; place-items: center; width: 56px; height: 56px; padding: 0; border: 0; border-radius: 8px;
    background: #626266; color: #fff; cursor: pointer; box-shadow: 0 6px 20px rgba(0,0,0,0.3);
}
.cs-sq svg { width: 28px; height: 28px; stroke-width: 1.5; }
.cs-sq:hover { background: #3a3a3d; }
.cs-sq[aria-selected="true"], .cs-sq[aria-pressed="true"] { background: #1c1c1e; }
.cs-sq:disabled { opacity: 0.45; cursor: default; }
.cs-sq[data-tip]:hover::after {
    content: attr(data-tip); position: absolute; left: calc(100% + 10px); top: 50%; transform: translateY(-50%);
    padding: 5px 10px; border-radius: 6px; background: #5f5f63; color: #fff; font-size: 13px; white-space: nowrap; pointer-events: none;
}

/* Page arrows on the canvas */
.cs-pagenav {
    position: fixed; top: 50%; z-index: 25; display: grid; place-items: center; width: 40px; height: 72px; margin-top: -36px;
    padding: 0; border: 0; background: transparent; color: #fff; mix-blend-mode: difference; cursor: pointer; opacity: 0.8;
}
.cs-pagenav:hover { opacity: 1; }
.cs-pagenav svg { width: 22px; height: 44px; stroke-width: 1.6; }
#cs-prev { left: 14px; }
#cs-next { right: 14px; }

/* Zoom pill, address field, column guides, locked elements */
.cs-zoom-pill { border: 0; cursor: pointer; font-variant-numeric: tabular-nums; }
.cs-zoom-pill:hover { color: #fff; }
.cs-slug { display: flex; align-items: center; height: 36px; padding: 0 10px; border-radius: 6px; background: var(--cs-field); color: var(--cs-muted); }
.cs-slug input { flex: 1; min-width: 0; height: 100%; border: 0; background: transparent; color: var(--cs-ink); font: inherit; outline: none; padding: 0 2px; }
.cs-slug:focus-within { box-shadow: inset 0 0 0 1px var(--cs-sel); }
#cs-cols { position: absolute; inset: 0; display: flex; pointer-events: none; }
#cs-cols i { position: absolute; top: 0; bottom: 0; background: rgba(255, 70, 90, 0.1); box-shadow: inset 1px 0 0 rgba(255, 70, 90, 0.35), inset -1px 0 0 rgba(255, 70, 90, 0.35); }
#cs-board > [data-id].is-locked:hover { outline: none; }
.cs-lockbadge { position: absolute; top: -9px; right: -9px; display: grid; place-items: center; width: 18px; height: 18px; border-radius: 50%; background: var(--cs-sel); color: #fff; }
.cs-lockbadge svg { width: 11px; height: 11px; stroke-width: 2; }
.cs-layer-eye.is-on { opacity: 1; color: var(--cs-sel); }
@media (prefers-reduced-motion: reduce) { .cs-thumb-acts { transition: none; } }
"#;
