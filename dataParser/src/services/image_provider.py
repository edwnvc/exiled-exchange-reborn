import base64
import json
import logging
import os
import pprint
from math import nan
from typing import Literal
from urllib.parse import quote

import numpy as np
import pandas as pd
from tqdm import tqdm

from constants.filenames import ITEM_IMAGE_CACHE, OLD_ITEM_IMAGE_CACHE
from models.item_image import ItemImage
from services.rate_limiter import RateLimiter

tqdm.pandas()

MODE = Literal["noLookup", "missing", "new", "all"]

logger = logging.getLogger(__name__)

SEARCH_URL = "https://www.pathofexile.com/api/trade2/search/{league}"
SEARCH_HEADERS = {"content-type": "application/json"}
FETCH_URL = "https://www.pathofexile.com/api/trade2/fetch/"
NOT_FOUND = "%NOT_FOUND%"


def get_script_dir() -> str:
    """Returns the directory where the script is located."""
    return os.path.dirname(os.path.realpath(__file__))


APP_ITEMS_PATH = os.path.join(
    get_script_dir(), "../../../renderer/public/data/en/items.ndjson"
)


def seed_cache_from_app_items(items_path: str) -> dict[str, str]:
    """Build {save_name: icon} from an items.ndjson, skipping unknown icons."""
    cache: dict[str, str] = {}
    if not os.path.exists(items_path):
        return cache
    with open(items_path, encoding="utf-8") as f:
        for line in f:
            if not line.strip():
                continue
            item = json.loads(line)
            icon = item.get("icon")
            name = item.get("refName")
            if icon and icon != NOT_FOUND and name:
                # same key format as ItemImage.save_name()
                cache.setdefault(f"{item['namespace']}={name}", icon)
    return cache


def art_by_name(bases: pd.DataFrame, visuals: pd.DataFrame) -> dict[str, str]:
    """{item name: key of the art file the game draws it with}"""
    dds = bases["ItemVisualIdentity"].map(visuals["DDSFile"])
    keys = (
        dds.str.removeprefix("Art/").str.removesuffix(".dds").str.lower()
        + "|" + bases["Width"].astype(str) + "x" + bases["Height"].astype(str)
    )
    named = pd.Series(keys.values, index=bases["Name"]).dropna()
    return named[~named.index.duplicated()].to_dict()


def art_of_icon(icon: str) -> str | None:
    """Same key, read back from a trade icon url (the path segment is base64 json)."""
    parts = icon.split("/")
    if not icon.startswith("https://web.poecdn.com/gen/image/") or len(parts) < 6:
        return None
    art = json.loads(base64.urlsafe_b64decode(parts[5] + "=" * (-len(parts[5]) % 4)))[2]
    return f"{art['f'].lower()}|{art.get('w', 1)}x{art.get('h', 1)}"


def fill_shared_art(items: pd.DataFrame, arts: dict[str, str]) -> pd.DataFrame:
    """Give items without an icon the one of any item drawn with the same art file."""
    known = {art_of_icon(icon): icon for icon in items["icon"] if icon != NOT_FOUND}
    missing = (items["icon"] == NOT_FOUND) & (items["namespace"] != "UNIQUE")
    out = items.copy()
    out.loc[missing, "icon"] = [
        known.get(arts.get(name, ""), NOT_FOUND) for name in items.loc[missing, "refName"]
    ]
    return out


class ImageProvider:
    def __init__(self, mode: MODE, league: str = "Standard"):
        self.mode: MODE = mode
        self.search_url: str = SEARCH_URL.format(league=quote(league))
        self.net: RateLimiter = RateLimiter(debug=False)

        self.cache: dict[str, str] = self.get_cache()

        # backup prior cache
        self.save_cache(self.cache, output_file=OLD_ITEM_IMAGE_CACHE)

    def get_cache(self) -> dict[str, str]:
        cache_path = f"{get_script_dir()}/{ITEM_IMAGE_CACHE}"

        # Check if the file exists and create it if it doesn't,
        # seeded with the icons the app already ships (upstream does not publish its cache)
        if not os.path.exists(cache_path):
            with open(cache_path, "w", encoding="utf-8") as f:
                json.dump(seed_cache_from_app_items(APP_ITEMS_PATH), f, indent=4)

        # Read and return the contents of the file
        with open(cache_path, "r", encoding="utf-8") as f:
            return json.loads(f.read())

    def save_cache(self, cache: dict[str, str], output_file: str = ITEM_IMAGE_CACHE):
        cache_path = f"{get_script_dir()}/{output_file}"
        logger.info(f"Saving cache to {cache_path}")
        with open(cache_path, "w", encoding="utf-8") as f:
            json.dump(cache, f, indent=4)

    def apply_images(self, items: pd.DataFrame) -> pd.DataFrame:
        item_images = items.copy()
        item_images["icon"] = item_images.progress_apply(self.get_image, axis=1)  # pyright:ignore [reportUnknownMemberType, reportCallIssue]
        self.save_cache(self.cache)
        return item_images

    def get_image(self, row: pd.Series) -> str:
        # nameless rows (missing translation for a new item) can't be searched on trade
        if not isinstance(row["refName"], str):
            return NOT_FOUND
        item =ItemImage(row["refName"], row["namespace"], row["unique"])
        save_name = item.save_name()
        image_url = NOT_FOUND
        if self.mode == "noLookup":
            return NOT_FOUND if save_name not in self.cache else self.cache[save_name]

        if (
            self.mode == "all"
            or save_name
            not in self.cache  # mode = new (or missing and it isn't in cache)
            or (self.mode == "missing" and self.cache[save_name] == NOT_FOUND)
        ):
            image_url = self.get_image_url(item)
            self.cache[save_name] = image_url if image_url is not None else NOT_FOUND
        elif save_name in self.cache:
            image_url = self.cache[save_name]
        return image_url if image_url is not None else NOT_FOUND

    def get_fetch_id(self, item: ItemImage) -> str | None:
        payload = item.search_payload()
        for _ in range(3):
            result = self.net.post(self.search_url, payload=payload, headers=SEARCH_HEADERS)  # pyright:ignore [reportArgumentType]
            if result.status_code == 200:
                data = result.json()
                if data.get("result") and len(data.get("result")) > 0:
                    return data.get("result")[0]
                else:
                    return None
            elif result.status_code != 429:
                raise Exception(
                    f"Unexpected status code: {result.status_code}\n {result.text}"
                )
        raise Exception(f"Retry limit exceeded for {item.name}")

    def fetch_listing(self, fetch_id: str):
        for _ in range(3):
            result = self.net.get(FETCH_URL + fetch_id)
            if result.status_code == 200:
                data = result.json()
                if data.get("result") and len(data.get("result")) > 0:
                    return data.get("result")[0]
                else:
                    return None
            elif result.status_code != 429:
                raise Exception(
                    f"Unexpected status code: {result.status_code}\n {result.text}"
                )
        raise Exception(f"Retry limit exceeded for {fetch_id}")

    def parse_listing_for_url(self, listing) -> str | None:
        item = listing.get("item")
        if item is None:
            return None
        icon_url = item.get("icon")
        if icon_url is None:
            return None
        if not icon_url.startswith(
            "https://web.poecdn.com/gen/image"
        ) or not icon_url.endswith(".png"):
            raise Exception(f"Unexpected icon url: {icon_url}")
        return icon_url

    def get_image_url(self, item: ItemImage) -> str | None:
        fetch_id = self.get_fetch_id(item)
        if fetch_id is None:
            return None
        listing = self.fetch_listing(fetch_id)
        if listing is None:
            return None
        icon_url = self.parse_listing_for_url(listing)
        if icon_url is None:
            return None
        return icon_url
