use std::fmt::Display;
use std::{collections::HashMap, sync::Arc};

use crate::modifier::Modifier;
use crate::error::{GoodMorningError, Result};

pub type TemplateFlags = u64;

#[derive(Debug, Clone)]
pub struct Template {
    pub flags: TemplateFlags,
    nodes: Vec<TemplateNode>,
}

impl Template {
    pub fn new(flags: TemplateFlags, nodes: Vec<TemplateNode>) -> Self {
        Template { flags, nodes }
    }

    pub fn flags(&self) -> TemplateFlags {
        self.flags
    }

    pub fn nodes(&self) -> &Vec<TemplateNode> {
        &self.nodes
    }

    pub fn content(&self, args: &HashMap<String, String>) -> Result<String> {
        self.nodes.iter().map(|node|{
            match node {
                TemplateNode::Text(text) => Ok(text.clone()),
                TemplateNode::Variable {
                    name,
                    modifier,
                } => {
                    let mut value = args.get(name.as_str())
                        .cloned()
                        .ok_or_else(|| GoodMorningError::VariableNotFound { name: name.clone() })?;

                    if let Some(modifier) = modifier.as_ref() {
                        value = modifier.modify(&value);
                    };

                    Ok(value)
                }
            }
        }).collect()
    }
}

impl Display for Template {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for node in &self.nodes {
            match node {
                TemplateNode::Text(text) => {
                    let escaped = text.replace("{", "\\{");
                    write!(f, "{}", escaped)?;
                }
                TemplateNode::Variable { name, modifier } => {
                    match modifier {
                        Some(modifier) => {
                            write!(f, "{{ {}: {} }}", name, modifier.name())?;
                        }
                        None => {
                            write!(f, "{{ {} }}", name)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub enum TemplateNode {
    Text(String),
    Variable {
        name: String,
        modifier: Option<Arc<Box<dyn Modifier>>>,
    },
}

#[derive(Debug, Clone, Default)]
pub struct TemplateFlagsTable {
    flags: Vec<String>,
}

impl TemplateFlagsTable {
    pub fn new() -> Self {
        TemplateFlagsTable { flags: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.flags.len()
    }

    pub fn is_empty(&self) -> bool {
        self.flags.is_empty()
    }

    pub fn push(&mut self, flag: String) -> Result<()> {
        if self.flags.contains(&flag) {
            return Ok(());
        }

        if TemplateFlags::MAX >> self.flags.len() as TemplateFlags == 0 {
            return Err(GoodMorningError::TooManyFlags);
        }

        self.flags.push(flag);
        Ok(())
    }

    pub fn get_flags(&self, masks: Vec<&str>) -> TemplateFlags {
        self.flags.iter().enumerate().fold(0, |acc, (index, flag)| {
            if masks.contains(&flag.as_str()) {
                acc | (1 << index)
            } else {
                acc
            }
        })
    }

    pub fn get_flag_names(&self, flags: TemplateFlags) -> Vec<String> {
        self.flags
            .iter()
            .enumerate()
            .filter(|&(index, _)| (flags & (1 << index)) != 0)
            .map(|(_, flag)| flag.clone())
            .collect()
    }

    pub fn list_flags(&self) -> Vec<String> {
        self.flags.clone()
    }
}

#[cfg(test)]
mod test {
    use crate::modifier::UppercaseModifier;

    use super::*;

    #[test]
    fn test_template_content() {
        let nodes = vec![
            TemplateNode::Text("Hello, ".to_string()),
            TemplateNode::Variable {
                name: "name".to_string(),
                modifier: None,
            },
            TemplateNode::Text("!".to_string()),
        ];
        let template = Template::new(0, nodes);

        let args = HashMap::from([
            ("name".to_string(), "World".to_string()),
        ]);

        let content = template.content(&args).unwrap();
        assert_eq!(content, "Hello, World!");
    }

    #[test]
    fn test_template_to_string() {
        let nodes = vec![
            TemplateNode::Text("{Hello}, ".to_string()),
            TemplateNode::Variable {
                name: "name".to_string(),
                modifier: None,
            },
            TemplateNode::Text("!".to_string()),
        ];
        let template = Template::new(0, nodes);
        assert_eq!(template.to_string(), "\\{Hello}, { name }!");

        // with modifier
        let nodes = vec![
            TemplateNode::Text("Hello, ".to_string()),
            TemplateNode::Variable {
                name: "name".to_string(),
                modifier: Some(Arc::new(Box::new(UppercaseModifier))),
            },
            TemplateNode::Text("!".to_string()),
        ];
        let template = Template::new(0, nodes);
        assert_eq!(template.to_string(), "Hello, { name: uppercase }!");
    }

    #[test]
    fn test_template_variable_not_found() {
        let nodes = vec![
            TemplateNode::Text("Hello, ".to_string()),
            TemplateNode::Variable {
                name: "name".to_string(),
                modifier: None,
            },
            TemplateNode::Text("!".to_string()),
        ];
        let template = Template::new(0, nodes);

        let args = HashMap::new();
        let result = template.content(&args);
        assert!(matches!(result, Err(GoodMorningError::VariableNotFound { name }) if name == "name"));
    }
}
