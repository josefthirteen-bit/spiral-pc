# Spiral PC nativa 1.0020 — build gratis
Versione Spiral 1.0020 = semver Tauri/Cargo 1.20.0. Stesso server/account: https://spiral-ccq.pages.dev/
Internet obbligatorio. Nessuna pubblicazione/pagamento in questo pacchetto.

## GitHub Actions gratis (consigliato)
1. Carica il contenuto di questa cartella nella root del repo `spiral-pc` (`.github/` + `spiral-pc/` + README).
2. Actions → **Spiral Windows unsigned** → Run workflow: NSIS EXE + MSI + portable.
3. Actions → **Spiral Mac+Linux unsigned** → Run workflow: DMG universal + AppImage/.deb/.rpm.
   Oppure workflow singoli macOS/Linux. Artefatti 30 giorni con SHA256SUMS.txt.
4. Verifica SHA, installa su PC veri, prova finestra/tray/notifiche/download/spiral://post/1/offline/aggiornamenti.
5. Solo dopo build riuscite: aggiorna downloads.json con `piattaforme.pc.versione: "1.0020"` e link reali.

Unsigned: Windows SmartScreen “Ulteriori informazioni → Esegui comunque”; Mac Gatekeeper tasto destro → Apri; Linux AppImage `chmod +x`.

## Locale
Prerequisiti: Node 20, Rust stable, dipendenze Tauri del sistema.
```sh
cd spiral-pc
npm install
npx tauri icon src-tauri/icons/icon.png
npm run build:windows   # su Windows
npm run build:macos     # su Mac
npm run build:linux     # su Linux: libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf libssl-dev
```
