# Spiral Mac DMG + Linux AppImage/deb — gratis via GitHub Actions

Versione Spiral 1.0018 (semver Tauri/Cargo 1.18.0). Stesso server/account Android/iOS.
Internet obbligatorio.

## Pubblicazione nel repo
Caricare il contenuto di questa cartella nella root del repo pubblico
`josefthirteen-bit/spiral-pc` (cartelle `spiral-pc/` e `.github/workflows/`),
poi GitHub > Actions > "Spiral Mac+Linux unsigned" > Run workflow.
Artefatti scaricabili dalla run: Spiral-macos-unsigned (DMG universal),
Spiral-linux-unsigned (AppImage + .deb + .rpm), con SHA256SUMS.txt.

## Limiti onesti
- DMG non firmato/notarizzato (notarizzazione = Apple Developer a pagamento):
  su Mac tasto destro sull'app > Apri, oppure Impostazioni > Privacy e sicurezza > Apri comunque.
- Linux: AppImage eseguibile con chmod +x; .deb per Debian/Ubuntu, .rpm per Fedora.
  Dipendenze WebKitGTK dichiarate nel pacchetto.
- Nessuna prova su Mac/Linux veri finché gli artefatti non sono installati e aperti.
