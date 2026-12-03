"""
Stats the app relies on that the public parser does not generate
(hand-maintained upstream). They are carried over from the previous
app data so a rebuild never drops them.
"""

import json
import logging
import os

logger = logging.getLogger(__name__)

MANUAL_STAT_REFS = {
    "Grants Skill: Parry",
    "Grants Skill: Raise Shield",
    "Grants Skill: Spear Throw",
    "Legacy of #",
    "#(Ancestral Bond-Zealot's Oath)",
}


def carry_over_manual_stats(previous_stats_path: str, new_refs: set[str]) -> list[str]:
    """Lines from the previous stats.ndjson for manual refs missing in the new build."""
    if not os.path.exists(previous_stats_path):
        logger.warning(f"No previous stats to carry manual entries from: {previous_stats_path}")
        return []
    wanted = MANUAL_STAT_REFS - new_refs
    lines: list[str] = []
    with open(previous_stats_path, encoding="utf-8") as f:
        for line in f:
            if line.strip() and json.loads(line)["ref"] in wanted:
                lines.append(line if line.endswith("\n") else line + "\n")
                wanted.discard(json.loads(line)["ref"])
    for ref in wanted:
        logger.warning(f"Manual stat not found in previous data: {ref}")
    return lines
