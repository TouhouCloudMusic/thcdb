use std::sync::LazyLock;

use constants::{
    USER_NAME_REGEX_STR, USER_PASSWORD_MAX_LENGTH, USER_PASSWORD_MIN_LENGTH,
    USER_PASSWORD_REGEX_STR,
};
use derive_more::{Display, Error as DeriveError};
use regex::Regex;

#[derive(Debug, Display, DeriveError)]
#[display("{kind}")]
pub struct ValidateCredsError {
    pub kind: ValidateCredsErrorKind,
}

impl From<ValidateCredsErrorKind> for ValidateCredsError {
    fn from(kind: ValidateCredsErrorKind) -> Self {
        Self { kind }
    }
}

#[derive(Debug, Display)]
pub enum ValidateCredsErrorKind {
    #[display("Invalid username")]
    InvalidUserName,
    #[display("Password must be at least 8 characters")]
    PasswordTooShort,
    #[display("Password must be at most 64 characters")]
    PasswordTooLong,
    #[display("Password contains invalid or whitespace characters")]
    PasswordInvalidCharacters,
    #[display("Password is too weak")]
    PasswordTooWeak,
}

use ValidateCredsErrorKind::*;

pub fn validate_username(username: &str) -> Result<(), ValidateCredsError> {
    static USER_NAME_REGEX: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(USER_NAME_REGEX_STR).unwrap());

    if USER_NAME_REGEX.is_match(username)
        && !username
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
    {
        Ok(())
    } else {
        Err(InvalidUserName.into())
    }
}

/// Checks the password requirements for account creation and password resets.
pub fn validate_password(password: &str) -> Result<(), ValidateCredsError> {
    use zxcvbn::{Score, zxcvbn};

    static USER_PASSWORD_REGEX: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(USER_PASSWORD_REGEX_STR).unwrap());

    let password_len = password.chars().count();
    if password_len < USER_PASSWORD_MIN_LENGTH as usize {
        return Err(PasswordTooShort.into());
    }
    if password_len > USER_PASSWORD_MAX_LENGTH as usize {
        return Err(PasswordTooLong.into());
    }
    if password
        .chars()
        .any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(PasswordInvalidCharacters.into());
    }
    if !USER_PASSWORD_REGEX.is_match(password) {
        return Err(PasswordInvalidCharacters.into());
    }

    let result = zxcvbn(password, &[]);

    match result.score() {
        Score::Three | Score::Four => Ok(()),
        _ => Err(PasswordTooWeak.into()),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_validate_username() {
        let test_cases = [
            ("", false),
            (" a ", false),
            ("a a", false),
            ("😀", false),
            (" ", false),
            ("\n", false),
            ("\t", false),
            ("\u{200B}", false),
            ("\u{00A0}", false),
            ("alice_megatron", true),
            ("无蛋黄", true),
            ("憂鬱的臺灣烏龜", true),
            ("ひらがな", true),
            ("かたかな", true),
            ("カタカナ", true),
            ("안녕하세요", true),
            ("사용자", true),
            ("пример", true),
            ("пользователь", true),
            ("müller", true),
            ("straße", true),
            ("مرحبا", true),
            ("مستخدم", true),
        ];

        for (username, expected) in test_cases {
            assert_eq!(validate_username(username).is_ok(), expected);
        }
    }

    #[test]
    fn test_validate_password() {
        let test_case = [
            ("Password123!", false),
            ("SecurePass#2023", true),
            ("HelloWorld!1", true),
            ("weak", false),
            ("password", false),
            ("PASSWORD123", false),
            ("Pass!", false),
            ("12345678", false),
            ("!@#$%^&*", false),
            ("NoSpecialChar123", true),
            ("NoNumberHere!", true),
            ("nocapitals1!", true),
            ("NOLOWERCASE1!", true),
            ("m10KSGDckKrX38Vm", true),
            ("1KrIuT%gcemHwjwF", true),
            ("a1`~!@#$%^&*()-_=+", true),
        ];

        for (password, expected) in test_case {
            assert_eq!(validate_password(password).is_ok(), expected);
        }
    }
}
