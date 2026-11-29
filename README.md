# Sijil سجل

**Student information and enrollment system of Kulliyatud Dirasat Al Islamiyya (College of Islamic Studies).**

Sijil is an offline Windows desktop app for the Registrar's Office and the Cashier. All records are stored in one SQLite database on the computer, with an automatic backup every day.

## Download

Get the newest installer from [Releases](../../releases/latest): `Sijil_x.y.z_x64-setup.exe` (recommended) or the `.msi`.

First sign-in: **admin** / **admin123**. Change it right away in **School setup → Admin account**.
To try Sijil with sample data: **School setup → Backups → Load sample data** (only on an empty database).

## What it does

- **Students:** records with program, year level, status, contacts and guardian; search by name or school ID; export to Excel (CSV).
- **Enrollment:** find a student by name or school ID, add classes or a whole block section. Every class is checked for prerequisites (with an override and reason), seats, schedule conflicts and the unit limit. Scholarships, assessment, and a printable Certificate of Registration.
- **Classes:** sections with days, times, rooms and instructors. Rooms and instructors can't be double-booked, and Friday's Jumu'ah prayer block is kept free.
- **Cashier:** balances, payments with OR numbers (no duplicates), voiding with a reason.
- **Grades:** encode by class on the 1.00–5.00 scale with INC and DRP; search grades across any school year or semester; GWA ranking and Dean's list.
- **School setup:** school names (English and Arabic), tuition per unit, max units, Jumu'ah block, school years and semesters, programs, subjects and prerequisites, fees, scholarships, the admin account, and backups.
- **Updates and feedback:** installed copies update themselves from GitHub Releases; feedback goes to the developer.

## Development

Requires Node 22 and Rust.

```bash
npm install
npm run tauri dev          # the desktop app
# or, in a browser:
npm run bridge             # the Rust backend over HTTP, data in .devdata/
npm run dev                # then open http://localhost:5173
npm run test:rust          # backend tests
node tests/e2e.mjs         # end-to-end run (needs bridge + dev running, and Chrome)
```

Layout: `src/` is the interface (plain JavaScript + CSS), `src-tauri/src/` the Rust backend (`api.rs` routes every command). See `docs/ARCHITECTURE.md`.

## Releasing

Pushing to `main` builds the Windows installers on GitHub Actions and attaches them to the release for the version in `src-tauri/tauri.conf.json`. Raise the version (also in `Cargo.toml` and `package.json`) and edit `RELEASE_NOTES.md` and `UPDATE_NOTES.md` to publish an update.

Repository secrets (Settings → Secrets and variables → Actions):
- `TAURI_SIGNING_PRIVATE_KEY`: signs installers so installed copies can update. Without it, builds still work but don't update themselves.
- `WEB3FORMS_KEY`: lets feedback be sent straight from the app. Without it, feedback opens Gmail.

Developed by Fatima Reedzqha Asaad.
