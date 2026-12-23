import { pickDefaultLeague, useLeagues } from "@/web/background/Leagues";
import { AppConfig } from "@/web/Config";
import { Host } from "@/web/background/IPC";
import { setupTests } from "@specs/vitest.setup";
import { beforeEach, describe, expect, it, vi } from "vitest";

describe("pickDefaultLeague", () => {
  it("picks the softcore challenge league regardless of position", () => {
    expect(
      pickDefaultLeague([
        "Standard",
        "Hardcore",
        "HC New League",
        "New League",
      ]),
    ).toBe("New League");
  });

  it("skips Ruthless and private leagues", () => {
    expect(
      pickDefaultLeague([
        "Standard",
        "Ruthless New League",
        "My League (PL1234)",
        "New League",
      ]),
    ).toBe("New League");
  });

  it("falls back to Standard when there is no challenge league", () => {
    expect(pickDefaultLeague(["Standard", "Hardcore"])).toBe("Standard");
  });

  it("handles an empty list", () => {
    expect(pickDefaultLeague([])).toBeUndefined();
  });
});

describe("useLeagues", () => {
  const mockHosts = (byHost: Record<string, string[]>) =>
    vi.spyOn(Host, "proxy").mockImplementation(async (url) => {
      const ids = byHost[String(url).split("/")[0]];
      if (!ids) throw new Error("offline");
      return {
        ok: true,
        json: async () => ({ result: ids.map((id) => ({ id, text: id })) }),
      } as Response;
    });

  beforeEach(() => {
    setupTests();
    AppConfig().leagueId = "HC New League";
  });

  it("reads another subdomain when www has no leagues", async () => {
    mockHosts({
      "www.pathofexile.com": [],
      "br.pathofexile.com": ["New League", "HC New League", "Standard"],
    });
    const leagues = useLeagues();
    await leagues.load();

    expect(leagues.error.value).toBeNull();
    expect(leagues.list.value).toHaveLength(3);
    expect(leagues.selectedId.value).toBe("HC New League");
  });

  it("falls back to the chosen league when no list is available", async () => {
    mockHosts({ "www.pathofexile.com": [] });
    const leagues = useLeagues();
    await leagues.load();

    expect(leagues.error.value).toBeNull();
    expect(leagues.selectedId.value).toBe("HC New League");
  });

  it("fails when there is no list and no chosen league", async () => {
    AppConfig().leagueId = undefined;
    mockHosts({ "www.pathofexile.com": [], "br.pathofexile.com": [] });
    const leagues = useLeagues();
    await leagues.load();

    expect(leagues.error.value).not.toBeNull();
  });
});
