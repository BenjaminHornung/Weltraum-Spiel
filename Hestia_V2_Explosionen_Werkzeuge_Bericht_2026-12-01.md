# Hestia Engine V2: Explosionen, Druckwellen und Werkzeuge

**Berechnete Referenz und Integrationsentwurf, 1. Dezember 2026**  
Raster: 0,125 m. Status: `PROPOSED_REFERENCE`, nicht in die Produktengine integriert.

## Ergebnis und Entscheidung

Die feste Abtragsform sollte durch einen energiebegrenzten Materialauftrag ersetzt
werden. Ein getrenntes Druckmodell belastet exponierte Flächen und erzeugt lineare
und rotatorische Impulse. Masse, Energie und Weltänderung bekommen eigene Belege.
Die beiliegende Referenz führt genau dafür reproduzierbare Rechenfälle aus.

Das Ergebnis ist eine physikalisch begründete Spielnäherung. Es ist **keine
experimentell validierte Vorhersage realer Explosionskrater**. Besonders die
Energiekopplung, zusätzliche Zerkleinerungsarbeit und Auswurfverteilung sind offen
deklarierte Spielannahmen. Rückfall, Nachrutschen, plastische Stahlverformung,
kompressible Gasströmung und ein vollständiger Splitterflug sind nicht gerechnet.
Diese Grenzen sind materiell: Sie verändern sichtbare Kraterformen und Folgeschäden.

## 1. Abgleich mit den tatsächlich gefundenen Referenzen

| Paket | Verwendeter Branch | Fixierter Commit |
| --- | --- | --- |
| 2.3 | feature/hestia-engine-v2-phase-2-3 | 23bebf1fe60dbb7bc306f82952a3d87c46640dc4 |
| 3.1, zweiter Bildhalt | feature/hestia-engine-v2-phase-3-1 | 73d0419fe120c6cf6d085832c26a3505fe1e00e5 |

Die 2.3-Referenz ist vom 29.11.2026, der 3.1-Stand vom 30.11.2026. `main`
liegt bei einem älteren Oktoberstand. Die vorliegenden Referenzen sind Entwicklungs-
branches mit Berichten und Quelltext, keine in dieser Recherche gefundenen Release-ZIPs.

In `sprengplatz.rs` lautet die Granatenform `[25,8,25]`, Zielmenge 5.000 Zellen.
Bei Luftlücken werden weitere belegte Zellen ergänzt. Das sind bei voller Belegung
9,765625 m³. Direkter Granatenabtrag prüft keine materialabhängige Energie.
`Sphere.impulse` wird in `SphereImpulse.speed` übernommen und erzeugt eine
Startgeschwindigkeit. Es ist somit noch kein Impuls in N s. Die physische Lagune
verwendet `STONE=1`; sichtbare Sand- und Bodenfarben des 3.1-Shaders sind keine
entsprechenden physikalischen Material-IDs. Quellen: [R1], [R2], [R3].

Massenintegration, Schwerpunkt, vollständige Trägheit, kompakte Körper und die
Schrittveröffentlichung sind brauchbare Anschlüsse. Die neue Tabelle braucht echte
Material-IDs im Kern. Die vorhandenen `strengthN`-Werte dürfen nicht in Joule
umbenannt werden. Im betrachteten Engine-V2-Protokoll fehlen außerdem die unten
vorgeschlagenen expliziten Eingaberevisionen. Einzelheiten stehen in
`evidence/repository_reference.md`.

## 2. Energievertrag

Ein Ereignis enthält mindestens Position, Energie, Medium, räumliches Profil,
Pulsdauer, Materialkatalog-Version, Ereignis-ID und Eingaberevision. Joule allein
bestimmen weder Druckverlauf noch Kraterform.

Die gemeinsame Buchhaltung lautet:

`E0 = Materialarbeit + Hubarbeit + ΔK + gespeicherte Energie + Wärme/Verluste + entkommen + ungelöst`.

Der letzte Term verhindert, dass ein Arbeitslimit als physischer Energieverlust
versteckt wird. Eine unbekannte Region ist kein freier Raum. Ein dauerhaft
abgebrochener Auftrag muss seine verbleibende Energie ausweisen. Fortsetzung behält
sie unverändert im Auftrag.

Für die Vergleichsfälle ist **E0=1.000.000 J** frei als Engine-Testenergie gewählt.
Das ist keine Umrechnung einer realen Granate. Die Aufteilung beträgt:

- 400.000 J im Materialkanal,
- 200.000 J im Luftdruckkanal,
- 400.000 J übrige, hier nicht aufgelöste Prozesse und Verluste.

Die Kraterfixture untersucht den Materialkanal; die Fassaden- und Körperfixtures
untersuchen den Luftdruckkanal. In jeder Fixture sind die anderen Anteile bereits
reserviert und werden nicht erneut als Schaden oder Impuls ausgegeben. Die
Druckfixture berechnet insbesondere keinen zusätzlichen Bodenaushub. Eine künftige
Liveintegration muss beide Kanäle gemeinsam an dasselbe Ereignis binden.

### Räumliche Abnahme

Bei einer isotropen Quelle beträgt die Energiefluenz auf einer Kugelfläche
`F(r)=E/(4πr²)`. Ein Winkelpaket besitzt dagegen eine feste Energie
`E_k=E*ΔΩ_k/(4π)`. Seine Fläche wächst mit `r²`. Es wäre falsch, Paketenergie und
Flächendichte zusätzlich beide mit `1/r²` zu vermindern.

Der Materialtransport nutzt 4.096 gleich gewichtete antipodale Richtungen und
voxelweises DDA. Jede erreichte Zelle entzieht den benötigten Anteil. Nur bezahlter
Abtrag lässt den Rest weiterlaufen. Je weiter die Front läuft, desto größer wird
ihre Fläche und desto weniger Energie erreicht eine einzelne Zelle. Massive,
teure Zellen halten die Front auf. Der aktuelle Referenzraum ist ein homogener
Halbraum; heterogene Schichten und bewegte Körper sind ein Integrationsschritt.

### Gemeinsam ausgewertete Wellenfronten

Eine zuerst getestete Variante bearbeitete Strahlen bis zum Ende nacheinander.
Die Gegenprüfung fand dabei Reihenfolgeabhängigkeit. Sie wurde ersetzt:

1. Alle noch aktiven Pakete liefern ihre nächste Zellabfrage.
2. Beiträge derselben Zelle werden gesammelt.
3. Die Zelle verbraucht höchstens ihre noch fehlende Arbeit.
4. Falls sie freigeräumt wird, wird Restenergie proportional auf die ankommenden
   Pakete verteilt; andernfalls bleibt die Arbeit als unterschwelliger Schaden.
5. Erst danach beginnt die nächste Transportfront.

Damit stimmen die entfernten Zellen bei Basisreihenfolge, Umkehrung und einer
unabhängigen Permutation in den geprüften Fällen überein. Das ist weiterhin ein
diskretes Schadensmodell, kein zeitaufgelöster elastischer Wellenlöser. Die Fronten
sind algorithmische Transportphasen und keine behaupteten physikalischen Zeitschritte.

## 3. Materialparameter und ihre Bedeutung

Vier Größen sind zu trennen: Dichte, Versagensspannung, Rissarbeit und zusätzliche
irreversible Volumenarbeit. Eine Rissfläche A kostet `Gc*A`. Plastische Arbeit
ist `V*integral(sigma:d_epsilon_plastic)`. Obwohl `Pa=J/m³`, ist eine Druckfestigkeit
ohne Deformationsweg keine Zerkleinerungsenergie. Die FHWA-Regularisierung und
Originalversuche zu Kalkstein stützen diese Trennung [S1], [S3].

### Vorgeschlagene Spieltabelle

Alle Zahlen sind **ausgewählte Engine-Voreinstellungen**, keine gemeinsame
gemessene Werkstoffserie. `w_bulk`, Reibung und Rückprall sind besonders deutlich
als Kalibrierparameter zu verstehen. `Gc` bezeichnet projizierte Rissfläche
einschließlich der zwei entstehenden freien Oberflächen.

| Stoff | ρ kg/m³ | Gc J/m² | w_bulk MJ/m³ | Druck/Fließen MPa | μ | e | Verhalten |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Sand | 1.600 | 0 | 0,030 | kein Einzelwert | 0,60 | 0,05 | körnig |
| Erde | 1.700 | 20 | 0,100 | 0,10 | 0,65 | 0,05 | kohäsiv/körnig |
| Kalkstein | 2.500 | 80 | 0,600 | 80,00 | 0,65 | 0,15 | spröde |
| Mauerwerk | 1.800 | 40 | 0,300 | 10,00 | 0,70 | 0,10 | spröde, Fugen |
| Beton | 2.400 | 120 | 1,200 | 35,00 | 0,75 | 0,10 | spröde |
| Stahl | 7.850 | 50.000 | 50,000 | 250,00 | 0,45 | 0,25 | zäh/plastisch |
| Glas | 2.500 | 8 | 2,000 | 800,00 | 0,40 | 0,15 | spröde, Platte |
| Holz | 500 | 240 | 0,400 | 35,00 | 0,60 | 0,15 | faserabhängig |

**Festigkeitsausnahmen:** Bei Stahl meint 250 MPa den angenäherten Fließbeginn,
keinen spröden Druckbruch. Bei Holz gelten 35 MPa näherungsweise parallel zur Faser;
quer ist eine eigene Größenordnung von etwa 3 bis 4 MPa vorzusehen. 0,10 MPa für
Erde bezeichnet nur die gewählte kohäsive Spielklasse. Lockerer Sand erhält keine
universelle Druckbruchschwelle. Glas kann hohe Druckspannungen tragen und trotzdem
als dünne gebogene Scheibe bei viel kleinerem Außendruck brechen [S2], [S5], [S6], [S7].

**Einordnung der Größenordnungen:** Trockene Sand-Schüttdichten in [S2] entsprechen
etwa 1.440 bis 1.860 kg/m³. Die ausgewählten 1.600 kg/m³ liegen darin. [S1] führt
Betonmodelle für verschiedene Festigkeiten und Rissenergien in der Größenordnung
einiger zehn bis über hundert J/m². Ein Kalksteinversuch berichtet für eine Probe
78,76 J/m² gesamte Rissarbeit [S3]. Ein Mauerwerksmodell nutzt 12 J/m² für einen
schwachen Verband; unsere 40 J/m² sind eine eigenständige stärkere Spielwahl [S4].
Für Fichtenspaltung wurden 180 bis 280 J/m² gemessen, Mittel 240 [S8].

Für Stahl ist die zusätzliche Arbeit von 50 MJ/m³ transparent als angenähert
`250 MPa * 0,20 plastische Dehnung` motiviert. Sie ist keine gemessene universelle
Trennarbeit. Der hohe Gc-Ersatzwert beschreibt eine zähe Trennklasse. Vor dem Löschen
braucht Stahl im Produktmodell einen plastischen Zustand und ein Dehnungs-/Trennkriterium.
Diese Plastizität ist in der jetzigen Kraterprobe nicht implementiert.

Für Glas ergeben `K_IC≈0,75 MPa sqrt(m)` und `E≈72 GPa` ungefähr 7,8 J/m² im
ebenen Spannungszustand. Das motiviert 8 J/m²; es ist nur die Rissarbeit, nicht
Fensterrahmen-, Zerkleinerungs- und Bewegungsenergie [S5], [S9].

### Arbeit eines abgetragenen Voxels

`V = h³ = 0,001953125 m³`, `A = h² = 0,015625 m²`.

Die Referenz nutzt

`Q_cell = V*(w_bulk + 3*Gc/l_fragment) + m*g*Δy + 0,5*m*v_out²`.

`l_fragment=0,125 m` ist eine **physische** Zielgröße und wird beim Verfeinern des
numerischen Rasters nicht automatisch halbiert. Der Faktor drei approximiert
vollständige Würfelfragmentierung im Inneren eines großen Volumens, mit jeder
inneren Grenzfläche einmal gezählt. Er ist kein exaktes Aufbrechen aller sechs
Bindungen jeder Randzelle. Für größere, intakt ablösende Stücke muss das Produktmodell
tatsächlich neue Trennflächen zählen und darf nicht das ganze Volumen pulverisieren.

`w_bulk` ist zusätzliche Arbeit außerhalb der ausdrücklich abgerechneten
Makrorisse. Es wurde hier nicht an eine Messreihe explosiver Abtragung angepasst.
Das Nachrutschen von Sand, Bewehrung, Fugen und Holzfasern verlangen eigene Zustände.
Reibung und Rückprall werden erst beim anschließenden Körper-/Schuttkontakt wirksam;
die jetzige Aushubprobe simuliert diese Kontaktphase nicht.

### Reibung und Rückprall

Die Einzelwerte sind Kürzel für Paarungen. Als deklarierte Startkonvention kann
`mu_ab=sqrt(mu_a*mu_b)` und `e_ab=min(e_a,e_b)` dienen, ergänzt um Paarüberschreibungen.
Das sind Engineentscheidungen. Die Rückprallzahl beschreibt normale relative
Geschwindigkeit; im einfachen zentralen Stoß verbleibt der normale Energieanteil
`e²`. Rauheit, Feuchte, Form und Geschwindigkeit beeinflussen reale Kontakte.

## 4. Gerechnete Materialfälle

Identische Eingangsenergie, Quelle im Mittelpunkt der obersten Materialzelle:
`(0,0625;-0,0625;0,0625) m`. Oberfläche y=0. Auswurf wird bis y=0,125 m angehoben;
anschließend sind 4 m/s in einem deklarierten nach oben gerichteten Auswurfprofil
reserviert. Der Druckkanal wird nicht als zusätzliche Auswurfenergie verwendet.

| Material | Tiefe m | Ausdehnung x/z m | Zellen | Volumen m³ | Masse kg | Summe \|J\| N s |
| --- | --- | --- | --- | --- | --- | --- |
| Sand | 1,250 | 2,625 / 2,625 | 1.891 | 3,693359 | 5.909,375 | 23.637,500 |
| Kalkstein | 0,625 | 1,125 / 1,125 | 153 | 0,298828 | 747,070 | 2.988,281 |
| Beton | 0,500 | 0,875 / 0,875 | 79 | 0,154297 | 370,312 | 1.481,250 |

![Berechnete Voxelmulden und Querschnitte](image/crater_comparison.png)

**Was die Zahl „Tiefe“ bedeutet:** Abstand der ursprünglichen Oberfläche zur
untersten entfernten Zellunterkante. Die x/z-Angaben sind die maximale Ausdehnung
entfernter Zellen, kein gefitteter kreisrunder Durchmesser. `Summe |J|` addiert die
Beträge der Auswurfimpulse; sie ist nicht der Nettoimpuls des gesamten Ereignisses.
Nettoimpuls und entgegengesetzte Reaktion des gebundenen Untergrundes stehen im JSON.
Die Referenz führt diese Reaktion nur im Beleg, nicht als bewegte Erde/Luft.

Masse verschwindet nicht. Die verlorene Terrainmasse geht vollständig in den
Auswurfbestand. Visuell weniger Schuttpartikel zu zeichnen darf diesen Bestand
nicht reduzieren. Die Rechnung prüft den Transfer; sie simuliert keine späteren
Flugbahnen und keine spätere Ablagerung.

### Energiebeleg

| Konto im 400-kJ-Materialkanal | Sand kJ | Kalkstein kJ | Beton kJ |
| --- | --- | --- | --- |
| Bruch und zusätzliche irreversible Materialarbeit | 110,801 | 179,871 | 185,601 |
| Hubarbeit | 32,731 | 2,488 | 1,043 |
| Auswurfbewegung | 47,275 | 5,977 | 2,962 |
| Unterschwellige Materialschädigung | 24,386 | 49,864 | 58,911 |
| In zertifizierten leeren Halbraum entkommen | 184,807 | 161,801 | 151,482 |
| Unbekannte Weltgrenze | 0,000 | 0,000 | 0,000 |
| Künstliche Reichweitengrenze | 0,000 | 0,000 | 0,000 |

Die Konten summieren sich je Material auf 400 kJ bis zu Rundung im Nanojoulebereich.
Die 200 kJ Luft und 400 kJ übrigen Anteile bleiben getrennt. Unterschwelliger Schaden
ist kein wiederverwendbarer Akku für spätere kinetische Energie. Ein fortgesetztes
Produkt-DamageState muss irreversible Riss-/Plastikzustände speichern und Hub-/Bewegungs-
arbeit bei einem späteren Auswurf neu finanzieren.

### Was der Literaturvergleich tatsächlich trägt

| Primärversuch | Gemessene Geometrie | Verwendung hier |
| --- | --- | --- |
| Explosiver Feldversuch in kalkhaltigem Sand, Li et al. 2024, BE1 | D=0,32/0,35/0,34 m und d=0,10/0,13/0,11 m; daraus d/D=0,313/0,371/0,324 | Direkter explosiver Formvergleich, keine Energiegleichsetzung |
| Sand, Mazur et al. 2022 | D etwa 0,249 bis 0,335 m, d etwa 0,052 bis 0,066 m; d/D etwa 0,20 | Formvergleich, keine Energiegleichsetzung |
| Glaskugelgranulat, Yamamoto et al. 2006 | d/D am Rand transient 0,26 bis 0,27; final 0,11 bis 0,14 | Belegt notwendige Trennung von Kavität und Endkrater |
| Marmor, Winkler et al. 2018 | D 57±4 mm, d 6±0,4 mm | Flacher Endkrater durch Abplatzung und Folgeprozesse |
| Quarzit, gleicher Artikel | D 73±13 mm, d 10,6 mm | Risse unterhalb der sichtbaren Grube sind eigener Zustand |

Li et al. [K5] mitteln drei Durchmesser und entfernen Rückfall vor der Tiefenmessung.
Der Vergleich betrifft kalkhaltigen Sand, keinen massiven Kalkstein. Quellen [K1]
bis [K3] betreffen mechanische Impaktversuche. Alle Vergleichsreihen haben andere
Randbedingungen: **kein Abgleich identischer Explosionsenergie**. Marmor ist zudem
kein Ersatzmesswert für unseren Kalkstein. Eine universelle Liste „Joule zu
Kraterradius“ lässt sich daraus nicht ableiten. Holsapple/Schmidt zeigen bereits
für Explosionskrater, dass Kubik- oder Viertelwurzel nur unter bestimmten
Ähnlichkeitsannahmen gelten [K4].

Die hier freigeräumten Voxelmulden sind im Verhältnis zur Breite deutlich tiefer
als mehrere dieser Endkrater. **Sie sollten deshalb nicht als bereits validierte
Endform ins Spiel übernommen werden.** Für Sand fehlt insbesondere eine
mengenerhaltende Umlagerung nach Böschungswinkel und Rückfall. Für Gestein fehlen
freie Oberflächen, Abplatzung, Klüfte und zurückfallende Fragmente als eigene Mechanismen.
Ein bloßes optisches Flachziehen des Meshes würde den Voxel-/Massenvertrag verletzen.

Eine nützliche analytische Kontrolle ist bei angenähert konstanter Volumenarbeit
`V≈E_coupled/w_eff`, somit bei gleicher Form `R∝E^(1/3)`. Für vorwiegend gravitative
Hubarbeit folgt näherungsweise `E∝rho*g*R⁴`. Das erklärt sublineare Größenänderung,
ersetzt aber weder Kopplungsparameter noch die Material- und Geometrieprüfung.

## 5. Druck, Impuls und Abschattung

### Energiebegrenzter Luftdruckproxy

Die erste direkte Komponente verwendet einen positiven Dreieckspuls:

`p(t)=p0*(1-t/tau), 0<=t<=tau`.

Im linearakustischen Modell gilt `F=integral(p²/(rho_air*c_air) dt)` und daher

`p0=sqrt(3*rho_air*c_air*F/tau)`, `j=integral(p dt)=p0*tau/2`.

Die Probe verwendet rho_air=1,2 kg/m³, c_air=343 m/s, tau=0,012 s. Der Abstand
wird im Proxy mindestens auf 0,25 m begrenzt. Das vermeidet eine numerische
Singularität, ersetzt aber kein Nahfeldmodell. Die Sphärenfluenz fällt wie 1/r²;
der Druck dieses besonderen linearen Proxys fällt bei gleicher Pulsdauer wie 1/r.
Eine reale nichtlineare Stoßwelle hat damit nicht automatisch denselben Verlauf.

Jedes Winkelpaket trifft nur den ersten Empfänger im unveränderten Snapshot.
Seine Energie wird einmal zugeordnet. Hinter einer Mauer gibt es in diesem direkten
Pfad keinen Beitrag. Glas, das in dieser Auswertung bricht, macht den Weg derselben
ersten Komponente nicht rückwirkend frei. Ein späterer Druckanteil muss mit
eigener Laufzeit und verbleibender Energie gerechnet werden.

Die Referenz verwendet exakte Ray/AABB- beziehungsweise Ray/Platten-Schnitte an
homogenen Testgeometrien. Sie behauptet nicht, diese Abfragen seien vollständige
Traversal durch beliebige voxelisierte Häuser. Im Kern gehören dazu materiallesende
DDA, Blocküberspringen und inverse Körpertransformationen.

**Hinter Mauern ist nur die direkte Komponente null.** Reale Wellen beugen sich um
Kanten, reflektieren und können sich in Räumen überlagern [S10]. Der Produktentwurf
soll dafür einen zweiten, groben Luftzellen-Transport mit Laufzeit und gemeinsamem
Restenergiekonto vorsehen. Eine konstante Zusatzkraft durch jede Mauer wäre kein
ausreichendes Ersatzmodell. Diese indirekte Ausbreitung ist noch nicht implementiert.

### Kraft wirkt auf Flächen, Impuls auf Körper

Die gewählte direkte Näherung belastet exponierte Oberflächen normal:

`J_i=j_i*A_i*cos(theta_i)*n_inward`, `L_i=(x_i-COM) cross J_i`.

Alle Beiträge eines Körpers werden zuerst zu J und L zusammengefasst. Mit dessen
vorheriger Bewegung und Weltträgheit lautet der Energiezuwachs für einen gemeinsamen
Skalierungsfaktor lambda:

`DeltaK(lambda)=lambda*(v dot J + omega dot L) + lambda²/2*(J²/m + L^T I_world^-1 L)`.

Falls das zugeteilte Wellenbudget überschritten würde, begrenzt die positive Lösung
dieser quadratischen Ungleichung den gesamten Impuls. Unabhängige Caps je Fläche
würden Kreuzterme übersehen. Eine rein translatorische Prüfung würde Drehenergie
übersehen. Bei einem abbremsenden Körper geht die verlorene Bewegungsenergie in das
Restkonto des Mediums. Die aktuelle Fixture benötigt nur diagonale Weltträgheiten
achsparalleler Würfel; allgemeine Körper benötigen den vollen Tensor.
Die Normalenregel setzt außerdem eine Quelle außerhalb des empfangenden Körpers
voraus. Eine innere Quelle braucht eine getrennte Lastkonvention und ist in dieser
Druckreferenz nicht abgedeckt.

Im bestehenden Rust-Kern entspricht das `apply_impulse_at_point` oder äquivalenten
aggregierten linearen und rotatorischen Impulsen. Elternbewegung bleibt beim
Fragmentübergang erhalten. Weil die Voxelmasse explizit übergeben wird, bleibt die
Kollidermasse null, damit sie nicht doppelt gezählt wird. Context7 und der tatsächlich
vendorte Rapier-0.36.0-/Parry-0.31.1-Code wurden dafür abgeglichen [R2].

## 6. Glasfassade und dünne Wände

### Geometrie und Plattenmodell

Quelle `(0;1,5;0) m`, Fassade bei x=3 m, vier Scheiben nebeneinander und zwei
übereinander. Jede Scheibe ist 1 × 1,5 m groß, 8 mm dick und 30 kg schwer.
Der physische Massenanteil eines flächig gefüllten Rastervoxels beträgt nur
`8/125=0,064`. Eine volle 125-mm-Glaszelle wäre 15,625-mal schwerer.

Eine Scheibe bleibt ein zusammenhängendes Bauteil. Ihre 96 Darstellungs-/Adresszellen
pro Scheibe schaffen keine zusätzlichen Auflager. Das Modell nutzt die erste
Sinusmode einer an vier Rändern einfach gelagerten Platte:

`D=E*t³/[12*(1-nu²)]`,
`omega11=pi²*sqrt(D/(rho*t))*(1/a²+1/b²)`,
`M11=rho*t*a*b/4`.

Das modale Kraftintegral gewichtet Druck mit der Sinusform. Die Dreiecksanregung
wird analytisch einschließlich der freien Nachschwingung integriert und gegen eine
unabhängige numerische Integration getestet. Die Oberflächen-Biegespannung wird
mit einer ausdrücklich gewählten Spiel-Zugschwelle von 35 MPa verglichen. E=72 GPa,
nu=0,22 und rho=2500 kg/m³ stammen aus dem Herstellerdatenblatt [S5].

35 MPa ist kein universeller Literatur-Bruchdruck. Die 41 MPa im Herstellerblatt
bezeichnen einen Mittelwert aus einem definierten Biegezugtest mit anderer Lastdauer.
Glasfehler, Vorspannung, Rahmen und Verbundfolie ändern das Ergebnis.

Für die minimale Kreuzrissannahme kostet die Trennung `Gc*t*(a+b)=0,16 J` pro
Scheibe. Der Rest der zugeordneten Energie bleibt als ungelöste Wechselwirkung
erhalten. Diese Zahl bedeutet nicht, dass die gesamte Scheibe für 0,16 J zu feinem
Staub wird. Eine andere Rissanzahl besitzt eine andere neue Rissfläche.

### Berechnete Fassadenantwort

Die Abschattungsmauer ist im zweiten Fall 0,25 m dick, bei x=1 bis 1,25 m und
deckt z=-2 bis 0 m ab. Sie ist in diesem Druckfixture ein festes Hindernis.

| Fall | Bruchindikatoren von 8 | Direkt sichtbare Scheiben: p̄_max kPa | j̄ Pa s |
| --- | --- | --- | --- |
| facade_open | 8 | 10,10 bis 12,12 | 60,62 bis 72,72 |
| facade_shielded | 4 | 10,10 bis 12,10 | 60,62 bis 72,62 |

![Berechnete direkte Druck- und Fassadenantwort](image/pressure_comparison.png)

In der offenen Fassade entsprechen die acht Bruchindikatoren 12 m² Glasfläche
beziehungsweise 768 Adresszellen. Hinter der Mauer sind es vier, also 6 m² oder
384 Adresszellen. Das sind **Subvoxelplattenzellen**, keine massiven Materialwürfel.
Die Bruchmasse beträgt 240 kg beziehungsweise 120 kg; sie darf beim Entfernen des
Plattenzustands nicht verschwinden. Der Code setzt Bruchflags und bilanziert die
Rissarbeit; er erzeugt noch keine fliegenden Splitterkörper.

Die hypothetische intakte lineare Antwort erreicht ungefähr 24 bis 29 mm Auslenkung,
also mehr als die Plattendicke. Der Export markiert das ausdrücklich. Die berechneten
Flags sind deshalb ein **Spielindikator**, kein realer Glasbruchnachweis. Membranspannung,
große Durchbiegung, höhere Moden und Lastankunft über die Fläche fehlen. Die angegebenen
Prüfspannungen von etwa 79 bis 94 MPa sind keine Spannungen, die eine bereits
gebrochene Scheibe anschließend weiter tragen würde.

### Impulse auf lose Körper

Separate Fixture: zwei 0,5-m-Würfel mit jeweils 20 kg bei `(2,25;1,5;±1,6) m`.
Sie stehen in gleicher Entfernung von der Quelle. Die Fassaden- und Körperläufe
sind getrennte Experimente und geben ihre 200 kJ nicht gemeinsam mehrfach aus.

| Fall | Körper | \|J\| N s | Endtempo m/s | ΔK inkl. Rotation J |
| --- | --- | --- | --- | --- |
| bodies_open | cube_negative_z | 21,801 | 1,090 | 11,888 |
| bodies_open | cube_positive_z | 22,014 | 1,101 | 12,121 |
| bodies_shielded | cube_negative_z | 0,000 | 0,000 | 0,000 |
| bodies_shielded | cube_positive_z | 22,014 | 1,101 | 12,121 |

Die Nullwerte sind direkte Schattenwerte. Sie sagen nichts über eine spätere
um die Mauer gebeugte Welle aus. Die Referenz summiert Drehimpulse korrekt, aber
die kleinen Differenzen sind mit begrenzter Richtungszahl noch nicht ausreichend
konvergiert, um einen verlässlichen Rotationsverlauf zu behaupten.

### Dünne massive Wände

Ein Außendruck wird bei einer Wand zunächst in Biegung, Schub und Zugbeanspruchung
übersetzt. `Druck > Druckfestigkeit` ist dafür das falsche Kriterium. Eine vollständig
eingespannte Wand, eine frei stehende Wand und ein im Rahmen gefasstes Paneel brauchen
verschiedene Randbedingungen. Vorbelastung durch Gewicht muss als eigener Lastfall
einfließen.

Die folgende **separate Parameterstudie** nutzt dieselbe erste Plattenmode, 2 × 2 m,
einfache Randlagerung und nu=0,2. Mauerwerk: E=5 GPa, rho=1800 kg/m³,
Zugschwelle 0,3 MPa. Beton: E=30 GPa, rho=2400 kg/m³, Zugschwelle 3 MPa.
Die Werte sind deklarierte Spielparameter für unbewehrte homogene Platten.

| Platte 2 × 2 m | Dicke m | Zugschwelle MPa | p_crit bei 3 ms kPa | bei 12 ms kPa | bei 30 ms kPa |
| --- | --- | --- | --- | --- | --- |
| Mauerwerk | 0,125 | 0,3 | 8,93 | 3,09 | 2,36 |
| Mauerwerk | 0,250 | 0,3 | 19,14 | 9,88 | 8,65 |
| Beton | 0,125 | 3,0 | 45,64 | 24,38 | 21,51 |
| Beton | 0,250 | 3,0 | 120,40 | 87,85 | 82,58 |

Die Zahlen bezeichnen den linearen **Beginn des Zugbruchkriteriums**, nicht vollständigen
Durchbruch oder Abtrag. Besonders die 0,25-m-Platte ist für eine reine dünne Kirchhoff-
Platte schon relativ dick; Schubverformung und passende Bauteilmodelle sind vor einer
realistischen Produktkalibrierung zu ergänzen. Die feste Abschattungsmauer wird in
den obigen Fixtures nicht durch diese separate Tabelle dynamisch zerbrochen.

## 7. Werkzeuge auf demselben Materialvertrag

Ein geeignetes Werkzeug liefert `E_tool=eta*P*dt` oder mechanisch
`E_tool=eta*integral(F ds)`. Kopplung, Werkzeugform, Kontaktfläche, Richtung und
ausreichender Kontaktdruck entscheiden, ob überhaupt der vorgesehene Mechanismus
aktiviert wird. Eine stumpfe Holzschaufel wird durch langes Warten nicht zur Stahlsäge.

Für die reine Arbeitskontrolle nach bereits hergestelltem geeignetem Kontakt
verwendet `tool_cut` 1.000 W, eine Sekunde und 25 % Kopplung, also 250 J.
Es fallen hier weder die explosiven Hub- noch die 4-m/s-Auswurfanteile an.

| Stoff | Reine Materialarbeit je vollem Voxel J | Volle Zellen bei 250 J |
| --- | --- | --- |
| Sand | 58,594 | 4 |
| Erde | 196,250 | 1 |
| Kalkstein | 1.175,625 | 0 |
| Mauerwerk | 587,812 | 0 |
| Beton | 2.349,375 | 0 |
| Stahl | 100.000,000 | 0 |
| Glas | 3.906,625 | 0 |
| Holz | 792,500 | 0 |

Null volle Zellen heißt zunächst unvollständiger Arbeitsfortschritt oder ein
kleinerer Schnitt, nicht automatisch null Effekt. Wärme wird separat abgeführt;
bleibende Risse und plastische Deformation werden als Zustand gespeichert. Ein
Werkzeug sollte Bindungen an seiner Kontaktfläche brechen und gröbere Stücke
ablösen können. Der skalare Referenzhelfer ist eine Energiebuchhaltungsprobe,
kein vollständig implementierter Schneid-, Bohr-, Wärme- oder Verschleißlöser.

## 8. Tatsächlicher Aufwand und festes Schrittbudget

### Materialkanal

Gezählt werden alle DDA-Zellabfragen, einschließlich leerer und bereits entfernter
Zellen. Der lokale Postpass besucht zusätzlich alle sechs Nachbarn jeder entfernten
Zelle. Zusätzlich zu diesen Zellbesuchen braucht die Wellenfront Gruppenauswertung
und Paketweiterverteilung. Auch diese werden budgetiert:

`work = Zellabfragen + Zellgruppen-Auflösungen + Paketweiterverteilungen + lokale Nachbarabfragen`.

| Material | DDA-Zellbesuche | 6-Nachbar-Besuche | Zellbesuche gesamt | Arbeitseinheiten gesamt | Aufrufe B=8192 |
| --- | --- | --- | --- | --- | --- |
| Sand | 40.429 | 11.346 | 51.775 | 92.678 | 12 |
| Kalkstein | 22.344 | 918 | 23.262 | 44.076 | 6 |
| Beton | 19.258 | 474 | 19.732 | 37.381 | 5 |

Der Runner verwendet das Restbudget des letzten Transportaufrufs für den lokalen
Postpass. Die angegebene Aufrufzahl wurde so tatsächlich ausgeführt. Bei B=8.192
und genau einem Aufruf je 60-Hz-Schritt bedeuten die 12/6/5 Aufrufe insgesamt
etwa 200/100/83 ms Zeitschrittbudget. Das ist eine Latenzfolge der gewählten
Aufteilung, **keine gemessene Rust-Laufzeit**. Ein 10-ms-Commitziel wird dadurch
nicht automatisch erreicht. Mit B=32.768 sinkt die rechnerische Zahl auf 3/2/2
Aufrufe, aber nur Zielhardwaremessungen können zeigen, ob deren Wandzeit passt.

Die Python-Laufzeiten in den JSONs sind Container-Beobachtungen und schließen
keinen Browser-, WASM-, Rapier- oder GPU-Nachweis ein. Im Python-Prototyp sind
Vorbereitung der Richtungen und abschließender Ergebnisexport außerhalb des
Transportbudgets. Im Produkt werden Richtungen vorgerechnet, Speicher begrenzt
und Ergebnisreduktion/Commit als weitere Budgetstufen eingeplant.

### Druckkanal

Die hochauflösende Referenz verwendet 65.536 Winkelpakete. Für eine begrenzte
Spielstufe wurde zusätzlich 8.192 gegen diese Referenz gerechnet:

| Druckfall | Pakete | Geometrieabfragen | Aufrufe B=4096 |
| --- | --- | --- | --- |
| facade_open | 8192 | 73.728 | 18 |
| facade_shielded | 8192 | 81.920 | 20 |
| bodies_open | 8192 | 24.576 | 6 |
| bodies_shielded | 8192 | 32.768 | 8 |

Das sind **analytische Geometrieabfragen, keine Voxelbesuche**. Aus Null Zellbesuchen
folgt hier keinesfalls Null Arbeit. Die Grenze 4.096 pro `advance` gilt für diese
Abfragen; abschließende modale Antworten, Impulsreduktion und Export gehören nicht
zu diesem Queryzähler. Ein Engine-Scheduler muss auch diese Stufen begrenzen.

Bei 8.192 Paketen bleiben alle Glasflags identisch. Die größte Abweichung der
modalen Prüfspannung liegt in diesen einfachen Fixtures bei 0,0416 %. Die beiden
Translationsimpulse weichen um etwa 1,19 % und 4,51 % ab. Kleine Drehimpulse sind
deutlich empfindlicher. Die Werte sind ein Vergleich zweier Diskretisierungen,
kein allgemeiner Konvergenzbeweis für beliebige Szenen.

### Integrationsbudget und Überlast

Für die Produktengine empfehle ich getrennte fortsetzbare Stufen: lokale
Snapshotabfrage, Materialtransport, Drucktransport, lokale Topologie, Stand-/Zusammenhangs-
prüfung, Körperaufbau, Collider/BVH und Veröffentlichung. Eine Mauer kann große
weit entfernte Bauteile tragen. Deren Zusammenbruch lässt sich nicht durch die
oben gezählten lokalen Explosionbesuche begrenzen.

Ein globaler Scheduler verteilt Arbeit fair über Ereignisse. Obergrenzen gelten
für gleichzeitig aktive Ereignisse, betroffene Blöcke, gespeicherte Pakete,
Körper und ausstehende Standprüfungen. Rückstau wird sichtbar gemeldet oder neue
Eingaben bleiben vor Annahme ausstehend; er wird nicht durch Abkürzen der Energie-
oder Massenbilanz versteckt. Unbekannte Weltgrenzen erzeugen einen konservativen
Wartezustand. Kettenreaktionen bleiben versionierte Folgeaufträge.

Die rohe Traversierungsobergrenze einer DDA bis R ist je Strahl kleiner als
`3*R/h + O(1)`; mit N Richtungen wächst die grobe Grenze daher wie `N*R/h`.
Bekannt leere und homogene Blöcke sollen übersprungen werden. Adaptives Teilen
von Winkelpaketen ist sinnvoll, muss aber Raumwinkel und Energie gemeinsam teilen
und aus demselben Arbeitsbudget bezahlt werden. Die vorliegende Referenz nutzt
noch keine solche Produktionsbeschleunigung.

**Konservative Grenze für eine Voxel-Druckintegration:** Die analytischen
Schnittzahlen dürfen nicht einfach als Voxelzahlen in die Engine übernommen werden.
Bei einer beispielhaft gewählten Druckreichweite von 6 m könnte eine naive DDA
mit 8.192 Paketen bis zu `8192*(3*6/0,125+4)=1.212.416` Zellbesuche benötigen.
Das ist eine hergeleitete sichere Grobgrenze, kein gemessener Szenenwert und kein
physikalisch begründeter Wirkungsradius. Bei 4.096 Besuchen pro Aufruf wären das
bis zu 296 Aufrufe allein für diese Traversierung. Eine solche Umsetzung würde
das feste Schrittbudget einhalten, aber eine unbrauchbare Reaktionslatenz liefern.
Darum gehören das Überspringen bekannter leerer Blöcke, eine räumliche Indexstruktur
und begrenzte Winkelverfeinerung zur Produktintegration. Zellgrenze und
Abschlusslatenz sind getrennte Abnahmekriterien. Der Druckpfad durch eine beliebige
Hestia-Voxelwelt ist mit dieser Referenz noch nicht als performant nachgewiesen.

## 9. Verifikation

Die vollständige Testsuite ist mit `python -m unittest discover -s tests -v`
auszuführen. Die mitgelieferten Logs dokumentieren den abschließenden Lauf.
Geprüft werden unter anderem:

- unabhängige SI-Handwerte für Masse, Flächen- und Volumenarbeit;
- geschlossene Massen-/Energiekonten, Nullenergie und ungültige Kernparameter;
- Abschattung, erster Treffer und kein doppeltes Ausgeben desselben Pakets;
- konservative Unknown- und künstliche Reichweitengrenzen;
- identische Endergebnisse bei kleinen und großen Fortsetzungsbudgets;
- Reihenfolgeumkehr und unabhängige Permutation im externen Gegenprüfbericht;
- Impulskreuzterme, reiner Drehimpuls und bereits bewegte Körper;
- analytische Plattenantwort gegen unabhängige RK4-Integration;
- unterschiedliche Pulsdauern, endliches gemeinsames Energiebudget und dünne Wände.

Die Richtungsprobe des Materialkanals ergibt:

| Stoff | Zellen bei N=1024 | N=4096 | N=16384 |
| --- | --- | --- | --- |
| Sand | 1897 | 1891 | 1898 |
| Kalkstein | 159 | 153 | 153 |
| Beton | 78 | 79 | 80 |

Das Budget ändert die fertige Physik in diesen Tests nicht. Die Richtungsauflösung
und Gitterorientierung bleiben eigene Fehlerquellen. Die getestete Variation der
Richtungszahl ist keine Freigabe beliebig kleiner oder weit entfernter Empfänger.

`evidence/independent_excavation_review.md` und
`evidence/independent_pressure_review.md` enthalten zusätzliche unabhängige
Gegenproben. Bilder wurden aus den ausgegebenen Zell-/Paneldaten erzeugt und
visuell geprüft. Sie sind keine Engine-Screenshots und keine generierten
Illustrationen einer nur behaupteten Simulation.

## 10. Konkrete Übernahme in Hestia

1. **Materialautorität herstellen.** Physische Sand-/Boden-/Gesteins-IDs im Kern,
   Katalogversion im Save und Materialdaten im sichtbaren Änderungsvertrag.
2. **Feste Granatenmenge ersetzen.** `BlastJob` mit Energiekonten statt
   `fill_sparse_cut`; Werkzeuge benutzen denselben Damage-Vertrag mit anderem
   Kontakt- und Auswurfprofil.
3. **Revisionsbindung ergänzen.** Ereignis-ID, Welt-Epoch, Block- und Körperrevisionen;
   stale Vorschläge verwerfen oder gegen den aktuellen Snapshot neu planen.
4. **Druck und Platten einführen.** Dünne Flächen als eigene zusammenhängende
   Besitzer mit t, Spannweite, Lagerung und Masse; keinen 125-mm-Ersatzquader.
5. **Atomar übernehmen.** Voxel-/Bindungsänderung, Materialbestand, Körperersatz,
   Masse, Collider/BVH und angewendete Ereignis-ID gemeinsam veröffentlichen.
   Vorher bleiben alter sichtbarer Zustand und alte Kollision konsistent.
6. **Spielrealismus vervollständigen.** Mengenerhaltendes Sandnachrutschen und
   Rückfall, fugen-/faserabhängige Brüche, Stahlplastizität, indirekte Druckwege
   und nichtlineare große Plattenauslenkung als abgegrenzte Erweiterungen.
7. **Auf Zielgeräten messen.** Einzelereignis, Dauerfeuer, zwei überlappende
   Explosionen, Body-Recut, Save während offener Arbeit und unbekannter Chunkrand.
   Rohzeiten für Planung, Physik, Veröffentlichung und sichtbaren Frame getrennt erfassen.

Die Referenz belegt dimensionsrichtige Arbeit, Energiebegrenzung, Materialreaktion,
direkte Abschattung und Fortsetzbarkeit. Die realistische Endkraterform, vollständige
Druckausbreitung und Produktlaufzeit bleiben vor einer Engine-Freigabe zu validieren.

## Quellen

### Projektstand

- [R1: sprengplatz.rs, fixierter 3.1-Commit](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/73d0419fe120c6cf6d085832c26a3505fe1e00e5/engine/hestia-core/src/sprengplatz.rs).
- [R2: physics.rs, gleicher Commit](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/73d0419fe120c6cf6d085832c26a3505fe1e00e5/engine/hestia-core/src/physics.rs).
- [R3: lagoon.rs, gleicher Commit](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/73d0419fe120c6cf6d085832c26a3505fe1e00e5/engine/hestia-core/src/structure/lagoon.rs).
- [Paket 2.3, Schnittstelle](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/23bebf1fe60dbb7bc306f82952a3d87c46640dc4/docs/hestia/engine-v2/phase-2/2.3/SCHNITTSTELLE.md).
- [Paket 3.1, zweiter Bildhalt](https://github.com/BenjaminHornung/Weltraum-Spiel/blob/73d0419fe120c6cf6d085832c26a3505fe1e00e5/docs/hestia/engine-v2/phase-3/3.1/HALT-2.md).

### Material und Mechanik

- [S1: FHWA, Users Manual for LS-DYNA Concrete Material Model 159, Mai 2007, Kapitel 2](https://www.fhwa.dot.gov/publications/research/infrastructure/pavements/05062/chapt2c.cfm).
- [S2: Iowa DOT, Engineering Properties of Soil and Rock, abgerufen 01.12.2026](https://iowadot.gov/design-manual/chapter-200-geotechnical-design/200e-1-engineering-properties-soil-and-rock).
- [S3: Qiao et al., Materials 16, 1056, 25.01.2023](https://www.mdpi.com/1996-1944/16/3/1056).
- [S4: Crisci et al., Applied Sciences 10, 4998, 21.07.2020](https://www.mdpi.com/2076-3417/10/14/4998).
- [S5: Pilkington ATS-129, Properties of Soda-Lime Silica Float Glass, September 2026](https://www.pilkington.com/-/media/pilkingtonredesign/downloads/usa/architectural/technical-bulletins/ats-129---properties-of-soda-lime-silica-float-glass.pdf).
- [S6: SSAB, Patterned steel, Dichte und Fließklassen, abgerufen 01.12.2026](https://www.ssab.com/en-ca/brands-and-products/steel-categories/structural-steels/patterned-steel).
- [S7: USDA, Wood Handbook, Kapitel 5, 2021](https://research.fs.usda.gov/treesearch/62244).
- [S8: Todorović et al., Mode I Fracture Properties of European Spruce, 2023](https://pure.tudelft.nl/ws/portalfiles/portal/152744075/Determination_of_mode_I_fracture_properties_of_European_spruce.pdf).
- [S9: Wiederhorn, Strength of Glass, NBSIR 74-485, Mai 1974](https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nbsir74-485.pdf).
- [S10: Gan et al., Blast-obstacle interaction, 2022](https://eprints.whiterose.ac.uk/id/eprint/183471/).
- [Ergänzung: Guardian, Glasdruckfestigkeit, abgerufen 01.12.2026](https://www.guardianglass.com/eu/en/why-glass/understand-glass/properties-of-glass/physical-properties).
- [Plattenmechanik: Prosser, NASA TM-104187, November 1991](https://ntrs.nasa.gov/api/citations/19920005572/downloads/19920005572.pdf).

### Geometrische Vergleichswerte

- [K1: Mazur et al., Sandkrater, PLOS ONE, 25.03.2022](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0265546).
- [K2: Yamamoto et al., Transient crater growth in granular targets, Icarus, Juli 2006](https://eprints.lib.hokudai.ac.jp/repo/huscap/all/14549/SYamamotoEtal.pdf).
- [K3: Winkler et al., Quartzite and marble targets, 16.04.2018](https://onlinelibrary.wiley.com/doi/full/10.1111/maps.13080).
- [K4: Holsapple und Schmidt, On the scaling of crater dimensions: 1. Explosive processes, 10.12.1980](https://agupubs.onlinelibrary.wiley.com/doi/abs/10.1029/JB085iB12p07247).
- [K5: Li et al., Field test and numerical research on explosion crater in calcareous sand, Scientific Reports 14, 25626, 27.10.2024, Tabelle 5](https://pmc.ncbi.nlm.nih.gov/articles/PMC11514283/).

Der ausführliche Recherchebeleg steht in `evidence/material_references.md`.
Es werden keine fremden Volltexte oder fremden Abbildungen mitgeliefert.
