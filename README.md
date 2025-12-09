# x1-security-txt

[![X1 Mainnet](https://img.shields.io/badge/X1-Mainnet-blue)](https://x1.xyz)
[![Crate](https://img.shields.io/crates/v/x1-security-txt)](https://crates.io/crates/x1-security-txt)
[![License](https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue)](LICENSE-APACHE)

Macro library for embedding security.txt information in X1 smart contracts.

**Compatible with X1 Explorer** | **Based on solana-security-txt** | **Easy to Use**

## 📋 Overview

This library defines a macro that allows developers to provide easy-to-parse information to security researchers who wish to contact the authors of an X1 smart contract. It is inspired by [securitytxt.org](https://securitytxt.org/) and based on [solana-security-txt](https://github.com/neodyme-labs/solana-security-txt) by Neodyme Labs.

### View Example on Explorer

- **X1 Explorer:** [verifyZt9Hkg3sscFx6xYy16BN9cQB3UfnGh55D8pXh](https://explorer.mainnet.x1.xyz/address/verifyZt9Hkg3sscFx6xYy16BN9cQB3UfnGh55D8pXh/security)

## 🔍 What This Library Does

This crate provides a simple macro to embed security contact information directly in your X1 program binary. When deployed, this information is:

- **Parsed by X1 Explorers** - Displayed on your program's security page
- **Accessible to Researchers** - Makes it easy for whitehat hackers to contact you
- **On-Chain** - Stored permanently in your program binary
- **Standardized** - Follows the security.txt format specification

## 💡 Motivation

Users typically interact with an X1 smart contract via the project's web interface, which knows the contract's address. Security researchers often don't.

Especially for smaller or private projects, identification from just the contract's address is hard and time-consuming, if not impossible. This slows down or prevents bug reports from reaching the developers.

Having standardized information about your project inside your contract makes it easy for whitehat researchers to reach you if they find any problems.

To maximize compatibility with existing deployment setups, multisigs and DAOs, this security.txt is implemented to simply be a part of your program rather than an external contract.

## 🚀 Quick Start

### 1. Add Dependency

Add the following to your `Cargo.toml`:

```toml
[dependencies]
x1-security-txt = "1.0.0"
```

### 2. Use the Macro

Add the security.txt macro to your program:

```rust
use anchor_lang::prelude::*;

declare_id!("YourProgramId111111111111111111111111");

#[program]
pub mod your_program {
    use super::*;
    // ... your program code ...
}

// Include security.txt only when not building as a library
#[cfg(not(feature = "no-entrypoint"))]
x1_security_txt::security_txt! {
    name: "My Project",
    project_url: "https://myproject.com",
    contacts: "email:admin@myproject.com,link:https://myproject.com/",
    policy: "https://github.com/myusername/myproject/blob/main/SECURITY.md",
    source_code: "https://github.com/myusername/myproject",
    source_release: "v1.0.0",
    source_revision: "abc123def456",
    auditors: "Auditor Name",
    expiry: "2026-12-31"
}
```

### 3. Build and Deploy

Build and deploy your program as usual. The security.txt will be embedded automatically:

```bash
anchor build --verifiable
anchor deploy --provider.cluster mainnet
```

### 4. View on Explorer

After deployment, visit your program page on the X1 Explorer:

```
https://explorer.mainnet.x1.xyz/address/YOUR_PROGRAM_ID/security
```

You should see a green **"Included"** badge next to "Security.txt" on the program account page.

## 📦 Field Reference

### Required Fields

| Field | Type | Description |
|-------|------|-------------|
| **name** | string | The name of the project. If the project isn't public, you can put "private". |
| **project_url** | https url | A URL to the project's homepage/dapp. If the project isn't public, you can put "private". |
| **contacts** | list | A comma-separated list of contact information in the format `<type>:<value>`. Supported types: `email`, `link`, `discord`, `telegram`, `twitter`, `other`. |
| **policy** | link/text | Either a link or a text document describing the project's security policy. This should describe what kind of bounties your project offers and the terms under which you offer them. |

### Optional Fields

| Field | Type | Description |
|-------|------|-------------|
| **preferred_languages** | list | A comma-separated list of preferred languages (ISO 639-1). |
| **encryption** | link/text | A PGP public key block (or similar) or a link to one. |
| **source_code** | link | A URL to the project's source code. |
| **source_release** | string | The release identifier of this build, ideally corresponding to a git tag. |
| **source_revision** | string | The revision identifier of this build, usually a git commit hash. |
| **auditors** | link/list | A comma-separated list of people or entities that audited this smart contract, or a link to audit reports. |
| **acknowledgements** | link/text | Either a link or a text document containing acknowledgements to security researchers. |
| **expiry** | date | The date the security.txt will expire. Format: YYYY-MM-DD. |

## ⚠️ Important Notes

### Library Authors

If you expect your contract to be used as a dependency in other contracts, you **must** exclude the macro when your contract is being built as a library:

```rust
#[cfg(not(feature = "no-entrypoint"))]
x1_security_txt::security_txt! {
    // ... your security.txt fields
}
```

### Format Specification

This crate uses a macro to construct one long security.txt string. It begins with the start marker `=======BEGIN SECURITY.TXT V1=======\0`, and ends with the end marker `=======END SECURITY.TXT V1=======\0`. In between is a list of strings, delimited by nullbytes. Every pair of two strings forms a key-value pair.

All values need to be string literals that may not contain nullbytes. The contract should not include the security.txt markers anywhere else, otherwise naive parsers might fail.

## 🔒 Security of This Crate

To minimize dependencies, the security.txt parser is disabled by default, and will only be built if the feature `parser` is set.

Literally all this crate does is define a single macro:

```rust
#[macro_export]
macro_rules! security_txt {
    ($($name:ident: $value:expr),*) => {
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
```

If you want, you can just copy this into your contract instead of depending on this crate.

### Additional ELF Section

In addition to inserting the security.txt string into the binary, the macro creates a new `.security.txt` ELF section via the `#[link_section]` attribute. Because of how Rust strings work, it is not easily possible to place the entire string in a separate ELF section, so this is simply a tuple of a pointer to the actual string and its length.

ELF-aware parsers can thus simply look at this section and are not required to search the haystack for the security.txt markers.

Since X1 may move away from ELF binaries in the future, this section is optional in the standard.

## 📝 Example Security Policy

Bug bounty policies can be a bit daunting to write. For a good and thorough example, take a look at Solana Foundation's SECURITY.md. But even a very brief policy is better than none. A starting point might be something like:

> We pay a bug bounty at our discretion after verifying the bug, up to 10% of value at risk, limited by a maximum of $x. This bounty is only paid out if details about the security issues have not been provided to third parties before a fix has been introduced and verified. Furthermore, the reporter is in no way allowed to exploit the issue without our explicit consent.

If you don't pay bounties, which might be sensible for toy projects that don't handle much value, you can also put something like:

> We do not pay a bug bounty.

## 📚 Resources

- **X1 Explorer:** [explorer.mainnet.x1.xyz](https://explorer.mainnet.x1.xyz)
- **Example Program:** [verifyZt9Hkg3sscFx6xYy16BN9cQB3UfnGh55D8pXh](https://explorer.mainnet.x1.xyz/address/verifyZt9Hkg3sscFx6xYy16BN9cQB3UfnGh55D8pXh/security)
- **Original Solana Version:** [solana-security-txt](https://github.com/neodyme-labs/solana-security-txt)
- **Security.txt Standard:** [securitytxt.org](https://securitytxt.org/)

## 📄 License

Licensed under either of

* Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## 🙏 Credits

This crate is based on [solana-security-txt](https://github.com/neodyme-labs/solana-security-txt) by [Neodyme Labs](https://neodyme.io/). We extend our sincere gratitude to Neodyme Labs for their pioneering work in on-chain security.txt for Solana, which laid the foundation for this X1-native implementation.

---

**Questions or Issues?** Please open an issue on [GitHub](https://github.com/Xenian84/x1-security-txt/issues).
