# Privacy and local API

## Threat model

Veilnote targets accidental disclosure while composing or reviewing payment requests on a trusted personal computer. It does not mediate other wallet actions. A user who copies a raw draft elsewhere can still share sensitive text.

| Risk | What the app does | Remaining exposure |
| --- | --- | --- |
| Personal data in a memo | Runs Rust rules and refuses to issue a link for a flagged memo. Supports replacing selections with a neutral marker. | Names, physical addresses, secrets, unusual separators and obfuscated text can slip through. Dates and account-like strings can be false positives. |
| User changes the draft after scanning | Invalidates old results and QR codes on edits. The builder independently scans its own input. | A link already copied or photographed cannot be revoked. |
| Extra recipient or misleading label | Lists each payment separately, including the full address and amount. Labels and messages are untrusted text. Rejects unrecognized extensions. | An address checksum proves neither ownership nor identity. Verify separately. |
| Non-text or unreadable memo | Shows an explicit unscanned warning. The UI treats returned content as text. | No binary decoding or safety judgment. |
| Accidental network disclosure | Binds to loopback. No external page resources, analytics, remote APIs or wallet services. Only JSON POST bodies accept submitted text. | The local HTTP connection is unencrypted. Anyone controlling the browser, device or an extension may see data. |
| Unexpected browser origin | Requires the exact loopback Host. Rejects cross-origin Origin and Fetch Metadata headers, cross-site embedding, and non-JSON submissions. No CORS opt-in. | No authentication for local clients. Local software can call the API directly. The app is unsuitable for hosting on a public server. |
| Retention | No application history, cookies, memo logs or database. Responses carry no-store. Clear session resets draft, generated content and inspection results. | No guaranteed memory erasure. Browser undo, session recovery, swap, clipboard, developer tools, screenshots and crash reports may retain data. |

Use synthetic inputs in a recording. Avoid private keys, seed phrases and genuine personal details. Check browser extensions and clipboard syncing independently. Never point this app at a remote backend.

## API contract

The server accepts an exact loopback host, such as `127.0.0.1:8787`. Use `Content-Type: application/json` for all POSTs. No query parameters. Unknown JSON fields and wrong types are rejected. The transport limit is 32 KiB. Error responses use a short code and omit submitted content. A scan response and a decoded request can still contain sensitive text.

| Method and route | Required body fields | Result |
| --- | --- | --- |
| GET `/api/health` | None | Service status |
| POST `/api/scan` | `memo` string, up to 4,096 bytes | Byte count, ordered findings and a redacted draft |
| POST `/api/validate` | `address` string | Network, type, recognized receivers, memo support and warnings |
| POST `/api/request` | `network` set to `testnet` or `mainnet`, `address` string | Validated URI, QR matrix and decoded payment. Optional `amount` and `memo` are strings. Maximum memo size is 512 UTF-8 bytes. |
| POST `/api/inspect` | `uri` string, up to 16,384 bytes | Indexed payment list with address metadata, amount, memo, label, message and warnings |

A typical scan input is

```json
{"memo":"Receipt to dana@example.org"}
```

Expected output, independent of object key order, is

```json
{"ok":true,"bytes":27,"findings":[{"kind":"EMAIL","start":11,"end":27}],"redacted":"Receipt to […]"}
```

Finding offsets are zero-based Unicode scalar positions with an exclusive end. They are neither UTF-8 byte positions nor JavaScript UTF-16 code-unit offsets. For example, a browser can use `Array.from(text).slice(start, end).join("")`. Rust enforces the protocol byte limit separately. Removing hidden formatting can expose another match, so the bulk redactor performs a second pass when needed.

## Where to extend it

- `backend/src/scan.rs` contains ordered detection rules, Luhn checking and redaction. Add a positive example, a nearby negative example, an overlap and a Unicode offset test for a new rule.
- `backend/src/address.rs` uses the official address conversion trait. Only recognized receivers are reported. Unknown-only addresses, Sprout and identifiable regtest destinations are outside the supported scope.
- `backend/src/lib.rs` builds and checks ZIP 321 requests. New payment formats must have a faithful inspector representation before acceptance.
- `backend/src/main.rs` handles loopback HTTP, response headers, embedded assets and QR creation. Fixed paths are the only assets served.
- `app.js` controls the shared draft and ignores outdated asynchronous responses. `i18n.js` contains English, Russian and Kazakh text. The HTML and CSS are separate and require no compilation pipeline beyond the Rust embed step.
