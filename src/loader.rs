use std::{fs, iter::Peekable, mem::take, path::Path, str::Chars, sync::Arc};

use crate::{
    GoodMorning,
    modifier::Modifier,
    template::{Template, TemplateNode},
    error::{GoodMorningError, Result},
};

impl GoodMorning {
    pub fn load_templates_from_file<P>(&mut self, path: P) -> Result<()>
    where
        P: AsRef<Path>,
    {
        let content = fs::read_to_string(path)?;
        self.load_templates(&content)?;
        Ok(())
    }

    pub fn load_templates(&mut self, templates: &str) -> Result<()> {
        for line in templates.lines() {
            let template = line.trim();

            if template.starts_with('#') {
                continue; // skip comments
            }

            if !template.is_empty() {
                self.load_template(template)?;
            }
        }
        Ok(())
    }

    pub fn load_template(&mut self, template: &str) -> Result<()> {
        let mut ast = Vec::new();

        let mut chars = template.chars().peekable();

        let mut text = String::new();
        while let Some(mut c) = chars.next() {
            // handle escape character
            let escaped = c == '\\';
            if escaped {
                c = match chars.next() {
                    Some(nc) => nc,
                    None => return Err(GoodMorningError::InvalidEscapeSequence),
                };
            }

            // handle variable
            if '{' == c && !escaped {
                // push accumulated text
                if !text.is_empty() {
                    ast.push(TemplateNode::Text(take(&mut text)));
                }

                // parse variable
                let name = get_variable(&mut chars);
                if name.is_empty() {
                    return Err(GoodMorningError::InvalidVariableName);
                }
                self.table.push(name.clone())?;

                // parse modifier
                let mut modifier = None;
                if chars.next_if_eq(&':').is_some() {
                    modifier = Some(self.get_modifier(&mut chars)?);
                }

                // add variable node
                ast.push(TemplateNode::Variable { name, modifier });

                // ensure variable is closed
                match chars.next() {
                    Some('}') => {}
                    Some(c) => return Err(GoodMorningError::UnclosedVariable { found: c.to_string() }),
                    None => return Err(GoodMorningError::UnclosedVariableEof),
                }

                continue;
            }

            // handle end of variable
            text.push(c);
        }

        // push remaining text
        if !text.is_empty() {
            ast.push(TemplateNode::Text(take(&mut text)));
        }

        let flags = self.table.get_flags(
            ast.iter()
                .filter_map(|node| match node {
                    TemplateNode::Variable { name, .. } => Some(name.as_str()),
                    _ => None,
                })
                .collect(),
        );
        self.templates.push(Template::new(flags, ast));
        Ok(())
    }

    fn get_modifier(&self, chars: &mut Peekable<Chars>) -> Result<Arc<Box<dyn Modifier>>> {
        let modifier = get_variable(chars);
        self.modifiers.get(modifier.as_str())
            .cloned()
            .ok_or(GoodMorningError::UnknownModifier { name: modifier })
    }
}

fn get_variable(chars: &mut Peekable<Chars>) -> String {
    jump_to_ident(chars);
    let mut var_name = String::new();
    while let Some(nc) = chars.next_if(|c| c.is_alphanumeric() || *c == '_') {
        var_name.push(nc);
    }
    jump_to_ident(chars);
    var_name
}

fn jump_to_ident(chars: &mut Peekable<Chars>) {
    while chars.next_if_eq(&' ').is_some() {}
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::modifier::{LowercaseModifier, UppercaseModifier};

    #[test]
    fn test_load_template_simple() {
        let mut hearts_echo = GoodMorning::new();
        hearts_echo.load_template("Hello, {name}!").unwrap();
        assert_eq!(hearts_echo.templates.len(), 1);
        let template = &hearts_echo.templates[0];
        assert_eq!(template.nodes().len(), 3);
    }

    #[test]
    fn test_load_template_with_modifier() {
        let mut hearts_echo = GoodMorning::new();
        hearts_echo.register_static_modifiers(&[&UppercaseModifier, &LowercaseModifier]);
        hearts_echo.load_template("Hello, {name:uppercase}!").unwrap();
        assert_eq!(hearts_echo.templates.len(), 1);
        let template = &hearts_echo.templates[0];
        assert_eq!(template.nodes().len(), 3);
    }

    #[test]
    fn test_load_template_with_escape() {
        let mut hearts_echo = GoodMorning::new();
        hearts_echo.load_template("Hello, \\{name}!").unwrap();
        assert_eq!(hearts_echo.templates.len(), 1);
        let template = &hearts_echo.templates[0];
        assert_eq!(template.nodes().len(), 1);
        match &template.nodes()[0] {
            TemplateNode::Text(text) => {
                assert_eq!(text, "Hello, {name}!");
            }
            _ => panic!("Expected text node"),
        }
    }

    #[test]
    fn test_load_template_with_multiple_variables() {
        let mut hearts_echo = GoodMorning::new();
        hearts_echo.load_template("Hello, {first_name} {2name} {ThirdName}!").unwrap();
        assert_eq!(hearts_echo.templates.len(), 1);
        let template = &hearts_echo.templates[0];
        assert_eq!(template.nodes().len(), 7);
    }

    #[test]
    fn test_load_template_with_whitespace() {
        let mut hearts_echo = GoodMorning::new();
        hearts_echo.load_template("Hello, {   name   :   lowercase   }!").unwrap();
        assert_eq!(hearts_echo.templates.len(), 1);
        let template = &hearts_echo.templates[0];
        assert_eq!(template.nodes().len(), 3);
    }

    #[test]
    fn test_load_template_with_invalid_variable() {
        let mut hearts_echo = GoodMorning::new();
        let result = hearts_echo.load_template("Hello, {}!");
        assert!(matches!(result, Err(GoodMorningError::InvalidVariableName)));
    }

    #[test]
    fn test_load_template_with_unknown_modifier() {
        let mut hearts_echo = GoodMorning::new();
        let result = hearts_echo.load_template("Hello, {name:unknownmod}!");
        assert!(matches!(result, Err(GoodMorningError::UnknownModifier { name }) if name == "unknownmod"));
    }

    #[test]
    fn test_load_template_unclosed_variable() {
        let mut hearts_echo = GoodMorning::new();
        let result = hearts_echo.load_template("Hello, {name ");
        assert!(matches!(result, Err(GoodMorningError::UnclosedVariableEof)));
    }
}
