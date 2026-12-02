# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: harte-grenzen.spec.ts >> sphere-burst simd-0t
- Location: tests\engine-v2\harte-grenzen.spec.ts:80:3

# Error details

```
Error: page.evaluate: Error: unreachable
    at check (eval at evaluate (:303:30), <anonymous>:12:31)
```

# Page snapshot

```yaml
- main [ref=e2]:
  - generic "Halle" [active] [ref=e3]
  - generic [ref=e4]:
    - heading "Halle" [level=1] [ref=e5]
    - button "Explosion auslösen" [ref=e6] [cursor=pointer]
    - paragraph [ref=e7]: WASD bewegen · Leertaste / Umschalt Höhe · Rechts ziehen dreht · X löst die Explosion aus
    - status [ref=e8]: unreachable
```