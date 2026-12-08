//! Canvas Studio: a standalone, Readymag-style freeform page editor (`/d-admin/canvas`).
//!
//! It is a separate editor from DayStudio. A page is one artboard (a `Canvas` node): widgets are
//! placed by hand, and desktop, tablet and mobile each get their own arrangement. The editor
//! works on the same layout JSON DayStudio saves, through `/wp-json/daypress/v1/layout/{id}`,
//! and `daypress-ast` `render/canvas.rs` turns it into the public page.

mod markup;
mod markup_panels;
mod script_blocks;
mod script_core;
mod script_dock;
mod script_extras;
mod script_guides;
mod script_help;
mod script_inspector;
mod script_interact;
mod script_interactions;
mod script_keys;
mod script_layers;
mod script_motion;
mod script_notes;
mod script_pages;
mod script_preset_lib;
mod script_presets;
mod script_preview;
mod script_project;
mod script_render;
mod script_toolbar;
mod script_tools;
mod start;
mod styles;
mod styles_extras;
mod styles_light;
mod styles_more;
mod styles_panels;
mod styles_preview;
mod styles_toolbar;

use crate::models::{DaypressPostResponse, DaypressSettingsResponse};
use crate::templates::utils::escape_html;

pub use start::render_canvas_studio_start;

/// The current admin's REST nonce, for `X-WP-Nonce` on editor requests.
pub(crate) fn rest_nonce() -> String {
    crate::auth::current_admin()
        .map(|a| a.nonce)
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

/// Up to two initials of the signed-in admin, for the page menu button.
fn admin_initials() -> String {
    let name = crate::auth::current_admin()
        .map(|a| {
            if a.display_name.trim().is_empty() {
                a.username
            } else {
                a.display_name
            }
        })
        .unwrap_or_default();
    let initials: String = name
        .split_whitespace()
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    if initials.is_empty() {
        "D".to_string()
    } else {
        initials
    }
}

/// JSON that is safe to embed inside a `<script>` element.
pub(crate) fn script_json(value: &serde_json::Value) -> String {
    value
        .to_string()
        .replace("</", "<\\/")
        .replace("<!--", "<\\!--")
}

/// Renders the editor for `post`. `layout_json` is the stored layout, if the page has one.
pub fn render_canvas_studio(
    settings: &DaypressSettingsResponse,
    post: &DaypressPostResponse,
    layout_json: Option<&str>,
    pages: serde_json::Value,
    forms: serde_json::Value,
) -> String {
    let layout = layout_json
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
        .unwrap_or(serde_json::Value::Null);
    let boot = serde_json::json!({
        "postId": post.id,
        "postType": post.post_type,
        "title": post.title.rendered,
        "slug": post.slug,
        "status": post.status,
        "link": post.link,
        "nonce": rest_nonce(),
        "initials": admin_initials(),
        "author": crate::auth::current_admin().map(|a| if a.display_name.trim().is_empty() { a.username } else { a.display_name }).unwrap_or_default(),
        "description": post.seo_description,
        "password": post.password,
        "template": post.template,
        "siteUrl": settings.url,
        "layout": layout,
        "pages": pages,
        "forms": forms,
        "googleFonts": daypress_ast::render::css::GOOGLE_FONT_FAMILIES,
        "transitions": daypress_ast::render::canvas::CANVAS_TRANSITIONS,
    });
    let scripts = [
        script_core::JS_CORE,
        script_render::JS_RENDER,
        script_interact::JS_INTERACT,
        script_inspector::JS_INSPECTOR,
        script_tools::JS_TOOLS,
        script_extras::JS_EXTRAS,
        script_motion::JS_MOTION,
        script_interactions::JS_INTERACTIONS,
        script_dock::JS_DOCK,
        script_toolbar::JS_TOOLBAR,
        script_project::JS_PROJECT,
        script_layers::JS_LAYERS,
        script_pages::JS_PAGES,
        script_guides::JS_GUIDES,
        script_preset_lib::JS_PRESET_LIB,
        script_presets::JS_PRESETS,
        script_notes::JS_NOTES,
        script_preview::JS_PREVIEW,
        script_blocks::JS_BLOCKS,
        script_help::JS_HELP,
        script_keys::JS_KEYS,
    ]
    .concat();
    let title = escape_html(&post.title.rendered);
    let site = escape_html(&settings.title);
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · Canvas Studio · {site}</title>
<style>{css}{css_panels}{css_light}{css_more}{css_preview}{css_toolbar}{css_extras}{css_skins}</style>
</head>
<body>
{markup}{panels}
<script>window.__CS_BOOT__ = {boot};</script>
<script>{scripts}</script>
</body>
</html>"#,
        css = styles::CSS,
        css_panels = styles_panels::CSS_PANELS,
        css_light = styles_light::CSS_LIGHT,
        css_more = styles_more::CSS_MORE,
        css_preview = styles_preview::CSS_PREVIEW,
        css_toolbar = styles_toolbar::CSS_TOOLBAR,
        css_extras = styles_extras::CSS_EXTRAS,
        css_skins = daypress_ast::render::canvas::FORM_SKIN_CSS,
        markup = markup::MARKUP,
        panels = markup_panels::MARKUP_PANELS,
        boot = script_json(&boot),
    )
}
