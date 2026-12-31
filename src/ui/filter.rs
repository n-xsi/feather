//! What's typed into a filter field.

pub struct Filter(String);

impl Filter {
    pub fn of(typed: &str) -> Self {
        Filter(typed.trim().to_lowercase())
    }

    /// Nothing is typed, so everything passes.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether one of `texts` has what's typed in it, in capitals or not.
    pub fn takes<'a>(&self, texts: impl IntoIterator<Item = &'a str>) -> bool {
        self.is_empty() || texts.into_iter().any(|t| t.to_lowercase().contains(&self.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals_and_spaces_around_do_not_matter() {
        assert!(Filter::of(" NIGHT ").takes(["", "Tonight"]));
        assert!(!Filter::of("night").takes(["", "Day"]));
        assert!(Filter::of("  ").takes([]));
    }
}
