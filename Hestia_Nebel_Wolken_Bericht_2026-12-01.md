# Hestia: volumetrischer Nebel, Wolken und wandernde Sonne

**Entwurf und CPU-Bildprobe, 1. Dezember 2026.** Weltzelle 0,125 m; WebGPU als Zielrenderer. Die nachfolgenden Einstellungen sind Vorschläge für Hestia. Speicher- und Besuchszahlen sind berechnet. GPU-Zeiten sind ausdrücklich Annahmen. Die CPU-Bilder sind tatsächlich gerenderte Offline-Proben aus den Originaldaten von Gelände Revision 2, keine Screenshots einer implementierten WebGPU-Erweiterung.

## 1. Entscheidung und belegter Ausgangspunkt

Empfohlen wird ein gemeinsames Modell für Lichttransport mit zwei Abtastungen: lokaler Nebel in einem Raster im Sichtkegel, große Wolken in einem separaten, räumlichen Dichtefeld. Das feste 0,125-m-Raster bleibt für die Weltgeometrie maßgeblich. Wolken und Nebel erhalten gröbere Raster, denn ihre feinen Wassertropfen werden statistisch als Dichte beschrieben.

Die Quellenprüfung umfasst Paket 2.3 bei `23bebf1fe60dbb7bc306f82952a3d87c46640dc4`, 2.3c bei `788bfde04655253db3af8183764af07a1f2c89de`, 2.3d bei `d9a4b2dcd55a620f79827aba9d4d45d284b58749` und 3.1 bei `73d0419fe120c6cf6d085832c26a3505fe1e00e5`. Die Zweige 2.3d und 3.1 sind auseinanderentwickelt. Die Lichtstabilisierung aus 2.3c steckt nicht automatisch im 3.1-Landschaftsrenderer.

Die 0,125-m-Angabe beschreibt diese überprüften Rendererstände und die Höhenquantisierung der November-Geländedaten. Sie ersetzt nicht stillschweigend den älteren 0,25-m-Vertrag des G12-Assetberichts vom August. Der Atmosphärenentwurf ist vom strukturellen Assetraster unabhängig.

Im überprüften 3.1-Stand erzeugt `lagoonSky.ts` ein statisches 2048 × 512 großes RGBA8-Wolkenpanorama. `fogColor()` mischt eine konstante Dunstfarbe über eine Entfernungsfunktion ein. Es fehlen eine räumliche Nebeldichte, die Beleuchtung innerhalb des Nebels und volumetrische Wolkenschatten. `biomeAppearance.ts` bezeichnet seine Farbwerte ausdrücklich als Display-RGB. Der neue Lichttransport braucht daher einen linearen Szenenfarbpuffer vor der abschließenden Tonwert- und Ausgabetransformation. Exakte Quellen und Integrationsstellen stehen in [INTEGRATION.md](INTEGRATION.md) und `evidence/github/`.

Drei geprüfte Vorgehensweisen:

| Vorgehen | Nutzen | Grenze | Entscheidung |
|---|---|---|---|
| Bestehender Distanznebel plus Himmelsbild | Sehr geringer Aufwand | Keine räumlichen Lichtstrahlen, keine Durchflugparallaxe | Als Kompatibilitätsstufe behalten |
| Gemeinsamer Lichttransport, getrennte Nebel- und Wolkenabtastung | Passt zur vorhandenen Geometrie, skaliert und kann den gewünschten Stil tragen | Neue Historien, Schattenplanung und Farbverarbeitung nötig | Empfohlener Ausbau |
| Vollständige Strömungs- und Wetterrechnung im 0,125-m-Weltraster | Einheitliches extrem feines Volumen | Aufwand steht in keinem Verhältnis zur sichtbaren Genauigkeit | Für dieses Renderingziel ungeeignet |

Die Empfehlung verwendet die etablierte Grundidee eines Sichtkegelvolumens [Q1] und eines separat durchschrittenen Wolkenvolumens [Q5, Q6]. Konkrete Raster, Budgets, Verträge und Grenzwerte in diesem Bericht sind eigene Vorschläge, keine übernommenen Leistungsversprechen.

## 2. Physikalischer Kern

### 2.1 Größen und Einheiten

Jede Probe enthält den Extinktionskoeffizienten `sigma_t` in 1/m, mit `sigma_t = sigma_s + sigma_a`. `sigma_s` beschreibt Streuung, `sigma_a` Absorption. Der Streuanteil `omega = sigma_s / sigma_t` liegt zwischen null und eins. Für Wassernebel und Wasserwolken ist ein Wert nahe eins sachgerecht [Q4, Q5]. Dunkle Gewitterunterseiten entstehen überwiegend durch fehlendes einfallendes Licht und lange Streuwege. Sie sollten nicht durch eine frei gewählte schwarze Wolkenmaterialfarbe erzwungen werden.

Für ein Segment der Länge `ds` mit konstant angenähertem Quellterm `q`:

```text
Tseg = exp(-sigma_t * ds)
Lacc = Lacc + Tacc * q * (1 - Tseg) / sigma_t
Tacc = Tacc * Tseg
Lpixel = Lacc + Tacc * Lhintergrund
```

Bei sehr kleiner optischer Dicke wird der Grenzwert `q * ds` beziehungsweise eine numerisch stabile Reihenentwicklung verwendet. Dadurch bleibt ein homogenes Medium beim Ändern der Schrittzahl gleich hell. Räumliche Abtastfehler einer wechselnden Dichte werden damit nicht beseitigt [Q2, Q6].

Für die direkte Sonne ist ein passender Quellterm:

`q_sun = sigma_s * E_sun * V_geometrie * T_medium_zur_sonne * p_HG`.

`E_sun` ist die bereits von der planetaren Atmosphäre abgeschwächte direkte Normalbestrahlung. Die zusätzliche Wolken- und lokale Nebeltransmittanz darf diesen atmosphärischen Anteil nicht nochmals enthalten. Ein begrenzter Himmelslichtanteil ergänzt die direkte Sonne. Eine konstante Umgebungsaufhellung ist eine Näherung der indirekten Beleuchtung, keine vollständig gelöste Mehrfachstreuung.

### 2.2 Streurichtung richtig definieren

Mit `d = Richtung Kamera → Probe` und `s = Richtung Probe → Sonne` gilt `mu = dot(d,s)`:

`p_HG(mu,g) = (1-g²) / (4*pi*(1+g²-2*g*mu)^(3/2))`.

Positive Werte von `g` machen den Nebel beim Blick in Richtung Sonne heller. Startwerte `g=0,6...0,8` sind abstimmbare Näherungen für das gewünschte Wasserpartikelbild, keine Materialmessungen. Die Vorzeichenkonvention muss in WGSL ausdrücklich dokumentiert werden: PBRT verwendet zwei nach außen zeigende Richtungen und deshalb ein anderes Vorzeichen [Q3]. Eine zweite HG-Keule ist eine andere Winkelverteilung. Sie ersetzt nicht automatisch einen weiteren Lichtstreuvorgang.

### 2.3 Dichte, Wasser und Mengenerhaltung

Wenn ein Wetterkern Flüssigwasser je Luftvolumen liefert, kann `sigma_t = kappa_t * rho_liquid` benutzt werden. Ein grobes Tröpfchenmodell liefert aus Querschnitt und Tropfenmasse `sigma_t ≈ 3*Q_ext*LWC/(4*rho_water*r_eff)`. Bei den ausdrücklich angenommenen Werten `Q_ext=2`, `r_eff=10 µm` und `rho_water=1000 kg/m³` ergeben 0,05 g/m³ Flüssigwasser `sigma_t≈0,0075 1/m`. Dieses vereinfachte Kugelmodell dient der Größenordnung; es ist keine gemessene Tröpfchenverteilung für Hestia.

Eine 0,125-m-Zelle besitzt 0,001953125 m³ Volumen. Beim Zusammenfassen von acht gleich großen Zellen bleibt die mittlere Dichte gleich und ihre Masse summiert sich. Acht Dichten zu addieren wäre ein Faktor-acht-Fehler. Bei unterschiedlicher Zellgröße werden Dichten volumenrichtig gewichtet. Die Bildhistorie ist ein verwerfbarer Darstellungsspeicher. Ihr Löschen oder eine geänderte Grafikeinstellung darf kein Wasser erzeugen oder vernichten.

Für eine spätere gekoppelte Wetterrechnung müssen Kondensation, Verdunstung, Niederschlag und ein- beziehungsweise ausströmende Luft dieselbe Wasserbilanz verwenden. Der hier gelieferte Entwurf und die Bildprobe lösen keine Thermodynamik oder atmosphärische Strömung. Die physikalische Grundlage liegt im Lichttransport durch die vorgegebene Dichte. Die blockige Wolkenform bleibt eine bewusste Gestaltung.

## 3. Nebel im Sichtkegel

### 3.1 Raster und Ausführung

Als erste mittlere Einstellung werden `160 × 90 × 64` Zellen vorgeschlagen. Die Tiefenscheiben verteilen sich exponentiell, beispielsweise zwischen 0,25 und 256 m Sichttiefe. Der kurze Weg von der Kamera bis zum Rasteranfang erhält dieselbe lokale Integration. Er bleibt nicht künstlich klar. Die ferne Atmosphäre beginnt erst am Ende des lokalen Intervalls.

Für eine Sicht-Z-Aufteilung ist die wirkliche Weglänge `ds = dz / dot(ray, cameraForward)`. Ein seitlicher Bildstrahl läuft weiter durch die Scheibe als der mittlere. Entsprechend beginnt der Fernanteil bei `t_far = z_far / dot(ray, cameraForward)`, nicht pauschal bei 256 m radialer Entfernung.

Der Basispfad verwendet vier RGBA16F-Volumen: aktuelle Sonnenbeleuchtung und Extinktion, vorige Historie, neue Historie sowie integriertes Licht und Transmittanz. Damit sind 32 Byte je Rasterzelle ausdrücklich als Ressourcenmodell festgelegt. Für die ersten drei Volumen gilt derselbe Kanalvertrag:

```text
RGB = E_sun * V_geometrie * T_medium_zur_sonne  [Bestrahlung, W/m²]
A   = sigma_t der aktuellen Probe             [1/m]

Nur RGB wird zeitlich gemischt.
A wird aus der aktuellen Probe übernommen.
sigma_s = omega * sigma_t_aktuell
q = sigma_s * (RGB * p_HG(mu_aktuell,g) + L_sky)
```

Das gespeicherte RGB ist sowohl phasenunabhängig als auch unabhängig vom lokalen Streukoeffizienten. Erst die Integration setzt aktuelle Dichte und aktuellen Blickwinkel ein. Neue Dichte hängt dadurch nicht in alter Extinktion und ein Kamerawechsel nicht in alter Streuwinkelhelligkeit fest. `L_sky` bezeichnet die angenommene isotrope Himmelsradiance. Das vierte Volumen speichert dagegen bereits integriertes `(L,T)`. Der Basispfad setzt einen gemeinsamen Wasser-Streuanteil und diesen einfachen globalen Himmelslichtanteil voraus. Weitere lokal unterschiedliche Medien- oder Himmelslichtdaten kosten zusätzliche Ressourcen.

Physikalische Einheiten bedeuten nicht, beliebig große absolute Zahlen ungeprüft nach FP16 zu schreiben. Szeneneinheiten beziehungsweise Vorbelichtung werden gemeinsam festgelegt. Bei einem Belichtungswechsel wird alte Radiance passend umgerechnet oder verworfen. Ein physikalisch konstantes Licht darf nicht allein durch eine wechselnde Kamerabelichtung zu einem Historienfehler werden.

Ausführung:

1. Dichte und Sonnenbeleuchtung je Rasterzelle bestimmen. Wald, Gelände und Wolken reduzieren das einfallende Licht.
2. Verwertbare Historie geometrisch zurückprojizieren. Wind, Abdeckung, geänderte Schatten und Lichtänderungen beeinflussen deren Gewicht.
3. Pro X/Y-Spalte die Tiefensegmente von vorn nach hinten integrieren; Zwischenergebnisse `(L,T)` schreiben.
4. An der wirklichen Treffertiefe der Oberfläche abfragen, das letzte Segment passend kürzen und kantenbewusst auf volle Bildauflösung rekonstruieren.

Ein fernes Nebelergebnis darf nicht über einen nahen Baumstamm interpoliert werden. Für den Himmel wird bis zur Mediumgrenze integriert. Transparente Oberflächen erhalten ihre eigene Tiefe. Überlappen Nebel und Wolke, werden ihre Koeffizienten im gemeinsamen Intervall addiert. Beide vollständigen Bilder in willkürlicher Reihenfolge übereinanderzulegen liefert im Allgemeinen ein anderes Ergebnis.

### 3.2 Schatten und Lichtstrahlen

Die erste Wahl für Hestia sind die bereits vorhandenen Sonnenkarten, ergänzt um bewegte Körper und Pflanzen. Beim Einspeisen des Sonnenlichts wird jede Nebelprobe auf Sonnen-Sichtbarkeit geprüft. Hinter Blättern und Stämmen ist der Quellterm kleiner, in den Lücken größer. Dadurch entstehen räumliche Lichtstrahlen, auch wenn die Sonnenscheibe außerhalb des Bildes liegt [Q1, Q4].

Für sehr nahe Details kann ein zusätzlicher kurzer Strahl durch die Voxelhierarchie sinnvoll sein. Lange Einzelzell-DDA-Strahlen für jede Nebelzelle sind kein tragfähiger Standard: Ein freier, achsparalleler 256-m-Strahl durch 0,125-m-Zellen besucht 2048 Zellen. Für `160 × 90 × 64` Nebelproben sind das bereits **1.887.436.800 Zellbesuche**. Diese Rechnung enthält noch keine Beleuchtung oder Rekonstruktion. Hierarchische Leerraumsprünge und eine begrenzte Menge präziser Nahstrahlen sind entscheidend.

Schattenkarten müssen die tatsächlich im Bild bewegten Pflanzenformen erfassen. Eine ruhende Kronenschattenkarte bei sichtbar schwingenden Ästen erzeugt falsche Lichtstrahlen. Fehlende Weltabdeckung ist ein eigener Zustand. Sie darf nicht als sicher freie Sicht zur Sonne interpretiert werden.

### 3.3 Exakte Rasterkosten

Ein RGBA16F-Texel belegt acht Byte [Q10]. Alle folgenden Werte sind Nutzdaten ohne Padding, Schattenkarten, Wolken, Szenenfarbe und übrige Engine.

| Nebelraster | Zellen | Ein Volumen | Vier Volumen, 32 B/Zelle | Einfaches Verkehrsmodell, 48 B/Zelle/Bild |
|---|---:|---:|---:|---:|
| 128 × 72 × 48 | 442.368 | 3,375 MiB | 13,500 MiB | 20,250 MiB |
| 160 × 90 × 64 | 921.600 | 7,031 MiB | 28,125 MiB | 42,188 MiB |
| 240 × 135 × 64 | 2.073.600 | 15,820 MiB | 63,281 MiB | 94,922 MiB |
| 320 × 180 × 96 | 5.529.600 | 42,188 MiB | 168,750 MiB | 253,125 MiB |

Das Modell 48 B ergibt sich aus Einspeisen mit 8 B Schreiben, Historienpass mit 16 B Lesen plus 8 B Schreiben und Integration mit 8 B Lesen plus 8 B Schreiben. Es bedeutet ungefähr drei vollständige Durchgänge über N Rasterzellen; ein Durchgang ist kein Takt und keine GPU-Zeit. Eine trilineare Historienabfrage kann acht Quelltexel lesen. Expandiert man nur diese Abfrage, werden daraus bereits 104 logische B/Zelle. Cachetreffer verhindern eine direkte Gleichsetzung mit DRAM-Verkehr.

Bei angenommenen 60 Bildern/s entsprechen die einfachen 48-B-Modelle 1,27 / 2,65 / 5,97 / 15,93 GB/s. Ein separates Materialvolumen ergänzt weitere 8 B resident und typischerweise 16 B logischen Verkehr pro Zelle. Alle Zahlen lassen sich mit `evidence/calculations/budgets.py` reproduzieren.

## 4. Wolken als räumliches Volumen

### 4.1 Blockige Form und weiches Licht

Vorgeschlagen werden eine grobe Wetterkarte für Bedeckung und Wolkentyp, eine vertikale Dichtekurve sowie ein räumliches Formfeld. Die großen Formen erhalten 8 bis 32 m breite, achsparallele Abstufungen. Das ist erheblich gröber als eine feste Weltzelle, entspricht aber der Größe einer Wolke. Kleine, fein gestufte Dichteschwankungen verhindern gleichförmige Quaderflächen. Grobe Terrassen, gestufte Loben und flache Unterseiten geben den Stil; die Lichtintegration bleibt kontinuierlich.

Die Form wird in mit dem Wind verschobenen Weltkoordinaten ausgewertet, etwa `q=B*floor((x-u*t)/B)`. Dadurch bewegen sich die Konturen mit dem Volumen. Würde man die bewegte Wolke nach jedem Schritt wieder auf feste Weltblöcke runden, entstünden sichtbare Sprünge. Abtastung und Dichtefilter müssen die gewählte Kantenbreite berücksichtigen. Beliebige hell-dunkle Zufallswerte pro Frame sind keine Wolkenbewegung.

Echte volumetrische Voxelwolken besitzen einen Produktionsvorläufer in Nubis³ [Q7]. Für Hestias erste Stufe ist dessen gesamte Daten- und Beleuchtungsinfrastruktur nicht erforderlich. Ein dichter Nahbereich und prozedural beziehungsweise gekachelt beschriebene Fernformen reichen für die hier vorgeschlagenen Bodenansichten. Ein Wolkendurchflug ist ein eigener Belastungs- und Qualitätsfall.

### 4.2 Strahlenschritte und zeitliche Wiederverwendung

Jeder frische Wolkenstrahl beginnt an der Wolkenhülle, endet am Mediumausgang oder einer opaken Oberfläche und überspringt sichere leere Bereiche. Die maximale Schrittzahl ist ein Budget, die tatsächliche Strecke wird durchschritten. Eine kleine Schrittzahl darf nicht bloß den hinteren Teil der Wolke abschneiden. Bei festem Budget werden Schritte über die verbleibende Strecke verteilt oder eine gröbere Dichteebene verwendet. Bei flachen Strahlen durch mehrere Kilometer Wolken muss diese Dichteebene tatsächlich grob vorgefiltert sein: 24 Einzelproben auf einem 10-km-Weg können 16-m-Formen nicht zuverlässig auflösen. Das niedrige Profil braucht dafür einen gröberen Fernanteil oder eine gemittelte Schicht; zeitliche Wiederverwendung allein repariert systematisch ausgelassene Formen nicht.

Start mit niedriger Auflösung, räumlich-zeitlich versetzten Proben und Historie. Halbe Breite und halbe Höhe bedeuten ein Viertel der Bildpunkte; ein Viertel je Achse bedeutet ein Sechzehntel. Eine zusätzliche Schachbrettphase halbiert die frischen Strahlen, aber nicht die Größe des Ausgabepuffers. Die Referenzarbeit von Toft und Kollegen zeigt die Verbindung aus wenigen Schritten, Jitter, analytischer Segmentintegration und zeitlicher Glättung [Q6].

Die Historie speichert Licht, Transmittanz und einen repräsentativen Wolkenabstand. Als eigene Erweiterung werden aus den Opazitätsbeiträgen Abstandsmittel und -varianz vorgeschlagen. Zurückprojektion nutzt zunächst `x_alt = x_neu - wind*dt`. Eine einzige Tiefe beschreibt mehrere getrennte Wolkenschichten nur näherungsweise. Große Varianz oder widersprüchliche Tiefen senken das Historiengewicht.

Die Abstände beziehungsweise Momente werden in RG32F oder passend normalisierten Einheiten gespeichert. Das Quadrat einer Entfernung in Metern passt schon oberhalb etwa 256 m nicht mehr in den endlichen FP16-Bereich. Ein RGBA16F-Farbpuffer allein löst diese Aufgabe nicht. Im portablen WebGPU-Pfad werden RG32F-Werte mit `textureLoad` und eigener Rekonstruktion gelesen; Hardwarefilterung verlangt das optionale Feature `float32-filterable` [Q10].

Neu freigelegte Himmelspixel brauchen frische Proben. Alte Transparenz beweist nicht, dass die Wolke dort weiterhin fehlt. Kamerawechsel, Auflösungswechsel, Zeitsprünge, neue Hindernisse und starke Wetteränderungen invalidieren die betroffenen Daten. Die kontinuierlich wandernde Sonne reduziert das Gewicht abhängig von der Helligkeits- und Winkeländerung; ein vollständiger Reset bei jeder noch so kleinen Sonnenbewegung würde jede Historie verhindern. Blitze bekommen einen unmittelbaren Lichtbeitrag und kurze oder keine Radiance-Historie, damit kein langer Lichtschweif bleibt.

### 4.3 Wolkenschatten

Für Gelände und Nebel unterhalb der gesamten Wolkenschicht wird eine eigene sonnenorientierte Transmittanzkarte berechnet: optische Dicke entlang der Sonne integrieren und `T_cloud=exp(-tau_cloud)` auswerten. Das Sonnenlicht auf der Landschaft und im Nebel wird damit multipliziert. Eine 512²-Karte mit 32 Proben benötigt beim vollständigen Neuaufbau 8.388.608 Dichteproben, unabhängig davon, wie viele Bodenpixel sie später nutzen.

Eine vollständige Säulenintegrale enthält für einen Punkt innerhalb der Wolke zu viel Material. Dort benötigt man eine partielle 3D-Lichtinformation oder einen zusätzlichen Schattenmarsch. Epic beschreibt entsprechend den Unterschied zwischen kostengünstigeren Beer-Schattenkarten und aufwendigeren sekundären Strahlen [Q5]. Der Basispfad in der Stufentabelle setzt einen groben 3D-Lichtcache voraus; Schattenstrahlen je Wolkenprobe sind nicht kostenlos darin enthalten.

Die Wolkendichte muss weit genug in Sonnenrichtung vorhanden sein. Ein 2000 m hoher Wolkenbereich wirft bei 10° Sonnenhöhe seinen Schatten rund 11,34 km versetzt. Die 1-km-Sichtweite des feinen Terrains ist deshalb keine sinnvolle Grenze für das Wetterfeld. Wolken außerhalb des sichtbaren Bildes können Boden und Nebel im Bild abschatten.

### 4.4 Konkrete Wolkenarbeit

| Bild / Wolkenmodus | Frische Strahlen/Bild | Sichtschritte | Maximale primäre Dichteproben |
|---|---:|---:|---:|
| 1080p, 480 × 270, alle Pixel | 129.600 | 24 | 3.110.400 |
| 1080p, 960 × 540, eine von zwei Phasen | 259.200 | 32 | 8.294.400 |
| 1440p, 1280 × 720, eine von zwei Phasen | 460.800 | 48 | 22.118.400 |
| 4K, 960 × 540, alle Pixel | 518.400 | 64 | 33.177.600 |
| 4K, 1920 × 1080, eine von zwei Phasen | 1.036.800 | 64 | 66.355.200 |

Es handelt sich um Obergrenzen ohne vorzeitiges Beenden oder Auslassen leerer Bereiche, aber ohne sekundäre Lichtproben. Mit S zusätzlichen Schattenproben je primärer Probe gilt `N_density = N_ray * N_view * (1+S)`. 4K mit halber Breite/Höhe, allen Pixeln, 64 Schritten und sechs Lichtproben ergäbe **928.972.800 Dichteauswertungen je Bild**. Eine Dichteauswertung kann mehrere Texturabfragen enthalten. Solche Zählungen dürfen nicht als GPU-Millisekunden ausgegeben werden.

## 5. Tageszeit und Schatten ohne abrupte Wechsel

### 5.1 Eine gemeinsame Sonne

Sonne, Wolkenbeleuchtung, Bodenschatten, Nebel, Wasserreflexion und Himmel müssen denselben Zeitpunkt und denselben Sonnenvektor benutzen. Für einen Planeten kann dieser Vektor aus der Planetenrotation und der Richtung zum Stern entstehen. Für einen ersten Test reicht eine reproduzierbare Sonnenbahn mit dokumentierter Zeitbeschleunigung. Willkürlich unabhängig animierte Wolkenränder und Bodenschatten passen nicht zusammen.

Für die spätere Engine sollen Sonnenfarbe, Himmelsradiance und Fernluft gemeinsam aus einem planetaren Atmosphärenmodell kommen. Kleine Tabellen für Transmittanz, Himmelsansicht und angenäherte Mehrfachstreuung nach Hillaire sind dafür eine passende Grundlage [Q12]. Sie berücksichtigen denselben Atmosphärenzustand bei Bodenansicht und Weltraumblick. Der neue lokale Nebel beschreibt zusätzliche Wassertropfen. Molekulare Luftstreuung darf im Nahbereich nicht gleichzeitig aus zwei vollständigen Integralen addiert werden. Die CPU-Proben verwenden dagegen ausdrücklich gesetzte Sonnen- und Himmelsfarben; sie prüfen diese planetare Atmosphärenlösung noch nicht. Ihre zusätzlichen LUT-Ressourcen und Passkosten sind in den reinen Nebel-/Wolkenbudgets nicht enthalten.

Der überprüfte Renderer hat feste Sonnenkarten. Seine Projektion enthält eine Division durch `sun.y`. Bei sehr flachem Licht reicht ein kleiner geklemmter Nenner nicht als fachliche Lösung: Schatten werden sehr lang und die erforderliche Abdeckung ändert sich. Bei Sonne unter dem Horizont ist der direkte solare Anteil ausgeschaltet; Himmelsstreuung kann weiterhin Dämmerungslicht liefern.

### 5.2 Verteilte Aktualisierung

Feste Kaskadenbereiche, stabile Projektionsgrößen, Einrasten auf Schattenkartentexel und Übergangszonen vermindern Flimmern [Q8]. Für Hestia wird als erste Lastverteilung vorgeschlagen:

| Entfernung / Daten | Normaler Anfangstakt | Vorrangige Auslöser |
|---|---|---|
| Nahe Geometrie, ungefähr 0–64 m | Jedes Bild | Figuren, Pflanzenbewegung, frische Schnitte |
| Mittlere Geometrie, ungefähr 64–256 m | Alle zwei Bilder, verteilt | Kamerafahrt, Edit, zu großer Schattenfehler |
| Ferne Geometrie, ungefähr 256–1024 m | Über vier bis acht Bilder verteilt | Neue Abdeckung, flache oder schnell laufende Sonne |
| Wolkentransmittanz | Nach Wind- und Schattenbewegung, typischer Start alle zwei bis vier Bilder | Änderung der Bedeckung, tiefe Sonne, Gewitter |

Diese Takte sind Startwerte unter einem Fehlerbudget. Sie sind keine allgemeine Garantie.

Eine Generation umfasst jeweils eine unabhängig aktualisierte Kaskade beziehungsweise Schattenressource. Sie umfasst nicht zwingend das gesamte Kaskadenset: Sonst würde ein langsamer Fernaufbau die aktuelle Nahkarte aufhalten. Die sichtbare Generation einer Ressource bleibt vollständig gültig, während im zweiten Puffer ihre neue Generation entsteht. Jede Generation hält ihre eigene Sonnenrichtung, Projektionsmatrix, relevante Quellrevision und Abdeckung. Alle Kacheln einer neuen Generation werden mit demselben eingefrorenen Zielzustand erstellt. Verschiedene Kaskaden dürfen unterschiedlich alte Generationen besitzen, solange jede ihr eigenes Fehlerbudget einhält. Eine alte Schattenkarte zusammen mit einer neuen Lichtmatrix zu benutzen ist falsch. Eine Sonnenrotation ändert die Projektion auch ohne Terrainänderung; die bisherigen Texel werden dadurch nicht automatisch wiederverwendbar.

Sobald der Kandidat vollständig ist und seinen Alters- und Fehlergrenzwert einhält, wird er atomar veröffentlicht. Während eines kurzen Übergangs können die **Ergebnisse der beiden Schattenprüfungen** gemischt werden. Rohdepths oder Matrizen zu interpolieren erzeugt keine gültige Zwischenkarte. Beide Generationen benötigen dabei passende Matrizen. Die Zusatzspeicher und doppelten Abfragen während des Übergangs müssen ins Budget.

Ein großer Zeit- oder Kamerasprung verwirft ungeeignete Historie und priorisiert die sichtbaren Nahdaten. Bei laufenden Schnitten sind nur die betroffenen Regionen und deren Schattenempfänger zu invalidieren. Würde jede beliebige Weltrevision jeden noch unfertigen Kandidaten verwerfen, könnte der Aufbau unter Dauereingriff verhungern. Dynamische Werfer werden separat aktuell erfasst. Halbfertige statische Kacheln dürfen nicht sichtbar werden.

### 5.3 Fehler aus Sonnenbewegung berechnen

Für Höhe H über einer ebenen Empfängerfläche und Sonnenhöhe e ist die horizontale Verschiebung `r=H*cot(e)`. Für kleine Winkeländerungen folgt `abs(delta_r)≈H*csc²(e)*abs(delta_e)`, Winkel in Radiant. Zusätzlich wirken Azimutänderung, Wind und Formänderung.

Beispiel mit **angenommenen** H=2000 m, 60 Bildern/s und lokaler Höhenwinkeländerung 0,3°/s:

| Sonnenhöhe | Schattenversatz | Änderung pro Bild, ungefähr |
|---|---:|---:|
| 30° | 3,46 km | 0,70 m |
| 10° | 11,34 km | 5,79 m |
| 5° | 22,86 km | 23,0 m |

Schon bei 10° überschreitet eine veraltete Aufnahme um ein Bild ein angenommenes 5-m-Fehlerbudget. Dann sind aktuelle Berechnung, eine geeignete geometrische Reprojektion oder eine ausdrücklich gröbere Schattendarstellung nötig. Ein starres Vierbilderintervall wäre hier falsch. Das flache Ebenenmodell ist eine lokale Rechenprobe; bei sehr großen Entfernungen müssen Planetenkrümmung und Atmosphärenweg berücksichtigt werden.

## 6. WebGPU-Ressourcen und Passreihenfolge

Die vorgeschlagenen 3D-Texturen benötigen keine Hardware-Raytracing-Erweiterung. RGBA16F ist als gefilterte Textur und als schreibende Speichertextur verwendbar; das optionale WGSL-Feature `shader-f16` ist dafür nicht nötig. Für eine portable Basis werden getrennte Lese- und Schreibressourcen benutzt. Arbeitsgruppen mit beispielsweise 4 × 4 × 4 Invocations bleiben bewusst klein. Tatsächliche Adapterlimits und Features werden abgefragt [Q10, Q11].

Die R16F-Wolkenschattenkarten werden im portablen Basispfad über einen Fragmentpass als Render Attachment erzeugt. Eine schreibende R16F-Storage-Textur im Compute-Pass verlangt `texture-formats-tier1`. Als Alternative verwendet Compute R32F und gegebenenfalls manuelle Filterung. Für RG32F-Historien wird ohne `float32-filterable` der Sample-Typ `unfilterable-float` mit `textureLoad` benutzt. Diese Unterschiede gehören in die Ressourcenerzeugung, bevor eine Qualitätsstufe freigeschaltet wird [Q10].

Die neuen Pässe hängen an bereits ermittelten Weltpositionen und Tiefen:

```text
Geometrie + aktuelle Tiefen
Sonnenkarten und Wolkenlicht vorbereiten
Lineare Oberflächenbeleuchtung in HDR-Szenenfarbe
Nebellicht und lokale Extinktion erzeugen, Historie prüfen, Tiefenintegrale bilden
Wolken in kleinerer Auflösung integrieren und rekonstruieren
Luftintervalle, Wolken, Oberflächen und Wasser in richtiger Tiefe zusammensetzen
Belichtung, Tonwertabbildung, Ausgabe-Farbraum genau einmal
```

Bei einer einfachen Bodenansicht liegen die Wolken hinter dem nahen Nebel; dann ist eine geordnete Komposition möglich. Beim Durchflug oder bei Wolken zwischen Bergen gilt die allgemeine Intervallrechnung. Abstandsmittel und -varianz einer Wolkenprobe genügen nicht für eine exakte Aufteilung vor und hinter einer Kante. Randpixel benötigen neue Strahlen oder zusätzliche Tiefensegmente. Ein bilaterales Hochskalieren allein löst diesen Fall nicht.

Der vorhandene farbige Distanznebel wird entfernt beziehungsweise in klar abgegrenzte Atmosphärenintervalle überführt. Der Wasserpfad erhält den Luftweg bis zur Wasseroberfläche und den Wasserweg separat. Der Voxelphysik-Commit wartet nicht auf Wolken- oder Schattenarbeit. Der im Projekt formulierte kurze Eingabevertrag bleibt eine eigene Abnahme und ist durch diese Bilder nicht nachgewiesen.

## 7. Qualitätsstufen und ausdrücklich angenommene Zeiten

Alle Zeiten in dieser Tabelle sind **unverifizierte Planungshypothesen für zusätzliche GPU-Arbeit**, keine Messwerte und keine Gesamtbildzeiten. Gemeint sind Nebel, Wolken, Rekonstruktion und durchschnittliche Pflege ihrer Caches unter einer Bodenansicht. Die Kosten der konkreten Cacheerzeugung sind noch zu kalibrieren. Wolkendurchflug, große Lichtänderungen und Neuaufbau können die Bereiche überschreiten.

| Stufe | Gedachte Hardware / Bild | Nebelraster | Wolkenraster und frische Phase | Schritte | Zusätzliche GPU-Zeit, Annahme |
|---|---|---|---|---:|---:|
| Kompatibel | Ältere oder schwache integrierte Grafik, 1080p | Analytischer Dunst | 2D-Himmel | entfällt | 0,25–0,8 ms |
| Niedrig | Moderne integrierte Grafik, 1080p | 128 × 72 × 48 | 480 × 270, alle | 24 | 2–5 ms |
| Mittel | Mittelklasse-GPU, 1080p | 160 × 90 × 64 | 960 × 540, jede zweite Probe | 32 | 2–4 ms |
| Hoch | Starke GPU, 1440p | 240 × 135 × 64 | 1280 × 720, jede zweite Probe | 48 | 2,5–5,5 ms |
| 4K ausgewogen | Beispielsweise RX-7900-XTX-Klasse | 240 × 135 × 64 | 960 × 540, alle | 64 | 3,5–7,5 ms |
| 4K sehr hoch | Starke GPU mit großem Restbudget | 320 × 180 × 96 | 1920 × 1080, jede zweite Probe | 64 | 6–12 ms |

Der Kompatibilitätspfad enthält ausdrücklich keine volumetrischen Wolken. Auf integrierter Grafik sollten wenige lokale Lichtquellen, kurze Nahnebelreichweite und grobe Wolkenschatten beginnen. Das Wort „integriert“ bezeichnet keine einheitliche Leistungsklasse. Geräteauswahl nur anhand des Herstellernamens ist ungeeignet; die Stufe wird anhand echter Passzeiten und Speichergrenzen gewählt.

Für Bennis RX 7900 XTX ist **Hoch in 1440p** der sinnvolle erste Versuch. Bei 4K würde ich zunächst das ausgewogene Profil verwenden. Die 4K-Höchststufe kann mit 12 ms allein 72 % eines 60-Hz-Bildbudgets verbrauchen. Ihre Eignung hängt von der übrigen Szene ab.

### 7.1 Zusätzlicher Speicher

Dieses konkrete Modell verwendet vier Nebelvolumen, drei RGBA16F-Wolkenfarbpuffer, zwei RG32F-Puffer für Abstände/Momente, einen zusätzlichen RGBA16F-Puffer in voller Bildauflösung, zwei 512²-R16F-Wolkenschattenkarten sowie einen 128 × 64 × 128 großen RGBA16F-Lichtcache.

Das R16F-Kartenpaar belegt 1 MiB und verwendet den beschriebenen Render-Attachment-Pfad. Ein R32F-Paar für portable Compute-Erzeugung erhöht jede folgende Summe um 1 MiB.

| Stufe | Summe der genannten Ressourcen |
|---|---:|
| Niedrig, 1080p | 43,26 MiB |
| Mittel, 1080p | 72,72 MiB |
| Hoch, 1440p | 135,56 MiB |
| 4K ausgewogen | 155,34 MiB |
| 4K sehr hoch | 320,13 MiB |

Nicht enthalten sind die bestehende Engine, Geometrieschattenkarten, Gerätepuffer-Overhead, zusätzliche Übergangsgenerationen sowie weitere Wetter- und Rauschtexturen. Checkerboard halbiert die Historienbelegung nicht. Auf integrierten GPUs teilen sich CPU und GPU häufig den physischen Speicher; ein separates GPU-Budget darf deshalb nicht gedankenlos zusätzlich zu einem bereits ausgefüllten Hauptspeicherbudget verbraucht werden.

Der Lichtcache verschiebt die Schattenarbeit in einen separaten Aufbau. Ein vollständiger 512²-Schattenmarsch mit 32 Proben kostet 8,39 Millionen Dichteauswertungen und wäre mehr als der sichtbare Wolkenmarsch der niedrigen Stufe. Die erste Implementierung muss daher Cacheableitung, räumliche Teilaktualisierung und Fehlerbudget gemeinsam messen. Die Zeitannahmen sind keine Behauptung, dass dieser Aufwand bereits optimiert wurde.

### 7.2 Grobe Entwicklungsdauer, ebenfalls eine Annahme

Falls zusätzlich zur Bildzeit ein Umsetzungsbudget benötigt wird: Für einen mit WGSL und der Engine vertrauten Entwickler, mit funktionierendem Build und nutzbaren Grafiktests, würde ich folgendes Arbeitsbudget ansetzen. Die Schritte bauen aufeinander auf; Zeiten sind keine Messwerte oder Festpreiszusagen.

| Arbeitsschritt | Angenommene Arbeitstage |
|---|---:|
| Linearer HDR-Pfad, eindeutige Tiefen und Wasserkomposition | 3–6 |
| Physikalischer Nahnebel, Sonnenabschattung und sichere Historie | 4–8 |
| Räumliche Wolken, Wolkenschatten und zeitliche Rekonstruktion | 8–15 |
| Wandernde Sonne, Schattenplanung und Fehlerbudgets | 5–10 |
| Zielgeräte, Lastspitzen, Qualitätsstufen und Regressionen | 5–10 |
| Gesamt für den beschriebenen Renderingausbau | **25–49** |

Das entspricht grob fünf bis zehn vollen Arbeitswochen. Ein planetenweiter Wetterkern, vollständige Flüssigwasser-Thermodynamik, eine neue Pflanzenbibliothek und eine vollständige physikalische Mehrfachstreuung sind darin nicht enthalten. Ein erster begrenzter Nebelprototyp kann früher sichtbar sein; er ist nicht gleichbedeutend mit den vollständig geprüften Stufen.

## 8. CPU-Bildprobe aus Gelände Revision 2

Die Eingabe ist die unveränderte Lieferung `Hestia_Terrain_Revision_2_2026-11-30.zip`. Verwendet werden die Originalfelder `lagoon_view.npz` und `lagoon_heightfield.npz`. Das Detailfeld deckt 256 × 256 m mit 0,5-m-Spalten ab; die Umgebung ist 1 × 1 km bei 1 m. Höhen sind in 0,125 m quantisiert. Die Landform wird nicht vertikal überhöht. Der zusätzliche originale 64-m-Ausschnitt bei 0,125 m ist im Paket enthalten, wird aber nicht fälschlich als flächendeckende Renderauflösung ausgegeben.

Alle vier Wetterlagen verwenden dieselbe Kamera und dieselben 96 deterministisch gesetzten Testbäume. Die Bäume wurden für diese Lichtprobe ergänzt; sie sind nicht Bestandteil des ursprünglichen Geländepakets und nicht die vollständige bestehende Pflanzenbibliothek. Ihre Würfelkanten liegen auf Vielfachen von 0,125 m. Das geerbte Wasser benutzt eine vereinfachte transparente, tiefenabhängig gefärbte Oberfläche.

| Bild | Sonnenhöhe | Nebel: Grundextinktion / Höhenmaß | Wolkenunter- und Obergrenze | Charakter |
|---|---:|---|---|---|
| Morgennebel | 12° | 0,037 1/m / 9 m | 650–1180 m | Bodennaher Dunst, warmes seitliches Gegenlicht |
| Regenhimmel | 31° | 0,010 1/m / 60 m | 480–1100 m | Geschlossene Schicht, kühles diffuses Licht |
| Gewitter | 25° | 0,013 1/m / 80 m | 370–1800 m | Dichtere Schicht, lokaler Blitz als Lichtfixture |
| Abendlicht | 7° | 0,006 1/m / 24 m | 650–1250 m | Tiefe warme Sonne, lange Schatten |

Diese Werte definieren vier gestaltete Testbedingungen. Sie sind keine Wettervorhersage. Der Blitz ist ein gesetztes emissives Kurvenobjekt mit einer Lichtquelle. Die Regensegmente sind geometrische Belichtungsstreifen als Anschauung und keine simulierte Fall- und Verschlusszeitintegration.

Die endgültigen Bilder entstehen in zwei nachvollziehbaren CPU-Schritten. Blender 4.3.2 mit Cycles rendert zunächst die Originaloberflächen mit 16 Samples, ohne Volumen und ohne Denoising, bei 960 × 540 Pixeln. Exportiert werden lineare Farbe, nichtsolare Beleuchtung, radiale Hauptkameratiefe und eine 1024² große Sonnen-Tiefenkarte. Ein separater Ebenentest prüft die Tiefenkonvention: Der perspektivische Blender-Z-Pass ist axial und wird vor dem Volumenmarsch in radiale Strahllänge umgerechnet. Die Schattenkarte bleibt in orthografischer Vorwärtstiefe.

Danach integriert der beigefügte C++-Renderer das Medium deterministisch auf vier CPU-Threads. Der lokale Nebel erhält höchstens 48 räumlich verteilte Segmente bis zur ersten Oberfläche oder 256 m radialer Entfernung. Die Wolken werden mit höchstens 24 m langen Schritten bis zur Oberfläche, zum Feldaustritt oder bis zu weniger als 0,0001 Resttransmittanz durchschritten. Die jeweilige Strahllänge bestimmt die Anzahl. Es gibt keine feste Maximalanzahl, die den hinteren Wolkenteil abschneidet. Ein dreidimensionaler sonnenorientierter Präfixcache liefert partielle optische Tiefen für die Selbstabschattung. Tatsächliche Probenzahlen und vorzeitige Abbrüche werden aufgezeichnet.

Das Wolkenfeld reicht in beiden Horizontalachsen von −12 bis +12 km; am äußeren Kilometer nimmt die Dichte ab. Damit sind die Sonnenwege über der 1-km-Landschaft für die vier konkreten Sonnen-/Höhenkombinationen abgedeckt. Horizontnahe Kamerastrahlen können dagegen die endliche Seitenwand erreichen. Ein planetenweiter Wolkenhorizont ist damit noch nicht nachgewiesen. Die Wolkenform stammt aus deterministischem dreidimensionalem Wertrauschen auf 16-m-Makrozellen, nicht aus einem gemalten Himmelsbild.

Die Lichtrechnung verwendet Einfachstreuung und eine begrenzte, gestaltete Himmelsaufhellung. Sie löst keine vollständige Mehrfachstreuung. Die Bodensonnenbeleuchtung wird sowohl mit der Wolkentransmittanz als auch mit der analytischen Nebeltransmittanz zum Sonnenlicht abgeschwächt. Für das Gewitter wird die Sonne getrennt exportiert, weil die starke Blitzquelle beim Differenzieren zweier stochastischer Oberflächenbilder sonst negatives Licht erzeugen kann. Der Blitz beleuchtet die Oberflächen, aber es wird noch keine Blitzstreuung innerhalb des Mediums gerechnet. Auch Regenstreuung, Windanimation und zeitliche Rekonstruktion sind in diesen Standbildern nicht implementiert.

Weitere Grenzen sind bewusst dokumentiert: Der grobe Lichtcache glättet kleine Wolkenschatten; der Sonnentransport durch den Nebel benutzt eine mittlere exponentielle Höhendichte ohne deren Rauschanteil. Außerhalb der geometrischen Schattenkarte wird in dieser lokalen Bildprobe freie Sicht angenommen. Das ist kein zulässiger allgemeiner Streamingvertrag der späteren Engine. Für alle vier Ansichten müssen die Zähler keine Überlappung zwischen dem begrenzten Nahnebel und der Wolkenschicht bestätigen. Der Näherungsfehler der geerbten transparenten Wasseroberfläche bleibt bestehen.

Alle vier Bilder erhalten dieselbe Belichtung und dieselbe dokumentierte Tonwertkurve. Es werden keine Bildinhalte nachgemalt oder durch ein generatives Bildmodell ergänzt. Die Bildbelege nennen Kamera, Parameter, Auflösung, Schrittzahlen, CPU-Dauer und SHA-256. Die endgültigen Dateien und Prüfungen werden in `evidence/final_verification.json` aufgeführt. Die Bilder belegen die räumliche Bildprobe unter diesen Näherungen. Sie belegen weder WebGPU-Leistung noch zeitliche Stabilität.


### 8.1 Aufgezeichnete CPU-Arbeit

| Bild | Tatsächliche Wolken-Sichtproben | Größte Schrittzahl eines Wolkenstrahls | Native CPU-Rechenzeit dieses Laufs |
|---|---:|---:|---:|
| Morgennebel | 20.801.354 | 281 | 5.85 s |
| Regenhimmel | 6.460.387 | 114 | 4.38 s |
| Gewitter | 5.047.388 | 85 | 1.98 s |
| Abendlicht | 23.345.685 | 301 | 11.55 s |

Alle Bilder enthalten zusätzlich 24.883.200 lokale Nebelproben. Die angegebenen Zeiten umfassen den nativen Lichtcache und die Volumenintegration auf vier CPU-Threads, ohne die vorherige Blender-Oberflächenberechnung und ohne Bildausgabe. Sie wurden bei wechselnder Auslastung dieser Arbeitsumgebung gemessen und sind kein kontrollierter Geschwindigkeitsvergleich der Wettertypen. Die native Referenz verwendet volle 960 × 540 Pixel und feste Meter-Schritte; sie ist nicht die niedrig aufgelöste, zeitlich rekonstruierte WebGPU-Stufe. Sämtliche vier Zähler melden null überlappende Nahnebel-/Wolkenintervalle, null NaN/Inf-Ausgaben, null negative Ausgabekanäle und null hart abgeschnittene Wolkenstrahlen.

## 9. Rechenprüfung und Abnahme der späteren Engine

Die mitgelieferte Python-Rechenprobe prüft das homogene Segment gegen die geschlossene Lösung. Für `sigma_t=0,1 1/m`, 10 m Strecke, Quellterm 0,02 und Hintergrund 1 gilt:

- Transmittanz: **0,36787944117144233**.
- Ausgehendes Licht: **0,4943035529371539**.
- Zerlegung in 1, 2, 3, 7, 8, 32, 64, 128 oder 1024 Schritte: größte Abweichung **2,50 × 10⁻¹⁵** in der ausgeführten Float64-Referenz.

Zusätzlich wurden leerer Raum, der Grenzfall verschwindender Extinktion, ein konservatives isotropes Gleichgewicht, Dichte-/Massenskalierung und die Reihenfolge der Komposition geprüft. Die Programmausgabe steht in `evidence/reference_checks.json`; Rohwerte liegen als CSV bei. Das beweist die skalare Referenzrechnung, nicht die Genauigkeit von FP16-GPU-Puffern oder die Konvergenz einer räumlich wechselnden Wolkendichte.

Der tatsächlich benutzte C++-Integrator hat zusätzlich eigene Float32-Prüfungen bestanden: größte Abweichung der homogenen Streurechnung 7,63 × 10⁻⁶; numerisches Integral der HG-Funktion über die Kugel 0,999999756. Dünne Segmente, Streurichtung und radiale Weglänge wurden ebenfalls geprüft. Diese Ergebnisse stehen in `evidence/cpu/numerical_checks.json`.

Für die WebGPU-Implementierung sind folgende voneinander getrennte Nachweise nötig:

1. Homogene Schicht gegen dieselben Sollwerte, mit zur Rechen- und Speicherpräzision passender Toleranz.
2. Kein zusätzlicher Helligkeits- oder Mengensprung bei Rasterwechsel. Veränderliche Dichte konvergiert gegen eine feinere Probe.
3. Kameraschwenk, 10 und 50 m/s Fahrt, verdeckte und neu freigelegte Himmelspixel sowie dünne Äste. Grenzpixel innerhalb von Wolken separat prüfen.
4. Wind, beschleunigter Tageslauf, tiefe Sonne, Zeitwechsel und ein Blitz. Historienfehler und längste Schattenalter messen.
5. Schnitt an einem schattenwerfenden Baum oder Felsen: neue Geometrie, Schatten und Nebelrevision sichtbar zuordnen. Atmosphäre darf den Physik-Commit nicht blockieren.
6. Bodenansicht und Wolkendurchflug als unterschiedliche Szenen messen. Pro Adapter Browserversion, Bildgröße, Qualitätsstufe, Arbeitszähler, p50/p95/p99 und längste Bilder berichten.

`timestamp-query` wird nur verwendet, wenn der Adapter das optionale Feature anbietet. Abfragen werden über einen kleinen Ring asynchron ausgelesen. Jeden Frame auf den Abschluss aller GPU-Arbeit zu warten würde den Messgegenstand verändern. Eine GPU-Passzeit beweist keine tatsächliche Präsentationslatenz auf dem Bildschirm [Q10].

## 10. Quellen und Herkunft

Die Webquellen wurden am 1. Dezember 2026 geprüft. Die angegebene aktuelle WebGPU-Fassung ist der Editor-Entwurf vom 28. November 2026; die veröffentlichte W3C-CR-Fassung trägt den 16. November 2026. Ein Entwurf allein beweist keine Freischaltung aller optionalen Features in jedem Browser. Context7 wurde für `/gpuweb/gpuweb` genutzt; relevante Aussagen wurden anhand der normativen Dokumentation gegengeprüft.

| Kennung | Primärquelle | Verwendet für |
|---|---|---|
| Q1 | [Bart Wronski: Volumetric Fog, SIGGRAPH 2014](https://bartwronski.com/wp-content/uploads/2014/08/bwronski_volumetric_fog_siggraph2014.pdf) | Sichtkegelraster, Schatten im Medium, Integration |
| Q2 | [PBRT 4: Transmittance](https://www.pbr-book.org/4ed/Volume_Scattering/Transmittance) | Extinktion und segmentweise Transmittanz |
| Q3 | [PBRT 4: Phase Functions](https://www.pbr-book.org/4ed/Volume_Scattering/Phase_Functions) | Normierung und Richtungsdefinition der HG-Funktion |
| Q4 | [Epic: Volumetric Fog](https://dev.epicgames.com/documentation/en-us/unreal-engine/volumetric-fog-in-unreal-engine) | Dichte im Sichtkegel, zeitliche Artefakte und Wasserpartikel |
| Q5 | [Epic: Volumetric Cloud Component](https://dev.epicgames.com/documentation/en-us/unreal-engine/volumetric-cloud-component-in-unreal-engine) | Wolkenstreuung, Beer-Schattenkarten und Lichtstrahlen |
| Q6 | [Toft, Bowles, Zimmermann: Optimisations for Real-Time Volumetric Cloudscapes, 2016](https://arxiv.org/pdf/1609.05344) | Analytische Segmente, Jitter und zeitliche Rekonstruktion |
| Q7 | [Guerrilla: Nubis³, 5. August 2023](https://www.guerrilla-games.com/read/nubis-cubed) | Voxelwolken und Durchflug als Produktionsreferenz |
| Q8 | [Microsoft: Cascaded Shadow Maps](https://learn.microsoft.com/en-us/windows/win32/dxtecharts/cascaded-shadow-maps) | Stabile Kaskaden und Übergänge |
| Q9 | [Guerrilla: Nubis, 31. Juli 2017](https://www.guerrilla-games.com/read/nubis-authoring-real-time-volumetric-cloudscapes-with-the-decima-engine) | Wolkenform, Animation und zeitabhängige Beleuchtung |
| Q10 | [WebGPU, Editor's Draft](https://gpuweb.github.io/gpuweb/) und [veröffentlichte W3C-Fassung](https://www.w3.org/TR/webgpu/) | Texturformate, Limits, Nutzung und Zeitabfragen |
| Q11 | [WGSL-Spezifikation](https://www.w3.org/TR/WGSL/) | Speichertexturen und explizite Texturabtastung |
| Q12 | [Sébastien Hillaire: A Scalable and Production Ready Sky and Atmosphere Rendering Technique, 2020](https://sebh.github.io/publications/egsr2020.pdf) | Gemeinsames planetarisches Modell für Himmel, Sonnenweg und Fernluft |

Repositoryquellen sind mit exakten Commit-URLs in `INTEGRATION.md` verzeichnet. Der vollständige Originalrenderer ist als Herkunftsbeleg beigefügt. `terrain_scene.py` übernimmt dessen Geometrieerzeugung; `atmosphere_scene.py` definiert die neue CPU-Lichtprobe. Originaleingaben werden byteweise über SHA-256 gebunden. Es wurde kein Produktbranch verändert oder veröffentlicht.
