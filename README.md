# SessionLeaf

SessionLeaf is an offline desktop register for independent counsellors in Germany.
Record visits, settle payments and print invoices without an online account.
The interface and invoices support English, German and Greek.

**Development preview. Use fictional records only.** The app needs native platform
testing, a privacy and security review and a review of its invoice templates and
tax scenarios before use with real clients.

[Desktop downloads for Windows, macOS and Linux](https://github.com/artnoage/sessionleaf/releases)

Follow two visits and one payment in [English](docs/demo.md#english),
[Deutsch](docs/demo.md#deutsch) or [Ελληνικά](docs/demo.md#ελληνικά).
The screenshots show how a €100 transfer leaves €20 due on a €120 invoice.

![Fictional sessions with earnings, payments and invoices in the daily register](docs/today.png)

## Try a day in the demo

1. Open SessionLeaf and choose **Try the demo** on the [welcome screen](docs/welcome.png).
   The example practice stays in memory. Leaving it discards your changes.
2. On **Today**, press `/`, type a name and press Enter to select a client.
   Check the suggested fee and press Enter again to record the visit.
3. Choose **Mark paid** for the full amount. Use **Outstanding** for partial payments,
   an advance or one transfer covering multiple visits.
4. Choose **Create** in the invoice column. Check the recipient, service dates,
   VAT and amount due. Issue the invoice once. Open the saved PDF in a PDF viewer
   for printing, or save the same original again from **Invoices**.
5. In **Finances**, switch between month and year. Export the financial activity
   as CSV or Excel, or save a one-page PDF with totals only.

Fees count on the session date. Payments count on the date money changes hands.
Issuing an invoice leaves both figures unchanged. Cancelling an invoice retains
the original and creates a linked cancellation document.

## Setting up a test practice

**Start a practice** creates a local SQLCipher database. Save the recovery key
separately. There is no account service to reset a forgotten password. Pick a
first service and fee or skip that step. **Clients** can preview a CSV or Excel
list, match its columns and skip duplicate names.

Enter the practice address, tax identifier, invoice series and payment terms in
**Settings** before issuing. Confirm tax treatment, any change date, the tracking
year, opening receipts and limits for the practice with a tax adviser. The
turnover display is an estimate. It cannot determine a person's VAT obligations.
The invoice workflow is limited to domestic private recipients. Structured
business invoicing, tax returns, clinical records and direct email are outside
this preview.

- Completed changes save locally. Incomplete forms are autosaved after a brief
  pause. Resume the last draft after unlocking.
- Under **Settings → Backups & transfer**, choose an external drive or a suitable
  OneDrive folder for encrypted snapshots. Keep the live database on this computer.
  Check cloud uploads separately. A local backup alone will not survive disk loss.
- Use **Move practice** to switch computers. Restore the transfer file on the
  other device. The source becomes read-only. Only one copy should be active.
  Check numbering and balances before issuing after any restore.
- Saved PDFs, spreadsheets and extracted receipts are unencrypted. Store them
  securely. Keep a separate archive of issued documents.

## Build from source

Use Node.js 24 or newer, npm, stable Rust with Cargo and the
[Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.
On Linux the build uses WebKitGTK 4.1, GTK 3 and OpenSSL development libraries.
The file chooser needs a working desktop portal or Zenity. The Windows build
includes OpenSSL and needs Perl and the C++ build tools.

```sh
npm ci
npm test
npm run tauri dev
```

`npm test` checks the Svelte interface, runs the report tests, builds the
frontend and runs the Rust tests. For a release-mode binary with embedded
assets, run `npm run tauri build -- --no-bundle -- --locked`. The output is
under `src-tauri/target/release/`.

The manual [desktop workflow](.github/workflows/desktop.yml) targets a Windows
installer, a universal macOS app and a Debian package. It creates short-lived
test artifacts. It does not publish releases or notarize macOS builds.

The backend is Rust with Tauri, rusqlite and SQLCipher. Krilla renders PDFs
locally using bundled Noto Sans. The interface uses Svelte and TypeScript.
Selected third-party licenses are in [NOTICE.txt](public/NOTICE.txt).

## License

SessionLeaf is free software under the [GNU General Public License, version 3](LICENSE)
(GPL-3.0-only). The program is distributed without warranty. Bundled fonts,
icons and third-party libraries retain their own licenses.
