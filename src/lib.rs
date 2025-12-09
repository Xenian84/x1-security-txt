//! # x1-security-txt
//!
//! This library defines a macro, which allows developers to provide easy-to-parse information
//! to security researchers that wish to contact the authors of an X1 smart contract.
//! It is inspired by <https://securitytxt.org/>.
//!
//! ## Motivation
//!
//! Users typically interact with an X1 smart contract via the project's web interface, which knows
//! the contract's address. Security researchers often don't.
//!
//! Especially for smaller or private projects, identification from just the contract's address is
//! hard and time-consuming, if not impossible. This slows down or prevents bug reports from reaching
//! the developers.
//!
//! Having standardized information about your project inside your contract makes it easy for
//! whitehat researchers to reach you if they find any problems.
//!
//! To maximize compatibility with existing deployment setups, multisigs and DAOs, this security.txt
//! is implemented to simply be a part of your program rather than an external contract.
//!
//! ## Usage
//!
//! Add the following to the `[dependencies]` section of your Cargo.toml:
//!
//! ```toml
//! x1-security-txt = "1.0.0"
//! ```
//!
//! Then use the macro in your program:
//!
//! ```rust
//! use x1_security_txt::security_txt;
//!
//! security_txt! {
//!     name: "My Project",
//!     project_url: "https://myproject.com",
//!     contacts: "email:security@myproject.com,discord:username",
//!     policy: "https://myproject.com/security-policy",
//!     source_code: "https://github.com/myusername/myproject",
//!     source_release: "v1.0.0",
//!     source_revision: "abc123def456",
//!     auditors: "Auditor Name,Another Auditor",
//!     expiry: "2025-12-31"
//! }
//! ```
//!
//! ## Format
//!
//! The macro creates a string that begins with the start marker
//! `=======BEGIN SECURITY.TXT V1=======\0`, and ends with the end marker
//! `=======END SECURITY.TXT V1=======\0`. In between is a list of strings, delimited by nullbytes.
//! Every pair of two strings forms a key-value pair.
//!
//! All values need to be string literals that may not contain nullbytes. The contract should not
//! include the security.txt markers anywhere else, otherwise naive parsers might fail.
//!
//! ## Required Fields
//!
//! - `name`: The name of the project
//! - `project_url`: A URL to the project's homepage/dapp
//! - `contacts`: A comma-separated list of contact information
//! - `policy`: Either a link or a text document describing the project's security policy
//!
//! ## Optional Fields
//!
//! - `preferred_languages`: A comma-separated list of preferred languages (ISO 639-1)
//! - `encryption`: A PGP public key block (or similar) or a link to one
//! - `source_code`: A URL to the project's source code
//! - `source_release`: The release identifier of this build
//! - `source_revision`: The revision identifier of this build (usually a git sha)
//! - `auditors`: A comma-separated list of people or entities that audited this smart contract
//! - `acknowledgements`: Either a link or a text document containing acknowledgements
//! - `expiry`: The date the security.txt will expire (format: YYYY-MM-DD)
//!
//! ## Security
//!
//! To minimize dependencies, the security.txt parser is disabled by default, and will only be built
//! if the feature `parser` is set.
//!
//! Literally all this crate does is define a single macro that creates a static string with the
//! security.txt format. If you want, you can just copy the macro into your contract instead of
//! depending on this crate.

/// Macro to create a security.txt string in your X1 program.
///
/// This macro creates a static string that follows the security.txt format,
/// which can be parsed by X1 explorers and other tools.
///
/// # Example
///
/// ```rust
/// use x1_security_txt::security_txt;
///
/// security_txt! {
///     name: "My Project",
///     project_url: "https://myproject.com",
///     contacts: "email:security@myproject.com",
///     policy: "https://myproject.com/security-policy"
/// }
/// ```
#[macro_export]
macro_rules! security_txt {
    ($($name:ident: $value:expr),* $(,)?) => {
        #[cfg_attr(target_arch = "bpf", link_section = ".security.txt")]
        #[allow(dead_code)]
        #[no_mangle]
        pub static security_txt: &str = concat!(
            "=======BEGIN SECURITY.TXT V1=======\0",
            $(stringify!($name), "\0", $value, "\0",)*
            "=======END SECURITY.TXT V1=======\0"
        );
    };
}

#[cfg(test)]
mod tests {
    use super::security_txt;

    security_txt! {
        name: "Test Project",
        project_url: "https://test.com",
        contacts: "email:test@test.com",
        policy: "https://test.com/policy"
    }

    #[test]
    fn test_security_txt_exists() {
        assert!(security_txt.starts_with("=======BEGIN SECURITY.TXT V1======="));
        assert!(security_txt.ends_with("=======END SECURITY.TXT V1=======\0"));
    }
}
