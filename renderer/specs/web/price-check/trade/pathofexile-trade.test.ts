import { beforeEach, describe, expect, it } from "vitest";
import fs from "fs";
import path from "path";
import { init } from "@/assets/data";
import { parseClipboard } from "@/parser";
import { createPresets } from "@/web/price-check/filters/create-presets";
import {
  __testExports,
  createTradeRequest,
  DisplayItemLine,
  queryComplexity,
} from "@/web/price-check/trade/pathofexile-trade";
import { setupTests } from "@specs/vitest.setup";

function getFetchResult(idPrefix: string) {
  const filePath = path.resolve(__dirname, "../../../docs/fetchResponses.json");
  const data = JSON.parse(fs.readFileSync(filePath, "utf8"));
  return data.result.find((result: { id: string }) =>
    result.id.startsWith(idPrefix),
  );
}
function getTiers(lines: DisplayItemLine[] | undefined) {
  return lines?.map((line) => line.tier);
}

describe("pathofexile-trade tooltip parsing", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  it("preserves affix tiers for listing tooltip modifiers", () => {
    const displayItem = __testExports.parseFetchResult(
      getFetchResult("65c7c4e8"),
    );
    const tiers = getTiers(displayItem!.explicitMods);

    expect(tiers).toEqual(["P2", "S3"]);
  });

  it("reuses the same affix tier for hybrid modifier lines", () => {
    const displayItem = __testExports.parseFetchResult(
      getFetchResult("ece06af2"),
    );
    const tiers = getTiers(displayItem!.explicitMods);

    expect(tiers).toEqual(["P7", "P7", "P5", "S5", "S6"]);
  });

  it("can do many tiers to one mod", () => {
    const displayItem = __testExports.parseFetchResult(
      getFetchResult("2fa2f1ee"),
    );
    const tiers = getTiers(displayItem!.explicitMods);

    expect(tiers).toEqual(["P2 + P5", "P6", "P5", "S4", "S4", "S4"]);
  });

  it("can do many mods from one tier", () => {
    const displayItem = __testExports.parseFetchResult(
      getFetchResult("91c9f13"),
    );
    const tiers = getTiers(displayItem!.explicitMods);

    expect(tiers).toEqual(["P19", "S1", "S1", "S1"]);
  });
});

describe("searches over the complexity limit of the trade site", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  function createRequest(text: string, enable: (ref: string) => boolean) {
    const item = parseClipboard(text)._unsafeUnwrap();
    const { filters, stats } = createPresets(item, {
      league: "New League",
      currency: undefined,
      listingType: undefined,
      collapseListings: "api",
      activateStockFilter: false,
      searchStatRange: 10,
      useEn: true,
      defaultAllSelected: false,
    }).presets[0];
    for (const stat of stats) {
      stat.disabled = Boolean(stat.hidden) || !enable(stat.statRef);
    }
    return createTradeRequest(filters, stats, item).query;
  }
  const activeStats = (query: ReturnType<typeof createRequest>) =>
    query.stats
      .filter((group) => !group.disabled)
      .map((group) =>
        group.filters.filter((stat) => !stat.disabled).map((stat) => stat.id),
      );

  const GLOVES = `Item Class: Gloves
Rarity: Rare
Doom Fingers
Vaal Gloves
--------
Energy Shield: 90 (augmented)
--------
Item Level: 81
--------
{ Prefix Modifier "Virile" (Tier: 3) — Life }
+92(85-99) to maximum Life
{ Prefix Modifier "Annealed" (Tier: 4) — Damage, Physical, Attack }
Adds 7(5-8) to 12(10-15) Physical Damage to Attacks
{ Prefix Modifier "Blue" (Tier: 4) — Mana }
+75(65-79) to maximum Mana
{ Suffix Modifier "of the Drake" (Tier: 3) — Elemental, Fire, Resistance }
+33(31-35)% to Fire Resistance
{ Suffix Modifier "of Mastery" (Tier: 2) — Attack, Speed }
12(11-13)% increased Attack Speed
`;

  it("keeps every selected stat and fits the limit", () => {
    const query = createRequest(GLOVES, () => true);

    // attack speed of the gloves, without the one only weapons have
    expect(activeStats(query)).toEqual([
      [
        "pseudo.pseudo_total_elemental_resistance",
        "pseudo.pseudo_total_life",
        "pseudo.pseudo_total_mana",
        "explicit.stat_3032590688",
        "explicit.stat_681332047",
      ],
    ]);
    expect(query.filters.equipment_filters!.filters.es).toBeDefined();
    expect(query.filters.misc_filters!.filters.corrupted).toBeDefined();
    // the trade site answered this same search with `complexity: 95`
    expect(queryComplexity(query)).toBe(95);
  });

  it("changes nothing in searches that already fit", () => {
    const query = createRequest(GLOVES, (ref) => ref.includes("Attack Speed"));

    expect(activeStats(query)).toEqual([
      [],
      ["explicit.stat_210067635", "explicit.stat_681332047"],
    ]);
    expect(query.filters.trade_filters!.filters.collapse).toBeDefined();
    expect(query.filters.misc_filters!.filters.mirrored).toBeDefined();
  });
});
