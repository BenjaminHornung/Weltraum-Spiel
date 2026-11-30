# Punkt 13 · Patch-Rückbau und Kontaktvergleich

Die beiden Patches und ihre sieben Zielquellen verwenden LF. Der Vergleich baut zuerst aus einer temporären Kopie den Parry-Stand vor der Optimierung. Git wendet die Patches dort mit `core.autocrlf=false` rückwärts an. Danach prüft der Test ihre Vorwärtsanwendung mit `git apply --check`.

Bei Zellkante 0,125 m vergleicht der Test den Standard-Dispatcher vor und nach dem Parry-Patch. Ein mehrteiliger Voxelkörper trifft am negativen Chunkrand, im mittleren Chunk und am positiven Chunkrand auf einen Boden. Die vier aufeinanderfolgenden Posen je Position prüfen Erstkontakt, Kontaktverfolgung, Rotation und Trennung. Verglichen werden unter anderem die Originalreihenfolge, Subshape-IDs und -Posen, lokale Normalen, Merkmalskennungen, Kontaktpositionen, Abstand und Kontaktverfolgungsdaten.

Windows, native Release-Bauten: **12/12 Frames identisch, 45 Kontakte**, SHA-256 des geordneten Kontaktstroms `d4aceead769dc87021daf53c3374bae45b154a3964310a90d1a770947dd1f784`. Beide Patch-Rückbauten auf LF-Dateien bestanden. Ein echter Linux-Lauf bleibt offen. Auf diesem Rechner ist WSL nicht installiert.

Der Vergleich lässt sich im Checkout mit `python3 engine/hestia-core/tests/compare_voxel_contacts.py` wiederholen. Der frühere Endzustandsvergleich gehört weiterhin zur Szenenprüfung.
