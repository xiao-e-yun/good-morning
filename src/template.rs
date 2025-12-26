use std::{collections::HashMap, sync::Arc};

use crate::modifier::Modifier;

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

    pub fn content(&self, args: &HashMap<String, String>) -> String {
        self.nodes.iter().map(|node|{
            match node {
                TemplateNode::Text(text) => text.clone(),
                TemplateNode::Variable {
                    name,
                    modifier,
                } => {
                    let mut value = match args.get(name.as_str()) {
                        Some(v) => v.clone(),
                        None => panic!("Variable '{}' not found in arguments", name),
                    };

                    if let Some(modifier) = modifier.as_ref() {
                        value = modifier.modify(&value);
                    };

                    value
                }
            }
        }).collect()
    }
}

impl ToString for Template {
    fn to_string(&self) -> String {
        self.nodes.iter().map(|node|{
            match node {
                TemplateNode::Text(text) => text.replace("{", "\\{"),
                TemplateNode::Variable {
                    name,
                    modifier,
                } => {
                    let variable = match modifier {
                        Some(modifier) => format!("{}: {}", name, modifier.name()),
                        None => name.clone(),
                    };

                    format!("{{ {} }}", variable)
                }
            }
        }).collect()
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

    pub fn push(&mut self, flag: String) {
        if self.flags.contains(&flag) {
            return;
        }

        if TemplateFlags::MAX >> self.flags.len() as TemplateFlags == 0 {
            panic!("Cannot add more than flags");
        }

        self.flags.push(flag);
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

        let content = template.content(&args);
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
}
