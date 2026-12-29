/**
 * Integration tests for the parser
 */

import { parseClipboard } from "@/parser";
import { CharmQuality, NormalItem, RareItem, SpectreIncSpirit } from "./items";
import { beforeEach, describe, expect, it } from "vitest";
import { setupTests } from "@specs/vitest.setup";
import { init } from "@/assets/data";
import { initUiModFilters } from "@/web/price-check/filters/create-stat-filters";

describe("Modifiers with a signed roll in the middle of the text", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  it("parses them on an Expedition Tablet", () => {
    const item = parseClipboard(`Item Class: Tablet
Rarity: Rare
Planar Challenge
Expedition Tablet
--------
Item Level: 80
--------
{ Implicit Modifier }
Adds a Kalguuran Expedition to a Map
10 uses remaining
--------
{ Suffix Modifier "of Remnants" (Tier: 1) }
Expeditions have +30(30-40)% Surpassing chance to contain an additional Verisium Remnant
{ Suffix Modifier "of Twins" (Tier: 1) }
Expeditions have +35(30-40)% Surpassing chance to Duplicate Runic Monsters in Map
--------
Can be used in a personal Map Device to add modifiers to a Map.
`)._unsafeUnwrap();

    expect(item.unknownModifiers).toEqual([]);
    const rolls = item.statsByType
      .filter((s) => s.stat.ref.startsWith("Expeditions have"))
      .map((s) => s.sources[0].contributes!.value);
    expect(rolls).toEqual([30, 35]);
  });
});

describe("Uniques whose base changed in a patch", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  it.each(["Linen Belt", "Rawhide Belt", "Heavy Belt"])(
    "parses Midnight Braid on %s",
    (base) => {
      const item = parseClipboard(`Item Class: Belts
Rarity: Unique
Midnight Braid
${base}
--------
Item Level: 52
--------
{ Implicit Modifier — Mana }
38(30-40)% increased Mana Recovery from Flasks
{ Implicit Modifier — Charm }
Has 2(1-2) Charm Slots
--------
{ Unique Modifier — Mana }
+38(30-50) to maximum Mana
{ Unique Modifier — Elemental, Fire, Cold, Lightning, Resistance }
+14(10-15)% to all Elemental Resistances
{ Unique Modifier — Life, Mana }
50% of Damage taken Recouped as Mana
{ Unique Modifier }
Gain Arcane Surge when you use a Mana Flask — Unscalable Value
--------
"Gaius did not reckon on our appetite for rebellion."
`)._unsafeUnwrap();

      expect(item.info.refName).toBe("Midnight Braid");
      expect(item.info.unique!.base).toBe(base);
      expect(item.statsByType.length).toBeGreaterThanOrEqual(5);
      expect(item.unknownModifiers).toEqual([]);
    },
  );
});

describe("Granted skills", () => {
  const trap = (skill: string) =>
    parseClipboard(`Item Class: Traps
Rarity: Normal
Clay Trap
--------
Item Level: 60
--------
Grants Skill: ${skill}
`)._unsafeUnwrap();

  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  it("skips builtin skills without a level", () => {
    const item = trap("Shrapnel Trap");
    expect(item.unknownModifiers).toEqual([]);
    expect(item.statsByType).toEqual([]);
  });

  it("keeps skills trade can filter by", () => {
    const item = trap("Level 11 Discipline");
    expect(item.statsByType[0].stat.ref).toBe(
      "Grants Skill: Level # Discipline",
    );
  });

  it("still reports unknown skills with a level", () => {
    expect(trap("Level 11 Not A Real Skill").unknownModifiers.length).toBe(1);
  });
});

describe("Parse Item Properties", () => {
  // Tests almost everything on items, except for modifiers themselves
  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  it("parses bow dps", () => {
    const item = parseClipboard(RareItem.rawText);

    expect(item.isOk()).toBe(true);

    const parsedItem = item._unsafeUnwrap();

    expect(parsedItem.weaponPHYSICAL).toBe(RareItem.weaponPHYSICAL);
    expect(parsedItem.weaponELEMENTAL).toBe(RareItem.weaponELEMENTAL);
    expect(parsedItem.weaponAS).toBe(RareItem.weaponAS);
    expect(parsedItem.weaponCRIT).toBe(RareItem.weaponCRIT);

    expect(parsedItem.requires).not.toBeUndefined();
    expect(parsedItem.requires?.level).toBe(RareItem.requires?.level);
    expect(parsedItem.requires?.str).toBe(RareItem.requires?.str);
    expect(parsedItem.requires?.dex).toBe(RareItem.requires?.dex);
    expect(parsedItem.requires?.int).toBe(RareItem.requires?.int);
  });

  it("parses a spectre's spirit", () => {
    const item = parseClipboard(SpectreIncSpirit.rawText);

    expect(item.isOk()).toBe(true);

    const parsedItem = item._unsafeUnwrap();

    expect(parsedItem.weaponSPIRIT).toBe(SpectreIncSpirit.weaponSPIRIT);

    expect(parsedItem.requires).not.toBeUndefined();
    expect(parsedItem.requires?.level).toBe(SpectreIncSpirit.requires?.level);
    expect(parsedItem.requires?.str).toBe(SpectreIncSpirit.requires?.str);
    expect(parsedItem.requires?.dex).toBe(SpectreIncSpirit.requires?.dex);
    expect(parsedItem.requires?.int).toBe(SpectreIncSpirit.requires?.int);
  });

  it("parses armour props", () => {
    const item = parseClipboard(NormalItem.rawText);
    const parsedItem = item._unsafeUnwrap();

    expect(parsedItem.armourAR).toBe(NormalItem.armourAR);
    expect(parsedItem.armourEV).toBe(NormalItem.armourEV);
    expect(parsedItem.armourES).toBe(NormalItem.armourES);

    expect(parsedItem.requires).not.toBeUndefined();
    expect(parsedItem.requires?.level).toBe(NormalItem.requires?.level);
    expect(parsedItem.requires?.str).toBe(NormalItem.requires?.str);
    expect(parsedItem.requires?.dex).toBe(NormalItem.requires?.dex);
    expect(parsedItem.requires?.int).toBe(NormalItem.requires?.int);
  });
});

describe("Parse Charm Properties", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  it("parses charm quality", () => {
    const item = parseClipboard(CharmQuality.rawText);

    expect(item.isOk()).toBe(true);

    const parsedItem = item._unsafeUnwrap();

    expect(parsedItem.quality).toBe(CharmQuality.quality);
  });
});

describe("Pale Sovereign's Demand", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  it.each(["", "(...)"])("parses the Affinity options %#", (adv) => {
    const item = parseClipboard(`Item Class: Jewels
Rarity: Unique
Pale Sovereign's Demand
Diamond
--------
Item Level: 80
--------
{ Unique Modifier }
Grants Lesser Entropy Affinity${adv} — Unscalable Value
{ Unique Modifier }
Grants Moderate Aegis Affinity${adv} — Unscalable Value
{ Unique Modifier }
Grants Greater Resilience Affinity${adv} — Unscalable Value
--------
Place into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.
`)._unsafeUnwrap();

    expect(item.unknownModifiers).toEqual([]);
    expect(
      item.statsByType.map((s) => [
        s.stat.ref,
        s.sources[0].contributes?.value,
      ]),
    ).toEqual([
      ["Grants Lesser # Affinity", 4],
      ["Grants Moderate # Affinity", 30],
      ["Grants Greater # Affinity", 9],
    ]);

    const filters = initUiModFilters(item, {
      searchStatRange: 10,
      defaultAllSelected: false,
    });
    expect(
      filters.map((f) => [f.tradeId[0], f.option?.value, f.hidden]),
    ).toEqual([
      ["explicit.stat_1867001943", 4, undefined],
      ["explicit.stat_3850797892", 30, undefined],
      ["explicit.stat_2541588780", 9, undefined],
    ]);
  });
});

describe("Uniques GGG renamed, but whose internal name stayed", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  it.each([
    ["Molten Tenet", "Plate Belt"],
    ["Zaida's Longevity", "Ring"],
    ["The Road Warrior", "Raider Plate"],
    ["Byrnabas", "Wide Belt"],
  ])("recognizes %s", (name, base) => {
    const item = parseClipboard(`Item Class: Belts
Rarity: Unique
${name}
${base}
--------
Item Level: 80
`)._unsafeUnwrap();

    expect(item.info.namespace).toBe("UNIQUE");
    expect(item.info.refName).toBe(name);
    expect(item.info.icon).toMatch(/^https:/);
  });
});

describe("Items the trade site's item list doesn't have yet", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
  });

  it.each([
    ["Currency", "Bloodbound Essence", "bloodbound-essence"],
    ["Currency", "Essence of the Sanguar", "essence-of-the-sanguar"],
    ["Currency", "Mark of Silas", "mark-of-silas"],
    ["Currency", "Bat Idol", "bat-idol"],
  ])("recognizes %s %s", (rarity, name, tradeTag) => {
    const item = parseClipboard(`Item Class: Stackable Currency
Rarity: ${rarity}
${name}
--------
Stack Size: 1/20
`)._unsafeUnwrap();

    expect(item.info.refName).toBe(name);
    expect(item.info.tradeTag).toBe(tradeTag);
    expect(item.info.icon).toMatch(/^https:/);
  });

  it("recognizes the Enriched amulets as bases", () => {
    const item = parseClipboard(`Item Class: Amulets
Rarity: Rare
Doom Choker
Enriched Crimson Amulet
--------
Item Level: 80
`)._unsafeUnwrap();

    expect(item.info.refName).toBe("Enriched Crimson Amulet");
    expect(item.category).toBe("Amulet");
  });
});
