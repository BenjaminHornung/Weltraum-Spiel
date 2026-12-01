# Archiv der Arbeitskopie 2-1

Basis ist Commit `f9811ecdec38e85fd5b345357166d2103ab3d550`. Die ZIP enthält die geprüften lokalen Projektdateien mit ihren Originalbytes. Zum Wiederherstellen die Basis in einer separaten Arbeitskopie auschecken, den Inhalt von `dateien/` in die Projektwurzel kopieren und die in `deleted` aufgeführten Pfade entfernen. Für jeden Eintrag in `github_objects` die Datei aus `worktree-archiv/objekte/<sha256>.gitblob` (für LFS: `<sha256>.lfs` nach `git lfs pull`) bytegenau an den angegebenen Originalpfad kopieren. Für Git-Blobs liefert auch `git cat-file blob <oid>` die Originalbytes. `manifest.json` enthält die SHA-256-Prüfsumme jeder Datei.

11 Dateien im ZIP, 137 bereits veröffentlichte Dateiinhalte und 0 Löschungen. SHA-256 der ZIP: `cfe9348d012303298c3c3c38cea6253ab9c1e4bda32b6bd3c896bfedc0a4d168`.
