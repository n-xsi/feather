/// Whether Soloist has a Spotify account. Its WebSocket says "logged out" for all of these, its
/// output has the difference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Account {
    #[default]
    Unknown,
    /// Logging in with the one it has
    Saved,
    /// Someone has to pick "Feather" in a Spotify app
    Missing,
}

impl Account {
    /// From a line like `2027-01-02 01:21:09.180: restoring session`
    pub(super) fn from_line(line: &str) -> Option<Self> {
        let (_, what) = line.split_once(": ")?;
        let starts = |all: &[&str]| all.iter().any(|s| what.starts_with(s));
        if starts(&["restoring session", "logged in"]) {
            Some(Self::Saved)
        } else if starts(&["waiting for login", "logged out"]) {
            Some(Self::Missing)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_output() {
        let at = |what: &str| Account::from_line(&format!("2027-01-02 01:21:09.180: {what}"));
        assert_eq!(at("restoring session"), Some(Account::Saved));
        assert_eq!(at("logged in as someone"), Some(Account::Saved));
        assert_eq!(at("waiting for login — connect to \"Feather\" from your Spotify app"), Some(Account::Missing));
        assert_eq!(at("logged out"), Some(Account::Missing));
        assert_eq!(at("playing spotify:track:x \"Song: logged out\" by Someone"), None);
        assert_eq!(at("running"), None);
        assert_eq!(Account::from_line(""), None);
    }
}
