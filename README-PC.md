# Spiral PC (Windows) — Tauri 2 + WebView2

© 2026 Spiralstartup · Tutti i diritti riservati.

## Cosa è, detto onesto

- Finestra nativa Windows (Tauri 2, motore WebView2 di Microsoft) che carica
  la Spiral vera da `https://spiral-ccq.pages.dev/`: stesso server, stesso
  database D1, stessi account dell'APK. Aggiornamenti dell'app web arrivano
  subito, senza reinstallare.
- **Non è un'app offline**: server e database non sono dentro l'installer.
  Senza internet Spiral PC non funziona (come l'APK Android).
- **Non è ancora compilato**: questa è la struttura pronta. Installer vero
  esiste solo dopo la build GitHub Actions su Windows e la prova su PC vero.
  Finché non è provato, nella sezione Download del sito resta lo stato vero
  attuale (.url / in arrivo), niente «scarica l'installer» anticipato.

## Struttura

```
pc/
  .github/workflows/build-windows-unsigned.yml   build CI Windows
  spiral-pc/
    package.json                  CLI Tauri 2
    src/index.html                pagina locale di attesa/offline (fallback)
    src-tauri/
      Cargo.toml                  crate Rust (tauri 2)
      build.rs
      tauri.conf.json             Spiral, dev.spiral.app, NSIS+MSI, WebView2
      capabilities/default.json   permessi minimi, nessuna API al sito remoto
      icons/icon.png              icona 1024 vera dell'app
      src/main.rs                 avvio finestra
```

La finestra principale punta direttamente all'URL di produzione; la pagina
locale in `src/` è solo fallback dichiarato, non una copia dell'app.
Il sito remoto **non** riceve API Tauri/native: capability minima, nessuna
esposizione di filesystem/shell alla pagina web.

## Build (gratis, senza account nuovi se GitHub è già di SKiLL)

1. Repo GitHub (es. `spiral-pc`) con root = contenuto di questa cartella `pc/`.
2. Actions → «Spiral Windows unsigned» → Run workflow (manuale, mai automatico
   a ogni push, per non consumare minuti free).
3. Artefatti: installer NSIS `Spiral_1.0.0_x64-setup.exe`, `Spiral_1.0.0_x64_en-US.msi`,
   `Spiral.exe` portable, `SHA256SUMS.txt`. Retention 30 giorni.
4. Prova su PC Windows vero prima di distribuire: installazione utente
   corrente (niente admin), primo avvio, login, sessione che resta, Home,
   Profilo, Crea, camera/microfono se WebView2 li concede, disinstallazione.
   WebView2: l'installer NSIS usa il bootstrapper Microsoft (scarica il
   runtime se manca; su Windows 11 e Windows 10 aggiornato è già presente).

## Limiti installer unsigned (da dichiarare sempre)

- **SmartScreen**: senza firma codice a pagamento, Windows mostra
  «Windows ha protetto il PC / autore sconosciuto». L'utente deve premere
  «Ulteriori informazioni → Esegui comunque». Alcuni antivirus possono
  segnalarlo finché non ha reputazione. Non è un virus, ma non va nascosto.
- **Smart App Control** (Windows 11, se attivo) può **bloccare** del tutto
  app unsigned: in quel caso l'installer non parte e non c'è «esegui comunque».
- Togliere questi avvisi richiede un certificato di firma codice a pagamento
  (OV/EV) o pubblicazione Microsoft Store: nessuno dei due è attivo/comprato.
  SKiLL non vuole pagare ora: si distribuisce unsigned dichiarandolo.
- macOS: questa struttura Tauri può compilare anche `.dmg`, ma unsigned
  Gatekeeper lo blocca («app danneggiata/non verificata») e la notarizzazione
  richiede Apple Developer 99 $/anno. Per Mac resta la PWA Safari
  «Aggiungi al Dock» finché non si decide diversamente.

## Versione e aggiornamenti

- Versione iniziale `1.0.0`, identifier `dev.spiral.app` come Android/iOS.
- Nessun auto-updater configurato: gli aggiornamenti della piattaforma web
  sono immediati dal server; un nuovo installer serve solo se cambia il
  guscio nativo (icona, finestra, permessi). Se un domani serve l'updater
  Tauri, richiede chiavi di firma updater da custodire dal proprietario.
