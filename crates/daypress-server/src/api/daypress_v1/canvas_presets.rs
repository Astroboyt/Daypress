//! Canvas Studio saved presets (`/wp-json/daypress/v1/canvas-presets`): element groups a user
//! saves from one canvas page to reuse on another, kept in the `daypress_canvas_presets` option.

use crate::db::Database;
use crate::errors::AppError;
use axum::{extract::State, Json};
use serde_json::Value;

const OPTION: &str = "daypress_canvas_presets";
const MAX_PRESETS: usize = 200;
const MAX_BYTES: usize = 2 * 1024 * 1024;

fn require_page_editor(user: &crate::auth::AuthUser) -> Result<(), AppError> {
    if user.can_edit_pages() {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "Sorry, you are not allowed to manage canvas presets.".to_string(),
        ))
    }
}

/// A preset is `{ id: string, name: string, nodes: [...] }`.
fn is_valid_preset(p: &Value) -> bool {
    p.get("id").is_some_and(Value::is_string)
        && p.get("name").is_some_and(Value::is_string)
        && p.get("nodes").is_some_and(Value::is_array)
}

/// Lists the saved presets, oldest first.
pub(crate) async fn get_canvas_presets(
    crate::auth::EditorUser(user): crate::auth::EditorUser,
    State(db): State<Database>,
) -> Result<Json<Value>, AppError> {
    require_page_editor(&user)?;
    let stored = db.get_option(OPTION)?.unwrap_or_default();
    let list = serde_json::from_str::<Value>(&stored)
        .ok()
        .filter(Value::is_array)
        .unwrap_or_else(|| Value::Array(Vec::new()));
    Ok(Json(list))
}

/// Replaces the saved presets with the posted array of `{ id, name, nodes }` objects.
pub(crate) async fn put_canvas_presets(
    crate::auth::EditorUser(user): crate::auth::EditorUser,
    State(db): State<Database>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, AppError> {
    require_page_editor(&user)?;
    let Value::Array(items) = body else {
        return Err(AppError::BadRequest(
            "Presets must be a JSON array.".to_string(),
        ));
    };
    if items.len() > MAX_PRESETS {
        return Err(AppError::BadRequest(format!(
            "At most {MAX_PRESETS} presets can be saved."
        )));
    }
    if !items.iter().all(is_valid_preset) {
        return Err(AppError::BadRequest(
            "Each preset needs an id, a name and a list of nodes.".to_string(),
        ));
    }
    let raw = serde_json::to_string(&Value::Array(items))
        .map_err(|e| AppError::BadRequest(format!("Invalid presets: {e}")))?;
    if raw.len() > MAX_BYTES {
        return Err(AppError::BadRequest(
            "Saved presets are too large (2 MB at most).".to_string(),
        ));
    }
    db.set_option(OPTION, &raw)?;
    Ok(Json(serde_json::from_str(&raw).unwrap_or(Value::Null)))
}

#[cfg(test)]
mod tests {
    use super::is_valid_preset;
    use serde_json::json;

    #[test]
    fn presets_need_an_id_a_name_and_nodes() {
        assert!(is_valid_preset(
            &json!({ "id": "p1", "name": "Hero", "nodes": [] })
        ));
        assert!(!is_valid_preset(&json!({ "id": "p1", "nodes": [] })));
        assert!(!is_valid_preset(
            &json!({ "id": "p1", "name": "Hero", "nodes": {} })
        ));
    }
}
