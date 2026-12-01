# E8 auf dem Webserver

1. Rust stabil mit `wasm32-unknown-unknown` sowie `nightly-2026-11-01`
   mit `rust-src` und demselben WASM-Ziel bereitstellen. Für alle vier
   Fassungen wasm-bindgen-cli 0.2.130 verwenden.
2. `engine/hestia-core/build.ps1 -Mode wasm-all` ausführen und die vier
   Unterordner in `public/engine-v2/` zusammen mit der Anwendung ausliefern.
   Die Thread-Ordner enthalten ebenfalls die erzeugten `snippets/` für
   die Rayon-Worker. WASM als `application/wasm`, ES-Module als JavaScript
   und die Seite über HTTPS bereitstellen.
3. Für Dokument und Worker-Antworten
   `Document-Isolation-Policy: isolate-and-credentialless` setzen.
   Der Vite-Entwicklungsserver und die Vorschau setzen den Header bereits.
   Beispiel für Nginx im passenden Standort der Anwendung:

   ```nginx
   add_header Document-Isolation-Policy "isolate-and-credentialless" always;
   ```

In der Browserkonsole muss `crossOriginIsolated` wahr sein, damit E8 ab vier
logischen Kernen den Threadvergleich startet. Automatisch sind 2 Threads für
4–5 Kerne, 4 für 6–7 Kerne und maximal 6 vorgesehen. Die Adressschalter
`kernThreads=0`, `2`, `4` und `6` überspringen den Vergleich.
Das Ergebnis und die tatsächlich gestartete Bauart sind mit `measure=1`
unter `window.__engineV2.core` sichtbar.
