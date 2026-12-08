//! Canvas Studio: the standalone freeform page editor at `/d-admin/canvas`.
//!
//! It is separate from DayStudio. A page edited here is one freeform `Canvas` artboard, saved
//! through the same `/wp-json/daypress/v1/layout/{id}` endpoint and published like any page.

use crate::auth::OptionalAuthUser;
use crate::db::Database;
use crate::templates;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{Html, IntoResponse},
};

use super::AdminEditQueryParams;

pub async fn handle_admin_canvas(
    State(db): State<Database>,
    Query(params): Query<AdminEditQueryParams>,
    OptionalAuthUser(auth_user): OptionalAuthUser,
) -> impl IntoResponse {
    let settings = db.get_settings().unwrap_or_default();
    let Some(id) = params.id.or(params.post).or(params.post_id) else {
        let pages: Vec<_> = db
            .get_posts("page", Some("any"), None, 200)
            .unwrap_or_default()
            .into_iter()
            .filter(|p| {
                auth_user
                    .as_ref()
                    .is_some_and(|u| u.can_edit_post(p.author, &p.status, &p.post_type))
            })
            .map(|p| {
                let is_canvas = db
                    .get_post_layout(p.id)
                    .unwrap_or(None)
                    .is_some_and(|l| l.contains("\"type\":\"Canvas\""));
                (p, is_canvas)
            })
            .collect();
        return Html(templates::render_canvas_studio_start(&settings, &pages)).into_response();
    };
    let Some(post) = db.get_post_by_id(id).unwrap_or(None) else {
        return (
            StatusCode::NOT_FOUND,
            Html("<h1>Page not found</h1>".to_string()),
        )
            .into_response();
    };
    if !auth_user
        .as_ref()
        .is_some_and(|u| u.can_edit_post(post.author, &post.status, &post.post_type))
    {
        return (
            StatusCode::FORBIDDEN,
            Html(
                "<h1>403 Forbidden</h1><p>You do not have permission to edit this page.</p>"
                    .to_string(),
            ),
        )
            .into_response();
    }
    let layout = db.get_post_layout(post.id).unwrap_or(None);
    let pages = project_pages(&db, auth_user.as_ref(), post.id);
    Html(templates::render_canvas_studio(
        &settings,
        &post,
        layout.as_deref(),
        pages,
        studio_forms(&db),
    ))
    .into_response()
}

/// FormStudio forms for the Form widget: id, title and the fields the editor previews.
fn studio_forms(db: &Database) -> serde_json::Value {
    let forms = db.list_forms().unwrap_or_default();
    serde_json::Value::Array(
        forms
            .into_iter()
            .map(|(f, _)| {
                let fields: Vec<crate::models::FormFieldSchema> =
                    serde_json::from_str(&f.schema_json).unwrap_or_default();
                serde_json::json!({
                    "id": f.id,
                    "title": f.title,
                    "fields": fields.iter().map(|x| serde_json::json!({
                        "label": x.label, "type": x.field_type, "placeholder": x.placeholder,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect(),
    )
}

/// The canvas pages this user can edit, oldest first, with their layouts for the Pages panel
/// thumbnails. The page being edited is always included.
fn project_pages(
    db: &Database,
    user: Option<&crate::auth::AuthUser>,
    current: i64,
) -> serde_json::Value {
    let mut pages: Vec<_> = db
        .get_posts("page", Some("any"), None, 200)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| user.is_some_and(|u| u.can_edit_post(p.author, &p.status, &p.post_type)))
        .filter_map(|p| {
            let layout = db.get_post_layout(p.id).unwrap_or(None);
            let is_canvas = layout
                .as_deref()
                .is_some_and(|l| l.contains("\"type\":\"Canvas\""));
            (is_canvas || p.id == current).then_some((p, layout))
        })
        .collect();
    pages.sort_by_key(|(p, _)| p.id);
    serde_json::Value::Array(
        pages
            .into_iter()
            .take(80)
            .map(|(p, layout)| {
                let layout = layout
                    .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
                    .unwrap_or(serde_json::Value::Null);
                serde_json::json!({
                    "id": p.id,
                    "title": p.title.rendered,
                    "slug": p.slug,
                    "status": p.status,
                    "layout": layout,
                })
            })
            .collect(),
    )
}
