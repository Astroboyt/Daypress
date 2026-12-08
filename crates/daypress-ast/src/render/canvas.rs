//! Freeform `Canvas` sections: turns authored pixel frames into fluid CSS.
//!
//! A Canvas is authored like an artboard. Each direct child stores its frame in px
//! (`styles.left` / `top` / `width` / `height`, plus `right` / `bottom`), measured against the
//! design width of the breakpoint it is on: `design_width` (default 1200) for desktop, 768 for the
//! `tablet` layer and 375 for the `mobile` layer. The canvas height is `styles.height` on the same
//! scale.
//!
//! At render time [`resolve_canvas`] rewrites those px values into container query units (`cqw`,
//! 1% of the canvas width), and the canvas height into an `aspect-ratio`. The artboard and
//! everything on it therefore scale together between breakpoints instead of breaking, and a child
//! with no tablet or mobile frame keeps its desktop frame scaled down to fit.
//!
//! Non-px values (`%`, `auto`, `calc(..)`) are left as they are. The public page needs no
//! JavaScript.

use crate::schema::{DaypressNode, NodeKind, StyleProperties};

/// Design width of the tablet frame layer, matching the DayStudio breakpoint switcher.
pub const CANVAS_TABLET_WIDTH: u32 = 768;
/// Design width of the mobile frame layer, matching the DayStudio breakpoint switcher.
pub const CANVAS_MOBILE_WIDTH: u32 = 375;
/// Gap between children when a canvas stacks on mobile.
const MOBILE_STACK_GAP: &str = "20px";

/// Returns a copy of `node` with its Canvas frames resolved into fluid CSS, or `None` when the
/// node is not a Canvas. Only the canvas itself and its direct children are rewritten; deeper
/// descendants render normally inside their positioned parent.
pub(crate) fn resolve_canvas(node: &DaypressNode) -> Option<DaypressNode> {
    let NodeKind::Canvas {
        design_width,
        mobile_stack,
        ..
    } = node.kind
    else {
        return None;
    };
    let desktop = design_width.max(1) as f32;

    let mut out = node.clone();
    resolve_canvas_styles(&mut out.styles, desktop, mobile_stack);
    out.children = std::mem::take(&mut out.children)
        .into_iter()
        .map(|mut child| {
            let pin = read_pin(&child.styles, desktop);
            // On a stacked mobile page a fixed element joins the column like the rest, unless it
            // has its own mobile position (a menu or popup laid out for phones): then it keeps it.
            let own_mobile =
                matches!(pin, Some(Pin::Fixed { .. }))
                    && child.styles.mobile.as_deref().is_some_and(|m| {
                        m.left.is_some() && (m.top.is_some() || m.bottom.is_some())
                    });
            resolve_child_styles(&mut child.styles, desktop, mobile_stack && !own_mobile);
            // Forms, embeds and maps get their frame first; a pin then applies to the frame.
            let child = if needs_frame(&child.kind) {
                frame_wrap(child)
            } else {
                child
            };
            match pin {
                Some(Pin::Fixed { bottom }) => {
                    let mut child = child;
                    pin_fixed(&mut child.styles, bottom);
                    child
                }
                Some(Pin::Sticky { top }) => sticky_wrap(child, top),
                None => child,
            }
        })
        .collect();
    Some(out)
}

/// How a canvas child behaves when the page scrolls, from its `data-cs-pin` attribute.
#[derive(Debug, PartialEq)]
enum Pin {
    /// Stays on screen. `bottom` (cqw) anchors it to the bottom edge; otherwise its top is the
    /// distance from the top of the screen.
    Fixed { bottom: Option<String> },
    /// Scrolls with the page until it reaches `top` (cqw) from the top of the screen, then
    /// stays there until the end of the canvas.
    Sticky { top: String },
}

fn data_attr<'a>(s: &'a StyleProperties, name: &str) -> Option<&'a str> {
    s.data_attributes
        .as_ref()?
        .get(name)
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
}

fn read_pin(s: &StyleProperties, desktop: f32) -> Option<Pin> {
    let offset = data_attr(s, "data-cs-pin-offset")
        .and_then(parse_px)
        .unwrap_or(0.0)
        .clamp(-10_000.0, 10_000.0);
    let cqw = format!("{}cqw", fmt_num(offset / desktop * 100.0));
    match data_attr(s, "data-cs-pin")? {
        "fixed-top" | "fixed" => Some(Pin::Fixed { bottom: None }),
        "fixed-bottom" => Some(Pin::Fixed { bottom: Some(cqw) }),
        "sticky" => Some(Pin::Sticky { top: cqw }),
        _ => None,
    }
}

/// A fixed element is placed against the screen. Its left edge is shifted by the canvas's own
/// offset (`50% - 50cqw` while the canvas is centred), so it lines up with the artboard on
/// screens wider than the design width.
fn pin_fixed(s: &mut StyleProperties, bottom: Option<String>) {
    s.position = Some("fixed".to_string());
    let place = |layer: &mut StyleProperties| {
        if let Some(left) = layer.left.as_deref().filter(|l| l.ends_with("cqw")) {
            layer.left = Some(format!("calc(50% - 50cqw + {left})"));
        }
        if bottom.is_some() && layer.top.is_some() {
            layer.top = Some("auto".to_string());
        }
    };
    if let Some(t) = s.tablet.as_deref_mut() {
        place(t);
    }
    if let Some(m) = s.mobile.as_deref_mut() {
        place(m);
    }
    place(s);
    if let Some(b) = bottom {
        s.top = Some("auto".to_string());
        s.bottom = Some(b);
    }
    s.z_index.get_or_insert_with(|| "20".to_string());
}

/// Widgets whose markup is replaced or sized on its own (forms the server fills in, embed code,
/// maps) sit in a positioned frame, and fill it.
fn needs_frame(kind: &NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Form { .. }
            | NodeKind::NativeForm { .. }
            | NodeKind::CustomHtml { .. }
            | NodeKind::Map { .. }
    )
}

/// Properties that place a child on the canvas, as opposed to how it looks.
const PLACEMENT: &[&str] = &[
    "position",
    "left",
    "top",
    "right",
    "bottom",
    "width",
    "max_width",
    "z_index",
    "hide",
];
/// Placement plus the box itself: what a frame wrapper takes from a sized widget.
const FRAME: &[&str] = &[
    "position",
    "left",
    "top",
    "right",
    "bottom",
    "width",
    "max_width",
    "z_index",
    "hide",
    "height",
    "aspect_ratio",
    "transform",
];

/// A form's frame also takes its type, colours and `custom_css` (form style variables).
const FORM_FRAME: &[&str] = &[
    "position",
    "left",
    "top",
    "right",
    "bottom",
    "width",
    "max_width",
    "z_index",
    "hide",
    "height",
    "aspect_ratio",
    "transform",
    "font_family",
    "font_size",
    "line_height",
    "letter_spacing",
    "text_color",
    "custom_css",
];

/// Moves the named properties (and the `hide_*` flags for `"hide"`) from `from` into `to`.
fn move_props(from: &mut StyleProperties, to: &mut StyleProperties, keys: &[&str]) {
    macro_rules! mv {
        ($($f:ident),*) => {$(
            if keys.contains(&stringify!($f)) && from.$f.is_some() {
                to.$f = from.$f.take();
            }
        )*};
    }
    mv!(
        position,
        left,
        top,
        right,
        bottom,
        width,
        max_width,
        z_index,
        height,
        aspect_ratio,
        transform,
        font_family,
        font_size,
        line_height,
        letter_spacing,
        text_color,
        custom_css
    );
    if keys.contains(&"hide") {
        to.hide_desktop = from.hide_desktop.take();
        to.hide_tablet = from.hide_tablet.take();
        to.hide_mobile = from.hide_mobile.take();
    }
}

/// Splits `child` into a wrapper holding `keys` (per breakpoint) and the child holding the rest.
fn split(child: &mut DaypressNode, suffix: &str, keys: &[&str]) -> DaypressNode {
    let mut outer = StyleProperties::default();
    move_props(&mut child.styles, &mut outer, keys);
    for (from, to) in [
        (&mut child.styles.tablet, &mut outer.tablet),
        (&mut child.styles.mobile, &mut outer.mobile),
    ] {
        if let Some(layer) = from.as_deref_mut() {
            let mut moved = StyleProperties::default();
            move_props(layer, &mut moved, keys);
            if moved != StyleProperties::default() {
                *to = Some(Box::new(moved));
            }
        }
    }
    outer.custom_classes = Some("dp-canvas-frame".to_string());
    DaypressNode {
        id: format!("{}-{suffix}", child.id),
        kind: NodeKind::Container,
        styles: outer,
        children: Vec::new(),
    }
}

/// A sticky element: the wrapper runs from the element's place to the end of the canvas, and
/// the element sticks inside it, so it stays on screen until the canvas scrolls away.
fn sticky_wrap(mut child: DaypressNode, top: String) -> DaypressNode {
    let mut outer = split(&mut child, "pin", PLACEMENT);
    outer.styles.bottom = Some("0".to_string());
    child.styles.position = Some("sticky".to_string());
    child.styles.top = Some(top);
    child.styles.width = Some("100%".to_string());
    outer.children.push(child);
    outer
}

/// A positioned frame around a widget that fills it. Animation attributes move to the frame,
/// since forms and embed code don't carry the widget's own attributes.
fn frame_wrap(mut child: DaypressNode) -> DaypressNode {
    // The server replaces a form's markup with the FormStudio form, which keeps none of the
    // node's own styles: its type, colours and form style live on the frame instead.
    let is_form = matches!(
        child.kind,
        NodeKind::Form { .. } | NodeKind::NativeForm { .. }
    );
    let mut outer = split(
        &mut child,
        "frame",
        if is_form { FORM_FRAME } else { FRAME },
    );
    outer.styles.data_attributes = child.styles.data_attributes.take();
    child.styles.width = Some("100%".to_string());
    child.styles.height = Some("100%".to_string());
    outer.children.push(child);
    outer
}

/// Markup a canvas adds after itself: page transition styles, sizing for framed widgets, and
/// the small script that plays animations, only when the page uses them.
pub(crate) fn canvas_extras(node: &DaypressNode) -> String {
    let NodeKind::Canvas {
        transition,
        mobile_stack,
        ..
    } = &node.kind
    else {
        return String::new();
    };
    let mut out = String::new();
    // In a stacked mobile column a hidden element takes no space until it is shown.
    if *mobile_stack && any_attr(&node.children, "data-cs-start") {
        out.push_str("<style>@media (max-width: 767px){.dp-canvas [data-cs-start=\"hidden\"]:not(.dp-alt){display:none!important}}</style>\n");
    }
    if let Some(css) = transition_css(transition) {
        out.push_str(&format!("<style>{css}</style>\n"));
    }
    if node
        .children
        .iter()
        .any(|c| c.styles.custom_classes.as_deref() == Some("dp-canvas-frame"))
    {
        out.push_str(FRAME_CSS);
    }
    if any_motion(&node.children) {
        out.push_str(MOTION_RUNTIME);
    }
    if any_list(&node.children) {
        out.push_str("<style>.dp-canvas ul,.dp-canvas ol{margin:0;padding-left:1.25em}.dp-canvas li{margin:0}</style>\n");
    }
    if any_attr(&node.children, "data-cs-form-skin") {
        out.push_str(&format!("<style>{FORM_SKIN_CSS}</style>\n"));
    }
    if any_attr(&node.children, "data-cs-click")
        || any_attr(&node.children, "data-cs-start")
        || any_attr(&node.children, "data-cs-fill")
    {
        out.push_str(UI_RUNTIME);
    }
    out
}

/// Whether a text child holds a list, which then gets an indent so its markers stay inside.
fn any_list(nodes: &[DaypressNode]) -> bool {
    nodes.iter().any(|n| {
        matches!(&n.kind, NodeKind::Text { content_html, .. } if content_html.contains("<ul") || content_html.contains("<ol"))
            || any_list(&n.children)
    })
}

fn any_attr(nodes: &[DaypressNode], name: &str) -> bool {
    nodes
        .iter()
        .any(|n| data_attr(&n.styles, name).is_some() || any_attr(&n.children, name))
}

/// Form styles for `data-cs-form-skin` (`pill`, `inline`, `underline`, `boxed`, `soft`). They
/// style both the placeholder form and the FormStudio form the server puts in its place, so
/// they override that form's inline styles. Colours come from `--cs-*` variables set on the
/// frame. Canvas Studio uses the same rules for its preview.
pub const FORM_SKIN_CSS: &str = r#"[data-cs-form-skin]{--cs-accent:#16171b;--cs-on-accent:#fff;--cs-field:#fff;--cs-field-ink:#16171b;--cs-ink:#16171b;--cs-line:rgba(22,23,27,.22);--cs-r:999px}
[data-cs-form-skin] .dp-native-form-card{background:var(--cs-card,none)!important;border:0!important;padding:var(--cs-pad,0)!important;margin:0!important;border-radius:var(--cs-card-r,0)!important;box-shadow:none!important;color:var(--cs-ink)!important}
[data-cs-form-skin] form{background:none!important;border:0!important;padding:0!important;margin:0!important;box-shadow:none!important;color:var(--cs-ink)!important}
[data-cs-form-skin] h3{margin:0 0 .8em!important;font:inherit!important;font-size:1.3em!important;font-weight:600!important;color:var(--cs-ink)!important}
[data-cs-form-title=hide] h3{display:none!important}
[data-cs-form-skin] label{color:var(--cs-ink)!important;font-size:.85em!important;font-weight:500!important}
[data-cs-form-labels=hide] .dp-form-field-wrap>label:first-child{position:absolute!important;width:1px!important;height:1px!important;overflow:hidden!important;clip:rect(0 0 0 0)!important;white-space:nowrap!important}
[data-cs-form-skin] .dp-form-field-wrap{margin:0 0 .7em!important}
[data-cs-form-skin] input:not([type=checkbox]):not([type=radio]):not([type=hidden]),[data-cs-form-skin] textarea,[data-cs-form-skin] select{display:block;width:100%!important;box-sizing:border-box!important;margin:0!important;padding:.8em 1.15em!important;font:inherit!important;color:var(--cs-field-ink)!important;background:var(--cs-field)!important;border:1px solid var(--cs-line)!important;border-radius:var(--cs-r)!important;outline:none}
[data-cs-form-skin] textarea{border-radius:min(var(--cs-r),18px)!important;min-height:6em}
[data-cs-form-skin] input::placeholder,[data-cs-form-skin] textarea::placeholder{color:var(--cs-field-ink)!important;opacity:.5}
[data-cs-form-skin] button[type=submit]{display:inline-block;padding:.85em 1.7em!important;font:inherit!important;font-weight:600!important;color:var(--cs-on-accent)!important;background:var(--cs-accent)!important;border:0!important;border-radius:var(--cs-r)!important;cursor:pointer;transition:filter .2s}
[data-cs-form-skin] button[type=submit]:hover{filter:brightness(1.12)}
[data-cs-form-skin=pill] button[type=submit]{width:100%}
[data-cs-form-skin=inline] form{display:flex!important;flex-wrap:wrap;gap:.6em;align-items:flex-end}
[data-cs-form-skin=inline] form>div:has(.dp-form-field-wrap){display:flex!important;flex-wrap:wrap!important;gap:.6em!important;flex:1 1 14em}
[data-cs-form-skin=inline] .dp-form-field-wrap{flex:1 1 9em!important;width:auto!important;margin:0!important}
[data-cs-form-skin=inline] button[type=submit]{flex:none}
[data-cs-form-skin=inline] textarea{min-height:0;height:auto;resize:none}
[data-cs-form-skin=inline] [id^=dp-form-status]{flex-basis:100%}
[data-cs-form-skin=underline] input:not([type=checkbox]):not([type=radio]):not([type=hidden]),[data-cs-form-skin=underline] textarea,[data-cs-form-skin=underline] select{padding:.6em 0!important;background:transparent!important;border:0!important;border-bottom:1.5px solid var(--cs-line)!important;border-radius:0!important}
[data-cs-form-skin=underline] button[type=submit]{padding:.6em 0!important;color:var(--cs-accent)!important;background:none!important;border-radius:0!important;border-bottom:1.5px solid var(--cs-accent)!important}
[data-cs-form-skin=boxed] input:not([type=checkbox]):not([type=radio]):not([type=hidden]),[data-cs-form-skin=boxed] textarea,[data-cs-form-skin=boxed] select,[data-cs-form-skin=boxed] button[type=submit]{border-radius:0!important}
[data-cs-form-skin=boxed] input:not([type=checkbox]):not([type=radio]):not([type=hidden]),[data-cs-form-skin=boxed] textarea{border:1.5px solid var(--cs-ink)!important}
[data-cs-form-skin=soft] input:not([type=checkbox]):not([type=radio]):not([type=hidden]),[data-cs-form-skin=soft] textarea,[data-cs-form-skin=soft] select{border-color:transparent!important;border-radius:14px!important}
[data-cs-form-skin=soft] button[type=submit]{border-radius:14px!important}"#;

/// Click actions and screen-filling overlays. `data-cs-click` (`show`, `hide`, `toggle`,
/// `scroll`) acts on the ids in `data-cs-target`. An element with `data-cs-start="hidden"` is
/// hidden until shown; any other target is hidden by a toggle. `data-cs-show-after` shows a
/// hidden element after that many seconds (`data-cs-once`: once per visit). Esc puts every
/// toggled element back. Without JavaScript, hidden-start elements stay hidden.
const UI_RUNTIME: &str = r##"<style>.dp-canvas [data-cs-start="hidden"]:not(.dp-alt),.dp-canvas .dp-alt:not([data-cs-start="hidden"]){opacity:0!important;visibility:hidden!important;pointer-events:none!important}
.dp-canvas [data-cs-start],.dp-canvas .dp-tg{transition:opacity .3s ease,visibility .3s}
.dp-canvas [data-cs-click]{cursor:pointer}
.dp-canvas [data-cs-fill="screen"]{position:fixed!important;left:0!important;top:0!important;right:0!important;bottom:0!important;width:auto!important;height:auto!important;max-width:none!important;aspect-ratio:auto!important;transform:none!important;z-index:40}
@media (prefers-reduced-motion: reduce){.dp-canvas [data-cs-start],.dp-canvas .dp-tg{transition:none}}</style>
<script>(function(){if(window.__dpCanvasUi)return;window.__dpCanvasUi=1;
var d=document;function el(id){return d.getElementById(id)}
function find(id){var w=el(id+"-frame")||el(id+"-pin"),e=el(id);if(e&&e.hasAttribute("data-cs-start"))return e;return w||e}
function hiddenStart(e){return e.getAttribute("data-cs-start")==="hidden"}
function shown(e){return hiddenStart(e)===e.classList.contains("dp-alt")}
function set(e,on){e.classList.add("dp-tg");e.classList.toggle("dp-alt",hiddenStart(e)?on:!on)}
d.addEventListener("click",function(ev){var l=ev.target.closest&&ev.target.closest(".dp-canvas a[href]:not([data-cs-click])");if(l&&l.getAttribute("href")!=="#"&&l.closest(".dp-alt"))Array.prototype.forEach.call(d.querySelectorAll(".dp-canvas .dp-alt"),function(e){e.classList.remove("dp-alt")});
var t=ev.target.closest&&ev.target.closest(".dp-canvas [data-cs-click]");if(!t)return;
var a=t.getAttribute("data-cs-click"),ts=(t.getAttribute("data-cs-target")||"").split(/\s+/).filter(Boolean).map(find).filter(Boolean);if(!ts.length)return;
var href=t.getAttribute("href");if(!href||href==="#")ev.preventDefault();
if(a==="scroll"){ts[0].scrollIntoView({behavior:"smooth",block:"start"});return}
var on=a==="show"?true:a==="hide"?false:!shown(ts[0]);ts.forEach(function(e){set(e,on)})});
d.addEventListener("keydown",function(ev){if(ev.key==="Escape")Array.prototype.forEach.call(d.querySelectorAll(".dp-canvas .dp-alt"),function(e){e.classList.remove("dp-alt")})});
Array.prototype.forEach.call(d.querySelectorAll(".dp-canvas [data-cs-show-after]"),function(e){var k="dp-shown-"+e.id;if(e.getAttribute("data-cs-once")==="1"){try{if(sessionStorage.getItem(k))return;sessionStorage.setItem(k,"1")}catch(x){}}
setTimeout(function(){set(e,true)},Math.max(0,parseFloat(e.getAttribute("data-cs-show-after"))||0)*1000)});
})();</script>
"##;

fn any_motion(nodes: &[DaypressNode]) -> bool {
    nodes.iter().any(|n| {
        data_attr(&n.styles, "data-cs-anim").is_some()
            || data_attr(&n.styles, "data-cs-parallax").is_some()
            || any_motion(&n.children)
    })
}

/// How wide (px) a canvas grows on wide screens unless its page keeps it at the design width.
pub const CANVAS_SCALE_LIMIT: u32 = 3600;

/// Page transition names Canvas Studio offers.
pub const CANVAS_TRANSITIONS: &[&str] = &["fade", "slide-up", "slide-left", "zoom", "wipe"];

fn transition_css(name: &str) -> Option<String> {
    const EASE: &str = "0.6s cubic-bezier(0.65, 0, 0.35, 1) both";
    let pair = |out: &str, inn: &str| {
        format!(
            "::view-transition-old(root){{animation:{EASE} dp-vt-out}}\
             ::view-transition-new(root){{animation:{EASE} dp-vt-in}}\
             @keyframes dp-vt-out{{to{{{out}}}}}@keyframes dp-vt-in{{from{{{inn}}}}}"
        )
    };
    let body = match name.trim() {
        "fade" => {
            "::view-transition-old(root),::view-transition-new(root){animation-duration:0.6s}"
                .to_string()
        }
        "slide-up" => pair("translate:0 -25%;opacity:0", "translate:0 100%"),
        "slide-left" => pair("translate:-25% 0;opacity:0", "translate:100% 0"),
        "zoom" => pair("scale:0.92;opacity:0", "scale:1.08;opacity:0"),
        "wipe" => format!(
            "::view-transition-old(root){{animation:none}}\
             ::view-transition-new(root){{animation:{EASE} dp-vt-in}}\
             @keyframes dp-vt-in{{from{{clip-path:inset(100% 0 0 0)}}to{{clip-path:inset(0)}}}}"
        ),
        _ => return None,
    };
    Some(format!(
        "@view-transition{{navigation:auto}}{body}\
         @media (prefers-reduced-motion: reduce){{::view-transition-group(*),::view-transition-old(*),::view-transition-new(*){{animation:none!important}}}}"
    ))
}

const FRAME_CSS: &str = "<style>.dp-canvas-frame>*{box-sizing:border-box;max-width:100%}.dp-canvas-frame .dp-map iframe,.dp-canvas-frame>iframe{display:block;width:100%;height:100%}</style>\n";

/// Plays `data-cs-anim` reveals (on load, or on scroll into view) and `data-cs-parallax`
/// movement. A parallax element sits at its authored place when it is centred on screen (or at
/// the top of the page, if it can't be centred), and moves `speed`% faster than the page
/// (negative: slower) from there. Hidden start states apply only once this script has run, so the page reads fine
/// without JavaScript, and nothing moves for visitors who ask for reduced motion.
const MOTION_RUNTIME: &str = r#"<style>@media (prefers-reduced-motion: no-preference){
.dp-anim-on [data-cs-anim]:not(.dp-done){transition-property:opacity,translate,scale,filter,rotate!important;transition-timing-function:cubic-bezier(0.16,1,0.3,1)!important;transition-duration:var(--dp-d,800ms)!important;transition-delay:var(--dp-dl,0ms)!important}
.dp-anim-on [data-cs-anim]:not(.dp-in){opacity:0!important}
.dp-anim-on [data-cs-anim="up"]:not(.dp-in){translate:0 4cqw}
.dp-anim-on [data-cs-anim="down"]:not(.dp-in){translate:0 -4cqw}
.dp-anim-on [data-cs-anim="left"]:not(.dp-in){translate:-4cqw 0}
.dp-anim-on [data-cs-anim="right"]:not(.dp-in){translate:4cqw 0}
.dp-anim-on [data-cs-anim="zoom-in"]:not(.dp-in){scale:0.8}
.dp-anim-on [data-cs-anim="zoom-out"]:not(.dp-in){scale:1.2}
.dp-anim-on [data-cs-anim="blur"]:not(.dp-in){filter:blur(16px)!important}
.dp-anim-on [data-cs-anim="spin"]:not(.dp-in){rotate:-20deg;scale:0.9}
.dp-anim-on [data-cs-parallax]{translate:0 var(--dp-py,0px)!important}
.dp-anim-on [data-cs-parallax][data-cs-anim]:not(.dp-done){transition-property:opacity,scale,filter,rotate!important}
}</style>
<script>(function(){if(window.__dpCanvasFx)return;window.__dpCanvasFx=1;
var mq=window.matchMedia&&matchMedia("(prefers-reduced-motion: reduce)");if(mq&&mq.matches)return;
var q=function(s){return Array.prototype.slice.call(document.querySelectorAll(s))};
q(".dp-canvas").forEach(function(c){c.classList.add("dp-anim-on")});
var els=q(".dp-canvas [data-cs-anim]");
els.forEach(function(e){var d=e.dataset;e.style.setProperty("--dp-d",(parseInt(d.csDur,10)||800)+"ms");e.style.setProperty("--dp-dl",(parseInt(d.csDelay,10)||0)+"ms")});
var show=function(e){e.classList.add("dp-in");if(e.dataset.csRepeat!=="1"){clearTimeout(e.__dpT);e.__dpT=setTimeout(function(){e.classList.add("dp-done")},(parseInt(e.dataset.csDur,10)||800)+(parseInt(e.dataset.csDelay,10)||0)+60)}};
var io="IntersectionObserver" in window?new IntersectionObserver(function(es){es.forEach(function(x){var e=x.target;if(x.isIntersecting){show(e);if(e.dataset.csRepeat!=="1")io.unobserve(e)}else if(e.dataset.csRepeat==="1")e.classList.remove("dp-in")})},{threshold:0.15}):null;
requestAnimationFrame(function(){requestAnimationFrame(function(){els.forEach(function(e){if(e.dataset.csTrigger==="load"||!io)show(e);else io.observe(e)})})});
var px=q(".dp-canvas [data-cs-parallax]");if(!px.length)return;
var busy=false;function upd(){busy=false;var h=innerHeight,y=scrollY;px.forEach(function(e){var s=parseFloat(e.dataset.csParallax)||0,r=e.getBoundingClientRect(),py=parseFloat(e.style.getPropertyValue("--dp-py"))||0,c=r.top-py+y+r.height/2,zero=Math.max(0,c-h/2);e.style.setProperty("--dp-py",(-(y-zero)*s/100).toFixed(1)+"px")})}
addEventListener("scroll",function(){if(!busy){busy=true;requestAnimationFrame(upd)}},{passive:true});addEventListener("resize",upd);upd();
})();</script>
"#;

fn resolve_canvas_styles(s: &mut StyleProperties, desktop: f32, mobile_stack: bool) {
    s.position.get_or_insert_with(|| "relative".to_string());
    s.width.get_or_insert_with(|| "100%".to_string());
    // By default the page grows with the window, like the editor shows it, up to a limit;
    // a max width at the design width keeps it centred, with its background to the edges.
    let max = s
        .max_width
        .get_or_insert_with(|| format!("{}px", CANVAS_SCALE_LIMIT.max(desktop as u32)))
        .clone();
    let centred = max
        .trim_end_matches("px")
        .trim()
        .parse::<f32>()
        .is_ok_and(|v| v <= desktop);
    if centred {
        if let Some(bg) = s.background_color.clone() {
            s.box_shadow
                .get_or_insert_with(|| format!("0 0 0 100vmax {bg}"));
            let css = s.custom_css.get_or_insert_with(String::new);
            if !css.contains('{') && !css.contains("clip-path") {
                if !css.trim().is_empty() && !css.trim_end().ends_with(';') {
                    css.push(';');
                }
                css.push_str(" clip-path: inset(0 -100vmax)");
            }
        }
    }
    if s.margin.is_none() && s.margin_left.is_none() && s.margin_right.is_none() {
        s.margin_left = Some("auto".to_string());
        s.margin_right = Some("auto".to_string());
    }
    s.overflow.get_or_insert_with(|| "clip".to_string());
    height_to_aspect_ratio(s, desktop);

    if let Some(t) = s.tablet.as_deref_mut() {
        height_to_aspect_ratio(t, CANVAS_TABLET_WIDTH as f32);
    }
    if mobile_stack {
        let m = s.mobile.get_or_insert_with(Default::default);
        m.aspect_ratio = Some("auto".to_string());
        m.height = Some("auto".to_string());
        m.display = Some("flex".to_string());
        m.flex_direction = Some("column".to_string());
        m.align_items
            .get_or_insert_with(|| "flex-start".to_string());
        m.gap.get_or_insert_with(|| MOBILE_STACK_GAP.to_string());
        for v in [
            &mut m.padding_top,
            &mut m.padding_right,
            &mut m.padding_bottom,
            &mut m.padding_left,
        ] {
            v.get_or_insert_with(|| MOBILE_STACK_GAP.to_string());
        }
    } else if let Some(m) = s.mobile.as_deref_mut() {
        height_to_aspect_ratio(m, CANVAS_MOBILE_WIDTH as f32);
    }
}

/// A px canvas height becomes `aspect-ratio: <design width> / <height>`, so the artboard keeps
/// its proportions at any width. Other height values stay as authored.
fn height_to_aspect_ratio(s: &mut StyleProperties, design: f32) {
    let Some(h) = s.height.as_deref().and_then(parse_px).filter(|h| *h > 0.0) else {
        return;
    };
    s.aspect_ratio = Some(format!("{} / {}", fmt_num(design), fmt_num(h)));
    s.height = None;
}

fn resolve_child_styles(s: &mut StyleProperties, desktop: f32, mobile_stack: bool) {
    s.position = Some("absolute".to_string());
    // Sized boxes (images, shapes) keep their proportions when stacked on mobile.
    let desktop_ratio = match (
        s.width.as_deref().and_then(parse_px),
        s.height.as_deref().and_then(parse_px),
    ) {
        (Some(w), Some(h)) if w > 0.0 && h > 0.0 => {
            Some(format!("{} / {}", fmt_num(w), fmt_num(h)))
        }
        _ => None,
    };
    let desktop_font = s
        .font_size
        .as_deref()
        .or(s.typography.as_ref().and_then(|t| t.font_size.as_deref()))
        .and_then(parse_px);
    let desktop_tracking = s.letter_spacing.as_deref().and_then(parse_px);
    frame_to_cqw(s, desktop);
    if let Some(t) = s.tablet.as_deref_mut() {
        frame_to_cqw(t, CANVAS_TABLET_WIDTH as f32);
    }
    if mobile_stack {
        // Frames are ignored on mobile: the child joins a single-column flow.
        let m = s.mobile.get_or_insert_with(Default::default);
        m.position = Some("relative".to_string());
        for v in [&mut m.top, &mut m.right, &mut m.bottom, &mut m.left] {
            *v = Some("auto".to_string());
        }
        m.max_width = Some("100%".to_string());
        m.height = Some("auto".to_string());
        match desktop_ratio {
            Some(ratio) => {
                m.width = Some("100%".to_string());
                m.aspect_ratio = Some(ratio);
            }
            None => m.width = Some("auto".to_string()),
        }
        m.transform = Some("none".to_string());
        // Text keeps a readable size in the column rather than shrinking with the width.
        if let Some(fs) = desktop_font.filter(|fs| *fs > 0.0) {
            let mobile_fs = stack_font_px(fs);
            if m.font_size.is_none() {
                m.font_size = Some(format!("{}px", fmt_num(mobile_fs)));
            }
            if let (None, Some(ls)) = (&m.letter_spacing, desktop_tracking) {
                m.letter_spacing = Some(format!("{}px", fmt_num(ls * mobile_fs / fs)));
            }
        }
    } else if let Some(m) = s.mobile.as_deref_mut() {
        frame_to_cqw(m, CANVAS_MOBILE_WIDTH as f32);
    }
}

/// Font size on a stacked mobile column for a desktop size: at most 16px for body text, and at
/// least half the desktop size for display type. Canvas Studio uses the same rule.
fn stack_font_px(desktop: f32) -> f32 {
    (desktop.min(16.0)).max(desktop * 0.5)
}

fn frame_to_cqw(s: &mut StyleProperties, design: f32) {
    if let Some(t) = s.typography.as_mut() {
        if let Some(px) = t.font_size.as_deref().and_then(parse_px) {
            t.font_size = Some(format!("{}cqw", fmt_num(px / design * 100.0)));
        }
    }
    for v in [
        &mut s.font_size,
        &mut s.letter_spacing,
        &mut s.border_radius,
        &mut s.left,
        &mut s.top,
        &mut s.right,
        &mut s.bottom,
    ] {
        if let Some(px) = v.as_deref().and_then(parse_px) {
            *v = Some(format!("{}cqw", fmt_num(px / design * 100.0)));
        }
    }
    // A hairline (a line drawn 1 to 3 px thick) keeps at least 1px on small screens.
    for v in [&mut s.width, &mut s.height] {
        if let Some(px) = v.as_deref().and_then(parse_px) {
            let cqw = format!("{}cqw", fmt_num(px / design * 100.0));
            *v = Some(if px > 0.0 && px <= 3.0 {
                format!("max(1px, {cqw})")
            } else {
                cqw
            });
        }
    }
}

/// Parses `"120px"`, `"-8.5px"` or a bare number (`"120"`) as px.
fn parse_px(raw: &str) -> Option<f32> {
    let t = raw.trim();
    let n = t.strip_suffix("px").unwrap_or(t).trim();
    n.parse::<f32>().ok().filter(|v| v.is_finite())
}

/// Formats with at most 4 decimals and no trailing zeros (`10`, `33.3333`, `-0.5`).
fn fmt_num(v: f32) -> String {
    let s = format!("{:.4}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{compile_layout_css, render_node_to_html};
    use crate::schema::DaypressLayout;

    fn canvas_json(mobile_stack: bool) -> serde_json::Value {
        serde_json::json!({
            "id": "cv1",
            "type": "Canvas",
            "data": { "design_width": 1200, "mobile_stack": mobile_stack },
            "styles": {
                "height": "800px",
                "tablet": { "height": "1024px" },
                "mobile": { "height": "750px" }
            },
            "children": [
                {
                    "id": "h1",
                    "type": "Heading",
                    "data": { "text": "Hello", "level": 1 },
                    "styles": {
                        "left": "120px", "top": "60px", "width": "600px", "z_index": "2",
                        "tablet": { "left": "76.8px", "top": "40px" },
                        "mobile": { "left": "18.75px", "width": "337.5px" }
                    }
                },
                {
                    "id": "img1",
                    "type": "Image",
                    "data": { "src": "/a.png", "alt": "A" },
                    "styles": { "left": "50%", "top": "400px", "width": "300px", "height": "200px" }
                }
            ]
        })
    }

    fn canvas(mobile_stack: bool) -> DaypressNode {
        serde_json::from_value(canvas_json(mobile_stack)).expect("canvas json parses")
    }

    fn layout(root: DaypressNode) -> DaypressLayout {
        DaypressLayout {
            version: 1,
            root,
            global_styles: None,
        }
    }

    #[test]
    fn deserializes_with_defaults() {
        let n: DaypressNode =
            serde_json::from_value(serde_json::json!({ "id": "c", "type": "Canvas" })).unwrap();
        assert_eq!(
            n.kind,
            NodeKind::Canvas {
                design_width: 1200,
                mobile_stack: false,
                transition: String::new(),
            }
        );
    }

    #[test]
    fn round_trips_through_json() {
        let n = canvas(true);
        let back: DaypressNode = serde_json::from_value(serde_json::to_value(&n).unwrap()).unwrap();
        assert_eq!(back.kind, n.kind);
        assert_eq!(back.children.len(), 2);
    }

    #[test]
    fn non_canvas_is_untouched() {
        let n: DaypressNode =
            serde_json::from_value(serde_json::json!({ "id": "s", "type": "Section" })).unwrap();
        assert!(resolve_canvas(&n).is_none());
    }

    #[test]
    fn child_frames_become_cqw_per_breakpoint() {
        let r = resolve_canvas(&canvas(false)).unwrap();
        let h = &r.children[0].styles;
        assert_eq!(h.position.as_deref(), Some("absolute"));
        assert_eq!(h.left.as_deref(), Some("10cqw"));
        assert_eq!(h.top.as_deref(), Some("5cqw"));
        assert_eq!(h.width.as_deref(), Some("50cqw"));
        assert_eq!(h.z_index.as_deref(), Some("2"));
        let t = h.tablet.as_deref().unwrap();
        assert_eq!(t.left.as_deref(), Some("10cqw")); // 76.8 / 768
        assert_eq!(t.top.as_deref(), Some("5.2083cqw")); // 40 / 768
        let m = h.mobile.as_deref().unwrap();
        assert_eq!(m.left.as_deref(), Some("5cqw")); // 18.75 / 375
        assert_eq!(m.width.as_deref(), Some("90cqw"));

        let img = &r.children[1].styles;
        assert_eq!(img.left.as_deref(), Some("50%"), "non-px values are kept");
        assert_eq!(img.height.as_deref(), Some("16.6667cqw"));
    }

    #[test]
    fn canvas_height_becomes_aspect_ratio() {
        let r = resolve_canvas(&canvas(false)).unwrap();
        let s = &r.styles;
        assert_eq!(s.aspect_ratio.as_deref(), Some("1200 / 800"));
        assert!(s.height.is_none());
        assert_eq!(s.max_width.as_deref(), Some("3600px"));
        assert_eq!(
            s.tablet.as_deref().unwrap().aspect_ratio.as_deref(),
            Some("768 / 1024")
        );
        assert_eq!(
            s.mobile.as_deref().unwrap().aspect_ratio.as_deref(),
            Some("375 / 750")
        );
    }

    #[test]
    fn mobile_stack_overrides_frames_on_mobile() {
        let r = resolve_canvas(&canvas(true)).unwrap();
        let m = r.styles.mobile.as_deref().unwrap();
        assert_eq!(m.display.as_deref(), Some("flex"));
        assert_eq!(m.flex_direction.as_deref(), Some("column"));
        assert_eq!(m.aspect_ratio.as_deref(), Some("auto"));
        let cm = r.children[0].styles.mobile.as_deref().unwrap();
        assert_eq!(cm.position.as_deref(), Some("relative"));
        assert_eq!(cm.left.as_deref(), Some("auto"));
        assert_eq!(
            cm.width.as_deref(),
            Some("auto"),
            "text keeps its natural width"
        );
        let im = r.children[1].styles.mobile.as_deref().unwrap();
        assert_eq!(im.width.as_deref(), Some("100%"));
        assert_eq!(
            im.aspect_ratio.as_deref(),
            Some("300 / 200"),
            "boxes keep proportions"
        );
        assert_eq!(m.align_items.as_deref(), Some("flex-start"));
        assert_eq!(m.padding_left.as_deref(), Some("20px"));
    }

    #[test]
    fn renders_container_and_absolute_children() {
        let html = render_node_to_html(&canvas(false));
        assert!(html.contains("class=\"dp-canvas\""), "{html}");
        assert!(html.contains("container-type: inline-size"), "{html}");
        assert!(html.contains("aspect-ratio: 1200 / 800"), "{html}");
        assert!(html.contains("position: absolute"), "{html}");
        assert!(html.contains("left: 10cqw"), "{html}");
        assert!(!html.contains("120px"), "authored px must not leak: {html}");
        let h = html.find("id=\"h1\"").unwrap();
        let i = html.find("id=\"img1\"").unwrap();
        assert!(h < i, "DOM order follows child order");
    }

    #[test]
    fn breakpoint_css_uses_resolved_frames() {
        let css = compile_layout_css(&layout(canvas(false)));
        let tablet = css.split("@media (max-width: 1024px)").nth(1).unwrap();
        assert!(
            tablet.contains("[id=\"h1\"] { ") && tablet.contains("left: 10cqw !important"),
            "{css}"
        );
        assert!(css.contains("aspect-ratio: 768 / 1024 !important"), "{css}");
        let mobile = css.split("@media (max-width: 767px)").nth(1).unwrap();
        assert!(mobile.contains("width: 90cqw !important"), "{css}");
        assert!(!css.contains("76.8px"), "authored px must not leak: {css}");
    }

    #[test]
    fn number_formatting() {
        assert_eq!(fmt_num(10.0), "10");
        assert_eq!(fmt_num(100.0 / 3.0), "33.3333");
        assert_eq!(fmt_num(-0.00001), "0");
        assert_eq!(parse_px("120px"), Some(120.0));
        assert_eq!(parse_px(" -8.5px "), Some(-8.5));
        assert_eq!(parse_px("50%"), None);
        assert_eq!(parse_px("auto"), None);
    }

    #[test]
    fn an_image_without_a_picture_renders_a_wireframe() {
        let node: DaypressNode = serde_json::from_value(serde_json::json!({
            "id": "img1", "type": "Image", "data": { "src": "", "alt": "" },
            "styles": { "width": "400px", "height": "300px" }
        }))
        .expect("image parses");
        let html = crate::render::html::render_node_to_html(&node);
        assert!(html.contains("dp-image-empty"), "{html}");
        assert!(html.contains("<svg"), "{html}");
        assert!(!html.contains("<img"), "{html}");
        let with_src: DaypressNode = serde_json::from_value(serde_json::json!({
            "id": "img2", "type": "Image", "data": { "src": "/uploads/a.jpg", "alt": "A" }
        }))
        .expect("image parses");
        assert!(crate::render::html::render_node_to_html(&with_src).contains("<img"));
    }

    #[test]
    fn stacked_mobile_text_keeps_a_readable_size() {
        let mut child: DaypressNode = serde_json::from_value(serde_json::json!({
            "id": "t", "type": "Heading", "data": { "text": "Hi", "level": 2 },
            "styles": { "left": "0px", "top": "0px", "width": "600px", "font_size": "56px", "letter_spacing": "-1px" }
        }))
        .expect("child parses");
        resolve_child_styles(&mut child.styles, 1200.0, true);
        let m = child.styles.mobile.as_ref().expect("mobile layer");
        assert_eq!(m.font_size.as_deref(), Some("28px"));
        assert_eq!(m.letter_spacing.as_deref(), Some("-0.5px"));
        assert_eq!(stack_font_px(18.0), 16.0);
        assert_eq!(stack_font_px(12.0), 12.0);
    }

    #[test]
    fn type_and_radius_scale_with_the_canvas() {
        let mut s: StyleProperties = serde_json::from_value(serde_json::json!({
            "font_size": "60px", "letter_spacing": "-1.2px", "border_radius": "50%",
            "typography": { "font_size": "60px" },
            "tablet": { "font_size": "38.4px" }
        }))
        .unwrap();
        resolve_child_styles(&mut s, 1200.0, false);
        assert_eq!(s.font_size.as_deref(), Some("5cqw"));
        assert_eq!(
            s.typography.as_ref().and_then(|t| t.font_size.as_deref()),
            Some("5cqw")
        );
        assert_eq!(s.letter_spacing.as_deref(), Some("-0.1cqw"));
        assert_eq!(s.border_radius.as_deref(), Some("50%"));
        assert_eq!(
            s.tablet.as_ref().and_then(|t| t.font_size.as_deref()),
            Some("5cqw")
        );
    }

    fn canvas_with(child: serde_json::Value, stack: bool, transition: &str) -> DaypressNode {
        serde_json::from_value(serde_json::json!({
            "id": "cv", "type": "Canvas",
            "data": { "design_width": 1200, "mobile_stack": stack, "transition": transition },
            "styles": { "height": "2400px" },
            "children": [child]
        }))
        .expect("canvas parses")
    }

    #[test]
    fn fixed_top_sits_on_the_screen_lined_up_with_the_canvas() {
        let nav = |stack: bool| {
            canvas_with(
                serde_json::json!({
                    "id": "nav", "type": "Heading", "data": { "text": "Menu", "level": 3 },
                    "styles": { "left": "120px", "top": "24px", "width": "240px",
                                "data_attributes": { "data-cs-pin": "fixed-top" },
                                "mobile": { "left": "20px" } }
                }),
                stack,
                "",
            )
        };
        let r = resolve_canvas(&nav(false)).unwrap();
        let s = &r.children[0].styles;
        assert_eq!(s.position.as_deref(), Some("fixed"));
        assert_eq!(s.left.as_deref(), Some("calc(50% - 50cqw + 10cqw)"));
        assert_eq!(s.top.as_deref(), Some("2cqw"));
        let m = s.mobile.as_deref().unwrap();
        assert_eq!(
            m.left.as_deref(),
            Some("calc(50% - 50cqw + 5.3333cqw)"),
            "a hand-arranged mobile layout keeps its own fixed frame"
        );

        let r = resolve_canvas(&nav(true)).unwrap();
        let s = &r.children[0].styles;
        assert_eq!(
            s.position.as_deref(),
            Some("fixed"),
            "fixed on desktop and tablet"
        );
        let m = s.mobile.as_deref().unwrap();
        assert_eq!(
            m.position.as_deref(),
            Some("relative"),
            "joins the stacked column"
        );
        assert_eq!(m.left.as_deref(), Some("auto"));
    }

    #[test]
    fn fixed_bottom_anchors_to_the_bottom_edge() {
        let cv = canvas_with(
            serde_json::json!({
                "id": "b", "type": "Button", "data": { "text": "Buy", "url": "#" },
                "styles": { "left": "0px", "top": "900px", "width": "200px", "height": "56px",
                            "data_attributes": { "data-cs-pin": "fixed-bottom", "data-cs-pin-offset": "24" } }
            }),
            false,
            "",
        );
        let s = &resolve_canvas(&cv).unwrap().children[0].styles;
        assert_eq!(s.top.as_deref(), Some("auto"));
        assert_eq!(s.bottom.as_deref(), Some("2cqw"));
        assert_eq!(s.z_index.as_deref(), Some("20"));
    }

    #[test]
    fn fixed_child_with_a_phone_layout_keeps_it_on_a_stacked_page() {
        let cv = canvas_with(
            serde_json::json!({
                "id": "m", "type": "Button", "data": { "text": "Menu", "url": "#" },
                "styles": { "left": "1060px", "top": "24px", "width": "100px", "height": "44px",
                            "mobile": { "left": "283px", "top": "16px", "width": "76px", "height": "36px" },
                            "data_attributes": { "data-cs-pin": "fixed-top" } }
            }),
            true,
            "",
        );
        let r = resolve_canvas(&cv).unwrap();
        let m = r.children[0].styles.mobile.as_deref().unwrap();
        assert_ne!(m.position.as_deref(), Some("relative"));
        assert!(
            m.left.as_deref().unwrap().contains("75.4667cqw"),
            "{:?}",
            m.left
        );
        assert_eq!(m.width.as_deref(), Some("20.2667cqw"));
    }

    #[test]
    fn hairlines_keep_one_pixel_when_scaled_down() {
        let mut s = StyleProperties {
            width: Some("1120px".to_string()),
            height: Some("1px".to_string()),
            ..Default::default()
        };
        frame_to_cqw(&mut s, 1200.0);
        assert_eq!(s.height.as_deref(), Some("max(1px, 0.0833cqw)"));
        assert_eq!(s.width.as_deref(), Some("93.3333cqw"));
    }

    #[test]
    fn centred_canvas_paints_its_background_to_the_screen_edges() {
        let mut cv = canvas(false);
        cv.styles.max_width = Some("1200px".to_string());
        cv.styles.background_color = Some("#f3efe6".to_string());
        let r = resolve_canvas(&cv).unwrap();
        assert_eq!(
            r.styles.box_shadow.as_deref(),
            Some("0 0 0 100vmax #f3efe6")
        );
        assert!(r
            .styles
            .custom_css
            .as_deref()
            .unwrap()
            .contains("clip-path: inset(0 -100vmax)"));
        let mut scaled = canvas(false);
        scaled.styles.background_color = Some("#f3efe6".to_string());
        let r = resolve_canvas(&scaled).unwrap();
        assert!(r.styles.box_shadow.is_none());
    }

    #[test]
    fn pinned_form_is_framed_then_fixed_with_its_style() {
        let cv = canvas_with(
            serde_json::json!({
                "id": "f", "type": "Form", "data": { "form_id": 1 },
                "styles": { "left": "400px", "top": "350px", "width": "400px", "height": "210px", "z_index": "62",
                            "font_size": "15px", "custom_css": "--cs-accent: #d4f25a",
                            "data_attributes": { "data-cs-pin": "fixed-top", "data-cs-start": "hidden", "data-cs-form-skin": "pill" } }
            }),
            false,
            "",
        );
        let r = resolve_canvas(&cv).unwrap();
        let f = &r.children[0];
        assert_eq!(f.id, "f-frame");
        assert_eq!(f.styles.position.as_deref(), Some("fixed"));
        assert_eq!(f.styles.z_index.as_deref(), Some("62"));
        assert_eq!(f.styles.custom_css.as_deref(), Some("--cs-accent: #d4f25a"));
        assert!(f.styles.font_size.is_some());
        let attrs = f.styles.data_attributes.as_ref().unwrap();
        assert!(attrs.contains_key("data-cs-start") && attrs.contains_key("data-cs-form-skin"));
        assert_eq!(f.children[0].styles.width.as_deref(), Some("100%"));
        let html = render_node_to_html(&cv);
        assert!(html.contains("[data-cs-form-skin]"), "{html}");
        assert!(html.contains("__dpCanvasUi"), "{html}");
    }

    #[test]
    fn click_targets_load_the_interaction_runtime_only_when_used() {
        let plain = canvas_with(
            serde_json::json!({ "id": "a", "type": "Button", "data": { "text": "Go", "url": "#" }, "styles": { "left": "0px", "top": "0px", "width": "100px" } }),
            false,
            "",
        );
        assert!(!render_node_to_html(&plain).contains("__dpCanvasUi"));
        let menu = canvas_with(
            serde_json::json!({ "id": "a", "type": "Button", "data": { "text": "Menu", "url": "#" },
                "styles": { "left": "0px", "top": "0px", "width": "100px",
                            "data_attributes": { "data-cs-click": "toggle", "data-cs-target": "x y" } } }),
            false,
            "",
        );
        let html = render_node_to_html(&menu);
        assert!(html.contains("__dpCanvasUi"), "{html}");
        assert!(html.contains("data-cs-target=\"x y\""), "{html}");
    }

    #[test]
    fn sticky_child_gets_a_wrapper_running_to_the_canvas_end() {
        let cv = canvas_with(
            serde_json::json!({
                "id": "s", "type": "Heading", "data": { "text": "Chapter", "level": 2 },
                "styles": { "left": "60px", "top": "300px", "width": "600px", "text_color": "#111",
                            "hide_tablet": true,
                            "data_attributes": { "data-cs-pin": "sticky", "data-cs-pin-offset": "12", "data-cs-anim": "up" } }
            }),
            false,
            "",
        );
        let r = resolve_canvas(&cv).unwrap();
        let w = &r.children[0];
        assert_eq!(w.id, "s-pin");
        assert_eq!(w.styles.position.as_deref(), Some("absolute"));
        assert_eq!(w.styles.top.as_deref(), Some("25cqw"));
        assert_eq!(w.styles.bottom.as_deref(), Some("0"));
        assert_eq!(w.styles.width.as_deref(), Some("50cqw"));
        assert_eq!(w.styles.hide_tablet, Some(true));
        let inner = &w.children[0];
        assert_eq!(inner.id, "s");
        assert_eq!(inner.styles.position.as_deref(), Some("sticky"));
        assert_eq!(inner.styles.top.as_deref(), Some("1cqw"));
        assert_eq!(inner.styles.text_color.as_deref(), Some("#111"));
        assert!(inner
            .styles
            .data_attributes
            .as_ref()
            .unwrap()
            .contains_key("data-cs-anim"));
        let html = render_node_to_html(&cv);
        assert!(html.contains("dp-canvas-frame"), "{html}");
        assert!(html.contains("position: sticky"), "{html}");
    }

    #[test]
    fn forms_and_embeds_fill_a_positioned_frame() {
        let cv = canvas_with(
            serde_json::json!({
                "id": "e", "type": "CustomHtml", "data": { "raw": "<iframe src=\"https://example.com\"></iframe>" },
                "styles": { "left": "0px", "top": "0px", "width": "600px", "height": "300px", "transform": "rotate(5deg)",
                            "data_attributes": { "data-cs-anim": "fade" } }
            }),
            true,
            "",
        );
        let r = resolve_canvas(&cv).unwrap();
        let w = &r.children[0];
        assert_eq!(w.id, "e-frame");
        assert_eq!(w.styles.height.as_deref(), Some("25cqw"));
        assert_eq!(w.styles.transform.as_deref(), Some("rotate(5deg)"));
        assert!(
            w.styles.data_attributes.is_some(),
            "animation moves to the frame"
        );
        let wm = w.styles.mobile.as_deref().unwrap();
        assert_eq!(
            wm.position.as_deref(),
            Some("relative"),
            "frame joins the stacked column"
        );
        assert_eq!(wm.aspect_ratio.as_deref(), Some("600 / 300"));
        let inner = &w.children[0];
        assert_eq!(inner.styles.width.as_deref(), Some("100%"));
        assert_eq!(inner.styles.height.as_deref(), Some("100%"));
        assert!(inner.styles.position.is_none());
        let html = render_node_to_html(&cv);
        assert!(
            html.contains(".dp-canvas-frame>"),
            "frame css is added: {html}"
        );
        assert!(
            html.contains("__dpCanvasFx"),
            "motion runtime is added: {html}"
        );
    }

    #[test]
    fn motion_runtime_and_transitions_only_when_used() {
        let plain = canvas_with(
            serde_json::json!({ "id": "t", "type": "Heading", "data": { "text": "x", "level": 2 }, "styles": {} }),
            false,
            "",
        );
        let html = render_node_to_html(&plain);
        assert!(!html.contains("<script"), "{html}");
        assert!(!html.contains("view-transition"), "{html}");
        let moving = canvas_with(
            serde_json::json!({ "id": "t", "type": "Heading", "data": { "text": "x", "level": 2 },
            "styles": { "data_attributes": { "data-cs-parallax": "30" } } }),
            false,
            "zoom",
        );
        let html = render_node_to_html(&moving);
        assert!(html.contains("__dpCanvasFx"), "{html}");
        assert!(html.contains("data-cs-parallax=\"30\""), "{html}");
        assert!(html.contains("@view-transition{navigation:auto}"), "{html}");
        assert!(html.contains("dp-vt-in"), "{html}");
        let odd = canvas_with(
            serde_json::json!({ "id": "t", "type": "Heading", "data": { "text": "x", "level": 2 }, "styles": {} }),
            false,
            "}</style><script>",
        );
        assert!(
            !render_node_to_html(&odd).contains("view-transition"),
            "unknown names are ignored"
        );
        for t in CANVAS_TRANSITIONS {
            assert!(transition_css(t).is_some(), "{t}");
        }
    }

    #[test]
    fn transition_round_trips_and_is_omitted_when_empty() {
        let v = serde_json::to_value(canvas_with(
            serde_json::json!({ "id": "t", "type": "Spacer", "styles": {} }),
            false,
            "fade",
        ))
        .unwrap();
        assert_eq!(v["data"]["transition"], "fade");
        let v = serde_json::to_value(canvas_with(
            serde_json::json!({ "id": "t", "type": "Spacer", "styles": {} }),
            false,
            "",
        ))
        .unwrap();
        assert!(v["data"].get("transition").is_none());
    }
}
