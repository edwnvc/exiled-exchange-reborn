"""
Looks up icons the app is still missing on the trade site. Runs for hours on purpose, so
price checks keep working from the same IP. Saves after every icon: stop and rerun freely.
From dataParser/:
    python src/fill_icons.py "Conquerors of Wraeclast"
Then run update-data.ps1 -SkipPull to put the icons in the app.
"""

import json
import logging
import sys

from constants.filenames import BASE_ITEM_TYPES, ITEM_VISUAL_IDENTITY
from constants.lang import ENGLISH
from models.item_image import ItemImage
from services.image_provider import APP_ITEMS_PATH, NOT_FOUND, ImageProvider, art_by_name
from services.rate_limiter import RateLimit
from stores.game_store import GameStore

logger = logging.getLogger("fill_icons")
MAX_FAILURES_IN_A_ROW = 5
# trade allows 30 searches per 5 min per IP; this uses 25. leave_room covers the 600 per 6 h
SECONDS_PER_ITEM = 12


def missing_items(provider: ImageProvider) -> list[ItemImage]:
    """One item per missing art file: the rebuild gives the icon to the others."""
    store = GameStore(ENGLISH)
    arts = art_by_name(store.get(BASE_ITEM_TYPES), store.get(ITEM_VISUAL_IDENTITY))
    items: dict[str, ItemImage] = {}
    found: set[str] = set()
    with open(APP_ITEMS_PATH, encoding="utf-8") as f:
        for row in map(json.loads, f):
            name = row.get("refName")
            if row["icon"] != NOT_FOUND or not name:
                continue
            item = ItemImage(name, row["namespace"], row.get("unique"))
            key = item.save_name() if row.get("unique") else arts.get(name, name)
            if provider.cache.get(item.save_name(), NOT_FOUND) == NOT_FOUND:
                items.setdefault(key, item)
            else:
                found.add(key)
    order = ["UNIQUE", "ITEM", "GEM"]
    missing = [item for key, item in items.items() if key not in found]
    return sorted(missing, key=lambda i: order.index(i.namespace))


def main(league: str):
    provider = ImageProvider("missing", league)

    def leave_room(limit: RateLimit, state: RateLimit, _policy: str):
        if state.max >= limit.max * 0.9:
            logger.info(f"Leaving room for price checks: {state} of {limit}")
            provider.net.wait(limit.window / 4)

    provider.net.wait_if_needed = leave_room

    items = missing_items(provider)
    found = failures = 0
    for n, item in enumerate(items, 1):
        try:
            icon = provider.get_image_url(item)
            failures = 0
        except Exception as e:
            icon = None
            logger.warning(f"{item}: {str(e)[:200]}")
            # 400 = trade does not know this item; anything else repeating means it is refusing us
            failures += "status code: 400" not in str(e)
            if failures == MAX_FAILURES_IN_A_ROW:
                raise
        if icon:
            found += 1
            provider.cache[item.save_name()] = icon
            provider.save_cache(provider.cache)
        logger.info(f"{n}/{len(items)} {item}: {'ok' if icon else 'none'} ({found} found)")
        provider.net.wait(SECONDS_PER_ITEM)


if __name__ == "__main__":
    main(sys.argv[1])
