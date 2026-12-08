//! Canvas Studio styles for the extras: embed, map and form previews on the board, and the
//! inspector controls for shapes, lines, scrolling and animation.

pub const CSS_EXTRAS: &str = r#"
#cs-board .cs-embed { overflow: hidden; }
#cs-board .cs-embed iframe { display: block; width: 100%; height: 100%; border: 0; pointer-events: none; }
#cs-board .cs-embed .cs-ph { background: #26272b; color: rgba(255,255,255,0.75); }
#cs-board .cs-formmock { display: flex; flex-direction: column; gap: 12px; padding: 4px 0; overflow: hidden; }
#cs-board .cs-fm-title { font-size: 1.25em; font-weight: 600; }
#cs-board .cs-fm-field span { display: block; margin-bottom: 5px; font-size: 0.85em; opacity: 0.75; }
#cs-board .cs-fm-field i { display: block; height: 2.6em; padding: 0 0.8em; border: 1px solid rgba(22,23,27,0.22); border-radius: 6px;
    background: rgba(255,255,255,0.7); font-style: normal; line-height: 2.6em; opacity: 0.6; overflow: hidden; white-space: nowrap; }
#cs-board .cs-fm-field i.tall { height: 6em; }
#cs-board .cs-fm-check { display: flex; align-items: center; gap: 8px; font-size: 0.9em; }
#cs-board .cs-fm-check i { width: 16px; height: 16px; border: 1px solid rgba(22,23,27,0.3); border-radius: 3px; }
#cs-board .cs-fm-btn { align-self: flex-start; padding: 0.75em 1.6em; border-radius: 999px; background: #16171b; color: #fff; font-weight: 500; }

.cs-code {
    display: block; width: 100%; box-sizing: border-box; min-height: 96px; padding: 8px; resize: vertical;
    border: 1px solid transparent; border-radius: 6px; background: var(--cs-field); color: var(--cs-ink);
    font: 11.5px/1.45 ui-monospace, "SF Mono", Menlo, monospace; outline: none; color-scheme: dark;
}
.cs-code:focus { border-color: var(--cs-sel); }
.cs-seg button { font-size: 12px; }
.cs-grad { grid-template-columns: 1fr 1fr 58px; }
.cs-grad .cs-f input { width: 0; }
.cs-grad .cs-f input[type="color"] { width: 22px; }
.cs-grad .cs-f input[type="number"] { padding-right: 2px; }
.cs-range { display: flex; align-items: center; gap: 10px; }
.cs-range input { flex: 1; accent-color: var(--cs-sel); }
.cs-range span { flex: none; width: 34px; text-align: right; color: var(--cs-ink-2); font-size: 12px; font-variant-numeric: tabular-nums; }
.cs-f input[type="range"] { accent-color: var(--cs-sel); }
.cs-warn { margin-top: 8px; color: #ffb26b; }
.cs-btn:disabled { opacity: 0.45; cursor: default; }
#cs-board ul, #cs-board ol, .cs-thumb-board ul, .cs-thumb-board ol { margin: 0; padding-left: 1.25em; }
#cs-board li, .cs-thumb-board li { margin: 0; }
#cs-board .cs-formskin { overflow: hidden; }
#cs-board .cs-formskin * { pointer-events: none; }
#cs-board .cs-hidden-start { outline: 1.5px dashed rgba(122, 140, 255, 0.85); outline-offset: 3px; }
.cs-hide-hidden #cs-board > .cs-hidden-start { display: none !important; }
#cs-board .cs-hidden-start::after { content: "hidden"; position: absolute; right: 0; top: -18px; padding: 1px 5px; border-radius: 3px;
    background: rgba(122, 140, 255, 0.9); color: #fff; font: 600 10px/14px -apple-system, sans-serif; letter-spacing: 0.02em; pointer-events: none; }
"#;
