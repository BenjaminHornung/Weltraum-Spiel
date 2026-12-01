# Archiv der Arbeitskopie 2-3b

Basis ist Commit `1a115d774ccbdcff30b8febc261686c26dca7d76`. Die ZIP enthält die geprüften lokalen Projektdateien mit ihren Originalbytes. Zum Wiederherstellen die Basis in einer separaten Arbeitskopie auschecken, den Inhalt von `dateien/` in die Projektwurzel kopieren und die in `deleted` aufgeführten Pfade entfernen. Für jeden Eintrag in `github_objects` die Datei aus `worktree-archiv/objekte/<sha256>.gitblob` (für LFS: `<sha256>.lfs` nach `git lfs pull`) bytegenau an den angegebenen Originalpfad kopieren. Für Git-Blobs liefert auch `git cat-file blob <oid>` die Originalbytes. `manifest.json` enthält die SHA-256-Prüfsumme jeder Datei.

172 Dateien im ZIP, 240 bereits veröffentlichte Dateiinhalte und 0 Löschungen. SHA-256 der ZIP: `2dee2c3d0cc9ecb83d2b4de140c3ba0ee0329ed3ae9315ba1d1433accfe4e74d`.
