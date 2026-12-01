# Archiv der Arbeitskopie 2-2b

Basis ist Commit `d9a8002e42a13085fa84fe32c892c7a449f19050`. Die ZIP enthält die geprüften lokalen Projektdateien mit ihren Originalbytes. Zum Wiederherstellen die Basis in einer separaten Arbeitskopie auschecken, den Inhalt von `dateien/` in die Projektwurzel kopieren und die in `deleted` aufgeführten Pfade entfernen. Für jeden Eintrag in `github_objects` die Datei aus `worktree-archiv/objekte/<sha256>.gitblob` (für LFS: `<sha256>.lfs` nach `git lfs pull`) bytegenau an den angegebenen Originalpfad kopieren. Für Git-Blobs liefert auch `git cat-file blob <oid>` die Originalbytes. `manifest.json` enthält die SHA-256-Prüfsumme jeder Datei.

176 Dateien im ZIP, 363 bereits veröffentlichte Dateiinhalte und 0 Löschungen. SHA-256 der ZIP: `6c317ad5860948ac0c507d70fd26f27b424a24c02c5e427c1c242259eb826453`.
