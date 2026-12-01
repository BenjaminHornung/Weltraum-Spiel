# Archiv der Arbeitskopie 0-v1

Basis ist Commit `660fa69fab70dfa9cdde0d306da73e520a20e63e`. Die ZIP enthält die geprüften lokalen Projektdateien mit ihren Originalbytes. Zum Wiederherstellen die Basis in einer separaten Arbeitskopie auschecken, den Inhalt von `dateien/` in die Projektwurzel kopieren und die in `deleted` aufgeführten Pfade entfernen. Für jeden Eintrag in `github_objects` die Datei aus `worktree-archiv/objekte/<sha256>.gitblob` (für LFS: `<sha256>.lfs` nach `git lfs pull`) bytegenau an den angegebenen Originalpfad kopieren. Für Git-Blobs liefert auch `git cat-file blob <oid>` die Originalbytes. `manifest.json` enthält die SHA-256-Prüfsumme jeder Datei.

101 Dateien im ZIP, 134 bereits veröffentlichte Dateiinhalte und 0 Löschungen. SHA-256 der ZIP: `023453c3b6b456c808959714564c8b2d0200bf87846fb2451ce33f52e49b18ad`.
