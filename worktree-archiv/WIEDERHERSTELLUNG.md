# Archiv der Arbeitskopie 2-3

Basis ist Commit `23bebf1fe60dbb7bc306f82952a3d87c46640dc4`. Die ZIP enthält die geprüften lokalen Projektdateien mit ihren Originalbytes. Zum Wiederherstellen die Basis in einer separaten Arbeitskopie auschecken, den Inhalt von `dateien/` in die Projektwurzel kopieren und die in `deleted` aufgeführten Pfade entfernen. Für jeden Eintrag in `github_objects` die Datei aus `worktree-archiv/objekte/<sha256>.gitblob` (für LFS: `<sha256>.lfs` nach `git lfs pull`) bytegenau an den angegebenen Originalpfad kopieren. Für Git-Blobs liefert auch `git cat-file blob <oid>` die Originalbytes. `manifest.json` enthält die SHA-256-Prüfsumme jeder Datei.

93 Dateien im ZIP, 187 bereits veröffentlichte Dateiinhalte und 0 Löschungen. SHA-256 der ZIP: `083d483bd86e340a4638a238f37742aacbf00ec43810b642eb784daff9e3f642`.
