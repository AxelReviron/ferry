use minijinja::{Environment, UndefinedBehavior, Value};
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

    add_templates(&mut env);

    env
}

pub fn render_templates(env: &Environment, ctx: &Value) -> Vec<TemplateFile> {
    let mut files: Vec<TemplateFile> = vec![];

    for (tmpl_name, tmpl) in env.templates() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use minijinja::context;

    #[test]
    fn templates_are_successfully_rendered_with_context() {
        let env = build_env();

        let name = "my-app";

        let ctx = context! {
            app_name => name,
        };

        let templates: Vec<TemplateFile> = render_templates(&env, &ctx);

        for template in templates {
            insta::assert_snapshot!(template.name, template.content);
        }
    }
}
