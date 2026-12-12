import base64
import json

import pandas as pd

from services.image_provider import NOT_FOUND, art_by_name, fill_shared_art


def icon(f: str, w: int, h: int) -> str:
    art = base64.urlsafe_b64encode(
        json.dumps([25, 14, {"f": f, "w": w, "h": h}]).encode()
    ).decode().rstrip("=")
    return f"https://web.poecdn.com/gen/image/{art}/abc/x.png"


def test_shared_art_fills_only_same_file_and_size():
    bases = pd.DataFrame(
        {
            "Name": ["Plate", "Runeforged Plate", "Wide Plate", "Other"],
            "Width": [2, 2, 3, 2],
            "Height": [3, 3, 3, 3],
            "ItemVisualIdentity": [0, 0, 0, 1],
        }
    )
    visuals = pd.DataFrame({"DDSFile": ["Art/2DItems/Plate.dds", "Art/2DItems/Other.dds"]})
    known = icon("2DItems/Plate", 2, 3)
    items = pd.DataFrame(
        {
            "refName": ["Plate", "Runeforged Plate", "Wide Plate", "Other", "Not In Game"],
            "namespace": "ITEM",
            "icon": [known] + [NOT_FOUND] * 4,
        }
    )
    out = fill_shared_art(items, art_by_name(bases, visuals))
    assert out["icon"].tolist() == [known, known, NOT_FOUND, NOT_FOUND, NOT_FOUND]
