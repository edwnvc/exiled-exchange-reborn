import { beforeEach, describe, expect, it, vi } from "vitest";
import { init } from "@/assets/data";
import { ParsedItem, parseClipboard } from "@/parser";
import { Host } from "@/web/background/IPC";
import { ItemFilters } from "@/web/price-check/filters/interfaces";
import {
  apiToSatisfySearch,
  exchangeRefused,
  preferredApi,
  rangeAroundAverage,
} from "@/web/price-check/trade/common";
import { execBulkSearch } from "@/web/price-check/trade/pathofexile-bulk";
import { createTradeRequest } from "@/web/price-check/trade/pathofexile-trade";
import { setupTests } from "@specs/vitest.setup";

describe("currency exchange that asks for a login", () => {
  beforeEach(async () => {
    setupTests();
    await init("en");
    exchangeRefused.value = false;
  });

  it("switches currencies to the item search", async () => {
    vi.spyOn(Host, "proxy").mockResolvedValue({
      status: 401,
      headers: new Headers(),
      json: async () => ({ error: { code: 8, message: "Unauthorized" } }),
    } as Response);
    const item = parseClipboard(`Item Class: Stackable Currency
Rarity: Currency
Bloodvial of Eldra
--------
Stack Size: 1/20
`)._unsafeUnwrap();
    const filters = {
      trade: { league: "New League", listingType: "online" },
    } as ItemFilters;

    expect(apiToSatisfySearch(item, [], filters)).toBe("bulk");
    await expect(
      execBulkSearch(item, filters, ["divine"], { accountName: "" }),
    ).rejects.toThrow("Unauthorized");

    expect(apiToSatisfySearch(item, [], filters)).toBe("trade");
    expect(preferredApi(item, [], filters)).toBe("bulk");
  });

  it("asks only for listings close to the average price", () => {
    // 1.3 div with 1 div = 400 exalted
    const range = rangeAroundAverage(1.3, 1 / 400);
    expect(range).toEqual({ min: 260, max: 1040 });
    // cheaper than 1 exalted: 1 exalted listings still show
    expect(rangeAroundAverage(0.0005, 1 / 400)).toEqual({ min: 0.1, max: 1 });

    const filters = {
      trade: { league: "New League", listingType: "online" },
      searchExact: { baseType: "Vaal Cultivation Orb" },
    } as ItemFilters;
    const item = {} as ParsedItem;
    const price = (r?: typeof range) =>
      createTradeRequest(filters, [], item, r).query.filters.trade_filters
        ?.filters.price;
    expect(price(range)).toEqual(range);
    expect(price()).toBeUndefined();
  });
});
