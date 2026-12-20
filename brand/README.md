# SysMVP brand assets

SysMVP is a name, not an acronym: the MVP is the most valuable player of a SysML v2 project. The
subtitle is **SysML v2 modeling for VS Code**.

The mark is the systems engineering Vee as a straight V whose outer base is flat while the inner
edges meet in a point. Vertical lines from the
base corners split it into three regions: the left arm (definition and decomposition going down)
and the base (realisation) are light, the right arm (integration going up) is red. A rail runs
through the centre of the V and turns into an arrowhead on the right arm. The dashed arrow across
the top, in `#9DB4EE` with thick round-capped dashes, is the verification link: it points from the
integrated side back to the level it verifies. One arrow, opaque, so it still reads at 32 px.

The palette comes from the author's portfolio palette, and the view renderer's tokens
(`vscode/view-renderer/src/tokens.json`) use the same family. Type is IBM Plex Sans (OFL), outlined
in the SVGs. "SysML v2" appears only as descriptive text in the subtitle; the mark uses no SysML or
Elan8 logo.

| File | Use |
| --- | --- |
| `icon.svg` | Master of the colour icon (128 × 128 viewBox) |
| `../vscode/logo/logo.png` | Extension icon (256 × 256 PNG) |
| `../vscode/design/logo.svg` | Activity bar and secondary sidebar icon, one colour |
| `../vscode/media/icons/file-{sysml,kerml}-{light,dark}.svg` | File icons: the mark's V at 16 px, its right arm red for `.sysml` and flow navy for `.kerml` |
| `logo-light.svg`, `logo-dark.svg` (+ `@2x.png`) | Wordmark for the README on light and dark backgrounds |
| `social-preview.png` | GitHub social preview, 1280 × 640 |
| `favicon.svg`, `favicon.ico` | Favicon for a future docs page (ico holds 16, 32, 48) |

## Colours

| Role | Light | Dark |
| --- | --- | --- |
| Ink / paper (text) | `#040316` | `#EBEBEB` |
| Canvas | `#EEEEF1` | `#0D0C1A` |
| Brand red (mark and "MVP" only) | `#8B0E0E` | `#E0605A` |
| Red arm of the `.sysml` file icon (brighter at 16 px) | `#B3261E` | `#E0605A` |
| V of the file icons | `#2B2A3F` | `#D9D8E3` |
| Navy, structure (usage accent) | `#112655` | `#6C87CF` |
| Navy, flows | `#3B5BAB` | `#9DB4EE` |

Red is the brand's own colour: the mark, the wordmark and the `.sysml` file icon. Red never carries meaning inside a view, so it cannot be mistaken for an error or a warning.

Marketplace banner: `"galleryBanner": { "color": "#0D0C1A", "theme": "dark" }`.

## README header

The repository README opens with `readme-banner-light.png` (1280×400 at 2×, 256 colours). The
README uses the light theme throughout, so the page reads the same whatever the reader's system
theme; `readme-banner-dark.png` stays for dark backgrounds elsewhere. The banner shows the mark, the wordmark, the subtitle, two lines on validation and views, and two cards (856 spec rules mapped,
367 of them with valid and invalid test models; views declared in the model). It leaves out the
number of rules enforced, which grows with every batch; redraw the banner if the mapping changes.

```html
<img src="brand/readme-banner-light.png" alt="SysMVP: SysML v2 modeling for VS Code" width="100%">
```

For a smaller header, use the wordmark `logo-light.svg`.

README images live in `vscode/media/marketplace/`, light theme only, rendered at 2× and shown at
no more than their drawn width (the `width` attribute), so the text in a view stays at its real
size. Wide views go in top to bottom: a 2,900 px wide drawing squeezed into GitHub's ~880 px
column shrinks its 11 px labels to about 3 px.

## Social preview

GitHub reads it only from the repository settings: Settings → General → Social preview → Edit →
Upload an image → `brand/social-preview.png`.
