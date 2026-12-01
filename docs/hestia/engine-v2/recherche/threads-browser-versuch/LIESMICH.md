# Versuch: Hestia-Kern als WASM mit Threads im Browser (01.12.2026)

Zweck: prüfen, ob der Kern von Paket 2.3d (`d9a4b2dc`) mit parallel rechnender Physikbibliothek als WASM mit Threads in einem Browser läuft und dieselbe Welt ergibt wie der serielle Bau. Der Versuch lief auf dem Prüfrechner des Planers (Linux, 4 Kerne, Chromium 158 ohne Grafikkarte). Am Produktcode wurde nichts geändert; die Dateien hier sind die Skripte des Versuchs. Die gebauten WASM-Dateien liegen nicht bei.

## Ergebnis

- Der Bau mit Threads läuft in Chromium 158.
- Die Prüfsumme der Welt ist in allen 14 Läufen gleich (`dba8cf55d2eee0b0`): serielles WASM in Node und im Browser, Bau mit parallelem Rapier ohne Threads, und mit 1, 2 und 4 Threads. Ein Lauf mit 4 Threads wurde vom Planer nachgestellt.
- 95-%-Wert der Physikzeit im Kugelfall: 26 bis 27 ms seriell, 22 bis 24 ms mit 2 Threads, 19 bis 20 ms mit 4 Threads. Mit einem Thread langsamer als seriell (rund 30 ms). Nativ war der Gewinn größer (24,5 auf 13,5 ms).
- Es genügt die eine Kopfzeile `Document-Isolation-Policy: isolate-and-credentialless`. Ohne Kopfzeilen lädt der Bau mit Threads, scheitert aber beim Start der Threads mit einer erkennbaren Fehlermeldung; die serielle Datei läuft überall.
- Speicher am Ende des Laufs 47 bis 56 MB.

## Was am Kern zu ändern war

In `engine/hestia-core/Cargo.toml`:

```toml
rapier3d = { path = "vendor/rapier-r03/crates/rapier3d", features = ["parallel"] }

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen-rayon = { version = "=1.3.0", features = ["no-bundler"] }
rayon = "1"
```

In `engine/hestia-core/src/wasm.rs`:

```rust
pub use wasm_bindgen_rayon::init_thread_pool;
```

Dazu `engine/hestia-core/.cargo/config.toml` mit dem Inhalt von `cargo-config.toml` aus diesem Ordner, gebaut mit der Rust-Vorabversion `nightly-2026-11-01`. wasm-bindgen bleibt bei 0.2.130.

## Nicht geprüft

Der SIMD-Bau, andere Szenen als der Kugelfall, Firefox und Safari, die Zielrechner, eine echte Auslieferung über einen Webserver.

Die genauen Schritte stehen in `README.md` (englisch, vom Unteragenten), alle Zahlen in `results.json`.
