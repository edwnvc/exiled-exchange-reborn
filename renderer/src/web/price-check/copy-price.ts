import { Host } from "@/web/background/IPC";
import { AppConfig } from "@/web/Config";
import { PriceCheckWidget } from "@/web/overlay/interfaces";

// plain number for the game's price box: 1 decimal under 10, whole above
export function priceToText(value: number) {
  return String(value < 10 ? Number(value.toFixed(1)) : Math.round(value));
}

/** Leaves the price on the clipboard, to paste it when selling (opt-in). */
export function copyPrice(value: number) {
  if (!AppConfig<PriceCheckWidget>("price-check")!.copyPrice) return;
  Host.sendEvent({
    name: "CLIENT->MAIN::user-action",
    payload: { action: "copy-text", text: priceToText(value) },
  });
}

/** Most listed price among the cheapest listings; ties go to the cheaper one. */
export function commonListingPrice(
  results: Array<{
    priceAmount: number;
    priceCurrency: string;
    listedTimes: number;
  }>,
) {
  const counts = new Map<string, { amount: number; count: number }>();
  for (const res of results.slice(0, 10)) {
    if (!res.priceAmount) continue;
    const key = `${res.priceAmount} ${res.priceCurrency}`;
    const entry = counts.get(key) ?? { amount: res.priceAmount, count: 0 };
    entry.count += res.listedTimes;
    counts.set(key, entry);
  }
  let best: { amount: number; count: number } | undefined;
  for (const entry of counts.values()) {
    if (!best || entry.count > best.count) best = entry;
  }
  return best?.amount;
}
