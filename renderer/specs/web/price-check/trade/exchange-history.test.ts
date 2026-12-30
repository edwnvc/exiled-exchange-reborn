import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { init, ITEM_BY_REF } from "@/assets/data";
import { Host } from "@/web/background/IPC";
import { findExchangeHistory } from "@/web/price-check/trade/exchange-history";
import { setupTests } from "@specs/vitest.setup";

const DIVINE = "Metadata/Items/Currency/CurrencyModValues";
const CHAOS = "Metadata/Items/Currency/CurrencyRerollRare";
const LEAGUE = "New League";

function market(league: string, item: string, paid: string, n: number[]) {
  return {
    league,
    market_pair: [item, paid],
    volume_traded: { [item]: n[0], [paid]: n[1] },
  };
}

describe("in-game currency exchange history", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
    vi.useFakeTimers({ toFake: ["Date"], now: 10 * 3600_000 + 5 * 60_000 });
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("averages the last hour with trades of the item in the league", async () => {
    const annul = ITEM_BY_REF("ITEM", "Orb of Annulment")![0].baseIds!;
    const hours: Record<string, unknown[]> = {
      // 9h: not published yet, 8h: only another league and nothing traded
      [8 * 3600]: [
        market("HC New League", annul[0], CHAOS, [10, 10]),
        market(LEAGUE, annul[0], CHAOS, [0, 0]),
      ],
      [7 * 3600]: [
        market(LEAGUE, annul[0], DIVINE, [200, 100]),
        market(LEAGUE, annul[0], CHAOS, [1000, 6500]),
        market(LEAGUE, DIVINE, CHAOS, [1, 14]),
      ],
    };
    vi.spyOn(Host, "proxy").mockImplementation(async (url) => {
      const markets = hours[String(url).split("/").at(-1)!];
      return {
        ok: Boolean(markets),
        json: async () => ({ markets }),
      } as Response;
    });

    expect(await findExchangeHistory(LEAGUE, annul)).toEqual({
      until: 8 * 3600,
      prices: [
        { currency: "chaos", price: 6.5, traded: 1000 },
        { currency: "div", price: 0.5, traded: 200 },
      ],
    });
    expect(await findExchangeHistory(LEAGUE, ["never traded"])).toBeNull();
    expect(await findExchangeHistory(LEAGUE)).toBeNull();
  });
});
