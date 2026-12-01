// Reihenfolge der Messfälle mit Hintergrundlast und Schrittzeit-Kennzahlen.
import { readFileSync } from 'node:fs';

const data = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const filter = process.argv[3] ?? '';
console.log('invalid:', String(data.invalid).slice(0, 400));
console.log('Hostfelder:', JSON.stringify(data.cases[0].host[0]).slice(0, 500));
console.log('\nPosition | Fall | Wdh. | >16,7 | >25 | längster ms | Zeitlupe min | Sekunden unter 0,5 | Host (Feldwerte erster/letzter Eintrag)');
for (const entry of data.cases) {
  if (!entry.label.includes(filter)) continue;
  const r = entry.result ?? {};
  const host = entry.host ?? [];
  const numeric = (record) => Object.entries(record ?? {})
    .filter(([, value]) => typeof value === 'number')
    .map(([key, value]) => `${key}=${Number(value.toFixed(1))}`).join(' ');
  console.log([
    entry.position, entry.label, entry.repeat, r.above16_7, r.above25,
    r.longestMs?.toFixed(1), r.timeScaleMin?.toFixed(2), r.belowTimeScaleFloorSeconds,
    `${numeric(host[0])} → ${numeric(host[host.length - 1])}`,
  ].join(' | '));
}
