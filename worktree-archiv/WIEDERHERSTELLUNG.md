# Archiv der Arbeitskopie 2-3d-replay

Basis ist Commit `9aa0f08d5c8a394df19582b8f39a9615df6b7e21`. Die ZIP enthält die geprüften lokalen Projektdateien mit ihren Originalbytes. Zum Wiederherstellen die Basis in einer separaten Arbeitskopie auschecken, den Inhalt von `dateien/` in die Projektwurzel kopieren und die in `deleted` aufgeführten Pfade entfernen. Für jeden Eintrag in `github_objects` die Datei aus `worktree-archiv/objekte/<sha256>.gitblob` (für LFS: `<sha256>.lfs` nach `git lfs pull`) bytegenau an den angegebenen Originalpfad kopieren. Für Git-Blobs liefert auch `git cat-file blob <oid>` die Originalbytes. `manifest.json` enthält die SHA-256-Prüfsumme jeder Datei.

16 Dateien im ZIP, 5 bereits veröffentlichte Dateiinhalte und 0 Löschungen. SHA-256 der ZIP: `cbfda204e1afc9c7c76a450ab493461d7bf80304e7752e696531ff0e445f5db2`.
