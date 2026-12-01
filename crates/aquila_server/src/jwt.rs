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
    fn try_new_rejects_empty_secret() {
        // Arrange
        let secret = SecretString::from("");

        // Act
        let result = JwtService::try_new(secret);

        // Assert
        assert!(matches!(result, Err(AuthError::System(_))));
    }

    #[test]
    #[should_panic(expected = "JWT secret must not be empty")]
    fn new_panics_on_empty_secret() {
        // Arrange
        let secret = SecretString::from("");

        // Act
        let _ = JwtService::new(secret);
    }

    #[test]
    fn verify_returns_user_for_minted_token() {
        // Arrange
        let svc = JwtService::try_new(SecretString::from("test-secret-key")).expect("valid key");
        let token = svc
            .mint("user-1".to_string(), vec!["read".to_string()], 3600)
            .expect("mint token");

        // Act
        let user = svc.verify(&token).expect("verify token");

        // Assert
        assert_eq!(user.id, "user-1");
        assert_eq!(user.scopes, vec!["read".to_string()]);
    }

    #[test]
    fn verify_returns_missing_for_empty_token() {
        // Arrange
        let svc = JwtService::try_new(SecretString::from("test-secret-key")).expect("valid key");

        // Act
        let result = svc.verify("");

        // Assert
        assert!(matches!(result, Err(AuthError::Missing)));
    }

    #[test]
    fn verify_returns_invalid_for_malformed_token() {
        // Arrange
        let svc = JwtService::try_new(SecretString::from("test-secret-key")).expect("valid key");

        // Act
        let result = svc.verify("not.a.jwt");

        // Assert
        assert!(matches!(result, Err(AuthError::Invalid)));
    }

    #[test]
    fn verify_returns_invalid_for_wrong_secret() {
        // Arrange
        let issuer = JwtService::try_new(SecretString::from("secret-a")).expect("valid key");
        let verifier = JwtService::try_new(SecretString::from("secret-b")).expect("valid key");
        let token = issuer
            .mint("user-1".to_string(), vec!["read".to_string()], 3600)
            .expect("mint token");

        // Act
        let result = verifier.verify(&token);

        // Assert
        assert!(matches!(result, Err(AuthError::Invalid)));
    }

    #[test]
    fn verify_returns_invalid_for_expired_token() {
        // Arrange
        let secret = "test-secret-key";
        let svc = JwtService::try_new(SecretString::from(secret)).expect("valid key");
        let encoding_key = EncodingKey::from_secret(secret.as_bytes()).expect("valid key");
        let expired_claims = Claims {
            sub: "user-1".to_string(),
            exp: 1,
            scopes: vec!["read".to_string()],
        };
        let expired_token =
            encode(&Header::default(), &expired_claims, &encoding_key).expect("encode expired jwt");

        // Act
        let result = svc.verify(&expired_token);

        // Assert
        assert!(matches!(result, Err(AuthError::Invalid)));
    }
}
