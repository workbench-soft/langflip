use super::{
    Context, document,
    http::{Request, Response},
    platform, validation,
};
use crate::settings::Settings;
use serde::Deserialize;

#[derive(Deserialize)]
struct Change {
    revision: String,
    values: Settings,
}

pub(super) fn answer(request: &Request, context: &Context) -> Response {
    let Some(path) = request.path.strip_prefix(&format!("/{}/", context.token)) else {
        return Response::error(404, "request");
    };
    match (request.method.as_str(), path) {
        ("GET", "") => Response::asset("text/html", include_str!("web/index.html")),
        ("GET", "design-tokens.css") => Response::asset(
            "text/css",
            include_str!("../../../../design/vendor/wbs/tokens.css"),
        ),
        ("GET", "web-button.css") => Response::asset(
            "text/css",
            include_str!("../../../../design/vendor/wbs/web-button.css"),
        ),
        ("GET", "style.css") => Response::asset("text/css", include_str!("web/style.css")),
        ("GET", "app.js") => Response::asset("text/javascript", include_str!("web/app.js")),
        ("GET", "form.js") => Response::asset("text/javascript", include_str!("web/form.js")),
        ("GET", "state.js") => Response::asset("text/javascript", include_str!("web/state.js")),
        ("GET", "api") => Response::json(200, document::read(context)),
        ("POST", "api") => save(request, context),
        ("POST", "advanced") => opened(platform::open_file(&context.path)),
        ("POST", "accessibility") => opened(platform::permission("Accessibility")),
        ("POST", "monitoring") => opened(platform::permission("ListenEvent")),
        _ => Response::error(404, "request"),
    }
}
fn opened(result: Result<(), String>) -> Response {
    match result {
        Ok(()) => Response::json(200, serde_json::json!({})),
        Err(_) => Response::error(500, "openFailed"),
    }
}
fn save(request: &Request, context: &Context) -> Response {
    let Ok(change) = serde_json::from_slice::<Change>(&request.body) else {
        return Response::error(400, "invalid");
    };
    if !validation::valid(&change.values) {
        return Response::error(400, "invalid");
    }
    let mut settings = Settings::load_existing_from(&context.path);
    if !settings.writable() {
        return Response::error(409, "repair");
    }
    if document::revision(&context.path).as_ref() != Ok(&change.revision) {
        return Response::error(409, "changed");
    }
    settings.enabled = change.values.enabled;
    settings.language = change.values.language;
    settings.excluded_apps = change.values.excluded_apps;
    settings.keep_words = change.values.keep_words;
    settings.fix_words = change.values.fix_words;
    if !settings.save_to(&context.path) {
        return Response::error(500, "saveFailed");
    }
    Response::json(200, document::read(context))
}
