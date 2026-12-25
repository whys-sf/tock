# Bundled sprite pets

These ten animated pets are bundled with Tock from the public pet library at
[chatgptpet.com](https://www.chatgptpet.com/#/library). Each entry was published there as
`creator_original` ("用户发布即确认拥有原创或合法授权，并同意以开源方式在 ChatGPT Pet 展示、下载与分发").
Their WebP sheets were re-encoded at quality 82 to keep the app size small.

| File | Display name | Source pet id |
| --- | --- | --- |
| `clay-fox.webp` | 黏土狐 / Clay Fox | `hatched-11-2-a58502` |
| `puppy.webp` | 小狗 / Puppy | `hatched-11-pet-1e401e` |
| `siamese.webp` | 厘普 / Lipi | `hatched-260-pet-778e26` |
| `panda.webp` | 一一的熊猫 / Yiyi's Panda | `hatched-11-pet-9f3851` |
| `snow-bird.webp` | 小鸟 / Snow Bird | `hatched-11-pet-f4a530` |
| `fluff.webp` | 绒绒 / Fluff | `hatched-11-pet-5539e9` |
| `web-sprite.webp` | 织网跃影 / Web Sprite | `hatched-11-pet-acbd42` |
| `cow.webp` | 草地牛 / Meadow Cow | `creator-197-8b85bcc5` |
| `light-core.webp` | 光核小守护 / Light Core | `hatched-11-pet-14d332` |
| `atom-lizard.webp` | 小原子 / Atom Lizard | `hatched-11-pet-9d9b0c` |

Sheets use the Codex pet layout: 8 columns × 11 rows of 192×208 cells (`spritesheet.webp`).

Users can add their own pets from a ZIP containing `pet.json` (optional) and
`spritesheet.webp` or `spritesheet.png` (8×9 or 8×11 cells). Uploaded pets are saved under
`~/Library/Application Support/Tock/pets/`.
