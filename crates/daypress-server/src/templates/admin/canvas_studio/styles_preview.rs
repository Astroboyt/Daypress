//! Canvas Studio preview mode, Blocks mode and the Help popover and tour.

pub const CSS_PREVIEW: &str = r#"
#cs-pv { position: fixed; inset: 0; z-index: 70; background: #1c1c1e; }
#cs-pv-stage { position: absolute; inset: 0; display: flex; justify-content: center; overflow: auto; }
#cs-pv-stage.is-device { padding: 28px 0 110px; }
#cs-pv-frame { display: block; width: 100%; height: 100%; border: 0; background: #fff; }
#cs-pv-stage.is-device #cs-pv-frame { flex: none; height: 100%; border-radius: 6px; box-shadow: 0 0 0 1px rgba(255,255,255,0.08), 0 20px 60px rgba(0,0,0,0.5); }
body.cs-previewing .cs-dockwrap, body.cs-previewing .cs-pagenav, body.cs-previewing #cs-inspector, body.cs-previewing #cs-toast:not(.is-on) { visibility: hidden; }
.cs-pv-dock { position: fixed; right: 16px; bottom: 16px; z-index: 72; display: flex; align-items: center; gap: 10px; }
.cs-pv-publish {
    height: 56px; padding: 0 30px; border: 0; border-radius: 28px; background: rgba(98, 98, 102, 0.94); color: #fff;
    font: 500 15px/1 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; cursor: pointer; box-shadow: 0 6px 24px rgba(0,0,0,0.3);
}
.cs-pv-publish:hover { background: #df5f2b; }
.cs-pv-publish.is-live:hover { background: #4a4a4e; }
.cs-pv-pair { display: flex; height: 56px; border-radius: 28px; overflow: hidden; background: rgba(98, 98, 102, 0.94); box-shadow: 0 6px 24px rgba(0,0,0,0.3); }
.cs-pv-btn { position: relative; display: grid; place-items: center; width: 60px; height: 56px; padding: 0; border: 0; background: transparent; color: #fff; cursor: pointer; }
.cs-pv-btn svg { width: 30px; height: 30px; stroke-width: 1.6; }
.cs-pv-btn:hover, .cs-pv-btn[aria-pressed="true"] { background: #3a3a3d; }
.cs-pv-btn[data-tip]:hover::after {
    content: attr(data-tip); position: absolute; bottom: calc(100% + 12px); left: 50%; transform: translateX(-50%);
    padding: 6px 12px; border-radius: 6px; background: #5f5f63; color: #fff; font-size: 13px; white-space: nowrap; pointer-events: none;
}
.cs-pv-pair { overflow: visible; }
.cs-pv-pair .cs-pv-btn:first-child { border-radius: 28px 0 0 28px; }
.cs-pv-pair .cs-pv-btn:last-child { border-radius: 0 28px 28px 0; }
.cs-pv-edit { background: rgba(98, 98, 102, 0.94); color: #fff; }
.cs-pv-edit:hover { background: #3a3a3d; }
.cs-pv-edit svg { width: 28px; height: 28px; stroke-width: 1.6; }
.cs-pv-pop { right: 16px; bottom: 84px; width: 300px; z-index: 73; padding-bottom: 10px; }
.cs-pv-body { padding: 0 18px 4px; }
.cs-pv-label { display: block; margin-bottom: 6px; color: var(--cs-ink); font-weight: 500; }
.cs-pv-seg { display: flex; gap: 2px; padding: 3px; border-radius: 8px; background: #dcdce0; }
.cs-pv-seg button { flex: 1; height: 32px; border: 0; border-radius: 6px; background: transparent; color: var(--cs-ink-2); cursor: pointer; font: inherit; }
.cs-pv-seg button[aria-checked="true"] { background: #fff; color: var(--cs-ink); box-shadow: 0 1px 2px rgba(0,0,0,0.12); }
.cs-pv-link { display: flex; gap: 6px; }
.cs-pv-link input { flex: 1; min-width: 0; height: 34px; padding: 0 10px; border: 0; border-radius: 6px; background: #fff; color: var(--cs-ink); font: inherit; }
.cs-pv-link button { height: 34px; padding: 0 14px; border: 0; border-radius: 6px; background: var(--cs-ink); color: #fff; cursor: pointer; font: inherit; font-weight: 600; }
a.cs-proj-action { text-decoration: none; }

/* Blocks mode */
#cs-blocks { position: absolute; inset: 0; z-index: 6; }
.cs-blk { position: absolute; left: 0; right: 0; background: rgba(120, 140, 255, 0.10); box-shadow: inset 0 1px 0 rgba(120,140,255,0.5), inset 0 -1px 0 rgba(120,140,255,0.5); cursor: ns-resize; }
.cs-blk:hover { background: rgba(120, 140, 255, 0.18); }
.cs-blk.is-sel { background: rgba(61, 109, 255, 0.16); box-shadow: inset 0 0 0 2px #3d6dff; }
.cs-gap { position: absolute; left: 0; right: 0; background: repeating-linear-gradient(-45deg, rgba(20, 20, 30, 0.28) 0 6px, rgba(20, 20, 30, 0.14) 6px 12px); }
.cs-gap span { position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); padding: 2px 8px; border-radius: 10px; background: rgba(28,28,30,0.85); color: #fff; font: 500 11px/1.4 -apple-system, system-ui, sans-serif; font-variant-numeric: tabular-nums; pointer-events: none; }
.cs-gap-grip { position: absolute; left: 0; right: 0; bottom: -5px; height: 10px; cursor: ns-resize; z-index: 1; }
.cs-gap-grip::after { content: ""; position: absolute; left: 50%; top: 3px; width: 44px; height: 4px; margin-left: -22px; border-radius: 2px; background: #ff2e88; box-shadow: 0 0 0 2px #fff; opacity: 0.85; }
.cs-gap-grip:hover::after { opacity: 1; width: 64px; margin-left: -32px; }
body.cs-blocking #cs-sel, body.cs-blocking #cs-height { display: none; }
#cs-blk-acts { position: fixed; left: 24px; z-index: 30; display: flex; flex-direction: column; gap: 8px; }
.cs-blk-act { display: grid; place-items: center; width: 48px; height: 48px; padding: 0; border: 0; border-radius: 50%; background: #f1f1f2; color: #3d6dff; cursor: pointer; box-shadow: 0 6px 20px rgba(0,0,0,0.3); }
.cs-blk-act[data-ba="del"] { color: #1c1c1e; }
.cs-blk-act:hover { background: #fff; }
.cs-blk-act svg { width: 24px; height: 24px; stroke-width: 1.8; }
.cs-blocks-pill { display: flex; align-items: center; gap: 8px; height: 56px; padding: 0 22px; border: 0; border-radius: 10px; background: var(--cs-dock); color: #fff; cursor: pointer; font: 500 22px/1 -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif; letter-spacing: -0.3px; box-shadow: 0 6px 24px rgba(0,0,0,0.28); }
.cs-blocks-pill .on { color: rgba(255,255,255,0.45); }
.cs-blocks-pill .off, .cs-blocks-pill:hover b, .cs-blocks-pill:hover .on { display: none; }
.cs-blocks-pill:hover .off { display: inline; }
.cs-blocks-pill[hidden] { display: none; }

/* Help */
#cs-helppop { bottom: 84px; width: 300px; padding-bottom: 4px; }
.cs-help-tiles { display: grid; grid-template-columns: 1fr 1fr; gap: 14px 12px; padding: 0 18px 14px; }
.cs-help-tiles > * { display: flex; flex-direction: column; gap: 6px; padding: 0; border: 0; background: none; color: var(--cs-ink); text-align: left; text-decoration: none; cursor: pointer; font: inherit; }
.cs-help-tiles i { display: grid; place-items: center; aspect-ratio: 1; border-radius: 6px; transition: transform 0.12s; }
.cs-help-tiles i svg { width: 60%; height: 60%; }
.cs-help-tiles > *:hover i { transform: scale(1.03); }
.cs-help-tips { padding: 10px 18px; border-top: 1px solid var(--cs-line); }
#cs-tour { position: fixed; inset: 0; z-index: 90; pointer-events: none; }
#cs-tour-ring { position: fixed; border-radius: 12px; box-shadow: 0 0 0 3px #3d6dff, 0 0 0 9999px rgba(0,0,0,0.45); transition: all 0.2s ease; }
#cs-tour-card { position: fixed; width: 300px; padding: 14px; border-radius: 10px; background: #fff; color: #1c1c1e; box-shadow: 0 16px 48px rgba(0,0,0,0.35); pointer-events: auto; font: 14px/1.45 -apple-system, BlinkMacSystemFont, system-ui, sans-serif; }
#cs-tour-card p { margin: 0 0 4px; }
#cs-tour-card .cs-note-acts { align-items: center; }
#cs-tour-card .cs-muted { margin-right: auto; color: #8e8e95; font-size: 12px; }
@media (prefers-reduced-motion: reduce) { #cs-tour-ring, .cs-help-tiles i { transition: none; } }
"#;
