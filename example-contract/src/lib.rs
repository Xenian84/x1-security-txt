use anchor_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

#[program]
pub mod example_contract {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Example contract initialized");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

// Include security.txt only when not building as a library
#[cfg(not(feature = "no-entrypoint"))]
x1_security_txt::security_txt! {
    name: "Example Contract",
    project_url: "https://example.com",
    contacts: "email:security@example.com,discord:example#1234",
    policy: "https://example.com/security-policy",
    source_code: "https://github.com/example/example-contract",
    source_release: "v1.0.0",
    source_revision: "abc123def456",
    auditors: "Example Auditor",
    expiry: "2025-12-31"
}
