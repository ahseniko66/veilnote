# Submission checklist

## 1. Record the walkthrough

1. Open the extracted veilnote folder in VS Code. Open Terminal → New Terminal. Run the following commands.
   
   ```powershell
   cd backend
   cargo test --locked -- --nocapture
   cargo run --locked
   ```
2. Leave the terminal open. Open http://127.0.0.1:8787 and select English. Close unrelated tabs and turn off notifications. Keep the test address from [DEMO.md](DEMO.md) available to paste. Never pay the fixture.
3. On Windows, use Snipping Tool → Record → New. Select the browser area and turn on microphone audio if available. Alternatively use OBS with a window capture and microphone. Record a few seconds and check sound before the full take. You do not need a face camera.
4. Follow the timed script in [DEMO.md](DEMO.md). Use synthetic text only. Start with the incoming link, show the blocked request, redact the memo and inspect the generated QR link. The suggested 90 seconds is flexible.
5. Stop and save the video outside this project. Play it back. Check the text is legible and the demo clearly says no funds moved. For a real testnet demonstration, follow the separate checklist in DEMO.md first.
6. If the submission asks for a video URL, use a link judges can view without requesting access. Check it in a private window.

## 2. Telegram draft

**Veilnote — check a Zcash memo before sharing it**

Can you spot a phone number in a QR code? Anyone who gets a Zcash payment request can decode its memo, even if the eventual payment is shielded.

I built Veilnote to catch that before a link is shared. In the demo, I open a sample request, uncover a phone number, then show how the Rust backend blocks a new request until the flagged details are removed. I generate a QR and read the revised memo back.

The app runs locally in English, Russian and Kazakh. It uses zcash_address, zcash_protocol and zip321. It can also flag transparent receivers and show multiple recipients.

52 Rust tests passed. I checked the scanner against 6,800 synthetic messages. It can miss names and street addresses, so you can select and redact them manually. This demo uses test fixtures. No funds moved.

Team — Sena
Category VI · Developer Tools & Infrastructure
AI assistance — Claude and ChatGPT/Codex helped with code, design, tests and documentation.
GitHub — [repository URL]
Commit — [full commit hash]
Demo — [video link or attach video]

## 3. Publish only when ready

Use these commands only for the new, extracted project folder and a new empty GitHub repository. If you already have a Git repository, use its existing remote and history instead. Do not run these steps inside a parent repository.

1. Confirm your registered name and role in README.md. Check the recording and AI disclosure. Keep recordings, private notes, keys and wallet files outside the folder.
2. On GitHub, select New repository. Name it veilnote. Choose public or give judges access if private. Leave README, license and gitignore unchecked. Copy the HTTPS URL.
3. Open a fresh terminal at the folder containing README.md. Check the file list. Then initialize the repository, stage and review the files.

```powershell
Get-ChildItem -Force
git init -b main
git add .
git status --short
git diff --cached --stat
```

4. Stop if any personal files, wallet data or backend/target files are listed. Once the list is correct, replace YOUR_USERNAME with your GitHub username and run

```powershell
git commit -m "Build Veilnote local Zcash memo inspector and ZIP 321 tools"
git remote add origin https://github.com/YOUR_USERNAME/veilnote.git
git push -u origin main
git rev-parse HEAD
git ls-remote origin refs/heads/main
```

5. Complete GitHub sign-in if prompted. Confirm the local and remote hashes match. Copy all 40 characters from git rev-parse HEAD into the submission and Telegram draft. If you change the code afterward, push the new commit and update the hash everywhere.
6. Check the repository, README and video access. Submit through Build Weekend by the event cutoff. A Telegram post alone does not submit the project.
