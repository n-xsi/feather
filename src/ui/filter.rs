pub struct Filter(String);

impl Filter {
    pub fn of(typed: &str) -> Self {
        Filter(typed.trim().to_lowercase())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Ignores case.
    pub fn takes<'a>(&self, texts: impl IntoIterator<Item = &'a str>) -> bool {
        self.is_empty() || texts.into_iter().any(|t| t.to_lowercase().contains(&self.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_case_and_spaces() {
        assert!(Filter::of(" NIGHT ").takes(["", "Tonight"]));
        assert!(!Filter::of("night").takes(["", "Day"]));
        assert!(Filter::of("  ").takes([]));
    }
}
