pub struct User {
    pub login: String,
    pub name: Option<String>,
}

impl User {
    /// The name shown to other users: the display name, or the login when
    /// the user set none.
    pub fn display_name(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.login)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_set_name_is_shown() {
        let user = User { login: "ada".into(), name: Some("Ada L.".into()) };
        assert_eq!(user.display_name(), "Ada L.");
    }

    #[test]
    fn the_login_is_shown_without_a_name() {
        let user = User { login: "ada".into(), name: None };
        assert_eq!(user.display_name(), "ada");
    }
}
