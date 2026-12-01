# Archiv der Arbeitskopie 2-2

Basis ist Commit `86cc26b817ed4b2e15fa4e202442278755d3cb92`. Die ZIP enthält die geprüften lokalen Projektdateien mit ihren Originalbytes. Zum Wiederherstellen die Basis in einer separaten Arbeitskopie auschecken, den Inhalt von `dateien/` in die Projektwurzel kopieren und die in `deleted` aufgeführten Pfade entfernen. Für jeden Eintrag in `github_objects` die Datei aus `worktree-archiv/objekte/<sha256>.gitblob` (für LFS: `<sha256>.lfs` nach `git lfs pull`) bytegenau an den angegebenen Originalpfad kopieren. Für Git-Blobs liefert auch `git cat-file blob <oid>` die Originalbytes. `manifest.json` enthält die SHA-256-Prüfsumme jeder Datei.

10 Dateien im ZIP, 135 bereits veröffentlichte Dateiinhalte und 0 Löschungen. SHA-256 der ZIP: `c89ad37f2f6b7fea37e27a515781b67bc6cdb812c7e6be3715eddaf5e32f1689`.
