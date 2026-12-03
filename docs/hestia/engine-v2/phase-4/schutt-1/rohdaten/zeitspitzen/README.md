# RX-Zeitspitzen am identischen Schritt

**Die getrennte Messung von Collider-Vorbereitung und Einhängen in die Physikwelt wird nicht ausgelöst.** In den neun Läufen gab es 3/0/0 Überschreitungen je Wiederholung. In jeder Szene lag genau eine Überschreitung vor, jeweils im ersten Lauf und im identischen Vergleichsschritt. Über die folgenden Wiederholungen blieb jeder dieser Schritte unter 8 ms.

## Versiegelte Quelle

Basis `c7a08a1c7ef44656f607e7792a62855f8289b341`. Sichtbare RX-Endmessung mit Profil `nacharbeit`, SIMD und sechs Threads. Die neun Schrittfolgen sind `F2`, `hall-spheres` und `sphere-burst`, je `simd-6t-{1,2,3}.steps.json.gz`. Die gleichnamigen `.json`-Laufberichte dokumentieren G2, das Eigenzeitmaximum und `expectedWasmSha256` (`2cbad26544dce52a215e42c8ca19c2a02bdd48d10d2f94ed96f441c3c8c68ef6`). [Rohdaten und Matrix](../../../harte-grenzen/rohdaten/nacharbeit/endmessung-rx/matrix.md) · [Ursprünglicher Messbericht](../../../harte-grenzen/rohdaten/nacharbeit/rx-messung.md#endmessung--simd6-pflicht--und-kontrollläufe)

## Überschreitungen pro Lauf

| Szene | Schritte je Lauf | Anzahl >8 ms pro Lauf 1/2/3 | Betroffene Schritte 1/2/3 | G2 pro Lauf 1/2/3 | Eigenzeitmaximum pro Lauf 1/2/3 (ms) |
|---|---:|---|---|---|---|
| F2 | 900 | 1 / 0 / 0 | 270 / – / – | FAIL / PASS / PASS | 8,275 / 5,525 / 4,430 |
| hall-spheres | 1.800 | 1 / 0 / 0 | 1 / – / – | FAIL / PASS / PASS | 8,110 / 6,400 / 6,235 |
| sphere-burst | 600 | 1 / 0 / 0 | 4 / – / – | FAIL / PASS / PASS | 8,840 / 5,690 / 5,685 |

## Vergleich am selben Schritt

Eigenzeit ist `totalMs − physicsMs`. `physicsMs` misst Rapier, `physicsStepMs` die ganze Physikphase. `Collider` und `Edit` kommen aus `workByKind.colliderBuild.ms` und `workByKind.edit.ms`. `Apply` ist der separate Berichtswert `applyMs`. Der rechnerische übrige Anteil ist `Eigenzeit − Collider − Edit`. Die Spalten `Apply` und `Physikphase` dienen zum Vergleich und gehen nicht zusätzlich in diese Rechnung ein. Alle Zeitwerte in ms, auf drei Stellen gerundet. Die Grenzprüfung verwendet die ungerundeten Daten.

| Szene / Schritt | Lauf | Gesamt | Rapier | Physikphase | Eigenzeit | Collider | Collider-Einheiten | Edit | Apply | Übriger Anteil | Größte Arbeitsart |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| F2 / 270 | 1 | 8,410 | 0,135 | 0,140 | **8,275** | 0,635 | 362 | 0,605 | 0,130 | 7,035 | Standprüfung 6,930 |
| F2 / 270 | 2 | 2,525 | 0,085 | 0,090 | 2,440 | 0,415 | 362 | 0,415 | 0,085 | 1,610 | Standprüfung 1,525 |
| F2 / 270 | 3 | 2,900 | 0,035 | 0,050 | 2,865 | 0,560 | 362 | 0,465 | 0,090 | 1,840 | Standprüfung 1,765 |
| hall-spheres / 1 | 1 | 8,225 | 0,115 | 1,715 | **8,110** | 1,620 | 1.267 | 2,610 | 0,405 | 3,880 | Edit 2,610 |
| hall-spheres / 1 | 2 | 6,495 | 0,095 | 1,475 | 6,400 | 1,070 | 1.267 | 1,960 | 0,305 | 3,370 | Edit 1,960 |
| hall-spheres / 1 | 3 | 6,310 | 0,075 | 1,540 | 6,235 | 1,070 | 1.267 | 1,865 | 0,265 | 3,300 | Edit 1,865 |
| sphere-burst / 4 | 1 | 8,865 | 0,025 | 0,025 | **8,840** | 5,295 | 905 | 3,160 | 0,280 | 0,385 | Collider 5,295 |
| sphere-burst / 4 | 2 | 4,045 | 0,015 | 0,015 | 4,030 | 1,035 | 905 | 2,670 | 0,300 | 0,325 | Edit 2,670 |
| sphere-burst / 4 | 3 | 4,545 | 0,015 | 0,015 | 4,530 | 1,205 | 905 | 2,780 | 0,320 | 0,545 | Edit 2,780 |

Die erhöhte Collider-Zeit in `sphere-burst` Schritt 4 trat einmal auf. Bei jeweils 905 gebuchten Einheiten sank sie von 5,295 auf 1,035 und 1,205 ms. In F2 dominierte die Standprüfung, in `hall-spheres` waren die Eingriffe die größte Arbeitsart. Die versiegelten Daten zeigen die Streuung. Die Ursache des einmalig erhöhten Collider-Werts und seine Aufteilung in Vorbereitung und Einhängen bleiben offen.

## Reproduktion

Den folgenden PowerShell-Block im Repository-Stamm ausführen. Er liest alle 9.900 Schritte, prüft die Überschreitungen und gleicht jedes Maximum und G2 mit dem jeweiligen Laufbericht ab.

```powershell
@'
const assert = require('node:assert/strict');
const fs = require('node:fs');
const {gunzipSync} = require('node:zlib');
const source = 'docs/hestia/engine-v2/phase-4/harte-grenzen/rohdaten/nacharbeit/endmessung-rx';
const residual = report => report.totalMs - report.physicsMs;
const fmt = value => value.toFixed(3);
console.log('Fall,Wdh,Schritt,Schritte,Anzahl>8,MaxEigen_ms,G2,gesamt_ms,Rapier_ms,Physikphase_ms,Eigen_ms,Collider_ms,Collider_Einheiten,Edit_ms,Apply_ms,RestOhneColliderEdit_ms,groesste_Arbeitsart');
for (const [fixture, step, expectedLength] of [['F2', 270, 900], ['hall-spheres', 1, 1800], ['sphere-burst', 4, 600]]) {
  for (const repeat of [1, 2, 3]) {
    const stem = `${source}/${fixture}/simd-6t-${repeat}`;
    const {steps} = JSON.parse(gunzipSync(fs.readFileSync(stem + '.steps.json.gz')));
    const summary = JSON.parse(fs.readFileSync(stem + '.json'));
    const reports = steps.map(({report}) => report);
    assert.equal(reports.length, expectedLength);
    assert.equal(new Set(reports.map(row => row.step)).size, expectedLength);
    assert.equal(summary.fixture, fixture);
    assert.equal(summary.repeat, repeat);
    assert.equal(summary.lane, 'simd-6t');
    assert.equal(summary.core.threads, 6);
    assert.equal(summary.expectedWasmSha256, '2cbad26544dce52a215e42c8ca19c2a02bdd48d10d2f94ed96f441c3c8c68ef6');
    const long = reports.filter(row => residual(row) > 8);
    assert.deepEqual(long.map(row => row.step), repeat === 1 ? [step] : []);
    const max = Math.max(...reports.map(residual));
    assert.equal(max, summary.maxResidualMs);
    assert.equal(long.length === 0, summary.gateMeasures.g2);
    const report = reports.find(row => row.step === step);
    const {colliderBuild, edit} = report.workByKind;
    const [maxKind, maxKindData] = Object.entries(report.workByKind).sort((a,b) => b[1].ms - a[1].ms)[0];
    console.log([fixture, repeat, step, reports.length, long.length, fmt(max), long.length === 0 ? 'PASS' : 'FAIL',
      ...[report.totalMs, report.physicsMs, report.physicsStepMs, residual(report), colliderBuild.ms].map(fmt),
      colliderBuild.units, ...[edit.ms, report.applyMs, residual(report) - colliderBuild.ms - edit.ms].map(fmt),
      `${maxKind} ${fmt(maxKindData.ms)}`].join(','));
  }
}
'@ | node
```
