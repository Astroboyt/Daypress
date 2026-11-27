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
    } = node.kind
    else {
        return None;
    };
    let desktop = design_width.max(1) as f32;

    let mut out = node.clone();
    resolve_canvas_styles(&mut out.styles, desktop, mobile_stack);
    for child in &mut out.children {
        resolve_child_styles(&mut child.styles, desktop, mobile_stack);
    }
    Some(out)
}

fn resolve_canvas_styles(s: &mut StyleProperties, desktop: f32, mobile_stack: bool) {
    s.position.get_or_insert_with(|| "relative".to_string());
    s.width.get_or_insert_with(|| "100%".to_string());
    s.max_width
        .get_or_insert_with(|| format!("{}px", desktop as u32));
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
        &mut s.width,
        &mut s.height,
    ] {
        if let Some(px) = v.as_deref().and_then(parse_px) {
            *v = Some(format!("{}cqw", fmt_num(px / design * 100.0)));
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
                mobile_stack: false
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
        assert_eq!(s.max_width.as_deref(), Some("1200px"));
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
}
