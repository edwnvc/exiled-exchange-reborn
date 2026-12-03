import { pickDefaultLeague } from "@/web/background/Leagues";
import { describe, expect, it } from "vitest";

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
