import { pickDefaultLeague, useLeagues } from "@/web/background/Leagues";
import { AppConfig } from "@/web/Config";
import { Host } from "@/web/background/IPC";
import { setupTests } from "@specs/vitest.setup";
import { describe, expect, it, vi } from "vitest";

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
  it("keeps the chosen league while the trade site is down", async () => {
    setupTests();
    AppConfig().leagueId = "HC New League";
    vi.spyOn(Host, "proxy").mockResolvedValue({
      ok: true,
      json: async () => ({ result: [] }),
    } as Response);

    const leagues = useLeagues();
    await leagues.load();

    expect(leagues.error.value).not.toBeNull();
    expect(AppConfig().leagueId).toBe("HC New League");
  });
});
