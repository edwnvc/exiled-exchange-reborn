import { computed, shallowRef, readonly } from "vue";
import { createGlobalState } from "@vueuse/core";
import { AppConfig, poeWebApi } from "@/web/Config";
import { Host } from "./IPC";

// pc-ggg, pc-garena
// const PERMANENT_SC = ['Standard', '標準模式']
// const PERMANENT_HC = ["Hardcore", "專家模式"];

interface TradeLeague {
  id: string;
  text: string;
}

interface League {
  id: string;
  isPopular: boolean;
  text: string;
}

export const useLeagues = createGlobalState(() => {
  const isLoading = shallowRef(false);
  const error = shallowRef<string | null>(null);
  const tradeLeagues = shallowRef<League[]>([]);

  const selectedId = computed<string | undefined>({
    get() {
      return tradeLeagues.value.length ? AppConfig().leagueId : undefined;
    },
    set(id) {
      AppConfig().leagueId = id;
    },
  });

  const selected = computed(() => {
    const { leagueId } = AppConfig();
    if (!tradeLeagues.value || !leagueId) return undefined;
    const listed = tradeLeagues.value.find((league) => league.id === leagueId);
    return {
      id: leagueId,
      realm: AppConfig().realm,
      isPopular: !isPrivateLeague(leagueId) && Boolean(listed?.isPopular),
    };
  });

  async function load() {
    isLoading.value = true;
    error.value = null;

    try {
      // TODO: swap back to /api/leagues?realm=poe2 when available (allows detection of Hardcore leagues)
      let leagues = await fetchTradeLeagues(poeWebApi());
      // www has answered with an empty list while trade and the other subdomains worked
      if (!leagues.length) {
        leagues = await fetchTradeLeagues("br.pathofexile.com").catch(() => []);
      }
      const { leagueId } = AppConfig();
      if (!leagues.length && leagueId) {
        leagues = [{ id: leagueId, text: leagueId }];
      }
      if (!leagues.length) throw new Error("No leagues on trade site");
      tradeLeagues.value = leagues.map((league) => {
        return { id: league.id, isPopular: true, text: league.text };
      });

      const leagueIsAlive = tradeLeagues.value.some(
        (league) => league.id === selectedId.value,
      );
      if (!leagueIsAlive && !isPrivateLeague(selectedId.value ?? "")) {
        selectedId.value = pickDefaultLeague(
          tradeLeagues.value.map((league) => league.id),
        );
      }
    } catch (e) {
      error.value = (e as Error).message;
    } finally {
      isLoading.value = false;
    }
  }

  return {
    isLoading,
    error,
    selectedId,
    selected,
    list: readonly(tradeLeagues),
    load,
  };
});

async function fetchTradeLeagues(host: string): Promise<TradeLeague[]> {
  const response = await Host.proxy(`${host}/api/trade2/data/leagues`);
  if (!response.ok)
    throw new Error(JSON.stringify(Object.fromEntries(response.headers)));
  return (await response.json()).result;
}

/** Current softcore trade challenge league, falling back to the old positional guess. */
export function pickDefaultLeague(ids: string[]): string | undefined {
  const challenge = ids.find(
    (id) =>
      id !== "Standard" &&
      !/^(HC |Hardcore)/i.test(id) &&
      !isPrivateLeague(id),
  );
  if (challenge) return challenge;
  // e.g. localized realms where names don't match the rules above
  return ids.length > 2 ? ids[2] : ids[0];
}

function isPrivateLeague(id: string) {
  if (id.includes("Ruthless")) {
    return true;
  }
  return /\(PL\d+\)$/.test(id);
}
