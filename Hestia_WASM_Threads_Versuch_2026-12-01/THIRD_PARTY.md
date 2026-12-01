# Drittanbieter und Herkunft

Stand: 2026-12-01.

Die neu geschriebenen Dateien dieses Versuchs stehen unter der MIT-Lizenz in `LICENSE`.
Die Dateien in `vendor/` behalten ihre eigenen Lizenzangaben. Insbesondere liegt
die Apache-2.0-Lizenz in `vendor/LICENSE-APACHE`. Änderungen der Hestia-Kopie sind
in `vendor/PATCHES.md` und den vorhandenen Patchdateien beschrieben.

Quelle des Vendorbestands:

- Repository: https://github.com/BenjaminHornung/Weltraum-Spiel
- Commit: `8810aafa07e7d8805c9b00277ff18f2e79d4204e`
- Pfad: `engine/hestia-core/vendor/`
- Git-Baum: `6a695350cff6bca6f2ef7a9d4e181b7fd9cd34fb`
- `vendor-provenance.json` enthält die Git-Blob- und SHA-256-Prüfsummen für alle 759 Dateien.

Die aufgelösten Rust-Abhängigkeiten sind in `Cargo.lock` festgehalten. Für die
Registry-Abhängigkeiten sind die Paketangaben und vorhandenen Lizenzhinweise
unter `licenses/manifest.json` und `licenses/<name>-<version>/` enthalten.
`licenses/rust/` enthält die vom verwendeten Rust-Toolchainpaket mitgelieferten
Copyrightlisten der Standardbibliothek und ihrer Komponenten. Die ausgelieferten
WASM-Dateien enthalten Teile dieser Abhängigkeiten.

Playwright 1.62.1 wird über `package-lock.json` aufgelöst. Seine ausführbaren
Dateien und Browser-Binärdateien sind nicht Bestandteil dieses ZIPs; `npm ci`
installiert das Node-Paket mit seinen Lizenzinformationen. Der Runner kann einen
bereits installierten Chrome oder Edge verwenden.

Das Paket veröffentlicht nichts und schreibt nicht in das Hestia-Repository.
