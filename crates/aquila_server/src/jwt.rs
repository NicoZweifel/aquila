use aquila_core::prelude::*;
use secrecy::{ExposeSecret, SecretString};

use jsonwebtoken::*;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone)]
pub struct JwtService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtBackend for JwtService {
    fn mint(
        &self,
        subject: String,
        scopes: Vec<String>,
        duration_seconds: u64,
    ) -> Result<String, AuthError> {
        let expiration = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| AuthError::System(e.to_string()))?
            .as_secs()
            + duration_seconds;

        let claims = Claims {
            sub: subject,
            exp: expiration,
            scopes,
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| AuthError::System(e.to_string()))
    }

    fn verify(&self, token: &str) -> Result<User, AuthError> {
        if token.is_empty() {
            return Err(AuthError::Missing);
        }

        let validation = Validation::default();
        let token_data = decode::<Claims>(token, &self.decoding_key, &validation)
            .map_err(|_| AuthError::Invalid)?;

        Ok(User {
            id: token_data.claims.sub,
            scopes: token_data.claims.scopes,
        })
    }
}

impl JwtService {
    /// - `secret`: The secret used for JWT tokens.
    ///
    /// **NOTE:** This should be set to a secure value!
    ///
    /// # Panics
    ///
    /// Panics if `secret` is empty.
    pub fn new(secret: SecretString) -> Self {
        Self::try_new(secret).expect("JWT secret must not be empty")
    }

    /// Creates a new [`JwtService`], returning an error if `secret` is empty.
    pub fn try_new(secret: SecretString) -> Result<Self, AuthError> {
        let bytes = secret.expose_secret().as_bytes();
        let encoding_key = EncodingKey::from_secret(bytes)
            .map_err(|e| AuthError::System(format!("Invalid JWT secret: {e}")))?;
        let decoding_key = DecodingKey::from_secret(bytes)
            .map_err(|e| AuthError::System(format!("Invalid JWT secret: {e}")))?;

        Ok(Self {
            encoding_key,
            decoding_key,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jwt_mint_and_verify_roundtrip() {
        let svc = JwtService::try_new(SecretString::from("test-secret-key")).expect("valid key");
        let token = svc
            .mint("user-1".to_string(), vec!["read".to_string()], 3600)
            .expect("mint token");

        let user = svc.verify(&token).expect("verify token");
        assert_eq!(user.id, "user-1");
        assert_eq!(user.scopes, vec!["read".to_string()]);
    }

    #[test]
    fn jwt_rejects_empty_secret() {
        let err = JwtService::try_new(SecretString::from("")).err();
        assert!(err.is_some());
    }
}
