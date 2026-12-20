# Test report

Reference run on Linux x86-64, Rust and Cargo 1.100.1, Chromium 158 in headless mode. These are local integration results. No testnet transaction, wallet compatibility certification or independent security audit is represented here.

## Rust checks

From the project root

```sh
cd backend
cargo test --locked -- --nocapture
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

| Suite | Passed | What it exercises |
| --- | ---: | --- |
| Library and scanner unit tests | 25 | Typo rejection, exact amounts, Luhn, phone formats, Cyrillic offsets, UTF-8 byte boundaries and request decoding |
| Dataset tests | 3 | Span integrity, held-out metrics and regression checks across the three data splits |
| Privacy integration tests | 17 | Mixed receivers, opaque memos, exact amount boundaries, mixed networks, secondary payment details, multi-recipient requests, published ZIP 321 fixture, metadata and adjacent identifiers |
| HTTP integration tests | 7 | Real server, local Host and Origin checks, storage headers, size and schema checks, no marker in captured diagnostics and direct request rejection |
| **Total** | **52** | **No ignored tests** |

Each HTTP test launches the compiled binary on an available loopback port and terminates it afterward. No API key or running service is needed.

## What the detection numbers mean

A correct hit must have the same type, start and end as a label. Partial redaction earns no credit. Precision is correct hits divided by all hits. Recall is correct hits divided by all labelled entities. A type with no detections has undefined precision. The console uses zero for that case.

| Category | Exact hits / labels in the full corpus |
| --- | ---: |
| Email | 950 / 950 |
| Phone | 897 / 897 |
| ID number | 482 / 482 |
| Card or KZ account pattern | 472 / 472 |
| Zcash-like address | 451 / 451 |
| Date pattern | 437 / 437 |
| Person | 0 / 1,927 |
| Street address | 0 / 481 |
| **All types** | **3,689 / 6,097** |

- **300 test messages** contained 372 labelled spans. 243 matched exactly, with no extra detections and 129 misses. Precision was 100% and recall was 65.3% on this split.
- **6,800 total messages** contained 6,097 spans. Overall recall was 60.5%. The difference is due to the mix of labels. The test split has no labelled dates or Zcash addresses.
- The shipped data was generated from templates. Many harmless rows repeat and structured values follow predictable formats. The rules were developed with knowledge of the generator. Treat these numbers as regression evidence. They do not estimate performance on real customer text.
- The unchanged data files are the reference for testing. To experiment with new synthetic data, use the root `requirements.txt` with Python and run `python data_gen/generate.py --out generated-data`. Faker versions can change generated strings. Keep the reference data intact for comparison.

## Optional browser and QR checks

Use a separate terminal at the **project root**. In a Python environment, run

```sh
python -m pip install -r qa/requirements.txt
python -m playwright install chromium
python qa/browser.py
```

Set `VEILNOTE_CHROMIUM` to the full path of an installed Chromium executable if you prefer it. The reference run used a separate Chromium executable. The script builds the app, starts it on an available local port and closes it after the checks.

- Check all three tabs in English, Russian and Kazakh at 320, 390, 768, 1024 and 1440 pixels. These are 45 layout combinations, not 45 independent Rust tests.
- Remove a single detection and the remaining detections, then manually redact text after an emoji. Verify the draft follows the user into the builder.
- Generate a QR from a test address. Read its rendered pixels with ZXing-C++ and compare the URI and independently decoded memo with the expected text. Inspect the same URI in the app and verify the amount of one zatoshi.
- Edit the draft and confirm the QR disappears. Attempt a flagged memo, 514-byte memo, wrong network and transparent memo and check that the server blocks them.
- Inspect an example with a phone number, a multi-payment URI, markup in a label, and an invalid URI. Verify that markup stays inert and prior results disappear.
- Hold a successful scan response, edit the memo and release the old response. Confirm the new draft remains unscanned.
- Clear the session and check the form fields and Web Storage. Disable the local service connection and verify that no clean result appears. Check that all page requests observed by Playwright stayed on the local origin.

## Interpreting the evidence

A QR round trip establishes that a second implementation can read the QR and recover the text encoded in this example. The Rust parser also reads a published [ZIP 321](https://zips.z.cash/zip-0321) example. Neither check demonstrates that a particular wallet will choose a shielded receiver or that a payment has settled. The [manual checklist](DEMO.md) keeps those steps separate.
