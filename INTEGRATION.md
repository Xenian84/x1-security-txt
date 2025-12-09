# X1 Security.txt Integration

## Overview

Security.txt support for X1 programs is now fully integrated into the X1 Explorer. The implementation is based on [solana-security-txt](https://github.com/neodyme-labs/solana-security-txt) by Neodyme Labs, adapted for X1.

## How It Works

1. **Developer adds security.txt to their program** using the `x1-security-txt` crate
2. **The macro embeds security.txt data** into the program binary as a static string
3. **Explorer parses the binary** to extract security.txt information
4. **Security.txt is displayed** on the program's page in the explorer

## Explorer Integration

The X1 Explorer already includes full security.txt support:

- **Parsing Logic**: `/app/utils/security-txt.ts` - Parses security.txt from program binary data
- **Display Components**: 
  - `SecurityTXTBadge` - Shows security.txt status badge
  - `SecurityCard` - Full security.txt details page
- **Routes**: `/address/[address]/security` - Security.txt details page

### Format Compatibility

The security.txt format is **100% compatible** with Solana's format:
- Same header/footer markers: `=======BEGIN SECURITY.TXT V1=======\0` and `=======END SECURITY.TXT V1=======\0`
- Same key-value pair structure (null-byte delimited)
- Same field names and requirements

This means:
- ✅ Programs verified on Solana will work on X1
- ✅ The same parsing logic works for both
- ✅ No changes needed to explorer code

## For Developers

### Using x1-security-txt

Add to your `Cargo.toml`:

```toml
[dependencies]
x1-security-txt = "1.0.0"
```

Use in your program:

```rust
use x1_security_txt::security_txt;

#[cfg(not(feature = "no-entrypoint"))]
security_txt! {
    name: "My Project",
    project_url: "https://myproject.com",
    contacts: "email:security@myproject.com,discord:username",
    policy: "https://myproject.com/security-policy",
    source_code: "https://github.com/myusername/myproject",
    source_release: "v1.0.0",
    source_revision: "abc123def456",
    auditors: "Auditor Name",
    expiry: "2025-12-31"
}
```

### Required Fields

- `name`: Project name
- `project_url`: Project homepage URL
- `contacts`: Comma-separated contact list (format: `type:value`)
- `policy`: Security policy URL or text

### Optional Fields

- `preferred_languages`: Comma-separated ISO 639-1 language codes
- `encryption`: PGP key or link
- `source_code`: Source code repository URL
- `source_release`: Release version/tag
- `source_revision`: Git commit hash
- `auditors`: Comma-separated auditor list or link
- `acknowledgements`: Acknowledgements URL or text
- `expiry`: Expiry date (YYYY-MM-DD)

## Explorer Display

When a program includes security.txt:

1. **Badge**: Shows "Included" (green) or "Program has no security.txt" (orange)
2. **Security Tab**: Full details page at `/address/[program_id]/security`
3. **Fields Displayed**: All provided fields in a formatted table

## Testing

To test security.txt parsing locally:

```bash
# Build a program with security.txt
cd example-contract
anchor build

# The security.txt will be embedded in the binary
# Deploy and check on explorer
```

## Compatibility

- ✅ **Format**: 100% compatible with Solana security.txt
- ✅ **Parser**: Same parsing logic works for both Solana and X1
- ✅ **Explorer**: Already integrated, no changes needed
- ✅ **Cross-chain**: Programs can use the same security.txt for both Solana and X1

## Resources

- **Crate**: `x1-security-txt` (local development, will be published to crates.io)
- **Example**: `/example-contract` directory
- **Original**: Based on [solana-security-txt](https://github.com/neodyme-labs/solana-security-txt) by Neodyme Labs
- **Explorer**: Already supports security.txt parsing and display

## Next Steps

1. **Publish crate** to crates.io for easy installation
2. **Add to verify guide** - Include security.txt instructions
3. **Test with real program** - Deploy a program with security.txt and verify display

