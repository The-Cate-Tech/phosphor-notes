# Security

## Reporting

Please report security problems privately: open the
[Security tab](https://github.com/The-Cate-Tech/phosphor-notes/security) and choose **Report a
vulnerability**. If that button isn't there, open an issue that only asks for a private
contact, and leave the details out of it. Say what happens, on which version, and how to
make it happen.

## How this is checked

**Every week**, an automatic scan looks for leaked secrets (gitleaks, the whole git
history) and dependencies with known vulnerabilities (OSV-Scanner).
The results are public under [Actions](https://github.com/The-Cate-Tech/phosphor-notes/actions/workflows/security-scan.yml).

**Every release** comes with `SHA256SUMS`, so you can check that your download arrived intact.

## Locked notes

Encryption is the `age` format (scrypt for PINs, ChaCha20-Poly1305 for content), through the
`age` Rust crate. Nothing home-made. What a PIN does and doesn't protect against:
[PRIVACY.md](PRIVACY.md). This app has had no outside security review. No scan catches
everything, so reports are welcome.

## Supported versions

Only the newest release gets fixes.
