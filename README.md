# Veilnote

**Check a Zcash memo before sharing a payment link.** A receipt email or phone number can identify someone even when a payment uses shielded outputs. Veilnote flags recognizable details, lets you redact them, and checks the final memo again before creating a ZIP 321 link and QR code.

Category VI · Developer Tools & Infrastructure

**Quick start** — Extract the whole folder. Open a terminal in the folder containing this README and run

```sh
cd backend
cargo run --locked
```

Open [http://127.0.0.1:8787](http://127.0.0.1:8787). Select **Try example**. The app should flag three details. The [judge walkthrough](docs/DEMO.md) takes about 90 seconds. No wallet, sign-in or test funds are needed for that walkthrough.

## 1. Team

- Name — Sena
- Role — Project lead and developer, responsible for the Rust backend, privacy rules, interface and testing.

## 2. Project description

Veilnote helps people who share Zcash payment requests and developers who want to check memo handling before a wallet opens. For example, a café can request the price of lunch without including a customer's phone number in the QR.

- **Memo inspector** finds structured patterns, highlights their exact text spans and supports individual or bulk redaction. Select arbitrary text and use **Redact selection** to remove a name, street address or another missed detail. The app scans the revised draft again.
- **Create request** uses that same draft. Choose the network, enter a receiving address, and optionally enter a decimal amount. Rust checks the actual inputs and refuses a flagged memo even if the browser never ran a scan. A successful request includes the link, a locally generated QR and a read-back of the encoded payment.
- **Inspect link** shows the decoded memo, labels, messages, amounts and full addresses. Multiple payments appear separately. It never opens the link in a wallet.
- The interface supports English, Russian and Kazakh. Detection uses shared rules, independent of the interface language.

## 3. Zcash integration

| Component | Role |
| --- | --- |
| `zcash_address` 0.15.1 | Parses addresses, identifies the network and checks recognized receivers through the Rust types. |
| `zcash_protocol` 0.12.1 | Handles exact zatoshis, network types, memo bytes and text versus non-text memo formats. |
| `zip321` 0.11.0 | Builds and parses requests. The serialized request must decode to the original payment before it can leave the builder. |
| `qrcode` 0.14.1 | Turns the exact URI bytes into a module matrix. The browser draws it with a four-module quiet zone. |

The builder defaults to **Testnet**. A request has one recipient and an optional positive amount up to 21 million with at most eight decimal places. An omitted amount stays unspecified. The builder deliberately excludes zero-valued payments. Text memos must fit **512 UTF-8 bytes**. A transparent destination cannot carry a memo.

The inspector supports multiple ZEC payments, rejects mixed networks and flags transparent receivers. A unified address can include both shielded and transparent options. The app reports supported options without predicting wallet selection. A Sapling-only shielded option raises a compatibility warning because NU8 restricts additions to the Sapling pool. Veilnote has no live activation or chain-state check.

**Who can see the data?** The browser and a Rust process on the same computer process the inputs. Anyone with a link or QR can decode its memo. ZIP 321 uses unpadded Base64url for the memo. Shielded transaction encryption does not protect a copy of the payment link. A recipient or someone with suitable viewing access may also read the on-chain shielded memo.

See [privacy and API notes](docs/PRIVACY.md), [ZIP 321](https://zips.z.cash/zip-0321), [ZIP 302](https://zips.z.cash/zip-0302), [ZIP 316](https://zips.z.cash/zip-0316) and [ZIP 280](https://zips.z.cash/zip-0280).

## 4. Installation

Install a recent stable Rust toolchain with Cargo from [rustup](https://rustup.rs/). On Windows with the MSVC toolchain, install Visual Studio Build Tools with Desktop development with C++ and a Windows SDK if the linker is missing. The reference run used Rust 1.100.1 on Linux.

1. Extract the complete archive or check out the project. Keep the root web files, assets and data alongside the backend folder.
2. From the project root run `cd backend`, then `cargo build --locked`. Cargo downloads the pinned dependencies on the first build.
3. No Node.js, Python, wallet, database, API key or cloud account is needed to run the app or the Rust tests. Python is optional for the browser tests and data generator.

## 5. Running the project

From the backend directory, run `cargo run --locked`. Open the exact address printed in the terminal. Keep that terminal open. Press Ctrl+C to stop. On Windows, the included `start-veilnote.cmd` runs the same command from Explorer.

- The server is bound to IPv4 loopback only. Set `VEILNOTE_PORT` to use another port, for example `$env:VEILNOTE_PORT = "8790"` in PowerShell.
- Open the HTTP URL printed by the server. Opening the HTML directly bypasses the server and cannot run the app. An unrelated hostname such as `localhost` is deliberately rejected by the Host check.
- UI assets are embedded at compile time. Restart with Cargo after editing them.
- With the dependencies cached, use `cargo run --locked --offline`. The running app uses only local assets and local API calls.

## 6. Testing

From the backend folder run

```sh
cargo test --locked -- --nocapture
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

The formatting and lint checks need the rustfmt and Clippy components. The test suite runs without a wallet. Expected result for this version is **52 passing Rust tests**. The three dataset tests include **6,800 synthetic messages** and **6,097 labelled spans**. Each correct match requires the type and both offsets to agree exactly.

The [test report](docs/TESTING.md) records results, failure cases, optional browser commands and the distinction between a QR round trip and a transaction. Follow [the demo guide](docs/DEMO.md) for the manual steps, expected results and optional testnet evidence.

## 7. Project limitations

- Detection uses patterns. It misses ordinary names, street addresses, contextual secrets and some unusual formatting. It can flag harmless numbers and dates. The 300-message synthetic test split gave **243 of 372** exact matches across all labels. There were **129 misses**, all names or street addresses. A clean scan is never a guarantee.
- This is a local preflight tool. It does not hold keys, sign, broadcast, verify address ownership or check settlement. **No live testnet payment is claimed.**
- Non-text memos are flagged as unscanned. Unsupported request extensions are rejected. A QR can be hard to read at high density. Check interoperability with the wallet you intend to use.
- There is no independent security audit. A browser extension, compromised device, screenshot or copied link can disclose inputs. Never enter private keys or seed phrases.
- The translations have been exercised for layout and function. Native-speaker review of the wording remains useful.

## 8. AI and asset disclosure

Claude (Anthropic) assisted with the initial code, synthetic data generator, tests and documentation. ChatGPT / Codex (OpenAI) assisted with engineering, privacy checks, UI design, translations, tests and documentation. No AI model receives user input at runtime.

Manrope and Cormorant Garamond are bundled from Fontsource under the SIL Open Font License. The license texts are in `assets/`. The project includes data generated with Faker. All addresses and payment links in the QA material are test fixtures. Never send funds to them.
