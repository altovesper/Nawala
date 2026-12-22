//! The `OpenAPI` 3.1 document, served as JSON and through Scalar at `/docs`.

use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::routes::{exports, projects, signs};

#[derive(Debug, OpenApi)]
#[openapi(
    info(
        title = "Nawala Papan API",
        description = "Signboard projects: upload names, write them in aksara, review each sign, export approved projects. Errors always use `{ \"kode\": ..., \"pesan\": ... }`.",
    ),
    paths(
        crate::routes::health,
        projects::create_project,
        projects::list_projects,
        projects::get_project,
        projects::update_project,
        projects::archive_project,
        projects::submit_project,
        projects::list_events,
        signs::upload_signs,
        signs::list_signs,
        signs::get_sign,
        signs::update_sign,
        signs::update_choice,
        signs::review_sign,
        exports::export_project,
    ),
    modifiers(&BearerKey),
    tags(
        (name = "proyek", description = "Projects and their status"),
        (name = "papan", description = "Signs, CSV upload and choices"),
        (name = "tinjauan", description = "Review by a language reviewer"),
        (name = "ekspor", description = "Export of approved projects"),
        (name = "sistem", description = "Health"),
    )
)]
pub struct ApiDoc;

struct BearerKey;

impl Modify for BearerKey {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "kunci_api",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("nwl_<prefix>_<secret>")
                    .build(),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_is_openapi_3_1_with_every_path() {
        let doc = serde_json::to_value(ApiDoc::openapi()).unwrap();
        assert_eq!(doc["openapi"], "3.1.0");
        let paths = doc["paths"].as_object().unwrap();
        for p in [
            "/api/v1/projects",
            "/api/v1/projects/{id}",
            "/api/v1/projects/{id}/signs",
            "/api/v1/projects/{id}/submit",
            "/api/v1/projects/{id}/exports",
            "/api/v1/signs/{id}/choices/{choice_id}",
            "/api/v1/signs/{id}/review",
        ] {
            assert!(paths.contains_key(p), "missing {p}");
        }
        assert!(doc["components"]["securitySchemes"]["kunci_api"].is_object());
    }
}
