//! rgf core library.
//!
//! Provides domain types, error handling, and core business logic.

#![forbid(unsafe_code)]
// Tests legitimately need to unwrap/expect fixture data and index into
// collections to assert on known shapes; the workspace-wide prohibition
// applies only to production code.
#![cfg_attr(
    test,
    allow(
        clippy::expect_used,
        clippy::unwrap_used,
        clippy::indexing_slicing,
        clippy::useless_format,
        clippy::clone_on_copy,
        reason = "Tests legitimately need to unwrap fixture data and index into known-shape \
                  collections"
    )
)]

use std::path::{Path, PathBuf};

use thiserror::Error;

pub mod auth;
pub mod auth_checker;
pub mod cleanup;
pub mod cli_error;
pub mod commit;
pub mod compatibility;
pub mod decision;
pub mod doctor;
pub mod evaluation;
pub mod git_ops;
pub mod issue;
pub mod issue_quality;
pub mod label;
pub mod output;
pub mod paging;
pub mod pipeline;
pub mod pipeline_failure;
pub mod platform;
pub mod pr;
pub mod pr_precheck;
pub mod query_filter;
pub mod release;
pub mod review;
pub mod semantic_regression;
pub mod session;
pub mod skill_suggestion;
pub mod toon;
pub mod types;
pub mod workflow_context;
pub mod workflow_progress;
pub mod workflow_recommendation;
pub mod workflow_semantic;

// Re-export types at the crate root for convenience.
pub use auth_checker::{AuthCheckResult, AuthChecker};
pub use cli_error::PlatformCliError;
pub use compatibility::{PlatformCompat, platform_compatibility, platform_requirement};
pub use doctor::{CheckItem, CheckStatus, DoctorReport, DoctorSummary, HealthCheck};
pub use output::{CliError, CliOutput, PaginationMeta};
pub use paging::{DEFAULT_LIST_LIMIT, FetchStrategy, Paged, fetch_capped};

/// Application error type.
///
/// Library functions return this error type. Use `thiserror` for
/// derive macros and proper error context.
#[allow(
    clippy::module_name_repetitions,
    reason = "Avoids collision with std::error::Error and thiserror::Error"
)]
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CoreError {
    /// An I/O operation failed.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// A serialization or deserialization failure.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// An application-level error for cases that don't warrant a dedicated variant.
    /// This variant carries no stability guarantee and should not be matched on programmatically.
    #[error("application error: {0}")]
    App(String),

    /// A path traversal or path validation failure.
    #[error("path error: {0}")]
    Path(#[from] PathError),

    /// A platform operation error (CLI execution failure, parse error, auth failure, etc.).
    #[error("platform error: {0}")]
    Platform(String),

    /// 底层平台 CLI 执行错误（结构化）。
    ///
    /// 包含中文用户消息和修复建议，原始 stderr 仅用于调试。
    #[error(transparent)]
    Cli(#[from] Box<PlatformCliError>),
}

/// Ergonomic conversion from [`PlatformCliError`] into [`CoreError::Cli`].
///
/// `thiserror`'s `#[from]` on `Box<T>` generates `From<Box<T>>`; this manual
/// impl lets callers write `Err(platform_err.into())` without explicitly boxing.
impl From<PlatformCliError> for CoreError {
    fn from(err: PlatformCliError) -> Self {
        Self::Cli(Box::new(err))
    }
}

/// Core result type alias.
pub type Result<T> = std::result::Result<T, CoreError>;

// Re-export key domain types at the crate root for convenience.
pub use auth::{AuthStatus, HostAuthStatus};
pub use commit::{CommitData, CommitDetail, CommitFile};
pub use label::{CreateLabelArgs, CreateMilestoneArgs, LabelData, MilestoneData};
pub use release::{CreateReleaseArgs, ReleaseData};
pub use review::{ReviewCommentData, ReviewData, ReviewState};
pub use session::Session;
pub use types::{CommentData, MergeResult, MergeStrategy};

/// Example domain struct demonstrating CLAUDE.md conventions.
///
/// Implements `Debug`, uses `typed-builder` style for structs
/// with many fields, and validates input at construction.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Config {
    name: String,
    description: Option<String>,
}

impl Config {
    /// Returns the configuration name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the optional description.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Creates a new `Config` with the given name.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::App`] if `name` is empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use gitflow_core::Config;
    /// let config = Config::new("my-app")?;
    /// # Ok::<(), gitflow_core::CoreError>(())
    /// ```
    pub fn new(name: impl Into<String>) -> Result<Self> {
        let name = name.into();
        if name.is_empty() {
            return Err(CoreError::App("config name must not be empty".into()));
        }
        Ok(Self {
            name,
            description: None,
        })
    }

    /// Sets the description and returns the updated config.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// A path validation error.
#[derive(Debug, Clone)]
pub struct PathError {
    /// The path that caused the error.
    pub path: PathBuf,
    /// The kind of path error.
    pub kind: PathErrorKind,
}

impl std::error::Error for PathError {}

/// The kind of path validation error.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum PathErrorKind {
    /// The path is absolute.
    Absolute,
    /// The path contains `..` components.
    ParentDirTraversal,
    /// The path contains a null byte.
    NullByte,
    /// The path contains a Windows reserved device name (CON, NUL, etc.).
    DeviceName,
    /// The path contains an invalid character.
    InvalidChar {
        /// The invalid character found.
        ch: char,
    },
    /// The path contains a dangerous Unicode character.
    DangerousChar {
        /// The dangerous character found.
        ch: char,
    },
    /// A path component exceeds the maximum allowed byte length.
    ComponentTooLong {
        /// The maximum allowed bytes per component.
        max_bytes: usize,
        /// The actual byte length of the offending component.
        actual_bytes: usize,
    },
}

impl std::fmt::Display for PathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            PathErrorKind::Absolute => {
                write!(f, "absolute path not allowed: {}", self.path.display())
            }
            PathErrorKind::ParentDirTraversal => {
                write!(f, "'..' not allowed: {}", self.path.display())
            }
            PathErrorKind::NullByte => write!(f, "null byte in path: {}", self.path.display()),
            PathErrorKind::DeviceName => write!(
                f,
                "reserved device name not allowed: {}",
                self.path.display()
            ),
            PathErrorKind::InvalidChar { ch } => write!(
                f,
                "invalid character '{ch}' in path: {}",
                self.path.display()
            ),
            PathErrorKind::DangerousChar { ch } => write!(
                f,
                "dangerous Unicode character U+{:04X} in path: {}",
                ch as u32,
                self.path.display()
            ),
            PathErrorKind::ComponentTooLong {
                max_bytes,
                actual_bytes,
            } => {
                write!(
                    f,
                    "path component too long (max {max_bytes}B, got {actual_bytes}B): {}",
                    self.path.display()
                )
            }
        }
    }
}

/// A validated, safe filesystem path.
///
/// Rejects `..` components, absolute paths, and null bytes.
/// Use this for all externally-supplied file path arguments.
#[derive(Debug, Clone)]
pub struct SafePath(PathBuf);

impl SafePath {
    /// Creates a new `SafePath` from a relative path string.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Path`] if:
    /// - The path contains `..` components
    /// - The path is absolute
    /// - The path contains null bytes
    /// - The path contains a Windows reserved device name
    /// - The path contains invalid characters (e.g., `:` for ADS)
    /// - The path contains dangerous Unicode bidi control characters
    /// - Any path component exceeds 255 bytes
    ///
    /// # Examples
    ///
    /// ```
    /// use gitflow_core::SafePath;
    /// let path = SafePath::new("foo/bar.txt")?;
    /// assert_eq!(path.as_path(), std::path::Path::new("foo/bar.txt"));
    /// # Ok::<(), gitflow_core::CoreError>(())
    /// ```
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        Self::validate(path.as_ref(), false)
    }

    /// Creates a new `SafePath` from a path string, permitting absolute paths.
    ///
    /// Use this only for arguments where an absolute path is a legitimate,
    /// intentional input from the invoking user (e.g. a CLI `--path` flag
    /// naming an install directory), not for path fragments that get joined
    /// onto a trusted base directory.
    ///
    /// All other [`SafePath::new`] checks still apply: `..` traversal, null
    /// bytes, reserved device names, invalid characters, dangerous Unicode
    /// bidi control characters, and per-component length are still rejected.
    ///
    /// # Errors
    ///
    /// See [`SafePath::new`] for the full list of rejected inputs (absolute
    /// paths excepted).
    pub fn new_allow_absolute(path: impl AsRef<Path>) -> Result<Self> {
        Self::validate(path.as_ref(), true)
    }

    fn validate(path: &Path, allow_absolute: bool) -> Result<Self> {
        const MAX_COMPONENT_LEN: usize = 255;

        // Absolute path check
        if !allow_absolute && path.is_absolute() {
            return Err(PathError {
                path: path.to_path_buf(),
                kind: PathErrorKind::Absolute,
            }
            .into());
        }

        // Parent directory traversal check
        if path
            .components()
            .any(|c| c == std::path::Component::ParentDir)
        {
            return Err(PathError {
                path: path.to_path_buf(),
                kind: PathErrorKind::ParentDirTraversal,
            }
            .into());
        }

        // Null byte check
        if path.as_os_str().as_encoded_bytes().contains(&b'\0') {
            return Err(PathError {
                path: path.to_path_buf(),
                kind: PathErrorKind::NullByte,
            }
            .into());
        }

        // Reject colon in path (Windows Alternate Data Streams), except inside
        // a `Prefix` component (e.g. the `C:` drive letter of a legitimate
        // Windows absolute path) — `C:\Users\...` is fine, `file.txt:stream`
        // is an ADS injection attempt.
        if path.components().any(|c| {
            !matches!(c, std::path::Component::Prefix(_))
                && c.as_os_str().as_encoded_bytes().contains(&b':')
        }) {
            return Err(PathError {
                path: path.to_path_buf(),
                kind: PathErrorKind::InvalidChar { ch: ':' },
            }
            .into());
        }

        // Reject Windows reserved device names (case-insensitive, any extension)
        #[cfg(windows)]
        {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                let upper = stem.to_uppercase();
                if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                    || (upper.len() == 4
                        && (upper.starts_with("COM") || upper.starts_with("LPT"))
                        && upper[3..].parse::<u8>().is_ok())
                {
                    return Err(PathError {
                        path: path.to_path_buf(),
                        kind: PathErrorKind::DeviceName,
                    }
                    .into());
                }
            }
        }

        // Reject dangerous Unicode bidi control characters
        for component in path.components() {
            let len = component.as_os_str().len();
            if len > MAX_COMPONENT_LEN {
                return Err(PathError {
                    path: path.to_path_buf(),
                    kind: PathErrorKind::ComponentTooLong {
                        max_bytes: MAX_COMPONENT_LEN,
                        actual_bytes: len,
                    },
                }
                .into());
            }

            let s = component.as_os_str().to_string_lossy();
            for ch in s.chars() {
                if matches!(ch, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}') {
                    return Err(PathError {
                        path: path.to_path_buf(),
                        kind: PathErrorKind::DangerousChar { ch },
                    }
                    .into());
                }
            }
        }

        Ok(Self(path.to_path_buf()))
    }

    /// Returns the inner path.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for SafePath {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_new_with_valid_name() -> Result<()> {
        let config = Config::new("test")?;
        assert_eq!(config.name(), "test");
        assert!(config.description().is_none());
        Ok(())
    }

    #[test]
    fn test_config_new_with_empty_name_errors() {
        let err = Config::new("");
        assert!(matches!(err, Err(CoreError::App(_))));
    }

    #[test]
    fn test_config_with_description() -> Result<()> {
        let config = Config::new("test")?.with_description("a test config");
        assert_eq!(config.description(), Some("a test config"));
        Ok(())
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::other("test");
        let core_err = CoreError::from(io_err);
        assert!(matches!(core_err, CoreError::Io(_)));
    }

    #[test]
    fn test_serialization_error_conversion() {
        let io_err = std::io::Error::other("invalid json");
        let serde_err = serde_json::Error::io(io_err);
        let core_err = CoreError::from(serde_err);
        assert!(matches!(core_err, CoreError::Serialization(_)));
    }

    #[test]
    fn test_safe_path_accepts_relative() -> Result<()> {
        let sp = SafePath::new("foo/bar.txt")?;
        assert_eq!(sp.as_path(), Path::new("foo/bar.txt"));
        Ok(())
    }

    #[test]
    fn test_safe_path_rejects_absolute() {
        #[cfg(unix)]
        let absolute_path = "/etc/passwd";
        #[cfg(windows)]
        let absolute_path = r"C:\Windows\system32";
        assert!(matches!(
            SafePath::new(absolute_path),
            Err(CoreError::Path(_))
        ));
    }

    #[test]
    fn test_safe_path_rejects_parent_dir() {
        assert!(matches!(
            SafePath::new("../secret.txt"),
            Err(CoreError::Path(_))
        ));
    }

    #[test]
    fn test_safe_path_rejects_null_byte() {
        assert!(matches!(
            SafePath::new("foo\0bar.txt"),
            Err(CoreError::Path(_))
        ));
    }

    #[test]
    fn test_safe_path_rejects_colon() {
        let err = SafePath::new("foo:bar.txt");
        assert!(matches!(
            err,
            Err(CoreError::Path(PathError {
                kind: PathErrorKind::InvalidChar { ch: ':' },
                ..
            }))
        ));
    }

    #[test]
    #[cfg(windows)]
    fn test_safe_path_allows_windows_drive_letter_colon() {
        // The drive-letter colon in `C:\...` is a structural part of a
        // Windows absolute path, not an Alternate Data Streams injection —
        // `new_allow_absolute` must accept it.
        let sp = SafePath::new_allow_absolute(r"C:\Users\runner\Temp\body.md");
        assert!(
            sp.is_ok(),
            "drive-letter colon must not be rejected: {sp:?}"
        );
    }

    #[test]
    #[cfg(windows)]
    fn test_safe_path_rejects_ads_colon_in_absolute_windows_path() {
        // A colon inside a filename component (not the drive prefix) is a
        // real Alternate Data Streams injection attempt and must still be
        // rejected even when absolute paths are otherwise allowed.
        let err = SafePath::new_allow_absolute(r"C:\Users\runner\Temp\body.md:evil");
        assert!(matches!(
            err,
            Err(CoreError::Path(PathError {
                kind: PathErrorKind::InvalidChar { ch: ':' },
                ..
            }))
        ));
    }

    #[test]
    fn test_safe_path_rejects_bidi_control_chars() {
        // U+202A (LEFT-TO-RIGHT EMBEDDING)
        let path = format!("foo\u{202A}bar.txt");
        let err = SafePath::new(path);
        assert!(matches!(
            err,
            Err(CoreError::Path(PathError {
                kind: PathErrorKind::DangerousChar { ch: '\u{202A}' },
                ..
            }))
        ));

        // U+2066 (LEFT-TO-RIGHT ISOLATE)
        let path = format!("foo\u{2066}bar.txt");
        let err = SafePath::new(path);
        assert!(matches!(
            err,
            Err(CoreError::Path(PathError {
                kind: PathErrorKind::DangerousChar { ch: '\u{2066}' },
                ..
            }))
        ));
    }

    #[test]
    fn test_safe_path_rejects_component_too_long() {
        let long_component = "a".repeat(256);
        let err = SafePath::new(&long_component);
        assert!(matches!(
            err,
            Err(CoreError::Path(PathError {
                kind: PathErrorKind::ComponentTooLong {
                    max_bytes: 255,
                    actual_bytes: 256
                },
                ..
            }))
        ));
    }

    #[test]
    fn test_safe_path_accepts_max_component() -> Result<()> {
        let max_component = "a".repeat(255);
        let sp = SafePath::new(&max_component)?;
        assert_eq!(sp.as_path().as_os_str().len(), 255);
        Ok(())
    }

    #[test]
    fn test_safe_path_allow_absolute_accepts_absolute() -> Result<()> {
        #[cfg(unix)]
        let absolute_path = "/home/user/custom-skills";
        #[cfg(windows)]
        let absolute_path = r"C:\Users\user\custom-skills";
        let sp = SafePath::new_allow_absolute(absolute_path)?;
        assert_eq!(sp.as_path(), Path::new(absolute_path));
        Ok(())
    }

    #[test]
    fn test_safe_path_allow_absolute_accepts_relative() -> Result<()> {
        let sp = SafePath::new_allow_absolute("foo/bar.txt")?;
        assert_eq!(sp.as_path(), Path::new("foo/bar.txt"));
        Ok(())
    }

    #[test]
    fn test_safe_path_allow_absolute_rejects_parent_dir() {
        assert!(matches!(
            SafePath::new_allow_absolute("../secret.txt"),
            Err(CoreError::Path(_))
        ));
        assert!(matches!(
            SafePath::new_allow_absolute("/foo/../bar"),
            Err(CoreError::Path(_))
        ));
    }

    #[test]
    fn test_safe_path_allow_absolute_rejects_null_byte() {
        assert!(matches!(
            SafePath::new_allow_absolute("foo\0bar.txt"),
            Err(CoreError::Path(_))
        ));
    }

    #[test]
    fn test_platform_error_variant() {
        let err = CoreError::Platform("gh not found".into());
        assert!(matches!(err, CoreError::Platform(_)));
        let msg = format!("{err}");
        assert!(msg.contains("platform error"));
        assert!(msg.contains("gh not found"));
    }

    #[test]
    fn test_cli_error_from_platform_cli_error() {
        let platform_err = PlatformCliError {
            user_message: "认证失败".into(),
            raw_stderr: "raw".into(),
            hint: None,
            doc_link: None,
            code: None,
            platform: platform::Platform::GitHub,
        };
        // `#[from]` should auto-convert PlatformCliError → CoreError (boxed).
        let core_err: CoreError = platform_err.into();
        assert!(matches!(core_err, CoreError::Cli(_)));
        // `#[error(transparent)]` should delegate Display to the inner message.
        let msg = format!("{core_err}");
        assert!(msg.contains("认证失败"));
    }
}
// Trigger E2E tests for documentation-only PR
