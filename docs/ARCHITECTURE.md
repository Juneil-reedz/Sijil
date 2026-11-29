# Sijil — Architecture

Sijil is an offline desktop **student information and enrollment system** for a college
registrar's office. Everything is stored in one SQLite file on the computer; nothing is sent
anywhere.

## Stack

| Layer | Technology |
|---|---|
| Desktop shell | Tauri 2 (WebView2 on Windows, WebKitGTK on Linux) |
| Frontend | Plain JavaScript modules + CSS, bundled with Vite |
| Backend | Rust, `rusqlite` (bundled SQLite), `argon2` password hashing |
| Installers | GitHub Actions → NSIS `.exe` + `.msi` (Windows), `.deb`/`.AppImage` (Linux) |

The frontend talks to the backend through **one** Tauri command, `api(cmd, args)`. The Rust
`dispatch` function routes `cmd` to the right handler and checks the signed-in user's role
first. The same `dispatch` is served over HTTP by a small **dev bridge** binary
(`npm run bridge`), so the UI can run in an ordinary browser during development and in the
Playwright end-to-end test, against the real Rust logic and a real database.

```
React screens ──api.ts──► invoke("api")  ──► dispatch(cmd,args) ──► SQLite (enrollr.db)
                    └──► fetch /api (dev) ──► devbridge ─┘
```

## Data model

```
users ── audit_log                         settings (key/value)
                                          fee_items, scholarships

programs ──< curriculum >── subjects ──< prerequisites (subject → required subject)
   │                           │
students                    sections (class offering: subject + block code + term)
   │                           └──< schedules (day, start, end, room)
   │        terms
   │          │
   └──< enrollments (one per student per term) ──< enrollment_subjects (section, grade)
              ├──< enrollment_fees (misc fees copied at assessment time)
              └──< payments (OR number, amount, method, void flag)
```

Key rules enforced in Rust (`src-tauri/src/enroll.rs`, `academics.rs`):

* A student has at most one enrollment per term; the term must be open for enrollment.
* **Prerequisites** must have been passed (grade 1.00–3.00) in an earlier term. Admins and
  registrars can override with a reason, which is written to the audit log.
* A subject already passed, or already in the load, cannot be added again.
* **Section capacity** counts every student holding a seat (draft or enrolled).
* **Schedule conflicts**: a student's sections may not overlap in time on the same day.
  When creating schedules, the **room** and the **instructor** may not be double-booked.
* **Unit cap**: the load may not exceed the enrollment's maximum units (default from Settings).

### Assessment

`tuition = units × tuition rate` (rate copied onto the enrollment when it's created) +
lab fees of the subjects + misc fees (copied from fee items) − scholarship discount
(% of tuition). Balance = assessment − valid payments.

### Grades

Philippine college scale: 1.00, 1.25 … 3.00 (passing), 5.00 (failed), INC, DRP.
GWA = Σ(grade × units) ÷ Σ(units) over numeric grades.

## Account

One administrator account (default `admin` / `admin123`), changed in School setup → Admin account.
The current password is always required to change the username or password.

## Files on disk

`%APPDATA%\com.kulliyatud.sijil\` holds `sijil.db`, `backups\` (automatic backup on first start
each day, plus manual ones) and `exports\` (CSV files).
