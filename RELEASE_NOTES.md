# Release Notes — UniversalConverter

---

## v1.19.0 — 2026-12-06

- Mises à jour post-quantiques : le manifeste `latest.json` porte une signature ML-DSA-65 en plus de la signature minisign ; l'appli refuse une mise à jour sans les deux. Les anciennes versions continuent de se mettre à jour.

## v1.18.0 — 2026-11-04

- Sécurité des dépendances : calamine 0.38 (RUSTSEC-2026-0436), tauri-plugin-updater 2.14.1, epub 2.1.6 et rust_xlsxwriter 0.102 retirent les versions vulnérables de `zip` (21 → 8 alertes ; restent `zip` 0.6.6/8.6.0 via epub-builder et docx-rs, sans correctif amont, extraction jamais utilisée).
- Conversions Excel : les cellules de date sortent au format `AAAA-MM-JJ` (avec l'heure si elle n'est pas minuit) au lieu d'être vides.

---

## v1.17.1 — 2026-10-28

- Mise à jour de sécurité des dépendances de build (vite 7.3.7, source-map-js 1.2.2).

---

## v1.16.0 — 2026-10-15

### Mise a jour automatique
- Verification au demarrage (desactivable) et bouton « Rechercher une mise a jour » dans « Mises a jour »
- Manifeste et installeur signes (minisign), installation silencieuse puis redemarrage
- Le reglage « Verifier les mises a jour automatiquement » est actif par defaut
- La version portable ne se met pas a jour seule : reinstaller via l'installeur

---

## v1.15.0 — 2026-10-01

### Securite
- Control Flow Guard active sur l executable Windows
- Garde des chemins systeme reparee : comparaison sur chemins canonises, refus en cas de doute, appliquee aussi au dossier de sortie personnalise (1.14.0, jamais publiee)
- Permission d ecriture du plugin fs retiree (inutilisee par l interface)

---

## v1.13.0 — 2026-09-17

### Nouveautés — resistance a l effacement
- Modes de fusion : le filigrane altere les pixels d origine au lieu de les recouvrir (image, PDF, SVG, HTML)
- Bruit dans la marque : ses bords et son remplissage cessent d etre previsibles
- Mosaique irreguliere : taille, angle et decalage differents a chaque repetition
- Placement automatique sur la zone la plus detaillee de l image
- Signature invisible inscrite dans les frequences de l image, repetee sur toute sa surface : elle survit au reencodage JPEG, a un repeint partiel et a l effacement de la marque visible. Perdue en cas de recadrage ou de redimensionnement.
- Lecture d une signature depuis n importe quelle image

---

## v1.12.1 — 2026-09-17

### Corrections
- Tatouage sonore : un premier passage réglé au-delà de la durée de la piste faisait échouer le fichier ; la marque est maintenant posée au début de la piste

---

## v1.12.0 — 2026-09-17

### Nouveautés
- **Studio filigrane** — filigrane personnalisable sur tous les formats pris en charge, en conservant le format d'origine
- **Aperçu temps réel et placement à la souris** — déplacement, taille, rotation, aimant, ancrages, flèches du clavier
- **Personnalisation complète** — texte ou logo, polices installées ou importées, couleur unie, dégradé linéaire ou radial, contour, ombre, opacité, mosaïque, miroir
- **Préréglages et historique** — préréglages intégrés/personnels, annuler/rétablir
- **Documents** — DOCX, PPTX, XLSX, ODT, ODS, ODP, EPUB, HTML, SVG reçoivent le filigrane dans leur propre format
- **Texte, sous-titres, audio, archives** — texte inscrit, sous-titre permanent, tatouage sonore, contenu d'archive traité fichier par fichier

### Corrections
- Le résultat de conversion exposait `output_size` au lieu de `outputSize` : la taille des fichiers convertis était absente de l'historique

---

## v1.7.0 — 2026-05-19

### Nouveautés
- **README complet** — Documentation complète : formats, architecture, flux de conversion, sécurité
- **RELEASE_NOTES** — Historique des versions

### Synchronisation
- Version alignée à 1.7.0 dans tous les fichiers (package.json, Cargo.toml, tauri.conf.json, build.bat)

---

## v1.6.0 — 2026-04-01

### Sécurité
- Protection **path traversal** : séquences `..` bloquées dans tous les chemins de sortie (`validate_output_path`)
- Limite taille fichier : **500 MB** (rejet en amont avant traitement)
- Fichiers temporaires supprimés via **RAII** (`TempFile` guard Rust)
- CSP stricte configurée dans `tauri.conf.json`

### Corrections
- Correction de la **mémoire de format par défaut** : le dernier format utilisé par extension est maintenant persisté côté localStorage
- Fix zip : **déduplication des noms** d'entrée (`file.txt` → `file_2.txt`) pour éviter les collisions dans l'archive
- Fix : `convert_file` retourne une erreur claire si le fichier de sortie n'a pas été créé

### Qualité
- Refactoring moteur : séparation en 4 modules (`conversion_engine`, `pdf_engine`, `office_engine`, `text_engine`)
- Suppression des `unwrap()` non contrôlés dans les moteurs de conversion

---

## v1.5.0 — 2026-03-15

### Nouveautés
- Conversion **AVIF** (encodage/décodage via crate `image`)
- Support **HDR** et **PNM**
- Export **XLSX** depuis CSV (`rust_xlsxwriter`)
- Conversion **JSON → CSV** (tableau d'objets → CSV avec en-têtes)

---

## v1.4.0 — 2026-01-20

### Nouveautés
- **Fusion PDF** — mode pages réelles (`merge_pdfs_pages`) et mode condensé (`merge_pdfs_single_page`)
- **Découpe PDF** — sélection de pages par plage (`1,3,5-8`)
- **Images → PDF** — assembly de plusieurs images en un PDF
- **ZIP** — regroupement de fichiers en archive (avec déduplication des noms)
- Support **PPTX/PPT → TXT/PDF**
- Support **XLSX/XLS/ODS → PDF** (via intermédiaire TXT)
- Support **CSV → PDF** (via intermédiaire TXT)

### Corrections
- Fix parsing plages PDF : erreur explicite si début > fin, si page hors bornes
- Fix `excel_to_csv` : séparateur décimal cohérent pour les nombres flottants

---

## v1.0.0 — 2025-12-01

### Version initiale
- Conversion images raster : PNG, JPG, WebP, BMP, GIF, TIFF, TGA, ICO
- Conversion SVG → raster (PNG, JPG, WebP, BMP)
- Conversion PDF → TXT
- Conversion TXT/HTML/Markdown → PDF
- Conversion DOCX → TXT/HTML/PDF
- Conversion XLSX/XLS/ODS → CSV/JSON/TXT
- Conversion CSV → JSON/XLSX/TXT
- Drag & drop + multi-fichiers
- Historique des conversions
- Aperçu miniature automatique
