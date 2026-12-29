import { beforeEach, describe, expect, it, vi } from "vitest";
import { init } from "@/assets/data";
import { parseClipboard } from "@/parser";
import { Host } from "@/web/background/IPC";
import { ItemFilters } from "@/web/price-check/filters/interfaces";
import {
  apiToSatisfySearch,
  exchangeRefused,
  preferredApi,
} from "@/web/price-check/trade/common";
import { execBulkSearch } from "@/web/price-check/trade/pathofexile-bulk";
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
});
