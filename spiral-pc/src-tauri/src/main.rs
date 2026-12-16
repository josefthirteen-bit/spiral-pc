// Spiral PC vera (Windows/Linux/macOS) — Tauri 2.
// Stesso server/account dell'APK Android e di iOS: https://spiral-ccq.pages.dev/
// Internet obbligatorio, database non dentro l'app.
// © 2026 Spiralstartup · Entra nel loop · Vivi fuori dagli schemi
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

const HOME: &str = "https://spiral-ccq.pages.dev/";
const HOST: &str = "spiral-ccq.pages.dev";
const MANIFEST: &str = "https://spiral-ccq.pages.dev/downloads/downloads.json";
const DOWNLOADS: &str = "https://spiral-ccq.pages.dev/downloads/";
const VERSION: &str = env!("CARGO_PKG_VERSION"); // semver Tauri 1.20.0
const VERSION_LABEL: &str = "1.0020"; // versione Spiral mostrata agli utenti

// Bridge minimo + overlay offline, iniettato solo nelle pagine (controllo host in JS).
const INIT_JS: &str = r#"
(function(){
  if (location.hostname !== 'spiral-ccq.pages.dev') return;
  window.SpiralNative = window.SpiralNative || {
    platform: 'pc', version: '1.0020',
    share: function(text,url){ if (navigator.share) navigator.share({title:'Spiral',text:text,url:url}).catch(function(){}); },
    notify: function(){}, requestNotifications: function(){},
    requestLocation: function(){}, haptic: function(){}, setBadge: function(){},
    download: function(url){ location.href = url; }
  };
  window.dispatchEvent(new CustomEvent('spiral-native-ready',{detail:{platform:'pc'}}));
  function overlay(show){
    var id='spiral-offline-overlay', el=document.getElementById(id);
    if (show && !el) {
      el=document.createElement('div'); el.id=id;
      el.style.cssText='position:fixed;inset:0;z-index:2147483647;background:#120020;color:#fff;'
        +'display:flex;align-items:center;justify-content:center;text-align:center;font-family:system-ui,sans-serif';
      el.innerHTML='<div><div style="font-size:64px;color:#c77dff">◉</div><h1>Spiral</h1>'
        +'<p>Connessione assente. Appena torna la rete, Spiral si ricarica da solo.</p></div>';
      document.documentElement.appendChild(el);
    } else if (!show && el) { el.remove(); location.reload(); }
  }
  window.addEventListener('offline', function(){ overlay(true); });
  window.addEventListener('online', function(){ overlay(false); });
  if (!navigator.onLine) overlay(true);
})();
"#;

/// spiral://post/123 -> https://spiral-ccq.pages.dev/post/123
fn resolve_deep_link(raw: &str) -> Option<String> {
    if let Some(rest) = raw.strip_prefix("spiral://") {
        let rest = rest.trim_start_matches('/');
        if rest.is_empty() { return Some(HOME.to_string()); }
        if rest.contains('\\') || rest.chars().any(|c| c.is_control() || c.is_whitespace())
            || rest.split('/').any(|seg| seg == ".." || seg == ".") { return None; }
        return Some(format!("https://{HOST}/{rest}"));
    }
    if raw.starts_with(&format!("https://{HOST}/")) || raw == format!("https://{HOST}") {
        return Some(raw.to_string());
    }
    None
}

fn show_main(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

fn navigate(app: &AppHandle, url: &str) {
    show_main(app);
    if let Some(win) = app.get_webview_window("main") {
        let js = format!(
            "location.href = {};",
            serde_json::to_string(url).unwrap_or_else(|_| "\"https://spiral-ccq.pages.dev/\"".into())
        );
        let _ = win.eval(&js);
    }
}

fn notify(app: &AppHandle, title: &str, body: &str) {
    let _ = app.notification().builder().title(title).body(body).show();
}

fn version_newer(latest: &str, current: &str) -> bool {
    let parse = |s: &str| {
        s.split('.')
            .map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>())
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    let (a, b) = (parse(latest), parse(current));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (*a.get(i).unwrap_or(&0), *b.get(i).unwrap_or(&0));
        if x != y {
            return x > y;
        }
    }
    false
}

/// Controllo aggiornamenti dal manifest pubblico. `manual=true` avvisa anche se gia' aggiornato.
fn check_updates(app: AppHandle, manual: bool) {
    std::thread::spawn(move || {
        let result = ureq::get(MANIFEST)
            .timeout(std::time::Duration::from_secs(10))
            .call()
            .and_then(|r| r.into_json::<serde_json::Value>().map_err(ureq::Error::from));
        let Ok(json) = result else {
            if manual {
                notify(&app, "Spiral", "Controllo aggiornamenti non riuscito. Riprova con connessione attiva.");
            }
            return;
        };
        let piattaforme = &json["piattaforme"];
        // Manifest live: piattaforme.pc.versione (fallback android.versione).
        // Vecchi campi windows/macos/linux restano supportati se aggiunti.
        let latest = piattaforme["pc"]["versione"].as_str()
            .or_else(|| if cfg!(target_os = "windows") { piattaforme["windows"]["installer"]["versione"].as_str() }
                else if cfg!(target_os = "macos") { piattaforme["macos"]["versione"].as_str() }
                else { piattaforme["linux"]["versione"].as_str() })
            .or_else(|| piattaforme["android"]["versione"].as_str());
        match latest {
            Some(v) if version_newer(v, VERSION_LABEL) => {
                notify(
                    &app,
                    &format!("Spiral {v} disponibile"),
                    "Apri il menu Spiral > Scarica aggiornamento.",
                );
            }
            _ if manual => notify(&app, "Spiral", &format!("Sei gia' aggiornato (versione {VERSION_LABEL}).")),
            _ => {}
        }
    });
}

fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        "apri" => show_main(app),
        "home" => navigate(app, HOME),
        "ricarica" => {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.eval("location.reload();");
            }
        }
        "indietro" => {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.eval("history.back();");
            }
        }
        "avanti" => {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.eval("history.forward();");
            }
        }
        "aggiornamenti" => check_updates(app.clone(), true),
        "scarica" => {
            let _ = app.opener().open_url(DOWNLOADS, None::<&str>);
        }
        "esci" => app.exit(0),
        _ => {}
    }
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let apri = MenuItem::with_id(app, "apri", "Apri Spiral", true, Some("CmdOrCtrl+Shift+S"))?;
    let home = MenuItem::with_id(app, "home", "Home", true, Some("CmdOrCtrl+H"))?;
    let ricarica = MenuItem::with_id(app, "ricarica", "Ricarica", true, Some("CmdOrCtrl+R"))?;
    let indietro = MenuItem::with_id(app, "indietro", "Indietro", true, Some("Alt+Left"))?;
    let avanti = MenuItem::with_id(app, "avanti", "Avanti", true, Some("Alt+Right"))?;
    let aggiornamenti = MenuItem::with_id(app, "aggiornamenti", "Controlla aggiornamenti", true, None::<&str>)?;
    let scarica = MenuItem::with_id(app, "scarica", "Scarica aggiornamento", true, None::<&str>)?;
    let esci = MenuItem::with_id(app, "esci", "Esci da Spiral", true, Some("CmdOrCtrl+Q"))?;
    let submenu = Submenu::with_items(
        app,
        "Spiral",
        true,
        &[
            &apri,
            &home,
            &ricarica,
            &indietro,
            &avanti,
            &PredefinedMenuItem::separator(app)?,
            &aggiornamenti,
            &scarica,
            &PredefinedMenuItem::separator(app)?,
            &esci,
        ],
    )?;
    Menu::with_items(app, &[&submenu])
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            // Seconda apertura (anche da link spiral://): riusa la finestra esistente.
            for arg in &argv {
                if let Some(url) = resolve_deep_link(arg) {
                    navigate(app, &url);
                    return;
                }
            }
            show_main(app);
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        show_main(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle().clone();
            // Permesso notifiche sistema (macOS lo richiede; Windows/Linux no-op se gia' concesso).
            let _ = app.notification().request_permission();

            // Registra schema spiral:// dove il sistema lo permette (Windows/Linux runtime).
            #[cfg(any(windows, target_os = "linux"))]
            {
                let _ = app.deep_link().register_all();
            }
            let deep_handle = handle.clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    if let Some(resolved) = resolve_deep_link(url.as_str()) {
                        navigate(&deep_handle, &resolved);
                    }
                }
            });

            // Scorciatoia globale Ctrl/Cmd+Shift+S: porta Spiral in primo piano.
            #[cfg(target_os = "macos")]
            let shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyS);
            #[cfg(not(target_os = "macos"))]
            let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyS);
            let _ = app.global_shortcut().register(shortcut);

            let menu = build_menu(&handle)?;
            app.set_menu(menu.clone())?;

            // Icona tray con menu; clic sinistro apre Spiral. Chiudere la finestra la nasconde nel tray.
            let tray_menu = build_menu(&handle)?;
            let mut tray = TrayIconBuilder::with_id("spiral-tray")
                .tooltip("Spiral — Entra nel loop")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| handle_menu(app, event.id().as_ref()))
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            let _tray = tray.build(app)?;

            let download_handle = handle.clone();
            // Avvio offline: pagina locale con retry automatico, non schermata bianca/errore webview.
            let online = ureq::get(HOME)
                .timeout(std::time::Duration::from_secs(3))
                .call().is_ok();
            let start_url = if online {
                WebviewUrl::External(HOME.parse().expect("URL Spiral valido"))
            } else {
                WebviewUrl::App("index.html".into())
            };
            let window = WebviewWindowBuilder::new(app, "main", start_url)
            .center()
            .title("Spiral")
            .inner_size(1280.0, 800.0)
            .min_inner_size(380.0, 600.0)
            .user_agent(&format!("Spiral-PC/{VERSION_LABEL}"))
            .initialization_script(INIT_JS)
            .on_navigation(|url| {
                // https/http dentro l'app (login, pagamenti, musica); schemi esterni al sistema.
                matches!(url.scheme(), "http" | "https" | "about" | "blob" | "data")
            })
            .on_download(move |_webview, event| {
                use tauri::webview::DownloadEvent;
                match event {
                    DownloadEvent::Requested { url, destination } => {
                        if let Ok(dir) = download_handle.path().download_dir() {
                            let raw_name = url
                                .path_segments()
                                .and_then(|mut s| s.next_back())
                                .filter(|s| !s.is_empty())
                                .unwrap_or("spiral-file");
                            // Mai separatori/traversal dal nome remoto: solo basename sicuro.
                            let name: String = raw_name.chars()
                                .map(|c| if c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') { c } else { '_' })
                                .collect();
                            let name = name.trim_matches(|c| c == '.' || c == ' ').to_string();
                            let name = if name.is_empty() { "spiral-file".to_string() } else { name };
                            let mut dest = dir.join(&name);
                            let mut n = 1;
                            while dest.exists() {
                                let stem = dest.file_stem().unwrap_or_default().to_string_lossy();
                                let ext = dest.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
                                dest = dir.join(format!("{stem}-{n}{ext}"));
                                n += 1;
                            }
                            *destination = dest;
                        }
                        true
                    }
                    DownloadEvent::Finished { url, path, success } => {
                        if success {
                            let where_ = path
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|| "cartella Download".into());
                            notify(&download_handle, "Download Spiral completato", &where_);
                        } else {
                            notify(&download_handle, "Download Spiral non riuscito", url.as_str());
                        }
                        true
                    }
                    _ => true,
                }
            })
            .build()?;

            let close_handle = handle.clone();
            window.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    if let Some(win) = close_handle.get_webview_window("main") {
                        let _ = win.hide();
                    }
                }
            });

            // Deep link passato all'avvio da riga di comando.
            for arg in std::env::args().skip(1) {
                if let Some(url) = resolve_deep_link(&arg) {
                    navigate(&handle, &url);
                    break;
                }
            }

            check_updates(handle.clone(), false);
            Ok(())
        })
        .on_menu_event(|app, event| handle_menu(app, event.id().as_ref()))
        .run(tauri::generate_context!())
        .expect("errore durante l'avvio di Spiral");
}
