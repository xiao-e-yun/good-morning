use std::{collections::HashMap, sync::Arc};

use modifier::Modifier;
use rand::seq::IndexedRandom;
use template::{Template, TemplateFlags, TemplateFlagsTable};

mod loader;
pub mod template;

pub mod modifier;

#[derive(Debug, Clone, Default)]
pub struct GoodMorning {
    pub templates: Vec<Template>,
    pub table: TemplateFlagsTable,
    pub modifiers: HashMap<&'static str, Arc<Box<dyn Modifier>>>,
}

impl GoodMorning {
    /// Creates a new instance of `GoodMorning` with default settings and registers default modifiers.
    pub fn new() -> Self {
        let mut this = Self::default();

        this.register_static_modifiers(Self::DEFAULT_MODIFIERS);

        this
    }

    fn get_templates(&self, flags: TemplateFlags) -> Vec<&Template> {
        self.templates
            .iter()
            .filter(|template| template.flags() & flags != 0)
            .collect()
    }

    fn get_flags(&self, args: &HashMap<String, String>) -> TemplateFlags {
        self.table
            .get_flags(args.keys().map(|k| k.as_str()).collect())
    }

    fn choose_template<'a>(&self, templates: &Vec<&'a Template>) -> &'a Template {
        templates
            .choose_weighted(&mut rand::rng(), |template| {
                (template.flags.count_ones()).pow(2)
            })
            .expect("No template found matching the given flags")
    }

    pub fn execute(&self, args: &HashMap<String, String>) -> String {
        let templates = self.get_templates(self.get_flags(args));

        let template = self.choose_template(&templates);
        template.content(args)
    }

    pub fn execute_with_required(
        &self,
        args: &HashMap<String, String>,
        required: Vec<String>,
    ) -> String {
        let mut templates = self.get_templates(self.get_flags(args));

        let required_flags = self
            .table
            .get_flags(required.iter().map(|s| s.as_str()).collect());
        templates.retain(|template| (template.flags() & required_flags) == required_flags);

        let template = self.choose_template(&templates);
        template.content(args)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn setup_hearts_echo() -> GoodMorning {
        let mut good_morning = GoodMorning::new();
        good_morning.load_template("Hello, {name}!");
        good_morning
    }

    #[test]
    fn test_execute() {
        let good_morning = setup_hearts_echo();
        let args = HashMap::from([("name".to_string(), "World".to_string())]);
        println!("Running {:?}", good_morning);
        let result = good_morning.execute(&args);
        assert_eq!(result, "Hello, World!");
    }

    #[test]
    fn test_execute_with_required() {
        let good_morning = setup_hearts_echo();
        let args = HashMap::from([("name".to_string(), "Alice".to_string())]);
        let result = good_morning.execute_with_required(&args, vec![]);
        assert_eq!(result, "Hello, Alice!");
    }
}
