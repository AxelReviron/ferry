use crate::cli::Database;
use minijinja::syntax::SyntaxConfig;
use minijinja::{Environment, UndefinedBehavior, Value, context};
use rust_embed::Embed;
use std::path::Path;
use std::str;

#[derive(Embed)]
#[folder = "src/templates/"]
struct Templates;

pub struct TemplateFile {
    pub name: String,
    pub content: String,
}

pub fn build_env() -> Environment<'static> {
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);
    env.set_syntax(
        SyntaxConfig::builder()
            .trim_blocks(true)
            .lstrip_blocks(true)
            .build()
            .expect("the syntax config should be valid"),
    );

    add_templates(&mut env);

    env
}

pub fn render_templates(env: &Environment, ctx: &Value) -> Vec<TemplateFile> {
    let mut files: Vec<TemplateFile> = vec![];

    for (tmpl_name, tmpl) in env.templates() {
        if tmpl_name.starts_with("partials/") {
            continue;
        }

        let file_name = Path::new(tmpl_name)
            .file_stem()
            .expect("a template name should contain a file name");

        let content = tmpl
            .render(ctx)
            .unwrap_or_else(|e| panic!("could not render template {tmpl_name}: {e}"));

        files.push(TemplateFile {
            name: file_name
                .to_str()
                .expect("a template name should be valid UTF-8")
                .to_string(),
            content,
        });
    }

    files
}

fn add_templates(env: &mut Environment) {
    let paths = Templates::iter();

    for path in paths {
        let file = Templates::get(&path).expect("a path from iter() should exist");
        let content = str::from_utf8(&file.data).expect("should be UTF8 valid");

        env.add_template_owned(path.to_string(), content.to_string())
            .unwrap_or_else(|e| panic!("template {path} is invalid: {e}"));
    }
}

pub fn build_context(app_name: &str, db: &Database) -> Value {
    context! {
        app_name => app_name,
        app_service_name => crate::APP_SERVICE.name,
        app_service_ports => crate::APP_SERVICE.ports.to_vec(),
        app_http_port => crate::APP_HTTP_PORT,
        database => db.to_string(),
        db_user => crate::DB_USER,
        db_password => crate::DB_PASSWORD,
        db_name => crate::DB_NAME,
        laravel_cli_version => crate::LARAVEL_CLI_VERSION,
        cargo_registry_volume_name => crate::containers::CARGO_REGISTRY_VOLUME.name,
        cargo_registry_volume_path => crate::containers::CARGO_REGISTRY_VOLUME.path,
        cargo_build_volume_name => crate::containers::CARGO_BUILD_VOLUME.name,
        cargo_build_volume_path => crate::containers::CARGO_BUILD_VOLUME.path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::ValueEnum;

    #[test]
    fn templates_are_successfully_rendered_with_context() {
        let env = build_env();
        let name = "my-app";

        let mut settings = insta::Settings::clone_current();

        settings.add_filter(r"rust:\d+\.\d+-trixie", "rust:[RUST_VERSION]-trixie");
        settings.add_filter(r"NODE_VERSION=\d+", "NODE_VERSION=[NODE_VERSION]");
        settings.add_filter(
            r"releases/download/v\d+\.\d+\.\d+/",
            "releases/download/v[LARAVEL_CLI_VERSION]/",
        );
        settings.add_filter(r"image: ([^\s:]+):[\d.]+", "image: ${1}:[IMAGE_VERSION]");

        settings.bind(|| {
            for db in Database::value_variants() {
                let ctx = build_context(name, db);

                for template in render_templates(&env, &ctx) {
                    insta::assert_snapshot!(format!("{db}_{}", template.name), template.content);
                }
            }
        });
    }
}
