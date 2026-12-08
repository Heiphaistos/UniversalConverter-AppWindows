# Passation — audit de sécurité du 2026-12-08

Branche : `security/audit-2026-12-08`. Créée par une session Claude à la demande de Momo.
Rapport complet et vue d'ensemble : projet Claude « GITHUB HEIPHAISTOS », docs `claude/audit-securite-github-2026-12-08.md` et `claude/passation-corrections-securite.md`.

**Rien n'a été compilé ni testé.** Les commits ne touchent que des lockfiles, des fichiers de config et de la doc. Avant de fusionner : build + tests.

## Fait sur cette branche

- base: master @ f817372
- npm audit fix [package-lock.json] rc=0: found 0 vulnerabilities
- commit: fix(deps): npm audit fix (lockfile uniquement)
- cargo update [src-tauri/Cargo.lock] tentés=20 échecs=0 []
- commit: fix(deps): cargo update ciblé sur les crates vulnérables
- commit: chore: active Dependabot (mises à jour hebdomadaires groupées)
- commit: docs: ajoute SECURITY.md

## Vulnérabilités de dépendances (OSV)

- Avant : 4 critiques, 7 hautes, 4 moyennes, 27 basses
- Après : 4 critiques, 7 hautes, 3 moyennes, 22 basses
- Critiques/hautes restantes : calamine@0.38.0, zip@0.6.6, zip@8.6.0

## Reste à faire ici

- Restent `zip 0.6.6` (via `epub-builder 0.7.4`), `zip 8.6.0` (via `docx-rs 0.4.22`) : corrigés en zip 9.0.x, il faut une version plus récente de ces deux crates ou les remplacer. `calamine 0.38` est une dépendance directe : passer à `0.39` dans `src-tauri/Cargo.toml` puis compiler (changement cassant possible).
- Compiler et lancer les tests, puis ouvrir la PR vers la branche par défaut.
- Supprimer ce fichier avant la fusion.
