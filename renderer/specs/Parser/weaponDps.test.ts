import { parseClipboard } from "@/parser";
import { initUiModFilters } from "@/web/price-check/filters/create-stat-filters";
import { beforeEach, describe, expect, it } from "vitest";
import { setupTests } from "@specs/vitest.setup";
import { init } from "@/assets/data";

const UNIQUE_MACE = `Item Class: Two Hand Maces
Rarity: Unique
The Hammer of Faith
Giant Maul
--------
Physical Damage: 160-217 (augmented)
Critical Hit Chance: 5.00%
Attacks per Second: 0.97 (augmented)
--------
Item Level: 80
--------
{ Unique Modifier — Damage, Physical, Attack }
268(250-350)% increased Physical Damage
{ Unique Modifier — Attack, Speed }
8(10-8)% reduced Attack Speed
{ Unique Modifier — Mana }
42(40-50)% increased Mana Regeneration Rate
--------
Corrupted`;

const RARE_BOW = `Item Class: Bows
Rarity: Rare
Storm Thirst
Warmonger Bow
--------
Physical Damage: 112-168 (augmented)
Critical Hit Chance: 5.00%
Attacks per Second: 1.20
--------
Item Level: 80
--------
{ Prefix Modifier "Merciless" (Tier: 1) — Damage, Physical, Attack }
170(170-179)% increased Physical Damage
{ Suffix Modifier "of the Lynx" (Tier: 5) — Attribute }
+20(17-20) to Dexterity`;

describe("Total DPS shows on every weapon", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  it.each([
    ["unique", UNIQUE_MACE],
    ["rare", RARE_BOW],
  ])("%s physical weapon", (_, text) => {
    const item = parseClipboard(text)._unsafeUnwrap();
    const filters = initUiModFilters(item, {
      searchStatRange: 10,
      defaultAllSelected: false,
    });
    const total = filters.find((f) => f.tradeId[0] === "item.total_dps");
    expect(total).toBeDefined();
    expect(total!.hidden).toBeUndefined();
    expect(total!.roll!.value).toBeGreaterThan(0);
  });

  it("unique weapon properties are shown but not searched by default", () => {
    const item = parseClipboard(UNIQUE_MACE)._unsafeUnwrap();
    const props = initUiModFilters(item, {
      searchStatRange: 10,
      defaultAllSelected: false,
    }).filter((f) => f.tradeId[0].startsWith("item."));
    expect(props.length).toBeGreaterThan(1);
    expect(props.every((f) => f.disabled && !f.hidden)).toBe(true);
  });
});
