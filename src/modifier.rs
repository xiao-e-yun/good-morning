use std::{fmt::Debug, sync::Arc};

use crate::GoodMorning;

pub trait Modifier: 'static + Send + Sync {
    fn name(&self) -> &'static str;
    fn modify(&self, input: &str) -> String;
}

impl Debug for dyn Modifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Modifier {{ name: {} }}", self.name())
    }
}

impl Modifier for &'static dyn Modifier {
    fn name(&self) -> &'static str {
        (**self).name()
    }
    fn modify(&self, input: &str) -> String {
        (**self).modify(input)
    }
}

impl GoodMorning {
    pub fn register_modifier<M>(&mut self, modifier: M)
    where
        M: Modifier,
    {
        let name = modifier.name();
        self.modifiers
            .insert(name, Arc::new(Box::new(modifier)));
    }

    pub fn register_static_modifiers(&mut self, modifiers: &[&'static dyn Modifier]) {
        for &modifier in modifiers {
            self.register_modifier(modifier);
        }
    }

    pub const DEFAULT_MODIFIERS: &[&dyn Modifier] = &[
        &UppercaseModifier,
        &LowercaseModifier,
    ];
}

// Example modifier implementations
#[derive(Clone)]
pub struct UppercaseModifier;
impl Modifier for UppercaseModifier {
    fn name(&self) -> &'static str {
        "uppercase"
    }
    fn modify(&self, input: &str) -> String {
        input.to_uppercase()
    }
}

#[derive(Clone)]
pub struct LowercaseModifier;
impl Modifier for LowercaseModifier {
    fn name(&self) -> &'static str {
        "lowercase"
    }
    fn modify(&self, input: &str) -> String {
        input.to_lowercase()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_uppercase_modifier() {
        let modifier = UppercaseModifier;
        assert_eq!(modifier.modify("hello world"), "HELLO WORLD");
    }

    #[test]
    fn test_lowercase_modifier() {
        let modifier = LowercaseModifier;
        assert_eq!(modifier.modify("HELLO WORLD"), "hello world");
    }

    // Custom modifier for testing
    struct CustomModifier;
    impl Modifier for CustomModifier {
        fn name(&self) -> &'static str {
            "custom"
        }
        fn modify(&self, input: &str) -> String {
            format!("**{}**", input)
        }
    }

    #[test]
    fn test_custom_modifier() {
        let modifier = CustomModifier;
        assert_eq!(modifier.modify("test"), "**test**");
    }
}
