/**
 * Integration tests for the parser
 */

import { parseClipboard } from "@/parser";
import { CharmQuality, NormalItem, RareItem, SpectreIncSpirit } from "./items";
import { beforeEach, describe, expect, it } from "vitest";
import { setupTests } from "@specs/vitest.setup";
import { init } from "@/assets/data";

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
