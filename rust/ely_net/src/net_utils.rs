// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Net::isApplicationError` / `isServerError` from `launcher/net/NetUtils.h`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(i32)]
pub enum NetworkError {
    NoError = 0,
    ConnectionRefusedError = 1,
    RemoteHostClosedError = 2,
    HostNotFoundError = 3,
    TimeoutError = 4,
    OperationCanceledError = 5,
    SslHandshakeFailedError = 6,
    TemporaryNetworkFailureError = 7,
    NetworkSessionFailedError = 8,
    BackgroundRequestNotAllowedError = 9,
    TooManyRedirectsError = 10,
    InsecureRedirectError = 11,
    ProxyConnectionRefusedError = 101,
    ProxyConnectionClosedError = 102,
    ProxyNotFoundError = 103,
    ProxyTimeoutError = 104,
    ProxyAuthenticationRequiredError = 105,
    ContentAccessDenied = 201,
    ContentOperationNotPermittedError = 202,
    ContentNotFoundError = 203,
    AuthenticationRequiredError = 204,
    ContentReSendError = 205,
    ContentConflictError = 206,
    ContentGoneError = 207,
    InternalServerError = 401,
    OperationNotImplementedError = 402,
    ServiceUnavailableError = 403,
    ProtocolInvalidOperationError = 301,
    UnknownServerError = 404,
    UnknownContentError = 405,
    UnknownNetworkError = 99,
}

impl NetworkError {
    /// Check if this is an application-level error (4xx-like).
    /// Mirrors `Net::isApplicationError`.
    pub fn is_application_error(self) -> bool {
        matches!(
            self,
            NetworkError::ProtocolInvalidOperationError
                | NetworkError::AuthenticationRequiredError
                | NetworkError::ContentAccessDenied
                | NetworkError::ContentNotFoundError
                | NetworkError::ContentOperationNotPermittedError
                | NetworkError::ProxyAuthenticationRequiredError
                | NetworkError::ContentConflictError
                | NetworkError::ContentGoneError
                | NetworkError::InternalServerError
                | NetworkError::OperationNotImplementedError
                | NetworkError::ServiceUnavailableError
                | NetworkError::UnknownServerError
                | NetworkError::UnknownContentError
        )
    }

    /// Check if this is a server error (5xx-like).
    /// Mirrors `Net::isServerError`.
    pub fn is_server_error(self) -> bool {
        matches!(
            self,
            NetworkError::InternalServerError
                | NetworkError::OperationNotImplementedError
                | NetworkError::ServiceUnavailableError
                | NetworkError::UnknownServerError
        )
    }
}

impl Default for NetworkError {
    fn default() -> Self {
        NetworkError::NoError
    }
}

impl std::fmt::Display for NetworkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for NetworkError {}