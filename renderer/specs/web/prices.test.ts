import {
  __testExports,
  lowPriceInExalted,
  NinjaSchema,
} from "@/web/background/Prices";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { setupTests } from "@specs/vitest.setup";
import { init } from "@/assets/data";

describe("useTradeApi", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
    vi.clearAllMocks();
  });

  it("parseXchg", () => {
    const blob =
      '{"core":{"rates":{"exalted":2312,"chaos":76.2},"primary":"divine","secondary":"chaos"},"itemOverviews":[{"type":"Currency","lines":[{"name":"Orb of Alchemy","detailsId":"orb-of-alchemy","id":"alch","primaryValue":0.00003575,"volumePrimaryValue":0.4008,"maxVolumeCurrency":"exalted",';
    const expected = {
      rates: {
        exalted: 2312,
        chaos: 76.2,
      },
      primary: "divine",
      secondary: "chaos",
    };
    const result = __testExports.parseXchg(blob);

    expect(result).toEqual(expected);
  });

  it("splitJsonBlob", () => {
    const blobSchema: NinjaSchema = {
      schemaVersion: 1,
      map: [
        {
          ns: "ITEM",
          cx: true,
          url: "my-url",
          type: "Currency",
        },
      ],
    };
    const blob =
      'chaos"},"itemOverviews":[{"type":"Currency","lines":[{"name":"Orb of Alchemy","detailsId":"orb-of-alchemy","id":"alch","primaryValue":0.00003575,"volumePrimaryValue":0.4008,"maxVolumeCurrency":"exalted","maxVolumeRate":12.05,"sparkline":{"totalChange":-40.89,"data":[-9.56,-69.14,-70.07,-20.05,-14.13,18.75,-40.89]}},{"name":"Exalted Orb","detailsId":"exalted-orb","id":"exalted","primaryValue":0.0004308,"volumePrimaryValue":449.7,"maxVolumeCurrency":"divine","maxVolumeRate":2321,"sparkline":{"totalChange":-20.32,"data":[-5.22,-15.82,-13.6,-15.2,-15.99,-21.78,-20.32]}}]}]';

    const result = __testExports.splitJsonBlob(blob, blobSchema);
    expect(result).toHaveLength(1);
  });

  it("lowPriceInExalted: only prices under 1 chaos become exalted", () => {
    // 1 div = 28 chaos = 364 exalted
    const chaos = (divines: number) => ({
      min: divines * 28,
      max: divines * 28,
      currency: "chaos" as const,
    });
    const low = lowPriceInExalted(chaos(1 / 364), 1 / 364, 1 / 364);
    expect(low.currency).toBe("exalted");
    expect(low.min).toBeCloseTo(1);

    const medium = chaos(7 / 28);
    expect(lowPriceInExalted(medium, 7 / 28, 1 / 364)).toBe(medium);
    // exactly 1 chaos stays in chaos
    const one = { min: 1, max: 1, currency: "chaos" as const };
    expect(lowPriceInExalted(one, 1 / 28, 1 / 364)).toBe(one);

    const div = { min: 0.99, max: 0.99, currency: "div" as const };
    expect(lowPriceInExalted(div, 0.99, 1 / 364)).toBe(div);
    // no exalted price loaded: keep what we have
    const noRate = chaos(1 / 364);
    expect(lowPriceInExalted(noRate, 1 / 364, undefined)).toBe(noRate);
  });

  it("ninjaExchangeToDb: Forgemarks from poe.ninja can be found by name", () => {
    // trimmed copy of poe.ninja /poe2/api/economy/exchange/current/overview?type=Forgemarks
    const data = {
      lines: [
        {
          id: "bloodvial-of-eldra",
          primaryValue: 0.2484,
          volumePrimaryValue: 149.2,
          maxVolumeCurrency: "chaos",
          maxVolumeRate: 0.1543,
          sparkline: { totalChange: 159.2, data: [null, 0, 91.33, 159.2] },
        },
        {
          id: "vermilion-gold",
          primaryValue: 0.0421,
          volumePrimaryValue: 45,
          maxVolumeCurrency: "chaos",
          maxVolumeRate: 0.9,
          sparkline: { totalChange: 598, data: [0, 598] },
        },
      ],
      items: [
        {
          id: "bloodvial-of-eldra",
          name: "Bloodvial of Eldra",
          detailsId: "bloodvial-of-eldra",
        },
        {
          id: "vermilion-gold",
          name: "Vermilion Gold",
          detailsId: "vermilion-gold",
        },
      ],
    };
    const db = __testExports.ninjaExchangeToDb(data, {
      url: "forgemarks-and-bloodmarks",
    });
    expect(db.ns).toBe("ITEM");

    // same lookup as findPriceByQuery
    const start = db.lines.indexOf('{"name":"Vermilion Gold","primaryValue":');
    expect(start).toBeGreaterThanOrEqual(0);
    const end = db.lines.indexOf("}}", start) + 2;
    const info = JSON.parse(db.lines.slice(start, end));
    expect(info.primaryValue).toBe(0.0421);
    expect(info.detailsId).toBe("vermilion-gold");
  });
});
