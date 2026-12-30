import { Host } from "@/web/background/IPC";

const HOUR = 60 * 60;
const HOURS_BACK = 3;

const PAID_WITH = [
  { currency: "div", id: "Metadata/Items/Currency/CurrencyModValues" },
  { currency: "chaos", id: "Metadata/Items/Currency/CurrencyRerollRare" },
  { currency: "exalted", id: "Metadata/Items/Currency/CurrencyAddModToRare" },
] as const;

interface Market {
  league: string;
  market_pair: [string, string];
  volume_traded: Record<string, number>;
}

export interface ExchangeHistory {
  /** unix time when the hour of these trades ended */
  until: number;
  prices: Array<{
    currency: (typeof PAID_WITH)[number]["currency"];
    price: number;
    traded: number;
  }>;
}

const cache = new Map<number, Market[]>();

/** https://www.pathofexile.com/developer/docs/reference#currencyexchange */
async function loadHour(start: number): Promise<Market[]> {
  if (!cache.has(start)) {
    const response = await Host.proxy(
      `web.poecdn.com/api/currency-exchange/poe2/${start}`,
    );
    // 404 while the hour is not published yet
    if (!response.ok) return [];
    cache.set(start, (await response.json()).markets);
  }
  return cache.get(start)!;
}

/**
 * Average price of the real trades made in the in-game Currency Exchange, from
 * the last hour that had any. Unlike the trade site's exchange, needs no login.
 */
export async function findExchangeHistory(
  league: string,
  baseIds: string[] = [],
): Promise<ExchangeHistory | null> {
  const thisHour = Math.floor(Date.now() / 1000 / HOUR) * HOUR;
  for (const start of cache.keys()) {
    if (start < thisHour - HOURS_BACK * HOUR) cache.delete(start);
  }

  for (let back = 1; back <= HOURS_BACK; back += 1) {
    const until = thisHour - (back - 1) * HOUR;
    const markets = (await loadHour(until - HOUR)).filter(
      (market) => market.league === league,
    );
    const prices = PAID_WITH.flatMap(({ currency, id }) => {
      const market = markets.find(
        ({ market_pair: [a, b] }) =>
          (a === id && baseIds.includes(b)) ||
          (b === id && baseIds.includes(a)),
      );
      if (!market) return [];
      const item = market.market_pair.find((side) => side !== id)!;
      const traded = market.volume_traded[item];
      const paid = market.volume_traded[id];
      return traded && paid ? [{ currency, price: paid / traded, traded }] : [];
    });
    if (prices.length) {
      return { until, prices: prices.sort((a, b) => b.traded - a.traded) };
    }
  }
  return null;
}
