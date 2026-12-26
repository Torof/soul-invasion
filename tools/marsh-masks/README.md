# marsh-masks — the marsh's tiles read as moss and open water

`marsh_masks.py` reads the six marsh tiles the client lays on waterlogged
ground (`content/art/ground/ground_marsh_01…06_summer.webp`) and writes
`content/marsh.ron`, what the world knows of them (D71, amended 26
December 2026; `server/sim/src/marsh.rs`): for each tile 64 × 64 cells of
25 cm, 0 for open water, otherwise the cell's depth in its island of
moss, in cells from the island's edge.

Run by hand **whenever a marsh tile changes**, and commit the file with
the image; the game never runs it. A tile added, removed or moved in the
list changes which tile lies where: the list here (`TILES`), the client's
(`client/world/ground.json`, `marsh`) and the pinned squares
(`content/references/marsh-squares.txt`) change together.

Requires Python 3 with **Pillow** and **NumPy**.

```sh
python3 tools/marsh-masks/marsh_masks.py                 # writes content/marsh.ron
python3 tools/marsh-masks/marsh_masks.py --sheet m.png   # and draws the six masks
```
