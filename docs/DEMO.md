# Judge walkthrough and recording plan

## Try it without a wallet

Run `cargo run --locked` in the backend directory. Open the URL printed in the terminal. The examples below are synthetic. **Never pay the sample address or any QR made from it.**

| Time | On screen | What to explain |
| --- | --- | --- |
| 0–10 s | Open **Inspect link** and press **Try example**. The short encoded string becomes a readable phone number. | “A shielded payment can still start with a readable link. Anyone who gets this QR can decode the memo.” |
| 10–25 s | Open **Memo inspector** and press **Try example**. Show the email, phone and ID. Switch to Russian or Kazakh, then back. | “Rust finds three details on this computer. Switching languages preserves my draft.” |
| 25–40 s | Open **Create request**. Keep Testnet, paste the encoding fixture below and enter `0.001`. Press **Generate link**. | “The request fails because the backend checks the memo independently. The Sapling warning is a separate compatibility check.” |
| 40–55 s | Press **Review memo**, then **Redact all**. Select **Use in request**. | “The app masks the three details and scans again. I still need to check names and addresses myself.” |
| 55–75 s | Press **Generate link** and **Inspect this link**. Show the complete recipient, amount and revised memo. | “The QR contains a ZIP 321 request. Rust decoded the result before displaying it. No funds moved.” |
| 75–90 s | Show the test summary and clear the session. | “The test suite checks Unicode, payment rules, redaction and the local API. Pattern matching has limits. Here are the missed categories.” |

Testnet **encoding fixture for local parsing only**. This is a test string with a checksum. It is not a wallet under your control.

```text
ztestsapling1quyqjzstpsxsurcszyfpx9q4zct3sxg6rvwp68slyqsjygeyy5nzw2pf9g4jctfw9ucrzm8sp9w
```

A second inspection example includes a transparent second destination. Paste the entire line into **Inspect link**. Expect two payments with different amounts and a warning on the second.

```text
zcash:ztestsapling1quyqjzstpsxsurcszyfpx9q4zct3sxg6rvwp68slyqsjygeyy5nzw2pf9g4jctfw9ucrzm8sp9w?amount=0.001&address.1=tmAMWUnnjjpM7TDb81PykSxGJpThsw453ND&amount.1=0.002
```

**Manual redaction test.** Enter `Lunch with Dana`. No supported pattern is expected. Select only `Dana` and press **Redact selection**. The result should read `Lunch with […]`. This is a useful way to show the limits of automated detection.

## Optional testnet recording, still pending

1. Use two testnet wallets or accounts under your control. Confirm both are synchronized on the same test network and support the receiving address and ZIP 321. Do not use mainnet funds.
2. The event materials list the [Valar testnet faucet](https://faucet.testnet.valargroup.dev/). If needed, request TAZ using a public **testnet** receiving address only. A faucet can see the requested address and other network metadata. Never disclose a seed, private key or viewing key.
3. Start a fresh Veilnote session. Replace all example addresses with your own testnet unified receiving address with a wallet-supported shielded receiver. Enter an amount your test balance can cover, allowing for wallet fees. Use a harmless memo such as `Veilnote demo 01`.
4. Scan the generated QR in the sending wallet. Check network, complete recipient, amount and memo on the wallet’s confirmation screen. Stop if anything differs or the wallet falls back to a public destination.
5. Only if you choose to perform the separate transfer, confirm it in the testnet wallet. Verify the received memo in the receiving wallet after synchronization. A transaction ID by itself cannot prove what a shielded memo contained.
6. Record the date, wallet versions, expected and observed results, and whether the transfer was confirmed. Use screenshots with keys, unrelated balances, addresses and other personal information cropped out. Only include a transaction ID in public evidence if you accept the metadata exposure. No transfer has been performed as part of the bundled tests.

## Before submission

- Confirm the registered team name, roles, AI disclosure and event cutoff. The timings above are a suggested script, not an event requirement.
- Record only synthetic examples. Hide notifications, browser bookmarks and wallet backups.
- Re-run the tests on the intended source version. Exclude build output, environments, personal wallet material and private recordings.
- At release time, provide judge access to the repository, the exact submitted commit identifier and the published README checklist through Build Weekend. Confirm the submission details against the final form. The supplied rules say no live presentation is required.

