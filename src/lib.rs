use std::{collections::HashMap, sync::Arc};

use modifier::Modifier;
use rand::seq::IndexedRandom;
use template::{Template, TemplateFlags, TemplateFlagsTable};

pub mod error;
mod loader;
pub mod template;

pub mod modifier;

pub use error::{GoodMorningError, Result};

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

    fn get_flags(&self, args: &HashMap<String, String>) -> TemplateFlags {
        self.table
            .get_flags(args.keys().map(|k| k.as_str()).collect())
    }

    fn choose_template<'a>(&self, templates: &Vec<&'a Template>) -> &'a Template {
        templates
            .choose_weighted(&mut rand::rng(), |template| {
                (template.flags.count_ones()).pow(2) * 10 + 1 // To avoid zero weight
            })
            .expect("No template found matching the given flags")
    }

    pub fn execute(&self, args: &HashMap<String, String>) -> Result<String> {
        let flags = self.get_flags(args);
        let templates = self.templates
            .iter()
            .filter(|template| {
                let masks = template.flags();
                masks == 0 || flags & masks == masks
            })
            .collect();

        let template = self.choose_template(&templates);
        template.content(args)
    }

    pub fn execute_with_required(
        &self,
        args: &HashMap<String, String>,
        required: Vec<String>,
    ) -> Result<String> {
        let flags = self.get_flags(args);
        let required_masks = self
            .table
            .get_flags(required.iter().map(|s| s.as_str()).collect());

        let templates: Vec<&Template> = self.templates
            .iter()
            .filter(|template| {
                let masks = template.flags();
                println!("Template: {}", template);
                println!("  Flags:          {:b}", flags);
                println!("  Masks:          {:b}", masks);
                println!("  Required Masks: {:b}", required_masks);
                masks & required_masks == required_masks && flags & masks == masks
            })
            .collect();
        println!("Found {} templates matching required flags", templates.len());

        let template = self.choose_template(&templates);
        template.content(args)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn setup_hearts_echo() -> GoodMorning {
        let mut good_morning = GoodMorning::new();
        good_morning.load_template("Hello, {name}!").unwrap();
        good_morning
    }

    #[test]
    fn test_execute() {
        let good_morning = setup_hearts_echo();
        let args = HashMap::from([("name".to_string(), "World".to_string())]);
        let result = good_morning.execute(&args).unwrap();
        assert_eq!(result, "Hello, World!");
    }

    #[test]
    fn test_execute_with_required() {
        let good_morning = setup_hearts_echo();
        let args = HashMap::from([("name".to_string(), "Alice".to_string())]);
        let result = good_morning.execute_with_required(&args, vec![]).unwrap();
        assert_eq!(result, "Hello, Alice!");
    }
}
