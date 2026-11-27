//! Canvas Studio floating toolbar, and how the other floating parts make room for it on
//! whichever side it sits.

pub const CSS_TOOLBAR: &str = r#"
#cs-toolbar {
    position: fixed; left: 16px; top: 16px; z-index: 31;
    display: flex; flex-direction: column; align-items: center; gap: 8px;
    max-height: calc(100vh - 32px); touch-action: none; user-select: none;
}
#cs-toolbar.is-moving { cursor: grabbing; opacity: 0.92; }
#cs-toolbar.is-moving * { cursor: grabbing !important; }
.cs-tb-grip {
    display: grid; place-items: center; width: 56px; height: 22px; padding: 0; border: 0; border-radius: 8px;
    background: var(--cs-dock); color: rgba(255,255,255,0.75); cursor: grab;
    box-shadow: 0 6px 24px rgba(0,0,0,0.28); backdrop-filter: blur(12px); -webkit-backdrop-filter: blur(12px);
}
.cs-tb-grip:hover { color: #fff; }
.cs-tb-grip svg { width: 24px; height: 12px; }
#cs-toolbar .cs-orb { width: 52px; height: 52px; font-size: 19px; }
#cs-toolbar .cs-dock { flex-direction: column; width: 56px; height: auto; padding: 6px 0; gap: 2px; }
#cs-toolbar .cs-dk { min-width: 44px; width: 44px; }
.cs-tb-meta {
    display: flex; flex-direction: column; align-items: center; gap: 6px; width: 56px; padding: 8px 0 6px; border-radius: 10px;
    background: rgba(28,28,30,0.6); box-shadow: 0 6px 24px rgba(0,0,0,0.2);
}
/* The save state is a coloured dot; its words are in the tooltip and for screen readers. */
#cs-toolbar .cs-status { display: block; width: 10px; height: 10px; padding: 0; border-radius: 50%; font-size: 0; color: transparent; background: #4cc38a; overflow: hidden; }
#cs-toolbar .cs-status::before { display: none; }
#cs-toolbar .cs-status.is-dirty { background: #f5a623; }
#cs-toolbar .cs-status.is-error { background: #ff5a4f; }
.cs-tb-zoom { width: 48px; height: 24px; padding: 0; border: 0; border-radius: 6px; background: transparent; color: rgba(255,255,255,0.78); font-size: 11px; font-variant-numeric: tabular-nums; cursor: pointer; }
.cs-tb-zoom:hover { color: #fff; background: rgba(255,255,255,0.1); }
@media (max-height: 640px) {
    #cs-toolbar { gap: 4px; }
    #cs-toolbar .cs-dk { height: 36px; }
    #cs-toolbar .cs-orb { width: 44px; height: 44px; }
}

/* Making room on the toolbar's side */
#cs-blocks-pill { position: fixed; z-index: 31; }
body.cs-tb-left #cs-prev { left: 92px; }
body.cs-tb-right #cs-next { right: 92px; }
body.cs-tb-left #cs-blk-acts { left: 96px; }
body.cs-tb-right #cs-inspector { right: auto; left: 16px; }
body.cs-tb-right .cs-sq[data-tip]:hover::after { left: auto; right: calc(100% + 10px); }
body.cs-previewing #cs-toolbar, body.cs-previewing #cs-blocks-pill { visibility: hidden; }

/* Popovers are placed beside the toolbar by script; these keep tall ones inside the window. */
#cs-widgets, #cs-layers, #cs-pages, #cs-project, #cs-helppop, #cs-guides-pop, #cs-devices-pop, #cs-menu { max-height: calc(100vh - 32px); }
#cs-project { height: auto; }
.cs-proj-body { min-height: 0; }
#cs-guides-pop { overflow-y: auto; }
"#;
