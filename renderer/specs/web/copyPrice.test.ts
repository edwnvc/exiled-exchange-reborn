import { describe, expect, it } from "vitest";
import {
  commonListingPrice,
  priceToText,
} from "@/web/price-check/copy-price";

const r = (priceAmount: number, priceCurrency = "chaos", listedTimes = 1) => ({
  priceAmount,
  priceCurrency,
  listedTimes,
});

describe("copy price", () => {
  it("takes the most listed price, not the cheapest", () => {
    expect(commonListingPrice([r(5), r(7), r(7, "chaos", 3), r(8)])).toBe(7);
  });
  it("ties go to the cheaper listing; no listings, no price", () => {
    expect(commonListingPrice([r(6), r(9)])).toBe(6);
    expect(commonListingPrice([])).toBeUndefined();
  });
  it("formats for the game's price box", () => {
    expect(priceToText(2.84)).toBe("2.8");
    expect(priceToText(3)).toBe("3");
    expect(priceToText(92.4)).toBe("92");
  });
});
