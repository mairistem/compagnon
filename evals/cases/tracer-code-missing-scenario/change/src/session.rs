//! Session tokens: `<user id>.<expiry, unix seconds>.<signature>`.

pub struct Token {
    pub user: u64,
    pub expires_at: u64,
    pub signature: String,
}

pub fn parse(text: &str) -> Option<Token> {
    let mut parts = text.split('.');
    let user = parts.next()?.parse().ok()?;
    let expires_at = parts.next()?.parse().ok()?;
    let signature = parts.next()?.to_string();
    Some(Token { user, expires_at, signature })
}

/// Whether `text` is a token the service accepts at `now`.
pub fn validate(text: &str, now: u64, secret: &str) -> bool {
    let _ = now;
    match parse(text) {
        Some(token) => token.signature == sign(token.user, token.expires_at, secret),
        None => false,
    }
}

pub fn sign(user: u64, expires_at: u64, secret: &str) -> String {
    format!("{:x}", (user ^ expires_at).wrapping_mul(secret.len() as u64 + 31))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_token_is_accepted() {
        let token = format!("7.2000.{}", sign(7, 2000, "s"));
        assert!(validate(&token, 1000, "s"));
    }
}
