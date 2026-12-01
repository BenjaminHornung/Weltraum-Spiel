# Archiv der Arbeitskopie 2-3d-stand

Basis ist Commit `9aa0f08d5c8a394df19582b8f39a9615df6b7e21`. Die ZIP enthält die geprüften lokalen Projektdateien mit ihren Originalbytes. Zum Wiederherstellen die Basis in einer separaten Arbeitskopie auschecken, den Inhalt von `dateien/` in die Projektwurzel kopieren und die in `deleted` aufgeführten Pfade entfernen. Für jeden Eintrag in `github_objects` die Datei aus `worktree-archiv/objekte/<sha256>.gitblob` (für LFS: `<sha256>.lfs` nach `git lfs pull`) bytegenau an den angegebenen Originalpfad kopieren. Für Git-Blobs liefert auch `git cat-file blob <oid>` die Originalbytes. `manifest.json` enthält die SHA-256-Prüfsumme jeder Datei.

781 Dateien im ZIP, 34 bereits veröffentlichte Dateiinhalte und 0 Löschungen. SHA-256 der ZIP: `1a43b770ed084ca1c0e81f769e34edcb8978729947757fd1d9bf25b6438ec307`.
